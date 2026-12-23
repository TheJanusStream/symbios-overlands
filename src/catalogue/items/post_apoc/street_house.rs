//! Berlin's street house in the colours that came back (#1598, redrawn
//! #972): a tenement that outlived its city, washed in one of four plasters.
//!
//! - **Three fronts by its size and place**: a sunflower painted up a front
//!   as high as the house; balconies whose breastworks were car doors, a bus
//!   side, a quilt of tin; or two storeys of masonry and freight containers
//!   from there on.
//! - **A shop or a home.** A trading house (`Trade`) has counters under
//!   striped awnings; a house of homes grows sunflowers in tyres.
//! - **Shutters** are car doors, and every sill has something growing.
//! - **The yard side** has a stair from landing to landing, and washing.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_patched::{ROUND, SOLID, materials, patched_rules};

/// The building (see the module docs); its rules are `street_patched.cga`,
/// the parts of the kit named here, and `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "post_apoc_street_house",
    name: "Patched Tenement",
    description: "An old town house painted again: a sunflower five storeys high, odd balconies or containers on top.",
    themes: &[ThemeArchetype::PostApoc],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    storey_m: (4.2, 3.4),
    rules: patched_rules!("street_patched_life.cga", "street_patched_balcony.cga", "street_patched_stair.cga", "street_patched_sun.cga", "street_patched_deck.cga", "street_patched_shops.cga", "street_patched_tin.cga"; "street_house.cga"),
    seed: 0x005E_EDA1_7BB5_0001,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
