//! Vegetable plot - four rows in a frame of boards: lettuces, cabbages, leeks
//! and runner beans (#2162). A hat on a stick is all the scarecrow there is,
//! and a can stands ready.
//!
//! The hat frightens nobody: behind the cabbages sits a rabbit with a leaf
//! in its mouth, and in the row before it one lettuce is missing.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::solarpunk::plants::{Garden, Plant};
use crate::items::util::{assemble, boss, carried, id_quat, quat_mul, quat_x, quat_y, quat_z};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, STEEL, WICKER, Wood, boards, paint};
use super::kit::Drawing;

/// Half the plot, and how deep its frame goes: a big flat piece on a
/// slope.
const HALF: [f32; 2] = [2.0, 1.25];
const DOWN: f32 = 0.80;
/// The earth's top between the rows, and on them.
const EARTH: f32 = 0.085;
const ROW: f32 = 0.155;
/// The rows from the front: lettuces, cabbages, leeks, beans.
const ROWS: [f32; 4] = [-0.90, -0.30, 0.32, 0.90];

const BOARD: Coat = boards(Wood::Grey, 0.22);
const GREENS: Coat = paint([0.265, 0.470, 0.190]);
const LETTUCE: Coat = paint([0.420, 0.640, 0.110]);
/// One coat with the white a garden's stems are tinted from.
const WHITE: Coat = paint([1.0; 3]);

pub struct YardVegetables;

impl CatalogueEntry for YardVegetables {
    fn slug(&self) -> &'static str {
        "yard_vegetables"
    }
    fn name(&self) -> &'static str {
        "Vegetable Plot"
    }
    fn description(&self) -> &'static str {
        "Lettuces, cabbages, leeks and beans in rows, under the eye of a hat."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.45,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The frame, the earth and its four rows.
fn bed() -> Drawing {
    let mut it = Drawing::new();
    let high = 0.16 + DOWN;
    for side in [-1.0, 1.0] {
        it.block(
            BOARD,
            [2.0 * HALF[0], high, 0.040],
            [0.0, 0.16 - high / 2.0, side * (HALF[1] - 0.020)],
        );
        let mut end = Drawing::new();
        end.block(BOARD, [2.0 * HALF[1] - 0.084, high, 0.040], [0.0; 3]);
        it.set(
            &end,
            [side * (HALF[0] - 0.020), 0.157 - high / 2.0, 0.0],
            quat_y(FRAC_PI_2),
        );
    }
    let deep = EARTH + DOWN - 0.05;
    it.block(
        Coat::Earth,
        [2.0 * HALF[0] - 0.06, deep, 2.0 * HALF[1] - 0.06],
        [0.0, EARTH - deep / 2.0, 0.0],
    );
    for z in ROWS {
        it.stump(
            Coat::Earth,
            [3.82, 0.12, 0.44],
            [0.0, ROW - 0.06, z],
            id_quat(),
            0.20,
        );
    }
    it
}

/// A cabbage, 0.44 m across: three rings of leaves, each more closed.
fn cabbage() -> Drawing {
    let mut it = Drawing::new();
    let rings: [(&[[f32; 3]], usize, f32); 3] = [
        (
            &[
                [0.03, 0.0, 0.035],
                [0.130, 0.060, 0.105],
                [0.235, 0.095, 0.055],
            ],
            6,
            0.0,
        ),
        (
            &[
                [0.03, 0.01, 0.040],
                [0.105, 0.075, 0.085],
                [0.135, 0.165, 0.075],
                [0.125, 0.205, 0.030],
            ],
            5,
            0.5,
        ),
        (
            &[
                [0.098, 0.090, 0.066],
                [0.068, 0.180, 0.050],
                [-0.010, 0.212, 0.020],
            ],
            5,
            0.2,
        ),
    ];
    for (run, n, from) in rings {
        let mut leaf = Drawing::new();
        leaf.petal(GREENS, run);
        it.round(&leaf, n, from);
    }
    it
}

/// A lettuce, 0.32 m across, its leaves curled over at the tips.
fn lettuce() -> Drawing {
    let mut it = Drawing::new();
    let rings: [(&[[f32; 3]], usize, f32); 2] = [
        (
            &[
                [0.01, 0.0, 0.030],
                [0.105, 0.058, 0.074],
                [0.165, 0.030, 0.040],
            ],
            7,
            0.0,
        ),
        (
            &[
                [0.01, 0.01, 0.030],
                [0.066, 0.115, 0.056],
                [0.110, 0.150, 0.024],
            ],
            6,
            0.4,
        ),
    ];
    for (run, n, from) in rings {
        let mut leaf = Drawing::new();
        leaf.petal(LETTUCE, run);
        it.round(&leaf, n, from);
    }
    // Its heart.
    it.stump(
        LETTUCE,
        [0.10, 0.12, 0.10],
        [0.0, 0.065, 0.0],
        id_quat(),
        0.4,
    );
    it
}

/// A leek: its white shank and a fan of leaves.
fn leek() -> Drawing {
    let mut it = Drawing::new();
    it.block(WHITE, [0.036, 0.100, 0.036], [0.0, 0.035, 0.0]);
    let mut leaf = Drawing::new();
    leaf.petal(
        GREENS,
        &[
            [0.004, 0.06, 0.016],
            [0.050, 0.240, 0.020],
            [0.135, 0.345, 0.014],
            [0.215, 0.300, 0.0],
        ],
    );
    let mut upright = Drawing::new();
    upright.petal(
        GREENS,
        &[
            [0.0, 0.06, 0.016],
            [0.020, 0.290, 0.017],
            [0.060, 0.430, 0.0],
        ],
    );
    for side in [0.0, PI] {
        it.set(&leaf, [0.0; 3], quat_y(side + 0.15));
        it.set(&upright, [0.0; 3], quat_y(side - 0.25));
    }
    it
}

/// The hat on its stick, the foot of the stick at the origin.
fn hat() -> Drawing {
    let mut it = Drawing::new();
    it.rod(BOARD, [0.0, -0.25, 0.0], [0.03, 1.34, 0.0], 0.020, 0.15);
    it.rod(BOARD, [-0.36, 1.00, 0.0], [0.40, 1.05, 0.0], 0.016, 0.1);
    let mut straw = Drawing::new();
    straw.drum(WICKER, [0.250, 0.016], [0.0; 3], id_quat(), 0.10);
    straw.drum(WICKER, [0.135, 0.130], [0.0, 0.065, 0.0], id_quat(), 0.22);
    straw.drum(BOARD, [0.137, 0.030], [0.0, 0.022, 0.0], id_quat(), 0.03);
    // Straws that have come loose at the brim.
    for i in 0..5 {
        let (s, c) = (TAU * i as f32 / 5.0 + 0.4).sin_cos();
        straw.bar(
            WICKER,
            [0.225 * c, 0.0, 0.225 * s],
            [0.300 * c, -0.022, 0.290 * s],
            0.006,
        );
    }
    it.set(
        &straw,
        [0.03, 1.300, 0.0],
        quat_mul(quat_z(0.16), quat_x(-0.20)),
    );
    it
}

/// The can, its spout to +X.
fn can() -> Drawing {
    let mut it = Drawing::new();
    it.drum(STEEL, [0.110, 0.230], [0.0, 0.115, 0.0], id_quat(), 0.08);
    it.drum(STEEL, [0.114, 0.016], [0.0, 0.030, 0.0], id_quat(), 0.0);
    it.rod(STEEL, [0.085, 0.060, 0.0], [0.300, 0.275, 0.0], 0.022, 0.35);
    it.rod(STEEL, [0.320, 0.295, 0.0], [0.290, 0.265, 0.0], 0.048, 0.65);
    it.cane(
        STEEL,
        &[
            [0.070, 0.215, 0.0, 0.010],
            [0.010, 0.330, 0.0, 0.010],
            [-0.130, 0.290, 0.0, 0.010],
            [-0.108, 0.090, 0.0, 0.010],
        ],
    );
    it
}

/// The rabbit, sitting, its head to the front; what is flat of it goes into
/// `it`.
fn rabbit(at: [f32; 3], turn: f32, it: &mut Drawing) -> Vec<Generator> {
    let turn = quat_y(turn);
    let mut flat = Drawing::new();
    for side in [-1.0_f32, 1.0] {
        flat.stump(
            WICKER,
            [0.046, 0.150, 0.020],
            [side * 0.032, 0.335, -0.075],
            quat_mul(quat_z(-side * 0.16), quat_x(0.14)),
            0.45,
        );
        flat.drum(
            Coat::Earth,
            [0.0115, 0.014],
            [side * 0.050, 0.240, -0.140],
            quat_z(FRAC_PI_2),
            0.0,
        );
        // Its forepaws.
        flat.bar(
            WICKER,
            [side * 0.035, 0.120, -0.090],
            [side * 0.032, 0.006, -0.125],
            0.030,
        );
    }
    flat.drum(WHITE, [0.032, 0.050], [0.0, 0.065, 0.150], quat_x(1.0), 0.3);
    flat.drum(
        Coat::Earth,
        [0.010, 0.012],
        [0.0, 0.222, -0.190],
        quat_x(FRAC_PI_2),
        0.0,
    );
    let mut leaf = Drawing::new();
    leaf.petal(
        GREENS,
        &[
            [0.0, 0.0, 0.012],
            [0.060, 0.012, 0.036],
            [0.120, -0.020, 0.008],
        ],
    );
    flat.set(&leaf, [0.0, 0.196, -0.170], quat_y(FRAC_PI_2 - 0.25));
    it.set(&flat, at, turn);
    let parts = vec![
        boss([0.088, 0.098, 0.135], [7, 10], [0.0, 0.092, 0.025], WICKER),
        boss([0.054, 0.052, 0.072], [7, 10], [0.0, 0.225, -0.118], WICKER),
    ];
    carried(parts, at, turn, 1.0)
}

fn build_tree() -> Generator {
    let mut drawn = bed();
    for i in 0..5 {
        let x = -1.52 + 0.64 * i as f32;
        drawn.set(
            &cabbage(),
            [x, ROW - 0.010, ROWS[1]],
            quat_y(i as f32 * 1.3),
        );
    }
    for i in 0..8 {
        let x = -1.52 + 0.43 * i as f32;
        drawn.set(
            &leek(),
            [x, ROW, ROWS[2]],
            quat_y(FRAC_PI_2 + 0.3 * (i % 3) as f32),
        );
    }
    drawn.set(&hat(), [-1.30, EARTH, 0.02], quat_y(0.3)).set(
        &can(),
        [1.60, EARTH, -0.60],
        quat_y(2.5),
    );
    // The beans' top rail, on a pole at each end.
    for x in [-1.72, 1.72] {
        let z = ROWS[3] + 0.010;
        drawn.rod(BOARD, [x, -0.25, z], [x, 1.74, z], 0.017, 0.1);
    }
    drawn.rod(
        BOARD,
        [-1.72, 1.69, ROWS[3] + 0.028],
        [1.72, 1.71, ROWS[3] + 0.028],
        0.014,
        0.1,
    );
    let thief = rabbit([0.62, EARTH, 0.03], 0.35, &mut drawn);
    let mut garden = Garden::new(21).sides(3);
    for i in 0..3 {
        let x = -1.40 + 1.40 * i as f32;
        garden = garden.with(Plant::Bean(1.60), [x, ROW - 0.02, ROWS[3]], 53.0 * i as f32);
    }
    // The fourth lettuce is gone.
    for i in [0, 1, 2, 4, 5] {
        let x = -1.50 + 0.57 * i as f32;
        drawn.set(&lettuce(), [x, ROW - 0.01, ROWS[0]], quat_y(0.9 * i as f32));
    }
    let mut all = vec![drawn.here()];
    all.extend(thief);
    all.push(garden.grown());
    assemble(all)
}
