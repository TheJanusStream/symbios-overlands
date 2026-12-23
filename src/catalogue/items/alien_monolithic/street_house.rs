//! Berlin's street house in black glass (#1598, redrawn #972): great slabs
//! stood on end side by side, one every four metres, each cut off on its own
//! slant at its own height and set a little before or behind the next.
//!
//! - **The clefts are its windows.** Between each two slabs a cleft of glass
//!   runs from the ground to the walls' top, a line of light at every
//!   storey; the slabs themselves are calm, but for one with writing on it.
//! - **The door lies under a slab** that hangs off the ground, light along
//!   its underside; where the house trades all of them hang, over shops.
//! - **The slabs run through**: the back is the same row from behind.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_blackglass::{blackglass_rules, materials};

/// The house (see the module docs); its rules are `street_blackglass.cga` and
/// `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_monolithic_street_house",
    name: "Monolith House",
    description: "A row of great black slabs on end, each cut on its own slant, with \
                  clefts of light between them and the door under one that hangs clear \
                  of the ground.",
    themes: &[ThemeArchetype::AlienMonolithic],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A tall ground storey for what hangs over the door, and the rest.
    storey_m: (4.6, 3.8),
    rules: blackglass_rules!("street_house.cga"),
    seed: 0x005E_EDA1_7BB4_0001,
    materials,
    round_meshes: &[],
    solid_meshes: &["Wall", "Door", "Pane", "Roof", "Trim"],
};
