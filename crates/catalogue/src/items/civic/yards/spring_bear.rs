//! Spring bear - the city's own beast, carved from one trunk and set on a
//! coil as thick as an arm (#2162). One rides it holding on to the bar
//! through its head.
//!
//! The coil stands still and the bear sways on it, by a few degrees, as it
//! does for a while after somebody has jumped off. What stops a walker is
//! the coil.
//!
//! It has its tongue out, as the city's bear has had for seven hundred
//! years. A bee has settled on its nose.

use std::f32::consts::FRAC_PI_2;

use crate::items::util::{
    assemble, boss, cushion, drum, firm, helix, id_quat, limb, prim, quat_mul, quat_x, quat_y,
    quat_z, seat, slab, turning, wobbling,
};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, DARK, IRON, NEW_WOOD, RED, YELLOW};
use super::kit::{Drawing, built};

/// The coil's foot and its top.
const FOOT: f32 = 0.035;
const COIL: f32 = 0.335;
/// The middle of the bear's belly.
const BELLY: f32 = 0.525;

pub struct YardSpringBear;

impl CatalogueEntry for YardSpringBear {
    fn slug(&self) -> &'static str {
        "yard_spring_bear"
    }
    fn name(&self) -> &'static str {
        "Spring Bear"
    }
    fn description(&self) -> &'static str {
        "A carved bear to ride, on a coil spring. It has its tongue out."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.7,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The bear's own wood: body, head, and its legs, a pair to a limb.
fn carved() -> Vec<Generator> {
    let body = limb(
        &[
            [0.0, BELLY + 0.040, 0.355, 0.040],
            [0.0, BELLY + 0.030, 0.310, 0.105],
            [0.0, BELLY + 0.010, 0.190, 0.160],
            [0.0, BELLY + 0.004, 0.020, 0.152],
            [0.0, BELLY + 0.030, -0.130, 0.150],
            [0.0, BELLY + 0.100, -0.240, 0.125],
            [0.0, BELLY + 0.175, -0.310, 0.090],
        ],
        [14, 2],
        Coat::Carved,
    );
    let head = boss(
        [0.125, 0.112, 0.118],
        [10, 16],
        [0.0, BELLY + 0.235, -0.340],
        Coat::Carved,
    );
    // From one paw up through the body to the other.
    let pair = |paw: f32, knee: f32, hip: f32| {
        let leg = |s: f32| {
            [
                [s * 0.128, BELLY - 0.155, paw, 0.040],
                [s * 0.140, BELLY - 0.135, (paw + knee) / 2.0, 0.050],
                [s * 0.136, BELLY - 0.060, knee, 0.054],
            ]
        };
        let mut all = leg(-1.0).to_vec();
        all.push([0.0, BELLY + 0.02, hip, 0.060]);
        all.extend(leg(1.0).into_iter().rev());
        limb(&all, [9, 2], Coat::Carved)
    };
    let ears = limb(
        &[
            [-0.125, BELLY + 0.345, -0.319, 0.020],
            [-0.098, BELLY + 0.335, -0.319, 0.044],
            [-0.060, BELLY + 0.290, -0.319, 0.030],
            [0.060, BELLY + 0.290, -0.319, 0.030],
            [0.098, BELLY + 0.335, -0.319, 0.044],
            [0.125, BELLY + 0.345, -0.319, 0.020],
        ],
        [9, 2],
        Coat::Carved,
    );
    vec![
        body,
        head,
        pair(-0.290, -0.200, -0.130),
        pair(0.060, 0.170, 0.215),
        ears,
        boss(
            [0.066, 0.054, 0.085],
            [8, 12],
            [0.0, BELLY + 0.198, -0.440],
            NEW_WOOD,
        ),
        boss(
            [0.030, 0.021, 0.020],
            [6, 10],
            [0.0, BELLY + 0.226, -0.515],
            DARK,
        ),
        // The saddle, dished by many trousers.
        cushion(
            [0.112, 0.022, 0.118],
            [0.6, 0.8],
            [6, 16],
            [0.0, BELLY + 0.146, 0.070],
            RED,
        ),
    ]
}

/// What is set on it: eyes, tongue, bar and pegs, the board it stands on.
fn fittings() -> Drawing {
    let mut it = Drawing::new();
    for side in [-1.0, 1.0] {
        let eye = quat_mul(quat_y(-side * 0.42), quat_x(-FRAC_PI_2 + 0.12));
        it.drum(
            DARK,
            [0.0125, 0.012],
            [side * 0.050, BELLY + 0.262, -0.446],
            eye,
            0.4,
        );
        // The pale inside of an ear, and of a paw.
        it.drum(
            NEW_WOOD,
            [0.026, 0.010],
            [side * 0.098, BELLY + 0.336, -0.360],
            quat_x(-FRAC_PI_2),
            0.25,
        );
        it.drum(
            NEW_WOOD,
            [0.027, 0.010],
            [side * 0.128, BELLY - 0.153, -0.328],
            quat_x(-FRAC_PI_2),
            0.25,
        );
        // Where the hands go, and the feet.
        it.rod(
            RED,
            [side * 0.130, BELLY + 0.250, -0.300],
            [side * 0.245, BELLY + 0.256, -0.290],
            0.0175,
            0.0,
        );
        it.rod(
            RED,
            [side * 0.120, BELLY - 0.168, -0.060],
            [side * 0.235, BELLY - 0.168, -0.060],
            0.0175,
            0.0,
        );
    }
    it.rod(
        IRON,
        [-0.252, BELLY + 0.253, -0.295],
        [0.252, BELLY + 0.253, -0.295],
        0.011,
        0.0,
    );
    it.rod(
        IRON,
        [-0.242, BELLY - 0.168, -0.060],
        [0.242, BELLY - 0.168, -0.060],
        0.011,
        0.0,
    );
    // The mouth, and the tongue.
    it.block_turned(
        DARK,
        [0.058, 0.006, 0.030],
        [0.0, BELLY + 0.170, -0.503],
        quat_x(0.2),
    );
    it.block_turned(
        RED,
        [0.032, 0.007, 0.050],
        [0.0, BELLY + 0.162, -0.522],
        quat_x(-0.55),
    );
    it.drum(
        RED,
        [0.016, 0.007],
        [0.0, BELLY + 0.149, -0.5425],
        quat_x(-0.55),
        0.0,
    );
    // The plate on the coil, and the two blocks between it and the belly.
    it.drum(
        IRON,
        [0.135, 0.014],
        [0.0, COIL + 0.006, 0.0],
        id_quat(),
        0.0,
    );
    it.block(NEW_WOOD, [0.200, 0.040, 0.420], [0.0, COIL + 0.032, -0.060]);
    it
}

/// A bee on the bear's nose, looking about.
fn bee() -> Drawing {
    let mut it = Drawing::new();
    for (i, coat) in [DARK, YELLOW, DARK, YELLOW, DARK].into_iter().enumerate() {
        let along = -0.012 + 0.0065 * i as f32;
        let thick = [0.0055, 0.0085, 0.0095, 0.0085, 0.0055][i];
        it.rod(
            coat,
            [0.0, 0.0, along],
            [0.0, 0.0, along + 0.0065],
            thick,
            0.1,
        );
    }
    for side in [-1.0, 1.0] {
        it.block_turned(
            NEW_WOOD,
            [0.020, 0.0015, 0.010],
            [side * 0.013, 0.010, 0.0],
            quat_mul(quat_y(side * 0.5), quat_z(side * 0.35)),
        );
    }
    it
}

fn build_tree() -> Generator {
    // A footing let into the ground, the plate bolted to it, and the coil.
    let footing = firm(slab([0.36, 0.33, 0.36], [0.0, -0.145, 0.0], Coat::Concrete));
    let mut bolted = Drawing::new();
    bolted.drum(
        IRON,
        [0.140, 0.014],
        [0.0, FOOT - 0.010, 0.0],
        id_quat(),
        0.0,
    );
    let mut bolt = Drawing::new();
    bolt.block(IRON, [0.024, 0.020, 0.024], [0.116, FOOT + 0.002, 0.0]);
    bolted.round(&bolt, 4, 0.78);
    let turns = 4.0;
    let high = COIL - FOOT;
    let coil = firm(prim(
        helix(0.098, 0.0165, (high - 0.016) / turns, turns, 8, RED.into()),
        [0.0, FOOT + high / 2.0, 0.0],
        id_quat(),
    ));
    let mut all = built(vec![footing], &bolted);
    all.push(coil);
    all.push(seat([0.0, BELLY + 0.166, 0.070], 1));

    let mut drawn = fittings();
    drawn.set(
        &bee(),
        [0.006, BELLY + 0.255, -0.505],
        quat_mul(quat_y(0.9), quat_x(0.25)),
    );
    let mut bear = carved();
    bear.push(drawn.here());
    let hub = drum(0.010, 0.010, 6, [0.0, COIL + 0.006, 0.0], IRON);
    all.push(turning(hub, [1.0, 0.0, 0.0], wobbling(3.5, 2.6), bear));
    assemble(all)
}
