//! Berlin's long block in the colours that came back (#1598, redrawn
//! #972): a slab of prefabricated flats, its panels painted by whoever lives
//! behind them.
//!
//! - **A section is twelve metres**: its stair in the middle, up which a
//!   sunflower is painted to the roof, and a flat to either side.
//! - **The panels** make a quilt: by turns and by chance turquoise, sun,
//!   coral and bone.
//! - **The balconies** are gardens, each with a breastwork of its own.
//! - **On the deck** stand glasshouses, huts and windmills, one to a
//!   section; **the yard side** has stairs, washing and more of the quilt.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_patched::{ROUND, SOLID, materials, patched_rules};

/// The building (see the module docs); its rules are `street_patched.cga`,
/// the parts of the kit named here, and `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "post_apoc_street_block",
    name: "Salvaged Block",
    description: "A slab block mended bay by bay: a quilt of painted panels, gardens on its balconies, glasshouses on top.",
    themes: &[ThemeArchetype::PostApoc],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    storey_m: (3.4, 2.9),
    rules: patched_rules!("street_patched_life.cga", "street_patched_stair.cga", "street_patched_sun.cga", "street_patched_deck.cga", "street_patched_tins.cga", "street_patched_hut.cga", "street_patched_shops.cga"; "street_block.cga"),
    seed: 0x005E_EDA1_7BB5_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
