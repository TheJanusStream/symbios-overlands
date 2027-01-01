//! What a square's pieces are finished in beside the shared street palette
//! ([`super::super::coats`]): a city's granite, in setts and in slabs.

use crate::items::util::{finish, from_dusk, glow, soil, textured, tint};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBrickConfig, SovereignCobblestoneConfig, SovereignMaterialSettings,
    SovereignStuccoConfig, SovereignTextureConfig,
};

use super::super::coats::Coat;

/// What a part of a square's piece is finished in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Finish {
    /// One of the shared street pieces'.
    Of(Coat),
    /// Small granite setts, a hand's breadth each, laid in courses.
    Setts,
    /// A granite slab, sawn and walked smooth, and a darker one.
    Granite,
    DarkGranite,
    /// The red one from the Elbe, and a grey one that hands have polished.
    RedGranite,
    Polished,
    /// Stones as small as a thumb, pale or dark, as pictures are laid of.
    Pale,
    Dark,
    Soil,
    /// Cast iron under a dark green paint, many coats of it.
    CastGreen,
    /// Milk glass, white by day and warm from dusk.
    MilkGlass,
}

/// Granite's colour in the sun: grey with a little warmth in it.
const GRANITE: [f32; 3] = [0.370, 0.350, 0.320];

impl From<Coat> for Finish {
    fn from(coat: Coat) -> Self {
        Self::Of(coat)
    }
}

impl From<Finish> for SovereignMaterialSettings {
    fn from(worn: Finish) -> Self {
        match worn {
            Finish::Of(coat) => coat.into(),
            Finish::Setts => setts(),
            Finish::Granite => granite(GRANITE),
            Finish::DarkGranite => granite(tint(GRANITE, [0.70, 0.71, 0.74])),
            Finish::RedGranite => granite([0.300, 0.190, 0.155]),
            Finish::Polished => finish(tint(GRANITE, [0.62, 0.63, 0.66]), 0.16, 0.0),
            Finish::Pale => mosaic([0.50, 0.46, 0.385], 0.10),
            Finish::Dark => mosaic([0.072, 0.070, 0.072], 0.022),
            Finish::Soil => soil(),
            Finish::CastGreen => finish([0.052, 0.205, 0.120], 0.42, 0.1),
            Finish::MilkGlass => from_dusk(SovereignMaterialSettings {
                base_color: Fp3([0.70, 0.68, 0.60]),
                ..glow([1.0, 0.70, 0.36], 1.4)
            }),
        }
    }
}

/// Setts of 10 cm in courses, sixteen to the tile.
fn setts() -> SovereignMaterialSettings {
    textured(
        0.86,
        0.0,
        1.0 / 1.6,
        SovereignTextureConfig::Brick(SovereignBrickConfig {
            scale: Fp64(16.0),
            aspect_ratio: Fp64(1.0),
            row_offset: Fp64(0.5),
            mortar_size: Fp64(0.085),
            bevel: Fp64(0.9),
            cell_variance: Fp64(0.040),
            color_brick: Fp3([0.215, 0.205, 0.192]),
            color_mortar: Fp3([0.100, 0.090, 0.074]),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

fn granite(color: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.80,
        0.0,
        1.1,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3(color),
            color_shadow: Fp3(tint(color, [0.62, 0.62, 0.64])),
            scale: Fp64(14.0),
            normal_strength: Fp(0.8),
            ..Default::default()
        }),
    )
}

fn mosaic(color: [f32; 3], varied: f64) -> SovereignMaterialSettings {
    textured(
        0.84,
        0.0,
        1.0 / 0.6,
        SovereignTextureConfig::Cobblestone(SovereignCobblestoneConfig {
            scale: Fp64(12.0),
            gap_width: Fp64(0.09),
            cell_variance: Fp64(varied),
            color_stone: Fp3(color),
            color_mud: Fp3([0.20, 0.175, 0.145]),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}
