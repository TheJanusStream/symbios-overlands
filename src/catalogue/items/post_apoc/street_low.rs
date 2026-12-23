//! Berlin's low building in the colours that came back (#1598, redrawn
//! #972): what stood about, set side by side and lived in.
//!
//! - **A row of buses, containers and sheds**, one to six metres of the
//!   front; which comes first is told by the fit.
//! - **Where it trades** each has a counter under a striped awning.
//! - **A second storey** is a container set across, or a hut of road signs.
//! - **On the roofs** grow sunflowers and tomatoes, umbrellas between them.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_patched::{ROUND, SOLID, materials, patched_rules};

/// The building (see the module docs); its rules are `street_patched.cga`,
/// the parts of the kit named here, and `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "post_apoc_street_low",
    name: "Scrap Shanty Row",
    description: "A row of buses, containers and sheds side by side, awnings out in front, gardens on their roofs.",
    themes: &[ThemeArchetype::PostApoc],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    storey_m: (3.6, 2.7),
    rules: patched_rules!("street_patched_life.cga", "street_patched_shops.cga", "street_patched_tin.cga", "street_patched_tins.cga"; "street_low.cga"),
    seed: 0x005E_EDA1_7BB5_0003,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
