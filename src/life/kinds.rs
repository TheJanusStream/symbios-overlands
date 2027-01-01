//! How each kind lives (#2160): how fast it goes, whom it lets come near, what it
//! does all day and how large it is.
//!
//! The avatar engine makes its animals the size of somebody who plays one: an
//! elephant no taller than a door, a butterfly one can see from across a square. An
//! animal that lives in a world is as large as it is out there, but for the smallest,
//! which nobody would find.

use symbios_avatar::animal::species::{self, Family, Species};

use super::round::Act;
use super::wings::{Flies, Style};

/// How somebody lives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Habit {
    /// How fast they walk about, and how fast they run (m/s).
    pub(super) pace: f32,
    pub(super) run: f32,
    /// How near one may come before they make off (m); nought where they never do.
    pub(super) wary: f32,
    /// They come to meet a visitor.
    pub(super) greets: bool,
    /// They let themselves be stroked, and come for grain that is thrown
    /// ([`super::deeds`]).
    pub(super) gentle: bool,
    pub(super) grain: bool,
    /// Whether they go about as one, and how far apart they then are, the middle of
    /// them to the last (m).
    pub(super) together: bool,
    pub(super) spread: f32,
    /// How far one moves from one stay to the next, how long a stay is (s) and how
    /// many there are before they go somewhere else.
    pub(super) step: f32,
    pub(super) stay: f32,
    pub(super) stays: u32,
    /// They keep to the paths.
    pub(super) paths: bool,
    /// They are at home by night, and out of sight.
    pub(super) homely: bool,
    /// They are awake by night, and asleep never.
    pub(super) nightly: bool,
    /// How often two of them stand and talk, and one sits down on a seat.
    pub(super) talks: f32,
    pub(super) sits: f32,
    /// They are on the water as on the land.
    pub(super) swims: bool,
    /// How they fly, if they do.
    pub(super) flies: Option<Flies>,
    /// What they do where they stay, and how often each of it.
    day: &'static [(Act, f32)],
    /// How tall they are at the withers in truth against the engine's (1 the same).
    pub(super) size: f32,
}

impl Habit {
    /// What a draw of `share` has them do.
    pub(super) fn act(&self, share: f32) -> Act {
        let all: f32 = self.day.iter().map(|(_, often)| often).sum();
        let mut left = share * all;
        for (act, often) in self.day {
            if left < *often {
                return *act;
            }
            left -= often;
        }
        self.usual()
    }

    /// What they do most.
    pub(super) fn usual(&self) -> Act {
        self.day.first().map_or(Act::Stand, |(act, _)| *act)
    }
}

/// Eats all day, lies down to chew.
const GRAZES: &[(Act, f32)] = &[
    (Act::Graze, 6.0),
    (Act::Stand, 2.0),
    (Act::Lie, 1.6),
    (Act::Groom, 0.7),
];
/// Pecks here and there.
const PECKS: &[(Act, f32)] = &[
    (Act::Graze, 6.0),
    (Act::Stand, 2.0),
    (Act::Groom, 1.5),
    (Act::Sit, 1.0),
];
/// Sits and looks, sleeps by day, goes round its ground.
const PROWLS: &[(Act, f32)] = &[
    (Act::Stand, 2.5),
    (Act::Sit, 3.0),
    (Act::Lie, 2.5),
    (Act::Groom, 1.0),
    (Act::Graze, 0.8),
];
/// Stands and waits, on one leg or two.
const WAITS: &[(Act, f32)] = &[
    (Act::Stand, 5.0),
    (Act::Groom, 2.0),
    (Act::Graze, 1.5),
    (Act::Sit, 1.5),
];
/// Does nothing, and that slowly.
const BASKS: &[(Act, f32)] = &[(Act::Stand, 4.0), (Act::Lie, 3.0), (Act::Graze, 1.5)];
/// What goes on six legs or eight.
const CRAWLS: &[(Act, f32)] = &[(Act::Stand, 5.0), (Act::Groom, 2.0)];
/// What people do who neither sit nor talk.
const STROLLS: &[(Act, f32)] = &[(Act::Stand, 1.0)];

/// The people of a world.
const PEOPLE: Habit = Habit {
    pace: 1.25,
    run: 3.6,
    wary: 0.0,
    greets: false,
    gentle: false,
    grain: false,
    together: false,
    spread: 0.0,
    step: 0.0,
    stay: 34.0,
    stays: 1,
    paths: true,
    homely: true,
    nightly: false,
    talks: 0.55,
    sits: 0.5,
    swims: false,
    flies: None,
    day: STROLLS,
    size: 1.0,
};

/// An animal, before anything is said of its kind.
const ANIMAL: Habit = Habit {
    pace: 0.8,
    run: 4.0,
    wary: 5.0,
    greets: false,
    gentle: false,
    grain: false,
    together: true,
    spread: 3.0,
    step: 1.0,
    stay: 16.0,
    stays: 7,
    paths: false,
    homely: false,
    nightly: false,
    talks: 0.0,
    sits: 0.0,
    swims: false,
    flies: None,
    day: GRAZES,
    size: 1.0,
};

/// Flies at `speed`, `high` over its home in rounds `wide`.
const fn flies(speed: f32, high: f32, wide: f32, style: Style) -> Option<Flies> {
    Some(Flies {
        speed,
        high,
        wide,
        style,
    })
}

/// How those called `who` in a record live; nothing where there are none.
pub(super) fn habit_of(who: &str) -> Option<Habit> {
    if who == crate::pds::life::PEOPLE {
        return Some(PEOPLE);
    }
    species::named(who).map(of_species)
}

fn of_species(species: &Species) -> Habit {
    use Family::*;
    let size = tall_in_truth(species) / species.tall;
    let tall = species.tall * size;
    // The longer the leg, the longer the step: by its square root, as a pendulum's.
    let pace = 0.8 * tall.sqrt();
    let base = Habit {
        pace: pace.max(0.22),
        run: (4.2 * pace).min(9.0),
        spread: 1.6 + 2.4 * tall,
        step: 0.5 + 0.6 * tall,
        size,
        gentle: matches!(
            species.family,
            Horses | Cattle | Pigs | Camels | Elephants | Tortoises
        ) || matches!(species.name, "retriever" | "corgi" | "house cat"),
        grain: super::deeds::eats_grain(species.family),
        ..ANIMAL
    };
    // One by one, each on ground of its own.
    let alone = Habit {
        together: false,
        day: PROWLS,
        stay: 24.0,
        stays: 4,
        ..base
    };
    let bird = Habit {
        day: PECKS,
        stay: 9.0,
        stays: 10,
        step: 0.4 + 0.6 * tall,
        spread: 1.2 + 1.6 * tall,
        ..base
    };
    // Slow, and afraid of nothing.
    let slow = Habit {
        pace: 0.4 * tall.sqrt(),
        run: 0.9 * tall.sqrt(),
        wary: 0.0,
        together: false,
        day: BASKS,
        stay: 40.0,
        stays: 3,
        ..base
    };
    let great = Habit { wary: 0.0, ..base };
    match species.family {
        Dogs if matches!(species.name, "retriever" | "corgi") => Habit {
            wary: 0.0,
            greets: true,
            ..alone
        },
        Dogs => Habit {
            wary: 9.0,
            together: species.name == "wolf",
            ..alone
        },
        Cats if species.name == "house cat" => Habit { wary: 2.4, ..alone },
        // They need not.
        Cats | Bears => Habit { wary: 0.0, ..alone },
        Horses => Habit { wary: 3.0, ..base },
        Deer => Habit { wary: 14.0, ..base },
        Cattle if tall < 0.95 => Habit { wary: 5.0, ..base },
        Cattle => Habit { wary: 2.5, ..base },
        Pigs => Habit { wary: 4.0, ..base },
        Raptors | Owls => Habit {
            together: false,
            wary: 9.0,
            day: WAITS,
            stay: 26.0,
            stays: 3,
            nightly: species.family == Owls,
            flies: if species.family == Owls {
                flies(6.5, 8.0, 12.0, Style::Beats)
            } else {
                flies(8.5, 15.0, 17.0, Style::Soars)
            },
            ..bird
        },
        Waterfowl => Habit {
            wary: 3.0,
            swims: true,
            flies: flies(8.0, 7.0, 14.0, Style::Beats),
            ..bird
        },
        Waders => Habit {
            wary: 9.0,
            day: WAITS,
            stay: 22.0,
            flies: flies(7.0, 8.0, 15.0, Style::Beats),
            ..bird
        },
        Penguins => Habit {
            wary: 2.0,
            day: WAITS,
            ..bird
        },
        Crows => Habit {
            wary: 6.0,
            flies: flies(6.5, 8.0, 11.0, Style::Beats),
            ..bird
        },
        Songbirds => Habit {
            wary: 5.0,
            flies: flies(5.5, 5.5, 8.0, Style::Beats),
            ..bird
        },
        Parrots => Habit {
            wary: 4.0,
            flies: flies(6.0, 6.5, 9.0, Style::Beats),
            ..bird
        },
        Fowl => Habit { wary: 2.4, ..bird },
        Bats | Gliders => Habit {
            nightly: true,
            flies: (species.family == Bats)
                .then_some(flies(5.5, 5.0, 7.0, Style::Beats))
                .flatten(),
            wary: 5.0,
            day: WAITS,
            ..bird
        },
        Lizards | Salamanders => Habit {
            wary: 2.5,
            run: 2.4,
            ..slow
        },
        Crocodiles | Tortoises => slow,
        Dragons if tall < 0.6 => Habit { wary: 3.0, ..alone },
        Dragons => Habit {
            wary: 0.0,
            flies: flies(8.0, 13.0, 20.0, Style::Soars),
            ..alone
        },
        Hares => Habit {
            wary: 8.0,
            run: 6.0,
            ..base
        },
        Rodents | Martens | Raccoons | Hedgehogs => Habit {
            wary: 6.0,
            run: 3.6,
            stay: 14.0,
            stays: 6,
            ..alone
        },
        Elephants | Rhinoceroses | Hippopotamuses | Giraffes | Horned | Armoured | LongNecks
        | Duckbills => great,
        Camels => Habit { wary: 2.0, ..base },
        Hunters => Habit {
            wary: 0.0,
            together: tall < 1.0,
            day: WAITS,
            ..alone
        },
        FlyingReptiles => Habit {
            wary: 8.0,
            flies: flies(9.0, 14.0, 18.0, Style::Soars),
            day: WAITS,
            ..bird
        },
        Bees | Butterflies | Dragonflies => Habit {
            day: CRAWLS,
            wary: 1.5,
            run: 1.2,
            stay: 6.0,
            stays: 2,
            flies: match species.family {
                Butterflies => flies(1.5, 1.3, 2.5, Style::Flutters),
                Bees => flies(2.2, 1.1, 2.5, Style::Flutters),
                _ => flies(3.4, 1.5, 4.0, Style::Flutters),
            },
            ..alone
        },
        Beetles | Mantises | Grasshoppers | Spiders | Scorpions => Habit {
            day: CRAWLS,
            wary: 1.5,
            run: 1.2,
            stay: 18.0,
            stays: 5,
            ..alone
        },
    }
}

/// How tall one of `who` is as the engine makes them (m): at the withers, or to the
/// crown of somebody who walks upright.
pub(super) fn height_of(who: &str) -> f32 {
    species::named(who).map_or(1.75, |species| species.tall)
}

/// How tall one is at the withers out there (m), where the engine has it another
/// size. The smallest are kept large enough to be met.
fn tall_in_truth(species: &Species) -> f32 {
    match species.name {
        "elephant" => 3.0,
        "mammoth" => 3.1,
        "giraffe" => 3.0,
        "rhinoceros" => 1.65,
        "hippopotamus" => 1.45,
        "camel" => 1.85,
        "moose" => 1.95,
        "bison" => 1.7,
        "dragon" | "frost dragon" => 2.4,
        "wood dragon" | "eastern dragon" | "hydra" => 2.0,
        "triceratops" => 2.6,
        "stegosaurus" => 2.5,
        "ankylosaurus" => 1.6,
        "brachiosaurus" => 5.0,
        "tyrannosaurus" => 3.4,
        "carnotaurus" => 2.6,
        "spinosaurus" => 3.2,
        "parasaurolophus" => 2.6,
        "pachycephalosaurus" => 1.4,
        "pteranodon" => 1.5,
        "velociraptor" => 0.6,
        "golden eagle" | "white-headed eagle" => 0.75,
        "falcon" => 0.42,
        "barn owl" => 0.36,
        "snowy owl" => 0.52,
        "eagle owl" => 0.6,
        "raven" => 0.42,
        "magpie" => 0.32,
        "sun crow" => 0.6,
        "songbird" => 0.17,
        "macaw" => 0.5,
        "cockatoo" => 0.4,
        "parrot" => 0.3,
        "duck" => 0.4,
        "goose" => 0.68,
        "hen" => 0.4,
        "rooster" => 0.55,
        "peacock" => 0.9,
        "penguin" => 0.75,
        "fruit bat" => 0.26,
        "mouse-eared bat" => 0.16,
        "sugar glider" => 0.18,
        "iguana" => 0.24,
        "gecko" => 0.13,
        "tortoise" => 0.42,
        "salamander" | "axolotl" => 0.13,
        "rabbit" => 0.22,
        "hare" => 0.32,
        "squirrel" => 0.2,
        "mouse" => 0.11,
        "hedgehog" => 0.16,
        "marten" | "otter" => 0.24,
        "weasel" => 0.16,
        _ if species.family.is_shelled() => 0.2 * species.tall,
        _ => species.tall,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind the engine has lives somehow, and no name it has not.
    #[test]
    fn every_kind_has_a_life() {
        for species in species::ALL.iter() {
            let habit = habit_of(species.name).expect(species.name);
            assert!(
                habit.run > habit.pace && habit.pace > 0.0 && habit.stays > 0,
                "{}: {habit:?}",
                species.name
            );
            let tall = species.tall * habit.size;
            assert!((0.08..5.1).contains(&tall), "{}: {tall} m", species.name);
            for k in 0..=20 {
                let _ = habit.act(k as f32 / 20.0);
            }
        }
        assert!(habit_of("people").is_some());
        assert!(habit_of("snark").is_none());
    }
}
