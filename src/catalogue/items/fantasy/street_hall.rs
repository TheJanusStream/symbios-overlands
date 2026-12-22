//! Berlin's hall in the storybook quarter's dress (#1600, redrawn #972): a
//! guild's great barn, or a covered market.
//!
//! - **Bays between stone piers**, each pier ending in a gilded point: the
//!   first has the door under its hat, the rest great wagon doors and
//!   windows, or, where it trades, market windows, coloured panes over all.
//! - **The roof** runs along the street in ridges of slate, dormers with a
//!   moon in them over every second bay, and lantern towers under witch's
//!   hats riding the first ridge.
//!
//! What it shares with the quarter's other four is in
//! [`street_storybook`](super::street_storybook).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_storybook::{materials, storybook_rules};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "fantasy_street_hall",
    name: "Great Guild Hall",
    description: "A guild's great barn or covered market: bays between gilded piers, coloured glass over \
                  wide doors, moon dormers, and lantern towers in witch's hats on the ridge.",
    themes: &[ThemeArchetype::Fantasy],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A barn's lofty ground storey, and a guild loft over it.
    storey_m: (5.5, 3.6),
    rules: storybook_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BB1_0005,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Beam", "Light", "Tube", "Disc",
    ],
};
