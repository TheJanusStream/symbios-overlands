//! What a dune buggy is out for: what is lashed to her roof, who sits in the
//! other seat and what hangs on her side.
//!
//! The draw is its own salted stream, as the wagon's is, so no older draw of
//! the seed moves with it: a floor on every errand for every theme, and more
//! weight on those her variant would be sent on.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded::scene::{ThemeArchetype, pick_weighted};
use crate::seeded::{AvatarSeed, BuggyVariant};

/// Sub-stream salt of the draw.
const BUGGY_ERRAND_SALT: u64 = 0xD0_2E51_AA17_44C9;

/// The weight of any errand, and what being at home on it adds.
const FLOOR: u32 = 1;
const AT_HOME: u32 = 4;

/// What a dune buggy is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuggyErrand {
    /// Two boards on the roof and a dog in goggles.
    Surf,
    /// A tent, a kettle, a lantern and a bear.
    Camping,
    /// A dig: a great skull on the roof and an egg in the other seat.
    Dig,
    /// A day at the water: the cool box, the ball, the flamingo.
    Picnic,
    /// Nothing today, but she is well kept, and the garden gnome is belted in.
    Kept,
}

impl BuggyErrand {
    pub(crate) const ALL: [Self; 5] = [
        Self::Surf,
        Self::Camping,
        Self::Dig,
        Self::Picnic,
        Self::Kept,
    ];

    /// Whether a buggy of this variant would be sent on this errand first.
    fn at_home(self, variant: BuggyVariant) -> bool {
        use BuggyVariant::*;
        match self {
            Self::Surf => matches!(variant, Beach | Rail),
            Self::Camping => matches!(variant, Raider | Rail),
            Self::Dig => matches!(variant, Raider),
            Self::Picnic => matches!(variant, Beach),
            Self::Kept => matches!(variant, Rail),
        }
    }

    /// The errand of a seed whose theme is `style`.
    pub(crate) fn for_style(style: ThemeArchetype, seed: AvatarSeed) -> Self {
        let variant = BuggyVariant::for_style(style);
        let weight = |e: Self| FLOOR + if e.at_home(variant) { AT_HOME } else { 0 };
        let mut rng = ChaCha8Rng::seed_from_u64(seed.shape() ^ BUGGY_ERRAND_SALT);
        pick_weighted(&Self::ALL, weight, &mut rng).unwrap_or(Self::Kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theme's buggy reaches every errand, and the same seed always
    /// goes on the same one.
    #[test]
    fn every_theme_reaches_every_buggy_errand() {
        for style in ThemeArchetype::ALL {
            let mut seen = Vec::new();
            for seed in 0u64..400 {
                let errand = BuggyErrand::for_style(style, seed.into());
                assert_eq!(errand, BuggyErrand::for_style(style, seed.into()));
                if !seen.contains(&errand) {
                    seen.push(errand);
                }
            }
            assert_eq!(
                seen.len(),
                BuggyErrand::ALL.len(),
                "{style:?} reached {seen:?}"
            );
        }
    }
}
