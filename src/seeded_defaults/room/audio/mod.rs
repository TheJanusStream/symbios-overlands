//! The sound of a seeded world.
//!
//! **One rule: the world's one track is only the air. Whatever a person
//! could name sounds from where it is.** So this module writes two kinds of
//! recipe:
//!
//! - [`AmbientRecipe`], the room's ambient track: wind, and nothing else.
//!   Four bands of it, each breathing in gusts of its own length, over about
//!   a minute, and quiet. It is the same in both ears wherever one stands,
//!   which is right for air and wrong for a bird.
//! - [`wild`], what nature says: birds, insects, frogs, surf, a wolf across
//!   the valley - each a recipe of its own, carried by a thing that stands
//!   somewhere (`room::heard` finds the place), with how far it is heard and
//!   how long it rests between two passes (`pds::SoundCarry`).
//!
//! The track used to hold all of it - a noise bed, gusts, a few animals, a
//! thin tune and a held pad in 32 s, for ever, in the middle of the head -
//! and two worlds sounded alike whatever stood in them.
//!
//! # No seam
//!
//! A loop is closed by [`kit::Score::looped`]: whatever rings on past its
//! end is written once more a loop earlier, in a run-up before the loop
//! start. The looped part is then the same wherever it is entered, so it
//! needs no crossfade and no rate tied to its length.
//!
//! # The same everywhere
//!
//! Native and browser clients must write the same record from the same seed
//! (#1706): the maths is `libm`'s and every draw a seeded deriver's own
//! (`kit`), and the tests pin the bytes.

mod instruments;
mod kit;
mod nature;
pub mod people;
mod tune;
pub mod wild;

use bevy_symbios_audio::SequenceRecipe;

use crate::seeded_defaults::scene::{BiomeArchetype, SceneCharacter};
use kit::{Score, When, between, pick, stream, whole};

/// How long the air's loop may be (s): primes, so that it meets the other
/// loops of its world the same way only after a long while.
const AIR_SECS: [f32; 4] = [59.0, 61.0, 67.0, 71.0];

/// Top-level seeded recipe - the value the wiring layer hands to the PDS
/// record (and the loading-gate baker consumes).
pub struct AmbientRecipe {
    pub recipe: SequenceRecipe,
}

/// How a biome's air is made: the middle of its four bands (Hz) - a low one
/// that never quite stops, and three that come and go - and how loud each
/// gets.
struct Bands {
    hz: [f32; 4],
    loud: [f32; 4],
}

fn bands_of(biome: BiomeArchetype) -> Bands {
    use BiomeArchetype::*;
    let (hz, loud) = match biome {
        // Leaves: the top band is the crowns'.
        Lush | TemperateForest => ([170.0, 420.0, 900.0, 2_300.0], [0.6, 0.6, 0.5, 0.5]),
        // Needles hiss where leaves rustle.
        Boreal => ([160.0, 400.0, 1_000.0, 3_000.0], [0.65, 0.6, 0.5, 0.45]),
        // Close and still under the canopy.
        Jungle => ([150.0, 380.0, 1_100.0, 2_700.0], [0.55, 0.45, 0.3, 0.4]),
        Wetland => ([140.0, 340.0, 800.0, 2_500.0], [0.55, 0.45, 0.35, 0.45]),
        // Open grass.
        Meadow | Savanna => ([150.0, 430.0, 1_000.0, 2_600.0], [0.6, 0.7, 0.45, 0.4]),
        // Open ground with little on it to rustle.
        Arid | Badlands => ([140.0, 420.0, 1_000.0, 2_100.0], [0.65, 0.7, 0.5, 0.25]),
        Coastal => ([170.0, 450.0, 1_000.0, 2_200.0], [0.7, 0.7, 0.5, 0.3]),
        // Height and snow: more of it, and duller.
        Alpine => ([130.0, 380.0, 850.0, 1_900.0], [0.75, 0.8, 0.55, 0.3]),
        Tundra | Glacial => ([120.0, 330.0, 760.0, 1_700.0], [0.75, 0.75, 0.5, 0.25]),
        Volcanic => ([95.0, 260.0, 640.0, 1_600.0], [0.85, 0.6, 0.4, 0.2]),
    };
    Bands { hz, loud }
}

/// The names the four bands go by in the editor's timeline.
pub(crate) const BAND_NAMES: [&str; 4] = ["low", "middle", "high", "leaves"];

/// How many decibels over its instruments' own level the air is written: a
/// little under the loudest of what one hears in it.
const AIR_DB: f32 = -9.0;

impl AmbientRecipe {
    /// Derive a deterministic ambient recipe from the room's scene anchor
    /// and the room seed. Same inputs -> same recipe.
    pub fn from_scene(scene: &SceneCharacter, room_seed: u64) -> Self {
        Self::from_scene_in(scene, room_seed, None)
    }

    /// [`Self::from_scene`] for a world standing in `mood`, its signature
    /// hour (#1769): after dark the wind has dropped, so that what sings by
    /// night is heard.
    pub fn from_scene_in(
        scene: &SceneCharacter,
        room_seed: u64,
        mood: Option<super::hour::Mood>,
    ) -> Self {
        let dark = mood.is_some_and(super::hour::Mood::is_dark);
        let Bands { hz, loud } = bands_of(scene.biome);
        let r = &mut stream(room_seed, "air");
        let secs = *pick(r, &AIR_SECS);
        // A world's own air: its bands a little up or down, all together.
        let shift = between(r, (0.88, 1.14));
        let mut score = Score::seconds();
        for (k, name) in BAND_NAMES.into_iter().enumerate() {
            let q = [0.6, 0.8, 1.0, 1.2][k];
            let noise = whole(r, 1, i32::MAX - 1) as u32;
            let hz = hz[k] * shift;
            score.voice(name, nature::gust(noise, hz, q, 3.5, 5.0));
        }
        // The low band never quite stops: each breath begins before the last
        // has died.
        let mut t = 0.0;
        while t < secs - 0.01 {
            let breath = between(r, (6.0, 9.0)).min(secs - t).max(3.0);
            let volume = loud[0] * between(r, (0.75, 1.0));
            score.at(BAND_NAMES[0], When(t, breath + 1.0, 5.0), volume, 1.0);
            t += breath;
        }
        // The others come and go, each at gaps of its own, some of them long.
        for (k, gap) in [(1, (5.0, 13.0)), (2, (8.0, 19.0)), (3, (6.0, 16.0))] {
            let mut t = between(r, (0.0, 6.0));
            while t < secs {
                let gust = between(r, (3.6, 7.0));
                let volume = loud[k] * between(r, (0.35, 1.0));
                score.at(BAND_NAMES[k], When(t, gust, 5.0), volume, 1.0);
                t += gust + between(r, gap);
            }
        }
        score.louder(AIR_DB - if dark { 2.0 } else { 0.0 });
        Self {
            recipe: score.looped(secs),
        }
    }
}

#[cfg(test)]
mod people_tests;
#[cfg(test)]
mod tests;
