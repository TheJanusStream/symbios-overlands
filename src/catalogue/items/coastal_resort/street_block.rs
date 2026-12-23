//! The long block in the season's dress (#1598, redrawn #972): the palace of
//! the promenade. Its wall changes colour from section to section as in a box
//! of ices; a domed turret stands where two sections meet, a round gable with
//! a shell over the middle of each, and a balustrade runs along it all.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_season::{ROUND, SOLID, materials, season_rules};

/// The building (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "coastal_resort_street_block",
    name: "Promenade Palace",
    description: "A long hotel on the promenade: domed turrets, shells over its windows, balconies and awnings the length of its front.",
    themes: &[ThemeArchetype::CoastalResort],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The ground storey's height, and every storey's above it.
    storey_m: (4.4, 3.0),
    rules: season_rules!(
        "street_season_shops.cga",
        "street_season_row.cga",
        "street_season_roofs.cga",
        "street_season_gables.cga",
        "street_block.cga"
    ),
    seed: 0x005E_EDA1_7BAA_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
