//! The low building in the farm's dress (#1598, redrawn #972): a feed store
//! where it trades, elsewhere the smithy, told by the sheaf or the horseshoe
//! on the edge of its tin roof.
//!
//! It shows the street its gable or its eaves with a gable in them, and a
//! wide lot two gables; behind it hay lies dry in a lean-to.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the farm
//! street's other four is in [`street_boards`](super::street_boards).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boards::{ROUND, SOLID, farm_rules, materials};

/// The building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "rural_farmland_street_low",
    name: "Feed Store and Smithy",
    description: "A small barn on the street: crossed loft doors, a tin roof on posts over pumpkins and crates, a sheaf or a horseshoe on its edge.",
    themes: &[ThemeArchetype::RuralFarmland],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A barn's high ground storey, and a loft's over it.
    storey_m: (3.8, 2.8),
    rules: farm_rules!(
        "street_paint.cga",
        "street_shutters.cga",
        "street_roofs.cga",
        "street_gables.cga",
        "street_crowns.cga",
        "street_cupola.cga",
        "street_barns.cga",
        "street_yard.cga",
        "street_churn.cga",
        "street_low.cga"
    ),
    seed: 0x005E_EDA1_7BA8_0003,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
