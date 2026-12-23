//! What her owner's theme and her seed put aboard an airship: the mood she is
//! dressed in and her errand.
//!
//! The errand follows the boats' idiom
//! ([`Errand`](crate::seeded_defaults::avatar::errand::Errand)): an own
//! salted sub-stream, so no older draw of the seed moves with it, a floor for
//! every theme and a pull to the errands a theme's mood would send her on. It
//! is a list of her own because the sky's errands are other ones, and it
//! moves nothing but what is drawn: no size, no collider, no mass.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::scene::pick_weighted;
use crate::seeded_defaults::{AvatarCharacter, ThemeArchetype};

/// Sub-stream salt of the draw - distinct from every sibling avatar deriver
/// salt.
const SKY_ERRAND_SALT: u64 = 0x51CE_0E44_A27D_0F17;
/// Every theme's weight on every errand, and what a mood adds to its own.
const FLOOR: u32 = 2;
const AT_HOME: u32 = 6;

/// What an airship is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SkyErrand {
    /// A day out: a hamper, a loaf, a parasol, a dog.
    Outing,
    /// The mail: sacks, parcels, a horn.
    Post,
    /// To see and to measure: a telescope, rolled charts, a globe.
    Survey,
    /// Goods from here to there: crates, a barrel, a goose.
    Freight,
    /// Nothing today, but well kept: a made-up bed for the cat, ropes coiled.
    Idle,
}

impl SkyErrand {
    pub(crate) const ALL: [Self; 5] = [
        Self::Outing,
        Self::Post,
        Self::Survey,
        Self::Freight,
        Self::Idle,
    ];

    /// Whether a craft of this mood would be sent on this errand first.
    fn at_home(self, mood: Mood) -> bool {
        use Mood::*;
        match self {
            Self::Outing => matches!(mood, Agrarian | Coastal | Regal | Grubby),
            Self::Post => matches!(mood, Agrarian | Working | Steam | Martial),
            Self::Survey => matches!(mood, Neon | Steam | Sepulchral | Regal | NorseFey),
            Self::Freight => matches!(mood, Buccaneer | Martial | Working | Historic),
            Self::Idle => matches!(mood, Sepulchral | Historic | Coastal | Grubby),
        }
    }

    fn weight(self, mood: Mood) -> u32 {
        FLOOR + if self.at_home(mood) { AT_HOME } else { 0 }
    }

    /// The errand of an already-resolved style.
    fn for_style(style: ThemeArchetype, seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ SKY_ERRAND_SALT);
        let mood = Mood::of(style);
        pick_weighted(&Self::ALL, |e| e.weight(mood), &mut rng).unwrap_or(Self::Idle)
    }
}

/// What dresses an airship beyond her blueprint and her tiers.
///
/// A named value, for the reason the sloop's is one: it is derived once and
/// then carried into the builder, so a guard can build any of them without
/// finding a seed that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SkyKit {
    pub(crate) style: ThemeArchetype,
    pub(crate) mood: Mood,
    pub(crate) errand: SkyErrand,
}

impl SkyKit {
    pub(crate) fn for_seed(seed: u64) -> Self {
        let style = AvatarCharacter::for_seed(seed).style;
        Self::for_style(style, SkyErrand::for_style(style, seed))
    }

    pub(crate) fn for_style(style: ThemeArchetype, errand: SkyErrand) -> Self {
        Self {
            style,
            mood: Mood::of(style),
            errand,
        }
    }

    /// Every theme on every errand: what a guard goes round.
    #[cfg(test)]
    pub(crate) fn every() -> Vec<Self> {
        ThemeArchetype::ALL
            .into_iter()
            .flat_map(|s| SkyErrand::ALL.map(|e| Self::for_style(s, e)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every errand is some mood's own, and every mood has one to go on.
    #[test]
    fn every_sky_errand_is_at_home_somewhere_and_every_mood_has_one() {
        for errand in SkyErrand::ALL {
            assert!(
                Mood::ALL.iter().any(|&m| errand.at_home(m)),
                "{errand:?} is at home in no mood"
            );
        }
        for mood in Mood::ALL {
            assert!(
                SkyErrand::ALL.iter().any(|e| e.at_home(mood)),
                "{mood:?} has no errand of its own"
            );
        }
    }

    /// Every theme's craft reaches every errand, and the same seed always
    /// goes on the same one.
    #[test]
    fn every_theme_reaches_every_sky_errand() {
        for style in ThemeArchetype::ALL {
            let mut seen = Vec::new();
            for seed in 0u64..400 {
                let errand = SkyErrand::for_style(style, seed);
                assert_eq!(errand, SkyErrand::for_style(style, seed));
                if !seen.contains(&errand) {
                    seen.push(errand);
                }
            }
            assert_eq!(seen.len(), SkyErrand::ALL.len(), "{style:?}: {seen:?}");
        }
    }
}
