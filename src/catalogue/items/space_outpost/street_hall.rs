//! The outpost's hall (#1598, redrawn #972):
//!
//! - **The hangar**: vaults side by side, each with a fan of lit glass over
//!   its tall doors, a planet, a sun or a rocket painted on them, and the
//!   ship that brought the first settlers standing on the roof.
//! - **The market**, where it trades: the same vaults over shops under
//!   striped awnings.
//!
//! What it shares with the outpost's other four is in
//! [`street_colony`](super::street_colony).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_colony::{colony_rules, materials};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "space_outpost_street_hall",
    name: "Outpost Hangar",
    description: "Vaults with fans of lit glass over tall painted doors, or a market hall under the same vaults.",
    themes: &[ThemeArchetype::SpaceOutpost],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A hangar's clear height below, and a control deck over it.
    storey_m: (6.5, 4.0),
    rules: colony_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BB0_0005,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Trim", "Tube", "Rail"],
};
