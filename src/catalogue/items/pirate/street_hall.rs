//! Berlin's hall in the pirate theme's dress (#1598, redrawn #972): the port's
//! stores, a row of slips under one party wall after another.
//!
//! - **Each store** to eleven metres or so of the front lies under a prize's
//!   hull keel up or behind a scrolled gable between two masts, in a wash of
//!   its own.
//! - **Wide doors** between striped jambs under a fan of gilt rays; shops to
//!   either side of them where it trades.
//! - **Over a store of two storeys** hangs a galleon's stern.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_port::{ROUND, SOLID, materials, port_rules};

/// The building (see the module docs); its rules are `street_port.cga`, the
/// parts of the kit named here, and `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "pirate_street_hall",
    name: "Harbour Warehouse",
    description: "A row of slip houses under upturned hulls and scrolled gables: wide striped doors, a stern over them.",
    themes: &[ThemeArchetype::Pirate],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    storey_m: (5.4, 3.6),
    rules: port_rules!("street_port_bays.cga", "street_port_hulls.cga", "street_port_stern.cga", "street_port_shops.cga", "street_port_gables.cga"; "street_hall.cga"),
    seed: 0x005E_EDA1_7BB7_0005,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
