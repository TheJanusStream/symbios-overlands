//! The street house in the season's dress (#1598, redrawn #972): a small
//! Riviera hotel in stucco the colour of an ice, one of three by the fit and
//! the dice. Two round turrets under onion domes stand at its corners, or a
//! round gable with a great shell rises over its middle, or its storeys look
//! out of a bow under one large dome. Shops under striped awnings below,
//! balustrades and a scallop over every window above.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_season::{ROUND, SOLID, materials, season_rules};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "coastal_resort_street_house",
    name: "Riviera Hotel",
    description: "A stucco hotel in the colours of ices: turrets under onion domes, a round gable with a shell, or a bow of balconies.",
    themes: &[ThemeArchetype::CoastalResort],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (4.2, 3.2),
    rules: season_rules!(
        "street_season_shops.cga",
        "street_season_row.cga",
        "street_season_roofs.cga",
        "street_season_gables.cga",
        "street_season_minaret.cga",
        "street_house.cga"
    ),
    seed: 0x005E_EDA1_7BAA_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
