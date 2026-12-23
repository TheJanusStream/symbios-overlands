//! The long block in the farm's dress (#1598, redrawn #972): a dairy's row,
//! house by house of twelve metres, each in a paint of its own.
//!
//! One has porches under a great gable, one two gables with quilt squares
//! between them, and one the dairy's sign on its flat roof: a milk churn as
//! big as a room, a star on its belly.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the farm
//! street's other four is in [`street_boards`](super::street_boards).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boards::{ROUND, SOLID, farm_rules, materials};

/// The building (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "rural_farmland_street_block",
    name: "Dairy Row",
    description: "A row of boarded houses in red, milk, indigo and gold: gambrels, porches with quilts, and a milk churn as big as a room on a roof.",
    themes: &[ThemeArchetype::RuralFarmland],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The dairy's high ground storey, and flats over it.
    storey_m: (4.2, 3.2),
    rules: farm_rules!(
        "street_shops.cga",
        "street_shutters.cga",
        "street_roofs.cga",
        "street_gables.cga",
        "street_crowns.cga",
        "street_porch.cga",
        "street_yard.cga",
        "street_churn.cga",
        "street_block.cga"
    ),
    seed: 0x005E_EDA1_7BA8_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
