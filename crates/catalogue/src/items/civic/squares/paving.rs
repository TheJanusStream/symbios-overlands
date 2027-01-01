//! The paved square (#2162) - an eight-sided terrace of granite 22 m across,
//! on which the rest of a square stands: small setts laid in courses round
//! the middle, bands of slabs out from it and round it, two steps of 14 cm
//! down to the grass, and an iron grille for a tree in each of its four
//! quarters.
//!
//! The setts are one turned surface. A turned surface that climbs wears its
//! texture wound round it in eight gores, and one that lies flat wears it
//! from above; so this one is drawn as a hat and pressed flat by its node's
//! scale ([`setts`]), which lays the courses in rings as a mason does, and
//! the eight bands of slabs lie over the gores' seams.
//!
//! The ground under a square falls by half a metre from one side to the
//! other, so the stone goes down 1.2 m. All the tops lie within two
//! centimetres of 0.10: nobody trips, and what is set down on it stands.
//!
//! In the middle is a star of dark stones, as Berlin's pavers lay them. A
//! mouse of the same stones has come to nibble at one of its points.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_8};

use crate::items::util::{
    assemble, cut_round, firm, id_quat, lathe, prim_scaled, quat_x, quat_y, round, tipped, turns,
};
use crate::making::wrought::{P, Wrought};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::Coat;
use super::coats::Finish;

/// How high the slabs' tops lie, and the step between two levels.
pub(super) const TOP: f32 = 0.100;
const STEP: f32 = 0.14;
/// How far the stone goes down.
const SOLE: f32 = -1.2;
/// The two steps' outer faces, from the middle to the middle of a side, and
/// how deep their stones are.
const STEPS: [f32; 2] = [10.66, 11.0];
const KERB: f32 = 0.36;
/// A joint between two slabs.
const JOINT: f32 = 0.014;
/// Where the trees stand, on both axes, and the grilles' size round them: the
/// iron's outer edge and the trunk's opening.
const TREE: f32 = 6.5;
const GRILLE: [f32; 2] = [0.80, 0.40];
/// The ring of slabs round the middle, and the picture's edge.
const RING: f32 = 5.0;
const PICTURE: f32 = 1.72;

pub struct Paving;

impl CatalogueEntry for Paving {
    fn slug(&self) -> &'static str {
        "square_paving"
    }
    fn name(&self) -> &'static str {
        "Paved Square"
    }
    fn description(&self) -> &'static str {
        "Granite setts in rings and bands of slabs, two steps up, with room for four trees."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 12.0,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How far a corner of an octagon stands from its middle whose sides stand
/// `side` from it.
fn corner(side: f32) -> f32 {
    side / FRAC_PI_8.cos()
}

/// What carries it all: the steps' body, its corners seen between the kerb's
/// stones.
fn body() -> Generator {
    let [upper, lower] = STEPS.map(|side| corner(side - 0.025));
    let tread = TOP - STEP - 0.014;
    let outline = [
        (0.0, SOLE),
        (lower, SOLE),
        (lower, tread),
        (upper, tread),
        (upper, TOP - 0.017),
        (0.0, TOP - 0.017),
    ];
    firm(tipped(
        cut_round(&outline, 8, [0.0; 3], Finish::DarkGranite),
        quat_y(FRAC_PI_8),
    ))
}

/// The setts from the picture's edge to the kerb, drawn as a hat and pressed
/// to a fall of 5 mm, for the rain.
fn setts() -> Generator {
    const DRAFT: f32 = 2.6;
    // Its rim is out of sight under the kerb.
    let outline = [(STEPS[0] - 0.03, 0.0), (PICTURE - 0.1, DRAFT)];
    prim_scaled(
        lathe(&outline, 16, false, Finish::Setts.into()),
        [0.0, TOP - 0.012, 0.0],
        id_quat(),
        [1.0, 0.005 / DRAFT, 1.0],
    )
}

/// Slabs in a row along X from one place to another, every second one dark.
fn row(from: f32, to: f32, count: usize, wide: f32) -> Wrought<Finish> {
    let mut slabs = Wrought::new();
    let long = (to - from) / count as f32;
    for i in 0..count {
        let coat = [Finish::Granite, Finish::DarkGranite][i % 2];
        let at = [from + long * (i as f32 + 0.5), TOP - 0.02, 0.0];
        slabs.block(coat, [long - JOINT, 0.04, wide], at);
    }
    slabs
}

/// The bands: eight out from the picture, a ring, and eight on to the kerb
/// or to a tree.
fn bands() -> Wrought<Finish> {
    const RING_WIDE: f32 = 0.50;
    let mut all = Wrought::new();
    let [inner, outer] = [-1.0, 1.0].map(|e| RING + e * (RING_WIDE / 2.0 + JOINT));
    all.round(&row(PICTURE + JOINT, inner, 3, 0.62), 8, 0.0);
    let edge = STEPS[0] - KERB - JOINT;
    all.round(&row(outer, edge, 5, 0.62), 4, 0.0);
    let grille = TREE * 2.0_f32.sqrt() - GRILLE[0] - 0.03;
    all.round(&row(outer, grille, 3, 0.62), 4, FRAC_PI_2 / 2.0);

    // Two stones of the ring, a light one and a dark.
    const STONES: usize = 24;
    let half = std::f32::consts::PI / STONES as f32;
    let mut two = Wrought::new();
    for (i, coat) in [Finish::Granite, Finish::DarkGranite]
        .into_iter()
        .enumerate()
    {
        let turn = half * (2 * i + 1) as f32;
        let long = 2.0 * (RING - RING_WIDE / 2.0) * half.tan() - JOINT / 2.0;
        two.block_turned(
            coat,
            [RING_WIDE, 0.04, long],
            round(turn, RING, TOP - 0.021),
            quat_y(-turn),
        );
    }
    all.round(&two, STONES / 2, 0.0);
    all
}

/// The kerb's stones along the side that looks to the front.
fn kerb() -> Wrought<Finish> {
    const STONES: usize = 4;
    let mut side = Wrought::new();
    for (i, out) in STEPS.into_iter().enumerate() {
        let (top, high) = (TOP - STEP * i as f32, 0.18);
        let long = 2.0 * (out - KERB) * FRAC_PI_8.tan() / STONES as f32;
        for k in 0..STONES {
            let x = long * (k as f32 - (STONES as f32 - 1.0) / 2.0);
            side.block(
                Finish::Granite,
                [long - JOINT, high, KERB],
                [x, top - high / 2.0, KERB / 2.0 - out],
            );
        }
    }
    let mut all = Wrought::new();
    all.round(&side, 8, 0.0);
    all
}

/// The corners of a round sheet.
fn circle([x, y]: P, radius: f32, corners: usize) -> Vec<P> {
    turns(corners)
        .map(|(_, turn)| [x + radius * turn.cos(), y + radius * turn.sin()])
        .collect()
}

/// The iron round a tree, over the earth it grows in: two rings and the
/// bars from one to the other.
fn grille() -> Wrought<Finish> {
    const IRON: Finish = Finish::Of(Coat::Iron);
    let mut iron = Wrought::new();
    iron.sheet_turned(
        Finish::Soil,
        &circle([0.0; 2], GRILLE[0] - 0.02, 12),
        [0.0, TOP - 0.006, 0.0],
        quat_x(-FRAC_PI_2),
    );
    let mut ring = |out: f32, wide: f32, sides: usize| {
        // Every second piece lies a hair lower: they lap at their corners.
        let half = std::f32::consts::PI / sides as f32;
        let mut two = Wrought::new();
        for i in 0..2 {
            let turn = half * (2 * i + 1) as f32;
            two.block_turned(
                IRON,
                [wide, 0.03, 2.0 * out * half.tan()],
                round(turn, out - wide / 2.0, TOP - 0.004 - 0.003 * i as f32),
                quat_y(-turn),
            );
        }
        iron.round(&two, sides / 2, 0.0);
    };
    ring(GRILLE[0], 0.065, 12);
    ring(GRILLE[1] + 0.055, 0.055, 8);
    let mut bar = Wrought::new();
    let (from, to) = (GRILLE[1] + 0.02, GRILLE[0] - 0.03);
    bar.block(
        IRON,
        [to - from, 0.024, 0.055],
        [(from + to) / 2.0, TOP - 0.005, 0.0],
    );
    iron.round(&bar, 14, 0.0);
    iron
}

/// The star's points and the mouse, flat on the picture's stones.
fn picture() -> Wrought<Finish> {
    let flat = |y: f32| ([0.0, y, 0.0], quat_x(-FRAC_PI_2));
    let (at, lie) = flat(TOP + 0.004);
    let mut point = Wrought::new();
    let rhomb: [P; 4] = [[0.0, 0.16], [0.155, 0.56], [0.0, 1.34], [-0.155, 0.56]];
    point.sheet_turned(Finish::Dark, &rhomb, at, lie);
    let mut all = Wrought::new();
    all.round(&point, 8, 0.0);
    all.sheet_turned(Finish::Dark, &circle([0.0; 2], 0.12, 10), at, lie);
    all
}

/// The mouse, seen from the side: its nose at the origin, looking along -X.
fn mouse() -> Wrought<Finish> {
    let (at, lie) = ([0.0, TOP + 0.004, 0.0], quat_x(-FRAC_PI_2));
    let mut mouse = Wrought::new();
    let back: [P; 12] = [
        [0.0, 0.030],
        [0.060, 0.075],
        [0.095, 0.085],
        [0.150, 0.120],
        [0.215, 0.130],
        [0.270, 0.105],
        [0.300, 0.055],
        [0.300, 0.012],
        [0.240, 0.0],
        [0.120, 0.0],
        [0.080, 0.010],
        [0.035, 0.012],
    ];
    mouse.sheet_turned(Finish::Dark, &back, at, lie);
    let over = [0.0, TOP + 0.006, 0.0];
    mouse.sheet_turned(Finish::Dark, &circle([0.098, 0.108], 0.034, 8), over, lie);
    let tail: [P; 10] = [
        [0.290, 0.010],
        [0.360, 0.002],
        [0.420, 0.030],
        [0.440, 0.085],
        [0.415, 0.130],
        [0.432, 0.140],
        [0.465, 0.085],
        [0.438, 0.012],
        [0.365, -0.020],
        [0.290, -0.004],
    ];
    mouse.sheet_turned(Finish::Dark, &tail, over, lie);
    mouse
}

fn build_tree() -> Generator {
    let disc = |r: f32, top: f32, coat: Finish| {
        cut_round(&[(r, TOP - 0.03), (r, top), (0.0, top)], 24, [0.0; 3], coat)
    };
    let mut laid = bands();
    let kerb = kerb();
    laid.set(&kerb, [0.0; 3], id_quat());
    let mut iron = Wrought::new();
    for [x, z] in [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]] {
        iron.set(&grille(), [x * TREE, 0.0, z * TREE], id_quat());
    }
    let mut star = picture();
    star.set(&mouse(), [0.05, 0.0, 1.36], id_quat());
    // The root is neither pressed nor turned: the rest would be with it.
    assemble(vec![
        disc(PICTURE, TOP - 0.003, Finish::Dark),
        body(),
        setts(),
        disc(PICTURE - 0.14, TOP, Finish::Pale),
        laid.here(),
        iron.here(),
        star.here(),
    ])
}
