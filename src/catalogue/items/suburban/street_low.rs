//! Berlin's low building in the suburban theme's dress (#1598, redrawn
//! #972): where it houses people, a row of small houses each in its own
//! paint under its own roof; where it trades, a parade of shops under one
//! bold roof.
//!
//! - **The row**: a front door in a strong paint under a canopy, a picture
//!   window over sandstone, and before it flamingos on a lawn, a clipped
//!   ball in a tub or a screen of breeze blocks. The roofs take turns:
//!   butterfly, folds, prow, and a flat one with a parasol.
//! - **The parade**: shop windows between white piers, a neon line under a
//!   marquee, and a sign of three panels on two poles with a star on top.
//!   Its roof is a tray that sweeps up to the street, a folded plate, a
//!   butterfly or a garden.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_sunday::{ROUND, SOLID, materials, sunday_rules};

/// The building (see the module docs); its rules are `street_sunday.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "suburban_street_low",
    name: "Suburban Townhouse Row",
    description: "A row of small houses, each its own pastel under its own roof - or, where \
                  the street trades, a parade of shops under one swept roof with a neon sign.",
    themes: &[ThemeArchetype::Suburban],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A shop's tall ground storey, and a townhouse's bedrooms over it.
    storey_m: (3.8, 2.8),
    rules: sunday_rules!(
        "street_ends.cga",
        "street_roofs.cga",
        "street_fly.cga",
        "street_villa.cga",
        "street_decks.cga",
        "street_googie.cga",
        "street_shops.cga",
        "street_low.cga"
    ),
    seed: 0x005E_EDA1_7BA7_0003,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
