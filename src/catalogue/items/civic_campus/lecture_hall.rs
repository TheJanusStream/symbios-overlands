//! The lecture hall of 1965 (#972): the one brave building of the town, and
//! a beautiful one.
//!
//! `lecture_hall.cga` raises it in warm concrete with the boards' marks on
//! it. Six fins to a front carry a roof folded into five gables, the middle
//! one the highest, each with a triangle of coloured glass; between the fins
//! stands a honeycomb of ruby, amber and cobalt, dark by day and burning
//! from dusk. The flanks have ribs with tall slots of colour, and beside the
//! hall stand two blades with a ladder of glass, the town's clock, and an
//! owl who has seen worse.

use crate::catalogue::items::util::{carried, quat_mul, quat_x, quat_y};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::bicycles::bicycle;
use super::coats::Coat;
use super::emblems::{fallen, owl};
use super::halls::{FLOOR, bench, on_flags, raised, tub};
use super::street_college::college_rules;

pub struct LectureHall;

impl CatalogueEntry for LectureHall {
    fn slug(&self) -> &'static str {
        "lecture_hall"
    }
    fn name(&self) -> &'static str {
        "Lecture Hall"
    }
    fn description(&self) -> &'static str {
        "Concrete auditorium of 1965: a folded roof on tall fins, a honeycomb of coloured glass, a clock."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The hall's lot as its rules draw it (m), and the size it is built at.
const LOT: [f32; 2] = [13.0, 10.0];
const SIZE: f32 = 0.86;

/// How far the hall stands from the middle, so that its tower balances it.
const ASIDE: f32 = -0.80;

const RULES: &str = college_rules!("street_signs.cga", "lecture_hall.cga");

fn build_tree() -> Generator {
    let mut hall = raised(RULES, LOT, 9);
    let [x, y, z] = hall.transform.translation.0;
    hall.transform.translation = Fp3([x * SIZE + ASIDE, y, z * SIZE]);
    hall.transform.scale = Fp3([SIZE; 3]);
    let mut parts = vec![hall];
    // The owl on the shelf between the tower's blades, 13.05 m up as drawn.
    parts.extend(carried(
        owl(Coat::Gilt, Coat::Stone),
        [ASIDE + 7.7 * SIZE, 13.04 * SIZE, -1.55 * SIZE],
        quat_y(-0.2),
        0.95,
    ));
    for (x, turn, coat, carries) in [
        (-4.6_f32, 0.9_f32, Coat::Wine, Coat::Gold),
        (-3.8, 1.05, Coat::Blue, Coat::Paper),
    ] {
        parts.extend(carried(
            bicycle(coat, carries),
            [x, FLOOR, -5.75],
            quat_mul(quat_y(turn), quat_x(0.06)),
            1.0,
        ));
    }
    parts.extend(bench([3.3, FLOOR, -5.75], 0.0));
    parts.extend(tub([1.55, FLOOR, -5.95], Coat::Scarlet));
    parts.extend(fallen(
        &[
            [-2.4, FLOOR, -6.1],
            [0.4, FLOOR, -6.2],
            [4.7, FLOOR, -5.6],
            [2.3, FLOOR, -6.3],
            [-5.9, FLOOR, -5.2],
        ],
        6,
    ));
    on_flags([13.6, 11.9], [0.0, -0.55], 8.0, parts)
}
