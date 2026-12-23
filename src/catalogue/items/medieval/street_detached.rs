//! Berlin's detached house in the town's dress (#1600, redrawn #972): a
//! merchant's house standing free in its garden.
//!
//! - **It stands in from its lot**, so that eaves and barge boards keep
//!   inside its edges.
//! - **Framed on all four sides**, on a foot of field stone, its upper
//!   storeys out over the front on painted beam ends.
//! - **A round stair turret** in white under a tall cone of blue slate, at
//!   the front's corner, where the house has an upper storey.
//! - **A steep roof along the street**, of red tiles or straw, with a gable
//!   at either end and a third over the front, and a stone chimney that
//!   smokes in a calm world.
//!
//! What it shares with the town's other four is in
//! [`street_town`](super::street_town).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_town::{framed_rules, materials};

/// The building (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "medieval_street_detached",
    name: "Merchant's Garden House",
    description: "A merchant's house in its garden: oak frames and painted daub on all four \
                  sides, gables with painted barge boards, and a round white stair turret \
                  under a tall cone of blue slate.",
    themes: &[ThemeArchetype::Medieval],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // The hall storey, and the chambers over it.
    storey_m: (3.2, 2.8),
    rules: framed_rules!("street_detached.cga"),
    seed: 0x005E_EDA1_7BA2_0004,
    materials,
    round_meshes: &["Tower", "Tube"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Timber", "Shutter", "Tower", "Chimney",
    ],
};
