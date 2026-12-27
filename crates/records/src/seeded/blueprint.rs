//! What a whole new world is made from, in one line of text (#2118).
//!
//! Most worlds are a [`Recipe`] on their own ground; one unsaved world in
//! four is a square of real Berlin ([`RegionSource`]). A blueprint is either,
//! and it is what the window for new worlds shows, edits and keeps, and what
//! a saved world remembers of its making ([`crate::pds::GrownFrom`]).

use std::fmt::Write;

use geodata::berlin::{Borough, Coverage};
use geodata::square::{GeoSquare, snap_size};

use super::recipe::Recipe;
use super::source::RegionSource;
use super::{SceneCharacter, ThemeArchetype};

/// What a world is made from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blueprint {
    /// Its own ground, and everything on it.
    Own(Recipe),
    /// A square of real Berlin.
    Berlin(Quarter),
}

/// A square of Berlin and the seed it is dressed by: the style its houses are
/// built in, its hour, its plants and its sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quarter {
    pub seed: u64,
    pub square: GeoSquare,
}

impl Quarter {
    /// The scene its seed draws, which picks its houses' style.
    pub fn scene(&self) -> SceneCharacter {
        SceneCharacter::even(self.seed)
    }

    /// The borough its middle lies in.
    pub fn borough(&self) -> Option<Borough> {
        let (e, n) = self.square.centre();
        Coverage::berlin().borough_at(e, n)
    }

    /// The square `seed` draws, in `borough` where one is asked for: from the
    /// first of the seed's own row of draws that falls there. The smallest
    /// borough has some two in a hundred of them.
    pub fn drawn(seed: u64, borough: Option<Borough>) -> Self {
        let square = RegionSource::for_seed(seed).square();
        let first = Self { seed, square };
        let mut draws = (0..2_000u64).map(|n| Self {
            seed,
            square: RegionSource::for_seed(seed.wrapping_add(n)).square(),
        });
        borough
            .and_then(|borough| draws.find(|one| one.borough() == Some(borough)))
            .unwrap_or(first)
    }

    /// This square dressed in `theme`: by the first seed from its own on that
    /// draws it. One in twenty-four does, so it is a short walk.
    pub fn dressed(mut self, theme: ThemeArchetype) -> Self {
        while SceneCharacter::even(self.seed).theme != theme {
            self.seed = self.seed.wrapping_add(1);
        }
        self
    }
}

impl Blueprint {
    /// What `seed` draws, as the world of an account that never saved one.
    pub fn for_seed(seed: u64) -> Self {
        match RegionSource::for_seed(seed).berlin_square() {
            Some(square) => Self::Berlin(Quarter { seed, square }),
            None => Self::Own(Recipe::for_seed(seed)),
        }
    }

    /// The number it was rolled with.
    pub fn seed(&self) -> u64 {
        match self {
            Self::Own(recipe) => recipe.seed,
            Self::Berlin(quarter) => quarter.seed,
        }
    }

    /// The scene its light, its plants and its sounds are drawn for.
    pub fn scene(&self) -> SceneCharacter {
        match self {
            Self::Own(recipe) => recipe.scene(),
            Self::Berlin(quarter) => quarter.scene(),
        }
    }

    /// The square of Berlin it stands on, if it does.
    pub fn berlin(&self) -> Option<GeoSquare> {
        match self {
            Self::Own(_) => None,
            Self::Berlin(quarter) => Some(quarter.square),
        }
    }

    /// It in one line, every part of it said: [`Self::read`] makes the same
    /// of it later, when another release may draw something else from the
    /// seed alone.
    pub fn line(&self) -> String {
        match self {
            Self::Own(recipe) => recipe.line_in_full(),
            Self::Berlin(Quarter { seed, square }) => {
                let mut line = seed.to_string();
                let GeoSquare {
                    min_e,
                    min_n,
                    size_m,
                } = square;
                let _ = write!(line, ":berlin={min_e}/{min_n}/{size_m}");
                line
            }
        }
    }

    /// The blueprint a line says. A seed alone is what that seed draws, a
    /// square of Berlin for one in four; `7:berlin=390768/5818530/1000` is
    /// that square; any other line after the seed is a recipe's.
    pub fn read(line: &str) -> Result<Self, String> {
        let line = line.trim();
        let Some((seed, rest)) = line.split_once(':') else {
            let recipe = Recipe::read(line)?;
            return Ok(Self::for_seed(recipe.seed));
        };
        let Some(square) = rest.trim().strip_prefix("berlin=") else {
            return Recipe::read(line).map(Self::Own);
        };
        let refused = || format!("{square:?} is no square of Berlin, `east/north/side` in metres");
        let mut numbers = square.split('/').map(|n| n.trim().parse::<i64>());
        let (Some(Ok(e)), Some(Ok(n)), Some(Ok(side)), None) = (
            numbers.next(),
            numbers.next(),
            numbers.next(),
            numbers.next(),
        ) else {
            return Err(refused());
        };
        let side = snap_size(u32::try_from(side).map_err(|_| refused())?);
        Ok(Self::Berlin(Quarter {
            seed: Recipe::read(seed)?.seed,
            square: Coverage::berlin().nearest(side, e, n).ok_or_else(refused)?,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeded::recipe::MAX_LINE;

    /// Every seed's blueprint says itself and is read back the same, in a
    /// line a record holds; and its source is the seed's own.
    #[test]
    fn a_blueprint_reads_back_what_it_says() {
        let mut berlin = 0;
        for seed in (0..400).chain([u64::MAX, u64::MAX / 3]) {
            let made = Blueprint::for_seed(seed);
            let line = made.line();
            assert!(line.is_ascii() && line.len() <= MAX_LINE, "{line}");
            assert_eq!(Blueprint::read(&line), Ok(made), "{line}");
            assert_eq!(Blueprint::read(&seed.to_string()), Ok(made));
            assert_eq!(made.seed(), seed);
            assert_eq!(
                made.berlin(),
                RegionSource::for_seed(seed).berlin_square(),
                "seed {seed}"
            );
            berlin += usize::from(made.berlin().is_some());
        }
        assert!((60..140).contains(&berlin), "{berlin} of 402 in Berlin");
    }

    /// The longest line there is, every aspect rolled apart and every slider
    /// at an odd number, still fits a record.
    #[test]
    fn the_longest_line_fits_a_record() {
        let mut recipe = Recipe::for_seed(u64::MAX);
        for aspect in crate::seeded::Aspect::ALL {
            recipe = recipe.redrawn(aspect, u64::MAX - 1);
        }
        for dial in recipe.sliders.values_mut() {
            *dial = 0.123_456_79;
        }
        recipe.biome = crate::seeded::BiomeArchetype::TemperateForest;
        recipe.theme = ThemeArchetype::AlienMonolithic;
        recipe.place = crate::seeded::PlaceKind::HarbourFront;
        let line = Blueprint::Own(recipe).line();
        assert!(line.len() <= MAX_LINE, "{} characters", line.len());
        assert_eq!(Blueprint::read(&line), Ok(Blueprint::Own(recipe)));
    }

    /// A square off the map is moved onto it, and what is none is refused in
    /// words.
    #[test]
    fn a_square_is_read_onto_the_map() {
        let Ok(Blueprint::Berlin(off)) = Blueprint::read("7:berlin=0/0/1003") else {
            panic!("a square off the map is moved onto it");
        };
        assert_eq!(off.square.size_m, 1_000);
        assert!(Coverage::berlin().contains(&off.square));
        for wrong in [
            "7:berlin=",
            "7:berlin=1/2",
            "7:berlin=1/2/3/4",
            "7:berlin=1/2/-5",
            "x:berlin=390768/5818530/1000",
            "7:land=moon",
            "",
        ] {
            assert!(Blueprint::read(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_square_is_drawn_in_any_borough() {
        for borough in Borough::ALL {
            for seed in [7, u64::MAX] {
                let quarter = Quarter::drawn(seed, Some(borough));
                assert_eq!(quarter.borough(), Some(borough));
                assert_eq!(quarter.seed, seed);
            }
        }
        let any = Quarter::drawn(3, None);
        assert_eq!(Blueprint::Berlin(any), Blueprint::for_seed(3));
    }

    #[test]
    fn a_square_is_dressed_in_any_style() {
        let Blueprint::Berlin(quarter) = Blueprint::for_seed(3) else {
            panic!("seed 3 draws Berlin");
        };
        for theme in ThemeArchetype::ALL {
            let dressed = quarter.dressed(theme);
            assert_eq!(dressed.scene().theme, theme);
            assert_eq!(dressed.square, quarter.square);
        }
    }
}
