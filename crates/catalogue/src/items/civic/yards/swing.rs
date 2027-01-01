//! Swing - two seats under a trunk of robinia that lies in the forks of two
//! crossed pairs (#2162). One of them never quite hangs still; the other
//! waits for somebody, and is a real seat.
//!
//! The legs cross over the beam and carry it between them, as such a frame
//! is built in the city's yards: no nail holds it, its weight does.
//!
//! Somebody took their rubber boots off to swing barefoot. One of the boots
//! has been moved into.

use crate::items::util::{
    assemble, boss, carried, drum, firm, id_quat, limb, quat_mul, quat_x, quat_y, quat_z, seat,
    slab, tipped, turning, up_along, windblown,
};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, DARK, IRON, ROPE, STEEL, Wood, YELLOW, boards, paint};
use super::kit::{Drawing, built, grown};

/// The beam's middle height, half its length, and its thickness.
const BEAM: f32 = 2.34;
const HALF: f32 = 1.80;
const THICK: f32 = 0.080;
/// Where the legs cross, and how far apart they stand at the ground.
const FORK_X: f32 = 1.46;
const SPLAY: f32 = 0.98;
/// Where the swings hang, how high a seat is, and half the distance between
/// its chains.
const SWING_X: f32 = 0.66;
const SEAT: f32 = 0.47;
const CHAIN: f32 = 0.235;

const OAK: Coat = boards(Wood::Oak, 0.20);
const FROG: Coat = paint([0.155, 0.36, 0.045]);

pub struct YardSwing;

impl CatalogueEntry for YardSwing {
    fn slug(&self) -> &'static str {
        "yard_swing"
    }
    fn name(&self) -> &'static str {
        "Robinia Swing"
    }
    fn description(&self) -> &'static str {
        "Two swings under a robinia trunk, and a pair of rubber boots somebody left."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The two ends of a leg: in the ground, and past the fork.
fn leg(side: f32, face: f32) -> [[f32; 3]; 2] {
    // The two of a pair pass each other beside the beam.
    let past = face * 0.085;
    [
        [side * (FORK_X + 0.22) + past, -0.30, face * SPLAY],
        [side * (FORK_X - 0.02) + past, 2.62, -face * 0.155],
    ]
}

/// The legs, a little bent, and the straight cores that stop a walker.
fn legs() -> (Drawing, Vec<Generator>) {
    let (mut seen, mut cores) = (Drawing::new(), Vec::new());
    for side in [-1.0, 1.0] {
        for face in [-1.0, 1.0] {
            let [a, b] = leg(side, face);
            let at = |t: f32, out: f32, thick: f32| {
                let [x, y, z] = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
                [x + out, y, z, thick]
            };
            let bend = 0.022 * side * face;
            grown(
                &mut seen,
                Coat::Trunk,
                &[
                    at(0.0, 0.0, 0.082),
                    at(0.35, bend, 0.075),
                    at(0.70, -bend * 0.6, 0.068),
                    at(1.0, 0.0, 0.060),
                ],
            );
            let run = [0, 1, 2].map(|i| b[i] - a[i]);
            let middle = [0, 1, 2].map(|i| a[i] + run[i] * 0.42);
            let core = tipped(
                slab([0.055, 2.1, 0.055], middle, Coat::Trunk),
                up_along(run),
            );
            cores.push(firm(core));
        }
    }
    (seen, cores)
}

/// A link every 58 mm, each a quarter turn from the last.
fn chain(long: f32) -> Drawing {
    const STEP: f32 = 0.058;
    let mut two = Drawing::new();
    two.block(STEEL, [0.024, STEP * 1.35, 0.007], [0.0, -0.5 * STEP, 0.0]);
    two.block(STEEL, [0.007, STEP * 1.35, 0.024], [0.0, -1.5 * STEP, 0.0]);
    let mut it = Drawing::new();
    for i in 0..(long / (2.0 * STEP)).floor() as usize {
        it.set(&two, [0.0, -2.0 * STEP * i as f32, 0.0], id_quat());
    }
    it
}

/// A swing's chains and its board, hung from the beam's height over `x`.
fn swing(x: f32) -> Drawing {
    let mut it = Drawing::new();
    let hang = BEAM - THICK - 0.01;
    let links = chain(hang - SEAT + 0.02);
    for side in [-1.0, 1.0] {
        let at = x + side * CHAIN;
        it.set(&links, [at, hang, 0.0], id_quat());
        // The iron the board hangs in.
        it.block(IRON, [0.012, 0.012, 0.215], [at, SEAT - 0.024, 0.0]);
        it.block(IRON, [0.014, 0.060, 0.030], [at, SEAT + 0.004, 0.0]);
        it.block(IRON, [0.034, 0.050, 0.014], [at, hang + 0.005, 0.0]);
    }
    let long = 2.0 * CHAIN + 0.09;
    it.block(OAK, [long, 0.036, 0.170], [x, SEAT, 0.0]);
    for z in [-0.085, 0.085] {
        it.rod(
            OAK,
            [x - long / 2.0, SEAT, z],
            [x + long / 2.0, SEAT, z],
            0.018,
            0.0,
        );
    }
    it
}

/// The collars that hold a swing to the beam.
fn collars(x: f32) -> Drawing {
    let mut it = Drawing::new();
    for side in [-1.0, 1.0] {
        let at = x + side * CHAIN;
        it.rod(
            IRON,
            [at - 0.022, BEAM, 0.0],
            [at + 0.022, BEAM, 0.0],
            THICK + 0.006,
            0.0,
        );
    }
    it
}

/// The ropes round each fork, and the bar that keeps a pair from spreading.
fn joints() -> Drawing {
    let mut it = Drawing::new();
    for side in [-1.0, 1.0] {
        for face in [-1.0, 1.0] {
            let [a, b] = leg(side, face);
            let at = |t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
            for i in 0..2 {
                let t = 0.845 + 0.019 * i as f32;
                it.rod(ROPE, at(t), at(t + 0.0175), 0.077 - 0.002 * i as f32, 0.0);
            }
        }
        let t = 0.36;
        let z = SPLAY + (-0.155 - SPLAY) * t + 0.12;
        let [x, y] = [side * (FORK_X + 0.22 - 0.24 * t), -0.30 + 2.92 * t];
        it.rod(Coat::Trunk, [x, y - 0.01, -z], [x, y + 0.01, z], 0.046, 0.1);
        // The beam's sawn ends.
        it.rod(
            OAK,
            [side * (HALF - 0.01), BEAM, 0.0],
            [side * (HALF + 0.004), BEAM, 0.0],
            THICK * 0.86,
            0.0,
        );
    }
    it
}

/// A rubber boot 18 cm high, its toe to the front.
fn boot() -> Vec<Generator> {
    vec![
        limb(
            &[
                [0.0, 0.030, -0.115, 0.022],
                [0.0, 0.036, -0.085, 0.034],
                [0.0, 0.040, -0.020, 0.037],
                [0.0, 0.065, 0.014, 0.041],
                [0.0, 0.120, 0.014, 0.042],
                [0.0, 0.180, 0.010, 0.047],
            ],
            [10, 2],
            YELLOW,
        ),
        drum(0.040, 0.010, 10, [0.0, 0.180, 0.010], DARK),
    ]
}

/// A frog with its hands on the edge.
fn frog() -> Vec<Generator> {
    let mut all = vec![boss(
        [0.027, 0.019, 0.028],
        [6, 10],
        [0.0, 0.196, -0.004],
        FROG,
    )];
    for x in [-0.014, 0.014] {
        all.push(boss([0.010; 3], [5, 7], [x, 0.213, -0.012], FROG));
    }
    all
}

/// Its eyes and its hands.
fn looks() -> Drawing {
    let mut it = Drawing::new();
    for side in [-1.0, 1.0] {
        it.block(DARK, [0.007, 0.007, 0.005], [side * 0.016, 0.214, -0.0195]);
        it.block(FROG, [0.012, 0.006, 0.022], [side * 0.022, 0.187, -0.032]);
    }
    it
}

fn build_tree() -> Generator {
    let beam = limb(
        &[
            [-HALF, BEAM, 0.0, THICK * 1.04],
            [-0.60, BEAM + 0.004, 0.006, THICK],
            [0.60, BEAM - 0.004, -0.006, THICK * 0.97],
            [HALF, BEAM, 0.0, THICK * 0.90],
        ],
        [12, 2],
        Coat::Trunk,
    );
    let (trunks, cores) = legs();

    let stands = [-0.98, 0.0, -0.42];
    let fallen = quat_mul(quat_y(-0.9), quat_z(1.52));
    let here = quat_y(0.35);
    let mut drawn = Drawing::new();
    drawn
        .set(&trunks, [0.0; 3], id_quat())
        .set(&joints(), [0.0; 3], id_quat())
        .set(&collars(-SWING_X), [0.0; 3], id_quat())
        .set(&collars(SWING_X), [0.0; 3], id_quat())
        .set(&swing(-SWING_X), [0.0; 3], id_quat())
        .set(&looks(), stands, here);
    let mut all = built(cores, &drawn);
    all.push(beam);
    all.extend(carried(boot(), stands, here, 1.0));
    all.extend(carried(frog(), stands, here, 1.0));
    all.extend(carried(boot(), [-0.80, 0.045, -0.50], fallen, 1.0));
    all.push(seat([-SWING_X, SEAT + 0.018, 0.0], 1));

    // The one that moves, pushed out a little as it is drawn.
    let hub = tipped(drum(0.010, 0.010, 6, [SWING_X, BEAM, 0.0], IRON), id_quat());
    let moving = swing(SWING_X).part([0.0; 3], quat_x(0.0));
    all.push(turning(hub, [1.0, 0.0, 0.0], windblown(9.0), vec![moving]));
    assemble(all)
}
