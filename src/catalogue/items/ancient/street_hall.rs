//! Berlin's hall in the painted town's dress (#1600, redrawn #972): a
//! storehouse, or a market hall.
//!
//! - **A storehouse** where nothing is sold: wide doors, each under half a
//!   wheel of stone blocks with a gold palmette in it, and columns set half
//!   into the wall between them.
//! - **A market hall** where it trades: a temple's porch in the middle, and
//!   to either side red counters under slanting cloths, small windows high
//!   over them.
//! - **The crown** is the street house's; behind it ridges of tiles lie one
//!   behind the other over the whole hall.
//!
//! What it shares with the town's other four is in
//! [`street_stoa`](super::street_stoa).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_stoa::{materials, stoa_rules};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "ancient_street_hall",
    name: "Roman Horreum",
    description: "A storehouse with wide doors under painted arches, or a market hall behind a temple's porch.",
    themes: &[ThemeArchetype::AncientClassical],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A storey a loaded cart drives into, and a granary's over it.
    storey_m: (6.0, 4.0),
    rules: stoa_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BA1_0005,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Cornice", "Lintel", "Frieze", "Canopy", "Disc",
        "Tube",
    ],
};
