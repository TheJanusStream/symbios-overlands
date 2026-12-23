//! Berlin's low building in the haunted parish's dress (#1598, redrawn #972):
//! almshouses, or where it trades the undertaker and the neighbours.
//!
//! - **A stepped gable to every house**, taller than the walls it stands on, its door
//!   to one side and then the other, so that two doors stand together.
//! - **Rooms over the ground storey** lean out on a beam, bays and lancets by
//!   turns, and ivy climbs the corner.
//!
//! What it shares with the parish's other four is in
//! [`street_parish`](super::street_parish).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_parish::{SOLID, materials, parish_rules};

/// The row (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "gothic_horror_street_low",
    name: "Undertaker and Almshouses",
    description: "Small houses under gables taller than themselves: almshouses, or the \
                  undertaker's row.",
    themes: &[ThemeArchetype::GothicHorror],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    storey_m: (3.8, 3.0),
    rules: parish_rules!("street_ivy.cga", "street_low.cga"),
    seed: 0x005E_EDA1_7BB2_0003,
    materials,
    round_meshes: &[],
    solid_meshes: SOLID,
};
