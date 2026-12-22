//! Berlin's hall in the painted city's dress (#1600, redrawn #972): a long
//! storehouse, or, where it trades, a market hall.
//!
//! - **A storehouse** has wide double doors, each under a mask of the rain
//!   god, small windows between them over a red foot, and a small door for
//!   people at its end; **a market** has stalls under slanting cloths to
//!   either side of one door and its mask.
//! - **A row of round columns**, lime on red, runs along the head of the wall
//!   between two mouldings, as on the palaces of the Puuc hills.
//! - **The roof** is `Pick`ed once: ridges of palm along the street, one to
//!   every twelve metres of depth, with feathers on them; or a flat deck
//!   behind stepped merlons, with sun combs on it.
//! - Its sides are party walls, blank, so halls stand flush in a row.
//!
//! What it shares with the city's other four is in
//! [`street_painted`](super::street_painted).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_painted::{materials, painted_rules};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "mesoamerican_street_hall",
    name: "Painted Storehouse Hall",
    description: "A long painted storehouse: wide double doors under masks of the rain god, or \
                  market stalls under slanting cloths, a row of round columns along the head of \
                  its wall, and ridges of palm or a crest of merlons and sun combs.",
    themes: &[ThemeArchetype::Mesoamerican],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A storehouse's tall floor, and a loft storey over it.
    storey_m: (5.5, 3.6),
    rules: painted_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BA6_0005,
    materials,
    round_meshes: &["Tube", "Disc", "Plume", "Colonnette"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Talud", "Frieze", "Lintel", "Merlon", "Canopy",
        "Disc", "Tube",
    ],
};
