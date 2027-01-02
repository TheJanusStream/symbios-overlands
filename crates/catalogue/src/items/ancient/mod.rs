//! AncientClassical-theme catalogue structures - a painted Mediterranean
//! town - and the **settlement fallback theme**: a theme without a kit of
//! its own borrows this one, so its roster is deep.
//!
//! Marble was painted. Cream walls and fluted columns carry friezes in
//! Egyptian blue, vermilion and gold leaf; roofs are low and tiled, with
//! leaf-shaped tiles along their eaves and gold palmettes at their corners;
//! bronze has gone green, floors are black and white pebbles, and cypresses
//! and laurels stand about in pots. Two prosperity registers share it: the
//! established town ([`ANCIENT_BAND`]) round its landmarks (the
//! [`ruined_temple`], the [`lighthouse`], the [`ziggurat`] and the raw
//! [`stone_circle`]) and its cook shop to walk into (the [`thermopolium`]),
//! and the poor ([`ANCIENT_POOR`]) in mud brick, reed and
//! whitewash (the [`mudbrick_hut`] and the [`ruined_wall`]).
//!
//! The whole kit was redrawn as one set (#972), the five street buildings
//! with it. Every surface comes from [`coats`]; columns, entablatures,
//! gables, arches and steps from [`order`]; what repeats along a wall, and
//! single ornaments, from [`relief`]; pots, trees, garlands and doves from
//! [`garden`]; statues from [`figures`]; pierced walls, domes, doors and
//! thatch from [`house`]; and the street's grammars read theirs from
//! [`street_stoa`]. Fire, smoke, steam and water come from [`fx`]. The
//! theme's warm sandstone-gold light accent lives in
//! `overlands_worlds::room::accent`.

pub mod lighthouse;
pub mod monument;
pub mod observatory;
pub mod ruined_temple;
pub mod stone_circle;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
mod street_stoa;
pub mod villa;
pub mod ziggurat;
// Established (town) secondaries + props - primitive-built.
pub mod amphitheatre;
// Valley-floor leader (#1796).
pub mod aqueduct;
pub mod bathhouse;
pub mod brazier;
pub mod colonnade;
pub mod column_drum;
pub mod statue_plinth;
pub mod thermopolium;
pub mod urn;
// Poor variants - the prosperity-Poor end of the theme.
pub mod mudbrick_hut;
pub mod ruined_wall;

// Bespoke social gateway (#751) - the theme's walk-through travel gate.
pub mod gateway;

pub(super) mod coats;
pub(super) mod figures;
pub mod fx;
pub(super) mod garden;
pub(super) mod house;
pub(super) mod order;
pub(super) mod relief;

use crate::seeded::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established town kit - colonnades,
/// baths and statuary read as a Modest-to-Rich classical settlement. The
/// poor end is the separate mudbrick kit ([`mudbrick_hut`], …), tagged
/// `Poor`.
pub(super) const ANCIENT_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the mudbrick kit - the destitute end of the theme.
pub(super) const ANCIENT_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

#[cfg(test)]
mod tests;
