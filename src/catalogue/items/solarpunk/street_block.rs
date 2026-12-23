//! Berlin's long block in the solarpunk theme's dress (#1598, redrawn
//! #972): six to twelve storeys of flats that carry a hillside up their
//! front.
//!
//! - **The trellis**: ribs of ash rise the whole height between the bays and
//!   branch under the roof like an avenue's crowns; behind them the flats'
//!   planted balconies, storey over storey.
//! - **The wave**: bands of broken tiles, turquoise and coral, over the
//!   windows of every second storey, and a field of petals of solar glass
//!   along the roof's edge.
//! - **The garden stair**: larch boards, balconies that step from bay to bay
//!   up the front, and creepers that follow them.
//! - **All of them** have arcades of shops under petal fanlights, or homes,
//!   on the street, and glass houses, flowers of solar glass and a meadow on
//!   the roof. The back has balconies, creepers and stair turrets.
//!
//! What it shares with the theme's other four is in
//! [`street_petal`](super::street_petal).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_petal::{materials, petal_rules};

/// The building (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "solarpunk_street_block",
    name: "Timber Eco-Block",
    description: "A block of flats like a planted hillside: ribs of ash that branch under the \
                  roof, dripping balconies, and glass houses in a roof meadow.",
    themes: &[ThemeArchetype::Solarpunk],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The market storey, then the timber-framed flats.
    storey_m: (3.8, 3.1),
    rules: petal_rules!("street_back.cga", "street_roof.cga", "street_block.cga"),
    seed: 0x005E_EDA1_7BAF_0002,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &["Disc", "Door", "Pane", "Roof", "Trim", "Tube", "Wall"],
};
