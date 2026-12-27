//! A slope in broad steps, one over the other: a bow of terraces round a
//! bay, steps round the nose of a hill, or the straight walls of an old
//! quarry - over the sea, a lake, or a river in its plain.
//!
//! The steps are drawn flat, `x` along them and `z` down the slope, and then
//! bent ([`Bend`]): the same steps make a bow that holds the visitor or a
//! nose they walk round. A town of [`PlaceKind::Steps`] gets them all, each
//! deep enough for a street and its houses, with a stair from street to
//! street and a head over them for what it is known for; any other place gets
//! one broad step to itself, narrow ones over and under it, and the way up.

use super::{Draft, Land, Perch, Quiet, Seat, Step};
use crate::pds::LandShapeKind;
use crate::pds::types::Fp;
use crate::seeded::{LandKind, PlaceKind};

/// Level ground behind a street that has houses there (m).
const BEHIND: f32 = 26.0;

/// Level ground between a street and the lip it looks over (m).
const BEFORE: f32 = 7.5;

/// Before the lowest street: the street in, the first houses on both hands
/// and the visitor's own ground.
const FOOT: f32 = 64.0;

/// The most level ground a visitor needs before the place's own (m).
const FORECOURT: f32 = 46.0;

/// What the seed makes of a slope.
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// Its ends come round towards the visitor.
    Bow,
    /// It goes round a hill, its ends away from them.
    Nose,
    /// Cut into the hill, straight, its walls steep.
    Quarry,
}

/// What lies under it.
#[derive(Clone, Copy, PartialEq)]
enum Under {
    Sea,
    Lake,
    Plain,
}

/// A flat plan bent round a middle before it or behind it.
#[derive(Clone, Copy)]
struct Bend {
    /// The line that keeps its length.
    z: f32,
    radius: f32,
    /// `1` where the middle lies before the slope, `-1` behind it.
    toward: f32,
}

impl Bend {
    fn at(&self, [x, z]: [f32; 2]) -> [f32; 2] {
        let out = (self.radius - self.toward * (z - self.z)).max(8.0);
        let turn = x / self.radius;
        [
            out * libm::sinf(turn),
            self.z + self.toward * (self.radius - out * libm::cosf(turn)),
        ]
    }

    /// From `-half` to `half` along the slope at `z`.
    fn line(&self, z: f32, half: f32) -> Vec<[f32; 2]> {
        (0..=10)
            .map(|k| self.at([half * (k as f32 / 5.0 - 1.0), z]))
            .collect()
    }
}

/// One step of the flat plan.
struct Flat {
    /// Where its street runs, and how far to either side.
    z: f32,
    half: f32,
    behind: f32,
    before: f32,
    over: f32,
    /// Where its stair up starts, along the street.
    stair: f32,
}

pub(super) fn compose(mut d: Draft) -> Land {
    let town = d.place == PlaceKind::Steps;
    let shape = d
        .roll
        .pick(&[Shape::Bow, Shape::Bow, Shape::Nose, Shape::Quarry]);
    let under = d
        .roll
        .pick(&[Under::Sea, Under::Lake, Under::Lake, Under::Plain]);
    let rise = d.drama(6.0, 13.0) * d.roll.between(0.9, 1.1);
    // A quarry's walls are steeper than a hillside's.
    let wall = (rise * if shape == Shape::Quarry { 1.0 } else { 1.35 }).clamp(8.0, 15.0);
    let worn = if shape == Shape::Quarry { 0.08 } else { 0.25 };
    let low = d.roll.between(5.0, 8.0);
    let [hx, hz] = d.needs.place;
    let radius = match shape {
        Shape::Bow => d.roll.between(1.6, 2.4) * hx.max(95.0),
        Shape::Nose => d.roll.between(1.7, 2.5) * hx.max(110.0),
        Shape::Quarry => 2_000.0,
    };
    let head = d.needs.landmark + 6.0;
    let up_there = d.needs.perched || town;

    // The steps from the lowest up, as if the slope were straight.
    let mut flat: Vec<Flat> = Vec::new();
    let more = d.roll.unit();
    let lengths: [f32; 6] = std::array::from_fn(|_| d.roll.between(0.72, 1.08));
    let stairs: [f32; 6] = std::array::from_fn(|_| d.roll.between(0.3, 0.62));
    // The first stair goes on where the street in came: the eye runs up it.
    let (aside, straight) = (d.roll.side(), d.roll.chance(0.45));
    // Which step is the place's.
    let own;
    if town {
        let steps = 3 + (d.sliders.settled * 1.5 + more * 1.4) as usize;
        own = if steps > 3 {
            1 + usize::from(more > 0.5)
        } else {
            1
        };
        let mut z = 0.0;
        for k in 0..steps {
            let (before, half) = match k {
                0 => (FOOT, hx * 0.86),
                _ if k == own => (BEFORE, hx),
                _ => (BEFORE, hx * lengths[k]),
            };
            if k > 0 {
                z -= wall + before;
            }
            // Beside the square on its step; in the middle below it, and
            // again above where the way goes straight.
            let stair = if k == own {
                aside * 36.0
            } else if k < own || straight {
                0.0
            } else {
                let to = if k % 2 == 0 { aside } else { -aside };
                to * half * stairs[k]
            };
            flat.push(Flat {
                z,
                half,
                behind: BEHIND,
                before,
                over: low + rise * k as f32,
                stair,
            });
            z -= BEHIND;
        }
    } else {
        let below = d.roll.count(1, 2);
        let above = d.roll.count(2, 3);
        own = below;
        // Narrow steps bend, the place's own does not: they start past the
        // bow of their ends.
        let sag = |toward: f32| {
            if shape == Shape::Quarry || (shape == Shape::Bow) != (toward > 0.0) {
                0.0
            } else {
                (hx * hx / (2.0 * radius)).min(26.0)
            }
        };
        let mut z = hz + FORECOURT + sag(-1.0);
        for k in (0..below).rev() {
            let deep = d.roll.between(20.0, 30.0);
            flat.push(Flat {
                z: z + wall + deep * 0.5,
                half: hx * lengths[k],
                behind: deep * 0.5,
                before: deep * 0.5,
                over: low + rise * 0.8 * k as f32,
                stair: aside * (hx * stairs[k]).min(40.0),
            });
            z += wall + deep;
        }
        flat.reverse();
        let mut over = low + rise * 0.8 * below as f32;
        flat.push(Flat {
            z: 0.0,
            half: hx,
            behind: hz,
            before: hz + FORECOURT,
            over,
            // Past the landmark, where that stands at the seat's own head.
            stair: if d.needs.perched {
                0.0
            } else {
                aside * (d.needs.landmark + 15.0)
            },
        });
        let mut z = -hz - 10.0 - d.head() - sag(1.0);
        for k in 0..above {
            let deep = d.roll.between(24.0, 36.0);
            over += rise;
            flat.push(Flat {
                z: z - wall - deep * 0.5,
                half: hx * lengths[below + k] * 0.92,
                behind: deep * 0.5,
                before: deep * 0.5,
                over,
                stair: if k % 2 == 0 { aside } else { -aside } * hx * stairs[below + k],
            });
            z -= wall + deep;
        }
    }
    let top = flat.last().expect("a slope has steps");
    let crown = top.z - top.behind - wall - head;
    let summit = top.over + if town { rise.max(6.0) } else { rise };
    // The whole of it about the land's middle.
    let shift = {
        let (first, last) = (flat[0].z + flat[0].before, crown - head);
        let middle = (first + last) * 0.5;
        if town {
            18.0 - middle
        } else {
            (18.0 - middle).clamp(-60.0, 40.0)
        }
    };
    for step in &mut flat {
        step.z += shift;
    }
    let crown = crown + shift;
    let foot = flat[0].z + flat[0].before;
    // A nose is no narrower than its steps are deep: the highest still goes
    // round something.
    // Nor is a bow's middle on its lowest step: a stair there could not go
    // aslant, and would go straight up.
    let radius = match shape {
        Shape::Nose => radius.max(flat[own].z - crown + head + 45.0),
        _ => radius.max(foot - flat[own].z + 45.0),
    };
    let bend = Bend {
        z: flat[own].z,
        radius,
        toward: if shape == Shape::Nose { -1.0 } else { 1.0 },
    };

    // How far a step runs on past the place, along the whole hillside: until
    // it would leave the land, or come round before the visitor.
    let most = match shape {
        Shape::Bow => d.roll.between(1.1, 1.4),
        Shape::Nose => d.roll.between(1.45, 1.9),
        Shape::Quarry => d.roll.between(0.1, 0.15),
    };
    let sweep = |z: f32, share: f32| {
        let mut half = most * share * radius;
        while half > 60.0 {
            let [x, end] = bend.at([half, z]);
            if x.abs() < 372.0 && end < foot - 12.0 && end > -330.0 {
                break;
            }
            half -= 8.0;
        }
        half
    };

    // The mountain it is cut into: over a bow it goes round with the steps,
    // a nose is its end, and a quarry has it on three sides.
    let crest = summit * 0.72 + d.drama(34.0, 128.0) * d.roll.between(0.85, 1.15);
    let back = crown - head - d.roll.between(92.0, 118.0);
    let stray: [f32; 9] = std::array::from_fn(|_| d.roll.near(0.0, 13.0));
    let sides = d.roll.between(112.0, 145.0);
    let crag = d.roll.between(18.0, 46.0);
    let inside = |[x, z]: [f32; 2]| [x.clamp(-440.0, 440.0), z.clamp(-440.0, 440.0)];
    let ridge: Vec<[f32; 2]> = match shape {
        Shape::Bow => (0..9)
            .map(|k| {
                let along = (k as f32 / 4.0 - 1.0) * most * 1.04 * radius;
                inside(bend.at([along, back + stray[k]]))
            })
            .collect(),
        Shape::Nose => (0..5)
            .map(|k| {
                let share = k as f32 / 4.0;
                let z = crown - 20.0 + (-436.0 - crown + 20.0).min(-60.0) * share;
                [stray[k] * (1.0 + 4.0 * share), z.max(-440.0)]
            })
            .collect(),
        Shape::Quarry => {
            let wide = (most * radius + 84.0).min(420.0);
            [
                [-wide - 12.0, foot - 30.0],
                [-wide, (foot + crown) * 0.5],
                [-wide * 0.86, back * 0.86],
                [-wide * 0.4, back],
                [wide * 0.1, back - 12.0],
                [wide * 0.55, back],
                [wide * 0.9, back * 0.8],
                [wide, (foot + crown) * 0.5],
                [wide + 14.0, foot - 30.0],
            ]
            .iter()
            .zip(stray)
            .map(|(&[x, z], off)| inside([x + off, z + off]))
            .collect()
        }
    };
    if shape == Shape::Nose {
        // Broad enough for the highest steps to go round it.
        d.hill(
            &[[0.0, crown - 40.0], [0.0, crown - 90.0]],
            150.0,
            170.0,
            summit * 0.8,
        );
        d.hill(&ridge, 60.0, 190.0, crest * 0.8);
        // The land beside a nose is not empty: the range it comes out of.
        for side in [-1.0, 1.0] {
            let (x, up) = (d.roll.between(300.0, 390.0), d.roll.between(0.4, 0.75));
            let end = d.roll.between(-190.0, -20.0);
            let line = [
                [side * 90.0, -440.0],
                [side * x * 0.8, -400.0],
                [side * x, -300.0],
                [side * (x + 40.0), end],
            ];
            d.hill(&line, 26.0, 125.0, crest * up);
        }
    } else {
        d.hill(&ridge, crag, sides, crest);
    }
    for k in [1, 2, 3] {
        let [x, z] = ridge[(k * ridge.len() / 4).min(ridge.len() - 1)];
        let (broad, share, there) = (
            d.roll.between(70.0, 120.0),
            d.roll.between(0.22, 0.5),
            d.roll.chance(0.75),
        );
        d.part(|d| {
            if there {
                d.hill(&[[x, z - 12.0]], 10.0, broad, crest * share);
            }
        });
    }

    // What lies below.
    let shore = foot + d.roll.between(16.0, 40.0);
    let lean = d.roll.near(0.0, 60.0);
    match under {
        Under::Sea => {
            let half = (478.0 - shore).max(60.0);
            let deep = d.roll.between(11.0, 18.0);
            d.bay(
                &[[-420.0, 478.0 + lean], [0.0, 478.0], [420.0, 478.0 - lean]],
                half * 2.0,
                46.0,
                deep,
            );
            for side in [-1.0, 1.0] {
                let (x, z) = (d.roll.between(120.0, 330.0), d.roll.between(0.35, 0.8));
                let (broad, up) = (d.roll.between(36.0, 70.0), d.roll.between(1.3, 2.6));
                let there = d.roll.chance(0.7);
                d.part(|d| {
                    if there {
                        d.hill(&[[side * x, shore + half * z]], 12.0, broad, deep * up);
                    }
                });
            }
        }
        Under::Lake => {
            let half = ((430.0 - shore) * 0.5).clamp(40.0, 85.0);
            let middle = shore + half + 8.0;
            let long = d.roll.between(120.0, 240.0);
            let deep = d.roll.between(9.0, 15.0);
            d.bay(
                &[
                    [-long + lean, middle + 14.0],
                    [lean, middle],
                    [long + lean, middle + 22.0],
                ],
                half * 2.0,
                44.0,
                deep,
            );
        }
        Under::Plain => {
            let z = shore + d.roll.between(14.0, 30.0);
            let side = d.roll.side();
            let river = [
                [-side * 440.0, z + d.roll.between(40.0, 110.0)],
                [-side * 230.0, z + d.roll.between(20.0, 60.0)],
                [0.0, z],
                [side * 210.0, z + d.roll.between(10.0, 70.0)],
                [side * 440.0, z + d.roll.between(-30.0, 60.0)],
            ];
            let wide = d.roll.between(13.0, 26.0);
            d.stream(&river, wide, wide + 20.0);
        }
    }
    // The far side, where there is one, and hills in the corners.
    let far = d.drama(16.0, 44.0) * d.roll.between(0.8, 1.2);
    let end = d.roll.near(0.0, 90.0);
    if under != Under::Sea {
        d.hill(
            &[
                [-430.0, 400.0 + end * 0.3],
                [end, 452.0],
                [430.0, 400.0 - end * 0.3],
            ],
            20.0,
            88.0,
            far,
        );
    }
    d.ranges(5, if shape == Shape::Bow { 0.4 } else { 0.7 });
    d.rolling(4, foot.max(hx + 60.0) + 20.0);

    // The steps, the lowest first, each with ground under the wall of the
    // next: that one cuts into it.
    let mut seats = Vec::new();
    let mut laid = Vec::new();
    let runs: [f32; 9] = std::array::from_fn(|_| d.roll.between(0.74, 1.0));
    for (k, step) in flat.iter().enumerate() {
        if k == own && !town {
            // The place's own: an oblong, and the visitor's ground before it.
            let front = [[-24.0, step.z + hz + 18.0], [24.0, step.z + hz + 18.0]];
            d.pier(&front, 58.0, wall, step.over, worn);
            seats.push(d.oblong([0.0, step.z], [hx, hz], wall, step.over));
        }
        if k == 0 && town {
            // The visitor's ground, and the street in.
            let z = step.z + step.before * 0.5 - 8.0;
            let half = step.half - step.before * 0.5;
            let line = [[-half, z], [half, z]];
            d.pier(&line, step.before + 18.0, wall, step.over, worn);
        }
        // Then on along the hillside.
        let before = step.before.min(18.0);
        let deep = before + step.behind.min(30.0) + wall;
        let z = if town || k != own {
            step.z + before - deep * 0.5
        } else {
            step.z - step.behind - d.head() - wall + deep * 0.5
        };
        let half = sweep(z, runs[k]).max(if town { step.half } else { 96.0 });
        laid.push(half);
        let line = bend.line(z, half - deep * 0.4);
        d.pier(&line, deep, wall, step.over, worn);
    }
    // Narrow ones on, up the mountain, where nobody lives.
    let on = d.roll.count(1, 3);
    for (k, run) in runs[6..].iter().enumerate() {
        let deep = d.roll.between(17.0, 27.0);
        let z = crown - head - 12.0 - (k as f32 + 0.5) * (wall + 23.0);
        let half = sweep(z, run * 0.8);
        d.part(|d| {
            if k < on && z > -400.0 && shape != Shape::Nose {
                let over = summit + rise * (k + 1) as f32;
                d.shelf(&bend.line(z, half), deep + wall, wall, over, worn + 0.15);
            }
        });
    }
    // The head of them all.
    let seat = [0.0, crown];
    if up_there {
        d.shelf(&[seat], head * 2.0 + 4.0, wall, summit, worn);
    }

    // The stairs, from street to street.
    let mut stairs = Vec::new();
    let (mut starts, mut ends) = (Vec::new(), Vec::new());
    for k in 0..flat.len() {
        let step = &flat[k];
        let last = k + 1 == flat.len();
        if last && !up_there {
            break;
        }
        let from = if !town && k == own {
            step.z - step.behind - d.head() + 9.0
        } else {
            step.z
        };
        let to = match flat.get(k + 1) {
            None => crown + head * 0.86,
            Some(next) if !town && k + 1 == own => next.z + next.before - 9.0,
            Some(next) => next.z,
        };
        // Under the head the stair ends in its middle.
        let x = step.stair;
        let end = if last {
            (x * 0.12).clamp(-head * 0.3, head * 0.3)
        } else {
            x
        };
        let stair = [bend.at([x, from]), bend.at([end, to])];
        let long = super::apart(stair[0], stair[1]);
        let up = flat.get(k + 1).map_or(summit, |next| next.over) - step.over;
        // Where the slope is short the stair goes aslant: away from the
        // middle where the step runs far enough, or back towards it.
        ends.push(end);
        let grade = if town { 0.24 } else { 0.145 };
        let more = ((up / grade) * (up / grade) - long * long).max(0.0).sqrt();
        let out = if x == 0.0 { aside } else { x.signum() };
        let start = if x.abs() + more < laid[k] - 16.0 {
            x + out * more
        } else {
            x - out * more
        };
        starts.push(start);
        let stair = [bend.at([start, from]), stair[1]];
        let sides = (up * 0.75).clamp(4.0, 9.0);
        d.lay(LandShapeKind::Ramp, &stair, 7.0, sides, 0.0)
            .weathered = Fp(0.0);
        stairs.push(stair.map(|p| d.frame.out(p)).to_vec());
    }

    let toward = [0.0, foot + 200.0];
    let mut perches = Vec::new();
    let mut ways = Vec::new();
    let mut steps = Vec::new();
    if town {
        for (k, step) in flat.iter().enumerate() {
            let line = bend.line(step.z, step.half - 9.0);
            steps.push(Step {
                line: line.into_iter().map(|p| d.frame.out(p)).collect(),
                behind: step.behind,
                before: step.before,
                main: k == own,
                stair: stairs[k].clone(),
            });
            // Each a seat, the square's first.
            let seat = Seat {
                frame: d.frame.sub(
                    [0.0, step.z + (step.before - step.behind) * 0.5],
                    [0.0, -1.0],
                ),
                half: [step.half * 0.6, (step.behind + step.before) * 0.5],
            };
            if k == own {
                seats.insert(0, seat);
            } else {
                seats.push(seat);
            }
        }
        perches.push(Perch {
            frame: d
                .frame
                .sub(seat, [toward[0] - seat[0], toward[1] - seat[1]]),
            room: head - 1.0,
            way: Vec::new(),
        });
    } else {
        // The way up from the place, from step to step.
        let below: Vec<_> = stairs.drain(..own).collect();
        ways.extend(below);
        // Along each step's own bend from one stair to the next.
        let mut up: Vec<[f32; 2]> = Vec::new();
        for (k, stair) in stairs.iter().enumerate() {
            let step = &flat[own + k];
            if k > 0 {
                let (from, to) = (ends[own + k - 1], starts[own + k]);
                for part in 1..5 {
                    let x = from + (to - from) * part as f32 / 5.0;
                    up.push(d.frame.out(bend.at([x, step.z])));
                }
            }
            up.extend(stair);
        }
        if up_there {
            perches.push(Perch {
                frame: d
                    .frame
                    .sub(seat, [toward[0] - seat[0], toward[1] - seat[1]]),
                room: head - 1.0,
                way: up,
            });
        } else if !up.is_empty() {
            ways.push(up);
        }
    }
    let height = d.roll.between(12.0, 18.0);
    let quiet = Quiet {
        height,
        swells: d.roll.between(1.8, 2.8),
        sea: height * d.roll.between(0.2, 0.3),
    };
    let relief = height + summit + crest * 0.95;
    let mut land = d.done(LandKind::Terraces, quiet, relief, seats, perches);
    land.ways = ways;
    land.steps = steps;
    land
}

#[cfg(test)]
mod tests {
    use super::super::trial::{WALKED, place_on, recipe, seeds, trial};
    use super::*;

    /// Whatever stands on it, a slope's steps are level and dry, its stairs
    /// walkable, and its first seat is where the place goes.
    #[test]
    fn every_place_stands_on_a_slope() {
        seeds(|seed| {
            let place = place_on(LandKind::Terraces, seed);
            let world = trial(recipe(seed, LandKind::Terraces, place));
            let mut wrong = world.faults(WALKED, true);
            let seat = world.land.seats[0];
            let ground = world
                .laid_on()
                .footprint(seat.frame.at, seat.half[0].min(seat.half[1]) * 0.6);
            if ground.relief > 1.5 || ground.above_water < 3.0 {
                wrong.push(format!("the seat: {ground:?}"));
            }
            if world.town.plots.len() < 6 && place == PlaceKind::Steps {
                wrong.push(format!("{} houses", world.town.plots.len()));
            }
            (!wrong.is_empty()).then(|| format!("{place:?}: {wrong:?}"))
        });
    }
}
