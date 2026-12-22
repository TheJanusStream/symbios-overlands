//! Berlin's long block in the painted city's dress (#1598, redrawn #972): a
//! palace range behind a portico.
//!
//! - **A portico of round red columns** on lime feet stands along the whole
//!   street under a carved beam; the doors and the stalls, or the windows,
//!   lie in its shade.
//! - **Sections of twelve metres**, each with its door, its windows, and an
//!   axis from which the rain god looks out of a carved red panel on the
//!   second storey and on every third above it.
//! - **A band under every storey**, a moulding and a carved frieze by turns.
//! - **The crest**: a frieze, stepped merlons, and to every section a comb
//!   with the sun's face in it under a fan of feathers.
//!
//! What it shares with the city's other four is in
//! [`street_painted`](super::street_painted).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_painted::{materials, painted_rules};

/// The block (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "mesoamerican_street_block",
    name: "Palace Range Block",
    description: "A long painted palace range: a portico of round red columns under a carved \
                  beam, the rain god's masks along its storeys, and over its stepped merlons a \
                  row of combs with the sun's face.",
    themes: &[ThemeArchetype::Mesoamerican],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The portico storey, then the range's storeys.
    storey_m: (4.2, 3.2),
    rules: painted_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BA6_0002,
    materials,
    round_meshes: &["Tube", "Disc", "Plume", "Pier"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Talud", "Frieze", "Lintel", "Merlon", "Canopy",
        "Disc", "Tube", "Pier",
    ],
};
