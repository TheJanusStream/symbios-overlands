//! Berlin's low building in the pirate theme's dress (#1598, redrawn #972).
//!
//! - **Where it trades**, boathouses made shops: each under a prize's hull
//!   keel up, a sun on her transom, a carved counter under a striped sail,
//!   and over the door of a taller one a small stern.
//! - **Where people live**, a row of narrow cottages in four pastels, each
//!   with a door under a fan and a scrolled gable.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_port::{ROUND, SOLID, materials, port_rules};

/// The building (see the module docs); its rules are `street_port.cga`, the
/// parts of the kit named here, and `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "pirate_street_low",
    name: "Harbour Tavern",
    description: "Boathouse shops under upturned hulls with striped sails, or a row of pastel cottages with scrolled gables.",
    themes: &[ThemeArchetype::Pirate],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    storey_m: (3.6, 2.9),
    rules: port_rules!("street_port_bays.cga", "street_port_hulls.cga", "street_port_stern.cga", "street_port_shops.cga", "street_port_sign.cga", "street_port_gables.cga"; "street_low.cga"),
    seed: 0x005E_EDA1_7BB7_0003,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
