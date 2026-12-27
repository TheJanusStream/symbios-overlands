//! One mountain over a plain, seen from everywhere: a white cone, a crooked
//! horn, or a volcano with a crater at its top and old lava running down it.
//! The place lies at its foot, or higher, on a shoulder that looks out over
//! the plain.

use super::{Draft, Land, Perch, Quiet};
use crate::pds::LandShapeKind;
use crate::pds::types::Fp;
use crate::seeded::LandKind;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// Even all round, steeper to the top.
    Cone,
    /// Its top leans to one side; ridges run up to it.
    Horn,
    /// A crater at its top, lava down its sides, small cones about it.
    Fire,
}

pub(super) fn compose(mut d: Draft) -> Land {
    let [hx, hz] = d.needs.place;
    let shape = d.roll.pick(&[Shape::Cone, Shape::Horn, Shape::Fire]);
    let high = d.drama(140.0, 285.0) * d.roll.between(0.92, 1.08);
    let wide = d.roll.between(225.0, 275.0);
    let aside = d.roll.side();
    // On a shoulder it stands nearer, and the place higher.
    let shoulder = d.roll.chance(0.42);
    let low = d.roll.between(4.5, 7.5);
    let over = if shoulder {
        low + d.drama(20.0, 46.0) * d.roll.between(0.85, 1.15)
    } else {
        low
    };
    let seat_z = if shoulder { 38.0 } else { 78.0 };
    let summit = [
        aside * d.roll.between(0.0, 46.0),
        (seat_z - hz - d.head() - d.roll.between(150.0, 190.0)).max(-262.0),
    ];
    let at = |turn: f32, out: f32| {
        [
            summit[0] + out * libm::sinf(turn),
            summit[1] - out * libm::cosf(turn),
        ]
    };

    // The plain first: low hills, and what water it has.
    let front = seat_z + hz + 60.0;
    d.rolling(6, 255.0);
    d.ranges(6, 0.72);
    let far = d.drama(14.0, 40.0);
    for side in [-1.0, 1.0] {
        let (x, up, there) = (
            d.roll.between(400.0, 440.0),
            d.roll.between(0.7, 1.4),
            d.roll.chance(0.75),
        );
        let (from, to) = (d.roll.between(-300.0, -60.0), d.roll.between(120.0, 330.0));
        d.part(|d| {
            if there {
                d.hill(
                    &[[side * x, from], [side * (x + 16.0), to]],
                    14.0,
                    95.0,
                    far * up,
                );
            }
        });
    }
    let water = d.roll.unit();
    let hand = d.roll.side();
    if water < 0.42 {
        // A lake the mountain is seen in.
        let half = d.roll.between(42.0, 74.0);
        let z = (front + half + 26.0).min(400.0);
        let long = d.roll.between(80.0, 190.0);
        let deep = d.roll.between(8.0, 13.0);
        let x = hand * d.roll.between(20.0, 120.0);
        d.bay(
            &[[x - long, z + 26.0], [x, z], [x + long, z + 34.0]],
            half * 2.0,
            46.0,
            deep,
        );
        let x = -hand * d.roll.between(270.0, 350.0);
        let z = d.roll.between(-60.0, 180.0);
        d.bay(&[[x, z], [x + 40.0, z + 60.0]], 80.0, 40.0, 7.0);
    } else if water < 0.74 {
        // A river round its foot.
        let x = hand * (hx + d.roll.between(60.0, 90.0)).max(wide * 0.72);
        let river = [
            [hand * 440.0, -d.roll.between(150.0, 330.0)],
            [x + hand * 90.0, -60.0],
            [x, seat_z],
            [hand * d.roll.between(60.0, 140.0), front + 60.0],
            [-hand * d.roll.between(60.0, 160.0), front + 110.0],
            [-hand * 440.0, 420.0],
        ];
        let broad = d.roll.between(16.0, 30.0);
        d.stream(&river, broad, broad + 26.0);
    } else {
        // A coast: the sea on one side of the plain.
        let shore = (hx + 120.0).max(250.0);
        let half = 478.0 - shore;
        let lean = d.roll.near(0.0, 70.0);
        let deep = d.roll.between(10.0, 16.0);
        d.bay(
            &[
                [hand * (478.0 + lean), -470.0],
                [hand * 478.0, 0.0],
                [hand * (478.0 - lean), 470.0],
            ],
            half * 2.0,
            60.0,
            deep,
        );
        let z = d.roll.between(60.0, 260.0);
        d.hill(&[[hand * (shore + half * 0.6), z]], 14.0, 60.0, deep * 2.0);
    }

    // The mountain.
    let lean = d.roll.between(0.0, std::f32::consts::TAU);
    match shape {
        Shape::Cone => {
            d.hill(&[summit], 10.0, wide, high * 0.42);
            d.hill(&[at(lean, 8.0)], 10.0, wide * 0.66, high * 0.33);
            d.hill(&[at(lean, 14.0)], 6.0, wide * 0.36, high * 0.29);
        }
        Shape::Horn => {
            let step = d.roll.between(16.0, 26.0);
            d.hill(&[summit], 24.0, wide, high * 0.34);
            d.hill(&[at(lean, step)], 14.0, wide * 0.62, high * 0.3);
            d.hill(&[at(lean, step * 2.2)], 8.0, wide * 0.34, high * 0.24);
            d.hill(&[at(lean, step * 3.1)], 3.0, wide * 0.17, high * 0.2);
            // Ridges up to it, a saddle on each.
            for k in 0..3 {
                let turn = lean + 1.1 + k as f32 * 2.1 + d.roll.near(0.0, 0.35);
                let (out, up) = (d.roll.between(0.72, 0.98), d.roll.between(0.16, 0.3));
                let bend = d.roll.near(0.0, 0.3);
                let line = [
                    at(turn, 26.0),
                    at(turn + bend * 0.5, wide * out * 0.5),
                    at(turn + bend, wide * out),
                ];
                d.hill(&line, 6.0, wide * 0.3, high * up);
            }
        }
        Shape::Fire => {
            let mouth = d.roll.between(66.0, 104.0);
            d.hill(&[summit], 30.0, wide, high * 0.44);
            d.hill(&[at(lean, 6.0)], mouth * 0.7, wide * 0.6, high * 0.36);
            let deep = high * d.roll.between(0.17, 0.24);
            let pit = d.lay(
                LandShapeKind::Crater,
                &[at(lean, 6.0)],
                mouth,
                mouth * 0.5,
                deep,
            );
            pit.weathered = Fp(0.7);
            // Lava: from under the rim down and out over the plain.
            for k in 0..d.roll.count(4, 6) {
                let turn = lean + k as f32 * 1.12 + d.roll.near(0.0, 0.3);
                let (out, thick) = (d.roll.between(0.95, 1.45), d.roll.between(6.0, 13.0));
                let (a, b) = (d.roll.near(0.0, 0.22), d.roll.near(0.0, 0.3));
                let line = [
                    at(turn, mouth * 0.9),
                    at(turn + a, wide * 0.55),
                    at(turn + b, wide * out),
                ];
                let broad = d.roll.between(12.0, 24.0);
                d.hill(&line, broad, 20.0, thick);
            }
            // Small cones about it.
            for _ in 0..d.roll.count(2, 4) {
                let (turn, out) = (d.roll.between(1.2, 5.1), d.roll.between(0.95, 1.4));
                let (up, broad) = (d.roll.between(16.0, 34.0), d.roll.between(40.0, 64.0));
                let there = at(turn, wide * out);
                d.hill(&[there], 12.0, broad, up);
                d.lay(LandShapeKind::Crater, &[there], 22.0, 12.0, up * 0.3);
            }
        }
    }

    // The place's ground, and the visitor's before it.
    let wall = if shoulder { 44.0 } else { 56.0 };
    let toward = [0.0, 400.0];
    let ends = [[0.0, seat_z + hz + 22.0], [0.0, seat_z + hz + 24.0]];
    d.shelf(&ends, 74.0, wall, over, 0.4);
    let seat = d.oblong([0.0, seat_z], [hx, hz], wall, over);

    // What it is known for higher up the mountain.
    let mut perches = Vec::new();
    let mut ways = Vec::new();
    let (climbs, turn) = (
        d.drama(13.0, 30.0) * d.roll.between(0.85, 1.15),
        d.roll.side(),
    );
    if d.needs.perched {
        let room = d.needs.landmark + 5.0;
        let spot = [summit[0] * 0.3, seat_z - hz - 26.0 - climbs * 0.7 - room];
        let foot = [spot[0] * 0.4 + turn * 12.0, seat_z - hz + 8.0];
        let gate = [spot[0], spot[1] + room * 0.86];
        let line = d.part(|d| {
            d.shelf(&[spot], room * 2.0 + 10.0, 24.0, over + climbs, 0.35);
            d.climb(foot, gate, climbs, turn)
        });
        perches.push(Perch {
            frame: d
                .frame
                .sub(spot, [toward[0] - spot[0], toward[1] - spot[1]]),
            room,
            way: d.out(&line),
        });
    }
    if shoulder {
        // And the way down to the plain, along the mountain's side.
        let fall = over - low;
        let from = [-hand * (hx - 8.0), seat_z + hz * 0.3];
        let to = [
            -hand * (hx + 74.0),
            seat_z + hz * 0.3 + (fall / 0.24).min(230.0),
        ];
        d.platform(&[to], 34.0, 40.0, low);
        let line = d.climb(from, to, fall, hand);
        ways.push(d.out(&line));
    }
    let height = d.roll.between(10.0, 16.0);
    let quiet = Quiet {
        height,
        swells: d.roll.between(1.8, 2.8),
        sea: height * d.roll.between(0.18, 0.27),
    };
    let mut land = d.done(LandKind::Peak, quiet, height + high, vec![seat], perches);
    land.ways = ways;
    land
}

#[cfg(test)]
mod tests {
    use super::super::trial::{WALKED, place_on, recipe, seeds, trial};
    use super::*;

    /// Whatever stands on it, its ground is level and dry and its ways are
    /// walked.
    #[test]
    fn every_place_stands_on_it() {
        seeds(|seed| {
            let place = place_on(LandKind::Peak, seed);
            let world = trial(recipe(seed, LandKind::Peak, place));
            let mut wrong = world.faults(WALKED, true);
            let seat = world.land.seats[0];
            let ground = world
                .laid_on()
                .footprint(seat.frame.at, seat.half[0].min(seat.half[1]) * 0.8);
            if ground.relief > 1.5 || ground.above_water < 3.0 {
                wrong.push(format!("the seat: {ground:?}"));
            }
            (!wrong.is_empty()).then(|| format!("{place:?}: {wrong:?}"))
        });
    }
}
