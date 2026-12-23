//! Nordic / Viking-theme catalogue structures (#972): the carved wharf.
//!
//! The Viking age as it was, bright: pine tarred red-brown or left honey,
//! never black; braids and gripping beasts in relief on it, picked out in
//! ochre red, chalk white, black and yellow; steep roofs of split scales,
//! turf roofs with grass and flowers, rune stones with red-painted cuts,
//! wool in madder and woad. Every ridge ends in a curling beast's head and
//! fire is the light.
//!
//! Two prosperity registers share it: the steading ([`NORDIC_BAND`]) and the
//! croft of a poor room ([`NORDIC_POOR`]: turf house, sod shelter, wood
//! pile).
//!
//! What the pieces are made of has modules of its own: [`coats`] is the
//! palette, [`carving`] cuts and paints (runes, braids, scrolls), [`beasts`]
//! carves heads and sets out birds and goats, [`roofs`] lays keel-curved
//! scale roofs with crossed bargeboards, [`hall`] raises bow-walled houses
//! and hangs their doors, [`hull`] planks a ship, [`arms`] paints shields
//! and lights torches, [`green`] grows grass, and [`fx`] smokes, crackles
//! and moans.

pub mod boathouse;
pub mod drying_rack;
pub mod gateway;
pub mod longship;
pub mod mead_hall;
pub mod monument;
pub mod nordic_ring_fort;
pub mod rune_stones;
pub mod shield_rack;
pub mod signal_beacon;
pub mod stave_church;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod street_wharf;
pub mod totem_pole;
// Poor (croft) variants - the prosperity-Poor end of the theme.
pub mod sod_shelter;
pub mod turf_house;
pub mod wood_pile;

pub mod fx;

// What the pieces are made of.
pub(in crate::catalogue::items) mod arms;
pub(in crate::catalogue::items) mod beasts;
pub(in crate::catalogue::items) mod carving;
pub(in crate::catalogue::items) mod coats;
pub(in crate::catalogue::items) mod green;
pub(in crate::catalogue::items) mod hall;
pub(in crate::catalogue::items) mod hull;
pub(in crate::catalogue::items) mod roofs;

pub(in crate::catalogue::items) use roofs::gable_roof;

use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established kit - carved halls
/// and longships read as a Modest-to-Rich steading. The poor end of the
/// theme is the separate turf-croft kit ([`turf_house`], …), tagged
/// `Poor`, so a destitute Nordic room grows the sod croft instead.
pub(super) const NORDIC_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the turf-croft kit - the destitute end of the
/// theme, never picked for a modest or affluent Nordic room.
pub(super) const NORDIC_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
