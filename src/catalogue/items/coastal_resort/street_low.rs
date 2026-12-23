//! The low building in the season's dress (#1598, redrawn #972): a row of
//! bathing cabins, each in a colour of its own under a round or a pointed
//! gable; where it trades, each is a kiosk that serves over its counter,
//! under a striped awning.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_season::{ROUND, SOLID_BUT_ROOFS, materials, season_rules};

/// The building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "coastal_resort_street_low",
    name: "Bathing Cabins",
    description: "A row of bathing cabins, each its own colour under a scalloped gable - or, where it trades, kiosks under striped awnings.",
    themes: &[ThemeArchetype::CoastalResort],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (3.6, 2.8),
    rules: season_rules!(
        "street_season_shops.cga",
        "street_season_row.cga",
        "street_season_gables.cga",
        "street_season_vaults.cga",
        "street_low.cga"
    ),
    seed: 0x005E_EDA1_7BAA_0003,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_BUT_ROOFS,
};
