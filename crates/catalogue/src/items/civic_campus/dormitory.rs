//! The student house (#972): where the town's bicycles, scarves and lamps
//! left on belong.
//!
//! `dormitory.cga` raises it in amber brick: two shaped gables with a clock
//! in each over canted stone oriels, a steep tiled roof between tall
//! chimneys under a white cupola, a copper-capped stair turret and iron
//! balconies at the back, and ivy on every corner. Before the blue door
//! stand two lanterns, pumpkins and two bicycles; behind the house a line of
//! washing dries.

use crate::items::util::{
    carried, centred, firm, limb, quat_mul, quat_x, quat_y, slab, thrown, turning, windblown,
};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::bicycles::bicycle;
use super::coats::Coat;
use super::emblems::fallen;
use super::halls::{FLOOR, lamp_post, on_flags, pumpkins, raised, tub};
use super::street_college::college_rules;

pub struct Dormitory;

impl CatalogueEntry for Dormitory {
    fn slug(&self) -> &'static str {
        "dormitory"
    }
    fn name(&self) -> &'static str {
        "Dormitory"
    }
    fn description(&self) -> &'static str {
        "Amber-brick student house with shaped gables, stone oriels, tall chimneys and washing on the line."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.5,
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The house's lot, without its oriels and turret (m).
const LOT: [f32; 2] = [12.0, 7.6];

const RULES: &str = college_rules!(
    "street_signs.cga",
    "street_roof.cga",
    "street_dorm.cga",
    "street_mansard.cga",
    "street_sash.cga",
    "street_order.cga",
    "street_gable.cga",
    "street_stair.cga",
    "dormitory.cga"
);

/// A line between two posts with the week's washing on it, which stirs in the
/// wind: a jersey in the college's blue, a scarf, two towels, a pair of socks.
fn washing([x, y, z]: [f32; 3], long: f32) -> Vec<Generator> {
    let top = y + 1.95;
    let mut parts: Vec<Generator> = [-1.0_f32, 1.0]
        .map(|e| {
            firm(thrown(
                &[(0.0, 0.0), (0.05, 0.0), (0.035, 2.02), (0.0, 2.05)],
                8,
                [x + e * long / 2.0, y, z],
                Coat::White,
            ))
        })
        .to_vec();
    let line = limb(
        &[
            [x - long / 2.0, top, z, 0.012],
            [x, top - 0.05, z, 0.012],
            [x + long / 2.0, top, z, 0.012],
        ],
        [4, 4],
        Coat::Paper,
    );
    let hung = |at: f32, size: [f32; 2], coat: Coat| {
        slab(
            [size[0], size[1], 0.018],
            [x + at * long, top - 0.03 - size[1] / 2.0, z],
            coat,
        )
    };
    let cloths = vec![
        hung(-0.36, [0.52, 0.86], Coat::Canvas),
        // The jersey: its body, and its two sleeves hanging out.
        hung(-0.10, [0.46, 0.60], Coat::BlueCloth),
        hung(-0.10 - 0.33 / long, [0.16, 0.46], Coat::BlueCloth),
        hung(-0.10 + 0.33 / long, [0.16, 0.46], Coat::BlueCloth),
        hung(0.13, [0.20, 1.10], Coat::RedCloth),
        hung(0.24, [0.10, 0.34], Coat::Gold),
        hung(0.29, [0.10, 0.34], Coat::Gold),
        hung(0.41, [0.34, 0.66], Coat::RedCloth),
    ];
    parts.push(turning(
        centred(line),
        [1.0, 0.0, 0.0],
        windblown(7.0),
        cloths,
    ));
    parts
}

fn build_tree() -> Generator {
    let mut parts = vec![raised(RULES, LOT, 4)];
    for e in [-1.0_f32, 1.0] {
        parts.extend(lamp_post([e * 1.95, FLOOR, -5.55], 2.7, 2.7));
    }
    parts.extend(washing([4.1, FLOOR, 5.15], 3.2));
    for (x, turn, coat, carries) in [
        (3.35_f32, 0.10_f32, Coat::Wine, Coat::Scarlet),
        (3.75, 0.02, Coat::Moss, Coat::Gold),
    ] {
        parts.extend(carried(
            bicycle(coat, carries),
            [x, FLOOR, -5.0 - (x - 3.35)],
            quat_mul(quat_y(turn), quat_x(0.05)),
            1.0,
        ));
    }
    parts.extend(pumpkins(&[
        ([-1.02, FLOOR, -5.0], 0.23),
        ([-0.68, FLOOR, -5.25], 0.15),
    ]));
    parts.extend(tub([-3.4, FLOOR, -5.35], Coat::Hedge));
    parts.extend(tub([5.6, FLOOR, -4.7], Coat::Gold));
    parts.extend(fallen(
        &[
            [0.8, FLOOR, -5.4],
            [2.6, FLOOR, -5.9],
            [-4.9, FLOOR, -4.9],
            [-5.4, FLOOR, 4.6],
            [2.2, FLOOR, 4.9],
            [4.9, FLOOR, 4.7],
            [-2.6, FLOOR, -5.9],
        ],
        9,
    ));
    on_flags([13.4, 12.0], [0.0, -0.1], 8.5, parts)
}
