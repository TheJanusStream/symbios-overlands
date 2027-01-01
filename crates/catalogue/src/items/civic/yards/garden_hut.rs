//! Garden hut - what stands on every allotment along the railway: one room
//! of painted boards, a porch with a bench, a butt under the gutter (#2162).
//! Sunflowers on one side, runner beans on the other.
//!
//! On the rim of the butt somebody small and bearded is fishing. Every
//! colony has him; here he was given a hat from the same pot as the walls.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::solarpunk::plants::{Garden, Plant};
use crate::items::util::{
    assemble, drum, firm, id_quat, quat_mul, quat_x, quat_y, quat_z, seat, slab, tipped,
};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, NEW_BOARDS, SHEET, paint};
use super::kit::{Drawing, built};

/// The room: half its width, its front and back, and where its walls end.
const HALF: f32 = 1.25;
const FRONT: f32 = -0.10;
const BACK: f32 = 1.05;
const EAVES: f32 = 1.98;
/// The porch's posts, and its floor.
const PORCH: f32 = -1.10;
const FLOOR: f32 = 0.12;
/// The roof's pitch.
const PITCH: f32 = 0.42;
/// The water butt: its place, its radius and its height.
const BUTT: [f32; 2] = [1.64, 0.50];
const ROUND: f32 = 0.27;
const BRIM: f32 = 0.88;

const WALL: Coat = Coat::Painted;
/// The very white the garden's stems are tinted from: one coat for both.
const TRIM: Coat = paint([1.0; 3]);
/// Dark green plastic, and a window's glass with the dark room behind it.
const DEEP: Coat = paint([0.022, 0.092, 0.062]);

pub struct YardGardenHut;

impl CatalogueEntry for YardGardenHut {
    fn slug(&self) -> &'static str {
        "yard_garden_hut"
    }
    fn name(&self) -> &'static str {
        "Garden Hut"
    }
    fn description(&self) -> &'static str {
        "An allotment's hut with a bench on its porch, beans, sunflowers and a fisher."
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

/// The ridge's height.
fn ridge() -> f32 {
    EAVES + HALF * PITCH.tan()
}

/// Gables, barge boards, beam, rails and gutter.
fn house() -> Drawing {
    let mut it = Drawing::new();
    let mut gable = Drawing::new();
    gable.sheet(
        WALL,
        &[[-HALF, EAVES - 0.02], [HALF, EAVES - 0.02], [0.0, ridge()]],
        0.0,
    );
    for z in [PORCH, FRONT - 0.004, BACK + 0.004] {
        it.set(&gable, [0.0, 0.0, z], id_quat());
    }
    // A heart is sawn into the front one.
    let heart: Vec<[f32; 2]> = [
        [0.0, -0.085],
        [0.085, 0.010],
        [0.078, 0.058],
        [0.040, 0.070],
        [0.0, 0.035],
        [-0.040, 0.070],
        [-0.078, 0.058],
        [-0.085, 0.010],
    ]
    .to_vec();
    it.sheet_turned(DEEP, &heart, [0.0, EAVES + 0.24, PORCH - 0.005], id_quat());
    // Barge boards, front and back.
    let out = 1.50;
    let low = ridge() - out * PITCH.tan() - 0.030;
    for side in [-1.0, 1.0] {
        for z in [-1.225, 1.185] {
            let z = z + side * 0.002;
            it.bar(
                TRIM,
                [-side * 0.02, ridge() - 0.020, z],
                [side * out, low, z],
                0.085,
            );
        }
        // The porch's rail on this side.
        let x = side * HALF;
        let mut rail = Drawing::new();
        for y in [0.35, 0.88] {
            rail.block(TRIM, [0.93, 0.055, 0.035], [0.0, y, 0.0]);
        }
        for i in 0..5 {
            rail.block(
                TRIM,
                [0.045, 0.50, 0.022],
                [0.172 * (i as f32 - 2.0), 0.615, 0.0],
            );
        }
        it.set(
            &rail,
            [x, FLOOR - 0.06, (PORCH + FRONT) / 2.0],
            quat_y(FRAC_PI_2),
        );
        // The room's corners.
        for z in [FRONT, BACK] {
            it.block(
                TRIM,
                [0.085, EAVES - 0.13, 0.085],
                [x, (EAVES + 0.11) / 2.0, z],
            );
        }
    }
    it.block(
        TRIM,
        [2.0 * HALF + 0.10, 0.090, 0.075],
        [0.0, EAVES - 0.05, PORCH],
    );
    it
}

/// The door and the windows, all drawn on a wall at z = 0 that looks to the
/// front.
fn openings() -> Drawing {
    let mut it = Drawing::new();
    // The door, ledged and braced.
    let (x, foot, high) = (-0.62, FLOOR, 1.72);
    it.block(
        TRIM,
        [0.90, high + 0.07, 0.030],
        [x, foot + high / 2.0 + 0.03, FRONT - 0.012],
    );
    let mut leaf = Drawing::new();
    leaf.block(NEW_BOARDS, [high, 0.76, 0.030], [0.0; 3]);
    it.set(
        &leaf,
        [x, foot + high / 2.0, FRONT - 0.020],
        quat_z(FRAC_PI_2),
    );
    let face = FRONT - 0.041;
    for y in [0.32, 1.36] {
        it.block(TRIM, [0.70, 0.085, 0.018], [x, foot + y, face]);
    }
    it.bar(
        TRIM,
        [x - 0.28, foot + 0.35, face + 0.030],
        [x + 0.28, foot + 1.33, face + 0.030],
        0.070,
    );
    it.block(
        DEEP,
        [0.026, 0.110, 0.040],
        [x + 0.315, foot + 0.86, face - 0.010],
    );
    // A window with its curtains drawn aside.
    let mut window = Drawing::new();
    window.block(TRIM, [0.90, 0.74, 0.030], [0.0; 3]);
    window.block(DEEP, [0.78, 0.62, 0.030], [0.0, 0.0, -0.006]);
    for side in [-1.0_f32, 1.0] {
        window.sheet(
            TRIM,
            &[
                [side * 0.385, 0.305],
                [side * 0.030, 0.305],
                [side * 0.240, 0.040],
                [side * 0.300, -0.300],
                [side * 0.385, -0.300],
            ],
            -0.0225,
        );
    }
    window.block(TRIM, [0.034, 0.64, 0.020], [0.0, 0.0, -0.022]);
    window.block(TRIM, [0.80, 0.030, 0.018], [0.0, 0.06, -0.022]);
    window.block(TRIM, [0.98, 0.040, 0.090], [0.0, -0.385, -0.030]);
    it.set(&window, [0.58, 1.42, FRONT - 0.012], id_quat());
    it.set(&window, [0.0, 1.35, BACK + 0.012], quat_y(PI));
    it
}

/// The bench under the window.
fn bench() -> Drawing {
    let mut it = Drawing::new();
    for z in [-0.085, 0.085] {
        it.block(NEW_BOARDS, [1.16, 0.036, 0.155], [0.0, 0.432, z]);
    }
    for side in [-1.0, 1.0] {
        it.block(TRIM, [0.050, 0.415, 0.290], [side * 0.46, 0.2075, 0.0]);
    }
    it.block(TRIM, [0.87, 0.070, 0.028], [0.0, 0.30, 0.0]);
    it
}

/// The gutter with its pipe into the butt, and the butt's hoops and water.
fn butt() -> Drawing {
    let mut it = Drawing::new();
    let [x, z] = BUTT;
    let (gx, gy) = (1.545, ridge() - 1.50 * PITCH.tan() - 0.050);
    it.rod(TRIM, [gx, gy + 0.012, -1.20], [gx, gy, 1.16], 0.042, 0.0);
    it.cane(
        TRIM,
        &[
            [gx, gy, z, 0.030],
            [gx, gy - 0.16, z, 0.030],
            [x, gy - 0.34, z, 0.030],
            [x, BRIM + 0.17, z, 0.030],
        ],
    );
    for y in [0.22, 0.60] {
        it.drum(DEEP, [ROUND + 0.016, 0.050], [x, y, z], id_quat(), 0.0);
    }
    it.drum(
        DEEP,
        [ROUND + 0.022, 0.045],
        [x, BRIM - 0.02, z],
        id_quat(),
        0.0,
    );
    it.drum(
        DEEP,
        [ROUND - 0.025, 0.010],
        [x, BRIM + 0.001, z],
        id_quat(),
        0.0,
    );
    it.rod(TRIM, [x, 0.20, z - 0.26], [x, 0.20, z - 0.36], 0.018, 0.0);
    it
}

/// The fisher, his seat at the origin, looking to the front.
fn fisher() -> Drawing {
    let mut it = Drawing::new();
    it.stump(
        DEEP,
        [0.115, 0.125, 0.090],
        [0.0, 0.060, 0.0],
        id_quat(),
        0.30,
    );
    it.drum(
        NEW_BOARDS,
        [0.040, 0.060],
        [0.0, 0.150, -0.006],
        id_quat(),
        0.1,
    );
    it.stump(
        TRIM,
        [0.080, 0.105, 0.036],
        [0.0, 0.100, -0.046],
        quat_mul(quat_x(-0.10), quat_z(PI)),
        0.75,
    );
    it.drum(
        NEW_BOARDS,
        [0.011, 0.020],
        [0.0, 0.156, -0.050],
        id_quat(),
        0.3,
    );
    it.drum(
        WALL,
        [0.054, 0.155],
        [0.0, 0.245, 0.004],
        quat_x(0.10),
        0.93,
    );
    for side in [-1.0, 1.0] {
        let x = side * 0.032;
        it.bar(DEEP, [x, 0.018, -0.02], [x * 1.2, 0.022, -0.115], 0.036);
        it.bar(
            DEEP,
            [x * 1.2, 0.030, -0.108],
            [x * 1.3, -0.030, -0.120],
            0.033,
        );
        it.bar(
            DEEP,
            [side * 0.055, 0.100, -0.005],
            [side * 0.018, 0.062, -0.095],
            0.028,
        );
    }
    let tip = [0.045, 0.245, -0.315];
    it.rod(NEW_BOARDS, [-0.010, 0.040, -0.060], tip, 0.0065, 0.5);
    it.rod(TRIM, tip, [0.045, 0.0, -0.315], 0.0022, 0.0);
    it.drum(WALL, [0.013, 0.024], [0.045, 0.010, -0.315], id_quat(), 0.5);
    it
}

fn build_tree() -> Generator {
    let lean = ridge() - 0.75 * PITCH.tan() + 0.028;
    let mut firm_parts = vec![
        // The floor of the porch and the room, as deep as a big flat piece
        // goes.
        firm(slab(
            [2.0 * HALF + 0.20, FLOOR + 0.80, 2.34],
            [0.0, (FLOOR - 0.80) / 2.0, 0.0],
            NEW_BOARDS,
        )),
        firm(slab(
            [2.0 * HALF, EAVES - 0.10, BACK - FRONT],
            [0.0, (EAVES + 0.10) / 2.0, (FRONT + BACK) / 2.0],
            WALL,
        )),
        firm(drum(
            ROUND,
            BRIM + 0.30,
            16,
            [BUTT[0], (BRIM - 0.30) / 2.0, BUTT[1]],
            DEEP,
        )),
    ];
    for side in [-1.0, 1.0] {
        firm_parts.push(firm(tipped(
            slab(
                [2.38 + side * 0.004, 0.040, 1.66],
                [side * 0.75, lean + side * 0.001, -0.02],
                SHEET,
            ),
            // Its ridges run down the fall.
            quat_mul(quat_z(-side * PITCH), quat_y(FRAC_PI_2)),
        )));
        firm_parts.push(firm(slab(
            [0.085, EAVES - 0.02, 0.085],
            [side * HALF, EAVES / 2.0, PORCH],
            TRIM,
        )));
    }
    let mut drawn = house();
    let stool = [0.58, FLOOR, FRONT - 0.27];
    drawn
        .set(&openings(), [0.0; 3], id_quat())
        .set(&bench(), stool, id_quat())
        .set(&butt(), [0.0; 3], id_quat())
        .set(
            &fisher(),
            [BUTT[0], BRIM, BUTT[1] + ROUND - 0.03],
            id_quat(),
        );
    let mut all = built(firm_parts, &drawn);
    all.push(seat([stool[0], FLOOR + 0.45, stool[2]], 2));
    let garden = Garden::new(7)
        .with(Plant::Sunflower(1.95), [1.66, -0.03, -0.92], 15.0)
        .with(Plant::Sunflower(1.55), [1.84, -0.03, -0.50], -10.0)
        .with(Plant::Sunflower(1.70), [1.56, -0.03, -0.18], 25.0)
        .with(Plant::Bean(1.85), [-1.62, -0.03, -0.45], 0.0)
        .with(Plant::Bean(1.85), [-1.62, -0.03, 0.10], 70.0)
        .with(Plant::Bean(1.85), [-1.62, -0.03, 0.65], 140.0);
    all.push(garden.grown());
    assemble(all)
}
