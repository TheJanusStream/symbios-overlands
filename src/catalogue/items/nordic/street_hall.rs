//! Berlin's hall in the nordic theme's dress (#1600, redrawn #972): a row of
//! wharf warehouses, tarred, red and ochre by turns, one gable to every nine
//! metres so that the crown stays low however deep the hall runs.
//!
//! - **A works** has wide double doors, windows over windows beside them;
//!   where it trades, shops stand either side of each door.
//! - **The loft** has a loading door under a hoist beam, and every peak two
//!   red boards that cross and end in beasts.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_wharf::{SOLID_NO_GALLERY, materials, wharf_rules};

/// The building (see the module docs); its rules are `street_wharf.cga` and
/// `street_hall.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "nordic_street_hall",
    name: "Wharf Warehouse Row",
    description: "Row of warehouse gables: strapped double doors, lofts with hoist beams, crossed beasts on every peak.",
    themes: &[ThemeArchetype::Nordic],
    kind: StreetKind::Hall,
    band: ProsperityBand::ANY,
    // A warehouse's tall ground floor, and a loft over it.
    storey_m: (6.0, 3.6),
    rules: wharf_rules!("street_hall.cga"),
    seed: 0x005E_EDA1_7BA4_0005,
    materials,
    round_meshes: &["Disc"],
    solid_meshes: SOLID_NO_GALLERY,
};
