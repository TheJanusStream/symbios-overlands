//! Who lives in a seeded world (#2160): people where there are streets, the animals
//! they keep about their houses, and the wild ones its climate has, each at home
//! where one of its kind would be.
//!
//! A home is a point ([`GeneratorKind::Inhabitants`]); the game reads the ground
//! about it as it was built, and has them go round houses and trees there. So what is
//! decided here is no more than who and whereabouts: [`choose`] draws them from what
//! the theme keeps ([`kept_by`]) and the climate has ([`wild_in`]), and finds each a
//! place on the ground as one walks it ([`Afoot`]).
//!
//! The first herds are put where a visitor looks who has just arrived: a world with
//! animals behind the hill has none for whoever does not climb it.

use crate::pds::generator::{Generator, GeneratorKind, Placement};
use crate::pds::life::{InhabitantsParams, PEOPLE};
use crate::pds::types::{Fp, Fp3, Fp4, TransformData};
use crate::room::afoot::{Afoot, Under};
use crate::room::land::Roll;
use crate::room::siting::TerrainProbe;
use crate::room::town::Town;
use crate::room::woods::Grove;
use crate::seeded::names::LIFE;
use crate::seeded::{BiomeArchetype, PlaceKind, Recipe, ThemeArchetype};

/// Where one of a kind is at home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Haunt {
    /// In the streets and on the squares.
    Streets,
    /// Beside the houses.
    Yard,
    /// Open grass near the place.
    Pasture,
    /// Open land away from the houses.
    Wild,
    /// Under the trees and at their edge.
    Wood,
    /// Dry land by the water.
    Shore,
    /// On the water, not far from land.
    Water,
}

/// One kind that may live somewhere.
#[derive(Clone, Copy, Debug)]
struct Kind {
    who: &'static str,
    /// How many, at the least and the most.
    count: (u32, u32),
    haunt: Haunt,
    /// One more of another kind that goes with them: a cock with his hens.
    with: Option<&'static str>,
    /// How many times as large as its kind is.
    scale: f32,
}

const fn kind(who: &'static str, least: u32, most: u32, haunt: Haunt) -> Kind {
    Kind {
        who,
        count: (least, most),
        haunt,
        with: None,
        scale: 1.0,
    }
}

impl Kind {
    const fn with(self, with: &'static str) -> Self {
        Self {
            with: Some(with),
            ..self
        }
    }

    const fn large(self, scale: f32) -> Self {
        Self { scale, ..self }
    }
}

use Haunt::{Pasture, Shore, Streets, Water, Wild, Wood, Yard};

/// What people of `theme` keep, and what lives beside them.
fn kept_by(theme: ThemeArchetype) -> Vec<Kind> {
    use ThemeArchetype as T;
    const HENS: Kind = kind("hen", 4, 7, Yard).with("rooster");
    const CAT: Kind = kind("house cat", 1, 2, Yard);
    const DOG: Kind = kind("retriever", 1, 1, Streets);
    const CORGI: Kind = kind("corgi", 1, 2, Streets);
    const SPARROWS: Kind = kind("songbird", 5, 8, Yard);
    const RAVENS: Kind = kind("raven", 3, 5, Yard);
    match theme {
        T::AncientClassical => vec![
            kind("goat", 4, 7, Pasture),
            kind("sheep", 5, 9, Pasture),
            kind("donkey", 1, 2, Yard),
            kind("peacock", 2, 3, Yard),
            kind("horse", 2, 3, Pasture),
            CAT,
        ],
        T::Medieval => vec![
            kind("cow", 3, 6, Pasture),
            kind("sheep", 6, 9, Pasture),
            kind("pig", 3, 4, Yard),
            kind("horse", 2, 3, Pasture),
            kind("goose", 4, 6, Yard),
            kind("goat", 3, 5, Pasture),
            HENS,
            CAT,
            DOG,
        ],
        T::Nordic => vec![
            kind("highland cow", 3, 5, Pasture),
            kind("sheep", 6, 9, Pasture),
            kind("goat", 3, 6, Pasture),
            kind("pony", 2, 4, Pasture),
            HENS,
            RAVENS,
            CAT,
        ],
        T::FeudalJapan => vec![
            kind("fallow deer", 4, 6, Pasture),
            kind("crane", 3, 4, Shore),
            kind("crane", 2, 3, Pasture),
            kind("duck", 4, 6, Water),
            CAT,
            HENS,
            SPARROWS,
        ],
        T::Mesoamerican => vec![
            kind("llama", 4, 6, Pasture),
            kind("macaw", 3, 5, Yard),
            kind("parrot", 3, 5, Yard),
            kind("iguana", 3, 4, Yard),
            kind("pig", 2, 4, Yard),
        ],
        T::ModernCity => vec![
            DOG,
            CORGI,
            CAT,
            SPARROWS,
            RAVENS,
            kind("duck", 4, 6, Water),
            kind("squirrel", 2, 3, Yard),
        ],
        T::Suburban => vec![
            DOG,
            CORGI,
            CAT,
            SPARROWS,
            kind("rabbit", 3, 5, Pasture),
            kind("squirrel", 2, 4, Yard),
            kind("hedgehog", 1, 2, Yard),
            kind("duck", 4, 6, Water),
        ],
        T::RuralFarmland => vec![
            kind("cow", 5, 9, Pasture),
            kind("sheep", 7, 11, Pasture),
            kind("horse", 2, 4, Pasture),
            kind("pig", 3, 6, Yard),
            kind("goat", 3, 5, Pasture),
            kind("goose", 4, 6, Yard),
            kind("donkey", 1, 2, Pasture),
            HENS,
            HENS,
            CAT,
            DOG,
        ],
        T::IndustrialPark => vec![
            CAT,
            RAVENS,
            kind("magpie", 2, 4, Yard),
            kind("raccoon", 2, 3, Yard),
            DOG,
        ],
        T::CoastalResort => vec![
            kind("flamingo", 5, 8, Shore),
            kind("cockatoo", 3, 4, Yard),
            kind("parrot", 3, 5, Yard),
            kind("iguana", 2, 3, Yard),
            DOG,
            CAT,
        ],
        T::Roadside => vec![
            DOG,
            RAVENS,
            kind("raccoon", 2, 3, Yard),
            kind("cow", 4, 6, Pasture),
            CAT,
        ],
        T::CivicCampus => vec![
            kind("squirrel", 3, 5, Yard),
            SPARROWS,
            CORGI,
            kind("rabbit", 3, 6, Pasture),
            kind("duck", 4, 7, Water),
            kind("magpie", 2, 3, Yard),
        ],
        T::SportsRec => vec![
            DOG,
            CORGI,
            SPARROWS,
            kind("magpie", 2, 4, Yard),
            kind("goose", 4, 7, Pasture),
            kind("pony", 2, 4, Pasture),
        ],
        T::Cyberpunk => vec![
            CAT,
            RAVENS,
            kind("raccoon", 2, 3, Yard),
            DOG,
            kind("sun crow", 2, 3, Yard),
        ],
        T::Steampunk => vec![
            kind("horse", 2, 4, Pasture),
            kind("donkey", 1, 2, Yard),
            CAT,
            RAVENS,
            DOG,
            HENS,
        ],
        T::Solarpunk => vec![
            HENS,
            kind("goat", 3, 5, Pasture),
            kind("peacock", 2, 3, Yard),
            kind("rabbit", 4, 6, Pasture),
            kind("butterfly", 4, 6, Yard).large(1.6),
            kind("sheep", 5, 8, Pasture),
            kind("duck", 4, 6, Water),
        ],
        T::SpaceOutpost => vec![
            CAT,
            kind("dragonet", 2, 4, Yard),
            kind("gecko", 3, 5, Yard).large(3.0),
            kind("ladybird", 3, 5, Pasture).large(5.0),
            DOG,
        ],
        T::Fantasy => vec![
            kind("unicorn", 2, 4, Pasture),
            kind("wolpertinger", 3, 5, Pasture),
            kind("dragonet", 2, 4, Yard),
            kind("qilin", 1, 2, Pasture),
            kind("pegasus", 2, 3, Pasture),
            kind("griffin", 1, 2, Wild),
            kind("butterfly", 4, 6, Pasture).large(3.0),
        ],
        T::GothicHorror => vec![
            RAVENS,
            RAVENS,
            CAT,
            kind("mouse-eared bat", 3, 5, Yard),
            kind("three-headed hound", 1, 1, Wild),
            kind("eagle owl", 1, 2, Yard),
        ],
        T::AlienOrganic => vec![
            kind("ladybird", 3, 5, Pasture).large(8.0),
            kind("praying mantis", 1, 3, Pasture).large(7.0),
            kind("butterfly", 3, 6, Pasture).large(6.0),
            kind("axolotl", 3, 5, Shore).large(6.0),
            kind("grasshopper", 3, 5, Pasture).large(7.0),
            kind("hydra", 1, 1, Wild),
        ],
        T::AlienMonolithic => vec![
            kind("scarab", 3, 5, Pasture).large(8.0),
            kind("scorpion", 1, 3, Wild).large(7.0),
            kind("eastern dragon", 1, 1, Wild),
            kind("qilin", 2, 3, Pasture),
            kind("sun crow", 3, 4, Yard),
        ],
        T::PostApoc => vec![
            RAVENS,
            DOG,
            kind("raccoon", 2, 3, Yard),
            kind("scorpion", 2, 3, Pasture).large(4.0),
            kind("goat", 3, 5, Pasture),
            HENS,
        ],
        T::WildWest => vec![
            kind("cow", 5, 8, Pasture),
            kind("horse", 3, 5, Pasture),
            kind("donkey", 1, 2, Yard),
            HENS,
            DOG,
            RAVENS,
        ],
        T::Pirate => vec![
            kind("parrot", 3, 5, Yard),
            kind("macaw", 2, 4, Yard),
            kind("goat", 3, 5, Pasture),
            kind("iguana", 2, 4, Shore),
            kind("tortoise", 2, 3, Shore),
            HENS,
            CAT,
        ],
    }
}

/// What lives in the open in `biome`.
fn wild_in(biome: BiomeArchetype) -> Vec<Kind> {
    use BiomeArchetype as B;
    const DUCKS: Kind = kind("duck", 4, 7, Water);
    const SWANS: Kind = kind("swan", 2, 3, Water);
    match biome {
        B::Lush => vec![
            kind("red deer", 4, 7, Wild),
            kind("hare", 3, 4, Wild),
            kind("fox", 1, 2, Wood),
            kind("wild boar", 3, 6, Wood),
            kind("heron", 2, 3, Shore),
            DUCKS,
            SWANS,
        ],
        B::Arid => vec![
            kind("camel", 3, 5, Wild),
            kind("donkey", 2, 4, Wild),
            kind("gecko", 3, 5, Yard),
            kind("tortoise", 2, 3, Wild),
            kind("falcon", 1, 2, Wild),
            kind("scorpion", 2, 3, Yard).large(2.0),
        ],
        B::Alpine => vec![
            kind("goat", 5, 8, Wild),
            kind("marten", 1, 2, Wood),
            kind("golden eagle", 1, 2, Wild),
            kind("hare", 2, 4, Wild),
            kind("snow leopard", 1, 1, Wild),
            kind("red deer", 3, 5, Wild),
        ],
        B::Volcanic => vec![
            kind("komodo dragon", 2, 3, Wild),
            kind("salamander", 3, 5, Shore).large(2.0),
            kind("iguana", 3, 5, Shore),
            kind("basilisk", 1, 2, Wild),
            kind("goat", 3, 5, Wild),
        ],
        B::Coastal => vec![
            kind("heron", 2, 3, Shore),
            kind("otter", 2, 4, Shore),
            kind("goose", 5, 8, Shore),
            kind("tortoise", 2, 3, Shore),
            kind("rabbit", 4, 7, Wild),
            DUCKS,
            SWANS,
        ],
        B::Tundra => vec![
            kind("reindeer", 6, 9, Wild),
            kind("snowy owl", 1, 2, Wild),
            kind("wolf", 3, 5, Wild),
            kind("hare", 3, 4, Wild),
            kind("goose", 5, 8, Shore),
        ],
        B::Jungle => vec![
            kind("elephant", 3, 5, Wild),
            kind("tiger", 1, 2, Wood),
            kind("macaw", 4, 6, Wood),
            kind("leopard", 1, 1, Wood),
            kind("crocodile", 1, 3, Shore),
            kind("fruit bat", 3, 5, Wood),
            kind("flamingo", 5, 8, Shore),
        ],
        B::TemperateForest => vec![
            kind("red deer", 4, 6, Wood),
            kind("fallow deer", 5, 8, Wild),
            kind("wild boar", 3, 6, Wood),
            kind("brown bear", 1, 1, Wood),
            kind("fox", 1, 2, Wood),
            kind("badger", 2, 3, Wood),
            kind("squirrel", 3, 4, Wood),
            DUCKS,
        ],
        B::Boreal => vec![
            kind("moose", 1, 3, Wild),
            kind("brown bear", 1, 2, Wood),
            kind("wolf", 3, 5, Wood),
            kind("red deer", 3, 5, Wood),
            kind("eagle owl", 1, 2, Wood),
            kind("beaver", 2, 3, Shore),
            SWANS,
        ],
        B::Wetland => vec![
            kind("crane", 3, 5, Shore),
            kind("heron", 2, 3, Shore),
            kind("flamingo", 5, 9, Shore),
            kind("beaver", 2, 4, Shore),
            kind("crocodile", 1, 2, Shore),
            kind("otter", 2, 3, Shore),
            DUCKS,
            SWANS,
        ],
        B::Meadow => vec![
            kind("fallow deer", 5, 8, Wild),
            kind("horse", 4, 6, Wild),
            kind("rabbit", 5, 8, Wild),
            kind("hare", 3, 4, Wild),
            kind("butterfly", 4, 6, Pasture).large(1.6),
            kind("fox", 1, 1, Wild),
            DUCKS,
        ],
        B::Savanna => vec![
            kind("zebra", 5, 8, Wild),
            kind("giraffe", 2, 4, Wild),
            kind("elephant", 3, 5, Wild),
            kind("lioness", 3, 5, Wild).with("lion"),
            kind("rhinoceros", 1, 3, Wild),
            kind("hippopotamus", 2, 4, Shore),
            kind("flamingo", 6, 9, Shore),
        ],
        B::Badlands => vec![
            kind("bison", 4, 7, Wild),
            kind("goat", 4, 6, Wild),
            kind("horse", 3, 5, Wild),
            kind("white-headed eagle", 1, 2, Wild),
            kind("fox", 1, 2, Wild),
            kind("tortoise", 2, 3, Wild),
        ],
        B::Glacial => vec![
            kind("penguin", 7, 11, Shore),
            kind("penguin", 6, 10, Wild),
            kind("polar bear", 1, 2, Wild),
            kind("snowy owl", 1, 2, Wild),
            kind("reindeer", 4, 6, Wild),
        ],
    }
}

/// What went from the world long ago, and is still about in the strangest of them.
fn long_gone(biome: BiomeArchetype) -> Vec<Kind> {
    use BiomeArchetype as B;
    match biome {
        B::Tundra | B::Glacial | B::Alpine | B::Boreal => vec![
            kind("mammoth", 3, 5, Wild),
            kind("sabre-toothed cat", 1, 3, Wild),
        ],
        B::Coastal | B::Wetland => vec![
            kind("spinosaurus", 1, 1, Shore),
            kind("pteranodon", 3, 5, Shore),
            kind("brachiosaurus", 2, 3, Wild),
            kind("parasaurolophus", 4, 6, Wild),
        ],
        _ => vec![
            kind("triceratops", 3, 5, Wild),
            kind("stegosaurus", 2, 3, Wild),
            kind("brachiosaurus", 2, 3, Wild),
            kind("parasaurolophus", 4, 6, Wild),
            kind("velociraptor", 3, 5, Wild),
            kind("tyrannosaurus", 1, 1, Wild),
            kind("ankylosaurus", 1, 3, Wild),
        ],
    }
}

/// How many people a place has out and about, of an evenly lively world.
fn people_of(place: PlaceKind, theme: ThemeArchetype) -> f32 {
    use ThemeArchetype as T;
    let most = match place {
        PlaceKind::MainStreet | PlaceKind::HarbourFront => 11.0,
        PlaceKind::Village | PlaceKind::Steps => 9.0,
        PlaceKind::Castle | PlaceKind::Crossroads | PlaceKind::Compound => 7.0,
        PlaceKind::Camp => 6.0,
        PlaceKind::Farm => 5.0,
        PlaceKind::Ruins => 2.5,
    };
    most * match theme {
        T::AlienOrganic | T::AlienMonolithic => 0.35,
        T::PostApoc | T::GothicHorror => 0.65,
        T::SpaceOutpost => 0.8,
        _ => 1.0,
    }
}

/// The most people of one home: more have a second one, in another street.
const HOUSEHOLD: u32 = 6;

/// The most animals of a world as lively as it gets, and of the quietest: each herd
/// is drawn anew for whoever comes near.
const ANIMALS: (f32, f32) = (14.0, 32.0);

/// How far off the landing an animal is that goes there (m): a visitor arrives there.
const CLEAR: f32 = 7.0;

/// How far from their home those go who live where a visitor looks first, against
/// others of their kind: they are to be seen there.
const STAYS: f32 = 0.55;

/// How far apart two homes lie (m).
const APART: f32 = 30.0;

/// What a world's inhabitants are chosen by.
pub(super) struct Asked<'a> {
    pub recipe: &'a Recipe,
    pub town: &'a Town,
    pub probe: &'a TerrainProbe,
    /// The ground as one walks it round all that stands.
    pub walked: &'a Afoot,
    pub woods: &'a [Grove],
    /// Its lakes, each its middle and half its width (m).
    pub lakes: &'a [([f32; 2], f32)],
    /// All that stands beside its houses, each its middle and its radius (m).
    pub stood: &'a [([f32; 2], f32)],
    /// What its inhabitants are drawn from.
    pub seed: u64,
}

/// A piece of inhabitants, sited.
#[derive(Clone, Debug)]
pub(super) struct Home {
    pub who: &'static str,
    pub count: u32,
    pub at: [f32; 2],
    pub roam: f32,
    pub scale: f32,
    pub seed: u64,
    /// The theme people are dressed for.
    pub dress: Option<ThemeArchetype>,
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dz) = (a[0] - b[0], a[1] - b[1]);
    (dx * dx + dz * dz).sqrt()
}

/// How far a home of `haunt` reaches (m).
fn roam(haunt: Haunt) -> f32 {
    match haunt {
        Streets => 34.0,
        Yard => 13.0,
        Pasture => 22.0,
        Wild => 32.0,
        Wood => 24.0,
        Shore => 18.0,
        Water => 16.0,
    }
}

/// The ground a world's homes are found on.
struct Ground<'a> {
    asked: &'a Asked<'a>,
    /// Points on foot from the arrival, and points on the water by the land.
    land: Vec<[f32; 2]>,
    water: Vec<[f32; 2]>,
    /// Which way a visitor looks who arrives, a unit vector.
    ahead: [f32; 2],
    homes: Vec<Home>,
}

impl<'a> Ground<'a> {
    fn of(asked: &'a Asked<'a>) -> Self {
        let Asked {
            walked,
            town,
            lakes,
            ..
        } = asked;
        let from = town.arrival.at;
        let reached = walked.reach(&[from], false);
        let mut land = Vec::new();
        let mut water = Vec::new();
        for p in walked.points() {
            match walked.under(p) {
                Under::Land if walked.far(&reached, p).is_some() => land.push(p),
                Under::Water => {
                    let near = |[x, z]: [f32; 2]| walked.under([p[0] + x, p[1] + z]) == Under::Land;
                    const BY: f32 = 12.0;
                    if [[BY, 0.0], [-BY, 0.0], [0.0, BY], [0.0, -BY]]
                        .into_iter()
                        .any(near)
                    {
                        water.push(p);
                    }
                }
                _ => {}
            }
        }
        water.extend(lakes.iter().map(|&(at, half)| {
            // Off its middle, to the side one comes from.
            let far = apart(at, from).max(1.0);
            [0, 1].map(|i| at[i] + (from[i] - at[i]) / far * half * 0.35)
        }));
        let to = town.arrival.toward;
        let far = apart(from, to).max(1.0);
        Self {
            asked,
            land,
            water,
            ahead: [0, 1].map(|i| (to[i] - from[i]) / far),
            homes: Vec::new(),
        }
    }

    /// How far `p` lies off the nearest house (m).
    fn off_houses(&self, p: [f32; 2]) -> f32 {
        let town = self.asked.town;
        town.plots
            .iter()
            .map(|plot| plot.lot.off(p))
            .chain([apart(town.landmark.frame.at, p) - town.landmark.room])
            .fold(f32::MAX, f32::min)
    }

    /// The share of the ground `wide` metres about `p` that one can walk on.
    fn open(&self, p: [f32; 2], wide: f32) -> f32 {
        const ROUND: [[f32; 2]; 8] = [
            [1.0, 0.0],
            [0.7, 0.7],
            [0.0, 1.0],
            [-0.7, 0.7],
            [-1.0, 0.0],
            [-0.7, -0.7],
            [0.0, -1.0],
            [0.7, -0.7],
        ];
        let free = [0.5, 1.0]
            .into_iter()
            .flat_map(|part| ROUND.map(|[x, z]| [p[0] + x * wide * part, p[1] + z * wide * part]))
            .filter(|&at| self.asked.walked.under(at) == Under::Land)
            .count();
        free as f32 / 16.0
    }

    /// How far `p` lies from any water (m).
    fn off_water(&self, p: [f32; 2]) -> f32 {
        self.asked
            .lakes
            .iter()
            .map(|&(at, half)| (apart(at, p) - half).max(0.0))
            .fold(self.asked.probe.shore_distance(p), f32::min)
    }

    /// Whether a visitor who arrives sees who stands at `p`, `far` metres off: no
    /// hill, no house and nothing else large between.
    fn is_seen(&self, p: [f32; 2], far: f32) -> bool {
        let Asked {
            town, probe, stood, ..
        } = self.asked;
        let from = town.arrival.at;
        let (eye, head) = (
            probe.height_between(from) + 1.7,
            probe.height_between(p) + 1.0,
        );
        let steps = (far / 2.0).ceil().max(1.0) as usize;
        (1..steps).all(|k| {
            let t = k as f32 / steps as f32;
            let at = [0, 1].map(|i| from[i] + (p[i] - from[i]) * t);
            // Grass stands on every edge.
            let grass = if t * far > 3.0 { 0.6 } else { 0.0 };
            probe.height_between(at) + grass < eye + (head - eye) * t
                && town.plots.iter().all(|plot| plot.lot.off(at) > 0.0)
                && stood
                    .iter()
                    .all(|&(there, wide)| wide < 0.8 || apart(there, at) > 0.7 * wide)
        })
    }

    /// Whether one of `haunt` is at home at `p`, `far` metres from the arrival, who
    /// goes `roam` metres from there.
    fn suits(&self, haunt: Haunt, p: [f32; 2], far: f32, roam: f32) -> bool {
        if haunt != Streets && haunt != Yard && far < roam + CLEAR {
            return false;
        }
        match haunt {
            // Those are found along the streets.
            Streets => far < 130.0,
            Yard => far < 110.0 && (2.0..22.0).contains(&self.off_houses(p)),
            Pasture => far < 130.0 && self.off_houses(p) > 9.0 && self.open(p, 14.0) > 0.8,
            Wild => {
                (32.0..210.0).contains(&far)
                    && self.off_houses(p) > 30.0
                    && self.open(p, 18.0) > 0.7
            }
            Wood => {
                let edge = |grove: &Grove| apart(grove.at, p) - grove.radius;
                (24.0..210.0).contains(&far)
                    && self.off_houses(p) > 20.0
                    && self.asked.woods.iter().any(|grove| edge(grove) < 6.0)
            }
            Shore => far < 200.0 && self.off_water(p) < 9.0,
            Water => far < 190.0,
        }
    }

    /// A home for one of `haunt`, `seen` where a visitor looks who arrives.
    fn home(&self, haunt: Haunt, seen: bool, roll: &mut Roll) -> Option<[f32; 2]> {
        let from = self.asked.town.arrival.at;
        let streets: Vec<[f32; 2]>;
        let ground = match haunt {
            Water => &self.water,
            Streets => {
                let town = self.asked.town;
                let along = town.streets.iter().flat_map(|street| {
                    street.line.windows(2).flat_map(|two| {
                        let steps = (apart(two[0], two[1]) / 8.0).ceil().max(1.0) as usize;
                        (0..=steps).map(move |k| {
                            let t = k as f32 / steps as f32;
                            [0, 1].map(|i| two[0][i] + (two[1][i] - two[0][i]) * t)
                        })
                    })
                });
                let squares = town.squares.iter().map(|square| square.frame.at);
                streets = squares.chain(along).collect();
                if streets.is_empty() {
                    &self.land
                } else {
                    &streets
                }
            }
            _ => &self.land,
        };
        // Nobody's home is another's; and people have more than one street.
        let gap = if haunt == Streets { 24.0 } else { APART };
        let roam = roam(haunt) * if seen { STAYS } else { 1.0 };
        // Where they are best seen: people from nearer than a herd.
        let best_off = if haunt == Streets {
            22.0
        } else {
            (roam + CLEAR).max(30.0)
        };
        let mut best: Option<(f32, [f32; 2])> = None;
        for &p in ground {
            let far = apart(p, from);
            // Drawn for each alike, so that no test of one moves the next one's.
            let draw = roll.unit();
            let mut liked = draw;
            if seen {
                let on = (0..2)
                    .map(|i| (p[i] - from[i]) * self.ahead[i])
                    .sum::<f32>();
                let near = 1.0 - ((far - best_off) / 60.0).abs().min(1.0);
                liked = 0.4 * draw + 3.0 * near + (on / far.max(1.0)).max(0.0);
                if on > 0.9 * far && far > 9.0 && far < 90.0 && self.is_seen(p, far) {
                    liked += 2.0;
                }
            } else {
                liked += 0.5 * (1.0 - far / 210.0);
            }
            if best.is_some_and(|(most, _)| liked <= most)
                || !self.suits(haunt, p, far, roam)
                || self.homes.iter().any(|home| apart(home.at, p) < gap)
            {
                continue;
            }
            best = Some((liked, p));
        }
        best.map(|(_, at)| at)
    }

    /// Settles `count` of `kind`, and who goes with them; whether they found a home.
    fn settle(&mut self, kind: &Kind, count: u32, seen: bool, roll: &mut Roll) -> bool {
        // Where no wood is and no water, they are in the open or nowhere.
        let found = self
            .home(kind.haunt, seen, roll)
            .or_else(|| match kind.haunt {
                Wood => self.home(Wild, seen, roll),
                Yard => self.home(Pasture, seen, roll),
                _ => None,
            });
        let Some(at) = found else {
            return false;
        };
        let mut home = |who: &'static str, count: u32| {
            self.homes.push(Home {
                who,
                count,
                at,
                roam: roam(kind.haunt) * if seen { STAYS } else { 1.0 },
                scale: kind.scale,
                seed: roll.seed(),
                dress: None,
            });
        };
        home(kind.who, count);
        if let Some(with) = kind.with {
            home(with, 1);
        }
        true
    }
}

/// Who lives in the world of `asked`, and where.
pub(super) fn choose(asked: &Asked<'_>) -> Vec<Home> {
    let recipe = asked.recipe;
    let lively = recipe.sliders.lively;
    let mut roll = Roll::new(asked.seed ^ LIFE_SALT);
    let mut ground = Ground::of(asked);

    // People first: where they are is where a place is.
    let people =
        people_of(recipe.place, recipe.theme) * (0.6 + 0.8 * lively) * roll.between(0.8, 1.2) + 0.5;
    let mut people = people as u32;
    let mut first = true;
    while people > 0 {
        // Nobody is alone but the last one of a ruin.
        let own = if people > HOUSEHOLD {
            people.div_ceil(2).min(HOUSEHOLD)
        } else {
            people
        };
        let Some(at) = ground.home(Streets, first, &mut roll) else {
            break;
        };
        ground.homes.push(Home {
            who: PEOPLE,
            count: own,
            at,
            roam: roam(Streets) * if first { STAYS } else { 1.0 },
            scale: 1.0,
            seed: roll.seed(),
            dress: Some(recipe.theme),
        });
        people -= own;
        first = false;
    }

    // Then what they keep, and what lives round them: the first of each to be seen
    // from where one arrives.
    let mut room = (ANIMALS.0 + (ANIMALS.1 - ANIMALS.0) * lively).round() as u32;
    let settled = recipe.sliders.settled;
    let farm = recipe.place == PlaceKind::Farm || recipe.theme == ThemeArchetype::RuralFarmland;
    let kept = roll.between(1.4, 2.6) + 1.4 * settled + 0.6 * lively + if farm { 1.0 } else { 0.0 };
    let wild = roll.between(1.6, 2.8) + 1.0 * (1.0 - settled) + 0.6 * lively;
    // What is long gone lives in one world of eight or so, the strangest.
    let gone = recipe.sliders.strange > 0.45 && roll.chance(0.3 * recipe.sliders.strange);
    let tables = [
        (kept_by(recipe.theme), kept as usize),
        (long_gone(recipe.biome), if gone { 2 } else { 0 }),
        (wild_in(recipe.biome), wild as usize),
    ];
    for (table, wanted) in tables {
        let mut left = table;
        let mut settled = 0;
        while settled < wanted && !left.is_empty() && room > 0 {
            let kind = left.swap_remove(roll.count(0, left.len() - 1));
            let (least, most) = kind.count;
            let count = roll.count(least as usize, most as usize) as u32;
            let is_there = ground.homes.iter().any(|home| home.who == kind.who);
            if is_there || least > room {
                continue;
            }
            if ground.settle(&kind, count.min(room), settled == 0, &mut roll) {
                room = room.saturating_sub(count);
                settled += 1;
            }
        }
    }
    ground.homes
}

/// Sub-stream salt for who lives there, distinct from every sibling deriver's.
const LIFE_SALT: u64 = 0x2160_11FE_2160_11FE;

/// How far from the middle of a square of Berlin's its people and animals are at home
/// at the most (m).
const CITY: f32 = 90.0;

/// Who lives on a square of Berlin's; `ahead` is the way a visitor looks. Where the
/// houses stand is only known once the city's map is there: whoever is at home in one
/// goes about on the open ground nearest to it.
pub(super) fn in_berlin(seed: u64, theme: ThemeArchetype, ahead: [f32; 2]) -> Vec<Home> {
    const LIVES: [Kind; 9] = [
        kind("retriever", 1, 1, Streets),
        kind("corgi", 1, 2, Streets),
        kind("house cat", 1, 2, Yard),
        kind("raven", 3, 5, Yard),
        kind("songbird", 5, 8, Yard),
        kind("magpie", 2, 3, Yard),
        kind("fox", 1, 1, Yard),
        kind("squirrel", 2, 3, Yard),
        kind("rabbit", 3, 5, Yard),
    ];
    let mut roll = Roll::new(seed ^ LIFE_SALT);
    let mut homes: Vec<Home> = Vec::new();
    let mut home = |kind: &Kind, count: u32, dress, roll: &mut Roll| {
        let mut best: Option<(f32, [f32; 2])> = None;
        for x in -9..=9 {
            for z in -9..=9 {
                let p = [x, z].map(|k| k as f32 * CITY / 9.0);
                let liked = roll.unit();
                let far = apart(p, [0.0; 2]);
                let on = (p[0] * ahead[0] + p[1] * ahead[1]) / far.max(1.0);
                // The first of them where a visitor looks, and near.
                let near = if homes.is_empty() { 34.0 } else { 60.0 };
                let liked = liked + if on > 0.8 && far < near { 1.2 } else { 0.0 };
                if !(12.0..CITY).contains(&far)
                    || best.is_some_and(|(most, _)| liked <= most)
                    || homes.iter().any(|home| apart(home.at, p) < 22.0)
                {
                    continue;
                }
                best = Some((liked, p));
            }
        }
        if let Some((_, at)) = best {
            homes.push(Home {
                who: kind.who,
                count,
                at,
                roam: roam(kind.haunt),
                scale: 1.0,
                seed: roll.seed(),
                dress,
            });
        }
    };
    const PASSERS: Kind = kind(PEOPLE, 5, HOUSEHOLD, Streets);
    for _ in 0..2 {
        home(
            &PASSERS,
            roll.count(4, HOUSEHOLD as usize) as u32,
            Some(theme),
            &mut roll,
        );
    }
    let mut left = LIVES.to_vec();
    for _ in 0..3 {
        let kind = left.swap_remove(roll.count(0, left.len() - 1));
        let count = roll.count(kind.count.0 as usize, kind.count.1 as usize) as u32;
        home(&kind, count, None, &mut roll);
    }
    homes
}

/// The piece each of `homes` is, and where it stands.
pub(super) fn pieces(homes: Vec<Home>) -> Vec<(String, Generator, Placement)> {
    let mut names: Vec<String> = Vec::new();
    homes
        .into_iter()
        .map(|home| {
            let word = home.who.replace([' ', '-'], "_");
            let mut name = format!("{LIFE}{word}");
            let mut more = 2;
            while names.contains(&name) {
                name = format!("{LIFE}{word}_{more}");
                more += 1;
            }
            names.push(name.clone());
            let mut params = InhabitantsParams::of(home.who, home.count, home.seed);
            params.roam = Fp(home.roam);
            if let Some(theme) = home.dress {
                params.dress = theme.label().to_owned();
            }
            let piece = Generator::from_kind(GeneratorKind::Inhabitants(params));
            let stands = Placement::Absolute {
                generator_ref: name.clone(),
                transform: TransformData {
                    translation: Fp3([home.at[0], 0.0, home.at[1]]),
                    rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
                    scale: Fp3([home.scale; 3]),
                },
                snap_to_terrain: true,
                // Ducks are at home on it.
                avoid_water: false,
                avoid_water_clearance: Fp(0.0),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            };
            (name, piece, stands)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every name in the tables is one of the engine's.
    #[test]
    fn everybody_named_here_is_an_animal() {
        let tables = ThemeArchetype::ALL
            .into_iter()
            .map(kept_by)
            .chain(BiomeArchetype::ALL.into_iter().map(wild_in))
            .chain(BiomeArchetype::ALL.into_iter().map(long_gone));
        for kind in tables.flatten() {
            for who in std::iter::once(kind.who).chain(kind.with) {
                let body = crate::pds::avatar::dwellers::animal(who, 1, 0.0);
                assert!(body.is_some(), "{who}");
            }
            let (least, most) = kind.count;
            assert!(
                0 < least && least <= most && most <= crate::pds::limits::MAX_INHABITANTS,
                "{kind:?}"
            );
        }
    }

    /// On every square of Berlin's there are people, the first of them in sight, and
    /// some animals of a town.
    #[test]
    fn berlin_is_lived_in() {
        for seed in 0..200 {
            let turn = seed as f32;
            let ahead = [turn.sin(), turn.cos()];
            let homes = in_berlin(seed, ThemeArchetype::Medieval, ahead);
            assert_eq!(homes.len(), 5, "{seed}");
            let people = homes.iter().filter(|home| home.who == PEOPLE).count();
            assert!(people == 2 && homes[0].who == PEOPLE, "{seed}");
            let [x, z] = homes[0].at;
            let far = x.hypot(z);
            assert!((12.0..34.0).contains(&far), "{seed}: {far} m off");
            assert!((x * ahead[0] + z * ahead[1]) / far > 0.8, "{seed}");
        }
    }

    /// Whom a world has: people where there is a place, animals of its theme and its
    /// climate, no two homes on one spot, and never more than a machine draws.
    #[test]
    fn every_world_is_lived_in() {
        use std::collections::{BTreeMap, BTreeSet};
        let mut met: BTreeMap<String, usize> = BTreeMap::new();
        let (mut empty, mut without_people) = (0, 0);
        const WORLDS: u64 = 60;
        for seed in 0..WORLDS {
            let recipe = Recipe::for_seed(seed);
            let record = crate::room::build::build_room_of(recipe, "did:plc:lived").0;
            let mut homes = Vec::new();
            let (mut animals, mut people) = (0, 0);
            for placement in &record.placements {
                let Placement::Absolute {
                    generator_ref,
                    transform,
                    ..
                } = placement
                else {
                    continue;
                };
                let GeneratorKind::Inhabitants(own) = &record.generators[generator_ref].kind else {
                    continue;
                };
                assert!(generator_ref.starts_with(LIFE), "{generator_ref}");
                if own.is_people() {
                    people += own.count;
                    assert_eq!(own.dress, recipe.theme.label());
                } else {
                    animals += own.count;
                    *met.entry(own.who.clone()).or_default() += 1;
                }
                homes.push((own.who.clone(), transform.translation.0));
            }
            println!(
                "{seed:3} {:?}/{:?}/{:?}: {people} people, {}",
                recipe.theme,
                recipe.biome,
                recipe.place,
                homes
                    .iter()
                    .filter(|(who, _)| who != PEOPLE)
                    .map(|(who, _)| who.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            assert!(animals <= 40 && people <= 18, "{seed}: {animals}, {people}");
            empty += usize::from(animals == 0);
            without_people += usize::from(people == 0);
            let spots: BTreeSet<[i32; 2]> = homes
                .iter()
                .map(|(_, at)| [at[0] as i32 / 8, at[2] as i32 / 8])
                .collect();
            assert!(spots.len() + 2 >= homes.len(), "{seed}: {homes:?}");
        }
        println!("{} kinds: {met:?}", met.len());
        assert!(empty <= 1, "{empty} worlds without an animal");
        assert!(without_people <= 6, "{without_people} without people");
        assert!(met.len() > 40, "{} kinds", met.len());
    }
}
