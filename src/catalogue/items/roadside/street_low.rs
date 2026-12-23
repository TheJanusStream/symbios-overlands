//! Berlin's low building in the roadside strip's dress (#1598, redrawn #972).
//!
//! - **Where it trades**, a drive-in: glass from end to end over fluted steel
//!   and the stripes, under a wing of a roof that climbs to the street on
//!   slanting posts, and on the roof the one thing it sells, far too large: a
//!   doughnut, a cup of coffee, a cactus in a sombrero, a rocket.
//! - **Where it does not**, a motor court: a row of rooms, each its own paint
//!   and its own door behind V posts, under the zigzag.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_strip::{ROUND, SOLID, materials, strip_rules};

/// The building (see the module docs); its rules are `street_strip.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "roadside_street_low",
    name: "Diner and Motor Court",
    description: "Drive-in under a climbing wing of a roof with a doughnut, a cup, a cactus or a rocket on it - \
                  or, without a trade, a motor court under a zigzag with a door in every paint.",
    themes: &[ThemeArchetype::Roadside],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A drive-in's tall counter hall, or a motel's storeys.
    storey_m: (4.0, 3.0),
    rules: strip_rules!(
        "street_neon.cga",
        "street_ends.cga",
        "street_roofs.cga",
        "street_wing.cga",
        "street_shops.cga",
        "street_big.cga",
        "street_low.cga"
    ),
    seed: 0x005E_EDA1_7BAB_0003,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
