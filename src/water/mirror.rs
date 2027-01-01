//! The world in the water (#2161).
//!
//! Level water is a mirror. What stands over it is seen in it as an eye sees
//! it that is as far under the water as one's own is over it, and that is how
//! it is drawn: by a second camera down there ([`MirrorEye`]), before the
//! world's own, into a picture of half its size, with everything that is under
//! the water cut off. The water's shader takes from it what its waves throw at
//! the eye, and the plain sky past its edges.
//!
//! One water is the mirror, the one most is seen of ([`seen_most`]): a second
//! would be the world drawn a third time. The others show the sky alone, as
//! all water does where there is no mirror - in a browser unless it is asked
//! for, on a machine that does not keep up, and with a camera without a
//! vanishing point.
//!
//! The mirror spares what nobody misses in it ([`spare_the_mirror`]): water,
//! grass and rain, what is smaller than a few of its pixels, and the sun's
//! shadows, which would be drawn once more for it ([`no_shadows_in_it`]).

use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{RenderLayers, VisibleEntities};
use bevy::camera::{Hdr, ImageRenderTarget, RenderTarget};
use bevy::core_pipeline::tonemapping::DebandDither;
use bevy::light::Cascades;
use bevy::pbr::DistanceFog;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use super::below::{Below, Murk};
use super::{WaterMaterial, WaterPlane, WaterPlaneIndex, WaterSurfaces};
use crate::camera::IsWorldCamera;
use crate::clouds::CloudLayer;
use crate::crossing::see_through::{Elsewhere, NO_TONEMAPPING};
use crate::detail::Drawn;
use crate::grass::GrassMaterial;
use crate::grass::flowers::FlowerMaterial;
use crate::weather::precipitation::PrecipitationMaterial;

/// The eye under the water.
#[derive(Component)]
pub(crate) struct MirrorEye;

/// The picture's size beside the screen's, and the widest it gets (pixels).
const SHARE: f32 = 0.5;
const WIDEST: f32 = 1280.0;
/// How much wider than the screen the picture is, so that the waves find
/// something past the screen's edge. `water.wesl` holds the same number.
const WIDER: f32 = 1.12;
/// How far under the water's level the world is cut off (m): a wave's trough
/// must not show an edge.
const CUT_UNDER: f32 = 0.12;
/// What is smaller than this, as a share of its distance, is not in it.
const SPARED: f32 = 0.004;
/// How many looks across and down the screen find the water one sees most of,
/// and how far off it still counts (m).
const LOOKS: (u32, u32) = (13, 9);
const FARTHEST: f32 = 900.0;

/// What the mirror shows now.
#[derive(Resource, Default)]
pub(crate) struct Mirror {
    eye: Option<Entity>,
    picture: Handle<Image>,
    size: UVec2,
    /// The water that is the mirror.
    plane: Option<usize>,
}

/// The water most of the screen shows, for an eye at `eye` that looks where
/// `world_from_clip` says: its plane, and its level. None that is tilted, that
/// one is under, or that is hidden.
fn seen_most(surfaces: &WaterSurfaces, eye: Vec3, world_from_clip: Mat4) -> Option<(usize, f32)> {
    let level = |plane: &WaterPlane| {
        let upright = (plane.world_from_local.rotation * Vec3::Y).y > 0.9999;
        let level = plane.world_from_local.translation.y;
        (upright && !plane.withheld && level < eye.y - 0.05).then_some(level)
    };
    let waters: Vec<_> = surfaces
        .planes
        .iter()
        .enumerate()
        .filter_map(|(i, plane)| {
            let into = plane.world_from_local.compute_affine().inverse();
            Some((i, plane, level(plane)?, into))
        })
        .collect();
    if waters.is_empty() {
        return None;
    }
    let mut seen = vec![0_u32; waters.len()];
    for down in 0..LOOKS.1 {
        for across in 0..LOOKS.0 {
            let at = Vec2::new(
                (across as f32 + 0.5) / LOOKS.0 as f32 * 2.0 - 1.0,
                1.0 - (down as f32 + 0.5) / LOOKS.1 as f32 * 2.0,
            );
            let through = world_from_clip.project_point3(at.extend(1.0));
            let way = (through - eye).normalize_or_zero();
            if way.y > -1.0e-4 {
                continue;
            }
            let nearest = waters
                .iter()
                .enumerate()
                .filter_map(|(n, (_, plane, level, into))| {
                    let far = (level - eye.y) / way.y;
                    let hit = eye + way * far;
                    let on = into.transform_point3(hit);
                    let wet = !plane.is_charted()
                        || surfaces.sea.sound(hit.xz()).is_none_or(|s| s.depth > 0.0);
                    (far < FARTHEST
                        && on.x.abs() <= plane.local_half_extents.x
                        && on.z.abs() <= plane.local_half_extents.y
                        && plane.holds(hit.x, hit.z)
                        && wet)
                        .then_some((n, far))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((n, _)) = nearest {
                seen[n] += 1;
            }
        }
    }
    let (most, &count) = seen.iter().enumerate().max_by_key(|&(_, count)| count)?;
    (count > 0).then(|| (waters[most].0, waters[most].2))
}

/// Where the eye under a water at `level` is for one at `eye`, and how it
/// looks: as far under it, its view turned over. An ordinary camera is no
/// mirror, so its picture stands on its head; the shader knows.
fn under(eye: &GlobalTransform, level: f32) -> Transform {
    let over = |v: Vec3| Vec3::new(v.x, -v.y, v.z);
    let at = eye.translation();
    let right = over(*eye.right());
    let up = -over(*eye.up());
    let back = -over(*eye.forward());
    Transform::from_xyz(at.x, 2.0 * level - at.y, at.z)
        .with_rotation(Quat::from_mat3(&Mat3::from_cols(right, up, back)).normalize())
}

/// Its lens: the eye's own, with all that is under `level` cut off.
fn lens(own: &PerspectiveProjection, stands: &Transform, level: f32) -> PerspectiveProjection {
    let up = stands.rotation.inverse() * Vec3::Y;
    PerspectiveProjection {
        fov: 2.0 * ((0.5 * own.fov).tan() * WIDER).atan(),
        near_clip_plane: up.extend(stands.translation.y - (level - CUT_UNDER)),
        ..own.clone()
    }
}

type Seeing = (
    &'static GlobalTransform,
    &'static Projection,
    &'static Camera,
    Option<&'static RenderLayers>,
    Option<Ref<'static, DistanceFog>>,
    Option<Ref<'static, EnvironmentMapLight>>,
    Option<Ref<'static, AmbientLight>>,
);

/// Find the water that is the mirror, hold the eye under it, and tell the
/// water. Once the world's eye is where it is going to be.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn hold_the_mirror(
    mut commands: Commands,
    drawn: Drawn,
    mut mirror: ResMut<Mirror>,
    surfaces: Option<Res<WaterSurfaces>>,
    below: Res<Below>,
    clear: Option<Res<ClearColor>>,
    seeing: Query<Seeing, (IsWorldCamera, Without<MirrorEye>)>,
    mut cameras: Query<&mut Camera, With<MirrorEye>>,
    waters: Query<(&WaterPlaneIndex, &MeshMaterial3d<WaterMaterial>)>,
    materials: Option<ResMut<Assets<WaterMaterial>>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let (Some(surfaces), Some(mut materials), Some(mut images)) = (surfaces, materials, images)
    else {
        return;
    };
    let seen = seeing
        .single()
        .ok()
        .filter(|(.., layers, _, _, _)| layers.is_none_or(|l| *l != RenderLayers::none()))
        .filter(|(_, _, camera, ..)| camera.is_active)
        .filter(|_| drawn.water_mirrors() && !below.is_under())
        .and_then(|(at, lens, camera, _, fog, sky, air)| {
            let Projection::Perspective(own) = lens else {
                return None;
            };
            let world_from_clip = at.to_matrix() * lens.get_clip_from_view().inverse();
            let (plane, level) = seen_most(&surfaces, at.translation(), world_from_clip)?;
            let screen = camera.physical_viewport_size()?.as_vec2();
            let size = screen * SHARE.min(WIDEST / screen.x.max(1.0));
            Some((
                at,
                own,
                plane,
                level,
                size.ceil().as_uvec2().max(UVec2::ONE),
                (fog, sky, air),
            ))
        });
    let plane = seen.as_ref().map(|&(_, _, plane, ..)| plane);
    if let Some((at, own, _, level, size, (fog, sky, air))) = seen {
        if mirror.size != size {
            mirror.picture = images.add(Image::new_target_texture(
                size.x,
                size.y,
                TextureFormat::Rgba16Float,
                None,
            ));
            mirror.size = size;
        }
        let target = RenderTarget::Image(ImageRenderTarget::from(mirror.picture.clone()));
        let stands = under(at, level);
        let lens = Projection::Perspective(lens(own, &stands, level));
        let backdrop = ClearColorConfig::Custom(clear.map_or(Color::BLACK, |clear| clear.0));
        // What the air and the light are is not followed while nothing is
        // mirrored, and it may be another world by now.
        let new = cameras.single().is_ok_and(|camera| !camera.is_active) || mirror.eye.is_none();
        let eye = *mirror.eye.get_or_insert_with(|| {
            commands
                .spawn((
                    MirrorEye,
                    Camera3d::default(),
                    NO_TONEMAPPING,
                    DebandDither::Disabled,
                    crate::camera::direct_draws(),
                    // As the world's camera, so that the two share their
                    // programs.
                    Hdr,
                    if cfg!(webgl2) {
                        Msaa::Off
                    } else {
                        Msaa::Sample4
                    },
                    #[cfg(not(webgl2))]
                    bevy::core_pipeline::prepass::DepthPrepass,
                    Camera {
                        // Before what it is shown in.
                        order: -2,
                        ..default()
                    },
                    Elsewhere,
                ))
                .id()
        });
        let mut eye = commands.entity(eye);
        eye.insert((stands, GlobalTransform::from(stands), lens, target));
        if let Ok(mut camera) = cameras.single_mut() {
            camera.is_active = true;
            camera.clear_color = backdrop;
        }
        // The air and the sky's light are the world's own.
        if let Some(fog) = fog.filter(|fog| new || fog.is_changed()) {
            eye.insert((*fog).clone());
        }
        if let Some(sky) = sky.filter(|sky| new || sky.is_changed()) {
            eye.insert((*sky).clone());
        }
        if let Some(air) = air.filter(|air| new || air.is_changed()) {
            eye.insert((*air).clone());
        }
    } else if let Ok(mut camera) = cameras.single_mut()
        && camera.is_active
    {
        camera.is_active = false;
    }
    mirror.plane = plane;
    for (index, material) in &waters {
        let Some(water) = materials.get(&material.0).map(|m| &m.extension) else {
            continue;
        };
        let shows = plane == Some(index.0);
        let picture = shows.then(|| mirror.picture.clone());
        if water.mirror == picture {
            continue;
        }
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.extension.uniforms.mirror = Vec4::X * f32::from(u8::from(shows));
            material.extension.mirror = picture;
        }
    }
}

/// Take out of the mirror what nobody misses in it.
#[allow(clippy::type_complexity)]
pub(crate) fn spare_the_mirror(
    mut mirrors: Query<(&GlobalTransform, &Camera, &mut VisibleEntities), With<MirrorEye>>,
    spared: Query<
        (),
        Or<(
            With<MeshMaterial3d<WaterMaterial>>,
            With<MeshMaterial3d<GrassMaterial>>,
            With<MeshMaterial3d<FlowerMaterial>>,
            With<MeshMaterial3d<PrecipitationMaterial>>,
            With<Murk>,
        )>,
    >,
    clouds: Query<(), With<CloudLayer>>,
    sizes: Query<(&GlobalTransform, &Aabb)>,
) {
    for (eye, camera, mut seen) in &mut mirrors {
        if !camera.is_active {
            continue;
        }
        let eye = eye.translation();
        for entities in seen.entities.values_mut() {
            entities.retain(|&entity| {
                // The clouds have no size: they are where their shader puts them.
                clouds.contains(entity)
                    || !spared.contains(entity)
                        && sizes.get(entity).is_ok_and(|(at, aabb)| {
                            let middle = at.affine().transform_point3a(aabb.center);
                            let size = at.scale().abs().max_element() * aabb.half_extents.length();
                            size > SPARED * (Vec3::from(middle) - eye).length()
                        })
            });
        }
    }
}

/// The sun throws no shadows in the mirror: they would be drawn once more for
/// it, and the waves break them up.
pub(crate) fn no_shadows_in_it(
    mirrors: Query<Entity, With<MirrorEye>>,
    mut suns: Query<&mut Cascades>,
) {
    for mirror in &mirrors {
        for mut sun in &mut suns {
            if let Some(cascades) = sun.cascades.get_mut(&mirror) {
                cascades.clear();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clouds are seen in the water, though they have no size to go by;
    /// what is small for how far off it is is not (#2164).
    #[test]
    fn the_clouds_stand_in_the_mirror() {
        let mut app = App::new();
        app.add_systems(Update, spare_the_mirror);
        let clouds = app
            .world_mut()
            .spawn((CloudLayer, GlobalTransform::default()))
            .id();
        let pebble = app
            .world_mut()
            .spawn((
                GlobalTransform::from_xyz(900.0, 0.0, 0.0),
                Aabb::from_min_max(Vec3::ZERO, Vec3::splat(0.1)),
            ))
            .id();
        let mut seen = VisibleEntities::default();
        seen.entities
            .insert(std::any::TypeId::of::<Mesh3d>(), vec![clouds, pebble]);
        let eye = app
            .world_mut()
            .spawn((
                MirrorEye,
                Camera::default(),
                GlobalTransform::default(),
                seen,
            ))
            .id();
        app.update();
        let seen = app.world().get::<VisibleEntities>(eye).expect("an eye");
        let left: Vec<_> = seen.entities.values().flatten().copied().collect();
        assert_eq!(left, [clouds]);
    }

    fn sea(level: f32, half: f32) -> WaterPlane {
        WaterPlane {
            world_from_local: Transform::from_xyz(0.0, level, 0.0),
            local_half_extents: Vec2::splat(half),
            flow_strength: 0.0,
            owner: WaterPlane::NO_OWNER,
            cells: None,
            depth: None,
            withheld: false,
        }
    }

    fn own() -> PerspectiveProjection {
        PerspectiveProjection {
            aspect_ratio: 16.0 / 9.0,
            ..default()
        }
    }

    fn clip(lens: &PerspectiveProjection, at: &Transform) -> Mat4 {
        Projection::Perspective(lens.clone()).get_clip_from_view() * at.to_matrix().inverse()
    }

    /// What is seen in the water at a place of the screen stands at the same
    /// place of the picture, turned over and as much nearer the middle as the
    /// picture is wider: what `water.wesl` reckons with.
    #[test]
    fn the_picture_is_the_screen_turned_over() {
        let eye =
            Transform::from_xyz(3.0, 9.0, -4.0).looking_at(Vec3::new(20.0, 3.0, 8.0), Vec3::Y);
        let level = 2.5;
        let stands = under(&GlobalTransform::from(eye), level);
        assert!((stands.translation - Vec3::new(3.0, -4.0, -4.0)).length() < 1.0e-5);
        let (screen, picture) = (
            clip(&own(), &eye),
            clip(&lens(&own(), &stands, level), &stands),
        );
        for thing in [
            Vec3::new(30.0, 6.0, 20.0),
            Vec3::new(18.0, 2.9, 3.0),
            Vec3::new(60.0, 25.0, 30.0),
        ] {
            // It is seen in the water where its mirror image would be.
            let image = Vec3::new(thing.x, 2.0 * level - thing.y, thing.z);
            let on_screen = screen.project_point3(image).xy();
            let in_picture = picture.project_point3(thing).xy();
            let asked = Vec2::new(on_screen.x, -on_screen.y) / WIDER;
            assert!(
                (in_picture - asked).length() < 1.0e-3,
                "{in_picture} {asked}"
            );
        }
    }

    /// What is under the water is cut off, what stands over it is not.
    #[test]
    fn the_world_under_the_water_is_cut_off() {
        let eye = Transform::from_xyz(0.0, 6.0, 0.0).looking_at(Vec3::new(0.0, 1.0, 30.0), Vec3::Y);
        let level = 1.0;
        let stands = under(&GlobalTransform::from(eye), level);
        let picture = clip(&lens(&own(), &stands, level), &stands);
        let depth = |y: f32| picture.project_point3(Vec3::new(0.0, y, 20.0)).z;
        // Bevy's depth runs from 1, the near plane, to 0.
        assert!(
            (0.0..=1.0).contains(&depth(level + 0.1)),
            "{}",
            depth(level + 0.1)
        );
        assert!((0.0..=1.0).contains(&depth(8.0)), "{}", depth(8.0));
        assert!(depth(level - 0.5) > 1.0, "{}", depth(level - 0.5));
    }

    /// The water most is seen of is the mirror; none that is over the eye,
    /// or behind it, or hidden, and none at all with the eye on the sky.
    #[test]
    fn the_water_one_sees_most_of_is_the_mirror() {
        let look = |from: Vec3, to: Vec3, planes: Vec<WaterPlane>| {
            let eye = Transform::from_translation(from).looking_at(to, Vec3::Y);
            let surfaces = WaterSurfaces {
                planes,
                ..default()
            };
            seen_most(&surfaces, from, clip(&own(), &eye).inverse())
        };
        let (from, to) = (Vec3::new(0.0, 8.0, 0.0), Vec3::new(0.0, 0.0, 30.0));
        let pond = WaterPlane {
            world_from_local: Transform::from_xyz(0.0, 4.0, 12.0),
            ..sea(4.0, 5.0)
        };
        let both = vec![pond.clone(), sea(0.0, 500.0)];
        assert_eq!(look(from, to, both), Some((1, 0.0)));
        assert_eq!(look(from, to, vec![sea(9.0, 500.0)]), None);
        assert_eq!(
            look(from, Vec3::new(0.0, 40.0, 30.0), vec![sea(0.0, 500.0)]),
            None
        );
        let hidden = WaterPlane {
            withheld: true,
            ..sea(0.0, 500.0)
        };
        assert_eq!(look(from, to, vec![hidden, pond]), Some((1, 4.0)));
    }

    /// `water.wesl` reckons with the same picture.
    #[test]
    fn the_shader_knows_how_wide_the_picture_is() {
        let src = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/shaders/water.wesl"
        ))
        .expect("water.wesl is a tracked asset");
        let line = format!("const MIRROR_WIDER: f32 = {WIDER};");
        assert!(src.contains(&line), "water.wesl does not say `{line}`");
    }
}
