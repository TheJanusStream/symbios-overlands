//! The detached house in the farm's dress (#1600, redrawn #972): painted
//! boards on fieldstone, shutters on every window, a chimney of fieldstone up
//! one end and sunflowers along the other.
//!
//! Its gambrel lies along the street with dormers in it, or shows the street
//! a gable with a quilt square; the porch has a quilt on its rail.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the farm
//! street's other four is in [`street_boards`](super::street_boards).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boards::{ROUND, farm_rules, materials};

/// The building (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "rural_farmland_street_detached",
    name: "Quilted Farmhouse",
    description: "A farmhouse in its garden: a gambrel with a quilt square, a fieldstone chimney, a quilt on the porch rail, sunflowers.",
    themes: &[ThemeArchetype::RuralFarmland],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A farm kitchen's ground storey, and the bedrooms over it.
    storey_m: (3.1, 2.9),
    rules: farm_rules!(
        "street_paint.cga",
        "street_shutters.cga",
        "street_roofs.cga",
        "street_cupola.cga",
        "street_yard.cga",
        "street_churn.cga",
        "street_detached.cga"
    ),
    seed: 0x005E_EDA1_7BA8_0004,
    materials,
    round_meshes: ROUND,
    solid_meshes: &[
        "Chimney", "Disc", "Door", "Pane", "Roof", "Trim", "Tube", "Wall",
    ],
};
