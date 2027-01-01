//! A bench round a tree (#2162) - oak slats in eight sides on eight forged
//! frames, with a back all the way round and room for eight to sit with the
//! trunk behind them. It stands over a square's grille or on the grass; a
//! trunk of 0.7 m goes through its middle.
//!
//! As on the shared bench the curve of seat and back is written once, as a
//! [`SWEEP`] of points, and the iron runs under all of them. Every slat is
//! a mitred board: a box that narrows toward the trunk as an eighth of a
//! ring does ([`slat`]).
//!
//! One slat is new. A squirrel sits on the back with a nut.

use std::f32::consts::{FRAC_PI_4, FRAC_PI_8};

use bevy::math::Vec3;

use crate::items::util::{assemble, firm, hoop, quat_y, round, seat, tipped};
use crate::making::wrought::{P, Wrought, faced};
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::{Coat, Wood};
use super::super::craft::curl;
use super::guests;

/// A slat's thickness, and the gap between two of them.
const THICK: f32 = 0.026;
const GAP: f32 = 0.011;
/// The frames' flat iron: on edge, and through.
const IRON: [f32; 2] = [0.030, 0.014];

/// Where the slats' edges lie from the lip of the seat to the head of the
/// back: how far from the middle, and how high. The seat ends where the gap
/// is, at [`SEAT_END`].
const SWEEP: [P; 13] = [
    [1.292, 0.402],
    [1.262, 0.444],
    [1.176, 0.455],
    [1.088, 0.448],
    [1.000, 0.441],
    [0.912, 0.439],
    [0.826, 0.451],
    [0.772, 0.500],
    [0.732, 0.590],
    [0.697, 0.682],
    [0.664, 0.774],
    [0.634, 0.866],
    [0.560, 0.895],
];
const SEAT_END: usize = 6;
/// The side and the slat of it that is the new one.
const MENDED: [usize; 2] = [6, 9];

pub struct TreeBench;

impl CatalogueEntry for TreeBench {
    fn slug(&self) -> &'static str {
        "square_tree_bench"
    }
    fn name(&self) -> &'static str {
        "Bench Round a Tree"
    }
    fn description(&self) -> &'static str {
        "Oak slats on forged iron all round a trunk, with a squirrel on the back."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.45,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The slat between two points of the [`SWEEP`], of the side that looks to
/// the front.
fn slat(i: usize, coat: Coat, into: &mut Wrought<Coat>) {
    let [[a0, y0], [a1, y1]] = [SWEEP[i], SWEEP[i + 1]];
    let (inward, up) = (a0 - a1, y1 - y0);
    let wide = inward.hypot(up) - GAP;
    let long = |apothem: f32| 2.0 * apothem * FRAC_PI_8.tan() - 0.004;
    let turn = faced(Vec3::new(0.0, up, inward), Vec3::new(0.0, inward, -up));
    into.stump(
        coat,
        [long(a0), wide, THICK],
        [0.0, (y0 + y1) / 2.0, -(a0 + a1) / 2.0],
        turn,
        1.0 - long(a1) / long(a0),
    );
}

fn slats() -> Wrought<Coat> {
    let oak = |wood| Coat::Boards(wood, 0.09);
    let mut all = Wrought::new();
    let mut side = Wrought::new();
    let mut short = Wrought::new();
    for i in (0..SWEEP.len() - 1).filter(|i| *i != SEAT_END) {
        slat(i, oak(Wood::Oak), &mut side);
        let wood = if i == MENDED[1] { Wood::New } else { Wood::Oak };
        slat(i, oak(wood), &mut short);
    }
    for k in 0..8 {
        let what = if k == MENDED[0] { &short } else { &side };
        all.set(what, [0.0; 3], quat_y(FRAC_PI_4 * k as f32));
    }
    all
}

/// The point a finger under point `i` of the [`SWEEP`], at a corner.
fn under(i: usize) -> P {
    let [a, b] = [
        SWEEP[i.saturating_sub(1)],
        SWEEP[(i + 1).min(SWEEP.len() - 1)],
    ];
    let (across, up) = (b[0] - a[0], b[1] - a[1]);
    let off = (THICK / 2.0 + IRON[0] / 2.0 - 0.002) / across.hypot(up);
    at_corner([SWEEP[i][0] + up * off, SWEEP[i][1] + across * off])
}

/// A point of a side's middle where two sides meet.
fn at_corner([apothem, y]: P) -> P {
    [apothem / FRAC_PI_8.cos(), y]
}

/// One forged frame, drawn from the middle outward: the rib under the slats,
/// two legs that go into the ground, and the scroll between them.
fn frame() -> Wrought<Coat> {
    let mut iron = Wrought::new();
    let mut bar = |path: &[P], wide: f32| {
        iron.strap(Coat::Iron, path, [wide; 2], IRON[1], 0.0);
    };
    let rib: Vec<P> = (1..SWEEP.len()).map(under).collect();
    bar(&rib, IRON[0]);
    bar(
        &[
            [1.300, 0.420],
            [1.332, 0.330],
            [1.300, 0.210],
            [1.292, 0.110],
            [1.330, 0.020],
            [1.335, -0.300],
        ],
        0.034,
    );
    bar(
        &[
            [0.905, 0.425],
            [0.850, 0.320],
            [0.870, 0.200],
            [0.862, 0.100],
            [0.820, 0.010],
            [0.815, -0.300],
        ],
        0.034,
    );
    let mut scroll = vec![[0.865, 0.215], [0.965, 0.165]];
    scroll.extend(curl([1.055, 0.285], [0.125, 0.030], [-1.9, 4.2], 10));
    bar(&scroll, 0.020);
    iron
}

fn build_tree() -> Generator {
    let mut iron = Wrought::new();
    iron.round(&frame(), 8, FRAC_PI_8);
    // Two iron rings tie the frames, under the seat and behind the back. They
    // are what a visitor walks into.
    let tie = |radius: f32, y: f32| {
        let ring = hoop([radius, 0.014], [5, 24], [0.0, y, 0.0], Coat::Iron);
        firm(ring)
    };
    let mut parts = vec![tie(1.225, 0.395), tie(0.655, 0.800)];
    parts.push(iron.here());
    parts.push(slats().here());
    for k in 0..8 {
        let turn = FRAC_PI_4 * k as f32;
        // Out along a side's middle, looking away from the trunk.
        let at = round(-FRAC_PI_4 * 2.0 - turn, 1.02, 0.452);
        parts.push(tipped(seat(at, 1), quat_y(turn)));
    }
    parts.extend(guests::squirrel(
        round(-FRAC_PI_4 * 2.0 + 0.16, 0.605, SWEEP[12][1] + 0.005),
        0.55,
        0.20,
    ));
    assemble(parts)
}
