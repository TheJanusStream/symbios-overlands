//! The town hall (#972): the seat of the small proud city and the lit hero
//! of the kit.
//!
//! - **The hall** is raised by `town_hall.cga`: brick under slate on a
//!   limestone basement, ranks of white sashes with keyed lintels, dormers
//!   and tall chimneys, ivy up its corners and a glass house on the terrace at its back.
//! - **The portico**: a flight of steps between two owls and two lanterns,
//!   four columns as high as both storeys, and a blue pediment in which two
//!   stone scholars read on either side of a gilt owl.
//! - **The crown**: a brick stage with a blue clock to each side, a white
//!   rotunda of eight columns round a room whose light is on at dusk, a
//!   copper dome, and a lantern on that.

use std::f32::consts::PI;

use crate::catalogue::items::util::{carried, id_quat, quat_y};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::{fallen, owl};
use super::fx;
use super::halls::{FLOOR, bench, lamp_post, on_flags, pumpkins, raised, scholar, tub};
use super::street_college::college_rules;

pub struct TownHall;

impl CatalogueEntry for TownHall {
    fn slug(&self) -> &'static str {
        "town_hall"
    }
    fn name(&self) -> &'static str {
        "Town Hall"
    }
    fn description(&self) -> &'static str {
        "Brick town hall: a columned portico with scholars in its pediment, and a tiered cupola with four clocks."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 14.0,
            min_spawn_dist: 52.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The hall's lot, without its portico and steps (m).
const LOT: [f32; 2] = [16.0, 10.0];

const RULES: &str = college_rules!(
    "street_signs.cga",
    "street_roof.cga",
    "street_dorm.cga",
    "street_glass.cga",
    "street_order.cga",
    "street_sash.cga",
    "street_arch.cga",
    "hall_turned.cga",
    "town_hall.cga"
);

fn build_tree() -> Generator {
    let mut parts = vec![raised(RULES, LOT, 7)];
    for e in [-1.0_f32, 1.0] {
        // On the walls beside the steps: an owl, and a lantern before it.
        parts.extend(carried(
            owl(Coat::Stone, Coat::Gilt),
            [e * 4.54, 1.38, -9.02],
            quat_y(e * -0.25),
            1.15,
        ));
        parts.extend(lamp_post([e * 4.54, 1.37, -9.98], 1.35, 2.7));
        // The pediment: a scholar reads on either side of the owl.
        parts.extend(scholar([e * 1.35, 9.74, -8.55], e));
        parts.extend(tub([e * 5.95, FLOOR, -5.75], Coat::Scarlet));
        parts.extend(tub([e * 7.35, FLOOR, -5.75], Coat::Hedge));
        parts.extend(bench([e * 7.2, FLOOR, -8.6], e * -0.5));
        // On the terrace at the back, beside the glass house.
        parts.extend(bench([e * 6.2, FLOOR, 6.1], PI));
        parts.extend(tub([e * 4.35, FLOOR, 7.3], Coat::Gold));
    }
    parts.extend(carried(
        owl(Coat::Gilt, Coat::Stone),
        [0.0, 9.74, -8.60],
        id_quat(),
        1.25,
    ));
    parts.extend(pumpkins(&[
        ([-3.55, 1.28, -8.15], 0.24),
        ([-3.15, 1.28, -8.38], 0.16),
        ([3.45, 1.28, -8.25], 0.19),
    ]));
    parts.extend(fallen(
        &[
            [-2.6, 1.28, -7.4],
            [1.2, 1.28, -8.1],
            [2.5, 0.77, -9.05],
            [-1.7, 0.51, -9.42],
            [0.7, 0.256, -9.78],
            [-5.8, FLOOR, -8.4],
            [3.1, FLOOR, -10.7],
            [-3.0, FLOOR, -10.6],
            [6.2, FLOOR, -7.1],
            [7.9, FLOOR, -9.6],
            [-7.3, FLOOR, 7.2],
            [5.5, FLOOR, 7.4],
        ],
        11,
    ));
    parts.push(fx::leaf_drift([0.0, 3.2, -11.2], 0x0C1F_5A11));
    let mut hall = on_flags([17.6, 19.1], [0.0, -1.5], 14.0, parts);
    hall.audio = fx::campus_calm();
    hall
}
