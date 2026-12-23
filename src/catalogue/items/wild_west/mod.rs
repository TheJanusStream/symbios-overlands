//! Wild-West-theme catalogue structures - a boomtown that is all front,
//! drawn like a travelling show's poster (#972).
//!
//! Two prosperity registers share one frontier: the established
//! ([`FRONTIER_BAND`]) town (a saloon, a water tower, a river landing, a
//! church, a jail, a general store, a hitching post, a wagon, a fence and a
//! wind pump) and the bust one ([`FRONTIER_POOR`]) that the seam left
//! behind (a prospector's shack, a boot hill, a tumbleweed).
//!
//! What makes them one set:
//!
//! - **Fronts.** High false fronts with stepped, scalloped and sunburst
//!   crowns over turned porch posts and sawn brackets; behind them honest
//!   raw boards. The street's rules (`street_boomtown`) frame the saloon and
//!   the store as well as the five street buildings.
//! - **Five paints** (`coats`): faded turquoise, mustard, oxblood, cream and
//!   sage, every edge picked out in a second one.
//! - **Pictures for words** (`signs`): a gilt boot, a golden bull, a
//!   mortar, a steaming cup.
//! - **The land comes in** (`desert`): red sandstone, cactus in bloom, agave
//!   and the beasts that live among them.
//! - **Coal oil and coloured glass** for light (`joinery`), the saloon the
//!   brightest.
//!
//! The dry wind and the creak of the wind pump are in [`fx`]; the theme's
//! sun-bleached dust accent lives in
//! [`crate::seeded_defaults::room::accent`].

pub(in crate::catalogue::items) mod coats;
pub(in crate::catalogue::items) mod desert;
mod joinery;
mod signs;

pub mod church;
pub mod frontier_fence;
pub mod gateway;
pub mod general_store;
pub mod hitching_post;
pub mod jail;
pub mod monument;
// Shore leader (#1796).
pub mod river_landing;
pub mod saloon;
pub mod street_block;
mod street_boomtown;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod wagon;
pub mod water_tower;
pub mod wind_pump;
// Poor (bust) variants - the prosperity-Poor end of the theme.
pub mod boot_hill;
pub mod prospector_shack;
pub mod tumbleweed;

pub mod fx;

#[cfg(test)]
mod tests;

use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the boomtown - a thriving frontier strip reads
/// as a Modest-to-Rich town. The poor end of the theme is the separate bust
/// kit ([`prospector_shack`], …), tagged `Poor`, so a destitute frontier room
/// grows the dried-up claim instead.
pub(super) const FRONTIER_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the bust kit - the destitute end of the theme, never
/// picked for a modest or affluent frontier room.
pub(super) const FRONTIER_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);
