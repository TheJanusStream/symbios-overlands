//! Berlin's street house in the roadside strip's dress (#1598, redrawn #972):
//! the motor hotel in town, three to seven storeys.
//!
//! - **The front**: the door at one end, under a round tower of glass brick
//!   with cream rings, three fins and a star, or under a cherry fin that
//!   carries a picture in neon. Beside it one of three sorts of storey:
//!   galleries with a door in another paint to every room, ribbons of glass
//!   over the sunset's stripes, or enamel panels like a checkerboard. A coffee
//!   shop over fluted steel at the foot, or rooms.
//! - **The roof**: a terrace with a pool, the zigzag, or a billboard on its
//!   scaffold.
//! - **The back** wears another of the three sorts, over the stripes.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_strip::{ROUND, SOLID, materials, strip_rules};

/// The building (see the module docs); its rules are `street_strip.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "roadside_street_house",
    name: "Motor Hotel",
    description: "Streamlined motor hotel: galleries of coloured doors, a tower of glass brick or a fin with a \
                  neon picture, and a pool, a zigzag or a billboard on the roof.",
    themes: &[ThemeArchetype::Roadside],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A coffee shop's tall ground storey, then a motel's modest rooms.
    storey_m: (4.2, 3.0),
    rules: strip_rules!(
        "street_neon.cga",
        "street_ends.cga",
        "street_roofs.cga",
        "street_deck.cga",
        "street_shops.cga",
        "street_tall.cga",
        "street_house.cga"
    ),
    seed: 0x005E_EDA1_7BAB_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
