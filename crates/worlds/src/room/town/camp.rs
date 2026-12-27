//! Tents and huts round a fire: whoever stands here came lately and may be
//! gone in spring. A fire in the middle and seats round it, a ring of
//! shelters that look at it, a looser one behind, a fence with gaps, tracks
//! that lead in from every side, and one thing that is seen from far off.

use super::style::{Front, Style};
use super::{Lot, Site, Town, Use};
use crate::catalogue::{StreetFit, StreetKind};
use crate::room::layout::Layout;
use crate::seeded::Sliders;

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    let more = if style.perched {
        0.0
    } else {
        style.landmark.radius * 0.7
    };
    [
        62.0 + 26.0 * sliders.settled,
        60.0 + 24.0 * sliders.settled + more,
    ]
}

/// A whole turn (rad).
const TURN: f32 = std::f32::consts::TAU;

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let [hx, hz] = s.seat.half;
    let settled = s.sliders.settled;
    let perched = s.perched();
    let radius = s.style.landmark.radius;
    let at = [s.roll.near(0.0, 5.0), s.roll.between(-0.12, 0.06) * hz];
    // The ring is never a circle: wider one way, and turned.
    let ring = s.roll.between(14.5, 18.0) + 5.5 * settled;
    let (long, lie) = (s.roll.between(1.0, 1.28), s.roll.between(0.0, TURN));
    let (cos, sin) = (libm::cosf(lie), libm::sinf(lie));
    // A point of the ring `turn` round from the visitor's side, `out` times
    // as far as the ring.
    let on = |turn: f32, out: f32| {
        let (x, z) = (libm::sinf(turn) * ring * out, libm::cosf(turn) * ring * out);
        let (u, v) = ((x * cos + z * sin) * long, z * cos - x * sin);
        [at[0] + u * cos - v * sin, at[1] + u * sin + v * cos]
    };
    let inward = |p: [f32; 2]| [at[0] - p[0], at[1] - p[1]];

    // Trodden ground round the fire: two oblongs, one an eighth round.
    for lean in [0.0, 1.0] {
        let lot = Lot {
            frame: s.frame(at, [lean, -1.0]),
            half: [ring * 0.56; 2],
        };
        s.squares.push(lot);
        s.take(lot, super::CLEAR);
    }
    s.thing(at, [0.0, 1.0], 2.6, Use::Fire);

    // What is seen from afar, across the fire from the visitor.
    let across = TURN * 0.5 + s.roll.near(0.0, 0.3);
    if !perched {
        let edge = on(across, 1.0);
        let run = crate::room::land::unit([edge[0] - at[0], edge[1] - at[1]]);
        let far = (ring + radius * 0.8 + 1.0).min(hz + at[1] - radius * 0.5);
        s.landmark(
            [at[0] + run[0] * far, at[1] + run[1] * far],
            [-run[0], -run[1]],
        );
    }

    // Tracks: in from the visitor, out to two or three sides, never two
    // together.
    let (gate, bow) = ([s.roll.near(at[0], 7.0), hz + 1.0], s.roll.near(0.0, 4.0));
    let main = s.street(
        &[
            gate,
            [(gate[0] + at[0]) * 0.5 + bow, at[1] + ring * 1.7],
            on(0.0, 0.62),
        ],
        3.8,
        true,
    );
    let count = 2 + usize::from(s.roll.chance(0.5));
    let mut tracks = Vec::new();
    for k in 0..count {
        let share = (k as f32 + 0.5 + s.roll.near(0.0, 0.2)) / count as f32;
        let turn = TURN * (0.18 + 0.64 * share);
        // Not through what stands across the fire.
        let turn = if (turn - across).abs() < 0.55 && !perched {
            across + 0.8
        } else {
            turn
        };
        let (bend, reach) = (s.roll.near(0.0, 0.3), hx.min(hz) / ring);
        let own = [
            on(turn, 0.62),
            on(turn + bend * 0.4, 1.6),
            on(turn + bend, reach.max(2.2)),
        ];
        tracks.push(s.street(&own, 2.8, false));
    }
    if perched {
        let foot = s.seat.frame.own(s.land.perches[0].way[0]);
        tracks.push(s.street(&[on(TURN * 0.5, 0.62), foot], 2.8, false));
    }

    // The visitor comes out between the first shelters, the fire before them.
    let back = s.roll.between(4.0, 9.0);
    let landing = s.out([at[0] + (gate[0] - at[0]) * 0.35, on(0.0, 1.0)[1] + back]);
    let layout = s
        .roll
        .pick(&[Layout::Rise, Layout::Forecourt, Layout::Foot]);
    let gate_right = s.roll.side() > 0.0;
    let arrival = s.arrival(landing, s.out(at), layout, gate_right);

    // Shelters round the fire: three of the theme's own buildings among
    // them, small houses, and the rest huts.
    let round = 9 + (4.0 * settled) as usize;
    let step = TURN / round as f32;
    for k in 0..round {
        let turn = step * (k as f32 + 0.5) + s.roll.near(0.0, step * 0.18);
        let (off, twist, what) = (
            s.roll.between(1.0, 1.14),
            s.roll.near(0.0, 0.25),
            s.roll.unit(),
        );
        let room = s.roll.between(5.0, 7.5);
        let spot = on(turn, off);
        let [x, z] = inward(spot);
        let ahead = [x - z * twist, z + x * twist];
        if k % 4 == 1 {
            let more = 1.0 + (room - 2.0) / ring;
            s.stand(on(turn, more), ahead, 3.6, room);
        } else if what < 0.06 + 0.3 * settled {
            let back = on(turn, off + 3.5 / ring);
            let fit = StreetFit::new(8, 8, 1, false);
            s.house(back, ahead, StreetKind::Detached, fit);
        }
        // Where one does not fit, a step further round or out.
        for (more, round) in [(1.6, 0.0), (3.4, 0.09), (3.4, -0.09), (6.0, 0.05)] {
            if s.hut(on(turn + round, off + more / ring), ahead, 4.6) {
                break;
            }
        }
    }
    // More behind them, where there is room.
    let more = 11 + (11.0 * settled) as usize;
    for k in 0..more {
        let turn = TURN * (k as f32 + s.roll.between(0.1, 0.9)) / more as f32;
        let (off, build) = (s.roll.between(1.6, 2.25), s.roll.unit());
        let spot = on(turn, off);
        let house = s.style.house(Front::Edge, s.sliders, &mut s.roll);
        if build < 0.02 + 0.36 * settled {
            let fit = StreetFit {
                storeys: 1,
                frontage: house.fit.frontage.min(12),
                ..house.fit
            };
            s.house(spot, inward(spot), house.kind, fit);
        } else if build < 0.96 {
            s.hut(spot, inward(spot), 4.6);
        }
    }

    // A fence with gaps, on the sides one would come from.
    let (from, share) = (s.roll.between(0.05, 0.95) * TURN, s.roll.between(0.4, 0.8));
    let line: Vec<[f32; 2]> = (0..=28)
        .map(|k| s.out(on(from + TURN * share * k as f32 / 28.0, 2.55)))
        .collect();
    s.fence(&line);

    // Seats round the fire, stores between the huts, lights on the tracks.
    let seats = 5 + s.roll.count(0, 2);
    for k in 0..seats {
        let turn = TURN * (k as f32 + 0.5) / seats as f32;
        let spot = [
            at[0] + libm::sinf(turn) * 5.6,
            at[1] + libm::cosf(turn) * 5.6,
        ];
        s.thing(spot, inward(spot), 1.0, Use::Seat);
    }
    let stores = 14 + (12.0 * settled) as usize;
    for k in 0..stores {
        let turn = TURN * (k as f32 + s.roll.between(0.0, 1.0)) / stores as f32;
        let (off, used) = (s.roll.between(0.72, 1.65), s.roll.unit());
        let spot = on(turn, off);
        let used = if used < 0.6 { Use::Yard } else { Use::Market };
        let turned = [s.roll.near(0.0, 1.0), s.roll.near(0.0, 1.0)];
        let frame = s.frame(spot, turned);
        if !s.held(frame.at, 1.4) && !s.on_way(frame.at, 1.2) {
            s.thing_at(frame, 1.9, used);
        }
    }
    s.wayside(&main, 3.8, 9.0);
    for track in &tracks {
        s.avenue(track, 3.0, 13.0);
    }
    // A few trees that were there before anybody.
    for _ in 0..14 {
        let (turn, off, size) = (
            s.roll.between(0.0, TURN),
            s.roll.between(2.4, 3.6),
            s.roll.between(0.7, 1.05),
        );
        s.tree(s.out(on(turn, off)), size);
    }
    s.done(arrival)
}

#[cfg(test)]
mod tests {
    use crate::seeded::PlaceKind;

    /// A camp has its shelters, its tracks and its arrival on every land.
    #[test]
    fn it_stands_everywhere() {
        super::super::proof::holds(PlaceKind::Camp, 0..120, 7);
    }
}
