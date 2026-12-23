//! The detached house in the works town's dress (#1600, redrawn #972): it
//! stands free in its garden, with windows on every side.
//!
//! - **The foreman's villa**: banded glazed brick under red tiles, a round
//!   bay with its own roof, a banded chimney.
//! - **The engineer's house**: white and flat-roofed, a ribbon of green
//!   panes, a round stair, and a deck on the roof with a painted rail.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_works::{materials, works_rules};

/// The building (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "industrial_park_street_detached",
    name: "Foreman's Brick House",
    description: "A foreman's villa of banded brick with a round bay, or an engineer's white house with a roof deck.",
    themes: &[ThemeArchetype::IndustrialPark],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A house's rooms.
    storey_m: (3.2, 3.0),
    rules: works_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BA9_0004,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Tube", "Disc", "Stack",
    ],
};
