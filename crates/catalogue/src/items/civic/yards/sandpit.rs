//! Sandpit - an oak kerb broad enough to sit on, raked sand, and a castle
//! whose builders have been called in to eat (#2162).
//!
//! The four sides of the kerb are one, turned: each runs from its corner and
//! butts on the next, so no joint needs a mitre. The children's things lie
//! where they were dropped: a bucket, a spade, three sand cakes on the kerb
//! and a wooden digger before its heap. Somebody's bare feet went to the
//! castle and not back.
//!
//! Its gate is guarded, by two acorns with a spear each.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::util::{
    assemble, boss, carried, cut_round, firm, id_quat, quat_mul, quat_x, quat_y, quat_z, slab,
    thrown,
};
use crate::making::wrought::arc;
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{BLUE, Coat, IRON, NEW_WOOD, RED, Wood, boards, paint};
use super::kit::{Drawing, built, on_four_sides, oval, seat_turned};

/// Half the kerb from side to side, and a plank's width.
const HALF: f32 = 1.30;
const PLANK: f32 = 0.145;
/// The top of the kerb and of the sand.
const TOP: f32 = 0.36;
const SAND: f32 = 0.14;
/// Where the castle stands.
const CASTLE: [f32; 3] = [0.34, SAND + 0.055, 0.28];

const OAK: Coat = boards(Wood::Oak, PLANK);
const LEAF: Coat = paint([0.80, 0.40, 0.035]);

pub struct YardSandpit;

impl CatalogueEntry for YardSandpit {
    fn slug(&self) -> &'static str {
        "yard_sandpit"
    }
    fn name(&self) -> &'static str {
        "Sandpit"
    }
    fn description(&self) -> &'static str {
        "Raked sand in an oak kerb to sit on, and a castle with a leaf for a flag."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.9,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The front of the kerb: a beam let into the ground, two planks on it.
fn side() -> Vec<Generator> {
    let long = 2.0 * (HALF - PLANK) - 0.02;
    let middle = -PLANK - 0.005;
    let mut parts = vec![firm(slab(
        [2.0 * (HALF - PLANK) - 0.004, 0.62, 0.15],
        [-0.077, 0.0, -HALF + PLANK],
        OAK,
    ))];
    for out in [0.5, 1.5] {
        parts.push(firm(slab(
            [long, 0.05, PLANK - 0.008],
            [middle, TOP - 0.025, -HALF + PLANK * out],
            OAK,
        )));
    }
    parts
}

/// The bolts that hold a side's planks.
fn bolts() -> Drawing {
    let mut all = Drawing::new();
    for x in [-1.23, 0.93] {
        for out in [0.5, 1.5] {
            let at = [x, TOP + 0.002, -HALF + PLANK * out];
            all.drum(IRON, [0.016, 0.012], at, id_quat(), 0.3);
        }
    }
    all
}

/// A tower as it comes out of a bucket, its battlements cut with a stick.
fn tower([radius, high]: [f32; 2], merlons: usize) -> Drawing {
    let mut it = Drawing::new();
    it.drum(
        Coat::DampSand,
        [radius, high],
        [0.0, high / 2.0, 0.0],
        id_quat(),
        0.18,
    );
    let top = radius * 0.82;
    let mut merlon = Drawing::new();
    merlon.stump(
        Coat::DampSand,
        [radius * 0.34, radius * 0.50, radius * 0.46],
        [top * 0.76, high + radius * 0.20, 0.0],
        id_quat(),
        0.25,
    );
    it.round(&merlon, merlons, 0.3);
    it
}

/// An acorn with matchsticks for arms and legs, 8 cm high, and its spear.
fn guard() -> Drawing {
    let mut it = Drawing::new();
    let up = id_quat();
    it.drum(NEW_WOOD, [0.014, 0.026], [0.0, 0.040, 0.0], up, 0.15)
        .drum(NEW_WOOD, [0.014, 0.008], [0.0, 0.023, 0.0], quat_x(PI), 0.5)
        .drum(NEW_WOOD, [0.011, 0.016], [0.0, 0.062, 0.0], up, 0.1)
        .drum(OAK, [0.015, 0.009], [0.0, 0.072, 0.0], up, 0.5)
        .bar(NEW_WOOD, [-0.006, 0.0, 0.0], [-0.006, 0.024, 0.0], 0.004)
        .bar(NEW_WOOD, [0.006, 0.0, 0.0], [0.006, 0.024, 0.0], 0.004)
        .bar(NEW_WOOD, [0.010, 0.046, 0.0], [0.028, 0.040, -0.008], 0.004)
        .bar(
            NEW_WOOD,
            [-0.010, 0.046, 0.0],
            [-0.024, 0.034, -0.004],
            0.004,
        )
        .bar(OAK, [0.028, 0.0, -0.008], [0.028, 0.105, -0.008], 0.004);
    for x in [-0.004, 0.004] {
        it.block(IRON, [0.003, 0.003, 0.003], [x, 0.063, -0.0112]);
    }
    it
}

/// The castle, drawn with its gate to the front.
fn castle() -> Drawing {
    const OUT: f32 = 0.25;
    let mut it = Drawing::new();
    for (i, [x, z]) in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .into_iter()
        .enumerate()
    {
        // One of them has slumped a little in the sun.
        let (high, lean) = if i == 2 { (0.15, 0.10) } else { (0.20, 0.0) };
        it.set(
            &tower([0.085, high], 5),
            [x * OUT, -0.01, z * OUT],
            quat_mul(quat_y(i as f32), quat_x(lean)),
        );
    }
    // The walls, patted flat, with a tooth here and there.
    for side in 0..4 {
        let mut wall = Drawing::new();
        wall.stump(
            Coat::DampSand,
            [2.0 * OUT, 0.13, 0.075],
            [0.0, 0.055, -OUT],
            id_quat(),
            0.12,
        );
        for x in [-0.10, 0.0, 0.10] {
            wall.block(
                Coat::DampSand,
                [0.045, 0.04, 0.034],
                [x + 0.01 * side as f32, 0.134, -OUT],
            );
        }
        it.set(&wall, [0.0; 3], quat_y(side as f32 * FRAC_PI_2));
    }
    // The keep: three buckets on each other, each smaller, and a roof that
    // ran out of somebody's fist.
    let keep = [0.02, 0.0, 0.05];
    it.set(&tower([0.145, 0.24], 7), keep, id_quat());
    it.set(
        &tower([0.088, 0.15], 5),
        [keep[0], 0.24, keep[2]],
        quat_y(0.4),
    );
    it.drum(
        Coat::DampSand,
        [0.062, 0.13],
        [keep[0], 0.24 + 0.15 + 0.065, keep[2]],
        id_quat(),
        0.9,
    );
    // Windows pressed in with a finger, and the gate.
    for [x, y, half] in [
        [-0.05, 0.16, 0.014],
        [0.07, 0.17, 0.014],
        [0.02, 0.33, 0.012],
    ] {
        let front = if y > 0.24 { -0.032 } else { -0.084 };
        let hole = oval([x, y], [half, half * 1.6], 7);
        it.sheet(IRON, &hole, front);
    }
    let mut gate = arc([0.0, 0.065], 0.032, [0.0, PI], 6);
    gate.extend([[-0.032, 0.0], [0.032, 0.0]]);
    it.sheet(IRON, &gate, -OUT - 0.041);
    // A lolly's stick for a drawbridge, and a feather of a twig with the
    // flag: an autumn leaf.
    it.block_turned(
        NEW_WOOD,
        [0.050, 0.005, 0.15],
        [0.0, 0.0, -OUT - 0.105],
        quat_x(-0.10),
    );
    let mast = [keep[0], 0.50, keep[2]];
    it.rod(NEW_WOOD, mast, [mast[0] + 0.012, 0.76, mast[2]], 0.004, 0.2);
    it.set(&leaf(), [mast[0] + 0.010, 0.70, mast[2]], quat_z(-1.25));
    for (x, turn) in [(-0.058, 0.3), (0.062, -0.4)] {
        it.set(&guard(), [x, 0.0, -OUT - 0.075], quat_y(turn));
    }
    it
}

/// A maple's leaf 13 cm long, its stalk at the origin.
fn leaf() -> Drawing {
    let half = [
        [0.006, 0.000],
        [0.030, -0.012],
        [0.026, 0.012],
        [0.062, 0.020],
        [0.046, 0.042],
        [0.064, 0.070],
        [0.026, 0.066],
        [0.022, 0.092],
        [0.0, 0.130],
    ];
    let mut outline: Vec<[f32; 2]> = half.to_vec();
    outline.extend(half[..8].iter().rev().map(|[x, y]| [-x, *y]));
    let mut it = Drawing::new();
    it.sheet(LEAF, &outline, 0.0);
    it
}

/// The bucket, full of sand, and its handle, which has fallen to one side.
const BUCKET: [f32; 3] = [-0.16, SAND - 0.01, -0.62];

fn bucket() -> [Generator; 2] {
    let pail = cut_round(
        &[
            (0.0, 0.0),
            (0.072, 0.0),
            (0.075, 0.010),
            (0.097, 0.158),
            (0.106, 0.162),
            (0.104, 0.174),
            (0.094, 0.172),
            (0.091, 0.150),
        ],
        16,
        BUCKET,
        RED,
    );
    let [x, y, z] = BUCKET;
    let heap = boss(
        [0.092, 0.040, 0.092],
        [5, 14],
        [x, y + 0.160, z],
        Coat::DampSand,
    );
    [pail, heap]
}

fn handle() -> Drawing {
    let mut it = Drawing::new();
    let bow: Vec<[f32; 4]> = (0..8)
        .map(|i| {
            let (s, c) = (PI * i as f32 / 7.0).sin_cos();
            [0.106 * c, 0.164 - 0.035 * s, -0.106 * s - 0.004, 0.0045]
        })
        .collect();
    it.cane(IRON, &bow);
    it
}

/// A spade, its edge at the origin.
fn spade() -> Drawing {
    let mut it = Drawing::new();
    let blade = [
        [0.0, -0.09],
        [0.034, -0.065],
        [0.048, -0.02],
        [0.048, 0.075],
        [-0.048, 0.075],
        [-0.048, -0.02],
        [-0.034, -0.065],
    ];
    it.sheet(BLUE, &blade, -0.004);
    it.block(BLUE, [0.100, 0.012, 0.016], [0.0, 0.076, -0.003]);
    for x in [-0.050, 0.050] {
        it.block(BLUE, [0.006, 0.098, 0.014], [x, 0.030, -0.006]);
    }
    it.rod(NEW_WOOD, [0.0, 0.05, 0.0], [0.0, 0.36, 0.0], 0.011, 0.0);
    it.rod(BLUE, [-0.045, 0.37, 0.0], [0.045, 0.37, 0.0], 0.013, 0.0);
    it
}

/// A digger from a joiner's offcuts, half a metre long, looking along +X.
fn digger() -> Drawing {
    let mut it = Drawing::new();
    for x in [-0.085, 0.085] {
        for z in [-0.085, 0.085] {
            it.coin(BLUE, [0.050, 0.032], [x, 0.050, z]);
            it.coin(NEW_WOOD, [0.014, 0.042], [x, 0.050, z]);
        }
    }
    it.block(NEW_WOOD, [0.26, 0.045, 0.125], [0.0, 0.082, 0.0]);
    it.drum(OAK, [0.050, 0.02], [0.0, 0.114, 0.0], id_quat(), 0.0);
    // The house: a block with a window in each side, and its roof.
    it.block(NEW_WOOD, [0.17, 0.035, 0.130], [-0.025, 0.140, 0.0]);
    it.block(NEW_WOOD, [0.095, 0.085, 0.105], [-0.045, 0.198, 0.0]);
    it.block(IRON, [0.055, 0.045, 0.110], [-0.040, 0.205, 0.0]);
    it.block(IRON, [0.099, 0.045, 0.070], [-0.045, 0.205, 0.0]);
    it.block(RED, [0.120, 0.014, 0.130], [-0.045, 0.247, 0.0]);
    it.drum(RED, [0.010, 0.05], [-0.085, 0.272, 0.030], id_quat(), 0.0);
    // The arm, up, over and down, and the scoop with its teeth.
    let arm = [
        [0.045, 0.150],
        [0.150, 0.290],
        [0.255, 0.215],
        [0.262, 0.125],
    ];
    it.strap(RED, &arm, [0.030, 0.024], 0.030, 0.0);
    for [x, y] in &arm[1..3] {
        it.coin(IRON, [0.010, 0.040], [*x, *y, 0.0]);
    }
    it.stump(
        IRON,
        [0.070, 0.060, 0.090],
        [0.240, 0.095, 0.0],
        quat_z(PI + 0.35),
        0.3,
    );
    for z in [-0.032, 0.0, 0.032] {
        it.block_turned(IRON, [0.034, 0.008, 0.014], [0.205, 0.070, z], quat_z(0.45));
    }
    it
}

/// Bare feet, one after the other, from the kerb to the castle's gate.
fn footprints() -> Drawing {
    let level = quat_x(-FRAC_PI_2);
    let mut it = Drawing::new();
    for i in 0..5 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let t = i as f32 / 4.0;
        let turn = 0.28 - 0.5 * t;
        let mut foot = Drawing::new();
        let sole = [
            [0.016, -0.060],
            [0.021, -0.030],
            [0.017, 0.0],
            [0.028, 0.035],
            [0.020, 0.058],
            [-0.022, 0.058],
            [-0.026, 0.030],
            [-0.018, -0.005],
            [-0.018, -0.045],
            [-0.006, -0.066],
        ];
        foot.sheet(Coat::DampSand, &sole, 0.0);
        for toe in 0..3 {
            let x = (toe as f32 - 1.0) * 0.016;
            let round = oval([x, 0.072 - 0.004 * toe as f32], [0.007, 0.009], 5);
            foot.sheet(Coat::DampSand, &round, 0.0);
        }
        it.set(
            &foot,
            [
                0.02 + 0.22 * t + side * 0.045,
                SAND + 0.005,
                -0.86 + 0.66 * t,
            ],
            quat_mul(quat_y(-turn), level),
        );
    }
    it
}

fn build_tree() -> Generator {
    let mut firm_parts = on_four_sides(&side());
    let inside = 2.0 * (HALF - PLANK) - 0.1;
    firm_parts.push(firm(slab(
        [inside, 0.44, inside],
        [0.0, SAND - 0.22, 0.0],
        Coat::RakedSand,
    )));
    let mut drawn = Drawing::new();
    for side in 0..4 {
        drawn.set(&bolts(), [0.0; 3], quat_y(side as f32 * FRAC_PI_2));
    }
    drawn
        .set(&castle(), CASTLE, quat_y(0.12))
        .set(&footprints(), [0.0; 3], id_quat())
        .set(&handle(), BUCKET, quat_y(0.7))
        .set(
            &spade(),
            [-0.46, SAND - 0.015, -0.50],
            quat_mul(quat_y(0.5), quat_mul(quat_z(-0.12), quat_x(0.22))),
        )
        .set(&digger(), [-0.66, SAND - 0.004, 0.34], quat_y(-0.45));
    // Three cakes on the kerb, for sale.
    for (i, x) in [0.66, 0.80, 0.93].into_iter().enumerate() {
        let high = [0.055, 0.060, 0.038][i];
        drawn.drum(
            Coat::DampSand,
            [0.046, high],
            [x, TOP + high / 2.0, -HALF + PLANK + 0.02 * i as f32],
            id_quat(),
            0.25,
        );
    }
    let mut parts = built(firm_parts, &drawn);
    parts.extend(bucket());
    // The castle's hill and the digger's heap.
    let [x, _, z] = CASTLE;
    parts.push(thrown(
        &[(0.66, -0.014), (0.47, 0.040), (0.36, 0.060), (0.0, 0.060)],
        20,
        [x, SAND, z],
        Coat::RakedSand,
    ));
    parts.extend(carried(
        vec![boss([0.21, 0.13, 0.17], [6, 12], [0.0; 3], Coat::DampSand)],
        [-0.36, SAND - 0.01, 0.60],
        quat_y(0.3),
        1.0,
    ));
    for side in 0..4 {
        let turn = TAU * side as f32 / 4.0;
        let out = HALF - PLANK;
        let at = [-out * turn.sin(), TOP, -out * turn.cos()];
        parts.push(seat_turned(at, 2, turn));
    }
    assemble(parts)
}
