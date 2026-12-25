//! Ambient-audio bake: the loading gate's fifth task.
//!
//! The frame the room record lands, [`start_ambient_bake`] reads the
//! room's `environment.ambient_audio`, picks the right pipeline
//! (no-audio fast path / referenced-asset resolver / procedural bake on
//! `AsyncComputeTaskPool`), and publishes the result as
//! [`AmbientHandle`]; [`swap_ambient_player_to_handle`] turns that handle
//! into the looping ambient player in-game, once the [`AmbientSettle`]
//! quiet window has drained so the sink isn't born mid-stall.

use bevy::prelude::*;

use crate::state::LiveRoomRecord;

/// Resolved ambient-track handle for the active room. Inserted exactly
/// once during `AppState::Loading` so the loading gate is unblocked
/// even when a room carries no ambient audio (`None` / `Referenced` /
/// `Unknown` / parse-error variants all land here as `AmbientHandle(None)`).
///
/// A `Some(_)` value is the [`Handle<AudioSource>`](bevy::audio::AudioSource)
/// the world-builder will hand to a Bevy `AudioPlayer` once the InGame
/// state takes over; `None` is the explicit "no ambient track" signal,
/// distinct from "still baking".
///
/// **`None` is not the same as "it failed" (#1246 f341).** It used to be:
/// a dead Referenced URL installed `AmbientHandle(None)` and the loading
/// row, which is computed purely from this resource existing, ticked
/// "Ambient soundscape" green - the same as a successful bake and the same
/// as a room with no audio. The distinction now lives in the sibling
/// [`AmbientResolveFailed`], which is inserted alongside.
#[derive(Resource, Debug, Clone)]
pub struct AmbientHandle(pub Option<Handle<bevy::audio::AudioSource>>);

/// Why there is no ambient bed, when the reason is a failure rather than a
/// choice (#1246 f341).
///
/// A sibling marker rather than a payload on [`AmbientHandle`] because
/// fourteen places read that resource for the handle alone, and widening it
/// would have made every one of them state a case they do not care about.
/// Absent means "no failure": a room with no ambient audio, or one whose
/// bake succeeded.
#[derive(Resource, Debug, Clone, Copy)]
pub struct AmbientResolveFailed {
    pub failure: crate::world_builder::asset_failure::AssetFailure,
}

/// Where the baked bed in [`AmbientHandle`] loops from (#1341): its player's
/// `start_position`, so every pass starts at the loop start the mixdown folded
/// its crossfade tail into, and the run-up before it is never replayed.
///
/// It names the handle it belongs to, and is inserted with that handle by the
/// poll that baked it - carried on the bake task from where the config was in
/// hand - rather than read off [`LiveAmbientConfig`] when the player spawns.
/// The live config moves the moment an edit lands, while the bake of the
/// config before it can still be in flight, and a player spawned from that
/// bake would loop from the newer bed's start. A handle this does not name -
/// a referenced clip, a patch, a sequence with no loop point - loops from its
/// first sample.
///
/// A sibling rather than a second field on [`AmbientHandle`], for the reason
/// [`AmbientResolveFailed`] is one.
#[derive(Resource, Debug, Clone, Copy)]
pub(crate) struct AmbientLoopStart {
    handle: bevy::asset::AssetId<bevy::audio::AudioSource>,
    start: std::time::Duration,
}

impl AmbientLoopStart {
    /// Where `handle` loops from, when this is its loop start.
    fn of(&self, handle: &Handle<bevy::audio::AudioSource>) -> Option<std::time::Duration> {
        (self.handle == handle.id()).then_some(self.start)
    }
}

/// In-flight ambient-bake task. Carries WAV bytes (mono 16-bit PCM)
/// produced by the audio crate's [`bake_sequence`](bevy_symbios_audio::bake_sequence)
/// / [`bake`](bevy_symbios_audio::bake()) +
/// `samples_to_wav_bytes_pcm16`
/// pipeline. [`poll_ambient_task`] wraps these as `AudioSource` and
/// writes [`AmbientHandle`].
#[derive(Component)]
pub(crate) struct AmbientBakeTask(
    bevy::tasks::Task<crate::offload::GenResult>,
    /// Session-relative seconds at dispatch, for the E-4 completion latency.
    f64,
    /// Where the bed this task bakes loops from ([`AmbientLoopStart`]).
    Option<std::time::Duration>,
);

/// In-flight *in-game* ambient re-bake task - the editor counterpart of
/// [`AmbientBakeTask`]. Kept as a distinct component so the loading-gate
/// poll and the in-game poll never drain each other's tasks (the two run
/// in different `AppState`s and own separate pipelines).
#[derive(Component)]
pub(crate) struct AmbientRebakeTask(
    bevy::tasks::Task<crate::offload::GenResult>,
    /// Session-relative seconds at dispatch, for the E-4 completion latency.
    f64,
    /// Where the bed this task bakes loops from ([`AmbientLoopStart`]).
    Option<std::time::Duration>,
);

/// A bed on its way, whichever of the two started it: the loading gate's own
/// bake can still be running in the world, when the gate opened without it
/// (#2069).
type AnyAmbientBake = Or<(With<AmbientRebakeTask>, With<AmbientBakeTask>)>;

/// Which half of the ambient pipeline a task belongs to. Drives the small
/// behavioral splits inside the shared dispatch/poll cores; everything else
/// (pipeline routing, fallback warns, latency metrics, completion events)
/// is identical on both sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AmbientBakeSide {
    /// One-shot bake dispatched by the loading gate (`AppState::Loading`).
    LoadingGate,
    /// Debounced re-bake driven by in-game record edits (`AppState::InGame`).
    Rebake,
}

/// The task-component side of an ambient bake, letting
/// [`dispatch_ambient_config`] and [`poll_ambient_task`] serve both the
/// loading gate ([`AmbientBakeTask`]) and the in-game re-bake
/// ([`AmbientRebakeTask`]) from one core each.
pub(crate) trait AmbientTask:
    Component<Mutability = bevy::ecs::component::Mutable> + Sized
{
    /// Which pipeline half this task type serves.
    const SIDE: AmbientBakeSide;

    fn new(
        task: bevy::tasks::Task<crate::offload::GenResult>,
        dispatched_at: f64,
        loop_start: Option<std::time::Duration>,
    ) -> Self;
    fn task_mut(&mut self) -> &mut bevy::tasks::Task<crate::offload::GenResult>;
    /// Session-relative seconds at dispatch, for the E-4 completion latency.
    fn dispatched_at(&self) -> f64;
    /// Where the bed this task bakes loops from, worked out where its config
    /// was in hand ([`crate::world_builder::spatial_audio::baked_loop_start`]).
    fn loop_start(&self) -> Option<std::time::Duration>;
}

impl AmbientTask for AmbientBakeTask {
    const SIDE: AmbientBakeSide = AmbientBakeSide::LoadingGate;

    fn new(
        task: bevy::tasks::Task<crate::offload::GenResult>,
        dispatched_at: f64,
        loop_start: Option<std::time::Duration>,
    ) -> Self {
        Self(task, dispatched_at, loop_start)
    }
    fn task_mut(&mut self) -> &mut bevy::tasks::Task<crate::offload::GenResult> {
        &mut self.0
    }
    fn dispatched_at(&self) -> f64 {
        self.1
    }
    fn loop_start(&self) -> Option<std::time::Duration> {
        self.2
    }
}

impl AmbientTask for AmbientRebakeTask {
    const SIDE: AmbientBakeSide = AmbientBakeSide::Rebake;

    fn new(
        task: bevy::tasks::Task<crate::offload::GenResult>,
        dispatched_at: f64,
        loop_start: Option<std::time::Duration>,
    ) -> Self {
        Self(task, dispatched_at, loop_start)
    }
    fn task_mut(&mut self) -> &mut bevy::tasks::Task<crate::offload::GenResult> {
        &mut self.0
    }
    fn dispatched_at(&self) -> f64 {
        self.1
    }
    fn loop_start(&self) -> Option<std::time::Duration> {
        self.2
    }
}

/// Wrap freshly-baked WAV bytes into an [`AudioSource`]
/// handle, or `None` for the no-audio variants. Shared by the loading-gate
/// poll and the in-game re-bake poll.
fn wrap_baked_handle(
    result: Option<Vec<u8>>,
    audio_sources: &mut Assets<bevy::audio::AudioSource>,
) -> Option<Handle<bevy::audio::AudioSource>> {
    result.map(|bytes| {
        audio_sources.add(bevy::audio::AudioSource {
            bytes: bytes.into(),
        })
    })
}

/// Latch flipped on by [`start_ambient_bake`] once it has either
/// inserted [`AmbientHandle`] directly (no-audio fast path) or kicked
/// off the dispatch - bake task for procedural variants, resolver
/// fetch for [`SovereignAssetReference`](crate::pds::SovereignAssetReference)
/// Referenced variants. Without
/// this guard the Referenced path would re-queue itself every frame
/// during the resolver fetch window.
#[derive(Resource)]
pub(crate) struct AmbientBakeStarted;

/// The ambient config currently realised as the playing [`AmbientPlayer`].
///
/// The loading gate bakes the ambient bed exactly once; this resource lets
/// the *in-game* re-bake ([`rebake_ambient_on_record_change`]) tell apart a
/// record edit that touched the ambient bed (a re-roll, a "Reset to
/// default", a direct audio edit - restart the loop) from one that didn't
/// (a terrain or colour tweak - leave the music alone). Initialised by
/// [`start_ambient_bake`] and cleared by [`reset_ambient_bake_state`].
#[derive(Resource, Default)]
pub(crate) struct LiveAmbientConfig(Option<crate::pds::SovereignAudioConfig>);

/// The audio handle currently fed to the live [`AmbientPlayer`].
///
/// [`swap_ambient_player_to_handle`] respawns the looping player only when
/// [`AmbientHandle`] differs from this - so a re-bake landing a new handle
/// swaps the loop, while an unchanged handle is a no-op (no per-frame
/// churn, no reliance on a fragile change-tick across schedules).
#[derive(Resource, Default)]
pub(crate) struct PlayingAmbient(Option<Handle<bevy::audio::AudioSource>>);

impl PlayingAmbient {
    /// Forget the currently-playing handle. Called from the logout
    /// teardown after the [`AmbientPlayer`] entity is despawned, so a
    /// later login doesn't think a (now-gone) loop is still playing and
    /// releases the baked `AudioSource` bytes promptly.
    pub(crate) fn clear(&mut self) {
        self.0 = None;
    }
}

/// The sample rate a world ambient `Patch` is baked at. 22.05 kHz halves the
/// baked and decoded buffers, and ambient content sits under its 11 kHz
/// Nyquist (#568; a seeded ambient `Sequence` carries the same rate). The
/// audio pop-out auditions an ambient patch at this rate and
/// [`AMBIENT_PATCH_SECS`] (#1330), so what the owner hears while editing is
/// what the world will play.
pub(crate) const AMBIENT_PATCH_SAMPLE_RATE: u32 = 22_050;

/// The length of a baked world ambient `Patch` loop, in seconds (the audio
/// crate's example envelope; a `Sequence` carries its own length).
pub(crate) const AMBIENT_PATCH_SECS: f32 = 4.0;

/// Bake the room's ambient track into WAV bytes off the main thread.
///
/// Returns `Some(job)` for procedural variants (the heavy synth is then run
/// off-thread via [`crate::offload`]); `None` for variants that yield no audio
/// under this loading-gate path:
///
/// * [`SovereignAudioConfig::None`](crate::pds::SovereignAudioConfig::None)
///   / [`SovereignAudioConfig::Unknown`](crate::pds::SovereignAudioConfig::Unknown):
///   no ambient track requested.
/// * [`SovereignAudioConfig::Referenced`](crate::pds::SovereignAudioConfig::Referenced): handled by the audio
///   resolver path (filed under #308); this gate inserts `None` so the
///   loading gate progresses, and the resolver patches the handle in
///   later once bytes arrive.
/// * Malformed JSON inside `Patch` / `Sequence`: logged at warn-level
///   by the caller, treated as "no audio" so a corrupt record never
///   blocks room load.
pub(crate) fn ambient_bake_job(
    audio: &crate::pds::SovereignAudioConfig,
) -> Option<gen_jobs::AudioBakeJob> {
    use crate::pds::SovereignAudioConfig;

    match audio {
        SovereignAudioConfig::None
        | SovereignAudioConfig::Unknown
        | SovereignAudioConfig::Referenced { .. } => None,
        SovereignAudioConfig::Patch { .. } => Some(gen_jobs::AudioBakeJob::Patch {
            patch: audio.parse_patch()?,
            sample_rate: AMBIENT_PATCH_SAMPLE_RATE,
            duration_secs: AMBIENT_PATCH_SECS,
            // Cold and unfaded, as the pop-out auditions it: neither the
            // construct loop's warm-up (#1385) nor its seam fade (#1387) was
            // carried to the bed. The bed is four seconds of wind or water,
            // not a filtered tonal voice, and whether it wants either is one
            // decision for the owner (#1386 holds the pop-out's half of it).
            warmup_secs: 0.0,
            loop_fade_secs: 0.0,
        }),
        SovereignAudioConfig::Sequence { .. } => Some(gen_jobs::AudioBakeJob::Sequence {
            recipe: audio.parse_sequence()?,
        }),
    }
}

/// Test helper: run the full procedural bake path (parse → `gen-jobs` synth →
/// WAV) synchronously - what the offloaded task produces, minus the dispatch.
#[cfg(test)]
fn bake_ambient_wav_bytes(audio: &crate::pds::SovereignAudioConfig) -> Option<Vec<u8>> {
    let job = ambient_bake_job(audio)?;
    match gen_jobs::GenJob::AudioBake(job).run() {
        gen_jobs::GenResult::Audio(bytes) => Some(bytes),
        _ => None,
    }
}

/// Shared dispatch core for [`start_ambient_bake`] and
/// [`rebake_ambient_on_record_change`]: route an ambient config down the
/// right pipeline and spawn a `T` task for the procedural variants.
///
/// * `None` / `Unknown`: no-audio fast path - insert [`AmbientHandle`]
///   directly so the loading gate unblocks (or the swap system despawns
///   the player) without spinning up a task that would just return None.
/// * `Referenced`: hand the reference to the audio resolver, which fetches
///   the bytes and writes `AmbientHandle(Some(_))` on success or
///   `AmbientHandle(None)` on failure.
/// * `Patch` / `Sequence`: synth off the render frame via the offload seam
///   (native: AsyncComputeTaskPool; wasm: Web Worker). Malformed configs
///   log an [`AmbientBakeFallback`](crate::diagnostics::event::EventPayload::AmbientBakeFallback)
///   warn and fall back to silence so a corrupt record never blocks room
///   load or wedges the live bed.
fn dispatch_ambient_config<T: AmbientTask>(
    commands: &mut Commands,
    audio_cache: &mut crate::world_builder::audio_resolver::BlobAudioCache,
    audio: &crate::pds::SovereignAudioConfig,
    time: &Time,
    session_log: &mut crate::diagnostics::SessionLog,
) {
    match audio {
        crate::pds::SovereignAudioConfig::None | crate::pds::SovereignAudioConfig::Unknown => {
            commands.insert_resource(AmbientHandle(None));
        }
        crate::pds::SovereignAudioConfig::Referenced { source } => {
            crate::world_builder::audio_resolver::request_blob_audio(
                commands,
                audio_cache,
                source,
                crate::world_builder::audio_resolver::AudioReferenceTarget::AmbientHandle,
            );
        }
        crate::pds::SovereignAudioConfig::Patch { .. }
        | crate::pds::SovereignAudioConfig::Sequence { .. } => match ambient_bake_job(audio) {
            Some(job) => {
                // Start marker for the B-2 timeline + the AmbientBakeStall replay
                // rule's start→end pairing - loading gate only. A superseded
                // re-bake is despawned mid-flight by its dispatcher, so a paired
                // Started with no Completed could read as a false stall (#631).
                // (The `EventPayload` variant is distinct from the same-named
                // `AmbientBakeStarted` marker resource the gate inserts.)
                if T::SIDE == AmbientBakeSide::LoadingGate {
                    let variant = if matches!(audio, crate::pds::SovereignAudioConfig::Patch { .. })
                    {
                        "patch"
                    } else {
                        "sequence"
                    };
                    session_log.info(
                        time.elapsed_secs_f64(),
                        crate::diagnostics::event::EventPayload::AmbientBakeStarted {
                            variant: variant.to_string(),
                        },
                    );
                }
                commands.spawn(T::new(
                    crate::offload::offload(crate::offload::GenJob::AudioBake(job)),
                    time.elapsed_secs_f64(),
                    crate::world_builder::spatial_audio::baked_loop_start(audio),
                ));
            }
            // Malformed Patch/Sequence JSON → treat as "no audio".
            None => {
                session_log.warn(
                    time.elapsed_secs_f64(),
                    crate::diagnostics::event::EventPayload::AmbientBakeFallback {
                        reason: "malformed Patch/Sequence config".to_string(),
                    },
                );
                commands.insert_resource(AmbientHandle(None));
            }
        },
    }
}

/// Dispatch the ambient bake the frame `LiveRoomRecord` lands. Reads
/// the room's `environment.ambient_audio`, hands it to
/// [`dispatch_ambient_config`], and flips the latch. Subsequent frames are
/// no-ops because [`AmbientHandle`] either gets inserted directly
/// (no-audio variants) or the [`AmbientBakeTask`] component is in flight.
pub(crate) fn start_ambient_bake(
    mut commands: Commands,
    room_record: Option<Res<LiveRoomRecord>>,
    started: Option<Res<AmbientBakeStarted>>,
    mut audio_cache: ResMut<crate::world_builder::audio_resolver::BlobAudioCache>,
    mut live_cfg: ResMut<LiveAmbientConfig>,
    time: Res<Time>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
) {
    // Wait until the room record has landed and we haven't already
    // dispatched the ambient pipeline (the latch flips on the frame
    // dispatch happens, so subsequent frames are no-ops).
    let Some(record) = room_record else {
        return;
    };
    if started.is_some() {
        return;
    }

    let audio = record.0.environment.ambient_audio.clone();
    // Anchor the in-game re-bake against the config the loading gate is
    // baking now, so the first real edit (not the record landing) is what
    // triggers a live re-bake.
    live_cfg.0 = Some(audio.clone());

    dispatch_ambient_config::<AmbientBakeTask>(
        &mut commands,
        &mut audio_cache,
        &audio,
        &time,
        &mut session_log,
    );
    commands.insert_resource(AmbientBakeStarted);
}

/// Marker for the entity that plays the room's ambient track. One
/// per active room - despawned (along with its `AudioPlayer`) when the
/// room transitions or the player logs out.
#[derive(Component)]
pub struct AmbientPlayer;

/// Looping playback settings for the ambient bed, born muted when the
/// master mute is engaged, and starting every pass at `loop_start` - the
/// bed's [`AmbientLoopStart`], `None` to loop from the first sample.
/// Spawning pre-muted (rather than relying solely on the per-frame reconcile
/// in [`crate::audio_mute`]) means launching muted never leaks even a
/// one-frame blip of the loop's attack.
fn ambient_playback_settings(
    muted: bool,
    loop_start: Option<std::time::Duration>,
) -> bevy::audio::PlaybackSettings {
    bevy::audio::PlaybackSettings {
        muted,
        start_position: loop_start,
        ..bevy::audio::PlaybackSettings::LOOP
    }
}

/// Clear ambient-bake state on `OnEnter(AppState::Loading)` so a
/// re-entry into Loading (room transition, log-out/log-in cycle) gets
/// a fresh dispatch instead of inheriting the previous room's
/// AmbientHandle / latch.
pub(crate) fn reset_ambient_bake_state(
    mut commands: Commands,
    mut live_cfg: ResMut<LiveAmbientConfig>,
    mut playing: ResMut<PlayingAmbient>,
    mut pending: ResMut<AmbientRebakePending>,
    in_flight: Query<Entity, AnyAmbientBake>,
) {
    // A bake of the world left behind would land as this one's bed.
    for entity in &in_flight {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<AmbientHandle>();
    // The failure marker is scoped to the handle it explains (#1246 f341):
    // a stale one would tell the next room its soundtrack is broken.
    commands.remove_resource::<AmbientResolveFailed>();
    commands.remove_resource::<AmbientLoopStart>();
    commands.remove_resource::<AmbientBakeStarted>();
    // Forget the previous room's ambient bed and player handle so the next
    // room bakes fresh and the player respawns from its new handle. Also drop
    // any debounced-but-undispatched config so it can't bake into the new room.
    live_cfg.0 = None;
    playing.0 = None;
    pending.0 = None;
}

/// Quiet window the ambient (re)start waits out before it spawns or
/// swaps the looping sink.
///
/// Starting a rodio sink during a heavy main-thread / CPU stall starves
/// the audio callback at the very moment playback begins, which is heard
/// as a choppy onset. Three triggers all collide playback-start with a
/// stall: the first-render GPU pipeline specialization when the world
/// first appears, the terrain + world recompile *plus* the fresh async
/// bake on a re-roll, and general load spikes. Holding the (re)start
/// until things have been quiet for this long pushes the sink's birth
/// past those stalls. Long enough to clear a typical recompile, short
/// enough not to read as a missing-audio bug.
const AMBIENT_SETTLE_SECS: f32 = 0.4;

/// How long an **audio-config** edit has to stay quiet before the ambient
/// bed is re-baked (#1337 A4).
///
/// Every committed edit in the audio editor lands in the live record, the
/// record is broadcast, and **every client** - not just the owner -
/// re-bakes its bed from the new config. A seeded-size recipe is a
/// five-instrument, 34-beat bake, on wasm on the main thread, and the
/// crate's editors commit on every drag end, so a minute of tuning was a
/// minute of everyone else's world stuttering through half-finished
/// states.
///
/// The owner asked for delivery to stay live rather than move behind an
/// Apply button (#1202: the pending value is delivery, not a draft), so
/// what is quieted is the **cost**, not the delivery - and the owner still
/// hears each edit at once through the editor's own audition.
///
/// **Its own window, not a longer [`AMBIENT_SETTLE_SECS`].** The shared
/// one exists so a sink is never born during a first-render or recompile
/// stall; it gates the *player swap* and the first bed, where 0.4 s is
/// tuned to be imperceptible. Raising it wholesale would delay the first
/// bed of every session and every re-roll's swap by the same amount, none
/// of which is the expense this is about. The expensive thing is the
/// **bake**, so only the bake waits longer.
const AMBIENT_AUDIO_REBAKE_SETTLE_SECS: f32 = 2.0;

/// Countdown gating the ambient (re)start. Armed to [`AMBIENT_SETTLE_SECS`]
/// on `InGame` entry and re-armed on every `LiveRoomRecord` change (a
/// recompile/bake burst); [`swap_ambient_player_to_handle`] only acts once
/// it drains to zero. See [`AMBIENT_SETTLE_SECS`] for the why.
///
/// [`Self::audio_remaining`] is a second, longer countdown that only the
/// re-bake waits on - see [`AMBIENT_AUDIO_REBAKE_SETTLE_SECS`]. Two
/// windows in one resource rather than two resources, because they are one
/// mechanism: everything that arms either of them is a record change, and
/// [`tick_ambient_settle`] is the only thing that drains either.
#[derive(Resource)]
pub(crate) struct AmbientSettle {
    remaining: f32,
    /// Time left on the audio-config window. Zero whenever no audio edit
    /// is settling, which is every frame of an ordinary session.
    audio_remaining: f32,
}

impl Default for AmbientSettle {
    fn default() -> Self {
        Self {
            remaining: AMBIENT_SETTLE_SECS,
            // Nothing has been edited yet: the first bed waits out the
            // shared window only. Arming this at startup would hold the
            // opening bed back by the re-bake's window, which is the one
            // thing its own window exists to avoid.
            audio_remaining: 0.0,
        }
    }
}

impl AmbientSettle {
    /// Start the audio-config quiet window over. Called every time a new
    /// bed config is stashed, so a burst of drag-end commits collapses to
    /// one bake once the owner pauses.
    fn arm_audio_rebake(&mut self) {
        self.audio_remaining = AMBIENT_AUDIO_REBAKE_SETTLE_SECS;
    }

    /// Whether a re-bake may dispatch now: both windows drained.
    fn rebake_ready(&self) -> bool {
        self.remaining <= 0.0 && self.audio_remaining <= 0.0
    }

    /// Start the shared quiet window over for a rebuild of the world on
    /// screen (#1976): the rebuild's compile is the stall the window keeps a
    /// new bed's onset out of, and it stamps no record change that would
    /// arm it.
    pub(crate) fn arm_for_rebuild(&mut self) {
        self.remaining = AMBIENT_SETTLE_SECS;
    }

    /// Time left on the shared quiet window.
    #[cfg(test)]
    pub(crate) fn remaining(&self) -> f32 {
        self.remaining
    }

    /// Both windows drained, as in a session long settled.
    #[cfg(test)]
    pub(crate) fn drained() -> Self {
        Self {
            remaining: 0.0,
            audio_remaining: 0.0,
        }
    }
}

/// Arm the settle countdown on `InGame` entry so the first ambient start
/// waits out the first-render pipeline stall instead of choking on it.
pub(crate) fn arm_ambient_settle(mut settle: ResMut<AmbientSettle>) {
    settle.remaining = AMBIENT_SETTLE_SECS;
}

/// Drain the settle countdown each frame, re-arming it whenever
/// `LiveRoomRecord` changes - every record edit kicks off a recompile
/// (and possibly an ambient re-bake), so the timer only reaches zero once
/// the owner has paused and the heavy work has drained.
///
/// The audio-config window drains unconditionally alongside it: it is
/// armed only by [`rebake_ambient_on_record_change`] stashing a new bed,
/// so an edit that does not touch the bed must not hold it open (#1337).
pub(crate) fn tick_ambient_settle(
    time: Res<Time>,
    room_record: Option<Res<LiveRoomRecord>>,
    mut settle: ResMut<AmbientSettle>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
) {
    settle.audio_remaining = (settle.audio_remaining - time.delta_secs()).max(0.0);
    if room_record.is_some_and(|r| r.is_changed()) {
        settle.remaining = AMBIENT_SETTLE_SECS;
    } else {
        let was = settle.remaining;
        settle.remaining = (settle.remaining - time.delta_secs()).max(0.0);
        // Edge-detect the drain-to-zero (#635c): the timer then sits at 0 for
        // the rest of the session, so this fires exactly once - the moment the
        // ambient bed is cleared to (re)start after a recompile/bake burst.
        if was > 0.0 && settle.remaining == 0.0 {
            let now = time.elapsed_secs_f64();
            session_log.info(
                now,
                crate::diagnostics::event::EventPayload::AmbientSettleCompleted {
                    settled_at_secs: now,
                },
            );
        }
    }
}

/// Re-bake the ambient bed when the live room record's `ambient_audio`
/// changes in-game - the editor counterpart of the loading-gate bake.
///
/// Newest ambient-bed config awaiting a (debounced) re-bake dispatch.
///
/// A slider drag mutates `ambient_audio` many times a second; baking on each
/// change spawns a worker and a multi-MiB transient per frame (and orphans the
/// previous worker). [`rebake_ambient_on_record_change`] stashes the latest
/// config here and dispatches once - after the edit settles - so a drag bakes
/// a single time.
#[derive(Resource, Default)]
pub(crate) struct AmbientRebakePending(Option<crate::pds::SovereignAudioConfig>);

impl AmbientRebakePending {
    /// Dispatch `audio` again at the next settled frame though the record
    /// did not change: the outside-media policy did (#1976), and a
    /// soundtrack on another website is fetched - or refused - only when
    /// the bed is dispatched. The quiet windows still apply.
    pub(crate) fn request(&mut self, audio: crate::pds::SovereignAudioConfig) {
        self.0 = Some(audio);
    }

    /// The config waiting for its dispatch, if any.
    #[cfg(test)]
    pub(crate) fn waiting(&self) -> Option<&crate::pds::SovereignAudioConfig> {
        self.0.as_ref()
    }
}

/// Routes through the same [`dispatch_ambient_config`] core as
/// [`start_ambient_bake`] but is driven by `LiveRoomRecord`'s change tick
/// instead of the one-shot loading gate, so a manual re-roll, a "Reset to default",
/// or a direct audio edit all restart the looping bed. Edits that leave
/// `ambient_audio` untouched (terrain, colours, scatters) compare equal
/// against [`LiveAmbientConfig`] and are skipped, so the music doesn't
/// stutter on every slider drag. The resulting handle lands in
/// [`AmbientHandle`] (directly, via the resolver, or via the baked task)
/// and [`swap_ambient_player_to_handle`] swaps the player.
///
/// The dispatch is **debounced** through [`AmbientRebakePending`] +
/// [`AmbientSettle`]: a change is stashed immediately, but the bake fires only
/// once the same quiet window the player start waits out has drained, so a
/// slider drag bakes once instead of per frame.
#[allow(clippy::too_many_arguments)]
pub(crate) fn rebake_ambient_on_record_change(
    mut commands: Commands,
    room_record: Option<Res<LiveRoomRecord>>,
    mut live_cfg: ResMut<LiveAmbientConfig>,
    mut pending: ResMut<AmbientRebakePending>,
    mut settle: ResMut<AmbientSettle>,
    mut audio_cache: ResMut<crate::world_builder::audio_resolver::BlobAudioCache>,
    // The gate's own bake with them: it can still be running where the world
    // opened without its sound (#2069).
    in_flight: Query<Entity, AnyAmbientBake>,
    time: Res<Time>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
) {
    let Some(record) = room_record else {
        return;
    };

    // Capture an ambient-bed change into `pending`; the dispatch is deferred to
    // the settle gate below. Edits that don't touch the bed are skipped.
    if record.is_changed() {
        let audio = record.0.environment.ambient_audio.clone();
        if live_cfg.0.as_ref() != Some(&audio) {
            live_cfg.0 = Some(audio.clone());
            pending.0 = Some(audio);
            // Restart the audio window on every bed change, so a drag's
            // worth of drag-end commits is one bake and not one per
            // release (#1337 A4).
            settle.arm_audio_rebake();
        }
    }

    // Wait out the quiet windows: the shared one
    // `swap_ambient_player_to_handle` uses, and the longer audio-config one
    // that keeps a minute of tuning from re-baking every visitor's bed a
    // dozen times (#1337 A4).
    if !settle.rebake_ready() {
        return;
    }
    let Some(audio) = pending.0.take() else {
        return;
    };

    // Cancel any still-running re-bake so the settled dispatch wins
    // deterministically (a previous bed's bake may still be in flight).
    for entity in &in_flight {
        commands.entity(entity).despawn();
    }

    dispatch_ambient_config::<AmbientRebakeTask>(
        &mut commands,
        &mut audio_cache,
        &audio,
        &time,
        &mut session_log,
    );
}

/// Bring the looping [`AmbientPlayer`] into agreement with
/// [`AmbientHandle`] - the single in-game authority over the player
/// entity, covering **both** the first spawn on `InGame` entry and every
/// later swap (re-roll, Reset, room edit, resolver fetch).
///
/// It despawns the old loop and spawns the new one (or none, for silence)
/// only when the desired handle differs from [`PlayingAmbient`]. Both the
/// resolver (Referenced) and the baked-task poll feed `AmbientHandle`, so
/// this covers every variant uniformly. Holding the old loop until the new
/// handle lands means a procedural re-bake doesn't leave an audible gap.
///
/// **Settle gate.** The (re)start is deferred until [`AmbientSettle`] has
/// drained, so the sink is never born in the middle of a first-render
/// pipeline stall or a recompile/bake burst (see [`AMBIENT_SETTLE_SECS`]).
/// The old loop keeps playing in the meantime, so a re-roll is heard as
/// "old bed continues, then clean swap" rather than a choppy onset.
///
/// **Loop start.** The new player starts every pass at the
/// [`AmbientLoopStart`] that came in with its handle, or at the first sample
/// when none names it (#1341). One baked with a loop start begins where the
/// wall clock has it ([`crate::sound_clock`]), so visitors hear one gust.
#[allow(clippy::too_many_arguments)]
pub(crate) fn swap_ambient_player_to_handle(
    mut commands: Commands,
    ambient: Option<Res<AmbientHandle>>,
    loop_start: Option<Res<AmbientLoopStart>>,
    mut playing: ResMut<PlayingAmbient>,
    players: Query<Entity, With<AmbientPlayer>>,
    audio_muted: Res<crate::audio_mute::AudioMuted>,
    settle: Res<AmbientSettle>,
    clips: Option<Res<Assets<bevy::audio::AudioSource>>>,
) {
    let Some(ambient) = ambient else {
        return;
    };
    if ambient.0 == playing.0 {
        return;
    }
    // Wait out the post-change / post-entry quiet window so the sink isn't
    // born during a stall. The old loop (if any) keeps playing until then.
    if settle.remaining > 0.0 {
        return;
    }
    // Desired ambient differs from what's looping - swap atomically.
    for entity in &players {
        commands.entity(entity).despawn();
    }
    match ambient.0.clone() {
        Some(handle) => {
            let loop_start = loop_start.and_then(|at| at.of(&handle));
            let mut player = commands.spawn((
                bevy::audio::AudioPlayer::new(handle.clone()),
                ambient_playback_settings(audio_muted.0, loop_start),
                AmbientPlayer,
            ));
            // One bed a world, so nothing sets it apart from another.
            const SEED: u64 = 0;
            if let Some(clock) = clips.and_then(|clips| {
                let wav = crate::sound_clock::Pcm16::of(&clips.get(&handle)?.bytes)?;
                crate::sound_clock::SoundClock::looping(SEED, loop_start?.as_secs_f64(), wav.secs())
            }) {
                player.insert(clock);
            }
            playing.0 = Some(handle);
            info!("Ambient track re-baked - loop swapped");
        }
        None => {
            playing.0 = None;
            info!("Ambient bed cleared - loop stopped");
        }
    }
}

/// Drain a finished ambient bake task `T`: wrap the WAV bytes in
/// `AudioSource` and insert [`AmbientHandle`]. Serves both sides -
/// registered once per task type ([`AmbientBakeTask`] under the loading
/// gate, [`AmbientRebakeTask`] in-game, where
/// [`swap_ambient_player_to_handle`] then swaps the looping player).
pub(crate) fn poll_ambient_task<T: AmbientTask>(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut T)>,
    mut audio_sources: ResMut<Assets<bevy::audio::AudioSource>>,
    time: Res<Time>,
    mut metrics: ResMut<crate::diagnostics::MetricsRegistry>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
) {
    for (entity, mut task) in tasks.iter_mut() {
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(task.task_mut()))
        else {
            continue;
        };
        let now = time.elapsed_secs_f64();
        let spawned_at = task.dispatched_at();
        commands.entity(entity).despawn();

        let wav = match result {
            // Success only: record the bake latency (E-4) + a typed completion
            // (B-2 timeline / ambient stage distro + the AmbientBakeStall replay
            // rule's end marker). On the re-bake side only the Completed half is
            // emitted (dispatch skips Started - see `dispatch_ambient_config`).
            crate::offload::GenResult::Audio(bytes) => {
                crate::diagnostics::samplers::ambient_bake_latency_secs(
                    &mut metrics,
                    now - spawned_at,
                );
                session_log.info(
                    now,
                    crate::diagnostics::event::EventPayload::AmbientBakeCompleted {
                        bytes: bytes.len() as u64,
                        duration_secs: now - spawned_at,
                    },
                );
                Some(bytes)
            }
            // A non-audio result means the bake job failed to produce audio -
            // count it as an offload error (E-4) and log the fallback; the None
            // falls back to silence.
            _ => {
                crate::diagnostics::samplers::offload_job_error(&mut metrics);
                session_log.warn(
                    now,
                    crate::diagnostics::event::EventPayload::AmbientBakeFallback {
                        reason: "bake produced no audio".to_string(),
                    },
                );
                None
            }
        };
        let handle = wrap_baked_handle(wav, &mut audio_sources);
        if handle.is_some() && T::SIDE == AmbientBakeSide::LoadingGate {
            // The re-bake side stays quiet here; the player swap logs instead.
            info!("Ambient audio baked");
        }
        // The loop start goes in with the handle it belongs to (#1341).
        if let (Some(handle), Some(start)) = (&handle, task.loop_start()) {
            commands.insert_resource(AmbientLoopStart {
                handle: handle.id(),
                start,
            });
        }
        commands.insert_resource(AmbientHandle(handle));
    }
}

#[cfg(test)]
mod tests {
    //! Pure-function tests for [`bake_ambient_wav_bytes`], and - since
    //! #1337 - `App`-level ones for the re-bake's quiet window, which is
    //! a thing about *time and change ticks* and cannot be asked of a
    //! function. The loading-gate transition itself is still a manual
    //! smoke-test: bringing up a full `App` to drive a one-shot state
    //! change is heavier than that coverage warrants.
    //!
    //! The `App` harness follows `player::humanoid`'s
    //! `chassis_velocities`: `MinimalPlugins`, the resources the systems
    //! actually read, and `Time` advanced by hand. It differs in one way
    //! that matters - the systems are registered and driven with
    //! `app.update()` rather than `run_system_once`, because every
    //! question here is about `Res::is_changed`, and a freshly built
    //! one-shot system has no last-run tick, so every resource would read
    //! as changed on every call and the window would re-arm forever.
    use super::*;
    use crate::pds::{SovereignAssetReference, SovereignAudioConfig};
    use bevy::prelude::App;
    use std::time::Duration;

    /// A bed config that really bakes, so a dispatch spawns a task
    /// entity: `None` would only insert an `AmbientHandle`.
    fn bed(bpm: f32) -> SovereignAudioConfig {
        SovereignAudioConfig::Sequence {
            recipe: crate::pds::audio::SovereignSequenceRecipe {
                bpm: crate::pds::Fp(bpm),
                ..Default::default()
            },
        }
    }

    /// A room whose live record can be edited, with the two systems this
    /// step changed wired in the order the app runs them.
    ///
    /// `TimePlugin` is disabled so `Time` is ours to advance: with it in,
    /// a frame is however long the machine took and the windows under
    /// test would drain at the mercy of the scheduler.
    fn app_with_a_bed(audio: SovereignAudioConfig) -> App {
        let mut app = App::new();
        app.add_plugins(
            bevy::MinimalPlugins
                .build()
                .disable::<bevy::time::TimePlugin>(),
        );
        app.init_resource::<Time>();
        let mut record = crate::pds::room::RoomRecord::default();
        record.environment.ambient_audio = audio;
        app.insert_resource(LiveRoomRecord(record));
        app.init_resource::<AmbientSettle>();
        app.init_resource::<AmbientRebakePending>();
        app.init_resource::<LiveAmbientConfig>();
        app.init_resource::<crate::world_builder::audio_resolver::BlobAudioCache>();
        app.init_resource::<crate::diagnostics::SessionLog>();
        app.add_systems(
            Update,
            (tick_ambient_settle, rebake_ambient_on_record_change).chain(),
        );
        app
    }

    /// One frame `secs` long.
    fn step(app: &mut App, secs: f32) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(secs));
        app.update();
    }

    /// How many re-bakes are in flight.
    fn in_flight(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<Entity, With<AmbientRebakeTask>>()
            .iter(app.world())
            .count()
    }

    /// Edit the bed, as a drag end in the audio editor does.
    fn edit_bed(app: &mut App, bpm: f32) {
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .environment
            .ambient_audio = bed(bpm);
    }

    /// A4's quiet window: an audio-config edit waits out its own longer
    /// window, not the 0.4 s one the player start uses.
    ///
    /// Every client re-bakes its bed when the record's bed changes, and
    /// the crate's editors commit on every drag end - so what this buys
    /// is a minute of tuning costing everyone else one bake instead of
    /// thirty.
    #[test]
    fn an_audio_edit_waits_out_its_own_longer_window() {
        let mut app = app_with_a_bed(bed(120.0));
        // The first frame is the record's own insertion: it stashes and
        // arms, as any other change does.
        step(&mut app, 0.016);
        assert_eq!(in_flight(&mut app), 0, "it baked on the frame of the edit");

        // Past the shared window, which is all the old code waited for.
        step(&mut app, AMBIENT_SETTLE_SECS + 0.05);
        assert_eq!(
            in_flight(&mut app),
            0,
            "the bed re-baked after the player-start window alone"
        );

        step(&mut app, AMBIENT_AUDIO_REBAKE_SETTLE_SECS);
        assert_eq!(
            in_flight(&mut app),
            1,
            "the bed never re-baked once its own window drained"
        );
    }

    /// A burst of drag-end commits is one bake, not one per release.
    #[test]
    fn a_burst_of_audio_edits_bakes_once() {
        let mut app = app_with_a_bed(bed(120.0));
        for bpm in [90.0, 100.0, 110.0, 130.0] {
            edit_bed(&mut app, bpm);
            step(&mut app, 0.3);
        }
        assert_eq!(in_flight(&mut app), 0, "a mid-burst edit dispatched a bake");
        step(&mut app, AMBIENT_AUDIO_REBAKE_SETTLE_SECS + 0.05);
        assert_eq!(in_flight(&mut app), 1, "the burst did not bake once");
        assert_eq!(
            app.world().resource::<LiveAmbientConfig>().0,
            Some(bed(130.0)),
            "the one bake is not of the last edit"
        );
    }

    /// And a re-bake that arrives while one is still running supersedes
    /// it rather than queueing behind it. This has been true since the
    /// system was written - the assertion is here so it stays true, since
    /// it is half of what the quiet window is worth.
    #[test]
    fn a_settled_rebake_supersedes_the_one_in_flight() {
        let mut app = app_with_a_bed(bed(120.0));
        // The record's own arrival is the first change; the window runs
        // from there.
        step(&mut app, 0.016);
        step(&mut app, AMBIENT_AUDIO_REBAKE_SETTLE_SECS + 0.05);
        assert_eq!(in_flight(&mut app), 1, "nothing is baking to supersede");

        edit_bed(&mut app, 140.0);
        step(&mut app, 0.016);
        step(&mut app, AMBIENT_AUDIO_REBAKE_SETTLE_SECS + 0.05);
        assert_eq!(
            in_flight(&mut app),
            1,
            "the second bake queued behind the first instead of replacing it"
        );
    }

    /// An edit that does not touch the bed neither bakes nor holds the
    /// audio window open - terrain, colours and scatters are most of what
    /// the room editor does, and they must not pay for this.
    #[test]
    fn an_edit_that_leaves_the_bed_alone_does_not_arm_the_audio_window() {
        let mut app = app_with_a_bed(SovereignAudioConfig::None);
        step(&mut app, 0.016);
        step(&mut app, AMBIENT_AUDIO_REBAKE_SETTLE_SECS + 0.05);

        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .environment
            .sun_color = crate::pds::Fp3([0.5, 0.5, 0.5]);
        step(&mut app, 0.016);
        assert_eq!(in_flight(&mut app), 0);
        assert_eq!(
            app.world().resource::<AmbientSettle>().audio_remaining,
            0.0,
            "a colour edit started the bed's quiet window"
        );
    }

    /// #1246 f341's drift risk, as a source walk. `AmbientResolveFailed`
    /// explains one `AmbientHandle`; a stale one would tell the next room
    /// its soundtrack is broken. Every site that drops the handle must drop
    /// the marker in the same breath, and the two live in different files.
    #[test]
    fn every_site_that_drops_the_ambient_handle_drops_its_failure_marker() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for path in ["src/loading/ambient.rs", "src/loading/mod.rs"] {
            let src = std::fs::read_to_string(root.join(path))
                .unwrap_or_else(|e| panic!("{path} must be readable: {e}"));
            let drops_handle = src.matches("remove_resource::<AmbientHandle>()").count();
            let drops_marker = src
                .matches("remove_resource::<AmbientResolveFailed>()")
                .count();
            assert_eq!(
                drops_handle, drops_marker,
                "{path} drops the ambient handle {drops_handle} time(s) and its \
                 failure marker {drops_marker} - a stale marker outlives the room \
                 it belongs to"
            );
        }
    }

    #[test]
    fn none_variant_returns_no_bytes() {
        assert!(bake_ambient_wav_bytes(&SovereignAudioConfig::None).is_none());
    }

    #[test]
    fn referenced_variant_returns_no_bytes() {
        let r = SovereignAudioConfig::Referenced {
            source: SovereignAssetReference::default(),
        };
        assert!(bake_ambient_wav_bytes(&r).is_none());
    }

    #[test]
    fn unknown_variant_returns_no_bytes() {
        assert!(bake_ambient_wav_bytes(&SovereignAudioConfig::Unknown).is_none());
    }

    #[test]
    fn default_patch_variant_bakes_silently() {
        // With the structured mirror (#311), there's no "malformed
        // JSON" path - the wire IS the structured Fp form, so any
        // record that decodes into Patch carries a well-formed
        // SovereignAudioPatch. A default empty graph (a single
        // Silence node) bakes silently - non-zero samples, just at
        // zero amplitude.
        let r = SovereignAudioConfig::Patch {
            patch: crate::pds::audio::SovereignAudioPatch::default(),
        };
        // Bake produces bytes even for silent output (the WAV envelope
        // wraps a buffer of zeros).
        assert!(bake_ambient_wav_bytes(&r).is_some());
    }

    #[test]
    fn default_sequence_variant_bakes_silently() {
        let r = SovereignAudioConfig::Sequence {
            recipe: crate::pds::audio::SovereignSequenceRecipe::default(),
        };
        assert!(bake_ambient_wav_bytes(&r).is_some());
    }

    #[test]
    fn sequence_variant_produces_wav_bytes() {
        // Use the seeded deriver so the recipe is realistic - same
        // wiring the default homeworld produces at runtime.
        let scene = crate::seeded_defaults::SceneCharacter::for_did("did:plc:bake_test");
        let recipe = crate::seeded_defaults::AmbientRecipe::from_scene(&scene, 42).recipe;
        let stash = SovereignAudioConfig::from_sequence(&recipe);
        let bytes = bake_ambient_wav_bytes(&stash).expect("bake produces bytes");
        // RIFF/WAVE header check - the offload path emits 16-bit PCM
        // mono WAV; "RIFF" at offset 0, "WAVEfmt " at offset 8.
        assert!(
            bytes.starts_with(b"RIFF"),
            "bytes must start with RIFF header"
        );
        assert!(
            bytes[8..16] == *b"WAVEfmt ",
            "bytes must carry WAVEfmt subchunk"
        );
        // Sanity-check size: about a minute at 22.05 kHz mono 16-bit PCM is
        // 60 s x 22_050 x 2 bytes = 2.6 MB, its run-up not counted. The WAV
        // header (~44 bytes) is dwarfed by the data chunk.
        assert!(
            bytes.len() > 2_500_000,
            "wav bytes should be at least 2.5 MB for the seeded loop at 60 BPM, got {}",
            bytes.len()
        );
    }

    /// Seed 3's ambient recipe, as the world derives it.
    fn seeded_recipe() -> bevy_symbios_audio::SequenceRecipe {
        let scene = crate::seeded_defaults::SceneCharacter::for_did("did:plc:loop_start");
        crate::seeded_defaults::AmbientRecipe::from_scene(&scene, 3).recipe
    }

    /// #1341: the seeded bed's player starts every pass at its loop start -
    /// past its run-up, at 60 BPM - and a bed with no loop point loops
    /// from its first sample. The control, run at HEAD before the fix:
    /// `ambient_playback_settings(false).start_position` was `None`.
    #[test]
    fn the_seeded_bed_plays_from_its_loop_start() {
        use crate::world_builder::spatial_audio::baked_loop_start;
        let bed = SovereignAudioConfig::from_sequence(&seeded_recipe());
        assert_eq!(
            ambient_playback_settings(false, baked_loop_start(&bed)).start_position,
            seeded_recipe()
                .loop_start_beats
                .map(Duration::from_secs_f32),
            "the seeded bed loops from the end of its run-up"
        );
        let unlooped = SovereignAudioConfig::from_sequence(&bevy_symbios_audio::SequenceRecipe {
            loop_start_beats: None,
            ..seeded_recipe()
        });
        assert_eq!(
            ambient_playback_settings(false, baked_loop_start(&unlooped)).start_position,
            None,
            "a bed with no loop point loops whole"
        );
    }

    /// #1341: a bed's player loops from the loop start of the bake that made
    /// its handle - carried with that bake - and not from whatever the live
    /// config says by the time the player spawns: an edit moves the live
    /// config while the bake of the one before it is still in flight. A
    /// handle that loop start does not name, like a referenced clip landing
    /// next, loops from its first sample.
    #[test]
    fn a_bed_loops_from_the_loop_start_of_its_own_bake() {
        use crate::world_builder::spatial_audio::baked_loop_start;
        let mut app = App::new();
        app.add_plugins(
            bevy::MinimalPlugins
                .build()
                .disable::<bevy::time::TimePlugin>(),
        );
        app.init_resource::<Time>();
        app.init_resource::<Assets<bevy::audio::AudioSource>>();
        app.init_resource::<crate::diagnostics::MetricsRegistry>();
        app.init_resource::<crate::diagnostics::SessionLog>();
        app.init_resource::<PlayingAmbient>();
        app.insert_resource(crate::audio_mute::AudioMuted(false));
        app.insert_resource(AmbientSettle {
            remaining: 0.0,
            audio_remaining: 0.0,
        });
        app.add_systems(
            Update,
            (
                poll_ambient_task::<AmbientRebakeTask>,
                swap_ambient_player_to_handle,
            )
                .chain(),
        );

        // A small bed baking: four beats at 60 BPM, looping from beat 2 …
        let baking = SovereignAudioConfig::from_sequence(&bevy_symbios_audio::SequenceRecipe {
            bpm: 60.0,
            sample_rate: 22_050,
            duration_beats: 4.0,
            loop_start_beats: Some(2.0),
            ..Default::default()
        });
        let job = ambient_bake_job(&baking).expect("a sequence bakes");
        app.world_mut().spawn(AmbientRebakeTask::new(
            crate::offload::offload(crate::offload::GenJob::AudioBake(job)),
            0.0,
            baked_loop_start(&baking),
        ));
        // … while an edit has already moved the live config to a bed with no
        // loop point.
        app.insert_resource(LiveAmbientConfig(Some(
            SovereignAudioConfig::from_sequence(&bevy_symbios_audio::SequenceRecipe::default()),
        )));

        let players = |app: &mut App| -> Vec<Option<Duration>> {
            app.world_mut()
                .query_filtered::<&bevy::audio::PlaybackSettings, With<AmbientPlayer>>()
                .iter(app.world())
                .map(|settings| settings.start_position)
                .collect()
        };
        let landed = (0..2_000).find_map(|_| {
            app.update();
            let spawned = players(&mut app);
            if spawned.is_empty() {
                std::thread::sleep(Duration::from_millis(5));
                None
            } else {
                Some(spawned)
            }
        });
        assert_eq!(
            landed,
            Some(vec![Some(Duration::from_secs(2))]),
            "the bed plays from its own bake's loop start"
        );

        // A referenced clip landing next is not that bake: it loops whole.
        let clip = app
            .world_mut()
            .resource_mut::<Assets<bevy::audio::AudioSource>>()
            .add(bevy::audio::AudioSource {
                bytes: vec![0u8; 64].into(),
            });
        app.insert_resource(AmbientHandle(Some(clip)));
        app.update();
        assert_eq!(
            players(&mut app),
            vec![None],
            "a clip the loop start does not name loops from its first sample"
        );
    }
}
