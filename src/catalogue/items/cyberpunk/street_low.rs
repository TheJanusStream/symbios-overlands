//! The night market's low street building (#1598, redrawn #972): freight
//! containers side by side, each in a paint of its own, and a second row on
//! the first where the fit has two storeys. Shops under awnings or homes with
//! green under the window; a gallery along the upper row; on the lids, by the
//! fit, a tank and washing, a garden, a hut, a tea house, and signs in neon
//! tube on iron stands.
//!
//! What it shares with the market's other four is in
//! [`street_market`](super::street_market), and the conventions every theme's
//! street buildings keep in [`crate::catalogue::items::street`].

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_market::{ROUND, SOLID, market_rules, materials};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "cyberpunk_street_low",
    name: "Container Row",
    description: "Freight containers in a row, stacked and shifted: homes with a yard on the lid, or stalls open to the street.",
    themes: &[ThemeArchetype::Cyberpunk],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A container's or a stall's storey, and a box stacked over it.
    storey_m: (3.6, 2.9),
    rules: market_rules!(
        "street_signs.cga",
        "street_market_roof.cga",
        "street_low.cga"
    ),
    seed: 0x005E_EDA1_7BA3_0003,
    materials,
    round_meshes: &ROUND,
    solid_meshes: &SOLID,
};
