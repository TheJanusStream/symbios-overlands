//! The long block in the works town's dress (#1598, redrawn #972), one of
//! two by its fit.
//!
//! - **The works palace**: glazed brick in fins from the pavement to past the
//!   roof, green glass between them, two round white stair towers, a lit
//!   picture as large as a clock over the middle, and banded chimneys behind.
//! - **The works' flats**: a pale slab whose balconies are painted in four
//!   colours, each a step on from its neighbour, so that a stripe climbs
//!   across the whole front.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_works::{materials, works_rules};

/// The building (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "industrial_park_street_block",
    name: "Factory Floors Block",
    description: "A many-storeyed works palace of brick fins and green glass, or flats with a rainbow of balconies.",
    themes: &[ThemeArchetype::IndustrialPark],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The loading floor, then the factory floors over it.
    storey_m: (4.8, 3.9),
    rules: works_rules!("street_works_roof.cga", "street_block.cga"),
    seed: 0x005E_EDA1_7BA9_0002,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc", "Stack",
    ],
};
