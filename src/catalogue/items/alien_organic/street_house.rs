//! Berlin's street house in the hive's dress (#1598, redrawn #972): a tower
//! house clad like a beetle, its door a mouth, its chimneys claws.
//!
//! - **The front looks back.** The mouth stands in the middle of the ground
//!   storey, a wide veined membrane to either side of it where the house
//!   trades and pods where it does not: a face at the foot of the tower.
//! - **Scaled, storey by storey**: under every row of pods lies an apron of
//!   wing cases, four hues at random, over a seam of light and under a roll
//!   of flesh.
//! - **Two ivory horns** spring from the ground at the corners, lean to the
//!   wall and flare out over the roof, a lamp hanging from each.
//! - **The roof is a back** along the street under three rows of wing cases
//!   a side, and three chimneys breathe at its ridge.
//!
//! What it shares with the hive's other four is in
//! [`street_grown`](super::street_grown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_grown::{ROUND, SOLID, hive_rules, materials};

/// The tower house (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "alien_organic_street_house",
    name: "Hive Tower House",
    description: "A tower house clad in beetles' wing cases: a toothed mouth for a door between \
                  two veined membranes, round pod windows, ivory horns at its corners and \
                  breathing chimneys on its back.",
    themes: &[ThemeArchetype::AlienOrganic],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A tall ground segment, its maw and stalls, and the brood storeys.
    storey_m: (4.4, 3.5),
    rules: hive_rules!("street_house.cga"),
    seed: 0x005E_EDA1_7BB3_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
