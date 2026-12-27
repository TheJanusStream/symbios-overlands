//! What a record's sound is baked as: the job a construct's or a voice's audio
//! becomes, its loop closed so that no seam is heard. Asked by the world
//! builder that plays it, by the audio editor that auditions it, and by the
//! tests of whoever writes a sound into a record.

use crate::pds::SovereignAudioConfig;

/// The sample rate a construct's `Patch` audio is baked at - a worn part's
/// too, since it is spawned as a construct. 22.05 kHz halves the baked and
/// cached buffers, and per-construct hums sit under its 11 kHz Nyquist (#568,
/// the ambient rate too). The audio pop-out auditions a construct's patch at
/// this rate and [`CONSTRUCT_PATCH_SECS`] (#1330), so what the owner hears
/// while editing is what the world will play.
pub const CONSTRUCT_PATCH_SAMPLE_RATE: u32 = 22_050;

/// The length of a construct's baked `Patch` loop, in seconds: long enough
/// for transients to read, short enough that the loop seam is imperceptible.
/// The pop-out auditions at this length too (#1330): a 0.4 Hz sweep swells
/// over a four-second audition and stutters in this one-second loop.
pub const CONSTRUCT_PATCH_SECS: f32 = 1.0;

/// How long a construct's `Patch` is baked for and thrown away before its
/// loop is kept, in seconds (#1385).
///
/// Every filter in a bake starts from rest and the loop is played whole, so
/// without it the loop's first sample is a cold filter's and its last a
/// settled one's: with every rate closed ([`close_the_loop`]) a tonal voice
/// still stepped 2.4-12 times the largest step inside its loop, once a second.
/// A quarter second settles every filter the seeded voices use and brought
/// each of them to or under that largest step, for a quarter more synthesis.
///
/// The pop-out auditions a construct patch the same way, with this warm-up
/// and the seam fade ([`CONSTRUCT_PATCH_LOOP_FADE_SECS`]): since
/// bevy_symbios_audio 0.6 its monitor takes both, and settles the loop with
/// the arithmetic [`gen_jobs::AudioBakeJob::Patch`] uses (#1386).
pub const CONSTRUCT_PATCH_WARMUP_SECS: f32 = 0.25;

/// How much of a construct's `Patch` past the end of its loop is baked and
/// faded back into the loop's head, in seconds (#1387).
///
/// A closed rate and a warm filter settle everything PERIODIC in a patch, but
/// a noise source is not periodic: the seam joins two unrelated noise samples,
/// and under a heavy low-pass the in-loop steps are tiny while the seam's is
/// not, so it reads as a soft tick once a second. Measured over all 266
/// distinct avatar voice patches, 19 of them - in 7 of 38 voices, every one
/// carrying a noise layer - stepped past the largest step inside their own
/// loop, the wagon's roll worst at 6.3 times it. Which detune buckets fail is
/// the dice: the bucket seeds the noise.
///
/// 10 ms is 220 samples at [`CONSTRUCT_PATCH_SAMPLE_RATE`]. The length is not
/// load-bearing: every fade from 5 ms to 50 ms closed every seam in the
/// census, so this is the shortest that is comfortably past the click and
/// still far under the 1 s loop. What matters is the LAW, and the law lives
/// with the indexing in [`gen_jobs::AudioBakeJob::Patch`]: it sums to one,
/// because the tail and the head are correlated and an equal-power pair would
/// leave the faded window 2 dB hot on every one of the 266.
pub const CONSTRUCT_PATCH_LOOP_FADE_SECS: f32 = 0.01;

/// The rate, in hertz, of a node that repeats on its own clock: an
/// oscillator's pitch, an LFO's rate, a chorus's internal sweep. `None` for
/// every node that does not (noise, filters, gains, envelopes).
fn loop_rate(kind: &bevy_symbios_audio::NodeKind) -> Option<f32> {
    use bevy_symbios_audio::NodeKind;
    match kind {
        NodeKind::Sine(o) => Some(o.freq_hz),
        NodeKind::Square(o) => Some(o.freq_hz),
        NodeKind::Sawtooth(o) => Some(o.freq_hz),
        NodeKind::Triangle(o) => Some(o.freq_hz),
        NodeKind::Lfo(l) => Some(l.rate_hz),
        NodeKind::Chorus(c) => Some(c.rate_hz),
        _ => None,
    }
}

/// Set the rate [`loop_rate`] reads; a no-op on a node without one.
fn set_loop_rate(kind: &mut bevy_symbios_audio::NodeKind, hz: f32) {
    use bevy_symbios_audio::NodeKind;
    match kind {
        NodeKind::Sine(o) => o.freq_hz = hz,
        NodeKind::Square(o) => o.freq_hz = hz,
        NodeKind::Sawtooth(o) => o.freq_hz = hz,
        NodeKind::Triangle(o) => o.freq_hz = hz,
        NodeKind::Lfo(l) => l.rate_hz = hz,
        NodeKind::Chorus(c) => c.rate_hz = hz,
        _ => {}
    }
}

/// The nearest rate to `hz` that runs a whole number of cycles in a loop of
/// `secs`. Plain rounding, so a swell slower than half a cycle a loop stops:
/// it holds the value it starts on (an LFO's `offset`, for a sine), which is
/// what the owner chose over quickening every slow swell to one cycle a loop.
fn closed_rate(hz: f32, secs: f32) -> f32 {
    (hz * secs).round() / secs
}

/// Close a `Patch`'s loop (#1385): move every rate in it to a whole number of
/// cycles in `secs`, and return what moved, as `(node, from, to)`.
///
/// A `Patch` is baked to one buffer and looped WHOLE, with no crossfade, so a
/// sine at 38.8 Hz ends its one-second loop part-way through a cycle and the
/// seam is a step: measured at 51-86 times the largest step inside the loop, a
/// thump once a second. A slow swell snaps back the same way. Rounding at bake
/// time closes every loop a record can hold - the seeded voices, the catalogue
/// and whatever an owner authored - at the price of moving an authored pitch
/// by up to half a cycle a loop (half a hertz here), which nobody hears, and
/// of stilling a swell slower than half a cycle a loop, which played only the
/// first sliver of itself before snapping back anyway: of the catalogue's 123
/// construct patches, 62 carried such a rate, nearly all a 0.13-0.45 Hz swell. The audio pop-out auditions a construct's patch
/// through this too, so the editor plays the rates the world does. A closed
/// rate is half of a closed loop; the other half is
/// [`CONSTRUCT_PATCH_WARMUP_SECS`].
///
/// A rate within the wire's own quantum (1e-4) of a closed one is set exactly
/// but not reported.
pub fn close_the_loop(
    patch: &mut bevy_symbios_audio::AudioPatch,
    secs: f32,
) -> Vec<(bevy_symbios_audio::NodeId, f32, f32)> {
    let mut moved = Vec::new();
    for node in &mut patch.graph.nodes {
        let Some(hz) = loop_rate(&node.kind) else {
            continue;
        };
        let closed = closed_rate(hz, secs);
        if (closed - hz).abs() > 1e-4 {
            moved.push((node.id, hz, closed));
        }
        set_loop_rate(&mut node.kind, closed);
    }
    moved
}

/// Whether every rate in `patch` already closes a loop of `secs`, so
/// [`close_the_loop`] would move nothing - asked before cloning a patch to
/// close it.
pub fn loop_is_closed(patch: &bevy_symbios_audio::AudioPatch, secs: f32) -> bool {
    patch.graph.nodes.iter().all(|node| {
        loop_rate(&node.kind).is_none_or(|hz| (closed_rate(hz, secs) - hz).abs() <= 1e-4)
    })
}

/// Build the offloadable bake job for a construct's *procedural* audio config.
/// `None` for non-procedural variants or malformed JSON (the construct then
/// simply doesn't hum). Construct patches loop on a
/// [`CONSTRUCT_PATCH_SECS`] window at [`CONSTRUCT_PATCH_SAMPLE_RATE`], with
/// the loop closed first ([`close_the_loop`]), baked after a
/// [`CONSTRUCT_PATCH_WARMUP_SECS`] warm-up and seamed with a
/// [`CONSTRUCT_PATCH_LOOP_FADE_SECS`] fade. The heavy synth runs
/// off-thread via `offload`. A sequence that `rests` between its
/// passes is baked to ring out ([`rung_out`]).
pub fn construct_bake_job(
    audio: &SovereignAudioConfig,
    rests: bool,
) -> Option<gen_jobs::AudioBakeJob> {
    match audio {
        SovereignAudioConfig::None
        | SovereignAudioConfig::Unknown
        | SovereignAudioConfig::Referenced { .. } => None,
        SovereignAudioConfig::Patch { .. } => Some(gen_jobs::AudioBakeJob::Patch {
            patch: {
                let mut patch = audio.parse_patch()?;
                close_the_loop(&mut patch, CONSTRUCT_PATCH_SECS);
                patch
            },
            sample_rate: CONSTRUCT_PATCH_SAMPLE_RATE,
            duration_secs: CONSTRUCT_PATCH_SECS,
            warmup_secs: CONSTRUCT_PATCH_WARMUP_SECS,
            loop_fade_secs: CONSTRUCT_PATCH_LOOP_FADE_SECS,
        }),
        SovereignAudioConfig::Sequence { .. } => Some(gen_jobs::AudioBakeJob::Sequence {
            recipe: match audio.parse_sequence()? {
                recipe if rests => rung_out(recipe),
                recipe => recipe,
            },
        }),
    }
}

/// `recipe` as a sound that rests plays it: once, from its first beat, until
/// the last note has died away. A loop's own length cuts its tails, because
/// the loop's start carries them on; before a silence they would be cut dead.
fn rung_out(mut recipe: bevy_symbios_audio::SequenceRecipe) -> bevy_symbios_audio::SequenceRecipe {
    let end = recipe
        .tracks
        .iter()
        .flat_map(|track| &track.events)
        .map(|note| note.time_beats + note.gate_beats + note.release_beats)
        .fold(recipe.duration_beats, f32::max);
    if end.is_finite() {
        recipe.duration_beats = end;
    }
    recipe.loop_start_beats = None;
    recipe.loop_crossfade_beats = 0.0;
    recipe
}

/// Test helper: run the construct bake path synchronously, returning
/// `(wav_bytes, sample_rate)` to match the prior contract.
#[cfg(any(test, feature = "test-kit"))]
pub fn bake_construct_wav_bytes(audio: &SovereignAudioConfig) -> Option<(Vec<u8>, u32)> {
    let job = construct_bake_job(audio, false)?;
    let sample_rate = match &job {
        gen_jobs::AudioBakeJob::Patch { sample_rate, .. } => *sample_rate,
        gen_jobs::AudioBakeJob::Sequence { recipe } => recipe.sample_rate,
    };
    match gen_jobs::GenJob::AudioBake(job).run() {
        gen_jobs::GenResult::Audio(bytes) => Some((bytes, sample_rate)),
        _ => None,
    }
}

#[cfg(any(test, feature = "test-kit"))]
pub mod checks {
    //! What a voice may not do, read off its graph: every voice of the catalogue and of the vehicles is asked.

    use bevy_symbios_audio::{AudioPatch, Connection, NodeId, NodeKind};

    use super::{CONSTRUCT_PATCH_SECS, close_the_loop};

    /// Every `Gain` whose `"gain"` input can pull its multiplier below zero,
    /// with the lowest value it reaches (#1348).
    ///
    /// `Gain` multiplies by `gain + input("gain")` and has no floor, so a trough
    /// below zero flips the signal's phase instead of silencing it. The bound is
    /// exact for every shape an LFO can take, since each spans `[-1, 1]`, and is
    /// summed over the connections on the port. A port fed by anything but a
    /// constant or an LFO has no static bound and is not reported.
    pub fn gain_troughs(patch: &AudioPatch) -> Vec<(NodeId, f32)> {
        let kinds: std::collections::BTreeMap<NodeId, &NodeKind> = patch
            .graph
            .nodes
            .iter()
            .map(|node| (node.id, &node.kind))
            .collect();
        let mut troughs = Vec::new();
        for node in &patch.graph.nodes {
            let NodeKind::Gain(gain) = &node.kind else {
                continue;
            };
            let Some(sources) = node.inputs.get("gain") else {
                continue;
            };
            let mut low = gain.gain;
            let mut bounded = true;
            for source in sources {
                match source {
                    Connection::Constant { value } => low += value,
                    Connection::Node { id, amount } => match kinds.get(id) {
                        Some(NodeKind::Lfo(lfo)) => {
                            low += amount * lfo.offset - (amount * lfo.depth).abs()
                        }
                        _ => bounded = false,
                    },
                }
            }
            // Fixed-point quantisation on the wire is 1e-4; below that a trough
            // that touches zero is a trough that touches zero.
            if bounded && low < -1e-3 {
                troughs.push((node.id, low));
            }
        }
        troughs
    }

    /// Every node whose rate the construct bake would move to close its
    /// one-second loop, with the rate it was written at (#1385): an oscillator
    /// (`Sine`, `Square`, `Sawtooth`, `Triangle`) or a modulator (`Lfo`, and a
    /// `Chorus`'s internal sweep) that does not run a whole number of cycles in
    /// `CONSTRUCT_PATCH_SECS`.
    ///
    /// The structural twin of [`gain_troughs`], and read off the bake's own
    /// rounding rather than restating it, so the guard and the fix cannot
    /// disagree about which rates close the loop.
    pub fn off_loop_rates(patch: &AudioPatch) -> Vec<(NodeId, f32)> {
        close_the_loop(&mut patch.clone(), CONSTRUCT_PATCH_SECS)
            .into_iter()
            .map(|(node, from, _)| (node, from))
            .collect()
    }
}
