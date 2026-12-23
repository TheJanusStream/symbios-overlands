//! The detached house in the season's dress (#1600, redrawn #972): a villa in
//! its garden, a round turret under an onion dome at its corner, a balustrade
//! before its veranda, and bougainvillea up its garden side.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_season::{ROUND, SOLID, materials, season_rules};

/// The building (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "coastal_resort_street_detached",
    name: "Seaside Villa",
    description: "A villa in stucco: a turret under an onion dome, a veranda behind a balustrade, bougainvillea up its wall.",
    themes: &[ThemeArchetype::CoastalResort],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (3.0, 2.8),
    rules: season_rules!("street_season_roofs.cga", "street_detached.cga"),
    seed: 0x005E_EDA1_7BAA_0004,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
