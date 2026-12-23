//! Medieval-theme catalogue structures - a page from a book of hours: a
//! white castle under blue cones, a town of oak frames and painted daub
//! beneath it, banners in red, blue and gold.
//!
//! Two prosperity registers share one identity: the established
//! ([`MEDIEVAL_BAND`]) burgh ([`medieval_castle`], [`lake_castle`] and
//! [`medieval_hill_fort`], a [`watchtower`], a [`chapel`], a [`market_hall`],
//! a [`blacksmith`], a [`well_house`], a [`trade_stall`], a [`handcart`], a
//! [`barrel_stack`] and a [`banner_pole`]) and the destitute
//! ([`MEDIEVAL_POOR`]) cottar kit ([`wattle_hovel`], [`lean_to`],
//! [`kindling_pile`]).
//!
//! The whole kit was redrawn as one set (#972), the five street buildings
//! with it. Every surface comes from [`coats`]; frames, roofs, windows and
//! lanterns from [`carpentry`]; towers, cones, corbels and pointed windows
//! from [`stonework`]; shields, banners and weathervanes, with the lily, the
//! lion's head, the star and the chevron on them, from [`heraldry`]; casks,
//! sacks, bread and firewood from [`stores`]; and the street's grammars read
//! theirs from [`street_town`]. The forge's smoke and sparks, the hearth's
//! smoke and the fire's crackle come from [`fx`]. The theme's cool steel-blue
//! light accent lives in [`crate::seeded_defaults::room::accent`].

pub mod lake_castle;
pub mod medieval_castle;
pub mod medieval_hill_fort;
pub mod monument;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod watchtower;
// The theme's bespoke social gateway (#760) - the walk-through Town Gate.
pub mod gateway;
// Established (town) secondaries + props.
pub mod banner_pole;
pub mod barrel_stack;
pub mod blacksmith;
pub mod chapel;
pub mod handcart;
pub mod market_hall;
pub mod trade_stall;
pub mod well_house;
// Poor (cottar) variants - the prosperity-Poor end of the theme.
pub mod kindling_pile;
pub mod lean_to;
pub mod wattle_hovel;

pub(in crate::catalogue::items) mod carpentry;
pub(in crate::catalogue::items) mod coats;
pub mod fx;
pub(in crate::catalogue::items) mod heraldry;
pub(in crate::catalogue::items) mod stonework;
pub(super) mod stores;
mod street_town;

use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established town kit - white walls, a
/// smith and a market read as a Modest-to-Rich burgh. The poor end of the
/// theme is the separate cottar kit ([`wattle_hovel`], …), tagged `Poor`,
/// so a destitute Medieval room grows the daub hovel instead.
pub(super) const MEDIEVAL_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the cottar kit - the destitute end of the theme,
/// never picked for a modest or affluent Medieval room.
pub(super) const MEDIEVAL_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
