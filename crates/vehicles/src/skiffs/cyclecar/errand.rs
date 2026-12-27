//! What a cyclecar is out for: the errand her roof rack, her panniers and her
//! shelf are loaded for, drawn from a salted stream of its own so that
//! no older draw of the seed moves with it.

use crate::seeded::AvatarSeed;
use crate::seeded::avatar::mood::Mood;
use crate::seeded::scene::ThemeArchetype;

use super::super::super::craftwork::machine_loads::errand_of;

/// Sub-stream salt of the draw.
const SALT: u64 = 0xC1C1_ECA2_C1C1_ECA2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Errand {
    /// The post: parcels in paper and string, piled higher than is wise.
    Parcels,
    /// Out for breakfast: loaves in one pannier, the papers in the other,
    /// milk on the roof.
    Breakfast,
    /// A windy afternoon: a kite, too large to go inside.
    Kite,
    /// The cat rides on the roof; nobody asked her to.
    Cat,
    /// To work and no further: a case, a hat, an umbrella, all in their place.
    Office,
}

impl Errand {
    pub(crate) const ALL: [Self; 5] = [
        Self::Parcels,
        Self::Breakfast,
        Self::Kite,
        Self::Cat,
        Self::Office,
    ];

    fn at_home(self, mood: Mood) -> bool {
        match self {
            Self::Parcels => matches!(mood, Mood::Neon),
            Self::Breakfast => matches!(mood, Mood::Regal | Mood::Coastal),
            Self::Kite => matches!(mood, Mood::Coastal),
            Self::Cat => matches!(mood, Mood::Neon),
            Self::Office => matches!(mood, Mood::Regal),
        }
    }

    pub(crate) fn for_style(style: ThemeArchetype, seed: AvatarSeed) -> Self {
        errand_of(&Self::ALL, Self::at_home, SALT, style, seed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theme that drives a cyclecar reaches every errand, and every
    /// errand is some mood's own.
    #[test]
    fn every_theme_reaches_every_errand_of_a_cyclecar() {
        for errand in Errand::ALL {
            assert!(Mood::ALL.iter().any(|&m| errand.at_home(m)), "{errand:?}");
        }
        for style in ThemeArchetype::ALL {
            for errand in Errand::ALL {
                assert!(
                    (0u64..400).any(|s| Errand::for_style(style, s.into()) == errand),
                    "{style:?} never goes on {errand:?}"
                );
            }
        }
    }
}
