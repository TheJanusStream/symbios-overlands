//! Berlin's low building in the Edo town's dress (#1598, redrawn #972): a row
//! of town houses under one tiled roof.
//!
//! - **A house every six metres or so**: a door up a step with a paper
//!   lantern beside it, and next to it a shop under dyed cloths or a room
//!   behind close bars.
//! - **The loft** has windows barred with plaster, or paper ones under blinds.
//! - **Fire walls** at both ends stand out through the eaves under caps of tile.
//! - **The roof** runs along the street in a hanging curve, its eaves lifted at
//!   the ends, its ridge between finned tails.
//!
//! What it shares with the town's other four is in
//! [`street_edo`](super::street_edo).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_edo::{edo_rules, materials};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "feudal_japan_street_low",
    name: "Machiya Town House",
    description: "A row of town houses: dyed cloths or close bars below, a barred loft, one long lifted roof of tile.",
    themes: &[ThemeArchetype::FeudalJapan],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // The shop storey, and the low loft over it.
    storey_m: (3.4, 2.6),
    rules: edo_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BA5_0003,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Room", "Trim", "Post", "Eave"],
};
