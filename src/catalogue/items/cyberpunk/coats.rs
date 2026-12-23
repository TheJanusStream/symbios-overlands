//! What the night market is finished in (#972): one palette for every piece
//! of the kit, so that a street of them reads as one city.
//!
//! Rose-grey concrete carries it, streaked by years of rain, and panels of
//! petrol-green enamel are the second colour: by day the city is warm stone
//! and wet green, not a black box. Lantern red is the accent, on lacquer,
//! cloth and paper. Dark iron, wet black glass and a little chrome hold the
//! rest together.
//!
//! **The neon** is magenta, cyan and acid yellow, and one warm red always
//! hangs beside them. It is drawn as thin tubes ([`super::tubes`]), so it may
//! burn hotter than a broad face: a lantern or a lit room stays under 2.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::metal::MetalStyle;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{ageing, finish, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBrickConfig, SovereignConcreteConfig, SovereignCorrugatedConfig,
    SovereignGravelConfig, SovereignMaterialSettings, SovereignMetalConfig, SovereignMossConfig,
    SovereignPlankConfig, SovereignTextureConfig, SovereignWeatheringConfig,
};

/// Sunlit concrete with some rose in it, and the enamel beside it.
pub(super) const ROSE: [f32; 3] = [0.56, 0.42, 0.37];
pub(super) const PETROL: [f32; 3] = [0.040, 0.235, 0.225];
pub(super) const MINT: [f32; 3] = [0.40, 0.58, 0.50];
pub(super) const PLUM: [f32; 3] = [0.235, 0.075, 0.165];
pub(super) const IRON: [f32; 3] = [0.050, 0.046, 0.056];

/// The gases in the tubes, and the light of a paper lantern and of a bulb.
pub(super) const MAGENTA: [f32; 3] = [1.0, 0.045, 0.42];
pub(super) const CYAN: [f32; 3] = [0.03, 0.70, 1.0];
pub(super) const ACID: [f32; 3] = [0.72, 1.0, 0.04];
pub(super) const EMBER: [f32; 3] = [1.0, 0.13, 0.025];
pub(super) const WARM: [f32; 3] = [1.0, 0.52, 0.19];

/// How hot a tube of neon burns.
const TUBE: f32 = 3.2;

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Coat {
    /// Concrete with its streaks, and the same where a part is small.
    Rose,
    Stone,
    /// Panels of enamel, upright, and the same on a small part.
    Petrol,
    Enamel,
    Mint,
    Plum,
    /// Painted iron, nearly black; galvanised sheet; chrome.
    Iron,
    Zinc,
    Chrome,
    /// Wet black glass, and the dark behind an opening.
    Black,
    Dark,
    Red,
    Yellow,
    Pink,
    Blue,
    Cream,
    /// Ribbed container steel, by its colour, with this much rust.
    Ribbed([f32; 3], f32),
    Rust,
    Wood,
    Deck,
    Leaf,
    Frond,
    Blossom,
    Rubber,
    Gravel,
    /// Tubes of gas.
    Magenta,
    Cyan,
    Acid,
    /// A paper lantern, a bulb, an ember; a room behind its glass, lit from
    /// dusk.
    Lantern,
    Bulb,
    Room,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Rose => concrete(ROSE),
            Coat::Stone => finish(tint(ROSE, [1.06, 1.04, 1.02]), 0.85, 0.0),
            Coat::Petrol => panels(PETROL),
            Coat::Enamel => finish(PETROL, 0.28, 0.1),
            Coat::Mint => finish(MINT, 0.4, 0.0),
            Coat::Plum => finish(PLUM, 0.45, 0.0),
            Coat::Iron => finish(IRON, 0.5, 0.35),
            Coat::Zinc => finish([0.40, 0.42, 0.43], 0.45, 0.45),
            Coat::Chrome => finish([0.80, 0.83, 0.88], 0.18, 0.75),
            Coat::Black => finish([0.016, 0.020, 0.028], 0.08, 0.2),
            Coat::Dark => finish([0.014, 0.012, 0.016], 0.9, 0.0),
            Coat::Red => finish([0.62, 0.050, 0.030], 0.35, 0.0),
            Coat::Yellow => finish([0.86, 0.56, 0.030], 0.4, 0.0),
            Coat::Pink => finish([0.74, 0.10, 0.30], 0.45, 0.0),
            Coat::Blue => finish([0.050, 0.22, 0.42], 0.45, 0.0),
            Coat::Cream => finish([0.80, 0.70, 0.54], 0.75, 0.0),
            Coat::Ribbed(color, rust) => ribbed(color, rust),
            Coat::Rust => rust(),
            Coat::Wood => finish([0.30, 0.145, 0.065], 0.7, 0.0),
            Coat::Deck => deck(),
            Coat::Leaf => leaves([0.022, 0.095, 0.030], [0.085, 0.235, 0.055]),
            Coat::Frond => finish([0.14, 0.33, 0.06], 0.8, 0.0),
            Coat::Blossom => finish([0.88, 0.30, 0.42], 0.8, 0.0),
            Coat::Rubber => finish([0.022, 0.021, 0.024], 0.85, 0.0),
            Coat::Gravel => gravel(),
            Coat::Magenta => glow(MAGENTA, TUBE),
            Coat::Cyan => glow(CYAN, TUBE),
            Coat::Acid => glow(ACID, TUBE * 0.8),
            Coat::Lantern => glow(EMBER, 1.9),
            Coat::Bulb => glow(WARM, 1.9),
            Coat::Room => lit_from_dusk(glow(WARM, 1.6)),
        }
    }
}

/// Rain down a wall: long dark runs under every joint.
fn rained_on(seed: u32, amount: f32, color: [f32; 3]) -> SovereignWeatheringConfig {
    let mut weather = ageing::stained(seed, amount * 0.7);
    weather.streaks.amount = Fp(amount);
    weather.streaks.color = Fp3(color);
    weather.streaks.density = Fp(0.55);
    weather
}

/// Concrete poured in lifts 0.8 m high.
pub(super) fn concrete(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        1.0 / 3.2,
        SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3(color),
            color_pit: Fp3(tint(color, [0.70, 0.68, 0.70])),
            formwork_lines: Fp64(4.0),
            formwork_depth: Fp64(0.10),
            weathering: rained_on(0x51, 0.75, tint(color, [0.42, 0.40, 0.46])),
            ..Default::default()
        }),
    )
}

/// Enamelled panels 0.8 m wide and 1.6 m high, stacked joint over joint.
pub(super) fn panels(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.55,
        0.1,
        1.0 / 3.2,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(2.0),
            aspect_ratio: Fp64(2.0),
            row_offset: Fp64(0.0),
            cell_variance: Fp64(0.16),
            mortar_size: Fp64(0.022),
            bevel: Fp64(0.3),
            roughness: Fp64(0.5),
            color_brick: Fp3(color),
            color_mortar: Fp3(tint(color, [0.25; 3])),
            weathering: rained_on(0x52, 0.55, tint(color, [0.38, 0.36, 0.40])),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Glazed tiles 0.2 m square on a house front.
pub(super) fn tiles(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.6,
        0.0,
        1.0 / 1.6,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(8.0),
            aspect_ratio: Fp64(1.0),
            row_offset: Fp64(0.0),
            cell_variance: Fp64(0.14),
            mortar_size: Fp64(0.05),
            roughness: Fp64(0.45),
            color_brick: Fp3(color),
            color_mortar: Fp3(tint(color, [0.55, 0.52, 0.56])),
            weathering: rained_on(0x53, 0.55, tint(color, [0.42, 0.38, 0.42])),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Container steel, its ribs 0.2 m apart.
pub(super) fn ribbed(color: [f32; 3], rust: f32) -> SovereignMaterialSettings {
    textured(
        0.75,
        0.25,
        1.0 / 1.6,
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(8.0),
            ridge_depth: Fp64(0.9),
            roughness: Fp64(0.6),
            metallic: Fp(0.25),
            rust_level: Fp64(f64::from(rust) * 0.5),
            color_metal: Fp3(color),
            color_rust: Fp3([0.30, 0.125, 0.055]),
            weathering: ageing::corroded(0x54, rust),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Sheet steel that has stood in the rain for years.
fn rust() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.2,
        0.6,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Brushed,
            roughness: Fp64(0.9),
            metallic: Fp(0.2),
            rust_level: Fp64(0.6),
            color_metal: Fp3([0.36, 0.25, 0.19]),
            color_rust: Fp3([0.36, 0.15, 0.065]),
            weathering: ageing::corroded(0x55, 0.8),
            ..Default::default()
        }),
    )
}

/// Boards of a stall's floor, 0.16 m wide.
fn deck() -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        1.0 / 0.96,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(6.0),
            color_wood_light: Fp3([0.42, 0.25, 0.15]),
            color_wood_dark: Fp3([0.20, 0.105, 0.062]),
            ..Default::default()
        }),
    )
}

/// A roof garden's green.
pub(super) fn leaves(deep: [f32; 3], tip: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.9,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            color_deep: Fp3(deep),
            color_tip: Fp3(tip),
            ..Default::default()
        }),
    )
}

/// The gravel of a flat roof.
fn gravel() -> SovereignMaterialSettings {
    const STONE: [f32; 3] = [0.40, 0.31, 0.28];
    textured(
        0.95,
        0.0,
        0.45,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(26.0),
            color_stone: Fp3(STONE),
            color_dark: Fp3(tint(STONE, [0.6; 3])),
            color_fines: Fp3(tint(STONE, [0.8; 3])),
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}
