//! Berlin's hall in the haunted parish's dress (#1600, redrawn #972): a mill or a
//! market in a row of naves.
//!
//! - **A gable to every nave**, a rose in it, a pinnacle in the valley
//!   between one and the next, each roof running front to back.
//! - **Ashlar** or brick, dressed in pale stone.
//! - **Buttresses** in two steps between the fronts; great lancets, or black
//!   shopfronts where it trades; a door in every third nave.
//!
//! What it shares with the parish's other four is in
//! [`street_parish`](super::street_parish).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_parish::{SOLID, materials, parish_rules};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "gothic_horror_street_hall",
    name: "Gothic Mill Hall",
    description: "Nave beside nave, each under its own gable with a rose alight: a mill or a \
                  market.",
    themes: &[ThemeArchetype::GothicHorror],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    storey_m: (6.0, 4.0),
    rules: parish_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BB2_0005,
    materials,
    round_meshes: &[],
    solid_meshes: SOLID,
};
