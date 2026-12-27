//! What every plan is held to, over many seeds, lands and themes.

use super::*;
use crate::room::build::{Outline, outline};
use crate::seeded::{LandKind, ThemeArchetype};

/// `place` as `seed` lays it out, on a land and in a theme that go round.
fn laid(seed: u64, place: PlaceKind) -> Outline {
    let mut recipe = Recipe::for_seed(seed);
    recipe.place = place;
    recipe.land = LandKind::ALL[seed as usize % LandKind::ALL.len()];
    recipe.theme = ThemeArchetype::ALL[seed as usize % ThemeArchetype::ALL.len()];
    outline(recipe)
}

/// Over `seeds`: `least` houses or more (huts count), a landing that is
/// dry and level with nothing in the way of the eye, paved streets that
/// are dry and can be walked, and the same place twice.
pub fn holds(place: PlaceKind, seeds: std::ops::Range<u64>, least: usize) {
    let mut few = Vec::new();
    for seed in seeds {
        let laid = laid(seed, place);
        let Outline {
            recipe,
            style,
            land,
            probe,
            town,
            ..
        } = &laid;
        let what = format!("seed {seed}, {:?} on {:?}", recipe.theme, recipe.land);
        let huts = town.things.iter().filter(|t| t.used == Use::Hut).count();
        let stood = town.plots.len() + huts + town.stands.len();
        if stood < least {
            few.push(format!("{what}: {stood}"));
        }
        let arrival = town.arrival;
        let ground = probe.footprint(arrival.at, 4.0);
        assert!(ground.above_water > 0.8, "{what}: the landing is wet");
        assert!(ground.steepest < 0.3, "{what}: the landing is steep");
        let run = unit([
            arrival.toward[0] - arrival.at[0],
            arrival.toward[1] - arrival.at[1],
        ]);
        for k in 0..12 {
            let far = k as f32 * 1.5;
            let p = [arrival.at[0] + run[0] * far, arrival.at[1] + run[1] * far];
            let clear = town.plots.iter().all(|plot| plot.lot.off(p) > 1.5);
            assert!(clear, "{what}: a house {far} m before the visitor");
        }
        for street in town.streets.iter().filter(|street| street.paved) {
            let long = length(&street.line);
            let mut before: Option<f32> = None;
            for k in 0..=(long / 8.0) as usize {
                let p = along(&street.line, k as f32 * 8.0).0;
                let height = probe.height_between(p);
                let over = height - probe.water_y();
                assert!(over > 0.3, "{what}: water in a street at {p:?}, {over}");
                if let Some(before) = before {
                    let rise = (height - before).abs() / 8.0;
                    assert!(rise < 0.36, "{what}: a street climbs {rise} at {p:?}");
                }
                before = Some(height);
            }
        }
        let again = plan(recipe, land, laid.laid_on(), style);
        assert_eq!(format!("{town:?}"), format!("{again:?}"), "{what}");
    }
    assert!(few.is_empty(), "too few houses: {few:#?}");
}
