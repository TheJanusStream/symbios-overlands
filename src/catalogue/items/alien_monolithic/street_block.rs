//! Berlin's long block in black glass (#1598, redrawn #972): drawers of
//! glass lying on ribbons of light, some pulled out over the street and some
//! pushed in.
//!
//! - **Every storey is a ribbon and a drawer**: the windows run in one low
//!   band, and what lies on it is one black block, or two that part at a
//!   third of its length, each at one of three depths.
//! - **Sections of twelve metres**, as a slab is built: two stacks of
//!   drawers, and between them a cleft of glass from the first storey to the
//!   roof, over the section's door.
//! - **The ground storey stands back** under the first drawers.
//! - **Over the walls** one last course lies on a sheet of light, and three
//!   more, each smaller, on theirs over one section.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_blackglass::{blackglass_rules, materials};

/// The long block (see the module docs); its rules are `street_blackglass.cga` and
/// `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_monolithic_street_block",
    name: "Monolith Block",
    description: "A long stack of black glass drawers, pulled out and pushed in over \
                  ribbons of light, three more hanging over its roof.",
    themes: &[ThemeArchetype::AlienMonolithic],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The storey that stands back, then the drawers.
    storey_m: (4.0, 3.2),
    rules: blackglass_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BB4_0002,
    materials,
    round_meshes: &[],
    solid_meshes: &["Wall", "Door", "Pane", "Roof", "Trim"],
};
