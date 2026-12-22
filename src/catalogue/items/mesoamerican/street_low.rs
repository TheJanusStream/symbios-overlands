//! Berlin's low building in the painted city's dress (#1598, redrawn #972):
//! where it houses people, a row of adobe houses; where it trades, a market
//! hall.
//!
//! - **The row**: a house to every five metres, each under its own roof of
//!   palm with feathers at the ridge, a lime seat along its wall, maize
//!   strung up by the door and a clay jar beside it.
//! - **The market hall**: stalls under slanting cloths to either side of a
//!   door the rain god looks down on, one palm roof along the street.
//! - **One wash to a row**, adobe, ochre, lime or rose, and a carved belt
//!   under the eaves; an upper storey, where it has one, over a moulding.
//!
//! What it shares with the city's other four is in
//! [`street_painted`](super::street_painted).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_painted::{materials, painted_rules};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "mesoamerican_street_low",
    name: "Adobe House Row",
    description: "A row of adobe houses, each under its own palm roof, with a seat along the \
                  wall, maize strung up by the door and a jar beside it - or, where the street \
                  trades, a market hall under one long roof.",
    themes: &[ThemeArchetype::Mesoamerican],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A ground storey, and an upper one.
    storey_m: (3.4, 2.9),
    rules: painted_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BA6_0003,
    materials,
    round_meshes: &["Tube", "Disc", "Plume"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Frieze", "Lintel", "Canopy", "Disc", "Tube",
    ],
};
