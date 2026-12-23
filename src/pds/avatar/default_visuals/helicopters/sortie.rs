//! What a rotorcraft is up to today, and the world it does it in.
//!
//! The boats' [`Errand`](crate::seeded_defaults::avatar::errand::Errand), for
//! what flies: a salted stream of its own, so that no older draw of the seed
//! moves with it, and the same two weights - every machine of a type reaches
//! every sortie of that type, and one whose world would send her on it goes
//! more often. Each type has five of her own, so that two machines are told
//! apart by what they carry before their shape is read; the last of them is
//! always the same: nothing to do, and somebody who looks after her.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::scene::pick_weighted;
use crate::seeded_defaults::{AvatarCharacter, HelicopterType};

/// Sub-stream salt of the draw - distinct from every avatar deriver's.
const SORTIE_SALT: u64 = 0x5B17_C9E6_5B17_C9E6;

/// What a sortie weighs on every theme, and what it weighs on top of that
/// where it is at home: the boats' errands' numbers.
const FLOOR: u32 = 2;
const AT_HOME: u32 = 6;

/// What a rotorcraft is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Sortie {
    /// Utility: a litter on the skids, a hoist over the door, a doctor's case.
    Rescue,
    /// Utility: a water bucket slung under her belly.
    Fire,
    /// Utility: a sheep on the back seat, and straw for it.
    Vet,
    /// Utility: a camera ball under her nose, a film camera at the door.
    Film,
    /// Trainer: pails of cut flowers on both skids.
    Florist,
    /// Trainer: bee hives on their way to the heather.
    Bees,
    /// Trainer: a first lesson, with a bear for a pupil.
    Lesson,
    /// Trainer: rods along her truss, a big fish, boots and a net.
    Angling,
    /// Autogyro: sacks and parcels.
    Post,
    /// Autogyro: a hamper, a rug and a gramophone.
    Picnic,
    /// Autogyro: a stork on her nest behind, a goose in front.
    Birds,
    /// Autogyro: balloons and bunting for a fair, and a bear.
    Fair,
    /// Coaxial: a telescope and star charts.
    Stars,
    /// Coaxial: seedlings under glass.
    Seedlings,
    /// Coaxial: a round of small boxes, each its own colour.
    Courier,
    /// Coaxial: horns that play over the roofs.
    Music,
    /// Tandem: a whole household on the ramp.
    Removal,
    /// Tandem: a calf on the ramp, and churns.
    Livestock,
    /// Tandem: a market stall that opens at the back.
    Market,
    /// Tandem: a brass band's drum and tuba.
    Band,
    /// Any: nothing today, but she is well kept.
    Kept,
}

impl Sortie {
    /// The five sorties of a type.
    pub(super) fn of(t: HelicopterType) -> [Self; 5] {
        match t {
            HelicopterType::Utility => {
                [Self::Rescue, Self::Fire, Self::Vet, Self::Film, Self::Kept]
            }
            HelicopterType::Trainer => [
                Self::Florist,
                Self::Bees,
                Self::Lesson,
                Self::Angling,
                Self::Kept,
            ],
            HelicopterType::Autogyro => [
                Self::Post,
                Self::Picnic,
                Self::Birds,
                Self::Fair,
                Self::Kept,
            ],
            HelicopterType::Coaxial => [
                Self::Stars,
                Self::Seedlings,
                Self::Courier,
                Self::Music,
                Self::Kept,
            ],
            HelicopterType::Tandem => [
                Self::Removal,
                Self::Livestock,
                Self::Market,
                Self::Band,
                Self::Kept,
            ],
        }
    }

    /// Whether a machine of this mood would be sent on this one first.
    fn at_home(self, mood: Mood) -> bool {
        use Mood::*;
        match self {
            Self::Rescue => matches!(mood, Martial | Regal | NorseFey | Coastal),
            Self::Fire => matches!(mood, Grubby | Working | Historic),
            Self::Vet => matches!(mood, Agrarian | NorseFey),
            Self::Film => matches!(mood, Neon | Steam | Buccaneer | Sepulchral),
            Self::Florist => matches!(mood, Coastal | Regal | Sepulchral | Historic),
            Self::Bees => matches!(mood, Agrarian | NorseFey | Working),
            Self::Lesson => matches!(mood, Neon | Steam | Martial),
            Self::Angling => matches!(mood, Coastal | Buccaneer | Grubby),
            Self::Post => matches!(mood, Steam | Working | Agrarian | Grubby),
            Self::Picnic => matches!(mood, Regal | Coastal | Historic),
            Self::Birds => matches!(mood, NorseFey | Sepulchral | Buccaneer),
            Self::Fair => matches!(mood, Martial | Neon | Agrarian),
            Self::Stars => matches!(mood, Neon | Regal | Sepulchral | NorseFey),
            Self::Seedlings => matches!(mood, Coastal | Agrarian | Historic),
            Self::Courier => matches!(mood, Neon | Steam | Working | Grubby),
            Self::Music => matches!(mood, Coastal | Martial | Buccaneer),
            Self::Removal => matches!(mood, Grubby | Steam | Sepulchral),
            Self::Livestock => matches!(mood, Agrarian | NorseFey | Working),
            Self::Market => matches!(mood, Coastal | Historic | Buccaneer),
            Self::Band => matches!(mood, Regal | Martial | Neon),
            Self::Kept => matches!(mood, Regal | Neon | Sepulchral),
        }
    }
}

/// How a machine is sent out: the mood of her world, which picks her figure
/// and her lamps' housings, and her sortie, which picks her load.
///
/// A named value, as the sloop's kit is, so that a guard can build any of
/// them without finding a seed that rolls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::pds::avatar::default_visuals) struct Outing {
    pub(super) mood: Mood,
    pub(super) sortie: Sortie,
}

impl Outing {
    pub(super) fn for_seed(seed: u64, t: HelicopterType) -> Self {
        let mood = Mood::of(AvatarCharacter::for_seed(seed).style);
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ SORTIE_SALT);
        let weight = |s: Sortie| FLOOR + if s.at_home(mood) { AT_HOME } else { 0 };
        let sortie = pick_weighted(&Sortie::of(t), weight, &mut rng).unwrap_or(Sortie::Kept);
        Self { mood, sortie }
    }

    /// The `n`th of a round through every mood and every sortie of `t`, for a
    /// guard that sweeps something else: the two run out of step, so sixty in
    /// a row are all there are.
    #[cfg(test)]
    pub(super) fn nth(t: HelicopterType, n: usize) -> Self {
        Self {
            mood: Mood::ALL[n % Mood::ALL.len()],
            sortie: Sortie::of(t)[n % 5],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every mood has a sortie of its own on every type, and no sortie but
    /// the last belongs to two types.
    #[test]
    fn every_mood_has_a_sortie_of_its_own_on_every_type() {
        let mut seen = Vec::new();
        for t in HelicopterType::ALL {
            let all = Sortie::of(t);
            for mood in Mood::ALL {
                assert!(
                    all[..4].iter().any(|s| s.at_home(mood)),
                    "{mood:?} sends no {t:?} out"
                );
            }
            assert_eq!(all[4], Sortie::Kept);
            for s in &all[..4] {
                assert!(!seen.contains(s), "{s:?} is flown by two types");
                seen.push(*s);
            }
        }
    }

    /// Every type reaches each of its five, the same seed always the same one.
    #[test]
    fn every_type_reaches_each_of_its_sorties() {
        for t in HelicopterType::ALL {
            let mut seen = Vec::new();
            for seed in 0u64..300 {
                let out = Outing::for_seed(seed, t);
                assert_eq!(out, Outing::for_seed(seed, t));
                if !seen.contains(&out.sortie) {
                    seen.push(out.sortie);
                }
            }
            assert_eq!(seen.len(), 5, "{t:?} reached {seen:?}");
        }
    }
}
