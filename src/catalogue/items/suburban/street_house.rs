//! Berlin's apartment house in the suburban theme's dress (#1598, redrawn
//! #972): the garden flats of a new district, three to seven storeys of
//! pastel stucco and white trim.
//!
//! - **The front**: a stair behind a tall screen of breeze blocks, lit from
//!   dusk, with the front door under a canopy at its foot and a starburst at
//!   its head; beside it one of three sorts of storey - balconies with a
//!   strong panel each, panels like a chequerboard, or windows set out in
//!   white frames. Homes or a row of shops under a neon line at the foot.
//! - **The roof**: a garden behind a parapet with the stair's head over it, a
//!   butterfly, a folded plate, or a tiled gable with three dormers.
//! - **The back** wears another of the three sorts, over a deck.
//! - **The end walls** carry a starburst, four stripes or creeper.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_sunday::{ROUND, SOLID_HEARTH, materials, sunday_rules};

/// The building (see the module docs); its rules are `street_sunday.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "suburban_street_house",
    name: "Suburban Porch House",
    description: "Garden flats in pastel stucco: a stair behind breeze blocks, balconies with \
                  strong panels, and a roof garden, a butterfly or a folded roof on top.",
    themes: &[ThemeArchetype::Suburban],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A corner store's tall ground storey, then each flat's modest rooms.
    storey_m: (4.0, 3.0),
    rules: sunday_rules!(
        "street_ends.cga",
        "street_roofs.cga",
        "street_fly.cga",
        "street_decks.cga",
        "street_idle.cga",
        "street_shops.cga",
        "street_tall.cga",
        "street_house.cga"
    ),
    seed: 0x005E_EDA1_7BA7_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_HEARTH,
};
