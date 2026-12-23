//! What the carved wharf's five street buildings are built from (#972): the
//! shapes and openings their rules share (`street_wharf.cga`), read ahead of
//! each building's own, and one palette, so that a street of them is one
//! town with the rest of the kit.
//!
//! - **Shapes**: a bar from point to point (`Bar`), a round plate facing the
//!   street (`Plate`), a beast's head out of six bars (`Beast`), and what
//!   dresses every gable - two red boards that cross over its peak and end
//!   in beasts, a sun wheel under them (`GableTrim`).
//! - **Openings**: windows in white frames, some between blue shutters
//!   (`Bays`), a strapped plank door between carved jambs (`Door`), and
//!   shops, each a carved counter under a striped woollen cloth with two
//!   shields over it (`Shops`).
//! - **Bands**: a carved band between two yellow lines at every storey's
//!   foot (`Band`), carved corner posts, a gallery with crossed boards
//!   (`Gallery`).

use std::collections::HashMap;

use crate::catalogue::items::street::{self, Glazing};
use crate::pds::SovereignMaterialSettings;

use super::coats::{Coat, painted_staves};

/// A building's rules: the shared ones, then its own.
macro_rules! wharf_rules {
    ($own:literal) => {
        concat!(include_str!("street_wharf.cga"), "\n", include_str!($own))
    };
}
pub(super) use wharf_rules;

/// The meshes one can walk into; the rest is trim.
pub(super) const SOLID: &[&str] = &["Wall", "Door", "Pane", "Roof", "Plinth", "Gallery"];
pub(super) const SOLID_NO_GALLERY: &[&str] = &["Wall", "Door", "Pane", "Roof", "Plinth"];

/// The wharf's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let mut m = street::opening_materials(Glazing {
        frame: [0.90, 0.84, 0.70],
        panes: (2, 3),
        room: [1.0, 0.50, 0.17],
        shop: [1.0, 0.56, 0.23],
    });
    m.extend(
        [
            ("Red", painted_staves([0.54, 0.075, 0.035])),
            ("Ochre", painted_staves([0.80, 0.47, 0.11])),
            ("Tar", painted_staves([0.30, 0.105, 0.043])),
            ("White", Coat::Chalk.into()),
            ("Yellow", Coat::Yellow.into()),
            ("Blue", Coat::Blue.into()),
            ("Knots", Coat::DarkKnots.into()),
            ("Scales", Coat::Scales.into()),
            ("Turf", Coat::Turf.into()),
            ("Stone", Coat::FieldStone.into()),
        ]
        .map(|(slot, material): (&str, SovereignMaterialSettings)| (slot.to_string(), material)),
    );
    m
}
