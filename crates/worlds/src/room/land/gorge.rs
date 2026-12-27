//! A river deep between two walls. The high country is the quiet ground, and
//! the gorge is cut into it down to the water. One of three: the place on the
//! gorge's floor beside the river; on a shelf half way up one wall; or on the
//! edge above, the drop before it and the great house beyond, over a bridge
//! of land.

use super::winding::{Mount, ROAD, WAY_CLIMB, long};
use super::{Draft, Land, Perch, Quiet, Seat};
use crate::seeded::LandKind;

struct Laid {
    seat: Seat,
    perches: Vec<Perch>,
    ways: Vec<Vec<[f32; 2]>>,
    lined: Vec<(Vec<[f32; 2]>, f32)>,
}

pub(super) fn compose(mut d: Draft) -> Land {
    let height = d.roll.between(15.0, 24.0);
    // From the high country's middle down to the river.
    let deep = d.drama(36.0, 108.0) * d.roll.between(0.88, 1.12);
    let quiet = Quiet {
        height,
        swells: d.roll.between(2.0, 3.0),
        sea: height * 0.5 - deep,
    };
    let up = country(&mut d);
    let character = d.roll.unit();
    let laid = if character < 0.4 {
        on_the_floor(&mut d, deep)
    } else if character < 0.68 {
        on_a_shelf(&mut d, deep)
    } else {
        on_the_edge(&mut d, deep)
    };
    let mut land = d.done(
        LandKind::Gorge,
        quiet,
        height + up,
        vec![laid.seat],
        laid.perches,
    );
    land.ways = laid.ways;
    land.lined = laid.lined;
    land
}

/// The high country: low hills, a ridge at its edge, a table or two. How high
/// it stands over its own ground.
fn country(d: &mut Draft) -> f32 {
    let (low, high) = (d.drama(9.0, 18.0), d.drama(22.0, 58.0));
    d.knolls(10, [0.0, 0.0], 90.0, (low, high), &[]);
    let up = d.drama(22.0, 64.0) * d.roll.between(0.8, 1.2);
    let (turn, wide) = (d.roll.between(0.0, 6.2), d.roll.between(0.4, 0.9));
    d.far_ridge(turn - wide, turn + wide, up);
    for _ in 0..d.roll.count(1, 3) {
        let (turn, out) = (
            d.roll.between(0.0, std::f32::consts::TAU),
            d.roll.between(330.0, 420.0),
        );
        let (tall, wide) = (
            d.drama(14.0, 40.0) * d.roll.between(0.7, 1.2),
            d.roll.between(50.0, 110.0),
        );
        let at = [out * libm::sinf(turn), -out * libm::cosf(turn)];
        d.level(
            &[at, [at[0] + wide * 0.5, at[1] - wide * 0.4]],
            wide,
            tall * 0.8 + 6.0,
            tall,
        );
    }
    up
}

/// The gorge along `line`: its water `wide`, its walls running back over
/// `walls` metres.
fn cut(d: &mut Draft, line: &[[f32; 2]], wide: f32, walls: f32) {
    d.bay(line, wide, walls, 4.0);
}

/// A side canyon with a brook in it, from the gorge at `to` back into the
/// high country on the side `away`, where it ends under a wall.
fn side_canyon(d: &mut Draft, to: [f32; 2], away: [f32; 2]) {
    let far = d.roll.between(170.0, 320.0);
    let bend = d.roll.near(0.0, 70.0);
    let on = |share: f32, aside: f32| {
        [
            to[0] + away[0] * far * share - away[1] * bend * aside,
            to[1] + away[1] * far * share + away[0] * bend * aside,
        ]
    };
    let (wide, walls) = (d.roll.between(6.0, 12.0), d.roll.between(38.0, 58.0));
    d.bay(
        &[to, on(0.35, 0.8), on(0.7, 0.3), on(1.0, 1.0)],
        wide,
        walls,
        1.6,
    );
}

/// Needles of rock the river left standing.
fn stacks(d: &mut Draft, at: [f32; 2], spread: f32, deep: f32) {
    for _ in 0..d.roll.count(1, 3) {
        let p = [
            at[0] + d.roll.near(0.0, spread),
            at[1] + d.roll.near(0.0, spread),
        ];
        let up = deep * d.roll.between(0.3, 0.8);
        let (wide, sides) = (
            d.roll.between(8.0, 18.0),
            up * d.roll.between(0.3, 0.5) + 6.0,
        );
        d.hill(&[p], wide, sides, up);
    }
}

/// The place on the floor, beside the river.
fn on_the_floor(d: &mut Draft, deep: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let water = d.roll.side();
    let over = d.roll.between(4.5, 7.0);
    let wide = d.roll.between(15.0, 26.0);
    let bank = hx + wide * 0.5 + d.roll.between(26.0, 36.0);
    let middle = [-water * bank * 0.42, 58.0];
    let river = middle[0] + water * bank;
    let walls = d.drama(100.0, 78.0) * d.roll.between(0.92, 1.1);
    let (swing, lead) = (d.roll.near(0.0, 60.0), d.roll.near(0.0, 90.0));
    let line = [
        [lead, -474.0],
        [lead * 0.4 - water * 50.0, -330.0],
        [river * 0.5 + swing * 0.4, -190.0],
        [river, -50.0],
        [river + water * 8.0, 90.0],
        [river * 0.6, 260.0],
        [swing, 360.0],
        [swing * 1.4, 474.0],
    ];
    cut(d, &line, wide, walls);
    // Its wide end, with a lake, is the one the visitor comes from or the one
    // they look towards.
    let (near, long) = (d.roll.unit() < 0.5, d.roll.between(70.0, 130.0));
    let z = if near { 408.0 } else { -392.0 };
    let x = if near { swing * 1.2 } else { lead * 0.7 };
    d.bay(
        &[[x - long, z], [x + long, z + 10.0]],
        84.0,
        walls * 0.8,
        9.0,
    );
    side_canyon(d, [river + water * 26.0, 20.0], [water, 0.0]);
    side_canyon(
        d,
        [river * 0.5 - water * 30.0, -200.0],
        [-water * 0.9, -0.43],
    );
    let rock = d.roll.unit();
    if rock < 0.7 {
        stacks(d, [x, z], 60.0, deep);
    }
    // A rock in the gorge carries the great house, the walls behind it.
    let room = d.room();
    let up = (d.drama(15.0, 42.0) * d.roll.between(0.9, 1.1)).min(deep * 0.6);
    let mut mount = Mount {
        foot: over,
        up,
        stretch: 0.0,
        sides: up * 0.8 + 10.0,
        out: up * 0.8 + 26.0,
        street: 12.0,
        lined: false,
        side: -water,
    };
    let before = mount.before(room);
    let at = [
        middle[0] + water * d.roll.between(0.0, 14.0),
        middle[1] - hz - before,
    ];
    if d.needs.perched {
        let round = room + mount.out + 12.0;
        d.firm(&[at], 2.0 * round, 30.0, over);
        d.mount(at, &mut mount);
    }
    let skirt = d.drama(40.0, 28.0);
    let seat = d.terrace(middle, [hx, hz], over, skirt);
    // The river keeps its bed beside the ground made for the place.
    let line = [
        [river, -120.0],
        [river, -50.0],
        [river + water * 8.0, 90.0],
        [river * 0.8, 200.0],
    ];
    d.bay(&line, wide, 12.0, 4.0);
    let perches = if d.needs.perched {
        vec![d.wind_up(middle, at, &mount, 0.0).0]
    } else {
        Vec::new()
    };
    // The road out, down the river.
    let front = middle[1] + hz + ROAD;
    let end = [swing * 1.1 - water * 34.0, 440.0];
    d.firm(&[end], 26.0, 26.0, 3.0);
    let line = [
        [middle[0], front],
        [
            (middle[0] * 1.4 + end[0]) * 0.5,
            front + (440.0 - front) * 0.4,
        ],
        end,
    ];
    d.even(&line, 11.0, 18.0);
    Laid {
        seat,
        perches,
        ways: vec![line.iter().map(|&p| d.frame.out(p)).collect()],
        lined: Vec::new(),
    }
}

/// The place on a shelf half way up a wall.
fn on_a_shelf(d: &mut Draft, deep: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let water = d.roll.side();
    let over = deep * d.roll.between(0.42, 0.58);
    let wide = d.roll.between(18.0, 34.0);
    let drop = over * d.drama(1.5, 0.75) + 16.0;
    let middle = [-water * hx * 0.55, 70.0];
    let river = middle[0] + water * (hx + drop + wide * 0.5 + 6.0);
    let walls = d.drama(96.0, 74.0) * d.roll.between(0.92, 1.1);
    let (swing, lead) = (d.roll.near(0.0, 70.0), d.roll.near(0.0, 80.0));
    let line = [
        [river * 0.3 + lead, -474.0],
        [river + water * 20.0, -300.0],
        [river - water * 14.0, -150.0],
        [river + water * 6.0, 0.0],
        [river, 150.0],
        [river - water * 26.0, 300.0],
        [river * 0.4 + swing, 474.0],
    ];
    cut(d, &line, wide, walls);
    let (lake, broad) = (d.roll.near(0.0, 40.0), d.roll.between(50.0, 110.0));
    d.bay(
        &[
            [river * 0.5 + lead - broad, -396.0],
            [river + broad * 0.6, -400.0 + lake * 0.4],
        ],
        80.0,
        walls * 0.8,
        8.0,
    );
    side_canyon(d, [river + water * 30.0, -90.0], [water, 0.1]);
    side_canyon(d, [river + water * 26.0, 210.0], [water * 0.92, 0.38]);
    stacks(d, [river + lead * 0.3, -330.0], 50.0, deep);
    let room = d.room();
    let mut mount = Mount {
        foot: over,
        up: d.drama(12.0, 32.0) * d.roll.between(0.9, 1.1),
        stretch: 0.0,
        sides: 52.0,
        out: 56.0,
        street: 34.0,
        lined: true,
        side: -water,
    };
    let before = mount.before(room);
    let at = [
        middle[0] - water * d.roll.between(0.0, 16.0),
        middle[1] - hz - before,
    ];
    if d.needs.perched {
        let round = room + mount.out + 14.0;
        d.firm(&[at], 2.0 * round, drop * 0.8, over);
        d.mount(at, &mut mount);
    }
    let seat = d.terrace(middle, [hx, hz], over, drop * 0.7);
    let (mut perches, mut lined) = (Vec::new(), Vec::new());
    if d.needs.perched {
        let (perch, way) = d.wind_up(middle, at, &mount, 0.0);
        perches.push(perch);
        lined.push((way, mount.street));
    }
    // The road climbs on along the wall to the high country.
    let front = middle[1] + hz + ROAD;
    let line = [
        [middle[0], front],
        [middle[0] - water * 30.0, front + (450.0 - front) * 0.5],
        [middle[0] - water * 110.0, 450.0],
    ];
    let high = (over + long(&line) * WAY_CLIMB * 1.35).min(deep + 4.0);
    d.firm(&line[2..], 22.0, 40.0, high);
    d.even(&line, 11.0, 24.0);
    Laid {
        seat,
        perches,
        ways: vec![line.iter().map(|&p| d.frame.out(p)).collect()],
        lined,
    }
}

/// The place on the edge, the drop before it.
fn on_the_edge(d: &mut Draft, deep: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let room = d.room();
    let over = deep + d.roll.between(0.0, 5.0);
    let middle = [0.0, 206.0 - hz * 0.7];
    let edge = middle[1] - hz;
    let wide = d.roll.between(18.0, 34.0);
    let walls = d.drama(76.0, 56.0) * d.roll.between(0.92, 1.1);
    let far = d.roll.side();
    // The gorge crosses ahead, a bend to either hand.
    let z = edge - walls * 0.72 - wide * 0.5;
    let (bow, fall) = (d.roll.between(30.0, 90.0), d.roll.near(0.0, 70.0));
    let line = [
        [-474.0, z - bow + fall],
        [-300.0, z - bow * 0.2],
        [-140.0, z + 4.0],
        [0.0, z],
        [140.0, z + 4.0],
        [310.0, z - bow * 0.5],
        [474.0, z - bow - fall],
    ];
    cut(d, &line, wide, walls);
    let long = d.roll.between(40.0, 100.0);
    d.bay(
        &[
            [far * 400.0, z - bow * 0.6],
            [far * (400.0 - long), z - bow * 0.6 - long],
        ],
        96.0,
        walls,
        9.0,
    );
    side_canyon(d, [-far * 250.0, z - 30.0], [-far * 0.4, -0.92]);
    side_canyon(d, [far * 210.0, z + 20.0], [far * 0.5, 0.87]);
    stacks(d, [far * 380.0, z - bow], 50.0, deep);
    let seat = d.terrace(middle, [hx, hz], over, walls * 0.55);
    // Beyond it the great house, over a bridge of land.
    let mut perches = Vec::new();
    let aside = d.roll.near(0.0, 24.0);
    let rise = d.drama(3.0, 15.0);
    if d.needs.perched {
        let at = [aside, z - wide * 0.5 - walls * 0.62 - room];
        let gap = edge - at[1] - room;
        let rise = rise.min(gap * WAY_CLIMB * 0.8);
        d.firm(&[at], 2.0 * room + 6.0, 26.0, over + rise);
        let line = [
            [aside * 0.3, edge + 5.0],
            [aside * 0.6, edge - gap * 0.5],
            [aside, at[1] + room + 1.0],
        ];
        d.approach(middle, line[0], 26.0, over);
        // As steep as rock stands: it is a bridge, not a dam.
        d.even(&line, 11.0, deep * 0.32 + 5.0);
        d.crown(&[at], room, over + rise);
        let mut way: Vec<[f32; 2]> = line.iter().map(|&p| d.frame.out(p)).collect();
        way.push(d.frame.out([aside, at[1] + room * 0.88]));
        perches.push(Perch {
            frame: d.frame.sub(at, [0.0, 1.0]),
            room,
            way,
        });
    }
    let front = middle[1] + hz + ROAD;
    let bend = d.roll.near(0.0, 60.0);
    let line = [
        [middle[0], front],
        [bend, front + (456.0 - front) * 0.5],
        [bend * 1.6, 456.0],
    ];
    d.even(&line, 11.0, 24.0);
    Laid {
        seat,
        perches,
        ways: vec![line.iter().map(|&p| d.frame.out(p)).collect()],
        lined: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::proof;
    use crate::seeded::LandKind;

    #[test]
    fn a_gorge_carries_every_place() {
        proof::lands(LandKind::Gorge, 0..120);
    }
}
