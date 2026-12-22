//! Berlin's low building in the storybook quarter's dress (#1598, redrawn
//! #972): a row of thatched cottages, or an apothecary.
//!
//! - **Every cottage its own daub and its own thatch**, steep, its top bent
//!   over like the hat of whoever lives under it, a crooked chimney behind.
//! - **A window and a door** in each, on a foot of stone; the door has a
//!   small hat of straw and two lanterns.
//! - **An apothecary** where it trades: every second cottage is all window,
//!   phials in three colours on its sill and a moon for a sign.
//! - **The gardens**: a bough in blossom, or toadstools as tall as a cat.
//!
//! What it shares with the quarter's other four is in
//! [`street_storybook`](super::street_storybook).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_storybook::{materials, storybook_rules};

/// The low building (see the module docs); its rules are `street_low.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "fantasy_street_low",
    name: "Thatched Cottage Row",
    description: "A row of storybook cottages, each under steep thatch bent over like a witch's hat, or, \
                  where it trades, an apothecary with shining phials in its windows.",
    themes: &[ThemeArchetype::Fantasy],
    kind: StreetKind::Low,
    band: ProsperityBand::ANY,
    // A cottage's ground storey, and its loft.
    storey_m: (3.4, 2.8),
    rules: storybook_rules!("street_low.cga"),
    seed: 0x005E_EDA1_7BB1_0003,
    materials,
    round_meshes: &["Tube", "Disc"],
    solid_meshes: &[
        "Wall", "Door", "Pane", "Roof", "Trim", "Beam", "Light", "Tube", "Disc",
    ],
};
