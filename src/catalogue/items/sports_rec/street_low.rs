//! The games' low row (#1598, redrawn #972), one of three by its fit:
//!
//! - **Under tents**: a pointed tent to every bay of about 4 m.
//! - **Under vaults**: a barrel of cloth to a bay, its ends rimmed in
//!   colour, a figure in the light of each.
//! - **Under a garden** with a round tent in it.
//!
//! The four ribbons run along the front over its doors - or, where it
//! trades, over its shops under striped awnings.
//!
//! What it shares with the games' other four is in
//! [`street_games`](super::street_games).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_games::{games_rules, materials};

/// The building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "sports_rec_street_low",
    name: "Village Row",
    description: "A low white row under pointed tents, vaults of cloth or a roof garden: \
                  homes with a coloured door each, or shops under striped awnings.",
    themes: &[ThemeArchetype::SportsRec],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // Shops or homes, and a room over them.
    storey_m: (3.6, 3.0),
    rules: games_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BAD_0003,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube"],
};
