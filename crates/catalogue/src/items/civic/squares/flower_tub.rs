//! A flower tub (#2162) - half an oak wine barrel in two iron hoops, filled
//! to the brim with hollyhocks, lavender and nasturtiums that hang over its edge,
//! as it stands on either side of a café's door.
//!
//! A bumblebee has the whole of it to itself.

use crate::items::solarpunk::plants::{Garden, Plant, outward};
use crate::items::util::{
    assemble, cut_round, drum, firm, quat_x, quat_y, round, steady, turning, turns,
};
use crate::making::wrought::{P, Wrought};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::{Coat, Wood};
use super::coats::Finish;

/// The barrel's height and its radius at the brim.
const RIM: f32 = 0.520;
const RIM_R: f32 = 0.400;
const EARTH: f32 = 0.470;

pub struct FlowerTub;

impl CatalogueEntry for FlowerTub {
    fn slug(&self) -> &'static str {
        "square_flower_tub"
    }
    fn name(&self) -> &'static str {
        "Flower Tub"
    }
    fn description(&self) -> &'static str {
        "Hollyhocks and lavender in half an oak barrel, and a bumblebee at work."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.7,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn planting() -> Generator {
    let mut bed = Garden::new(7)
        .sides(3)
        .with(Plant::Hollyhock(0.78), [0.03, EARTH, 0.05], 20.0)
        .with(Plant::Hollyhock(0.58), [-0.09, EARTH, -0.05], 200.0);
    for (turn, size) in [(0.9_f32, 0.90), (3.9, 0.84)] {
        bed = bed.with(
            Plant::Lavender(size),
            round(turn, 0.215, EARTH),
            outward(turn),
        );
    }
    for (_, turn) in turns(3) {
        let turn = turn - 0.45;
        bed = bed.with(
            Plant::Nasturtium(2.0),
            round(turn, 0.300, EARTH + 0.01),
            outward(turn),
        );
    }
    bed.grown()
}

/// The bumblebee, on its round above the lavender.
fn bumblebee() -> Generator {
    let hub = drum(0.012, 0.012, 6, [0.0, EARTH + 0.010, 0.0], Finish::Soil);
    let at = [0.300, 1.010, 0.060];
    let mut body = Wrought::new();
    let dark = Coat::Dark;
    let gold = Coat::Paint([0.800, 0.430, 0.045]);
    // Three rings of fur, looking along its way, and two wings.
    for (z, radius, long, coat) in [
        (-0.018_f32, 0.0115_f32, 0.016_f32, dark),
        (-0.006, 0.0155, 0.012, gold),
        (0.006, 0.0160, 0.014, dark),
        (0.018, 0.0125, 0.014, Coat::Paper),
    ] {
        body.coin(coat, [radius, long], [0.0, 0.0, z]);
    }
    for side in [-1.0_f32, 1.0] {
        body.sheet_turned(
            Coat::Paper,
            &[
                [0.0, 0.0],
                [side * 0.034, 0.010],
                [side * 0.040, 0.026],
                [side * 0.016, 0.022],
            ],
            [side * 0.006, 0.014, 0.0],
            quat_x(1.15),
        );
    }
    turning(
        hub,
        [0.0, 1.0, 0.0],
        steady(50.0),
        vec![body.part(at, quat_y(0.0))],
    )
}

fn build_tree() -> Generator {
    let staves = Coat::Staves(Wood::Oak, 0.085);
    // An iron hoop round the staves, from its lower edge to its upper.
    let band = |low: P, high: P| {
        cut_round(
            &[
                (0.0, low[1]),
                (low[0], low[1]),
                (high[0], high[1]),
                (0.0, high[1]),
            ],
            20,
            [0.0; 3],
            Coat::Iron,
        )
    };
    let parts = vec![
        firm(cut_round(
            &[
                (0.0, -0.300),
                (0.340, -0.300),
                (0.340, 0.0),
                (0.392, 0.200),
                (0.412, 0.360),
                (RIM_R, RIM),
                (RIM_R - 0.030, RIM),
                (RIM_R - 0.035, EARTH - 0.040),
                (0.0, EARTH - 0.040),
            ],
            20,
            [0.0; 3],
            staves,
        )),
        drum(
            RIM_R - 0.030,
            0.060,
            18,
            [0.0, EARTH - 0.024, 0.0],
            Finish::Soil,
        ),
        band([0.370, 0.090], [0.386, 0.150]),
        band([0.416, 0.395], [0.411, 0.450]),
        planting(),
        bumblebee(),
    ];
    assemble(parts)
}
