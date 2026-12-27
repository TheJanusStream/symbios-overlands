//! Two roads and a market where they cross: a wide place that nobody drew
//! with a ruler, full of stalls, buildings that matter at its corners, and
//! four arms of which no two are alike.

use super::style::{Front, Style};
use super::{Lot, Row, Side, Site, Town, Use, along, length};
use crate::room::layout::Layout;
use crate::seeded::Sliders;

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    let more = if style.perched {
        0.0
    } else {
        style.landmark.radius
    };
    [
        80.0 + 52.0 * sliders.settled,
        74.0 + 48.0 * sliders.settled + more * 0.5,
    ]
}

/// An arm of the crossing.
struct Arm {
    /// Seat points, from the market out.
    own: Vec<[f32; 2]>,
    width: f32,
    paved: bool,
    row: Row,
}

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let [hx, hz] = s.seat.half;
    let settled = s.sliders.settled;
    let perched = s.perched();
    let radius = if perched {
        9.0
    } else {
        s.style.landmark.radius
    };

    // The market: two oblongs over each other, one of them turned and off to
    // a side, so that its edge has corners nobody planned.
    let at = [s.roll.near(0.0, 6.0), -hz * s.roll.between(0.02, 0.14)];
    let half = [
        s.roll.between(19.0, 25.0) + 7.0 * settled,
        s.roll.between(14.0, 19.0) + 5.0 * settled,
    ];
    let wing = s.roll.side();
    let (over, lean, long, deep) = (
        s.roll.between(0.55, 0.85),
        s.roll.near(0.0, 0.32),
        s.roll.between(0.5, 0.75),
        s.roll.between(0.75, 1.0),
    );
    let main = s.square(at, half);
    let second = Lot {
        frame: s.frame(
            [
                at[0] + wing * half[0] * over,
                at[1] + half[1] * (over - 0.45),
            ],
            [lean, -1.0],
        ),
        half: [half[0] * long, half[1] * deep],
    };
    s.squares.push(second);
    s.take(second, super::CLEAR);

    // The landmark at the far side, not in the middle of it: the road ahead
    // goes out past it.
    let pass = -wing;
    let stop = [at[0] - pass * radius * 0.35, at[1] - half[1] - radius - 2.5];
    if !perched {
        s.landmark(stop, [pass * 0.12, 1.0]);
    }

    // The four roads. Each takes the same dice, whatever they say.
    let broad = (s.style.look.broad * 0.8).clamp(5.0, 11.0);
    let lane = 3.6 + 1.2 * settled;
    let close = |filled: f32| Row {
        filled,
        ragged: 0.8,
        ..Row::close(Front::Street)
    };
    let loose = |filled: f32| Row {
        filled,
        ..Row::open(Front::Street)
    };
    let mut arms = Vec::new();
    // In from the visitor's side: broad and built up.
    let (bend, gate) = (s.roll.near(0.0, 8.0), s.roll.near(0.0, 9.0));
    arms.push(Arm {
        own: vec![
            [at[0] + gate * 0.3, at[1] + half[1] - 1.0],
            [at[0] + bend, (at[1] + half[1] + hz) * 0.5],
            [at[0] + gate, hz - 1.0],
        ],
        width: broad,
        paved: true,
        row: close((0.6 + 0.5 * settled).min(1.0)),
    });
    // To one hand the old road, broad, slanting and straight; to the other a
    // crooked lane.
    let (slant, crook) = (s.roll.near(0.0, 0.42), s.roll.between(12.0, 26.0));
    let hook = s.roll.side();
    for (to, old) in [(wing, true), (-wing, false)] {
        let from = [at[0] + to * (half[0] - 1.0), at[1] + s.roll.near(0.0, 5.0)];
        let end = to * (hx - 4.0);
        let own = if old {
            vec![from, [end, from[1] + slant * (end - from[0]).abs()]]
        } else {
            vec![
                from,
                [
                    from[0] + (end - from[0]) * 0.35,
                    from[1] + hook * crook * 0.2,
                ],
                [from[0] + (end - from[0]) * 0.62, from[1] + hook * crook],
                [end * 0.96, from[1] + hook * crook * 1.25],
            ]
        };
        arms.push(Arm {
            own,
            width: if old { broad * 0.85 } else { lane },
            paved: old || settled > 0.5,
            row: if old {
                close(0.45 + 0.55 * settled)
            } else {
                loose(0.3 + 0.65 * settled)
            },
        });
    }
    // And on past the landmark, soon among fields.
    let out = at[0] + pass * (radius * 0.75 + 7.0);
    let foot = perched.then(|| s.seat.frame.own(s.land.perches[0].way[0]));
    let last = foot.unwrap_or([out + pass * 9.0, -hz - 2.0]);
    let own = if perched {
        vec![
            [at[0], at[1] - half[1] + 1.0],
            [
                at[0] * 0.5 + last[0] * 0.5,
                (at[1] - half[1] + last[1]) * 0.5,
            ],
            last,
        ]
    } else {
        vec![
            [at[0] + pass * (half[0] * 0.6), at[1] - half[1] + 1.0],
            [out, stop[1] + radius * 0.3],
            [out, stop[1] - radius * 0.7],
            last,
        ]
    };
    arms.push(Arm {
        own,
        width: lane,
        paved: settled > 0.7,
        row: Row {
            front: Front::Edge,
            ..loose(0.15 + 0.6 * settled)
        },
    });
    let lines: Vec<_> = arms
        .iter()
        .map(|arm| s.street(&arm.own, arm.width, arm.paved))
        .collect();

    // The visitor stands at the market's mouth, stalls before them, or some
    // way down the street to it.
    let near = s.roll.chance(0.6);
    let (short, distant) = (s.roll.between(3.0, 9.0), s.roll.between(26.0, 38.0));
    let down = (if near { short } else { distant }).min(length(&lines[0]) - 17.0);
    let landing = along(&lines[0], down).0;
    let toward = if perched {
        s.out([at[0], at[1] - half[1]])
    } else {
        s.out([stop[0] * 0.6 + at[0] * 0.4, stop[1]])
    };
    let layout = s
        .roll
        .pick(&[Layout::Rise, Layout::Forecourt, Layout::Foot]);
    let gate_right = s.roll.side() > 0.0;
    let arrival = s.arrival(landing, toward, layout, gate_right);

    // Buildings that matter at the corners, the first beside the landmark.
    let ends = [(-pass, -1.0), (wing, 1.0), (-wing, 1.0), (pass, -1.0)];
    for (k, (x, z)) in ends.into_iter().enumerate() {
        let room = s.roll.between(8.0, 11.5);
        let (more, wide) = (
            s.roll.between(1.5, 4.0),
            if k == 1 { 1.0 + over * 0.5 } else { 1.0 },
        );
        let spot = [
            at[0] + x * (half[0] * wide + room * 0.4 + more),
            at[1] + z * (half[1] + room + more),
        ];
        if k < 3 || settled > 0.4 {
            s.stand(spot, [-x * 0.35, -z], 4.5, room);
        }
    }

    // Houses round the market, then out along the arms.
    let round = Row {
        gap: (0.8, 2.0),
        ..Row::close(Front::Square)
    };
    s.round_square(main, round);
    s.round_square(second, round);
    for (arm, line) in arms.iter().zip(&lines) {
        for side in Side::BOTH {
            s.row(line, arm.width, side, arm.row);
        }
    }

    // The stalls stand in lines, as people set them up: two or three rows
    // across the place, a gap where the roads run through.
    s.thing(
        [at[0] + wing * half[0] * 0.3, at[1]],
        [0.0, 1.0],
        3.2,
        Use::Centre,
    );
    let rows = s.roll.count(3, 4);
    let (slope, step) = (s.roll.near(0.0, 0.18), s.roll.between(4.7, 5.6));
    let share = (0.62 + 0.3 * settled + 0.2 * s.sliders.lively) * s.style.look.stalls;
    for k in 0..rows {
        let z = at[1] + half[1] * ((k as f32 + 0.5) / rows as f32 * 1.7 - 0.85);
        let mut x = -half[0] + 3.4;
        while x < half[0] - 3.0 {
            let (jx, jz, here) = (s.roll.near(0.0, 0.7), s.roll.near(0.0, 0.8), s.roll.unit());
            let turn = s.roll.near(0.0, 0.16);
            let spot = [at[0] + x + jx, z + slope * x + jz];
            // The way in stays open to the eye and the feet.
            let open = (spot[0] - at[0]).abs() < broad * 0.5 + 1.2;
            if here < share && !open {
                let face = if k % 2 == 0 { 1.0 } else { -1.0 };
                s.thing(spot, [turn, face], 1.95, Use::Market);
            }
            x += step;
        }
    }
    // In the wing somebody has put up sails for shade, and a few more stand
    // any way round.
    for _ in 0..2 + (2.0 * settled) as usize {
        let (x, z, turn) = (
            s.roll.near(0.0, 0.75) * second.half[0],
            s.roll.near(0.0, 0.7) * second.half[1],
            s.roll.near(0.0, 0.5),
        );
        let frame = second.frame.sub([x, z], [turn, 1.0]);
        if main.off(frame.at) > 2.0 {
            s.thing_at(frame, 3.2, Use::Sail);
        }
    }
    for _ in 0..2 + (4.0 * settled) as usize {
        let (x, z, turn) = (
            s.roll.near(0.0, 0.8) * second.half[0],
            s.roll.near(0.0, 0.7) * second.half[1],
            s.roll.near(0.0, 3.0),
        );
        let frame = second
            .frame
            .sub([x, z], [libm::sinf(turn), libm::cosf(turn)]);
        if main.off(frame.at) > 1.0 {
            s.thing_at(frame, 1.95, Use::Market);
        }
    }

    s.arch(&lines[0], broad, 4.0);
    s.arch(&lines[1], arms[1].width, 5.0);
    for (k, (arm, line)) in arms.iter().zip(&lines).enumerate() {
        s.wayside(line, arm.width, if k == 0 { 13.0 } else { 21.0 });
    }
    if broad >= 8.0 {
        s.kerbs(&lines[0], broad, 24.0);
        s.kerbs(&lines[1], arms[1].width, 28.0);
    }
    s.yards(0.45);
    s.gardens(0.4);
    for (arm, line) in arms.iter().zip(&lines).skip(1) {
        s.avenue(line, arm.width, 13.0);
    }
    s.done(arrival)
}

#[cfg(test)]
mod tests {
    use crate::seeded::PlaceKind;

    /// A crossroads has its houses, its ways and its arrival on every land.
    #[test]
    fn it_stands_everywhere() {
        super::super::proof::holds(PlaceKind::Crossroads, 0..120, 8);
    }
}
