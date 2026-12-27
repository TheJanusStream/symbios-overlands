//! What the tests of the lands and the places share: a world composed, read
//! and laid out, with nothing built, and what a visitor on foot asks of it.

use super::{Land, apart};
use crate::TerrainProbe;
use crate::room::build::{Outline, outline};
use crate::room::town::{self, Town, style::Style};
use crate::seeded::{BiomeArchetype, LandKind, PlaceKind, Recipe, ThemeArchetype};

pub struct Trial {
    pub recipe: Recipe,
    pub style: Style,
    pub land: Land,
    pub probe: TerrainProbe,
    pub before: Option<TerrainProbe>,
    pub town: Town,
}

/// The recipe of `seed` with its land and its place said, every theme and
/// every end of the sliders met over some hundred seeds.
pub fn recipe(seed: u64, land: LandKind, place: PlaceKind) -> Recipe {
    let mut recipe = Recipe::for_seed(seed);
    recipe.land = land;
    recipe.place = place;
    recipe.theme = ThemeArchetype::ALL[seed as usize % ThemeArchetype::ALL.len()];
    recipe.biome = BiomeArchetype::ALL[seed as usize % BiomeArchetype::ALL.len()];
    match seed % 5 {
        0 => recipe.sliders.settled = 0.0,
        1 => recipe.sliders.settled = 1.0,
        _ => {}
    }
    match seed % 7 {
        0 => recipe.sliders.dramatic = 0.0,
        1 => recipe.sliders.dramatic = 1.0,
        _ => {}
    }
    recipe
}

pub fn trial(recipe: Recipe) -> Trial {
    let Outline {
        style,
        land,
        probe,
        before,
        town,
        ..
    } = outline(recipe);
    Trial {
        recipe,
        style,
        land,
        probe,
        before,
        town,
    }
}

/// The place `seed` stands on `land`, of all some seed could: a harbour front
/// wants a shore, a town of steps a slope.
pub fn place_on(land: LandKind, seed: u64) -> PlaceKind {
    let all: Vec<PlaceKind> = PlaceKind::ALL
        .into_iter()
        .filter(|place| {
            let mut themes = ThemeArchetype::ALL.into_iter();
            themes.any(|theme| place.suits(theme, land) > 0)
        })
        .collect();
    all[seed as usize % all.len()]
}

/// The steepest a way may be: a visitor walks it without climbing.
pub const WALKED: f32 = 0.42;

/// Judges the worlds of 120 seeds, some at a time, and names every one that
/// `judge` finds fault with.
pub fn seeds(judge: impl Fn(u64) -> Option<String> + Sync) {
    const HANDS: u64 = 6;
    let judge = &judge;
    let mut faults: Vec<(u64, String)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..HANDS)
            .map(|hand| {
                scope.spawn(move || {
                    (hand..120)
                        .step_by(HANDS as usize)
                        .filter_map(|seed| Some((seed, judge(seed)?)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hands
            .into_iter()
            .flat_map(|hand| hand.join().expect("a world is judged"))
            .collect()
    });
    faults.sort();
    let told: Vec<String> = faults
        .iter()
        .map(|(k, said)| format!("{k} {said}"))
        .collect();
    assert!(
        told.is_empty(),
        "{} of 120\n{}",
        told.len(),
        told.join("\n")
    );
}

/// The steepest eight metres of a way (rise over run), and its lowest ground
/// over the water.
pub fn walk(probe: &TerrainProbe, line: &[[f32; 2]]) -> (f32, f32) {
    let long = town::length(line);
    let count = (long / 8.0).floor() as usize;
    let height = |down: f32| probe.height_between(town::along(line, down).0);
    let mut steepest = 0.0f32;
    let mut low = height(long);
    for k in 0..count {
        let down = k as f32 * 8.0;
        steepest = steepest.max((height(down + 8.0) - height(down)).abs() / 8.0);
        low = low.min(height(down));
    }
    (steepest, low - probe.water_y())
}

impl Trial {
    /// The ground its place was laid out on, before its arrival's brow.
    pub fn laid_on(&self) -> &TerrainProbe {
        self.before.as_ref().unwrap_or(&self.probe)
    }

    /// What is wrong with it for somebody who lands there and walks up to
    /// the landmark; nothing where all is well. `whole`: the land and its own
    /// ways as well, not the place alone.
    pub fn faults(&self, grade: f32, whole: bool) -> Vec<String> {
        let mut faults = Vec::new();
        let (probe, town) = (&self.probe, &self.town);
        let landing = probe.footprint(town.arrival.at, 4.0);
        if landing.above_water < 1.0 || landing.steepest > 0.3 {
            faults.push(format!("the landing: {landing:?}"));
        }
        // What stands is on ground that carries it.
        let stand = probe.footprint(town.landmark.frame.at, town.landmark.room * 0.7);
        if whole && (stand.above_water < 1.0 || stand.relief > 4.0) {
            faults.push(format!("the landmark: {stand:?}"));
        }
        let theirs = if whole {
            0
        } else {
            self.land.all_ways().count()
        };
        for (k, street) in town.streets.iter().enumerate().skip(theirs) {
            let (steep, low) = walk(probe, &street.line);
            if steep > grade || low < 0.6 {
                let line = &street.line;
                faults.push(format!(
                    "street {k} of {}: grade {steep:.2}, {low:.1} over the water, {:.0} m: {:?}",
                    town.streets.len(),
                    town::length(line),
                    (0..=(town::length(line) / 8.0) as usize)
                        .map(|k| probe.height_between(town::along(line, k as f32 * 8.0).0))
                        .map(|h| (h - probe.water_y()) as i32)
                        .collect::<Vec<_>>()
                ));
            }
        }
        // The eye is free for its first steps.
        let way = super::unit([
            town.arrival.toward[0] - town.arrival.at[0],
            town.arrival.toward[1] - town.arrival.at[1],
        ]);
        let eye = [
            town.arrival.at[0] + way[0] * 12.0,
            town.arrival.at[1] + way[1] * 12.0,
        ];
        if town.plots.iter().any(|plot| plot.lot.off(eye) < 1.0) {
            faults.push("a house stands in the visitor's face".into());
        }
        if self.land.shapes.len() > 64 {
            faults.push(format!("{} shapes", self.land.shapes.len()));
        }
        if self
            .land
            .shapes
            .iter()
            .flat_map(|s| &s.points)
            .any(|p| !p.0[0].is_finite() || !p.0[1].is_finite())
        {
            faults.push("a shape lies nowhere".into());
        }
        faults
    }

    /// Whether the landmark is reached from the landing over ways that touch.
    pub fn joined(&self) -> bool {
        let town = &self.town;
        let near = |line: &[[f32; 2]], p: [f32; 2], within: f32| {
            let long = town::length(line);
            (0..=(long / 2.0) as usize + 1)
                .any(|k| apart(town::along(line, k as f32 * 2.0).0, p) < within)
        };
        // Over a square one goes any way.
        let mut lines: Vec<Vec<[f32; 2]>> = town
            .streets
            .iter()
            .map(|street| street.line.clone())
            .collect();
        for square in &town.squares {
            for street in &town.streets {
                for p in [street.line[0], street.line[street.line.len() - 1]] {
                    if square.off(p) < 3.0 {
                        lines.push(vec![square.frame.at, p]);
                    }
                }
            }
            let [w, d] = square.half;
            for line in [[[-w, 0.0], [w, 0.0]], [[0.0, -d], [0.0, d]]] {
                lines.push(line.map(|p| square.frame.out(p)).to_vec());
            }
        }
        let ends = |line: &[[f32; 2]]| [line[0], line[line.len() - 1]];
        let touch = |one: &[[f32; 2]], other: &[[f32; 2]]| {
            ends(other).iter().any(|&p| near(one, p, 7.0))
                || ends(one).iter().any(|&p| near(other, p, 7.0))
        };
        let mut met = vec![false; lines.len()];
        let mut next: Vec<usize> = (0..lines.len())
            .filter(|&k| near(&lines[k], town.arrival.at, 4.0))
            .collect();
        while let Some(a) = next.pop() {
            if !std::mem::replace(&mut met[a], true) {
                next.extend((0..lines.len()).filter(|&b| !met[b] && touch(&lines[a], &lines[b])));
            }
        }
        let landmark = town.landmark;
        lines
            .iter()
            .zip(&met)
            .any(|(line, &met)| met && near(line, landmark.frame.at, landmark.room + 9.0))
    }
}
