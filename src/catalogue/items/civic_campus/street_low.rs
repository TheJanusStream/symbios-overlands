//! A low building of the university town (#1599, redrawn #972).
//!
//! - **The fellows' row**: a gable with a stone coping to every four metres,
//!   a chimney between each two, and a cottage's own door below.
//! - **The booksellers'**: shops behind white and blue joinery under a
//!   mansard with a cupola.
//! - **The arcade**: arched windows in limestone under a pediment, with a
//!   garden or a glass house on the flat roof.
//!
//! What it shares with the town's other four is in
//! [`street_college`](super::street_college).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_college::{college_rules, materials};

/// The low building (see the module docs); its own rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "civic_campus_street_low",
    name: "Campus Colonnade Pavilion",
    description: "The fellows' row of brick gables, a parade of bookshops, or an arcade under a garden.",
    themes: &[ThemeArchetype::CivicCampus],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A bookshop's high room, and a storey under the gables.
    storey_m: (4.4, 3.4),
    rules: college_rules!(
        "street_party.cga",
        "street_signs.cga",
        "street_roof.cga",
        "street_dorm.cga",
        "street_mansard.cga",
        "street_deck.cga",
        "street_glass.cga",
        "street_shops.cga",
        "street_front.cga",
        "street_order.cga",
        "street_sash.cga",
        "street_arch.cga",
        "street_rear.cga",
        "street_garden.cga",
        "street_low.cga"
    ),
    seed: 0x005E_EDA1_7BAC_0003,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &[
        "Disc", "Door", "Pane", "Rail", "Roof", "Trim", "Tube", "Wall",
    ],
};
