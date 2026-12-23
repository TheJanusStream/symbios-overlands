//! The hall in the season's dress (#1600, redrawn #972): the casino, or the
//! baths where nothing trades. A great dome over its portal between two
//! minarets, a shell as wide as three doors, and to either side an arcade
//! under small domes.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_season::{ROUND, SOLID_BUT_ROOFS, materials, season_rules};

/// The building (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "coastal_resort_street_hall",
    name: "Casino Pavilion",
    description: "A casino by the sea: a great dome between two minarets, a shell over its portal, arcades to either side.",
    themes: &[ThemeArchetype::CoastalResort],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (6.0, 3.8),
    rules: season_rules!(
        "street_season_shops.cga",
        "street_season_row.cga",
        "street_season_gables.cga",
        "street_season_vaults.cga",
        "street_season_minaret.cga",
        "street_hall.cga"
    ),
    seed: 0x005E_EDA1_7BAA_0005,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_BUT_ROOFS,
};
