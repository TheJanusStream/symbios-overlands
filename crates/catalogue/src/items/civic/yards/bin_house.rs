//! Bin house - a low shelter of oak slats for three wheeled bins, its roof a
//! bed of stonecrop and grass (#2162). The city's yards are full of them: who
//! looks down from a window sees a garden and not a lid.
//!
//! Blue for paper, yellow for tins, brown for what rots. In the brown one, its
//! lid on its head, sits a raccoon. The city has more of them than it can
//! count, and they know which lid is which.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::util::{
    assemble, boss, carried, cushion, firm, id_quat, quat_x, quat_y, quat_z, slab, tipped, turned,
};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{BLUE, Coat, MOSS, Wood, YELLOW, boards, paint};
use super::kit::{Drawing, built};

/// Half the shelter's width and depth, to the middle of its posts.
const HALF: f32 = 1.38;
const DEEP: f32 = 0.50;
/// The roof: the height of its middle, and its fall to the front.
const ROOF: f32 = 1.68;
const FALL: f32 = -0.20;
/// The slab's top, on which the bins stand, and their places.
const FLOOR: f32 = 0.04;
const BINS: [f32; 3] = [-0.86, 0.0, 0.86];
/// A bin's hinge: its height over the floor, and how far behind its middle.
const HINGE: [f32; 2] = [1.03, 0.35];

const OAK: Coat = boards(Wood::Oak, 0.09);
const BIN: Coat = paint([0.050, 0.056, 0.060]);
const BROWN: Coat = paint([0.240, 0.105, 0.040]);
const LEAF: Coat = paint([0.215, 0.330, 0.075]);
/// The slab, and by luck the very grey of a raccoon.
const GREY: Coat = Coat::Concrete;

pub struct YardBinHouse;

impl CatalogueEntry for YardBinHouse {
    fn slug(&self) -> &'static str {
        "yard_bin_house"
    }
    fn name(&self) -> &'static str {
        "Bin House"
    }
    fn description(&self) -> &'static str {
        "Three bins behind oak slats, under a roof of stonecrop - and a lodger."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.8,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The slats on the back and both sides, and the slab.
fn walls() -> Drawing {
    let mut it = Drawing::new();
    it.block(GREY, [2.84, 0.34, 1.10], [0.0, FLOOR - 0.17, 0.0]);
    let mut slats = Drawing::new();
    for i in 0..9 {
        slats.block(
            OAK,
            [1.0, 0.095, 0.024],
            [0.0, 0.15 + 0.145 * i as f32, 0.0],
        );
    }
    for side in [-1.0, 1.0] {
        it.set(
            &slats,
            [side * (HALF + 0.055), 0.0, 0.0],
            quat_y(side * FRAC_PI_2),
        );
    }
    for i in 0..10 {
        it.block(
            OAK,
            [2.0 * HALF + 0.13, 0.095, 0.024],
            [0.0, 0.15 + 0.145 * i as f32, DEEP + 0.055],
        );
    }
    it
}

/// A bin without its lid, its front to the front, its foot at the origin.
fn bin() -> Drawing {
    let mut it = Drawing::new();
    it.stump(BIN, [0.56, 0.93, 0.68], [0.0, 0.525, 0.0], quat_x(PI), 0.16);
    it.block(BIN, [0.60, 0.055, 0.73], [0.0, 0.985, 0.0]);
    // The comb the lorry takes it by, and two ribs down the front.
    it.block(BIN, [0.46, 0.085, 0.045], [0.0, 0.925, -0.345]);
    for side in [-1.0, 1.0] {
        it.bar(
            BIN,
            [side * 0.17, 0.90, -0.338],
            [side * 0.15, 0.12, -0.292],
            0.030,
        );
        it.drum(
            BIN,
            [0.10, 0.050],
            [side * 0.245, 0.10, 0.300],
            quat_z(FRAC_PI_2),
            0.0,
        );
    }
    it.rod(
        BIN,
        [-0.25, HINGE[0], HINGE[1] + 0.05],
        [0.25, HINGE[0], HINGE[1] + 0.05],
        0.016,
        0.0,
    );
    it
}

/// A lid, drawn round its hinge.
fn lid(coat: Coat) -> Drawing {
    let mut it = Drawing::new();
    it.block(coat, [0.62, 0.034, 0.74], [0.0, 0.0, -0.355]);
    it.stump(
        coat,
        [0.54, 0.045, 0.62],
        [0.0, 0.038, -0.355],
        id_quat(),
        0.14,
    );
    it.block(coat, [0.30, 0.050, 0.030], [0.0, -0.014, -0.735]);
    it
}

/// The roof's bed, drawn level: its boards, and what has settled on it.
fn roof() -> Drawing {
    let mut it = Drawing::new();
    for side in [-1.0, 1.0] {
        it.block(OAK, [3.00, 0.15, 0.032], [0.0, 0.045, side * 0.634]);
        let mut end = Drawing::new();
        end.block(OAK, [1.236, 0.15, 0.032], [0.0, 0.045, 0.0]);
        it.set(&end, [side * 1.484, 0.0, 0.0], quat_y(FRAC_PI_2));
    }
    // Stonecrop: a cushion of small fat leaves, with yellow stars over it.
    let mut leaves = Drawing::new();
    leaves.petal(
        LEAF,
        &[
            [0.0, 0.010, 0.022],
            [0.060, 0.045, 0.026],
            [0.115, 0.020, 0.0],
        ],
    );
    let mut crop = Drawing::new();
    crop.round(&leaves, 7, 0.0);
    let star: Vec<[f32; 2]> = (0..10)
        .map(|i| {
            let (s, c) = (PI * i as f32 / 5.0).sin_cos();
            let r = if i % 2 == 0 { 0.026 } else { 0.011 };
            [r * c, r * s]
        })
        .collect();
    let mut flower = Drawing::new();
    flower.sheet_turned(YELLOW, &star, [0.0; 3], quat_x(-FRAC_PI_2));
    for (x, y, z) in [
        (0.010, 0.052, 0.005),
        (0.066, 0.056, 0.026),
        (-0.052, 0.054, 0.046),
        (-0.030, 0.056, -0.062),
        (0.050, 0.050, -0.050),
    ] {
        crop.set(&flower, [x, y, z], quat_x(z * 3.0));
    }
    let mut blade = Drawing::new();
    blade.petal(
        LEAF,
        &[
            [0.0, 0.0, 0.007],
            [0.030, 0.130, 0.006],
            [0.105, 0.215, 0.0],
        ],
    );
    let mut tuft = Drawing::new();
    tuft.round(&blade, 7, 0.3);
    for (i, (x, z)) in [
        (-1.28, -0.38),
        (-1.02, -0.47),
        (-0.72, -0.30),
        (-0.40, -0.48),
        (-0.10, -0.36),
        (0.24, -0.47),
        (0.52, -0.26),
        (0.86, -0.46),
        (1.20, -0.34),
        (1.05, 0.10),
        (-0.95, 0.12),
        (0.05, 0.08),
        (-0.35, 0.30),
        (0.62, 0.34),
        (-1.20, 0.42),
        (-0.62, 0.16),
        (-0.02, 0.50),
        (0.36, 0.14),
        (0.90, 0.50),
        (1.34, 0.16),
        (0.74, 0.06),
        (-1.36, -0.14),
    ]
    .into_iter()
    .enumerate()
    {
        it.set(&crop, [x, 0.112, z], quat_y(i as f32 * 2.4));
    }
    for (i, (x, z)) in [
        (-1.33, 0.10),
        (-1.15, -0.20),
        (-0.55, -0.02),
        (-0.22, -0.52),
        (0.30, -0.16),
        (0.68, -0.50),
        (1.34, -0.05),
        (1.25, 0.38),
        (0.28, 0.44),
        (-0.70, 0.44),
        (-0.85, -0.10),
        (0.48, 0.20),
        (0.95, -0.18),
        (-0.12, 0.18),
    ]
    .into_iter()
    .enumerate()
    {
        it.set(&tuft, [x, 0.090, z], quat_y(i as f32 * 1.9));
    }
    it
}

/// The raccoon's round parts, and the rest of it drawn into `it`.
fn raccoon(at: [f32; 3], it: &mut Drawing) -> Vec<Generator> {
    let mut face = Drawing::new();
    for side in [-1.0_f32, 1.0] {
        face.stump(
            GREY,
            [0.062, 0.070, 0.024],
            [side * 0.082, 0.088, 0.010],
            quat_z(-side * 0.35),
            0.5,
        );
        // Both paws on the rim.
        face.stump(
            GREY,
            [0.046, 0.034, 0.070],
            [side * 0.145, -0.055, -0.115],
            id_quat(),
            0.3,
        );
        face.coin(YELLOW, [0.0125, 0.010], [side * 0.043, 0.020, -0.098]);
        face.coin(BIN, [0.0092, 0.010], [side * 0.043, 0.020, -0.1005]);
    }
    let turn = quat_y(0.25);
    it.set(&face, at, turn);
    let parts = vec![
        boss([0.122, 0.096, 0.095], [8, 14], [0.0; 3], GREY),
        boss([0.100, 0.034, 0.050], [6, 12], [0.0, 0.016, -0.055], BIN),
        boss([0.042, 0.036, 0.070], [6, 10], [0.0, -0.030, -0.095], GREY),
        boss([0.016, 0.013, 0.014], [5, 8], [0.0, -0.016, -0.162], BIN),
    ];
    carried(parts, at, turn, 1.0)
}

fn build_tree() -> Generator {
    let fall = quat_x(FALL);
    let mut firm_parts = vec![firm(tipped(
        slab([2.98, 0.045, 1.24], [0.0, ROOF, 0.0], OAK),
        fall,
    ))];
    for x in [-HALF, HALF] {
        for z in [-DEEP, DEEP] {
            let top = ROOF - z * FALL.tan() - 0.01;
            // Drawn lying and stood up, for its grain.
            let post = slab([top + 0.30, 0.085, 0.085], [x, (top - 0.30) / 2.0, z], OAK);
            firm_parts.push(firm(tipped(post, quat_z(FRAC_PI_2))));
        }
    }
    let mut drawn = walls();
    drawn.set(&roof(), [0.0, ROOF, 0.0], fall);
    for (x, coat, open) in [
        (BINS[0], BLUE, 0.0),
        (BINS[1], YELLOW, 0.0),
        (BINS[2], BROWN, 0.47),
    ] {
        // What stops a walker stands inside the bin.
        firm_parts.push(firm(slab([0.44, 0.80, 0.52], [x, 0.54, 0.0], BIN)));
        drawn.set(&bin(), [x, FLOOR, 0.0], id_quat());
        let hinge = [x, FLOOR + HINGE[0], HINGE[1]];
        drawn.set(&lid(coat), hinge, quat_x(open));
    }
    let lodger = raccoon([BINS[2] - 0.02, FLOOR + 1.084, -0.225], &mut drawn);
    let mut all = built(firm_parts, &drawn);
    all.extend(lodger);
    let bed = turned(fall, [0.0, 0.066, 0.0]);
    all.push(tipped(
        cushion(
            [1.465, 0.060, 0.615],
            [0.5, 0.22],
            [8, 24],
            [bed[0], ROOF + bed[1], bed[2]],
            MOSS,
        ),
        fall,
    ));
    assemble(all)
}
