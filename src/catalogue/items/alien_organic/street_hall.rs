//! Berlin's hall in the hive's dress (#1600, redrawn #972): a woodlouse as
//! long as a street front.
//!
//! - **A shell to every six metres**, violet and teal by turns, each tucked
//!   under the next, with light shining out of the joints, and a row of wing
//!   cases along its eaves.
//! - **A leg at every joint**, down the front and down the back: a knee of
//!   flesh, a shin of ivory and a spur over the eave.
//! - **A mouth in every third segment** and a wide membrane in the others,
//!   the shop's where it trades; chimneys on its back and two feelers with
//!   lamps over its first segment.
//!
//! What it shares with the hive's other four is in
//! [`street_grown`](super::street_grown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_grown::{ROUND, SOLID, hive_rules, materials};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_organic_street_hall",
    name: "Hive Digestion Hall",
    description: "A woodlouse the length of a street front: violet and teal shells tucked one \
                  under the next, light in their joints, ivory legs, wide membranes and toothed \
                  mouths between them, and two feelers with lamps.",
    themes: &[ThemeArchetype::AlienOrganic],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A hall's tall ground segment, and a brood storey over it.
    storey_m: (6.4, 4.0),
    rules: hive_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BB3_0005,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
