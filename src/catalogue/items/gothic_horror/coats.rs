//! What the drowned parish is finished in (#972): one palette for every
//! piece of the kit, so that a churchyard of them reads as one.
//!
//! An aquatint for a ghost story: pale bone-grey limestone with wet black
//! joints, so that every shape reads by day and by moonlight; lichen where
//! the rain stands; lead gone silver-green on the roofs; black iron; doors
//! of oxblood. Colour is kept for the glass - ruby, cobalt, amber - and for
//! one thorned rose.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::metal::MetalStyle;

use crate::catalogue::items::util::{finish, from_dusk, glow, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignBarkConfig, SovereignBrickConfig,
    SovereignCobblestoneConfig, SovereignDryStoneConfig, SovereignForestFloorConfig,
    SovereignLichenConfig, SovereignMaterialSettings, SovereignMetalConfig, SovereignMossConfig,
    SovereignPlankConfig, SovereignShingleConfig, SovereignStreaks, SovereignStuccoConfig,
    SovereignTextureConfig, SovereignWeatheringConfig,
};

/// The limestone of the walls, and of what is carved.
const LIMESTONE: [f32; 3] = [0.250, 0.238, 0.196];
const FREESTONE: [f32; 3] = [0.74, 0.69, 0.55];
/// The green that grows on it.
const LICHEN: [f32; 3] = [0.30, 0.36, 0.20];
/// Oak that has stood in the rain for a hundred years.
const OAK: [f32; 3] = [0.20, 0.165, 0.125];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Coursed limestone, and the paler stone its trim is cut from.
    Stone,
    Trim,
    /// Carved figures: freestone with green in its hollows.
    Carved,
    /// A stone gone green: feet of walls, old graves.
    Lichened,
    /// The dark ground a relief stands out from.
    Sunk,
    /// Rubble of the poor pieces, and flags underfoot.
    Rubble,
    Flags,
    /// Lead in rolls, silver-green; and small black slates.
    Lead,
    Slate,
    /// Black wrought iron, a bell's bronze, and what gilding is left.
    Iron,
    Bronze,
    Gilt,
    /// Oxblood boards this wide, and bare oak in boards this wide.
    Oxblood(f32),
    Oak(f32),
    /// Flat grey wood, for what is too small for boards.
    Wood,
    Bark,
    /// The dark of an opening.
    Dark,
    /// Stained glass, lit from inside after dusk.
    Ruby,
    Cobalt,
    Amber,
    Moon,
    /// The same colours in a lamp, lit at every hour.
    Candle,
    Marsh,
    Wax,
    /// Bone, clean and old.
    Bone,
    OldBone,
    /// What grows and what flies here.
    Ivy,
    Moss,
    /// Ivy as a sheet, its leaves drawn on it.
    Creeper,
    /// A yew's dark needles.
    Yew,
    Rose,
    Raven,
    Owl,
    /// Black water standing on a floor.
    Water,
    /// Turned earth, and grass over a grave.
    Earth,
    Sward,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Stone => blocks(LIMESTONE),
            Coat::Trim => render(
                FREESTONE,
                tint(FREESTONE, [0.76, 0.77, 0.72]),
                [0.7, 5.0, 1.2],
            ),
            Coat::Carved => grown([0.53, 0.52, 0.44], 0.34, 1.0),
            Coat::Lichened => grown([0.44, 0.43, 0.36], 0.50, 0.8),
            Coat::Sunk => render([0.20, 0.215, 0.18], [0.09, 0.10, 0.085], [1.0, 5.0, 2.0]),
            Coat::Rubble => rubble(),
            Coat::Flags => flags(),
            Coat::Lead => lead(),
            Coat::Slate => slate([0.088, 0.104, 0.102]),
            Coat::Iron => finish([0.030, 0.031, 0.038], 0.42, 0.55),
            Coat::Bronze => bronze(),
            Coat::Gilt => finish([0.60, 0.42, 0.16], 0.36, 0.75),
            Coat::Oxblood(width) => boards([0.30, 0.030, 0.026], width),
            Coat::Oak(width) => boards(OAK, width),
            Coat::Wood => finish(OAK, 0.9, 0.0),
            Coat::Bark => bark(),
            Coat::Dark => finish([0.012, 0.012, 0.018], 0.95, 0.0),
            Coat::Ruby => pane([0.62, 0.020, 0.030], 1.5),
            Coat::Cobalt => pane([0.030, 0.10, 0.62], 1.6),
            Coat::Amber => pane([0.95, 0.40, 0.05], 1.5),
            Coat::Moon => pane([0.42, 0.56, 0.52], 0.7),
            Coat::Candle => glow([1.0, 0.44, 0.08], 2.6),
            Coat::Marsh => glow([0.16, 0.75, 0.52], 1.5),
            Coat::Wax => finish([0.78, 0.70, 0.52], 0.5, 0.0),
            Coat::Bone => finish([0.76, 0.70, 0.56], 0.65, 0.0),
            Coat::OldBone => finish([0.52, 0.46, 0.33], 0.8, 0.0),
            Coat::Ivy => finish([0.065, 0.175, 0.055], 0.8, 0.0),
            Coat::Moss => moss([0.15, 0.25, 0.065]),
            Coat::Creeper => moss([0.060, 0.150, 0.048]),
            Coat::Yew => moss([0.034, 0.075, 0.040]),
            Coat::Rose => finish([0.42, 0.012, 0.030], 0.5, 0.0),
            Coat::Raven => finish([0.018, 0.020, 0.034], 0.30, 0.25),
            Coat::Owl => finish([0.36, 0.30, 0.215], 0.85, 0.0),
            Coat::Water => finish([0.030, 0.050, 0.048], 0.06, 0.1),
            Coat::Earth => earth([0.13, 0.085, 0.055], [0.055, 0.035, 0.025]),
            Coat::Sward => earth([0.10, 0.15, 0.055], [0.045, 0.060, 0.026]),
        }
    }
}

/// Rain run down a wall from its ledges.
fn rain(amount: f32, color: [f32; 3]) -> SovereignWeatheringConfig {
    SovereignWeatheringConfig {
        streaks: SovereignStreaks {
            amount: Fp(amount),
            color: Fp3(color),
            density: Fp(0.35),
            length: Fp64(0.55),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn blocks(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.55,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 5,
            cols: 3,
            color_stone: Fp3(color),
            color_mortar: Fp3([0.075, 0.085, 0.080]),
            cell_variance: Fp64(0.13),
            mortar_size: Fp64(0.034),
            chisel_depth: Fp64(0.30),
            bevel: Fp64(0.5),
            normal_strength: Fp(3.0),
            weathering: rain(0.45, tint(LICHEN, [0.75; 3])),
            ..Default::default()
        }),
    )
}

/// A dressed, moulded or weathered surface, one colour going over into
/// another; `[scale, bumps, depth]` its tiles to a metre, its bumps to a
/// tile and how deep they lie.
pub(super) fn render(
    color: [f32; 3],
    shadow: [f32; 3],
    [scale, bumps, depth]: [f32; 3],
) -> SovereignMaterialSettings {
    textured(
        0.85,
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

/// Stone in the open, lichen on so much of it: grey-green crusts with a pale
/// rim, and black where the wet stands.
fn grown(stone: [f32; 3], coverage: f64, scale: f32) -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        scale,
        SovereignTextureConfig::Lichen(SovereignLichenConfig {
            patch_scale: Fp64(2.6),
            patch_octaves: 5,
            coverage: Fp64(coverage),
            rim_width: Fp64(0.10),
            color_rock: Fp3(stone),
            color_lichen_a: Fp3(tint(LICHEN, [1.05; 3])),
            color_lichen_b: Fp3([0.15, 0.15, 0.12]),
            color_rim: Fp3(tint(stone, [1.05, 1.08, 0.95])),
            relief: Fp64(0.35),
            normal_strength: Fp(2.2),
            ..Default::default()
        }),
    )
}

fn rubble() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.7,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 6,
            stones_per_course: 4,
            color_stone: Fp3([0.54, 0.52, 0.43]),
            color_stone_alt: Fp3([0.40, 0.41, 0.33]),
            color_gap: Fp3([0.045, 0.050, 0.045]),
            moss_level: Fp64(0.45),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

fn flags() -> SovereignMaterialSettings {
    textured(
        0.75,
        0.0,
        0.45,
        SovereignTextureConfig::Cobblestone(SovereignCobblestoneConfig {
            scale: Fp64(5.0),
            roundness: Fp64(0.6),
            color_stone: Fp3([0.44, 0.44, 0.38]),
            color_mud: Fp3([0.07, 0.095, 0.05]),
            ..Default::default()
        }),
    )
}

/// Lead sheets joined over rolls that run up the slope: dull, or a low sun
/// over snow comes back from it as white stripes.
fn lead() -> SovereignMaterialSettings {
    const SILVER: [f32; 3] = [0.27, 0.325, 0.30];
    textured(
        0.82,
        0.05,
        0.5,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::StandingSeam,
            seam_count: Fp64(4.0),
            seam_sharpness: Fp64(3.0),
            color_metal: Fp3(SILVER),
            color_rust: Fp3([0.16, 0.25, 0.20]),
            rust_level: Fp64(0.35),
            roughness: Fp64(0.82),
            metallic: Fp(0.05),
            normal_strength: Fp(2.5),
            ..Default::default()
        }),
    )
}

/// Small slates, their feet cut round, in courses.
pub(super) fn slate(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.72,
        0.05,
        0.55,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            color_tile: Fp3(color),
            color_grout: Fp3(tint(color, [0.35; 3])),
            scale: Fp64(8.0),
            shape_profile: Fp64(0.75),
            overlap: Fp64(0.5),
            moss_level: Fp64(0.15),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Oxblood brick for the street, its joints darker than the bricks.
pub(super) fn bricks(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        1.1,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            color_brick: Fp3(color),
            color_mortar: Fp3(tint(color, [0.32, 0.75, 1.0])),
            // Twelve courses of four stretchers to a tile.
            scale: Fp64(12.0),
            aspect_ratio: Fp64(1.0 / 3.0),
            mortar_size: Fp64(0.09),
            cell_variance: Fp64(0.16),
            weathering: rain(0.35, tint(LICHEN, [0.5; 3])),
            ..Default::default()
        }),
    )
}

fn bronze() -> SovereignMaterialSettings {
    const GREEN: [f32; 3] = [0.10, 0.27, 0.20];
    textured(
        0.5,
        0.5,
        1.0,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Brushed,
            color_metal: Fp3([0.36, 0.24, 0.11]),
            color_rust: Fp3(GREEN),
            rust_level: Fp64(0.55),
            roughness: Fp64(0.5),
            metallic: Fp(0.5),
            ..Default::default()
        }),
    )
}

/// Upright boards `width` wide.
pub(super) fn boards(color: [f32; 3], width: f32) -> SovereignMaterialSettings {
    const BOARDS: f32 = 2.0;
    SovereignMaterialSettings {
        uv_rotation: Fp(90.0),
        ..textured(
            0.8,
            0.0,
            1.0 / (width * BOARDS),
            SovereignTextureConfig::Plank(SovereignPlankConfig {
                plank_count: Fp64(BOARDS.into()),
                stagger: Fp64(0.0),
                knot_density: Fp64(0.2),
                joint_width: Fp64(0.07),
                color_wood_light: Fp3(tint(color, [1.35; 3])),
                color_wood_dark: Fp3(tint(color, [0.5; 3])),
                ..Default::default()
            }),
        )
    }
}

fn bark() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        uv_rotation: Fp(90.0),
        ..textured(
            0.95,
            0.0,
            1.4,
            SovereignTextureConfig::Bark(SovereignBarkConfig {
                seed: 877,
                color_light: Fp3([0.36, 0.34, 0.29]),
                color_dark: Fp3([0.045, 0.040, 0.034]),
                ..Default::default()
            }),
        )
    }
}

/// A pane that keeps its jewel's colour by day and burns with it after
/// dusk.
fn pane(color: [f32; 3], light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        roughness: Fp(0.15),
        ..from_dusk(glow(color, light))
    }
}

fn moss(tip: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        2.4,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            color_deep: Fp3(tint(tip, [0.2; 3])),
            color_tip: Fp3(tip),
            color_dry: Fp3(tint(tip, [1.5, 0.95, 1.4])),
            ..Default::default()
        }),
    )
}

fn earth(color: [f32; 3], humus: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.1,
        SovereignTextureConfig::ForestFloor(SovereignForestFloorConfig {
            color_humus: Fp3(humus),
            color_leaf: Fp3(tint(color, [1.5, 1.4, 1.2])),
            color_leaf_old: Fp3(color),
            coverage: Fp64(0.85),
            ..Default::default()
        }),
    )
}
