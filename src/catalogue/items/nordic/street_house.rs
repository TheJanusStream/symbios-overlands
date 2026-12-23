//! Berlin's street house in the nordic theme's dress (#1598, redrawn #972): a
//! wooden town house of a northern port. Upright boards in one paint between
//! carved corner posts, white-framed windows with blue shutters, a carved
//! band at every storey, and over the middle a gable whose red boards cross
//! and end in beasts.
//!
//! - **One house, one paint**, rolled once at the lot: red, ochre or tar.
//! - **A shop or a home.** A trading house (`Trade`) has carved counters
//!   under striped cloths and two shields over each; a home has windows.
//! - **The first storey** sometimes (`%`) has a gallery along it.
//! - **The roof** is `Pick`ed once - split scales or turf.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_wharf::{SOLID, materials, wharf_rules};

/// The building (see the module docs); its rules are `street_wharf.cga` and
/// `street_house.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "nordic_street_house",
    name: "Nordic Timber Townhouse",
    description: "Painted board town house: carved corner posts, a beast-crossed gable, a scale or turf roof, maybe a gallery.",
    themes: &[ThemeArchetype::Nordic],
    kind: StreetKind::House,
    band: ProsperityBand::ANY,
    // The shop storey over its plinth, and the board storeys over it.
    storey_m: (3.6, 3.0),
    rules: wharf_rules!("street_house.cga"),
    seed: 0x005E_EDA1_7BA4_0001,
    materials,
    round_meshes: &["Disc"],
    solid_meshes: SOLID,
};
