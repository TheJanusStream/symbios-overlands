//! The long block in the brass fair's dress (#1598, redrawn #972): a palace
//! of tiles between two streets, bays of glass on iron stems up its front,
//! copper domes over them, and shops or homes along its foot.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_fair::{fair_rules, materials};

/// The building (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "steampunk_street_block",
    name: "Foundry Block",
    description: "A long tiled palace of the brass fair: bays of glass and iron stems under copper domes, shops along its foot.",
    themes: &[ThemeArchetype::Steampunk],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (4.2, 3.3),
    rules: fair_rules!("street_fair_large.cga", "street_block.cga"),
    seed: 0x005E_EDA1_7BAE_0002,
    materials,
    round_meshes: &["Tube", "Disc", "Stack"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Tube", "Disc", "Stack",
    ],
};
