//! The games' villa (#1600, redrawn #972), one of three by its fit: under
//! one great tent whose eaves stand on four masts, under four tents, or flat
//! with a deck and a pavilion on it. The four ribbons run right round it,
//! and a coloured shutter slides beside every window.
//!
//! What it shares with the games' other four is in
//! [`street_games`](super::street_games).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_games::{games_rules, materials};

/// The building (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "sports_rec_street_detached",
    name: "Tent Villa",
    description: "A white villa under one great tent, under four small ones, or with a \
                  pavilion on its roof deck, coloured shutters and four ribbons all round.",
    themes: &[ThemeArchetype::SportsRec],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // Rooms a little taller below, where it is entered.
    storey_m: (3.0, 2.8),
    rules: games_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BAD_0004,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube"],
};
