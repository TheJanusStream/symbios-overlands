//! Sky light (#1680): the sky lights the world. Every camera marked
//! [`SkyLit`] carries an `EnvironmentMapLight` built from the room's own sky,
//! so a roof takes the sky's colour from above, a wall the horizon's from the
//! side and an eave the ground's from below, and anything glossy reflects the
//! sky - where Bevy's ambient light had been one colour from every direction,
//! and its reflection a flat sheen of that colour.
//!
//! The maps are made on the CPU from [`SkyModel`], the sky `sky.wesl` draws
//! (`sky_common::sky_toward`) without its sun, moon and stars: the
//! directional light already brings the sun, and a disc in the map would
//! count it twice. Below the horizon the model is the ground, the horizon
//! dimmed. WebGL2 has no compute to filter a map on the GPU, and needs none
//! here - the sky is smooth:
//!
//! * the diffuse map is the sky's order-2 spherical harmonics, a couple of
//!   thousand samples, evaluated per texel;
//! * the specular map is the sky itself at 32 texels a face, its mips box
//!   filtered - Bevy reads mip `k` as perceptual roughness `k / (n - 1)`.
//!
//! A whole regeneration is under a millisecond natively, so it follows an
//! editor drag frame by frame.
//!
//! **What stays the room's.** The diffuse map is scaled so an upward face -
//! the ground, a roof, most of what is on screen - is lit as Bevy's ambient
//! light at the room's `ambient_brightness` lit it (Bevy's two paths light a
//! matte surface differently; `config::lighting::sky_light` has the
//! factors), lifted where its shade needs it ([`shade_fill`], #2089): walls
//! and undersides gain their shape. By day the lift has the colour of the
//! light on open ground, so what the sun lights is not paled by it. The
//! specular map is the sky at its colours' own brightness, not the brighter
//! one it is drawn with by day (`crate::sky::sky_gain`): that one would shine
//! on every shaded gloss.
//! A sky-lit camera's own ambient light is turned off (`AmbientLight` on the
//! camera, brightness 0); the global one stays for the item previews, which
//! have no sky.
//!
//! The two maps add two textures (and on WebGPU a sampler) to every lit
//! pipeline. On the WebGL2 build the terrain's goes from 12 of the GLES
//! backend's 16 slots to 14 (measured, #1672 - see
//! `crate::splat::SplatExtension`). The WebGPU build, which also binds the
//! depth prepass and the stains overlay, reaches 16 of WebGPU's minimum 16
//! sampled textures: it drew whole under those limits
//! (`WGPU_SETTINGS_PRIO=webgpu`, 2026-10-16), with nothing to spare.

use std::f32::consts::PI;

use bevy::{
    asset::RenderAssetUsages,
    camera::Exposure,
    light::{AmbientLight, EnvironmentMapLight},
    pbr::FogFalloff,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor,
        TextureViewDimension,
    },
};

use crate::config::lighting::{level, sky_light as cfg};
use crate::drawn_environment::DrawnEnvironment;
use crate::indoors::Inside;
use crate::pds::Environment;

/// Marker for a camera the sky lights. [`update_sky_light`] gives every one
/// the sky's `EnvironmentMapLight` and turns its own ambient light off.
#[derive(Component, Default, Clone, Copy)]
pub struct SkyLit;

/// The two maps every [`SkyLit`] camera shares, rewritten in place when the
/// room's environment changes.
#[derive(Resource)]
pub struct SkyLight {
    diffuse: Handle<Image>,
    specular: Handle<Image>,
}

/// The `EnvironmentMapLight` intensity that shows a map value as it is: the
/// maps are in the sky shader's display units, and Bevy multiplies indirect
/// light by the camera's exposure - Bevy's default, which no camera here
/// overrides.
pub(crate) fn intensity() -> f32 {
    1.0 / Exposure::default().exposure()
}

/// The sky the maps are made of: what `sky_common::sky_toward` draws toward
/// a direction, without the sun's glow, and the ground below the horizon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SkyModel {
    /// The sky overhead, linear RGB.
    zenith: Vec3,
    /// The horizon: the room's atmospheric fog of the sky at the old sky
    /// cuboid's distance, as the sky shader's `fogged` computes it.
    horizon: Vec3,
    /// The haze's optical depth straight up.
    haze: f32,
}

impl SkyModel {
    pub(crate) fn from_environment(env: &Environment) -> Self {
        let sky = crate::sky::sky_uniforms(env);
        let zenith = sky.zenith.truncate();
        let [fr, fg, fb, fa] = env.fog_color.0;
        let fog = Color::srgba(fr, fg, fb, fa).to_linear();
        let [er, eg, eb] = env.fog_extinction.0;
        let [ir, ig, ib] = env.fog_inscattering.0;
        // The room's fog as `apply_environment_state` gives it to the camera,
        // so the coefficients are Bevy's own.
        let (extinction, inscattering) = match FogFalloff::from_visibility_colors(
            env.fog_visibility.0,
            Color::srgb(er, eg, eb),
            Color::srgb(ir, ig, ib),
        ) {
            FogFalloff::Atmospheric {
                extinction,
                inscattering,
            } => (extinction, inscattering),
            _ => (Vec3::ZERO, Vec3::ZERO),
        };
        let distance = sky.look.w;
        // Bevy's `atmospheric_fog` with no sun glow: the body extinguished
        // by `1 - exp(-d * be)`, the fog scattered in by `1 - exp(-d * bi)`,
        // both by the fog colour's alpha.
        let extinguished = Vec3::ONE - (-extinction * distance).exp();
        let scattered = Vec3::ONE - (-inscattering * distance).exp();
        let fog_rgb = Vec3::new(fog.red, fog.green, fog.blue);
        let horizon =
            zenith * (Vec3::ONE - extinguished * fog.alpha) + fog_rgb * scattered * fog.alpha;
        Self {
            zenith,
            horizon: if horizon.is_finite() { horizon } else { zenith },
            haze: sky.look.x,
        }
    }

    /// The radiance toward a unit world direction: the sky above the
    /// horizon, hazed by the air mass as the sky shader hazes it, and below
    /// it the ground, fading from the horizon to its share of it.
    pub(crate) fn radiance(&self, dir: Vec3) -> Vec3 {
        let up = dir.y;
        if up <= 0.0 {
            let ground = self.horizon * cfg::GROUND_SHARE;
            return self
                .horizon
                .lerp(ground, smoothstep(0.0, cfg::GROUND_FADE, -up));
        }
        let air_mass = 1.0 / up.max(1.0 / cfg::MAX_AIR_MASS);
        let haze = 1.0 - (-self.haze * air_mass).exp();
        self.zenith.lerp(self.horizon, haze)
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn luminance(c: Vec3) -> f32 {
    c.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

/// The real order-2 spherical-harmonic basis at a unit direction.
fn sh_basis(d: Vec3) -> [f32; 9] {
    let (x, y, z) = (d.x, d.y, d.z);
    [
        0.282_095,
        0.488_603 * y,
        0.488_603 * z,
        0.488_603 * x,
        1.092_548 * x * y,
        1.092_548 * y * z,
        0.315_392 * (3.0 * z * z - 1.0),
        1.092_548 * x * z,
        0.546_274 * (x * x - y * y),
    ]
}

/// A radiance's order-2 spherical harmonics, from evenly spread directions
/// (a Fibonacci sphere).
fn project_sh(radiance: impl Fn(Vec3) -> Vec3) -> [Vec3; 9] {
    let n = cfg::SH_SAMPLES;
    let golden = PI * (3.0 - 5.0_f32.sqrt());
    let mut coeffs = [Vec3::ZERO; 9];
    for i in 0..n {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
        let r = (1.0 - y * y).max(0.0).sqrt();
        let phi = golden * i as f32;
        let dir = Vec3::new(r * phi.cos(), y, r * phi.sin());
        let light = radiance(dir);
        for (c, b) in coeffs.iter_mut().zip(sh_basis(dir)) {
            *c += light * b;
        }
    }
    coeffs.map(|c| c * (4.0 * PI / n as f32))
}

fn sky_sh(model: &SkyModel) -> [Vec3; 9] {
    project_sh(|dir| model.radiance(dir))
}

/// What a white matte surface facing `normal` sends back under the sky:
/// its irradiance over pi (Ramamoorthi and Hanrahan's cosine convolution
/// of the harmonics), never below zero.
fn diffuse_from_sh(coeffs: &[Vec3; 9], normal: Vec3) -> Vec3 {
    const BAND: [f32; 9] = [
        PI,
        2.0 * PI / 3.0,
        2.0 * PI / 3.0,
        2.0 * PI / 3.0,
        PI / 4.0,
        PI / 4.0,
        PI / 4.0,
        PI / 4.0,
        PI / 4.0,
    ];
    let mut e = Vec3::ZERO;
    for ((c, b), a) in coeffs.iter().zip(sh_basis(normal)).zip(BAND) {
        e += *c * (a * b);
    }
    (e / PI).max(Vec3::ZERO)
}

/// The unit cube-space direction through texel `(i, j)` of face `face`
/// (+X, -X, +Y, -Y, +Z, -Z, the order wgpu stores a cube's layers in).
fn cube_dir(face: usize, i: u32, j: u32, size: u32) -> Vec3 {
    let a = 2.0 * (i as f32 + 0.5) / size as f32 - 1.0;
    let b = 2.0 * (j as f32 + 0.5) / size as f32 - 1.0;
    match face {
        0 => Vec3::new(1.0, -b, -a),
        1 => Vec3::new(-1.0, -b, a),
        2 => Vec3::new(a, 1.0, b),
        3 => Vec3::new(a, -1.0, -b),
        4 => Vec3::new(a, -b, 1.0),
        _ => Vec3::new(-a, -b, -1.0),
    }
    .normalize()
}

/// The world direction a cube texel holds: Bevy samples a cube map with the
/// direction's z negated ("cube maps are left-handed").
fn world_dir(cube: Vec3) -> Vec3 {
    Vec3::new(cube.x, cube.y, -cube.z)
}

fn push_texel(data: &mut Vec<u8>, c: Vec3) {
    for v in [c.x, c.y, c.z, 1.0] {
        data.extend_from_slice(&half::f16::from_f32(v).to_le_bytes());
    }
}

/// A cube image of `size` texels a face and `mips` levels, its data laid
/// out face by face, each face's levels in turn (wgpu's `LayerMajor`).
///
/// Bound for sampling only, no `COPY_DST`: Bevy re-uploads an image whose
/// descriptor did not change by writing into the old texture, and that
/// write (`GpuImage::prepare_asset`, bevy_render 0.19) is mip 0 alone, read
/// as six dense mip-0 layers - it would scramble the specular map's faces
/// and leave its blurrier levels on the first sky. Without the usage Bevy
/// makes a new texture from the whole buffer each time.
fn cube_image(size: u32, mips: u32, data: Vec<u8>) -> Image {
    let mut image = Image::default();
    image.texture_descriptor.size = Extent3d {
        width: size,
        height: size,
        depth_or_array_layers: 6,
    };
    image.texture_descriptor.dimension = TextureDimension::D2;
    image.texture_descriptor.format = TextureFormat::Rgba16Float;
    image.texture_descriptor.mip_level_count = mips;
    image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING;
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.asset_usage = RenderAssetUsages::default();
    image.data = Some(data);
    image
}

/// The diffuse map: the sky's light on a matte surface, per normal, scaled
/// so an upward face is lit as Bevy's ambient light at the room's
/// `ambient_brightness` lit it, its colour drawn toward grey by
/// [`cfg::DIFFUSE_SATURATION`].
pub(crate) fn diffuse_texels(model: &SkyModel, ambient_brightness: f32) -> Vec<Vec3> {
    let coeffs = sky_sh(model);
    let up = luminance(diffuse_from_sh(&coeffs, Vec3::Y));
    let target = sky_on_ground(ambient_brightness);
    // A sky with no light to speak of has no hue to spread either: the
    // room's ambient level falls on every face alike.
    let flat = up < cfg::MIN_UP_LUMINANCE;
    let scale = if flat { 0.0 } else { target / up };
    let size = cfg::DIFFUSE_SIZE;
    let mut texels = Vec::with_capacity((6 * size * size) as usize);
    for face in 0..6 {
        for j in 0..size {
            for i in 0..size {
                let lit = if flat {
                    Vec3::splat(target)
                } else {
                    diffuse_from_sh(&coeffs, world_dir(cube_dir(face, i, j, size))) * scale
                };
                let grey = Vec3::splat(luminance(lit));
                texels.push(grey.lerp(lit, cfg::DIFFUSE_SATURATION));
            }
        }
    }
    texels
}

/// The light level ground takes from the room's sun, in the diffuse map's
/// units: none from the moon or from under the horizon.
fn sun_on_ground(drawn: &DrawnEnvironment) -> Vec3 {
    let env = &drawn.env;
    let [r, g, b] = env.sun_color.0;
    let colour = Color::srgb(r, g, b).to_linear();
    let level = env.sun_illuminance.0.max(0.0)
        * drawn.key_altitude().to_radians().sin().max(0.0)
        * (1.0 - drawn.moonlit())
        * Exposure::default().exposure()
        / (PI * cfg::ENV_MAP_DIFFUSE);
    Vec3::new(colour.red, colour.green, colour.blue) * level
}

/// The light level ground takes from the sky at an ambient level, in the
/// diffuse map's units.
pub(crate) fn sky_on_ground(ambient_brightness: f32) -> f32 {
    ambient_brightness.max(0.0)
        * Exposure::default().exposure()
        * crate::basis::light::BEVY_AMBIENT_DIFFUSE
        / cfg::ENV_MAP_DIFFUSE
}

/// The light on level ground under the open sky as `drawn`, the sky's and the
/// sun's, linear RGB whose luminance is a level as `ambient_brightness`
/// counts it: what a region that is indoors gets a share of
/// (`crate::indoors`).
pub(crate) fn light_outside(drawn: &DrawnEnvironment) -> (Vec3, Vec3) {
    let up = diffuse_from_sh(&sky_sh(&SkyModel::from_environment(&drawn.env)), Vec3::Y);
    let grey = Vec3::splat(luminance(up));
    let hue = if grey.x < cfg::MIN_UP_LUMINANCE {
        Vec3::ONE
    } else {
        grey.lerp(up, cfg::DIFFUSE_SATURATION) / grey.x
    };
    let sky = hue * (drawn.env.ambient_brightness.0.max(0.0) * shade_fill(drawn));
    (sky, sun_on_ground(drawn) / sky_on_ground(1.0))
}

/// The diffuse map of a region that is indoors (#2103).
fn inside_texels(model: &SkyModel, inside: &Inside) -> Vec<Vec3> {
    let coeffs = sky_sh(model);
    let up = luminance(diffuse_from_sh(&coeffs, Vec3::Y));
    let size = cfg::DIFFUSE_SIZE;
    let mut texels = Vec::with_capacity((6 * size * size) as usize);
    for face in 0..6 {
        for j in 0..size {
            for i in 0..size {
                let normal = world_dir(cube_dir(face, i, j, size));
                let sky = if up < cfg::MIN_UP_LUMINANCE {
                    1.0
                } else {
                    luminance(diffuse_from_sh(&coeffs, normal)) / up
                };
                texels.push(inside.on_a_face(normal, sky));
            }
        }
    }
    texels
}

/// How far the sky's light on the land is lifted over the room's own level
/// (#2089), from 1 to [`SHADE_FILL`](level::SHADE_FILL). By day as far as the
/// shade needs: until it has its share of the sunlit ground's light
/// ([`SHADE_SHARE`](level::SHADE_SHARE)) or is light enough on its own
/// ([`SHADE_ENOUGH`](level::SHADE_ENOUGH)), so a room that is there already
/// keeps its shadows as they were. All the way with the sun down, under the
/// moon, and as far as a weather hides the sun: no shadow is there to keep.
pub(crate) fn shade_fill(drawn: &DrawnEnvironment) -> f32 {
    let ambient = drawn.env.ambient_brightness.0.max(1.0e-3);
    let share = level::SHADE_SHARE / (1.0 - level::SHADE_SHARE);
    let beside_the_sun = share * luminance(sun_on_ground(drawn)) / sky_on_ground(ambient);
    let day = beside_the_sun
        .min(level::SHADE_ENOUGH / ambient)
        .clamp(1.0, level::SHADE_FILL);
    let (low, high) = level::SHADE_FULL_DEG;
    let whole = (1.0 - smoothstep(low, high, drawn.key_altitude()))
        .max(drawn.moonlit())
        .max(1.0 - crate::weather::sun_let_through(&drawn.weather))
        .clamp(0.0, 1.0);
    day + (level::SHADE_FILL - day) * whole
}

/// Lift a diffuse map's `texels` by [`shade_fill`], the added light turned
/// from the sky's colour toward that of all the light on open ground
/// ([`SHADE_HUE`](level::SHADE_HUE)).
fn lift(texels: &mut [Vec3], drawn: &DrawnEnvironment) {
    let added = shade_fill(drawn) - 1.0;
    // The +Y face's middle texel faces straight up.
    let size = cfg::DIFFUSE_SIZE as usize;
    let ground = texels[2 * size * size + (size / 2) * size + size / 2] + sun_on_ground(drawn);
    let hue = ground / luminance(ground).max(1.0e-6);
    let (from, to) = level::SHADE_HUE_DEG;
    let share = level::SHADE_HUE
        * smoothstep(from, to, drawn.key_altitude())
        * (1.0 - drawn.moonlit()).clamp(0.0, 1.0);
    for texel in texels {
        *texel += texel.lerp(hue * luminance(*texel), share) * added;
    }
}

/// The specular map's levels, finest first: `radiance`, the sky's, at
/// [`cfg::SPECULAR_SIZE`] texels a face, and each level after the one before
/// it averaged 2 x 2, down to one texel. Indexed `[mip][face][texel]`.
pub(crate) fn specular_levels(radiance: impl Fn(Vec3) -> Vec3) -> Vec<Vec<Vec<Vec3>>> {
    let size = cfg::SPECULAR_SIZE;
    let base: Vec<Vec<Vec3>> = (0..6)
        .map(|face| {
            let mut texels = Vec::with_capacity((size * size) as usize);
            for j in 0..size {
                for i in 0..size {
                    texels.push(radiance(world_dir(cube_dir(face, i, j, size))));
                }
            }
            texels
        })
        .collect();
    let mut levels = vec![base];
    let mut side = size;
    while side > 1 {
        let half = side / 2;
        let next = levels
            .last()
            .expect("the base level is there")
            .iter()
            .map(|face| {
                let mut texels = Vec::with_capacity((half * half) as usize);
                for j in 0..half {
                    for i in 0..half {
                        let at = |x: u32, y: u32| face[(y * side + x) as usize];
                        texels.push(
                            (at(2 * i, 2 * j)
                                + at(2 * i + 1, 2 * j)
                                + at(2 * i, 2 * j + 1)
                                + at(2 * i + 1, 2 * j + 1))
                                * 0.25,
                        );
                    }
                }
                texels
            })
            .collect();
        levels.push(next);
        side = half;
    }
    levels
}

/// The two cube images for a room's environment as it is drawn.
fn sky_images(drawn: &DrawnEnvironment) -> (Image, Image) {
    let model = SkyModel::from_environment(&drawn.env);
    let lit = match &drawn.inside {
        Some(inside) => inside_texels(&model, inside),
        None => {
            let mut lit = diffuse_texels(&model, drawn.env.ambient_brightness.0);
            lift(&mut lit, drawn);
            lit
        }
    };
    let mut diffuse = Vec::new();
    for c in lit {
        push_texel(&mut diffuse, c);
    }
    let levels = specular_levels(|toward| {
        let sky = model.radiance(toward);
        drawn
            .inside
            .map_or(sky, |inside| inside.mirrored(toward, sky))
    });
    let mut specular = Vec::new();
    for face in 0..6 {
        for level in &levels {
            for c in &level[face] {
                push_texel(&mut specular, *c);
            }
        }
    }
    (
        cube_image(cfg::DIFFUSE_SIZE, 1, diffuse),
        cube_image(cfg::SPECULAR_SIZE, levels.len() as u32, specular),
    )
}

/// Startup: the maps for an environment the record has not yet replaced.
pub(crate) fn setup_sky_light(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let (diffuse, specular) = sky_images(&DrawnEnvironment::default());
    commands.insert_resource(SkyLight {
        diffuse: images.add(diffuse),
        specular: images.add(specular),
    });
}

/// What the maps were last made for: the sky, its ambient level with the
/// lift of its shade and the key light's altitude, the sun's light on the
/// ground, and the inside of a region that is indoors.
type BuiltFor = (SkyModel, [f32; 3], Vec3, Option<Inside>);

/// Rewrite the maps when the room's drawn sky, its ambient level or the lift
/// of its shade changes -
/// the drawn environment (`crate::drawn_environment`) follows the record,
/// the editor's preview lane frame by frame through a drag, a turning day's
/// hour (#1677) and a changing weather (#1678) - and give every new
/// [`SkyLit`] camera the sky's light in place of its own ambient.
///
/// Only when they change: the record changes for a moved tree too, and the
/// preview lane fires for a drag on any editor tab, and each rewrite makes
/// two new textures ([`cube_image`] says why).
pub(crate) fn update_sky_light(
    drawn: Option<Res<DrawnEnvironment>>,
    sky_light: Option<Res<SkyLight>>,
    mut images: ResMut<Assets<Image>>,
    cameras: Query<Entity, (With<SkyLit>, Without<EnvironmentMapLight>)>,
    mut commands: Commands,
    mut built: Local<Option<BuiltFor>>,
) {
    let Some(sky_light) = sky_light else {
        return;
    };
    if let Some(drawn) = drawn
        && drawn.is_changed()
    {
        let ambient = drawn.env.ambient_brightness.0;
        // The altitude for the lift's colour, the sun's light for both.
        let wanted = (
            SkyModel::from_environment(&drawn.env),
            [ambient, shade_fill(&drawn), drawn.key_altitude()],
            sun_on_ground(&drawn),
            drawn.inside,
        );
        if built.as_ref() == Some(&wanted) {
            return;
        }
        *built = Some(wanted);
        let (diffuse, specular) = sky_images(&drawn);
        if let Some(mut image) = images.get_mut(&sky_light.diffuse) {
            *image = diffuse;
        }
        if let Some(mut image) = images.get_mut(&sky_light.specular) {
            *image = specular;
        }
    }
    for camera in &cameras {
        commands.entity(camera).try_insert((
            EnvironmentMapLight {
                diffuse_map: sky_light.diffuse.clone(),
                specular_map: sky_light.specular.clone(),
                intensity: intensity(),
                ..default()
            },
            AmbientLight {
                brightness: 0.0,
                ..default()
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp, Fp3, Fp4};

    fn approx(a: Vec3, b: Vec3, tol: f32) -> bool {
        (a - b).abs().max_element() <= tol
    }

    /// A sky the same in every direction lights every face with exactly
    /// that sky - the projection and the cosine convolution together.
    #[test]
    fn a_uniform_sky_lights_every_face_alike() {
        let coeffs = project_sh(|_| Vec3::splat(0.4));
        for n in [
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::X,
            Vec3::Z,
            Vec3::new(0.6, 0.8, 0.0),
        ] {
            let lit = diffuse_from_sh(&coeffs, n);
            assert!(approx(lit, Vec3::splat(0.4), 2e-3), "{n}: {lit}");
        }
    }

    /// The sky is lighter above than below, so a roof is lit more than a
    /// wall and a wall more than an eave - the shape the flat ambient light
    /// never gave.
    #[test]
    fn an_upward_face_is_lit_most_and_a_downward_one_least() {
        let env = Environment::default();
        let model = SkyModel::from_environment(&env);
        let coeffs = sky_sh(&model);
        let up = luminance(diffuse_from_sh(&coeffs, Vec3::Y));
        let side = luminance(diffuse_from_sh(&coeffs, Vec3::X));
        let down = luminance(diffuse_from_sh(&coeffs, Vec3::NEG_Y));
        assert!(up > side && side > down && down > 0.0, "{up} {side} {down}");
    }

    /// The room's level is kept where most of the screen is: an upward face
    /// is lit as Bevy's ambient light at `ambient_brightness` lit it - its
    /// level times the exposure, through Bevy's two matte factors.
    #[test]
    fn an_upward_face_keeps_the_rooms_ambient_level() {
        let env = Environment {
            ambient_brightness: Fp(400.0),
            ..Environment::default()
        };
        let model = SkyModel::from_environment(&env);
        let texels = diffuse_texels(&model, 400.0);
        // The +Y face's centre texels face straight up.
        let size = cfg::DIFFUSE_SIZE as usize;
        let up_face = &texels[2 * size * size..3 * size * size];
        let centre = up_face[(size / 2) * size + size / 2];
        let want =
            400.0 * Exposure::default().exposure() * crate::basis::light::BEVY_AMBIENT_DIFFUSE
                / cfg::ENV_MAP_DIFFUSE;
        assert!(
            (luminance(centre) - want).abs() < want * 0.02,
            "{} vs {want}",
            luminance(centre)
        );
    }

    /// A room drawn at an hour of its day, its noon sun 55 degrees up.
    fn at(lux: f32, ambient: f32, hour: f32) -> DrawnEnvironment {
        let env = Environment {
            sun_position: Fp3([0.0, 81.9, 57.4]),
            sun_illuminance: Fp(lux),
            ambient_brightness: Fp(ambient),
            ..Environment::default()
        };
        let at = crate::time_of_day::environment_at(&env, hour);
        DrawnEnvironment {
            env: at.env,
            hour: Some(hour),
            moon: Some(at.moon),
            ..Default::default()
        }
    }

    /// By day the shade is lifted as far as it needs (#2089): not in a room
    /// whose shade is light, beside its sun or on its own, all the way in a
    /// dark one under a strong sun - and in every room at night and as far
    /// as a weather hides the sun.
    #[test]
    fn the_shade_is_lifted_only_where_it_is_dark() {
        assert_eq!(shade_fill(&at(15_000.0, 700.0, 12.0)), 1.0, "light enough");
        assert_eq!(shade_fill(&at(2_000.0, 400.0, 12.0)), 1.0, "a weak sun's");
        assert_eq!(shade_fill(&at(20_000.0, 150.0, 12.0)), level::SHADE_FILL);
        let some = shade_fill(&at(15_000.0, 400.0, 12.0));
        assert!((some - level::SHADE_ENOUGH / 400.0).abs() < 1e-3, "{some}");
        for ambient in [150.0, 400.0, 700.0] {
            let night = shade_fill(&at(15_000.0, ambient, 0.0));
            assert_eq!(night, level::SHADE_FILL, "{ambient}");
        }
        let mut storm = at(15_000.0, 700.0, 12.0);
        storm.weather.overcast = 1.0;
        storm.weather.storm = 1.0;
        storm.env = crate::weather::environment_in(&storm.env, &storm.weather);
        assert!(shade_fill(&storm) > 2.0, "{}", shade_fill(&storm));
    }

    /// The lift passes from the day's to the night's with no jump: from one
    /// minute of the day to the next the shade's light moves by a level or so
    /// of 255 at most, whatever the room, and its colour with it. (Unlifted
    /// it moves by up to 0.018 in a minute of dusk.)
    #[test]
    fn the_shades_light_never_jumps_over_the_day() {
        for (lux, ambient) in [(20_000.0, 150.0), (15_000.0, 400.0), (3_000.0, 700.0)] {
            let up = |minute: u32| {
                let drawn = at(lux, ambient, (minute % 1440) as f32 / 60.0);
                let model = SkyModel::from_environment(&drawn.env);
                let mut texels = diffuse_texels(&model, drawn.env.ambient_brightness.0);
                lift(&mut texels, &drawn);
                let size = cfg::DIFFUSE_SIZE as usize;
                texels[2 * size * size + (size / 2) * size + size / 2]
            };
            let mut last = up(0);
            for minute in 1..=1440 {
                let now = up(minute);
                let moved = (now - last).abs().max_element() / luminance(last);
                assert!(moved < 0.04, "{lux} lux, {ambient}: {minute} min, {moved}");
                last = now;
            }
        }
    }

    /// The lift leaves the colour of sunlit ground nearly as it was: warm
    /// ground stays warm, where a sky-blue lift paled it.
    #[test]
    fn the_lift_does_not_pale_what_the_sun_lights() {
        let mut drawn = at(15_000.0, 260.0, 16.0);
        drawn.env.sky_color = Fp3([0.35, 0.55, 0.9]);
        let model = SkyModel::from_environment(&drawn.env);
        let own = diffuse_texels(&model, drawn.env.ambient_brightness.0);
        let mut lifted = own.clone();
        lift(&mut lifted, &drawn);
        let size = cfg::DIFFUSE_SIZE as usize;
        let up = 2 * size * size + (size / 2) * size + size / 2;
        let sun = sun_on_ground(&drawn);
        let warmth = |light: Vec3| light.x / light.z;
        assert!(shade_fill(&drawn) > 1.3);
        let blue = own[up] * shade_fill(&drawn) + sun;
        assert!(warmth(lifted[up] + sun) > warmth(own[up] + sun) * 0.95);
        assert!(
            warmth(blue) < warmth(own[up] + sun) * 0.85,
            "the test sees it"
        );
    }

    /// The model is the sky shader's: overhead the sky colour hazed by the
    /// optical depth straight up, at the horizon the fogged horizon, and
    /// below it the ground's share.
    #[test]
    fn the_model_is_the_sky_the_shader_draws() {
        let env = Environment {
            sky_color: Fp3([0.3, 0.5, 0.9]),
            fog_color: Fp4([0.6, 0.6, 0.6, 1.0]),
            ..Environment::default()
        };
        let model = SkyModel::from_environment(&env);
        let sky = crate::sky::sky_uniforms(&env);
        let zenith = sky.zenith.truncate();
        let haze = 1.0 - (-sky.look.x).exp();
        assert!(approx(
            model.radiance(Vec3::Y),
            zenith.lerp(model.horizon, haze),
            1e-6
        ));
        assert!(approx(model.radiance(Vec3::X), model.horizon, 1e-6));
        assert!(approx(
            model.radiance(Vec3::NEG_Y),
            model.horizon * cfg::GROUND_SHARE,
            1e-6
        ));
    }

    /// Bevy samples a cube map with z negated: the +Y face holds the sky
    /// overhead, and world +Z sits on the cube's -Z face.
    #[test]
    fn the_cube_faces_hold_the_world_directions_bevy_reads_them_at() {
        let centre = |face| world_dir(cube_dir(face, 0, 0, 1));
        assert!(approx(centre(0), Vec3::X, 1e-6));
        assert!(approx(centre(1), Vec3::NEG_X, 1e-6));
        assert!(approx(centre(2), Vec3::Y, 1e-6));
        assert!(approx(centre(3), Vec3::NEG_Y, 1e-6));
        assert!(approx(centre(4), Vec3::NEG_Z, 1e-6));
        assert!(approx(centre(5), Vec3::Z, 1e-6));
    }

    /// Bevy writes a re-uploaded image with `COPY_DST` into the old texture
    /// at mip 0 only, which scrambles a cube with mips: the maps must not
    /// carry the usage (see [`cube_image`]).
    #[test]
    fn the_maps_are_never_rewritten_in_place() {
        let (diffuse, specular) = sky_images(&DrawnEnvironment::default());
        for image in [&diffuse, &specular] {
            assert!(
                !image
                    .texture_descriptor
                    .usage
                    .contains(TextureUsages::COPY_DST)
            );
            assert!(
                image
                    .texture_descriptor
                    .usage
                    .contains(TextureUsages::TEXTURE_BINDING)
            );
        }
    }

    /// The bytes are laid out as Bevy is told: face by face, each face's
    /// levels in turn - so each face's first texel sits a whole face's mip
    /// chain after the last one's.
    #[test]
    fn each_face_starts_where_layer_major_puts_it() {
        let drawn = DrawnEnvironment::default();
        let (_, specular) = sky_images(&drawn);
        let levels = {
            let model = SkyModel::from_environment(&drawn.env);
            specular_levels(|toward| model.radiance(toward))
        };
        let s = cfg::SPECULAR_SIZE;
        let per_face: usize = (0..levels.len() as u32)
            .map(|m| ((s >> m) * (s >> m)) as usize)
            .sum();
        let data = specular.data.as_ref().expect("the specular map has data");
        for (face, texels) in levels[0].iter().enumerate() {
            let at = face * per_face * 8;
            let red = half::f16::from_le_bytes([data[at], data[at + 1]]).to_f32();
            let want = half::f16::from_f32(texels[0].x).to_f32();
            assert_eq!(red, want, "face {face}");
        }
    }

    /// The images are the sizes Bevy is told they are: six faces, a full
    /// mip chain for the specular map, eight bytes a texel.
    #[test]
    fn the_images_hold_what_their_descriptors_say() {
        let (diffuse, specular) = sky_images(&DrawnEnvironment::default());
        let d = cfg::DIFFUSE_SIZE as usize;
        assert_eq!(diffuse.data.as_ref().map(Vec::len), Some(6 * d * d * 8));
        let s = cfg::SPECULAR_SIZE;
        let mips = s.ilog2() + 1;
        assert_eq!(specular.texture_descriptor.mip_level_count, mips);
        let per_face: u32 = (0..mips).map(|m| (s >> m) * (s >> m)).sum();
        assert_eq!(
            specular.data.as_ref().map(Vec::len),
            Some(6 * per_face as usize * 8)
        );
    }
}
