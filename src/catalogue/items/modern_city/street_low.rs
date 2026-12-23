//! The low building in the great city's dress (#1598, redrawn #972), one of
//! two by its street:
//!
//! - **The brownstone row**, where people live: homes 5.4 m wide, each its
//!   own brick, up a stoop between clipped trees, under one mansard with its
//!   barrel dormers and chimneys.
//! - **The parade**, where the street trades: shops under a rounded marquee
//!   of bronze with a gilt lip and a lit edge, dark bands along the
//!   parapet, and a pylon with the sunburst over the door or to a side. Its roof is a
//!   terrace: gardens under parasols, and skylights.
//!
//! What it shares with the city's other four is in
//! [`street_metropolis`](super::street_metropolis).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_metropolis::{materials, metropolis_rules};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "city_street_low",
    name: "City Low Building",
    description: "A row of brownstones up their stoops or, where the street trades, a streamlined parade of shops.",
    themes: &[ThemeArchetype::ModernCity],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A shop's tall ground storey, and a cottage's upper one.
    storey_m: (3.6, 2.9),
    rules: metropolis_rules!("street_metropolis_bays.cga", "street_low.cga"),
    seed: 0x005E_EDA1_7BA0_0003,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Rail", "Tube", "Disc",
    ],
};
