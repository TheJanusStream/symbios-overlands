//! The hall in the great city's dress (#1598, redrawn #972): piers of brick
//! with tall glass and fluted bronze between them, and one of two roofs by
//! what goes on under it:
//!
//! - **The works**: teeth along the hall, copper up one side and glass down
//!   the other, some of it lit; a stepped crest with a sunburst over the gate,
//!   and a chimney with a stone collar.
//! - **The market**, where the street trades: barrel vaults of copper with a
//!   ridge of glass, and in the end of each a sunburst window 5 m high that
//!   burns at night; shops below it, a marquee over the doors.
//!
//! What it shares with the city's other four is in
//! [`street_metropolis`](super::street_metropolis).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_metropolis::{materials, metropolis_rules};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "city_street_hall",
    name: "City Works Hall",
    description: "Brick works under teeth of glass, or a market hall with sunburst windows in its barrel vaults.",
    themes: &[ThemeArchetype::ModernCity],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A hall's clear height below, and an office storey over it.
    storey_m: (6.5, 4.0),
    rules: metropolis_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BA0_0005,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc",
    ],
};
