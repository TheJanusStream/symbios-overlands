//! Berlin's long block in the painted town's dress (#1598, redrawn #972):
//! storeys of homes over a stoa.
//!
//! - **The stoa** runs the whole frontage: columns red below and cream above
//!   under a blue frieze with gold roses and a row of leaf-shaped tiles, so
//!   that a row of blocks shows one unbroken colonnade.
//! - **Sections of twelve metres**, each a stair: its door behind the stoa,
//!   and over it an axis between two pilasters, a balcony on every other
//!   storey.
//! - **Shops or homes** behind the stoa: red counters with jars let into
//!   them, or windows over a red foot.
//! - **A band to every storey**, blue and cream by turns; blue shutters.
//! - **The crown and the roof** are the street house's.
//!
//! What it shares with the town's other four is in
//! [`street_stoa`](super::street_stoa).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_stoa::{materials, stoa_rules};

/// The long block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "ancient_street_block",
    name: "Roman Stoa Block",
    description: "A long block over a painted stoa: red-footed columns, balconies, blue shutters, a tiled roof.",
    themes: &[ThemeArchetype::AncientClassical],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // A stoa two storeys of a poor house would fit in, and low homes over it.
    storey_m: (4.6, 3.1),
    rules: stoa_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BA1_0002,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Cornice", "Lintel", "Frieze", "Disc", "Tube",
    ],
};
