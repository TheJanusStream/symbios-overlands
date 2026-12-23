//! Berlin's street house in the painted town's dress (#1598, redrawn #972): an
//! insula, storeys of homes over shops.
//!
//! - **Two columns before the door**, red below and cream above, under a blue
//!   beam that carries what stands over the shops.
//! - **Over the ground storey** a gallery of columns with a lattice rail,
//!   garlands and its own tiles, or a lean-to of tiles the whole frontage.
//! - **Shops or a home**: red counters with jars let into them under slanting
//!   cloths where it trades, windows over a red foot where it does not.
//! - **One wash to a house**, cream, ochre or red, rolled once; blue
//!   shutters, and here and there a box of flowers on a sill.
//! - **The crown**: a blue frieze with gold roses, teeth, a cornice with
//!   leaf-shaped tiles along its edge, and a low roof with round covers.
//!
//! What it shares with the town's other four is in
//! [`street_stoa`](super::street_stoa).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_stoa::{materials, stoa_rules};

/// The house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "ancient_street_house",
    name: "Roman Insula",
    description: "Homes with blue shutters over shops with red counters, a gallery of columns, a tiled roof.",
    themes: &[ThemeArchetype::AncientClassical],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // Tall shops, and the storeys of homes over them.
    storey_m: (4.2, 3.3),
    rules: stoa_rules!("street_house.cga"),
    seed: 0x005E_EDA1_7BA1_0001,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Cornice", "Lintel", "Frieze", "Canopy", "Disc",
        "Tube",
    ],
};
