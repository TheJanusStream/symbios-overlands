//! The seeded worlds, as the game asks for them: what somebody's world is before they change it.
//!
//! They are worked out in the crate `overlands-worlds`, which the game does not name: a change to a seeded world builds the
//! worlds and links the programs, and leaves the game as it is. A program hands their table in once, first thing, with
//! [`install`]; the tests of a crate hand it in with one line, `ForTests`.

use std::pin::Pin;

use geodata::GeoSquare;
use geodata::berlin::Borough;

use crate::pace::Pace;
use crate::pds::RoomRecord;
use crate::pds::identity::WorldIdentity;
use crate::seeded::recipe::Recipe;
use crate::seeded::{Blueprint, SceneCharacter};

/// A world being built, a step at a time.
#[cfg(not(target_arch = "wasm32"))]
pub type Building<'a> = Pin<Box<dyn Future<Output = RoomRecord> + Send + 'a>>;
/// A world being built, a step at a time.
#[cfg(target_arch = "wasm32")]
pub type Building<'a> = Pin<Box<dyn Future<Output = RoomRecord> + 'a>>;

/// A world being sketched, a step at a time.
#[cfg(not(target_arch = "wasm32"))]
pub type Sketching<'a> = Pin<Box<dyn Future<Output = Sketch> + Send + 'a>>;
/// A world being sketched, a step at a time.
#[cfg(target_arch = "wasm32")]
pub type Sketching<'a> = Pin<Box<dyn Future<Output = Sketch> + 'a>>;

/// A world laid out and not built, as somebody picks a new one by (#2119).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sketch {
    /// The name it is given.
    pub name: String,
    /// What it is, in up to three short lines, the first its place.
    pub words: Vec<String>,
    /// What is in it, a few words each.
    pub holds: Vec<String>,
    /// The light it stands in, on its own ground: as [`light`] says, or a
    /// higher sun's where the land would keep that one out.
    pub light: Option<Light>,
    /// As it was asked for, one for each [`Shot`].
    pub pictures: Vec<Picture>,
}

/// A picture asked for of a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shot {
    pub view: View,
    /// Pixels across; but for a map two thirds of that high.
    pub width: usize,
}

/// What a picture of a world shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// All of its land.
    Whole,
    /// All of its land from straight above, with the spot where one arrives:
    /// a square picture.
    Map,
    /// The place in it.
    Place,
}

/// A picture: rows of `[r, g, b, a]` from the top, clear where nothing is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// The light a world on its own ground stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Day,
    Late,
    Golden,
    Dusk,
    Moon,
}

impl Light {
    pub const ALL: [Self; 5] = [Self::Day, Self::Late, Self::Golden, Self::Dusk, Self::Moon];

    /// Its name, as a person reads it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Day => "Bright day",
            Self::Late => "Late light",
            Self::Golden => "Golden hour",
            Self::Dusk => "Nightfall",
            Self::Moon => "Moonlight",
        }
    }
}

/// What the seeded worlds answer. What each function does is said where it is written.
pub struct SeededWorlds {
    pub build_room: fn(u64, &str) -> RoomRecord,
    pub build_room_for_did: fn(&str) -> RoomRecord,
    pub build_room_with_source: fn(u64, &str, Option<GeoSquare>) -> RoomRecord,
    pub build_room_of: fn(Recipe, &str) -> RoomRecord,
    pub build_room_for_did_in_steps: for<'a> fn(&'a str, &'a mut Pace) -> Building<'a>,
    pub build_in_steps: for<'a> fn(Blueprint, &'a str, &'a mut Pace) -> Building<'a>,
    pub sketch_in_steps: for<'a> fn(Blueprint, &'a [Shot], &'a mut Pace) -> Sketching<'a>,
    pub light: fn(&Recipe) -> Light,
    pub heights: fn(&RoomRecord, &[[f32; 2]]) -> Vec<f32>,
    pub renew_sounds: fn(&mut RoomRecord, u64, &str),
    pub identity: fn(&SceneCharacter, u64, Option<Borough>) -> WorldIdentity,
}

static WORLDS: std::sync::OnceLock<&'static SeededWorlds> = std::sync::OnceLock::new();

/// Hands the seeded worlds in. The first call counts.
pub fn install(worlds: &'static SeededWorlds) {
    let _ = WORLDS.set(worlds);
}

/// Panics where a program forgot to hand them in: an empty answer would be a visitor in an empty world, and its owner's Save.
fn table() -> &'static SeededWorlds {
    WORLDS.get().copied().or_else(handed_to_tests).expect(
        "no seeded worlds: the program must call `overlands_records::worlds::install` before anything else",
    )
}

/// The worlds a test program is linked with, as `catalogue::ForTests` hands in its pieces.
#[cfg(feature = "test-kit")]
pub struct ForTests(pub &'static SeededWorlds);

#[cfg(feature = "test-kit")]
inventory::collect!(ForTests);

fn handed_to_tests() -> Option<&'static SeededWorlds> {
    #[cfg(feature = "test-kit")]
    return inventory::iter::<ForTests>().next().map(|handed| handed.0);
    #[cfg(not(feature = "test-kit"))]
    None
}

/// The world `seed` draws, `did`'s own.
pub fn build_room(seed: u64, did: &str) -> RoomRecord {
    (table().build_room)(seed, did)
}

/// The world a DID is given before its owner saves one.
pub fn build_room_for_did(did: &str) -> RoomRecord {
    (table().build_room_for_did)(did)
}

/// [`build_room`] on the ground `berlin` names, whatever `seed` draws: a square of real Berlin, or the seed's own terrain for
/// `None`.
pub fn build_room_with_source(seed: u64, did: &str, berlin: Option<GeoSquare>) -> RoomRecord {
    (table().build_room_with_source)(seed, did, berlin)
}

/// The world `recipe` says, on its own ground.
pub fn build_room_of(recipe: Recipe, did: &str) -> RoomRecord {
    (table().build_room_of)(recipe, did)
}

/// [`build_room_for_did`] at a `pace`, for a world made ahead beside somebody walking.
pub fn build_room_for_did_in_steps<'a>(did: &'a str, pace: &'a mut Pace) -> Building<'a> {
    (table().build_room_for_did_in_steps)(did, pace)
}

/// The world `blueprint` says at a `pace`, for one asked for in the window for new worlds (#2119).
pub fn build_in_steps<'a>(blueprint: Blueprint, did: &'a str, pace: &'a mut Pace) -> Building<'a> {
    (table().build_in_steps)(blueprint, did, pace)
}

/// What the world `blueprint` says would be, laid out and not built, with the pictures of it that `shots` asks for.
pub fn sketch_in_steps<'a>(
    blueprint: Blueprint,
    shots: &'a [Shot],
    pace: &'a mut Pace,
) -> Sketching<'a> {
    (table().sketch_in_steps)(blueprint, shots, pace)
}

/// The light the world `recipe` says stands in.
pub fn light(recipe: &Recipe) -> Light {
    (table().light)(recipe)
}

/// How high the ground of `record` lies at each of `spots`, world XZ: to a metre or so, as the seeded worlds read it. Nought all
/// over where its ground is real Berlin's, which is not here to be read.
pub fn heights(record: &RoomRecord, spots: &[[f32; 2]]) -> Vec<f32> {
    (table().heights)(record, spots)
}

/// Give a world the sounds `seed` draws for it as it stands.
pub fn renew_sounds(record: &mut RoomRecord, seed: u64, did: &str) {
    (table().renew_sounds)(record, seed, did);
}

/// The name and the banner `seed` draws for a world of `scene`, or `borough`'s name where it is a square of Berlin.
pub fn identity(scene: &SceneCharacter, seed: u64, borough: Option<Borough>) -> WorldIdentity {
    (table().identity)(scene, seed, borough)
}

/// The names the four bands of a seeded world's wind go by in the editor's timeline.
pub const BAND_NAMES: [&str; 4] = ["low", "middle", "high", "leaves"];
