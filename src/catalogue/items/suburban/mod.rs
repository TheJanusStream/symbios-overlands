//! The Suburban set (#972): Sunday morning, 1958.
//!
//! A subdivision as its own brochure painted it. Low houses under butterfly
//! and folded roofs with a white line round them, walls in mint, butter,
//! coral and powder blue, sandstone where the architect was proud, front
//! doors in tangerine, turquoise and lemon. Screens of breeze blocks, lawns
//! like kidneys, clipped box, a starburst wherever one can be nailed on, and
//! flamingos. Beside it an older bungalow with an honest porch, and at the
//! poor end a silver caravan and a tin roof that are loved no less.
//!
//! [`coats`] is the paint chart; [`house`] builds roofs, windows and doors,
//! [`garden`] what stands before them, [`cars`] what stands in the drive.
//! The street buildings share [`street_sunday`]. Mist and birdsong come from
//! [`fx`], the theme's accent from [`crate::seeded_defaults::room::accent`].

pub mod community_center;
pub mod craftsman_bungalow;
pub mod detached_garage;
pub mod gateway;
pub mod mailbox;
pub mod mini_mart;
pub mod minivan;
pub mod monument;
pub mod picket_fence;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod suburban_house;
pub mod suburban_water_tower;
pub mod swing_set;
// Poor (trailer-lot) variants - the prosperity-Poor end of the theme.
pub mod carport;
pub mod trailer_home;
pub mod yard_junk;

mod cars;
pub(super) mod coats;
pub mod fx;
mod garden;
mod house;
mod street_sunday;
#[cfg(test)]
mod tests;

use super::util::{tile, tiles_per_metre};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBrickConfig, SovereignEnamelConfig, SovereignMaterialSettings,
    SovereignPlankConfig, SovereignTextureConfig,
};
use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established neighbourhood kit - tidy
/// houses and lawns read as a Modest-to-Rich suburb. The poor end is the
/// separate trailer-lot kit ([`trailer_home`], …), tagged `Poor`.
pub(super) const SUB_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the trailer-lot kit - the destitute end of the theme,
/// never picked for a modest or affluent room.
pub(super) const SUB_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

// What the garden arch of the family gates is made of.

pub(super) const BRICK_TAN: [f32; 3] = [0.60, 0.44, 0.32];
pub(super) const WOOD_WHITE: [f32; 3] = [0.88, 0.88, 0.84];
pub(super) const PORCH_WARM: [f32; 3] = [1.0, 0.84, 0.54];

/// Painted timber.
pub(super) fn wood(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.85),
        metallic: Fp(0.0),
        uv_scale: tiles_per_metre(tile::PLANK_BOARD * 4.0),
        texture: SovereignTextureConfig::Plank(SovereignPlankConfig {
            color_wood_light: Fp3(crate::catalogue::items::util::tint(
                color,
                [1.12, 1.12, 1.12],
            )),
            color_wood_dark: Fp3(crate::catalogue::items::util::tint(
                color,
                [0.78, 0.78, 0.78],
            )),
            plank_count: Fp64(4.0),
            knot_density: Fp64(0.15),
            stagger: Fp64(0.0),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Face brick.
pub(super) fn brick(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.85),
        uv_scale: tiles_per_metre(tile::BRICK),
        texture: SovereignTextureConfig::Brick(SovereignBrickConfig {
            color_brick: Fp3(color),
            color_mortar: Fp3([0.80, 0.78, 0.74]),
            scale: Fp64(5.0),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Smooth painted enamel.
pub(super) fn enamel(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.3),
        metallic: Fp(0.5),
        uv_scale: tiles_per_metre(tile::ENAMEL),
        texture: SovereignTextureConfig::Enamel(SovereignEnamelConfig {
            color: Fp3(color),
            gloss_roughness: Fp(0.3),
            metallic: Fp(0.5),
            ..Default::default()
        }),
        ..Default::default()
    }
}
