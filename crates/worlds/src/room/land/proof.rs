//! What every composed land and every place on it has to hold, asked of many
//! seeds at once.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::super::town::{along, length};
use super::apart;
use crate::TerrainProbe;
use crate::room::build::{Outline, outline};
use crate::seeded::{LandKind, PlaceKind, Recipe};

/// The steepest a way may be: a visitor walks it without climbing.
const WALKED: f32 = super::trial::WALKED;

/// The most shapes a land is laid of.
const MOST_SHAPES: usize = 80;

/// Whether a seed can say this pair.
fn meet(land: LandKind, place: PlaceKind) -> bool {
    match place {
        // Its quay is no seat: `seaside_tests` asks what it has to hold.
        PlaceKind::HarbourFront => false,
        PlaceKind::Steps => matches!(land, LandKind::Terraces | LandKind::Hill),
        _ => true,
    }
}

/// `land` under every place that can come on it.
pub fn lands(land: LandKind, seeds: std::ops::Range<u64>) {
    let all: Vec<_> = PlaceKind::ALL
        .into_iter()
        .filter(|&p| meet(land, p))
        .collect();
    check(seeds.map(|seed| {
        let mut recipe = Recipe::for_seed(seed);
        recipe.land = land;
        recipe.place = all[seed as usize % all.len()];
        recipe
    }));
}

/// `place` on every land it can come on.
pub fn places(place: PlaceKind, seeds: std::ops::Range<u64>) {
    let all: Vec<_> = LandKind::ALL
        .into_iter()
        .filter(|&l| meet(l, place))
        .collect();
    check(seeds.map(|seed| {
        let mut recipe = Recipe::for_seed(seed);
        recipe.place = place;
        recipe.land = all[seed as usize % all.len()];
        recipe
    }));
}

/// Asks everything of every recipe, a few at a time, and says all that is
/// wrong at once.
fn check(recipes: impl Iterator<Item = Recipe>) {
    let recipes: Vec<Recipe> = recipes.collect();
    let next = AtomicUsize::new(0);
    let wrong = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                while let Some(recipe) = recipes.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let found = asked(recipe);
                    wrong.lock().expect("nobody panics here").extend(found);
                }
            });
        }
    });
    let mut wrong: Vec<String> = wrong.into_inner().expect("nobody panics here");
    wrong.sort();
    assert!(
        wrong.is_empty(),
        "of {}:\n{}",
        recipes.len(),
        wrong.join("\n")
    );
}

/// All that is wrong with one world.
fn asked(recipe: &Recipe) -> Vec<String> {
    let mut wrong = Vec::new();
    let laid = outline(*recipe);
    let Outline {
        style,
        land,
        probe,
        town,
        ..
    } = &laid;
    let mut say = |what: String| {
        wrong.push(format!(
            "{} {:?} {:?} {:?}: {what}",
            recipe.seed, recipe.land, recipe.place, style.theme
        ));
    };
    if land.shapes.len() > MOST_SHAPES {
        say(format!("{} shapes", land.shapes.len()));
    }

    let seat = &land.seats[0];
    let ground = laid
        .laid_on()
        .footprint(seat.frame.at, seat.half[0].min(seat.half[1]) * 0.8);
    if ground.relief > 2.5 || ground.above_water < 1.6 {
        say(format!("its seat lies {ground:?}"));
    }
    let steep = town
        .streets
        .iter()
        .filter_map(|street| steepest(probe, &street.line))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((at, slope)) = steep.filter(|(_, slope)| *slope > WALKED) {
        say(format!(
            "a way is {slope:.2} steep at {:?}",
            land.frame.own(at)
        ));
    }
    let wet = town.streets.iter().find_map(|street| {
        let steps = (length(&street.line) / 5.0) as usize;
        (0..=steps)
            .map(|k| along(&street.line, k as f32 * 5.0).0)
            .find(|&p| probe.height_between(p) < probe.water_y() + 0.3)
    });
    if let Some(at) = wet {
        say(format!("a way is under water at {:?}", land.frame.own(at)));
    }
    // Where the visitor stands, and what they see first.
    let at = town.arrival.at;
    let ground = probe.footprint(at, 4.0);
    if ground.above_water < 1.0 || ground.steepest > 0.3 {
        say(format!(
            "its landing at {:?} of the seat lies {ground:?}",
            seat.frame.own(at)
        ));
    }
    let far = apart(at, town.arrival.toward).max(1.0);
    let eye = probe.height_between(at) + 2.4;
    for k in 1..=9 {
        let share = k as f32 * 4.0 / far;
        let p = [0, 1].map(|i| at[i] + (town.arrival.toward[i] - at[i]) * share);
        let near = k <= 5;
        if near
            && town
                .plots
                .iter()
                .chain(&town.broken)
                .any(|plot| plot.lot.off(p) < 1.0)
        {
            say(format!("a house stands {} m before the visitor", k * 4));
            break;
        }
        if probe.height_between(p) > eye {
            say(format!("land rises {} m before the visitor", k * 4));
            break;
        }
    }
    // The great house stands on ground that carries it, at a way.
    let ground = probe.footprint(town.landmark.frame.at, style.landmark.radius * 0.8);
    if ground.relief > 3.0 || ground.above_water < 1.0 {
        say(format!("its landmark lies {ground:?}"));
    }
    let off = town
        .streets
        .iter()
        .flat_map(|street| {
            let steps = (length(&street.line) / 5.0) as usize + 1;
            (0..=steps).map(|k| along(&street.line, k as f32 * 5.0).0)
        })
        .map(|p| apart(p, town.landmark.frame.at))
        .fold(f32::MAX, f32::min);
    // A compound is one great thing round its own court.
    if off > town.landmark.room + 30.0 && recipe.place != PlaceKind::Compound {
        say(format!("no way comes nearer its landmark than {off:.0} m"));
    }
    let houses = matches!(
        recipe.place,
        PlaceKind::Camp | PlaceKind::Farm | PlaceKind::Compound
    );
    if !houses && town.plots.len() < 6 {
        say(format!("{} houses", town.plots.len()));
    }
    if town.plots.len() > 95 {
        say(format!("{} houses", town.plots.len()));
    }
    if recipe.seed.is_multiple_of(30) {
        let again = outline(*recipe);
        if format!("{land:?}{town:?}") != format!("{:?}{:?}", again.land, again.town) {
            say("another world the second time".to_string());
        }
    }
    wrong
}

/// The steepest eight metres of `line`, and where.
fn steepest(probe: &TerrainProbe, line: &[[f32; 2]]) -> Option<([f32; 2], f32)> {
    let steps = (length(line) / 4.0) as usize;
    (0..steps)
        .map(|k| {
            let a = along(line, k as f32 * 4.0).0;
            let b = along(line, (k + 2) as f32 * 4.0).0;
            let run = apart(a, b).max(4.0);
            (
                a,
                (probe.height_between(a) - probe.height_between(b)).abs() / run,
            )
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
}
