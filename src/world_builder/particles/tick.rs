//! Per-frame particle integration: emitter motion tracking, particle
//! aging / forces / collision / fade / orientation, end-of-life
//! despawn.

use avian3d::prelude::*;
use bevy::ecs::hierarchy::ChildOf;
use bevy::mesh::MeshTag;
use bevy::prelude::*;

use crate::pds::{AnimationFrameMode, FireBookName};

use super::atlas::{ParticleAtlasMeshes, current_frame_index};
use super::fire::{FireAir, Puff};
use super::ramp::EmitterMaterialRamp;
use super::{EmitterMotionTracker, EmitterState, Particle, ParticleEmitter, lerp_unit};

/// Update each emitter's tracked world velocity. Walks up the parent
/// chain looking for a `LinearVelocity` (avian3d `RigidBody`); if none
/// is found, falls back to numerical differentiation of
/// `GlobalTransform::translation` over one frame. The first frame after
/// spawn primes `last_translation` and reports zero velocity to avoid
/// emitting a one-frame teleport spike.
pub fn update_emitter_motion(
    time: Res<Time>,
    mut emitters: Query<(
        &mut EmitterMotionTracker,
        &GlobalTransform,
        Option<&ChildOf>,
    )>,
    velocity_query: Query<&LinearVelocity>,
    parent_query: Query<&ChildOf>,
) {
    let dt = time.delta_secs().max(1e-6);
    for (mut tracker, gxform, child_of) in emitters.iter_mut() {
        let world_pos = gxform.translation();

        // Resolve velocity: walk up the parent chain looking for a
        // `LinearVelocity`. The walk bounds at 16 steps so a pathological
        // hierarchy can't pin a frame in this query.
        let mut velocity_from_physics: Option<Vec3> = None;
        let mut probe: Option<Entity> = child_of.map(|p| p.parent());
        for _ in 0..16 {
            let Some(p) = probe else { break };
            if let Ok(lv) = velocity_query.get(p) {
                velocity_from_physics = Some(lv.0);
                break;
            }
            probe = parent_query.get(p).ok().map(|pp| pp.parent());
        }

        if !tracker.initialised {
            tracker.last_translation = world_pos;
            tracker.world_velocity = velocity_from_physics.unwrap_or(Vec3::ZERO);
            tracker.initialised = true;
            continue;
        }

        tracker.world_velocity =
            velocity_from_physics.unwrap_or_else(|| (world_pos - tracker.last_translation) / dt);
        tracker.last_translation = world_pos;
    }
}

/// Tick every alive particle: integrate velocity / position, fade size
/// (via `Transform::scale`) and colour (via a shared ramp-bucket handle
/// swap - never a material mutation, see
/// [`super::ramp`]), optionally collide, despawn at end-of-life.
/// Decrements the source emitter's `alive_count` on despawn so the
/// spawn cap stays accurate.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn tick_particles(
    mut commands: Commands,
    time: Res<Time>,
    gravity: Res<Gravity>,
    spatial: SpatialQuery,
    mut meshes: ResMut<Assets<Mesh>>,
    mut atlas_meshes: ResMut<ParticleAtlasMeshes>,
    cameras: Query<(&GlobalTransform, &Projection), crate::camera::IsWorldCamera>,
    air: Option<Res<FireAir>>,
    mut emitters: Query<&mut EmitterState>,
    emitter_lookup: Query<(&ParticleEmitter, Option<&EmitterMaterialRamp>)>,
    mut particles: Query<(
        Entity,
        &mut Particle,
        &mut Transform,
        // A fire's puffs and embers wear one material from end to end and
        // carry their age in their tag instead (`super::fire`).
        Option<&mut MeshMaterial3d<StandardMaterial>>,
        Option<(&Puff, &mut MeshTag)>,
        &mut Mesh3d,
    )>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    // Where a billboard turns: toward the eye, or - under an orthographic
    // camera, whose lines of sight are parallel (#1603) - back along the
    // view, so every quad faces the screen square.
    let eye = cameras
        .iter()
        .next()
        .map(|(camera, projection)| billboard_eye(camera, projection));

    for (entity, mut particle, mut transform, mut material, mut puff, mut mesh3d) in
        particles.iter_mut()
    {
        particle.age += dt;
        if particle.age >= particle.lifetime {
            // A world being left is swept in the same frame, its sparks with it.
            commands.entity(entity).try_despawn();
            if let Ok(mut state) = emitters.get_mut(particle.emitter) {
                state.alive_count = state.alive_count.saturating_sub(1);
            }
            continue;
        }

        let Ok((emitter, ramp)) = emitter_lookup.get(particle.emitter) else {
            // Source emitter was despawned (room rebuild). Keep
            // integrating the particle's own velocity so it coasts to
            // age-out instead of freezing mid-air - we just can't
            // refresh the size/colour curves or apply emitter-authored
            // forces (gravity_multiplier, drag, acceleration), which
            // lived only on the snapshot. The orientation update at the
            // bottom of the loop does need the `emitter` snapshot so we
            // skip it for orphaned particles, but the existing rotation
            // remains visually fine for a brief residual lifetime.
            transform.translation += particle.velocity * dt;
            continue;
        };

        // Apply forces.
        let accel = emitter.acceleration + emitter.gravity_multiplier * gravity.0;
        particle.velocity += accel * dt;
        // Exponential drag: v *= exp(-drag * dt).
        if emitter.linear_drag > 0.0 {
            let factor = (-emitter.linear_drag * dt).exp();
            particle.velocity *= factor;
        }

        let mut new_pos = transform.translation + particle.velocity * dt;

        if emitter.collide_terrain || emitter.collide_water || emitter.collide_colliders {
            apply_collisions(
                &spatial,
                emitter,
                &mut particle.velocity,
                &mut new_pos,
                transform.translation,
                dt,
            );
        }

        // Smoke goes with the wind, and an ember eddies on its way.
        if let Some((puff, _)) = &puff {
            if puff.drifts {
                new_pos += air
                    .as_deref()
                    .map_or(Vec3::ZERO, |a| a.drift(particle.age, dt));
            } else {
                let push = puff.eddy(particle.age) * dt;
                particle.velocity += push;
            }
        }

        transform.translation = new_pos;

        // Fade size / colour over lifetime. Size is continuous (scale);
        // colour quantises into the emitter's shared ramp buckets and
        // advances by swapping the material *handle* - an asset-id
        // copy, exactly like the atlas-mesh swap below. The ramp can
        // only be absent for one frame between an emitter's first
        // emission and its deferred component insert; the colour swap
        // just waits that frame out.
        let t = (particle.age / particle.lifetime).clamp(0.0, 1.0);
        let size = match &mut puff {
            Some((puff, tag)) => {
                tag.value = puff.tag(t, particle.age);
                puff.scale * lerp_unit(puff.grown(t), emitter.start_size, emitter.end_size)
            }
            None => lerp_unit(t, emitter.start_size, emitter.end_size),
        };
        transform.scale = Vec3::splat(size);

        if let Some(ramp) = ramp
            && let Some(material) = material.as_mut()
        {
            let bucket = ramp.bucket_for(t);
            if bucket != particle.ramp_index {
                particle.ramp_index = bucket;
                material.0 = ramp.handle(bucket).clone();
            }
        }

        // Update the active atlas frame (only meaningful for
        // OverLifetime; the other modes pinned a frame at spawn). When
        // the index advances, swap the Mesh3d handle to the cached
        // mesh for the new cell - the atlas-mesh cache reuses handles
        // across particles so the swap is just an asset-id copy, not
        // a new allocation.
        if let AnimationFrameMode::OverLifetime { .. } = particle.frame_mode
            && let Some((rows, cols)) = particle.atlas_dim
        {
            let new_frame = current_frame_index(
                &particle.frame_mode,
                particle.age,
                particle.frame_index,
                particle.atlas_dim,
            );
            if new_frame != particle.frame_index {
                particle.frame_index = new_frame;
                let handle = atlas_meshes.get_or_create(meshes.as_mut(), rows, cols, new_frame);
                mesh3d.0 = handle;
            }
        }

        // Orient the quad: billboard towards the camera, or a streak along
        // the velocity. If neither is meaningful (no camera in scene, zero
        // velocity), leave the previous orientation.
        let Some(eye) = eye else {
            continue;
        };
        let to_cam = eye.toward(transform.translation);
        // An ember is a streak whatever `billboard` says: that setting is what
        // a client without the flame books draws it by, and to that client a
        // streak was a quad seen edge on.
        let streaks = !emitter.billboard
            || puff.is_some()
                && emitter
                    .fire
                    .as_ref()
                    .is_some_and(|look| look.book == FireBookName::Embers);
        if streaks {
            if let Some((rotation, length)) = streak(particle.velocity, to_cam) {
                transform.rotation = rotation;
                transform.scale.y += length;
            }
        } else if to_cam.length_squared() > 1e-6 {
            transform.look_to(to_cam, Vec3::Y);
        }
    }
}

/// How long the shutter that blurs a flying spark into a streak stays open:
/// its trail is what it covers in this time (s).
const STREAK_SECONDS: f32 = 0.03;

/// How a streak lies: the turn that puts a quad's upright along `velocity`
/// with its face to the eye, `to_cam` away, and how much longer than wide it
/// is drawn (m). `None` for a particle that hardly moves, or flies straight at
/// the eye, which has no streak to show.
fn streak(velocity: Vec3, to_cam: Vec3) -> Option<(Quat, f32)> {
    let along = velocity.try_normalize()?;
    let across = along.cross(to_cam).try_normalize()?;
    let face = across.cross(along);
    // Foreshortening is the camera's work: the trail is as long as it is.
    Some((
        Quat::from_mat3(&Mat3::from_cols(across, along, face)),
        velocity.length() * STREAK_SECONDS,
    ))
}

/// Where a billboard faces (#1603): the eye's position under a perspective
/// camera, or its view direction under an orthographic one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum BillboardEye {
    At(Vec3),
    Along(Vec3),
}

impl BillboardEye {
    /// The way a quad at `at` turns to face the camera.
    fn toward(self, at: Vec3) -> Vec3 {
        match self {
            BillboardEye::At(eye) => eye - at,
            BillboardEye::Along(back) => back,
        }
    }
}

/// The [`BillboardEye`] of a camera standing at `camera` behind `projection`.
fn billboard_eye(camera: &GlobalTransform, projection: &Projection) -> BillboardEye {
    match projection {
        Projection::Orthographic(_) => BillboardEye::Along(camera.back().into()),
        _ => BillboardEye::At(camera.translation()),
    }
}

/// Resolve collisions for a particle stepping from `prev_pos` along
/// `velocity * dt`. Uses a single ray cast (sphere-cast would be more
/// accurate but ray is cheap enough at 512-particle scale and matches
/// the visual fidelity of an unrotated quad). Reflects velocity with
/// `bounce`, scales tangential by `(1 - friction)`, and snaps the
/// particle to the contact point. Honours the three collide_* flags
/// only insofar as the ray hits any matching collider (terrain / water
/// finite surfaces / arbitrary) - we don't currently distinguish them
/// at the avian level, so the flags act as a single "collide vs
/// pure-visual" toggle in v1. Future work can split them when avian
/// gains layer support.
fn apply_collisions(
    spatial: &SpatialQuery,
    emitter: &ParticleEmitter,
    velocity: &mut Vec3,
    new_pos: &mut Vec3,
    prev_pos: Vec3,
    dt: f32,
) {
    let delta = *new_pos - prev_pos;
    let dist = delta.length();
    if dist <= 1e-5 {
        return;
    }
    let dir = delta / dist;
    let Ok(ray_dir) = Dir3::new(dir) else {
        return;
    };
    let filter = SpatialQueryFilter::default();
    if let Some(hit) = spatial.cast_ray(prev_pos, ray_dir, dist, true, &filter) {
        let normal = hit.normal;
        // Reflect: v' = v - (1 + bounce) * (v · n) n
        let vn = velocity.dot(normal);
        let reflected = *velocity - (1.0 + emitter.bounce) * vn * normal;
        // Apply tangential friction.
        let tangential = reflected - reflected.dot(normal) * normal;
        let normal_component = reflected - tangential;
        *velocity = normal_component + tangential * (1.0 - emitter.friction);
        *new_pos = prev_pos + dir * hit.distance;
        // Step away from the surface a hair so the next frame's ray
        // doesn't immediately re-hit and produce a runaway reflection.
        *new_pos += normal * 1e-3;
        // Damp out tangential velocity that's nearly stopped - keeps a
        // dust particle from sliding forever along a slope.
        if velocity.length_squared() < 1e-3 {
            *velocity = Vec3::ZERO;
        }
        let _ = dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A streak lies along its flight and shows its face** - not its edge,
    /// which is what every velocity-aligned particle showed before: seen from
    /// the side it was a line of no width, and seen head on a square.
    #[test]
    fn a_streak_lies_along_its_flight_with_its_face_to_the_eye() {
        for (velocity, to_cam) in [
            (Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 0.0, 5.0)),
            (Vec3::new(3.0, 1.0, -0.5), Vec3::new(-2.0, 4.0, 1.0)),
            (Vec3::new(0.0, -1.0, 0.0), Vec3::new(1.0, 0.2, 0.0)),
        ] {
            let (rotation, length) = streak(velocity, to_cam).expect("a streak");
            assert!(rotation.is_normalized());
            assert!(
                (rotation * Vec3::Y).abs_diff_eq(velocity.normalize(), 1e-5),
                "its long side lies along the flight"
            );
            let face = rotation * Vec3::Z;
            assert!(
                face.dot(to_cam) > 0.0 && face.dot(velocity).abs() < 1e-4,
                "and its face is turned to the eye as far as that allows"
            );
            assert!((length - velocity.length() * STREAK_SECONDS).abs() < 1e-6);
        }
        assert!(streak(Vec3::ZERO, Vec3::Z).is_none(), "nothing moves");
        assert!(streak(Vec3::Z, Vec3::Z).is_none(), "straight at the eye");
    }

    /// Under a perspective camera a billboard turns toward the eye, so two
    /// quads apart turn differently; under an orthographic one (#1603) every
    /// quad turns back along the view, square to the screen.
    #[test]
    fn a_billboard_faces_the_eye_or_along_the_view() {
        let camera = GlobalTransform::from(
            Transform::from_xyz(0.0, 10.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
        );
        let (left, right) = (Vec3::new(-8.0, 0.0, 0.0), Vec3::new(8.0, 0.0, 0.0));

        let eye = billboard_eye(&camera, &Projection::Perspective(default()));
        assert_eq!(eye, BillboardEye::At(camera.translation()));
        assert_ne!(
            eye.toward(left).normalize(),
            eye.toward(right).normalize(),
            "toward the eye, from where each stands"
        );

        let eye = billboard_eye(
            &camera,
            &Projection::Orthographic(OrthographicProjection::default_3d()),
        );
        let back = Vec3::from(camera.back());
        assert_eq!(eye.toward(left), back);
        assert_eq!(eye.toward(right), back);
    }
}

/// World-space particles carry their emitter's render layers (#1748).
///
/// A particle left in world space is spawned unparented, so a layer carried
/// down the emitter's hierarchy never reaches it: from a body hidden in its
/// own first-person camera (#1745) its sparks and trails went on drawing in
/// the camera's face, and from the item preview's stage (#1288) they drew in
/// the world. Mirrored every frame - see [`register_layer_follow`] for when -
/// so a particle spawned this frame and an emitter whose body has just been
/// hidden or shown are right on the frame they happen. Written only where
/// they differ; a particle whose emitter is gone keeps what it has until it
/// ages out.
pub fn follow_emitter_layers(
    mut commands: Commands,
    emitters: Query<Option<&bevy::camera::visibility::RenderLayers>>,
    particles: Query<
        (
            Entity,
            &Particle,
            Option<&bevy::camera::visibility::RenderLayers>,
        ),
        Without<ChildOf>,
    >,
) {
    for (entity, particle, layers) in &particles {
        let Ok(wanted) = emitters.get(particle.emitter) else {
            continue;
        };
        if layers == wanted {
            continue;
        }
        match wanted {
            Some(wanted) => {
                commands.entity(entity).try_insert(wanted.clone());
            }
            None => {
                commands
                    .entity(entity)
                    .try_remove::<bevy::camera::visibility::RenderLayers>();
            }
        }
    }
}

/// Run [`follow_emitter_layers`] in `PostUpdate`, after the layers are
/// carried down the hierarchy and before visibility is decided (#1748).
pub fn register_layer_follow(app: &mut App) {
    app.add_systems(
        PostUpdate,
        follow_emitter_layers
            .after(bevy::app::PropagateSet::<
                bevy::camera::visibility::RenderLayers,
            >::default())
            .before(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
    );
}

#[cfg(test)]
mod layer_follow_tests {
    use super::*;
    use bevy::app::Propagate;
    use bevy::camera::visibility::RenderLayers;

    fn particle(emitter: Entity) -> Particle {
        Particle {
            age: 0.0,
            lifetime: 1.0,
            velocity: Vec3::ZERO,
            emitter,
            atlas_dim: None,
            frame_index: 0,
            frame_mode: AnimationFrameMode::Still,
            ramp_index: 0,
        }
    }

    /// **A world-space particle draws on its emitter's layers** (#1748): a
    /// spark left in world space by an emitter on a body hidden in its own
    /// first-person camera is hidden with it on the frame the body is, a spark
    /// spawned while it is hidden is hidden on its first frame, and both are
    /// drawn again on the frame the body is shown.
    #[test]
    fn a_world_space_particle_draws_on_its_emitters_layers() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        crate::camera::register_render_layer_propagation(&mut app);
        register_layer_follow(&mut app);
        let body = app.world_mut().spawn(Transform::default()).id();
        let emitter = app
            .world_mut()
            .spawn((Transform::default(), ChildOf(body)))
            .id();
        let spark = app
            .world_mut()
            .spawn((Transform::default(), particle(emitter)))
            .id();
        let hidden = RenderLayers::layer(crate::config::camera::FIRST_PERSON_BODY_LAYER);
        app.update();
        assert_eq!(app.world().get::<RenderLayers>(spark), None, "in view");

        app.world_mut()
            .entity_mut(body)
            .insert(Propagate(hidden.clone()));
        app.update();
        assert_eq!(
            app.world().get::<RenderLayers>(spark),
            Some(&hidden),
            "hidden with the body, the same frame"
        );
        let late = app
            .world_mut()
            .spawn((Transform::default(), particle(emitter)))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<RenderLayers>(late),
            Some(&hidden),
            "hidden on its first frame"
        );

        app.world_mut()
            .entity_mut(body)
            .remove::<Propagate<RenderLayers>>();
        app.update();
        for drawn in [spark, late] {
            assert_eq!(app.world().get::<RenderLayers>(drawn), None, "shown again");
        }
    }
}
