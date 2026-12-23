//! The outpost's row of low buildings (#1598, redrawn #972):
//!
//! - **Cabins**: a white vault to each household, its round gable rimmed in
//!   the household's own colour, a porthole up in it, a hatch below.
//! - **The canteen**, where the street trades: a long front of glass under
//!   striped awnings, glass domes on its roof and signs that say in pictures
//!   what is cooking.
//!
//! What it shares with the outpost's other four is in
//! [`street_colony`](super::street_colony).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_colony::{colony_rules, materials};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "space_outpost_street_low",
    name: "Outpost Crew Cabins",
    description: "A row of white vaulted cabins with round gables, or a canteen of glass under striped awnings.",
    themes: &[ThemeArchetype::SpaceOutpost],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A depot's tall ground storey, and a cabin's upper deck.
    storey_m: (3.6, 2.9),
    rules: colony_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BB0_0003,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube", "Rail"],
};
