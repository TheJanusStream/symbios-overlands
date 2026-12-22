//! What the storybook quarter is finished in (#972): one palette for every
//! piece of the kit, so that a street of them reads as one page.
//!
//! The quarter is drawn as a book of tales was drawn about 1900: moon-pale
//! stone, cream with lilac in its joints; small violet and indigo slates;
//! old timber; and gilding on whatever curls. Blossom, wisteria and moss
//! are the growing things' own. Magic glows in two colours and no third,
//! mana teal and amethyst; a window or a lantern is lit by a candle.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignBarkConfig, SovereignMaterialSettings,
    SovereignMossConfig, SovereignPlankConfig, SovereignRockConfig, SovereignShingleConfig,
    SovereignStuccoConfig, SovereignTextureConfig, SovereignThatchConfig,
};

/// Mana, and amethyst: the light of all the quarter's magic.
pub(super) const TEAL: [f32; 3] = [0.02, 0.72, 0.58];
pub(super) const AMETHYST: [f32; 3] = [0.42, 0.10, 0.95];
/// A candle's light, in a window or a lantern.
pub(super) const CANDLE: [f32; 3] = [1.0, 0.50, 0.14];

/// The cream of the stone, and its lilac joints.
const MOONSTONE: [f32; 3] = [0.72, 0.64, 0.57];
const JOINT: [f32; 3] = [0.40, 0.33, 0.42];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Coat {
    /// Moon-pale stone: in blocks, dressed smooth, and the rough stones of a
    /// footing.
    Stone,
    Smooth,
    /// The same stone where a part is too small to show its grain.
    Pale,
    /// Living rock: a menhir, a boulder.
    Rock,
    /// Small slates, violet and indigo, and the same colours in paint for
    /// what is too small to show a slate.
    Violet,
    Indigo,
    VioletPaint,
    IndigoPaint,
    /// Timber in boards this wide, and the same wood where it is too small.
    Timber(f32),
    Wood,
    /// A root's or a bough's own bark.
    Bark,
    Gold,
    OldGold,
    /// The dark behind an opening.
    Dark,
    /// The growing things.
    Moss,
    Leaf,
    Blossom,
    Wisteria,
    /// Magic: a surface that shines, and a crystal that glows from within
    /// but still shows its facets.
    Mana,
    /// Water with mana in it: deep, and only a little of its light.
    Water,
    Violetlight,
    ManaGem,
    AmethystGem,
    /// Candle light: a lantern's glass, which burns at every hour, and a
    /// room behind a window, lit from dusk.
    Candle,
    Room,
    Wax,
    /// A toadstool's red cap, and its cream stem, warts and gills.
    Cap,
    Cream,
    Paper,
    Thatch,
    Rope,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Stone => blocks(MOONSTONE, JOINT),
            Coat::Smooth => render([0.77, 0.69, 0.60], [0.56, 0.47, 0.49]),
            Coat::Pale => finish([0.76, 0.69, 0.63], 0.85, 0.0),
            Coat::Rock => rock(),
            Coat::Violet => slates([0.205, 0.08, 0.37]),
            Coat::Indigo => slates([0.07, 0.10, 0.37]),
            Coat::VioletPaint => finish([0.17, 0.055, 0.33], 0.55, 0.0),
            Coat::IndigoPaint => finish([0.045, 0.065, 0.28], 0.5, 0.0),
            Coat::Timber(width) => timber(width),
            Coat::Wood => finish([0.17, 0.085, 0.045], 0.8, 0.0),
            Coat::Bark => bark(),
            Coat::Gold => finish([1.0, 0.70, 0.24], 0.30, 0.68),
            Coat::OldGold => finish([0.66, 0.37, 0.10], 0.42, 0.7),
            Coat::Dark => finish([0.022, 0.014, 0.034], 0.9, 0.0),
            Coat::Moss => growth([0.055, 0.12, 0.030], [0.25, 0.38, 0.085], 0.9),
            Coat::Leaf => growth([0.030, 0.11, 0.050], [0.15, 0.36, 0.12], 1.3),
            Coat::Blossom => growth([0.72, 0.24, 0.36], [1.0, 0.70, 0.76], 1.3),
            Coat::Wisteria => finish([0.56, 0.40, 0.82], 0.9, 0.0),
            Coat::Water => SovereignMaterialSettings {
                emission_color: Fp3(TEAL),
                emission_strength: Fp(0.35),
                ..finish([0.10, 0.62, 0.60], 0.08, 0.1)
            },
            Coat::Mana => glow(TEAL, 1.6),
            Coat::Violetlight => glow(AMETHYST, 1.6),
            Coat::ManaGem => gem([0.04, 0.70, 0.60], TEAL),
            Coat::AmethystGem => gem([0.46, 0.17, 0.88], AMETHYST),
            Coat::Candle => glow(CANDLE, 1.7),
            Coat::Room => lit_from_dusk(glow(CANDLE, 1.5)),
            Coat::Wax => finish([0.90, 0.80, 0.60], 0.5, 0.0),
            Coat::Cap => finish([0.60, 0.040, 0.045], 0.35, 0.0),
            Coat::Cream => finish([0.84, 0.74, 0.58], 0.7, 0.0),
            Coat::Paper => finish([0.88, 0.78, 0.58], 0.85, 0.0),
            Coat::Thatch => straw([0.62, 0.42, 0.17], 0.55),
            Coat::Rope => straw([0.46, 0.31, 0.13], 1.4),
        }
    }
}

/// A crystal: its own colour, polished, and a little of the light it keeps.
fn gem(color: [f32; 3], light: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3(light),
        emission_strength: Fp(0.09),
        ..finish(color, 0.10, 0.15)
    }
}

/// A crystal's point: clearer than what it grew from.
pub(super) fn paler(mut coat: SovereignMaterialSettings) -> SovereignMaterialSettings {
    coat.base_color.0 = coat.base_color.0.map(|c| c + (1.0 - c) * 0.32);
    coat
}

/// Coloured glass in a window, dark by day and lit from behind at dusk.
pub(super) fn glass(i: usize) -> SovereignMaterialSettings {
    const PANES: [[f32; 3]; 5] = [
        [0.95, 0.42, 0.08],
        [0.62, 0.07, 0.30],
        [0.10, 0.26, 0.80],
        [0.04, 0.50, 0.46],
        [0.40, 0.12, 0.72],
    ];
    let color = PANES[i % PANES.len()];
    SovereignMaterialSettings {
        roughness: Fp(0.15),
        ..lit_from_dusk(glow(color, 1.5))
    }
}

/// Dressed blocks, their joints a softer colour than they are.
pub(super) fn blocks(color: [f32; 3], joint: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.62,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 5,
            cols: 3,
            color_stone: Fp3(color),
            color_mortar: Fp3(joint),
            cell_variance: Fp64(0.16),
            mortar_size: Fp64(0.035),
            chisel_depth: Fp64(0.3),
            bevel: Fp64(0.8),
            normal_strength: Fp(3.5),
            ..Default::default()
        }),
    )
}

/// Plaster or dressed stone, one colour going over into another.
pub(super) fn render(color: [f32; 3], shadow: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.5,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(shadow),
            scale: Fp64(6.0),
            normal_strength: Fp(1.4),
            ..Default::default()
        }),
    )
}

fn rock() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.45,
        SovereignTextureConfig::Rock(SovereignRockConfig {
            color_light: Fp3([0.56, 0.49, 0.48]),
            color_dark: Fp3([0.30, 0.25, 0.33]),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Small scalloped slates, for a hat.
fn slates(color: [f32; 3]) -> SovereignMaterialSettings {
    slates_by(color, 7.0, 0.62)
}

/// Larger slates for a whole roof: one tile of the texture covers five
/// metres, so that its pattern does not show as a pattern.
pub(super) fn roof_slates(color: [f32; 3]) -> SovereignMaterialSettings {
    slates_by(color, 14.0, 0.2)
}

fn slates_by(color: [f32; 3], courses: f64, uv_scale: f32) -> SovereignMaterialSettings {
    textured(
        0.55,
        0.0,
        uv_scale,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(courses),
            shape_profile: Fp64(0.9),
            overlap: Fp64(0.45),
            moss_level: Fp64(0.0),
            color_tile: Fp3(color),
            color_grout: Fp3(tint(color, [0.30, 0.28, 0.42])),
            normal_strength: Fp(5.0),
            ..Default::default()
        }),
    )
}

fn timber(width: f32) -> SovereignMaterialSettings {
    const BROWN: [f32; 3] = [0.24, 0.125, 0.065];
    const BOARDS: f32 = 3.0;
    textured(
        0.8,
        0.0,
        1.0 / (width * BOARDS),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(BOARDS.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.25),
            color_wood_light: Fp3(tint(BROWN, [1.2; 3])),
            color_wood_dark: Fp3(tint(BROWN, [0.5; 3])),
            ..Default::default()
        }),
    )
}

fn bark() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.9,
        SovereignTextureConfig::Bark(SovereignBarkConfig {
            color_light: Fp3([0.42, 0.29, 0.21]),
            color_dark: Fp3([0.11, 0.065, 0.055]),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// A cushion of small growing things - moss, leaves or petals - from its
/// deep colour to its lit one.
fn growth(deep: [f32; 3], lit: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        scale,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            cushion_scale: Fp64(7.0),
            filament_scale: Fp64(22.0),
            color_deep: Fp3(deep),
            color_tip: Fp3(lit),

            dry_patches: Fp64(0.0),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Straw laid in courses, `scale` tiles to a metre.
pub(super) fn straw(color: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        scale,
        SovereignTextureConfig::Thatch(SovereignThatchConfig {
            density: Fp64(14.0),
            layer_count: Fp64(5.0),
            layer_shadow: Fp64(0.55),
            color_straw: Fp3(color),
            color_shadow: Fp3(tint(color, [0.36, 0.32, 0.26])),
            ..Default::default()
        }),
    )
}
