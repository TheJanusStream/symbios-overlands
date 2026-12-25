//! Emitter spawning + the per-frame emission system.

use bevy::ecs::hierarchy::ChildOf;
use bevy::prelude::*;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use crate::pds::{
    AnimationFrameMode, EmitterShape, FireBookName, ParticleParams, SimulationSpace,
    SovereignTextureConfig, TextureAtlas,
};

use super::super::compile::SpawnCtx;
use super::atlas::{ParticleAtlasMeshes, ParticleQuadMesh};
use super::fire::{FireDrawn, FireMaterial, FireQuad, puff_parts};
use super::ramp::{EmitterMaterialRamp, build_emitter_ramp};
use super::{
    EmitterMotionTracker, EmitterState, Particle, ParticleEmitter, ParticleEmitterMarker, lerp_unit,
};

/// Added emission per (m/s) of emitter speed for a motion-coupled emitter.
const SPEED_RATE_GAIN: f32 = 0.18;
/// Cap on the *added* rate multiple from speed, so a fast rig can't blow the
/// particle budget - the effective rate tops out at `1 + SPEED_RATE_CAP` times
/// the authored rate.
const SPEED_RATE_CAP: f32 = 2.0;

/// Effective emission rate for one frame: an emitter that inherits its rig's
/// velocity (`inherit_velocity > 0` - a wake / exhaust / vent) thickens with
/// speed up to [`SPEED_RATE_CAP`]; every other emitter keeps its authored
/// rate exactly. Never dips below the authored rate, so the record-side
/// population is a hard floor, not a target.
fn speed_coupled_rate(base_rate: f32, inherit_velocity: f32, speed: f32) -> f32 {
    if inherit_velocity <= 0.0 {
        return base_rate;
    }
    let boost = (SPEED_RATE_GAIN * speed).clamp(0.0, SPEED_RATE_CAP);
    base_rate * (1.0 + boost)
}

/// Spawn a ParticleSystem emitter entity. The entity carries the
/// parameter snapshot, the deterministic RNG, and the motion tracker;
/// its child particles are spawned per-frame by [`tick_emitter_spawn`].
pub(in super::super) fn spawn_particle_emitter_entity(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    snapshot: ParticleEmitter,
    seed: u64,
    transform: Transform,
) -> Entity {
    // Room/world-builder emitters are room-owned unless we're compiling
    // a guest avatar (whose trail must survive room rebuilds).
    spawn_particle_emitter(
        ctx.commands,
        snapshot,
        seed,
        transform,
        !ctx.avatar_mode,
        ctx.placement_index,
    )
}

/// `Commands`-level emitter spawn - the `SpawnCtx`-free core, callable
/// from any system (e.g. the interaction-framework particle dispatcher,
/// which has `Commands` but no world-builder context). Spawns the
/// parameter snapshot + deterministic RNG + motion tracker; child
/// particles are produced per-frame by [`tick_emitter_spawn`], which
/// also bakes the emitter's [`EmitterMaterialRamp`] on first emission
/// (this function deliberately needs no `Assets` access).
///
/// `tag_room_entity` inserts [`super::super::RoomEntity`] so the
/// compile-pass cleanup sweeps the emitter on a room rebuild - pass
/// `false` for avatar-scoped / transient effect emitters that should
/// instead ride their own retirement (or their parent avatar's despawn).
///
/// `unit_owner` is the owning placement index for room-compiled
/// emitters ([`PlacementUnit::NONE`](super::super::PlacementUnit::NONE)
/// for runtime effect emitters) - it lets the incremental compiler's
/// flat unit sweep retire the emitter on a placement rebuild.
pub fn spawn_particle_emitter(
    commands: &mut Commands,
    snapshot: ParticleEmitter,
    seed: u64,
    transform: Transform,
    tag_room_entity: bool,
    unit_owner: usize,
) -> Entity {
    let rng = ChaCha8Rng::seed_from_u64(seed);

    let mut cmd = commands.spawn((
        snapshot,
        EmitterState {
            age: 0.0,
            cycle_age: 0.0,
            spawn_accumulator: 0.0,
            rng,
            alive_count: 0,
        },
        EmitterMotionTracker::default(),
        ParticleEmitterMarker,
        transform,
        Visibility::default(),
    ));
    if tag_room_entity {
        cmd.insert((
            super::super::RoomEntity,
            super::super::PlacementUnit(unit_owner),
        ));
    }
    cmd.id()
}

/// Translate a [`crate::pds::GeneratorKind::ParticleSystem`] payload
/// into a [`ParticleEmitter`] snapshot. Pulled out so the spawn arm in
/// `compile::spawn_generator` stays a one-liner.
pub(in super::super) fn snapshot_from_record(p: &ParticleParams) -> ParticleEmitter {
    // A procedural sprite bakes locally; it applies only when no legacy
    // fetched `texture` reference is set (that one wins for wire compat).
    // `Referenced` is an asset pointer, not a generator, so it never bakes
    // here. When a sprite drives the texture, its `variant_rows × cols`
    // override the atlas so `RandomFrame` shows one variant per particle.
    let procedural_native = if p.texture.is_none() {
        match &p.procedural_texture {
            SovereignTextureConfig::None
            | SovereignTextureConfig::Unknown
            | SovereignTextureConfig::Referenced { .. } => None,
            other => Some(other.to_texture_config()),
        }
    } else {
        None
    };
    let texture_atlas = if procedural_native.is_some() {
        p.procedural_texture
            .sprite_atlas_dims()
            .map(|(rows, cols)| TextureAtlas { rows, cols })
    } else {
        p.texture_atlas.clone()
    };

    ParticleEmitter {
        shape: p.emitter_shape.clone(),
        rate_per_second: p.rate_per_second.0,
        burst_count: p.burst_count,
        max_particles: p.max_particles,
        looping: p.looping,
        duration: p.duration.0,
        lifetime_min: p.lifetime_min.0,
        lifetime_max: p.lifetime_max.0,
        speed_min: p.speed_min.0,
        speed_max: p.speed_max.0,
        gravity_multiplier: p.gravity_multiplier.0,
        acceleration: Vec3::from_array(p.acceleration.0),
        linear_drag: p.linear_drag.0,
        start_size: p.start_size.0,
        end_size: p.end_size.0,
        start_color: LinearRgba::new(
            p.start_color.0[0],
            p.start_color.0[1],
            p.start_color.0[2],
            p.start_color.0[3],
        ),
        end_color: LinearRgba::new(
            p.end_color.0[0],
            p.end_color.0[1],
            p.end_color.0[2],
            p.end_color.0[3],
        ),
        blend_mode: p.blend_mode.clone(),
        billboard: p.billboard,
        simulation_space: p.simulation_space.clone(),
        inherit_velocity: p.inherit_velocity.0,
        collide_terrain: p.collide_terrain,
        collide_water: p.collide_water,
        collide_colliders: p.collide_colliders,
        bounce: p.bounce.0,
        friction: p.friction.0,
        texture: p.texture.clone(),
        texture_atlas,
        frame_mode: p.frame_mode.clone(),
        texture_filter: p.texture_filter.clone(),
        procedural_texture: procedural_native,
        fire: p.fire.as_deref().cloned(),
    }
}

/// Drive each emitter's particle spawning. Each frame:
/// 1. age the emitter and the per-cycle clock; loop the cycle if
///    `looping`, otherwise stop emitting once `age >= duration`.
/// 2. add `dt * rate` to the spawn accumulator (where `rate` is the authored
///    `rate_per_second`, thickened with speed for a velocity-inheriting
///    motion emitter - see [`speed_coupled_rate`]) and spawn
///    `floor(accumulator)` particles, decrementing.
/// 3. on each cycle boundary fire `burst_count` particles at once.
/// 4. cap at `max_particles` (skip emit when full so we never exceed).
///
/// An emitter held ([`super::EmitterHeld`]: a piece a world's game hides)
/// is passed by, its clock standing.
///
/// The emitter's [`EmitterMaterialRamp`] is baked lazily on the first
/// frame that actually emits: this system is the earliest point with
/// `Assets<StandardMaterial>` access on every emitter code path
/// ([`spawn_particle_emitter`] is deliberately `Commands`-only so the
/// interaction dispatcher can call it). The freshly-built ramp is used
/// directly this frame and inserted on the emitter for every later one.
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
pub fn tick_emitter_spawn(
    mut commands: Commands,
    time: Res<Time>,
    mut std_materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut texture_cache: ResMut<bevy_symbios_texture::TextureCache>,
    mut meshes: ResMut<Assets<Mesh>>,
    quad_mesh: Res<ParticleQuadMesh>,
    fire_quad: Option<Res<FireQuad>>,
    mut atlas_meshes: ResMut<ParticleAtlasMeshes>,
    mut blob_image_cache: ResMut<super::super::image_cache::BlobImageCache>,
    mut emitters: Query<
        (
            Entity,
            &ParticleEmitter,
            &mut EmitterState,
            &EmitterMotionTracker,
            &GlobalTransform,
            Option<&EmitterMaterialRamp>,
            Option<&FireDrawn>,
            Has<super::super::RoomEntity>,
        ),
        Without<super::EmitterHeld>,
    >,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    for (entity, emitter, mut state, tracker, gxform, ramp, fire, room_owned) in emitters.iter_mut()
    {
        // A fire whose flames stand lets nothing go, and one whose book is
        // still on its way waits for it with its clock still.
        let puffs = match (&emitter.fire, fire) {
            (None, _) | (Some(_), Some(FireDrawn::Classic)) => None,
            (Some(look), Some(FireDrawn::Puffs(material))) => {
                Some((material, look.book == FireBookName::Smoke))
            }
            (Some(_), Some(FireDrawn::Flames) | None) => continue,
        };
        let prev_cycle_age = state.cycle_age;
        state.age += dt;
        state.cycle_age += dt;

        // Cycle wrap. For non-looping emitters this is the once-only
        // "fire any remaining bursts after deactivation" guard; the
        // accumulator just stops growing.
        let mut cycle_wrapped = false;
        if state.cycle_age >= emitter.duration {
            if emitter.looping {
                state.cycle_age %= emitter.duration.max(1e-3);
                cycle_wrapped = true;
            } else {
                state.cycle_age = emitter.duration;
            }
        }
        // Initial burst on first activation: fires when cycle_age
        // crossed zero this frame (covers spawn-time + post-loop).
        let initial_burst = prev_cycle_age == 0.0;
        let active = emitter.looping || state.age <= emitter.duration;

        if !active {
            continue;
        }

        // Continuous emission accumulator. Motion-coupled emitters (those that
        // inherit their rig's velocity - a vehicle wake / exhaust / vent)
        // thicken with speed and thin toward their authored rate at rest, so a
        // craft under way throws a fuller plume. Pure record-side rate is
        // untouched (this is a local visual modulation, not a record change).
        let rate = speed_coupled_rate(
            emitter.rate_per_second,
            emitter.inherit_velocity,
            tracker.world_velocity.length(),
        );
        state.spawn_accumulator += dt * rate;
        let mut to_spawn = state.spawn_accumulator.floor() as u32;
        state.spawn_accumulator -= to_spawn as f32;

        if (initial_burst || cycle_wrapped) && emitter.burst_count > 0 {
            to_spawn = to_spawn.saturating_add(emitter.burst_count);
        }

        let budget = emitter.max_particles.saturating_sub(state.alive_count);
        let to_spawn = to_spawn.min(budget);
        if to_spawn == 0 {
            continue;
        }

        if let Some((material, smoke)) = puffs
            && let Some(quad) = fire_quad.as_deref()
        {
            for _ in 0..to_spawn {
                spawn_one_puff(
                    &mut commands,
                    entity,
                    emitter,
                    &mut state,
                    tracker,
                    gxform,
                    (quad, material, smoke),
                    room_owned,
                );
                state.alive_count += 1;
            }
            continue;
        }

        // Resolve the shared material ramp: reuse the baked component,
        // or bake it now (first emission) and pin it on the emitter for
        // subsequent frames. The local clone keeps this frame's spawns
        // working before the deferred insert lands.
        let ramp = match ramp {
            Some(r) => r.clone(),
            None => {
                let built = build_emitter_ramp(
                    &mut commands,
                    &mut std_materials,
                    &mut images,
                    &mut texture_cache,
                    &mut blob_image_cache,
                    emitter,
                );
                // `try_insert` for `wind::attach_wind_materials`' reason
                // (#1410): a record update recompiles the world and the
                // executor's flat sweep despawns every spawned entity -
                // world-space emitters by name - in the same frame this
                // pins the ramp. The two are unordered, and an ordinary
                // `insert` landing on the swept entity aborts the client.
                commands.entity(entity).try_insert(built.clone());
                built
            }
        };

        for _ in 0..to_spawn {
            spawn_one_particle(
                &mut commands,
                entity,
                emitter,
                &mut state,
                tracker,
                gxform,
                &ramp,
                &mut meshes,
                &mut atlas_meshes,
                &quad_mesh,
                room_owned,
            );
            state.alive_count += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_one_particle(
    commands: &mut Commands,
    emitter_entity: Entity,
    emitter: &ParticleEmitter,
    state: &mut EmitterState,
    tracker: &EmitterMotionTracker,
    emitter_gxform: &GlobalTransform,
    ramp: &EmitterMaterialRamp,
    meshes: &mut Assets<Mesh>,
    atlas_meshes: &mut ParticleAtlasMeshes,
    quad_mesh: &ParticleQuadMesh,
    emitter_room_owned: bool,
) {
    let launch = launch(emitter, state, tracker, emitter_gxform);

    // Materials are shared bucket handles from the emitter's ramp -
    // a fresh particle starts at bucket 0 (the start colour). Any
    // texture was registered against the ramp materials when the ramp
    // was baked, so there is nothing per-particle to fetch or patch.
    let material_handle = ramp.handle(0).clone();

    // Atlas state - `(rows, cols)` baked once at spawn from the
    // emitter's snapshot. `RandomFrame` draws an initial frame index
    // here; `Still` and `OverLifetime` start at 0 (OverLifetime
    // recomputes per frame in the tick system).
    let atlas_dim = emitter
        .texture_atlas
        .as_ref()
        .map(|a| (a.rows.max(1), a.cols.max(1)));
    let initial_frame = match emitter.frame_mode {
        AnimationFrameMode::RandomFrame => {
            let total = atlas_dim.map(|(r, c)| r * c).unwrap_or(1).max(1);
            (state.rng.next_u32() % total).min(total.saturating_sub(1))
        }
        _ => 0,
    };

    // Resolve the initial mesh handle: shared `quad_mesh` for the
    // no-atlas / no-texture path, atlas-frame mesh otherwise. Cells
    // get cached so a second particle with the same `(rows, cols,
    // frame)` reuses the existing handle.
    let mesh_handle = match atlas_dim {
        Some((rows, cols)) => atlas_meshes.get_or_create(meshes, rows, cols, initial_frame),
        None => quad_mesh.0.clone(),
    };

    let mut transform = Transform::from_translation(launch.at);
    transform.scale = Vec3::splat(emitter.start_size);

    let mut cmd = commands.spawn((
        Mesh3d(mesh_handle),
        MeshMaterial3d(material_handle),
        transform,
        Particle {
            age: 0.0,
            lifetime: launch.lifetime,
            velocity: launch.velocity,
            emitter: emitter_entity,
            atlas_dim,
            frame_index: initial_frame,
            frame_mode: emitter.frame_mode.clone(),
            ramp_index: 0,
        },
    ));

    settle_in(&mut cmd, emitter, emitter_entity, emitter_room_owned);
}

/// Where a new particle starts, how it moves and how long it lasts.
struct Launch {
    at: Vec3,
    velocity: Vec3,
    lifetime: f32,
}

/// Draw a new particle's [`Launch`] from the emitter's shape and ranges.
fn launch(
    emitter: &ParticleEmitter,
    state: &mut EmitterState,
    tracker: &EmitterMotionTracker,
    emitter_gxform: &GlobalTransform,
) -> Launch {
    let (local_pos, mut local_dir) = sample_emitter_shape(&emitter.shape, &mut state.rng);
    if local_dir.length_squared() < 1e-6 {
        local_dir = Vec3::Y;
    }
    let speed = lerp_unit(
        unit_f32(&mut state.rng),
        emitter.speed_min,
        emitter.speed_max,
    );
    let lifetime = lerp_unit(
        unit_f32(&mut state.rng),
        emitter.lifetime_min,
        emitter.lifetime_max,
    );

    let local_velocity = local_dir.normalize_or_zero() * speed;
    let velocity = emitter_gxform.affine().transform_vector3(local_velocity)
        + emitter.inherit_velocity * tracker.world_velocity;
    Launch {
        at: emitter_gxform.affine().transform_point3(local_pos),
        velocity,
        lifetime,
    }
}

/// Let go one puff of smoke or one ember of a fire drawn from the books
/// ([`super::fire`]): the emitter's own particle, launched and retired like
/// any other, on the fires' quad and in the fire's material. `drawn` is that
/// quad, that material, and whether it is smoke.
#[allow(clippy::too_many_arguments)]
fn spawn_one_puff(
    commands: &mut Commands,
    emitter_entity: Entity,
    emitter: &ParticleEmitter,
    state: &mut EmitterState,
    tracker: &EmitterMotionTracker,
    emitter_gxform: &GlobalTransform,
    (quad, material, smoke): (&FireQuad, &Handle<FireMaterial>, bool),
    emitter_room_owned: bool,
) {
    let launch = launch(emitter, state, tracker, emitter_gxform);
    // A local particle is scaled by its emitter already, being its child.
    let scale = match emitter.simulation_space {
        SimulationSpace::Local => 1.0,
        _ => emitter_gxform.scale().max_element(),
    };
    let mut cmd = commands.spawn((
        puff_parts(quad, material, smoke, scale, &mut state.rng),
        Transform::from_translation(launch.at).with_scale(Vec3::splat(emitter.start_size * scale)),
        Particle {
            age: 0.0,
            lifetime: launch.lifetime,
            velocity: launch.velocity,
            emitter: emitter_entity,
            atlas_dim: None,
            frame_index: 0,
            frame_mode: AnimationFrameMode::Still,
            ramp_index: 0,
        },
    ));
    settle_in(&mut cmd, emitter, emitter_entity, emitter_room_owned);
}

/// Put a new particle in the space its emitter simulates in, and in whose
/// clean-up it belongs.
fn settle_in(
    cmd: &mut EntityCommands,
    emitter: &ParticleEmitter,
    emitter_entity: Entity,
    emitter_room_owned: bool,
) {
    match emitter.simulation_space {
        SimulationSpace::Local => {
            // Local space - re-parent under the emitter so the particle
            // moves with subsequent emitter transforms.
            cmd.insert(ChildOf(emitter_entity));
        }
        SimulationSpace::World | SimulationSpace::Unknown => {
            // World space - keep unparented. Tag with RoomEntity only
            // when the source emitter is itself room-owned, so the
            // compile-pass cleanup sweeps room exhaust/dust on rebuilds
            // without also wiping every guest avatar's vehicle trail
            // (which the emitter has skipped RoomEntity for in avatar
            // mode). Avatar-emitter particles ride out their natural
            // lifetime and despawn on age-out.
            if emitter_room_owned {
                cmd.insert(super::super::RoomEntity);
            }
        }
    }
}

/// Sample the emitter shape: returns `(local_position, default_dir)`.
/// The default direction is normalised by the caller, which handles the
/// edge case where the sample produces a zero vector.
fn sample_emitter_shape(shape: &EmitterShape, rng: &mut ChaCha8Rng) -> (Vec3, Vec3) {
    match shape {
        EmitterShape::Point => (Vec3::ZERO, Vec3::Y),
        EmitterShape::Sphere { radius } => {
            let v = sample_unit_sphere(rng) * radius.0;
            // Spawn anywhere inside the sphere; emit radially outward.
            let dir = if v.length_squared() > 1e-6 {
                v.normalize()
            } else {
                Vec3::Y
            };
            (v, dir)
        }
        EmitterShape::Box { half_extents } => {
            let v = Vec3::new(
                unit_signed(rng) * half_extents.0[0],
                unit_signed(rng) * half_extents.0[1],
                unit_signed(rng) * half_extents.0[2],
            );
            (v, Vec3::Y)
        }
        EmitterShape::Cone { half_angle, height } => {
            // Uniform sampling inside the cone volume (apex at origin,
            // axis +Y). Naïve linear sampling - `depth = U * height` and
            // `theta = U * half_angle` - clusters particles at the apex
            // and along the axis: cone volume scales as `depth³` (each
            // cross-section disk's area grows quadratically with depth)
            // and per-direction-cap surface scales as `(1 − cos θ)`, so
            // both axes need inverse-CDF sampling for a uniform fill.
            let depth = unit_f32(rng).cbrt() * height.0;
            let cos_max = half_angle.0.cos();
            let cos_t = 1.0 - unit_f32(rng) * (1.0 - cos_max);
            let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
            let phi = unit_f32(rng) * 2.0 * std::f32::consts::PI;
            let dir = Vec3::new(sin_t * phi.cos(), cos_t, sin_t * phi.sin());
            (dir * depth, dir)
        }
        EmitterShape::Unknown => (Vec3::ZERO, Vec3::Y),
    }
}

fn unit_f32(rng: &mut ChaCha8Rng) -> f32 {
    rng.next_u32() as f32 / u32::MAX as f32
}
fn unit_signed(rng: &mut ChaCha8Rng) -> f32 {
    unit_f32(rng) * 2.0 - 1.0
}
fn sample_unit_sphere(rng: &mut ChaCha8Rng) -> Vec3 {
    // Rejection-sample inside the unit cube; cheap and avoids the bias
    // a sin/cos parametric sample produces for non-unit-radius shapes.
    // The accept rate is π/6 ≈ 52.3%, so 32 attempts drives the
    // fall-through probability to (1 − π/6)³² ≈ 1.5e-10 - effectively
    // unreachable. The previous 8-attempt cap let ~0.26% of all samples
    // hit the `Vec3::ZERO` fallback, which manifested as a permanent
    // dense dot at the centre of every spherical emitter. The fallback
    // now also returns a finite non-origin point so the truly
    // unreachable case can't reintroduce that artefact.
    for _ in 0..32 {
        let v = Vec3::new(unit_signed(rng), unit_signed(rng), unit_signed(rng));
        if v.length_squared() <= 1.0 {
            return v;
        }
    }
    Vec3::new(0.5, 0.0, 0.0)
}

#[cfg(test)]
mod speed_coupling_tests {
    use super::{SPEED_RATE_CAP, speed_coupled_rate};

    #[test]
    fn static_emitter_is_never_speed_coupled() {
        // inherit_velocity == 0 → the authored rate at any speed.
        for speed in [0.0, 5.0, 50.0] {
            assert_eq!(speed_coupled_rate(6.0, 0.0, speed), 6.0);
        }
    }

    #[test]
    fn motion_emitter_floors_at_rest_and_thickens_with_speed() {
        // At rest the effective rate equals the authored rate (a hard floor);
        // moving thickens it, monotonically, up to the cap.
        let base = 6.0;
        assert_eq!(speed_coupled_rate(base, 0.85, 0.0), base);
        let slow = speed_coupled_rate(base, 0.85, 3.0);
        let fast = speed_coupled_rate(base, 0.85, 9.0);
        assert!(slow > base, "should thicken under way");
        assert!(fast > slow, "should thicken monotonically with speed");
        // Capped: even absurd speed can't exceed (1 + CAP)× the authored rate.
        let capped = speed_coupled_rate(base, 0.85, 1_000.0);
        assert!((capped - base * (1.0 + SPEED_RATE_CAP)).abs() < 1e-4);
    }
}

#[cfg(test)]
mod held_tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::*;

    use super::super::{EmitterHeld, EmitterState, ParticleAtlasMeshes, ParticleQuadMesh};
    use super::{snapshot_from_record, spawn_particle_emitter, tick_emitter_spawn};

    /// #2020: an emitter held - one in a piece a world's game hides - is
    /// passed by, its clock standing, while one beside it runs on. Neither
    /// lets particles go (rate and bursts nought), so only the clocks tell.
    #[test]
    fn a_held_emitter_stands_still() {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        world.insert_resource(time);
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<Mesh>>();
        world.insert_resource(bevy_symbios_texture::TextureCache::memory(8));
        world.init_resource::<ParticleQuadMesh>();
        world.init_resource::<ParticleAtlasMeshes>();
        world.init_resource::<super::super::super::image_cache::BlobImageCache>();
        let mut snapshot = snapshot_from_record(&crate::pds::ParticleParams::default());
        snapshot.rate_per_second = 0.0;
        snapshot.burst_count = 0;
        let (held, free) = {
            let mut commands = world.commands();
            let held = spawn_particle_emitter(
                &mut commands,
                snapshot.clone(),
                1,
                Transform::default(),
                false,
                0,
            );
            let free =
                spawn_particle_emitter(&mut commands, snapshot, 2, Transform::default(), false, 0);
            (held, free)
        };
        world.flush();
        world.entity_mut(held).insert(EmitterHeld);
        world
            .run_system_once(tick_emitter_spawn)
            .expect("the tick runs");
        let age = |entity: Entity| world.get::<EmitterState>(entity).expect("an emitter").age;
        assert_eq!(age(held), 0.0, "held: its clock stands");
        assert!(age(free) > 0.0, "free: its clock runs");
    }
}
