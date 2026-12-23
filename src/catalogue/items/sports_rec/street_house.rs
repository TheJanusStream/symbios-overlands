//! The games' street house (#1598, redrawn #972), one of three by its fit:
//!
//! - **On masts**: three white masts before the front carry balconies whose
//!   fronts are bays of coloured cloth.
//! - **With shutters**: one shutter slides beside each window, the colours
//!   climbing across the front, flower boxes under every third.
//! - **With a wall** two fifths as wide as the front, where somebody runs,
//!   leaps, swims or dances before the sun; round balconies beside it.
//!
//! On its roof stand a pair of tents, a round tent in a garden, or a pitch
//! with two goals under lamps.
//!
//! What it shares with the games' other four is in
//! [`street_games`](super::street_games).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_games::{games_rules, materials};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "sports_rec_street_house",
    name: "Village House",
    description: "A white town house with the summer's four ribbons round it: balconies of \
                  cloth on masts, coloured shutters, or a wall where somebody leaps, and \
                  tents or a pitch on its roof.",
    themes: &[ThemeArchetype::SportsRec],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // A tall club room and shops below, then the rooms.
    storey_m: (4.2, 3.4),
    rules: games_rules!("street_games_back.cga", "street_house.cga"),
    seed: 0x005E_EDA1_7BAD_0001,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube"],
};
