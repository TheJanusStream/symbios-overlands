//! Per-construct spatial-audio bake-and-attach.
//!
//! Mirrors the [`crate::loading`] ambient-bake pipeline but at the
//! per-entity granularity that constructs need: when a
//! [`Generator`](crate::pds::Generator)
//! carries a non-`None` [`SovereignAudioConfig`] on its `audio` field,
//! we dispatch a background bake on
//! [`bevy::tasks::AsyncComputeTaskPool`] and, on completion, give the
//! construct's spawned entity a looping spatial voice
//! ([`super::voice_budget::LoopingVoice`]). The voice budget hands it an
//! [`AudioPlayer`] while it is among the audible voices that reach the
//! listener loudest and takes the player away again when it is not (#1557,
//! #1562), fading either way. Bevy's built-in spatial-audio attenuation does
//! the positional panning at runtime (with the listener's ears handed over
//! swapped, `camera::camera_listener`, #1561).
//!
//! # Listener
//!
//! [`SpatialListener`] is already attached to the active camera in
//! [`crate::camera`], so no listener-side wiring is needed here.
//!
//! # Pipeline shape
//!
//! ```text
//! spawn_generator()                       Update
//!     │                                     │
//!     └── dispatch_construct_audio()  ──>  poll_spatial_audio_tasks()
//!         resolves via BakedAudioCache:     drains finished bakes,
//!         Ready  → attach immediately       promotes cache → Ready,
//!         Pending→ join waiter list         attaches a held-back
//!         miss   → register + spawn         LoopingVoice to every waiter
//!         SpatialAudioBakeTask{key}
//! ```
//!
//! The cache ([`BakedAudioCache`]) is keyed by the serialised audio
//! config, so identical constructs - within one compile pass and
//! across the recompiles every World Editor edit triggers - share a
//! single bake. On the wasm build the bake pool *is* the main thread,
//! so every cache hit is a frame stall avoided.

use std::collections::BTreeMap;

use bevy::audio::{AudioPlayer, AudioSource, PlaybackMode, PlaybackSettings, SpatialScale, Volume};
use bevy::prelude::*;
use bevy::tasks::Task;

use crate::pds::SovereignAudioConfig;
use crate::pds::sanitize::limits;
use crate::pds::sound::DEFAULT_REACH_M;
use crate::sound_clock::{Pcm16, SoundClock, soften_ends};

/// Spatial-scale applied to looping construct + avatar-voice emitters. Bevy's
/// default spatial scale is `1.0` (one world-unit = one audio-unit), under
/// which rodio's inverse-distance falloff makes a small body's hum / shimmer
/// near-inaudible unless the camera is almost on top of it (the "only audible
/// when zoomed right in" report). The scale multiplies both emitter and
/// listener positions, so shrinking it stretches the audible range
/// proportionally - `0.25` ≈ carries ~4× farther - letting an avatar's engine
/// hum or arcane shimmer read from a normal viewing distance. One-shot impact
/// SFX keep the default scale (they fire right next to the listener).
///
/// The voice budget's audible radius is worked out from it
/// ([`super::voice_budget::VOICE_AUDIBLE_RADIUS_M`], #1557), so a new scale
/// moves where these voices stop being mixed too.
///
/// This is the scale of a node that does not say how far it is heard
/// ([`DEFAULT_REACH_M`]); one that does has its own ([`Emitter::playback`]).
pub(crate) const CONSTRUCT_SPATIAL_SCALE: f32 = 1.0 / DEFAULT_REACH_M;

/// The sample rate a construct's `Patch` audio is baked at - a worn part's
/// too, since it is spawned as a construct. 22.05 kHz halves the baked and
/// cached buffers, and per-construct hums sit under its 11 kHz Nyquist (#568,
/// the ambient rate too). The audio pop-out auditions a construct's patch at
/// this rate and [`CONSTRUCT_PATCH_SECS`] (#1330), so what the owner hears
/// while editing is what the world will play.
pub(crate) const CONSTRUCT_PATCH_SAMPLE_RATE: u32 = 22_050;

/// The length of a construct's baked `Patch` loop, in seconds: long enough
/// for transients to read, short enough that the loop seam is imperceptible.
/// The pop-out auditions at this length too (#1330): a 0.4 Hz sweep swells
/// over a four-second audition and stutters in this one-second loop.
pub(crate) const CONSTRUCT_PATCH_SECS: f32 = 1.0;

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
pub(crate) const CONSTRUCT_PATCH_WARMUP_SECS: f32 = 0.25;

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
pub(crate) const CONSTRUCT_PATCH_LOOP_FADE_SECS: f32 = 0.01;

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
pub(crate) fn close_the_loop(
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
pub(crate) fn loop_is_closed(patch: &bevy_symbios_audio::AudioPatch, secs: f32) -> bool {
    patch.graph.nodes.iter().all(|node| {
        loop_rate(&node.kind).is_none_or(|hz| (closed_rate(hz, secs) - hz).abs() <= 1e-4)
    })
}

/// Playback settings for a looping, spatial construct / avatar-voice emitter:
/// Bevy's `LOOP` shape, spatialised, with the gentler [`CONSTRUCT_SPATIAL_SCALE`]
/// so the loop carries across a normal viewing distance, starting every pass
/// at `loop_start` - from [`baked_loop_start`], `None` to loop from the first
/// sample.
pub(crate) fn looping_construct_playback(
    loop_start: Option<std::time::Duration>,
) -> PlaybackSettings {
    PlaybackSettings {
        spatial: true,
        spatial_scale: Some(SpatialScale::new(CONSTRUCT_SPATIAL_SCALE)),
        start_position: loop_start,
        ..PlaybackSettings::LOOP
    }
}

/// How one node's sound carries, as the player needs it
/// ([`crate::pds::SoundCarry`], read by [`Emitter::of`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emitter {
    /// Heard at full strength out to here (m).
    pub(crate) reach: f32,
    /// The least and the most silence between two passes, in seconds.
    pub(crate) rest: Option<(f64, f64)>,
    /// What sets its place on the wall clock apart from another's of the same
    /// length ([`crate::sound_clock::SoundClock`]): read from the record, so
    /// every visitor has the same one.
    pub(crate) seed: u64,
}

impl Emitter {
    /// The emitter `carry` describes. One `worn` on a body reaches no further
    /// than [`MAX_WORN_SOUND_REACH_M`](limits::MAX_WORN_SOUND_REACH_M).
    pub(crate) fn of(carry: Option<&crate::pds::SoundCarry>, seed: u64, worn: bool) -> Self {
        let reach = carry.map_or(DEFAULT_REACH_M, |carry| carry.reach.0);
        let most = if worn {
            limits::MAX_WORN_SOUND_REACH_M
        } else {
            limits::MAX_SOUND_REACH_M
        };
        Self {
            reach: reach.clamp(limits::MIN_SOUND_REACH_M, most),
            rest: carry
                .and_then(|carry| carry.rest)
                .map(|rest| (f64::from(rest.least.0), f64::from(rest.most.0))),
            seed,
        }
    }

    /// The playback of its loop: [`looping_construct_playback`] with its own
    /// reach. Distance takes nothing inside one scaled unit, so the scale is
    /// one over the reach.
    fn playback(&self, loop_start: Option<std::time::Duration>) -> PlaybackSettings {
        PlaybackSettings {
            spatial_scale: Some(SpatialScale::new(1.0 / self.reach)),
            ..looping_construct_playback(loop_start)
        }
    }

    /// The clock its clip of `secs` plays by, looping from `loop_start` or,
    /// if it rests, whole.
    pub(crate) fn clock(
        &self,
        loop_start: Option<std::time::Duration>,
        secs: f64,
    ) -> Option<SoundClock> {
        match self.rest {
            Some(rest) => SoundClock::resting(self.seed, secs, rest),
            None => {
                let from = loop_start.map_or(0.0, |start| start.as_secs_f64());
                SoundClock::looping(self.seed, from, secs)
            }
        }
    }
}

/// Where the buffer `audio` bakes to loops from, as a looping player's
/// `start_position`, or `None` when it loops from its first sample (#1341).
///
/// A `Sequence` bake folds its crossfade tail into the loop region from
/// `loop_start_beats` on and cuts the buffer at its end, so the seam it
/// smooths runs from the last sample back to the loop start. bevy_audio
/// loops `skip_duration(start).repeat_infinite()` for a `start_position`: a
/// loop of the buffer from the loop start to the end, whose run-up is never
/// replayed. A `Patch` has no run-up and loops whole, and a `Referenced` clip
/// is not baked here at all.
///
/// Asked of the recipe exactly as `gen-jobs` bakes it - clamped to the default
/// `Envelope` first - so the start is the sample the mixdown folded its tail
/// into, never one a clamp moved. Shared by both looping world players: this
/// file's construct emitters and the ambient bed's player.
pub(crate) fn baked_loop_start(audio: &SovereignAudioConfig) -> Option<std::time::Duration> {
    use bevy_symbios_audio::ClampToEnvelope as _;
    let SovereignAudioConfig::Sequence { .. } = audio else {
        return None;
    };
    let mut recipe = audio.parse_sequence()?;
    recipe.clamp_to_envelope(&bevy_symbios_audio::Envelope::default());
    bevy_symbios_audio::sequence_loop_start(&recipe)
}

/// How the spatial-audio bake should be attached once it completes.
#[derive(Clone, Copy, Debug)]
pub enum BakeAttachmentMode {
    /// Construct emitter - looping, sticky on the target entity, every pass
    /// from `loop_start` ([`baked_loop_start`]), and played only while the
    /// voice budget lets it ([`super::voice_budget`]). Carried here rather
    /// than looked up when the bake lands, because a waiter holds only its
    /// entity and this mode: the config is in hand where the mode is made.
    LoopingConstruct {
        loop_start: Option<std::time::Duration>,
        /// How far it is heard, how it rests, and its place on the clock.
        emitter: Emitter,
    },
    /// One-shot impact / footstep - `PlaybackMode::Despawn` so the
    /// carrier entity GCs itself when the sound ends. `volume` is the
    /// linear gain in `[0, 1]`.
    OneShot { volume: f32 },
}

/// In-flight audio bake for one cache key. Targets waiting on the
/// result live in the [`BakedAudioCache`]'s `Pending` entry for `key`,
/// so any number of identical constructs (or repeated impacts) share a
/// single bake.
#[derive(Component)]
pub struct SpatialAudioBakeTask {
    pub key: String,
    pub task: Task<crate::offload::GenResult>,
    /// Short stable job name for the offload diagnostics pairing (#671) -
    /// a hash of `key`, because the key itself is a full serialized audio
    /// config and would bloat the NDJSON.
    job_name: String,
    /// Session-relative time the poll logged `OffloadJobStarted`; `None`
    /// until the first poll sees the task. Dispatch sites deliberately
    /// don't log it themselves - they'd each need `Time` + `SessionLog`
    /// threaded through the (hot) contact-audio path, while the poll runs
    /// within a frame of dispatch anyway.
    started_logged_at: Option<f64>,
}

/// Short stable diagnostics name for a bake keyed by the full serialized
/// config: `audio_bake_{hash}`. Stable across sessions for the same
/// config, so `--analyze-session` and `--diff-sessions` pair and compare
/// the same sound's bakes.
fn bake_job_name(key: &str) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    format!("audio_bake_{:08x}", h.finish())
}

/// Hard cap on retained baked buffers. Keys are full serialised audio
/// configs and values pin `AudioSource` byte buffers, so the cache must
/// stay bounded across long editing sessions and portal hops; FIFO
/// eviction (Ready entries only - evicting a Pending entry would orphan
/// its waiters) keeps the most recently authored sounds resident.
const MAX_BAKED_AUDIO_ENTRIES: usize = 64;

/// One cache slot: a bake in flight (with the entities to attach once
/// it lands) or the finished shared buffer.
enum BakedAudioEntry {
    Pending(Vec<(Entity, BakeAttachmentMode)>),
    Ready(BakedClip),
}

/// A finished bake, as every entity that plays it needs it.
#[derive(Clone, Default)]
struct BakedClip {
    /// The shared buffer.
    handle: Handle<AudioSource>,
    /// Its RMS ([`super::voice_budget::wav_rms`]), which the voice budget
    /// ranks a looping voice by (#1562).
    level: Option<f32>,
    /// How long it is, in seconds, which its clock counts passes in.
    secs: Option<f64>,
}

/// Content-keyed cache of baked procedural audio buffers.
///
/// The key is the serialised [`SovereignAudioConfig`], so the cache is
/// hit by: identical constructs within one compile pass (five
/// teleporters bake one hum), the same constructs across recompiles
/// (every World Editor edit used to re-bake every audio-carrying
/// construct from scratch), and repeated terrain impacts on the same
/// material (which used to bake per footstep). This matters most on
/// wasm, where the "async" bake pool runs on the main thread and every
/// avoided bake is an avoided frame stall.
///
/// Reset by `ui::logout::cleanup_on_logout`, FIFO-bounded at
/// [`MAX_BAKED_AUDIO_ENTRIES`] otherwise.
#[derive(Resource, Default)]
pub struct BakedAudioCache {
    entries: std::collections::HashMap<String, BakedAudioEntry>,
    /// Insertion order for FIFO eviction.
    order: std::collections::VecDeque<String>,
}

impl BakedAudioCache {
    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }

    /// Diagnostics footprint (#802): the count of retained `Ready` buffers and
    /// their total byte size (looking each handle up in `sources`). `Pending`
    /// entries carry no buffer yet, so they count toward neither. Feeds the
    /// `audio.bake.cache_*` gauges so the cache's memory weight is visible.
    pub fn retained_footprint(&self, sources: &Assets<AudioSource>) -> (usize, usize) {
        let mut count = 0;
        let mut bytes = 0;
        for entry in self.entries.values() {
            if let BakedAudioEntry::Ready(clip) = entry {
                count += 1;
                if let Some(source) = sources.get(&clip.handle) {
                    bytes += source.bytes.len();
                }
            }
        }
        (count, bytes)
    }

    /// Evict oldest `Ready` entries until under the cap. `Pending`
    /// entries are never evicted - their waiter lists must survive
    /// until the bake lands.
    fn evict_to_cap(&mut self) {
        while self.entries.len() > MAX_BAKED_AUDIO_ENTRIES {
            let Some(pos) = self
                .order
                .iter()
                .position(|k| matches!(self.entries.get(k), Some(BakedAudioEntry::Ready(..))))
            else {
                // Everything is Pending (pathological) - nothing safely
                // evictable; allow temporary overshoot.
                break;
            };
            if let Some(key) = self.order.remove(pos) {
                self.entries.remove(&key);
            }
        }
    }
}

/// Attach the baked buffer to `target` with the playback shape `mode`
/// asks for: a construct's loop as a held-back voice the budget plays when
/// it is near enough ([`super::voice_budget::attach_looping_voice`]), a
/// one-shot as a player at once. Uses `try_insert` so an insert on a
/// despawned target is a silent no-op - the orphan case (room rebuild
/// between dispatch and bake completion) is common enough during editing
/// that warn-logs would drown the channel, and in Bevy 0.18 a plain
/// `insert` on a missing entity panics through the command error handler
/// instead of dropping quietly.
fn attach_baked_audio(
    commands: &mut Commands,
    target: Entity,
    mode: BakeAttachmentMode,
    clip: BakedClip,
) {
    match mode {
        BakeAttachmentMode::LoopingConstruct {
            loop_start,
            emitter,
        } => {
            super::voice_budget::attach_looping_voice(
                commands,
                target,
                clip.handle,
                emitter.playback(loop_start),
                clip.level,
                clip.secs.and_then(|secs| emitter.clock(loop_start, secs)),
            );
        }
        BakeAttachmentMode::OneShot { volume } => {
            let settings = PlaybackSettings {
                mode: PlaybackMode::Despawn,
                spatial: true,
                volume: Volume::Linear(volume.clamp(0.0, 1.0)),
                ..PlaybackSettings::ONCE
            };
            commands
                .entity(target)
                .try_insert((AudioPlayer::new(clip.handle), settings));
        }
    }
}

/// What the cache key of a sound baked to rest ends in, after its config: no
/// JSON ends so.
const RESTING_KEY: &str = " rests";

/// Resolve `audio` through the bake cache: attach immediately on a
/// `Ready` hit, join the waiter list of an in-flight bake, or register
/// a fresh `Pending` entry and dispatch the bake task. Callers have
/// already filtered the non-procedural variants.
fn request_baked_audio(
    commands: &mut Commands,
    bake_cache: &mut BakedAudioCache,
    audio: &SovereignAudioConfig,
    target: Entity,
    mode: BakeAttachmentMode,
) {
    // A sound that rests is baked to ring out and to begin and end in
    // silence, so it is another clip than the same sound looped.
    let rests = matches!(mode, BakeAttachmentMode::LoopingConstruct { emitter, .. } if emitter.rest.is_some());
    let key = match serde_json::to_string(audio) {
        Ok(key) if rests => format!("{key}{RESTING_KEY}"),
        Ok(key) => key,
        Err(e) => {
            // Plain-data types - this is unreachable in practice, and a
            // construct without its hum is the right degraded mode.
            warn!("Construct audio config failed to serialise for bake cache: {e}");
            return;
        }
    };

    match bake_cache.entries.get_mut(&key) {
        Some(BakedAudioEntry::Ready(clip)) => {
            let baked = clip.clone();
            attach_baked_audio(commands, target, mode, baked);
        }
        Some(BakedAudioEntry::Pending(waiters)) => {
            waiters.push((target, mode));
        }
        None => {
            // Build the offloadable job first; a malformed procedural config
            // yields no job - the construct simply doesn't hum, and we leave no
            // cache entry so a corrected config can re-bake later.
            let Some(job) = construct_bake_job(audio, rests) else {
                return;
            };
            bake_cache
                .entries
                .insert(key.clone(), BakedAudioEntry::Pending(vec![(target, mode)]));
            bake_cache.order.push_back(key.clone());
            bake_cache.evict_to_cap();

            let task = crate::offload::offload(crate::offload::GenJob::AudioBake(job));
            let job_name = bake_job_name(&key);
            commands.spawn(SpatialAudioBakeTask {
                key,
                task,
                job_name,
                started_logged_at: None,
            });
        }
    }
}

/// Dispatch a background bake for the given construct's audio config.
/// No-op when the variant carries no procedural data
/// ([`None`](crate::pds::SovereignAudioConfig::None) /
/// [`Unknown`](crate::pds::SovereignAudioConfig::Unknown) /
/// [`Referenced`](crate::pds::SovereignAudioConfig::Referenced) -
/// Referenced will eventually flow through the audio resolver, #308).
///
/// The bake runs off the main thread on `AsyncComputeTaskPool`; the
/// poll system below gives `target` its looping voice once the bytes are
/// ready, and the voice budget plays it from there.
pub fn dispatch_construct_audio(
    commands: &mut Commands,
    audio_cache: &mut super::audio_resolver::BlobAudioCache,
    bake_cache: &mut BakedAudioCache,
    target: Entity,
    audio: &SovereignAudioConfig,
    emitter: Emitter,
) {
    match audio {
        // Silent / forward-compat - nothing to dispatch.
        SovereignAudioConfig::None | SovereignAudioConfig::Unknown => {}
        // External asset - hand the reference to the audio resolver,
        // which fetches and gives `target` its looping voice once bytes
        // arrive, through the same voice-budget door the bake uses. The
        // settings shape matches what poll_spatial_audio_tasks would
        // apply for the LoopingConstruct mode (spatial=true + LOOP).
        SovereignAudioConfig::Referenced { source } => {
            super::audio_resolver::request_blob_audio(
                commands,
                audio_cache,
                source,
                super::audio_resolver::AudioReferenceTarget::AttachToEntity {
                    entity: target,
                    // A fetched clip is no bake of ours: nothing says where a
                    // loop in it starts, so it loops whole - and nothing says
                    // how long it is before it is decoded, so it has no place
                    // on the clock and does not rest.
                    settings: emitter.playback(None),
                },
            );
        }
        // Procedural - resolve through the content-keyed bake cache:
        // identical configs (the same construct re-spawned by a room
        // recompile, or N copies of one catalogue item) share a single
        // bake and a single buffer. The loop start is worked out here, where
        // the config is in hand, and rides in the mode: a waiter holds only
        // its entity and its mode until the bake lands.
        SovereignAudioConfig::Patch { .. } | SovereignAudioConfig::Sequence { .. } => {
            request_baked_audio(
                commands,
                bake_cache,
                audio,
                target,
                BakeAttachmentMode::LoopingConstruct {
                    loop_start: baked_loop_start(audio),
                    emitter,
                },
            );
        }
    }
}

/// Spawn a transient one-shot audio entity at `position` and dispatch
/// a bake of `audio`. Once the bake completes, an `AudioPlayer` with
/// `PlaybackMode::Despawn` is attached so the entity self-cleans after
/// the sound finishes. Used by [`crate::audio_materials`]'s terrain
/// impact-trigger system for footstep / landing SFX.
///
/// `volume` is the linear volume in `[0, 1]` for the playback. Caller
/// is responsible for clamping; values outside the range are passed
/// through to Bevy's `Volume::Linear` unchanged.
pub fn dispatch_one_shot_audio(
    commands: &mut Commands,
    bake_cache: &mut BakedAudioCache,
    position: Vec3,
    audio: &SovereignAudioConfig,
    volume: f32,
) {
    if matches!(
        audio,
        SovereignAudioConfig::None
            | SovereignAudioConfig::Unknown
            | SovereignAudioConfig::Referenced { .. }
    ) {
        return;
    }
    // Pre-spawn the carrier entity at the impact location so the
    // attach (cache hit: this frame; cache miss: when the bake lands)
    // can target it deterministically. Bevy's spatial audio reads the
    // entity's Transform, so positioning here means even an immediate
    // attach has a stable source position.
    let target = commands
        .spawn((
            Transform::from_translation(position),
            GlobalTransform::default(),
            Visibility::default(),
            crate::world_builder::RoomEntity,
        ))
        .id();
    // Cached path: repeated impacts on the same material (the caller
    // bakes at unit volume and scales at playback) hit `Ready` after
    // the first bake and never touch the bake pool again.
    request_baked_audio(
        commands,
        bake_cache,
        audio,
        target,
        BakeAttachmentMode::OneShot { volume },
    );
}

/// Drain finished spatial bakes: promote the cache entry to `Ready`
/// and attach the shared buffer to every entity that queued on it.
///
/// Targets despawned between dispatch and completion (room transition,
/// recompile) make the insert a queued-and-dropped no-op - rapid room
/// rebuilds during editing make orphan waiters common, so no warn-log.
///
/// Also owns the offload diagnostics for this job family (#671):
/// `OffloadJobStarted` on first sight of a task (≤ 1 frame after
/// dispatch, always before its Completed), `OffloadJobCompleted` /
/// `OffloadJobFailed` at drain - one pair per *bake*, never per cache
/// hit, so the hot contact-audio path stays emission-free.
pub fn poll_spatial_audio_tasks(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut SpatialAudioBakeTask)>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut bake_cache: ResMut<BakedAudioCache>,
    time: Res<Time>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
    // Diagnostics side-channel (#802): `Option` so a headless / test app that
    // schedules the audio systems without the metrics plugin can't panic on a
    // missing registry - audio playback must never depend on diagnostics.
    mut metrics: Option<ResMut<crate::diagnostics::MetricsRegistry>>,
) {
    let now = time.elapsed_secs_f64();
    for (task_entity, mut bake) in tasks.iter_mut() {
        // Start marker for the B-2 timeline + the task_never_resolves
        // replay rule's pairing.
        let started_at = match bake.started_logged_at {
            Some(t) => t,
            None => {
                session_log.info(
                    now,
                    crate::diagnostics::event::EventPayload::OffloadJobStarted {
                        job: bake.job_name.clone(),
                    },
                );
                bake.started_logged_at = Some(now);
                now
            }
        };
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut bake.task))
        else {
            continue;
        };
        commands.entity(task_entity).despawn();

        // Pull the waiter list out of the Pending slot. A missing entry
        // means the cache was cleared (logout) mid-bake - nothing to
        // attach, nothing to retain.
        let waiters = match bake_cache.entries.remove(&bake.key) {
            Some(BakedAudioEntry::Pending(waiters)) => waiters,
            Some(ready @ BakedAudioEntry::Ready(..)) => {
                // Shouldn't happen (one task per key), but restoring the
                // Ready entry beats discarding a usable buffer.
                bake_cache.entries.insert(bake.key.clone(), ready);
                Vec::new()
            }
            None => Vec::new(),
        };

        let crate::offload::GenResult::Audio(mut bytes) = result else {
            // Unreachable: an AudioBake job yields Audio. Stay graceful - drop
            // the entry so a corrected config can re-bake.
            session_log.warn(
                now,
                crate::diagnostics::event::EventPayload::OffloadJobFailed {
                    job: bake.job_name.clone(),
                    reason: "bake produced no audio".to_string(),
                },
            );
            bake_cache.order.retain(|k| k != &bake.key);
            continue;
        };
        session_log.info(
            now,
            crate::diagnostics::event::EventPayload::OffloadJobCompleted {
                job: bake.job_name.clone(),
                duration_secs: now - started_at,
            },
        );
        // Per-bake latency + buffer size as queryable histograms (#802), so the
        // spawn-hitch and buffer-weight hypotheses can be read off the metrics
        // tab rather than reconstructed from timeline events.
        if let Some(metrics) = metrics.as_deref_mut() {
            crate::diagnostics::samplers::audio_voice_baked(metrics, now - started_at, bytes.len());
        }
        // A few hundred samples, so it is no work for the frame.
        if bake.key.ends_with(RESTING_KEY) {
            soften_ends(&mut bytes);
        }
        // Measured once, here, for the voice budget's ranking (#1562) and for
        // the clock.
        let clip = BakedClip {
            level: super::voice_budget::wav_rms(&bytes),
            secs: Pcm16::of(&bytes).map(|wav| wav.secs()),
            handle: audio_sources.add(AudioSource {
                bytes: bytes.into(),
            }),
        };
        bake_cache
            .entries
            .insert(bake.key.clone(), BakedAudioEntry::Ready(clip.clone()));

        for (target, mode) in waiters {
            attach_baked_audio(&mut commands, target, mode, clip.clone());
        }
    }
}

/// Build the offloadable bake job for a construct's *procedural* audio config.
/// `None` for non-procedural variants or malformed JSON (the construct then
/// simply doesn't hum). Construct patches loop on a
/// [`CONSTRUCT_PATCH_SECS`] window at [`CONSTRUCT_PATCH_SAMPLE_RATE`], with
/// the loop closed first ([`close_the_loop`]), baked after a
/// [`CONSTRUCT_PATCH_WARMUP_SECS`] warm-up and seamed with a
/// [`CONSTRUCT_PATCH_LOOP_FADE_SECS`] fade. The heavy synth runs
/// off-thread via [`crate::offload`]. A sequence that `rests` between its
/// passes is baked to ring out ([`rung_out`]).
pub(crate) fn construct_bake_job(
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
#[cfg(test)]
pub(crate) fn bake_construct_wav_bytes(audio: &SovereignAudioConfig) -> Option<(Vec<u8>, u32)> {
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

/// Build a gentle teleporter hum - a quiet sine drone around 110 Hz
/// (low A) with a slow LFO modulating amplitude via a filter sweep.
/// Used by the [`crate::catalogue::items::tools::my_teleporter`] entry as the
/// concrete proof-of-concept for #301's per-construct audio pipeline.
///
/// Reuses the impact patch's filter-as-amplitude-shaper trick (see
/// [`crate::audio_materials`] module docstring) because the audio
/// crate has no direct amplitude-multiplier node.
pub fn teleporter_hum_patch() -> bevy_symbios_audio::AudioPatch {
    use bevy_symbios_audio::{
        AudioPatch, BiquadLowpass, Connection, GraphNode, Lfo, LfoShape, NodeGraph, NodeId,
        NodeKind, SineOsc,
    };
    let sine_id = NodeId(0);
    let lfo_id = NodeId(1);
    let filter_id = NodeId(2);

    let sine = GraphNode {
        id: sine_id,
        kind: NodeKind::Sine(SineOsc {
            freq_hz: 110.0,
            phase_offset: 0.0,
            // Slightly below unity so the filter sweep adding LFO
            // modulation doesn't push the output past 1.0 and into
            // clipping territory.
            amplitude: 0.6,
        }),
        inputs: BTreeMap::new(),
    };
    let lfo = GraphNode {
        id: lfo_id,
        kind: NodeKind::Lfo(Lfo {
            rate_hz: 0.4,
            shape: LfoShape::Sine,
            // Output sweep [0, 1] for the filter modulation.
            depth: 0.5,
            offset: 0.5,
        }),
        inputs: BTreeMap::new(),
    };
    let mut filter_inputs = BTreeMap::new();
    filter_inputs.insert("in".to_string(), vec![Connection::from_node(sine_id)]);
    // LFO sweeps the filter cutoff between ~150 Hz and ~650 Hz, so the
    // 110 Hz sine fundamental plus its harmonics breathe in and out.
    filter_inputs.insert(
        "cutoff_hz".to_string(),
        vec![Connection::modulation(lfo_id, 500.0)],
    );
    let filter = GraphNode {
        id: filter_id,
        kind: NodeKind::BiquadLowpass(BiquadLowpass {
            cutoff_hz: 150.0,
            q: 1.5,
        }),
        inputs: filter_inputs,
    };

    AudioPatch {
        seed: 0,
        graph: NodeGraph {
            nodes: vec![sine, lfo, filter],
            output: filter_id,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::SovereignAssetReference;

    fn ready_entry() -> BakedAudioEntry {
        BakedAudioEntry::Ready(BakedClip::default())
    }

    /// The offload-diagnostics job name (#671) must be deterministic for a
    /// given config (Started/Completed pair up, and `--diff-sessions`
    /// compares the same sound across runs) and distinct across configs
    /// (two concurrent bakes must not alias in `task_never_resolves`).
    #[test]
    fn bake_job_names_are_stable_and_distinct() {
        let a = bake_job_name("config-a");
        assert_eq!(a, bake_job_name("config-a"), "stable per config");
        assert_ne!(a, bake_job_name("config-b"), "distinct across configs");
        assert!(a.starts_with("audio_bake_"), "family-prefixed: {a}");
    }

    #[test]
    fn bake_cache_evicts_oldest_ready_at_cap() {
        let mut cache = BakedAudioCache::default();
        for i in 0..=MAX_BAKED_AUDIO_ENTRIES {
            let key = format!("cfg-{i}");
            cache.entries.insert(key.clone(), ready_entry());
            cache.order.push_back(key);
            cache.evict_to_cap();
        }
        assert_eq!(cache.entries.len(), MAX_BAKED_AUDIO_ENTRIES);
        // FIFO: the first-inserted key is the one that went.
        assert!(!cache.entries.contains_key("cfg-0"));
        assert!(
            cache
                .entries
                .contains_key(&format!("cfg-{}", MAX_BAKED_AUDIO_ENTRIES))
        );
    }

    #[test]
    fn bake_cache_never_evicts_pending_entries() {
        let mut cache = BakedAudioCache::default();
        // Oldest entry is Pending - it must survive eviction because
        // its waiter list points at live entities.
        cache.entries.insert(
            "pending-0".into(),
            BakedAudioEntry::Pending(vec![(
                Entity::PLACEHOLDER,
                BakeAttachmentMode::LoopingConstruct {
                    loop_start: None,
                    emitter: Emitter::of(None, 0, false),
                },
            )]),
        );
        cache.order.push_back("pending-0".into());
        for i in 1..=MAX_BAKED_AUDIO_ENTRIES {
            let key = format!("cfg-{i}");
            cache.entries.insert(key.clone(), ready_entry());
            cache.order.push_back(key);
            cache.evict_to_cap();
        }
        assert!(cache.entries.contains_key("pending-0"));
        // The oldest READY entry was sacrificed instead.
        assert!(!cache.entries.contains_key("cfg-1"));
    }

    #[test]
    fn retained_footprint_counts_ready_bytes_and_skips_pending() {
        // A real Assets store so the byte-summing (not just the count) is
        // exercised: one Ready buffer of a known size, plus a Pending entry
        // (no buffer yet) that must not be counted.
        let mut sources = Assets::<AudioSource>::default();
        let handle = sources.add(AudioSource {
            bytes: vec![0u8; 320].into(),
        });

        let mut cache = BakedAudioCache::default();
        cache.entries.insert(
            "ready".into(),
            BakedAudioEntry::Ready(BakedClip {
                handle,
                ..BakedClip::default()
            }),
        );
        cache.entries.insert(
            "pending".into(),
            BakedAudioEntry::Pending(vec![(
                Entity::PLACEHOLDER,
                BakeAttachmentMode::LoopingConstruct {
                    loop_start: None,
                    emitter: Emitter::of(None, 0, false),
                },
            )]),
        );

        let (count, bytes) = cache.retained_footprint(&sources);
        assert_eq!(count, 1, "only the Ready buffer is retained");
        assert_eq!(bytes, 320, "sums the Ready buffer's byte length");
    }

    #[test]
    fn identical_configs_serialise_to_identical_cache_keys() {
        // The whole caching scheme rests on this: two constructs (or
        // two recompile passes) carrying equal configs must coalesce.
        let a = SovereignAudioConfig::Patch {
            patch: crate::pds::audio::SovereignAudioPatch::from_native(&teleporter_hum_patch()),
        };
        let b = SovereignAudioConfig::Patch {
            patch: crate::pds::audio::SovereignAudioPatch::from_native(&teleporter_hum_patch()),
        };
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
    }

    #[test]
    fn no_audio_variants_return_none() {
        assert!(bake_construct_wav_bytes(&SovereignAudioConfig::None).is_none());
        assert!(bake_construct_wav_bytes(&SovereignAudioConfig::Unknown).is_none());
        assert!(
            bake_construct_wav_bytes(&SovereignAudioConfig::Referenced {
                source: SovereignAssetReference::default(),
            })
            .is_none()
        );
    }

    #[test]
    fn default_variants_bake_to_silent_buffers() {
        // The structured mirror (#311) replaces the JSON-stash with
        // typed fields, so there's no longer a "malformed JSON" failure
        // path at this layer. A default Patch / Sequence carries an
        // empty graph that bakes to a buffer of zeros - non-None.
        let p = SovereignAudioConfig::Patch {
            patch: crate::pds::audio::SovereignAudioPatch::default(),
        };
        let s = SovereignAudioConfig::Sequence {
            recipe: crate::pds::audio::SovereignSequenceRecipe::default(),
        };
        assert!(bake_construct_wav_bytes(&p).is_some());
        assert!(bake_construct_wav_bytes(&s).is_some());
    }

    #[test]
    fn teleporter_hum_bakes_to_audible_wav() {
        let patch = teleporter_hum_patch();
        let stash = SovereignAudioConfig::from_patch(&patch);
        let (bytes, sample_rate) =
            bake_construct_wav_bytes(&stash).expect("hum bakes successfully");
        assert!(bytes.starts_with(b"RIFF"), "WAV header present");
        assert_eq!(sample_rate, 22_050);
        // 1 second at 22.05 kHz mono 16-bit PCM = ~44 KB raw + ~44 byte
        // header. Sanity-check the magnitude.
        assert!(
            bytes.len() > 40_000,
            "hum WAV should be at least 40 KB; got {}",
            bytes.len()
        );
    }

    /// Seed 3's ambient recipe, as a construct can carry it.
    fn seeded_recipe() -> bevy_symbios_audio::SequenceRecipe {
        let scene = crate::seeded_defaults::SceneCharacter::for_did("did:plc:loop_start");
        crate::seeded_defaults::AmbientRecipe::from_scene(&scene, 3).recipe
    }

    /// #1341: a construct's looping player of a baked sequence starts every
    /// pass at the loop start its bake has, the end of the seeded bed's run-up,
    /// and everything with no loop point loops from its first sample. The
    /// control, run at HEAD before the fix:
    /// `looping_construct_playback().start_position` was `None` for all of
    /// them.
    #[test]
    fn a_looping_construct_plays_from_the_loop_start_its_bake_has() {
        let bed = SovereignAudioConfig::from_sequence(&seeded_recipe());
        assert_eq!(
            looping_construct_playback(baked_loop_start(&bed)).start_position,
            seeded_recipe()
                .loop_start_beats
                .map(std::time::Duration::from_secs_f32),
            "the seeded bed loops from the end of its run-up"
        );
        let unlooped = SovereignAudioConfig::from_sequence(&bevy_symbios_audio::SequenceRecipe {
            loop_start_beats: None,
            ..seeded_recipe()
        });
        for (what, audio) in [
            ("a sequence with no loop point", unlooped),
            (
                "a patch",
                SovereignAudioConfig::from_patch(&teleporter_hum_patch()),
            ),
            (
                "a referenced clip",
                SovereignAudioConfig::Referenced {
                    source: SovereignAssetReference::default(),
                },
            ),
            ("no audio", SovereignAudioConfig::None),
        ] {
            assert_eq!(
                looping_construct_playback(baked_loop_start(&audio)).start_position,
                None,
                "{what}"
            );
        }
    }

    /// #1557: a construct's looping voice - baked or fetched - arrives held
    /// back, with what it plays kept on the entity and no player yet, so the
    /// voice budget decides whether it plays before any sink is built. A
    /// one-shot still plays at once.
    #[test]
    fn a_construct_voice_arrives_held_back_and_a_one_shot_plays_at_once() {
        use super::super::audio_resolver::{
            AudioReferenceEntry, AudioReferenceKey, AudioReferenceTarget, BlobAudioCache,
            request_blob_audio,
        };
        use super::super::voice_budget::{HeldBackVoice, LoopingVoice};

        let mut world = World::new();
        let mut clips = Assets::<AudioSource>::default();
        let mut clip = || {
            clips.add(AudioSource {
                bytes: std::sync::Arc::from(Vec::new()),
            })
        };
        let (baked_clip, fetched_clip, cue_clip) = (clip(), clip(), clip());
        let (baked, fetched, cue) = (
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
        );
        let loop_start = Some(std::time::Duration::from_secs(2));

        attach_baked_audio(
            &mut world.commands(),
            baked,
            BakeAttachmentMode::LoopingConstruct {
                loop_start,
                emitter: Emitter::of(None, 0, false),
            },
            BakedClip {
                handle: baked_clip.clone(),
                level: Some(0.25),
                secs: Some(5.0),
            },
        );
        attach_baked_audio(
            &mut world.commands(),
            cue,
            BakeAttachmentMode::OneShot { volume: 0.5 },
            BakedClip {
                handle: cue_clip,
                ..BakedClip::default()
            },
        );
        // A fetched clip the resolver already holds attaches on request.
        let reference = SovereignAssetReference::Url {
            url: "https://example.org/hum.ogg".into(),
        };
        let mut cache = BlobAudioCache::default();
        cache.insert_bounded(
            AudioReferenceKey::from_reference(&reference).expect("a key"),
            AudioReferenceEntry::Ready(fetched_clip.clone()),
        );
        request_blob_audio(
            &mut world.commands(),
            &mut cache,
            &reference,
            AudioReferenceTarget::AttachToEntity {
                entity: fetched,
                settings: looping_construct_playback(None),
            },
        );
        world.flush();

        // The level the budget ranks it by (#1562): the bake's measured RMS,
        // and none for a fetched clip, which nothing here decodes.
        for (what, entity, clip, start, level) in [
            ("baked", baked, &baked_clip, loop_start, Some(0.25)),
            ("fetched", fetched, &fetched_clip, None, None),
        ] {
            let voice = world.entity(entity);
            assert!(voice.contains::<HeldBackVoice>(), "{what}: held back");
            assert!(
                !voice.contains::<AudioPlayer>() && !voice.contains::<PlaybackSettings>(),
                "{what}: no player until the budget gives it one"
            );
            let kept = voice.get::<LoopingVoice>().expect("a looping voice");
            assert_eq!(&kept.clip, clip, "{what}: its clip");
            assert_eq!(
                kept.settings.start_position, start,
                "{what}: its loop start"
            );
            assert!(matches!(kept.settings.mode, PlaybackMode::Loop), "{what}");
            assert_eq!(kept.level, level, "{what}: its level");
        }
        let cue = world.entity(cue);
        assert!(cue.contains::<AudioPlayer>(), "a one-shot plays at once");
        assert!(matches!(
            cue.get::<PlaybackSettings>().expect("settings").mode,
            PlaybackMode::Despawn
        ));
        assert!(!cue.contains::<LoopingVoice>() && !cue.contains::<HeldBackVoice>());
    }

    /// The start is asked of the recipe as gen-jobs BAKES it - clamped to the
    /// default `Envelope` first - not as the record holds it. A tempo past the
    /// envelope's ceiling is where the two part: 2 000 BPM is baked at 1 000,
    /// so a loop start three beats in is 180 ms, not 90. The bake's own length
    /// says gen-jobs clamped it the same way: two clamps that must agree.
    #[test]
    fn the_loop_start_is_asked_of_the_recipe_as_it_is_baked() {
        let recipe = bevy_symbios_audio::SequenceRecipe {
            bpm: 2_000.0,
            sample_rate: 22_050,
            duration_beats: 4.0,
            loop_start_beats: Some(3.0),
            ..Default::default()
        };
        let config = SovereignAudioConfig::from_sequence(&recipe);
        assert_eq!(
            config.parse_sequence().expect("a recipe").bpm,
            2_000.0,
            "the record holds the tempo unclamped"
        );
        let as_baked = std::time::Duration::from_millis(180);
        assert_ne!(
            bevy_symbios_audio::sequence_loop_start(&recipe),
            Some(as_baked),
            "unclamped, the loop start is somewhere else"
        );
        assert_eq!(baked_loop_start(&config), Some(as_baked));

        let (bytes, rate) = bake_construct_wav_bytes(&config).expect("a sequence bakes");
        assert_eq!(rate, 22_050);
        let data = bytes
            .windows(4)
            .position(|chunk| chunk == b"data")
            .expect("a data chunk");
        let data_bytes = u32::from_le_bytes(bytes[data + 4..data + 8].try_into().expect("a size"));
        assert_eq!(
            data_bytes / 2,
            5_292,
            "four beats at 1 000 BPM and 22.05 kHz, in 16-bit samples: gen-jobs \
             clamped the tempo too"
        );
    }
}
