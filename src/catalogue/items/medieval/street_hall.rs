//! Berlin's hall in the town's dress (#1600, redrawn #972): a tithe barn or,
//! where it trades, a market hall.
//!
//! - **A barn** stands on field stone between buttresses; its cart doors
//!   open under porches, each a small framed gable on two posts.
//! - **A market** has a counter in every bay, under striped cloths.
//! - **A framed wall over both**, daub in cream, white or ochre between
//!   posts and curved braces, and over it a jettied loft where it has one.
//! - **Steep roofs in spans** back from the street, of straw or red tiles,
//!   so that a deep hall's crown stays low, with a row of dormers in the
//!   front one.
//!
//! What it shares with the town's other four is in
//! [`street_town`](super::street_town).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_town::{framed_rules, materials};

/// The building (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "medieval_street_hall",
    name: "Tithe Barn",
    description: "A great barn: field stone below and an oak frame above, cart doors under \
                  gabled porches, a row of dormers in a steep roof of straw or tiles - or a \
                  market hall, with a counter under a striped cloth in every bay.",
    themes: &[ThemeArchetype::Medieval],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A barn's threshing floor, and a framed loft over it.
    storey_m: (6.0, 3.6),
    rules: framed_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BA2_0005,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Timber", "Shutter", "Canopy",
    ],
};
