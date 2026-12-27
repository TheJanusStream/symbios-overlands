//! An island whose middle is a crater with a lake. One of three: the place
//! inside, at the lake's shore, reached through a gap in the ring; the place
//! on the ring's own shoulder, the lake deep below its last houses; or the
//! place on the coast, the whole mountain behind it. The sea has broken into
//! some of them, and in some a small cone stands in the lake.

use super::harbour::{Strand, quay};
use super::winding::{ROAD, WAY_CLIMB, winding};
use super::{Draft, Land, Perch, Quiet, Seat};
use crate::seeded::LandKind;

const HALF_TURN: f32 = std::f32::consts::PI;

/// What a character lays, beside its shapes.
struct Laid {
    seat: Seat,
    perches: Vec<Perch>,
    ways: Vec<Vec<[f32; 2]>>,
    /// Its highest ground over the sea (m).
    top: f32,
}

/// The mountain ring.
struct Ring {
    middle: [f32; 2],
    /// From its middle to its crest (m).
    round: f32,
    up: f32,
    sides: f32,
    /// Where it is open, as a turn from straight ahead, and half how far.
    gap: f32,
    open: f32,
}

pub(super) fn compose(mut d: Draft) -> Land {
    let height = d.roll.between(9.0, 13.0);
    let quiet = Quiet {
        height,
        swells: d.roll.between(2.2, 3.4),
        sea: height + d.roll.between(3.0, 5.0),
    };
    // How deep the quiet ground lies under the sea, about.
    let deep = quiet.sea - height * 0.5;
    let character = d.roll.unit();
    let laid = if d.at_water {
        caldera(&mut d, deep)
    } else if character < 0.4 {
        inside(&mut d, deep)
    } else if character < 0.65 {
        on_the_ring(&mut d, deep)
    } else {
        at_its_foot(&mut d, deep)
    };
    skerries(&mut d, deep);
    let relief = quiet.sea + laid.top;
    let mut land = d.done(
        LandKind::Crater,
        quiet,
        relief,
        vec![laid.seat],
        laid.perches,
    );
    land.ways = laid.ways;
    land
}

/// The ring's crest, never quite round, its two ends at the gap.
fn ring(d: &mut Draft, ring: &Ring) {
    let mut line = Vec::new();
    for k in 0..12 {
        let share = k as f32 / 11.0;
        let turn = ring.gap + ring.open + share * 2.0 * (HALF_TURN - ring.open);
        let out = ring.round * d.roll.between(0.95, 1.07);
        line.push([
            ring.middle[0] + out * libm::sinf(turn),
            ring.middle[1] - out * libm::cosf(turn),
        ]);
    }
    let wide = d.roll.between(12.0, 24.0);
    d.hill(&line, wide, ring.sides, ring.up);
    // One side of it stands higher.
    let k = d.roll.count(3, 8);
    let (long, share) = (d.roll.between(60.0, 95.0), d.roll.between(0.25, 0.5));
    d.hill(&line[k - 1..=k + 1], 8.0, long, ring.up * share);
}

/// The sea broken in through the ring at `turn`: a channel from the lake out.
fn breach(d: &mut Draft, ring: &Ring, turn: f32, wide: f32) {
    let on = |out: f32, turn: f32| {
        [
            ring.middle[0] + out * libm::sinf(turn),
            ring.middle[1] - out * libm::cosf(turn),
        ]
    };
    let bend = d.roll.near(0.0, 0.16);
    let line = [
        on(ring.round * 0.45, turn - bend),
        on(ring.round, turn),
        on(
            (ring.round * 1.6).min(ring.round + 190.0),
            turn + bend * 0.7,
        ),
    ];
    let banks = d.roll.between(28.0, 46.0);
    d.bay(&line, wide, banks, 5.0);
}

/// A small cone in the lake.
fn cone(d: &mut Draft, at: [f32; 2], deep: f32, up: f32) {
    let sides = (up + deep) * d.roll.between(1.3, 1.9) + 6.0;
    let wide = d.roll.between(9.0, 20.0);
    d.hill(&[at], wide, sides, up + deep);
}

/// The way on from before the place to the beach.
fn to_the_beach(d: &mut Draft, from: [f32; 2], shore: f32) -> Vec<[f32; 2]> {
    let side = d.roll.side() * d.roll.between(14.0, 40.0);
    let far = (shore - from[1]).max(30.0);
    let line = [
        from,
        [from[0] + side * 0.4, from[1] + far * 0.35],
        [from[0] + side, from[1] + far * 0.7],
        [from[0] + side * 1.4, from[1] + far],
    ];
    // It ends on dry sand, which is made for it.
    d.firm(&[line[3]], 26.0, 18.0, 1.6);
    d.even(&line, 9.0, 14.0);
    line.iter().map(|&p| d.frame.out(p)).collect()
}

/// The place inside, at the lake's shore.
fn inside(d: &mut Draft, deep: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let over = d.roll.between(4.0, 6.0);
    let room = d.room();
    // The floor carries the place with something to spare at its sides.
    let floor = (hx + 26.0).clamp(150.0, 185.0);
    let sides = d.roll.between(78.0, 96.0);
    let up = d.drama(36.0, 104.0) * d.roll.between(0.88, 1.12);
    let wall = Ring {
        middle: [0.0, -14.0],
        round: floor + sides + 6.0,
        up,
        sides,
        gap: HALF_TURN + d.roll.near(0.0, 0.06),
        open: 0.42,
    };
    d.hill(&[wall.middle], 2.0 * (wall.round + 8.0), 118.0, deep + 4.0);
    ring(d, &wall);
    // The seat reaches from the gap to the lake.
    let front = wall.middle[1] + floor + 22.0;
    let middle = [0.0, front - hz];
    let shore = middle[1] - hz;
    let foot = wall.middle[1] - floor;
    let lake = [0.0, (shore + foot) * 0.5];
    let half = ((shore - foot) * 0.5).max(46.0);
    let run = (floor * 0.86 - half).max(0.0);
    d.bay(
        &[
            [-run, lake[1] + 8.0],
            [0.0, lake[1] - 6.0],
            [run, lake[1] + 8.0],
        ],
        2.0 * half - 18.0,
        26.0,
        7.0,
    );
    let (sea, wide, turn) = (d.roll.unit(), d.roll.between(26.0, 58.0), d.roll.side());
    let ahead = d.roll.between(0.55, 1.25);
    if sea < 0.55 {
        breach(d, &wall, turn * ahead, wide);
    }
    let seat = d.terrace(middle, [hx, hz], over, 16.0);
    // The great house on the lake's island, over a causeway; or a bare cone
    // there, the house in the place itself.
    let mut perches = Vec::new();
    let (tall, aside) = (d.drama(9.0, 26.0), d.roll.near(0.0, 0.3));
    if d.needs.perched {
        let at = [
            aside * floor * 0.5,
            (shore - room - 40.0).min(lake[1] + 6.0),
        ];
        let gap = (shore - at[1] - room).max(20.0);
        let up = tall.min((gap + 16.0) * WAY_CLIMB * 1.5).max(5.0);
        d.firm(&[at], 2.0 * room + 2.0, up * 1.2 + 8.0, over + up);
        let side = d.roll.side();
        d.approach(middle, [at[0] + side * room * 0.6, shore + 6.0], 22.0, over);
        let line = [
            [at[0] + side * room * 0.6, shore + 6.0],
            [at[0] + side * room * 0.9, shore - gap * 0.45],
            [at[0] + side * room * 0.35, at[1] + room + 1.0],
        ];
        d.even(&line, 10.0, 13.0);
        d.crown(&[at], room, over + up);
        let mut way: Vec<[f32; 2]> = line.iter().map(|&p| d.frame.out(p)).collect();
        way.push(d.frame.out([at[0], at[1] + room * 0.86]));
        perches.push(Perch {
            frame: d.frame.sub(at, [0.0, 1.0]),
            room,
            way,
        });
    } else {
        cone(d, [aside * floor, lake[1] - 4.0], 7.0, tall);
    }
    let down = to_the_beach(
        d,
        [middle[0], front + ROAD],
        wall.middle[1] + wall.round + 78.0,
    );
    Laid {
        seat,
        perches,
        ways: vec![down],
        top: up * 1.3 + 4.0,
    }
}

/// A harbour inside: the sea has come in through a gap in the ring, ships lie
/// where the fire was, and the place goes round its shore under the wall.
fn caldera(d: &mut Draft, deep: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let wide = d.roll.between(108.0, 132.0).max(hx * 0.98);
    let sides = d.roll.between(74.0, 90.0);
    let up = d.drama(44.0, 112.0) * d.roll.between(0.88, 1.12);
    // The great house's hill stands between the place and the wall.
    let behind = if d.needs.perched { 78.0 } else { 14.0 };
    let round = (wide + hz + behind * 0.5 + sides * 0.86).min(262.0);
    let at = 22.0 - wide + d.roll.near(0.0, 8.0);
    let wall = Ring {
        middle: [0.0, at + wide - hz - behind * 0.5],
        round,
        up,
        sides,
        gap: HALF_TURN + d.roll.near(0.0, 0.7),
        open: d.roll.between(0.2, 0.32),
    };
    d.hill(&[wall.middle], 2.0 * (wall.round + 8.0), 104.0, deep + 4.0);
    ring(d, &wall);
    let lake = [0.0, at + wide];
    d.bay(&[lake], 2.0 * wide - 14.0, 34.0, 16.0);
    let (sea, bend) = (d.roll.between(48.0, 84.0), d.roll.near(0.0, 0.12));
    let on = |out: f32, turn: f32| {
        [
            wall.middle[0] + out * libm::sinf(turn),
            wall.middle[1] - out * libm::cosf(turn),
        ]
    };
    let gap = [
        lake,
        on(wall.round, wall.gap),
        on(wall.round + 200.0, wall.gap + bend),
    ];
    d.bay(&gap, sea, 38.0, 14.0);
    let (tall, turn, there) = (
        d.drama(8.0, 30.0),
        d.roll.side() * d.roll.between(0.7, 1.2),
        d.roll.unit(),
    );
    if there < 0.7 {
        // To one side of the lake, off the way in and off the piers.
        let off = wide * 0.62;
        let to = [lake[0] + off * libm::sinf(turn), lake[1] + off * 0.35];
        cone(d, to, 14.0, tall);
    }
    let strand = Strand {
        at,
        bend: wide,
        reach: wide * 0.7,
    };
    let (seat, perches) = quay(d, &strand, None);
    Laid {
        seat,
        perches,
        ways: Vec::new(),
        top: up * 1.3 + 4.0,
    }
}

/// The place on the ring's shoulder, the lake below.
fn on_the_ring(d: &mut Draft, deep: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let room = d.room();
    let over = d.drama(20.0, 52.0) * d.roll.between(0.9, 1.1);
    let sides = d.roll.between(70.0, 88.0);
    let round = d.roll.between(172.0, 206.0);
    let middle = [0.0, 172.0 - hz * 0.3];
    let edge = middle[1] - hz;
    let wall = Ring {
        middle: [0.0, edge - round + 6.0],
        round,
        up: over * d.roll.between(1.0, 1.4),
        sides,
        gap: d.roll.near(0.0, 0.7),
        open: 0.3,
    };
    // The body under both.
    d.hill(
        &[wall.middle, [0.0, middle[1] + 10.0]],
        2.0 * (hx + 26.0).max(round * 0.94),
        118.0,
        deep + 5.0,
    );
    ring(d, &wall);
    d.hill(&[[0.0, middle[1] - 6.0]], 2.0 * hx, 96.0, over * 0.8);
    let lake = round - sides * 0.62;
    d.bay(&[wall.middle], 2.0 * lake - 40.0, 34.0, 10.0);
    let (sea, wide) = (d.roll.unit(), d.roll.between(30.0, 64.0));
    if sea < 0.6 {
        breach(d, &wall, wall.gap, wide);
    }
    let (tall, aside, there) = (d.drama(8.0, 24.0), d.roll.near(0.0, 22.0), d.roll.unit());
    if there < 0.75 {
        cone(d, [aside, wall.middle[1] + aside * 0.6], 10.0, tall);
    }
    let seat = d.terrace(middle, [hx, hz], over, 34.0);
    // A road along the crest to the great house, a third of the way round.
    let mut perches = Vec::new();
    let mut top = over.max(wall.up * 1.3);
    let side = d.roll.side();
    let turn = side * d.roll.between(1.35, 1.7);
    let rise = d.drama(6.0, 20.0);
    if d.needs.perched {
        let at = [
            wall.middle[0] + round * libm::sinf(turn),
            wall.middle[1] - round * libm::cosf(turn),
        ];
        let from = side * (HALF_TURN - 0.42);
        let line = winding(
            wall.middle,
            0.0,
            (from, round + 3.0),
            (turn + side * (room - 2.0) / round, round),
            7,
        );
        let long = super::winding::long(&line);
        let rise = rise.min(long * WAY_CLIMB * 0.8);
        d.hill(&[at], 2.0 * room + 8.0, 46.0, rise + 6.0);
        d.firm(&[at], 2.0 * room + 4.0, 22.0, over + rise);
        d.approach(middle, line[0], 24.0, over);
        d.even(&line, 11.0, 16.0);
        d.crown(&[at], room, over + rise);
        let mut way: Vec<[f32; 2]> = line.iter().map(|&p| d.frame.out(p)).collect();
        let last = line[line.len() - 1];
        let near = super::unit([last[0] - at[0], last[1] - at[1]]);
        way.push(
            d.frame
                .out([at[0] + near[0] * room * 0.86, at[1] + near[1] * room * 0.86]),
        );
        perches.push(Perch {
            // It looks back at the place over the water.
            frame: d.frame.sub(at, [middle[0] - at[0], middle[1] - at[1]]),
            room,
            way,
        });
        top = top.max(over + rise);
    }
    let front = middle[1] + hz + ROAD;
    let down = descend(d, [middle[0], front], over);
    Laid {
        seat,
        perches,
        ways: vec![down],
        top: top + 5.0,
    }
}

/// A road from high ground to the beach before it, as long as it has to be.
fn descend(d: &mut Draft, from: [f32; 2], over: f32) -> Vec<[f32; 2]> {
    let side = d.roll.side();
    let need = (over / WAY_CLIMB).max(60.0);
    let deep = (432.0 - from[1]).clamp(60.0, 120.0);
    let swing = (need * 0.5).clamp(30.0, 190.0);
    let line = [
        from,
        [from[0] + side * swing * 0.55, from[1] + deep * 0.3],
        [from[0] + side * swing, from[1] + deep * 0.48],
        [from[0] + side * swing * 0.45, from[1] + deep * 0.72],
        [from[0] - side * swing * 0.35, from[1] + deep],
    ];
    d.firm(&[line[4]], 24.0, 18.0, 1.6);
    d.even(&line, 9.0, 13.0);
    line.iter().map(|&p| d.frame.out(p)).collect()
}

/// The place on the coast, the mountain behind it.
fn at_its_foot(d: &mut Draft, deep: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let room = d.room();
    let over = d.roll.between(4.5, 8.0);
    let up = d.drama(52.0, 150.0) * d.roll.between(0.88, 1.12);
    let round = d.roll.between(84.0, 112.0);
    let sides = d.roll.between(118.0, 140.0);
    let middle = [0.0, 206.0 - hz * 0.55];
    let edge = middle[1] - hz;
    let wall = Ring {
        middle: [d.roll.near(0.0, 70.0), -212.0],
        round,
        up,
        sides,
        gap: d.roll.side() * d.roll.between(1.1, 2.2),
        open: 0.34,
    };
    d.hill(
        &[
            [wall.middle[0] * 0.5, wall.middle[1] + 20.0],
            [0.0, middle[1] - 10.0],
        ],
        2.0 * (hx + 62.0).max(round + 88.0),
        116.0,
        deep + 5.0,
    );
    ring(d, &wall);
    d.bay(&[wall.middle], round * 0.9, 40.0, 9.0);
    let (sea, wide) = (d.roll.unit(), d.roll.between(24.0, 60.0));
    if sea < 0.5 {
        breach(d, &wall, wall.gap, wide);
    }
    let (tall, there) = (d.drama(8.0, 26.0), d.roll.unit());
    if there < 0.5 {
        cone(d, wall.middle, 9.0, tall);
    }
    // A spur of the mountain carries the great house.
    let rise = d.drama(14.0, 36.0) * d.roll.between(0.9, 1.1);
    let aside = d.roll.near(0.0, 34.0);
    let mut mount = super::winding::Mount {
        foot: over,
        up: rise,
        stretch: 0.0,
        sides: 46.0,
        out: 44.0,
        street: 12.0,
        lined: false,
        side: d.roll.side(),
    };
    let at = [aside, edge - mount.before(room)];
    let perched = d.needs.perched;
    if perched {
        d.mount(at, &mut mount);
    }
    let seat = d.terrace(middle, [hx, hz], over, 34.0);
    let mut perches = Vec::new();
    if perched {
        perches.push(d.wind_up(middle, at, &mount, 0.0).0);
    }
    let front = middle[1] + hz + ROAD;
    let down = to_the_beach(d, [middle[0], front], (front + 54.0).min(440.0));
    Laid {
        seat,
        perches,
        ways: vec![down],
        top: up * 1.2 + 5.0,
    }
}

/// What lies off the coast: an island or two in the corners of the sea, and
/// rocks.
fn skerries(d: &mut Draft, deep: f32) {
    let first = d.roll.count(0, 3);
    for k in 0..d.roll.count(1, 3) {
        let (x, z) = [(-1.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0)][(first + k) % 4];
        let at = [
            x * d.roll.between(374.0, 412.0),
            z * d.roll.between(374.0, 412.0),
        ];
        let up = d.drama(8.0, 40.0) * d.roll.between(0.6, 1.3);
        let (long, wide) = (d.roll.near(0.0, 34.0), d.roll.between(24.0, 60.0));
        let sides = d.roll.between(44.0, 62.0);
        d.hill(
            &[
                [at[0] - long, at[1] + long * x * z],
                [at[0] + long, at[1] - long * x * z],
            ],
            wide,
            sides,
            up + deep,
        );
    }
    for _ in 0..d.roll.count(3, 6) {
        let turn = d.roll.between(0.0, 2.0 * HALF_TURN);
        let out = d.roll.between(436.0, 466.0);
        let up = d.drama(4.0, 20.0) * d.roll.between(0.4, 1.4) + 2.0;
        let sides = (up + deep) * d.roll.between(1.1, 2.0);
        let at = [out * libm::sinf(turn), -out * libm::cosf(turn)];
        // None before the eyes of who lands on the beach.
        if at[1] < 300.0 {
            d.hill(&[at], 10.0, sides, up + deep);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::proof;
    use crate::seeded::LandKind;

    #[test]
    fn a_crater_carries_every_place() {
        proof::lands(LandKind::Crater, 0..120);
    }
}
