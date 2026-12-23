//! The round library (#972): the university's reading room under a copper
//! dome.
//!
//! - **The rotunda** is raised by `library.cga`: a limestone storey, a brick
//!   drum between twelve columns with an urn over each, a white attic, and a
//!   dome with twelve seams under a lantern that is lit at dusk.
//! - **The reading room** has twelve windows four metres high, and in each,
//!   behind the sashes, stand shelves of books in five colours.
//! - **Before the door**: an owl on a pile of books as high as a person, a
//!   bench with a book left open, two bicycles and a lantern.

use crate::catalogue::items::util::{
    carried, cut_round, firm, footing_disc, nest, quat_mul, quat_x, quat_y,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bicycles::bicycle;
use super::coats::Coat;
use super::emblems::{fallen, open_book};
use super::halls::{FLOOR, bench, lamp_post, pile_of_books, raised, tub};
use super::street_college::college_rules;

pub struct Library;

impl CatalogueEntry for Library {
    fn slug(&self) -> &'static str {
        "library"
    }
    fn name(&self) -> &'static str {
        "Library"
    }
    fn description(&self) -> &'static str {
        "Round brick reading room under a copper dome, shelves of books in its twelve tall windows."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The rotunda's lot (m).
const LOT: [f32; 2] = [15.0, 15.0];

const RULES: &str = college_rules!(
    "street_signs.cga",
    "hall_turned.cga",
    "hall_entry.cga",
    "library.cga"
);

fn build_tree() -> Generator {
    // A round floor of flags.
    let floor = firm(cut_round(
        &[(0.0, -0.08), (8.9, -0.08), (8.9, FLOOR), (0.0, FLOOR)],
        36,
        [0.0; 3],
        Coat::Flags,
    ));
    let mut parts = vec![footing_disc(8.7, 9.0), raised(RULES, LOT, 11)];
    parts.extend(pile_of_books([-3.55, FLOOR, -7.15], 4));
    parts.extend(bench([3.75, FLOOR, -7.05], 0.50));
    parts.extend(carried(
        open_book(Coat::Wine, true),
        [3.95, FLOOR + 0.485, -7.12],
        quat_y(0.75),
        0.36,
    ));
    parts.extend(lamp_post([2.45, FLOOR, -8.15], 2.9, 2.9));
    parts.extend(tub([-2.45, FLOOR, -8.05], Coat::Gold));
    for (turn, coat, carries) in [
        (0.95_f32, Coat::Blue, Coat::Gold),
        (1.10, Coat::Wine, Coat::Paper),
    ] {
        let [x, z] = [7.62 * turn.sin(), -7.62 * turn.cos()];
        parts.extend(carried(
            bicycle(coat, carries),
            [x, FLOOR, z],
            quat_mul(quat_y(-turn), quat_x(0.10)),
            1.0,
        ));
    }
    parts.extend(fallen(
        &[
            [-0.9, FLOOR, -8.75],
            [1.2, FLOOR, -8.7],
            [-5.2, FLOOR, -6.2],
            [5.3, FLOOR, -6.1],
            [-7.8, FLOOR, 0.6],
            [7.9, FLOOR, 1.4],
            [-4.1, FLOOR, 7.0],
            [3.0, FLOOR, 7.6],
        ],
        2,
    ));
    nest(floor, parts)
}
