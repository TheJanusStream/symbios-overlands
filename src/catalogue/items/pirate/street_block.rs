//! Berlin's long block in the pirate theme's dress (#1598, redrawn #972): a
//! harbour front, a row of tall houses no two neighbours of which are alike.
//!
//! - **Each house** to eleven metres or so of the front has a wash of its own
//!   and one of three fronts: a galleon's stern under a hull keel up, a
//!   gallery on every other storey, a scrolled gable between two masts.
//! - **Rows of windows** under one sill keep the longest block affordable.
//! - **The yard side** has the hulls' transoms and washing on lines.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_port::{ROUND, SOLID_AND_GALLERY, materials, port_rules};

/// The building (see the module docs); its rules are `street_port.cga`, the
/// parts of the kit named here, and `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "pirate_street_block",
    name: "Customs House",
    description: "A harbour front of pastel houses: gilt sterns under upturned hulls, galleries, scrolled gables on masts.",
    themes: &[ThemeArchetype::Pirate],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    storey_m: (4.4, 3.3),
    rules: port_rules!("street_port_hulls.cga", "street_port_stern.cga", "street_port_shops.cga", "street_port_gables.cga", "street_port_fronts.cga"; "street_block.cga"),
    seed: 0x005E_EDA1_7BB7_0002,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_AND_GALLERY,
};
