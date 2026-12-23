//! Berlin's street house in the pirate theme's dress (#1598, redrawn #972): a
//! town house of the free port, washed in a pastel and dressed with what its
//! owner's prizes gave.
//!
//! - **One house, one wash**: white, rose, sunny or sea, rolled at the lot.
//! - **Three fronts by its size and place**: a galleon's stern hung over the
//!   door under a hull's roof; galleries on masts under a roof of tiles; a
//!   mast to either side of a scrolled gable.
//! - **A shop or a home.** A trading house (`Trade`) has carved counters
//!   under striped sails and a gilt fish over the pavement.
//! - **The yard side** has shutters, and washing on a line.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_port::{ROUND, SOLID_AND_GALLERY, materials, port_rules};

/// The building (see the module docs); its rules are `street_port.cga`, the
/// parts of the kit named here, and `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "pirate_street_house",
    name: "Colonial Townhouse",
    description: "Pastel town house of the free port: a stern of gilt windows, galleries on masts or a scrolled gable.",
    themes: &[ThemeArchetype::Pirate],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    storey_m: (4.4, 3.7),
    rules: port_rules!("street_port_bays.cga", "street_port_stern.cga", "street_port_shops.cga", "street_port_sign.cga", "street_port_gables.cga", "street_port_fronts.cga"; "street_house.cga"),
    seed: 0x005E_EDA1_7BB7_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_AND_GALLERY,
};
