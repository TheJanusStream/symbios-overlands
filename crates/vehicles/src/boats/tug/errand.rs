//! What a tug is at work on: the errand her after deck is loaded for, drawn
//! from a salted stream of its own so that no older draw of the seed moves
//! with it.

use crate::seeded::AvatarSeed;
use crate::seeded::avatar::mood::Mood;
use crate::seeded::scene::ThemeArchetype;

use super::super::super::craftwork::machine_loads::errand_of;

/// Sub-stream salt of the draw.
const SALT: u64 = 0x7065_0B0A_7065_0B0A;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Errand {
    /// Between two tows, and well kept: hawsers made up, fenders aired,
    /// washing on the stay.
    Ready,
    /// The islands' post, in sacks and boxes.
    Mail,
    /// Coal, for her and for whoever has run out.
    Coal,
    /// One parcel, far too large, with a bow on it.
    Parcel,
    /// A brass band's drum and tuba; the band went by train.
    Band,
}

impl Errand {
    pub(crate) const ALL: [Self; 5] = [
        Self::Ready,
        Self::Mail,
        Self::Coal,
        Self::Parcel,
        Self::Band,
    ];

    fn at_home(self, mood: Mood) -> bool {
        use Mood::*;
        match self {
            Self::Ready => matches!(mood, Working | Martial),
            Self::Mail => matches!(mood, Agrarian | Coastal),
            Self::Coal => matches!(mood, Working | Grubby),
            Self::Parcel => matches!(mood, Steam | Grubby),
            Self::Band => matches!(mood, Steam | Agrarian),
        }
    }

    pub(crate) fn for_style(style: ThemeArchetype, seed: AvatarSeed) -> Self {
        errand_of(&Self::ALL, Self::at_home, SALT, style, seed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every theme's tug reaches every errand, and every errand is some
    /// mood's own.
    #[test]
    fn every_theme_reaches_every_errand_of_a_tug() {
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
