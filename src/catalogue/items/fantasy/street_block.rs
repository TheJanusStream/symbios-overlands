//! Berlin's long block in the storybook quarter's dress (#1598, redrawn #972):
//! a guild range that hides its stairs in towers.
//!
//! - **A stair tower to every twelve metres**, on a corbel over its door, a
//!   window in each storey, and a witch's hat over the eaves.
//! - **Tall windows** in pairs between pale piers, the panes over them of
//!   rose and blue glass by turns; the piers end in gilded points.
//! - **Shops or homes** at the pavement; every door has a small hat, two
//!   lanterns, and a bough in blossom.
//! - **The roof** is steep slate along the street, dormers with a moon in
//!   them on either side of each tower.
//!
//! What it shares with the quarter's other four is in
//! [`street_storybook`](super::street_storybook).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_storybook::{materials, storybook_rules};

/// The block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "fantasy_street_block",
    name: "Elven Guild Range",
    description: "A long guild range: stair towers under bent witch's hats, tall windows with rose and \
                  blue glass between pale piers, moon dormers along a steep slate roof.",
    themes: &[ThemeArchetype::Fantasy],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // A hall's ground storey, then the range's storeys.
    storey_m: (4.0, 3.2),
    rules: storybook_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BB1_0002,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Beam", "Light", "Tube", "Disc",
    ],
};
