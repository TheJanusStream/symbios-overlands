//! A great house on high ground and the town at its foot. The town is small
//! and close, shut to the outside by a row of houses that stand wall to wall
//! with their backs out. Its one street goes in through a gap in that row,
//! straight at the great house over the roofs, to a market where the way up
//! begins.
//!
//! Three towns: the market at the foot of the hill, with a lane bowing out to
//! either hand; the market behind the gate, and a crescent of houses along
//! the hill's foot; and one long avenue with lanes across it.

use super::style::{Front, Style};
use super::{Arrival, Lot, Row, Side, Site, Town, Use, along, length};
use crate::room::land::Frame;
use crate::room::layout::Layout;
use crate::seeded::Sliders;

/// How far before the town the visitor stands (m).
const BEFORE: f32 = 25.0;

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    // On a land without high ground the great house stands at the town's own
    // head.
    let more = if style.perched {
        0.0
    } else {
        style.landmark.radius
    };
    [
        68.0 + 44.0 * sliders.settled,
        50.0 + 22.0 * sliders.settled + more,
    ]
}

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let [hx, hz] = s.seat.half;
    let wealth = s.sliders.settled;
    let manner = s.roll.count(0, 2);
    let perched = s.perched();
    let radius = s.style.landmark.radius;

    // The great house, and the line the town is laid out along: from where
    // the visitor stands straight to it.
    let house = if perched {
        s.seat.frame.own(s.land.perches[0].frame.at)
    } else {
        [s.roll.near(0.0, 8.0), -hz + radius]
    };
    let back = if perched {
        -hz
    } else {
        house[1] + radius + 1.0
    };
    let from = [
        (house[0] + s.roll.near(0.0, 30.0)).clamp(-hx * 0.3, hx * 0.3),
        hz + BEFORE,
    ];
    let axis = |z: f32| {
        let share = (from[1] - z) / (from[1] - house[1]);
        [from[0] + (house[0] - from[0]) * share, z]
    };
    if !perched {
        s.landmark(house, [0.0, 1.0]);
    }

    let half = match manner {
        2 => [
            s.roll.between(10.0, 12.0) + 3.0 * wealth,
            s.roll.between(15.0, 19.0) + 5.0 * wealth,
        ],
        _ => [
            s.roll.between(14.0, 18.0) + 5.0 * wealth,
            s.roll.between(9.0, 11.0) + 3.0 * wealth,
        ],
    };
    let market = match manner {
        // Room for one row of houses between it and the hill.
        0 => axis(back + half[1] + 17.0),
        1 => axis(hz - 38.0 - half[1]),
        _ => axis((back + hz) * 0.5 - 8.0),
    };
    let square = s.square(market, half);

    let width = 5.4 + 1.6 * wealth;
    let main = s.street(
        &[axis(hz + 3.0), axis(market[1] + half[1] - 1.0)],
        width,
        true,
    );
    let mut lanes: Vec<(Vec<[f32; 2]>, f32, Row)> = Vec::new();
    let close = Row {
        ragged: 0.6,
        ..Row::close(Front::Street)
    };
    let loose = Row {
        gap: (1.2, 6.0 - 3.5 * wealth),
        filled: 0.6 + 0.4 * wealth,
        ragged: 1.4,
        ..Row::close(Front::Street)
    };
    lanes.push((main.clone(), width, close));

    // The lane inside the outer row, bent back at its ends round the town.
    let gate = axis(hz - 17.5);
    let ends = (hx - 12.0) * s.roll.between(0.82, 1.0);
    let wall = s.street(
        &[
            [-ends, hz - 40.0],
            [-ends * 0.62, hz - 22.0],
            gate,
            [ends * 0.62, hz - 22.0],
            [ends, hz - 40.0],
        ],
        3.6,
        wealth > 0.5,
    );

    let paved = wealth > 0.4;
    let narrow = 4.2 + wealth;
    match manner {
        0 => {
            // Two arms from the market, bowed forward round the town.
            for side in [-1.0, 1.0] {
                let out = s.roll.between(0.9, 1.0) * (hx - 6.0);
                let dip = s.roll.between(6.0, 20.0);
                let arm = [
                    [market[0] + side * (half[0] - 1.0), market[1]],
                    [side * out * 0.66, market[1] + dip * 0.35],
                    [side * out, market[1] + dip],
                ];
                let line = s.street(&arm, narrow, paved);
                lanes.push((line, narrow, loose));
            }
        }
        1 => {
            // The crescent along the hill's foot, and a short street to it.
            let z = back + 22.0;
            let out = hx - 6.0;
            let sweep = s.roll.between(16.0, 30.0);
            let line = s.street(
                &[
                    [-out, z + sweep],
                    [-out * 0.55, z + sweep * 0.25],
                    axis(z),
                    [out * 0.55, z + sweep * 0.25],
                    [out, z + sweep],
                ],
                narrow,
                paved,
            );
            lanes.push((line, narrow, loose));
            let up = s.street(&[axis(market[1] - half[1] + 1.0), axis(z)], width, true);
            lanes.push((up, width, close));
        }
        _ => {
            // On through the market to the foot, and a lane across.
            let up = s.street(
                &[axis(market[1] - half[1] + 1.0), axis(back + 8.0)],
                width,
                true,
            );
            lanes.push((up, width, close));
            for side in [-1.0, 1.0] {
                let z = market[1] + s.roll.near(0.0, half[1] * 0.4);
                let slant = s.roll.near(0.0, 12.0);
                let arm = [
                    [market[0] + side * (half[0] - 1.0), z],
                    [side * (hx - 6.0), z + slant],
                ];
                let line = s.street(&arm, narrow, paved);
                lanes.push((line, narrow, loose));
            }
        }
    }

    // To where the way up begins.
    let climb = perched.then(|| s.seat.frame.own(s.land.perches[0].way[0]));
    if let Some(foot) = climb {
        let start = match manner {
            1 => axis(back + 22.0),
            2 => axis(back + 9.0),
            _ if (foot[0] - market[0]).abs() > half[0] => {
                let side = (foot[0] - market[0]).signum();
                [
                    market[0] + side * (half[0] - 1.5),
                    market[1] - half[1] * 0.6,
                ]
            }
            _ => [market[0], market[1] - half[1] + 1.0],
        };
        s.street(&[start, foot], 4.5, paved);
    }

    // Where the visitor stands, and the open ground round them.
    let run = crate::room::land::unit([main[1][0] - main[0][0], main[1][1] - main[0][1]]);
    let landing = s.before(main[0], run, BEFORE - 3.0);
    s.way(vec![landing, main[0]], width * 0.8, true);
    let toward = s.out(axis(hz * 0.2));
    let court = Frame::new(landing, [toward[0] - landing[0], toward[1] - landing[1]]);
    s.keep(Lot {
        frame: court.sub([0.0, -3.0], [0.0, -1.0]),
        half: [19.0, 15.0],
    });

    // A large building at the market, two more at the town's ends.
    let corner = s.roll.side();
    let beside = [
        market[0] + corner * (half[0] + 12.0),
        market[1] - half[1] - 2.0,
    ];
    s.stand(beside, [-corner, 0.4], 5.0, 11.0);
    for side in [corner, -corner] {
        let at = [side * (hx - 14.0), hz * s.roll.near(0.0, 0.16)];
        s.stand(at, [-side, 0.25], 5.0, 12.0);
    }

    // The outer row first: it is the town's wall, and has no gaps.
    let outer = Row {
        gap: (0.0, 0.5),
        ..Row::close(Front::Street)
    };
    for side in Side::BOTH {
        // Outside is where the visitor is.
        let (spot, run) = along(&wall, length(&wall) * 0.5);
        let out = side.out(run);
        let aim = [landing[0] - spot[0], landing[1] - spot[1]];
        if out[0] * aim[0] + out[1] * aim[1] > 0.0 {
            s.row(&wall, 3.6, side, outer);
        }
    }
    // The gate in it, over the street.
    let through = length(&[main[0], s.out(gate)]);
    s.arch(&main, width, through + 6.0);
    s.round_square(square, Row::close(Front::Square));
    for (line, width, row) in &lanes {
        for side in Side::BOTH {
            s.row(line, *width, side, *row);
        }
    }

    s.thing(market, [0.0, 1.0], 3.2, Use::Centre);
    // Two lines of stalls, the middle left open to the eye and to the way.
    let stalls = 2 + (3.0 * wealth) as usize;
    let lengthways = manner == 2;
    for k in 0..stalls {
        let share = (k as f32 + 0.5) / stalls as f32 * 2.0 - 1.0;
        for side in [-1.0, 1.0] {
            let (kept, near) = (s.roll.chance(0.8), s.roll.near(0.0, 0.7));
            let spot = if lengthways {
                [
                    market[0] + side * (half[0] - 3.6),
                    market[1] + share * (half[1] - 4.0) + near,
                ]
            } else {
                let x = share * (half[0] - 4.0);
                [market[0] + x + near, market[1] + side * (half[1] - 3.4)]
            };
            let open = (spot[0] - axis(spot[1])[0]).abs() > width * 0.5 + 1.6;
            if kept && open {
                let ahead = if lengthways {
                    [-side, 0.0]
                } else {
                    [0.0, -side]
                };
                s.thing(spot, ahead, 2.0, Use::Market);
            }
        }
    }
    s.wayside(&main, width, 16.0);
    for (line, width, _) in &lanes[1..] {
        s.wayside(line, *width, 30.0);
    }
    s.yards(0.35);
    s.gardens(0.35);
    for (line, width, _) in &lanes[1..] {
        s.avenue(line, *width, 16.0);
    }
    // Where the outer row ends, a wall goes on round the town to the hill.
    for side in [-1.0, 1.0] {
        let line = [
            [side * (ends + 7.0), hz - 36.0],
            [side * (hx - 2.0), hz - 52.0],
            [side * (hx - 4.0), back + 14.0],
        ]
        .map(|p| s.out(p));
        s.fence(&line);
    }

    // No crown stands between the visitor and the great house.
    let sight = s.out(house);
    let way = crate::room::land::unit([sight[0] - landing[0], sight[1] - landing[1]]);
    s.trees.retain(|&(tree, _)| {
        let (x, z) = (tree[0] - landing[0], tree[1] - landing[1]);
        let ahead = x * way[0] + z * way[1];
        !(0.0..150.0).contains(&ahead) || (x * way[1] - z * way[0]).abs() > 7.5
    });

    let gate_right = s.roll.side() > 0.0;
    s.done(Arrival {
        at: landing,
        toward,
        layout: Layout::Forecourt,
        gate_right,
    })
}

#[cfg(test)]
mod tests {
    use crate::room::land::proof;
    use crate::seeded::PlaceKind;

    #[test]
    fn a_castle_has_its_town_on_every_land() {
        proof::places(PlaceKind::Castle, 0..120);
    }
}
