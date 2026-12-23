//! The outpost's house that stands free (#1598, redrawn #972), one of two by
//! its fit:
//!
//! - **The pod**: a round-cornered shell with the triple stripe round its
//!   middle, windows on every side and a glass garden on the roof.
//! - **The saucer**: a round house that has landed on its own ground floor,
//!   portholes all round its rim.
//!
//! What it shares with the outpost's other four is in
//! [`street_colony`](super::street_colony).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_colony::{colony_rules, materials};

/// The house (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "space_outpost_street_detached",
    name: "Outpost Hab Pod",
    description: "A round-cornered pod with a garden on its roof, or a saucer with portholes that landed on its own ground floor.",
    themes: &[ThemeArchetype::SpaceOutpost],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A pod's entry deck, a little taller, and its crew decks.
    storey_m: (3.4, 3.0),
    rules: colony_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BB0_0004,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube", "Rail"],
};
