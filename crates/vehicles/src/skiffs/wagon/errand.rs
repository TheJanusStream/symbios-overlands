//! What a wagon is out for: the goods in her bed.
//!
//! The boats have an [`Errand`](crate::seeded::avatar::errand) of
//! their own; a wagon is another trade. The draw is its own salted stream, so
//! no older draw of the seed moves with it: a floor on every errand for every
//! theme, and more weight on those her mood would send her on.

use crate::seeded::AvatarSeed;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded::avatar::mood::Mood;
use crate::seeded::scene::{ThemeArchetype, pick_weighted};

/// Sub-stream salt of the draw.
const WAGON_ERRAND_SALT: u64 = 0x5C1D_90F3_5C1D_90F3;

/// The weight of any errand, and what being at home on it adds.
const FLOOR: u32 = 1;
const AT_HOME: u32 = 4;

/// What a wagon is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WagonErrand {
    /// Pumpkins and apples to market.
    Fruit,
    /// A bookseller, with his owl.
    Books,
    /// An apothecary's drawers, bottles and herbs.
    Apothecary,
    /// A puppet theatre, its stage open to whoever comes after.
    Puppets,
    /// Fleeces, yarn and one sheep that would not stay at home.
    Wool,
    /// A family moving: the clock, a chair, the bed, the bird.
    Moving,
    /// Nothing today, but she is well kept, and the dog has come along.
    Kept,
}

impl WagonErrand {
    pub(crate) const ALL: [Self; 7] = [
        Self::Fruit,
        Self::Books,
        Self::Apothecary,
        Self::Puppets,
        Self::Wool,
        Self::Moving,
        Self::Kept,
    ];

    /// Whether a wagon of this mood would be sent on this errand first.
    fn at_home(self, mood: Mood) -> bool {
        use Mood::*;
        match self {
            Self::Fruit => matches!(mood, Agrarian | Historic | Martial | Regal),
            Self::Books => matches!(mood, Sepulchral | Steam | Regal | NorseFey),
            Self::Apothecary => matches!(mood, Sepulchral | NorseFey | Historic | Grubby),
            Self::Puppets => matches!(mood, Buccaneer | Martial | Regal | Steam),
            Self::Wool => matches!(mood, NorseFey | Agrarian | Historic),
            Self::Moving => matches!(mood, Grubby | Steam | Buccaneer | Agrarian),
            Self::Kept => matches!(mood, Martial | Sepulchral),
        }
    }

    /// The errand of a seed whose theme is `style`.
    pub(crate) fn for_style(style: ThemeArchetype, seed: AvatarSeed) -> Self {
        let mood = Mood::of(style);
        let weight = |e: Self| FLOOR + if e.at_home(mood) { AT_HOME } else { 0 };
        let mut rng = ChaCha8Rng::seed_from_u64(seed.shape() ^ WAGON_ERRAND_SALT);
        pick_weighted(&Self::ALL, weight, &mut rng).unwrap_or(Self::Kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theme's wagon reaches every errand, and the same seed always
    /// goes on the same one.
    #[test]
    fn every_theme_reaches_every_wagon_errand() {
        for style in ThemeArchetype::ALL {
            let mut seen = Vec::new();
            for seed in 0u64..600 {
                let errand = WagonErrand::for_style(style, seed.into());
                assert_eq!(errand, WagonErrand::for_style(style, seed.into()));
                if !seen.contains(&errand) {
                    seen.push(errand);
                }
            }
            assert_eq!(
                seen.len(),
                WagonErrand::ALL.len(),
                "{style:?} reached {seen:?}"
            );
        }
    }
}
