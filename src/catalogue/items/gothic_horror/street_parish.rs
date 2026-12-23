//! What the haunted parish's five street buildings are built from (#972):
//! the openings, gables and roofs their rules share (`street_parish.cga`),
//! read ahead of each building's own, and one palette, so that a street of
//! them is one parish.
//!
//! - **Openings**: a pointed window behind a net of tracery (`Win`), a bay
//!   of two lights that stands out of its wall (`Oriel`), an oxblood door in
//!   a pointed arch between lanterns (`Entry`), black shopfronts (`Shops`).
//! - **Gables** (`Gable`): cusped boards, a rose or a lancet lit in its
//!   middle, an iron finial and a pinnacle at its foot.
//!   Or stepped like a crow's stair (`CrowGable`).
//! - **A turret** (`Turret`): round, on a corbel, amber slits, a witch's hat.
//! - **Walls**: ashlar, oxblood brick with pale quoins, or black boards over
//!   an ashlar foot; the trim is two steps lighter than any of them.
//! - **Roofs**: slates along the street behind the gables (`Along`), an iron
//!   cresting (`Crest`), tall brick chimneys that lean (`Stack`).

use std::collections::HashMap;

use crate::catalogue::items::street::{self, Glazing};
use crate::pds::SovereignMaterialSettings;

use super::coats::{Coat, boards, bricks, render};

/// A building's rules: the shared ones, then its own.
macro_rules! parish_rules {
    ($($own:literal),+) => {
        concat!(include_str!("street_parish.cga"), $("\n", include_str!($own)),+)
    };
}
pub(super) use parish_rules;

/// What a visitor cannot walk through in all five.
pub(super) const SOLID: &[&str] = &[
    "Wall", "Door", "Pane", "Roof", "Trim", "Fascia", "Chimney", "Iron",
];

/// The same where a round turret stands on a corner (`street_turret.cga`).
pub(super) const SOLID_ROUND: &[&str] = &[
    "Wall", "Door", "Pane", "Roof", "Trim", "Fascia", "Chimney", "Iron", "Drum",
];

/// What draws round.
pub(super) const ROUND: &[&str] = &["Drum"];

/// The parish's street palette: every slot the shared rules and the five
/// buildings' own name.
pub(crate) fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let mut palette = street::opening_materials(Glazing {
        frame: [0.030, 0.032, 0.036],
        panes: (4, 6),
        room: [0.95, 0.52, 0.16],
        shop: [0.90, 0.58, 0.28],
    });
    let dressing = render([0.78, 0.71, 0.55], [0.52, 0.48, 0.36], [0.7, 5.0, 1.2]);
    palette.extend(
        [
            ("Stone", Coat::Stone.into()),
            ("Boards", boards([0.085, 0.070, 0.058], 0.19)),
            ("Brick", bricks([0.235, 0.068, 0.045])),
            ("Dressing", dressing),
            ("Slate", Coat::Slate.into()),
            ("Iron", Coat::Iron.into()),
            ("Oxblood", Coat::Oxblood(0.2).into()),
            ("Timber", Coat::Oak(0.2).into()),
            ("Ruby", Coat::Ruby.into()),
            ("Cobalt", Coat::Cobalt.into()),
            ("Amber", Coat::Amber.into()),
            ("Ivy", Coat::Creeper.into()),
        ]
        .map(|(slot, material): (&str, SovereignMaterialSettings)| (slot.to_string(), material)),
    );
    palette
}
