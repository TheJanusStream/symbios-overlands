//! What stands on a city's squares and along its streets (#2162): the paved
//! square itself, a bench round a tree, the pump at the corner, a kiosk, café
//! tables, bicycles against a wall.
//!
//! A square of Berlin's is furnished with them by their slugs, in whatever
//! theme it is dressed, so they wear the shared street pieces' palette
//! ([`super::coats`]) and no theme's own, and are themeless: no settlement's
//! pools draw them ([`StructureRole::Yard`](crate::StructureRole::Yard)).
//! Those along the streets stand by the dozen in one world.

// What only these pieces are finished in: granite, a bicycle's paint.
mod coats;

// Who comes by.
mod guests;

pub mod advertising_column;
pub mod bicycle;
pub mod bicycles;
mod bike;
pub mod cafe_table;
pub mod chess_table;
pub mod flower_tub;
pub mod kiosk;
pub mod paving;
pub mod playing_stones;
pub mod pump;
pub mod tree_bench;

#[cfg(test)]
mod tests;
