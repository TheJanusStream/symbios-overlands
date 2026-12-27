//! What a craft is out for: the errand her deck is loaded for.
//!
//! A craft without one is a model of a craft. The errand is the smallest
//! draw a vehicle has - it moves no size, no collider and no mass - and it
//! follows [`super::craft`]'s idiom: an own salted sub-stream, so that no
//! older draw of the seed moves with it, a universal [`FLOOR`] on every
//! theme, and [`AT_HOME`] on the errands a theme's mood would send her on.
//!
//! It says nothing about the craft that carries it: which goods stand for an
//! errand, and where they are stowed, is each family's own drawing.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::character::AvatarSeed;
use super::craft::{AT_HOME, FLOOR};
use super::mood::Mood;
use crate::seeded::scene::{ThemeArchetype, pick_weighted};

/// Sub-stream salt of the draw - distinct from every sibling avatar deriver
/// salt.
const AVATAR_ERRAND_SALT: u64 = 0x3E44_A27D_3E44_A27D;

/// What a craft is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Errand {
    /// Out for fish: nets, floats, a pot, the catch.
    Fishing,
    /// To market: crates of fruit, a barrel, a goose in a basket.
    Market,
    /// A long way: a chest, a rolled blanket, a hand lamp, a cat.
    Travelling,
    /// Washing day: the week's linen on a line.
    Washing,
    /// A garden afloat: herbs in pots and a lemon tree.
    Garden,
}

impl Errand {
    pub const ALL: [Self; 5] = [
        Self::Fishing,
        Self::Market,
        Self::Travelling,
        Self::Washing,
        Self::Garden,
    ];

    /// Human-readable display name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Fishing => "Fishing",
            Self::Market => "To market",
            Self::Travelling => "Travelling",
            Self::Washing => "Washing day",
            Self::Garden => "Garden",
        }
    }

    /// Whether a craft of this mood would be sent on this errand first.
    fn at_home(self, mood: Mood) -> bool {
        use Mood::*;
        match self {
            Self::Fishing => matches!(mood, Coastal | NorseFey | Buccaneer | Working),
            Self::Market => matches!(mood, Agrarian | Steam | Historic | Working),
            Self::Travelling => matches!(mood, Martial | NorseFey | Buccaneer | Sepulchral | Neon),
            Self::Washing => matches!(mood, Grubby | Agrarian | Steam),
            Self::Garden => matches!(mood, Coastal | Regal | Historic | Neon | Sepulchral),
        }
    }

    /// Sampling weight of this errand for an avatar of `style`.
    pub fn weight(self, style: ThemeArchetype) -> u32 {
        FLOOR
            + if self.at_home(Mood::of(style)) {
                AT_HOME
            } else {
                0
            }
    }

    /// The errand of a seed.
    pub fn for_seed(seed: impl Into<AvatarSeed>) -> Self {
        let seed = seed.into();
        Self::for_style(seed.character.style, seed.shape())
    }

    /// The errand of an already-resolved style.
    pub fn for_style(style: ThemeArchetype, seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_ERRAND_SALT);
        pick_weighted(&Self::ALL, |e| e.weight(style), &mut rng).unwrap_or(Self::Travelling)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every errand is some mood's own, and every mood has one to go on.
    #[test]
    fn every_errand_is_at_home_somewhere_and_every_mood_has_one() {
        for errand in Errand::ALL {
            assert!(
                Mood::ALL.iter().any(|&m| errand.at_home(m)),
                "{errand:?} is at home in no mood"
            );
        }
        for mood in Mood::ALL {
            assert!(
                Errand::ALL.iter().any(|e| e.at_home(mood)),
                "{mood:?} has no errand of its own"
            );
        }
    }

    /// Every theme's craft reaches every errand, and the same seed always
    /// goes on the same one.
    #[test]
    fn every_theme_reaches_every_errand() {
        for style in ThemeArchetype::ALL {
            let mut seen = Vec::new();
            for seed in 0u64..400 {
                let errand = Errand::for_style(style, seed);
                assert_eq!(errand, Errand::for_style(style, seed));
                if !seen.contains(&errand) {
                    seen.push(errand);
                }
            }
            assert_eq!(seen.len(), Errand::ALL.len(), "{style:?} reached {seen:?}");
        }
    }
}
