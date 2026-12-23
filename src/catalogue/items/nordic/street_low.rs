//! Berlin's low building in the nordic theme's dress (#1598, redrawn #972).
//!
//! - **Where it trades**, a row of boathouses: tarred, red and ochre by
//!   turns, wide strapped doors under steep scale gables whose boards cross
//!   and end in beasts.
//! - **Where it houses people**, a longhouse row: board cottages, a carved
//!   door between two windows to each, under one roof of turf.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_wharf::{SOLID_NO_GALLERY, materials, wharf_rules};

/// The building (see the module docs); its rules are `street_wharf.cga` and
/// `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "nordic_street_low",
    name: "Boathouse and Longhouse",
    description: "Boathouse gables with wide strapped doors and crossed beasts, or a row of cottages under one turf roof.",
    themes: &[ThemeArchetype::Nordic],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // The boathouse's tall ground storey, and the loft over it.
    storey_m: (3.6, 2.6),
    rules: wharf_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BA4_0003,
    materials,
    round_meshes: &["Disc"],
    solid_meshes: SOLID_NO_GALLERY,
};
