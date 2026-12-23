//! Berlin's long block in the town's dress (#1598, redrawn #972): the guild
//! hall, white as the castle on its hill.
//!
//! - **An arcade below**: windows under pointed heads, each with a gilded
//!   star's field of blue in a hood of stone, and a portal to a section.
//! - **An oriel to every section of twelve metres**, stone and leaded glass
//!   over painted panels, up the whole front to a gable of its own.
//! - **Turrets** where two sections meet, hung out from the wall from the
//!   second storey on, each under a tall cone of blue slate.
//! - **Banners** of the guilds, red and blue with a gilded star, two storeys
//!   long between the windows.
//! - **A steep roof of blue slate** behind the cornice, with dormers and a
//!   gilded crest.
//!
//! What it shares with the town's other four is in
//! [`street_town`](super::street_town).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_town::{materials, town_rules};

/// The building (see the module docs); its rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "medieval_street_block",
    name: "Guild Hall",
    description: "A guild hall of white walls under blue slate: an arcade of pointed heads, \
                  oriels of leaded glass rising to gables of their own, hanging turrets with \
                  tall cones, long banners and a gilded crest.",
    themes: &[ThemeArchetype::Medieval],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The arcade, and the halls over it.
    storey_m: (4.4, 3.2),
    rules: town_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BA2_0002,
    materials,
    round_meshes: &["Tower", "Tube"],
    solid_meshes: &["Wall", "Door", "Pane", "Roof", "Trim", "Timber", "Tower"],
};
