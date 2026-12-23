//! Berlin's low building in the town's dress (#1598, redrawn #972): a row of
//! craftsmen's houses, no two alike.
//!
//! - **Every house is its own**: its daub, its shutters' place, the side its
//!   door is on and its roof are rolled a house, not a row.
//! - **Two roofs**: a gable to the street under red tiles or straw, or, on a
//!   lot that is not deep, a slope of straw with a dormer in it.
//! - **A home or a workshop**: a framed wall on a foot of field stone, or
//!   counters under striped cloths.
//! - **An upper storey** where it has one, jettied out on painted beam ends.
//!
//! What it shares with the town's other four is in
//! [`street_town`](super::street_town).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_town::{framed_rules, materials};

/// The building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "medieval_street_low",
    name: "Craftsmen's Row",
    description: "A row of craftsmen's houses, each in a daub of its own: oak frames, \
                  painted shutters, red gables and roofs of straw side by side, and striped \
                  cloths over the counters where they trade.",
    themes: &[ThemeArchetype::Medieval],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A workshop's ground storey, and the loft over it.
    storey_m: (3.4, 2.8),
    rules: framed_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BA2_0003,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Timber", "Shutter", "Canopy",
    ],
};
