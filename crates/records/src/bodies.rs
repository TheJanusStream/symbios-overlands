//! What the seeded bodies answer the game: the table a program hands in when it starts.
//!
//! The vehicles are a crate of their own that the game does not know, so that a new hull does not build the game again.
//! They fill this table (`overlands_vehicles::BODIES`), the program that knows both hands it to the game, and the game
//! asks through its own `vehicles` module. It lies here because both sides see the records and neither sees the other.

use crate::pds::avatar::AvatarRecord;
use crate::pds::avatar::body::AvatarBody;
use crate::pds::avatar::gait::GaitParams;
use crate::pds::avatar::locomotion::LocomotionConfig;
use crate::pds::avatar::words::AvatarWords;
use crate::seeded::AvatarRecipe;

/// One function for each thing the game asks of the seeded bodies. What each answers is said where it is written. Four are
/// asked at a desk only, by the drawing tool and the agent, and the browser's build does without them.
#[derive(Clone, Copy)]
pub struct SeededBodies {
    pub avatar_for_seed: fn(u64) -> AvatarRecord,
    pub avatar_for_recipe: fn(&AvatarRecipe) -> AvatarRecord,
    pub words_for: fn(&AvatarRecipe, &AvatarRecord) -> AvatarWords,
    pub build_humanoid_for_seed: fn(u64) -> (AvatarBody, LocomotionConfig),
    #[cfg(not(target_arch = "wasm32"))]
    pub build_in_livery: fn(u64, Option<usize>) -> (AvatarBody, LocomotionConfig),
    pub seeded_gait: fn(u64) -> GaitParams,
    pub seeded_travel_speed: fn(f32) -> f32,
    pub scheme_of: fn(&AvatarRecipe) -> Option<&'static str>,
    #[cfg(not(target_arch = "wasm32"))]
    pub ground_ride_height: fn(&LocomotionConfig) -> Option<f32>,
    #[cfg(not(target_arch = "wasm32"))]
    pub livery_name: fn(u64) -> Option<&'static str>,
    #[cfg(not(target_arch = "wasm32"))]
    pub voice_label: fn(u64) -> String,
}
