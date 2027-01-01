//! A café's table on the pavement (#2162) - a round stone top on an iron
//! foot, two bentwood chairs as every café in Berlin has had since 1860, and
//! a parasol through the middle of the table that stirs when the wind does.
//! Coffee for two and a cake with a slice gone.
//!
//! A chair is four bent rods: one runs from foot to foot over the back, one
//! inside it, one from foot to foot in front with its middle out of sight
//! under the seat, and the ring that ties them ([`chair`]).
//!
//! The guests have gone to pay. A sparrow on a chair's back has seen that.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::items::util::{
    assemble, boss, carried, cut_round, cylinder_tapered, drum, firm, limb, prim, quat_x, quat_y,
    seat, turned, turning, windblown, with_cut,
};
use crate::making::tight::tight;
use crate::making::wrought::{P, Wrought};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::{Coat, Dye, Wood};
use super::guests::{self, Plumage};

const BENTWOOD: Coat = Coat::Plain(Wood::Oak);
const CHINA: Coat = Coat::Glaze([0.80, 0.79, 0.74]);
/// Cream, and every second gore; then coffee, cake and a sparrow's back.
const CREAM: Coat = Coat::Cloth(Dye::Linen);
const BROWN: Coat = Coat::Paint([0.190, 0.090, 0.040]);

/// The table top's height and radius.
const TOP: f32 = 0.735;
const TOP_R: f32 = 0.355;
/// Where the cake stands.
const CAKE: P = [0.045, 0.190];
/// The parasol's rim, its crown, and its span from the pole to a corner.
const RIM: f32 = 2.060;
const CROWN: f32 = 2.440;
const SPAN: f32 = 1.100;
/// How high one sits.
const SEAT: f32 = 0.465;

pub struct CafeTable;

impl CatalogueEntry for CafeTable {
    fn slug(&self) -> &'static str {
        "square_cafe_table"
    }
    fn name(&self) -> &'static str {
        "Café Table"
    }
    fn description(&self) -> &'static str {
        "Two bentwood chairs under a parasol, coffee, cake and a sparrow."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.25,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A bentwood chair at `at`; unturned it looks to the front.
fn chair(rods: &mut Wrought<Coat>, at: [f32; 3], turn: f32) -> Vec<Generator> {
    let turn = quat_y(turn);
    // A rod is the same on both sides: what is written is its left half.
    let bent = |half: &[[f32; 4]]| {
        let mut rod = half.to_vec();
        let right = half.iter().rev().filter(|p| p[0] != 0.0);
        rod.extend(right.map(|[x, y, z, r]| [-x, *y, *z, *r]));
        limb(&rod, [7, 2], BENTWOOD)
    };
    // What is straight or flat of it goes into the drawing of all the rods:
    // the front legs, the ring that ties the four, and the cane.
    let mut straight = Wrought::new();
    for side in [-1.0_f32, 1.0] {
        straight.rod(
            BENTWOOD,
            [side * 0.144, 0.445, -0.125],
            [side * 0.180, 0.0, -0.190],
            0.0155,
            0.2,
        );
    }
    let mut tie = Wrought::new();
    tie.block(BENTWOOD, [0.018, 0.016, 0.122], [0.222, 0.225, 0.0]);
    let mut ring = Wrought::new();
    ring.round(&tie, 12, 0.0);
    straight.set(&ring, [0.0, 0.0, 0.020], quat_y(0.0));
    straight.drum(
        Coat::Rope,
        [0.174, 0.010],
        [0.0, SEAT + 0.002, 0.0],
        quat_y(0.0),
        0.0,
    );
    rods.set(&straight, at, turn);
    let parts = vec![
        firm(drum(0.208, 0.032, 20, [0.0, 0.452, 0.0], BENTWOOD)),
        bent(&[
            [-0.190, 0.0, 0.250, 0.012],
            [-0.164, 0.455, 0.186, 0.015],
            [-0.186, 0.690, 0.216, 0.014],
            [-0.152, 0.840, 0.246, 0.014],
            [0.0, 0.912, 0.262, 0.014],
        ]),
        bent(&[
            [-0.096, 0.450, 0.196, 0.010],
            [-0.102, 0.680, 0.222, 0.010],
            [-0.060, 0.775, 0.240, 0.010],
            [0.0, 0.800, 0.246, 0.010],
        ]),
        seat([0.0, SEAT, 0.0], 1),
    ];
    carried(parts, at, turn, 1.0)
}

/// The table, its top of stone and its foot of iron.
fn table() -> Vec<Generator> {
    vec![
        firm(cut_round(
            &[
                (0.0, TOP - 0.030),
                (TOP_R, TOP - 0.026),
                (TOP_R, TOP - 0.006),
                (TOP_R - 0.008, TOP),
                (0.0, TOP),
            ],
            28,
            [0.0; 3],
            Coat::PlainStone,
        )),
        firm(cut_round(
            &[
                (0.0, -0.300),
                (0.235, -0.300),
                (0.235, 0.020),
                (0.085, 0.070),
                (0.034, 0.140),
                (0.032, 0.300),
                (0.050, 0.330),
                (0.032, 0.360),
                (0.032, 0.600),
                (0.150, TOP - 0.040),
                (0.0, TOP - 0.025),
            ],
            16,
            [0.0; 3],
            Coat::Iron,
        )),
    ]
}

/// Two cups on their saucers and the cake's plate: turned small things, each
/// of a few drums in one drawing.
fn china(all: &mut Wrought<Coat>) {
    let mut cup = Wrought::new();
    let level = quat_y(0.0);
    let over = quat_x(PI);
    cup.drum(CHINA, [0.074, 0.012], [0.0, 0.007, 0.0], over, 0.45);
    cup.drum(CHINA, [0.045, 0.056], [0.0, 0.040, 0.0], over, 0.40);
    cup.drum(BROWN, [0.038, 0.004], [0.0, 0.0685, 0.0], level, 0.0);
    // The ear of it.
    cup.block(CHINA, [0.022, 0.006, 0.008], [0.052, 0.058, 0.0]);
    cup.block(CHINA, [0.006, 0.026, 0.008], [0.062, 0.045, 0.0]);
    cup.block(CHINA, [0.026, 0.006, 0.008], [0.050, 0.031, 0.0]);
    all.set(&cup, [-0.215, TOP, -0.060], quat_y(0.8));
    all.set(&cup, [0.200, TOP, -0.150], quat_y(-2.1));
    all.drum(
        CHINA,
        [0.124, 0.014],
        [CAKE[0], TOP + 0.008, CAKE[1]],
        over,
        0.30,
    );
}

/// A cake of two layers and their cream, one slice gone.
fn cake() -> Vec<Generator> {
    // The cream stands a hair out of the cut as well, for the cut is one plane.
    let layer = |radius: f32, high: f32, y: f32, coat: Coat, from: f32| {
        let round = cylinder_tapered(radius, high, 20, 0.0, coat.into());
        prim(
            with_cut(round, [from, 0.86 - from], [0.0, 1.0], 0.0),
            [CAKE[0], TOP + y, CAKE[1]],
            quat_y(0.5),
        )
    };
    vec![
        layer(0.090, 0.066, 0.046, BROWN, 0.02),
        layer(0.093, 0.011, 0.044, CREAM, 0.014),
        layer(0.088, 0.010, 0.083, CREAM, 0.017),
    ]
}

/// The parasol's cloth in eight gores, green and white by turns, each with a
/// tongue of its hem. It sways a little about the pole's head.
fn parasol() -> Generator {
    let half = FRAC_PI_4 / 2.0;
    let wide = half.tan();
    // The cloth hangs a little between crown and rim: out and up, along the
    // middle of a gore.
    let rim = SPAN * half.cos();
    let knee = [0.50 * rim, CROWN - 0.215];
    let mut pair = Wrought::new();
    for (i, coat) in [Coat::Cloth(Dye::Sage), CREAM].into_iter().enumerate() {
        let mut gore = Wrought::new();
        gore.petal(
            coat,
            &[[knee[0], knee[1], knee[0] * wide], [rim, RIM, rim * wide]],
        );
        // The upper cloth runs on a little under the lower, or the seam would
        // let the day through.
        let on = [knee[0] + 0.014, knee[1] - 0.0064];
        gore.petal(
            coat,
            &[[0.020, CROWN, 0.020 * wide], [on[0], on[1], on[0] * wide]],
        );
        let a = rim * wide;
        gore.sheet_turned(
            coat,
            &[
                [-a, 0.0],
                [-a, -0.060],
                [-0.62 * a, -0.118],
                [0.0, -0.140],
                [0.62 * a, -0.118],
                [a, -0.060],
                [a, 0.0],
            ],
            [rim, RIM + 0.003, 0.0],
            quat_y(FRAC_PI_2),
        );
        // A rib under the seam, and the stay that holds it up.
        let bend = [knee[0] / half.cos(), knee[1] - 0.016, 0.0];
        let mut rib = Wrought::new();
        rib.bar(BENTWOOD, [0.020, CROWN - 0.020, 0.0], bend, 0.012);
        rib.bar(BENTWOOD, bend, [SPAN - 0.012, RIM - 0.012, 0.0], 0.0118);
        rib.bar(BENTWOOD, [0.020, RIM - 0.060, 0.0], bend, 0.0116);
        gore.set(&rib, [0.0; 3], quat_y(half));
        pair.set(&gore, [0.0; 3], quat_y(FRAC_PI_4 * i as f32));
    }
    let mut cloth = Wrought::new();
    cloth.round(&pair, 4, 0.0);
    let hub = boss(
        [0.032, 0.048, 0.032],
        [7, 10],
        [0.0, CROWN + 0.030, 0.0],
        BENTWOOD,
    );
    turning(
        hub,
        [1.0, 0.0, 0.0],
        windblown(2.5),
        vec![tight(cloth.here())],
    )
}

fn build_tree() -> Generator {
    let mut parts = table();
    // All that one drawing can hold: rods, cane and china.
    let mut small = Wrought::new();
    // The left chair stands as it was left, the right one is pushed out.
    parts.extend(chair(&mut small, [-0.66, 0.0, 0.06], -1.45));
    parts.extend(chair(&mut small, [0.74, 0.0, -0.10], 1.10));
    china(&mut small);
    // The parasol's pole.
    small.rod(
        BENTWOOD,
        [0.0, 0.50, 0.0],
        [0.0, CROWN + 0.02, 0.0],
        0.019,
        0.1,
    );
    parts.push(tight(small.here()));
    parts.extend(cake());
    parts.push(parasol());
    let wears = Plumage {
        back: BROWN,
        breast: CREAM,
        dark: Coat::Iron,
    };
    let back = turned(quat_y(1.10), [0.0, 0.0, 0.262]);
    parts.extend(guests::sparrow(
        [0.74 + back[0], 0.922, -0.10 + back[2]],
        1.45,
        0.115,
        wears,
    ));
    assemble(parts)
}
