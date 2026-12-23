//! The detached house in the brass fair's dress (#1600, redrawn #972): an
//! engineer's villa in tiles, a turret under a copper dome on its corner, a
//! glass winter garden, and iron stems about the door.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_fair::{fair_rules, materials};

/// The building (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "steampunk_street_detached",
    name: "Engineer's Villa",
    description: "An engineer's villa in tiles: a turret under a copper dome, a glass winter garden, iron stems about its door.",
    themes: &[ThemeArchetype::Steampunk],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (3.4, 3.1),
    rules: fair_rules!("street_fair_large.cga", "street_detached.cga"),
    seed: 0x005E_EDA1_7BAE_0004,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Tube", "Disc", "Stack",
    ],
};
