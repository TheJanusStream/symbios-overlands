//! Berlin's detached house in the Edo town's dress (#1600, redrawn #972): a
//! farmhouse in its garden, more roof than wall.
//!
//! - **The roof of straw** hangs in a curve on four sides and lifts to the
//!   corners, its cut edge as thick as an arm is long; at either end a smoke
//!   gable, and on the ridge a row of crossed poles.
//! - **A veranda** on a stone foot along the front, the door up a step in its
//!   middle.
//! - **Paper windows** between cedar posts on every side, some behind blinds.
//! - **One plaster to a house**: white, ochre or red earth.
//!
//! What it shares with the town's other four is in
//! [`street_edo`](super::street_edo).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_edo::materials;

/// The minka (see the module docs); its rules are `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "feudal_japan_street_detached",
    name: "Minka Farmhouse",
    description: "A farmhouse in its garden: a lifted roof of thick straw, crossed poles on its ridge, a veranda below.",
    themes: &[ThemeArchetype::FeudalJapan],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // The living storey, and the rooms over it.
    storey_m: (3.2, 2.9),
    rules: concat!(
        include_str!("street_edo.cga"),
        "\n",
        include_str!("street_detached.cga")
    ),
    seed: 0x005E_EDA1_7BA5_0004,
    materials,
    round_meshes: &[],
    solid_meshes: &["Wall", "Door", "Pane", "Room", "Trim", "Post", "Eave"],
};
