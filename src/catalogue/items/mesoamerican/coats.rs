//! What the painted city is finished in (#972): one palette for every piece
//! of the kit, so that a city of them reads as one.
//!
//! A Mesoamerican city was not bare stone. Lime plaster covered it, and paint
//! covered the plaster: cinnabar red, a sky blue, ochre, and carving picked
//! out in two reds or two blues. On that lie jade, gold and obsidian, and the
//! green of quetzal feathers. Only fire glows, and the eyes of the rain god.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use crate::catalogue::items::util::{finish, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignDryStoneConfig, SovereignLavaConfig,
    SovereignMarbleConfig, SovereignMaterialSettings, SovereignPlankConfig, SovereignStuccoConfig,
    SovereignTextureConfig, SovereignThatchConfig, SovereignTruchetConfig,
};

/// The cream of lime plaster.
const LIME: [f32; 3] = [0.86, 0.74, 0.54];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Lime plaster, and plaster painted red, blue and ochre.
    Lime,
    Red,
    Blue,
    Ochre,
    /// Dressed blocks, and paving.
    Stone,
    Paving,
    /// Scrolls carved all over, two reds or two blues.
    CarvedRed,
    CarvedBlue,
    /// Flat paint, for what is too small to show a texture.
    RedPaint,
    BluePaint,
    OchrePaint,
    LimePaint,
    /// The dark of a doorway.
    Dark,
    Jade,
    Gold,
    OldGold,
    Obsidian,
    /// Feathers: quetzal green, teal and scarlet.
    Green,
    Teal,
    Scarlet,
    Bone,
    /// Timber in boards this wide.
    Timber(f32),
    /// Embers between black crusts.
    Coals,
    /// A roof's palm leaves, and the darker straw that binds them.
    Palm,
    Rope,
    /// The commoners' own: mud plaster, field stone, and two clays.
    Adobe,
    FieldStone,
    Clay,
    PaleClay,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Lime => plaster(LIME, tint(LIME, [0.80, 0.72, 0.62])),
            Coat::Red => plaster([0.56, 0.060, 0.030], [0.34, 0.03, 0.02]),
            Coat::Blue => plaster([0.035, 0.34, 0.42], [0.02, 0.22, 0.30]),
            Coat::Ochre => plaster([0.78, 0.40, 0.07], [0.55, 0.24, 0.04]),
            Coat::Stone => blocks([0.72, 0.60, 0.42]),
            Coat::Paving => paving(),
            Coat::CarvedRed => carved([0.60, 0.075, 0.035], [0.30, 0.026, 0.016]),
            Coat::CarvedBlue => carved([0.05, 0.40, 0.47], [0.014, 0.13, 0.19]),
            Coat::RedPaint => finish([0.52, 0.045, 0.025], 0.7, 0.0),
            Coat::BluePaint => finish([0.03, 0.33, 0.42], 0.7, 0.0),
            Coat::OchrePaint => finish([0.80, 0.40, 0.06], 0.7, 0.0),
            Coat::LimePaint => finish(LIME, 0.7, 0.0),
            Coat::Dark => finish([0.030, 0.020, 0.016], 0.9, 0.0),
            Coat::Jade => jade(),
            Coat::Gold => finish([0.95, 0.60, 0.16], 0.30, 0.80),
            Coat::OldGold => finish([0.62, 0.34, 0.08], 0.38, 0.8),
            Coat::Obsidian => finish([0.022, 0.022, 0.030], 0.12, 0.35),
            Coat::Green => finish([0.015, 0.27, 0.13], 0.38, 0.35),
            Coat::Teal => finish([0.02, 0.24, 0.30], 0.38, 0.35),
            Coat::Scarlet => finish([0.52, 0.035, 0.03], 0.5, 0.0),
            Coat::Bone => finish([0.80, 0.71, 0.54], 0.7, 0.0),
            Coat::Timber(width) => timber(width),
            Coat::Coals => coals(),
            Coat::Palm => straw([0.60, 0.42, 0.17], 0.55),
            Coat::Rope => straw([0.44, 0.30, 0.12], 0.9),
            Coat::Adobe => render([0.60, 0.35, 0.18], [0.42, 0.22, 0.10], MUD),
            Coat::FieldStone => field_stone(),
            Coat::Clay => render([0.50, 0.20, 0.095], [0.34, 0.12, 0.055], POT),
            Coat::PaleClay => render([0.62, 0.33, 0.16], [0.42, 0.20, 0.09], POT),
        }
    }
}

/// How a plastered surface is worked: its roughness, tiles to a metre, bumps
/// to a tile and how deep they lie.
pub(super) type Trowel = [f32; 4];
pub(super) const SMOOTH: Trowel = [0.85, 0.5, 6.0, 1.2];
const MUD: Trowel = [0.95, 0.55, 5.0, 2.4];
const POT: Trowel = [0.8, 1.4, 8.0, 1.0];

/// A plastered, moulded or weathered surface, one colour going over into
/// another.
pub(super) fn render(
    color: [f32; 3],
    shadow: [f32; 3],
    [roughness, scale, bumps, depth]: Trowel,
) -> SovereignMaterialSettings {
    textured(
        roughness,
        0.0,
        scale,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(shadow),
            scale: Fp64(bumps.into()),
            normal_strength: Fp(depth),
            ..Default::default()
        }),
    )
}

fn plaster(color: [f32; 3], shadow: [f32; 3]) -> SovereignMaterialSettings {
    render(color, shadow, SMOOTH)
}

fn blocks(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.55,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 4,
            cols: 3,
            color_stone: Fp3(color),
            color_mortar: Fp3(tint(color, [0.62, 0.56, 0.48])),
            cell_variance: Fp64(0.10),
            mortar_size: Fp64(0.022),
            chisel_depth: Fp64(0.25),
            bevel: Fp64(0.5),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

fn paving() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.5,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 4,
            cols: 4,
            color_stone: Fp3([0.66, 0.55, 0.38]),
            color_mortar: Fp3([0.42, 0.33, 0.22]),
            cell_variance: Fp64(0.07),
            mortar_size: Fp64(0.02),
            chisel_depth: Fp64(0.1),
            bevel: Fp64(0.5),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Scrollwork cut over a whole surface: `relief` stands on `ground`.
fn carved(relief: [f32; 3], ground: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.8,
        0.0,
        1.1,
        SovereignTextureConfig::Truchet(SovereignTruchetConfig {
            scale: Fp64(4.0),
            trace_width: Fp64(0.20),
            trace_relief: Fp64(1.0),
            density: Fp64(1.0),
            color_panel: Fp3(ground),
            color_trace: Fp3(relief),
            color_glow: Fp3([0.0; 3]),
            emissive_intensity: Fp(0.0),
            panel_roughness: Fp(0.8),
            trace_roughness: Fp(0.8),
            trace_metallic: Fp(0.0),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

fn jade() -> SovereignMaterialSettings {
    textured(
        0.22,
        0.05,
        1.2,
        SovereignTextureConfig::Marble(SovereignMarbleConfig {
            color_base: Fp3([0.05, 0.36, 0.22]),
            color_vein: Fp3([0.22, 0.58, 0.40]),
            vein_frequency: Fp64(3.0),
            roughness: Fp64(0.2),
            ..Default::default()
        }),
    )
}

fn timber(width: f32) -> SovereignMaterialSettings {
    const BROWN: [f32; 3] = [0.22, 0.115, 0.055];
    const BOARDS: f32 = 2.0;
    SovereignMaterialSettings {
        base_color: Fp3(BROWN),
        ..textured(
            0.8,
            0.0,
            1.0 / (width * BOARDS),
            SovereignTextureConfig::Plank(SovereignPlankConfig {
                plank_count: Fp64(BOARDS.into()),
                stagger: Fp64(0.0),
                knot_density: Fp64(0.15),
                color_wood_light: Fp3(tint(BROWN, [1.18; 3])),
                color_wood_dark: Fp3(tint(BROWN, [0.62; 3])),
                ..Default::default()
            }),
        )
    }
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

/// Palm leaves or straw laid in courses, `scale` tiles to a metre.
pub(in crate::catalogue::items) fn straw(color: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        scale,
        SovereignTextureConfig::Thatch(SovereignThatchConfig {
            density: Fp64(14.0),
            layer_count: Fp64(5.0),
            layer_shadow: Fp64(0.55),
            color_straw: Fp3(color),
            color_shadow: Fp3(tint(color, [0.36, 0.33, 0.28])),
            ..Default::default()
        }),
    )
}

fn field_stone() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.75,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 5,
            stones_per_course: 5,
            color_stone: Fp3([0.46, 0.39, 0.29]),
            color_stone_alt: Fp3([0.38, 0.30, 0.21]),
            color_gap: Fp3([0.10, 0.075, 0.05]),
            moss_level: Fp64(0.1),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Maize, by turns yellow, white and black.
pub(in crate::catalogue::items) fn maize(i: usize) -> SovereignMaterialSettings {
    const GRAINS: [[f32; 3]; 3] = [[0.86, 0.52, 0.08], [0.80, 0.66, 0.40], [0.30, 0.05, 0.07]];
    finish(GRAINS[i % GRAINS.len()], 0.55, 0.0)
}
