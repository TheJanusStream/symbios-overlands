//! The street house in the farm's dress (#1598, redrawn #972): a seed
//! merchant's, and one of three by its fit.
//!
//! - **The granary**: loft doors one over the other under a great gable, a
//!   sack on the rope of its hay beam.
//! - **The two gables**: between them a quilt square for every storey.
//! - **The porches**: one on every storey, quilts on their rails, under a
//!   roof along the street with a cupola and its cock.
//!
//! Where it trades, a tulip on a board hangs over a striped awning and the
//! trays of the season.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the farm
//! street's other four is in [`street_boards`](super::street_boards).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boards::{ROUND, SOLID, farm_rules, materials};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "rural_farmland_street_house",
    name: "Seed Merchant's House",
    description: "Tall boarded house under a gambrel: loft doors and a hoist, or porches with quilts out to air, a quilt square on the gable.",
    themes: &[ThemeArchetype::RuralFarmland],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // The shop's or the kitchen's high ground storey, and the bedrooms'.
    storey_m: (4.0, 3.3),
    rules: farm_rules!(
        "street_paint.cga",
        "street_shops.cga",
        "street_shutters.cga",
        "street_roofs.cga",
        "street_gables.cga",
        "street_crowns.cga",
        "street_cupola.cga",
        "street_barns.cga",
        "street_porch.cga",
        "street_yard.cga",
        "street_house.cga"
    ),
    seed: 0x005E_EDA1_7BA8_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
