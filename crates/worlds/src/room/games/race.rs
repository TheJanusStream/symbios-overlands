//! The race: from the town through gates out to a place to find, and on to
//! another or home again.

use super::kit::*;
use super::*;
use crate::pds::play::ZoneRole;
use crate::pds::rules::RuleSound;

/// How long a course is best, and may be (m).
const BEST: f32 = 430.0;
const LONG: (f32, f32) = (180.0, 700.0);

/// How far apart two gates stand (m): as far as the first of these that one
/// runs straight, for that is what somebody does who sees the next one. Up a
/// ramp that bends they stand close.
const GAPS: [f32; 7] = [46.0, 40.0, 34.0, 28.0, 22.0, 16.0, 11.0];

/// The most gates a course has.
const MOST: u32 = 26;

/// Where the gates of a course along `way` stand, the first `from` metres
/// down it and the last at its end.
fn gates(field: &Field, way: &[[f32; 2]], from: f32) -> Vec<([f32; 2], [f32; 2])> {
    let (mut down, long) = (from, length(way));
    let mut stood: Vec<_> = field.spot(way, down).into_iter().collect();
    while long - down > 1.0 {
        let left = long - down;
        // The end, or a gate that is not a few steps before it.
        let gaps: Vec<f32> = std::iter::once(left)
            .filter(|&left| left <= GAPS[0] + 8.0)
            .chain(GAPS.into_iter().filter(|gap| gap + 9.0 <= left))
            .collect();
        let here = along(way, down).0;
        let straight = |gap: &&f32| field.walked.straight(here, along(way, down + **gap).0);
        let gap = gaps.iter().find(straight).or(gaps.last());
        down += gap.copied().unwrap_or(left);
        stood.extend(field.spot(way, down));
    }
    stood
}

pub(super) fn lay(field: &Field, table: &mut Table) -> Option<()> {
    // Every way out to one place, and from there to another or back.
    let mut courses: Vec<(f32, Vec<[f32; 2]>, &'static str)> = Vec::new();
    for (i, first) in field.places.iter().enumerate() {
        let out = field.walked.way(&field.reached, first.door);
        // A start one sees as one arrives is worth a longer way.
        let unseen = match field.side(along(&out, 14.0).0) {
            "ahead of you" => 0.0,
            "behind you" => 0.6,
            _ => 0.3,
        };
        let mut add = |line: Vec<[f32; 2]>, long: f32, ends: &'static str, luck: f32| {
            let luck = luck + unseen;
            if (LONG.0..=LONG.1).contains(&long) {
                courses.push(((long - BEST).abs() / BEST + luck, line, ends));
            }
        };
        add(
            out.clone(),
            first.far,
            first.name,
            table.roll.unit() * 0.4 + 0.2,
        );
        let onward = field.walked.reach(&[first.door], false);
        for (j, second) in field.places.iter().enumerate() {
            let luck = table.roll.unit() * 0.4;
            let Some(far) = field.walked.far(&onward, second.door).filter(|_| i != j) else {
                continue;
            };
            let on = field.walked.way(&onward, second.door);
            // A course that runs back the way it came is half as long.
            let new = on
                .iter()
                .filter(|&&p| out.iter().all(|&q| apart(p, q) > 12.0))
                .count();
            if new * 10 < on.len() * 6 {
                continue;
            }
            let line = out.iter().chain(on.iter().skip(1)).copied().collect();
            add(line, first.far + far, second.name, luck);
        }
    }
    let (_, line, ends) = courses.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))?;
    table.call(&[
        "The Long Lap",
        "Catch the Wind",
        "The Postman's Round",
        "Late for Dinner",
        "The Hare's Way",
    ]);
    let title = table.title.clone();
    // The start is a few steps before the visitor, where they look or go.
    let mut stood: Vec<[f32; 2]> = Vec::new();
    let spots = gates(field, &line, 12.0_f32.min(length(&line) * 0.2));
    let last = spots.len().checked_sub(1).filter(|&last| last >= 3)?;
    let mut order = 0;
    for (k, &(at, run)) in spots.iter().enumerate() {
        // Two gates in one place would be passed as one.
        if k != last && stood.iter().any(|&p| apart(p, at) < 9.0) {
            continue;
        }
        let gate = match k {
            0 => table.gate("start", ZoneRole::Start, 1),
            _ if k == last => table.gate("finish", ZoneRole::Finish, 1),
            _ => {
                order += 1;
                table.gate(&format!("gate_{order}"), ZoneRole::Gate, order)
            }
        };
        table.stand(&gate, at, run, None);
        if k == 0 || k == last {
            table.wear(field, at, run);
        }
        stood.push(at);
    }
    let finish = *stood.last()?;
    if !(2..=MOST).contains(&order)
        || stood[..stood.len() - 1]
            .iter()
            .any(|&p| apart(p, finish) < 9.0)
    {
        return None;
    }
    let told = format!("Run through all {order} gates to \"{ends}\".");
    table.announce(
        field,
        stood[0],
        &told,
        &format!("The green gate {} starts the clock.", field.side(stood[0])),
    )?;
    let prize = prize::make(table);
    let at = field.room_by(finish, 2.2, 9.0, 20.0)?;
    let back = unit([finish[0] - at[0], finish[1] - at[1]]);
    table.stand(&prize, at, back, None);
    table.when(began(), vec![hide(&prize)]);
    table.when(started(&title), vec![hide(&prize), sound(RuleSound::Gong)]);
    table.when(
        finished(&title),
        vec![
            show(&prize),
            sound(RuleSound::Fanfare),
            say("There! Now you know the way, you can do it faster."),
        ],
    );
    Some(())
}
