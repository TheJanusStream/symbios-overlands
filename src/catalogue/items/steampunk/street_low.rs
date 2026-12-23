//! The low building in the brass fair's dress (#1598, redrawn #972): a row
//! of tiled cottages with a fan in every gable or, where the street trades, a
//! market hall under barrels of glass, with shops along its foot.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_fair::{fair_rules, materials};

/// The building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "steampunk_street_low",
    name: "Tinker's Workshop",
    description: "A row of tiled cottages with fans in their gables or, where it trades, a market hall of iron and glass.",
    themes: &[ThemeArchetype::Steampunk],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (4.0, 3.0),
    rules: fair_rules!("street_fair_large.cga", "street_low.cga"),
    seed: 0x005E_EDA1_7BAE_0003,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Tube", "Disc", "Stack",
    ],
};
