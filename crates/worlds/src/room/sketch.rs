//! What a person picks a new world by (#2119): its name, what it is and what
//! is in it, and pictures of it - of a world that is laid out and not built,
//! some hundred times sooner than one that stands.

use overlands_records::worlds::{Light, Shot, Sketch, View};

use super::build::{Outline, outline_in_steps, settlement_probe};
use super::hour::{Mood, SignatureHour};
use super::model::{self, Look};
use super::{district, identity, words};
use crate::pace::Pace;
use crate::pds::{RoomRecord, find_terrain_config};
use crate::seeded::{Aspect, Blueprint, Game, Quarter, Recipe};

/// The sketch of the world `blueprint` says, with a picture for each of
/// `shots`, at a `pace`.
pub(crate) async fn sketch_in_steps(
    blueprint: Blueprint,
    shots: &[Shot],
    pace: &mut Pace,
) -> Sketch {
    match blueprint {
        Blueprint::Own(recipe) => {
            let outline = outline_in_steps(recipe, pace).await;
            pace.rest().await;
            let mut pictures = Vec::with_capacity(shots.len());
            for shot in shots {
                let look = match shot.view {
                    View::Whole => Look::whole(shot.width),
                    View::Place => Look::place(&outline, shot.width),
                    View::Map => {
                        pictures.push(model::map_in_steps(&outline, shot.width, pace).await);
                        pace.rest().await;
                        continue;
                    }
                };
                pictures.push(model::picture_in_steps(&outline, look, pace).await);
                pace.rest().await;
            }
            let said = words::words(&outline);
            Sketch {
                words: vec![said.place, said.land, said.sky],
                holds: holds(&outline, recipe.game),
                light: Some(of_mood(outline.hour.mood)),
                name: outline.name,
                pictures,
            }
        }
        Blueprint::Berlin(quarter) => {
            let mut pictures = Vec::with_capacity(shots.len());
            for shot in shots {
                pictures.push(district::map(&quarter, shot.width));
                pace.rest().await;
            }
            of_berlin(&quarter, pictures)
        }
    }
}

fn of_berlin(quarter: &Quarter, pictures: Vec<model::Picture>) -> Sketch {
    let scene = quarter.scene();
    let borough = quarter.borough();
    Sketch {
        name: identity::derive(&scene, quarter.seed, borough).name,
        words: vec![
            "A square of the real Berlin".into(),
            format!("with houses in the {} style", scene.theme.label()),
        ],
        holds: vec![
            "Its real streets, houses, trees and water".into(),
            "They are fetched when you walk in".into(),
        ],
        light: None,
        pictures,
    }
}

/// What a person finds there, the most telling first.
fn holds(outline: &Outline, game: Game) -> Vec<String> {
    let town = &outline.town;
    let landmark = &outline.style.landmark;
    let mut holds = vec![format!(
        "{}, {:.0} m high",
        landmark.entry.name(),
        landmark.top
    )];
    let mut count = |n: usize, one: &str, many: &str| match n {
        0 => {}
        1 => holds.push(one.to_owned()),
        n => holds.push(format!("{n} {many}")),
    };
    count(town.plots.len(), "1 house", "houses");
    count(town.broken.len(), "1 ruin", "ruins");
    count(town.fields.len(), "1 field", "fields");
    count(
        outline.land.hamlets.len(),
        "A hamlet further off",
        "hamlets further off",
    );
    if game != Game::None {
        holds.push(format!("A game: {}", game.label().to_lowercase()));
    }
    holds
}

/// The light `recipe` draws for its world.
pub(crate) fn light(recipe: &Recipe) -> Light {
    of_mood(SignatureHour::from_scene(&recipe.scene(), recipe.root(Aspect::Sky)).mood)
}

fn of_mood(mood: Mood) -> Light {
    match mood {
        Mood::Day => Light::Day,
        Mood::Low => Light::Late,
        Mood::Golden => Light::Golden,
        Mood::Blue => Light::Dusk,
        Mood::Night => Light::Moon,
    }
}

/// How high the ground of `record` lies at each of `spots`.
pub(crate) fn heights(record: &RoomRecord, spots: &[[f32; 2]]) -> Vec<f32> {
    let terrain = find_terrain_config(record).filter(|_| record.geo_source.is_none());
    let (Some(terrain), false) = (terrain, spots.is_empty()) else {
        return vec![0.0; spots.len()];
    };
    let probe = settlement_probe(terrain, 0.0);
    spots.iter().map(|&at| probe.height_between(at)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOTS: [Shot; 3] = [
        Shot {
            view: View::Whole,
            width: 96,
        },
        Shot {
            view: View::Place,
            width: 60,
        },
        Shot {
            view: View::Map,
            width: 48,
        },
    ];

    fn sketch(blueprint: Blueprint) -> Sketch {
        futures_lite::future::block_on(sketch_in_steps(blueprint, &SHOTS, &mut Pace::at_once()))
    }

    /// A sketch says what the world it stands for is once it is built: its
    /// name, and in the light it stands in.
    #[test]
    fn a_sketch_is_of_the_world_that_is_built() {
        for seed in [151, 3] {
            let blueprint = Blueprint::for_seed(seed);
            let sketch = sketch(blueprint);
            let built = futures_lite::future::block_on(super::super::build::build_in_steps(
                blueprint,
                "did:plc:sketch",
                &mut Pace::at_once(),
            ));
            let name = built
                .identity
                .as_ref()
                .map(|identity| identity.name.clone());
            assert_eq!(Some(sketch.name), name, "seed {seed}");
            assert_eq!(sketch.pictures.len(), SHOTS.len());
            for (picture, shot) in sketch.pictures.iter().zip(SHOTS) {
                assert_eq!(picture.width, shot.width);
                assert_eq!(picture.rgba.len(), picture.width * picture.height * 4);
            }
            assert!(!sketch.holds.is_empty() && !sketch.words.is_empty());
            assert_eq!(
                built.grown.and_then(|grown| grown.blueprint()),
                Some(blueprint)
            );
        }
    }

    /// Every light there is comes up when the sky alone is rolled.
    #[test]
    fn every_light_is_met() {
        let recipe = Recipe::for_seed(151);
        for wanted in Light::ALL {
            let met = (0..500).any(|seed| light(&recipe.redrawn(Aspect::Sky, seed)) == wanted);
            assert!(met, "{wanted:?}");
        }
    }

    /// The time a whole world takes, as somebody waits for it who walks into
    /// one that nobody saved: run by hand, `--ignored`.
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_world_takes() {
        let own = |seed: &u64| Blueprint::for_seed(*seed).berlin().is_none();
        for game in [None, Some(Game::None), Some(Game::Hunt), Some(Game::Race)] {
            let mut times = Vec::new();
            for seed in (0..40).filter(own) {
                let mut recipe = Recipe::for_seed(seed);
                recipe.game = game.unwrap_or(recipe.game);
                let begun = std::time::Instant::now();
                futures_lite::future::block_on(super::super::build::build_in_steps(
                    Blueprint::Own(recipe),
                    "did:plc:howlong",
                    &mut Pace::at_once(),
                ));
                times.push(begun.elapsed().as_secs_f32() * 1000.0);
            }
            times.sort_by(f32::total_cmp);
            println!(
                "{game:?}: middle {:.0} ms, longest {:.0} ms",
                times[times.len() / 2],
                times[times.len() - 1]
            );
        }
    }

    /// The time a sketch takes, for `docs`: run by hand, `--ignored`.
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_sketch_takes() {
        use std::time::Instant;
        for width in [240, 360, 640] {
            let shots = [View::Whole, View::Place].map(|view| Shot { view, width });
            let mut times = [vec![], vec![], vec![]];
            for seed in (0..40).filter(|&seed| Blueprint::for_seed(seed).berlin().is_none()) {
                for (times, shots) in times.iter_mut().zip([&shots[..0], &shots[..1], &shots]) {
                    let begun = Instant::now();
                    futures_lite::future::block_on(sketch_in_steps(
                        Blueprint::for_seed(seed),
                        shots,
                        &mut Pace::at_once(),
                    ));
                    times.push(begun.elapsed().as_secs_f32() * 1000.0);
                }
            }
            for (what, times) in ["outline", "and whole", "and place"].iter().zip(&mut times) {
                times.sort_by(f32::total_cmp);
                println!(
                    "{width} px, {what}: middle {:.0} ms, longest {:.0} ms",
                    times[times.len() / 2],
                    times[times.len() - 1]
                );
            }
        }
    }
}
