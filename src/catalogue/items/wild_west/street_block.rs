//! The street block in the boomtown's dress (#1598, redrawn #972): a row of
//! false fronts that went up in one good year.
//!
//! Every twelve metres of it is a front of its own, with its own paint, its
//! own windows and its own crown, no two neighbours alike; they share a
//! boardwalk and a porch, and behind them one raw-boarded back.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the
//! boomtown's other four is in
//! [`street_boomtown`](super::street_boomtown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boomtown::{ROUND, SOLID, boomtown_rules, materials};

/// The building (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "wild_west_street_block",
    name: "Frontier Bank Block",
    description: "A row of tall false fronts, each in its own paint under its own crown, on one long boardwalk.",
    themes: &[ThemeArchetype::WildWest],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // Banking halls below, offices and rooms to let over them.
    storey_m: (4.6, 3.5),
    rules: boomtown_rules!("street_front.cga", "street_stair.cga", "street_block.cga"),
    seed: 0x005E_EDA1_7BB6_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
