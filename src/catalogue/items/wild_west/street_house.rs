//! The street house in the boomtown's dress (#1598, redrawn #972): a hotel,
//! and one of three by its fit.
//!
//! - **The gallery hotel**: a gallery on turned posts before every storey.
//! - **The bay hotel**: two canted bays in fish-scale shingles, each under a
//!   witch's hat, over a porch.
//! - **The grand hotel**: one deep gallery over the boardwalk, and belts
//!   round the storeys over it.
//!
//! Each wears one of five paints and one of five crowns. Behind the front it
//! is raw boards, with a stair from storey to storey.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the
//! boomtown's other four is in
//! [`street_boomtown`](super::street_boomtown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boomtown::{ROUND, SOLID, boomtown_rules, materials};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "wild_west_street_house",
    name: "Frontier Hotel",
    description: "Hotel behind a painted false front: galleries or bays over a boardwalk, a sawn crown, raw boards behind.",
    themes: &[ThemeArchetype::WildWest],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A high ground storey of shops and parlours, and storeys of hotel
    // rooms over it.
    storey_m: (4.2, 3.4),
    rules: boomtown_rules!("street_front.cga", "street_stair.cga", "street_house.cga"),
    seed: 0x005E_EDA1_7BB6_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
