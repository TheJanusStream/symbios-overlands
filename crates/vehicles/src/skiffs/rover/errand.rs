//! What a rover is out for: what stands on her back, and what her arm holds.
//!
//! The draw is its own salted stream, as the wagon's is, so no older draw of
//! the seed moves with it: a floor on every errand for every theme, and more
//! weight on those her variant was built for.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded::scene::{ThemeArchetype, pick_weighted};
use crate::seeded::{AvatarSeed, RoverVariant};

/// Sub-stream salt of the draw.
const ROVER_ERRAND_SALT: u64 = 0x90FE_5A17_0C3D_2B68;

/// The weight of any errand, and what being at home on it adds.
const FLOOR: u32 = 1;
const AT_HOME: u32 = 3;

/// What a rover is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoverErrand {
    /// Drilled cores in their tubes, a hundred thousand years to the hand.
    Cores,
    /// One seedling under glass, and a watering can in the arm.
    Seedling,
    /// A mast of ribbons, for no reason at all.
    Ribbons,
    /// Crystals, packed in straw.
    Crystals,
    /// Nothing today, but she is well kept, and the pup has come along.
    Kept,
}

impl RoverErrand {
    pub(crate) const ALL: [Self; 5] = [
        Self::Cores,
        Self::Seedling,
        Self::Ribbons,
        Self::Crystals,
        Self::Kept,
    ];

    /// Whether a rover of this variant would be sent on this errand first.
    fn at_home(self, variant: RoverVariant) -> bool {
        use RoverVariant::*;
        match self {
            Self::Cores => matches!(variant, Surveyor),
            Self::Seedling => matches!(variant, Surveyor | Carapace),
            Self::Ribbons => matches!(variant, Carapace | Monolith),
            Self::Crystals => matches!(variant, Monolith),
            Self::Kept => matches!(variant, Surveyor),
        }
    }

    /// The errand of a seed whose theme is `style`.
    pub(crate) fn for_style(style: ThemeArchetype, seed: AvatarSeed) -> Self {
        let variant = RoverVariant::for_style(style);
        let weight = |e: Self| FLOOR + if e.at_home(variant) { AT_HOME } else { 0 };
        let mut rng = ChaCha8Rng::seed_from_u64(seed.shape() ^ ROVER_ERRAND_SALT);
        pick_weighted(&Self::ALL, weight, &mut rng).unwrap_or(Self::Kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theme's rover reaches every errand, and the same seed always
    /// goes on the same one.
    #[test]
    fn every_theme_reaches_every_rover_errand() {
        for style in ThemeArchetype::ALL {
            let mut seen = Vec::new();
            for seed in 0u64..400 {
                let errand = RoverErrand::for_style(style, seed.into());
                assert_eq!(errand, RoverErrand::for_style(style, seed.into()));
                if !seen.contains(&errand) {
                    seen.push(errand);
                }
            }
            assert_eq!(
                seen.len(),
                RoverErrand::ALL.len(),
                "{style:?} reached {seen:?}"
            );
        }
    }
}
