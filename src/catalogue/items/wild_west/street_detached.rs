//! The detached street building in the boomtown's dress (#1598, redrawn
//! #972): the farmhouse at the edge of town.
//!
//! Painted boards on all four sides, a porch on turned posts with a swing
//! and a rain cask, sashes with shutters all round, sawn work in the gables,
//! a fieldstone chimney up the end wall, a green tub either side of the
//! steps and firewood by the back door.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the
//! boomtown's other four is in
//! [`street_boomtown`](super::street_boomtown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boomtown::{ROUND, boomtown_rules, materials};

/// The building (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "wild_west_street_detached",
    name: "Frontier Farmhouse",
    description: "A farmhouse alone in its yard: painted boards, shutters all round, a turned porch, a fieldstone chimney.",
    themes: &[ThemeArchetype::WildWest],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A farmhouse's rooms: the kitchen and the parlour below, bedrooms
    // over them.
    storey_m: (3.2, 2.9),
    rules: boomtown_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BB6_0004,
    materials,
    round_meshes: ROUND,
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc", "Chimney",
    ],
};
