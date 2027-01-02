//! The great city, all its ages at once: the Modern City kit (#972).
//!
//! It is the city its architects left in 1931, and what stood there before.
//! Towers of buff brick and limestone rise in steps to a crown of steel fans;
//! between the windows runs bronze gone green; brownstones keep their stoops
//! and bays, walk-ups their fire escapes and water tanks; and a shore has its
//! concert hall of white shells. The sunburst is the sign of the whole kit:
//! it is on the crowns, the gate, the garage and the bus shelter.
//!
//! Two prosperity registers share that one identity: the established kit
//! ([`CITY_BAND`]), its [`corner_cafe`] to walk into, and the inner city's
//! ([`CITY_POOR`]): [`tenement`], [`corner_store`], [`trash_bags`].
//!
//! What a part is finished in is a `Coat` of `coats`; what the pieces share
//! beyond their walls - sunbursts, globes, eagles, flags, cats - is in
//! `ornament`. Large buildings are grown from the street kinds' own grammar
//! (`masonry` runs it on a fixed lot), so that a landmark and the houses round
//! it are one town. The five street kinds draw from `street_metropolis`: its
//! palette, and the two grammar files of rules that they have in common.
//!
//! The material functions below are the older kit's: [`corner_store`],
//! [`parked_car`] and some pieces of other themes are finished in them.

mod coats;
pub mod corner_cafe;
pub mod dumpster;
pub mod gateway;
pub mod glass_skyscraper;
mod masonry;
pub mod monument;
pub mod office_block;
mod ornament;
pub mod parked_car;
pub mod parking_garage;
pub mod rowhouse_terrace;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_lamp;
pub mod street_low;
mod street_metropolis;
#[cfg(test)]
mod tests;
pub mod traffic_light;
pub mod transit_stop;
pub mod waterfront_concert_hall;
// Poor (inner-city) variants - the prosperity-Poor end of the theme.
pub mod corner_store;
pub mod tenement;
pub mod trash_bags;

pub mod fx;

use bevy_symbios_texture::metal::MetalStyle;

use super::util::{tile, tiles_per_metre};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignBrickConfig, SovereignConcreteConfig, SovereignEnamelConfig,
    SovereignMaterialSettings, SovereignMetalConfig, SovereignTextureConfig,
};
use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established downtown kit - glass towers
/// and clean concrete read as a Modest-to-Rich district. The poor end is
/// the separate inner-city kit ([`tenement`], …), tagged `Poor`.
pub(super) const CITY_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the inner-city kit - the destitute end of the theme,
/// never picked for a modest or affluent room.
pub(super) const CITY_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

/// Board-formed concrete - parking decks, cores, plinths, planters.
pub(super) fn concrete(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.9),
        uv_scale: tiles_per_metre(tile::CONCRETE),
        texture: SovereignTextureConfig::Concrete(SovereignConcreteConfig {
            color_base: Fp3(color),
            formwork_lines: Fp64(5.0),
            formwork_depth: Fp64(0.1),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Brushed structural steel - mullions, poles, canopies, railings.
pub(super) fn steel(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.4),
        metallic: Fp(0.85),
        uv_scale: tiles_per_metre(tile::METAL),
        texture: SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::Brushed,
            color_metal: Fp3(color),
            color_rust: Fp3([0.30, 0.20, 0.12]),
            roughness: Fp64(0.4),
            metallic: Fp(0.85),
            rust_level: Fp64(0.04),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Smooth painted enamel - car bodies, dumpsters, signal housings, shelter
/// frames. Glossy automotive finish.
pub(super) fn enamel(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.25),
        metallic: Fp(0.5),
        uv_scale: tiles_per_metre(tile::ENAMEL),
        texture: SovereignTextureConfig::Enamel(SovereignEnamelConfig {
            color: Fp3(color),
            gloss_roughness: Fp(0.25),
            metallic: Fp(0.5),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Red brick - the body of tenements, corner stores, office bases.
pub(super) fn brick(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.85),
        uv_scale: tiles_per_metre(tile::BRICK),
        texture: SovereignTextureConfig::Brick(SovereignBrickConfig {
            color_brick: Fp3(color),
            color_mortar: Fp3([0.72, 0.70, 0.66]),
            scale: Fp64(5.0),
            cell_variance: Fp64(0.2),
            ..Default::default()
        }),
        ..Default::default()
    }
}

// Glass + concrete palette.
pub(super) const BRICK_RED: [f32; 3] = [0.48, 0.25, 0.19];

// Street-furniture colours.
pub(super) const TIRE_BLACK: [f32; 3] = [0.06, 0.06, 0.07];

// Emissive trim colours.
pub(super) const LAMP_WARM: [f32; 3] = [1.0, 0.86, 0.58];
pub(super) const SIGNAL_GREEN: [f32; 3] = [0.20, 0.95, 0.35];
