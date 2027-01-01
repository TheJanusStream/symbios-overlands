//! What an eye under the water sees (#2161).
//!
//! Water swallows light: red within a few metres, and in the end all of it. So
//! for a camera under a surface three things are done: its [`DistanceFog`] is
//! the water's and not the air's ([`Deep`]); a bowl of nothing but its colour
//! ([`Murk`]) stands round it where there is no seeing any further, or the sky
//! and the far land would shine through the sea; and the surface over it is
//! drawn from below, which the water's shader does by itself: a window to the
//! sky straight up, and a mirror of the deep round it. Specks drift in the
//! water and the sun comes in through the waves in shafts ([`Specks`]), and on
//! the ground under it that light lies in a web (`ground_common::sun_web`).

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::camera::WorldCamera;
use crate::crossing::see_through::Elsewhere;
use crate::drawn_environment::DrawnEnvironment;
use crate::player::LocalMovement;
use crate::weather::precipitation::{
    Precipitation, PrecipitationMaterial, PrecipitationUniforms, volume_mesh,
};

use super::{WaterMaterial, WaterPlaneIndex, WaterSurfaces, WaterUniforms};

/// On a camera that is under water.
#[derive(Component, Clone, Copy, Debug)]
pub struct Under;

/// The bowl round an eye under water.
#[derive(Component)]
pub(crate) struct Murk;

/// What drifts in the water round an eye under it: the volume of what falls
/// (`crate::weather::precipitation`) once more, with its quads hung there.
#[derive(Component)]
pub(crate) struct Specks;

/// How many of its quads, and how much brighter than the water they are.
const SPECKS: u32 = 6_000;
const SPECKS_LIT: f32 = 1.5;

/// How much light a metre of the clearest water swallows, and of the murkiest,
/// of the colour it swallows least (1/m).
const CLEAR: f32 = 0.05;
const MURKY: f32 = 0.45;
/// How many times as much of a colour it has none of.
const SWALLOWS: f32 = 3.2;
/// How bright the water is beside the sky's edge, and how much of that a metre
/// of depth takes, as a share of what it takes of a view.
const LIT: f32 = 0.3;
const DIMS: f32 = 0.22;
/// How much fuller the water's colour is from inside than on its surface.
const FULL: f32 = 1.35;
/// How dark it is straight down beside straight ahead.
const DOWN: f32 = 0.35;
/// How much of a view is left where the bowl stands.
const LEFT: f32 = 0.012;

/// The water round an eye: what it makes of a view.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Deep {
    /// What is seen where there is nothing but water, linear.
    color: Vec3,
    /// How much of each colour a metre of it swallows (1/m).
    extinction: Vec3,
}

impl Deep {
    /// Of `water`, `depth` metres under its surface, where the sky's edge has
    /// the brightness `light`.
    fn of(water: &WaterUniforms, light: f32, depth: f32) -> Self {
        let hue = water.deep_color.truncate() * 1.5 + water.shallow_color.truncate() * 0.5;
        let hue = (hue / hue.max_element().max(1.0e-3)).powf(FULL);
        let murky = water.shallow_color.w.clamp(0.0, 1.0);
        let least = CLEAR + (MURKY - CLEAR) * murky * murky;
        let extinction = least * (1.0 + (SWALLOWS - 1.0) * (1.0 - hue));
        let luma = hue.dot(Vec3::new(0.2126, 0.7152, 0.0722)).max(0.05);
        let color = hue * (light * LIT / luma) * (-DIMS * depth * extinction).exp();
        Self { color, extinction }
    }

    /// How far one sees in it at all (m).
    fn sight(&self) -> f32 {
        -LEFT.ln() / self.extinction.min_element().max(1.0e-3)
    }

    fn shown(&self) -> Color {
        Color::linear_rgb(self.color.x, self.color.y, self.color.z)
    }

    fn fog(&self, sun: Color, exponent: f32) -> DistanceFog {
        DistanceFog {
            color: self.shown(),
            directional_light_color: sun,
            directional_light_exponent: exponent,
            falloff: FogFalloff::Atmospheric {
                extinction: self.extinction,
                inscattering: self.extinction,
            },
        }
    }
}

/// The water the world's own eye is in, if it is in any.
#[derive(Resource, Default)]
pub(crate) struct Below(Option<Seen>);

impl Below {
    /// Whether that eye is under water.
    pub(super) fn is_under(&self) -> bool {
        self.0.is_some()
    }
}

#[derive(Clone, Copy)]
struct Seen {
    eye: Vec3,
    /// Where that water's surface is over the eye.
    level: f32,
    deep: Deep,
    /// The way to the sun, in the air.
    sun: Vec3,
}

/// Give every camera under water the water's fog, and one that has come up
/// the air's again. After everything that writes the air's fog and that moves
/// a camera.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn look_from_below(
    mut commands: Commands,
    surfaces: Option<Res<WaterSurfaces>>,
    drawn: Option<Res<DrawnEnvironment>>,
    movement: Option<Res<LocalMovement>>,
    waters: Query<(&WaterPlaneIndex, &MeshMaterial3d<WaterMaterial>)>,
    materials: Option<Res<Assets<WaterMaterial>>>,
    mut below: ResMut<Below>,
    mut cameras: Query<
        (
            Entity,
            &GlobalTransform,
            &mut DistanceFog,
            Has<Under>,
            Has<WorldCamera>,
        ),
        Without<Elsewhere>,
    >,
) {
    let (Some(surfaces), Some(drawn), Some(materials)) = (surfaces, drawn, materials) else {
        return;
    };
    let light = crate::sky::drawn_fog(&drawn.env)
        .truncate()
        .dot(Vec3::new(0.2126, 0.7152, 0.0722));
    below.0 = None;
    for (camera, at, mut fog, was_under, of_world) in &mut cameras {
        let eye = at.translation();
        let over = surfaces.surface_at(eye).filter(|&(plane, level)| {
            // In the storey under a raised pool one is not in the pool: who
            // plays asks for a floor between the two.
            let holds = surfaces.planes[plane].depth.is_none()
                || movement.as_ref().is_none_or(|m| m.camera_submerged);
            eye.y < level && holds
        });
        let water = over.and_then(|(plane, level)| {
            let (_, material) = waters.iter().find(|(index, _)| index.0 == plane)?;
            Some((&materials.get(&material.0)?.extension.uniforms, level))
        });
        let Some((water, level)) = water else {
            if was_under {
                commands.entity(camera).remove::<Under>();
                crate::world_builder::compile::paint_fog(&drawn, &mut fog);
            }
            continue;
        };
        if !was_under {
            commands.entity(camera).insert(Under);
        }
        let deep = Deep::of(water, light, level - eye.y);
        let sun = drawn.env.fog_sun_color.0;
        let sun = Color::srgba(sun[0], sun[1], sun[2], sun[3] * 0.5);
        *fog = deep.fog(sun, 9.0);
        if of_world || below.0.is_none() {
            let sun = water.sun_dir.truncate().normalize_or(Vec3::Y);
            below.0 = Some(Seen {
                eye,
                level,
                deep,
                sun,
            });
        }
    }
}

/// Put the bowl round an eye under water.
pub(crate) fn close_the_deep(
    mut commands: Commands,
    below: Res<Below>,
    mut murk: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial3d<StandardMaterial>,
        ),
        With<Murk>,
    >,
    meshes: Option<ResMut<Assets<Mesh>>>,
    plain: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(mut meshes), Some(mut plain)) = (meshes, plain) else {
        return;
    };
    let Some(Seen {
        eye, level, deep, ..
    }) = below.0
    else {
        for (_, mut shown, _) in &mut murk {
            shown.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let wide = deep.sight();
    let bowl = Transform::from_xyz(eye.x, level, eye.z).with_scale(Vec3::new(
        wide,
        wide.max(2.0 * (level - eye.y)),
        wide,
    ));
    if let Ok((mut at, mut shown, of)) = murk.single_mut() {
        *at = bowl;
        shown.set_if_neq(Visibility::Visible);
        if plain
            .get(&of.0)
            .is_some_and(|m| m.base_color != deep.shown())
            && let Some(mut material) = plain.get_mut(&of.0)
        {
            material.base_color = deep.shown();
        }
        return;
    }
    commands.spawn((
        Murk,
        Mesh3d(meshes.add(bowl_mesh())),
        MeshMaterial3d(plain.add(StandardMaterial {
            base_color: deep.shown(),
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            ..default()
        })),
        bowl,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

/// Hang the water's specks and the light's shafts round an eye under it, and
/// let no rain fall through its surface.
#[allow(clippy::type_complexity)]
pub(crate) fn drift_below(
    mut commands: Commands,
    below: Res<Below>,
    drawn: Option<Res<DrawnEnvironment>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<PrecipitationMaterial>>>,
    falls: Query<&MeshMaterial3d<PrecipitationMaterial>, (With<Precipitation>, Without<Specks>)>,
    mut specks: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial3d<PrecipitationMaterial>,
        ),
        With<Specks>,
    >,
) {
    let (Some(drawn), Some(mut meshes), Some(mut materials)) = (drawn, meshes, materials) else {
        return;
    };
    let under = below.0.map_or(Vec4::ZERO, |seen| {
        // To a hand's breadth: a material is not written for every wave.
        let level = (seen.level * 10.0).round() * 0.1;
        Vec4::new(0.0, level, seen.deep.extinction.min_element(), 1.0)
    });
    let raining = drawn.weather.falls();
    for of in &falls {
        let wrong = materials
            .get(&of.0)
            .is_some_and(|m| m.uniforms.under != under && (raining || under == Vec4::ZERO));
        if wrong && let Some(mut m) = materials.get_mut(&of.0) {
            m.uniforms.under = under;
        }
    }
    let Some(Seen { eye, deep, sun, .. }) = below.0 else {
        for (_, mut shown, _) in &mut specks {
            shown.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let falling = crate::weather::precipitation::uniforms(&drawn.env, &drawn.weather);
    let wanted = PrecipitationUniforms {
        // The way the light runs in the water, bent as it goes in.
        fall: falling.fall.with_x(-sun.x * 0.75).with_y(-sun.z * 0.75),
        light: (deep.color * SPECKS_LIT).extend((2.0 * sun.y).clamp(0.0, 1.0)),
        under: under.with_x(1.0),
    };
    if let Ok((mut at, mut shown, of)) = specks.single_mut() {
        *at = Transform::from_translation(eye);
        shown.set_if_neq(Visibility::Visible);
        if materials.get(&of.0).is_some_and(|m| m.uniforms != wanted)
            && let Some(mut m) = materials.get_mut(&of.0)
        {
            m.uniforms = wanted;
        }
        return;
    }
    commands.spawn((
        Specks,
        Mesh3d(meshes.add(volume_mesh(SPECKS))),
        MeshMaterial3d(materials.add(PrecipitationMaterial {
            uniforms: wanted,
            ..default()
        })),
        Transform::from_translation(eye),
        NoFrustumCulling,
        NotShadowCaster,
    ));
}

/// The lower half of a ball of radius 1, and a little over its rim, so that no
/// wave shows a gap between the two; darker the further down one looks.
fn bowl_mesh() -> Mesh {
    const ROUND: u32 = 32;
    const ROWS: u32 = 10;
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for row in 0..=ROWS {
        let down = (row as f32 / ROWS as f32) * 1.62 - 0.05;
        for turn in 0..ROUND {
            let (s, c) = (std::f32::consts::TAU * turn as f32 / ROUND as f32).sin_cos();
            positions.push([c * down.cos(), -down.sin(), s * down.cos()]);
            // The ground's far end, gone into the fog, must not show on it.
            let steep = ((down.sin() - 0.3) / 0.7).clamp(0.0, 1.0);
            let lit = 1.0 + (DOWN - 1.0) * steep * steep * (3.0 - 2.0 * steep);
            colors.push([lit, lit, lit, 1.0]);
        }
    }
    let normals: Vec<[f32; 3]> = positions.iter().map(|p| p.map(|x| -x)).collect();
    let mut indices = Vec::new();
    for row in 0..ROWS {
        for turn in 0..ROUND {
            let next = (turn + 1) % ROUND;
            let (a, b) = (row * ROUND, (row + 1) * ROUND);
            indices.extend([a + turn, a + next, b + turn, b + turn, a + next, b + next]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn water(shallow: [f32; 4], deep: [f32; 3]) -> WaterUniforms {
        WaterUniforms {
            shallow_color: Vec4::from_array(shallow),
            deep_color: Vec3::from_array(deep).extend(1.0),
            ..default()
        }
    }

    /// Blue water swallows red first; murky water is not seen through as far
    /// as clear; and it is darker the deeper one is.
    #[test]
    fn water_swallows_what_it_has_none_of_and_more_the_murkier_it_is() {
        let clear = water([0.3, 0.6, 0.7, 0.1], [0.02, 0.2, 0.4]);
        let murky = water([0.3, 0.4, 0.2, 0.9], [0.05, 0.1, 0.05]);
        let deep = Deep::of(&clear, 0.6, 1.0);
        assert!(deep.extinction.x > deep.extinction.y && deep.extinction.y > deep.extinction.z);
        assert!(deep.color.z > deep.color.y && deep.color.y > deep.color.x);
        assert!(deep.sight() > 4.0 * Deep::of(&murky, 0.6, 1.0).sight());
        let far_down = Deep::of(&clear, 0.6, 20.0);
        assert!(far_down.color.max_element() < deep.color.max_element());
        assert_eq!(
            Deep::of(&clear, 0.0, 1.0).color,
            Vec3::ZERO,
            "dark at night"
        );
    }

    /// The bowl is closed under the eye and stands a little over the water.
    #[test]
    fn the_bowl_closes_under_the_eye() {
        let mesh = bowl_mesh();
        let at = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("it has positions");
        let highest = at.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let lowest = at.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!(highest > 0.0 && lowest < -0.998, "{highest} {lowest}");
    }
}
