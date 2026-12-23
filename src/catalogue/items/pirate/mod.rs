//! Pirate-theme catalogue structures (#972): the free port that robbed a
//! galleon and lived in it.
//!
//! A harbour town of the islands, built of its own prizes. The sterns of
//! captured ships are its house fronts, their galleries gilt and their
//! windows leaded; hulls turned over are its roofs, masts its posts, sails
//! its awnings. Between them stands coral stone washed white and pink under
//! turquoise shutters. Its signs are figures: a mermaid, a kraken's arm, a
//! parrot, the sun with a face. By night the ship's lanterns burn amber.
//!
//! `coastal_resort` is the same water under a holiday sky, and the two are
//! told apart by what they are made of: here everything was a ship first,
//! painted sea blue and red, carved, gilded, patched with rope and canvas.
//!
//! Two prosperity registers share it: the working port ([`PORT_BAND`]) and
//! what the sea left on a poor room's beach ([`PORT_POOR`]: a broken ship
//! that is lived in, an empty cage with a parrot in it, a wreck's ribs).
//!
//! What the pieces are made of has modules of its own: [`coats`] is the
//! palette, [`hull`] planks a ship and turns her over, [`stern`] raises her
//! galleries, [`rig`] has what came down from the masts, [`figures`] carves,
//! [`guns`] casts, [`cargo`] unpacks the holds, [`port`] lays coral stone,
//! and [`fx`] smokes and creaks. [`lent`] is what other kits borrow.

pub mod careening_slip;
pub mod gateway;
pub mod harbour_battery;
pub mod harbour_tavern;
pub mod headland_redoubt;
pub mod longboat;
pub mod monument;
pub mod powder_magazine;
pub mod prize_warehouse;
pub mod quay_capstan;
pub mod rum_tuns;
pub mod signal_mast;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod street_port;
// Poor variants - the prosperity-Poor end of the theme.
pub mod gibbet_cage;
pub mod rotting_hulk;
pub mod tideline_bones;

pub mod fx;

// What the pieces are made of.
pub(in crate::catalogue::items) mod cargo;
pub(in crate::catalogue::items) mod coats;
pub(in crate::catalogue::items) mod figures;
pub(in crate::catalogue::items) mod guns;
pub(in crate::catalogue::items) mod hull;
pub(in crate::catalogue::items) mod lent;
pub(in crate::catalogue::items) mod port;
pub(in crate::catalogue::items) mod rig;
pub(in crate::catalogue::items) mod stern;

pub(in crate::catalogue::items) use lent::*;

use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the working port: a garrison, a bonded
/// warehouse and prizes to careen read as Modest to Rich.
pub(super) const PORT_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// The poor end: what the sea left on the beach, and who lives in it.
pub(super) const PORT_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
