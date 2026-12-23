//! Berlin's hall in the roadside strip's dress (#1600, redrawn #972).
//!
//! - **A truck garage**: folding doors with round lights, each in the next
//!   paint, between piers of glass brick, a kerb before them.
//! - **Where it trades**, a palace of glass over fluted steel under a zigzag
//!   marquee with bulbs along it, a fin with a picture in neon at the door,
//!   and something far too large on the roof.
//! - **The roof**: a row of silver vaults, the zigzag, or trucks parked on the
//!   deck. **An upper storey**, where it has one, is a ribbon of offices.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_strip::{ROUND, SOLID, materials, strip_rules};

/// The building (see the module docs); its rules are `street_strip.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "roadside_street_hall",
    name: "Truck Garage",
    description: "Truck garage with folding doors in cherry, mint and amber under silver vaults - or, where it \
                  trades, a roller palace behind a zigzag marquee and a giant doughnut.",
    themes: &[ThemeArchetype::Roadside],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A truck's clear height below, and an office storey over it.
    storey_m: (6.0, 4.0),
    rules: strip_rules!(
        "street_neon.cga",
        "street_ends.cga",
        "street_roofs.cga",
        "street_big.cga",
        "street_hall.cga"
    ),
    seed: 0x005E_EDA1_7BAB_0005,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
