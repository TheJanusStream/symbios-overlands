//! Berlin's low building in the hive's dress (#1598, redrawn #972): a
//! nursery, one or two storeys under a flower laid along the street.
//!
//! - **Its roof is petals**: two rows a side of broad rose petals over a row
//!   of wing cases at the eaves.
//! - **The brood sits down its middle**, veined eggs of three sizes, each in
//!   a claw of cases, to one side of the ridge and the other by turns.
//! - **Two stems at the door** bow over the street, a lamp hanging from
//!   each.
//!
//! What it shares with the hive's other four is in
//! [`street_grown`](super::street_grown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_grown::{ROUND, SOLID, hive_rules, materials};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_organic_street_low",
    name: "Hive Pod Row",
    description: "A low nursery under broad rose petals, veined eggs in claws of shell down its \
                  roof, a toothed mouth for a door and a lamp on a bowed stem to either side of \
                  it.",
    themes: &[ThemeArchetype::AlienOrganic],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A market's tall ground storey, and a pod's upper one.
    storey_m: (3.6, 2.9),
    rules: hive_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BB3_0003,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
