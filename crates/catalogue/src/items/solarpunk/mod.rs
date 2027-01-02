//! Solarpunk-theme catalogue structures: the greenhouse that became a town
//! (redrawn for #972).
//!
//! Art nouveau grown out of laminated timber: ribs of ash and honey-coloured
//! larch that branch like leaves, petals of coloured glass that are solar
//! cells, bands of broken tiles, and real planting wherever a hand reaches.
//! Two prosperity registers share it: the established kit ([`SOLAR_BAND`]) -
//! biodome, pavilion, wind turbine, vertical farm, tidal station and their
//! furniture - and the grassroots one ([`SOLAR_POOR`]) - a cob roundhouse, a
//! poly tunnel, a compost heap.
//!
//! - [`garden_kitchen`]: the house one walks into, a kitchen for everybody.
//! - [`coats`]: every finish, and the four glasses. The glass gives back at
//!   night what it took in by day; it and a few lamps are all that glows.
//! - [`plants`]: the garden, an L-system each kind of plant grows from in a
//!   form of its own (`garden.lsys`) - never a green lump.
//! - [`joinery`]: ribs, whorls, curls and nets of laminated timber.
//! - [`street_petal`]: what the five street buildings share.
//! - [`fx`]: the air, the bees and the birdsong.
//!
//! The theme's fresh-green accent lives in
//! `overlands_worlds::room::accent`.

pub mod beehive;
pub mod biodome;
pub mod garden_kitchen;
pub mod gateway;
pub mod green_pavilion;
pub mod monument;
pub mod solar_lamp;
pub mod solar_panel;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub(super) mod street_petal;
pub mod tidal_station;
pub mod veggie_planter;
pub mod vertical_farm;
pub mod water_channel;
pub mod wind_turbine;
// Poor (grassroots) variants - the prosperity-Poor end of the theme.
pub mod cob_roundhouse;
pub mod compost_heap;
pub mod poly_tunnel;

pub mod fx;

pub(super) mod coats;
pub(super) mod joinery;
pub(super) mod plants;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established eco-quarter - glass domes and
/// clean energy read as a Modest-to-Rich community. The poor end of the theme
/// is the separate grassroots kit ([`cob_roundhouse`], …), tagged `Poor`, so
/// a destitute solarpunk room grows the makeshift commune instead.
pub(super) const SOLAR_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the grassroots kit - the destitute end of the theme,
/// never picked for a modest or affluent solarpunk room.
pub(super) const SOLAR_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
