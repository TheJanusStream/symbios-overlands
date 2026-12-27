//! Rows of houses on steps: a street runs along every step, its houses on the
//! uphill side, each looking out over the roofs of the row below it, and
//! stairs of ways go from street to street up to what stands at the head. The
//! visitor comes in at the foot, between the first houses, and sees all of it
//! stacked before them.
//!
//! The steps are the land's ([`Land::steps`](super::super::land::Land)): it
//! knows how they bend and where a stair can go. A land with one seat gets the
//! same town laid out on level ground, its streets in bows one behind the
//! other.

use super::style::{Front, Style};
use super::{Arrival, Lot, Row, Side, Site, Town, Use, along, length};
use crate::room::land::{Frame, Step, apart};
use crate::room::layout::Layout;
use crate::seeded::{LandKind, Sliders};

/// How far behind each other the streets run on level ground (m).
const PITCH: f32 = 31.0;

/// From the lowest street down to where the street in begins (m), and from
/// there to where the visitor stands.
const IN: f32 = 38.0;
const BACK: (f32, f32) = (13.0, 17.0);

/// The most small things that stand about.
const MOST_THINGS: usize = 22;

fn streets(sliders: Sliders) -> usize {
    if sliders.settled > 0.45 { 4 } else { 3 }
}

pub(super) fn reach(land: LandKind, sliders: Sliders, style: &Style) -> [f32; 2] {
    if land == LandKind::Terraces {
        // Of one step: how far it runs to either side, and half its depth.
        return [74.0 + 50.0 * sliders.settled, 17.0];
    }
    let head = if style.perched {
        6.0
    } else {
        2.0 * style.landmark.radius + 10.0
    };
    let deep = IN + PITCH * streets(sliders) as f32 + head;
    [82.0 + 40.0 * sliders.settled, deep * 0.5]
}

/// The steps of a town on one level seat, in bows one behind the other.
fn level(s: &mut Site<'_>) -> Vec<Step> {
    let [hx, hz] = s.seat.half;
    let count = streets(s.sliders);
    let (bow, aside) = (s.roll.between(6.0, 16.0) * s.roll.side(), s.roll.side());
    let line = |z: f32, half: f32, s: &Site<'_>| -> Vec<[f32; 2]> {
        (0..=10)
            .map(|k| {
                let x = k as f32 / 5.0 - 1.0;
                s.out([x * half, z + bow * x * x])
            })
            .collect()
    };
    let mut steps = Vec::new();
    let mut z = hz - IN;
    for k in 0..count {
        // The seat's corners are round.
        let (short, dz) = (hx.min(hz) + 6.0, (z.abs() - (hz - hx).max(0.0)).max(0.0));
        let room = (hx - hz).max(0.0) + (short * short - dz * dz).max(0.0).sqrt() - 14.0;
        let half = room.min(hx - 6.0)
            * if k == 1 {
                1.0
            } else {
                s.roll.between(0.7, 0.95)
            };
        let x = if k == 1 { aside * 34.0 } else { 0.0 };
        let next = if k + 1 == count {
            z - PITCH + 4.0
        } else {
            z - PITCH
        };
        let end = if k + 1 == count { 0.0 } else { x };
        // The last goes on to where the land's own way up begins.
        let up = match s.land.perches.first() {
            Some(perch) if k + 1 == count && s.perched() => perch.way[0],
            _ => s.out([end, next]),
        };
        steps.push(Step {
            line: line(z, half, s),
            behind: PITCH - 4.0,
            before: 4.0,
            main: k == 1,
            stair: vec![s.out([x, z]), up],
        });
        z -= PITCH;
    }
    steps
}

/// The side of `line` its houses stand on: away from the visitor.
fn uphill(s: &Site<'_>, line: &[[f32; 2]]) -> Side {
    let (at, run) = along(line, length(line) * 0.5);
    let out = Side::Right.out(run);
    let z = |p: [f32; 2]| s.seat.frame.own(p)[1];
    if z([at[0] + out[0], at[1] + out[1]]) < z(at) {
        Side::Right
    } else {
        Side::Left
    }
}

fn across(side: Side) -> Side {
    match side {
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let wealth = s.sliders.settled;
    let on_steps = !s.land.steps.is_empty();
    let steps = if on_steps {
        s.land.steps.clone()
    } else {
        level(&mut s)
    };
    let own = |s: &Site<'_>, p: [f32; 2]| s.seat.frame.own(p);
    let middle = |step: &Step| along(&step.line, length(&step.line) * 0.5).0;

    // The head: what the town is known for looks down over all of it.
    if !s.perched() {
        let at = match s.land.perches.first() {
            Some(perch) if on_steps => own(&s, perch.frame.at),
            _ => {
                let last = steps.last().expect("a town has streets");
                let [x, z] = own(&s, middle(last));
                [x, z - PITCH - s.style.landmark.radius]
            }
        };
        s.landmark(at, [0.0, 1.0]);
    }

    // The street in, up to the lowest street.
    let paved = wealth > 0.3;
    let width = 5.0 + 1.4 * wealth;
    let foot = own(&s, middle(&steps[0]));
    let gate = [foot[0] + s.roll.near(0.0, 7.0), foot[1] + IN];
    let bend = s.roll.near(0.0, 3.0);
    let main = s.street(
        &[gate, [foot[0] + bend, foot[1] + IN * 0.45], foot],
        width,
        true,
    );
    let back = s.roll.between(BACK.0, BACK.1);
    let landing = {
        let (start, run) = along(&main, 0.0);
        [start[0] - run[0] * back, start[1] - run[1] * back]
    };
    s.way(vec![landing, main[0]], width * 0.8, paved);
    let next = along(&main, 6.0).0;
    let court = Frame::new(landing, [next[0] - landing[0], next[1] - landing[1]]);
    s.keep(Lot {
        frame: court.sub([0.0, -2.0], [0.0, -1.0]),
        half: [18.0, 12.0],
    });

    // A street along every step, and the stairs between them.
    let lane = 4.2 + 0.8 * wealth;
    for step in &steps {
        let wide = if step.main { width } else { lane };
        s.way(step.line.clone(), wide, paved || step.main);
    }
    for step in steps.iter().filter(|step| step.stair.len() > 1) {
        s.way(step.stair.clone(), 5.0, true);
    }

    // The square, behind its street.
    let square = {
        let step = steps.iter().find(|step| step.main).unwrap_or(&steps[0]);
        let at = own(&s, middle(step));
        let deep = (step.behind - width * 0.5 - 2.0) * 0.5;
        let half = [s.roll.between(13.0, 16.0) + 4.0 * wealth, deep];
        s.square([at[0], at[1] - width * 0.5 - deep], half)
    };
    let heart = own(&s, square.frame.at);

    // Buildings of the theme's own: beside the square, and at the ends of
    // some of the streets, looking out.
    let hand = s.roll.side();
    let beside = square.half[0] + 13.0;
    for side in [hand, -hand] {
        s.stand([heart[0] + side * beside, heart[1]], [0.0, 1.0], 5.5, 11.0);
    }
    // Each is dear to draw and to keep: no more of them than tell the place.
    let mut more = 1 + usize::from(wealth > 0.6);
    for (k, step) in steps.iter().enumerate() {
        let (left, take) = (s.roll.chance(0.5), s.roll.chance(0.4 + 0.4 * wealth));
        if !take || more == 0 || (step.main && k > 0) {
            continue;
        }
        more -= 1;
        let long = length(&step.line);
        let (spot, run) = along(&step.line, if left { 11.0 } else { long - 11.0 });
        let out = uphill(&s, &step.line).out(run);
        let off = lane * 0.5 + 12.0;
        let at = own(&s, [spot[0] + out[0] * off, spot[1] + out[1] * off]);
        let look = own(&s, spot);
        s.stand(at, [look[0] - at[0], look[1] - at[1]], 5.5, 11.0);
    }

    // Houses: on both hands of the street in, then along every step.
    for side in Side::BOTH {
        let row = Row {
            to: length(&main) - 1.0,
            ..Row::close(Front::Street)
        };
        s.row(&main, width, side, row);
    }
    let last = steps.len() - 1;
    for (k, step) in steps.iter().enumerate() {
        let up = uphill(&s, &step.line);
        let wide = if step.main { width } else { lane };
        // Fewer the higher, and never the same.
        let share = (0.62 + 0.4 * wealth - 0.1 * k as f32 * (1.0 - wealth)).min(1.0);
        let row = Row {
            from: s.roll.between(0.0, 9.0),
            to: length(&step.line) - s.roll.between(0.0, 9.0),
            gap: (1.0, 5.2 - 3.0 * wealth),
            filled: share,
            ragged: 0.6,
            front: match k {
                _ if step.main => Front::Square,
                _ if k == last && wealth < 0.6 => Front::Edge,
                _ => Front::Street,
            },
        };
        s.row(&step.line, wide, up, row);
        if k == 0 {
            // The lowest has room on its other hand as well.
            let row = Row {
                filled: share * 0.8,
                ..row
            };
            s.row(&step.line, wide, across(up), row);
        }
    }

    // What stands about.
    s.thing(heart, [0.0, 1.0], 3.4, Use::Centre);
    let stalls = 2 + (3.0 * wealth) as usize;
    for k in 0..stalls {
        let x = (k as f32 + s.roll.between(0.2, 0.8)) / stalls as f32 * 2.0 - 1.0;
        let z = -(square.half[1] - 2.6);
        s.thing(
            [heart[0] + x * (square.half[0] - 2.5), heart[1] + z],
            [0.0, 1.0],
            2.0,
            Use::Market,
        );
    }
    s.wayside(&main, width, 14.0);
    for step in steps.iter().filter(|step| step.stair.len() > 1) {
        s.wayside(&step.stair, 5.6, 19.0);
    }
    for step in &steps {
        let (wide, stride) = if step.main {
            (width, 24.0)
        } else {
            (lane, 40.0)
        };
        s.wayside(&step.line, wide, stride);
    }
    s.yards(0.25);
    // Each costs a hundred parts in some styles: the last ones go first.
    s.things.truncate(MOST_THINGS);
    // Trees at the lip, where they leave the view open between them.
    for step in &steps[1..] {
        let down = across(uphill(&s, &step.line));
        let mut at = s.roll.between(6.0, 16.0);
        while at < length(&step.line) - 4.0 {
            let (spot, run) = along(&step.line, at);
            let out = down.out(run);
            let (off, size, there) = (
                step.before.min(7.0) - 1.2,
                s.roll.between(0.4, 0.62),
                s.roll.chance(0.55),
            );
            if there && apart(spot, middle(step)) > 14.0 {
                s.tree([spot[0] + out[0] * off, spot[1] + out[1] * off], size);
            }
            at += s.roll.between(10.0, 17.0);
        }
    }
    s.gardens(0.4);

    let gate_right = s.roll.side() > 0.0;
    let toward = middle(&steps[0]);
    s.done(Arrival {
        at: landing,
        toward,
        layout: Layout::Forecourt,
        gate_right,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::room::land::trial::{WALKED, recipe, seeds, trial};
    use crate::seeded::PlaceKind;

    /// On the steps made for it and on level ground alike: houses in rows,
    /// ways that are walked, and one of them up to the landmark; twice the
    /// same.
    #[test]
    fn a_town_stands_on_its_steps() {
        seeds(|seed| {
            let land = [
                LandKind::Terraces,
                LandKind::Hill,
                LandKind::Terraces,
                LandKind::Valley,
            ][seed as usize % 4];
            let said = recipe(seed, land, PlaceKind::Steps);
            let world = trial(said);
            let mut wrong = world.faults(WALKED, land == LandKind::Terraces);
            let houses = world.town.plots.len();
            if !(7..=90).contains(&houses) {
                wrong.push(format!("{houses} houses"));
            }
            if !world.joined() {
                wrong.push("no way to the landmark".into());
            }
            if seed % 20 == 0 {
                let again = trial(said);
                assert_eq!(format!("{:?}", world.town), format!("{:?}", again.town));
            }
            (!wrong.is_empty()).then(|| format!("{land:?}: {wrong:?}"))
        });
    }
}
