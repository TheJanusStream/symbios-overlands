//! Alien-Organic-theme catalogue structures - a living hive-colony of shell,
//! flesh and living light.
//!
//! Two prosperity registers share one xenobiological identity: the established
//! ([`ORGANIC_BAND`]) thriving hive (a chitinous hive, spawning pools, a pod
//! cluster, a fleshy spire, a membrane wall, egg sacs, biolume stalks, a
//! tendril, a spore vent, a creep patch and a parlour one walks into) and the destitute
//! ([`ORGANIC_POOR`]) necrotic kit (a withered hive, husk pods, a rot patch).
//!
//! The whole kit was redrawn as one set (#972), the five street buildings
//! with it: every surface and every grown shape comes from [`growth`], and
//! the street's grammars read theirs from [`street_grown`]. The hive pulses
//! and spores drift over an eerie [`fx`] bed. The theme's green-biolume
//! accent lives in `overlands_worlds::room::accent`.

pub mod biolume_stalk;
pub mod chitinous_hive;
pub mod creep_patch;
pub mod egg_sac;
pub mod fleshy_spire;
pub mod gateway;
pub mod membrane_wall;
pub mod monument;
pub mod nectar_parlour;
pub mod pod_cluster;
pub mod spawning_pools;
pub mod spore_vent;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod tendril;
// Poor (necrotic) variants - the prosperity-Poor end of the theme.
pub mod husk_pods;
pub mod rot_patch;
pub mod withered_hive;

pub mod fx;
mod growth;
mod street_grown;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the thriving hive - a living biolit colony reads
/// as a Modest-to-Rich organism. The poor end of the theme is the separate
/// necrotic kit ([`withered_hive`], …), tagged `Poor`, so a destitute alien
/// room grows the dying colony instead.
pub(super) const ORGANIC_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the necrotic kit - the destitute end of the theme,
/// never picked for a modest or affluent alien room.
pub(super) const ORGANIC_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
