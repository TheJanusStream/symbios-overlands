//! What a runabout is out for: the errand she is stowed for, drawn from a
//! salted stream of its own so that no older draw of the seed moves with it.

use crate::seeded::AvatarSeed;
use crate::seeded::avatar::mood::Mood;
use crate::seeded::scene::ThemeArchetype;

use super::super::super::craftwork::machine_loads::errand_of;

/// Sub-stream salt of the draw.
const SALT: u64 = 0x5EA5_1DE5_5EA5_1DE5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Errand {
    /// Nowhere at all, and well kept: cushions aired, a pail for the
    /// brightwork, a rug rolled up.
    WellKept,
    /// A picnic: the hamper, the gramophone and the dog.
    Picnic,
    /// Water skis and their line.
    Skis,
    /// A dive: a brass helmet, a bottle of air, flippers.
    Dive,
    /// A surf board, and the gull that rides on it.
    Surf,
    /// Something cold: the ice box and a melon.
    Ice,
}

impl Errand {
    pub(crate) const ALL: [Self; 6] = [
        Self::WellKept,
        Self::Picnic,
        Self::Skis,
        Self::Dive,
        Self::Surf,
        Self::Ice,
    ];

    fn at_home(self, mood: Mood) -> bool {
        use Mood::*;
        match self {
            Self::WellKept => matches!(mood, Regal | Neon),
            Self::Picnic => matches!(mood, Regal | Agrarian),
            Self::Skis => matches!(mood, Coastal | Neon),
            Self::Dive => matches!(mood, Coastal | Steam | Neon),
            Self::Surf => matches!(mood, Coastal),
            Self::Ice => matches!(mood, Coastal | Regal),
        }
    }

    pub(crate) fn for_style(style: ThemeArchetype, seed: AvatarSeed) -> Self {
        errand_of(&Self::ALL, Self::at_home, SALT, style, seed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theme's runabout reaches every errand, and every errand is some
    /// mood's own.
    #[test]
    fn every_theme_reaches_every_errand_of_a_runabout() {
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
