//! Berlin's detached house in the colours that came back (#1600, redrawn
//! #972): one family's, mended with what the road gave.
//!
//! - **The roof** is a quilt: road signs and car bonnets for shingles, no
//!   two neighbours alike.
//! - **All four walls** are painted and have windows with car doors for
//!   shutters.
//! - **The porch** stands on steel tubes with a striped sail over it, tyres
//!   full of sunflowers to either side.
//! - **A picture** on the flank: a sun, or a flight of swifts.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_patched::{ROUND, SOLID, materials, patched_rules};

/// The building (see the module docs); its rules are `street_patched.cga`,
/// the parts of the kit named here, and `street_detached.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "post_apoc_street_detached",
    name: "Patched Family House",
    description: "A family house under a quilt of road signs: car doors for shutters, sunflowers by the porch, a windmill.",
    themes: &[ThemeArchetype::PostApoc],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    storey_m: (3.0, 2.8),
    rules: patched_rules!("street_patched_life.cga", "street_patched_tins.cga"; "street_detached.cga"),
    seed: 0x005E_EDA1_7BB5_0004,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
