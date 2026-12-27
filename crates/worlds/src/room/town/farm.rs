//! One farm: a lane with trees comes up to a yard, the house at its head and
//! barns on either hand; fields and an orchard lie round it as far as the
//! ground is level, and a neighbour's roofs stand in the distance.

use super::style::{Front, Style};
use super::{Lot, Site, Town, Use, along, length};
use crate::catalogue::{StreetFit, StreetKind};
use crate::room::layout::Layout;
use crate::seeded::Sliders;

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    let more = if style.perched {
        0.0
    } else {
        style.landmark.radius
    };
    [
        88.0 + 24.0 * sliders.settled,
        78.0 + 20.0 * sliders.settled + more * 0.5,
    ]
}

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let [hx, hz] = s.seat.half;
    let settled = s.sliders.settled;
    let perched = s.perched();
    let radius = s.style.landmark.radius;
    let homely = s.style.homely() && !perched;

    // The yard, a little off the middle.
    let at = [s.roll.near(0.0, 14.0), -hz * s.roll.between(0.12, 0.3)];
    let half = [
        s.roll.between(13.0, 17.0) + 3.0 * settled,
        s.roll.between(11.0, 14.0) + 2.0 * settled,
    ];
    let yard = s.square(at, half);

    // The house at its head; what is seen from afar beside it, unless that is
    // the house.
    let side = s.roll.side();
    let head = at[1] - half[1];
    if homely {
        s.landmark([at[0], head - radius - 1.5], [0.0, 1.0]);
    } else {
        let main = StreetFit::new(16, 12, 2, false);
        s.house(
            [at[0] - side * 2.0, head - 9.0],
            [0.0, 1.0],
            StreetKind::Detached,
            main,
        );
        if !perched {
            let out = 10.0 + radius;
            s.landmark(
                [at[0] + side * (out + 1.0), head - radius * 0.55 - 3.0],
                [-side * 0.3, 1.0],
            );
        }
    }

    // The lane up to it, bent once or not at all, trees down both sides.
    let (gate, bow) = (
        [at[0] + s.roll.near(0.0, 22.0), hz + 2.0],
        s.roll.near(0.0, 12.0),
    );
    let mouth = at[1] + half[1] - 1.0;
    let lane = s.street(
        &[
            gate,
            [gate[0] * 0.55 + at[0] * 0.45 + bow, (hz + mouth) * 0.5],
            [at[0], mouth],
        ],
        3.8,
        true,
    );
    // Two field ways, one to each hand, and one on past the house.
    let mut ways = Vec::new();
    for to in [-1.0, 1.0] {
        let (lean, down) = (s.roll.near(0.0, 0.22), s.roll.near(0.0, half[1] * 0.5));
        let from = [at[0] + to * (half[0] - 1.0), at[1] + down];
        let end = [to * (hx + 2.0), from[1] + lean * (hx - half[0])];
        ways.push(s.street(&[from, end], 2.8, false));
    }
    let foot = perched.then(|| s.seat.frame.own(s.land.perches[0].way[0]));
    let past = -side * (half[0] + 6.0);
    let end = foot.unwrap_or([at[0] + past * 1.4, -hz - 4.0]);
    let back = [
        [at[0] + -side * (half[0] - 2.0), head + 2.0],
        [at[0] + past, head - 14.0],
        end,
    ];
    ways.push(s.street(&back, 2.8, false));

    // The visitor stands on the lane under its trees.
    let long = length(&lane);
    let far = (radius * 2.0)
        .max(s.style.landmark.top * 2.4)
        .clamp(34.0, 62.0);
    let down = (long - far).clamp(16.0, (long - 14.0).max(16.0));
    let landing = along(&lane, down).0;
    let toward = s.out([at[0], head]);
    let layout = s
        .roll
        .pick(&[Layout::Rise, Layout::Rise, Layout::Forecourt, Layout::Foot]);
    let gate_right = s.roll.side() > 0.0;
    let arrival = s.arrival(landing, toward, layout, gate_right);

    // Barns down both sides of the yard, their doors to it: the theme's own
    // buildings and its halls, no two farms alike.
    for to in [-side, side] {
        let (room, wide, low) = (
            s.roll.between(7.5, 10.0),
            s.roll.pick(&[16_u16, 16, 24]),
            s.roll.chance(0.3),
        );
        let x = at[0] + to * (half[0] + 9.6);
        let (kind, deep) = if low {
            (StreetKind::Low, 13)
        } else {
            (StreetKind::Hall, 16)
        };
        // Beside the yard, or further down where something stands there.
        for (share, wide, more) in [
            (0.35, wide, 0.0),
            (0.8, 16, 0.0),
            (1.4, 12, 1.0),
            (-0.4, 12, 3.0),
        ] {
            let fit = StreetFit::new(wide, deep, 1, false);
            if s.house(
                [x + to * more, at[1] + half[1] * share],
                [-to, 0.0],
                kind,
                fit,
            ) {
                break;
            }
        }
        s.stand(
            [
                at[0] + to * (half[0] + room + 1.0),
                at[1] - half[1] - room * 0.3,
            ],
            [-to, 0.3],
            3.8,
            room,
        );
    }
    // Something at the lane's side before the yard, and a cottage or two.
    let room = s.roll.between(5.0, 8.0);
    s.stand(
        [at[0] - side * (room + 6.0), mouth + room + 6.0],
        [side, 0.2],
        3.8,
        room,
    );
    for _ in 0..1 + (4.0 * settled) as usize {
        let (share, to) = (s.roll.between(0.1, 0.8), s.roll.side());
        let house = s.style.house(Front::Edge, s.sliders, &mut s.roll);
        let (spot, run) = along(&lane, long * share);
        let own = s.seat.frame.own(spot);
        let ahead = s.seat.frame.own([spot[0] + run[0], spot[1] + run[1]]);
        let run = [ahead[0] - own[0], ahead[1] - own[1]];
        let off = to * (12.0 + house.fit.depth_m() * 0.5);
        s.house(
            [own[0] - run[1] * off, own[1] + run[0] * off],
            [run[1] * to, -run[0] * to],
            house.kind,
            house.fit,
        );
    }

    // What stands about the yard, before the ground round it is ploughed.
    s.thing(
        [at[0] + side * half[0] * 0.35, at[1] + 1.0],
        [0.0, 1.0],
        2.6,
        Use::Centre,
    );
    for k in 0..6 + (5.0 * settled) as usize {
        let to = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (x, z, turn) = (
            s.roll.between(0.66, 0.92),
            s.roll.near(0.0, 0.85),
            s.roll.near(0.0, 0.7),
        );
        let used = if k % 3 == 2 { Use::Market } else { Use::Yard };
        s.thing(
            [at[0] + to * half[0] * x, at[1] + half[1] * z],
            [-to, turn],
            1.9,
            used,
        );
    }
    s.yards(0.8);
    s.wayside(&lane, 3.8, 19.0);
    s.avenue(&lane, 3.8, 9.0);

    // An orchard to one hand of the lane, fields to the other and behind:
    // four at the most, great ones, their strips as the ground lies.
    let fruit = s.roll.side();
    let (rows, gap) = (
        [s.roll.between(13.0, 19.0), s.roll.between(13.0, 20.0)],
        s.roll.between(6.6, 7.8),
    );
    let plot = Lot {
        frame: s.frame(
            [at[0] + fruit * (rows[0] + 17.0), (mouth + hz) * 0.5 + 2.0],
            [0.0, -1.0],
        ),
        half: rows,
    };
    let middle = s.seat.frame.own(plot.frame.at);
    s.orchard(middle, rows, gap);
    s.keep(plot);
    for (to, z, tall) in [
        (-fruit, (mouth + hz) * 0.5 + 8.0, 0.9),
        (fruit, -hz * 0.75, 1.0),
        (-fruit, -hz * 0.8, 1.0),
        (fruit, hz + 34.0, 1.0),
        (-fruit, hz + 40.0, 0.8),
    ] {
        let (wide, deep, more, turn) = (
            s.roll.between(26.0, 40.0),
            s.roll.between(20.0, 33.0) * tall,
            s.roll.between(6.0, 16.0),
            s.roll.near(0.0, 0.16),
        );
        let along_x = s.roll.chance(0.5);
        let spot = [at[0] + to * (half[0] + wide + more), z];
        let (run, size) = if along_x {
            ([1.0, turn], [wide, deep])
        } else {
            ([-turn, 1.0], [deep, wide])
        };
        if s.fields.len() < super::MOST_FIELDS {
            s.field(spot, run, size);
        }
    }
    // Fences along the orchard and down the yard's open side.
    let corner = |x: f32, z: f32| {
        plot.frame
            .out([rows[0] * x + 2.6 * x, rows[1] * z + 2.6 * z])
    };
    s.fence(&[
        corner(-1.0, 1.0),
        corner(1.0, 1.0),
        corner(1.0, -1.0),
        corner(-1.0, -1.0),
    ]);
    let front = |x: f32| yard.frame.out([half[0] * x, half[1] + 1.8]);
    s.fence(&[front(-1.0), front(1.0)]);

    // The neighbour: a house, a barn and trees, on the first ground in the
    // distance that carries them, ahead before aside.
    let first = s.roll.side();
    let mut stood = 0;
    for (x, z) in [
        (0.75, -1.0),
        (-0.75, -1.0),
        (1.0, -0.3),
        (-1.0, -0.3),
        (1.0, 0.8),
        (-1.0, 0.8),
    ] {
        let far = s.roll.between(1.05, 1.5);
        let spot = [first * x * (hx + 95.0) * far, z * (hz + 95.0) * far];
        let run = crate::room::land::unit([at[0] - spot[0], at[1] - spot[1]]);
        let across = [-run[1], run[0]];
        let here = |aside: f32, near: f32| {
            [
                spot[0] + across[0] * aside + run[0] * near,
                spot[1] + across[1] * aside + run[1] * near,
            ]
        };
        if stood >= 2
            || !s.house(
                here(0.0, 0.0),
                run,
                StreetKind::Detached,
                StreetFit::new(12, 10, 2, false),
            )
        {
            continue;
        }
        stood += 1;
        s.house(
            here(19.0, 5.0),
            [-across[0], -across[1]],
            StreetKind::Hall,
            StreetFit::new(16, 12, 1, false),
        );
        s.house(
            here(-16.0, 3.0),
            across,
            StreetKind::Low,
            StreetFit::new(8, 9, 1, false),
        );
        for _ in 0..7 {
            let (aside, near, size) = (
                s.roll.near(0.0, 34.0),
                s.roll.between(-24.0, 20.0),
                s.roll.between(0.6, 0.95),
            );
            let tree = s.out(here(aside, near));
            s.tree(tree, size);
        }
    }

    s.gardens(0.5);
    for way in &ways {
        s.avenue(way, 2.8, 16.0);
    }
    s.done(arrival)
}

#[cfg(test)]
mod tests {
    use crate::seeded::PlaceKind;

    /// A farm has its barns, its lane and its arrival on every land.
    #[test]
    fn it_stands_everywhere() {
        super::super::proof::holds(PlaceKind::Farm, 0..120, 4);
    }
}
