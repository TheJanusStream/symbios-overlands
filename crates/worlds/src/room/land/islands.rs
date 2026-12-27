//! Islands near enough to see each other: a chain of them joined by bars of
//! sand, a ring of low ones round a lagoon, or one large one under its
//! mountain with many small ones about it. The place stands on one; on some
//! of the others a handful of houses, on the rest whoever likes to be alone.
//!
//! The land's quiet ground is the sea's floor here, all of it under water:
//! what stands out of it was laid there.

use super::harbour::{Strand, depth, settle};
use super::{Draft, Land, Quiet};
use crate::seeded::LandKind;

type Point = [f32; 2];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Group {
    Chain,
    Ring,
    Brood,
}

/// How many shapes the land has before it takes no further island.
const ROOM: usize = 48;

/// How far under the sea the quiet ground's middle lies (m).
const FLOOR: f32 = 12.0;

pub(super) fn compose(mut d: Draft) -> Land {
    let wild = d.sliders.dramatic;
    let kinds = [
        (Group::Chain, 4),
        (Group::Ring, 5 - (3.0 * wild) as u32),
        (Group::Brood, 3 + (3.0 * wild) as u32),
    ];
    let group = d
        .roll
        .weighted(&kinds, |(_, weight)| weight)
        .map_or(Group::Chain, |(group, _)| group);
    let (strand, high) = match group {
        Group::Chain => chain(&mut d),
        Group::Ring => ring(&mut d),
        Group::Brood => brood(&mut d),
    };
    let (seat, perches) = settle(&mut d, &strand);
    let height = d.roll.between(5.0, 9.0);
    let quiet = Quiet {
        height,
        swells: d.roll.between(3.0, 4.5),
        sea: FLOOR + height * 0.5,
    };
    d.done(
        LandKind::Islands,
        quiet,
        FLOOR + height + high,
        vec![seat],
        perches,
    )
}

/// The place's island: a broad shelf, a mountain behind it, and how far the
/// shelf reaches to either side.
fn home(d: &mut Draft, at: f32, high: f32, peaks: usize) -> f32 {
    let [hx, hz] = d.needs.place;
    let (across, deep) = if d.at_water {
        (hx, depth(d))
    } else {
        (hz + 34.0, depth(d))
    };
    // The shelf, a beach round it.
    let shelf = deep + 74.0;
    let run = (across + 30.0 - shelf * 0.5).max(6.0);
    let tilt = d.roll.near(0.0, 18.0);
    let z = at - deep * 0.5 - 20.0;
    let over = d.roll.between(2.6, 4.2);
    d.pad(&[[-run, z + tilt], [run, z - tilt]], shelf, 36.0, over, 0.8);
    // Its mountain, off the middle.
    let lean = d.roll.near(0.0, 0.5) * across;
    let back = at - deep - 96.0;
    let mut line = vec![[lean - 60.0, back + 12.0], [lean, back - 14.0]];
    line.push([
        lean + d.roll.between(50.0, 110.0),
        back + d.roll.near(0.0, 16.0),
    ]);
    let (top, sides) = (d.roll.between(14.0, 34.0), d.roll.between(94.0, 122.0));
    d.hill(&line, top, sides, FLOOR * 0.7 + high);
    for k in 0..peaks {
        let x = lean + (k as f32 - 0.5 * peaks as f32) * d.roll.between(70.0, 110.0);
        let (foot, share) = (d.roll.between(60.0, 90.0), d.roll.between(0.25, 0.6));
        let off = d.roll.near(0.0, 24.0);
        d.hill(&[[x, back - off]], 8.0, foot, high * share);
    }
    run + shelf * 0.5
}

/// An island of its own at `at`, `half` metres to its beach, `high` over the
/// sea; ground for a few houses on it where it is `lived` on.
fn islet(d: &mut Draft, at: Point, half: f32, high: f32, lived: bool) {
    let (lie, long) = (
        d.roll.between(0.0, std::f32::consts::TAU),
        d.roll.between(0.1, 0.7) * half,
    );
    let run = [long * libm::sinf(lie), long * libm::cosf(lie)];
    let over = d.roll.between(1.8, 3.4);
    let ends = [
        [at[0] - run[0], at[1] - run[1]],
        [at[0] + run[0], at[1] + run[1]],
    ];
    let turn = d.roll.between(0.0, std::f32::consts::TAU);
    let off = half * if lived { 0.72 } else { 0.2 };
    let peak = [
        at[0] + off * libm::sinf(turn),
        at[1] + off * libm::cosf(turn),
    ];
    if half > 18.0 && !lived {
        // Nobody needs it level.
        d.hill(&ends, 1.5 * half, 0.5 * half + 26.0, FLOOR + 2.0 + over);
        d.hill(&[peak], 6.0, (half * 0.95).max(24.0), high);
    } else if half > 18.0 {
        d.pad(&ends, 2.0 * half, 26.0, over, 0.9);
        d.hill(&[peak], 6.0, (half * 0.95).max(24.0), high);
    } else {
        // A rock with a green top.
        d.hill(&[at], half, half + 16.0, FLOOR + high);
    }
    if lived && half > 30.0 {
        let here = [
            at[0] - 0.3 * half * libm::sinf(turn),
            at[1] - 0.3 * half * libm::cosf(turn),
        ];
        d.hamlet(here, [-here[0], -here[1]], 19.0, over + 0.5);
    }
}

/// A bar of sand from `a` to `b`, dry enough to walk, never quite straight.
fn bar(d: &mut Draft, a: Point, b: Point) {
    let bend = d.roll.near(0.0, 0.16);
    let mid = [
        (a[0] + b[0]) * 0.5 + (b[1] - a[1]) * bend,
        (a[1] + b[1]) * 0.5 - (b[0] - a[0]) * bend,
    ];
    let (wide, over) = (d.roll.between(9.0, 17.0), d.roll.between(1.1, 1.7));
    d.pad(&[a, mid, b], wide, 15.0, over, 0.6);
}

/// Islands in a bow across the sea, bars of sand from one to the next.
fn chain(d: &mut Draft) -> (Strand, f32) {
    let at = d.roll.between(6.0, 34.0);
    let high = d.drama(34.0, 105.0) * d.roll.between(0.85, 1.2);
    let half = home(d, at, high, 1);
    let deep = depth(d);
    let curl = d.roll.between(0.10, 0.5) * d.roll.side();
    for side in [-1.0, 1.0] {
        // From the shelf's end on outward, each a little further round.
        let mut from = [side * (half - 14.0), at - deep * 0.55];
        let mut heading: f32 = d.roll.near(0.0, 0.3);
        let mut x = half;
        for k in 0..3 {
            let (size, gap) = (d.roll.between(30.0, 54.0), d.roll.between(26.0, 62.0));
            let (up, joined, lived) = (
                high * d.roll.between(0.15, 0.7),
                d.roll.chance(if k == 0 { 0.9 } else { 0.55 }),
                d.roll.chance(0.65),
            );
            x += gap + size;
            let reach = gap + 1.6 * size + 14.0;
            let to = [
                from[0] + side * reach * libm::cosf(heading),
                from[1] + reach * libm::sinf(heading),
            ];
            heading += curl;
            if to[0].abs() > 430.0 || to[1].abs() > 430.0 || x > 460.0 {
                break;
            }
            islet(d, to, size, up, lived);
            if joined {
                bar(d, from, to);
            }
            from = to;
        }
    }
    loose(d, 13, at, high);
    (
        Strand {
            at,
            bend: d.roll.between(130.0, 300.0),
            reach: 96.0,
        },
        high,
    )
}

/// A ring of low islands round a lagoon, a rock in its middle.
fn ring(d: &mut Draft) -> (Strand, f32) {
    let [hx, _] = d.needs.place;
    let at = d.roll.between(-120.0, -88.0);
    let wide = d.roll.between(172.0, 205.0).max(hx * 1.25);
    let high = d.drama(16.0, 52.0) * d.roll.between(0.85, 1.2);
    let middle = [0.0, at + wide];
    home(d, at, high * 0.7, 2);
    // The ring's arcs, from the place's shelf round, a pass between two.
    let on = |turn: f32, out: f32| {
        [
            middle[0] + out * libm::sinf(turn),
            middle[1] - out * libm::cosf(turn),
        ]
    };
    let mut turn = (depth(d).max(1.3 * hx) + 40.0) / wide * 0.72;
    let end = std::f32::consts::TAU - turn;
    while turn < end - 0.25 {
        let (span, pass) = (d.roll.between(0.55, 1.15), d.roll.between(0.2, 0.42));
        let (broad, over) = (d.roll.between(26.0, 46.0), d.roll.between(1.7, 2.8));
        let (lived, dune) = (d.roll.chance(0.55), d.roll.between(3.0, 9.0));
        let to = (turn + span).min(end);
        let line: Vec<Point> = (0..6)
            .map(|k| {
                let t = turn + (to - turn) * k as f32 / 5.0;
                on(t, wide + 30.0 + d.roll.near(0.0, 9.0))
            })
            .collect();
        d.pad(&line, broad, 24.0, over, 0.8);
        d.hill(&[line[1], line[2]], 4.0, 20.0, dune);
        if lived {
            let here = line[3];
            let look = [middle[0] - here[0], middle[1] - here[1]];
            d.hamlet(here, look, 18.0, over + 0.4);
        }
        turn = to + pass;
    }
    // What the ring was the rim of.
    let rock = [
        d.roll.near(0.0, 40.0),
        middle[1] + d.roll.between(0.0, 46.0),
    ];
    let (size, up) = (d.roll.between(16.0, 34.0), high * d.roll.between(0.8, 1.5));
    islet(d, rock, size, up, size > 31.0);
    loose(d, 13, at, high);
    (
        Strand {
            at,
            bend: wide,
            reach: 84.0,
        },
        high * 1.2,
    )
}

/// One large island under its mountain, small ones all round.
fn brood(d: &mut Draft) -> (Strand, f32) {
    let at = d.roll.between(18.0, 52.0);
    let high = d.drama(62.0, 175.0) * d.roll.between(0.88, 1.12);
    let half = home(d, at, high, 3);
    // Two shoulders round the harbour.
    for side in [-1.0, 1.0] {
        let (up, foot) = (
            high * d.roll.between(0.12, 0.34),
            d.roll.between(46.0, 72.0),
        );
        let x = side * (half + d.roll.between(6.0, 34.0));
        let line = [
            [x * 0.96, at - depth(d) * 0.8],
            [x + side * 14.0, at + d.roll.between(-10.0, 40.0)],
        ];
        d.hill(&line, 18.0, foot, FLOOR + up);
    }
    let near = [
        d.roll.side() * (half + d.roll.between(104.0, 135.0)),
        at + d.roll.between(-60.0, 60.0),
    ];
    let (size, up) = (d.roll.between(34.0, 50.0), high * d.roll.between(0.1, 0.3));
    islet(d, near, size, up, true);
    if d.roll.chance(0.7) {
        bar(d, [near[0].signum() * (half - 12.0), at - 40.0], near);
    }
    loose(d, 16, at, high);
    (
        Strand {
            at,
            bend: d.roll.between(110.0, 200.0),
            reach: 100.0,
        },
        high,
    )
}

/// `n` islets on what is left of the sea, large ones among them, the way to
/// the harbour open; a great one with a mountain of its own; and shoals, the
/// sea pale over them.
fn loose(d: &mut Draft, n: usize, at: f32, high: f32) {
    let from = d.roll.between(0.0, std::f32::consts::TAU);
    let mut stood: Vec<(Point, f32)> = Vec::new();
    // Behind the place its mountain stands, before it lies its harbour.
    let deep = depth(d);
    let taken = |here: Point, size: f32| {
        (here[1] < at - deep && here[0].abs() < 230.0 + size)
            || (here[1] > at - deep && here[1] < at + 170.0 && here[0].abs() < 170.0 + size)
    };
    // The great one.
    let (turn, out) = (
        d.roll.side() * d.roll.between(0.35, 1.75),
        d.roll.between(345.0, 380.0),
    );
    let (size, up) = (
        d.roll.between(58.0, 82.0),
        high * d.roll.between(0.35, 0.75) + 8.0,
    );
    let here = [out * libm::sinf(turn), out * libm::cosf(turn)];
    if !taken(here, size) && d.shapes.len() < ROOM {
        islet(d, here, size, up, true);
        stood.push((here, size));
    }
    for k in 0..n {
        // The golden angle: none behind another, however many.
        let turn = from + 2.399_963 * k as f32 + d.roll.near(0.0, 0.2);
        let (out, big) = (d.roll.between(290.0, 440.0), d.roll.chance(0.5));
        let size = if big {
            d.roll.between(31.0, 50.0)
        } else {
            d.roll.between(7.0, 17.0)
        };
        let up = if big {
            high * d.roll.between(0.1, 0.4)
        } else {
            d.drama(8.0, 38.0) * d.roll.between(0.5, 1.3)
        };
        let lived = d.roll.chance(0.25);
        let here = [out * libm::sinf(turn), out * libm::cosf(turn)];
        let hit = stood
            .iter()
            .any(|&(other, half)| super::apart(other, here) < half + size + 34.0);
        if !taken(here, size) && !hit && d.shapes.len() < ROOM {
            islet(d, here, size, up, lived);
            stood.push((here, size));
        }
    }
    for _ in 0..6 {
        let (turn, out) = (
            d.roll.between(0.0, std::f32::consts::TAU),
            d.roll.between(240.0, 460.0),
        );
        let here = [out * libm::sinf(turn), out * libm::cosf(turn)];
        let (wide, sides) = (d.roll.between(20.0, 70.0), d.roll.between(40.0, 70.0));
        let under = d.roll.between(1.8, 3.6);
        if !taken(here, wide * 0.5) && d.shapes.len() < ROOM {
            d.hill(&[here], wide, sides, FLOOR - under);
        }
    }
}
