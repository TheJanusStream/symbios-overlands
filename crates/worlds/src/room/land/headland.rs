//! A headland between two bays: land at the visitor's back that narrows out
//! into the sea, cliffs round its end, and on its point - or over the town -
//! what the place is known for.
//!
//! A place that is built along the water lies in the crook of it, in the bay
//! on one side, the headland's back and its point at the end of the quay.

use super::harbour::{Strand, climb, depth, open_sea, quay};
use super::{Draft, Land, Perch, Quiet, Seat};
use crate::seeded::LandKind;

pub(super) fn compose(mut d: Draft) -> Land {
    let high = d.drama(34.0, 98.0) * d.roll.between(0.85, 1.15);
    let (seat, perches) = if d.at_water {
        crook(&mut d, high)
    } else {
        tongue(&mut d, high)
    };
    let height = d.roll.between(12.0, 17.0);
    let quiet = Quiet {
        height,
        swells: d.roll.between(2.2, 3.2),
        sea: height * d.roll.between(0.14, 0.22),
    };
    d.done(
        LandKind::Headland,
        quiet,
        height + high * 1.25,
        vec![seat],
        perches,
    )
}

/// The place on the headland's back, its street out to the point.
fn tongue(d: &mut Draft, high: f32) -> (Seat, Vec<Perch>) {
    let [hx, hz] = d.needs.place;
    let at = d.roll.between(20.0, 60.0);
    let up = d.drama(28.0, 62.0);
    let skirt = up * 1.9 + d.needs.landmark + 8.0;
    let out = d.roll.between(10.0, 46.0);
    let sway = d.roll.near(0.0, 56.0);
    let point = [sway, at - hz - skirt - out];
    let room = d.needs.landmark + 5.0;
    let end = (point[1] - room - d.roll.between(16.0, 46.0)).max(-420.0);

    // The land behind the visitor, high to one side.
    let tall = d.roll.side();
    for side in [-1.0, 1.0] {
        let share = if side == tall {
            d.roll.between(0.8, 1.1)
        } else {
            d.roll.between(0.25, 0.6)
        };
        let line = [
            [side * d.roll.between(140.0, 190.0), at + hz + 170.0],
            [
                side * d.roll.between(280.0, 330.0),
                at + hz + d.roll.between(170.0, 220.0),
            ],
            [side * 450.0, at + hz + d.roll.between(140.0, 220.0)],
        ];
        let (top, sides) = (d.roll.between(16.0, 40.0), d.roll.between(92.0, 124.0));
        d.hill(&line, top, sides, high * share);
    }
    // The headland's own rise: shoulders on both sides of the way, whose
    // outer halves the sea has taken.
    let perched = d.needs.perched;
    for side in [-1.0, 1.0] {
        let (share, foot) = (d.roll.between(0.3, 0.75), d.roll.between(52.0, 74.0));
        let line = [
            [side * (hx + d.roll.between(40.0, 58.0)), at - hz * 0.4],
            [side * (hx * 0.6 + 52.0), at - hz - 40.0],
            [sway + side * (room + 44.0), point[1] + 6.0],
        ];
        if d.roll.chance(0.75) {
            d.hill(&line, 12.0, foot, high * share);
        }
    }
    if !perched {
        // Nothing stands on the point but the point.
        let line = [
            [sway * 0.4, at - hz - 74.0],
            [sway, point[1]],
            [sway * 1.1, end + 18.0],
        ];
        let (top, foot) = (d.roll.between(26.0, 60.0), d.roll.between(60.0, 88.0));
        d.hill(&line, top, foot, high * d.sliders.dramatic.max(0.5));
    }

    // The two bays, and the open sea round the point.
    let deep = d.roll.between(18.0, 24.0);
    let cliff = d.roll.between(18.0, 30.0);
    for side in [-1.0, 1.0] {
        let near = hx + d.roll.between(50.0, 96.0);
        let neck = (sway * side).max(0.0) + room + d.roll.between(26.0, 62.0);
        let far = 150.0;
        let line = [
            [
                side * (near + d.roll.between(70.0, 150.0) + far),
                at + hz + 40.0,
            ],
            [side * (near + far), at + 10.0],
            [side * ((near + neck) * 0.5 + 18.0 + far), at - hz - 30.0],
            [side * (neck + far), point[1] + 20.0],
            [side * (neck * 0.6 + far), end - 20.0],
        ];
        d.bay(&line, 2.0 * far, cliff, deep);
        // Out to the world's edge.
        d.bay(
            &[[side * 430.0, at - 10.0], [side * 420.0, -440.0]],
            240.0,
            60.0,
            deep,
        );
    }
    let wide = 2.0 * (450.0 + end);
    d.bay(
        &[[-420.0, -450.0], [420.0, -450.0]],
        wide.max(40.0),
        cliff,
        deep,
    );
    let stacks = d.roll.count(1, 4);
    for _ in 0..stacks {
        let (turn, off) = (d.roll.near(0.0, 1.3), d.roll.between(44.0, 110.0));
        let here = [
            sway + off * libm::sinf(turn),
            (end - off * libm::cosf(turn)).max(-455.0),
        ];
        let tall = d.drama(10.0, 34.0) * d.roll.between(0.6, 1.3);
        d.stack(here, deep * 0.8, tall);
    }

    let foot = [sway * 0.2, at - hz + 6.0];
    let perch = perched.then(|| (d.brow(point, up, [0.0, 200.0]), foot));
    let over = d.roll.between(6.0, 13.0);
    // Level out before the place too, where the visitor lands.
    let (short, long) = (hx.min(hz + 14.0), hx.max(hz + 14.0));
    // Its corners lie past the round ends.
    let run = long - 0.62 * short;
    let line = if hx > hz + 14.0 {
        [[-run - 1.0, at + 10.0], [run + 1.0, at + 10.0]]
    } else {
        [[0.0, at + 10.0 - run - 1.0], [0.0, at + 10.0 + run + 1.0]]
    };
    d.pad(&line, 2.0 * short + 14.0, 44.0, over, 0.7);
    let seat = Seat {
        frame: d.frame.sub([0.0, at], [0.0, -1.0]),
        half: [hx, hz],
    };
    let side = d.roll.side();
    (seat, climb(d, perch, over, up, side))
}

/// The place in the bay beside it.
fn crook(d: &mut Draft, high: f32) -> (Seat, Vec<Perch>) {
    let [hx, _] = d.needs.place;
    let side = d.roll.side();
    let at = d.roll.between(-56.0, -18.0);
    let wide = d.roll.between(135.0, 200.0).max(hx);
    let deep = d.roll.between(18.0, 24.0);
    // Its back: from the hills behind the place out past the quay's end.
    let neck = side * (hx + d.roll.between(108.0, 150.0)).min(300.0);
    let end = at + d.roll.between(270.0, 350.0);
    let lean = side * d.roll.between(-30.0, 26.0);
    let spine = [
        [neck * 0.98, at - 210.0],
        [neck + side * 10.0, at - 60.0],
        [neck + lean * 0.4, at + 90.0],
        [neck + lean, end - 60.0],
    ];
    let (top, sides) = (d.roll.between(24.0, 46.0), d.roll.between(74.0, 98.0));
    let share = d.roll.between(0.55, 0.85);
    d.hill(&spine, top, sides, high * share);
    let (crest, up) = (d.roll.between(56.0, 80.0), high * d.roll.between(0.3, 0.6));
    d.hill(&[[neck + lean, end - 74.0]], 30.0, crest, up);
    // The hills behind, lower to the far side.
    let back = (at - depth(d) - 116.0).max(-430.0);
    let hills = [
        [neck * 1.1, back + 24.0],
        [0.0, back - d.roll.between(0.0, 30.0)],
        [-side * 220.0, back + d.roll.near(0.0, 24.0)],
        [-side * 430.0, back + 40.0],
    ];
    let (top, sides) = (d.roll.between(20.0, 48.0), d.roll.between(104.0, 132.0));
    d.hill(
        &hills,
        top,
        sides,
        high * d.sliders.dramatic.max(0.35) + 14.0,
    );
    d.rolling(4, hx + 120.0);
    // The far horn of the bay, low.
    let horn = -side * (hx + d.roll.between(150.0, 190.0)).min(360.0);
    let (up, foot) = (high * d.roll.between(0.2, 0.45), d.roll.between(56.0, 84.0));
    let along = d.roll.between(70.0, 130.0);
    d.hill(
        &[[horn, at - 40.0], [horn * 1.04, at + along]],
        22.0,
        foot,
        up,
    );

    // The sea before them, the place's bay, and the bay past the headland.
    open_sea(d, end + 24.0);
    let cliff = d.roll.between(18.0, 30.0);
    d.bay(&[[0.0, at + wide]], 2.0 * wide - 16.0, 36.0, deep);
    let far = [[horn * 0.45, at + wide + 120.0], [neck * 0.42, end - 30.0]];
    d.bay(&far, 190.0, cliff, deep);
    d.bay(
        &[
            [neck + side * 210.0, at + 60.0],
            [neck + side * 190.0, end + 40.0],
        ],
        230.0,
        cliff,
        deep,
    );
    d.bay(
        &[
            [horn - side * 150.0, at + 110.0],
            [horn - side * 110.0, end + 40.0],
        ],
        190.0,
        40.0,
        deep,
    );
    let stacks = d.roll.count(1, 4);
    for _ in 0..stacks {
        let here = [
            neck + lean + d.roll.near(0.0, 60.0),
            (end + d.roll.between(30.0, 110.0)).min(450.0),
        ];
        let tall = d.drama(10.0, 34.0) * d.roll.between(0.6, 1.3);
        d.stack(here, deep * 0.8, tall);
    }
    let strand = Strand {
        at,
        bend: wide,
        reach: 100.0,
    };
    quay(d, &strand, Some(side))
}
