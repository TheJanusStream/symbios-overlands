//! What an armoured car does now that there is peace: whose colours are on
//! her flanks, what is on her deck and who has moved into the cupola.
//!
//! The draw is its own salted stream, as the wagon's is, so no older draw of
//! the seed moves with it: a floor on every errand for every theme, and more
//! weight on those her theme would find for her first.

use crate::seeded::AvatarSeed;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded::scene::{ThemeArchetype, pick_weighted};

/// Sub-stream salt of the draw.
const ARMOURED_ERRAND_SALT: u64 = 0xA7_30CD_1B52_96E5;

/// The weight of any errand, and what being at home on it adds.
const FLOOR: u32 = 1;
const AT_HOME: u32 = 3;

/// What an armoured car is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArmouredErrand {
    /// A library that comes to you.
    Library,
    /// The baker's round, a baker's hat on the cupola.
    Bakery,
    /// Flowers for every window sill.
    Flowers,
    /// Hives on the engine deck, where it is warm.
    Bees,
    /// Sandbags, a net and a helmet with a daisy in it.
    Bagged,
    /// Nothing today: tea on the engine deck, and the cat is asleep.
    Kept,
}

impl ArmouredErrand {
    pub(crate) const ALL: [Self; 6] = [
        Self::Library,
        Self::Bakery,
        Self::Flowers,
        Self::Bees,
        Self::Bagged,
        Self::Kept,
    ];

    /// Whether an armoured car of this theme would be sent on this errand
    /// first.
    fn at_home(self, style: ThemeArchetype) -> bool {
        use ThemeArchetype::*;
        match self {
            Self::Library | Self::Bakery => matches!(style, ModernCity),
            Self::Flowers => matches!(style, ModernCity | IndustrialPark),
            Self::Bees => matches!(style, PostApoc | IndustrialPark),
            Self::Bagged => matches!(style, PostApoc),
            Self::Kept => matches!(style, IndustrialPark),
        }
    }

    /// The errand of a seed whose theme is `style`.
    pub(crate) fn for_style(style: ThemeArchetype, seed: AvatarSeed) -> Self {
        let weight = |e: Self| FLOOR + if e.at_home(style) { AT_HOME } else { 0 };
        let mut rng = ChaCha8Rng::seed_from_u64(seed.shape() ^ ARMOURED_ERRAND_SALT);
        pick_weighted(&Self::ALL, weight, &mut rng).unwrap_or(Self::Kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theme's armoured car reaches every errand, and the same seed
    /// always goes on the same one.
    #[test]
    fn every_theme_reaches_every_armoured_errand() {
        for style in ThemeArchetype::ALL {
            let mut seen = Vec::new();
            for seed in 0u64..400 {
                let errand = ArmouredErrand::for_style(style, seed.into());
                assert_eq!(errand, ArmouredErrand::for_style(style, seed.into()));
                if !seen.contains(&errand) {
                    seen.push(errand);
                }
            }
            assert_eq!(
                seen.len(),
                ArmouredErrand::ALL.len(),
                "{style:?} reached {seen:?}"
            );
        }
    }
}
