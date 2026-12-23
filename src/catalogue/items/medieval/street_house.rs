//! Berlin's street house in the town's dress (#1598, redrawn #972): a
//! burgher's house, tall and narrow, each storey a step further out over the
//! street than the one below.
//!
//! - **Pale stone below, a painted frame above**: daub in cream, rose, ochre
//!   or white, rolled once a house, between posts, curved braces and
//!   crosses of dark oak.
//! - **Jetties** on rows of beam ends in red, gold and blue; seven storeys
//!   of them stay within the two metres a front may reach.
//! - **Shops or a home**: counters with their wares under striped cloths
//!   where it trades, shuttered windows where it does not.
//! - **Steep gables to the street**, one on a narrow house and two on a wide
//!   one, under red tiles, with painted barge boards and a gilded finial.
//!
//! What it shares with the town's other four is in
//! [`street_town`](super::street_town).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_town::{framed_rules, materials};

/// The building (see the module docs); its rules are `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "medieval_street_house",
    name: "Burgher House",
    description: "A burgher's house of oak and painted daub: storeys jettied over the street \
                  on rows of painted beam ends, shuttered windows with boxes of flowers, and \
                  steep red gables with gilded finials.",
    themes: &[ThemeArchetype::Medieval],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // The stone hall storey, and the framed storeys over it.
    storey_m: (3.8, 3.0),
    rules: framed_rules!("street_house.cga"),
    seed: 0x005E_EDA1_7BA2_0001,
    materials,
    round_meshes: &["Tube"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Timber", "Shutter", "Canopy",
    ],
};
