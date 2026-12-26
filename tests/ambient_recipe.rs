//! Tests for the seeded ambient-recipe deriver - the world's air, the one
//! sound that is everywhere alike.
//!
//! - Same `(scene, seed)` → same recipe (determinism - every other
//!   room deriver in the project honours this contract).
//! - Different seeds diverge.
//! - The default room record carries a `Sequence` that parses back to the
//!   native [`SequenceRecipe`] it was made of.

use bevy_symbios_audio::SequenceRecipe;
use symbios_overlands::pds::SovereignAudioConfig;
use symbios_overlands::seeded::SceneCharacter;
use symbios_overlands::seeded_defaults::AmbientRecipe;

const TEST_DID: &str = "did:plc:z5yhcebtrvzblrojezn6pjgi";

#[test]
fn ambient_recipe_is_deterministic_for_same_seed() {
    let scene = SceneCharacter::for_seed(0x1234_5678);
    let a = AmbientRecipe::from_scene(&scene, 0x1234_5678).recipe;
    let b = AmbientRecipe::from_scene(&scene, 0x1234_5678).recipe;
    assert_eq!(a, b, "same scene + seed must produce identical recipes");
}

#[test]
fn ambient_recipe_diverges_across_seeds() {
    let scene_a = SceneCharacter::for_did("did:plc:alice");
    let scene_b = SceneCharacter::for_did("did:plc:bob");
    let a = AmbientRecipe::from_scene(&scene_a, 0xAAAA).recipe;
    let b = AmbientRecipe::from_scene(&scene_b, 0xBBBB).recipe;
    assert_ne!(
        a, b,
        "scenes built from different DIDs must produce distinct ambient recipes"
    );
}

/// The loop is closed by its run-up, not by a crossfade: what rings on past
/// its end has been written a loop earlier too.
#[test]
fn ambient_recipe_loops_on_a_run_up() {
    let scene = SceneCharacter::for_did(TEST_DID);
    let recipe = AmbientRecipe::from_scene(&scene, 1).recipe;
    let start = recipe.loop_start_beats.expect("it loops");
    assert!(start > 0.0, "a run-up before the loop");
    assert_eq!(recipe.loop_crossfade_beats, 0.0);
    assert!(
        recipe.duration_beats - start >= 50.0,
        "about a minute before anything comes again"
    );
}

#[test]
fn default_room_has_seeded_ambient_audio() {
    let r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let stash = &r.environment.ambient_audio;
    assert!(
        matches!(stash, SovereignAudioConfig::Sequence { .. }),
        "default room must carry a Sequence ambient track; got {}",
        stash.label()
    );
}

#[test]
fn default_room_ambient_parses_back_to_native_recipe() {
    let r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let parsed: SequenceRecipe = r
        .environment
        .ambient_audio
        .parse_sequence()
        .expect("Sequence variant present");
    let scene = SceneCharacter::for_did(TEST_DID);
    let did_seed = symbios_overlands::seeded::fnv1a_64(TEST_DID);
    let expected = AmbientRecipe::from_scene(&scene, did_seed).recipe;
    assert_eq!(parsed.sample_rate, expected.sample_rate);
    assert_eq!(parsed.tracks.len(), expected.tracks.len());
    assert_eq!(parsed.instruments.len(), expected.instruments.len());
    assert!((parsed.bpm - expected.bpm).abs() < 0.01);
    assert!((parsed.duration_beats - expected.duration_beats).abs() < 0.01);
}
