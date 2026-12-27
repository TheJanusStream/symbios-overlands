//! Follow the light: a small light goes ahead along the trails, waits until
//! one is there, and goes on - to a place its world has kept for the end.

use super::kit::*;
use super::*;
use crate::pds::rules::RuleSound;

/// How far it goes at a time (m), and how often.
const HOP: f32 = 40.0;
const MOST: usize = 10;

pub(super) fn lay(field: &Field, table: &mut Table) -> Option<()> {
    let end = field
        .places
        .iter()
        .filter(|place| (110.0..=560.0).contains(&place.far))
        .map(|place| (place.far.min(400.0) + table.roll.unit() * 160.0, place))
        .max_by(|a, b| a.0.total_cmp(&b.0))?
        .1
        .clone();
    let mut way = field.walked.way(&field.reached, end.door);
    if end.floor.is_none() {
        way.push(end.at);
    }
    let long = length(&way) - 13.0;
    let hop = (long / (MOST - 1) as f32).max(HOP);
    let mut spots: Vec<([f32; 2], Option<f32>)> = field
        .spots(&way, 13.0, hop)
        .into_iter()
        .map(|(at, _)| (at, None))
        .collect();
    if let Some(floor) = end.floor {
        spots.push((end.at, Some(floor)));
    }
    if spots.len() < 4 {
        return None;
    }
    table.call(&[
        "The Small Light",
        "After the Wisp",
        "Where Are You Going?",
        "The Shy One",
    ]);
    table.announce(
        field,
        spots[0].0,
        "Follow the small light. It wants to show you something.",
        &format!("It waits {}, and it is patient.", field.side(spots[0].0)),
    )?;
    let coats = table.coats;
    let steps: Vec<_> = spots
        .iter()
        .enumerate()
        .map(|(k, &(at, floor))| {
            let wisp = table.area(&format!("wisp_{}", k + 1), 5.0, vec![made::wisp(&coats)]);
            table.stand(&wisp, at, [0.0, -1.0], floor);
            wisp
        })
        .collect();
    let prize = prize::make(table);
    // In a cave its sparks would go through the roof: before the mouth.
    let by = field.room_by(end.door, 2.2, 8.0, 22.0)?;
    let back = unit([end.door[0] - by[0], end.door[1] - by[1]]);
    table.stand(&prize, by, back, None);
    let again = prize::again(field, table, by, 6.5)?;
    let title = table.title.clone();
    let mut hidden: Vec<_> = steps[1..].iter().map(hide).collect();
    hidden.extend([hide(&prize), hide(&again)]);
    table.when(began(), hidden);
    let last = steps.len() - 1;
    for k in 0..last {
        table.when(
            entered(&steps[k]),
            vec![
                hide(&steps[k]),
                show(&steps[k + 1]),
                sound(RuleSound::Chime),
            ],
        );
    }
    table.when(
        entered(&steps[last]),
        vec![
            show(&prize),
            show(&again),
            sound(RuleSound::Fanfare),
            say(&format!("\"{}\": it wanted you to see this.", end.name)),
        ],
    );
    table.when(entered(&again), vec![start_over(&title)]);
    Some(())
}
