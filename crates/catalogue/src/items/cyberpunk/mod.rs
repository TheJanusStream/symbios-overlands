//! Cyberpunk: the vertical night market (#972) - a city that kept building on
//! top of itself.
//!
//! Its walls are concrete in a warm rose grey, petrol-green enamel and mint
//! tile, all streaked by rain, so that it reads by day; on every ledge stands
//! or hangs what somebody keeps there: a shop, a garden in a box, ducts in
//! bundles, coolers, water tanks, washing, a shrine with its incense. Red
//! lacquer, chrome and wet black glass between. By night it is lit by paper
//! lanterns, one ember red beside every cold tube, and by its signs, which
//! are pictures in neon - a koi, a fan, a bowl of noodles, a crane, an eye, a
//! fox's mask, a whale swimming through a house - and never words.
//!
//! - **The great buildings** ([`CYBER_BAND`]): [`neon_megatower`], the
//!   landmark, [`data_spire`], [`arcade_block`], [`holo_billboard`],
//!   [`parking_stack`]; each one grammar over the shapes its streets are made
//!   of ([`towers`], [`street_market`]). [`neon_dock`] is the shore's.
//! - **The house one walks into**: [`noodle_bar`].
//! - **The poor quarter** ([`CYBER_POOR`]): [`scrap_shanty`],
//!   [`container_stack`], [`tarp_shelter`] and their props - lived in, not
//!   wrecked.
//! - **The street**: five buildings for any footprint, [`street_house`],
//!   [`street_block`], [`street_low`], [`street_detached`], [`street_hall`].
//!
//! **What it is made with.** [`coats`] names every surface, [`market`] the
//! things on the ledges, [`tubes`] the drawings in neon tube. A piece of the
//! market is a few hundred small parts; [`pack::packed`] writes them as one
//! mass that costs one draw for each coat, so a new colour costs more than a
//! hundred parts in an old one.
//!
//! **How strong a light may be.** With HDR and bloom a glowing surface clips
//! to white once colour times strength passes 1 in a channel, a broad face
//! far sooner than a thin tube. So a tube of gas runs hot, a paper lantern
//! and a lit room stay near 2, and nothing broader than a lantern glows.

pub mod arcade_block;
pub mod cable_arch;
pub mod data_spire;
pub mod drone_perch;
pub mod gateway;
pub mod holo_billboard;
pub mod monument;
pub mod neon_dock;
pub mod neon_kiosk;
pub mod neon_megatower;
pub mod noodle_bar;
pub mod parking_stack;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
mod street_market;
// The poor quarter's pieces.
pub mod busted_terminal;
pub mod container_stack;
pub mod ewaste_pile;
pub mod scrap_shanty;
pub mod tarp_shelter;

mod coats;
pub mod fx;
mod market;
mod pack;
#[cfg(test)]
mod tests;
mod towers;
mod tubes;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Who the market's neon pieces are for: a settlement that is at least modest.
pub(super) const CYBER_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// The poor quarter's band, never picked for a modest or rich room.
pub(super) const CYBER_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);
