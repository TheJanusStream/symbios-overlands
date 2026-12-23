//! What the works is finished in (#972): one palette for every piece of the
//! kit, so that a street of them reads as one town.
//!
//! It is the works that was proud of itself, as the precisionist painters of
//! 1930 saw it. Glazed brick carries it, buff and oxblood, white in the
//! courts; steel is blue-black and holds green glass; silos and stair towers
//! are white. The colours are signals: a pipe is painted by what it carries
//! (yellow gas, blue water, red steam, green oil), and a stripe runs along a
//! wall at eye level. The poor pieces have rust, and birches.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::encaustic::EncausticPattern;
use bevy_symbios_texture::metal::MetalStyle;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{ageing, finish, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBrickConfig, SovereignConcreteConfig, SovereignCorrugatedConfig,
    SovereignEncausticConfig, SovereignGravelConfig, SovereignLichenConfig,
    SovereignMaterialSettings, SovereignMetalConfig, SovereignMossConfig, SovereignPaversConfig,
    SovereignPlankConfig, SovereignRoofTileConfig, SovereignTextureConfig,
};

/// Sodium light: a works at night, and the rooms behind its panes.
pub(super) const SODIUM: [f32; 3] = [1.0, 0.50, 0.13];
/// Metal from the furnace.
pub(super) const HOT: [f32; 3] = [1.0, 0.33, 0.045];

/// The glazed bricks.
pub(super) const BUFF: [f32; 3] = [0.74, 0.50, 0.225];
pub(super) const OXBLOOD: [f32; 3] = [0.40, 0.085, 0.050];
pub(super) const MILK: [f32; 3] = [0.80, 0.78, 0.68];
pub(super) const PLUM: [f32; 3] = [0.205, 0.095, 0.105];

/// The four paints of the pipes, and the steel they hang on.
pub(super) const YELLOW: [f32; 3] = [0.92, 0.50, 0.020];
pub(super) const BLUE: [f32; 3] = [0.045, 0.215, 0.50];
pub(super) const RED: [f32; 3] = [0.62, 0.060, 0.030];
pub(super) const GREEN: [f32; 3] = [0.035, 0.30, 0.17];
pub(super) const STEEL: [f32; 3] = [0.040, 0.062, 0.085];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Coat {
    /// Glazed brick laid flat: buff, oxblood, milk white, plum.
    Buff,
    Oxblood,
    Milk,
    Plum,
    /// Buff and oxblood tiles set on their corners: a panel under a window.
    Diaper,
    /// Paint: the pipes' four colours, white, and the blue-black of steel.
    Yellow,
    Blue,
    Red,
    Green,
    White,
    Steel,
    /// Sheet steel in ribs this wide, painted this colour.
    Ribbed([f32; 3], f32),
    /// Sheet zinc in standing seams, for a roof.
    Zinc,
    /// Steel that hands and oil keep bright, and copper pipe.
    Bright,
    Copper,
    /// Cast stone where a part is small; poured concrete with its boards;
    /// a yard's setts.
    Stone,
    Concrete,
    Setts,
    /// Green glass by day, and the dark behind an opening.
    Pane,
    Dark,
    /// Glass bricks, and a room behind its panes: lit from dusk.
    GlassBrick,
    Room,
    /// A lamp that burns at every hour, and metal from the furnace.
    Lamp,
    Hot,
    /// A lamp that burns from dusk.
    NightLamp,
    /// Rusted plate, and rusted sheet in ribs this wide.
    Rust,
    RustRibbed(f32),
    /// Deal boards this wide, and planed wood where it is small.
    Deal(f32),
    Wood,
    /// Birch bark, a hedge, and tall grass.
    Birch,
    Leaf,
    Grass,
    /// The birch's leaves in autumn: two yellows, and what is green still.
    Gold,
    Amber,
    Fresh,
    Tile,
    Rubber,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Buff => brickwork(BUFF),
            Coat::Oxblood => brickwork(OXBLOOD),
            Coat::Milk => brickwork(MILK),
            Coat::Plum => brickwork(PLUM),
            Coat::Diaper => diaper(BUFF, OXBLOOD, 0.36),
            Coat::Yellow => finish(YELLOW, 0.38, 0.0),
            Coat::Blue => finish(BLUE, 0.38, 0.0),
            Coat::Red => finish(RED, 0.38, 0.0),
            Coat::Green => finish(GREEN, 0.38, 0.0),
            Coat::White => finish([0.86, 0.84, 0.76], 0.42, 0.0),
            Coat::Steel => finish(STEEL, 0.45, 0.4),
            Coat::Ribbed(color, width) => ribbed(color, width),
            Coat::Zinc => seamed([0.36, 0.44, 0.45]),
            Coat::Bright => finish([0.72, 0.76, 0.80], 0.22, 0.75),
            Coat::Copper => finish([0.70, 0.27, 0.11], 0.28, 0.65),
            Coat::Stone => finish([0.74, 0.68, 0.55], 0.75, 0.0),
            Coat::Concrete => concrete_boards([0.58, 0.54, 0.46]),
            Coat::Setts => setts(),
            Coat::Pane => finish(PANE, 0.10, 0.35),
            Coat::Dark => finish([0.020, 0.024, 0.028], 0.9, 0.0),
            Coat::GlassBrick => glass_brick(),
            Coat::Room => lit_from_dusk(glow(SODIUM, 1.5)),
            Coat::Lamp => glow(SODIUM, 1.7),
            Coat::NightLamp => lit_from_dusk(glow(SODIUM, 1.8)),
            Coat::Hot => glow(HOT, 2.3),
            Coat::Rust => rusted(),
            Coat::RustRibbed(width) => rust_ribbed(width),
            Coat::Deal(width) => deal(width),
            Coat::Wood => finish([0.40, 0.215, 0.085], 0.7, 0.0),
            Coat::Birch => birch(),
            Coat::Leaf => leaves([0.075, 0.200, 0.040]),
            Coat::Grass => finish([0.085, 0.190, 0.040], 0.85, 0.0),
            Coat::Gold => finish([0.80, 0.50, 0.035], 0.85, 0.0),
            Coat::Amber => finish([0.60, 0.30, 0.020], 0.85, 0.0),
            Coat::Fresh => finish([0.22, 0.31, 0.050], 0.85, 0.0),
            Coat::Tile => roof_tiles([0.56, 0.155, 0.060]),
            Coat::Rubber => finish([0.020, 0.020, 0.022], 0.9, 0.0),
        }
    }
}

/// The green of a works' panes by day.
pub(super) const PANE: [f32; 3] = [0.105, 0.34, 0.255];

/// Bricks laid flat in a running bond, 0.24 m long with their joint, glazed:
/// smoother than a common brick, but not so smooth that a low sun lights a
/// whole wall like a lamp.
pub(super) fn brickwork(color: [f32; 3]) -> SovereignMaterialSettings {
    const JOINT: [f32; 3] = [0.58, 0.50, 0.38];
    textured(
        0.62,
        0.0,
        1.0 / 0.96,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(12.0),
            aspect_ratio: Fp64(1.0 / 3.0),
            row_offset: Fp64(0.5),
            cell_variance: Fp64(0.11),
            mortar_size: Fp64(0.06),
            color_brick: Fp3(color),
            color_mortar: Fp3(std::array::from_fn(|i| 0.74 * color[i] + 0.26 * JOINT[i])),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

/// Tiles of two colours set on their corners, each this wide.
pub(super) fn diaper(a: [f32; 3], b: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const TILES: f32 = 4.0;
    textured(
        0.5,
        0.0,
        1.0 / (width * TILES),
        SovereignTextureConfig::Encaustic(SovereignEncausticConfig {
            pattern: EncausticPattern::Diamond,
            scale: Fp64(TILES.into()),
            grout_width: Fp64(0.03),
            color_a: Fp3(a),
            color_b: Fp3(b),
            color_grout: Fp3(tint(a, [0.6; 3])),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// Sheet steel in upright ribs, each this wide.
pub(super) fn ribbed(color: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const RIBS: f32 = 8.0;
    textured(
        0.85,
        0.15,
        1.0 / (width * RIBS),
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(RIBS.into()),
            ridge_depth: Fp64(0.8),
            roughness: Fp64(0.55),
            metallic: Fp(0.15),
            rust_level: Fp64(0.0),
            color_metal: Fp3(color),
            color_rust: Fp3(tint(color, [0.8; 3])),
            normal_strength: Fp(3.5),
            ..Default::default()
        }),
    )
}

/// Sheet metal in standing seams 0.6 m apart, down a roof; dull, for a low
/// sun on anything smoother lights every seam of a street.
pub(super) fn seamed(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.15,
        1.0 / 3.6,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::StandingSeam,
            seam_count: Fp64(6.0),
            seam_sharpness: Fp64(3.0),
            roughness: Fp64(0.85),
            metallic: Fp(0.15),
            rust_level: Fp64(0.12),
            color_metal: Fp3(color),
            color_rust: Fp3(tint(color, [0.75, 0.75, 0.72])),
            normal_strength: Fp(2.5),
            ..Default::default()
        }),
    )
}

/// Poured concrete with the marks of its boards.
pub(super) fn concrete_boards(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        0.42,
        SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3(color),
            color_pit: Fp3(tint(color, [0.7; 3])),
            formwork_lines: Fp64(3.0),
            formwork_depth: Fp64(0.06),
            ..Default::default()
        }),
    )
}

/// The setts of a yard, 0.2 m, warm and pale.
fn setts() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.62,
        SovereignTextureConfig::Pavers(SovereignPaversConfig {
            scale: Fp64(8.0),
            grout_width: Fp64(0.06),
            cell_variance: Fp64(0.16),
            color_stone: Fp3([0.44, 0.38, 0.30]),
            color_grout: Fp3([0.20, 0.17, 0.13]),
            normal_strength: Fp(2.5),
            ..Default::default()
        }),
    )
}

/// Glass bricks 0.2 m square: pale green by day, lit from behind at night.
fn glass_brick() -> SovereignMaterialSettings {
    const GLOW: [f32; 3] = [1.0, 0.62, 0.20];
    let mut wall = textured(
        0.25,
        0.1,
        1.25,
        SovereignTextureConfig::Pavers(SovereignPaversConfig {
            scale: Fp64(4.0),
            aspect_ratio: Fp64(1.0),
            grout_width: Fp64(0.08),
            cell_variance: Fp64(0.14),
            color_stone: Fp3([0.42, 0.72, 0.58]),
            color_grout: Fp3([0.70, 0.72, 0.62]),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    );
    wall.emission_color = Fp3(GLOW);
    wall.emission_strength = Fp(1.1);
    wall.dusk_to_dawn = true;
    wall
}

/// Slabs of rust, orange and brown.
fn rusted() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.15,
        0.40,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Hammered,
            roughness: Fp64(0.9),
            metallic: Fp(0.15),
            rust_level: Fp64(0.75),
            color_metal: Fp3([0.46, 0.185, 0.070]),
            color_rust: Fp3([0.62, 0.215, 0.050]),
            weathering: ageing::corroded(0x15, 0.7),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

fn rust_ribbed(width: f32) -> SovereignMaterialSettings {
    const RIBS: f32 = 8.0;
    textured(
        0.95,
        0.1,
        1.0 / (width * RIBS),
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(RIBS.into()),
            ridge_depth: Fp64(1.0),
            roughness: Fp64(0.9),
            metallic: Fp(0.1),
            rust_level: Fp64(0.55),
            color_metal: Fp3([0.36, 0.42, 0.36]),
            color_rust: Fp3([0.58, 0.205, 0.055]),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Boards of deal, each this wide, their grain along them.
fn deal(width: f32) -> SovereignMaterialSettings {
    const BOARDS: f32 = 4.0;
    const DEAL: [f32; 3] = [0.56, 0.335, 0.140];
    textured(
        0.85,
        0.0,
        1.0 / (width * BOARDS),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(BOARDS.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.15),
            color_wood_light: Fp3(tint(DEAL, [1.2, 1.18, 1.1])),
            color_wood_dark: Fp3(tint(DEAL, [0.62, 0.58, 0.52])),
            ..Default::default()
        }),
    )
}

/// White bark with black dashes.
fn birch() -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        0.9,
        SovereignTextureConfig::Lichen(SovereignLichenConfig {
            patch_scale: Fp64(3.0),
            patch_octaves: 3,
            coverage: Fp64(0.22),
            rim_width: Fp64(0.08),
            color_rock: Fp3([0.78, 0.74, 0.64]),
            color_lichen_a: Fp3([0.045, 0.040, 0.036]),
            color_lichen_b: Fp3([0.12, 0.10, 0.08]),
            color_rim: Fp3([0.42, 0.36, 0.28]),
            ..Default::default()
        }),
    )
}

/// Leaves of this colour, dark in their depth.
pub(super) fn leaves(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.9,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            color_deep: Fp3(tint(color, [0.32, 0.42, 0.5])),
            color_tip: Fp3(color),
            color_dry: Fp3(tint(color, [1.9, 1.1, 1.0])),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Creeper on a wall: leaves of a hand's breadth, light ones over dark ones,
/// which is what a gravel's stones are in green.
pub(super) fn creeper(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.45,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(14.0),
            color_stone: Fp3(tint(color, [1.35, 1.25, 1.2])),
            color_dark: Fp3(tint(color, [0.42, 0.50, 0.55])),
            color_fines: Fp3(tint(color, [0.75; 3])),
            normal_strength: Fp(5.0),
            ..Default::default()
        }),
    )
}

/// The gravel of a flat roof: pale, so that a roof seen from above is a
/// floor and not a hole.
pub(super) fn gravel(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.45,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(26.0),
            color_stone: Fp3(color),
            color_dark: Fp3(tint(color, [0.62; 3])),
            color_fines: Fp3(tint(color, [0.80; 3])),
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}

pub(super) fn roof_tiles(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.36,
        SovereignTextureConfig::RoofTile(SovereignRoofTileConfig {
            columns: Fp64(9.0),
            courses: Fp64(8.0),
            barrel: Fp64(0.6),
            cell_variance: Fp64(0.3),
            moss_level: Fp64(0.02),
            color_tile: Fp3(color),
            color_shadow: Fp3(tint(color, [0.25; 3])),
            ..Default::default()
        }),
    )
}
