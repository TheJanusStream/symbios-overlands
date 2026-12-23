//! The games' hall (#1600, redrawn #972), one of three by its fit, in bays
//! about 12 m wide: under pointed tents as wide as a bay, under vaults that
//! rise and fall like water, or flat with a pitch and floodlights on it
//! behind a rail of cards. White masts before the front hold its roof by
//! cables; beside each door somebody runs, leaps, swims or dances.
//!
//! What it shares with the games' other four is in
//! [`street_games`](super::street_games).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_games::{games_rules, materials};

/// The building (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "sports_rec_street_hall",
    name: "Games Hall",
    description: "A sports hall of white masts and glass, a tall figure beside each door, \
                  under pointed tents, waves of vaults, or a floodlit pitch.",
    themes: &[ThemeArchetype::SportsRec],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A hall's clear height, and a gallery over it.
    storey_m: (7.0, 4.0),
    rules: games_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BAD_0005,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube"],
};
