//! Berlin's detached house in the nordic theme's dress (#1600, redrawn #972):
//! a painted wooden house that stands free, windows on all its sides.
//!
//! - **The porch**: two carved posts and a steep gable of its own, whose
//!   boards cross and end in beasts.
//! - **The roof** along the street is `Pick`ed once, split scales or turf,
//!   a beast looking out from each end of its ridge; a house of more than
//!   one storey often (`Pick`) has a cross-gable over its porch.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_wharf::{SOLID_NO_GALLERY, materials, wharf_rules};

/// The building (see the module docs); its rules are `street_wharf.cga` and
/// `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "nordic_street_detached",
    name: "Nordic Timber House",
    description: "Painted board house in its garden: a beast-gabled porch, carved posts, a turf or scale roof with beasts.",
    themes: &[ThemeArchetype::Nordic],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // The ground storey over its plinth, and the rooms over it.
    storey_m: (3.0, 2.7),
    rules: wharf_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BA4_0004,
    materials,
    round_meshes: &["Disc"],
    solid_meshes: SOLID_NO_GALLERY,
};
