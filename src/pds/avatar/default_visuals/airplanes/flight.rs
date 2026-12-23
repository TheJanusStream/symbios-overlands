//! What an airplane is up to today, and the world she does it in.
//!
//! The rotorcraft's sortie for what has wings, on a salted stream of its own,
//! so that no older draw of the seed moves with it, and with the same two
//! weights: every machine of a type reaches every flight of that type, and
//! one whose world would send her on it goes more often. Each type has five,
//! told apart by what is carried where the chase camera looks - behind her
//! wing, on her decking, on her roof - and the last of them is always the
//! same: nothing to do, and somebody who looks after her.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::scene::pick_weighted;
use crate::seeded_defaults::{AirplaneType, AvatarCharacter};

/// Sub-stream salt of the draw - distinct from every avatar deriver's.
const FLIGHT_SALT: u64 = 0xA1F7_3D0B_A1F7_3D0B;

/// What a flight weighs on every theme, and what it weighs on top of that
/// where it is at home: the boats' errands' numbers.
const FLOOR: u32 = 2;
const AT_HOME: u32 = 6;

/// What an airplane is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Flight {
    /// High-wing: a canoe at her struts, rods, and a fish too long for her.
    Lake,
    /// High-wing: a calf looks out of her hatch, and a hen has got out.
    Farm,
    /// High-wing: skis at her struts, a sledge, and the dog that pulls it.
    Snow,
    /// High-wing: a lemon tree that grows out of her hatch.
    Orchard,
    /// Biplane: a bear that walks her upper wing.
    Stunt,
    /// Biplane: a hopper of seed, booms under her wings, and a scarecrow.
    Sowing,
    /// Biplane: garlands, a top hat and a veil, and cans on strings.
    Wedding,
    /// Biplane: cloth carps that fly from her struts.
    Festival,
    /// Twin: sacks and parcels, and the pigeons who used to do it.
    Mail,
    /// Twin: a sledge and skis on her roof, and penguins along for the ride.
    Expedition,
    /// Twin: a giraffe, who does not fit.
    Zoo,
    /// Twin: presents on her roof, as high as they will go.
    Presents,
    /// Racer: the cup she has won, and its ribbons.
    Cup,
    /// Racer: a rubber duck for a passenger.
    Duck,
    /// Racer: supper, while it is hot.
    Supper,
    /// Racer: a star, in a net.
    Star,
    /// Any: nothing today, but she is well kept.
    Kept,
}

impl Flight {
    /// The five flights of a type.
    pub(super) fn of(t: AirplaneType) -> [Self; 5] {
        match t {
            AirplaneType::HighWing => [
                Self::Lake,
                Self::Farm,
                Self::Snow,
                Self::Orchard,
                Self::Kept,
            ],
            AirplaneType::Biplane => [
                Self::Stunt,
                Self::Sowing,
                Self::Wedding,
                Self::Festival,
                Self::Kept,
            ],
            AirplaneType::Twin => [
                Self::Mail,
                Self::Expedition,
                Self::Zoo,
                Self::Presents,
                Self::Kept,
            ],
            AirplaneType::Racer => [Self::Cup, Self::Duck, Self::Supper, Self::Star, Self::Kept],
        }
    }

    /// Whether a machine of this mood would be sent on this one first.
    fn at_home(self, mood: Mood) -> bool {
        use Mood::*;
        match self {
            Self::Lake => matches!(mood, Coastal | Buccaneer | Grubby | Neon),
            Self::Farm => matches!(mood, Agrarian | Working | Martial),
            Self::Snow => matches!(mood, NorseFey | Steam | Neon | Sepulchral),
            Self::Orchard => matches!(mood, Coastal | Regal | Historic | Agrarian),
            Self::Stunt => matches!(mood, Agrarian | Steam | Buccaneer | Martial),
            Self::Sowing => matches!(mood, Grubby | Working | Historic | Agrarian),
            Self::Wedding => matches!(mood, Regal | Coastal | NorseFey | Martial),
            Self::Festival => matches!(mood, Sepulchral | Historic | Neon | NorseFey),
            Self::Mail => matches!(mood, Steam | Working | Grubby | Buccaneer),
            Self::Expedition => matches!(mood, Working | NorseFey | Neon | Sepulchral),
            Self::Zoo => matches!(mood, Regal | Agrarian | Historic),
            Self::Presents => matches!(mood, Regal | Steam | Coastal | Martial),
            Self::Cup => matches!(mood, Neon | Martial | Regal | Steam),
            Self::Duck => matches!(mood, Neon | Coastal | Agrarian | Buccaneer),
            Self::Supper => matches!(mood, Neon | Grubby | Working | Sepulchral),
            Self::Star => matches!(mood, Neon | NorseFey | Historic | Coastal),
            Self::Kept => matches!(mood, Regal | Coastal | Sepulchral),
        }
    }
}

/// How a machine is sent out: the mood of her world, which picks her figure,
/// and her flight, which picks her load.
///
/// A named value, as the sloop's kit is, so that a guard can build any of
/// them without finding a seed that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::pds::avatar::default_visuals) struct Orders {
    pub(super) mood: Mood,
    pub(super) flight: Flight,
}

impl Orders {
    pub(super) fn for_seed(seed: u64, t: AirplaneType) -> Self {
        let mood = Mood::of(AvatarCharacter::for_seed(seed).style);
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ FLIGHT_SALT);
        let weight = |f: Flight| FLOOR + if f.at_home(mood) { AT_HOME } else { 0 };
        let flight = pick_weighted(&Flight::of(t), weight, &mut rng).unwrap_or(Flight::Kept);
        Self { mood, flight }
    }

    /// The `n`th of a round through every mood and every flight of `t`, for a
    /// guard that sweeps something else: the two run out of step, so sixty in
    /// a row are all there are.
    #[cfg(test)]
    pub(super) fn nth(t: AirplaneType, n: usize) -> Self {
        Self {
            mood: Mood::ALL[n % Mood::ALL.len()],
            flight: Flight::of(t)[n % 5],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every mood has a flight of its own on every type, and no flight but
    /// the last belongs to two types.
    #[test]
    fn every_mood_has_a_flight_of_its_own_on_every_type() {
        let mut seen = Vec::new();
        for t in AirplaneType::ALL {
            let all = Flight::of(t);
            for mood in Mood::ALL {
                assert!(
                    all[..4].iter().any(|f| f.at_home(mood)),
                    "{mood:?} sends no {t:?} out"
                );
            }
            assert_eq!(all[4], Flight::Kept);
            for f in &all[..4] {
                assert!(!seen.contains(f), "{f:?} is flown by two types");
                seen.push(*f);
            }
        }
    }

    /// Every type reaches each of its five, the same seed always the same one.
    #[test]
    fn every_type_reaches_each_of_its_flights() {
        for t in AirplaneType::ALL {
            let mut seen = Vec::new();
            for seed in 0u64..300 {
                let orders = Orders::for_seed(seed, t);
                assert_eq!(orders, Orders::for_seed(seed, t));
                if !seen.contains(&orders.flight) {
                    seen.push(orders.flight);
                }
            }
            assert_eq!(seen.len(), 5, "{t:?} reached {seen:?}");
        }
    }
}
