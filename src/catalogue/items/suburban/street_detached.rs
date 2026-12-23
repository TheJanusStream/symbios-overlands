//! Berlin's detached house in the suburban theme's dress (#1598, redrawn
//! #972): the house of the brochure, one to three storeys of pastel boards
//! and white trim, standing free on its lawn.
//!
//! - **Six roofs** tell six houses: a butterfly, a folded plate, a prow with
//!   its beams showing, a flat one to sit on beside a kidney pool, the
//!   craftsman's gable with a porch on tapered posts, and a hipped one with a
//!   cupola and a cock.
//! - **The front**: a door in a strong paint between sandstone and a screen
//!   of breeze blocks, picture windows with their curtains drawn aside, a
//!   balcony or a garage door set with diamonds, flamingos on the lawn.
//! - **The back** has a deck with a parasol, or a pool.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_sunday::{ROUND, SOLID_HEARTH, materials, sunday_rules};

/// The building (see the module docs); its rules are `street_sunday.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "suburban_street_detached",
    name: "Suburban Family House",
    description: "A house out of a 1958 brochure: pastel boards, a tangerine door, breeze \
                  blocks, flamingos, and a butterfly, folded or flat roof with a pool.",
    themes: &[ThemeArchetype::Suburban],
    kind: StreetKind::Detached,
    band: ProsperityBand::ANY,
    // A family house's rooms: a little taller below, where it is entered.
    storey_m: (3.0, 2.8),
    rules: sunday_rules!(
        "street_roofs.cga",
        "street_fly.cga",
        "street_villa.cga",
        "street_decks.cga",
        "street_idle.cga",
        "street_detached.cga"
    ),
    seed: 0x005E_EDA1_7BA7_0004,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID_HEARTH,
};
