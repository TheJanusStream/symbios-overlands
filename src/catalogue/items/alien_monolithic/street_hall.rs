//! Berlin's hall in black glass (#1600, redrawn #972): a long body in great
//! slices, all cut off on the same slant, light in the cuts between them and
//! a tall blade leaning before every cut.
//!
//! - **A slice** is eight to ten metres wide and runs through the building
//!   from front to back; every second one of a works, and every one of a
//!   store, hangs over its gate with light along its underside.
//! - **A works or a store**: gates of two great leaves with a hair of light
//!   between them, or shops' windows; people go in by a door of their own.
//! - **The blades** stand 1.9 m out at their feet and run up past the walls
//!   to the slices' heads: seen along the street they are the building.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_blackglass::{blackglass_rules, materials};

/// The hall (see the module docs); its rules are `street_blackglass.cga` and
/// `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_monolithic_street_hall",
    name: "Monolith Vault Hall",
    description: "A long hall in great black slices, all cut on one slant, light in the \
                  cuts and a tall blade leaning before each.",
    themes: &[ThemeArchetype::AlienMonolithic],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A hall's clear height, and an upper hall over it.
    storey_m: (7.0, 4.4),
    rules: blackglass_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BB4_0005,
    materials,
    round_meshes: &[],
    solid_meshes: &["Wall", "Door", "Pane", "Roof", "Trim"],
};
