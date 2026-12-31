//! Those who live in a world, ready to be set down (#2160): herds, single animals and
//! people, each a piece of [`Inhabitants`](GeneratorKind::Inhabitants) with nothing
//! else to it, and the two places to sit and to lie that make a seat of anything.
//!
//! Set down twice, a herd is two herds: the game tells one from the next by where it
//! comes in the record. Who they are, how many, how far they go and how shy they are
//! is changed in the World Editor.

use crate::pds::Generator;
use crate::pds::generator::GeneratorKind;
use crate::pds::life::{InhabitantsParams, PEOPLE as PERSONS, SeatParams};
use crate::pds::types::{Fp, Fp3};
use crate::{CatalogueEntry, Footprint, StructureRole};

/// One entry of those who live somewhere.
pub struct Dwellers {
    slug: &'static str,
    name: &'static str,
    description: &'static str,
    /// The engine's name of the animal, or people's.
    who: &'static str,
    count: u32,
    /// How far from here they go (m).
    roam: f32,
    /// How many times as large as their kind.
    scale: f32,
    /// What their coats, or their faces and clothes, are drawn from.
    seed: u64,
}

impl Dwellers {
    /// The engine's name of the animal it is a herd of, or people's.
    pub fn who(&self) -> &'static str {
        self.who
    }
}

impl CatalogueEntry for Dwellers {
    fn slug(&self) -> &'static str {
        self.slug
    }
    fn name(&self) -> &'static str {
        self.name
    }
    fn description(&self) -> &'static str {
        self.description
    }
    fn role(&self) -> StructureRole {
        StructureRole::Dweller
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, _local_did: &str) -> Generator {
        let mut params = InhabitantsParams::of(self.who, self.count, self.seed);
        params.roam = Fp(self.roam);
        let mut piece = Generator::from_kind(GeneratorKind::Inhabitants(params));
        piece.transform.scale = Fp3([self.scale; 3]);
        piece
    }
}

pub const PEOPLE: Dwellers = Dwellers {
    slug: "life_people",
    name: "People",
    description: "Five people who live here: they stroll about, stop to talk, and sit down where there \
         is a bench. By night most of them go home. The World Editor sets how many, and what \
         they wear.",
    who: PERSONS,
    count: 5,
    roam: 30.0,
    scale: 1.0,
    seed: 1,
};
pub const COWS: Dwellers = Dwellers {
    slug: "life_cows",
    name: "Cows",
    description: "A small herd that grazes and lies down to chew. They follow each other from one good \
         spot to the next.",
    who: "cow",
    count: 4,
    roam: 18.0,
    scale: 1.0,
    seed: 1,
};
pub const SHEEP: Dwellers = Dwellers {
    slug: "life_sheep",
    name: "Sheep",
    description: "Six sheep, a lamb among them, who keep together as they graze.",
    who: "sheep",
    count: 6,
    roam: 18.0,
    scale: 1.0,
    seed: 1,
};
pub const GOATS: Dwellers = Dwellers {
    slug: "life_goats",
    name: "Goats",
    description: "Four goats that graze and go on, and look up at whoever comes near.",
    who: "goat",
    count: 4,
    roam: 18.0,
    scale: 1.0,
    seed: 1,
};
pub const PIGS: Dwellers = Dwellers {
    slug: "life_pigs",
    name: "Pigs",
    description: "Three pigs with their noses to the ground.",
    who: "pig",
    count: 3,
    roam: 12.0,
    scale: 1.0,
    seed: 1,
};
pub const HORSES: Dwellers = Dwellers {
    slug: "life_horses",
    name: "Horses",
    description: "Three horses at grass, a foal with them where there are more. They let one come \
         close.",
    who: "horse",
    count: 3,
    roam: 22.0,
    scale: 1.0,
    seed: 1,
};
pub const DONKEY: Dwellers = Dwellers {
    slug: "life_donkey",
    name: "Donkey",
    description: "One donkey, in no hurry.",
    who: "donkey",
    count: 1,
    roam: 14.0,
    scale: 1.0,
    seed: 1,
};
pub const HENS: Dwellers = Dwellers {
    slug: "life_hens",
    name: "Hens",
    description: "Five hens that scratch and peck about the yard.",
    who: "hen",
    count: 5,
    roam: 9.0,
    scale: 1.0,
    seed: 1,
};
pub const ROOSTER: Dwellers = Dwellers {
    slug: "life_rooster",
    name: "Rooster",
    description: "One rooster, for the hens and for himself.",
    who: "rooster",
    count: 1,
    roam: 9.0,
    scale: 1.0,
    seed: 1,
};
pub const GEESE: Dwellers = Dwellers {
    slug: "life_geese",
    name: "Geese",
    description: "Five geese that walk in company, and swim where there is water.",
    who: "goose",
    count: 5,
    roam: 14.0,
    scale: 1.0,
    seed: 1,
};
pub const PEACOCKS: Dwellers = Dwellers {
    slug: "life_peacocks",
    name: "Peacocks",
    description: "Two peacocks for a garden.",
    who: "peacock",
    count: 2,
    roam: 14.0,
    scale: 1.0,
    seed: 1,
};
pub const DOG: Dwellers = Dwellers {
    slug: "life_dog",
    name: "Dog",
    description: "A dog that has the run of the place and comes to meet whoever stands still.",
    who: "retriever",
    count: 1,
    roam: 24.0,
    scale: 1.0,
    seed: 1,
};
pub const CORGI: Dwellers = Dwellers {
    slug: "life_corgi",
    name: "Corgi",
    description: "A small dog on short legs, glad of every visitor.",
    who: "corgi",
    count: 1,
    roam: 20.0,
    scale: 1.0,
    seed: 1,
};
pub const CAT: Dwellers = Dwellers {
    slug: "life_cat",
    name: "Cat",
    description: "A cat that sits, washes, sleeps in the sun and lets nobody come too near.",
    who: "house cat",
    count: 1,
    roam: 12.0,
    scale: 1.0,
    seed: 1,
};
pub const DUCKS: Dwellers = Dwellers {
    slug: "life_ducks",
    name: "Ducks",
    description: "Five ducks. Put them on a pond or by the shore: they swim.",
    who: "duck",
    count: 5,
    roam: 14.0,
    scale: 1.0,
    seed: 1,
};
pub const SWANS: Dwellers = Dwellers {
    slug: "life_swans",
    name: "Swans",
    description: "Two swans for a lake.",
    who: "swan",
    count: 2,
    roam: 16.0,
    scale: 1.0,
    seed: 1,
};
pub const FLAMINGOS: Dwellers = Dwellers {
    slug: "life_flamingos",
    name: "Flamingos",
    description: "Six flamingos that stand in the shallows, on one leg or two.",
    who: "flamingo",
    count: 6,
    roam: 14.0,
    scale: 1.0,
    seed: 1,
};
pub const PENGUINS: Dwellers = Dwellers {
    slug: "life_penguins",
    name: "Penguins",
    description: "Eight penguins that stand together and waddle on together.",
    who: "penguin",
    count: 8,
    roam: 14.0,
    scale: 1.0,
    seed: 1,
};
pub const SONGBIRDS: Dwellers = Dwellers {
    slug: "life_songbirds",
    name: "Songbirds",
    description: "Six small birds that hop and peck, and are gone when one walks in among them.",
    who: "songbird",
    count: 6,
    roam: 10.0,
    scale: 1.0,
    seed: 1,
};
pub const RAVENS: Dwellers = Dwellers {
    slug: "life_ravens",
    name: "Ravens",
    description: "Four ravens that seem to be waiting for something.",
    who: "raven",
    count: 4,
    roam: 14.0,
    scale: 1.0,
    seed: 1,
};
pub const PARROTS: Dwellers = Dwellers {
    slug: "life_parrots",
    name: "Parrots",
    description: "Four parrots, each as bright as the next.",
    who: "parrot",
    count: 4,
    roam: 12.0,
    scale: 1.0,
    seed: 3,
};
pub const DEER: Dwellers = Dwellers {
    slug: "life_deer",
    name: "Red deer",
    description: "Five red deer. Walk up to them and they run, and come back when one has gone.",
    who: "red deer",
    count: 5,
    roam: 28.0,
    scale: 1.0,
    seed: 1,
};
pub const RABBITS: Dwellers = Dwellers {
    slug: "life_rabbits",
    name: "Rabbits",
    description: "Five rabbits that nibble and dash.",
    who: "rabbit",
    count: 5,
    roam: 16.0,
    scale: 1.0,
    seed: 2,
};
pub const SQUIRRELS: Dwellers = Dwellers {
    slug: "life_squirrels",
    name: "Squirrels",
    description: "Three squirrels for the foot of a tree.",
    who: "squirrel",
    count: 3,
    roam: 14.0,
    scale: 1.0,
    seed: 1,
};
pub const FOX: Dwellers = Dwellers {
    slug: "life_fox",
    name: "Fox",
    description: "One fox on its own business.",
    who: "fox",
    count: 1,
    roam: 30.0,
    scale: 1.0,
    seed: 5,
};
pub const WOLVES: Dwellers = Dwellers {
    slug: "life_wolves",
    name: "Wolves",
    description: "Four wolves that go together and keep their distance.",
    who: "wolf",
    count: 4,
    roam: 34.0,
    scale: 1.0,
    seed: 1,
};
pub const BEAR: Dwellers = Dwellers {
    slug: "life_bear",
    name: "Brown bear",
    description: "One bear, who minds nobody.",
    who: "brown bear",
    count: 1,
    roam: 26.0,
    scale: 1.0,
    seed: 2,
};
pub const ELEPHANTS: Dwellers = Dwellers {
    slug: "life_elephants",
    name: "Elephants",
    description: "Three elephants as tall as elephants are. They want room.",
    who: "elephant",
    count: 3,
    roam: 30.0,
    scale: 1.0,
    seed: 1,
};
pub const ZEBRAS: Dwellers = Dwellers {
    slug: "life_zebras",
    name: "Zebras",
    description: "Six zebras at grass.",
    who: "zebra",
    count: 6,
    roam: 28.0,
    scale: 1.0,
    seed: 1,
};
pub const GIRAFFES: Dwellers = Dwellers {
    slug: "life_giraffes",
    name: "Giraffes",
    description: "Three giraffes that look over the roofs.",
    who: "giraffe",
    count: 3,
    roam: 30.0,
    scale: 1.0,
    seed: 1,
};
pub const CAMELS: Dwellers = Dwellers {
    slug: "life_camels",
    name: "Camels",
    description: "Three camels for a dry place.",
    who: "camel",
    count: 3,
    roam: 24.0,
    scale: 1.0,
    seed: 1,
};
pub const UNICORNS: Dwellers = Dwellers {
    slug: "life_unicorns",
    name: "Unicorns",
    description: "Three unicorns, at grass like any horse.",
    who: "unicorn",
    count: 3,
    roam: 24.0,
    scale: 1.0,
    seed: 1,
};
pub const BUTTERFLIES: Dwellers = Dwellers {
    slug: "life_butterflies",
    name: "Butterflies",
    description: "Five butterflies, larger than life, that crawl among the flowers.",
    who: "butterfly",
    count: 5,
    roam: 10.0,
    scale: 2.0,
    seed: 1,
};
pub const DRAGON: Dwellers = Dwellers {
    slug: "life_dragon",
    name: "Dragon",
    description: "One dragon, at home here and at peace with everybody.",
    who: "dragon",
    count: 1,
    roam: 24.0,
    scale: 1.0,
    seed: 1,
};
pub const TRICERATOPS: Dwellers = Dwellers {
    slug: "life_triceratops",
    name: "Triceratops",
    description: "Three of them, grazing as if nothing had happened.",
    who: "triceratops",
    count: 3,
    roam: 28.0,
    scale: 1.0,
    seed: 1,
};
pub const BRACHIOSAURS: Dwellers = Dwellers {
    slug: "life_brachiosaurs",
    name: "Brachiosaurs",
    description: "Two brachiosaurs, higher than a house.",
    who: "brachiosaurus",
    count: 2,
    roam: 34.0,
    scale: 1.0,
    seed: 1,
};
pub const TYRANNOSAUR: Dwellers = Dwellers {
    slug: "life_tyrannosaur",
    name: "Tyrannosaur",
    description: "One tyrannosaur. It has eaten.",
    who: "tyrannosaurus",
    count: 1,
    roam: 34.0,
    scale: 1.0,
    seed: 1,
};

/// All of them, in the order they are shown.
pub const ALL: &[Dwellers] = &[
    PEOPLE,
    COWS,
    SHEEP,
    GOATS,
    PIGS,
    HORSES,
    DONKEY,
    HENS,
    ROOSTER,
    GEESE,
    PEACOCKS,
    DOG,
    CORGI,
    CAT,
    DUCKS,
    SWANS,
    FLAMINGOS,
    PENGUINS,
    SONGBIRDS,
    RAVENS,
    PARROTS,
    DEER,
    RABBITS,
    SQUIRRELS,
    FOX,
    WOLVES,
    BEAR,
    ELEPHANTS,
    ZEBRAS,
    GIRAFFES,
    CAMELS,
    UNICORNS,
    BUTTERFLIES,
    DRAGON,
    TRICERATOPS,
    BRACHIOSAURS,
    TYRANNOSAUR,
];

/// A place to sit, to be put on anything.
pub struct Seat;

impl CatalogueEntry for Seat {
    fn slug(&self) -> &'static str {
        "life_seat"
    }
    fn name(&self) -> &'static str {
        "Place to sit"
    }
    fn description(&self) -> &'static str {
        "Makes a seat of whatever it is put on: a wall, a crate, a stone. It draws nothing; one \
         sits where it is and looks the way it faces. The benches of the Catalogue have their own."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        Generator::from_kind(GeneratorKind::Seat(SeatParams::sit(1)))
    }
}

/// A place to lie down.
pub struct Bed;

impl CatalogueEntry for Bed {
    fn slug(&self) -> &'static str {
        "life_bed"
    }
    fn name(&self) -> &'static str {
        "Place to lie"
    }
    fn description(&self) -> &'static str {
        "Makes a bed of whatever it is put on: a plank, a hammock, a raft. It draws nothing; the \
         head comes to lie at its back."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        Generator::from_kind(GeneratorKind::Seat(SeatParams::lie()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each is somebody the avatar engine knows, and comes out as it was put in.
    #[test]
    fn everybody_on_the_shelf_is_somebody() {
        for own in ALL {
            let mut piece = own.build("");
            assert!(
                own.who == PERSONS
                    || crate::pds::avatar::dwellers::animal(own.who, 1, 0.0).is_some(),
                "{}",
                own.slug
            );
            let before = piece.clone();
            crate::pds::sanitize_generator(&mut piece);
            assert_eq!(piece, before, "{}", own.slug);
        }
    }

    /// Whoever sells benches says where one sits on them, at a height one can.
    #[test]
    fn every_seat_of_the_catalogue_is_as_high_as_a_seat() {
        use bevy::math::{Affine3A, Vec3};
        fn walk(piece: &Generator, at: Affine3A, seats: &mut Vec<f32>) {
            let own = &piece.transform;
            let at = at
                * Affine3A::from_scale_rotation_translation(
                    Vec3::from_array(own.scale.0),
                    bevy::math::Quat::from_array(own.rotation.0),
                    Vec3::from_array(own.translation.0),
                );
            if matches!(piece.kind, GeneratorKind::Seat(_)) {
                seats.push(at.translation.y);
            }
            for child in &piece.children {
                walk(child, at, seats);
            }
        }
        let mut sat = 0;
        for entry in crate::ENTRIES {
            let mut seats = Vec::new();
            walk(
                &entry.build("did:plc:seats"),
                Affine3A::IDENTITY,
                &mut seats,
            );
            if entry.slug() == "life_seat" || entry.slug() == "life_bed" {
                continue;
            }
            sat += usize::from(!seats.is_empty());
            for height in seats {
                assert!((0.2..1.6).contains(&height), "{}: {height} m", entry.slug());
            }
        }
        assert!(sat >= 10, "{sat} pieces to sit on");
    }
}
