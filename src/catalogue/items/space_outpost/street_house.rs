//! The outpost's street house (#1598, redrawn #972), one of three by its fit:
//!
//! - **The striped shell**: white, its corners as round as a cabin trunk's.
//!   Red, orange and amber fall from the roof, turn a corner over the ground
//!   floor and run round the house.
//! - **The honeycomb**: tubes, one to a room, pushed into a core printed from
//!   red soil, each with a bright rim and a round window.
//! - **The house of bowls**: balconies like saucers, green round their rims,
//!   now left and now right.
//!
//! What it shares with the outpost's other four is in
//! [`street_colony`](super::street_colony).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_colony::{colony_rules, materials};

/// The house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "space_outpost_street_house",
    name: "Outpost Hab Stack",
    description: "A striped shell with round corners, a honeycomb of living tubes, or a house of balconies like bowls.",
    themes: &[ThemeArchetype::SpaceOutpost],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A tall ground module, its airlock and counters, and the crew decks.
    storey_m: (4.2, 3.4),
    rules: colony_rules!("street_colony_rooms.cga", "street_house.cga"),
    seed: 0x005E_EDA1_7BB0_0001,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube", "Rail"],
};
