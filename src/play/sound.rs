//! The play kit's one-shot cues (#1988): a run started, a gate passed, a
//! run finished, a piece found, a hunt completed, a start refused; and the
//! seven sounds a world's game may play (#2020), with its lines on the
//! screen.
//!
//! Each cue is a short chime authored here as a synth patch (two sines, an
//! octave apart, under a plucked envelope) in a small sequence of notes,
//! played through [`dispatch_one_shot_audio`] at the local body, quietly
//! ([`CUE_VOLUME`]). The bake cache keys on the cue's content, so each cue
//! bakes once a session and every later play is a cache hit.
//!
//! **Mute.** A one-shot's sink is muted by `audio_mute::reconcile_sink_mute`
//! within a frame of being born, as every footstep's is; a cue goes one
//! further and is not dispatched at all while the master mute is on, so not
//! even that first frame can sound, and no bake is spent on silence.

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy_symbios_audio::{
    AdsrCurve, AdsrEnvelope, AudioPatch, Connection, Gain, GraphNode, Instrument, NodeGraph,
    NodeId, NodeKind, SequenceRecipe, SineOsc, Track,
};

use crate::pds::{RuleSound, SovereignAudioConfig};
use crate::state::LocalPlayer;
use crate::world_builder::spatial_audio::{BakedAudioCache, dispatch_one_shot_audio};

use super::PlayEvent;

/// How loud a cue plays, linear: under a footstep's loudest.
const CUE_VOLUME: f32 = 0.4;

/// How long each note of a cue rings (s, at 60 BPM a beat): the envelope
/// has decayed to silence well inside it.
const NOTE_SECS: f32 = 0.45;

/// The cue's patch: a sine at `freq_hz` and a quieter one an octave above,
/// through a VCA a plucked envelope (5 ms attack, then a decay to nothing)
/// opens.
fn chime_patch(freq_hz: f32) -> AudioPatch {
    const LOW: NodeId = NodeId(0);
    const HIGH: NodeId = NodeId(1);
    const ADSR: NodeId = NodeId(2);
    const VCA: NodeId = NodeId(3);
    let sine = |id, freq_hz, amplitude| GraphNode {
        id,
        kind: NodeKind::Sine(SineOsc {
            freq_hz,
            phase_offset: 0.0,
            amplitude,
        }),
        inputs: BTreeMap::new(),
    };
    let adsr = GraphNode {
        id: ADSR,
        kind: NodeKind::Adsr(AdsrEnvelope {
            attack_s: 0.005,
            decay_s: 0.35,
            sustain_level: 0.0,
            release_s: 0.001,
            curve: AdsrCurve::Exponential,
        }),
        inputs: BTreeMap::from([(
            "gate".to_string(),
            vec![Connection::Constant { value: 1.0 }],
        )]),
    };
    // A port sums its connections: both sines into the VCA's input.
    let vca = GraphNode {
        id: VCA,
        kind: NodeKind::Gain(Gain { gain: 0.0 }),
        inputs: BTreeMap::from([
            (
                "in".to_string(),
                vec![Connection::from_node(LOW), Connection::from_node(HIGH)],
            ),
            ("gain".to_string(), vec![Connection::from_node(ADSR)]),
        ]),
    };
    AudioPatch {
        seed: 0,
        graph: NodeGraph {
            nodes: vec![
                sine(LOW, freq_hz, 0.6),
                sine(HIGH, freq_hz * 2.0, 0.2),
                adsr,
                vca,
            ],
            output: VCA,
        },
    }
}

/// A cue: the chime at `freq_hz` played at each `(time s, pitch ratio)`.
fn cue_recipe(freq_hz: f32, notes: &[(f32, f32)]) -> SequenceRecipe {
    let last = notes.iter().map(|(at, _)| *at).fold(0.0, f32::max);
    SequenceRecipe {
        bpm: 60.0,
        sample_rate: 44_100,
        duration_beats: last + NOTE_SECS,
        loop_start_beats: None,
        loop_crossfade_beats: 0.0,
        instruments: vec![Instrument {
            id: "chime".to_string(),
            patch: chime_patch(freq_hz),
        }],
        tracks: vec![Track {
            events: notes
                .iter()
                .map(|&(at, pitch)| bevy_symbios_audio::Event {
                    time_beats: at,
                    instrument_id: "chime".to_string(),
                    pitch_multiplier: pitch,
                    volume: 1.0,
                    gate_beats: NOTE_SECS,
                    release_beats: 0.0,
                    pitch_mode: bevy_symbios_audio::PitchMode::Varispeed,
                })
                .collect(),
        }],
    }
}

/// The cue for `event`, or `None` for an event that makes no sound (a run
/// abandoned or a finish reached too early: the HUD says those).
fn recipe_for(event: &PlayEvent) -> Option<SequenceRecipe> {
    Some(match event {
        // Two notes up a fifth: off you go.
        PlayEvent::RunStarted { .. } => cue_recipe(660.0, &[(0.0, 1.0), (0.12, 1.5)]),
        // One bright note.
        PlayEvent::GatePassed { .. } => cue_recipe(880.0, &[(0.0, 1.0)]),
        // A rising arpeggio to the octave.
        PlayEvent::RunFinished { .. } => cue_recipe(
            523.25,
            &[(0.0, 1.0), (0.12, 1.25), (0.24, 1.5), (0.36, 2.0)],
        ),
        // A quick high blip.
        PlayEvent::PieceFound { .. } => cue_recipe(1318.5, &[(0.0, 1.0), (0.06, 1.5)]),
        // The arpeggio, higher.
        PlayEvent::HuntCompleted { .. } => cue_recipe(
            783.99,
            &[(0.0, 1.0), (0.12, 1.25), (0.24, 1.5), (0.36, 2.0)],
        ),
        // Two notes down: not this body.
        PlayEvent::RunRefused { .. } => cue_recipe(330.0, &[(0.0, 1.0), (0.15, 0.75)]),
        PlayEvent::RunAbandoned { .. } | PlayEvent::FinishTooEarly { .. } => return None,
    })
}

/// Play the cue of each play event this frame, at the local body.
pub(super) fn play_cues(
    mut commands: Commands,
    mut messages: MessageReader<PlayEvent>,
    muted: Option<Res<crate::audio_mute::AudioMuted>>,
    bake_cache: Option<ResMut<BakedAudioCache>>,
    bodies: Query<&GlobalTransform, With<LocalPlayer>>,
) {
    let silent = muted.as_deref().is_none_or(|muted| muted.0);
    let (Some(mut bake_cache), false) = (bake_cache, silent) else {
        messages.clear();
        return;
    };
    let at = bodies
        .single()
        .map_or(Vec3::ZERO, GlobalTransform::translation);
    for event in messages.read() {
        if let Some(recipe) = recipe_for(event) {
            dispatch_one_shot_audio(
                &mut commands,
                &mut bake_cache,
                at,
                &SovereignAudioConfig::from_sequence(&recipe),
                CUE_VOLUME,
            );
        }
    }
}

/// The sound of a game's `sound` action (#2020), made as the kit's cues
/// are, each told apart by its pitch and its notes; `None` for one this
/// build does not know (a game holding one is inert, so never asked).
fn rule_sound_recipe(sound: RuleSound) -> Option<SequenceRecipe> {
    Some(match sound {
        // One clear note, a fifth over it after.
        RuleSound::Chime => cue_recipe(1046.5, &[(0.0, 1.0), (0.1, 1.5)]),
        // One round note and its octave struck together.
        RuleSound::Bell => cue_recipe(587.33, &[(0.0, 1.0), (0.0, 2.0)]),
        // Low, with a slow beat between two notes a hair apart.
        RuleSound::Gong => cue_recipe(98.0, &[(0.0, 1.0), (0.0, 1.012), (0.2, 1.0)]),
        // Two low knocks falling: a door going.
        RuleSound::Door => cue_recipe(146.83, &[(0.0, 1.0), (0.18, 0.75)]),
        // One short high tick.
        RuleSound::Click => cue_recipe(2093.0, &[(0.0, 1.0)]),
        // A low rough pair, a semitone apart, twice: wrong.
        RuleSound::Buzz => cue_recipe(
            130.81,
            &[(0.0, 1.0), (0.0, 1.059), (0.16, 1.0), (0.16, 1.059)],
        ),
        // A rising fanfare to the octave and back to the fifth.
        RuleSound::Fanfare => cue_recipe(
            523.25,
            &[
                (0.0, 1.0),
                (0.1, 1.0),
                (0.2, 1.25),
                (0.3, 1.5),
                (0.45, 2.0),
                (0.6, 1.5),
            ],
        ),
        RuleSound::Unknown => return None,
    })
}

/// Play the sounds the world's games queued in the fixed step (#2020), at
/// the local body as the cues are, and toast their lines. A sound is
/// dropped while muted, as a cue is; a line is shown whatever the sound.
pub(super) fn play_rule_cues(
    mut commands: Commands,
    cues: Option<ResMut<super::rules::RuleCues>>,
    muted: Option<Res<crate::audio_mute::AudioMuted>>,
    bake_cache: Option<ResMut<BakedAudioCache>>,
    bodies: Query<&GlobalTransform, With<LocalPlayer>>,
    toasts: Option<ResMut<crate::notify::Toasts>>,
    time: Res<Time>,
) {
    // Read first: a `&mut` taken with nothing to do still stamps (#1338).
    let Some(mut cues) = cues.filter(|cues| !cues.is_empty()) else {
        return;
    };
    let cues = &mut *cues;
    let sounds = std::mem::take(&mut cues.sounds);
    let messages = std::mem::take(&mut cues.messages);
    if !messages.is_empty()
        && let Some(mut toasts) = toasts
    {
        let now = time.elapsed_secs_f64();
        for line in messages {
            toasts.info(line, now);
        }
    }
    let silent = muted.as_deref().is_none_or(|muted| muted.0);
    let (Some(mut bake_cache), false) = (bake_cache, silent) else {
        return;
    };
    let at = bodies
        .single()
        .map_or(Vec3::ZERO, GlobalTransform::translation);
    for sound in sounds {
        if let Some(recipe) = rule_sound_recipe(sound) {
            dispatch_one_shot_audio(
                &mut commands,
                &mut bake_cache,
                at,
                &SovereignAudioConfig::from_sequence(&recipe),
                CUE_VOLUME,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::ZoneVehicles;
    use crate::play::AbandonReason;

    fn every_cue() -> Vec<SequenceRecipe> {
        [
            PlayEvent::RunStarted {
                course: String::new(),
                gates: 0,
            },
            PlayEvent::GatePassed {
                course: String::new(),
                passed: 0,
                gates: 0,
            },
            PlayEvent::RunFinished {
                course: String::new(),
                seconds: 0.0,
            },
            PlayEvent::PieceFound {
                hunt: String::new(),
                found: 0,
                pieces: 0,
            },
            PlayEvent::HuntCompleted {
                hunt: String::new(),
                seconds: 0.0,
                pieces: 2,
            },
            PlayEvent::RunRefused {
                course: String::new(),
                allowed: ZoneVehicles::Car,
                winged: false,
            },
        ]
        .iter()
        .map(|event| recipe_for(event).expect("a cue"))
        .chain(
            [
                RuleSound::Chime,
                RuleSound::Bell,
                RuleSound::Gong,
                RuleSound::Door,
                RuleSound::Click,
                RuleSound::Buzz,
                RuleSound::Fanfare,
            ]
            .map(|sound| rule_sound_recipe(sound).expect("a game's sound")),
        )
        .collect()
    }

    /// A game's line is toasted whatever the sound; its sound is dropped
    /// while muted, never queued for later (#2020); with nothing queued,
    /// nothing is stamped.
    #[test]
    fn a_games_lines_are_toasted_and_its_sounds_dropped_while_muted() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<crate::notify::Toasts>();
        world.insert_resource(crate::audio_mute::AudioMuted(true));
        world.init_resource::<super::super::rules::RuleCues>();
        let stamp = |world: &World| {
            (
                world
                    .get_resource_change_ticks::<super::super::rules::RuleCues>()
                    .expect("the cues")
                    .changed,
                world
                    .get_resource_change_ticks::<crate::notify::Toasts>()
                    .expect("the toasts")
                    .changed,
            )
        };
        let before = stamp(&world);
        world.run_system_once(play_rule_cues).expect("it runs");
        assert_eq!(stamp(&world), before, "nothing queued, nothing stamped");
        {
            let mut cues = world.resource_mut::<super::super::rules::RuleCues>();
            cues.sounds.push(RuleSound::Gong);
            cues.messages.push("The gate opens".into());
        }
        world.run_system_once(play_rule_cues).expect("it runs");
        assert!(world.resource::<super::super::rules::RuleCues>().is_empty());
        assert_eq!(
            world.resource::<crate::notify::Toasts>().shown(),
            [(crate::notify::ToastKind::Info, "The gate opens")]
        );
    }

    /// The seven sounds of a game (#2020) are seven: no two alike, and none
    /// a cue of the kit's own.
    #[test]
    fn a_games_sounds_are_told_apart() {
        let all = every_cue();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a, b);
            }
        }
        assert!(rule_sound_recipe(RuleSound::Unknown).is_none());
    }

    /// Shipped content is never clamped (the rule of the impact recipes in
    /// `audio_materials`): the bake envelope leaves every cue as written.
    #[test]
    fn no_cue_is_touched_by_the_bake_envelope() {
        use bevy_symbios_audio::{ClampToEnvelope, Envelope};
        for recipe in every_cue() {
            let mut clamped = recipe.clone();
            clamped.clamp_to_envelope(&Envelope::default());
            assert_eq!(clamped, recipe);
        }
    }

    /// Every cue sounds: its bake carries energy.
    #[test]
    fn every_cue_bakes_to_a_sound() {
        for recipe in every_cue() {
            let samples = bevy_symbios_audio::bake_sequence(&recipe);
            let energy: f32 = samples.iter().map(|s| s.abs()).sum();
            assert!(energy > 1.0, "a cue bakes to near silence: {energy}");
        }
    }

    #[test]
    fn an_abandoned_run_and_an_early_finish_make_no_sound() {
        assert!(
            recipe_for(&PlayEvent::RunAbandoned {
                course: String::new(),
                reason: AbandonReason::Travel
            })
            .is_none()
        );
        assert!(
            recipe_for(&PlayEvent::FinishTooEarly {
                course: String::new(),
                gates_left: 1
            })
            .is_none()
        );
    }
}
