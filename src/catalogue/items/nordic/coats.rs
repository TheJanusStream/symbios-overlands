//! What the carved and tarred steading is finished in (#972): one palette
//! for every piece of the kit, so that a steading of them reads as one.
//!
//! The North painted what it carved. The great surfaces are pine, honey
//! where it is new and red-brown where it is tarred; carving stands on them
//! in ochre red, chalk white, black and yellow; gilding is kept for vanes
//! and for the eyes of beasts. Round that lie grey granite, green turf,
//! whale bone, and wool dyed with madder and woad. Only fire glows.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::fabric::WeaveKind;

use crate::catalogue::items::util::{finish, quarter_turn, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignDryStoneConfig, SovereignFabricConfig, SovereignFurConfig,
    SovereignLavaConfig, SovereignLichenConfig, SovereignLogEndConfig, SovereignMaterialSettings,
    SovereignMossConfig, SovereignPlankConfig, SovereignShingleConfig, SovereignTextureConfig,
    SovereignTruchetConfig,
};

/// New pine, pine under tar, and pine tarred many times.
const HONEY: [f32; 3] = [0.64, 0.35, 0.125];
const TARRED: [f32; 3] = [0.285, 0.098, 0.040];
const PITCH: [f32; 3] = [0.115, 0.045, 0.026];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Boards this wide, lying: new pine and tarred.
    Pine(f32),
    Tar(f32),
    /// The same standing upright: a wall's staves.
    Staves(f32),
    TarStaves(f32),
    /// Wood too small to show a grain.
    Honey,
    Tarred,
    Pitch,
    /// Split shingles cut to scales, courses up the V of a surface: red-brown
    /// and honey.
    Scales,
    HoneyScales,
    /// The same with the courses along U, their butts to either side: what a
    /// roof's bowed courses take, one for each slope.
    ScalesTurned(bool),
    HoneyScalesTurned(bool),
    /// Interlace cut all over a board: honey on red, yellow on black.
    Knots,
    DarkKnots,
    /// Paint on carving.
    Red,
    Chalk,
    Black,
    Yellow,
    Blue,
    Gilt,
    Iron,
    Steel,
    /// Grey granite with lichen on it, field stones laid dry, and a boulder
    /// too small for a texture.
    Granite,
    FieldStone,
    Stone,
    /// Grass roofs: the sod, and its blades in two greens.
    Turf,
    Blade,
    BladeLight,
    /// Walls of cut sods.
    Sods,
    /// Birch: its bark, and a sawn end of a log (an alpha card).
    Birch,
    LogEnd,
    /// Wool in madder, woad and undyed, linen, and a sheep's fleece.
    Madder,
    Woad,
    Linen,
    Fleece,
    /// Dried grass in a stack.
    Hay,
    Bone,
    Rope,
    Fish,
    Coals,
    /// The dark of a doorway.
    Dark,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Pine(wide) => boards(HONEY, wide),
            Coat::Tar(wide) => boards(TARRED, wide),
            Coat::Staves(wide) => quarter_turn(boards(HONEY, wide)),
            Coat::TarStaves(wide) => quarter_turn(boards(TARRED, wide)),
            Coat::Honey => finish(HONEY, 0.72, 0.0),
            Coat::Tarred => finish(TARRED, 0.7, 0.0),
            Coat::Pitch => finish(PITCH, 0.65, 0.0),
            Coat::Scales => scales([0.36, 0.135, 0.058]),
            Coat::HoneyScales => scales([0.62, 0.34, 0.13]),
            Coat::ScalesTurned(back) => side_on(scales([0.36, 0.135, 0.058]), back),
            Coat::HoneyScalesTurned(back) => side_on(scales([0.62, 0.34, 0.13]), back),
            Coat::Knots => knots(HONEY, [0.36, 0.035, 0.018]),
            Coat::DarkKnots => knots([0.76, 0.43, 0.075], [0.050, 0.026, 0.020]),
            Coat::Red => finish([0.56, 0.050, 0.022], 0.7, 0.0),
            Coat::Chalk => finish([0.86, 0.79, 0.65], 0.75, 0.0),
            Coat::Black => finish([0.028, 0.022, 0.022], 0.6, 0.0),
            Coat::Yellow => finish([0.90, 0.58, 0.075], 0.65, 0.0),
            Coat::Blue => finish([0.045, 0.17, 0.36], 0.7, 0.0),
            Coat::Gilt => finish([1.0, 0.64, 0.17], 0.28, 0.75),
            Coat::Iron => finish([0.13, 0.13, 0.15], 0.45, 0.5),
            Coat::Steel => finish([0.62, 0.65, 0.70], 0.28, 0.75),
            Coat::Granite => granite(),
            Coat::FieldStone => field_stone(),
            Coat::Stone => finish([0.40, 0.40, 0.40], 0.92, 0.0),
            Coat::Turf => turf(),
            Coat::Blade => finish([0.115, 0.27, 0.040], 0.85, 0.0),
            Coat::BladeLight => finish([0.33, 0.46, 0.085], 0.85, 0.0),
            Coat::Sods => sods(),
            Coat::Birch => birch(),
            Coat::LogEnd => log_end(),
            Coat::Madder => wool([0.56, 0.065, 0.035], [0.42, 0.040, 0.022]),
            Coat::Woad => wool([0.075, 0.22, 0.42], [0.045, 0.15, 0.31]),
            Coat::Linen => wool([0.84, 0.76, 0.60], [0.70, 0.61, 0.46]),
            Coat::Fleece => coat_of_hair(16.0, 0.8, [0.52, 0.45, 0.33], [0.88, 0.82, 0.70]),
            Coat::Hay => coat_of_hair(22.0, 0.15, [0.30, 0.21, 0.06], [0.80, 0.62, 0.24]),
            Coat::Bone => finish([0.86, 0.79, 0.64], 0.55, 0.0),
            Coat::Rope => finish([0.50, 0.35, 0.16], 0.95, 0.0),
            Coat::Fish => finish([0.60, 0.55, 0.42], 0.5, 0.15),
            Coat::Coals => coals(),
            Coat::Dark => finish([0.030, 0.018, 0.013], 0.95, 0.0),
        }
    }
}

/// A street wall's upright boards, painted.
pub(super) fn painted_staves(color: [f32; 3]) -> SovereignMaterialSettings {
    quarter_turn(boards(color, 0.24))
}

/// Boards `wide` metres each in unbroken lengths.
fn boards(color: [f32; 3], wide: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 4.0;
    textured(
        0.8,
        0.0,
        1.0 / (wide * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.14),
            joint_width: Fp64(0.075),
            color_wood_light: Fp3(tint(color, [1.16, 1.18, 1.20])),
            color_wood_dark: Fp3(tint(color, [0.66, 0.60, 0.56])),
            normal_strength: Fp(3.2),
            ..Default::default()
        }),
    )
}

/// A quarter turn one way, or `back` the other.
fn side_on(mat: SovereignMaterialSettings, back: bool) -> SovereignMaterialSettings {
    let mut turned = quarter_turn(mat);
    if back {
        turned.uv_rotation = Fp(-turned.uv_rotation.0);
    }
    turned
}

/// Shingles whose butts are cut round, 0.24 m to a course.
fn scales(color: [f32; 3]) -> SovereignMaterialSettings {
    const COURSES: f32 = 6.0;
    textured(
        0.82,
        0.0,
        1.0 / (0.24 * COURSES),
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(COURSES.into()),
            shape_profile: Fp64(1.0),
            overlap: Fp64(0.35),
            moss_level: Fp64(0.0),
            color_tile: Fp3(color),
            color_grout: Fp3(tint(color, [0.30, 0.26, 0.24])),
            normal_strength: Fp(6.0),
            ..Default::default()
        }),
    )
}

/// Interlace over a whole board: `relief` stands on `ground`.
fn knots(relief: [f32; 3], ground: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.75,
        0.0,
        1.5,
        SovereignTextureConfig::Truchet(SovereignTruchetConfig {
            scale: Fp64(4.0),
            trace_width: Fp64(0.24),
            trace_relief: Fp64(1.0),
            density: Fp64(1.0),
            color_panel: Fp3(ground),
            color_trace: Fp3(relief),
            color_glow: Fp3([0.0; 3]),
            emissive_intensity: Fp(0.0),
            panel_roughness: Fp(0.8),
            trace_roughness: Fp(0.7),
            trace_metallic: Fp(0.0),
            normal_strength: Fp(4.5),
            ..Default::default()
        }),
    )
}

fn granite() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.8,
        SovereignTextureConfig::Lichen(SovereignLichenConfig {
            coverage: Fp64(0.20),
            patch_scale: Fp64(4.0),
            color_rock: Fp3([0.30, 0.305, 0.315]),
            color_lichen_a: Fp3([0.37, 0.38, 0.32]),
            color_lichen_b: Fp3([0.46, 0.37, 0.17]),
            color_rim: Fp3([0.40, 0.40, 0.37]),
            grain_strength: Fp64(0.30),
            relief: Fp64(0.35),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    )
}

fn field_stone() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.65,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 5,
            stones_per_course: 4,
            color_stone: Fp3([0.44, 0.44, 0.44]),
            color_stone_alt: Fp3([0.36, 0.33, 0.29]),
            color_gap: Fp3([0.075, 0.075, 0.060]),
            moss_level: Fp64(0.16),
            normal_strength: Fp(5.0),
            ..Default::default()
        }),
    )
}

fn turf() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.55,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            cushion_scale: Fp64(5.0),
            color_deep: Fp3([0.075, 0.17, 0.028]),
            color_tip: Fp3([0.27, 0.42, 0.075]),
            color_dry: Fp3([0.46, 0.41, 0.13]),
            dry_patches: Fp64(0.22),
            normal_strength: Fp(3.6),
            ..Default::default()
        }),
    )
}

/// Sods laid like bricks, grass between their courses.
fn sods() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.6,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 7,
            stones_per_course: 3,
            irregularity: Fp64(0.35),
            gap_width: Fp64(0.16),
            color_stone: Fp3([0.205, 0.150, 0.070]),
            color_stone_alt: Fp3([0.170, 0.195, 0.060]),
            color_gap: Fp3([0.11, 0.24, 0.035]),
            moss_level: Fp64(0.55),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// White bark with dark scars.
fn birch() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        1.4,
        SovereignTextureConfig::Lichen(SovereignLichenConfig {
            coverage: Fp64(0.26),
            patch_scale: Fp64(7.0),
            color_rock: Fp3([0.66, 0.61, 0.52]),
            color_lichen_a: Fp3([0.17, 0.135, 0.110]),
            color_lichen_b: Fp3([0.30, 0.24, 0.18]),
            color_rim: Fp3([0.44, 0.38, 0.30]),
            grain_strength: Fp64(0.35),
            relief: Fp64(0.25),
            normal_strength: Fp(1.8),
            ..Default::default()
        }),
    )
}

/// **An alpha card, not a surface**: one round slice, its corners masked
/// away. It goes on a flat quad at a log's sawn end, once per card.
fn log_end() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        1.0,
        SovereignTextureConfig::LogEnd(SovereignLogEndConfig {
            color_early: Fp3([0.80, 0.56, 0.29]),
            color_late: Fp3([0.52, 0.30, 0.12]),
            color_bark: Fp3([0.60, 0.55, 0.48]),
            ..Default::default()
        }),
    )
}

fn wool(warp: [f32; 3], weft: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        2.6,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            weave: WeaveKind::Twill,
            thread_count: Fp64(22.0),
            fuzz: Fp64(0.5),
            color_warp: Fp3(warp),
            color_weft: Fp3(weft),
            ..Default::default()
        }),
    )
}

fn coat_of_hair(
    density: f64,
    curl: f64,
    root: [f32; 3],
    tip: [f32; 3],
) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        2.4,
        SovereignTextureConfig::Fur(SovereignFurConfig {
            density: Fp64(density),
            length: Fp64(0.4),
            curl: Fp64(curl),
            color_root: Fp3(root),
            color_tip: Fp3(tip),
            ..Default::default()
        }),
    )
}

/// Embers: molten rock's texture, its own glow map carrying the colour.
fn coals() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3([1.0; 3]),
        emission_strength: Fp(1.0),
        ..textured(
            0.85,
            0.0,
            2.2,
            SovereignTextureConfig::Lava(SovereignLavaConfig {
                plate_scale: Fp64(8.0),
                crack_width: Fp64(0.13),
                glow_falloff: Fp64(1.0),
                color_crust: Fp3([0.028, 0.012, 0.009]),
                color_glow: Fp3([1.0, 0.28, 0.03]),
                emissive_intensity: Fp(2.4),
                ..Default::default()
            }),
        )
    }
}
