//! The game a seeded world has laid out in it (#2120): a line of its recipe,
//! drawn after its land, so that another roll can keep it, roll it or say
//! there is none.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::recipe::LandKind;
use super::scene::{pick_weighted, unit_f32};

const GAME_SALT: u64 = 0x2120_6A3E_2120_6A3E;

/// The share of worlds that have a game at all (owner, 2026-12-27: every
/// second new world).
const PLAYED: f32 = 0.5;

/// What there is to play in a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Game {
    /// Nothing: the world as it is.
    None,
    /// Things lie hidden at its places.
    Hunt,
    /// Through gates, against the clock.
    Race,
    /// Up to the highest place there is, before its light goes out.
    Climb,
    /// Four lights to be lit in the right order, and who knows it is told
    /// somewhere out there.
    Beacons,
    /// A flame carried from bowl to bowl before it dies.
    Flame,
    /// A small light that goes ahead.
    Wisp,
}

impl Game {
    pub const ALL: [Self; 7] = [
        Self::None,
        Self::Hunt,
        Self::Race,
        Self::Climb,
        Self::Beacons,
        Self::Flame,
        Self::Wisp,
    ];

    /// What a person reads for it: the line's own words.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "No game",
            Self::Hunt => "Treasure hunt",
            Self::Race => "Race",
            Self::Climb => "Timed climb",
            Self::Beacons => "Lamp riddle",
            Self::Flame => "Carry the flame",
            Self::Wisp => "Follow the light",
        }
    }

    /// What one does in it, in a sentence.
    pub fn told(self) -> &'static str {
        match self {
            Self::None => "The world as it is, with nothing to win.",
            Self::Hunt => "Find what is hidden at its far places.",
            Self::Race => "Run through the gates as fast as you can.",
            Self::Climb => "Get to the top before the light goes out.",
            Self::Beacons => "Light four lamps in the right order.",
            Self::Flame => "Carry a flame from bowl to bowl before it dies.",
            Self::Wisp => "Go after a small light and see where it leads.",
        }
    }

    /// How well it suits `land`.
    fn suits(self, land: LandKind) -> u32 {
        use LandKind::*;
        match self {
            Self::None => 0,
            Self::Hunt | Self::Wisp => 3,
            Self::Race => match land {
                Valley | Hill | Harbour | Headland => 4,
                Islands | Crater => 2,
                _ => 3,
            },
            Self::Climb => match land {
                Peak | Tables | Gorge => 6,
                Headland | Crater | Terraces | Hill => 4,
                Valley | Harbour | Islands => 1,
            },
            Self::Beacons => match land {
                Harbour | Islands | Valley => 4,
                _ => 2,
            },
            Self::Flame => match land {
                Gorge | Terraces | Hill => 4,
                Islands => 1,
                _ => 2,
            },
        }
    }

    /// The game `seed` draws for `land`: none in every second world.
    pub(super) fn drawn(seed: u64, land: LandKind) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ GAME_SALT);
        if unit_f32(&mut rng) >= PLAYED {
            return Self::None;
        }
        pick_weighted(&Self::ALL, |game| game.suits(land), &mut rng).unwrap_or(Self::Hunt)
    }
}
