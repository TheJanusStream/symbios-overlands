//! The night market's detached house (#1598, redrawn #972): a capsule to a
//! storey, plugged into a red steel frame, each round at its corners, in a
//! paint of its own and a little out of line with the one below. The frame
//! carries a terrace: a tea house, a garden under an umbrella, a tank, a hut
//! or a carp in neon tube.
//!
//! What it shares with the market's other four is in
//! [`street_market`](super::street_market), and the conventions every theme's
//! street buildings keep in [`crate::catalogue::items::street`].

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_market::{ROUND, SOLID, market_rules, materials};

/// The detached house (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "cyberpunk_street_detached",
    name: "Capsule Home",
    description: "Rounded capsules plugged into a red frame, each a room with one great window, a garden and a tank on the roof.",
    themes: &[ThemeArchetype::Cyberpunk],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // Low rooms.
    storey_m: (3.1, 2.9),
    rules: market_rules!(
        "street_signs.cga",
        "street_market_roof.cga",
        "street_detached.cga"
    ),
    seed: 0x005E_EDA1_7BA3_0004,
    materials,
    round_meshes: &ROUND,
    solid_meshes: &SOLID,
};
