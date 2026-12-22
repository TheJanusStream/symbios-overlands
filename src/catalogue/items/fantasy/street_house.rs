//! Berlin's street house in the storybook quarter's dress (#1598, redrawn
//! #972): a crooked town house that wears hats.
//!
//! - **Jettied storeys** of timbered daub over a ground floor of stone, a
//!   gilded band along every beam, each window leaded, with panes of
//!   coloured glass over it under a pointed hood.
//! - **Turret oriels**, two, one or none (`Pick`ed once), each on a corbel, a
//!   window in every storey, under a witch's hat bent over at the tip.
//! - **Shops or a home** at the pavement; the door has a small hat of its
//!   own, two lanterns, and a bough in blossom beside it.
//! - **The roof**: a steep gable to the street with a moon window in it, or
//!   a ridge along the street and dormers under hats.
//! - **One daub and one slate to a house**, rolled once.
//!
//! What it shares with the quarter's other four is in
//! [`street_storybook`](super::street_storybook).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_storybook::{materials, storybook_rules};

/// The house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "fantasy_street_house",
    name: "Turret Townhouse",
    description: "A storybook town house: timbered storeys over a stone ground floor, coloured \
                  glass, turret oriels under bent witch's hats, a moon window in its gable and \
                  a bough in blossom by the door.",
    themes: &[ThemeArchetype::Fantasy],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A guild's tall ground storey, then the jettied storeys.
    storey_m: (4.2, 3.4),
    rules: storybook_rules!("street_house.cga"),
    seed: 0x005E_EDA1_7BB1_0001,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Beam", "Light", "Tube", "Disc",
    ],
};
