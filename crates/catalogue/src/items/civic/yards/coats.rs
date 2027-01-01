//! What the yards' pieces are finished in: the shared street palette
//! ([`civic`]) and the few things only a yard has - peeled
//! robinia, sand, cast concrete, a clipped hedge.

use super::super::coats as civic;
use bevy_symbios_texture::foliage::FoliageConfig;
use bevy_symbios_texture::metal::MetalStyle;

use crate::items::util::{ageing, leafage, quarter_turn, soil, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignConcreteConfig, SovereignFabricConfig, SovereignMaterialSettings,
    SovereignMetalConfig, SovereignPlankConfig, SovereignSandConfig, SovereignTextureConfig,
};

pub(super) use civic::{Dye, Wood};

/// What a part is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Coat {
    /// A coat of the shared street palette.
    Street(civic::Coat),
    /// Robinia, peeled and gone silver where the sun reaches it, its grain
    /// along every round part.
    Trunk,
    /// Dry sand with the rake's lines in it, and sand that holds a shape.
    RakedSand,
    DampSand,
    /// Robinia oiled brown, for what is carved.
    Carved,
    /// A carpet's ground: wool, dyed with madder, out of the sun till now.
    Carpet,
    /// Cast concrete that has stood in the rain.
    Concrete,
    /// Steel sheet with round holes punched through it.
    Punched,
    /// Upright boards in a soft blue that sun and rain have been at.
    Painted,
    /// Dug earth.
    Earth,
    /// Hornbeam, clipped in June and a little grown since.
    Hedge,
}

/// Honest paint, as on a child's spade.
pub(super) const RED: Coat = paint([0.66, 0.075, 0.040]);
pub(super) const BLUE: Coat = paint([0.045, 0.190, 0.460]);
pub(super) const YELLOW: Coat = paint([0.90, 0.60, 0.050]);

pub(super) const IRON: Coat = Coat::Street(civic::Coat::Iron);
pub(super) const MOSS: Coat = Coat::Street(civic::Coat::Moss);
/// Corrugated sheet, as on a hut's roof.
pub(super) const SHEET: Coat = Coat::Street(civic::Coat::Sheet);
/// Pine boards put in this year.
pub(super) const NEW_BOARDS: Coat = boards(Wood::New, 0.10);
pub(super) const DARK: Coat = Coat::Street(civic::Coat::Dark);
/// The green every iron post of a yard was painted once.
pub(super) const GREEN: Coat = paint([0.060, 0.160, 0.095]);
pub(super) const WICKER: Coat = Coat::Street(civic::Coat::Burlap(1.0));
pub(super) const STEEL: Coat = Coat::Street(civic::Coat::Tin);
pub(super) const ROPE: Coat = Coat::Street(civic::Coat::Rope);
pub(super) const NEW_WOOD: Coat = plain(Wood::New);

/// A small plain thing in its own colour.
pub(super) const fn paint(color: [f32; 3]) -> Coat {
    Coat::Street(civic::Coat::Paint(color))
}

/// Wood too small for a grain.
pub(super) const fn plain(wood: Wood) -> Coat {
    Coat::Street(civic::Coat::Plain(wood))
}

/// Cloth after a hundred washings.
pub(super) const fn washed(dye: Dye) -> Coat {
    Coat::Street(civic::Coat::Washed(dye))
}

/// Boards this wide, lying.
pub(super) const fn boards(wood: Wood, wide: f32) -> Coat {
    Coat::Street(civic::Coat::Boards(wood, wide))
}

const SAND: [f32; 3] = [0.80, 0.645, 0.430];

impl From<Coat> for SovereignMaterialSettings {
    fn from(coat: Coat) -> Self {
        match coat {
            Coat::Street(coat) => coat.into(),
            Coat::Trunk => quarter_turn(trunk([0.60, 0.450, 0.285], [0.345, 0.225, 0.120])),
            Coat::Carved => quarter_turn(trunk([0.400, 0.205, 0.085], [0.190, 0.085, 0.030])),
            Coat::Carpet => carpet(),
            Coat::Concrete => concrete(),
            Coat::Punched => punched(),
            Coat::Earth => soil(),
            Coat::Hedge => hedge(),
            Coat::Painted => painted([0.235, 0.400, 0.470]),
            Coat::RakedSand => sand(SAND, 0.80, 2.4),
            Coat::DampSand => sand(tint(SAND, [0.66, 0.61, 0.55]), 0.93, 0.5),
        }
    }
}

/// A trunk's face: the grain and the long cracks, and no joint.
fn trunk(light: [f32; 3], dark: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.82,
        0.0,
        2.0,
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(3.0),
            joint_width: Fp64(0.012),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.20),
            color_wood_light: Fp3(light),
            color_wood_dark: Fp3(dark),
            normal_strength: Fp(2.0),
            ..Default::default()
        }),
    )
}

fn painted(color: [f32; 3]) -> SovereignMaterialSettings {
    const WIDE: f32 = 0.125;
    const COUNT: f32 = 4.0;
    quarter_turn(textured(
        0.75,
        0.0,
        1.0 / (WIDE * COUNT),
        SovereignTextureConfig::Plank(SovereignPlankConfig {
            plank_count: Fp64(COUNT.into()),
            stagger: Fp64(0.0),
            knot_density: Fp64(0.0),
            color_wood_light: Fp3(color),
            color_wood_dark: Fp3(tint(color, [0.80, 0.82, 0.84])),
            normal_strength: Fp(2.4),
            ..Default::default()
        }),
    ))
}

fn hedge() -> SovereignMaterialSettings {
    leafage(
        FoliageConfig::default(),
        0.045,
        [
            [0.020, 0.052, 0.012],
            [0.120, 0.250, 0.045],
            [0.220, 0.360, 0.070],
        ],
    )
}

fn carpet() -> SovereignMaterialSettings {
    let wool = [0.330, 0.050, 0.035];
    textured(
        0.95,
        0.0,
        3.2,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(28.0),
            fuzz: Fp64(0.6),
            color_warp: Fp3(wool),
            color_weft: Fp3(tint(wool, [0.74; 3])),
            ..Default::default()
        }),
    )
}

fn concrete() -> SovereignMaterialSettings {
    textured(
        0.90,
        0.0,
        0.7,
        SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3([0.375, 0.370, 0.340]),
            color_pit: Fp3([0.215, 0.205, 0.185]),
            formwork_lines: Fp64(0.0),
            formwork_depth: Fp64(0.0),
            pit_density: Fp64(0.14),
            weathering: ageing::stained(0x62, 0.45),
            normal_strength: Fp(1.8),
            ..Default::default()
        }),
    )
}

fn punched() -> SovereignMaterialSettings {
    textured(
        0.48,
        0.5,
        2.5,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Perforated,
            scale: Fp64(14.0),
            hole_size: Fp64(0.58),
            color_metal: Fp3([0.46, 0.475, 0.48]),
            rust_level: Fp64(0.0),
            ..Default::default()
        }),
    )
}

/// Sand: its hollows darker by the share `trough`, `deep` their relief.
fn sand(color: [f32; 3], trough: f32, deep: f32) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.1,
        SovereignTextureConfig::Sand(SovereignSandConfig {
            color_crest: Fp3(color),
            color_trough: Fp3(tint(color, [trough; 3])),
            ripple_count: Fp64(17.0),
            ripple_warp: Fp64(0.35),
            normal_strength: Fp(deep),
            ..Default::default()
        }),
    )
}
