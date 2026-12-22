//! Berlin's detached house in the painted city's dress (#1600, redrawn #972):
//! a garden house on a terrace.
//!
//! - **Three courses of stone** run round its foot, and the door stands up a
//!   step between two feathered serpents.
//! - **Windows on all four sides**, between blue jambs under carved lintels;
//!   a carved band under every upper storey.
//! - **It stands in from its lot**: its walls stand `Eave` in from every
//!   side, so a roof of palm reaches out to the lot's edges and no further.
//! - **The roof** is `Pick`ed once: a steep hip of palm with a roll along its
//!   ridge and a fan of feathers at the front, or a flat deck behind a frieze
//!   and stepped merlons.
//!
//! What it shares with the city's other four is in
//! [`street_painted`](super::street_painted).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_painted::{materials, painted_rules};

/// The house (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "mesoamerican_street_detached",
    name: "Painted Garden House",
    description: "A painted house alone in its garden on three courses of stone: two feathered \
                  serpents at its door, screened windows on every side, and a steep palm roof \
                  with a fan of feathers, or a crest of stepped merlons.",
    themes: &[ThemeArchetype::Mesoamerican],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A house's rooms: the ground storey a little taller, where it is
    // entered.
    storey_m: (3.2, 3.0),
    rules: painted_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BA6_0004,
    materials,
    round_meshes: &["Tube", "Disc", "Plume"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Talud", "Frieze", "Lintel", "Merlon", "Disc",
        "Tube",
    ],
};
