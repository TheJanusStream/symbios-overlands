//! The outpost's long block (#1598, redrawn #972), one of two by its fit:
//!
//! - **The rainbow block**: bands of shell from round tower to round tower,
//!   the lowest in red, orange and amber, windows from end to end between
//!   them and green along their edges.
//! - **The honeycomb block**: living tubes in a core of printed soil, one to
//!   a room, every other one further out.
//!
//! Each section has a round stair tower with a lantern on top and the hatch
//! at its foot; on the roof stand glass gardens, water balls and dishes.
//!
//! What it shares with the outpost's other four is in
//! [`street_colony`](super::street_colony).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_colony::{colony_rules, materials};

/// The block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "space_outpost_street_block",
    name: "Outpost Hab Block",
    description: "Bands of shell in a rainbow of stripes, or a honeycomb of living tubes, between round stair towers with lanterns.",
    themes: &[ThemeArchetype::SpaceOutpost],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The plinth storey, then the slab's low module storeys.
    storey_m: (3.6, 3.0),
    rules: colony_rules!("street_colony_rooms.cga", "street_block.cga"),
    seed: 0x005E_EDA1_7BB0_0002,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube", "Rail"],
};
