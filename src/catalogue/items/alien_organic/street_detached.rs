//! Berlin's detached house in the hive's dress (#1600, redrawn #972): a pod
//! grown alone, a scaled cone on it and a horn at every corner.
//!
//! - **It stands in from its lot**, a metre at its sides and 0.8 m to front
//!   and back, so its horns and its eaves stay within it.
//! - **Pods on all four sides**, in rings of flesh but at the back, over
//!   aprons of wing cases on the front and the back.
//! - **The cap** is a cone with light in its seams under two skirts of wing
//!   cases, a row of them over every eave, and one chimney at its tip.
//!
//! What it shares with the hive's other four is in
//! [`street_grown`](super::street_grown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_grown::{ROUND, SOLID_WITH_DECK, hive_rules, materials};

/// The brood pod (see the module docs); its rules are
/// `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_organic_street_detached",
    name: "Hive Brood Pod",
    description: "A pod grown alone: round windows on every side, a toothed mouth for a door, an \
                  ivory horn at each corner and a cone of wing cases with light in its seams.",
    themes: &[ThemeArchetype::AlienOrganic],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A pod's tall ground segment, its maw, and the brood segments over it.
    storey_m: (3.4, 3.0),
    rules: hive_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BB3_0004,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_WITH_DECK,
};
