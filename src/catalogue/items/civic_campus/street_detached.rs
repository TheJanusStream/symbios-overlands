//! Berlin's detached house in the university town (#1600, redrawn #972): a
//! professor's villa, its walls standing in from the lot so that its eaves
//! keep inside it.
//!
//! - **One with a round turret** on its corner under a copper dome.
//! - **One with a shaped gable** between tall chimneys.
//! - **A white one** with a pediment and a cupola.
//! - **All of them** have sashes all round, the blue door in its white
//!   porch, a glass garden room at the back, and scarlet ivy.
//!
//! What it shares with the town's other four is in
//! [`street_college`](super::street_college).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_college::{college_rules, materials};

/// The villa (see the module docs); its own rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "civic_campus_street_detached",
    name: "Professor's Villa",
    description: "A professor's brick villa with a white porch, tall chimneys and scarlet ivy.",
    themes: &[ThemeArchetype::CivicCampus],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // The ground storey, and every storey above it.
    storey_m: (3.6, 3.2),
    rules: college_rules!(
        "street_signs.cga",
        "street_roof.cga",
        "street_glass.cga",
        "street_order.cga",
        "street_turret.cga",
        "street_gable.cga",
        "street_detached.cga"
    ),
    seed: 0x005E_EDA1_7BAC_0004,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &[
        "Disc", "Door", "Pane", "Rail", "Roof", "Trim", "Tube", "Wall",
    ],
};
