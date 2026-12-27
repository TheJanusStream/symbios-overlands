//! A town's hill on open land. One of three: a round hill with a street of
//! houses winding up it to the great house on top; a rock with steep sides
//! and level ground above, the town at its foot; or a long back of land with
//! the place along its spine. Round it lies a country: a river at its foot,
//! low hills, a lake, a ridge where the eye ends.

use super::winding::{APRON, Mount, ROAD, STREET_CLIMB, WAY_CLIMB, long};
use super::{Draft, Land, Perch, Quiet, Seat};
use crate::seeded::LandKind;

/// How high the plain lies over the sea, about (m).
const PLAIN: f32 = 5.0;

#[derive(Clone, Copy, PartialEq)]
enum Character {
    Round,
    Rock,
    Back,
}

/// A land's town: its ground, the hill over it, and its ways.
struct Laid {
    seat: Seat,
    perches: Vec<Perch>,
    ways: Vec<Vec<[f32; 2]>>,
    lined: Vec<(Vec<[f32; 2]>, f32)>,
    /// A path on along the spine, laid once the country stands.
    past: Option<[[f32; 2]; 3]>,
    /// The great house's ground, and how high over the sea.
    crown: ([f32; 2], f32),
    /// The place's middle, how high it lies over the sea, and its highest
    /// ground (m).
    middle: [f32; 2],
    over: f32,
    top: f32,
    /// How far its foot reaches to either side (m).
    foot: f32,
}

pub(super) fn compose(mut d: Draft) -> Land {
    let character = match d.roll.unit() {
        u if u < 0.4 => Character::Round,
        u if u < 0.7 => Character::Rock,
        _ => Character::Back,
    };
    let water = d.roll.side();
    far_ridges(&mut d, character);
    let laid = match character {
        Character::Round => round(&mut d, water),
        Character::Rock => rock(&mut d, water),
        Character::Back => back(&mut d, water),
    };
    country(&mut d, &laid);
    rivers(&mut d, water, laid.foot, character);
    // Last, over whatever water lies in its way.
    let down = road_down(&mut d, &laid);
    let past = laid.past.map(|past| {
        // From beside the great house, on ground as high.
        let (at, top) = laid.crown;
        let beside = [(at[0] + past[0][0]) * 0.5, (at[1] + past[0][1]) * 0.5];
        d.firm(&[beside, past[0]], 14.0, 9.0, top);
        let end = (top - long(&past) * WAY_CLIMB * 1.3)
            .max(laid.over * 0.55)
            .max(PLAIN);
        d.firm(&past[2..], 20.0, 40.0, end);
        d.even(&past, 8.0, 14.0);
        past.iter().map(|&p| d.frame.out(p)).collect()
    });
    let height = d.roll.between(16.0, 23.0);
    let quiet = Quiet {
        height,
        swells: d.roll.between(2.0, 3.2),
        sea: height * d.roll.between(0.2, 0.27),
    };
    let relief = height + laid.top;
    let mut land = d.done(LandKind::Hill, quiet, relief, vec![laid.seat], laid.perches);
    land.ways = laid.ways;
    land.ways.push(down);
    land.ways.extend(past);
    land.lined = laid.lined;
    land
}

/// Low hills on every side.
fn country(d: &mut Draft, laid: &Laid) {
    let about = match laid.perches.first() {
        Some(perch) => [0.0, (laid.middle[1] + d.frame.own(perch.frame.at)[1]) * 0.5],
        None => laid.middle,
    };
    let (low, high) = (d.drama(10.0, 24.0), d.drama(24.0, 66.0));
    // Off the place, the great house, and the way between them.
    let mut keep = vec![(laid.middle, d.needs.place[0].max(d.needs.place[1]) + APRON)];
    for perch in &laid.perches {
        keep.extend(perch.way.iter().map(|&p| (d.frame.own(p), 34.0)));
        keep.push((d.frame.own(perch.frame.at), perch.room + 14.0));
    }
    let clear = laid.foot * 0.8;
    d.knolls(11, about, clear, (low, high), &keep);
}

/// What the eye ends at: a ridge ahead, now and then one at a side, and a
/// hill that stands alone. Laid first, so that the place's own ground cuts
/// into it.
fn far_ridges(d: &mut Draft, character: Character) {
    let up = d.drama(36.0, 135.0) * d.roll.between(0.75, 1.2);
    let (ahead, wide, second) = (
        d.roll.near(0.0, 0.5),
        d.roll.between(0.45, 0.95),
        d.roll.unit(),
    );
    // A long back runs on ahead itself, and has its ridge beside it.
    let (ahead, wide) = match character {
        Character::Back => (d.roll.side() * (1.35 + ahead * 0.4), wide * 0.6),
        _ => (ahead, wide),
    };
    d.far_ridge(ahead - wide, ahead + wide, up);
    let side = d.roll.side();
    let (from, low) = (d.roll.between(1.5, 1.9), d.roll.between(0.3, 0.6));
    if second < 0.6 {
        d.far_ridge(side * from, side * (from + 0.8), up * low);
    }
    let (turn, out) = (d.roll.between(0.9, 1.35), d.roll.between(330.0, 380.0));
    let (tall, broad) = (d.drama(16.0, 52.0), d.roll.between(1.3, 2.2));
    if character == Character::Rock || second > 0.7 {
        let at = [-side * out * libm::sinf(turn), -out * libm::cosf(turn)];
        d.hill(&[at], 34.0, tall * broad + 12.0, tall);
    }
}

/// The way from before the place down to the plain, and off the land.
fn road_down(d: &mut Draft, laid: &Laid) -> Vec<[f32; 2]> {
    let (middle, over) = (laid.middle, laid.over);
    let front = middle[1] + laid.seat.half[1] + ROAD;
    let side = d.roll.side();
    let need = (over - PLAIN).max(0.0) / WAY_CLIMB;
    let room = 452.0 - front;
    // It swings the wider the less room there is to get down in.
    let swing = ((need - room).max(0.0) * 0.55 + d.roll.between(18.0, 44.0)).min(120.0);
    let line = vec![
        [middle[0], front],
        [middle[0] + side * swing * 0.6, front + room * 0.22],
        [middle[0] + side * swing, front + room * 0.42],
        [middle[0] - side * swing * 0.5, front + room * 0.74],
        [middle[0] - side * swing * 0.2, front + room],
    ];
    d.firm(&line[4..], 24.0, 30.0, PLAIN.min(over));
    d.even(&line, 9.0, 16.0);
    line.into_iter().map(|p| d.frame.out(p)).collect()
}

/// A round hill, a street of houses winding up it.
fn round(d: &mut Draft, water: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let over = d.drama(9.0, 26.0) * d.roll.between(0.88, 1.12);
    let share = if d.needs.perched { 1.0 } else { 0.65 };
    let room = d.room();
    let out = d.roll.between(58.0, 78.0);
    let mut mount = Mount {
        foot: over,
        up: d.drama(20.0, 46.0) * share * d.roll.between(0.88, 1.12),
        stretch: d.roll.between(0.0, 14.0),
        sides: out + 14.0,
        out,
        street: 35.0,
        lined: true,
        side: -water,
    };
    let before = mount.before(room);
    let reach = room + out;
    let middle = [0.0, (before + reach - APRON) * 0.5];
    let at = [d.roll.near(0.0, 8.0), middle[1] - hz - before];
    // The hill's body carries both the place and the hill on top of it.
    let wide = (hx * 0.92).max(reach + 16.0 + mount.stretch);
    let skirt = (over - PLAIN) * d.drama(6.5, 4.0) + 34.0;
    d.hill(
        &[[0.0, middle[1] + 34.0], [at[0], at[1]]],
        2.0 * wide,
        skirt,
        (over - PLAIN).max(3.0),
    );
    d.mount(at, &mut mount);
    let seat = d.terrace(middle, [hx, hz], over, 26.0);
    let (perch, way) = d.wind_up(middle, at, &mount, 0.0);
    Laid {
        seat,
        perches: vec![perch],
        ways: Vec::new(),
        lined: vec![(way, mount.street)],
        past: None,
        crown: (at, over + mount.up),
        middle,
        over,
        top: over + mount.up,
        foot: wide + skirt,
    }
}

/// A rock with steep sides, level on top; the town at its foot.
fn rock(d: &mut Draft, water: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let over = d.drama(7.0, 12.0) * d.roll.between(0.9, 1.1);
    let room = d.room();
    let up = d.drama(20.0, 52.0) * d.roll.between(0.88, 1.12);
    let sides = up * d.drama(0.8, 0.5) + 9.0;
    let mut mount = Mount {
        foot: over,
        up,
        stretch: d.roll.between(16.0, 58.0),
        sides,
        out: sides + d.roll.between(17.0, 26.0),
        street: 12.0,
        lined: false,
        side: water,
    };
    let before = mount.before(room);
    let reach = room + mount.out;
    let middle = [0.0, (before + reach - APRON) * 0.5 + 10.0];
    let at = [d.roll.near(0.0, 16.0), middle[1] - hz - before];
    let wide = hx.max(reach + mount.stretch) + 10.0;
    d.hill(
        &[[0.0, middle[1] + 20.0], at],
        2.0 * wide,
        60.0,
        over - PLAIN + 1.5,
    );
    d.mount(at, &mut mount);
    let seat = d.terrace(middle, [hx, hz], over, 24.0);
    // The landmark in the middle, a smaller house at either end of the rock
    // where there is room for one.
    let (perch, _) = d.wind_up(middle, at, &mount, 0.0);
    let mut perches = vec![perch];
    let small = (mount.stretch * 0.5 - 2.0).min(12.0);
    if small >= 6.5 {
        for side in [1.0, -1.0] {
            let x = at[0] + side * (room + small - 1.0);
            perches.push(Perch {
                frame: d.frame.sub([x, at[1]], [-side * 0.35, 1.0]),
                room: small,
                way: Vec::new(),
            });
        }
    }
    Laid {
        seat,
        perches,
        ways: Vec::new(),
        lined: Vec::new(),
        past: None,
        crown: (at, over + mount.up),
        middle,
        over,
        top: over + mount.up,
        foot: wide + 40.0,
    }
}

/// A long back of land, the place along its spine.
fn back(d: &mut Draft, water: f32) -> Laid {
    let [hx, hz] = d.needs.place;
    let over = d.drama(17.0, 54.0) * d.roll.between(0.9, 1.1);
    let room = d.room();
    let up = d.drama(9.0, 26.0) * d.roll.between(0.85, 1.15);
    let middle = [0.0, d.roll.between(66.0, 84.0)];
    let edge = middle[1] - hz;
    let run = (up / STREET_CLIMB).max(80.0);
    let bend = d.roll.near(0.0, 34.0);
    let at = [bend, edge - run - room];
    // The spine, never straight, runs on past the great house and out.
    let (front, tail) = (d.roll.near(0.0, 40.0), d.roll.near(0.0, 60.0));
    let spine = [
        [front, middle[1] + hz + 110.0],
        middle,
        [bend * 0.6, (edge + at[1]) * 0.5],
        [bend, at[1] - 20.0],
        [bend + tail, -430.0],
    ];
    let skirt = d.roll.between(105.0, 135.0);
    d.hill(&spine, 90.0, skirt, over - PLAIN);
    // Broader where the place is.
    d.hill(&[middle], 2.0 * hx, 90.0, (over - PLAIN) * 0.45);
    d.hill(&[at], 2.0 * room + 20.0, 90.0, up);
    d.firm(&[at], 2.0 * room + 4.0, 24.0, over + up);
    let seat = d.terrace(middle, [hx, hz], over, 52.0);
    let climb = [
        [middle[0], edge + 6.0],
        [bend * 0.35 + d.roll.near(0.0, 14.0), edge - run * 0.45],
        [bend, at[1] + room + 2.0],
    ];
    let wide = 38.0;
    d.approach(middle, climb[0], wide, over);
    d.even(&climb, wide, 34.0);
    d.crown(&[at], room, over + up);
    let mut way: Vec<[f32; 2]> = climb.iter().map(|&p| d.frame.out(p)).collect();
    way.push(d.frame.out([bend, at[1] + room * 0.88]));
    let perch = Perch {
        frame: d.frame.sub(at, [0.0, 1.0]),
        room,
        way: way.clone(),
    };
    // And a path along the spine to its end, past the great house.
    let past = [
        [bend + water * (room + 7.0), at[1] - 4.0],
        [bend + water * room * 0.6 + tail * 0.2, at[1] - room - 44.0],
        [bend + tail * 0.8, -384.0],
    ];
    Laid {
        seat,
        perches: vec![perch],
        ways: Vec::new(),
        lined: vec![(way, wide)],
        past: (long(&past) > 90.0).then_some(past),
        crown: (at, over + up),
        middle,
        over,
        top: over + up,
        foot: hx + 95.0,
    }
}

/// A river at the hill's foot, its lake, and a pool on the other side.
fn rivers(d: &mut Draft, water: f32, foot: f32, character: Character) {
    let at =
        |d: &mut Draft, more: f32| water * (foot + d.roll.between(14.0, 34.0) + more).min(420.0);
    let near = [
        [at(d, 100.0), -452.0],
        [at(d, 50.0), -270.0],
        [at(d, 6.0), -110.0],
        [at(d, 0.0), 40.0],
        [at(d, 24.0), 190.0],
        [at(d, -40.0), 330.0],
    ];
    let wide = d.roll.between(13.0, 26.0);
    d.stream(&near, wide, wide + 24.0);
    let lake = [
        [water * d.roll.between(210.0, 290.0), 400.0],
        [water * d.roll.between(330.0, 400.0), 370.0],
    ];
    let (broad, deep) = (d.roll.between(110.0, 210.0), d.roll.between(7.0, 13.0));
    d.bay(&lake, broad, 80.0, deep);
    let (turn, big, there) = (
        d.roll.between(1.2, 2.5),
        d.roll.between(50.0, 130.0),
        d.roll.unit(),
    );
    if there < 0.7 || character == Character::Back {
        let out = d.roll.between(350.0, 400.0);
        let x = -water * out * libm::sinf(turn);
        let z = -out * libm::cosf(turn);
        d.bay(&[[x, z], [x * 0.96, z + big]], big, 60.0, 6.0);
    }
}

#[cfg(test)]
mod tests {
    use super::super::proof;
    use crate::seeded::LandKind;

    #[test]
    fn a_hill_carries_every_place() {
        proof::lands(LandKind::Hill, 0..120);
    }
}
