//! A bay in the hills, of three kinds: a round cove whose two heads leave a
//! narrow mouth between them; a fjord, a long arm of water between steep
//! walls; and an open bight behind a spit of sand, low land about it and the
//! hills far off.
//!
//! The place lies at the water's edge, land rising behind it. One that is
//! built along the water ([`Draft::waterfront`]) has a quay cut for it and a
//! mole; any other lies on level ground a little back from the strand, the
//! water on one hand of its street.

use super::shore::{MoleFor, bow};
use super::{Draft, Land, Perch, Quiet, Seat, unit};
use crate::seeded::LandKind;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bay {
    Cove,
    Fjord,
    Bight,
}

/// What a bay's shore is, for the place to lie on.
pub(super) struct Strand {
    /// The frame's `z` its middle lies at.
    pub at: f32,
    /// The radius its edge bends with; far for a straight one.
    pub bend: f32,
    /// How far a mole may reach.
    pub reach: f32,
}

pub(super) fn compose(mut d: Draft) -> Land {
    // A gentle world lies on open water, a dramatic one in a fjord.
    let wild = d.sliders.dramatic;
    let kinds = [
        (Bay::Cove, 5),
        (Bay::Fjord, 2 + (6.0 * wild) as u32),
        (Bay::Bight, 5 - (4.0 * wild) as u32),
    ];
    let bay = d
        .roll
        .weighted(&kinds, |(_, weight)| weight)
        .map_or(Bay::Cove, |(bay, _)| bay);
    let (strand, high) = match bay {
        Bay::Cove => cove(&mut d),
        Bay::Fjord => fjord(&mut d),
        Bay::Bight => bight(&mut d),
    };
    let (seat, perches) = settle(&mut d, &strand);
    let height = d.roll.between(13.0, 19.0);
    let quiet = Quiet {
        height,
        swells: d.roll.between(2.2, 3.4),
        sea: height * d.roll.between(0.2, 0.28),
    };
    d.done(
        LandKind::Harbour,
        quiet,
        height + high * 1.2,
        vec![seat],
        perches,
    )
}

/// How far inland the place's ground ends.
pub(super) fn depth(d: &Draft) -> f32 {
    let [hx, hz] = d.needs.place;
    if d.at_water {
        2.0 * hz
    } else {
        2.0 * hx + 16.0
    }
}

/// A round cove, its mouth between two heads.
fn cove(d: &mut Draft) -> (Strand, f32) {
    let [hx, _] = d.needs.place;
    let at = d.roll.between(-34.0, 4.0);
    let wide = d.roll.between(92.0, 128.0).max(hx * 0.95);
    let middle = [0.0, at + wide];
    let mouth = d.roll.near(0.0, 0.62);
    let toward = |turn: f32, out: f32| {
        [
            middle[0] + out * libm::sinf(turn),
            middle[1] + out * libm::cosf(turn),
        ]
    };
    let high = d.drama(48.0, 135.0) * d.roll.between(0.85, 1.15);

    // The hills in a ring round it, highest behind the place.
    let back = (wide + depth(d) + 120.0).min(at + wide + 415.0);
    let lean = d.roll.near(0.0, 0.5);
    let mut ring = Vec::new();
    for k in 0..7 {
        let turn = (k as f32 / 6.0 - 0.5) * 2.5 + lean * 0.4;
        let out = back + d.roll.near(0.0, 22.0);
        ring.push([
            out * 1.04 * libm::sinf(turn),
            middle[1] - out * libm::cosf(turn),
        ]);
    }
    let (wide_top, sides) = (d.roll.between(24.0, 50.0), d.roll.between(120.0, 155.0));
    d.hill(&ring, wide_top, sides, high);
    for k in 0..d.roll.count(1, 3) {
        let [x, z] = ring[1 + 2 * k];
        let (foot, up) = (d.roll.between(80.0, 115.0), d.roll.between(0.2, 0.5));
        d.hill(&[[x, z]], 10.0, foot, high * up);
    }
    // The two heads, one much the higher, their cliffs to the mouth.
    let tall = d.roll.side();
    for side in [-1.0, 1.0] {
        let turn = mouth + side * d.roll.between(0.72, 0.95);
        let (near, far) = (d.roll.between(66.0, 84.0), d.roll.between(120.0, 170.0));
        let line = [
            toward(turn + side * 0.75, wide + near * 0.9),
            toward(turn, wide + near),
            toward(turn - side * 0.16, wide + far),
        ];
        let share = if side == tall {
            d.roll.between(0.5, 0.8)
        } else {
            d.roll.between(0.2, 0.42)
        };
        let (top, foot) = (d.roll.between(26.0, 48.0), d.roll.between(66.0, 92.0));
        d.hill(&line, top, foot, high * share);
    }
    country(d, wide + 150.0);

    // The water: the open sea, the mouth, the cove.
    let sea = at + 2.0 * wide + d.roll.between(84.0, 120.0);
    open_sea(d, sea);
    let (gap, deep) = (d.roll.between(58.0, 96.0), d.roll.between(18.0, 23.0));
    d.bay(
        &[toward(mouth, wide * 0.6), toward(mouth * 0.8, wide + 190.0)],
        gap,
        34.0,
        deep,
    );
    let strand = d.roll.between(26.0, 44.0);
    d.bay(&[middle], 2.0 * wide - 14.0, strand, deep);
    // A brook down out of the hills into it, now and then.
    let (runs, side) = (d.roll.chance(0.6), d.roll.side());
    brook(
        d,
        runs,
        side * (hx.max(70.0) + 46.0),
        at + wide * 0.62,
        side * 0.5,
    );
    // On the other flank a handful of houses, seen across the water.
    let (lived, turn) = (d.roll.chance(0.75), d.roll.between(1.32, 1.5));
    if lived {
        let here = toward(-side * turn, wide + 20.0);
        d.hamlet(here, [middle[0] - here[0], middle[1] - here[1]], 18.0, 2.4);
    }
    let far = d.roll.count(1, 4);
    rocks(d, far, sea + 40.0);
    (
        Strand {
            at,
            bend: wide,
            reach: wide * 0.92,
        },
        high,
    )
}

/// An arm of the sea between two walls, the place on the foot of one.
fn fjord(d: &mut Draft) -> (Strand, f32) {
    let [hx, _] = d.needs.place;
    let at = d.roll.between(-6.0, 34.0);
    let wide = d.roll.between(112.0, 158.0);
    let open = d.roll.side();
    let high = d.drama(95.0, 205.0) * d.roll.between(0.88, 1.1);
    let across = at + wide;

    // The wall across the water, its foot in it.
    let mut wall = Vec::new();
    for k in 0..6 {
        let x = -430.0 + 172.0 * k as f32;
        wall.push([open * x, across + 118.0 + d.roll.near(0.0, 20.0)]);
    }
    let (top, sides) = (d.roll.between(20.0, 40.0), d.roll.between(112.0, 135.0));
    let share = d.roll.between(0.72, 1.0);
    d.hill(&wall, top, sides, high * share);
    // The wall behind the place, with a dale in it on one side.
    let back = at - depth(d) - 128.0;
    let dale = d.roll.side() * d.roll.between(70.0, 170.0);
    for side in [-1.0, 1.0] {
        let from = dale + side * d.roll.between(85.0, 120.0);
        let line = [
            [from, back - 40.0],
            [from + side * 80.0, back + d.roll.near(-10.0, 18.0)],
            [side * 440.0, back + d.roll.near(20.0, 30.0)],
        ];
        let share = d.roll.between(0.8, 1.12);
        if side * 440.0 * side > from * side + 90.0 {
            d.hill(&line, top + 8.0, sides, high * share);
        }
    }
    for _ in 0..3 {
        let x = d.roll.near(0.0, 400.0);
        let (foot, up) = (d.roll.between(85.0, 120.0), d.roll.between(0.2, 0.42));
        let here = if d.roll.chance(0.5) {
            back - 30.0
        } else {
            across + 130.0
        };
        d.hill(&[[x, here]], 8.0, foot, high * up);
    }
    // And the end of the arm.
    let end = -open * (hx + d.roll.between(120.0, 170.0)).min(300.0);
    let close = [
        [end - open * 150.0, at - 60.0],
        [end - open * 150.0, across + 60.0],
    ];
    let share = d.roll.between(0.4, 0.75);
    d.hill(&close, 30.0, 105.0, high * share);

    // The arm itself, never quite straight, and the sea beyond the wall.
    let mid = at + wide * 0.5;
    let sway = d.roll.near(0.0, 16.0);
    let arm = [
        [end, mid + d.roll.near(0.0, 24.0)],
        [end * 0.5, mid - sway * 0.4],
        [0.0, mid],
        [open * 200.0, mid + sway],
        [open * 330.0, mid + 2.2 * sway],
        [open * 470.0, mid + d.roll.near(0.0, 50.0)],
    ];
    let deep = d.roll.between(18.0, 24.0);
    d.bay(&arm, wide - 12.0, 24.0, deep);
    let mouth = d.roll.between(120.0, 220.0);
    d.bay(
        &[[open * 470.0, at - 90.0], [open * 455.0, across + 60.0]],
        mouth,
        60.0,
        deep,
    );
    d.bay(&[[-400.0, 470.0], [400.0, 470.0]], 70.0, 60.0, deep);
    // The river of the dale.
    let river = [
        [dale * 1.1, -450.0],
        [dale + d.roll.near(0.0, 24.0), back - 60.0],
        [
            dale.signum() * dale.abs().max(hx + 34.0),
            at - depth(d) * 0.6,
        ],
        [dale.signum() * dale.abs().max(hx + 40.0), at + 24.0],
    ];
    let brim = d.roll.between(8.0, 15.0);
    d.stream(&river, brim, brim + 20.0);
    // Houses at the foot of the wall across the water.
    let (lived, x) = (d.roll.chance(0.8), d.roll.near(0.0, 0.7) * hx);
    if lived {
        d.hamlet([x, across + 14.0], [-x * 0.4, -100.0], 19.0, 2.6);
    }
    (
        Strand {
            at,
            bend: d.roll.between(210.0, 420.0),
            reach: wide * 0.62,
        },
        high,
    )
}

/// Open water behind a spit of sand, low land and far hills.
fn bight(d: &mut Draft) -> (Strand, f32) {
    let [hx, _] = d.needs.place;
    let at = d.roll.between(-50.0, -14.0);
    let bend = d.roll.between(225.0, 300.0).max(hx * 1.5);
    let high = d.drama(26.0, 90.0) * d.roll.between(0.85, 1.2);
    let spit = d.roll.side();

    // Hills far off, in two lines, one behind the other.
    for (row, share) in [(0.0, 0.55), (1.0, 1.0)] {
        let mut line = Vec::new();
        let z = (at - depth(d) - 74.0 - row * 95.0).max(-440.0);
        let gone = d.roll.near(0.0, 110.0);
        for k in 0..5 {
            line.push([
                gone + (k as f32 - 2.0) * 165.0,
                z - d.roll.between(0.0, 34.0),
            ]);
        }
        let (top, sides) = (d.roll.between(20.0, 60.0), d.roll.between(82.0, 118.0));
        d.hill(&line, top, sides, high * share);
    }
    country(d, hx + 90.0);
    // The bay's two horns, low, the sea past them.
    for side in [-1.0, 1.0] {
        let (out, up) = (d.roll.between(1.06, 1.2), high * d.roll.between(0.25, 0.6));
        let line = [
            [side * bend * out, at + bend * 0.55],
            [
                side * bend * (out + 0.05),
                at + bend * d.roll.between(0.85, 1.2),
            ],
        ];
        let foot = d.roll.between(60.0, 90.0);
        d.hill(&line, 20.0, foot, up);
    }
    let sea = at + bend * d.roll.between(1.0, 1.3);
    open_sea(d, sea);
    let deep = d.roll.between(15.0, 20.0);
    d.bay(&[[0.0, at + bend]], 2.0 * bend - 16.0, 62.0, deep);
    // The river, to the side the spit does not come from.
    let mouth = -spit * (hx + d.roll.between(56.0, 90.0));
    let river = [
        [mouth + d.roll.near(0.0, 120.0), -450.0],
        [mouth - spit * d.roll.between(10.0, 70.0), -300.0],
        [mouth + spit * d.roll.between(0.0, 30.0), at - 110.0],
        [mouth, at + 50.0],
    ];
    let wide = d.roll.between(16.0, 30.0);
    d.stream(&river, wide, wide + 26.0);

    // The spit: out from one side and round before the place, low, dunes on
    // it, broad at its end.
    let far = d.roll.between(185.0, 235.0);
    let past = d.roll.between(-0.1, 0.55);
    let line: Vec<[f32; 2]> = (0..6)
        .map(|k| {
            let t = k as f32 / 5.0;
            let turn = 1.5 - (1.5 + past - 0.55) * t;
            let out = 330.0 - (330.0 - far) * t;
            [
                spit * out * libm::sinf(turn),
                at + 30.0 + out * libm::cosf(turn) * (0.7 + 0.35 * t),
            ]
        })
        .collect();
    let (wide, over) = (d.roll.between(20.0, 32.0), d.roll.between(1.9, 2.7));
    d.pad(&line, wide, 26.0, over, 0.8);
    let end = line[5];
    d.pad(&[end], wide + 22.0, 26.0, over, 0.8);
    for p in &line[1..4] {
        let (up, foot) = (d.roll.between(2.0, 5.5), d.roll.between(15.0, 22.0));
        d.hill(&[*p], 4.0, foot, up);
    }
    if d.roll.chance(0.7) {
        d.hamlet(end, [-end[0], at - end[1]], wide * 0.5 + 8.0, over + 0.4);
    }
    let far = d.roll.count(0, 3);
    rocks(d, far, 420.0);
    (
        Strand {
            at,
            bend,
            reach: 92.0,
        },
        high,
    )
}

/// What lies about a bay past its own hills, `clear` metres off: low hills,
/// a few of them high enough to be seen over the others.
fn country(d: &mut Draft, clear: f32) {
    d.rolling(8, clear);
    for _ in 0..5 {
        let (turn, up) = (
            d.roll.between(0.0, std::f32::consts::TAU),
            d.drama(30.0, 84.0) * d.roll.between(0.6, 1.3),
        );
        let (foot, out) = (d.roll.between(84.0, 120.0), d.roll.between(390.0, 450.0));
        let [x, z] = [libm::sinf(turn), libm::cosf(turn)];
        let long = d.roll.near(0.0, 90.0);
        let line = [
            [out * x - long * z, out * z + long * x],
            [out * x + long * z, out * z - long * x],
        ];
        if clear + foot < out + 40.0 {
            d.hill(&line, 14.0, foot, up);
        }
    }
}

/// The sea past `from` towards the visitor, all along the land.
pub(super) fn open_sea(d: &mut Draft, from: f32) {
    let wide = (2.0 * (REACH_SEA - from)).max(60.0);
    // Deep enough that its floor does not show pale through the water.
    let deep = d.roll.between(18.0, 24.0);
    let tilt = d.roll.near(0.0, 34.0);
    let line = [
        [-430.0, REACH_SEA + tilt],
        [0.0, REACH_SEA + d.roll.between(-24.0, 6.0)],
        [430.0, REACH_SEA - tilt],
    ];
    d.bay(&line, wide, 62.0, deep);
}

/// Where the sea's middle runs.
const REACH_SEA: f32 = 455.0;

/// A stream from the hills into the water at `[x, z]`, where it `runs`.
fn brook(d: &mut Draft, runs: bool, x: f32, z: f32, lean: f32) {
    let line = [
        [x + lean * 230.0, -430.0],
        [x + lean * d.roll.between(60.0, 150.0), z - 260.0],
        [x + d.roll.near(0.0, 18.0), z - 110.0],
        [x * 0.86, z],
    ];
    let wide = d.roll.between(7.0, 13.0);
    if runs {
        d.stream(&line, wide, wide + 22.0);
    }
}

/// `n` rocks standing in the sea past `from`.
fn rocks(d: &mut Draft, n: usize, from: f32) {
    for _ in 0..n {
        let at = [
            d.roll.near(0.0, 330.0),
            d.roll.between(from.min(430.0), 452.0),
        ];
        let up = d.drama(9.0, 32.0) * d.roll.between(0.6, 1.4);
        d.stack(at, 11.0, up);
    }
}

/// The place's ground on `strand`, and the hill over it where the landmark
/// wants one.
pub(super) fn settle(d: &mut Draft, strand: &Strand) -> (Seat, Vec<Perch>) {
    if d.at_water {
        quay(d, strand, None)
    } else {
        ashore(d, strand)
    }
}

/// Along the water, with a mole; the landmark's hill behind it, or to the side
/// `beside` says, at the quay's end.
pub(super) fn quay(d: &mut Draft, strand: &Strand, beside: Option<f32>) -> (Seat, Vec<Perch>) {
    let [hx, hz] = d.needs.place;
    let bend = strand.bend.max(hx * 0.9);
    let turn = (hx / bend).min(1.25);
    let edge = bow([0.0, strand.at + bend], bend, turn, 21);
    let aside = d.roll.near(0.0, 0.45) * hx;
    let up = d.drama(20.0, 46.0);
    let skirt = up * 1.9 + d.needs.landmark + 8.0;
    let mut perch = None;
    if d.needs.perched {
        let off = d.roll.between(2.0, 10.0);
        // The bow's ends lie nearer the visitor than its middle.
        let bowed = bend * (1.0 - libm::cosf(turn));
        let (at, foot) = match beside {
            Some(side) => (
                [
                    side * (hx + skirt + off),
                    strand.at + bowed * 0.4 - hz * 0.6,
                ],
                [side * (hx - 10.0), strand.at + bowed * 0.6 - hz],
            ),
            None => (
                [aside, strand.at - 2.0 * hz - skirt - off],
                [aside * 0.6, strand.at - 2.0 * hz + 8.0],
            ),
        };
        perch = Some((d.brow(at, up, [-at[0] * 0.6, 200.0]), foot));
    }
    let over = d.roll.between(1.9, 2.6);
    // As wide as the ground's own sides reach out under the sea.
    let basin = d.roll.between(52.0, 62.0);
    let seat = d.waterfront(&edge, 2.0 * hz, over, basin);
    moles(d, &edge, strand.reach, over);
    let side = beside.unwrap_or_else(|| d.roll.side());
    (seat, climb(d, perch, over, up, side))
}

/// A mole from somewhere along `edge`, as far as `reach`: hooked before the
/// place or straight out, for the visitor, for the landmark or for a light.
pub(super) fn moles(d: &mut Draft, edge: &[[f32; 2]], reach: f32, over: f32) {
    let (what, hooked, side) = (d.roll.unit(), d.roll.chance(0.55), d.roll.side());
    let (share, far) = (d.roll.between(0.62, 0.95), d.roll.between(0.72, 1.0));
    let (sway, half) = (d.roll.near(0.0, 0.16), d.roll.between(1.7, 2.8));
    let last = edge.len() - 1;
    let mid = edge[last / 2];
    let made_for = if !d.needs.perched && d.needs.landmark <= 15.0 && what < 0.34 {
        MoleFor::Landmark
    } else if what > 0.7 {
        MoleFor::Visitor
    } else {
        MoleFor::Light
    };
    let at = ((0.5 + 0.5 * side * share) * last as f32 + 0.5) as usize;
    let at = at.clamp(1, last - 1);
    let (a, b) = (edge[at - 1], edge[at + 1]);
    let run = unit([b[0] - a[0], b[1] - a[1]]);
    // Out over the water, and a step back onto the quay to start from.
    let out = unit([-run[1] + sway * run[0], run[0] + sway * run[1]]);
    let from = edge[at];
    let on = |along: f32| [from[0] + out[0] * along, from[1] + out[1] * along];
    let room = match made_for {
        MoleFor::Visitor => 13.5,
        MoleFor::Landmark => d.needs.landmark + 3.0,
        MoleFor::Light => 5.0,
    };
    let far = match made_for {
        // Near enough that the place stands large before the visitor.
        MoleFor::Visitor => room + 14.0 + 20.0 * share,
        _ => (reach * far).max(room + 32.0),
    };
    let line = if hooked && made_for != MoleFor::Landmark {
        // Before the place: its head looks at the middle of the quay.
        let head = [mid[0] + (from[0] - mid[0]) * 0.22, mid[1] + far + 3.0];
        let elbow = [
            from[0] * 0.92 + head[0] * 0.08,
            from[1] * 0.42 + head[1] * 0.58,
        ];
        vec![on(-5.0), on(8.0), elbow, head]
    } else {
        vec![on(-5.0), on(8.0), on(far * 0.55), on(far)]
    };
    d.mole(&line, half, room, over, made_for);
}

/// A little back from the strand, the water on one hand of its street.
fn ashore(d: &mut Draft, strand: &Strand) -> (Seat, Vec<Perch>) {
    let [hx, hz] = d.needs.place;
    let side = d.roll.side();
    let back = d.roll.between(16.0, 26.0);
    let middle = [side * -12.0, strand.at - back - hx];
    let over = d.roll.between(3.0, 5.0);
    let up = d.drama(22.0, 50.0);
    let skirt = up * 1.9 + d.needs.landmark + 8.0;
    let lean = d.roll.between(0.0, 0.5) * hx;
    let mut perch = None;
    if d.needs.perched {
        let at = [
            middle[0] + side * (hz + skirt + d.roll.between(8.0, 20.0)),
            middle[1] - lean,
        ];
        let foot = [middle[0] + side * (hz - 6.0), middle[1] - lean * 0.4];
        perch = Some((d.brow(at, up, [-side * 200.0, lean]), foot));
    }
    // Level past its near end too: the visitor lands before it.
    let line = [
        [middle[0] - side * (hz + 34.0 - hx).max(1.0), middle[1]],
        // Its far corners lie past a round end.
        [middle[0] + side * (hz - 0.62 * hx).max(1.0), middle[1]],
    ];
    d.pad(&line, 2.0 * hx + 14.0, 46.0, over, 0.8);
    let seat = Seat {
        frame: d.frame.sub(middle, [side, 0.0]),
        half: [hx, hz],
    };
    let round = d.roll.side();
    (seat, climb(d, perch, over, up, round))
}

/// The way onto the hill a landmark stands on, from its foot on the place's
/// ground, which lies `over` the sea and the hill's top `up`.
pub(super) fn climb(
    d: &mut Draft,
    perch: Option<(Perch, [f32; 2])>,
    over: f32,
    up: f32,
    side: f32,
) -> Vec<Perch> {
    perch
        .into_iter()
        .map(|(mut perch, foot)| {
            d.way_up(&mut perch, foot, over, up, side);
            perch
        })
        .collect()
}
