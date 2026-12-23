//! Berlin's detached house in the roadside strip's dress (#1600, redrawn
//! #972): where the people of the strip live, one to three storeys.
//!
//! - **The house**: bands of colour round it, a round bay of glass brick at
//!   the door, portholes, picture windows under eyebrows, a carport.
//! - **The roof**: a ship's deck with rails, a parasol and a funnel of a
//!   chimney; the wing; or the zigzag. Every one has its hearth.
//! - **The back**: a terrace with a pool or loungers.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_strip::{ROUND, SOLID_HEARTH, materials, strip_rules};

/// The building (see the module docs); its rules are `street_strip.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "roadside_street_detached",
    name: "Ranch House",
    description: "Streamlined house with a glass-brick bay, portholes, rails like a ship's and a striped \
                  chimney, or one under a wing or a zigzag, with a saguaro by the door.",
    themes: &[ThemeArchetype::Roadside],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A ranch house's low rooms.
    storey_m: (3.0, 2.8),
    rules: strip_rules!(
        "street_roofs.cga",
        "street_wing.cga",
        "street_deck.cga",
        "street_detached.cga"
    ),
    seed: 0x005E_EDA1_7BAB_0004,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_HEARTH,
};
