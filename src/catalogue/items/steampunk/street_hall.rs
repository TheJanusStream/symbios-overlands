//! The hall in the brass fair's dress (#1600, redrawn #972): an exhibition
//! hall. A barrel of glass and iron ends to the street in a peacock's fan as
//! wide as the vault, between two towers with domes.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_fair::{fair_rules, materials};

/// The building (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "steampunk_street_hall",
    name: "Steam Works Hall",
    description: "An exhibition hall of iron and glass: a great barrel vault with a peacock's fan in its front, between two domed towers.",
    themes: &[ThemeArchetype::Steampunk],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (6.0, 4.0),
    rules: fair_rules!("street_fair_large.cga", "street_hall.cga"),
    seed: 0x005E_EDA1_7BAE_0005,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Tube", "Disc", "Stack",
    ],
};
