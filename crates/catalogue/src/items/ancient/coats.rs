//! What the painted town is finished in (#972): one palette for every piece
//! of the kit, so that a town of them reads as one.
//!
//! Marble was not white. It was cream, waxed, and on every edge that catches
//! the eye it was painted: Egyptian blue, vermilion, and gold leaf between
//! them. Roofs are terracotta, statues and vessels are bronze gone green,
//! floors are black and white pebbles, walls within are red. The poor build
//! in mud brick, whitewash and reed. The oldest things are bare stone.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use std::f32::consts::TAU;

use bevy_symbios_texture::encaustic::EncausticPattern;
use bevy_symbios_texture::foliage::FoliageConfig;

use crate::items::street::lit_from_dusk;
use crate::items::util::{finish, glow, leafage, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignBrickConfig, SovereignCorrugatedConfig,
    SovereignEncausticConfig, SovereignLavaConfig, SovereignMarbleConfig,
    SovereignMaterialSettings, SovereignPlankConfig, SovereignRockConfig, SovereignRoofTileConfig,
    SovereignStuccoConfig, SovereignTextureConfig, SovereignThatchConfig,
};

/// The cream of waxed marble.
pub(super) const CREAM: [f32; 3] = [0.84, 0.76, 0.62];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Coat {
    /// Veined marble, and the flat cream of what is too small to show it.
    Marble,
    Cream,
    /// Marble fluted from top to bottom: a shaft of this mean radius.
    Fluted(f32),
    /// Marble that has stood in the rain for two thousand years.
    OldMarble,
    OldFluted(f32),
    /// Dressed blocks of honey-coloured limestone, and large paving.
    Stone,
    Paving,
    /// Paint: Egyptian blue, vermilion, ochre, black, and gold leaf.
    Blue,
    Red,
    Ochre,
    Black,
    Gold,
    /// Paint the weather has nearly taken.
    FadedBlue,
    FadedRed,
    /// Walls: red and ochre plaster, cream plaster, and whitewash over mud.
    RedWall,
    OchreWall,
    CreamWall,
    Whitewash,
    /// Roof tiles laid in courses, and one plain fired tile.
    Tiles,
    Tile,
    /// Bronze, polished, and gone green.
    Bronze,
    Verdigris,
    /// Floors of black and white pebbles, this many metres to a tile.
    Chequer(f32),
    Lozenge(f32),
    /// Red paint of a large plain field.
    RedField,
    /// The dark of a doorway.
    Dark,
    /// Timber in boards this wide.
    Timber(f32),
    /// Leaves close together: cypress, laurel, olive.
    Cypress,
    Laurel,
    Olive,
    /// One leaf by itself, or a stalk, in the colours of the first two: a
    /// part that is a leaf has no picture of many on it, and its record is a
    /// quarter as long.
    Leaf,
    DarkLeaf,
    /// The same as a painter of walls has them, for a room's dim light.
    PaintedLeaf,
    PaintedShade,
    Bark,
    /// Embers between black crusts.
    Coals,
    /// Skin, and hair.
    Skin,
    Hair,
    /// The poor: mud brick, reed, and clay.
    MudBrick,
    Reed,
    Clay,
    PaleClay,
    /// Long thin fired bricks, and Babylon's, glazed blue.
    Brick,
    GlazedBlue,
    /// Raw stone.
    Megalith,
    /// Earth trodden hard.
    Earth,
    /// Loose straw and reed, too small to show a texture.
    Straw,
    /// Water in a basin.
    Water,
    /// Dyed wool.
    Purple,
    /// Lichen on old stone.
    Lichen,
    /// The flame of an oil lamp, and a room lit from dusk.
    Flame,
    Room,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Marble => marble(CREAM, [0.70, 0.58, 0.41], 0.42, 0.12),
            Coat::Cream => finish(CREAM, 0.5, 0.0),
            Coat::Fluted(radius) => fluted(radius, CREAM, [0.40, 0.30, 0.19]),
            Coat::OldMarble => marble([0.66, 0.60, 0.48], [0.40, 0.35, 0.25], 0.85, 0.5),
            Coat::OldFluted(radius) => fluted(radius, [0.64, 0.58, 0.46], [0.24, 0.20, 0.13]),
            Coat::Stone => blocks([0.72, 0.59, 0.40], [4, 3], 0.5, 0.10),
            Coat::Paving => blocks([0.68, 0.58, 0.42], [4, 4], 0.45, 0.07),
            Coat::Blue => finish([0.022, 0.135, 0.46], 0.55, 0.0),
            Coat::Red => finish([0.56, 0.050, 0.024], 0.6, 0.0),
            Coat::Ochre => finish([0.80, 0.42, 0.08], 0.6, 0.0),
            Coat::Black => finish([0.030, 0.026, 0.026], 0.35, 0.0),
            Coat::Gold => finish([0.98, 0.64, 0.17], 0.28, 0.75),
            Coat::FadedBlue => plaster([0.20, 0.29, 0.42], [0.48, 0.44, 0.35], 1.1),
            Coat::FadedRed => plaster([0.50, 0.17, 0.10], [0.56, 0.46, 0.34], 1.1),
            Coat::RedWall => plaster([0.52, 0.070, 0.032], [0.36, 0.042, 0.022], 0.5),
            Coat::OchreWall => plaster([0.90, 0.56, 0.20], [0.74, 0.42, 0.13], 0.5),
            Coat::CreamWall => plaster([0.82, 0.72, 0.54], [0.70, 0.57, 0.38], 0.5),
            Coat::Whitewash => plaster([0.84, 0.80, 0.71], [0.62, 0.51, 0.37], 0.6),
            Coat::Tiles => tiles(),
            Coat::Tile => finish([0.56, 0.185, 0.080], 0.75, 0.0),
            Coat::Bronze => finish([0.74, 0.44, 0.17], 0.34, 0.75),
            Coat::Verdigris => verdigris(),
            Coat::Chequer(metres) => mosaic(EncausticPattern::Checkerboard, metres),
            Coat::Lozenge(metres) => mosaic(EncausticPattern::Diamond, metres),
            Coat::RedField => finish([0.50, 0.062, 0.030], 0.8, 0.0),
            Coat::Dark => finish([0.030, 0.020, 0.018], 0.9, 0.0),
            Coat::Timber(width) => timber(width),
            Coat::Cypress => leaves([0.055, 0.125, 0.045], [0.014, 0.040, 0.016]),
            Coat::Laurel => leaves([0.13, 0.25, 0.055], [0.035, 0.085, 0.020]),
            Coat::Olive => leaves([0.245, 0.285, 0.150], [0.075, 0.100, 0.045]),
            Coat::Leaf => finish([0.115, 0.220, 0.049], 0.9, 0.0),
            Coat::DarkLeaf => finish([0.045, 0.105, 0.038], 0.9, 0.0),
            Coat::PaintedLeaf => finish([0.270, 0.440, 0.120], 0.95, 0.0),
            Coat::PaintedShade => finish([0.130, 0.290, 0.095], 0.95, 0.0),
            Coat::Bark => finish([0.22, 0.13, 0.075], 0.9, 0.0),
            Coat::Coals => coals(),
            Coat::Skin => finish([0.56, 0.30, 0.17], 0.6, 0.0),
            Coat::Hair => finish([0.13, 0.055, 0.028], 0.6, 0.0),
            Coat::MudBrick => mud_brick(),
            Coat::Reed => reed(),
            Coat::Clay => clay([0.58, 0.21, 0.085], [0.42, 0.13, 0.05]),
            Coat::PaleClay => clay([0.70, 0.42, 0.22], [0.50, 0.27, 0.13]),
            Coat::Brick => brick([0.56, 0.27, 0.13], [0.50, 0.31, 0.18], 0.85),
            Coat::GlazedBlue => brick([0.018, 0.115, 0.36], [0.018, 0.085, 0.25], 0.24),
            Coat::Megalith => megalith(),
            Coat::Earth => plaster([0.46, 0.33, 0.20], [0.33, 0.23, 0.135], 0.8),
            Coat::Straw => finish([0.60, 0.43, 0.18], 0.95, 0.0),
            Coat::Purple => finish([0.21, 0.028, 0.15], 0.8, 0.0),
            Coat::Lichen => finish([0.50, 0.36, 0.075], 0.95, 0.0),
            Coat::Flame => glow([1.0, 0.50, 0.13], 1.7),
            Coat::Room => lit_from_dusk(glow([1.0, 0.50, 0.16], 1.3)),
            Coat::Water => finish([0.045, 0.34, 0.42], 0.06, 0.25),
        }
    }
}

/// Broad clouds of colour and thin veins, `rough` to the eye.
fn marble(
    color: [f32; 3],
    vein: [f32; 3],
    roughness: f32,
    rough: f32,
) -> SovereignMaterialSettings {
    textured(
        roughness,
        0.0,
        0.42,
        SovereignTextureConfig::Marble(SovereignMarbleConfig {
            color_base: Fp3(color),
            color_vein: Fp3(vein),
            scale: Fp64(1.4),
            octaves: 3,
            vein_frequency: Fp64(1.6),
            vein_sharpness: Fp64(0.5),
            normal_strength: Fp(rough),
            ..Default::default()
        }),
    )
}

/// How many flutes run round a shaft.
const FLUTES: f64 = 20.0;

/// The flutes are the ridges of a corrugated sheet laid once round the
/// shaft, its rust the shade that lies in them. The shaft wears it by the
/// turn (`UvMapping::Cylindrical`), or they would slant as it tapers.
fn fluted(radius: f32, color: [f32; 3], shade: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.55,
        0.0,
        1.0 / (TAU * radius),
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(FLUTES),
            ridge_depth: Fp64(1.0),
            roughness: Fp64(0.55),
            rust_level: Fp64(1.0),
            metallic: Fp(0.0),
            color_metal: Fp3(tint(color, [1.07; 3])),
            color_rust: Fp3(shade),
            normal_strength: Fp(5.0),
            ..Default::default()
        }),
    )
}

/// Dressed blocks: `[rows, cols]` to a tile, `scale` tiles to a metre.
fn blocks(
    color: [f32; 3],
    [rows, cols]: [u32; 2],
    scale: f32,
    variance: f64,
) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        scale,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows,
            cols,
            color_stone: Fp3(color),
            color_mortar: Fp3(tint(color, [0.60, 0.54, 0.46])),
            cell_variance: Fp64(variance),
            mortar_size: Fp64(0.018),
            chisel_depth: Fp64(0.2),
            bevel: Fp64(0.5),
            normal_strength: Fp(2.5),
            ..Default::default()
        }),
    )
}

/// A plastered wall, one colour going over into another.
pub(super) fn plaster(color: [f32; 3], shadow: [f32; 3], scale: f32) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        scale,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(shadow),
            scale: Fp64(5.0),
            normal_strength: Fp(1.2),
            ..Default::default()
        }),
    )
}

/// Bronze gone green, brown metal showing where hands have been.
fn verdigris() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        metallic: Fp(0.15),
        roughness: Fp(0.5),
        ..plaster([0.10, 0.44, 0.33], [0.20, 0.21, 0.085], 1.3)
    }
}

/// How wide a column of roof tiles is, and how long a course.
pub(super) const TILE: f32 = 0.42;

fn tiles() -> SovereignMaterialSettings {
    const COLUMNS: f32 = 6.0;
    textured(
        0.8,
        0.0,
        1.0 / (TILE * COLUMNS),
        SovereignTextureConfig::RoofTile(SovereignRoofTileConfig {
            columns: Fp64(COLUMNS.into()),
            courses: Fp64(6.0),
            barrel: Fp64(1.0),
            course_step: Fp64(0.7),
            cell_variance: Fp64(0.30),
            moss_level: Fp64(0.0),
            color_tile: Fp3([0.52, 0.150, 0.062]),
            color_shadow: Fp3([0.12, 0.035, 0.018]),
            ..Default::default()
        }),
    )
}

/// A floor of black and white pebbles.
fn mosaic(pattern: EncausticPattern, metres: f32) -> SovereignMaterialSettings {
    const TILES: f32 = 4.0;
    textured(
        0.6,
        0.0,
        1.0 / (metres * TILES),
        SovereignTextureConfig::Encaustic(SovereignEncausticConfig {
            pattern,
            scale: Fp64(TILES.into()),
            grout_width: Fp64(0.03),
            color_a: Fp3([0.80, 0.73, 0.59]),
            color_b: Fp3([0.045, 0.043, 0.050]),
            color_grout: Fp3([0.34, 0.28, 0.20]),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

fn timber(width: f32) -> SovereignMaterialSettings {
    const BROWN: [f32; 3] = [0.30, 0.155, 0.070];
    const BOARDS: f32 = 2.0;
    textured(
        0.8,
        0.0,
        1.0 / (width * BOARDS),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(BOARDS.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.15),
            color_wood_light: Fp3(tint(BROWN, [1.15; 3])),
            color_wood_dark: Fp3(tint(BROWN, [0.55; 3])),
            ..Default::default()
        }),
    )
}

/// Small leaves close together, lighter where a shoot is young.
fn leaves(light: [f32; 3], dark: [f32; 3]) -> SovereignMaterialSettings {
    leafage(
        FoliageConfig {
            leaf_width: 0.4,
            ..FoliageConfig::default()
        },
        0.05,
        [tint(dark, [0.6; 3]), light, tint(light, [1.7, 1.5, 1.5])],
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

/// Bricks `long` by a `flat`th of that high, four to a tile.
fn bonded(
    color: [f32; 3],
    mortar: [f32; 3],
    roughness: f32,
    long: f32,
    flat: f64,
) -> SovereignMaterialSettings {
    const COLUMNS: f64 = 4.0;
    textured(
        roughness,
        0.0,
        1.0 / (long * COLUMNS as f32),
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(COLUMNS * flat),
            aspect_ratio: Fp64(1.0 / flat),
            color_brick: Fp3(color),
            color_mortar: Fp3(mortar),
            cell_variance: Fp64(0.10),
            ..Default::default()
        }),
    )
}

fn brick(color: [f32; 3], mortar: [f32; 3], roughness: f32) -> SovereignMaterialSettings {
    bonded(color, mortar, roughness, 0.32, 4.0)
}

fn mud_brick() -> SovereignMaterialSettings {
    bonded([0.50, 0.31, 0.165], [0.39, 0.235, 0.12], 0.95, 0.40, 2.5)
}

fn reed() -> SovereignMaterialSettings {
    const STRAW: [f32; 3] = [0.62, 0.46, 0.21];
    textured(
        0.95,
        0.0,
        0.8,
        SovereignTextureConfig::Thatch(SovereignThatchConfig {
            density: Fp64(14.0),
            layer_count: Fp64(4.0),
            layer_shadow: Fp64(0.5),
            color_straw: Fp3(STRAW),
            color_shadow: Fp3(tint(STRAW, [0.38, 0.34, 0.28])),
            ..Default::default()
        }),
    )
}

fn clay(color: [f32; 3], shadow: [f32; 3]) -> SovereignMaterialSettings {
    plaster(color, shadow, 1.4)
}

fn megalith() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.32,
        SovereignTextureConfig::Rock(SovereignRockConfig {
            scale: Fp64(2.0),
            octaves: 5,
            color_light: Fp3([0.42, 0.39, 0.33]),
            color_dark: Fp3([0.24, 0.225, 0.19]),
            normal_strength: Fp(1.6),
            ..Default::default()
        }),
    )
}
