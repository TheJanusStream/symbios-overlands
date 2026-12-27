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
use crate::seeded::SceneCharacter;
use crate::seeded::recipe::Recipe;

/// A world being built, a step at a time.
#[cfg(not(target_arch = "wasm32"))]
pub type Building<'a> = Pin<Box<dyn Future<Output = RoomRecord> + Send + 'a>>;
/// A world being built, a step at a time.
#[cfg(target_arch = "wasm32")]
pub type Building<'a> = Pin<Box<dyn Future<Output = RoomRecord> + 'a>>;

/// What the seeded worlds answer. What each function does is said where it is written.
pub struct SeededWorlds {
    pub build_room: fn(u64, &str) -> RoomRecord,
    pub build_room_for_did: fn(&str) -> RoomRecord,
    pub build_room_with_source: fn(u64, &str, Option<GeoSquare>) -> RoomRecord,
    pub build_room_of: fn(Recipe, &str) -> RoomRecord,
    pub build_room_for_did_in_steps: for<'a> fn(&'a str, &'a mut Pace) -> Building<'a>,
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
