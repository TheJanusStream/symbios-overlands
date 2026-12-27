//! What a seeded world on its own ground is made of (#2116, #2117): a land,
//! a place on it, a theme, a climate, and five words about its character.
//!
//! A seed says one [`Recipe`], and everything a world shows is worked out
//! from it: `overlands_worlds::room::land` composes the land, `room::town`
//! lays the place out on it, and the palette, the weather, the plants and the
//! sounds are drawn for its [`SceneCharacter`]. Each part draws from a seed of
//! its own ([`Recipe::seed_of`]), so one of them can be drawn anew while the
//! others stay as they are ([`Recipe::rolled`], what [`Holds`] keeps).
//!
//! It is written as one line of text and read back the same
//! ([`Recipe::line`], [`Recipe::read`]): the seed, and after a colon what
//! differs from what that seed says.
//!
//! The parts are chosen to fit each other, and differently each time: a
//! theme is drawn first, evenly among all; then a land it is at home on; a
//! climate they both know - one world in seven stands somewhere it does not
//! belong, as [`SURREAL`] has it - and last a place its people would build
//! there.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::game::Game;
use super::scene::{
    BiomeArchetype, LandformArchetype, SceneCharacter, ThemeArchetype, pick, pick_weighted,
    signed_unit_f32, theme_biomes, unit_f32,
};

/// The recipe's own stream of a seed.
const RECIPE_SALT: u64 = 0x2116_5EED_1A4D_2117;

/// The stream that fits what is rolled to what is kept.
const FIT_SALT: u64 = 0x2118_0F17_2118_0F17;

/// The share of worlds whose climate is one their theme does not know.
pub const SURREAL: f32 = 1.0 / 7.0;

/// The longest a recipe's line gets, every one of its lines said.
pub const MAX_LINE: usize = 460;

/// The lands a world can lie on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LandKind {
    /// A valley with a river, mountains round it and a hill over it.
    Valley,
    /// A slope in broad steps, one over the other.
    Terraces,
    /// Table mountains with bridges of land between them.
    Tables,
    /// A bay in the hills.
    Harbour,
    /// An island whose middle is a crater with a lake.
    Crater,
    /// One mountain over a plain.
    Peak,
    /// A river deep between two walls.
    Gorge,
    /// A town's hill on open land.
    Hill,
    /// Islands near enough to see each other.
    Islands,
    /// A headland between two bays.
    Headland,
}

impl LandKind {
    pub const ALL: [Self; 10] = [
        Self::Valley,
        Self::Terraces,
        Self::Tables,
        Self::Harbour,
        Self::Crater,
        Self::Peak,
        Self::Gorge,
        Self::Hill,
        Self::Islands,
        Self::Headland,
    ];

    /// Its name, as a person reads it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Valley => "Mountain valley",
            Self::Terraces => "Terraced slope",
            Self::Tables => "Table mountains",
            Self::Harbour => "Harbour bay",
            Self::Crater => "Crater island",
            Self::Peak => "Lone mountain",
            Self::Gorge => "Gorge",
            Self::Hill => "Hill",
            Self::Islands => "Islands",
            Self::Headland => "Headland",
        }
    }

    /// The landform whose bands of paint, light and growth suit it.
    pub fn landform(self) -> LandformArchetype {
        match self {
            Self::Valley | Self::Gorge => LandformArchetype::Valleys,
            Self::Peak => LandformArchetype::Craggy,
            Self::Tables => LandformArchetype::Mesa,
            Self::Terraces | Self::Hill => LandformArchetype::Rolling,
            Self::Harbour | Self::Crater | Self::Islands | Self::Headland => {
                LandformArchetype::Archipelago
            }
        }
    }

    /// How often a world of `theme` lies on it, against the others: never
    /// nothing, so every pair is met now and then.
    fn suits(self, theme: ThemeArchetype) -> u32 {
        use ThemeArchetype as T;
        let sea = matches!(
            self,
            Self::Harbour | Self::Crater | Self::Islands | Self::Headland
        );
        let high = matches!(
            self,
            Self::Valley | Self::Terraces | Self::Peak | Self::Hill
        );
        let dry = matches!(self, Self::Tables | Self::Gorge);
        match theme {
            T::CoastalResort | T::Pirate if sea => 5,
            T::Medieval | T::FeudalJapan | T::Fantasy | T::GothicHorror | T::Mesoamerican
                if high =>
            {
                3
            }
            T::Nordic | T::Steampunk | T::AncientClassical if sea || high => 2,
            T::WildWest | T::Roadside | T::SpaceOutpost | T::AlienMonolithic | T::PostApoc
                if dry =>
            {
                5
            }
            _ => 1,
        }
    }

    /// Whether a climate can be a land's at all: a glacier has no table
    /// mountains of baked earth, a desert no harbour full of rain.
    pub fn knows(self, biome: BiomeArchetype) -> bool {
        use BiomeArchetype::*;
        match self {
            Self::Tables => !matches!(biome, Wetland | Glacial | Coastal),
            Self::Harbour | Self::Islands | Self::Headland => !matches!(biome, Badlands),
            _ => true,
        }
    }
}

/// The places a world can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    /// Houses round a square, a lane out to every side.
    Village,
    /// One long street with everything on it.
    MainStreet,
    /// Rows of houses on steps, stairs of ways between them.
    Steps,
    /// A quay with its houses in a bow behind it.
    HarbourFront,
    /// A great house on high ground and the town at its foot.
    Castle,
    /// Two roads and a market where they cross.
    Crossroads,
    /// A few large buildings in a yard of their own.
    Compound,
    /// Tents and huts round a fire.
    Camp,
    /// One house, its barns and its fields.
    Farm,
    /// What is left of a town.
    Ruins,
}

impl PlaceKind {
    pub const ALL: [Self; 10] = [
        Self::Village,
        Self::MainStreet,
        Self::Steps,
        Self::HarbourFront,
        Self::Castle,
        Self::Crossroads,
        Self::Compound,
        Self::Camp,
        Self::Farm,
        Self::Ruins,
    ];

    /// Its name, as a person reads it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Village => "Village round a square",
            Self::MainStreet => "Main street",
            Self::Steps => "Terraces",
            Self::HarbourFront => "Harbour front",
            Self::Castle => "Castle and its town",
            Self::Crossroads => "Crossroads market",
            Self::Compound => "Compound",
            Self::Camp => "Camp",
            Self::Farm => "Lone farm",
            Self::Ruins => "Ruins",
        }
    }

    /// How often people of `theme` build it on `land`, against the others;
    /// nought where the land has no ground for it.
    pub fn suits(self, theme: ThemeArchetype, land: LandKind) -> u32 {
        use LandKind as L;
        use ThemeArchetype as T;
        let at_sea = matches!(land, L::Harbour | L::Crater | L::Islands | L::Headland);
        let by_land = match self {
            Self::HarbourFront if at_sea => 2,
            Self::HarbourFront => 0,
            Self::Steps if land == L::Terraces => 5,
            Self::Steps if land == L::Hill => 2,
            Self::Steps => 0,
            Self::Castle if matches!(land, L::Valley | L::Peak | L::Hill | L::Headland) => 3,
            Self::Farm if matches!(land, L::Valley | L::Terraces | L::Hill) => 2,
            _ => 1,
        };
        let by_theme = match (self, theme) {
            (
                Self::Village,
                T::Medieval
                | T::Nordic
                | T::FeudalJapan
                | T::Fantasy
                | T::Solarpunk
                | T::Pirate
                | T::Mesoamerican
                | T::GothicHorror
                | T::AlienOrganic,
            ) => 4,
            (
                Self::MainStreet,
                T::WildWest
                | T::Roadside
                | T::Suburban
                | T::ModernCity
                | T::Steampunk
                | T::Cyberpunk
                | T::CoastalResort,
            ) => 5,
            (
                Self::Castle,
                T::Medieval
                | T::FeudalJapan
                | T::Fantasy
                | T::GothicHorror
                | T::AncientClassical
                | T::Mesoamerican
                | T::AlienMonolithic,
            ) => 4,
            (Self::Castle, T::Suburban | T::Roadside | T::IndustrialPark | T::SportsRec) => 0,
            (
                Self::Compound,
                T::IndustrialPark
                | T::SpaceOutpost
                | T::CivicCampus
                | T::SportsRec
                | T::AlienMonolithic
                | T::AncientClassical,
            ) => 5,
            (
                Self::Crossroads,
                T::Medieval
                | T::AncientClassical
                | T::Mesoamerican
                | T::Cyberpunk
                | T::ModernCity
                | T::Steampunk
                | T::Solarpunk,
            ) => 3,
            (Self::Camp, T::PostApoc | T::WildWest | T::Nordic | T::SpaceOutpost | T::Pirate) => 2,
            (Self::Camp, T::ModernCity | T::CivicCampus) => 0,
            (Self::Farm, T::RuralFarmland) => 9,
            (Self::Farm, T::Medieval | T::Nordic | T::WildWest | T::Solarpunk) => 1,
            (Self::Farm, _) => 0,
            (
                Self::Ruins,
                T::PostApoc | T::Mesoamerican | T::AncientClassical | T::GothicHorror,
            ) => 2,
            (Self::Ruins, T::Suburban | T::CoastalResort) => 0,
            (Self::HarbourFront, T::Pirate | T::CoastalResort | T::Nordic) => 6,
            (Self::HarbourFront, _) => 3,
            (Self::Steps, T::FeudalJapan | T::Mesoamerican | T::AncientClassical) => 3,
            _ => 1,
        };
        by_land * by_theme
    }
}

/// Five words about a world, each `0..1` between two ends.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sliders {
    /// Wild to settled: how large the place is, how well it is kept.
    pub settled: f32,
    /// Gentle to dramatic: how high and how steep the land stands.
    pub dramatic: f32,
    /// New to ancient: what the years did to the walls.
    pub ancient: f32,
    /// Everyday to strange: how far things stand from where one expects them.
    pub strange: f32,
    /// Quiet to lively: how much moves and sounds.
    pub lively: f32,
}

impl Sliders {
    /// Their names, in the order of [`Self::values`].
    pub const NAMES: [&'static str; 5] = ["settled", "dramatic", "ancient", "strange", "lively"];

    /// The five, as [`Self::NAMES`] has them.
    pub fn values(&self) -> [f32; 5] {
        [
            self.settled,
            self.dramatic,
            self.ancient,
            self.strange,
            self.lively,
        ]
    }

    /// The five, each to be set.
    pub fn values_mut(&mut self) -> [&mut f32; 5] {
        [
            &mut self.settled,
            &mut self.dramatic,
            &mut self.ancient,
            &mut self.strange,
            &mut self.lively,
        ]
    }

    fn drawn(rng: &mut ChaCha8Rng) -> Self {
        // Two draws and their mean: the middle is met most, the ends as well.
        let mut dial = || (unit_f32(rng) + unit_f32(rng)) * 0.5;
        let mut word = || {
            let mid = dial();
            // Pulled a little to the ends, so that worlds differ.
            (0.5 + (mid - 0.5) * 1.35).clamp(0.0, 1.0)
        };
        Self {
            settled: word(),
            dramatic: word(),
            ancient: word(),
            strange: word(),
            lively: word(),
        }
    }
}

/// The parts of a world that are drawn each from a seed of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Aspect {
    /// The land: which way it lies, where its hills and its water are.
    Land,
    /// The place: its streets, its houses, what stands on its square.
    Place,
    /// Its climate's colours, its plants and its stones.
    Climate,
    /// Its hour, its light and its weather.
    Sky,
    /// Its sounds and what moves.
    Life,
    /// Its game: how it is laid out, and what it is called.
    Game,
}

impl Aspect {
    pub const ALL: [Self; 6] = [
        Self::Land,
        Self::Place,
        Self::Climate,
        Self::Sky,
        Self::Life,
        Self::Game,
    ];

    /// The name its own seed has in a recipe's line.
    fn seed_name(self) -> &'static str {
        match self {
            Self::Land => "land-seed",
            Self::Place => "place-seed",
            Self::Climate => "climate-seed",
            Self::Sky => "sky-seed",
            Self::Life => "life-seed",
            Self::Game => "game-seed",
        }
    }

    fn salt(self) -> u64 {
        match self {
            Self::Land => 0x9E37_79B9_7F4A_7C15,
            Self::Place => 0xC2B2_AE3D_27D4_EB4F,
            Self::Climate => 0x1656_67B1_9E37_79F9,
            Self::Sky => 0xD6E8_FEB8_6659_FD93,
            Self::Life => 0xA076_1D64_78BD_642F,
            Self::Game => 0xE703_7ED1_A0B4_28DB,
        }
    }
}

/// What a roll keeps of one line of a recipe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    /// Nothing: it is drawn anew.
    #[default]
    Roll,
    /// Its kind, laid out anew: another valley.
    Kind,
    /// All of it: this valley.
    Exact,
}

/// What a roll keeps of a recipe, line by line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holds {
    pub land: Hold,
    pub place: Hold,
    pub climate: Hold,
    pub theme: bool,
    pub sky: bool,
    pub life: bool,
    /// Its game, and none is held like any other: [`Hold::Kind`] is the same
    /// game laid out anew.
    pub game: Hold,
    /// As [`Sliders::NAMES`] has them.
    pub sliders: [bool; 5],
}

impl Holds {
    /// All that a world is in words, and none of how it is laid out: what
    /// "more like this" rolls with.
    pub const KINDS: Self = Self {
        land: Hold::Kind,
        place: Hold::Kind,
        climate: Hold::Kind,
        theme: true,
        sky: false,
        life: false,
        game: Hold::Kind,
        sliders: [true; 5],
    };
}

/// What a world is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recipe {
    pub seed: u64,
    pub land: LandKind,
    pub place: PlaceKind,
    pub theme: ThemeArchetype,
    pub biome: BiomeArchetype,
    pub sliders: Sliders,
    pub game: Game,
    /// The seed each [`Aspect`] is drawn from, by [`Aspect::ALL`]: the
    /// recipe's own where nothing was kept of another roll.
    roots: [u64; Aspect::ALL.len()],
}

impl Recipe {
    /// The recipe `seed` says.
    pub fn for_seed(seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ RECIPE_SALT);
        let sliders = Sliders::drawn(&mut rng);
        let theme = pick(&ThemeArchetype::ALL, &mut rng);
        let land = pick_weighted(&LandKind::ALL, |land| land.suits(theme), &mut rng)
            .unwrap_or(LandKind::Valley);
        let mut recipe = Self {
            seed,
            land,
            place: PlaceKind::Village,
            theme,
            biome: theme_biomes(theme)[0],
            sliders,
            // On dice of its own, so that no other line waits for it.
            game: Game::drawn(seed, land),
            roots: [seed; Aspect::ALL.len()],
        };
        recipe.biome = recipe.climate(&mut rng);
        recipe.place = pick_weighted(&PlaceKind::ALL, |place| place.suits(theme, land), &mut rng)
            .unwrap_or(PlaceKind::Village);
        recipe
    }

    /// Another recipe, drawn from `seed` but for what `holds` keeps of this
    /// one. What is drawn is chosen to fit what is kept, as the parts of a
    /// seed's own recipe fit each other; with nothing kept it is that one.
    pub fn rolled(&self, seed: u64, holds: &Holds) -> Self {
        let mut next = Self::for_seed(seed);
        if holds.theme || [holds.land, holds.place, holds.climate] != [Hold::Roll; 3] {
            self.fit(&mut next, holds);
        }
        next.game = match holds.game {
            Hold::Roll => Game::drawn(seed, next.land),
            _ => self.game,
        };
        for ((mine, kept), &hold) in next
            .sliders
            .values_mut()
            .into_iter()
            .zip(self.sliders.values())
            .zip(&holds.sliders)
        {
            if hold {
                *mine = kept;
            }
        }
        let exact = [
            holds.land == Hold::Exact,
            holds.place == Hold::Exact,
            holds.climate == Hold::Exact,
            holds.sky,
            holds.life,
            holds.game == Hold::Exact,
        ];
        for ((mine, kept), hold) in next.roots.iter_mut().zip(self.roots).zip(exact) {
            if hold {
                *mine = kept;
            }
        }
        next
    }

    /// The four kinds of `next`: this recipe's own where `holds` keeps them,
    /// the others drawn to fit those.
    fn fit(&self, next: &mut Self, holds: &Holds) {
        let mut rng = ChaCha8Rng::seed_from_u64(next.seed ^ FIT_SALT);
        let [land, place, biome] =
            [holds.land, holds.place, holds.climate].map(|hold| hold != Hold::Roll);
        let theme = if holds.theme {
            self.theme
        } else {
            let weight = |theme: ThemeArchetype| {
                let on_land = if land { self.land.suits(theme) } else { 1 };
                let as_place = match (place, land) {
                    (true, true) => self.place.suits(theme, self.land),
                    (true, false) => LandKind::ALL
                        .iter()
                        .map(|&land| self.place.suits(theme, land))
                        .max()
                        .unwrap_or(0),
                    (false, _) => 1,
                };
                let at_home = !biome || theme_biomes(theme).contains(&self.biome);
                on_land * as_place * if at_home { 6 } else { 1 }
            };
            pick_weighted(&ThemeArchetype::ALL, weight, &mut rng).unwrap_or(next.theme)
        };
        next.theme = theme;
        next.land = if land {
            self.land
        } else {
            let weight = |land: LandKind| {
                let grounds = !place || self.place.suits(theme, land) > 0;
                let knows = !biome || land.knows(self.biome);
                land.suits(theme) * u32::from(grounds) * u32::from(knows)
            };
            pick_weighted(&LandKind::ALL, weight, &mut rng).unwrap_or(next.land)
        };
        next.biome = if biome {
            self.biome
        } else {
            next.climate(&mut rng)
        };
        next.place = if place {
            self.place
        } else {
            let weight = |place: PlaceKind| place.suits(theme, next.land);
            pick_weighted(&PlaceKind::ALL, weight, &mut rng).unwrap_or(PlaceKind::Village)
        };
    }

    /// Whether some seed could draw its kinds together: a place its land has
    /// ground for and its people build, in a climate that is theirs.
    pub fn fits(&self) -> bool {
        self.place.suits(self.theme, self.land) > 0
            && self.land.knows(self.biome)
            && theme_biomes(self.theme).contains(&self.biome)
    }

    /// A climate for its theme on its land, one in seven a strange one.
    fn climate(&self, rng: &mut ChaCha8Rng) -> BiomeArchetype {
        let at_home = unit_f32(rng) >= SURREAL;
        let own = theme_biomes(self.theme);
        let weight = |biome: BiomeArchetype| {
            u32::from(self.land.knows(biome) && (own.contains(&biome) == at_home))
        };
        pick_weighted(&BiomeArchetype::ALL, weight, rng).unwrap_or(own[0])
    }

    /// This recipe with `aspect` drawn from `seed`, and its kinds as they
    /// are: the one line rolled anew.
    pub fn redrawn(mut self, aspect: Aspect, seed: u64) -> Self {
        self.roots[aspect as usize] = seed;
        self
    }

    /// The recipe as one line of text, which [`Self::read`] reads back the
    /// same: `151`, or `151:land=terraces,settled=0.8`.
    pub fn line(&self) -> String {
        self.said(false)
    }

    /// [`Self::line`] with every line said, its seed's own as well: what a
    /// record keeps, for a release whose seeds draw something else.
    pub fn line_in_full(&self) -> String {
        self.said(true)
    }

    fn said(&self, in_full: bool) -> String {
        use std::fmt::Write;
        let own = Self::for_seed(self.seed);
        let mut line = self.seed.to_string();
        let mut say = |name: &str, value: &dyn std::fmt::Display| {
            let mark = if line.contains(':') { ',' } else { ':' };
            let _ = write!(line, "{mark}{name}={value}");
        };
        if in_full || self.land != own.land {
            say("land", &word(self.land));
        }
        if in_full || self.place != own.place {
            say("place", &word(self.place));
        }
        if in_full || self.theme != own.theme {
            say("theme", &word(self.theme));
        }
        if in_full || self.biome != own.biome {
            say("climate", &word(self.biome));
        }
        if in_full || self.game != own.game {
            say("game", &word(self.game));
        }
        let dials = self.sliders.values().into_iter().zip(own.sliders.values());
        for (name, (mine, own)) in Sliders::NAMES.into_iter().zip(dials) {
            if in_full || mine != own {
                say(name, &mine);
            }
        }
        for (aspect, root) in Aspect::ALL.into_iter().zip(self.roots) {
            if root != self.seed {
                say(aspect.seed_name(), &root);
            }
        }
        line
    }

    /// The recipe a line of text says ([`Self::line`]).
    pub fn read(line: &str) -> Result<Self, String> {
        let (seed, lines) = line.split_once(':').unwrap_or((line, ""));
        let seed = seed.trim();
        let seed = seed
            .parse()
            .map_err(|_| format!("{seed:?} is no seed, a whole number"))?;
        Self::for_seed(seed).with(lines)
    }

    /// This recipe with some of its lines said: `land=terraces,settled=0.8`.
    /// A line is `land`, `place`, `theme`, `climate`, `game` or a slider's
    /// name, its value as the kind is written in the code, large or small.
    ///
    /// What is said need not fit what is not: a harbour front asked for in a
    /// gorge is laid out on what ground there is.
    pub fn with(mut self, lines: &str) -> Result<Self, String> {
        fn find<T: Copy + std::fmt::Debug>(all: &[T], word: &str) -> Result<T, String> {
            all.iter()
                .copied()
                .find(|&one| self::word(one) == plain(word))
                .ok_or_else(|| format!("{word:?} is none of {all:?}"))
        }
        for line in lines.split(',').map(str::trim).filter(|l| !l.is_empty()) {
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| format!("{line:?} is no `name=value`"))?;
            let (key, value) = (key.trim(), value.trim());
            let dial = || match value.parse::<f32>() {
                Ok(dial) if (0.0..=1.0).contains(&dial) => Ok(dial),
                _ => Err(format!("{key} goes from 0 to 1, not {value:?}")),
            };
            match key {
                "land" => self.land = find(&LandKind::ALL, value)?,
                "place" => self.place = find(&PlaceKind::ALL, value)?,
                "theme" => self.theme = find(&ThemeArchetype::ALL, value)?,
                "climate" => self.biome = find(&BiomeArchetype::ALL, value)?,
                "game" => self.game = find(&Game::ALL, value)?,
                "settled" => self.sliders.settled = dial()?,
                "dramatic" => self.sliders.dramatic = dial()?,
                "ancient" => self.sliders.ancient = dial()?,
                "strange" => self.sliders.strange = dial()?,
                "lively" => self.sliders.lively = dial()?,
                _ => {
                    let aspect = Aspect::ALL
                        .into_iter()
                        .find(|aspect| aspect.seed_name() == key)
                        .ok_or_else(|| format!("a recipe has no line {key:?}"))?;
                    self.roots[aspect as usize] = value
                        .parse()
                        .map_err(|_| format!("{key} is a whole number, not {value:?}"))?;
                }
            }
        }
        Ok(self)
    }

    /// The seed `aspect` was rolled with, unmixed: for a deriver that salts
    /// its own stream.
    pub fn root(&self, aspect: Aspect) -> u64 {
        self.roots[aspect as usize]
    }

    /// The seed `aspect` is drawn from.
    pub fn seed_of(&self, aspect: Aspect) -> u64 {
        // splitmix's last steps: whole numbers mixed, the same everywhere.
        let mut z = self.root(aspect) ^ aspect.salt();
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// How far the years have worn its buildings, as the ruin pass reads an
    /// escalation: most worlds stand whole, an ancient one leans and
    /// settles, and a ruin is one.
    pub fn wear(&self) -> f32 {
        if self.place == PlaceKind::Ruins {
            0.85
        } else if self.sliders.ancient > 0.78 {
            0.5
        } else {
            0.1
        }
    }

    /// The scene its palette, its weather, its plants and its sounds are
    /// drawn for. No world of it is at war: its walls' age is
    /// [`Self::wear`]'s.
    pub fn scene(&self) -> SceneCharacter {
        // The first three draws a seed always made: a climate's colours, and
        // an hour of its sky.
        let draws = |aspect: Aspect| {
            let mut rng = ChaCha8Rng::seed_from_u64(self.root(aspect));
            let hue = unit_f32(&mut rng) * 360.0;
            (hue, signed_unit_f32(&mut rng), signed_unit_f32(&mut rng))
        };
        let (base_hue_deg, temperature, _) = draws(Aspect::Climate);
        let (_, _, time_of_day_bias) = draws(Aspect::Sky);
        let Sliders {
            settled, ancient, ..
        } = self.sliders;
        SceneCharacter {
            base_hue_deg,
            temperature,
            time_of_day_bias,
            landform: self.land.landform(),
            biome: self.biome,
            theme: self.theme,
            prosperity: (0.25 + 0.75 * settled - 0.25 * ancient).clamp(0.05, 0.98),
            escalation: 0.1,
        }
    }
}

/// How a kind is written in a line: its name, small and in one word.
pub(super) fn word<T: std::fmt::Debug>(kind: T) -> String {
    plain(&format!("{kind:?}"))
}

pub(super) fn plain(word: &str) -> String {
    word.to_lowercase().replace(['_', '-', ' '], "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    /// Variety is what an unsaved world is for (owner, 2026-12-27): over a
    /// thousand seeds every theme, land, place and climate is met, none of
    /// them in more than a quarter of the worlds.
    #[test]
    fn a_thousand_worlds_differ() {
        fn shares<T: std::hash::Hash + Eq + std::fmt::Debug>(
            what: impl Iterator<Item = T>,
            all: usize,
            most: usize,
        ) {
            let mut met: HashMap<T, usize> = HashMap::new();
            for one in what {
                *met.entry(one).or_default() += 1;
            }
            assert_eq!(met.len(), all, "some are never met: {met:?}");
            for (one, n) in &met {
                assert!((8..=most).contains(n), "{one:?} is met {n} times");
            }
        }
        let all: Vec<Recipe> = (0..1000).map(Recipe::for_seed).collect();
        shares(all.iter().map(|r| r.theme), 24, 80);
        shares(all.iter().map(|r| r.land), 10, 200);
        shares(all.iter().map(|r| r.place), 10, 250);
        shares(all.iter().map(|r| r.biome), 14, 150);
        let whole: HashSet<_> = all.iter().map(|r| (r.theme, r.land, r.place)).collect();
        assert!(whole.len() > 500, "{} kinds of world", whole.len());
    }

    /// No world stands a place where its land has no ground for it, nor a
    /// climate its land cannot have.
    #[test]
    fn the_parts_fit_each_other() {
        for seed in 0..2000 {
            let recipe = Recipe::for_seed(seed);
            assert!(
                recipe.place.suits(recipe.theme, recipe.land) > 0,
                "{recipe:?}"
            );
            assert!(recipe.land.knows(recipe.biome), "{recipe:?}");
        }
    }

    /// Every second world has a game, every kind of it is met, and a land's
    /// other lines are what they were without one.
    #[test]
    fn every_second_world_has_a_game() {
        let mut met: HashMap<Game, usize> = HashMap::new();
        for seed in 0..2000 {
            *met.entry(Recipe::for_seed(seed).game).or_default() += 1;
        }
        assert_eq!(met.len(), Game::ALL.len(), "{met:?}");
        assert!((900..=1100).contains(&met[&Game::None]), "{met:?}");
        assert!(met.values().all(|&n| n >= 80), "{met:?}");
        let from = Recipe::for_seed(3).with("game=climb").unwrap();
        let held = |game| Holds {
            game,
            ..Holds::default()
        };
        for seed in 0..50 {
            let kind = from.rolled(seed, &held(Hold::Kind));
            let exact = from.rolled(seed, &held(Hold::Exact));
            assert_eq!((kind.game, exact.game), (Game::Climb, Game::Climb));
            assert_eq!(exact.root(Aspect::Game), from.root(Aspect::Game));
            assert_eq!(kind.root(Aspect::Game), seed);
        }
        let none = Recipe::for_seed(3).with("game=none").unwrap();
        assert_eq!(none.rolled(8, &held(Hold::Kind)).game, Game::None);
    }

    /// Each aspect has a seed of its own.
    #[test]
    fn the_aspects_draw_apart() {
        let recipe = Recipe::for_seed(7);
        let seeds: HashSet<u64> = Aspect::ALL.iter().map(|&a| recipe.seed_of(a)).collect();
        assert_eq!(seeds.len(), Aspect::ALL.len());
        for (i, aspect) in Aspect::ALL.into_iter().enumerate() {
            assert_eq!(aspect as usize, i);
        }
    }

    /// A roll keeps what is held and draws the rest; with nothing held it is
    /// the seed's own recipe.
    #[test]
    fn a_roll_keeps_what_is_held() {
        let from = Recipe::for_seed(151)
            .with("land=terraces,settled=0.9")
            .unwrap();
        for seed in 200..400 {
            assert_eq!(from.rolled(seed, &Holds::default()), Recipe::for_seed(seed));
            let holds = Holds {
                land: Hold::Exact,
                climate: Hold::Kind,
                sky: true,
                sliders: [true, false, false, false, false],
                ..Holds::default()
            };
            let next = from.rolled(seed, &holds);
            assert_eq!((next.land, next.biome), (from.land, from.biome));
            assert_eq!(next.seed_of(Aspect::Land), from.seed_of(Aspect::Land));
            assert_eq!(next.seed_of(Aspect::Sky), from.seed_of(Aspect::Sky));
            assert_ne!(next.seed_of(Aspect::Climate), from.seed_of(Aspect::Climate));
            assert_ne!(next.seed_of(Aspect::Place), from.seed_of(Aspect::Place));
            assert_eq!(next.sliders.settled, 0.9);
            assert_eq!(next.sliders.lively, Recipe::for_seed(seed).sliders.lively);
            assert_eq!(
                next.scene().time_of_day_bias,
                from.scene().time_of_day_bias,
                "the same hour"
            );
        }
        let more = from.rolled(9, &Holds::KINDS);
        assert_eq!(
            (more.land, more.place, more.theme, more.biome, more.sliders),
            (from.land, from.place, from.theme, from.biome, from.sliders)
        );
        assert_ne!(more.seed_of(Aspect::Land), from.seed_of(Aspect::Land));
    }

    /// What is rolled round a held line fits it, whichever one it is: a
    /// harbour front is never put in a gorge, and all else stays varied.
    #[test]
    fn a_roll_fits_what_is_held() {
        for place in PlaceKind::ALL {
            let mut from = Recipe::for_seed(3);
            from.place = place;
            let holds = Holds {
                place: Hold::Kind,
                ..Holds::default()
            };
            let all: Vec<Recipe> = (0..300).map(|seed| from.rolled(seed, &holds)).collect();
            for next in &all {
                assert_eq!(next.place, place);
                assert!(next.place.suits(next.theme, next.land) > 0, "{next:?}");
                assert!(next.land.knows(next.biome), "{next:?}");
            }
            let themes: HashSet<_> = all.iter().map(|r| r.theme).collect();
            // A farm is built by five of them.
            assert!(themes.len() > 4, "{place:?}: {} themes", themes.len());
        }
        for land in LandKind::ALL {
            for theme in ThemeArchetype::ALL {
                let mut from = Recipe::for_seed(3);
                (from.land, from.theme) = (land, theme);
                let holds = Holds {
                    land: Hold::Kind,
                    theme: true,
                    ..Holds::default()
                };
                let next = from.rolled(77, &holds);
                assert_eq!((next.land, next.theme), (land, theme));
                assert!(next.place.suits(theme, land) > 0, "{next:?}");
                assert!(land.knows(next.biome), "{next:?}");
            }
        }
    }

    /// A recipe is written as a line and read back as it was, whatever was
    /// kept, set or rolled; and a line that says nonsense is refused.
    #[test]
    fn a_recipe_reads_back_from_its_line() {
        assert_eq!(Recipe::for_seed(151).line(), "151");
        let mut recipe = Recipe::for_seed(151);
        for seed in 0..300 {
            let holds = Holds {
                land: [Hold::Roll, Hold::Kind, Hold::Exact][seed as usize % 3],
                theme: seed % 5 == 0,
                life: seed % 2 == 0,
                game: [Hold::Exact, Hold::Roll, Hold::Kind][seed as usize % 3],
                sliders: [seed % 7 == 0; 5],
                ..Holds::default()
            };
            recipe = recipe.rolled(seed, &holds);
            if seed % 11 == 0 {
                recipe = recipe.redrawn(Aspect::Place, u64::MAX - seed);
                recipe.sliders.strange = 0.35;
            }
            let line = recipe.line();
            assert_eq!(Recipe::read(&line), Ok(recipe), "{line}");
            assert!(line.len() <= MAX_LINE, "{} long: {line}", line.len());
            let full = recipe.line_in_full();
            assert_eq!(Recipe::read(&full), Ok(recipe), "{full}");
            assert!(full.len() <= MAX_LINE, "{} long: {full}", full.len());
        }
        for wrong in [
            "",
            "x",
            "7:land",
            "7:land=moon",
            "7:game=chess",
            "7:settled=2",
            "7:sky-seed=-1",
        ] {
            assert!(Recipe::read(wrong).is_err(), "{wrong:?}");
        }
    }
}
