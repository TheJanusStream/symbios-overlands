//! Berlin's long block in the roadside strip's dress (#1598, redrawn #972):
//! the great motor lodge at the interchange, six to twelve storeys.
//!
//! - **The front**: a slab in sections, each in its own sort of storey -
//!   galleries, ribbons of glass or checkered enamel panels - about a round
//!   tower of glass brick, or a cherry fin that carries a picture in neon.
//!   Shops over fluted steel at the foot, or rooms.
//! - **The roof**: a restaurant like a flying saucer, a terrace with a pool,
//!   or the zigzag.
//! - **The back**: galleries or ribbons again, over the stripes.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_strip::{ROUND, SOLID, materials, strip_rules};

/// The building (see the module docs); its rules are `street_strip.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "roadside_street_block",
    name: "Googie Motor Lodge",
    description: "Long lodge in enamel and steel: checkered panels or galleries end to end, a round glass-brick \
                  tower with fins and a star, and a flying saucer, a zigzag or a pool on top.",
    themes: &[ThemeArchetype::Roadside],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // A lobby's or a shop's tall ground storey, then the lodge's rooms.
    storey_m: (4.0, 3.1),
    rules: strip_rules!(
        "street_neon.cga",
        "street_ends.cga",
        "street_roofs.cga",
        "street_deck.cga",
        "street_shops.cga",
        "street_tall.cga",
        "street_block.cga"
    ),
    seed: 0x005E_EDA1_7BAB_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
