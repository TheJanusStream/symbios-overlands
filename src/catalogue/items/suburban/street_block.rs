//! Berlin's long block in the suburban theme's dress (#1598, redrawn #972):
//! the slab of an international building exhibition of the fifties, a white
//! grid with strong panels strewn over it.
//!
//! - **Sections**: every eleven to twelve metres a stair behind breeze
//!   blocks with its own front door and star, and three bays in a paint of
//!   their own, so that a slab reads as a row of houses.
//! - **The grid**: deep and white, shallow, or balconies from end to end;
//!   the panels behind it fall in tangerine, turquoise, lemon, white and the
//!   section's paint.
//! - **The roof** is a place: a garden with a pool and a folded pavilion, a
//!   tennis court, a penthouse under a butterfly - or the folded plate from
//!   end to end.
//! - **Shops** along the ground storey where the street trades, homes behind
//!   sandstone where it does not.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_sunday::{ROUND, SOLID, materials, sunday_rules};

/// The building (see the module docs); its rules are `street_sunday.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "suburban_street_block",
    name: "Suburban Garden Block",
    description: "A slab of flats: a white grid with strong panels strewn over it, stairs \
                  behind breeze blocks, and a pool or a tennis court on the roof.",
    themes: &[ThemeArchetype::Suburban],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The plinth storey, then the block's low storeys.
    storey_m: (3.6, 2.9),
    rules: sunday_rules!(
        "street_ends.cga",
        "street_roofs.cga",
        "street_fly.cga",
        "street_decks.cga",
        "street_shops.cga",
        "street_tall.cga",
        "street_block.cga"
    ),
    seed: 0x005E_EDA1_7BA7_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
