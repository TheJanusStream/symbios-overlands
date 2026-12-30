//! Top-level chassis-family pick for the default avatar.
//!
//! Sampled into the [`AvatarCharacter`](super::AvatarCharacter) anchor so the
//! rest of the avatar pipeline can branch: a DID resolves to exactly one
//! visual family (hover-boat, airship, humanoid, four-legged beast, winged
//! body, dinosaur, insect or spider, land-skiff, helicopter, airplane), and
//! only that family's build path runs. Locomotion follows the family (boat → HoverBoat, airship and
//! helicopter → Helicopter, humanoid and every animal → Humanoid, skiff →
//! Car, airplane → Airplane) so the default chassis *feels* like what it looks
//! like.
//!
//! # The pick is two stages (#1611, owner decision 1)
//!
//! The first stage asks whether a seed is an AIRCRAFT, on a salt of its own:
//! a uniform draw over six equal shares, one for the helicopter, one for the
//! airplane and four for everything else. The second stage is the four-way
//! pick that was the whole draw before the aircraft came: the same salt, the
//! same table ([`ChassisFamily::PRE_AIRCRAFT`]), the same uniform draw - so a
//! seed outside the aircraft third keeps exactly the family it always had.
//! Appending two families to one six-way table would have moved about 75 %
//! of the fleet; this moves a third of it, and only into the new families.
//!
//! The airplane share was drawn but not flown until its family was built
//! (#1617): it fell through to the second stage, so no avatar changed family
//! twice on the way (decision 7). Now one seed in six is a helicopter, one in
//! six an airplane, and the other four families share the rest.
//!
//! The first-stage salt was HUNTED, which is why it reads as it does: its
//! high half spells the stage and its low half is the first value under
//! which every stand-in the tests, the docs and the agents lean on keeps its
//! family - see `the_stand_ins_keep_their_families`.
//!
//! # And a third, inside the on-foot share (#1808, owner decision D10)
//!
//! One seed in eight of those the second stage puts on foot walks on four
//! legs, about one in 48 of all avatars: the same draw again, on a salt of its
//! own, taking only from [`ChassisFamily::Humanoid`], so a seed is a beast or
//! exactly the family it was before there were any. Its salt was hunted too,
//! the first under which every person the tree names by a DID literal or a
//! seed stays one, and each of the first forty seeds with them.
//!
//! # And a fourth, inside the persons left (#1882, owner decision 3 of #1862)
//!
//! One seed in eight of the persons the beast stage leaves has wings, a bird,
//! a bat, a sugar glider or a cross of them, about one in 55 of all avatars:
//! the same draw once more, on a salt of its own, taking only from what the
//! third stage left [`ChassisFamily::Humanoid`], so a seed is winged or
//! exactly the family it was before - never a beast made anything else. Its
//! salt was hunted as the beast's was: the first under which every person
//! the tree names by a DID literal or a seed (Kairos, the one person among
//! the agents' accounts - the others and the owner's roll vehicles, which
//! neither stage on foot can move), the first forty seeds' persons and the
//! persons the Catalogue's entries and the character hunt pin, stays one.
//!
//! # And a fifth, inside the persons left then
//!
//! One seed in ten of the persons the winged stage leaves is a dinosaur and one
//! in ten an insect or a spider, each about one in 78 of all avatars: one draw on
//! a salt of its own, taking only from what the fourth stage left
//! [`ChassisFamily::Humanoid`]. Its salt was hunted as the fourth's was, over the
//! same persons and those that were named since.
//!
//! Diversity inside a family is NOT one mechanism. A vehicle - a boat, a
//! skiff, a helicopter, an airplane or an airship - rolls a
//! [`CraftType`](super::CraftType) and is drawn by that type's own builder
//! over one profile (#1363, #1364, #1614, #1617, #1657); a humanoid, a beast
//! or any other animal is a seeded `symbios-avatar` engine record (#1060, #1808,
//! #1882). See [`super`]'s header for the two routes.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::seeded::hash::fnv1a_64;
use crate::seeded::scene::pick;

/// The second stage's salt - the whole pick's, before the aircraft.
const AVATAR_CHASSIS_SALT: u64 = 0xC4A5_51F0_C4A5_51F0;

/// The first stage's salt (#1614): the high half spells AIRCRAFT, the low
/// half is the first under which every stand-in keeps its family (hunted;
/// see the module header).
const AVATAR_AIRCRAFT_SALT: u64 = 0xA14C_4AF7_00E6_3FFB;

/// The third stage's salt (#1808): the high half spells BEAST FOOT, as near as
/// hex can, and the low half is the first under which every person the tree
/// names stays one (hunted; see the module header).
const AVATAR_BEAST_SALT: u64 = 0xBEA5_7F00_0000_0AA2;

/// The fourth stage's salt (#1882): the high half spells ALATED - winged - as
/// near as hex can, and the low half is the first under which every person
/// the tree names stays one (hunted; see the module header).
const AVATAR_WINGED_SALT: u64 = 0xA1A7_ED00_0000_05E1;

/// The fifth stage's salt: the high half spells BEETLE and SAUR, as near as hex
/// can, and the low half is the first under which every person the tree names
/// stays one (hunted; see the module header).
const AVATAR_ANCIENT_SALT: u64 = 0xBEE7_5A0A_36D2_6BAA;

/// One sixth of the seed space, as the first stage deals it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Share {
    Helicopter,
    /// Flown since #1617; until then it fell through to the second stage.
    Airplane,
    /// One of the four sixths the second stage draws over.
    Rest,
}

/// The first stage's six equal shares.
const SHARES: [Share; 6] = [
    Share::Helicopter,
    Share::Airplane,
    Share::Rest,
    Share::Rest,
    Share::Rest,
    Share::Rest,
];

/// The third stage's eight equal shares of the seeds on foot (owner decision
/// D10): one on four legs and seven on two.
const ON_FOOT_SHARES: [ChassisFamily; 8] = [
    ChassisFamily::Beast,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
];

/// The fourth stage's eight equal shares of the persons the third left (owner
/// decision 3 of #1862): one with wings and seven without.
const PERSON_SHARES: [ChassisFamily; 8] = [
    ChassisFamily::Winged,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
];

/// The fifth stage's ten equal shares of the persons the fourth left: a
/// dinosaur, an insect or a spider, and eight persons. One share for all the
/// insects together, or so many of them would drown the rest.
const LAST_SHARES: [ChassisFamily; 10] = [
    ChassisFamily::Dinosaur,
    ChassisFamily::Bug,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
    ChassisFamily::Humanoid,
];

/// Discrete visual family of the default avatar. Picked first; how the
/// silhouette follows from it is the family's own affair - see the module
/// header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChassisFamily {
    /// Hover-boat - one of six seeded craft types, from a sloop to a scow
    /// ([`BoatType`](super::BoatType)).
    Boat,
    /// Lighter-than-air - one of the seeded airship types, the rigid
    /// Zeppelin first ([`AirshipType`](super::AirshipType), #1657).
    Airship,
    /// Rigged figure from the `symbios-avatar` engine, consuming skin / hair
    /// / eye / gait (#1060).
    Humanoid,
    /// Four legs - a dog, a cat, a horse or a cross of them, as the engine's
    /// own roll mixes them, walking on the on-foot preset cut to its trunk
    /// (#1808).
    Beast,
    /// Wings - a bird, a bat, a sugar glider or a cross of them, as the
    /// engine's own roll mixes them, on the on-foot preset fitted to the body,
    /// its flight section with it (#1882).
    Winged,
    /// A dinosaur, or a flying reptile of their time: on the on-foot preset cut to
    /// its trunk, as a beast's is.
    Dinosaur,
    /// An insect, a spider or a scorpion, on the on-foot preset lying along its
    /// body.
    Bug,
    /// Land vehicle - one of six seeded craft types, from a roadster to a
    /// six-wheeled rover ([`SkiffType`](super::SkiffType)).
    Skiff,
    /// Rotorcraft - a light utility helicopter on skids, the first of the
    /// aircraft families (#1614; [`HelicopterType`](super::HelicopterType)).
    Helicopter,
    /// Fixed-wing - a high-wing light monoplane taildragger, the second of
    /// the aircraft families (#1617; [`AirplaneType`](super::AirplaneType)).
    Airplane,
}

impl ChassisFamily {
    /// Every family, for a picker or a census.
    pub const ALL: [Self; 10] = [
        Self::Boat,
        Self::Airship,
        Self::Humanoid,
        Self::Beast,
        Self::Winged,
        Self::Dinosaur,
        Self::Bug,
        Self::Skiff,
        Self::Helicopter,
        Self::Airplane,
    ];

    /// The four families of the pick before the aircraft, in its order -
    /// the table the second stage still draws over, unchanged, which is
    /// what keeps every seed outside the aircraft third in its family.
    pub const PRE_AIRCRAFT: [Self; 4] = [Self::Boat, Self::Airship, Self::Humanoid, Self::Skiff];

    /// Human-readable display name - used by the pinned re-roll readout.
    ///
    /// The on-foot family reads "On foot", the Locomotion picker's own word
    /// for the preset it seeds (#1803, #1266's one string per thing).
    pub fn label(self) -> &'static str {
        match self {
            Self::Boat => "Hover-boat",
            Self::Airship => "Airship",
            Self::Humanoid => {
                <crate::pds::HumanoidParams as crate::pds::avatar::LocomotionPreset>::DISPLAY_LABEL
            }
            Self::Beast => "Four-legged",
            Self::Winged => "Winged",
            Self::Dinosaur => "Dinosaur",
            Self::Bug => "Insect or spider",
            Self::Skiff => "Land-skiff",
            Self::Helicopter => "Helicopter",
            Self::Airplane => "Airplane",
        }
    }

    /// Whether this family is a rigged `symbios-avatar` body rather than a
    /// generator tree: no craft type, no seeded FX and no voice.
    pub fn is_rigged(self) -> bool {
        self == Self::Humanoid || self.is_animal()
    }

    /// Whether this family is one of the engine's animals, whatever it stands on.
    pub fn is_animal(self) -> bool {
        matches!(
            self,
            Self::Beast | Self::Winged | Self::Dinosaur | Self::Bug
        )
    }

    pub fn for_did(did: &str) -> Self {
        Self::for_seed(fnv1a_64(did))
    }

    /// Derive from a pre-computed seed - the manual re-roll path.
    /// `for_did(did)` is exactly `for_seed(fnv1a_64(did))`.
    pub fn for_seed(seed: u64) -> Self {
        let mut first = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_AIRCRAFT_SALT);
        match pick(&SHARES, &mut first) {
            Share::Helicopter => Self::Helicopter,
            Share::Airplane => Self::Airplane,
            Share::Rest => {
                let mut rng = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_CHASSIS_SALT);
                match pick(&Self::PRE_AIRCRAFT, &mut rng) {
                    Self::Humanoid => {
                        let mut third = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_BEAST_SALT);
                        match pick(&ON_FOOT_SHARES, &mut third) {
                            Self::Humanoid => Self::among_persons(seed),
                            beast => beast,
                        }
                    }
                    family => family,
                }
            }
        }
    }
}

impl ChassisFamily {
    /// The fourth and the fifth stage: what `seed` is of those the third left
    /// persons.
    fn among_persons(seed: u64) -> Self {
        let mut fourth = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_WINGED_SALT);
        match pick(&PERSON_SHARES, &mut fourth) {
            Self::Humanoid => {
                let mut fifth = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_ANCIENT_SALT);
                pick(&LAST_SHARES, &mut fifth)
            }
            winged => winged,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(
            ChassisFamily::for_did("did:plc:abc"),
            ChassisFamily::for_did("did:plc:abc")
        );
    }

    #[test]
    fn all_families_reachable() {
        // 2 500 seeds: the rarest family is one in 78 of them, so the odds
        // of one never appearing are (77/78)^2500, about 10^-14 - a miss means
        // the sampler is broken, not unlucky.
        let mut seen = [false; 10];
        for s in 0u64..2_500 {
            let f = ChassisFamily::for_did(&format!("did:test:{s}"));
            let i = ChassisFamily::ALL.iter().position(|x| *x == f).unwrap();
            seen[i] = true;
        }
        assert_eq!(seen, [true; 10], "some chassis family never sampled");
    }

    /// The pick before the aircraft, written out: the second stage alone.
    /// It reads the same salt and table as the code under test, so on its
    /// own it can only say the two stages agree with each other;
    /// [`PRE_AIRCRAFT_0_TO_39`] is what ties it to the pick as it was.
    fn pre_aircraft(seed: u64) -> ChassisFamily {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_CHASSIS_SALT);
        pick(&ChassisFamily::PRE_AIRCRAFT, &mut rng)
    }

    /// The families seeds 0 to 39 had before the aircraft came (#1614),
    /// read off the four-way pick at c3e676b: Boat, Airship, Humanoid,
    /// Skiff. A literal, so a salt edited or a table reordered under both
    /// stages at once still fails here.
    const PRE_AIRCRAFT_0_TO_39: &str = "AHSSSBASASSAABHSBHHBHSSBSHSSBAHAHAAHSSHA";

    /// Every seed under 40 is an aircraft now or the family it had then.
    #[test]
    fn the_first_forty_seeds_keep_the_families_they_had() {
        let mut aircraft = 0;
        for (seed, was) in (0u64..).zip(PRE_AIRCRAFT_0_TO_39.chars()) {
            let was = match was {
                'B' => ChassisFamily::Boat,
                'A' => ChassisFamily::Airship,
                'H' => ChassisFamily::Humanoid,
                'S' => ChassisFamily::Skiff,
                other => panic!("no family {other:?}"),
            };
            assert_eq!(
                pre_aircraft(seed),
                was,
                "seed {seed}: the second stage moved"
            );
            match ChassisFamily::for_seed(seed) {
                ChassisFamily::Helicopter | ChassisFamily::Airplane => aircraft += 1,
                now => assert_eq!(now, was, "seed {seed} changed family"),
            }
        }
        assert!(
            (7..=21).contains(&aircraft),
            "{aircraft} of the first forty are aircraft"
        );
    }

    /// Decision 1's promise: a seed is a helicopter, an airplane, or EXACTLY
    /// the family it was before the aircraft came - never a different one of
    /// the four, a person made an animal aside (see below) - and each aircraft family
    /// takes a sixth of the fleet. Over 24 000 seeds a sixth is 4 000 with a
    /// standard deviation of about 58, so each band is five of them wide. (CI
    /// runs this at opt-level 0: kept small.)
    #[test]
    fn a_seed_is_an_aircraft_or_the_family_it_always_was() {
        const N: u64 = 24_000;
        let (mut helicopters, mut airplanes) = (0u64, 0u64);
        for s in 0..N {
            match ChassisFamily::for_seed(s) {
                ChassisFamily::Helicopter => helicopters += 1,
                ChassisFamily::Airplane => airplanes += 1,
                animal if animal.is_animal() => {
                    assert_eq!(pre_aircraft(s), ChassisFamily::Humanoid, "seed {s}")
                }
                f => assert_eq!(f, pre_aircraft(s), "seed {s} changed family"),
            }
        }
        for (count, family) in [(helicopters, "helicopters"), (airplanes, "airplanes")] {
            assert!(
                (3_700..=4_300).contains(&count),
                "{count} {family} in {N} seeds, expected about a sixth"
            );
        }
    }

    /// Decision D10's promise: a beast is one seed in eight of those on foot.
    /// Over 24 000 seeds about 4 000 are on foot and an eighth of those is 500,
    /// with a standard deviation of about 21, so the band is five of them wide.
    /// The other animals are among them too: the fourth and the fifth stage draw
    /// from the persons the third left, so they move no seed on or off foot.
    #[test]
    fn a_beast_is_an_eighth_of_the_seeds_on_foot() {
        const N: u64 = 24_000;
        let (mut beasts, mut persons) = (0u64, 0u64);
        for s in 0..N {
            match ChassisFamily::for_seed(s) {
                ChassisFamily::Beast => beasts += 1,
                family if family.is_rigged() => persons += 1,
                _ => {}
            }
        }
        let on_foot = beasts + persons;
        assert!(
            (3_700..=4_300).contains(&on_foot),
            "{on_foot} of {N} seeds on foot, expected about a sixth"
        );
        assert!(
            (395..=605).contains(&beasts),
            "{beasts} beasts of the {on_foot} seeds on foot, expected about an eighth"
        );
    }

    /// Decision 3 of #1862: a winged body is one seed in eight of the persons
    /// the beast stage leaves, about one in 55 of all. Over 24 000 seeds about
    /// 3 500 are persons before it and an eighth of those is about 440, with a
    /// standard deviation of about 20, so the band is five of them wide (439
    /// were counted under the hunted salt).
    #[test]
    fn a_winged_body_is_an_eighth_of_the_persons_the_beasts_leave() {
        const N: u64 = 24_000;
        let (mut winged, mut persons) = (0u64, 0u64);
        for s in 0..N {
            match ChassisFamily::for_seed(s) {
                ChassisFamily::Winged => winged += 1,
                ChassisFamily::Beast => {}
                family if family.is_rigged() => persons += 1,
                _ => {}
            }
        }
        let left = winged + persons;
        assert!(
            (3_100..=3_900).contains(&left),
            "{left} of {N} seeds persons before the fourth stage, expected about 7/48"
        );
        assert!(
            (340..=540).contains(&winged),
            "{winged} winged of the {left} persons left, expected about an eighth"
        );
    }

    /// The pick before the winged stage, written out: the first three stages
    /// alone, as [`pre_aircraft`] is the second. On its own it can only say
    /// the stages agree with each other; [`PRE_WINGED_0_TO_199`] ties it to
    /// the pick as it was.
    fn pre_winged(seed: u64) -> ChassisFamily {
        let mut first = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_AIRCRAFT_SALT);
        match pick(&SHARES, &mut first) {
            Share::Helicopter => ChassisFamily::Helicopter,
            Share::Airplane => ChassisFamily::Airplane,
            Share::Rest => match pre_aircraft(seed) {
                ChassisFamily::Humanoid => {
                    let mut third = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_BEAST_SALT);
                    pick(&ON_FOOT_SHARES, &mut third)
                }
                family => family,
            },
        }
    }

    /// The families seeds 0 to 199 had before the winged stage (#1882), read
    /// off the pick at ca5fe7a: Boat, Airship, Humanoid, Q for the beast,
    /// Skiff, C for the helicopter and P for the airplane.
    const PRE_WINGED_0_TO_199: &str = concat!(
        "AHSSPPASACSAABCCBHCBHSCPSHSCBACCCAAHSCHP",
        "BPSSBAAHAHCAAAHPSBSHPHAACCSABCASACSAPAAB",
        "AHHPPAASABSAHBPASHAAQCSAHBSACBHHAPCACBBQ",
        "ASSACHAASBCHCASCSHPBCABBSPASAPACASPSABSH",
        "BSCCHSBBBPBHBPAPPBACHSPCPPHPPSBAHHPBHCHQ",
    );

    /// Decision 3's promise, as decision 1's was the aircraft's: a seed is
    /// exactly the family it was before the winged stage, or winged where it
    /// was a person - never a beast made anything else, and never a person
    /// made a beast. The literal holds the first 200 to the pick as it was;
    /// the 24 000 hold the rest to the first three stages written out.
    #[test]
    fn a_seed_keeps_its_family_or_grows_wings_only_from_a_person() {
        let mut winged = 0;
        for (seed, was) in (0u64..).zip(PRE_WINGED_0_TO_199.chars()) {
            let was = match was {
                'B' => ChassisFamily::Boat,
                'A' => ChassisFamily::Airship,
                'H' => ChassisFamily::Humanoid,
                'Q' => ChassisFamily::Beast,
                'S' => ChassisFamily::Skiff,
                'C' => ChassisFamily::Helicopter,
                'P' => ChassisFamily::Airplane,
                other => panic!("no family {other:?}"),
            };
            assert_eq!(pre_winged(seed), was, "seed {seed}: the first stages moved");
            match ChassisFamily::for_seed(seed) {
                ChassisFamily::Winged => {
                    assert_eq!(was, ChassisFamily::Humanoid, "seed {seed} grew wings");
                    winged += 1;
                }
                ChassisFamily::Dinosaur | ChassisFamily::Bug => {
                    assert_eq!(was, ChassisFamily::Humanoid, "seed {seed} grew a shell");
                }
                now => assert_eq!(now, was, "seed {seed} changed family"),
            }
        }
        // 47, 54, 81, 82, 97 and 193 under the hunted salt.
        assert!(
            (1..=15).contains(&winged),
            "{winged} of the first 200 winged"
        );
        for s in 200u64..24_000 {
            match (pre_winged(s), ChassisFamily::for_seed(s)) {
                (ChassisFamily::Humanoid, now) if now.is_animal() => {
                    assert_ne!(now, ChassisFamily::Beast, "seed {s} went down on four");
                }
                (was, now) => assert_eq!(now, was, "seed {s} changed family"),
            }
        }
    }

    /// The pick before the fifth stage, written out, as [`pre_winged`] is the
    /// fourth's.
    fn pre_ancient(seed: u64) -> ChassisFamily {
        match pre_winged(seed) {
            ChassisFamily::Humanoid => {
                let mut fourth = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_WINGED_SALT);
                pick(&PERSON_SHARES, &mut fourth)
            }
            family => family,
        }
    }

    /// The seeds under 200 that were a person before the fifth stage and are none
    /// now, read off the pick as it came in: a salt edited or a share added moves
    /// them, and a person who made one of these theirs would be moved with them.
    const TURNED_UNDER_200: &[(u64, ChassisFamily)] = &[
        (104, ChassisFamily::Bug),
        (111, ChassisFamily::Bug),
        (131, ChassisFamily::Bug),
    ];

    /// The fifth stage takes from the persons alone: a tenth of those left for the
    /// dinosaurs, a tenth for the insects and the spiders, and every other seed
    /// keeps the family it had. Over 24 000 seeds about 3 060 are persons before it
    /// and a tenth is 306, with a standard deviation of about 17, so each band is
    /// five of them wide.
    #[test]
    fn a_dinosaur_and_an_insect_are_a_tenth_each_of_the_persons_left() {
        use ChassisFamily::{Bug, Dinosaur, Humanoid};
        let (mut dinosaurs, mut bugs) = (0u64, 0u64);
        let mut turned = Vec::new();
        for s in 0u64..24_000 {
            let (was, now) = (pre_ancient(s), ChassisFamily::for_seed(s));
            match now {
                Dinosaur => dinosaurs += 1,
                Bug => bugs += 1,
                _ => {
                    assert_eq!(now, was, "seed {s} changed family");
                    continue;
                }
            }
            assert_eq!(was, Humanoid, "seed {s} became a {now:?}");
            if s < 200 {
                turned.push((s, now));
            }
        }
        assert_eq!(turned, TURNED_UNDER_200);
        for (count, family) in [(dinosaurs, "dinosaurs"), (bugs, "insects and spiders")] {
            assert!(
                (220..=392).contains(&count),
                "{count} {family}, expected about a tenth of the persons left"
            );
        }
    }

    /// The airplane's sixth is the one the first stage drew for it since
    /// #1614 - drawn then, and falling through to the four until #1617 flew
    /// it - so no seed that was a helicopter became an airplane, and a seed
    /// that changed family to one was in that draw.
    #[test]
    fn the_airplane_share_is_the_one_drawn_for_it() {
        for s in 0u64..6_000 {
            let mut first = ChaCha8Rng::seed_from_u64(s ^ AVATAR_AIRCRAFT_SALT);
            let drawn = pick(&SHARES, &mut first) == Share::Airplane;
            assert_eq!(
                ChassisFamily::for_seed(s) == ChassisFamily::Airplane,
                drawn,
                "seed {s}"
            );
        }
    }

    /// The stand-ins keep their families, and the salt was hunted for it:
    /// the agent accounts and the offline agent's four bodies (their docs
    /// name what each is), every literal seed a test builds a seeded default
    /// from or pins a hunt result to, and every seed a doc or a comment names
    /// as a family - the standing comparison line-up `12,40,7`, the heaviest
    /// skiff, the seeds earlier reviews were judged on. Two thirds of seeds
    /// fall outside both aircraft shares under any salt, so a salt that
    /// keeps all forty is rare - about one in eleven million, the 15 089 660th
    /// tried - and changing it is a hunt, not an edit. Neither aircraft share
    /// holds any of them, so flying the airplane (#1617) moved none of them.
    ///
    /// The beast stage's salt keeps the people here on two legs, and the one
    /// stand-in on four is hunted against it: its DID's last two letters are
    /// the first to roll a dog (`--stand-in`, docs/building.md). The winged
    /// stage's salt keeps the persons here without wings, Kairos among them,
    /// and the one stand-in with wings is hunted against it the same way: its
    /// DID's last two letters are the first to roll a bird, an owl (which
    /// `wardrobe`'s fresh-body test holds). The fifth stage's salt keeps them
    /// all, and with them every DID the tests name and the first forty seeds.
    #[test]
    fn the_stand_ins_keep_their_families() {
        use ChassisFamily::*;
        let dids = [
            // The offline agent's stand-in walks; `--stand-in` names the
            // other three (config::agent::OFFLINE_DID).
            ("did:plc:agentofflinestandin22222", Humanoid),
            ("did:plc:agentofflinecar22222222e", Skiff),
            ("did:plc:agentofflineboat2222222d", Boat),
            ("did:plc:agentofflineair222222222", Airship),
            ("did:plc:agentofflinebeast22222ia", Beast),
            ("did:plc:agentofflinewinged2222cu", Winged),
            // Kairos, Catoid, Jink, Hypha, Eigen and Reeve
            // (docs/agent/accounts/). The owner's own account flies an
            // airplane, which no stage after the first can move (held below).
            ("did:plc:aeblnmu75y5jnntjrllo3ouq", Humanoid),
            ("did:plc:hl3tauh5rilw2baafaco2b5u", Boat),
            ("did:plc:lr2ocunor73lfqpwtgvt274o", Skiff),
            ("did:plc:ghkcajvgtvvfxavllty3pr57", Airship),
            ("did:plc:7po3qshysor5djaxoy7zme4s", Airship),
            ("did:plc:dwhgmzz27dllc3k2nmlznv3n", Boat),
        ];
        for (did, family) in dids {
            assert_eq!(ChassisFamily::for_did(did), family, "{did}");
            let mut first = ChaCha8Rng::seed_from_u64(fnv1a_64(did) ^ AVATAR_AIRCRAFT_SALT);
            assert_eq!(pick(&SHARES, &mut first), Share::Rest, "{did}");
        }
        assert_eq!(
            ChassisFamily::for_did("did:plc:z5yhcebtrvzblrojezn6pjgi"),
            Airplane,
            "the owner's account"
        );
        let seeds = [
            (1, Humanoid),
            (2, Skiff),
            (3, Skiff),
            (7, Skiff),
            (13, Boat),
            (40, Boat),
            (42, Skiff),
            (4242, Skiff),
            // The four-axis hunt's sixteen (character.rs).
            (4906, Boat),
            (841, Boat),
            (439, Boat),
            (493, Boat),
            (1173, Skiff),
            (239, Skiff),
            (786, Skiff),
            (830, Skiff),
            (944, Airship),
            (862, Airship),
            (504, Airship),
            (53, Airship),
            (365, Humanoid),
            (215, Humanoid),
            (1003, Humanoid),
            // Named by a doc or a comment: the standing comparison's airship
            // (docs/building.md) and the window light's target look, the
            // heaviest skiff, and the seeds earlier reviews were judged on.
            (12, Airship),
            (1731, Skiff),
            (0, Airship),
            (29, Airship),
            (45, Airship),
            (48, Airship),
            (96, Skiff),
            (134, Skiff),
            (240, Skiff),
        ];
        for (seed, family) in seeds {
            assert_eq!(ChassisFamily::for_seed(seed), family, "seed {seed}");
            let mut first = ChaCha8Rng::seed_from_u64(seed ^ AVATAR_AIRCRAFT_SALT);
            assert_eq!(pick(&SHARES, &mut first), Share::Rest, "seed {seed}");
        }
    }

    /// **The Chassis pin row offers the rigged bodies**, each by its own word
    /// (#1808, owner decision D7; #1882), beside each other.
    #[test]
    fn the_chassis_row_tells_the_rigged_bodies_apart() {
        let labels = ChassisFamily::ALL.map(ChassisFamily::label);
        assert_eq!(
            labels,
            [
                "Hover-boat",
                "Airship",
                "On foot",
                "Four-legged",
                "Winged",
                "Dinosaur",
                "Insect or spider",
                "Land-skiff",
                "Helicopter",
                "Airplane",
            ]
        );
    }

    /// **The Chassis pin row names the on-foot family as the Locomotion
    /// picker names its preset** (#1803, #1266's one string per thing):
    /// "On foot" on both, where the row said "Humanoid" beside a picker
    /// that no longer did.
    #[test]
    fn the_on_foot_family_reads_as_the_picker_does() {
        let picker = crate::pds::LocomotionConfig::pickers()
            .iter()
            .find(|(kind, _, _)| *kind == "humanoid")
            .map(|(_, label, _)| *label);
        assert_eq!(picker, Some("On foot"));
        assert_eq!(Some(ChassisFamily::Humanoid.label()), picker);
    }
}
