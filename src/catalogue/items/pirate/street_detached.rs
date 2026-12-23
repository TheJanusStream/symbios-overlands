//! Berlin's detached house in the pirate theme's dress (#1598, redrawn #972):
//! a captain's house that stands free.
//!
//! - **Four masts** before the front carry a striped sail and ship's
//!   lanterns; the door stands behind its open middle.
//! - **Its head** is tiles with a crow's nest on the ridge, or the captain's
//!   own ship keel up, her transom to the street.
//! - **Windows in every face**, a band of gilt scrolls round every storey.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_port::{ROUND, SOLID, materials, port_rules};

/// The building (see the module docs); its rules are `street_port.cga`, the
/// parts of the kit named here, and `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "pirate_street_detached",
    name: "Planter's House",
    description: "A captain's house behind a striped sail on masts, under tiles with a crow's nest or a hull keel up.",
    themes: &[ThemeArchetype::Pirate],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    storey_m: (3.8, 3.4),
    rules: port_rules!("street_port_bays.cga", "street_port_hulls.cga"; "street_detached.cga"),
    seed: 0x005E_EDA1_7BB7_0004,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
