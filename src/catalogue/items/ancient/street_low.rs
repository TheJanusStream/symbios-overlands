//! Berlin's low building in the painted town's dress (#1598, redrawn #972): a
//! row of shops, or a house behind its porch.
//!
//! - **A row of shops** where it trades: red counters with jars let into
//!   them, under slanting cloths of blue, red and cream.
//! - **A house** where it does not: a porch of two columns under a blue gable
//!   with a gold shield and palmettes, between windows over a red foot.
//! - **One wash to a building**, and the street house's crown and tiled roof.
//!
//! What it shares with the town's other four is in
//! [`street_stoa`](super::street_stoa).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_stoa::{materials, stoa_rules};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "ancient_street_low",
    name: "Roman Tabernae",
    description: "Shops with red counters under bright cloths, or a small house behind a painted porch.",
    themes: &[ThemeArchetype::AncientClassical],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A shop's height, and a home's over it.
    storey_m: (4.0, 3.0),
    rules: stoa_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BA1_0003,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Cornice", "Lintel", "Frieze", "Canopy", "Disc",
        "Tube",
    ],
};
