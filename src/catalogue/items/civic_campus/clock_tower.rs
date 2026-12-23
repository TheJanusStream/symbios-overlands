//! The clock tower (#972), which every student sets a watch by.
//!
//! `clock_tower.cga` raises it: a brick shaft between corner piers, banded
//! with limestone and climbed by scarlet ivy; a limestone stage with a blue
//! clock to each side; an open white belfry whose ceiling is lit at dusk; and
//! a copper spire with four windows and a gilt ball. In the belfry hangs a
//! real bell in its frame, and below stand a bench and a bicycle.

use crate::catalogue::items::util::{
    boss, carried, id_quat, limb, quat_mul, quat_x, quat_y, slab, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bicycles::bicycle;
use super::coats::Coat;
use super::emblems::{fallen, owl};
use super::fx;
use super::halls::{FLOOR, bench, on_flags, pumpkins, raised};
use super::street_college::college_rules;

pub struct ClockTower;

impl CatalogueEntry for ClockTower {
    fn slug(&self) -> &'static str {
        "clock_tower"
    }
    fn name(&self) -> &'static str {
        "Clock Tower"
    }
    fn description(&self) -> &'static str {
        "Brick campanile with four blue clocks, a bronze bell in a white belfry, and a copper spire."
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
            clearance: 5.0,
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The shaft's lot (m).
const LOT: [f32; 2] = [4.4, 4.4];

const RULES: &str = college_rules!("street_signs.cga", "hall_turned.cga", "clock_tower.cga");

/// The bell in its oak frame, its mouth at `y`.
fn bell(y: f32) -> Vec<Generator> {
    vec![
        thrown(
            &[
                (0.70, 0.0),
                (0.74, 0.04),
                (0.60, 0.26),
                (0.47, 0.66),
                (0.41, 0.94),
                (0.26, 1.08),
                (0.0, 1.10),
                (0.0, 1.02),
                (0.34, 0.92),
                (0.52, 0.30),
                (0.64, 0.02),
            ],
            22,
            [0.0, y, 0.0],
            Coat::Bronze,
        ),
        limb(
            &[[0.0, y + 1.06, 0.0, 0.03], [0.0, y + 0.02, 0.0, 0.035]],
            [6, 2],
            Coat::Iron,
        ),
        boss([0.11; 3], [8, 10], [0.0, y - 0.02, 0.0], Coat::Iron),
        slab([0.30, 0.30, 0.22], [0.0, y + 1.20, 0.0], Coat::Oak),
        slab([3.2, 0.20, 0.24], [0.0, y + 1.42, 0.0], Coat::Oak),
        // The posts by which the frame hangs from the ceiling.
        slab([0.18, 0.56, 0.20], [-1.25, y + 1.70, 0.0], Coat::Oak),
        slab([0.18, 0.56, 0.20], [1.25, y + 1.70, 0.0], Coat::Oak),
    ]
}

fn build_tree() -> Generator {
    let mut parts = vec![raised(RULES, LOT, 3)];
    parts.extend(bell(18.95));
    // The owl on the spire's gilt ball.
    parts.extend(carried(
        owl(Coat::Gilt, Coat::Stone),
        [0.0, 27.08, 0.0],
        id_quat(),
        0.8,
    ));
    parts.extend(bench([2.9, FLOOR, -1.5], -std::f32::consts::FRAC_PI_2));
    parts.extend(carried(
        bicycle(Coat::Moss, Coat::Paper),
        [-1.75, FLOOR, -2.95],
        quat_mul(quat_y(0.12), quat_x(0.10)),
        1.0,
    ));
    parts.extend(pumpkins(&[
        ([1.62, FLOOR, -2.95], 0.22),
        ([1.98, FLOOR, -3.05], 0.15),
    ]));
    parts.extend(fallen(
        &[
            [-0.8, FLOOR, -3.4],
            [0.9, FLOOR, -3.3],
            [2.4, FLOOR, -2.6],
            [-2.9, FLOOR, -0.9],
            [-3.1, FLOOR, 1.7],
            [2.8, FLOOR, 1.9],
            [0.4, FLOOR, 3.1],
        ],
        5,
    ));
    let mut tower = on_flags([7.2, 7.4], [0.0, 0.0], 5.0, parts);
    tower.audio = fx::tower_resonance();
    tower
}
