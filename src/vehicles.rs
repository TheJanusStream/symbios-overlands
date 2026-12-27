//! The seeded bodies, as the game asks for them.
//!
//! The bodies themselves are the crate `overlands-vehicles`, which the game does not name: a change to a hull builds the
//! vehicles and links the programs, and leaves the game as it is. A program hands their table in once, first thing,
//! with [`install`]; the game's own tests take the crate as it is.

use crate::bodies::SeededBodies;
use crate::pds::avatar::AvatarRecord;
use crate::pds::avatar::body::AvatarBody;
use crate::pds::avatar::gait::GaitParams;
use crate::pds::avatar::locomotion::LocomotionConfig;
use crate::seeded::fnv1a_64;

#[cfg(not(test))]
static BODIES: std::sync::OnceLock<&'static SeededBodies> = std::sync::OnceLock::new();

/// Hands the game its seeded bodies. The first call counts.
#[cfg(not(test))]
pub fn install(bodies: &'static SeededBodies) {
    let _ = BODIES.set(bodies);
}

/// Panics where a program forgot to hand them in: an empty answer would be somebody drawn as nobody.
#[cfg(not(test))]
fn bodies() -> &'static SeededBodies {
    BODIES
        .get()
        .expect("no seeded bodies: the program must call `symbios_overlands::vehicles::install` before anything else")
}

#[cfg(test)]
fn bodies() -> &'static SeededBodies {
    &overlands_vehicles::BODIES
}

/// The whole record of the avatar a DID is given before its owner saves one.
pub fn avatar_for_did(did: &str) -> AvatarRecord {
    avatar_for_seed(fnv1a_64(did))
}

/// The record of the avatar `seed` rolls.
pub fn avatar_for_seed(seed: u64) -> AvatarRecord {
    (bodies().avatar_for_seed)(seed)
}

/// The person `seed` rolls, whatever body the seed itself would pick.
pub(crate) fn build_humanoid_for_seed(seed: u64) -> (AvatarBody, LocomotionConfig) {
    (bodies().build_humanoid_for_seed)(seed)
}

/// What `seed` is drawn as, painted in the `livery`-th scheme of its list where one is named.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn build_in_livery(seed: u64, livery: Option<usize>) -> (AvatarBody, LocomotionConfig) {
    (bodies().build_in_livery)(seed, livery)
}

/// [`build_in_livery`] of a DID.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn build_for_did_in_livery(
    did: &str,
    livery: Option<usize>,
) -> (AvatarBody, LocomotionConfig) {
    build_in_livery(fnv1a_64(did), livery)
}

/// How the avatar of `seed` moves its body while it travels.
pub(crate) fn seeded_gait(seed: u64) -> GaitParams {
    (bodies().seeded_gait)(seed)
}

/// The walking speed that goes with a step cadence (m/s).
pub(crate) fn seeded_travel_speed(step_cadence: f32) -> f32 {
    (bodies().seeded_travel_speed)(step_cadence)
}

/// How far over the ground a vehicle's frame rides (m); `None` for what does not ride.
#[cfg(any(test, not(target_arch = "wasm32")))]
pub(crate) fn ground_ride_height(locomotion: &LocomotionConfig) -> Option<f32> {
    (bodies().ground_ride_height)(locomotion)
}

/// The scheme the craft of `seed` is painted in; `None` for a body that is no craft.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn livery_name(seed: u64) -> Option<&'static str> {
    (bodies().livery_name)(seed)
}

/// Which voice the avatar of `seed` idles with.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn voice_label(seed: u64) -> String {
    (bodies().voice_label)(seed)
}

/// A record wearing `family`'s default body on foot, its locomotion fitted
/// to it - what the editor's refit will leave (#1802).
#[cfg(test)]
pub(crate) fn beast_record(family: symbios_avatar::plan::Family) -> AvatarRecord {
    use crate::pds::avatar::locomotion::{
        HumanoidParams, LocomotionPreset as _, default_beast, fit_on_foot,
    };
    let mut record = avatar_for_did("did:plc:beast-bench");
    record.locomotion =
        fit_on_foot(&default_beast(family), &HumanoidParams::default()).into_config();
    record
}
