//! A village round its square: a street comes in from the visitor's side,
//! houses in rows on both hands, opens into a square with something in its
//! middle and stalls round it, and lanes go on to the sides and up to the
//! great house.

use super::style::{Front, Style};
use super::{Row, Side, Site, Town, Use, along, length};
use crate::room::layout::Layout;
use crate::seeded::Sliders;

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    let more = if style.perched {
        0.0
    } else {
        style.landmark.radius
    };
    [
        84.0 + 46.0 * sliders.settled,
        74.0 + 34.0 * sliders.settled + more * 0.6,
    ]
}

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let [hx, hz] = s.seat.half;
    let wealth = s.sliders.settled;
    let half = [
        s.roll.between(13.0, 17.0) + 5.0 * wealth,
        s.roll.between(11.0, 15.0) + 4.0 * wealth,
    ];
    // The square lies a little ahead of the middle, so that the street to it
    // is the longest.
    let at = [s.roll.near(0.0, 8.0), -hz * s.roll.between(0.12, 0.26)];
    let square = s.square(at, half);
    let perched = s.perched();

    // The great house at the head of the square, where no hill has it.
    let radius = s.style.landmark.radius;
    if !perched {
        s.landmark([at[0], at[1] - half[1] - radius - 3.0], [0.0, 1.0]);
    }

    // The street in, never quite straight.
    let width = 5.0 + 1.6 * wealth;
    let bend = s.roll.near(0.0, 9.0);
    let gate = [at[0] + s.roll.near(0.0, 10.0), hz + 4.0];
    let main = s.street(
        &[
            gate,
            [
                (gate[0] + at[0]) * 0.5 + bend,
                (gate[1] + at[1] + half[1]) * 0.5,
            ],
            [at[0], at[1] + half[1] - 1.0],
        ],
        width,
        true,
    );

    // Lanes to both sides, from the square's edges.
    let mut lanes = vec![(main.clone(), width, Front::Street)];
    for side in [-1.0, 1.0] {
        let (dz, turn) = (s.roll.near(0.0, half[1] * 0.35), s.roll.near(0.0, 22.0));
        let start = [at[0] + side * (half[0] - 1.0), at[1] + dz];
        let end = [
            at[0] + side * (hx - 4.0).max(half[0] + 24.0),
            at[1] + dz + turn,
        ];
        let middle = [
            (start[0] + end[0]) * 0.5,
            start[1] + turn * s.roll.between(0.05, 0.4),
        ];
        let lane = s.street(&[start, middle, end], 4.0 + wealth, wealth > 0.45);
        lanes.push((lane, 4.0 + wealth, Front::Street));
    }
    // And one on ahead: up to the great house, or past it out to the fields.
    let on = if perched {
        let foot = s.seat.frame.own(s.land.perches[0].way[0]);
        vec![
            [at[0], at[1] - half[1] + 1.0],
            [
                at[0] * 0.6 + foot[0] * 0.4,
                (at[1] - half[1]) * 0.55 + foot[1] * 0.45,
            ],
            foot,
        ]
    } else {
        let side = s.roll.side();
        let past = at[0] + side * (radius + 7.0);
        vec![
            [at[0] + side * (half[0] - 2.0), at[1] - half[1] + 1.0],
            [past, at[1] - half[1] - radius],
            [past + side * 6.0, -hz - 6.0],
        ]
    };
    let ahead = s.street(&on, 4.0 + wealth, wealth > 0.6);
    lanes.push((ahead, 4.0 + wealth, Front::Edge));

    // The visitor stands before the first houses, looking up the street.
    let back = s.roll.between(12.0, 18.0);
    let landing = {
        let (start, run) = along(&main, 0.0);
        [start[0] - run[0] * back, start[1] - run[1] * back]
    };
    s.way(vec![landing, main[0]], width * 0.8, wealth > 0.45);
    let gate_right = s.roll.side() > 0.0;
    let toward = along(&main, length(&main) * 0.6).0;
    let arrival = s.arrival(landing, toward, Layout::Forecourt, gate_right);

    // Two buildings of the theme's own where the lanes leave the square, a
    // third at the far end of one: before the rows, which take what is left.
    let corner = s.roll.side();
    for (side, out, down) in [
        (corner, half[0] + 13.0, half[1] + 13.0),
        (-corner, half[0] + 13.0, -half[1] - 13.0),
    ] {
        let spot = [at[0] + side * out, at[1] + down];
        s.stand(spot, [-side, -down * 0.02], 5.0, 11.0);
    }
    let end = lanes[1 + usize::from(corner > 0.0)].0.clone();
    if wealth > 0.3 {
        let (tip, run) = along(&end, length(&end));
        let spot = [tip[0] + run[0] * 13.0, tip[1] + run[1] * 13.0];
        let own = s.seat.frame.own(spot);
        let back = s.seat.frame.own([spot[0] - run[0], spot[1] - run[1]]);
        s.stand(own, [back[0] - own[0], back[1] - own[1]], 5.0, 12.0);
    }

    // Houses: close round the square, close along the street in, opener
    // along the lanes, few on the way out.
    s.round_square(square, Row::close(Front::Square));
    for (k, (line, width, front)) in lanes.iter().enumerate() {
        let row = match k {
            0 => Row {
                ragged: 0.8,
                ..Row::close(*front)
            },
            1 | 2 => Row {
                filled: 0.6 + 0.4 * wealth,
                gap: (1.4, 6.5 - 3.0 * wealth),
                ..Row::open(*front)
            },
            _ => Row {
                filled: 0.3 + 0.4 * wealth,
                to: length(line) * 0.7,
                ..Row::open(*front)
            },
        };
        for side in Side::BOTH {
            s.row(line, *width, side, row);
        }
    }

    // What stands about.
    s.thing(at, [0.0, 1.0], 3.4, Use::Centre);
    let round = 3 + (4.0 * wealth) as usize;
    for k in 0..round {
        let turn = (k as f32 + s.roll.between(0.1, 0.9)) / round as f32 * std::f32::consts::TAU;
        let out = [libm::sinf(turn), libm::cosf(turn)];
        let spot = [
            at[0] + out[0] * (half[0] - 4.2),
            at[1] + out[1] * (half[1] - 4.2),
        ];
        // The street in stays open to the eye.
        if out[1] > 0.0 && (spot[0] - at[0]).abs() < width * 0.5 + 2.0 {
            continue;
        }
        s.thing(spot, [-out[0], -out[1]], 2.0, Use::Market);
    }
    for (k, (line, width, _)) in lanes.iter().enumerate() {
        let stride = if k == 0 { 15.0 } else { 24.0 };
        s.wayside(line, *width, stride);
    }
    s.yards(0.4);
    s.gardens(0.45);
    for (line, width, _) in &lanes[1..] {
        s.avenue(line, *width, 14.0);
    }

    s.done(arrival)
}
