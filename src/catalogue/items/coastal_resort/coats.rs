//! What the season of 1925 is finished in (#972): one palette for every
//! piece of the kit, so that a row of them reads as one town by the sea.
//!
//! It is a travel poster of the Riviera. Walls are stucco in the colours of
//! ices - peach, shell pink, pistachio, cream, sky - and everything on them
//! is white, piped on as on a wedding cake. Domes are turquoise scales, cloth
//! is striped with white, gold is a ball on a spike. By night strings of
//! round bulbs burn warm. The poor hamlet has the same colours, long after:
//! driftwood, blue shutters the sun has bleached, floats and nets.
//!
//! A surface with a texture leaves its base colour white and lets the
//! texture carry the colour, for a base colour multiplies its texture.

use bevy_symbios_texture::encaustic::EncausticPattern;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{finish, glow, quarter_turn, textured, tile, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignEncausticConfig, SovereignFabricConfig, SovereignMaterialSettings,
    SovereignPlankConfig, SovereignSandConfig, SovereignShingleConfig, SovereignStuccoConfig,
    SovereignTextureConfig,
};

/// A colour of the season, whatever wears it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Hue {
    White,
    Cream,
    Peach,
    Shell,
    Pistachio,
    Sky,
    Lemon,
    /// The strong second colour of the set, and its pale sister.
    Turquoise,
    Aqua,
    /// The accents, in small amounts.
    Coral,
    Rose,
    /// The dark: the blue of deep water.
    Deep,
    /// The hamlet's: blue and pink the sun has bleached, bare drift.
    OldBlue,
    OldPink,
    OldWhite,
    Drift,
    /// Varnished wood, and a deck scrubbed pale.
    Teak,
    Deck,
}

impl Hue {
    pub const fn rgb(self) -> [f32; 3] {
        match self {
            Hue::White => [0.93, 0.89, 0.81],
            Hue::Cream => [0.91, 0.75, 0.49],
            Hue::Peach => [0.90, 0.51, 0.28],
            Hue::Shell => [0.88, 0.44, 0.41],
            Hue::Pistachio => [0.49, 0.70, 0.40],
            Hue::Sky => [0.36, 0.63, 0.78],
            Hue::Lemon => [0.93, 0.70, 0.20],
            Hue::Turquoise => [0.030, 0.42, 0.43],
            Hue::Aqua => [0.30, 0.70, 0.66],
            Hue::Coral => [0.84, 0.150, 0.105],
            Hue::Rose => [0.86, 0.24, 0.33],
            Hue::Deep => [0.018, 0.105, 0.17],
            Hue::OldBlue => [0.13, 0.32, 0.46],
            Hue::OldPink => [0.62, 0.32, 0.28],
            Hue::OldWhite => [0.62, 0.58, 0.50],
            Hue::Drift => [0.42, 0.34, 0.26],
            Hue::Teak => [0.46, 0.21, 0.075],
            Hue::Deck => [0.70, 0.54, 0.35],
        }
    }
}

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Coat {
    /// Fine stucco, for walls.
    Stucco(Hue),
    /// Flat paint, for all that is too small to show a texture.
    Paint(Hue),
    /// Painted boards this wide, lying and upright.
    Lying(Hue, f32),
    Upright(Hue, f32),
    /// Canvas and cotton.
    Cloth(Hue),
    /// Scale-shaped tiles, on domes and turrets.
    Scales(Hue),
    /// Weathered shakes, the hamlet's roofs.
    Shakes,
    /// Terrace tiles: cream octagons with a turquoise square between them.
    Terrace,
    Gold,
    Brass,
    Iron,
    /// A bulb, a globe of milk glass, and the lamp of a lighthouse.
    Bulb,
    Globe,
    Beam,
    /// A room behind a window: lit from dusk, and never lit.
    Room,
    Dark,
    Mirror,
    Water,
    Foam,
    /// A palm's trunk, its leaves in two greens, its dates.
    Trunk,
    Leaf,
    LightLeaf,
    Dates,
    /// Oleander in flower.
    Bloom,
    Straw,
    Rope,
    Net,
    Sand,
    Rust,
}

/// The short names of what is used most.
pub(in crate::catalogue::items) const WHITE: Coat = Coat::Paint(Hue::White);
pub(in crate::catalogue::items) const TURQUOISE: Coat = Coat::Paint(Hue::Turquoise);
pub(in crate::catalogue::items) const CORAL: Coat = Coat::Paint(Hue::Coral);
pub(in crate::catalogue::items) const LEMON: Coat = Coat::Paint(Hue::Lemon);

/// The light of the season's bulbs.
pub(in crate::catalogue::items) const WARM: [f32; 3] = [1.0, 0.56, 0.20];

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Stucco(hue) => stucco(hue),
            Coat::Paint(hue) => finish(hue.rgb(), 0.62, 0.0),
            Coat::Lying(hue, wide) => boards(hue, wide),
            Coat::Upright(hue, wide) => quarter_turn(boards(hue, wide)),
            Coat::Cloth(hue) => cloth(hue.rgb()),
            Coat::Scales(hue) => scales(hue),
            Coat::Shakes => shakes(),
            Coat::Terrace => terrace(),
            Coat::Gold => finish([1.0, 0.66, 0.21], 0.34, 0.60),
            Coat::Brass => finish([0.92, 0.58, 0.20], 0.32, 0.70),
            Coat::Iron => finish([0.16, 0.20, 0.22], 0.5, 0.4),
            Coat::Bulb => glow(WARM, 2.4),
            Coat::Globe => glow([1.0, 0.62, 0.28], 1.9),
            Coat::Beam => glow([1.0, 0.72, 0.30], 3.4),
            Coat::Room => lit_from_dusk(glow([1.0, 0.56, 0.24], 1.5)),
            Coat::Dark => finish([0.035, 0.075, 0.090], 0.8, 0.0),
            Coat::Mirror => finish([0.62, 0.78, 0.82], 0.10, 0.80),
            Coat::Water => super::water([0.05, 0.50, 0.55]),
            Coat::Foam => finish([0.90, 0.92, 0.88], 0.7, 0.0),
            Coat::Trunk => trunk(),
            Coat::Leaf => finish([0.050, 0.215, 0.060], 0.65, 0.0),
            Coat::LightLeaf => finish([0.19, 0.37, 0.075], 0.65, 0.0),
            Coat::Dates => finish([0.85, 0.34, 0.045], 0.6, 0.0),
            Coat::Bloom => finish([0.90, 0.20, 0.36], 0.7, 0.0),
            Coat::Straw => finish([0.83, 0.62, 0.30], 0.9, 0.0),
            Coat::Rope => finish([0.72, 0.56, 0.33], 0.95, 0.0),
            Coat::Net => finish([0.30, 0.40, 0.36], 0.95, 0.0),
            Coat::Sand => sand(),
            Coat::Rust => finish([0.42, 0.155, 0.055], 0.85, 0.1),
        }
    }
}

fn stucco(hue: Hue) -> SovereignMaterialSettings {
    let color = hue.rgb();
    textured(
        0.88,
        0.0,
        0.45,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.90, 0.84, 0.80])),
            scale: Fp64(6.0),
            normal_strength: Fp(0.9),
            ..Default::default()
        }),
    )
}

/// Boards `wide` metres each in unbroken lengths; paint hides the grain that
/// bare wood shows.
fn boards(hue: Hue, wide: f32) -> SovereignMaterialSettings {
    const COUNT: f32 = 4.0;
    let color = hue.rgb();
    let bare = matches!(hue, Hue::Drift | Hue::Teak | Hue::Deck);
    let old = matches!(hue, Hue::OldBlue | Hue::OldPink | Hue::OldWhite);
    let (deep, knots) = match (bare, old) {
        (true, _) => ([0.62, 0.57, 0.52], 0.14),
        (_, true) => ([0.60, 0.60, 0.62], 0.06),
        _ => ([0.82, 0.80, 0.78], 0.0),
    };
    textured(
        0.8,
        0.0,
        1.0 / (wide * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(knots),
            joint_width: Fp64(0.08),
            color_wood_light: Fp3(tint(color, [1.06; 3])),
            color_wood_dark: Fp3(tint(color, deep)),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

fn cloth(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        3.0,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(16.0),
            fuzz: Fp64(0.3),
            color_warp: Fp3(color),
            color_weft: Fp3(tint(color, [0.88; 3])),
            normal_strength: Fp(0.8),
            ..Default::default()
        }),
    )
}

/// Glazed tiles a hand across, laid like a fish's scales.
fn scales(hue: Hue) -> SovereignMaterialSettings {
    let color = hue.rgb();
    textured(
        0.72,
        0.0,
        1.0 / 1.5,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(6.0),
            shape_profile: Fp64(1.0),
            overlap: Fp64(0.42),
            moss_level: Fp64(0.0),
            color_tile: Fp3(color),
            color_grout: Fp3(tint(color, [0.30, 0.36, 0.45])),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

fn shakes() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0 / 1.7,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(7.0),
            shape_profile: Fp64(0.05),
            overlap: Fp64(0.35),
            moss_level: Fp64(0.12),
            color_tile: Fp3([0.36, 0.31, 0.26]),
            color_grout: Fp3([0.10, 0.085, 0.075]),
            normal_strength: Fp(4.0),
            ..Default::default()
        }),
    )
}

fn terrace() -> SovereignMaterialSettings {
    const TILES: f32 = 4.0;
    textured(
        0.72,
        0.0,
        1.0 / (0.42 * TILES),
        SovereignTextureConfig::Encaustic(SovereignEncausticConfig {
            pattern: EncausticPattern::Octagon,
            scale: Fp64(TILES.into()),
            grout_width: Fp64(0.03),
            color_a: Fp3([0.86, 0.73, 0.53]),
            color_b: Fp3([0.07, 0.42, 0.42]),
            color_grout: Fp3([0.52, 0.42, 0.30]),
            normal_strength: Fp(1.0),
            ..Default::default()
        }),
    )
}

/// The stumps of old leaves, ring over ring up a date palm.
fn trunk() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0 / 0.9,
        SovereignTextureConfig::Shingle(SovereignShingleConfig {
            scale: Fp64(5.0),
            shape_profile: Fp64(0.75),
            overlap: Fp64(0.30),
            moss_level: Fp64(0.0),
            color_tile: Fp3([0.40, 0.27, 0.16]),
            color_grout: Fp3([0.14, 0.085, 0.05]),
            normal_strength: Fp(5.0),
            ..Default::default()
        }),
    )
}

fn sand() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.0 / tile::SAND,
        SovereignTextureConfig::Sand(SovereignSandConfig {
            color_crest: Fp3([0.86, 0.68, 0.44]),
            color_trough: Fp3([0.74, 0.56, 0.34]),
            ripple_count: Fp64(11.0),
            ..Default::default()
        }),
    )
}
