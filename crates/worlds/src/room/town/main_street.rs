//! One long street with everything on it: rows on both hands, shops and signs,
//! what is parked at its edges, and the landmark where the eye ends - at its
//! head, or in the crook where it bends.
//!
//! The visitor stands in the street, not before it: houses are at both elbows
//! and go on behind them.

use super::style::{Front, Style};
use super::{Row, Side, Site, Town, Use, along, length};
use crate::room::layout::Layout;
use crate::seeded::Sliders;

/// The ways a main street runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    /// Straight at the landmark.
    Straight,
    /// Bent aside before the landmark, which stands in the crook.
    Bent,
    /// In two halves, the second a block aside, a small square between them.
    Halves,
}

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    let more = if style.perched {
        0.0
    } else {
        style.landmark.radius
    };
    [
        54.0 + 48.0 * sliders.settled + style.look.broad * 0.5,
        84.0 + 50.0 * sliders.settled + more * 0.4,
    ]
}

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let [hx, hz] = s.seat.half;
    let settled = s.sliders.settled;
    let perched = s.perched();
    let width = s.style.look.broad + s.roll.near(0.0, 0.8);
    let run = match s.roll.unit() {
        u if u < 0.4 => Run::Straight,
        u if u < 0.72 => Run::Bent,
        _ => Run::Halves,
    };
    let side = s.roll.side();
    let (turn, drift, sway) = (
        s.roll.between(-0.16, 0.12) * hz,
        s.roll.between(0.1, 0.36),
        s.roll.near(0.0, 5.0),
    );
    // What closes the view: the landmark, or a building of the theme's own
    // where that stands on its hill.
    let radius = if perched {
        10.0
    } else {
        s.style.landmark.radius
    };
    let stop = match run {
        Run::Straight => [0.0, -hz + radius + 1.0],
        Run::Bent => [-side * radius * 0.2, turn - radius - width * 0.5 - 9.0],
        Run::Halves => [0.0, turn - radius - width * 0.5 - 6.0],
    };
    // A straight street leads on to a landmark on a hill.
    let open = perched && run == Run::Straight;
    if !perched {
        s.landmark(stop, [0.0, 1.0]);
    }

    // The street, from behind the visitor to its head or past the bend.
    let from = [sway * 0.4, hz - 2.0];
    let aside = side * (radius + width * 0.5 + 6.0);
    let leaves = |z: f32| side * drift * (turn - z).max(0.0);
    let line = match run {
        Run::Straight if open => vec![from, [sway, 0.0], [0.0, -hz + 6.0]],
        Run::Straight => vec![from, [sway, 0.0], [0.0, stop[1] + radius + 6.0]],
        Run::Bent => vec![
            from,
            [0.0, turn + 8.0],
            [side * 7.0, turn - 2.0],
            [aside, stop[1] + radius * 0.45],
            [aside + leaves(-hz) * 0.5, (stop[1] - hz) * 0.5],
            [aside + leaves(-hz), -hz + 4.0],
        ],
        Run::Halves => vec![from, [0.0, turn], [aside, turn - 3.0], [aside, -hz + 4.0]],
    };
    let main = s.street(&line, width, true);
    // The way up to a landmark on a hill sets out from its end, as a path:
    // the hill's foot lies where the land has it, and that may be steep.
    if perched {
        let foot = s.seat.frame.own(s.land.perches[0].way[0]);
        s.street(&[line[line.len() - 1], foot], 3.0, false);
    }
    // Where the two halves meet, or before the landmark at the head.
    let place = match run {
        Run::Straight => Some(([line[2][0], line[2][1] + 2.0], [width * 0.5 + 9.0, 8.0])),
        Run::Bent => None,
        Run::Halves => Some((
            [aside * 0.5, turn - 1.0],
            [aside.abs() * 0.5 + width * 0.5 + 1.0, width * 0.5 + 4.5],
        )),
    };
    if let Some((at, half)) = place.filter(|_| !open) {
        s.square(at, half);
    }

    // The visitor stands in the street as far from what closes the view as
    // that asks for, with houses behind them where there is room.
    let start = from[1] - 16.0;
    let far = if perched {
        s.roll.between(64.0, 90.0)
    } else {
        s.style.landmark.view()
    };
    let landing_z = if open {
        start.min(hz * 0.55)
    } else {
        // Before the bend, whatever stands past it.
        (stop[1] + far).max(turn + 32.0).min(start)
    };
    let down = from[1] - landing_z;
    let (landing, _) = along(&main, down);
    let toward = along(&main, down + 20.0).0;
    let layout = s.roll.pick(&[
        Layout::Rise,
        Layout::Rise,
        Layout::Forecourt,
        Layout::Forecourt,
        Layout::Foot,
    ]);
    let gate_right = s.roll.side() > 0.0;
    let arrival = s.arrival(landing, toward, layout, gate_right);

    // Short lanes to the sides, not two at one place.
    let count = 2 + (2.6 * settled) as usize;
    let whole = length(&main);
    let first = s.roll.side();
    let mut lanes = Vec::new();
    for k in 0..count {
        let share = (k as f32 + s.roll.between(0.25, 0.75)) / count as f32;
        let to = first * if k % 2 == 0 { 1.0 } else { -1.0 };
        let (lean, reach) = (s.roll.near(0.0, 9.0), s.roll.between(0.72, 1.0));
        let at = down + 18.0 + (whole - down - 34.0).max(10.0) * share;
        let [x, z] = s.seat.frame.own(along(&main, at).0);
        let end = to * (hx - 5.0) * reach;
        // None through the landmark, nor so short that nothing stands on it.
        let past = (z - stop[1]).abs() < radius + 6.0 && (stop[0] - x) * to > 0.0;
        if (end - x) * to > 28.0 && !past {
            let own = [[x, z], [(x + end) * 0.5, z + lean * 0.3], [end, z + lean]];
            let lane = s.street(&own, 3.6 + 1.4 * settled, settled > 0.4);
            lanes.push((lane, to, own));
        }
    }

    // A back lane behind the row on one hand, trodden: sheds and yards.
    let back = s.roll.side();
    let off = width * 0.5 + 27.0 + s.roll.between(0.0, 5.0);
    let (upper, lower) = (hz * 0.6, landing_z - far * s.roll.between(0.55, 0.8));
    let behind = if settled > 0.35 && off + 14.0 < hx {
        let own = [[back * off, upper], [back * (off + 2.0), lower]];
        let clear = perched || (stop[0] - back * off).abs() > radius + 4.0;
        clear.then(|| s.street(&own, 2.8, false))
    } else {
        None
    };

    // The theme's own buildings: one closes the view where the landmark does
    // not, one at a corner of each lane, one at a lane's far end.
    if perched && !open {
        s.stand(stop, [0.0, 1.0], 5.0, 11.0);
    }
    if run != Run::Straight && !perched {
        let end = line[line.len() - 1];
        s.stand([end[0], end[1] - 10.0], [0.0, 1.0], 4.5, 9.0);
    }
    for (k, (_, to, own)) in lanes.iter().enumerate().take(3) {
        let up = s.roll.side();
        let room = s.roll.between(7.5, 10.0);
        let spot = [
            own[0][0] + to * (width * 0.5 + room + 2.0),
            own[0][1] + up * (room + 4.2),
        ];
        s.stand(spot, [-to, 0.0], 4.0, room);
        if k == 0 && settled > 0.25 {
            let far = own[2];
            s.stand([far[0] + to * 10.0, far[1]], [-to, 0.0], 4.0, 10.0);
        }
    }

    // Houses: wall to wall down the street, loose along the lanes.
    for side in Side::BOTH {
        s.row(
            &main,
            width,
            side,
            Row {
                filled: (0.55 + 0.55 * settled).min(1.0),
                ragged: 0.5,
                ..Row::close(Front::Square)
            },
        );
    }
    for (lane, ..) in &lanes {
        for side in Side::BOTH {
            let row = Row {
                filled: 0.25 + 0.7 * settled,
                ..Row::open(Front::Street)
            };
            s.row(lane, 3.6 + 1.4 * settled, side, row);
        }
    }
    if let Some(lane) = &behind {
        for side in Side::BOTH {
            let row = Row {
                filled: 0.1 + 0.6 * settled,
                gap: (4.0, 14.0),
                ..Row::open(Front::Edge)
            };
            s.row(lane, 2.8, side, row);
        }
    }

    // What hangs over the way: ahead of the visitor, once or again and again.
    let arches = s.roll.count(1, 3);
    let (at, apart) = (s.roll.between(19.0, 26.0), s.roll.between(14.0, 22.0));
    for k in 0..arches {
        let reach = down + at + apart * k as f32;
        if reach < down + far - radius - 8.0 {
            s.arch(&main, width, reach);
        }
    }
    // Stalls and the fountain on the small square; carts and stalls down
    // the street.
    if let Some((at, half)) = place.filter(|_| !open) {
        let centre = [at[0], at[1] + if run == Run::Halves { 0.0 } else { 2.0 }];
        s.thing(centre, [0.0, 1.0], 3.0, Use::Centre);
        for k in 0..2 + (4.0 * settled) as usize {
            let to = if k % 2 == 0 { 1.0 } else { -1.0 };
            let (x, z) = (s.roll.between(0.45, 0.85), s.roll.near(0.0, 0.7));
            s.thing(
                [at[0] + to * half[0] * x, at[1] + half[1] * z],
                [-to, 0.3],
                1.9,
                Use::Market,
            );
        }
    }
    if s.style.look.trees {
        s.boulevard(&main, width, 17.0);
    }
    if width >= 9.0 {
        s.kerbs(&main, width, 30.0 - 14.0 * settled);
    }
    s.wayside(&main, width, 11.0);
    for (lane, ..) in &lanes {
        s.wayside(lane, 4.0, 22.0);
    }
    s.yards(0.5);
    s.gardens(0.3 + 0.2 * s.style.look.airy.min(2.0));
    for (lane, ..) in &lanes {
        s.avenue(lane, 4.4, 13.0);
    }
    if let Some(lane) = &behind {
        s.avenue(lane, 3.0, 17.0);
    }
    s.done(arrival)
}

#[cfg(test)]
mod tests {
    use crate::seeded::PlaceKind;

    /// A main street has its houses, its ways and its arrival on every land.
    #[test]
    fn it_stands_everywhere() {
        super::super::proof::holds(PlaceKind::MainStreet, 0..120, 8);
    }
}
