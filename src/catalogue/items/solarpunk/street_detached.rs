//! Berlin's detached house in the solarpunk theme's dress (#1600, redrawn
//! #972): a garden house of one to three storeys, one of four.
//!
//! - **The leaf**: cream plaster under a steep roof of turquoise scales,
//!   its gable to the street filled with a rose window of petals.
//! - **The burrow**: sage plaster under a roof of turf in flower that comes
//!   far down over a verandah on branching ribs.
//! - **The sunflower**: larch boards, a flat roof that is a meadow, and over
//!   it a great flower of solar glass on a stalk.
//! - **The glass one**: blush plaster and a glass house on its roof.
//! - **All of them** have windows with flower boxes on every side, a
//!   leaf-green door under a fan of glass, and a creeper or two.
//!
//! What it shares with the theme's other four is in
//! [`street_petal`](super::street_petal).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_petal::{materials, petal_rules};

/// The building (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "solarpunk_street_detached",
    name: "Garden Eco House",
    description: "A plastered or larch house in its garden, flower boxes at every window, under \
                  turquoise scales, flowering sod or a sunflower of solar glass.",
    themes: &[ThemeArchetype::Solarpunk],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A family house's rooms: a little taller below, where it is entered.
    storey_m: (3.2, 2.9),
    rules: petal_rules!("street_roof.cga", "street_detached.cga"),
    seed: 0x005E_EDA1_7BAF_0004,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &["Disc", "Door", "Pane", "Roof", "Trim", "Tube", "Wall"],
};
