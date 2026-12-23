//! Berlin's long block in the university town (#1598, redrawn #972): three
//! great houses of the university, a door to every twelve metres.
//!
//! - **The hall of residence**: an arcade in limestone, ranks of white
//!   sashes over it, three pediments, and on a hipped roof a white cupola
//!   between two chimneys.
//! - **The concrete one of 1965**: a glass lobby, then slender ribs from the
//!   ground to the parapet with ruby, amber and cobalt panes scattered among
//!   the clear ones; on its roof a row of thin concrete shells, each with a
//!   fan of coloured glass in its end.
//! - **The banded one of 1925**: long windows between courses of brick, and
//!   over every door a stack of round balconies up the whole front, planted
//!   with scarlet ivy; a garden and a glass house on its roof.
//!
//! What it shares with the town's other four is in
//! [`street_college`](super::street_college).

use crate::catalogue::items::street::{StreetKind, StreetSpec};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::street_college::{college_rules, materials};

/// The long block (see the module docs); its own rules are `street_block.cga`.
pub const SPEC: StreetSpec = StreetSpec {
    slug: "civic_campus_street_block",
    name: "Campus Lecture Block",
    description: "A long university block: a brick hall of residence, or the brave concrete one of 1965.",
    themes: &[ThemeArchetype::CivicCampus],
    kind: StreetKind::Block,
    band: ProsperityBand::ANY,
    // The arcade or the lobby, then the study floors.
    storey_m: (4.4, 3.6),
    rules: college_rules!(
        "street_party.cga",
        "street_signs.cga",
        "street_roof.cga",
        "street_deck.cga",
        "street_glass.cga",
        "street_shops.cga",
        "street_front.cga",
        "street_order.cga",
        "street_sash.cga",
        "street_arch.cga",
        "street_rear.cga",
        "street_stair.cga",
        "street_garden.cga",
        "street_book.cga",
        "street_block.cga"
    ),
    seed: 0x005E_EDA1_7BAC_0002,
    materials,
    round_meshes: &["Disc", "Tube"],
    solid_meshes: &[
        "Disc", "Door", "Pane", "Rail", "Roof", "Trim", "Tube", "Wall",
    ],
};
