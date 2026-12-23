//! Berlin's low building in black glass (#1598, redrawn #972): a battered
//! body with deep notches cut into it, and a capstone that hangs over it on
//! a sheet of light.
//!
//! - **Homes**: the masses lean back from the street, a notch every four
//!   metres with a tall window at its bottom, the door in one of them.
//! - **Trade**: a hall of light behind a row of black blades, under the same
//!   capstone, the door between two of the blades.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_blackglass::{blackglass_rules, materials};

/// The low building (see the module docs); its rules are `street_blackglass.cga` and
/// `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_monolithic_street_low",
    name: "Glyph Pavilion",
    description: "A low battered body of black glass with deep notches of light, its \
                  capstone hanging clear over it - or, where the street trades, a hall \
                  of light behind black blades.",
    themes: &[ThemeArchetype::AlienMonolithic],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A tall ground storey, and a lower one over it.
    storey_m: (4.0, 3.0),
    rules: blackglass_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BB4_0003,
    materials,
    round_meshes: &[],
    solid_meshes: &["Wall", "Door", "Pane", "Roof", "Trim"],
};
