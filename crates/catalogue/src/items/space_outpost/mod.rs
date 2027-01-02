//! The Space Outpost: the colony that the painters of 1975 promised (#972).
//! People live here, and it went well.
//!
//! White ceramic shells with round corners stand on gold-wrapped legs; bold
//! stripes of red, orange and amber run round everything; inflated modules
//! are held by straps and joined by silver bellows; round portholes glow
//! with a warm people-light from dusk, a cat or a pot plant in some of them;
//! and round badges say in pictures - a planet, a rocket, a leaf - what a
//! door leads to. The garden behind glass is the heart of it.
//!
//! Two kits share it by prosperity: the crewed base ([`OUTPOST_BAND`]) with
//! its habitat dome, and the camp ([`OUTPOST_POOR`]) that a shipwrecked crew
//! has made a home of: a capsule under an awning, an old probe with a table
//! beside it, a canister that grows tomatoes.
//!
//! **The house one walks into**: [`galley_module`], the crew's mess.
//!
//! - `coats`: the palette, one for every piece.
//! - `shells`: what the pieces are built from - rounded cans, stripes,
//!   puffed modules, bellows, portholes, hatches, domes.
//! - `garden`: trees, vines and beds.
//! - `pictures`: the badges.
//! - `eclipse`: the ring gate and the pillar monument that the outpost lends
//!   to the Cyberpunk and the Alien Monolithic worlds.
//! - `street_colony`: the shapes and the palette of the street buildings.
//! - [`fx`]: smoke, vapour and sound.
//!
//! The theme's thin-air accent lives in
//! `overlands_worlds::room::accent`.

pub mod airlock;
pub mod beacon;
pub mod cargo_crate;
pub mod comms_dish;
pub mod desalination_plant;
pub mod galley_module;
pub mod gateway;
pub mod habitat_dome;
pub mod hydroponics;
pub mod landing_pad;
pub mod monument;
pub mod rover;
pub mod solar_array;
pub mod street_block;
mod street_colony;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
// Poor (wreck) variants - the prosperity-Poor end of the theme.
pub mod crash_shelter;
pub mod scrap_canister;
pub mod solar_wreck;

pub mod fx;

mod coats;
pub(super) mod eclipse;
mod garden;
mod pictures;
mod shells;

#[cfg(test)]
mod tests;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established base - a crewed outpost reads as
/// a Modest-to-Rich colony. The poor end of the theme is the separate wreck
/// kit ([`crash_shelter`], …), tagged `Poor`, so a destitute space room grows
/// the camp at the crash site instead.
pub(super) const OUTPOST_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the wreck kit - the destitute end of the theme, never
/// picked for a modest or affluent space room.
pub(super) const OUTPOST_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);
