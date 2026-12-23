//! The street hall in the boomtown's dress (#1598, redrawn #972): the livery
//! barn.
//!
//! Every twelve metres or so of it is a barn of its own under a gambrel
//! gable: a wide door with crossed boards, a loft door over it with its
//! hoist and hay, a gilt horseshoe, painted quilt squares. Where it trades,
//! awnings hang between the doors.
//!
//! The conventions every theme's street buildings keep are in
//! [`crate::catalogue::items::street`]; what this one shares with the
//! boomtown's other four is in
//! [`street_boomtown`](super::street_boomtown).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_boomtown::{ROUND, SOLID, boomtown_rules, materials};

/// The building (see the module docs); its rules are `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "wild_west_street_hall",
    name: "Frontier Livery Barn",
    description: "A row of painted barns under gambrel gables: crossed doors, hay lofts with their hoists, a gilt horseshoe.",
    themes: &[ThemeArchetype::WildWest],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A barn's floor high enough for a loaded wagon, and a hayloft.
    storey_m: (5.6, 3.4),
    rules: boomtown_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BB6_0005,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
