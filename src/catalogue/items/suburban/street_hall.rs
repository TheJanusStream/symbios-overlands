//! Berlin's hall in the suburban theme's dress (#1600, redrawn #972): where
//! it trades, a market all of glass under a folded marquee; where it does
//! not, a garage with every door in another strong paint.
//!
//! - **The market**: glass between white piers, a double front door, the
//!   sign on its two poles, and one thing far too large on the marquee: a
//!   bowling pin, an ice-cream cone or a milk shake.
//! - **The garage**: doors set with white diamonds, high windows over them,
//!   and the foreman's own door under a star.
//! - **The roof** is seen more than the front: a row of pastel vaults with
//!   glass ends, a folded plate, cars parked on the deck, or sheds of glass
//!   one behind the other.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_sunday::{ROUND, SOLID, materials, sunday_rules};

/// The building (see the module docs); its rules are `street_sunday.cga` and
/// the files named after it.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "suburban_street_hall",
    name: "Suburban Big-Box Hall",
    description: "A market all of glass under a folded marquee with a giant ice-cream cone - \
                  or a garage, every door another paint - under vaults, folds or parked cars.",
    themes: &[ThemeArchetype::Suburban],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A store's tall sales floor, and an office storey over it.
    storey_m: (6.0, 3.8),
    rules: sunday_rules!(
        "street_ends.cga",
        "street_roofs.cga",
        "street_decks.cga",
        "street_googie.cga",
        "street_hall.cga"
    ),
    seed: 0x005E_EDA1_7BA7_0005,
    materials,
    round_meshes: ROUND,
    solid_meshes: SOLID,
};
