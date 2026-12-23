//! Berlin's street house in the Edo town's dress (#1598, redrawn #972): a
//! merchant's tower house, roof over roof.
//!
//! - **An eave to every storey**, tiled, hanging in a curve and lifted at both
//!   ends, so the house climbs like a castle's keep.
//! - **The door** stands under a cusped gable between two paper lanterns.
//! - **A shop or a home**: bays under dyed cloths with a round crest where it
//!   trades, paper windows behind close bars where it does not.
//! - **Paper windows** between cedar posts, some behind a bamboo blind; the
//!   topmost storey has a balcony with a red railing.
//! - **The roof**: a ridge between finned tails, and in the middle of its slope
//!   a white gable with the house's crest.
//! - **One plaster to a house**, white, red earth, ochre or soot, rolled once.
//!
//! What it shares with the town's other four is in
//! [`street_edo`](super::street_edo).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_edo::{edo_rules, materials};

/// The house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "feudal_japan_street_house",
    name: "Merchant Tower House",
    description: "A merchant's tower: a lifted tile eave over every storey, dyed cloths and lanterns at its shops.",
    themes: &[ThemeArchetype::FeudalJapan],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A shop's ground storey, then the storeys under their eaves.
    storey_m: (4.0, 3.4),
    rules: edo_rules!("street_house.cga"),
    seed: 0x005E_EDA1_7BA5_0001,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Room", "Trim", "Post", "Eave"],
};
