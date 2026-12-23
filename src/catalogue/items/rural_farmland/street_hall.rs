//! The hall in the farm's dress (#1600, redrawn #972): the grange, barn
//! beside barn.
//!
//! Every other one is a great red barn with crossed doors under a hex sign;
//! between them stand lower ones in another paint, a quilt square on their
//! gable and a cupola or a silo in their roof.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the farm
//! street's other four is in [`street_boards`](super::street_boards).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boards::{ROUND, SOLID, farm_rules, materials};

/// The building (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "rural_farmland_street_hall",
    name: "Grange Hall",
    description: "Barn beside barn: great crossed doors under a hex sign, lower ones between them with a cupola, a cock or a silo in the roof.",
    themes: &[ThemeArchetype::RuralFarmland],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A barn's height, and a loft's.
    storey_m: (5.5, 3.6),
    rules: farm_rules!(
        "street_shops.cga",
        "street_shutters.cga",
        "street_roofs.cga",
        "street_gables.cga",
        "street_cupola.cga",
        "street_yard.cga",
        "street_churn.cga",
        "street_hall.cga"
    ),
    seed: 0x005E_EDA1_7BA8_0005,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
