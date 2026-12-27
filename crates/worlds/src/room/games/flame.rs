//! Carry the flame: from bowl to bowl along a trail, each lit before the
//! light one carries dies.

use super::kit::*;
use super::*;
use crate::pds::rules::RuleSound;

/// How many bowls there are after the first.
const LEGS: usize = 4;

/// How long the way is, and best (m).
const LONG: (f32, f32) = (130.0, 640.0);
const BEST: f32 = 340.0;

const TIMER: &str = "The flame";

pub(super) fn lay(field: &Field, table: &mut Table) -> Option<()> {
    let end = field
        .places
        .iter()
        .filter(|place| place.floor.is_none() && (LONG.0..=LONG.1).contains(&place.far))
        .map(|place| {
            let luck = table.roll.unit() * 0.4;
            ((place.far - BEST).abs() / BEST + luck, place)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))?
        .1
        .clone();
    let way = field.walked.way(&field.reached, end.door);
    let gap = (length(&way) - 14.0) / LEGS as f32;
    let spots = field.spots(&way, 14.0, gap);
    // One of them may fall into a tunnel.
    if spots.len() < 4 {
        return None;
    }
    table.call(&[
        "The Little Flame",
        "Do Not Let It Die",
        "The Lamplighter",
        "Fire for the Far Side",
    ]);
    let told = format!(
        "Take the flame and carry it from bowl to bowl to \"{}\".",
        end.name
    );
    let more = format!(
        "It does not live long. The first bowl stands {}, the light shows you the next.",
        field.side(spots[0].0)
    );
    table.announce(field, spots[0].0, &told, &more)?;
    let coats = table.coats;
    let mut areas = Vec::new();
    let mut flames = Vec::new();
    let last = spots.len() - 1;
    let bowl = table.make("bowl", 0.9, made::bowl("", &coats));
    for (k, &(at, run)) in spots.iter().enumerate() {
        let n = k + 1;
        // Beside the trail, which stays free.
        let side = if k % 2 == 0 { 2.0 } else { -2.0 };
        let by = [at[0] - run[1] * side, at[1] + run[0] * side];
        table.stand(&bowl, by, run.map(|v| -v), None);
        let area = table.area(&format!("by_bowl_{n}"), 7.0, vec![prize::shaft(&coats)]);
        table.stand(&area, by, run, None);
        let flame = table.make(&format!("fire_{n}"), 0.5, made::blaze(coats.glow, &coats));
        table.stand(&flame, by, run, None);
        areas.push(area);
        flames.push(flame);
    }
    let legs: Vec<u32> = spots
        .windows(2)
        .map(|pair| {
            let far = field.way(pair[0].0, pair[1].0).map(|(_, far)| far);
            far.map(seconds)
        })
        .collect::<Option<_>>()?;
    let prize = prize::make(table);
    let by = field.room_by(spots[last].0, 2.2, 9.0, 20.0)?;
    let back = unit([end.door[0] - by[0], end.door[1] - by[1]]);
    table.stand(&prize, by, back, None);
    // As it is before the first bowl is lit.
    let cold = |rest: &[Thing]| -> Vec<_> { flames.iter().chain(rest).map(hide).collect() };
    table.when(began(), cold(&areas[1..]));
    table.when(began(), vec![hide(&prize)]);
    // The first takes back what a game before it left.
    let mut first: Vec<_> = flames[1..].iter().map(hide).collect();
    first.extend([
        hide(&prize),
        show(&flames[0]),
        hide(&areas[0]),
        show(&areas[1]),
        start_timer(TIMER, legs[0]),
        sound(RuleSound::Chime),
        say("You have it. Run for the light!"),
    ]);
    table.when(entered(&areas[0]), first);
    for k in 1..last {
        table.when(
            entered(&areas[k]),
            vec![
                show(&flames[k]),
                hide(&areas[k]),
                show(&areas[k + 1]),
                start_timer(TIMER, legs[k]),
                sound(RuleSound::Chime),
            ],
        );
    }
    table.when(
        entered(&areas[last]),
        vec![
            show(&flames[last]),
            hide(&areas[last]),
            stop_timer(TIMER),
            show(&prize),
            show(&areas[0]),
            sound(RuleSound::Fanfare),
            say("It burns! All the way from the town, and you carried it."),
        ],
    );
    let mut out = cold(&areas[1..]);
    out.extend([
        show(&areas[0]),
        sound(RuleSound::Buzz),
        say("The flame has died. The first bowl has another."),
    ]);
    table.when(ran_out(TIMER), out);
    Some(())
}

use crate::room::finds::stand::Thing;
