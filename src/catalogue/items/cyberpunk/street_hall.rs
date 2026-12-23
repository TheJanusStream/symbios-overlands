//! The night market's hall (#1600, redrawn #972): a vault to every sixteen
//! metres over a wall of shops or rollers, hooped in yellow, with a fan, a
//! fox's mask or a bowl of noodles in neon tube on each gable, and a pad with
//! a drone on it in the valleys. Its gate is the market's: red posts, a swept
//! roof and two great lanterns.
//!
//! What it shares with the market's other four is in
//! [`street_market`](super::street_market), and the conventions every theme's
//! street buildings keep in [`crate::catalogue::items::street`].

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_market::{ROUND, SOLID, market_rules, materials};

/// The hall (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "cyberpunk_street_hall",
    name: "Drone Depot",
    description: "A market hall under petrol vaults, a great picture in neon over its gates, drones on the pads between.",
    themes: &[ThemeArchetype::Cyberpunk],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // Room for a crane under the roof.
    storey_m: (6.5, 4.0),
    rules: market_rules!(
        "street_signs.cga",
        "street_signs_more.cga",
        "street_market_roof.cga",
        "street_hall.cga"
    ),
    seed: 0x005E_EDA1_7BA3_0005,
    materials,
    round_meshes: &ROUND,
    solid_meshes: &SOLID,
};
