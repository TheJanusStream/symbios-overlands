//! The low building in the works town's dress (#1598, redrawn #972).
//!
//! - **A workshop**, where the street trades: under teeth of green glass, or
//!   under white barrel vaults with a half-round window in each end.
//! - **A row of workers' cottages**, where it does not: each its own brick,
//!   its small gable to the street, a round picture in it and a hedge before
//!   the door.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_works::{materials, works_rules};

/// The building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "industrial_park_street_low",
    name: "Sawtooth Workshop Hall",
    description: "A workshop under teeth of green glass or white vaults, or a row of workers' cottages with hedges.",
    themes: &[ThemeArchetype::IndustrialPark],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // The tall work floor, then the offices over it.
    storey_m: (5.0, 3.2),
    rules: works_rules!("street_works_roof.cga", "street_low.cga"),
    seed: 0x005E_EDA1_7BA9_0003,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc", "Stack",
    ],
};
