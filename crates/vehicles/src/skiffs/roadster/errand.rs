//! What a roadster is out for: the errand her tail, her passenger's seat and
//! her running board are loaded for, drawn from a salted stream of its own so
//! that no older draw of the seed moves with it.

use crate::seeded::AvatarSeed;
use crate::seeded::avatar::mood::Mood;
use crate::seeded::scene::ThemeArchetype;

use super::super::super::craftwork::machine_loads::errand_of;

/// Sub-stream salt of the draw.
const SALT: u64 = 0x70AD_57E2_70AD_57E2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Errand {
    /// A long way in style: strapped cases, a hat box, a rolled blanket.
    Touring,
    /// A day out: a hamper of bread and wine, a rug, croquet.
    Picnic,
    /// The dog's day: she sits beside the driver, goggled, her basket aft.
    Dog,
    /// To a wedding or a market: flowers, and a wreath on the radiator.
    Flowers,
    /// Nothing today, but she is well kept: just washed, her other seat
    /// buttoned under its cover.
    Polished,
}

impl Errand {
    pub(crate) const ALL: [Self; 5] = [
        Self::Touring,
        Self::Picnic,
        Self::Dog,
        Self::Flowers,
        Self::Polished,
    ];

    fn at_home(self, mood: Mood) -> bool {
        use Mood::*;
        match self {
            Self::Touring => matches!(mood, Steam | Sepulchral | Buccaneer | Martial | Neon),
            Self::Picnic => matches!(mood, Coastal | Regal | Agrarian | Historic),
            Self::Dog => matches!(mood, Grubby | Agrarian | Working | NorseFey | Neon),
            Self::Flowers => matches!(mood, Regal | Coastal | NorseFey | Historic | Sepulchral),
            Self::Polished => matches!(mood, Steam | Martial | Working),
        }
    }

    pub(crate) fn for_style(style: ThemeArchetype, seed: AvatarSeed) -> Self {
        errand_of(&Self::ALL, Self::at_home, SALT, style, seed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theme's roadster reaches every errand, always the same one for
    /// the same seed, and every errand is some mood's own.
    #[test]
    fn every_theme_reaches_every_errand_of_a_roadster() {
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
