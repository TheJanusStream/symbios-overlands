//! The university town's hall (#1600, redrawn #972).
//!
//! - **The workshops**: a brick gable over a great arched window to every
//!   eight metres, a glass ridge on each roof, and a round chimney.
//! - **The concrete hall of 1965**: a folded roof with coloured glass in its
//!   folds.
//! - **The market hall**: an arcade between two cupolas under long roofs of
//!   glass.
//!
//! What it shares with the town's other four is in
//! [`street_college`](super::street_college).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_college::{college_rules, materials};

/// The hall (see the module docs); its own rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "civic_campus_street_hall",
    name: "Institute Hall",
    description: "A brick hall of the science quarter: arched windows, a gable with a dial, glass on its roof.",
    themes: &[ThemeArchetype::CivicCampus],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A hall's clear height, and a storey of rooms over it.
    storey_m: (6.5, 4.2),
    rules: college_rules!(
        "street_party.cga",
        "street_signs.cga",
        "street_roof.cga",
        "street_deck.cga",
        "street_glass.cga",
        "street_shops.cga",
        "street_front.cga",
        "street_order.cga",
        "street_sash.cga",
        "street_hall.cga"
    ),
    seed: 0x005E_EDA1_7BAC_0005,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &[
        "Disc", "Door", "Pane", "Rail", "Roof", "Trim", "Tube", "Wall",
    ],
};
