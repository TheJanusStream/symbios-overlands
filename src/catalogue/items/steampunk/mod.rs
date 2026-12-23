//! Steampunk-theme catalogue structures: the world's fair of brass (#972),
//! the great exhibition of 1889 as if clockwork had won.
//!
//! Its ironwork is a plant: verdigris stems that whip and curl, lamps that
//! hang as lilies. Its glass opens as a peacock's fan does, amber at the
//! heart and blue at the rim. Its walls are cream tiles banded in oxblood,
//! its roofs copper gone pale; and every wheel turns another, in true mesh.
//!
//! - [`coats`]: the palette, one finish to a name.
//! - [`wrought`]: a drawing in bars, rods and sheets that becomes one part.
//! - [`gears`]: wheels in mesh, and the rates that keep them there.
//! - [`flora`]: stems, lilies, curls, fans, railings.
//! - [`fittings`]: clocks, gauges, pipes, windows, domes.
//! - [`masonry`]: mouldings, steps, quoins, doors, arcades.
//! - [`fx`]: steam, smoke and the sounds.
//! - [`street_fair`]: what the five street buildings share.
//!
//! The established works ([`STEAM_BAND`]) have a poor end ([`STEAM_POOR`]),
//! a tinkerer's yard that lives on what the fair threw away.

pub mod airship_dock;
pub mod brass_observatory;
pub mod coal_hopper;
pub(in crate::catalogue::items) mod coats;
pub mod cog_tower;
pub(in crate::catalogue::items) mod fittings;
pub(in crate::catalogue::items) mod flora;
pub mod foundry;
pub mod fx;
pub mod gas_lamp;
pub mod gateway;
pub mod gear_pile;
pub(in crate::catalogue::items) mod gears;
pub(in crate::catalogue::items) mod masonry;
pub mod monument;
pub mod pipework;
pub mod pressure_tank;
pub mod pump_house;
pub mod street_block;
pub mod street_detached;
mod street_fair;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub(in crate::catalogue::items) mod wrought;
// Poor (tinkerer's yard) variants - the prosperity-Poor end of the theme.
pub mod cog_scrap;
pub mod scrap_boiler;
pub mod tinkerers_shack;

#[cfg(test)]
mod tests;

use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// The established works: a running fair is a Modest-to-Rich concern. The
/// poor end of the theme is the separate yard, tagged `Poor`.
pub(super) const STEAM_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// The tinkerer's yard: the destitute end of the theme, never picked for a
/// modest or affluent room.
pub(super) const STEAM_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);
