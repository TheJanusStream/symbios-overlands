//! The university town in October (#972): two hundred years of a proud small
//! city, in brick and limestone, with one brave building of 1965.
//!
//! - **One palette** ([`coats`]): warm red, amber and plum brick, creamy
//!   limestone, white paint, copper gone green, college blue and gilt; the
//!   scarlet of ivy and fallen leaves; and for 1965 warm concrete with ruby,
//!   amber and cobalt glass.
//! - **One set of signs** ([`emblems`]): the owl, the open book, the lamp of
//!   learning, the blue clock with gilt hands.
//! - **One way of building** ([`street_college`]): the five street buildings
//!   and every hall of the kit are raised by the same rules (`.cga`), so a
//!   town hall's sashes are a terrace's. [`halls`] sets a hall on its flags
//!   and lends it lamp posts, benches and books.
//!
//! [`owl_bookshop`] is the one house of it one walks into.
//!
//! Two registers of prosperity share it: the established town
//! ([`CAMPUS_BAND`]) and its poor end ([`CAMPUS_POOR`]) - the infants' hut, a
//! bus shelter, three bins and a cat. The theme's warm sandstone accent lives
//! in `overlands_worlds::room::accent`.

pub mod bike_rack;
pub mod campus_lamp;
pub mod clock_tower;
pub mod dormitory;
pub mod flagpole;
pub mod gateway;
pub mod hilltop_observatory;
pub mod lecture_hall;
pub mod library;
pub mod monument;
pub mod notice_board;
pub mod owl_bookshop;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod town_hall;
// The poor end of the town.
pub mod bus_shelter;
pub mod portable_classroom;
pub mod recycling_bins;

mod bicycles;
pub(super) mod coats;
mod emblems;
pub mod fx;
mod halls;
pub(super) mod street_college;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established campus - its halls
/// read as a Modest-to-Rich institution. The poor end of the
/// theme is the separate underfunded kit ([`portable_classroom`], …),
/// tagged `Poor`, so a destitute civic room grows the demountable lot.
pub(super) const CAMPUS_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the underfunded kit - the destitute end of the theme,
/// never picked for a modest or affluent civic room.
pub(super) const CAMPUS_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
