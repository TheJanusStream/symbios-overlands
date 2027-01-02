//! Rural / Farmland-theme catalogue structures: a quilt laid over the hills
//! at harvest time (#972).
//!
//! Two prosperity registers share one identity: the farm that does well
//! ([`FARM_BAND`]) - the red [`barn`], the [`farmhouse`] with its porch round
//! two sides, the [`grain_silo`], the [`windmill`] with patchwork sails, the
//! [`watermill`] on the shore, the [`greenhouse`], the small
//! [`cider_house`] one walks into - and the one that makes do
//! ([`FARM_POOR`]): the [`homestead_shack`], the [`pole_barn`], the
//! [`farm_junk`] that somebody still paints flowers on.
//!
//! Colour lies in big quiet fields - barn red, buttermilk, indigo, straw gold,
//! a little pumpkin - and each piece has one painted ornament that is worth
//! walking up to: a quilt square, a hex sign, a weather vane, a churn. Nothing
//! is new and everything is mended, and something is growing, drying or
//! cooling on every sill. Only flames glow, and rooms from dusk.
//!
//! What the pieces are built from: `coats` (the palette), `quilts` (quilt
//! squares, hex signs, vanes, whatever is cut from a sheet), `carpentry`
//! (gambrels, cupolas, windows, doors), `yard` (churns, baskets, skeps, bales,
//! dry-laid walls), `beasts`, and `street_boards` for the five street
//! buildings. What moves and sounds is in [`fx`]. The theme's golden-hour
//! accent lives in `overlands_worlds::room::accent`.

pub mod barn;
pub mod cider_house;
pub mod farmhouse;
pub mod gateway;
pub mod grain_silo;
pub mod greenhouse;
pub mod hay_bales;
pub mod monument;
pub mod rail_fence;
pub mod scarecrow;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub mod tractor;
// Shore leader (#1796).
pub mod watermill;
pub mod windmill;
// Poor (hardscrabble) variants - the prosperity-Poor end of the theme.
pub mod farm_junk;
pub mod homestead_shack;
pub mod pole_barn;

pub mod fx;

mod beasts;
mod carpentry;
mod coats;
mod quilts;
mod street_boards;
#[cfg(test)]
mod tests;
mod yard;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the farm that does well: a painted barn and
/// tidy fields read as a Modest-to-Rich farm. The poor end is the separate
/// kit ([`homestead_shack`], ...), tagged `Poor`.
pub(super) const FARM_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the farm that makes do - the destitute end of the
/// theme, never picked for a modest or affluent room.
pub(super) const FARM_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);
