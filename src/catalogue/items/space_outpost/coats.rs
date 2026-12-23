//! What the outpost is finished in (#972): one palette for every piece of the
//! kit, so that a colony of them reads as one place.
//!
//! It is the colony the painters of 1975 promised: people live here, and it
//! went well. Warm white shells carry it. A triple stripe of red, orange and
//! amber runs round and across everything, gold foil wraps what stands on
//! legs, and sky blue is kept for water. The walls near the ground are
//! printed in layers from the planet's own red soil. One warm light burns in
//! every room, from dusk.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::metal::MetalStyle;
use bevy_symbios_texture::pavers::PaversLayout;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{ageing, finish, glow, quarter_turn, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignAshlarConfig, SovereignCorrugatedConfig, SovereignFabricConfig,
    SovereignGravelConfig, SovereignMaterialSettings, SovereignMetalConfig, SovereignPaversConfig,
    SovereignSolarPanelConfig, SovereignTextureConfig,
};

/// The light of every room and lamp.
pub(super) const WARM: [f32; 3] = [1.0, 0.50, 0.15];

/// The shells' warm white, and the triple stripe.
pub(super) const WHITE: [f32; 3] = [0.84, 0.79, 0.69];
pub(super) const RED: [f32; 3] = [0.50, 0.036, 0.020];
pub(super) const ORANGE: [f32; 3] = [0.95, 0.325, 0.010];
pub(super) const AMBER: [f32; 3] = [0.96, 0.61, 0.055];
pub(super) const SKY: [f32; 3] = [0.10, 0.36, 0.58];
pub(super) const NAVY: [f32; 3] = [0.028, 0.045, 0.085];
/// The planet's own soil, printed into walls.
pub(super) const SOIL_RED: [f32; 3] = [0.50, 0.215, 0.100];

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Coat {
    /// A ceramic shell in large panels, and the same white where a part is
    /// too small to show a seam.
    Shell,
    White,
    /// The stripe's three, and the water's blue.
    Red,
    Orange,
    Amber,
    Sky,
    /// The dark of an opening, a joint, a shadow under a rim.
    Navy,
    /// Bare metal: bellows, rails, tools.
    Silver,
    /// Crumpled gold foil, and plain gold for a rod.
    Foil,
    Gold,
    /// The cloth of an inflated module.
    Cloth,
    /// Solar cells, blue between gold wires.
    Cells,
    /// A wall printed in layers of red soil, and that soil where it is
    /// small.
    Printed,
    Clay,
    /// A yard's six-sided slabs, and the red gravel of a path.
    Hexes,
    Gravel,
    Earth,
    Rubber,
    /// A room behind its glass, lit from dusk; a lamp that burns at every
    /// hour, one that burns from dusk, and a signal's glass.
    Room,
    Lamp,
    NightLamp,
    Signal,
    /// The light on a pane: what a painter draws glass with.
    Glint,
    Bark,
    Leaf,
    Fresh,
    Shade,
    Fruit,
    Blossom,
    /// What fire and years have done to a shell, and to its metal.
    Scorched,
    Faded,
    Rust,
}

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Shell => panels(WHITE),
            Coat::White => finish(WHITE, 0.45, 0.0),
            Coat::Red => finish(RED, 0.62, 0.0),
            Coat::Orange => finish(ORANGE, 0.62, 0.0),
            Coat::Amber => finish(AMBER, 0.62, 0.0),
            Coat::Sky => finish(SKY, 0.4, 0.0),
            Coat::Navy => finish(NAVY, 0.45, 0.0),
            Coat::Silver => finish([0.66, 0.68, 0.70], 0.34, 0.6),
            Coat::Foil => foil(),
            Coat::Gold => finish([0.95, 0.56, 0.12], 0.32, 0.7),
            Coat::Cloth => cloth(WHITE),
            Coat::Cells => cells(),
            Coat::Printed => printed(SOIL_RED),
            Coat::Clay => finish(SOIL_RED, 0.85, 0.0),
            Coat::Hexes => hexes(),
            Coat::Gravel => gravel([0.62, 0.36, 0.21]),
            Coat::Earth => gravel([0.215, 0.105, 0.055]),
            Coat::Rubber => finish([0.030, 0.030, 0.035], 0.85, 0.0),
            Coat::Room => lit_from_dusk(glow(WARM, 1.6)),
            Coat::Lamp => glow(WARM, 1.7),
            Coat::NightLamp => lit_from_dusk(glow(WARM, 1.8)),
            Coat::Signal => glow([1.0, 0.16, 0.02], 1.9),
            Coat::Glint => finish([0.80, 0.90, 0.95], 0.25, 0.0),
            Coat::Bark => finish([0.20, 0.115, 0.060], 0.9, 0.0),
            Coat::Leaf => finish([0.095, 0.290, 0.045], 0.7, 0.0),
            Coat::Fresh => finish([0.270, 0.470, 0.055], 0.7, 0.0),
            Coat::Shade => finish([0.045, 0.155, 0.045], 0.8, 0.0),
            Coat::Fruit => finish([0.97, 0.38, 0.010], 0.45, 0.0),
            Coat::Blossom => finish([0.92, 0.80, 0.74], 0.7, 0.0),
            Coat::Scorched => scorched(),
            Coat::Faded => finish([0.66, 0.57, 0.45], 0.8, 0.0),
            Coat::Rust => finish([0.36, 0.140, 0.055], 0.9, 0.1),
        }
    }
}

/// A shell in panels 1.3 by 2 m, their joints a hair darker than they are.
pub(super) fn panels(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.25,
        SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: 3,
            cols: 2,
            mortar_size: Fp64(0.008),
            bevel: Fp64(0.35),
            cell_variance: Fp64(0.035),
            chisel_depth: Fp64(0.02),
            roughness: Fp64(0.48),
            color_stone: Fp3(color),
            color_mortar: Fp3(tint(color, [0.55, 0.52, 0.50])),
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}

/// Foil, crumpled by the hands that wrapped it.
fn foil() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.7,
        1.3,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Hammered,
            scale: Fp64(16.0),
            roughness: Fp64(0.42),
            metallic: Fp(0.7),
            rust_level: Fp64(0.10),
            color_metal: Fp3([0.96, 0.52, 0.09]),
            color_rust: Fp3([0.78, 0.34, 0.05]),
            normal_strength: Fp(3.5),
            ..Default::default()
        }),
    )
}

/// The tough cloth of a module that is blown up like a balloon.
pub(super) fn cloth(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.6,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(32.0),
            weave_contrast: Fp64(0.25),
            fuzz: Fp64(0.25),
            color_warp: Fp3(color),
            color_weft: Fp3(tint(color, [0.88, 0.87, 0.86])),
            normal_strength: Fp(1.5),
            ..Default::default()
        }),
    )
}

/// Blue cells 0.3 m wide between gold wires.
pub(super) fn cells() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.2,
        1.0 / 1.2,
        SovereignTextureConfig::SolarPanel(SovereignSolarPanelConfig {
            cell_gap: Fp64(0.075),
            color_cell: Fp3([0.018, 0.075, 0.275]),
            color_backing: Fp3([0.90, 0.50, 0.09]),
            color_wire: Fp3([0.80, 0.52, 0.16]),
            glass_roughness: Fp(0.22),
            cell_variance: Fp(0.30),
            ..Default::default()
        }),
    )
}

/// A wall that a machine printed from soil, layer on layer, each 0.125 m.
pub(super) fn printed(color: [f32; 3]) -> SovereignMaterialSettings {
    const LAYERS: f64 = 8.0;
    quarter_turn(textured(
        1.0,
        0.0,
        1.0,
        SovereignTextureConfig::Corrugated(SovereignCorrugatedConfig {
            ridges: Fp64(LAYERS),
            ridge_depth: Fp64(0.55),
            roughness: Fp64(0.92),
            metallic: Fp(0.0),
            rust_level: Fp64(0.30),
            color_metal: Fp3(color),
            color_rust: Fp3(tint(color, [0.80, 0.72, 0.68])),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    ))
}

/// Six-sided slabs of pale fired soil.
fn hexes() -> SovereignMaterialSettings {
    textured(
        1.0,
        0.0,
        0.36,
        SovereignTextureConfig::Pavers(SovereignPaversConfig {
            scale: Fp64(4.0),
            grout_width: Fp64(0.035),
            cell_variance: Fp64(0.09),
            roughness: Fp64(0.85),
            color_stone: Fp3([0.68, 0.53, 0.39]),
            color_grout: Fp3([0.40, 0.235, 0.145]),
            layout: PaversLayout::Hexagonal,
            normal_strength: Fp(1.8),
            ..Default::default()
        }),
    )
}

pub(super) fn gravel(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.8,
        SovereignTextureConfig::Gravel(SovereignGravelConfig {
            scale: Fp64(34.0),
            color_stone: Fp3(color),
            color_dark: Fp3(tint(color, [0.78; 3])),
            color_fines: Fp3(tint(color, [0.92; 3])),
            normal_strength: Fp(1.8),
            ..Default::default()
        }),
    )
}

/// A shell that came down through the air burning: brown streaks over white,
/// and soot in its seams.
fn scorched() -> SovereignMaterialSettings {
    let mut shell = panels([0.60, 0.49, 0.37]);
    shell.uv_scale = Fp(0.45);
    if let SovereignTextureConfig::Ashlar(config) = &mut shell.texture {
        config.cell_variance = Fp64(0.22);
        config.weathering = ageing::corroded(0x51, 1.0);
        // Soot runs in streaks: the pits of rust would read as a hide.
        config.weathering.corrosion.amount = Fp(0.0);
    }
    shell
}
