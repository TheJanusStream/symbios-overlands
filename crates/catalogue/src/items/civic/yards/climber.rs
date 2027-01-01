//! Climber - a tower of peeled robinia with a roof of boards, as they stand
//! in the city's playgrounds (#2162): a steel slide down one side, a rope net
//! up the other, a pole to come down by at the front and rungs at the back.
//!
//! The trunks are as they grew, none quite straight; inside each stands a
//! straight core, and that is what stops a walker. The floor and the slide's
//! bed are solid too, so whoever climbs up can stand there, and come down.
//!
//! A hedgehog lives underneath, where nobody is tall enough to look.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::items::util::{
    assemble, boss, firm, id_quat, quat_mul, quat_x, quat_y, quat_z, slab, tipped,
};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, IRON, RED, ROPE, STEEL, Wood, YELLOW, boards, paint};
use super::kit::{Drawing, built, grown};

/// The tower's middle, half its side from trunk to trunk, its floor and the
/// beams the roof lies on.
const MIDDLE: f32 = 0.35;
const HALF: f32 = 0.62;
const FLOOR: f32 = 1.30;
const PLATE: f32 = 2.52;
/// A trunk's thickness at its foot.
const THICK: f32 = 0.082;

const OAK: Coat = boards(Wood::Oak, 0.145);
const HEDGEHOG: Coat = paint([0.155, 0.095, 0.055]);

pub struct YardClimber;

impl CatalogueEntry for YardClimber {
    fn slug(&self) -> &'static str {
        "yard_climber"
    }
    fn name(&self) -> &'static str {
        "Climbing Tower"
    }
    fn description(&self) -> &'static str {
        "A tower of robinia trunks with a slide, a rope net, a pole, and a lodger underneath."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The slide's bed from the floor to its foot: along X, and up.
const BED: [[f32; 2]; 9] = [
    [-0.20, 1.335],
    [-0.46, 1.330],
    [-0.60, 1.290],
    [-0.72, 1.215],
    [-1.52, 0.625],
    [-1.68, 0.525],
    [-1.84, 0.460],
    [-2.00, 0.430],
    [-2.27, 0.422],
];
const BED_WIDE: f32 = 0.44;

/// The slide's bed, in lengths of steel a walker can stand on.
fn bed() -> Vec<Generator> {
    BED.windows(2)
        .enumerate()
        .map(|(i, pair)| {
            let [[x0, y0], [x1, y1]] = [pair[0], pair[1]];
            let (dx, dy) = (x0 - x1, y0 - y1);
            let plate = slab(
                [
                    dx.hypot(dy) + 0.010,
                    0.014,
                    BED_WIDE - 0.006 - 0.002 * (i % 2) as f32,
                ],
                [(x0 + x1) / 2.0, (y0 + y1) / 2.0 - 0.007, 0.0],
                STEEL,
            );
            firm(tipped(plate, quat_z(dy.atan2(dx))))
        })
        .collect()
}

/// The slide's sides with their rolled rims, and the legs under its foot.
fn slide() -> Drawing {
    let mut it = Drawing::new();
    let high = |i: usize| match i {
        0 | 8 => 0.10,
        _ => 0.155,
    };
    let mut side = Drawing::new();
    let mut outline: Vec<[f32; 2]> = BED.iter().map(|[x, y]| [*x, y - 0.03]).collect();
    outline.extend(
        (0..BED.len())
            .rev()
            .map(|i| [BED[i][0], BED[i][1] + high(i)]),
    );
    side.sheet(STEEL, &outline, 0.0);
    let rim: Vec<[f32; 4]> = (0..BED.len())
        .map(|i| [BED[i][0], BED[i][1] + high(i), 0.0, 0.017])
        .collect();
    side.cane(STEEL, &rim);
    for z in [-1.0, 1.0] {
        it.set(&side, [0.0, 0.0, z * BED_WIDE / 2.0], id_quat());
        let foot = [-1.92, -0.30, z * 0.15];
        it.rod(Coat::Trunk, foot, [-1.90, 0.425, z * 0.15], 0.042, 0.05);
    }
    // A hoop over the top to swing oneself in by.
    let hoop: Vec<[f32; 4]> = (0..9)
        .map(|i| {
            let (s, c) = (std::f32::consts::PI * i as f32 / 8.0).sin_cos();
            [-0.36, 1.48 + 0.52 * s, 0.25 * c, 0.016]
        })
        .collect();
    it.cane(RED, &hoop);
    it
}

/// The four trunks, the crown of each a little off its foot.
fn trunks() -> Drawing {
    let bends = [
        [0.020, -0.012, 2.66],
        [-0.016, 0.018, 2.58],
        [0.014, 0.020, 2.62],
        [-0.022, -0.014, 2.70],
    ];
    let mut it = Drawing::new();
    for ([x, z], [bx, bz, top]) in corners().into_iter().zip(bends) {
        grown(
            &mut it,
            Coat::Trunk,
            &[
                [x, -0.30, z, THICK],
                [x + bx, 0.70, z + bz, THICK * 0.93],
                [x - bx * 0.7, 1.70, z - bz, THICK * 0.84],
                [x, top, z, THICK * 0.74],
            ],
        );
    }
    it
}

fn corners() -> [[f32; 2]; 4] {
    [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[x, z]| [MIDDLE + x * HALF, z * HALF])
}

/// What ties the trunks: beams, rails, rungs and braces, all of them round.
fn timbers() -> Drawing {
    let mut it = Drawing::new();
    let [left, right] = [MIDDLE - HALF, MIDDLE + HALF];
    let mut log = |a: [f32; 3], b: [f32; 3], thick: f32| {
        it.rod(Coat::Trunk, a, b, thick, 0.08);
    };
    let over = 0.13;
    for z in [-HALF, HALF] {
        let out = z * 1.13;
        // Under the floor, and under the roof.
        log(
            [left - over, FLOOR - 0.100, out],
            [right + over, FLOOR - 0.108, out],
            0.055,
        );
        log(
            [right + 0.10, PLATE - 0.01, z],
            [left - 0.10, PLATE + 0.01, z],
            0.050,
        );
    }
    for x in [left, right] {
        log([x, PLATE + 0.07, -0.90], [x, PLATE + 0.07, 0.90], 0.048);
        // A brace on each side, under the floor.
        let inward = if x < MIDDLE { 0.46 } else { -0.46 };
        log(
            [x, 0.72, HALF],
            [x + inward, FLOOR - 0.10, HALF + 0.03],
            0.034,
        );
    }
    // The back: rungs to climb by, and the rail over them.
    for (i, y) in [0.32, 0.64, 0.95].into_iter().enumerate() {
        let skew = [0.012, -0.015, 0.008][i];
        log([left, y + skew, HALF], [right, y - skew, HALF], 0.034);
    }
    for (y, skew) in [(FLOOR + 0.40, 0.014), (FLOOR + 0.78, -0.012)] {
        log([left, y + skew, HALF], [right, y - skew, HALF], 0.037);
    }
    // The front has its rail on one half, and the pole beside it.
    let post = MIDDLE - 0.02;
    log(
        [post, FLOOR - 0.10, -HALF],
        [post, FLOOR + 0.86, -HALF],
        0.040,
    );
    for y in [FLOOR + 0.40, FLOOR + 0.78] {
        log([left, y, -HALF], [post, y + 0.012, -HALF], 0.034);
    }
    // The ridge, and what carries it.
    log([MIDDLE, 3.02, -0.96], [MIDDLE, 3.03, 0.94], 0.050);
    for z in [-HALF, HALF] {
        log([MIDDLE, PLATE, z], [MIDDLE, 3.02, z], 0.042);
    }
    // The log in the ground the net is made fast to.
    log([2.02, 0.02, -0.72], [2.03, 0.02, 0.72], 0.085);
    it
}

/// The roof: five boards a side, lapped, no two sawn to one length.
fn roof() -> Drawing {
    let mut it = Drawing::new();
    let pitch = 0.60_f32;
    let (s, c) = pitch.sin_cos();
    for side in [-1.0, 1.0] {
        for i in 0..5 {
            let down = 0.10 + 0.205 * i as f32;
            let uneven = [0.03, -0.04, 0.0, 0.05, -0.02][(i + (side > 0.0) as usize * 2) % 5];
            let at = [
                uneven * 0.4,
                3.105 - down * s + 0.010 * (i % 2) as f32 + 0.004,
                side * down * c,
            ];
            let turn = quat_mul(quat_y(uneven * 0.25), quat_x(side * (pitch - 0.05)));
            it.block_turned(OAK, [1.94 + uneven, 0.024, 0.235], at, turn);
        }
    }
    it
}

/// The net from the floor's edge to its log: along, and across.
fn net() -> Drawing {
    let mut it = Drawing::new();
    let [top, foot] = [[MIDDLE + HALF + 0.10, FLOOR - 0.04], [2.00, 0.09]];
    // It hangs a little between the two.
    let at = |t: f32, z: f32| {
        let sag = 0.075 * (1.0 - (2.0 * t - 1.0).powi(2));
        [
            top[0] + (foot[0] - top[0]) * t - sag * 0.75,
            top[1] + (foot[1] - top[1]) * t - sag * 0.65,
            z,
        ]
    };
    let across = |i: usize| -0.57 + 0.228 * i as f32;
    let up: Vec<[f32; 4]> = (0..5)
        .map(|i| {
            let [x, y, _] = at(i as f32 / 4.0, 0.0);
            [x, y, 0.0, 0.0125]
        })
        .collect();
    let mut rope = Drawing::new();
    rope.cane(ROPE, &up);
    let mut row = Drawing::new();
    row.rod(ROPE, [0.0, 0.0, -0.60], [0.0, 0.0, 0.60], 0.0115, 0.0);
    for i in 0..6 {
        it.set(&rope, [0.0, 0.0, across(i)], id_quat());
        row.block(RED, [0.030, 0.040, 0.040], [0.0, 0.0, across(i)]);
    }
    for i in 1..6 {
        it.set(&row, at(i as f32 / 6.0, 0.0), quat_z(0.85));
    }
    it
}

/// The pole, bent back under the roof at its top.
fn pole() -> Drawing {
    let mut it = Drawing::new();
    let x = MIDDLE + 0.30;
    it.cane(
        STEEL,
        &[
            [x, -0.30, -1.16, 0.024],
            [x, 2.30, -1.16, 0.024],
            [x, 2.44, -1.10, 0.024],
            [x, 2.50, -0.96, 0.024],
            [x, 2.50, -0.58, 0.024],
        ],
    );
    it
}

/// A ship's wheel on the front rail.
fn wheel() -> Drawing {
    let mut it = Drawing::new();
    it.annulus(RED, [0.155, 0.030, 0.026], 12, 0.0);
    let mut spoke = Drawing::new();
    spoke.bar(RED, [0.0, 0.03, 0.0], [0.0, 0.215, 0.0], 0.018);
    it.dialled(&spoke, 6);
    it.coin(IRON, [0.036, 0.050], [0.0, 0.0, 0.0]);
    it.rod(IRON, [0.0, 0.0, 0.10], [0.0, 0.0, 0.0], 0.014, 0.0);
    it
}

/// Pennants along the front of the roof.
fn pennants() -> Drawing {
    let mut it = Drawing::new();
    let [from, to] = [MIDDLE - HALF - 0.02, MIDDLE + HALF + 0.02];
    let y = |x: f32| {
        let t = (x - MIDDLE) / (HALF + 0.02);
        PLATE + 0.02 - 0.10 * (1.0 - t * t)
    };
    let z = -0.905;
    let steps = 7;
    let at = |i: usize| from + (to - from) * i as f32 / steps as f32;
    let cord: Vec<[f32; 4]> = (0..=steps).map(|i| [at(i), y(at(i)), z, 0.006]).collect();
    it.cane(ROPE, &cord);
    for i in 0..steps {
        let (a, b) = (at(i) + 0.022, at(i + 1) - 0.022);
        let coat = if i % 2 == 0 { RED } else { YELLOW };
        let tip = [(a + b) / 2.0 + 0.012, (y(a) + y(b)) / 2.0 - 0.17];
        it.sheet(coat, &[[a, y(a)], tip, [b, y(b)]], z);
    }
    it
}

/// A hedgehog 22 cm long, its nose to the front.
fn hedgehog() -> (Vec<Generator>, Drawing) {
    let body = boss([0.075, 0.070, 0.100], [7, 12], [0.0, 0.062, 0.02], HEDGEHOG);
    let mut it = Drawing::new();
    let spikes = |n: usize, girth: f32, from: f32| {
        let mut ring = Drawing::new();
        for k in 0..n {
            let round = from * (1.0 - 2.0 * k as f32 / (n - 1) as f32);
            let at = [
                0.074 * girth * round.sin(),
                0.062 + 0.069 * girth * round.cos(),
                0.0,
            ];
            let turn = quat_mul(quat_z(-round), quat_x(0.75));
            let coat = if k % 3 == 1 { Coat::Trunk } else { HEDGEHOG };
            ring.stump(coat, [0.011, 0.042, 0.011], at, turn, 0.9);
        }
        ring
    };
    let wide = spikes(8, 0.97, 1.35);
    let narrow = spikes(6, 0.70, 1.20);
    for (i, along) in [-0.010, 0.022, 0.054].into_iter().enumerate() {
        it.set(&wide, [0.0, 0.0, along], quat_z(0.14 * (i % 2) as f32));
    }
    for along in [-0.040, 0.084] {
        it.set(&narrow, [0.0, 0.008, along], id_quat());
    }
    it.drum(
        Coat::Trunk,
        [0.037, 0.075],
        [0.0, 0.046, -0.095],
        quat_x(-FRAC_PI_2 - 0.15),
        0.72,
    );
    it.block(IRON, [0.014, 0.013, 0.014], [0.0, 0.041, -0.134]);
    for x in [-0.023, 0.023] {
        it.block(IRON, [0.008, 0.010, 0.010], [x, 0.063, -0.085]);
        it.block(Coat::Trunk, [0.018, 0.012, 0.026], [x * 1.5, 0.006, -0.045]);
    }
    (vec![body], it)
}

fn build_tree() -> Generator {
    let mut firm_parts = vec![firm(slab(
        [2.0 * HALF + 0.24, 0.045, 2.0 * HALF + 0.20],
        [MIDDLE, FLOOR - 0.0225, 0.0],
        OAK,
    ))];
    for [x, z] in corners() {
        firm_parts.push(firm(slab([0.06, 2.60, 0.06], [x, 1.10, z], Coat::Trunk)));
    }
    // A wall of boards below one half of the back rail.
    firm_parts.push(firm(slab(
        [2.0 * HALF - 0.16, 0.26, 0.022],
        [MIDDLE, FLOOR + 0.17, HALF],
        OAK,
    )));
    firm_parts.extend(bed());
    let (mut parts, lodger) = hedgehog();
    for part in &mut parts {
        let [x, y, z] = part.transform.translation.0;
        part.transform.translation.0 = [x + LODGING[0], y, z + LODGING[2]];
    }
    let mut drawn = Drawing::new();
    drawn
        .set(&timbers(), [0.0; 3], id_quat())
        .set(&trunks(), [0.0; 3], id_quat())
        .set(&slide(), [0.0; 3], id_quat())
        .set(&net(), [0.0; 3], id_quat())
        .set(&pole(), [0.0; 3], id_quat())
        .set(&roof(), [MIDDLE, 0.0, 0.0], quat_y(TAU / 4.0))
        .set(
            &wheel(),
            [MIDDLE - 0.33, FLOOR + 0.79, -HALF - 0.11],
            quat_z(0.2),
        )
        .set(&pennants(), [0.0; 3], id_quat())
        .set(&lodger, LODGING, id_quat());
    let mut all = built(firm_parts, &drawn);
    all.extend(parts);
    assemble(all)
}

/// Where the hedgehog looks out.
const LODGING: [f32; 3] = [0.10, 0.0, -0.42];
