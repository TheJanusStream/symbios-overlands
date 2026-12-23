//! Berlin's hall in the colours that came back (#1600, redrawn #972): the
//! depot where what is found is sorted, and the market where it is sold.
//!
//! - **The cladding** is a quilt of sheets in five paints.
//! - **A whale** swims over the gates, as long as the hall allows.
//! - **A depot or a market.** A depot has wide gates of painted boards; a
//!   market (`Trade`) has counters under striped awnings along its front.
//! - **The roof** is a row of low gables, patched sheet by sheet, with
//!   lights along their ridges and a windmill.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_patched::{ROUND, SOLID, materials, patched_rules};

/// The building (see the module docs); its rules are `street_patched.cga`,
/// the parts of the kit named here, and `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "post_apoc_street_hall",
    name: "Salvage Depot",
    description: "A works hall clad in a quilt of sheet metal, a whale painted over its gates, sunflowers along the wall.",
    themes: &[ThemeArchetype::PostApoc],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    storey_m: (6.0, 3.8),
    rules: patched_rules!("street_patched_life.cga", "street_patched_shops.cga", "street_patched_tins.cga"; "street_hall.cga"),
    seed: 0x005E_EDA1_7BB5_0005,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
