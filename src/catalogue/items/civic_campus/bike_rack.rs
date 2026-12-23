//! Bike rack - a Civic/Campus prop (#972). One steel tube that runs in waves
//! along the kerb, a small brass owl on its end post, and three bicycles
//! leaning in it: a blue one with books in its basket, a dark red one with
//! apples and a moss green one with leaves.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    carried, cut_round, firm, limb, nest, quat_mul, quat_x, quat_y,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bicycles::bicycle;
use super::coats::Coat;
use super::emblems::{fallen, owl};

pub struct BikeRack;

impl CatalogueEntry for BikeRack {
    fn slug(&self) -> &'static str {
        "bike_rack"
    }
    fn name(&self) -> &'static str {
        "Bike Rack"
    }
    fn description(&self) -> &'static str {
        "Three bicycles with baskets, parked in a steel wave with a brass owl at its end."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    // The end post, which carries the wave's first foot and the owl.
    let post = firm(cut_round(
        &[
            (0.0, 0.0),
            (0.12, 0.0),
            (0.12, 0.05),
            (0.045, 0.09),
            (0.040, 0.80),
            (0.070, 0.83),
            (0.070, 0.87),
            (0.0, 0.87),
        ],
        10,
        [-1.42, 0.0, 0.16],
        Coat::Iron,
    ));
    let wave: Vec<[f32; 4]> = (0..15)
        .map(|i| {
            let t = i as f32 / 14.0;
            let up = 0.43 - 0.31 * (4.0 * 2.0 * PI * t).cos();
            [
                -1.40 + 2.78 * t,
                if i == 0 { 0.12 } else { up },
                0.16,
                0.026,
            ]
        })
        .collect();
    let mut parts = vec![limb(&wave, [8, 5], Coat::Steel)];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.10, 0.0),
            (0.10, 0.04),
            (0.035, 0.07),
            (0.035, 0.16),
            (0.0, 0.16),
        ],
        10,
        [1.38, 0.0, 0.16],
        Coat::Iron,
    )));
    parts.extend(carried(
        owl(Coat::Brass, Coat::Gilt),
        [-1.42, 0.86, 0.16],
        quat_y(0.2),
        0.27,
    ));
    for (x, coat, carries, turn, lean) in [
        (-0.86_f32, Coat::Blue, Coat::Paper, 1.02_f32, 0.07_f32),
        (0.02, Coat::Wine, Coat::Scarlet, 0.92, -0.05),
        (0.84, Coat::Moss, Coat::Gold, 1.10, 0.06),
    ] {
        parts.extend(carried(
            bicycle(coat, carries),
            [x, 0.0, -0.06],
            quat_mul(quat_y(turn), quat_x(lean)),
            1.0,
        ));
    }
    parts.extend(fallen(
        &[
            [-1.2, 0.0, -0.62],
            [-0.42, 0.0, -0.74],
            [0.46, 0.0, -0.80],
            [1.25, 0.0, -0.45],
            [-0.5, 0.0, 0.62],
        ],
        4,
    ));
    nest(post, parts)
}
