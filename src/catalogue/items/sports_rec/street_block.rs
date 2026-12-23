//! The games' long block (#1598, redrawn #972), one of two by its fit, in
//! sections 12 m wide:
//!
//! - **The stand**: balconies right across, their fronts cards of a metre
//!   and a half, whose colours rise and fall over the whole front in waves,
//!   as a stand holds them up.
//! - **The walk of figures**: one tall figure to a section, higher and
//!   lower along the block, three ribbons up the wall behind it, coloured
//!   shutters beside the windows.
//!
//! Each section has its own roof: two tents, a round one, or a pitch.
//!
//! What it shares with the games' other four is in
//! [`street_games`](super::street_games).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_games::{games_rules, materials};

/// The building (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "sports_rec_street_block",
    name: "Village Block",
    description: "A long white block whose balconies hold up cards like a stand full of \
                  people, or a walk of tall figures between coloured shutters, tents along \
                  its roof.",
    themes: &[ThemeArchetype::SportsRec],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // Shops and halls below, then the rooms.
    storey_m: (4.0, 3.1),
    rules: games_rules!("street_games_back.cga", "street_block.cga"),
    seed: 0x005E_EDA1_7BAD_0002,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube"],
};
