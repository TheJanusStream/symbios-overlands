//! What stands in a city's yards (#2162): what children play on, where the
//! washing dries, where the bins and the spades are kept, a garden's hut.
//!
//! A square of Berlin's is furnished with them by their slugs, in whatever
//! theme it is dressed, so they wear the shared street pieces' palette
//! ([`super::coats`]) and no theme's own, and are themeless: no settlement's
//! pools draw them ([`StructureRole::Yard`](crate::StructureRole::Yard)).
//! They stand by the dozen in one world.
//!
//! Most of a piece is one drawing ([`kit::built`]): boxes, rods and cut
//! sheets in one grammar, which the world draws as one mesh to a coat.

mod coats;
mod kit;

pub mod bin_house;
pub mod carpet_bar;
pub mod climber;
pub mod garden_hut;
pub mod hedge;
pub mod sandpit;
pub mod spring_bear;
pub mod swing;
pub mod table_tennis;
pub mod vegetables;
pub mod washing_green;

#[cfg(test)]
mod tests;
