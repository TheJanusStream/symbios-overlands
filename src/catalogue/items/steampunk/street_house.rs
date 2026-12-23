//! The street house in the brass fair's dress (#1598, redrawn #972): a
//! townhouse of tiles, one of three by the fit and the dice. A round tower of
//! glass stands over its door under a dome of copper, or its storeys are
//! great arched windows with a fan in the topmost, or it is the clockmaker's,
//! the clock in its gable meshing with two wheels and a barrel of copper for
//! a roof.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_fair::{fair_rules, materials};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "steampunk_street_house",
    name: "Brass and Brick Townhouse",
    description: "A tiled townhouse of the brass fair: a glass tower on its front, great arched windows, or a clock in its gable.",
    themes: &[ThemeArchetype::Steampunk],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (4.4, 3.5),
    rules: fair_rules!("street_fair_large.cga", "street_house.cga"),
    seed: 0x005E_EDA1_7BAE_0001,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Tube", "Disc", "Stack",
    ],
};
