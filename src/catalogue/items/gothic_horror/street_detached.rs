//! Berlin's detached house in the haunted parish's dress (#1600, redrawn
//! #972): the house at the end of the lane that nobody visits.
//!
//! - **A tower** stands out of its front corner, a lancet to every storey, a
//!   lit room under the hat at its top.
//! - **Steep gables** beside it, a bay hung out under the first of them.
//! - **Windows on every side**: it has no neighbours, and ivy has come up
//!   the front.
//!
//! What it shares with the parish's other four is in
//! [`street_parish`](super::street_parish).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_parish::{SOLID, materials, parish_rules};

/// The villa (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "gothic_horror_street_detached",
    name: "Gothic Villa",
    description: "A villa alone in its garden: a corner tower under a witch's hat, steep \
                  gables beside it.",
    themes: &[ThemeArchetype::GothicHorror],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    storey_m: (3.6, 3.2),
    rules: parish_rules!("street_ivy.cga", "street_detached.cga"),
    seed: 0x005E_EDA1_7BB2_0004,
    materials,
    round_meshes: &[],
    solid_meshes: SOLID,
};
