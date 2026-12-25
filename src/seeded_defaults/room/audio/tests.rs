use bevy_symbios_audio::{ClampToEnvelope, Envelope};

use super::wild::{Land, Perch, Wild};
use super::*;
use crate::pds::SovereignAudioConfig;
use crate::pds::sanitize::Sanitize;
use crate::seeded_defaults::room::hour::Mood;

pub(super) fn wire(recipe: &SequenceRecipe) -> String {
    serde_json::to_string(&SovereignAudioConfig::from_sequence(recipe)).expect("a recipe writes")
}

fn hash(recipe: &SequenceRecipe) -> u64 {
    crate::seeded_defaults::fnv1a_64(&wire(recipe))
}

/// Every biome at noon and by night, with a shore and gulls at hand and
/// without: all that [`wild`] can write, for `seed`.
fn all_wild(seed: u64) -> Vec<Wild> {
    let mut scene = SceneCharacter::for_seed(seed);
    scene.escalation = 0.0;
    let mut all = Vec::new();
    for biome in BiomeArchetype::ALL {
        scene.biome = biome;
        for mood in [Mood::Day, Mood::Night] {
            for land in [
                Land {
                    shore: Some(30.0),
                    gulls: true,
                },
                Land::default(),
            ] {
                all.extend(wild::of(&scene, seed, mood, land));
            }
        }
    }
    all
}

/// Each voice once, over as many seeds as it takes to meet them all.
fn each_voice() -> Vec<Wild> {
    let mut voices: Vec<Wild> = Vec::new();
    for seed in 1..=12 {
        for wild in all_wild(seed) {
            if voices.iter().all(|met| met.name != wild.name) {
                voices.push(wild);
            }
        }
    }
    voices
}

/// A recipe as the game bakes it: its samples, and where its loop starts.
pub(super) fn baked(recipe: &SequenceRecipe) -> (Vec<f32>, usize) {
    let audio = SovereignAudioConfig::from_sequence(recipe);
    let job = crate::world_builder::spatial_audio::construct_bake_job(
        &audio,
        recipe.loop_start_beats.is_none(),
    )
    .expect("a sequence bakes");
    let gen_jobs::GenResult::Audio(wav) = gen_jobs::GenJob::AudioBake(job).run() else {
        panic!("a bake returned no audio");
    };
    let pcm = crate::sound_clock::Pcm16::of(&wav).expect("a WAV");
    let start = recipe.loop_start_beats.unwrap_or(0.0) * 60.0 / recipe.bpm;
    (
        pcm.mono(&wav),
        (start * recipe.sample_rate as f32).round() as usize,
    )
}

/// The loudest 0.4 s, in decibels under full scale.
pub(super) fn loudest_db(samples: &[f32], rate: u32) -> f32 {
    let window = (rate as f32 * 0.4) as usize;
    let loudest = (0..samples.len())
        .step_by(window / 4)
        .map(|at| {
            let end = (at + window).min(samples.len());
            samples[at..end].iter().map(|s| s * s).sum::<f32>() / window as f32
        })
        .fold(0.0f32, f32::max);
    10.0 * loudest.max(1e-12).log10()
}

/// A seeded world's air is the same on every platform (#1706): its maths
/// goes through `libm`, so a native client and a browser write the same
/// record. Pinned as each seed's wire bytes, hashed - CI's glibc differs
/// from a newer one in the last bit of some `f32` functions, so a number
/// worked out with the platform's own moves a hash there. When the deriver
/// is meant to change, put the hashes this prints in place of these.
#[test]
fn a_seeded_ambient_track_is_the_same_on_every_platform() {
    const PINNED: [u64; 8] = [
        0xee6d_1686_f8ba_828b,
        0xb7f5_b6a7_dca3_fccb,
        0x2bdf_0497_542a_86b2,
        0xd83b_334d_0644_f7a2,
        0x0d99_94b8_f901_69ce,
        0x2b70_7735_a8d4_a633,
        0x7c8a_3c5f_0f62_04ba,
        0xd5ea_7a25_e493_cb82,
    ];
    let got: Vec<u64> = (1..=8u64)
        .map(|seed| {
            let mood = (seed % 2 == 0).then_some(Mood::Night);
            hash(&AmbientRecipe::from_scene_in(&SceneCharacter::for_seed(seed), seed, mood).recipe)
        })
        .collect();
    assert_eq!(got, PINNED, "the seeded tracks moved: {got:#018x?}");
}

/// The same for all that nature says.
#[test]
fn nature_is_the_same_on_every_platform() {
    const PINNED: u64 = 0x7dff_382b_071d_7ac7;
    let mut all = String::new();
    for seed in 1..=4 {
        for wild in all_wild(seed) {
            all += &wire(&wild.recipe);
        }
    }
    let got = crate::seeded_defaults::fnv1a_64(&all);
    assert_eq!(got, PINNED, "nature moved: {got:#018x}");
}

/// Everything this app authors already fits the envelope a worker clamps a
/// recipe to before it bakes (#1305), and the sanitiser's own limits: a
/// clamp that moved a value would change what a world sounds like without
/// changing its record.
#[test]
fn no_seeded_sound_is_touched_by_a_limit() {
    let mut recipes: Vec<SequenceRecipe> = all_wild(7).into_iter().map(|w| w.recipe).collect();
    for seed in [0, 1, 7, 9, 42, 1337, u64::MAX] {
        recipes.push(AmbientRecipe::from_scene(&SceneCharacter::for_seed(seed), seed).recipe);
    }
    for recipe in recipes {
        let mut clamped = recipe.clone();
        clamped.clamp_to_envelope(&Envelope::default());
        assert_eq!(
            clamped, recipe,
            "the bake's envelope rewrites a seeded sound"
        );
        let audio = SovereignAudioConfig::from_sequence(&recipe);
        let mut sane = audio.clone();
        sane.sanitize();
        assert!(
            serde_json::to_string(&sane).unwrap() == serde_json::to_string(&audio).unwrap(),
            "the sanitiser rewrites a seeded sound"
        );
    }
}

/// Every looped sound comes round without a step and without a dip: the
/// sample after its last is its loop's first, no further from it than
/// neighbours are, and the half second round the seam is as loud as it is
/// anywhere else like it.
#[test]
fn a_loop_has_no_seam() {
    let air = AmbientRecipe::from_scene(&SceneCharacter::for_seed(3), 3).recipe;
    let loops = each_voice()
        .into_iter()
        .map(|wild| (wild.name, wild.recipe))
        .filter(|(_, recipe)| recipe.loop_start_beats.is_some())
        .chain([("air", air)]);
    let mut met = 0;
    for (name, recipe) in loops {
        let (samples, start) = baked(&recipe);
        let whole = &samples[start..];
        let step = |a: f32, b: f32| (a - b).abs();
        let most = whole
            .windows(2)
            .map(|pair| step(pair[0], pair[1]))
            .fold(0.0, f32::max);
        let seam = step(whole[whole.len() - 1], whole[0]);
        assert!(
            seam <= most,
            "{name}: a step of {seam} at the seam, {most} within"
        );
        // What sounds before the loop's start is what sounds before its end.
        let run = start.min(2_000);
        let apart = (0..run)
            .map(|k| step(samples[start - 1 - k], samples[samples.len() - 1 - k]))
            .fold(0.0, f32::max);
        assert!(
            apart < 0.02,
            "{name}: the run-up and the loop's end differ by {apart}"
        );
        met += 1;
    }
    assert!(met >= 4, "only {met} loops");
}

/// No click: a sound that rests begins and ends in silence, and none is so
/// loud that it is cut off at the top.
#[test]
fn nothing_clicks_or_clips() {
    for wild in each_voice() {
        let (samples, _) = baked(&wild.recipe);
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(peak < 0.89, "{} peaks at {peak}", wild.name);
        if wild.rest.is_some() {
            let end = samples.len() - 1;
            let loud = |s: f32| s.abs() > 0.02;
            assert!(
                !loud(samples[0]) && !loud(samples[end]),
                "{} starts at {} and ends at {}",
                wild.name,
                samples[0],
                samples[end]
            );
        }
    }
}

/// How loud each voice's loudest moment should be within its reach, in
/// decibels under full scale: what is near and small is soft, what comes
/// from far off is strong, since the way there takes most of it.
fn loudness_of(name: &str) -> f32 {
    match name {
        "lapping_water" | "pebbles" => -26.0,
        "cicadas" => -23.0,
        "steam" => -21.5,
        "crickets" => -21.0,
        "wind_in_the_rocks" | "creaking_tree" | "drips" => -20.5,
        "ice" | "frogs" => -20.0,
        "ravens" => -19.5,
        "surf" => -19.0,
        "owl" | "nightjar" => -16.5,
        "rumble" => -16.0,
        "hawk" | "howlers" | "parrots" | "woodpecker" | "lions" | "gulls" => -15.5,
        "dove" | "warbler" | "finch" | "thrush" | "wolves" | "coyotes" | "marmots"
        | "shore_birds" | "loon" | "motmot" | "bittern" => -14.5,
        "cuckoo" | "lark" | "oropendola" => -13.5,
        other => panic!("no loudness for {other}"),
    }
}

#[test]
fn the_loudest_moment_of_each_voice_is_where_it_should_be() {
    let mut off = Vec::new();
    let mut names = Vec::new();
    for seed in 1..=3 {
        for wild in all_wild(seed) {
            if names.contains(&(seed, wild.name)) {
                continue;
            }
            names.push((seed, wild.name));
            let (samples, _) = baked(&wild.recipe);
            let got = loudest_db(&samples, wild.recipe.sample_rate);
            let want = loudness_of(wild.name);
            println!("{} seed {seed}: {got:.1} dB, wanted {want}", wild.name);
            if (got - want).abs() > 3.5 {
                off.push((wild.name, seed, got, want));
            }
        }
    }
    assert!(off.is_empty(), "too loud or too soft: {off:#?}");
}

/// A world's air is made of its four bands and nothing else: a bird, a tune
/// or a hum in it would be in the middle of the head.
#[test]
fn the_air_is_only_air() {
    for seed in 0..16 {
        let recipe = AmbientRecipe::from_scene(&SceneCharacter::for_seed(seed), seed).recipe;
        assert_eq!(recipe.instruments.len(), BAND_NAMES.len());
        for instrument in &recipe.instruments {
            assert!(
                !instrument.patch.graph.nodes.iter().any(|node| matches!(
                    node.kind,
                    bevy_symbios_audio::NodeKind::Sine(_)
                        | bevy_symbios_audio::NodeKind::Sawtooth(_)
                        | bevy_symbios_audio::NodeKind::Triangle(_)
                )),
                "seed {seed}: {} holds a tone",
                instrument.id
            );
        }
        let secs = recipe.duration_beats - recipe.loop_start_beats.unwrap();
        assert!(AIR_SECS.contains(&secs), "seed {seed}: a loop of {secs} s");
    }
}

/// Every biome has something to say at every hour, and few enough things
/// that one can tell them apart.
#[test]
fn every_biome_speaks_by_day_and_by_night() {
    let sea = Land {
        shore: Some(40.0),
        gulls: true,
    };
    for biome in BiomeArchetype::ALL {
        for mood in Mood::ALL {
            for seed in 0..24 {
                let mut scene = SceneCharacter::for_seed(seed);
                scene.biome = biome;
                scene.escalation = 0.0;
                for land in [Land::default(), sea] {
                    let heard = wild::of(&scene, seed, mood, land);
                    assert!(
                        (2..=8).contains(&heard.len()),
                        "{biome:?} {mood:?}: {} sounds",
                        heard.len()
                    );
                    let mut names: Vec<_> = heard.iter().map(|w| w.name).collect();
                    names.sort_unstable();
                    names.dedup();
                    assert_eq!(names.len(), heard.len(), "{biome:?}: one twice over");
                    assert!(
                        land.shore.is_some() || heard.iter().all(|w| w.perch != Perch::Shore),
                        "{biome:?}: a sound of the shore with no shore"
                    );
                }
            }
        }
    }
}

/// Birds by day, insects by night (#1771).
#[test]
fn the_birds_fall_quiet_after_dark() {
    let names = |mood| -> Vec<&'static str> {
        (0..16)
            .flat_map(|seed| {
                let mut scene = SceneCharacter::for_seed(seed);
                scene.biome = BiomeArchetype::TemperateForest;
                scene.escalation = 0.0;
                wild::of(&scene, seed, mood, Land::default())
            })
            .map(|w| w.name)
            .collect()
    };
    let (day, night) = (names(Mood::Day), names(Mood::Night));
    assert!(day.contains(&"thrush") && !day.contains(&"crickets"));
    assert!(night.contains(&"crickets") && !night.contains(&"thrush"));
}

/// A sound is small in a record: each has one of its own, whose soft budget
/// is 100 KiB.
#[test]
fn a_sound_is_small_in_a_record() {
    for wild in each_voice() {
        let bytes = wire(&wild.recipe).len();
        println!("{}: {bytes} bytes", wild.name);
        assert!(bytes < 32 * 1024, "{}: {bytes} bytes", wild.name);
    }
    let air = wire(&AmbientRecipe::from_scene(&SceneCharacter::for_seed(1), 1).recipe).len();
    assert!(air < 24 * 1024, "the air: {air} bytes");
}
