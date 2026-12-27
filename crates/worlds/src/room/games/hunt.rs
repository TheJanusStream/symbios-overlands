//! The treasure hunt: something small lies at every place to find, and a few
//! more where nobody was asked to look.

use super::kit::*;
use super::*;
use crate::pds::play::CollectibleToken as Token;
use crate::pds::rules::RuleSound;

/// How many lie about in all, and with how few it is still a hunt.
const MANY: usize = 7;
const FEW: usize = 5;

/// How far down the ways to the places the others lie at the most (m).
const NEAR: f32 = 420.0;

pub(super) fn lay(field: &Field, table: &mut Table) -> Option<()> {
    let mut places: Vec<Place> = field
        .places
        .iter()
        .filter(|p| p.far <= 900.0)
        .cloned()
        .collect();
    // Not to the end of the world and back where there is enough before it.
    let near = places.iter().filter(|place| place.far <= 560.0).count();
    if near >= 2 {
        places.retain(|place| place.far <= 560.0);
    }
    let (token, titles, what): (_, &[&str], _) = table.roll.pick(&[
        (
            Token::Coin,
            &["The Miser's Coins", "Seven Lost Coins", "Small Change"][..],
            "coins",
        ),
        (
            Token::Seed,
            &[
                "The Lost Seeds",
                "Seven Sleeping Seeds",
                "What the Wind Took",
            ][..],
            "seeds",
        ),
        (
            Token::Gem,
            &[
                "The Broken Necklace",
                "Seven Bright Stones",
                "The Magpie's Hoard",
            ][..],
            "gems",
        ),
    ]);
    table.call(titles);
    let mut lies: Vec<([f32; 2], Option<f32>)> =
        places.iter().map(|place| (place.at, place.floor)).collect();
    if let Some(through) = &field.finds.through {
        let [x, y, z] = through.point(through.long() * 0.5, 0.0);
        let mouth = through.ends[0].at;
        if field
            .walked
            .far(&field.reached, mouth)
            .is_some_and(|far| far < 600.0)
        {
            lies.push(([x, z], Some(y)));
        }
    }
    // The rest beside the ways to them, off the trodden middle, and each far
    // from the others.
    let mut beside: Vec<[f32; 2]> = Vec::new();
    for place in &places {
        let way = field.walked.way(&field.reached, place.door);
        for (at, run) in field.spots(&way, 30.0, 25.0) {
            if field
                .walked
                .far(&field.reached, at)
                .is_none_or(|far| far > NEAR)
            {
                continue;
            }
            for side in [7.0, -7.0] {
                let p = [at[0] - run[1] * side, at[1] + run[0] * side];
                let reached = field.walked.far(&field.reached, p).is_some();
                if reached && field.walked.straight(at, p) && field.free(p, 0.4) {
                    beside.push(p);
                }
            }
        }
    }
    spread(&mut lies, &beside, field.home);
    // Where hardly a place is walked to, over the open land about the town.
    let about = lies.len() < FEW;
    if about {
        let open: Vec<[f32; 2]> = field
            .walked
            .points()
            .filter(|&p| {
                let far = field.walked.far(&field.reached, p);
                field.walked.under(p) == Under::Land
                    && far.is_some_and(|far| (35.0..=280.0).contains(&far))
                    && field.free(p, 0.8)
            })
            .collect();
        spread(&mut lies, &open, field.home);
    }
    let count = lies.len();
    if count < FEW {
        return None;
    }
    let told = if about {
        format!("{count} {what} lie about the town. Bring them all home.")
    } else {
        format!("{count} {what} lie at the far places. Bring them all home.")
    };
    let near: Vec<&str> = places.iter().take(3).map(|place| place.name).collect();
    let more = if near.is_empty() {
        "Look behind the houses as well.".to_string()
    } else {
        format!("Look at \"{}\".", near.join("\", \""))
    };
    let first = places.first().map_or(lies[0].0, |place| {
        along(&field.walked.way(&field.reached, place.door), 14.0).0
    });
    table.announce(field, first, &told, &more)?;
    let thing = table.token(token, [1.0; 3]);
    for (at, floor) in lies {
        table.stand(&thing, at, [0.0, -1.0], floor);
    }
    let (prize, again) = prize::home(field, table)?;
    let title = table.title.clone();
    table.when(began(), vec![hide(&prize), hide(&again)]);
    table.when(
        completed(&title),
        vec![
            show(&prize),
            show(&again),
            sound(RuleSound::Fanfare),
            say("That was the last one. Go home and look what is waiting for you!"),
        ],
    );
    table.when(entered(&again), vec![start_over(&title)]);
    Some(())
}

/// Lays pieces at some of `spots` until there are enough, each far from the
/// others and none under the visitor's nose at `home`.
fn spread(lies: &mut Vec<([f32; 2], Option<f32>)>, spots: &[[f32; 2]], home: [f32; 2]) {
    while lies.len() < MANY {
        let off = |p: [f32; 2]| {
            let nearest = lies
                .iter()
                .map(|&(at, _)| apart(at, p))
                .fold(f32::MAX, f32::min);
            nearest.min(apart(home, p) * 1.5)
        };
        let best = spots
            .iter()
            .map(|&p| (off(p), p))
            .filter(|&(off, _)| off > 18.0)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, at)) = best else {
            break;
        };
        lies.push((at, None));
    }
}
