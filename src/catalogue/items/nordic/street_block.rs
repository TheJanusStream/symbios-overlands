//! Berlin's long block in the nordic theme's dress (#1598, redrawn #972): a
//! wharf row like Bergen's Bryggen - a run of tall board houses, red, ochre
//! and tarred by turns, each under its own steep gable to the street.
//!
//! - **Sections of twelve metres**, each a house of its own: a carved door at
//!   street level, a column of loft doors over it, a hoist beam and a lit
//!   window under a peak where two red boards cross and end in beasts.
//! - **Galleries**: some houses (`%`) carry one at every storey, stacked up
//!   the front.
//! - **Shops or homes on the street**, as the lot trades.

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_wharf::{SOLID, materials, wharf_rules};

/// The building (see the module docs); its rules are `street_wharf.cga` and
/// `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "nordic_street_block",
    name: "Wharf Row",
    description: "A wharf row: tall painted board houses, each under its own gable with crossed beasts, some with galleries.",
    themes: &[ThemeArchetype::Nordic],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The warehouse ground storey, and the board storeys over it.
    storey_m: (3.6, 2.9),
    rules: wharf_rules!("street_block.cga"),
    seed: 0x005E_EDA1_7BA4_0002,
    materials,
    round_meshes: &["Disc"],
    solid_meshes: SOLID,
};
