//! Hedge - a run of clipped hornbeam, four metres to a piece, its two ends
//! cut flush so that run stands to run (#2162).
//!
//! It is the same from both sides and may be turned end for end, which moves
//! the one thing in it: a nest in a dip of the top, where three beaks wait
//! and one egg is late.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};

use crate::items::util::{assemble, firm, id_quat, jitter, quat_mul, quat_x, quat_y, quat_z, slab};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, ROPE, YELLOW, paint};
use super::kit::{Drawing, built};

/// Half the run's length and thickness, and its height.
const LONG: f32 = 2.0;
const THICK: f32 = 0.30;
const HIGH: f32 = 0.90;
/// How much is taken off its upper edges.
const EDGE: f32 = 0.045;
/// How deep it stands in the ground: a run is long, and no yard is flat.
const DOWN: f32 = 0.50;
/// The nest's place on the top.
const NEST: [f32; 2] = [0.72, -0.07];

const LEAVES: Coat = Coat::Hedge;
const CHICK: Coat = paint([0.30, 0.150, 0.110]);
const GAPE: Coat = paint([0.86, 0.200, 0.085]);
const EGG: Coat = paint([0.300, 0.560, 0.560]);

pub struct YardHedge;

impl CatalogueEntry for YardHedge {
    fn slug(&self) -> &'static str {
        "yard_hedge"
    }
    fn name(&self) -> &'static str {
        "Clipped Hedge"
    }
    fn description(&self) -> &'static str {
        "Four metres of clipped hedge, made to stand end to end, with a nest in it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.1,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// What grew since it was clipped: shoots along the top and on both faces,
/// none of which passes the ends.
fn growth() -> Drawing {
    let mut it = Drawing::new();
    // The top, and its two edges cut off askew.
    it.block(
        LEAVES,
        [2.0 * LONG - 0.004, 0.10, 2.0 * (THICK - EDGE)],
        [0.0, HIGH - 0.05, 0.0],
    );
    for side in [-1.0, 1.0] {
        let wide = EDGE * SQRT_2;
        it.block_turned(
            LEAVES,
            [2.0 * LONG - 0.010, wide, wide],
            [0.0, HIGH - EDGE, side * (THICK - EDGE)],
            quat_x(FRAC_PI_4),
        );
    }
    let mut shoot = Drawing::new();
    shoot.petal(
        LEAVES,
        &[
            [0.0, -0.02, 0.012],
            [0.014, 0.040, 0.022],
            [0.045, 0.085, 0.0],
        ],
    );
    let mut sprig = Drawing::new();
    for turn in [0.0, 2.3, 4.4] {
        sprig.set(&shoot, [0.0; 3], quat_y(turn));
    }
    for i in 0..15 {
        let x = -1.86 + 0.266 * i as f32;
        let z = 0.21 * jitter(i, 7);
        if (x - NEST[0]).hypot(z - NEST[1]) > 0.20 {
            it.set(&sprig, [x, HIGH, z], quat_y(i as f32 * 1.7));
        }
    }
    // On the faces they look outward and up.
    for i in 0..30 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let x = -1.88 + 0.129 * i as f32;
        let y = 0.44 + 0.33 * jitter(i, 11);
        let out = quat_mul(quat_y(-side * FRAC_PI_2), quat_z(-0.9));
        it.set(&shoot, [x, y, side * THICK], out);
    }
    it
}

/// The nest, its rim at the origin.
fn nest() -> Drawing {
    let mut it = Drawing::new();
    // Two rings of twigs laid across each other, and a dark bowl.
    for (n, r, y, tilt) in [(8, 0.092, 0.000, 0.16), (7, 0.100, 0.022, -0.14)] {
        let mut twig = Drawing::new();
        twig.block_turned(ROPE, [0.105, 0.024, 0.026], [0.0, y, -r], quat_z(tilt));
        it.round(&twig, n, tilt);
    }
    it.drum(CHICK, [0.088, 0.016], [0.0, -0.004, 0.0], id_quat(), 0.0);
    let mut chick = Drawing::new();
    chick.drum(CHICK, [0.023, 0.050], [0.0, 0.016, 0.0], id_quat(), 0.15);
    chick.drum(YELLOW, [0.025, 0.030], [0.0, 0.050, 0.0], quat_x(PI), 0.55);
    chick.drum(GAPE, [0.019, 0.010], [0.0, 0.0615, 0.0], id_quat(), 0.0);
    for (x, z, lean) in [
        (-0.034, 0.014, 0.30),
        (0.030, 0.030, -0.22),
        (0.012, -0.036, -0.10),
    ] {
        it.set(&chick, [x, 0.0, z], quat_mul(quat_z(lean), quat_x(z * 6.0)));
    }
    it.rod(
        EGG,
        [-0.052, 0.016, -0.040],
        [-0.026, 0.020, -0.052],
        0.0135,
        0.45,
    );
    it
}

fn build_tree() -> Generator {
    let body = firm(slab(
        [2.0 * LONG, HIGH - EDGE + DOWN, 2.0 * THICK],
        [0.0, (HIGH - EDGE - DOWN) / 2.0, 0.0],
        LEAVES,
    ));
    let mut drawn = growth();
    drawn.set(&nest(), [NEST[0], HIGH + 0.012, NEST[1]], quat_y(FRAC_PI_2));
    assemble(built(vec![body], &drawn))
}
