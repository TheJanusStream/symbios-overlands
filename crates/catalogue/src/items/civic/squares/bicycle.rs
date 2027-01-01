//! A bicycle on its stand (#2162) - a pale green machine one steps through,
//! with a wicker basket on its bars. It leans on its own stand, so it may
//! be set along a wall, a fence or a kerb, the wall on its far side.
//!
//! The basket is taken. Two ears are all there is to see of who is in it,
//! and a tail.

use crate::items::util::{
    assemble, boss, carried, cut_round, limb, quat_x, turned, turning, wobbling,
};
use crate::making::tight::tight;
use crate::making::wrought::Wrought;
use crate::pds::{Fp4, Generator};
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::Coat;
use super::bike::{Bike, STEM};

const PAINT: Coat = Coat::Paint([0.245, 0.420, 0.335]);
const FUR: Coat = Coat::Paint([0.235, 0.215, 0.195]);
const PALE: Coat = Coat::Paint([0.800, 0.740, 0.640]);

/// How far it leans on its stand, to the front.
const LEAN: f32 = -0.085;
/// The basket's foot.
const BASKET: [f32; 3] = [0.475, 0.800, 0.0];

pub struct Bicycle;

impl CatalogueEntry for Bicycle {
    fn slug(&self) -> &'static str {
        "square_bicycle"
    }
    fn name(&self) -> &'static str {
        "Bicycle"
    }
    fn description(&self) -> &'static str {
        "On its stand with a wicker basket in front, and a cat asleep in that."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The basket, and who sleeps in it.
fn basket(small: &mut Wrought<Coat>) -> Vec<Generator> {
    let [x, y, z] = BASKET;
    // Ears, and the lamp under the basket with its hook to the stem.
    for side in [-1.0_f32, 1.0] {
        small.stump(
            FUR,
            [0.020, 0.058, 0.046],
            [x - 0.062, y + 0.292, z + side * 0.040],
            quat_x(side * 0.22),
            0.88,
        );
    }
    small.bar(
        Coat::Tin,
        [STEM[0] + 0.030, 0.840, 0.0],
        [x - 0.030, y + 0.008, 0.0],
        0.016,
    );
    vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.125, 0.0),
                (0.170, 0.190),
                (0.188, 0.195),
                (0.188, 0.222),
                (0.158, 0.222),
                (0.120, 0.060),
                (0.0, 0.060),
            ],
            12,
            BASKET,
            // Sacking by name: its threads are as thick as a willow rod.
            Coat::Burlap(0.95),
        ),
        // The back, curled, and the head on the rim.
        boss(
            [0.145, 0.085, 0.140],
            [6, 11],
            [x + 0.008, y + 0.180, z],
            FUR,
        ),
        boss(
            [0.062, 0.054, 0.066],
            [7, 10],
            [x - 0.066, y + 0.238, z],
            FUR,
        ),
        limb(
            &[
                [x - 0.108, y + 0.222, z, 0.030],
                [x - 0.132, y + 0.216, z, 0.016],
            ],
            [7, 2],
            PALE,
        ),
    ]
}

/// The tail over the basket's side. Its end is never quite asleep.
fn tail(leans: Fp4) -> Generator {
    // It hangs plumb whatever the bicycle does.
    let over = turned(
        leans,
        [BASKET[0] + 0.075, BASKET[1] + 0.240, BASKET[2] - 0.160],
    );
    let at = |x: f32, y: f32, z: f32, thick: f32| [over[0] + x, over[1] + y, over[2] + z, thick];
    let hub = boss([0.022; 3], [5, 8], over, FUR);
    turning(
        hub,
        [0.0, 0.0, 1.0],
        wobbling(11.0, 3.4),
        vec![
            limb(
                &[
                    at(-0.030, -0.030, 0.060, 0.026),
                    at(0.0, 0.0, 0.0, 0.023),
                    at(0.010, -0.050, -0.038, 0.021),
                    at(0.004, -0.150, -0.046, 0.020),
                    at(-0.030, -0.235, -0.050, 0.020),
                    at(-0.066, -0.262, -0.052, 0.017),
                ],
                [7, 2],
                FUR,
            ),
            limb(
                &[
                    at(-0.060, -0.260, -0.0518, 0.0185),
                    at(-0.098, -0.250, -0.054, 0.012),
                ],
                [7, 2],
                PALE,
            ),
        ],
    )
}

fn build_tree() -> Generator {
    let bike = Bike {
        paint: PAINT,
        step: true,
        front: true,
        fine: true,
    };
    let mut drawn = bike.drawn();
    let mut parts = bike.round();
    parts.extend(basket(&mut drawn));
    parts.push(tight(drawn.here()));
    let leans = quat_x(LEAN);
    let mut all = vec![stand(turned(leans, [-0.120, 0.300, -0.030]))];
    all.extend(carried(parts, [0.0; 3], leans, 1.0));
    all.push(tail(leans));
    assemble(all)
}

/// The side stand, from the bracket to its foot on the ground: the one part
/// that stands upright in the piece's own frame.
fn stand(from: [f32; 3]) -> Generator {
    limb(
        &[
            [from[0], from[1], from[2], 0.011],
            [-0.170, 0.030, -0.200, 0.011],
            [-0.172, -0.004, -0.235, 0.013],
        ],
        [6, 2],
        Coat::Tin,
    )
}
