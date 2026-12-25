//! The browser plays the sounds (#2033).
//!
//! In the web build bevy_audio mixes every sound on the page's main thread.
//! cpal's Web Audio host keeps about 46 ms of sound queued, refills it from
//! `onended` callbacks that wait behind the frame being drawn, and never
//! re-syncs its clock: a frame longer than the queue chops the sound, and the
//! late pieces then play over each other until the clock catches up. The
//! client draws about 30 frames a second with regular longer ones, so moving
//! through a world, which lengthens frames, chopped the sound ("as if it is
//! being recomputed while it is playing and stumbling over itself"; the
//! measurements are on #2033).
//!
//! Here the browser's own Web Audio graph plays them instead. It mixes and
//! places sound on a real-time thread of its own, so a long frame only delays
//! a change of volume or position, and the sound plays on. The desktop keeps
//! bevy_audio: there it mixes on a thread of its own already.
//!
//! # The seam
//!
//! bevy_audio builds a sink only for an [`AudioPlayer`] that has none: its
//! `play_queued_audio_system` asks for `Without<AudioSink>` and
//! `Without<SpatialAudioSink>`, after transform propagation. [`claim_new_players`]
//! runs before transform propagation and gives each new
//! `AudioPlayer<AudioSource>` a sink of its own first: a rodio player
//! connected to nothing, set up the way bevy_audio sets one up (muted, sped,
//! at the voice's volume times the [`GlobalVolume`], paused, as its
//! [`PlaybackSettings`] say). bevy_audio then has nothing to build, and every
//! system that fades, mutes or moves a voice through its sink keeps working
//! unchanged: the voice budget, the master mute, weather, the ambient bed.
//!
//! After propagation [`start_pending_voices`] plays the clip in the browser,
//! and [`follow_voices`] passes on what each sink says, every frame: its
//! volume (0 while it is muted or paused), its speed (0 while it is paused,
//! which holds a loop where it is) and, for a spatial voice, where the
//! emitter is against the listener. A voice stops when its player or its sink
//! goes, and a one-shot that has played to its end is despawned or stripped
//! as its [`PlaybackMode`] says, as bevy_audio would.
//!
//! A player inserted by a `PostUpdate` system that runs before transform
//! propagation would slip past the claim: bevy_audio would build its sink and
//! play it on the frame thread, and [`report_strays`] says so once. Overlands
//! inserts none there; the voice budget brings voices back in `Last`, and the
//! claim takes them the next frame.
//!
//! # Clips
//!
//! The browser decodes each clip itself (`decodeAudioData`), off the main
//! thread and into its own memory, the first time a voice plays it, and keeps
//! it until its asset changes or goes; the voice waits the frames that takes.
//! A clip baked here at 22.05 kHz is decoded and kept at that rate, where the
//! context's own would take twice the memory for nothing the clip holds; the
//! browser brings it to the device's rate as it plays, as rodio does on the
//! desktop.
//!
//! Its decoders are built for bytes from anywhere, which a clip a peer or a
//! room fetched is. rodio, which decodes for bevy_audio, takes a WAV header's
//! word for its length: a whole decode would allocate all that a hostile
//! header claims at once, where bevy_audio's streaming only ever holds a
//! little.
//!
//! A clip the browser refuses, as an older Safari refuses Ogg Vorbis, goes
//! back to bevy_audio, which plays it on the frame thread as before: every
//! clip here came from Overlands' own encoder or passed
//! `world_builder::audio_probe::playable_clip`, so bevy_audio can play it.
//!
//! # When a sound is
//!
//! A sound with a [`SoundClock`] starts where the wall clock has it, read when
//! its source starts and not before: it waits until the page's first click
//! lets the context run. A sound that rests plays each pass from a source of
//! its own, armed on the context's clock as soon as the pass before has
//! ended, so a pass starts to the sample and a long frame delays nothing.
//!
//! # Where a sound is
//!
//! The browser's listener stays at the origin, facing down -Z with +Y up, and
//! never turns. Each spatial voice is placed at its offset from the listener,
//! scaled by its [`SpatialScale`] as bevy_audio scales both, and turned into
//! the camera's own frame here: a turn of the camera moves the voices and
//! eases as a walk does. Turning the browser's listener instead takes a lock
//! in Chromium that its panners only try from the audio thread, and a panner
//! that misses it plays a block of silence.
//!
//! The distance model is `exponential` with a reference distance of 1 and a
//! rolloff of 2: a gain of min(1, 1/d²) at the scaled distance d, rodio's own
//! curve. The panning is equal-power, a level difference between the ears as
//! rodio's is, and cheap on the audio thread. rodio weighs its ears the wrong
//! way round, which is why `camera::camera_listener` swaps them; the listener
//! here takes only the camera's place and facing, so the swap does not reach
//! it.
//!
//! # What is not the same
//!
//! - A claimed sink's `empty()` and `position()` do not follow the browser.
//!   Nothing in Overlands reads them, and the end of a one-shot comes from the
//!   browser instead.
//! - Firefox plays a source whose playback rate is 0 at a rate of 1, so there
//!   a paused voice only falls silent: it plays on, and a paused one-shot
//!   ends. Nothing in Overlands pauses a sink.
//! - Players of other sound types, such as the room editor's monitor (a
//!   `LoopedSamples`), stay with bevy_audio.

use std::collections::HashMap;
use std::num::{NonZeroU16, NonZeroU32};

use bevy::audio::{
    AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, DefaultSpatialScale, GlobalVolume,
    PlaybackMode, PlaybackSettings, SpatialAudioSink, SpatialListener, SpatialScale, Volume,
};
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::sound_clock::SoundClock;

#[cfg(test)]
mod tests;
#[cfg(target_arch = "wasm32")]
mod web;

/// Plays every `AudioPlayer<AudioSource>` through the browser's Web Audio
/// graph (see the module doc). Without an audio context, which a browser
/// gives to every page that asks, it leaves the sounds to bevy_audio.
#[cfg(target_arch = "wasm32")]
pub struct WebAudioPlugin;

#[cfg(target_arch = "wasm32")]
impl Plugin for WebAudioPlugin {
    fn build(&self, app: &mut App) {
        match web::WebBackend::new() {
            Ok(backend) => install(app, backend),
            Err(error) => {
                warn!("web audio: no audio context ({error}); bevy_audio plays the sounds");
            }
        }
    }
}

/// The name a backend gives one voice it plays.
pub(crate) type VoiceKey = u64;

/// How a voice starts, read once from its [`PlaybackSettings`] as bevy_audio
/// reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VoiceStart {
    /// [`PlaybackMode::Loop`]: the window below repeats.
    pub(crate) looping: bool,
    /// Where in the clip the voice starts, in seconds (`start_position`); for
    /// a loop also where each repeat starts.
    pub(crate) offset: f64,
    /// How much of the clip it plays from there, in seconds (`duration`); for
    /// a loop the length of the repeat. `None` is to the clip's end.
    pub(crate) length: Option<f64>,
    /// Placed in 3D: the voice has a [`SpatialAudioSink`].
    pub(crate) spatial: bool,
    /// Where on the wall clock a sound of our own making stands: it begins
    /// there rather than at `offset`, and may rest between its passes.
    pub(crate) clock: Option<SoundClock>,
}

/// What a voice's sink says now, in the browser's terms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VoiceParams {
    /// Linear gain: the sink's volume, 0 while it is muted or paused.
    pub(crate) gain: f32,
    /// Playback rate: the sink's speed, 0 while it is paused.
    pub(crate) rate: f32,
    /// A spatial voice's offset from the listener, scaled by its
    /// [`SpatialScale`] and turned into the camera's frame (+X right, +Y up,
    /// -Z ahead); `None` for a voice that is not placed, and for one whose
    /// place is not a finite number, which keeps its last place.
    pub(crate) position: Option<Vec3>,
}

/// What came of asking a backend to start a voice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Start {
    /// It plays, under this key.
    Playing(VoiceKey),
    /// Not yet: its clip is still being made ready. Ask again next frame.
    Waiting,
    /// It has nothing to play: the part of the clip it plays is empty, or the
    /// voice could not be built.
    Nothing,
    /// The backend cannot play its clip at all; bevy_audio plays it.
    Refused,
}

/// What plays the voices. The browser in the web build; a recording stand-in
/// in the tests, which run where there is no browser.
pub(crate) trait Backend: 'static {
    /// Start playing `clip` (the asset `id`) as `start` and `params` say.
    fn start(
        &mut self,
        id: AssetId<AudioSource>,
        clip: &AudioSource,
        start: &VoiceStart,
        params: &VoiceParams,
    ) -> Start;
    /// Bring a playing voice from what it was last given to `new`.
    fn update(&mut self, voice: VoiceKey, old: &VoiceParams, new: &VoiceParams);
    /// Asked every frame of a voice that rests between its passes: arm the
    /// next pass once one has played to its end.
    fn keep_time(&mut self, voice: VoiceKey);
    /// Whether a voice has played to its end. A loop never does; a voice the
    /// backend does not know has.
    fn ended(&self, voice: VoiceKey) -> bool;
    /// Stop a voice and let it go.
    fn stop(&mut self, voice: VoiceKey);
    /// Whether starting a voice has shown that the backend cannot play the
    /// clip `id` at all.
    fn refuses(&self, id: AssetId<AudioSource>) -> bool;
    /// Forget what was made of a clip, because its asset changed or went.
    fn forget(&mut self, id: AssetId<AudioSource>);
}

/// The voices a backend plays, by entity, each with what it was last given.
pub(crate) struct Voices<B: Backend> {
    backend: B,
    playing: HashMap<Entity, (VoiceKey, VoiceParams)>,
}

/// A claimed player whose voice has yet to start, as its clip may not be
/// ready yet.
#[derive(Component)]
pub(crate) struct WebPending;

/// Play the claimed players through `backend` from now on.
pub(crate) fn install<B: Backend>(app: &mut App, backend: B) {
    app.insert_non_send(Voices {
        backend,
        playing: HashMap::new(),
    })
    .add_systems(
        PostUpdate,
        (
            claim_new_players::<B>.before(TransformSystems::Propagate),
            (
                forget_changed_clips::<B>,
                follow_voices::<B>,
                start_pending_voices::<B>,
                report_strays::<B>,
            )
                .chain()
                .after(TransformSystems::Propagate),
        ),
    );
}

/// A player bevy_audio would build a sink for.
type Unclaimed = (
    With<AudioPlayer<AudioSource>>,
    Without<AudioSink>,
    Without<SpatialAudioSink>,
);

/// What a voice is followed by: its sink, of either kind, its settings and
/// its place.
type Followed = (
    Option<&'static AudioSink>,
    Option<&'static SpatialAudioSink>,
    &'static PlaybackSettings,
    Option<&'static GlobalTransform>,
);

/// One voice's [`Followed`], as a query hands it out.
type FollowedItem<'a> = (
    Option<&'a AudioSink>,
    Option<&'a SpatialAudioSink>,
    &'a PlaybackSettings,
    Option<&'a GlobalTransform>,
);

/// Give every new player a sink connected to nothing before bevy_audio can
/// build one (see the module doc), unless the backend refuses its clip. The
/// order of `before` puts a sync point between this and transform
/// propagation, so bevy_audio's playback systems, which run after it, find
/// the sinks already there.
fn claim_new_players<B: Backend>(
    voices: NonSend<Voices<B>>,
    mut commands: Commands,
    players: Query<(Entity, &AudioPlayer<AudioSource>, &PlaybackSettings), Unclaimed>,
    global: Option<Res<GlobalVolume>>,
) {
    let global = global.map_or(Volume::Linear(1.0), |global| global.volume);
    for (entity, player, settings) in &players {
        if voices.backend.refuses(player.0.id()) {
            continue;
        }
        let volume = settings.volume * global;
        let mut entity = commands.entity(entity);
        if settings.spatial {
            entity.try_insert((
                set_up(detached_spatial_sink(), settings, volume),
                WebPending,
            ));
        } else {
            let (detached, _never_pulled) = rodio::Player::new();
            entity.try_insert((
                set_up(AudioSink::new(detached), settings, volume),
                WebPending,
            ));
        }
    }
}

/// Set a fresh sink up as bevy_audio's `play_queued_audio_system` does: a
/// mute first, so that the volume set after it is what an unmute restores.
fn set_up<S: AudioSinkPlayback>(mut sink: S, settings: &PlaybackSettings, volume: Volume) -> S {
    if settings.muted {
        sink.mute();
    }
    sink.set_speed(settings.speed);
    sink.set_volume(volume);
    if settings.paused {
        sink.pause();
    }
    sink
}

/// A spatial sink connected to nothing. A spatial player needs a mixer to
/// join; this one's output is dropped at once, so nothing ever pulls a sample
/// through it, and the player's queue goes with the dropped output. The
/// player keeps its volume, speed and pause, which is all that is read.
fn detached_spatial_sink() -> SpatialAudioSink {
    const STEREO: NonZeroU16 = NonZeroU16::MIN.saturating_add(1);
    const RATE: NonZeroU32 = NonZeroU32::MIN.saturating_add(44_099);
    let (mixer, _never_pulled) = rodio::mixer::mixer(STEREO, RATE);
    SpatialAudioSink::new(rodio::SpatialPlayer::connect_new(
        &mixer,
        [0.0; 3],
        [-0.5, 0.0, 0.0],
        [0.5, 0.0, 0.0],
    ))
}

/// Let the backend forget a clip whose asset changed or went: a voice
/// started from it later has it made afresh, and one playing keeps what it
/// has, as a bevy_audio sink keeps its decoder.
fn forget_changed_clips<B: Backend>(
    mut voices: NonSendMut<Voices<B>>,
    mut events: MessageReader<AssetEvent<AudioSource>>,
) {
    for event in events.read() {
        match event {
            AssetEvent::Modified { id }
            | AssetEvent::Removed { id }
            | AssetEvent::Unused { id } => {
                voices.backend.forget(*id);
            }
            AssetEvent::Added { .. } | AssetEvent::LoadedWithDependencies { .. } => {}
        }
    }
}

/// Where the listener is and how it is turned: the first
/// [`SpatialListener`], as bevy_audio takes the first, at the middle of its
/// two ears, with its right, up and back. Without one, the origin, unturned.
struct Listener {
    position: Vec3,
    right: Vec3,
    up: Vec3,
    back: Vec3,
}

impl Listener {
    /// A way from the listener in the world, in the camera's own frame: that
    /// of the browser's listener, which never turns, and faces down -Z with
    /// +Y up and +X on its right, as a Bevy camera does.
    fn local(&self, way: Vec3) -> Vec3 {
        Vec3::new(way.dot(self.right), way.dot(self.up), way.dot(self.back))
    }
}

fn listener_of(listeners: &Query<(&GlobalTransform, &SpatialListener)>) -> Listener {
    listeners.iter().next().map_or(
        Listener {
            position: Vec3::ZERO,
            right: Vec3::X,
            up: Vec3::Y,
            back: Vec3::Z,
        },
        |(transform, ears)| Listener {
            position: transform
                .transform_point((ears.left_ear_offset + ears.right_ear_offset) / 2.0),
            right: transform.right().into(),
            up: transform.up().into(),
            back: transform.back().into(),
        },
    )
}

/// How a voice starts, from its settings.
fn start_of(settings: &PlaybackSettings, spatial: bool, clock: Option<&SoundClock>) -> VoiceStart {
    VoiceStart {
        looping: matches!(settings.mode, PlaybackMode::Loop),
        offset: settings
            .start_position
            .map_or(0.0, |start| start.as_secs_f64()),
        length: settings.duration.map(|length| length.as_secs_f64()),
        spatial,
        clock: clock.copied(),
    }
}

/// The part of a clip `seconds` long that a voice plays, as a start and an
/// end in seconds: from its offset, for its length or to the clip's end. A
/// loop repeats it. Both ends stay inside the clip.
pub(crate) fn window(start: &VoiceStart, seconds: f64) -> (f64, f64) {
    let from = start.offset.clamp(0.0, seconds);
    let to = start
        .length
        .map_or(seconds, |length| (from + length.max(0.0)).min(seconds));
    (from, to)
}

/// How near the listener a spatial voice gliding to its new place may pass,
/// as a share of the nearer place's distance: nearer, and it jumps instead.
/// At a gain of 1/d² the swell on the way then stays under 1 dB.
const GLIDE_REACH: f32 = 0.95;

/// Whether a spatial voice moving from `from` to `to`, both against the
/// listener, should jump there rather than glide. A glide goes straight, and
/// where that way passes nearer the listener than both ends, as after a quick
/// turn or a move across the listener, the sound would swell on the way.
pub(crate) fn jumps(from: Vec3, to: Vec3) -> bool {
    let step = to - from;
    let along = (-from.dot(step) / step.length_squared()).clamp(0.0, 1.0);
    let nearest = (from + step * along).length();
    nearest < GLIDE_REACH * from.length().min(to.length())
}

/// What a sink says now. A gain or rate that is not a finite number is 0,
/// as the browser refuses one.
fn params_of(sink: &impl AudioSinkPlayback, position: Option<Vec3>) -> VoiceParams {
    let paused = sink.is_paused();
    let gain = if paused || sink.is_muted() {
        0.0
    } else {
        sink.volume().to_linear()
    };
    let rate = if paused { 0.0 } else { sink.speed() };
    VoiceParams {
        gain: if gain.is_finite() { gain } else { 0.0 },
        rate: if rate.is_finite() { rate } else { 0.0 },
        position: position.filter(|position| position.is_finite()),
    }
}

/// A spatial voice's offset from the listener, scaled by its own
/// [`SpatialScale`] or the default one, as bevy_audio scales both the emitter
/// and the ears, in the camera's own frame. A voice with no transform is at
/// the origin, as bevy_audio puts it.
fn place(
    settings: &PlaybackSettings,
    emitter: Option<&GlobalTransform>,
    listener: &Listener,
    default: SpatialScale,
) -> Vec3 {
    let scale = settings.spatial_scale.unwrap_or(default).0;
    let emitter = emitter.map_or(Vec3::ZERO, GlobalTransform::translation);
    listener.local((emitter - listener.position) * scale)
}

/// What a followed voice's sink says now, and whether it is the spatial kind;
/// `None` when it has no sink.
fn read(
    (plain, spatial, settings, emitter): FollowedItem<'_>,
    listener: &Listener,
    default: SpatialScale,
) -> Option<(VoiceParams, bool)> {
    match (spatial, plain) {
        (Some(sink), _) => Some((
            params_of(sink, Some(place(settings, emitter, listener, default))),
            true,
        )),
        (None, Some(sink)) => Some((params_of(sink, None), false)),
        (None, None) => None,
    }
}

/// Pass on what each playing voice's sink says, stop a voice whose player or
/// sink went, and end a one-shot the backend has played to its end.
#[allow(clippy::type_complexity)]
fn follow_voices<B: Backend>(
    mut voices: NonSendMut<Voices<B>>,
    mut commands: Commands,
    default_scale: Option<Res<DefaultSpatialScale>>,
    listeners: Query<(&GlobalTransform, &SpatialListener)>,
    followed: Query<
        (Followed, Has<WebPending>, Option<&SoundClock>),
        With<AudioPlayer<AudioSource>>,
    >,
) {
    let default = default_scale.map_or(SpatialScale::default(), |scale| scale.0);
    let listener = listener_of(&listeners);
    let Voices { backend, playing } = &mut *voices;
    playing.retain(|&entity, (key, last)| {
        // A player claimed again has lost the sink this voice followed, and
        // a bevy_audio sound goes with its sink: its new voice starts afresh.
        let Ok((voice, false, clock)) = followed.get(entity) else {
            backend.stop(*key);
            return false;
        };
        let mode = voice.2.mode;
        let Some((params, _)) = read(voice, &listener, default) else {
            backend.stop(*key);
            return false;
        };
        if backend.ended(*key) {
            backend.stop(*key);
            finish(&mut commands, entity, mode);
            return false;
        }
        if params != *last {
            backend.update(*key, last, &params);
            *last = params;
        }
        if clock.is_some_and(SoundClock::rests) {
            backend.keep_time(*key);
        }
        true
    });
}

/// Start the voice of every claimed player whose clip is ready. One whose
/// clip the backend refuses goes back to bevy_audio: it loses the sink the
/// claim gave it, and the claim passes its clip by from then on.
#[allow(clippy::type_complexity)]
fn start_pending_voices<B: Backend>(
    mut voices: NonSendMut<Voices<B>>,
    mut commands: Commands,
    clips: Res<Assets<AudioSource>>,
    default_scale: Option<Res<DefaultSpatialScale>>,
    listeners: Query<(&GlobalTransform, &SpatialListener)>,
    pending: Query<
        (
            Entity,
            &AudioPlayer<AudioSource>,
            Followed,
            Option<&SoundClock>,
        ),
        With<WebPending>,
    >,
) {
    let default = default_scale.map_or(SpatialScale::default(), |scale| scale.0);
    let listener = listener_of(&listeners);
    let Voices { backend, playing } = &mut *voices;
    for (entity, player, voice, clock) in &pending {
        let Some(clip) = clips.get(&player.0) else {
            continue;
        };
        let settings = voice.2;
        let Some((params, spatial)) = read(voice, &listener, default) else {
            continue;
        };
        let start = start_of(settings, spatial, clock);
        match backend.start(player.0.id(), clip, &start, &params) {
            Start::Waiting => {}
            Start::Playing(key) => {
                commands.entity(entity).try_remove::<WebPending>();
                // One voice per player. `follow_voices` stops the voice of a
                // player claimed again before this runs, so there is none
                // here unless that order changes.
                if let Some((old, _)) = playing.insert(entity, (key, params)) {
                    backend.stop(old);
                }
            }
            Start::Nothing => {
                // A one-shot has played to its end at once, a loop stays
                // silent, as an empty rodio source would.
                commands.entity(entity).try_remove::<WebPending>();
                finish(&mut commands, entity, settings.mode);
            }
            Start::Refused => {
                commands
                    .entity(entity)
                    .try_remove::<(AudioSink, SpatialAudioSink, WebPending)>();
            }
        }
    }
}

/// What bevy_audio does with a player whose sink has run dry: a `Despawn`
/// player goes with its entity, a `Remove` player's audio components go, and
/// a `Once` player keeps its sink.
fn finish(commands: &mut Commands, entity: Entity, mode: PlaybackMode) {
    match mode {
        PlaybackMode::Despawn => commands.entity(entity).try_despawn(),
        PlaybackMode::Remove => {
            commands.entity(entity).try_remove::<(
                AudioPlayer<AudioSource>,
                AudioSink,
                SpatialAudioSink,
                PlaybackSettings,
                WebPending,
            )>();
        }
        PlaybackMode::Once | PlaybackMode::Loop => {}
    }
}

/// A player and its sink of either kind, as [`report_strays`] looks at one.
type Sounding = (
    Entity,
    &'static AudioPlayer<AudioSource>,
    Option<&'static AudioSink>,
    Option<&'static SpatialAudioSink>,
);

/// Say once if a player plays on the frame thread though the backend does not
/// refuse its clip: bevy_audio built its sink, because the player came after
/// the claim (see the module doc).
fn report_strays<B: Backend>(
    voices: NonSend<Voices<B>>,
    players: Query<Sounding>,
    mut said: Local<bool>,
) {
    if *said {
        return;
    }
    let stray = players.iter().find(|&(_, player, plain, spatial)| {
        queued(plain, spatial) && !voices.backend.refuses(player.0.id())
    });
    if let Some((entity, ..)) = stray {
        warn!(
            "web audio: {entity} got its sink from bevy_audio, so it plays on the frame thread; \
             give it its player before PostUpdate's transform propagation"
        );
        *said = true;
    }
}

/// Whether a player's sink has a sound queued, as one bevy_audio built has
/// while its clip plays. A sink the claim made never has one.
fn queued(plain: Option<&AudioSink>, spatial: Option<&SpatialAudioSink>) -> bool {
    plain.is_some_and(|sink| !sink.empty()) || spatial.is_some_and(|sink| !sink.empty())
}
