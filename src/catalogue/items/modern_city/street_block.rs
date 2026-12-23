//! The long block in the great city's dress (#1598, redrawn #972): a slab of
//! flats as 1931 would have drawn it, a stair to every twelve metres. Two
//! ages, by its fit:
//!
//! - **The garden flats**, in one of five bricks: a stone
//!   line at every sill and lintel, and on either side of each stair a stack
//!   of rounded balconies, some of them planted.
//! - **The glass slab**: sky glass and bronze between white fins.
//!
//! What keeps a hundred metres of either from being a wall are the stairs:
//! each is a tower of limestone with a lit slot up its middle, that ends over
//! the roof in a lantern with a gilded sunburst. Between the lanterns stand
//! water tanks, skylights and gardens; the courtyard side has its own
//! balconies on iron.
//!
//! What it shares with the city's other four is in
//! [`street_metropolis`](super::street_metropolis).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_metropolis::{materials, metropolis_rules};

/// The block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "city_street_block",
    name: "City Long Block",
    description: "Long block of flats: stacks of rounded balconies, stair towers with lit lanterns, tanks on its roof.",
    themes: &[ThemeArchetype::ModernCity],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The entrance storey, then a slab's low ones.
    storey_m: (3.4, 2.9),
    rules: metropolis_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BA0_0002,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc",
    ],
};
