//! Berlin's long block in the Edo town's dress (#1598, redrawn #972):
//! merchants' towers in a row under one roof.
//!
//! - **A tower every eleven metres** between white piers on feet of diagonal
//!   tile, each with its own door and its own lanterns.
//! - **The storeys go in threes**: under every tiled eave a balcony with a red
//!   railing, and plain storeys of paper windows between.
//! - **The skyline**: a long ridge between finned tails, and before it a great
//!   white gable with a crest over every tower.
//! - **Shops or homes** along the pavement, under dyed cloths or behind close
//!   bars.
//!
//! What it shares with the town's other four is in
//! [`street_edo`](super::street_edo).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_edo::{edo_rules, materials};

/// The block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "feudal_japan_street_block",
    name: "Merchant Row Block",
    description: "Towers of merchants in a row: white piers, red balconies between tile eaves, a crested gable on each.",
    themes: &[ThemeArchetype::FeudalJapan],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // A shop's ground storey, then the storeys over it.
    storey_m: (3.8, 3.1),
    rules: edo_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BA5_0002,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Room", "Trim", "Post", "Eave"],
};
