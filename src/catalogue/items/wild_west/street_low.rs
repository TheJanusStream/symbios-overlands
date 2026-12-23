//! The low street building in the boomtown's dress (#1598, redrawn #972): a
//! shop that is all front.
//!
//! A porch on turned posts over the boardwalk, two shop windows and a door,
//! and a false front half as high again as the house behind it, with what it
//! sells cut from a board in gilt: a boot, a cup, a bull, a mortar, a
//! horseshoe, a hat. Goods stand out on the walk.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the
//! boomtown's other four is in
//! [`street_boomtown`](super::street_boomtown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boomtown::{ROUND, SOLID, boomtown_rules, materials};

/// The building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "wild_west_street_low",
    name: "Frontier General Store",
    description: "A shop that is all front: a porch over the boardwalk, and a gilt boot, cup or bull on its tall crown.",
    themes: &[ThemeArchetype::WildWest],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A shop's ceiling, and a room over it.
    storey_m: (4.0, 3.0),
    rules: boomtown_rules!("street_front.cga", "street_low.cga"),
    seed: 0x005E_EDA1_7BB6_0003,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
