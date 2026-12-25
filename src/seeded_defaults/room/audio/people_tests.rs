//! What a settlement's sounds must hold, whatever the seed.

use super::tests::{baked, loudest_db, wire};
use super::*;
use crate::seeded_defaults::room::hour::Mood;
use crate::seeded_defaults::scene::ThemeArchetype;
use people::{MUSIC_REST, Played};

/// All that the settlements of `theme` do and play, over a few seeds: every
/// work once, and a tune a seed.
fn all_of(theme: ThemeArchetype) -> Vec<Played> {
    let mut all: Vec<Played> = Vec::new();
    for seed in 1..=8 {
        let mut scene = SceneCharacter::for_seed(seed);
        scene.theme = theme;
        scene.escalation = 0.0;
        for mood in [Mood::Day, Mood::Night] {
            for played in people::of(&scene, seed, mood) {
                let met = |other: &Played| {
                    other.name == played.name && (!played.music || other.recipe == played.recipe)
                };
                if !all.iter().any(met) {
                    all.push(played);
                }
            }
        }
    }
    all
}

/// Every theme that has any.
fn everything() -> impl Iterator<Item = (ThemeArchetype, Played)> {
    ThemeArchetype::ALL
        .into_iter()
        .flat_map(|theme| all_of(theme).into_iter().map(move |played| (theme, played)))
}

/// Pinned as the air is: the same notes on every machine.
#[test]
fn people_are_the_same_on_every_platform() {
    const PINNED: u64 = 0x9bae_84b4_1f56_3c69;
    let all: String = everything().map(|(_, p)| wire(&p.recipe)).collect();
    let got = crate::seeded_defaults::fnv1a_64(&all);
    assert_eq!(got, PINNED, "people moved: {got:#018x}");
}

/// A tune is 25 to 45 seconds, its last note's ring apart, then rests for
/// two to four minutes; under 300 notes, and small beside the 100 KiB its
/// building's record may have.
#[test]
fn a_tune_is_short_and_rests_long() {
    let mut players = 0;
    for (theme, played) in everything().filter(|(_, played)| played.music) {
        let events = || played.recipe.tracks.iter().flat_map(|track| &track.events);
        let beat = 60.0 / played.recipe.bpm;
        let last = events()
            .map(|e| (e.time_beats + e.gate_beats) * beat)
            .fold(0.0, f32::max);
        assert!((25.0..=45.0).contains(&last), "{theme:?}: {last} s");
        let notes = events().count();
        assert!(notes < 300, "{theme:?}: {notes} notes");
        let bytes = wire(&played.recipe).len();
        assert!(bytes < 72 * 1024, "{theme:?}: {bytes} bytes");
        assert_eq!(played.rest, MUSIC_REST);
        players += 1;
    }
    assert!(players >= 8 * 4, "{players} tunes");
}

/// Nobody works or plays where there is fighting.
#[test]
fn a_settlement_at_war_is_silent() {
    for theme in ThemeArchetype::ALL {
        let mut scene = SceneCharacter::for_seed(5);
        scene.theme = theme;
        scene.escalation = 1.0;
        assert!(people::of(&scene, 5, Mood::Day).is_empty(), "{theme:?}");
    }
}

/// What a seed gave a building is told from what an owner made, also after
/// it has been saved.
#[test]
fn a_seeded_sound_is_known_again() {
    use crate::pds::SovereignAudioConfig;
    for (_, played) in everything() {
        let audio = SovereignAudioConfig::from_sequence(&played.recipe);
        assert!(people::is_seeded(&audio), "{}", played.name);
    }
    let air = AmbientRecipe::from_scene(&SceneCharacter::for_seed(1), 1).recipe;
    assert!(!people::is_seeded(&SovereignAudioConfig::from_sequence(
        &air
    )));
    assert!(!people::is_seeded(&SovereignAudioConfig::None));
}

/// Neither the worker's limits nor the sanitiser move a number of it, it
/// begins and ends in silence, is nowhere cut off at the top, and its
/// loudest moment is about as loud as it should be within its reach.
#[test]
fn people_sound_clean_and_as_loud_as_they_should() {
    use crate::pds::SovereignAudioConfig;
    use crate::pds::sanitize::Sanitize as _;
    use bevy_symbios_audio::{ClampToEnvelope as _, Envelope};
    let mut off = Vec::new();
    let mut tunes = std::collections::HashMap::new();
    for (theme, played) in everything() {
        // Two tunes a theme: a bake is what takes the time here.
        let met = tunes.entry(theme.label()).or_insert(0);
        *met += usize::from(played.music);
        if played.music && *met > 2 {
            continue;
        }
        let what = format!("{theme:?} {}", played.name);
        let mut clamped = played.recipe.clone();
        clamped.clamp_to_envelope(&Envelope::default());
        assert!(clamped == played.recipe, "{what}: the envelope rewrites it");
        let audio = SovereignAudioConfig::from_sequence(&played.recipe);
        let mut sane = audio.clone();
        sane.sanitize();
        assert!(sane == audio, "{what}: the sanitiser rewrites it");
        let (samples, _) = baked(&played.recipe);
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        let ends = samples[0].abs().max(samples[samples.len() - 1].abs());
        assert!(ends < 0.02, "{what}: {ends} at an end");
        let got = loudest_db(&samples, played.recipe.sample_rate);
        let want = if played.music {
            -16.5
        } else {
            loudness_of(played.name)
        };
        println!("{what}: {got:.1} dB, wanted {want}, peak {peak:.2}");
        if (got - want).abs() > 4.0 || peak > 0.92 {
            off.push((what, got, want, peak));
        }
    }
    assert!(off.is_empty(), "too loud or too soft: {off:#?}");
}

fn loudness_of(name: &str) -> f32 {
    match name {
        "chapel_bell" | "church_bell" | "temple_bell" => -17.0,
        "smith" | "train" | "ships_bell" => -18.0,
        "announcement" => -19.0,
        "axe" | "mallet" | "sheep_bells" => -21.0,
        "horse" => -22.0,
        "wind_chime" | "halyards" => -23.0,
        "market_talk" | "tavern_talk" | "saloon_talk" | "terrace_talk" => -24.0,
        "water_bamboo" | "stone_cutter" | "wind_pump" => -24.0,
        "well_winch" | "broom" | "grinding_maize" | "buzzing_lamp" => -25.0,
        "swinging_sign" | "rigging" => -25.0,
        other => panic!("no loudness for {other}"),
    }
}
