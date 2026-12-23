//! The Roadside set (#972): the old highway at dusk, 1956.
//!
//! Every building of the strip is its own sign, drawn to be read through a
//! windscreen from forty metres: a wing of light on slanting legs, a coffee
//! pot one can live in, a zigzag of a roof, a railway car of stainless steel,
//! a sauropod as tall as the tower it looks into. Enamel in cherry, mint and
//! cream with the sunset's three stripes, bright bands of steel, glass one
//! sees stools through, neon that draws pictures and never a word, and red
//! dust in the lee of it all. The established strip is [`ROADSIDE_BAND`]; the
//! produce stand, the coffee pot and the drums, [`ROADSIDE_POOR`], are what
//! people made of what the strip left over.
//!
//! [`coats`] is the paint chart; [`signs`] cuts boards, bends neon and lets
//! bulbs chase one another; [`streamline`] runs walls round corners;
//! [`cars`], [`figures`] and [`desert`] stand about. The street buildings
//! share [`street_strip`]. Road hum, neon buzz and dust come from [`fx`], the
//! theme's accent from [`crate::seeded_defaults::room::accent`].

pub mod billboard;
pub mod fuel_pump;
pub mod gas_station;
pub mod gateway;
pub mod guardrail;
pub mod monument;
pub mod motel;
pub mod overlook_tower;
pub mod road_sign;
pub mod roadside_diner;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod traffic_cone;
pub mod vending_machine;
// The poor end of the strip.
pub mod boarded_shack;
pub mod oil_drums;
pub mod produce_stand;

mod cars;
mod coats;
mod desert;
mod figures;
mod signs;
mod streamline;
mod street_strip;
#[cfg(test)]
mod tests;

pub mod fx;

use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established strip - a working stop reads as
/// Modest to Rich. The poor end of the theme is the separate kit of
/// [`ROADSIDE_POOR`].
pub(super) const ROADSIDE_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for what stands on the shoulder of the road ([`produce_stand`],
/// [`boarded_shack`], [`oil_drums`]), never picked for a modest or affluent
/// roadside room.
pub(super) const ROADSIDE_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);
