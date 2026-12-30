//! Avatars in the Catalogue (#1840, epic #1837): ready-made avatars of
//! every kind, which a person can wear at once or copy to their Inventory.
//!
//! An entry is a **recipe**, not a stored record. The seeded builders
//! already draw every kind of avatar from a seed
//! ([`crate::vehicles::avatar_for_seed`]), and
//! [`AvatarPins::find_seed`] hunts the first seed at or after a start that
//! draws a pinned family, craft type, style, ornateness and wear. So an entry is a slug,
//! a name, a one-line description, its pins and a fixed start seed, and
//! building it is that hunt and then that builder - nothing here draws a
//! body of its own, and no body is built differently for being in the
//! Catalogue.
//!
//! Built on demand - when the entry is selected, worn or copied - and
//! cached for the life of the process in the entry itself
//! ([`AvatarEntry::record`]), never per frame. The cache is a pure function
//! of the entry, so it holds nothing a test or a later call could disagree
//! with.
//!
//! **Coverage.** Every [`CraftType`] is its own entry, named for its type.
//! A person and an animal are rigged engine bodies, and the
//! seeded builder hands them to the engine's own roll
//! (`engine_default_for_seed`, `engine_animal_for_seed`): the style, ornateness and wear axes feed only
//! the vehicle builders, so pinning them would choose nothing a person can
//! see. What the engine roll varies is a person's frame (masculine to
//! feminine), age and build. So a person's entry carries a [`Look`], the part
//! of the roll its name promises, and its start seed is one whose roll shows it.
//!
//! **An animal is not hunted for** (#2128, #2131): every species is an entry,
//! whether it goes on four legs or flies, and its recipe says which it is,
//! whatever the number would draw.
//!
//! **Seeds may draw differently in a later version** - cross-version
//! determinism is not a constraint on the seeded builders. The test
//! `every_entry_builds_the_avatar_it_is_named_for` is what catches an entry
//! that drifted: each must find its seed inside [`HUNT_BUDGET`] and build
//! the family, craft type and look it is named for.

use std::sync::OnceLock;

use symbios_avatar::animal::species::{self, Species};

use crate::pds::AvatarRecord;
use crate::pds::avatar::EngineAvatarRecord;
use crate::pds::inventory::AvatarItem;
use crate::seeded::avatar::Breed;
use crate::seeded::{
    AirplaneType, AirshipType, AvatarKind, AvatarPins, AvatarRecipe, BoatType, ChassisFamily,
    CraftType, HelicopterType, SkiffType,
};

/// How many trials past its start an entry's hunt may take. The pinned
/// re-roll's own cap is two million trials, a safety net; an entry is
/// built on the UI thread the moment it is selected, so its start is
/// chosen to land at once, and this is the bound the drift test holds it
/// to.
pub const HUNT_BUDGET: u64 = 4_096;

/// The part of the engine's roll a rigged entry's name promises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// A vehicle: its craft type is pinned, and that is its whole name.
    Craft,
    /// A person of this frame, age and build.
    Person {
        frame: Frame,
        age: Age,
        build: Build,
    },
    /// An animal of this species.
    Animal(&'static str),
}

/// Where a person's body sits on the engine's masculine-feminine axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    Feminine,
    Masculine,
}

/// A person's age, as a band of the engine's whole years.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    /// Thirty or under.
    Young,
    /// Fifty-five or over.
    Older,
    /// Any age.
    Any,
}

/// A person's build, read off the engine's mass axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// Mass well above the middle.
    Heavy,
    /// Mass well below the middle.
    Slight,
    /// Any build.
    Any,
}

/// Femininity past which a frame reads as one or the other.
const FRAME_SPLIT: f32 = 0.25;
/// The young band's top, in years.
const YOUNG_MAX: u32 = 30;
/// The older band's floor, in years.
const OLDER_MIN: u32 = 55;
/// Mass past which a build reads as heavy or slight.
const BUILD_SPLIT: f32 = 0.4;

impl Look {
    /// Whether the engine body `body` shows this look. A vehicle's look is
    /// its craft type, which the hunt itself holds, so it has nothing to
    /// ask of a body.
    pub fn holds(&self, body: Option<&EngineAvatarRecord>) -> bool {
        match *self {
            Self::Craft => body.is_none(),
            Self::Person { frame, age, build } => {
                let Some(body) = body else {
                    return false;
                };
                if !matches!(body.archetype, symbios_avatar::Archetype::Humanoid(_)) {
                    return false;
                }
                let c = &body.composites;
                let frame_ok = match frame {
                    Frame::Feminine => c.femininity > FRAME_SPLIT,
                    Frame::Masculine => c.femininity < -FRAME_SPLIT,
                };
                let age_ok = match age {
                    Age::Young => c.age <= YOUNG_MAX,
                    Age::Older => c.age >= OLDER_MIN,
                    Age::Any => true,
                };
                let build_ok = match build {
                    Build::Heavy => c.mass > BUILD_SPLIT,
                    Build::Slight => c.mass < -BUILD_SPLIT,
                    Build::Any => true,
                };
                frame_ok && age_ok && build_ok
            }
            Self::Animal(species) => match body.map(|body| &body.archetype) {
                Some(symbios_avatar::Archetype::Animal(params)) => {
                    params.species == species && params.cross.is_none()
                }
                _ => false,
            },
        }
    }
}

/// One avatar the Catalogue offers.
pub struct AvatarEntry {
    /// Stable identifier, unique across the whole Catalogue - every slug
    /// starts `avatar_`, which no item's does.
    pub slug: &'static str,
    /// The name the Catalogue lists it under.
    pub name: &'static str,
    /// What it is, in one line.
    pub description: &'static str,
    /// What the hunt pins: the family always, the craft type for a vehicle.
    pub pins: AvatarPins,
    /// Where the hunt starts.
    pub start: u64,
    /// What a rigged entry's roll must show.
    pub look: Look,
    /// The built avatar, once something asked for it.
    built: OnceLock<Option<Built>>,
}

/// A built entry: the avatar record the seeded builder drew, and the
/// Inventory item it copies to ([`AvatarItem::from_record`]), kept beside
/// it so a panel that asks every frame whether it can be worn reads the
/// item rather than copying the record again.
pub struct Built {
    /// The seed the hunt found.
    pub seed: u64,
    /// What [`crate::vehicles::avatar_for_recipe`] built from it.
    pub record: AvatarRecord,
    /// The record as an avatar item, or why it cannot be one.
    pub item: Result<AvatarItem, String>,
    /// How many parts a vehicle's tree has; `None` for a rigged body.
    pub parts: Option<usize>,
}

/// The family a craft type belongs to, as a `const fn` so the registry can
/// be a `static` ([`CraftType::family`] is the runtime answer, and the
/// drift test holds the two together).
const fn family_of(craft: CraftType) -> ChassisFamily {
    match craft {
        CraftType::Boat(_) => ChassisFamily::Boat,
        CraftType::Skiff(_) => ChassisFamily::Skiff,
        CraftType::Helicopter(_) => ChassisFamily::Helicopter,
        CraftType::Airplane(_) => ChassisFamily::Airplane,
        CraftType::Airship(_) => ChassisFamily::Airship,
    }
}

const fn pins(chassis: ChassisFamily, craft: Option<CraftType>) -> AvatarPins {
    AvatarPins {
        chassis: Some(chassis),
        style: None,
        ornateness: None,
        wear: None,
        craft,
    }
}

impl AvatarEntry {
    const fn craft(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        craft: CraftType,
        start: u64,
    ) -> Self {
        Self {
            slug,
            name,
            description,
            pins: pins(family_of(craft), Some(craft)),
            start,
            look: Look::Craft,
            built: OnceLock::new(),
        }
    }

    const fn person(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        (frame, age, build): (Frame, Age, Build),
        start: u64,
    ) -> Self {
        Self {
            slug,
            name,
            description,
            pins: pins(ChassisFamily::Humanoid, None),
            start,
            look: Look::Person { frame, age, build },
            built: OnceLock::new(),
        }
    }

    /// `species`, one that goes on four legs, as `seed` rolls one.
    const fn animal(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        species: &'static str,
        seed: u64,
    ) -> Self {
        Self {
            slug,
            name,
            description,
            pins: pins(ChassisFamily::Beast, None),
            start: seed,
            look: Look::Animal(species),
            built: OnceLock::new(),
        }
    }

    /// `species`, one that flies, as `seed` rolls one.
    const fn winged(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        species: &'static str,
        seed: u64,
    ) -> Self {
        let mut own = Self::animal(slug, name, description, species, seed);
        own.pins = pins(ChassisFamily::Winged, None);
        own
    }

    /// `species`, a dinosaur or a flying reptile, as `seed` rolls one.
    const fn dinosaur(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        species: &'static str,
        seed: u64,
    ) -> Self {
        let mut own = Self::animal(slug, name, description, species, seed);
        own.pins = pins(ChassisFamily::Dinosaur, None);
        own
    }

    /// `species`, an insect, a spider or a scorpion, as `seed` rolls one.
    const fn bug(
        slug: &'static str,
        name: &'static str,
        description: &'static str,
        species: &'static str,
        seed: u64,
    ) -> Self {
        let mut own = Self::animal(slug, name, description, species, seed);
        own.pins = pins(ChassisFamily::Bug, None);
        own
    }

    /// The family the entry is pinned to.
    pub fn family(&self) -> ChassisFamily {
        self.pins.chassis.unwrap_or(ChassisFamily::Humanoid)
    }

    /// The craft type a vehicle entry is pinned to.
    pub fn craft_type(&self) -> Option<CraftType> {
        self.pins.craft
    }

    /// Whether the entry is a rigged body - a person or an animal - rather than a vehicle's tree.
    pub fn is_rigged(&self) -> bool {
        self.family().is_rigged()
    }

    /// The species an animal's entry is of.
    pub fn species(&self) -> Option<&'static Species> {
        match self.look {
            Look::Animal(name) => species::named(name),
            _ => None,
        }
    }

    /// What the family is called on a detail row.
    pub fn family_label(&self) -> &'static str {
        family_label(self.family())
    }

    /// The seed the entry builds from: the first at or after its start
    /// that draws its pins, and of a species the start itself.
    pub fn seed(&self) -> Option<u64> {
        match self.look {
            Look::Animal(_) => Some(self.start),
            _ => self.pins.find_seed(self.start),
        }
    }

    /// What the entry builds: its seed's own avatar, or that seed's animal of
    /// its species.
    fn recipe(&self) -> Option<AvatarRecipe> {
        let mut recipe = AvatarRecipe::for_seed(self.seed()?);
        if let Look::Animal(name) = self.look {
            let species = species::named(name)?;
            recipe.kind = AvatarKind::Animal(Breed::pure(species));
        }
        Some(recipe)
    }

    /// The avatar this entry builds, built the first time it is asked for
    /// and kept. `None` only when the hunt fails, which the drift test
    /// forbids.
    pub fn built(&self) -> Option<&Built> {
        self.built
            .get_or_init(|| {
                #[cfg(test)]
                BUILDS.with(|n| n.set(n.get() + 1));
                self.recipe().map(|recipe| {
                    let record = crate::vehicles::avatar_for_recipe(&recipe);
                    let item = AvatarItem::from_record(&record);
                    let parts = record.body.visuals().map(crate::pds::generator::node_count);
                    Built {
                        seed: recipe.seed,
                        record,
                        item,
                        parts,
                    }
                })
            })
            .as_ref()
    }

    /// The avatar record this entry builds - [`Self::built`]'s record.
    pub fn record(&self) -> Option<&AvatarRecord> {
        self.built().map(|built| &built.record)
    }

    /// The visuals tree a vehicle entry is pictured from; `None` for a
    /// rigged body, whose picture is the body itself, built by the game's own
    /// job (#1842). Builds the entry.
    pub fn visuals(&self) -> Option<&crate::pds::Generator> {
        self.record().and_then(|record| record.body.visuals())
    }

    /// Whether the entry has been built in this process - test-only, for
    /// the work count.
    #[cfg(test)]
    pub(crate) fn is_built(&self) -> bool {
        self.built.get().is_some()
    }

    /// Whether a search query finds this entry ([`super::finding`]): by its
    /// name, its family, its craft type, or the word "avatar".
    pub fn matches(&'static self, query: &str) -> bool {
        super::finding::finds(super::Thing::Avatar(self), query)
    }
}

// How many entry builds ran on this thread, for the work count in
// `ui::catalogue`'s tests. Thread-local for the reason `item_preview`'s
// restage count is (#1147, #1189).
#[cfg(test)]
thread_local! {
    static BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Builds counted on this thread since the last call. Test-only.
#[cfg(test)]
pub(crate) fn take_build_count() -> usize {
    BUILDS.with(|n| n.replace(0))
}

/// The Catalogue section the avatars list under.
pub const CATEGORY: &str = "Avatars";

/// What a family is called on an entry's detail row.
pub fn family_label(family: ChassisFamily) -> &'static str {
    match family {
        ChassisFamily::Humanoid => "Person",
        ChassisFamily::Beast => "Animal",
        ChassisFamily::Winged => "Winged",
        ChassisFamily::Dinosaur => "Dinosaur",
        ChassisFamily::Bug => "Insect or spider",
        ChassisFamily::Boat => "Boat",
        ChassisFamily::Skiff => "Land-skiff",
        ChassisFamily::Helicopter => "Helicopter",
        ChassisFamily::Airplane => "Airplane",
        ChassisFamily::Airship => "Airship",
    }
}

/// What a family's group is called in the browse tree.
pub fn family_group(family: ChassisFamily) -> &'static str {
    match family {
        ChassisFamily::Humanoid => "People",
        ChassisFamily::Beast => "Animals",
        ChassisFamily::Winged => "Birds and bats",
        ChassisFamily::Dinosaur => "Dinosaurs",
        ChassisFamily::Bug => "Insects and spiders",
        ChassisFamily::Boat => "Boats",
        ChassisFamily::Skiff => "Land-skiffs",
        ChassisFamily::Helicopter => "Helicopters",
        ChassisFamily::Airplane => "Airplanes",
        ChassisFamily::Airship => "Airships",
    }
}

/// The order the browse tree lists the families in: the rigged bodies
/// first, then the vehicles by medium.
pub const FAMILY_ORDER: [ChassisFamily; 10] = [
    ChassisFamily::Humanoid,
    ChassisFamily::Beast,
    ChassisFamily::Winged,
    ChassisFamily::Dinosaur,
    ChassisFamily::Bug,
    ChassisFamily::Boat,
    ChassisFamily::Skiff,
    ChassisFamily::Helicopter,
    ChassisFamily::Airplane,
    ChassisFamily::Airship,
];

/// Every avatar the Catalogue offers, in browse order.
pub static AVATARS: [AvatarEntry; 163] = [
    // ---- People: the engine's frame, age and build ----
    AvatarEntry::person(
        "avatar_person_young_woman",
        "Young woman",
        "A young woman on foot, with a face, hair and clothes of her own.",
        (Frame::Feminine, Age::Young, Build::Any),
        // The six people's starts were chosen by render from engine
        // generation 13's own (symbios-avatar #571), each the seed itself.
        668,
    ),
    AvatarEntry::person(
        "avatar_person_young_man",
        "Young man",
        "A young man on foot, with a face, hair and clothes of his own.",
        (Frame::Masculine, Age::Young, Build::Any),
        1_783,
    ),
    AvatarEntry::person(
        "avatar_person_older_woman",
        "Older woman",
        "A woman in her later years, on foot.",
        (Frame::Feminine, Age::Older, Build::Any),
        1_094,
    ),
    AvatarEntry::person(
        "avatar_person_older_man",
        "Older man",
        "A man in his later years, on foot.",
        (Frame::Masculine, Age::Older, Build::Any),
        2_425,
    ),
    AvatarEntry::person(
        "avatar_person_heavy_set_woman",
        "Heavy-set woman",
        "A broad, heavy-set woman, on foot.",
        (Frame::Feminine, Age::Any, Build::Heavy),
        192,
    ),
    AvatarEntry::person(
        "avatar_person_slight_man",
        "Slight man",
        "A slight, slender man, on foot.",
        (Frame::Masculine, Age::Any, Build::Slight),
        1_279,
    ),
    // ---- Animals of a species ----
    AvatarEntry::animal(
        "avatar_animal_wolf",
        "Wolf",
        "A wolf, long in the leg, with a thick ruff and a hanging tail.",
        "wolf",
        16,
    ),
    AvatarEntry::animal(
        "avatar_animal_fox",
        "Fox",
        "A fox with a narrow muzzle, tall ears and a brush of a tail.",
        "fox",
        1_003,
    ),
    AvatarEntry::animal(
        "avatar_animal_retriever",
        "Retriever",
        "A retriever, a friendly big house dog with hanging ears.",
        "retriever",
        2_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_corgi",
        "Corgi",
        "A corgi, a small dog on very short legs with very large ears.",
        "corgi",
        3_012,
    ),
    AvatarEntry::animal(
        "avatar_animal_nine_tailed_fox",
        "Nine-tailed fox",
        "A fox out of the old tales, a fan of nine tails behind it.",
        "nine-tailed fox",
        4_005,
    ),
    AvatarEntry::animal(
        "avatar_animal_three_headed_hound",
        "Three-headed hound",
        "The hound that guards the gate below, with three heads that watch.",
        "three-headed hound",
        5_003,
    ),
    AvatarEntry::animal(
        "avatar_animal_house_cat",
        "House cat",
        "A house cat with long whiskers and a tail that says what it thinks.",
        "house cat",
        11_027,
    ),
    AvatarEntry::animal(
        "avatar_animal_lioness",
        "Lioness",
        "A lioness, low and strong, with a tuft at the end of her tail.",
        "lioness",
        6_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_lion",
        "Lion",
        "A lion with a great dark mane.",
        "lion",
        7_002,
    ),
    AvatarEntry::animal(
        "avatar_animal_tiger",
        "Tiger",
        "A tiger, heavy in the shoulder and striped from nose to tail.",
        "tiger",
        8_002,
    ),
    AvatarEntry::animal(
        "avatar_animal_leopard",
        "Leopard",
        "A leopard in rosettes, long in the back and light on its feet.",
        "leopard",
        9_002,
    ),
    AvatarEntry::animal(
        "avatar_animal_snow_leopard",
        "Snow leopard",
        "A snow leopard, thick in the fur, with the longest tail of all cats.",
        "snow leopard",
        10_005,
    ),
    AvatarEntry::animal(
        "avatar_animal_brown_bear",
        "Brown bear",
        "A brown bear with a hump over the shoulders and a broad face.",
        "brown bear",
        12_007,
    ),
    AvatarEntry::animal(
        "avatar_animal_polar_bear",
        "Polar bear",
        "A polar bear, white, long in the neck and large in the paw.",
        "polar bear",
        13_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_black_bear",
        "Black bear",
        "A black bear with a pale muzzle and round ears.",
        "black bear",
        14_002,
    ),
    AvatarEntry::animal(
        "avatar_animal_panda",
        "Panda",
        "A panda, round and slow, with a dark patch around each eye.",
        "panda",
        15_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_horse",
        "Horse",
        "A riding horse with a long mane and a flowing tail.",
        "horse",
        16_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_pony",
        "Pony",
        "A pony, short in the leg and thick in the mane.",
        "pony",
        17_031,
    ),
    AvatarEntry::animal(
        "avatar_animal_donkey",
        "Donkey",
        "A donkey with very long ears and a pale nose.",
        "donkey",
        18_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_zebra",
        "Zebra",
        "A zebra with a standing mane, striped all over.",
        "zebra",
        19_006,
    ),
    AvatarEntry::animal(
        "avatar_animal_red_deer",
        "Red deer",
        "A stag of the red deer under wide antlers.",
        "red deer",
        20_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_fallow_deer",
        "Fallow deer",
        "A fallow deer, small and spotted, with antlers like open hands.",
        "fallow deer",
        21_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_reindeer",
        "Reindeer",
        "A reindeer in winter fur with tall antlers.",
        "reindeer",
        22_002,
    ),
    AvatarEntry::animal(
        "avatar_animal_cow",
        "Cow",
        "A cow in black and white with short horns.",
        "cow",
        23_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_highland_cow",
        "Highland cow",
        "A shaggy cow of the hills with wide horns and hair over its eyes.",
        "highland cow",
        24_002,
    ),
    AvatarEntry::animal(
        "avatar_animal_goat",
        "Goat",
        "A goat with swept horns, at home on any slope.",
        "goat",
        25_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_sheep",
        "Sheep",
        "A sheep in thick wool on thin legs.",
        "sheep",
        26_002,
    ),
    AvatarEntry::animal(
        "avatar_animal_wild_boar",
        "Wild boar",
        "A wild boar with a high back and a coat of bristles.",
        "wild boar",
        27_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_pig",
        "Pig",
        "A round pink pig with ears that fall forward.",
        "pig",
        28_003,
    ),
    AvatarEntry::animal(
        "avatar_animal_unicorn",
        "Unicorn",
        "A unicorn, white, with one long horn.",
        "unicorn",
        29_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_pegasus",
        "Pegasus",
        "A horse out of the old tales, with the wings of a bird.",
        "pegasus",
        30_001,
    ),
    AvatarEntry::animal(
        "avatar_animal_griffin",
        "Griffin",
        "A griffin, before an eagle, behind a lion.",
        "griffin",
        31_005,
    ),
    AvatarEntry::animal(
        "avatar_animal_hippogriff",
        "Hippogriff",
        "A hippogriff, before an eagle, behind a horse.",
        "hippogriff",
        32_005,
    ),
    // ---- What flies: birds, bats and the sugar glider ----
    AvatarEntry::winged(
        "avatar_animal_golden_eagle",
        "Golden eagle",
        "A golden eagle, brown, with a hooked beak and feathered legs.",
        "golden eagle",
        474,
    ),
    AvatarEntry::winged(
        "avatar_animal_white_headed_eagle",
        "White-headed eagle",
        "A great sea eagle with a white head and a yellow beak.",
        "white-headed eagle",
        598,
    ),
    AvatarEntry::winged(
        "avatar_animal_falcon",
        "Falcon",
        "A falcon, small and swift, with a dark moustache.",
        "falcon",
        511,
    ),
    AvatarEntry::winged(
        "avatar_animal_barn_owl",
        "Barn owl",
        "A barn owl with a white face in the shape of a heart.",
        "barn owl",
        397,
    ),
    AvatarEntry::winged(
        "avatar_animal_snowy_owl",
        "Snowy owl",
        "A snowy owl, white and thick in the feather.",
        "snowy owl",
        369,
    ),
    AvatarEntry::winged(
        "avatar_animal_eagle_owl",
        "Eagle owl",
        "A big owl with ears of feathers and orange eyes.",
        "eagle owl",
        405,
    ),
    AvatarEntry::winged(
        "avatar_animal_raven",
        "Raven",
        "A raven, black all over, with a heavy beak and a shaggy throat.",
        "raven",
        185,
    ),
    AvatarEntry::winged(
        "avatar_animal_magpie",
        "Magpie",
        "A magpie in black and white with a long green-black tail.",
        "magpie",
        579,
    ),
    AvatarEntry::winged(
        "avatar_animal_songbird",
        "Songbird",
        "A small round bird that hops: a robin, a sparrow or a blue tit.",
        "songbird",
        459,
    ),
    AvatarEntry::winged(
        "avatar_animal_macaw",
        "Macaw",
        "A macaw in loud colours with a very long tail.",
        "macaw",
        6,
    ),
    AvatarEntry::winged(
        "avatar_animal_cockatoo",
        "Cockatoo",
        "A white cockatoo with a yellow crest.",
        "cockatoo",
        499,
    ),
    AvatarEntry::winged(
        "avatar_animal_parrot",
        "Parrot",
        "A green parrot with a strong beak.",
        "parrot",
        328,
    ),
    AvatarEntry::winged(
        "avatar_animal_duck",
        "Duck",
        "A duck, low on the legs, with a broad beak.",
        "duck",
        457,
    ),
    AvatarEntry::winged(
        "avatar_animal_goose",
        "Goose",
        "A goose with a long neck and an opinion.",
        "goose",
        492,
    ),
    AvatarEntry::winged(
        "avatar_animal_swan",
        "Swan",
        "A swan with a neck like a question mark.",
        "swan",
        372,
    ),
    AvatarEntry::winged(
        "avatar_animal_hen",
        "Hen",
        "A hen, round and busy, with a small red comb.",
        "hen",
        593,
    ),
    AvatarEntry::winged(
        "avatar_animal_rooster",
        "Rooster",
        "A rooster with a tall comb and a fountain of a tail.",
        "rooster",
        49,
    ),
    AvatarEntry::winged(
        "avatar_animal_peacock",
        "Peacock",
        "A peacock that spreads a wheel of eyes behind it.",
        "peacock",
        374,
    ),
    AvatarEntry::winged(
        "avatar_animal_flamingo",
        "Flamingo",
        "A flamingo, pink, on legs like stilts.",
        "flamingo",
        79,
    ),
    AvatarEntry::winged(
        "avatar_animal_heron",
        "Heron",
        "A grey heron that stands very still.",
        "heron",
        336,
    ),
    AvatarEntry::winged(
        "avatar_animal_crane",
        "Crane",
        "A crane, white, with black in the wings and red on the crown.",
        "crane",
        501,
    ),
    AvatarEntry::winged(
        "avatar_animal_penguin",
        "Penguin",
        "A penguin, upright, in black and white.",
        "penguin",
        585,
    ),
    AvatarEntry::winged(
        "avatar_animal_phoenix",
        "Phoenix",
        "A phoenix, a bird of fire with trailing plumes.",
        "phoenix",
        371,
    ),
    AvatarEntry::winged(
        "avatar_animal_thunderbird",
        "Thunderbird",
        "A thunderbird out of the old tales, dark as its weather.",
        "thunderbird",
        181,
    ),
    AvatarEntry::winged(
        "avatar_animal_sun_crow",
        "Sun crow",
        "A crow of the sun, black, on three legs.",
        "sun crow",
        504,
    ),
    AvatarEntry::winged(
        "avatar_animal_fruit_bat",
        "Fruit bat",
        "A fruit bat with the face of a fox, on all fours and on the wing.",
        "fruit bat",
        527,
    ),
    AvatarEntry::winged(
        "avatar_animal_mouse_eared_bat",
        "Mouse-eared bat",
        "A small brown bat with ears of thin skin.",
        "mouse-eared bat",
        125,
    ),
    AvatarEntry::winged(
        "avatar_animal_sugar_glider",
        "Sugar glider",
        "A sugar glider, on all fours and gliding.",
        "sugar glider",
        77,
    ),
    // ---- With scales, and the salamanders ----
    AvatarEntry::animal(
        "avatar_animal_komodo_dragon",
        "Komodo dragon",
        "The largest lizard there is: long, low and heavy, all in brown.",
        "komodo dragon",
        16,
    ),
    AvatarEntry::animal(
        "avatar_animal_iguana",
        "Iguana",
        "A green lizard with a comb along its back and a fold under its chin.",
        "iguana",
        286,
    ),
    AvatarEntry::animal(
        "avatar_animal_gecko",
        "Gecko",
        "A small spotted lizard with large eyes and a fat, ringed tail.",
        "gecko",
        130,
    ),
    AvatarEntry::animal(
        "avatar_animal_basilisk",
        "Basilisk",
        "The king of the snakes on four legs, with a crown and a tall crest.",
        "basilisk",
        279,
    ),
    AvatarEntry::animal(
        "avatar_animal_crocodile",
        "Crocodile",
        "Long jaws full of teeth, rows of plates and a tail like an oar.",
        "crocodile",
        379,
    ),
    AvatarEntry::animal(
        "avatar_animal_tortoise",
        "Tortoise",
        "A high, patterned shell on four sturdy legs, never in a hurry.",
        "tortoise",
        324,
    ),
    AvatarEntry::animal(
        "avatar_animal_salamander",
        "Salamander",
        "Smooth and shining black, with bright yellow patches.",
        "salamander",
        255,
    ),
    AvatarEntry::animal(
        "avatar_animal_axolotl",
        "Axolotl",
        "A pale water salamander with feathery red gills and a wide smile.",
        "axolotl",
        162,
    ),
    AvatarEntry::animal(
        "avatar_animal_dragon",
        "Dragon",
        "A red dragon with horns, spines and great leather wings.",
        "dragon",
        316,
    ),
    AvatarEntry::animal(
        "avatar_animal_wood_dragon",
        "Wood dragon",
        "A green dragon with antlers, a leafy mane and leaf-coloured wings.",
        "wood dragon",
        128,
    ),
    AvatarEntry::animal(
        "avatar_animal_frost_dragon",
        "Frost dragon",
        "An ice-blue dragon with ringed horns, frosty spines and pale wings.",
        "frost dragon",
        62,
    ),
    AvatarEntry::animal(
        "avatar_animal_eastern_dragon",
        "Eastern dragon",
        "Long and winding, with antlers, a mane and feelers, and no wings.",
        "eastern dragon",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_hydra",
        "Hydra",
        "A sea-blue dragon with three heads on three long necks.",
        "hydra",
        263,
    ),
    AvatarEntry::animal(
        "avatar_animal_dragonet",
        "Dragonet",
        "A dragon the size of a cat, with large eyes and little wings.",
        "dragonet",
        94,
    ),
    // ---- Hares to elephants, and their fabled kin ----
    AvatarEntry::animal(
        "avatar_animal_hare",
        "Hare",
        "A long-legged hare with black tips on its tall ears.",
        "hare",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_rabbit",
        "Rabbit",
        "A round rabbit with soft tall ears and a white tail.",
        "rabbit",
        5,
    ),
    AvatarEntry::animal(
        "avatar_animal_squirrel",
        "Squirrel",
        "A red squirrel with its bushy tail held high.",
        "squirrel",
        5,
    ),
    AvatarEntry::animal(
        "avatar_animal_mouse",
        "Mouse",
        "A field mouse with great round ears and a long thin tail.",
        "mouse",
        5,
    ),
    AvatarEntry::animal(
        "avatar_animal_beaver",
        "Beaver",
        "A stout beaver with orange teeth and a flat broad tail.",
        "beaver",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_otter",
        "Otter",
        "A long sleek otter, low on its feet, with a strong tail.",
        "otter",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_marten",
        "Marten",
        "A brown marten with a yellow throat and a full tail.",
        "marten",
        8,
    ),
    AvatarEntry::animal(
        "avatar_animal_weasel",
        "Weasel",
        "A weasel, long and thin, red above and white below.",
        "weasel",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_badger",
        "Badger",
        "A broad grey badger with two black stripes on a white face.",
        "badger",
        8,
    ),
    AvatarEntry::animal(
        "avatar_animal_raccoon",
        "Raccoon",
        "A raccoon with a black mask and rings around its tail.",
        "raccoon",
        9,
    ),
    AvatarEntry::animal(
        "avatar_animal_hedgehog",
        "Hedgehog",
        "A hedgehog under a round coat of brown and white quills.",
        "hedgehog",
        5,
    ),
    AvatarEntry::animal(
        "avatar_animal_elephant",
        "Elephant",
        "An elephant with wide ears, long tusks and a swinging trunk.",
        "elephant",
        5,
    ),
    AvatarEntry::animal(
        "avatar_animal_rhinoceros",
        "Rhinoceros",
        "A heavy grey rhinoceros with two horns on its nose.",
        "rhinoceros",
        8,
    ),
    AvatarEntry::animal(
        "avatar_animal_hippopotamus",
        "Hippopotamus",
        "A hippopotamus, a great barrel on short legs, pink below.",
        "hippopotamus",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_camel",
        "Camel",
        "A sand-coloured camel with one tall hump.",
        "camel",
        5,
    ),
    AvatarEntry::animal(
        "avatar_animal_llama",
        "Llama",
        "A woolly llama that carries its small head high.",
        "llama",
        5,
    ),
    AvatarEntry::animal(
        "avatar_animal_giraffe",
        "Giraffe",
        "A giraffe, its long neck covered in brown patches.",
        "giraffe",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_moose",
        "Moose",
        "A dark moose with a long nose and antlers like shovels.",
        "moose",
        8,
    ),
    AvatarEntry::animal(
        "avatar_animal_bison",
        "Bison",
        "A bison with a great shaggy hump and short black horns.",
        "bison",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_mammoth",
        "Mammoth",
        "A mammoth in long red wool, with great curved tusks.",
        "mammoth",
        8,
    ),
    AvatarEntry::animal(
        "avatar_animal_sabre_toothed_cat",
        "Sabre-toothed cat",
        "A heavy spotted cat with two teeth as long as knives.",
        "sabre-toothed cat",
        8,
    ),
    AvatarEntry::animal(
        "avatar_animal_jackalope",
        "Jackalope",
        "A hare out of a tall tale, with a small pair of antlers.",
        "jackalope",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_wolpertinger",
        "Wolpertinger",
        "A hare with antlers and a hawk's wings, from Bavarian tales.",
        "wolpertinger",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_qilin",
        "Qilin",
        "A qilin, a deer in bright scales with a mane like fire.",
        "qilin",
        3,
    ),
    AvatarEntry::animal(
        "avatar_animal_manticore",
        "Manticore",
        "A red lion with a bat's wings and a scorpion's sting.",
        "manticore",
        3,
    ),
    // ---- Dinosaurs, and a flying reptile of their time ----
    AvatarEntry::dinosaur(
        "avatar_animal_triceratops",
        "Triceratops",
        "A triceratops with three horns before a great frill of bone.",
        "triceratops",
        201_001,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_stegosaurus",
        "Stegosaurus",
        "A stegosaurus, two rows of plates down its back and four spikes on its tail.",
        "stegosaurus",
        202_017,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_ankylosaurus",
        "Ankylosaurus",
        "An ankylosaurus, low and broad in its armour, with a club for a tail.",
        "ankylosaurus",
        203_007,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_brachiosaurus",
        "Brachiosaurus",
        "A brachiosaurus that looks over the treetops, no taller here than a horse at the back.",
        "brachiosaurus",
        204_040,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_tyrannosaurus",
        "Tyrannosaurus",
        "A tyrannosaurus: a huge head, small arms and a long stride.",
        "tyrannosaurus",
        205_001,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_velociraptor",
        "Velociraptor",
        "A velociraptor in feathers, as it is known today, a sickle claw on each foot.",
        "velociraptor",
        206_001,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_carnotaurus",
        "Carnotaurus",
        "A carnotaurus, a fast hunter with a horn over each eye.",
        "carnotaurus",
        207_001,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_spinosaurus",
        "Spinosaurus",
        "A spinosaurus with a sail on its back and the jaws of a crocodile.",
        "spinosaurus",
        208_001,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_parasaurolophus",
        "Parasaurolophus",
        "A parasaurolophus with a long crest swept back from its head.",
        "parasaurolophus",
        209_006,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_pachycephalosaurus",
        "Pachycephalosaurus",
        "A pachycephalosaurus, a dome of bone on its head and spikes round it.",
        "pachycephalosaurus",
        210_001,
    ),
    AvatarEntry::dinosaur(
        "avatar_animal_pteranodon",
        "Pteranodon",
        "A pteranodon, a flying reptile of the dinosaurs' time, crested and on wide wings of skin.",
        "pteranodon",
        211_001,
    ),
    // ---- Insects, spiders and a scorpion ----
    AvatarEntry::bug(
        "avatar_animal_ladybird",
        "Ladybird",
        "A ladybird, red with seven black spots, that opens its shell to fly.",
        "ladybird",
        221_002,
    ),
    AvatarEntry::bug(
        "avatar_animal_stag_beetle",
        "Stag beetle",
        "A stag beetle with jaws like antlers.",
        "stag beetle",
        222_036,
    ),
    AvatarEntry::bug(
        "avatar_animal_rhinoceros_beetle",
        "Rhinoceros beetle",
        "A rhinoceros beetle with a long horn on its head.",
        "rhinoceros beetle",
        223_001,
    ),
    AvatarEntry::bug(
        "avatar_animal_scarab",
        "Scarab",
        "A scarab, a round beetle with a digger's fore legs.",
        "scarab",
        224_001,
    ),
    AvatarEntry::bug(
        "avatar_animal_bumblebee",
        "Bumblebee",
        "A bumblebee, round and in thick fur.",
        "bumblebee",
        225_033,
    ),
    AvatarEntry::bug(
        "avatar_animal_honeybee",
        "Honeybee",
        "A honeybee, banded in brown and gold.",
        "honeybee",
        226_039,
    ),
    AvatarEntry::bug(
        "avatar_animal_wasp",
        "Wasp",
        "A wasp with a narrow waist, in yellow and black.",
        "wasp",
        227_034,
    ),
    AvatarEntry::bug(
        "avatar_animal_ant",
        "Ant",
        "An ant as large as a dog.",
        "ant",
        228_015,
    ),
    AvatarEntry::bug(
        "avatar_animal_praying_mantis",
        "Praying mantis",
        "A praying mantis, its fore legs folded, that turns its head after you.",
        "praying mantis",
        229_022,
    ),
    AvatarEntry::bug(
        "avatar_animal_grasshopper",
        "Grasshopper",
        "A grasshopper with long hind legs.",
        "grasshopper",
        230_001,
    ),
    AvatarEntry::bug(
        "avatar_animal_butterfly",
        "Butterfly",
        "A butterfly on wide painted wings.",
        "butterfly",
        231_001,
    ),
    AvatarEntry::bug(
        "avatar_animal_moth",
        "Moth",
        "A moth in soft fur, with feelers like feathers.",
        "moth",
        232_001,
    ),
    AvatarEntry::bug(
        "avatar_animal_dragonfly",
        "Dragonfly",
        "A dragonfly on four clear wings.",
        "dragonfly",
        233_001,
    ),
    AvatarEntry::bug(
        "avatar_animal_jumping_spider",
        "Jumping spider",
        "A small, stout spider with large eyes in front.",
        "jumping spider",
        234_001,
    ),
    AvatarEntry::bug(
        "avatar_animal_tarantula",
        "Tarantula",
        "A large hairy spider on thick legs.",
        "tarantula",
        235_001,
    ),
    AvatarEntry::bug(
        "avatar_animal_garden_spider",
        "Garden spider",
        "A garden spider with a pale cross on its back.",
        "garden spider",
        236_035,
    ),
    AvatarEntry::bug(
        "avatar_animal_black_widow",
        "Black widow",
        "A shiny black spider with a red mark under it.",
        "black widow",
        237_027,
    ),
    AvatarEntry::bug(
        "avatar_animal_scorpion",
        "Scorpion",
        "A scorpion with pincers and its sting raised over its back.",
        "scorpion",
        238_001,
    ),
    // ---- Boats ----
    AvatarEntry::craft(
        "avatar_boat_sloop",
        "Sloop",
        "A fore-and-aft rigged sailing yacht, as a hover-boat.",
        CraftType::Boat(BoatType::Sloop),
        1_840_025,
    ),
    AvatarEntry::craft(
        "avatar_boat_longship",
        "Longship",
        "A clinker-built double-ender under a square sail, shields along her sides.",
        CraftType::Boat(BoatType::Longship),
        1_840_051,
    ),
    AvatarEntry::craft(
        "avatar_boat_steamtug",
        "Steam tug",
        "A working steam tug with a tall raked funnel and tyre fenders.",
        CraftType::Boat(BoatType::SteamTug),
        1_840_069,
    ),
    AvatarEntry::craft(
        "avatar_boat_junk",
        "Junk",
        "A junk under battened lug sails, with a high stern.",
        CraftType::Boat(BoatType::Junk),
        1_840_112,
    ),
    AvatarEntry::craft(
        "avatar_boat_runabout",
        "Runabout",
        "A varnished planing runabout - a fast open launch.",
        CraftType::Boat(BoatType::Runabout),
        1_840_026,
    ),
    AvatarEntry::craft(
        "avatar_boat_scow",
        "Scow",
        "A blunt working scow with a flat cargo deck.",
        CraftType::Boat(BoatType::Scow),
        1_840_017,
    ),
    // ---- Land-skiffs ----
    AvatarEntry::craft(
        "avatar_skiff_roadster",
        "Roadster",
        "An open two-seat sports car on a boat-tailed body.",
        CraftType::Skiff(SkiffType::Roadster),
        1_840_001,
    ),
    AvatarEntry::craft(
        "avatar_skiff_dunebuggy",
        "Dune buggy",
        "A stripped, tube-framed buggy on balloon tyres.",
        CraftType::Skiff(SkiffType::DuneBuggy),
        1_840_014,
    ),
    AvatarEntry::craft(
        "avatar_skiff_armouredcar",
        "Armoured car",
        "A riveted armoured car with vision slits and a turret ring.",
        CraftType::Skiff(SkiffType::ArmouredCar),
        1_840_202,
    ),
    AvatarEntry::craft(
        "avatar_skiff_cyclecar",
        "Cyclecar",
        "A narrow three-wheeled cyclecar.",
        CraftType::Skiff(SkiffType::Cyclecar),
        1_840_061,
    ),
    AvatarEntry::craft(
        "avatar_skiff_wagon",
        "Wagon",
        "A horseless carriage - a wagon body on spoked wheels.",
        CraftType::Skiff(SkiffType::Wagon),
        1_840_004,
    ),
    AvatarEntry::craft(
        "avatar_skiff_rover",
        "Rover",
        "A six-wheeled exploration rover with a dish and a cargo rack.",
        CraftType::Skiff(SkiffType::Rover),
        1_840_006,
    ),
    // ---- Helicopters ----
    AvatarEntry::craft(
        "avatar_helicopter_utility",
        "Utility helicopter",
        "A light helicopter: a glazed pod on skids under a two-blade rotor.",
        CraftType::Helicopter(HelicopterType::Utility),
        1_840_034,
    ),
    AvatarEntry::craft(
        "avatar_helicopter_trainer",
        "Bubble-canopy trainer",
        "A light helicopter with a glazed bubble over an open engine bay.",
        CraftType::Helicopter(HelicopterType::Trainer),
        1_840_016,
    ),
    AvatarEntry::craft(
        "avatar_helicopter_autogyro",
        "Autogyro",
        "Two open cockpits under a free-turning rotor, with a propeller at the nose.",
        CraftType::Helicopter(HelicopterType::Autogyro),
        1_840_052,
    ),
    AvatarEntry::craft(
        "avatar_helicopter_coaxial",
        "Coaxial helicopter",
        "Two rotors turning opposite ways on one mast, and a pusher behind.",
        CraftType::Helicopter(HelicopterType::Coaxial),
        1_840_009,
    ),
    AvatarEntry::craft(
        "avatar_helicopter_tandem",
        "Tandem-rotor transport",
        "A long box cabin under two big rotors, one at each end.",
        CraftType::Helicopter(HelicopterType::Tandem),
        1_840_018,
    ),
    // ---- Airplanes ----
    AvatarEntry::craft(
        "avatar_airplane_high_wing",
        "High-wing monoplane",
        "A light taildragger with a strut-braced wing over its cabin.",
        CraftType::Airplane(AirplaneType::HighWing),
        1_840_027,
    ),
    AvatarEntry::craft(
        "avatar_airplane_biplane",
        "Biplane",
        "Two staggered wings over two open cockpits and a radial engine.",
        CraftType::Airplane(AirplaneType::Biplane),
        1_840_044,
    ),
    AvatarEntry::craft(
        "avatar_airplane_twin",
        "Twin-engine transport",
        "A light transport with a row of lit windows and an engine on each wing.",
        CraftType::Airplane(AirplaneType::Twin),
        1_840_085,
    ),
    AvatarEntry::craft(
        "avatar_airplane_racer",
        "Air racer",
        "A single-seat racer with a bubble canopy and a short low wing.",
        CraftType::Airplane(AirplaneType::Racer),
        1_840_000,
    ),
    // ---- Airships ----
    AvatarEntry::craft(
        "avatar_airship_zeppelin",
        "Zeppelin",
        "A rigid airship: one long hull, a control car under the bow and four engine cars.",
        CraftType::Airship(AirshipType::Zeppelin),
        1_840_012,
    ),
    AvatarEntry::craft(
        "avatar_airship_blimp",
        "Blimp",
        "A short, fat soft airship with a glazed car under its belly.",
        CraftType::Airship(AirshipType::Blimp),
        1_840_010,
    ),
    AvatarEntry::craft(
        "avatar_airship_steam_dirigible",
        "Steam dirigible",
        "A striped envelope over an open boat gondola with its boiler and funnel.",
        CraftType::Airship(AirshipType::SteamDirigible),
        1_840_133,
    ),
    AvatarEntry::craft(
        "avatar_airship_sky_galleon",
        "Sky galleon",
        "A wooden ship's hull slung under a long gasbag, a wing sail at each side.",
        CraftType::Airship(AirshipType::SkyGalleon),
        1_840_078,
    ),
    AvatarEntry::craft(
        "avatar_airship_balloon",
        "Hot-air balloon",
        "A wicker basket under a balloon, its burner lit.",
        CraftType::Airship(AirshipType::HotAirBalloon),
        1_840_002,
    ),
    AvatarEntry::craft(
        "avatar_airship_hybrid",
        "Hybrid airship",
        "A wide twin-lobed hull with a glass-nosed cabin and four ducted fans.",
        CraftType::Airship(AirshipType::Hybrid),
        1_840_008,
    ),
    AvatarEntry::craft(
        "avatar_airship_floater",
        "Organic floater",
        "A living gasbag like a jellyfish bell, trailing long tentacles.",
        CraftType::Airship(AirshipType::Floater),
        1_840_165,
    ),
];

/// The avatar entry with this slug.
pub fn avatar_by_slug(slug: &str) -> Option<&'static AvatarEntry> {
    AVATARS.iter().find(|entry| entry.slug == slug)
}

/// The engine body a built record wears, for a rigged entry.
pub fn engine_body(record: &AvatarRecord) -> Option<&EngineAvatarRecord> {
    record
        .body
        .rigged_ref()
        .and_then(|rig| rig.resolved.as_ref())
        .map(|resolved| &resolved.body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::inventory::AvatarKind;
    use std::collections::HashSet;

    /// What an avatar item of `family` reads as - the Inventory's own kind
    /// tag, which cannot tell an airship from a helicopter.
    fn kind_of(family: ChassisFamily) -> AvatarKind {
        match family {
            ChassisFamily::Humanoid => AvatarKind::Person,
            ChassisFamily::Beast => AvatarKind::Beast,
            ChassisFamily::Winged => AvatarKind::Winged,
            ChassisFamily::Dinosaur => AvatarKind::Dinosaur,
            ChassisFamily::Bug => AvatarKind::Bug,
            ChassisFamily::Boat => AvatarKind::Boat,
            ChassisFamily::Skiff => AvatarKind::Skiff,
            ChassisFamily::Airplane => AvatarKind::Airplane,
            ChassisFamily::Helicopter | ChassisFamily::Airship => AvatarKind::Rotorcraft,
        }
    }

    /// The drift test (#1840): every entry finds its seed inside its
    /// budget, and the record it builds is the family, the craft type and
    /// the look it is named for. Seeds may draw differently in a later
    /// version; this is what says which entry moved.
    #[test]
    fn every_entry_builds_the_avatar_it_is_named_for() {
        for entry in &AVATARS {
            let slug = entry.slug;
            let seed = entry
                .seed()
                .unwrap_or_else(|| panic!("{slug}: the hunt found no seed"));
            assert!(
                seed.wrapping_sub(entry.start) < HUNT_BUDGET,
                "{slug}: found {seed}, {} trials past its start",
                seed.wrapping_sub(entry.start)
            );
            let recipe = entry.recipe().expect("a recipe");
            assert_eq!(recipe.kind.chassis(), entry.family(), "{slug}");
            assert_eq!(recipe.kind.craft(), entry.craft_type(), "{slug}");
            if let Some(craft) = entry.craft_type() {
                assert_eq!(entry.name, craft.label(), "{slug} is named for its type");
                assert_eq!(craft.family(), entry.family(), "{slug}");
            }

            let built = entry.built().expect("builds");
            assert_eq!(built.seed, seed);
            assert_eq!(
                built.record,
                crate::vehicles::avatar_for_recipe(&recipe),
                "{slug}"
            );
            if !matches!(entry.look, Look::Animal(_)) {
                assert_eq!(recipe, AvatarRecipe::for_seed(seed), "{slug}");
            }
            let item = built.item.as_ref().expect("copies to an item");
            assert_eq!(item.kind(), kind_of(entry.family()), "{slug}");
            assert_eq!(entry.is_rigged(), built.record.body.visuals().is_none());
            assert!(
                entry.look.holds(engine_body(&built.record)),
                "{slug}: the roll is not the {:?} its name promises",
                entry.look
            );
        }
    }

    /// Every craft type is its own entry, exactly once; the rigged
    /// families carry a spread, every species one, and every entry has a
    /// distinct seed.
    #[test]
    fn every_kind_is_covered_and_no_two_entries_are_one_avatar() {
        for family in FAMILY_ORDER {
            for craft in CraftType::all_of(family) {
                let n = AVATARS
                    .iter()
                    .filter(|e| e.craft_type() == Some(*craft))
                    .count();
                assert_eq!(n, 1, "{} has {n} entries", craft.label());
            }
        }
        let of = |chassis| crate::seeded::AvatarKind::all_of(chassis).len();
        let species_of: usize = [
            ChassisFamily::Beast,
            ChassisFamily::Winged,
            ChassisFamily::Dinosaur,
            ChassisFamily::Bug,
        ]
        .map(of)
        .iter()
        .sum();
        assert_eq!(species_of, species::ALL.len(), "a species of no family");
        for (family, entries) in [
            (ChassisFamily::Humanoid, 6),
            (ChassisFamily::Beast, of(ChassisFamily::Beast)),
            (ChassisFamily::Winged, of(ChassisFamily::Winged)),
            (ChassisFamily::Dinosaur, of(ChassisFamily::Dinosaur)),
            (ChassisFamily::Bug, of(ChassisFamily::Bug)),
        ] {
            let n = AVATARS.iter().filter(|e| e.family() == family).count();
            assert_eq!(n, entries, "{} has {n} entries", family_group(family));
        }
        for species in &species::ALL {
            let its = AVATARS
                .iter()
                .filter(|e| e.look == Look::Animal(species.name));
            assert_eq!(its.count(), 1, "{} has an entry", species.name);
        }
        // A number makes one wolf and another lion.
        let own = |e: &AvatarEntry| Some((e.species().map(|own| own.name), e.seed()?));
        let seeds: HashSet<_> = AVATARS.iter().filter_map(own).collect();
        assert_eq!(seeds.len(), AVATARS.len(), "two entries share a seed");
        for entry in &AVATARS {
            assert!(
                !entry.description.trim().is_empty() && entry.description.ends_with('.'),
                "{}: a one-line description",
                entry.slug
            );
        }
    }

    /// Slugs are unique across the whole Catalogue and stable: one is
    /// a selection that outlives a build, so a rename must not move it.
    #[test]
    fn every_slug_is_unique_and_stable() {
        let slugs: Vec<&str> = AVATARS.iter().map(|e| e.slug).collect();
        let unique: HashSet<&str> = slugs.iter().copied().collect();
        assert_eq!(unique.len(), slugs.len(), "a duplicate slug");
        for slug in &slugs {
            assert!(slug.starts_with("avatar_"), "{slug}");
            assert!(
                crate::catalogue::by_slug(slug).is_none(),
                "{slug} collides with an item"
            );
            assert_eq!(avatar_by_slug(slug).map(|e| e.slug), Some(*slug));
        }
        assert!(
            crate::catalogue::entries()
                .iter()
                .all(|e| !e.slug().starts_with("avatar_")),
            "an item took the avatars' prefix"
        );
        assert_eq!(
            slugs,
            [
                "avatar_person_young_woman",
                "avatar_person_young_man",
                "avatar_person_older_woman",
                "avatar_person_older_man",
                "avatar_person_heavy_set_woman",
                "avatar_person_slight_man",
                "avatar_animal_wolf",
                "avatar_animal_fox",
                "avatar_animal_retriever",
                "avatar_animal_corgi",
                "avatar_animal_nine_tailed_fox",
                "avatar_animal_three_headed_hound",
                "avatar_animal_house_cat",
                "avatar_animal_lioness",
                "avatar_animal_lion",
                "avatar_animal_tiger",
                "avatar_animal_leopard",
                "avatar_animal_snow_leopard",
                "avatar_animal_brown_bear",
                "avatar_animal_polar_bear",
                "avatar_animal_black_bear",
                "avatar_animal_panda",
                "avatar_animal_horse",
                "avatar_animal_pony",
                "avatar_animal_donkey",
                "avatar_animal_zebra",
                "avatar_animal_red_deer",
                "avatar_animal_fallow_deer",
                "avatar_animal_reindeer",
                "avatar_animal_cow",
                "avatar_animal_highland_cow",
                "avatar_animal_goat",
                "avatar_animal_sheep",
                "avatar_animal_wild_boar",
                "avatar_animal_pig",
                "avatar_animal_unicorn",
                "avatar_animal_pegasus",
                "avatar_animal_griffin",
                "avatar_animal_hippogriff",
                "avatar_animal_golden_eagle",
                "avatar_animal_white_headed_eagle",
                "avatar_animal_falcon",
                "avatar_animal_barn_owl",
                "avatar_animal_snowy_owl",
                "avatar_animal_eagle_owl",
                "avatar_animal_raven",
                "avatar_animal_magpie",
                "avatar_animal_songbird",
                "avatar_animal_macaw",
                "avatar_animal_cockatoo",
                "avatar_animal_parrot",
                "avatar_animal_duck",
                "avatar_animal_goose",
                "avatar_animal_swan",
                "avatar_animal_hen",
                "avatar_animal_rooster",
                "avatar_animal_peacock",
                "avatar_animal_flamingo",
                "avatar_animal_heron",
                "avatar_animal_crane",
                "avatar_animal_penguin",
                "avatar_animal_phoenix",
                "avatar_animal_thunderbird",
                "avatar_animal_sun_crow",
                "avatar_animal_fruit_bat",
                "avatar_animal_mouse_eared_bat",
                "avatar_animal_sugar_glider",
                "avatar_animal_komodo_dragon",
                "avatar_animal_iguana",
                "avatar_animal_gecko",
                "avatar_animal_basilisk",
                "avatar_animal_crocodile",
                "avatar_animal_tortoise",
                "avatar_animal_salamander",
                "avatar_animal_axolotl",
                "avatar_animal_dragon",
                "avatar_animal_wood_dragon",
                "avatar_animal_frost_dragon",
                "avatar_animal_eastern_dragon",
                "avatar_animal_hydra",
                "avatar_animal_dragonet",
                "avatar_animal_hare",
                "avatar_animal_rabbit",
                "avatar_animal_squirrel",
                "avatar_animal_mouse",
                "avatar_animal_beaver",
                "avatar_animal_otter",
                "avatar_animal_marten",
                "avatar_animal_weasel",
                "avatar_animal_badger",
                "avatar_animal_raccoon",
                "avatar_animal_hedgehog",
                "avatar_animal_elephant",
                "avatar_animal_rhinoceros",
                "avatar_animal_hippopotamus",
                "avatar_animal_camel",
                "avatar_animal_llama",
                "avatar_animal_giraffe",
                "avatar_animal_moose",
                "avatar_animal_bison",
                "avatar_animal_mammoth",
                "avatar_animal_sabre_toothed_cat",
                "avatar_animal_jackalope",
                "avatar_animal_wolpertinger",
                "avatar_animal_qilin",
                "avatar_animal_manticore",
                "avatar_animal_triceratops",
                "avatar_animal_stegosaurus",
                "avatar_animal_ankylosaurus",
                "avatar_animal_brachiosaurus",
                "avatar_animal_tyrannosaurus",
                "avatar_animal_velociraptor",
                "avatar_animal_carnotaurus",
                "avatar_animal_spinosaurus",
                "avatar_animal_parasaurolophus",
                "avatar_animal_pachycephalosaurus",
                "avatar_animal_pteranodon",
                "avatar_animal_ladybird",
                "avatar_animal_stag_beetle",
                "avatar_animal_rhinoceros_beetle",
                "avatar_animal_scarab",
                "avatar_animal_bumblebee",
                "avatar_animal_honeybee",
                "avatar_animal_wasp",
                "avatar_animal_ant",
                "avatar_animal_praying_mantis",
                "avatar_animal_grasshopper",
                "avatar_animal_butterfly",
                "avatar_animal_moth",
                "avatar_animal_dragonfly",
                "avatar_animal_jumping_spider",
                "avatar_animal_tarantula",
                "avatar_animal_garden_spider",
                "avatar_animal_black_widow",
                "avatar_animal_scorpion",
                "avatar_boat_sloop",
                "avatar_boat_longship",
                "avatar_boat_steamtug",
                "avatar_boat_junk",
                "avatar_boat_runabout",
                "avatar_boat_scow",
                "avatar_skiff_roadster",
                "avatar_skiff_dunebuggy",
                "avatar_skiff_armouredcar",
                "avatar_skiff_cyclecar",
                "avatar_skiff_wagon",
                "avatar_skiff_rover",
                "avatar_helicopter_utility",
                "avatar_helicopter_trainer",
                "avatar_helicopter_autogyro",
                "avatar_helicopter_coaxial",
                "avatar_helicopter_tandem",
                "avatar_airplane_high_wing",
                "avatar_airplane_biplane",
                "avatar_airplane_twin",
                "avatar_airplane_racer",
                "avatar_airship_zeppelin",
                "avatar_airship_blimp",
                "avatar_airship_steam_dirigible",
                "avatar_airship_sky_galleon",
                "avatar_airship_balloon",
                "avatar_airship_hybrid",
                "avatar_airship_floater",
            ],
            "a slug moved"
        );
    }

    /// Built once and kept: a second ask is the same record, and builds
    /// nothing.
    #[test]
    fn an_entry_is_built_once() {
        let entry = avatar_by_slug("avatar_boat_scow").expect("shipped");
        let first: *const AvatarRecord = entry.record().expect("builds");
        take_build_count();
        let second: *const AvatarRecord = entry.record().expect("builds");
        assert_eq!(first, second);
        assert_eq!(take_build_count(), 0, "the second ask built again");
    }

    /// Each look's own control: a roll that is not the look is refused.
    #[test]
    fn a_look_refuses_a_body_that_is_not_it() {
        let dog = Look::Animal("retriever");
        let cat = crate::pds::avatar::wardrobe::engine_beast_for_seed(
            avatar_by_slug("avatar_animal_house_cat")
                .unwrap()
                .seed()
                .unwrap(),
        );
        assert!(!dog.holds(Some(&cat)));
        assert!(!dog.holds(None), "a vehicle is no dog");
        assert!(!Look::Craft.holds(Some(&cat)), "a beast is no craft");
        let person = Look::Person {
            frame: Frame::Feminine,
            age: Age::Any,
            build: Build::Any,
        };
        assert!(!person.holds(Some(&cat)), "a beast is no person");

        let own = |slug: &str| {
            let record = avatar_by_slug(slug).and_then(AvatarEntry::record);
            engine_body(record.expect("builds"))
                .expect("a body")
                .clone()
        };
        let (owl, bat) = (
            own("avatar_animal_barn_owl"),
            own("avatar_animal_fruit_bat"),
        );
        let look = Look::Animal("barn owl");
        assert!(look.holds(Some(&owl)) && !look.holds(Some(&bat)));
        let mut half = owl.clone();
        if let symbios_avatar::Archetype::Animal(params) = &mut half.archetype {
            params.cross = Some(symbios_avatar::plan::Cross {
                with: "snowy owl".into(),
                share: 0.4,
            });
        }
        assert!(!look.holds(Some(&half)), "a cross is no barn owl");
    }

    /// **Dinosaurs, insects and spiders are built whole**, stand on a collider that
    /// lies along them, fly where they have wings to, and copy to an item of their
    /// own kind.
    #[test]
    fn the_dinosaurs_and_the_insects_build() {
        use crate::pds::LocomotionConfig;
        let small = symbios_avatar::AvatarConfig {
            atlas: 16,
            ..Default::default()
        };
        for entry in &AVATARS {
            let slug = entry.slug;
            if !matches!(entry.family(), ChassisFamily::Dinosaur | ChassisFamily::Bug) {
                continue;
            }
            let built = entry.built().expect("builds");
            let body = engine_body(&built.record).expect("a rigged body");
            let LocomotionConfig::Humanoid(p) = &built.record.locomotion else {
                panic!("{slug}: on {}", built.record.locomotion.kind_tag());
            };
            assert!(p.is_lying(), "{slug} stands in a person's capsule");
            assert_eq!(p.flies(), body.flier().is_some(), "{slug}");
            let item = built.item.as_ref().expect("copies to an item");
            assert_eq!(item.kind(), kind_of(entry.family()), "{slug}");
            let avatar = symbios_avatar::Avatar::build_with(body, &small).expect(slug);
            assert_eq!(avatar.rig.flier(), body.flier(), "{slug}");
        }
    }

    /// **The Catalogue's winged entries are winged bodies that fly** (#1882):
    /// each builds a winged engine body on the
    /// preset fitted to it - its flight section with it, upright under a bird
    /// and lying under a bat or a glider - copies to a winged item, and
    /// meshes as a client builds it, at a small atlas: the shape is the same,
    /// and a full one for each entry cost the suite seconds.
    #[test]
    fn the_winged_entries_build_winged_bodies_that_fly() {
        use crate::pds::LocomotionConfig;
        use crate::pds::avatar::RiggedKind;
        let winged: Vec<&AvatarEntry> = AVATARS
            .iter()
            .filter(|e| e.family() == ChassisFamily::Winged)
            .collect();
        let small = symbios_avatar::AvatarConfig {
            atlas: 16,
            ..Default::default()
        };
        for entry in winged {
            let slug = entry.slug;
            assert!(entry.is_rigged() && entry.visuals().is_none(), "{slug}");
            let built = entry.built().expect("builds");
            let body = engine_body(&built.record).expect("a rigged body");
            let kind = RiggedKind::of_record(body);
            assert!(kind.is_winged(), "{slug}: a {kind:?}");
            let LocomotionConfig::Humanoid(p) = &built.record.locomotion else {
                panic!("{slug}: on {}", built.record.locomotion.kind_tag());
            };
            assert!(p.flies(), "{slug} cannot fly");
            assert_eq!(
                p.is_lying(),
                kind.lies_level(),
                "{slug}: a {kind:?}'s collider"
            );
            let item = built.item.as_ref().expect("copies to an item");
            assert_eq!(item.kind(), AvatarKind::Winged, "{slug}");
            assert!(
                symbios_avatar::Avatar::build_with(body, &small).is_some(),
                "{slug} does not mesh"
            );
        }
    }
}
