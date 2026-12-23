//! Berlin's street house in the university town's dress (#1598, redrawn
//! #972): four kinds of house of three to seven storeys, no two neighbours
//! alike.
//!
//! - **The society's house**: ranks of white sashes in brick with limestone
//!   quoins, two tall pilasters under a pediment with a blue dial in it, a
//!   mansard, and a white cupola with a copper dome.
//! - **The college's**: shaped gables with stone copings, each over a canted
//!   oriel, a steep roof behind them and tall chimneys at the ends.
//! - **The banded one**: stripes of limestone in the brick, a round turret
//!   on its corner under a copper dome, dormers in the mansard.
//! - **The palace**: limestone all over, arched windows between half columns,
//!   and on its flat roof a glass house and an astronomer's dome.
//! - **All of them** stand on a limestone storey: shops where the ground
//!   floor trades, a home's sashes where it does not, and the blue door in
//!   its white porch between two lanterns. The back has a stair turret, iron
//!   balconies and scarlet ivy.
//!
//! What it shares with the town's other four is in
//! [`street_college`](super::street_college).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_college::{college_rules, materials};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "civic_campus_street_house",
    name: "Civic Townhouse",
    description: "A brick or limestone house of the university quarter: white sashes, a blue door \
                  in a white porch, and a cupola, gables or a domed turret on its roof.",
    themes: &[ThemeArchetype::CivicCampus],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // The piano nobile's tall rooms: the ground storey, and every storey
    // above it.
    storey_m: (4.6, 3.8),
    rules: college_rules!(
        "street_party.cga",
        "street_signs.cga",
        "street_roof.cga",
        "street_dorm.cga",
        "street_mansard.cga",
        "street_deck.cga",
        "street_glass.cga",
        "street_dome.cga",
        "street_shops.cga",
        "street_front.cga",
        "street_order.cga",
        "street_sash.cga",
        "street_turret.cga",
        "street_gable.cga",
        "street_rear.cga",
        "street_stair.cga",
        "street_house.cga"
    ),
    seed: 0x005E_EDA1_7BAC_0001,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &[
        "Disc", "Door", "Pane", "Rail", "Roof", "Trim", "Tube", "Wall",
    ],
};
