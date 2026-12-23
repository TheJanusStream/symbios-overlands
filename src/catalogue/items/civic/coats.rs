//! What the shared street pieces are finished in (#972): one palette for the
//! whole folder.
//!
//! These pieces stand beside a turf hall, a pagoda, a glass tower and a
//! colony's domes, so nothing here is any theme's own: pale limestone the
//! rain has worked on, bronze gone green, oiled oak, forged iron, linen and
//! terracotta. The poor and the fought-over make do with the same things
//! older: oak gone silver, tin with rust in it, cloth washed a hundred
//! times. Colour comes from what lives and what is worn: plants, a scarf, a
//! blanket.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use crate::catalogue::items::util::{ageing, finish, glow, quarter_turn, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBrickConfig, SovereignCorrugatedConfig, SovereignFabricConfig,
    SovereignMaterialSettings, SovereignMossConfig, SovereignPlankConfig, SovereignRockConfig,
    SovereignStuccoConfig, SovereignTextureConfig,
};

/// A kind of wood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Wood {
    /// Oak, oiled every spring.
    Oak,
    /// The same after twenty winters without oil.
    Grey,
    /// A board that was put in this year.
    New,
}

impl Wood {
    fn color(self) -> [f32; 3] {
        match self {
            Wood::Oak => [0.430, 0.255, 0.125],
            Wood::Grey => [0.49, 0.420, 0.330],
            Wood::New => [0.68, 0.44, 0.205],
        }
    }
}

/// A cloth's dye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Dye {
    /// Undyed and bleached by the sun.
    Linen,
    Indigo,
    Madder,
    Ochre,
    Sage,
}

impl Dye {
    fn color(self) -> [f32; 3] {
        match self {
            Dye::Linen => [0.82, 0.755, 0.62],
            Dye::Indigo => [0.080, 0.190, 0.410],
            Dye::Madder => [0.60, 0.085, 0.050],
            Dye::Ochre => [0.74, 0.40, 0.085],
            Dye::Sage => [0.300, 0.400, 0.230],
        }
    }

    /// The same after a hundred washings. The pieces of poor and
    /// fought-over places wear this one: the haze there takes half the
    /// light and most of the colour, and a fresh dye would go black.
    fn washed(self) -> [f32; 3] {
        match self {
            Dye::Linen => [0.95, 0.90, 0.79],
            Dye::Indigo => [0.195, 0.355, 0.620],
            Dye::Madder => [0.780, 0.175, 0.110],
            Dye::Ochre => [0.920, 0.570, 0.170],
            Dye::Sage => [0.450, 0.580, 0.330],
        }
    }
}

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Coat {
    /// Pale limestone with weather in it, the same out of the light and the
    /// wet, and what is too small to show either.
    Stone,
    DarkStone,
    PlainStone,
    /// A boulder's face.
    Rock,
    Moss,
    /// Bronze gone green, rubbed bright, and leafed with gold.
    Patina,
    Bronze,
    Gilt,
    /// Boards this wide lying, the same standing, and wood too small for a
    /// grain.
    Boards(Wood, f32),
    Staves(Wood, f32),
    Plain(Wood),
    Iron,
    /// Steel sheet and iron with rust in them, and the same for a small part.
    Rust,
    RustPlain,
    Tin,
    /// Corrugated sheet, its ridges up the V of a surface.
    Sheet,
    /// Washed cloth with its thread to be seen, the same where it is too
    /// small or too far for that, and new cloth.
    Weave(Dye),
    Washed(Dye),
    Cloth(Dye),
    /// Sacking, in this shade of it: no two sacks come from one mill.
    Burlap(f32),
    Rope,
    Terracotta,
    Brick,
    Glaze([f32; 3]),
    /// Calm water, dark for what is under it, and water in the air.
    Water,
    Spray,
    Paper,
    /// Black: an eye, a bill, the inside of a thing.
    Dark,
    /// A small plain thing in its own colour.
    Paint([f32; 3]),
    /// Glass with a lamp in it.
    Lamp,
    Embers,
}

/// The stone's colour in the sun.
const STONE: [f32; 3] = [0.68, 0.620, 0.510];

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Stone => stone(STONE),
            Coat::DarkStone => stone(tint(STONE, [0.48, 0.49, 0.50])),
            Coat::PlainStone => finish(tint(STONE, [0.96; 3]), 0.88, 0.0),
            Coat::Rock => rock(),
            Coat::Moss => moss(),
            Coat::Patina => patina(),
            Coat::Bronze => finish([0.46, 0.245, 0.085], 0.40, 0.75),
            Coat::Gilt => finish([0.98, 0.62, 0.18], 0.32, 0.75),
            Coat::Boards(wood, wide) => boards(wood.color(), wide),
            Coat::Staves(wood, wide) => quarter_turn(boards(wood.color(), wide)),
            Coat::Plain(wood) => finish(tint(wood.color(), [0.92; 3]), 0.78, 0.0),
            Coat::Iron => finish([0.060, 0.058, 0.062], 0.62, 0.35),
            Coat::Rust => rust(),
            Coat::RustPlain => finish([0.30, 0.115, 0.045], 0.85, 0.15),
            Coat::Tin => finish([0.47, 0.485, 0.49], 0.50, 0.55),
            Coat::Sheet => sheet(),
            Coat::Weave(dye) => weave(dye.washed()),
            Coat::Washed(dye) => finish(dye.washed(), 0.92, 0.0),
            Coat::Cloth(dye) => finish(dye.color(), 0.92, 0.0),
            Coat::Burlap(shade) => burlap(shade),
            Coat::Rope => finish([0.50, 0.36, 0.185], 0.95, 0.0),
            Coat::Terracotta => terracotta(),
            Coat::Brick => brick(),
            Coat::Glaze(color) => finish(color, 0.30, 0.0),
            Coat::Water => finish([0.035, 0.115, 0.125], 0.07, 0.0),
            Coat::Spray => finish([0.82, 0.92, 0.95], 0.45, 0.0),
            Coat::Paper => finish([0.84, 0.79, 0.67], 0.88, 0.0),

            Coat::Dark => finish([0.022, 0.019, 0.018], 0.80, 0.0),
            Coat::Paint(color) => finish(color, 0.75, 0.0),
            Coat::Lamp => glow([1.0, 0.56, 0.18], 1.7),
            Coat::Embers => glow([1.0, 0.25, 0.035], 1.8),
        }
    }
}

/// Limestone under the weather: soft blotches, and grime where rain runs.
fn stone(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.88,
        0.0,
        0.9,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.66, 0.65, 0.62])),
            scale: Fp64(5.0),
            weathering: ageing::stained(0x5C, 0.4),
            normal_strength: Fp(1.6),
            ..Default::default()
        }),
    )
}

fn rock() -> SovereignMaterialSettings {
    textured(
        0.92,
        0.0,
        0.8,
        SovereignTextureConfig::Rock(SovereignRockConfig {
            color_light: Fp3(tint(STONE, [0.95, 0.96, 0.98])),
            color_dark: Fp3(tint(STONE, [0.42, 0.43, 0.45])),
            ..Default::default()
        }),
    )
}

fn moss() -> SovereignMaterialSettings {
    let tip = [0.24, 0.31, 0.060];
    textured(
        0.95,
        0.0,
        2.4,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            color_deep: Fp3(tint(tip, [0.25; 3])),
            color_tip: Fp3(tip),
            color_dry: Fp3(tint(tip, [1.4, 0.98, 1.3])),
            ..Default::default()
        }),
    )
}

/// Bronze that has stood in the rain: green, brown where hands and water
/// keep it bare.
fn patina() -> SovereignMaterialSettings {
    textured(
        0.62,
        0.05,
        1.4,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3([0.205, 0.515, 0.405]),
            color_shadow: Fp3([0.225, 0.235, 0.130]),
            scale: Fp64(5.0),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// Boards `wide` metres each, in unbroken lengths.
fn boards(color: [f32; 3], wide: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 4.0;
    textured(
        0.80,
        0.0,
        1.0 / (wide * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.16),
            color_wood_light: Fp3(tint(color, [1.18, 1.19, 1.21])),
            color_wood_dark: Fp3(tint(color, [0.62, 0.58, 0.55])),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    )
}

fn rust() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.15,
        1.1,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3([0.350, 0.150, 0.066]),
            color_shadow: Fp3([0.145, 0.070, 0.045]),
            scale: Fp64(6.0),
            normal_strength: Fp(1.4),
            ..Default::default()
        }),
    )
}

fn sheet() -> SovereignMaterialSettings {
    textured(
        0.68,
        0.30,
        1.0 / 0.72,
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            color_metal: Fp3([0.52, 0.53, 0.52]),
            ridges: Fp64(9.0),
            rust_level: Fp64(0.35),
            weathering: ageing::corroded(0x5D, 0.5),
            ..Default::default()
        }),
    )
}

fn weave(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        3.2,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(20.0),
            fuzz: Fp64(0.45),
            color_warp: Fp3(tint(color, [1.06; 3])),
            color_weft: Fp3(tint(color, [0.76; 3])),
            ..Default::default()
        }),
    )
}

fn burlap(shade: f32) -> SovereignMaterialSettings {
    let color = tint([0.56, 0.43, 0.25], [shade; 3]);
    textured(
        0.96,
        0.0,
        4.0,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(20.0),
            fuzz: Fp64(0.7),
            color_warp: Fp3(color),
            color_weft: Fp3(tint(color, [0.68, 0.66, 0.62])),
            weathering: ageing::stained(0x5E, 0.35),
            ..Default::default()
        }),
    )
}

/// Fired clay with the white bloom that comes out of an old pot.
fn terracotta() -> SovereignMaterialSettings {
    textured(
        0.86,
        0.0,
        1.2,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3([0.60, 0.225, 0.100]),
            color_shadow: Fp3([0.62, 0.385, 0.255]),
            scale: Fp64(4.0),
            normal_strength: Fp(0.8),
            ..Default::default()
        }),
    )
}

fn brick() -> SovereignMaterialSettings {
    textured(
        0.90,
        0.0,
        // Fifteen courses to the tile, a brick three times as long as high.
        1.0 / 1.155,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(15.0),
            aspect_ratio: Fp64(1.0 / 3.0),
            row_offset: Fp64(0.5),
            cell_variance: Fp64(0.10),
            mortar_size: Fp64(0.07),
            color_brick: Fp3([0.50, 0.185, 0.095]),
            color_mortar: Fp3([0.58, 0.52, 0.43]),
            weathering: ageing::stained(0x5F, 0.3),
            ..Default::default()
        }),
    )
}
