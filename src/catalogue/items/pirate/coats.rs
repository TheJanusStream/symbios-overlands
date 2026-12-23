//! What the free port is finished in (#972): one palette for every piece of
//! the kit, so that a harbour of them reads as one.
//!
//! The town is built of its prizes. Their planks are bleached by the sun or
//! still painted as on the day they were taken: sea blue, red and cream,
//! with gold on everything that was carved. Between the ships stands coral
//! stone washed white and pink, with turquoise shutters; over it hang
//! striped sails. Brass, bronze and rope are everywhere. At night the ship's
//! lanterns burn amber.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::fabric::WeaveKind;

use crate::catalogue::items::util::{finish, glow, quarter_turn, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignDryStoneConfig, SovereignFabricConfig,
    SovereignMaterialSettings, SovereignPlankConfig, SovereignRoofTileConfig,
    SovereignShingleConfig, SovereignStuccoConfig, SovereignTextureConfig, SovereignThatchConfig,
    SovereignTruchetConfig,
};

/// What a ship's planks are painted, or left as.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Hue {
    /// Bare planks bleached by the sun, and the same gone grey on a wreck.
    Sun,
    Grey,
    /// Oiled oak: masts, wales, doors.
    Oak,
    Blue,
    Red,
    Teal,
    Cream,
    Yellow,
    Pink,
    /// A second tint of the blue and the cream, for boards beside them.
    Sky,
    Bone,
    /// A flower pot's.
    Clay,
    /// Copper gone green, in two tints.
    Copper,
    Patina,
    /// Blue and red that years on a beach have washed out.
    OldBlue,
    OldRed,
}

impl Hue {
    pub fn rgb(self) -> [f32; 3] {
        match self {
            Hue::Sun => [0.66, 0.48, 0.30],
            Hue::Grey => [0.47, 0.41, 0.34],
            Hue::Oak => [0.40, 0.20, 0.085],
            Hue::Blue => [0.030, 0.235, 0.48],
            Hue::Red => [0.66, 0.060, 0.030],
            Hue::Teal => [0.025, 0.40, 0.39],
            Hue::Cream => [0.86, 0.76, 0.57],
            Hue::Yellow => [0.95, 0.62, 0.10],
            Hue::Pink => [0.82, 0.36, 0.27],
            Hue::Sky => [0.037, 0.258, 0.51],
            Hue::Clay => [0.60, 0.20, 0.09],
            Hue::Bone => [0.78, 0.67, 0.48],
            Hue::Copper => [0.16, 0.47, 0.37],
            Hue::Patina => [0.185, 0.505, 0.405],
            Hue::OldBlue => [0.19, 0.32, 0.38],
            Hue::OldRed => [0.47, 0.19, 0.13],
        }
    }
}

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Planks this wide, lying and upright; on a limb the upright ones run
    /// along it.
    Lying(Hue, f32),
    Upright(Hue, f32),
    /// The same colour where a part is too small to show its boards.
    Plain(Hue),
    /// Coral stone under limewash: white, pink and yellow.
    White,
    Rose,
    Sunny,
    /// Coral stone in dressed blocks, in rough lumps, and laid as paving.
    Coral,
    Lumps,
    Flags,
    /// Clay roof tiles, and a hull's copper sheathing gone green.
    Tile,
    Copper,
    /// A mermaid's tail.
    Scales,
    /// Gilt scrolls cut all over a board, on blue or on red.
    BlueScrolls,
    RedScrolls,
    /// Gilding, new and worn by the weather.
    Gold,
    OldGold,
    Brass,
    /// A gun's metal, and iron.
    Bronze,
    Iron,
    /// Sailcloth, new and patched; and dyed for awnings and flags.
    Canvas,
    Dyed(Hue),
    Rope,
    /// Pitch, and the dark of an opening.
    Tar,
    Dark,
    /// Leaves in two greens, bougainvillea, and a roof of palm thatch.
    Leaf,
    LightLeaf,
    Bloom,
    Palm,
    /// Shell and bone, and a figure's skin.
    Shell,
    Skin,
    Sand,
    /// The glass of a ship's lantern.
    Amber,
}

/// The short names of what is used most.
pub(in crate::catalogue::items) const BLUE: Coat = Coat::Plain(Hue::Blue);
pub(in crate::catalogue::items) const RED: Coat = Coat::Plain(Hue::Red);
pub(in crate::catalogue::items) const TEAL: Coat = Coat::Plain(Hue::Teal);
pub(in crate::catalogue::items) const CREAM: Coat = Coat::Plain(Hue::Cream);
pub(in crate::catalogue::items) const YELLOW: Coat = Coat::Plain(Hue::Yellow);
pub(in crate::catalogue::items) const OAK: Coat = Coat::Plain(Hue::Oak);
impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Lying(hue, wide) => planks(hue, wide),
            Coat::Upright(hue, wide) => quarter_turn(planks(hue, wide)),
            Coat::Plain(hue) => finish(hue.rgb(), 0.68, 0.0),
            Coat::White => wash([0.88, 0.80, 0.67], [0.72, 0.61, 0.47]),
            Coat::Rose => wash([0.83, 0.44, 0.33], [0.64, 0.30, 0.21]),
            Coat::Sunny => wash([0.88, 0.62, 0.27], [0.70, 0.44, 0.16]),
            Coat::Coral => blocks(),
            Coat::Lumps => lumps(),
            Coat::Flags => flags(),
            Coat::Tile => tiles(),
            Coat::Copper => sheathing(),
            Coat::Scales => scales(),
            Coat::BlueScrolls => scrolls([0.020, 0.115, 0.27]),
            Coat::RedScrolls => scrolls([0.40, 0.030, 0.020]),
            Coat::Gold => finish([1.0, 0.68, 0.20], 0.32, 0.62),
            Coat::OldGold => finish([0.72, 0.44, 0.14], 0.5, 0.45),
            Coat::Brass => finish([0.92, 0.56, 0.17], 0.32, 0.75),
            Coat::Bronze => finish([0.60, 0.34, 0.12], 0.36, 0.72),
            Coat::Iron => finish([0.115, 0.115, 0.13], 0.5, 0.45),
            Coat::Canvas => cloth(Hue::Cream.rgb()),
            Coat::Dyed(hue) => cloth(hue.rgb()),
            Coat::Rope => finish([0.70, 0.52, 0.28], 0.95, 0.0),
            Coat::Tar => finish([0.055, 0.036, 0.028], 0.6, 0.0),
            Coat::Dark => finish([0.028, 0.020, 0.018], 0.95, 0.0),
            Coat::Leaf => finish([0.055, 0.24, 0.050], 0.6, 0.0),
            Coat::LightLeaf => finish([0.23, 0.42, 0.060], 0.6, 0.0),
            Coat::Bloom => finish([0.80, 0.085, 0.30], 0.7, 0.0),
            Coat::Palm => thatch(),
            Coat::Shell => finish([0.88, 0.78, 0.64], 0.5, 0.0),
            Coat::Skin => finish([0.78, 0.47, 0.31], 0.6, 0.0),
            Coat::Sand => finish([0.76, 0.60, 0.40], 0.95, 0.0),
            Coat::Amber => glow([1.0, 0.43, 0.075], 1.7),
        }
    }
}

/// Planks `wide` metres each in unbroken lengths, a dark seam between them.
fn planks(hue: Hue, wide: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 4.0;
    let color = hue.rgb();
    // Paint hides the grain that bare wood shows.
    let bare = matches!(hue, Hue::Sun | Hue::Grey | Hue::Oak);
    let deep = if bare {
        [0.62, 0.56, 0.52]
    } else {
        [0.76, 0.74, 0.72]
    };
    textured(
        0.8,
        0.0,
        1.0 / (wide * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(if bare { 0.14 } else { 0.0 }),
            joint_width: Fp64(0.085),
            color_wood_light: Fp3(tint(color, [1.12; 3])),
            color_wood_dark: Fp3(tint(color, deep)),
            normal_strength: Fp(3.2),
            ..Default::default()
        }),
    )
}

/// Limewash over coral stone.
fn wash(color: [f32; 3], shadow: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.88,
        0.0,
        0.42,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(shadow),
            scale: Fp64(5.0),
            normal_strength: Fp(1.6),
            ..Default::default()
        }),
    )
}

/// The street's fourth wash, a pale turquoise.
pub(super) fn sea_wash() -> SovereignMaterialSettings {
    wash([0.42, 0.68, 0.62], [0.27, 0.50, 0.46])
}

/// Coral stone sawn into blocks, no two of quite one colour.
fn blocks() -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        0.42,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 5,
            cols: 3,
            color_stone: Fp3([0.80, 0.62, 0.43]),
            color_mortar: Fp3([0.62, 0.45, 0.30]),
            cell_variance: Fp64(0.14),
            mortar_size: Fp64(0.022),
            chisel_depth: Fp64(0.35),
            bevel: Fp64(0.55),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

/// Lumps of reef laid dry.
fn lumps() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.55,
        SovereignTextureConfig::DryStone(SovereignDryStoneConfig {
            courses: 5,
            stones_per_course: 4,
            color_stone: Fp3([0.74, 0.58, 0.42]),
            color_stone_alt: Fp3([0.80, 0.50, 0.38]),
            color_gap: Fp3([0.32, 0.23, 0.16]),
            moss_level: Fp64(0.0),
            normal_strength: Fp(4.5),
            ..Default::default()
        }),
    )
}

/// Pale flagstones with sand in their joints.
fn flags() -> SovereignMaterialSettings {
    textured(
        0.92,
        0.0,
        0.40,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 4,
            cols: 4,
            color_stone: Fp3([0.68, 0.55, 0.40]),
            color_mortar: Fp3([0.52, 0.40, 0.27]),
            cell_variance: Fp64(0.12),
            mortar_size: Fp64(0.03),
            chisel_depth: Fp64(0.15),
            bevel: Fp64(0.6),
            normal_strength: Fp(2.2),
            ..Default::default()
        }),
    )
}

fn tiles() -> SovereignMaterialSettings {
    textured(
        0.85,
        0.0,
        0.50,
        SovereignTextureConfig::RoofTile(SovereignRoofTileConfig {
            columns: Fp64(9.0),
            courses: Fp64(6.0),
            cell_variance: Fp64(0.32),
            moss_level: Fp64(0.0),
            color_tile: Fp3([0.62, 0.215, 0.085]),
            color_shadow: Fp3([0.17, 0.050, 0.025]),
            ..Default::default()
        }),
    )
}

/// The plates a hull is sheathed with against the worm, green from the sea.
fn sheathing() -> SovereignMaterialSettings {
    textured(
        0.62,
        0.1,
        0.42,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(5.0),
            shape_profile: Fp64(0.0),
            overlap: Fp64(0.16),
            moss_level: Fp64(0.0),
            color_tile: Fp3([0.17, 0.46, 0.36]),
            color_grout: Fp3([0.30, 0.20, 0.10]),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

fn scales() -> SovereignMaterialSettings {
    textured(
        0.45,
        0.1,
        1.9,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(6.0),
            shape_profile: Fp64(1.0),
            overlap: Fp64(0.35),
            moss_level: Fp64(0.0),
            color_tile: Fp3([0.030, 0.42, 0.38]),
            color_grout: Fp3([0.55, 0.42, 0.10]),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

/// Gilt scrollwork over a whole board, on a painted `ground`.
fn scrolls(ground: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.6,
        0.0,
        1.25,
        SovereignTextureConfig::Truchet(SovereignTruchetConfig {
            scale: Fp64(4.0),
            trace_width: Fp64(0.17),
            trace_relief: Fp64(1.0),
            density: Fp64(1.0),
            color_panel: Fp3(ground),
            color_trace: Fp3([0.90, 0.54, 0.13]),
            color_glow: Fp3([0.0; 3]),
            emissive_intensity: Fp(0.0),
            panel_roughness: Fp(0.7),
            trace_roughness: Fp(0.45),
            trace_metallic: Fp(0.35),
            normal_strength: Fp(4.5),
            ..Default::default()
        }),
    )
}

fn cloth(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.92,
        0.0,
        2.4,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            weave: WeaveKind::Plain,
            thread_count: Fp64(20.0),
            fuzz: Fp64(0.4),
            color_warp: Fp3(color),
            color_weft: Fp3(tint(color, [0.84, 0.82, 0.78])),
            ..Default::default()
        }),
    )
}

fn thatch() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.55,
        SovereignTextureConfig::Thatch(SovereignThatchConfig {
            density: Fp64(14.0),
            layer_count: Fp64(5.0),
            layer_shadow: Fp64(0.55),
            color_straw: Fp3([0.62, 0.44, 0.20]),
            color_shadow: Fp3([0.24, 0.155, 0.065]),
            ..Default::default()
        }),
    )
}
