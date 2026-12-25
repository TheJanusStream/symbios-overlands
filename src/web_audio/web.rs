//! The browser's side of [`super`]: one audio context, one buffer per clip,
//! decoded by the browser, and per voice a buffer source, a gain and, for a
//! spatial voice, a panner.
//!
//! Every change is scheduled on the context's clock as an approach to its
//! target, so the steps a frame makes - a fade's, a walk's, a turn's - reach
//! the listener as one smooth curve, and a late frame only makes the curve
//! start later.

use std::cell::{Cell, OnceCell};
use std::collections::HashMap;
use std::rc::Rc;

use bevy::asset::AssetId;
use bevy::audio::AudioSource;
use bevy::log::warn;
use bevy::math::Vec3;
use js_sys::Uint8Array;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, AudioScheduledSourceNode,
    BaseAudioContext, ChannelCountMode, DistanceModelType, GainNode, OfflineAudioContext,
    PannerNode, PanningModelType,
};

use super::{Backend, Start, VoiceKey, VoiceParams, VoiceStart, jumps, window};
use crate::drawn_environment::unix_now;
use crate::sound_clock::{EASE_IN_SECS, Pcm16, Place, SoundClock};

/// How a spatial voice is panned: by a level difference between the ears, as
/// rodio pans, which is cheap on the audio thread. The browser's head model
/// (`Hrtf`) places a sound more sharply but runs two convolutions per voice,
/// which a few dozen voices make heavy on a weak device.
const PANNING: PanningModelType = PanningModelType::Equalpower;

/// How fast a voice's gain follows its sink: the time constant, in seconds,
/// of an exponential approach. A fade's per-frame steps melt into one curve.
const GAIN_EASE: f64 = 0.015;

/// The same for a spatial voice's place: a frame's step of a walk or a turn
/// becomes a glide.
const PLACE_EASE: f64 = 0.02;

/// How long after a pause starts the paused loop stops moving, in seconds:
/// four of [`GAIN_EASE`], when under 2 % of the gain is left. A held source
/// repeats one sample, which the gain has to have silenced first.
const PAUSE_SETTLE: f64 = 0.06;

/// A voice that starts in the middle of its sound swells in with this time
/// constant, in seconds: it is all there after four of them, the
/// [`EASE_IN_SECS`] the desktop takes.
const START_EASE: f64 = EASE_IN_SECS / 4.0;

/// The length, in seconds, past which a clip baked under the device's rate is
/// kept at its own. A second of sound takes 192 KB at the 48 kHz of most
/// devices and 88 KB at the 22.05 kHz it was baked at, which holds all there
/// is of it; the loops of one world run to minutes. Shorter ones - a hum, a
/// footstep - take little, and at the device's rate they are played without
/// the browser's plain interpolation between samples.
const OWN_RATE_FROM_SECS: f64 = 4.0;

/// A voice that is stopped fades with this time constant, in seconds, and
/// its source ends [`STOP_AFTER`] later, so a voice cut off mid-sound does
/// not click.
const STOP_EASE: f64 = 0.005;

/// See [`STOP_EASE`].
const STOP_AFTER: f64 = 0.03;

/// The browser's audio graph and the voices playing in it.
pub(super) struct WebBackend {
    context: AudioContext,
    /// Contexts that never play: a browser decodes to the rate of the context
    /// it is asked through, so there is one for each rate a clip is kept at.
    decoders: HashMap<u32, OfflineAudioContext>,
    clips: HashMap<AssetId<AudioSource>, Clip>,
    voices: HashMap<VoiceKey, Voice>,
    next: VoiceKey,
}

/// A clip, as far as the browser has made it a buffer.
enum Clip {
    /// The browser is decoding it; the cell is filled when it is done.
    Decoding(Rc<OnceCell<Result<AudioBuffer, String>>>),
    /// Ready to play.
    Ready(AudioBuffer),
    /// The browser cannot decode it, so bevy_audio plays it.
    Refused,
}

/// One voice: what it plays now, its gain and, when it is placed, its panner.
struct Voice {
    source: Source,
    gain: GainNode,
    panner: Option<PannerNode>,
    /// For a sound that rests: what it plays its next pass from.
    passes: Option<Passes>,
}

/// A buffer source and what tells of its end.
struct Source {
    node: AudioBufferSourceNode,
    /// Set by the source's `ended` event.
    ended: Rc<Cell<bool>>,
    /// The `ended` handler, kept for as long as the source may call it.
    _on_ended: Closure<dyn FnMut()>,
}

/// The passes of a sound that rests.
struct Passes {
    buffer: AudioBuffer,
    clock: SoundClock,
    /// The one its source plays or is armed for.
    pass: i64,
    /// The playback rate it was last given, for the next source.
    rate: f32,
}

/// What a source plays, in seconds of its buffer.
#[derive(Clone, Copy)]
enum Play {
    /// From `at` on, over and over between `from` and `to`.
    Loop { at: f64, from: f64, to: f64 },
    /// `from` to `to`, `wait` seconds from now.
    Once { wait: f64, from: f64, to: f64 },
}

impl Play {
    /// The part of a sound that rests from `place` on.
    fn pass(clock: &SoundClock, place: Place) -> (Self, i64) {
        let whole = clock.window();
        let (wait, from, pass) = match place {
            Place::Sounding { at, pass } => (0.0, at, pass),
            Place::Resting { left, pass } => (left, whole.start, pass),
        };
        let to = whole.end;
        (Self::Once { wait, from, to }, pass)
    }

    /// Whether it starts in the middle of its sound, where a sudden start is
    /// a click.
    fn begins_inside(&self, clock: &SoundClock) -> bool {
        let start = clock.window().start;
        match self {
            Self::Loop { .. } => true,
            Self::Once { from, .. } => *from > start,
        }
    }
}

impl WebBackend {
    /// A new audio context. The page's script (`index.html`) resumes every
    /// context the page makes at the first click or key, as the browser
    /// allows only then; until that, the context's clock stands still and
    /// its voices wait.
    pub(super) fn new() -> Result<Self, String> {
        Ok(Self {
            context: AudioContext::new().map_err(js_text)?,
            decoders: HashMap::new(),
            clips: HashMap::new(),
            voices: HashMap::new(),
            next: 0,
        })
    }

    /// Where the clip `id` is: its decoding starts the first time it is
    /// asked for, and the browser's answer is taken once it has come.
    fn prepare(&mut self, id: AssetId<AudioSource>, clip: &AudioSource) -> &Clip {
        let (context, decoders) = (&self.context, &mut self.decoders);
        let entry = self
            .clips
            .entry(id)
            .or_insert_with(|| decode(context, decoders, clip));
        if let Clip::Decoding(answer) = entry
            && let Some(decoded) = answer.get().cloned()
        {
            *entry = match decoded {
                Ok(buffer) => Clip::Ready(buffer),
                Err(error) => {
                    warn!(
                        "web audio: the browser cannot decode a clip ({error}); bevy_audio plays it"
                    );
                    Clip::Refused
                }
            };
        }
        entry
    }

    /// Build a voice's nodes and start its source on `play`.
    fn build(
        &self,
        buffer: &AudioBuffer,
        play: Play,
        start: &VoiceStart,
        params: &VoiceParams,
    ) -> Result<Voice, JsValue> {
        let context = &self.context;
        let gain = context.create_gain()?;
        if start.clock.is_some_and(|clock| play.begins_inside(&clock)) {
            gain.gain().set_value(0.0);
            let now = context.current_time();
            gain.gain()
                .set_target_at_time(params.gain, now, START_EASE)?;
        } else {
            gain.gain().set_value(params.gain);
        }
        let panner = if start.spatial {
            let panner = context.create_panner()?;
            panner.set_panning_model(PANNING);
            // min(1, 1/d²) at the scaled distance d: rodio's own curve.
            panner.set_distance_model(DistanceModelType::Exponential);
            panner.set_ref_distance(1.0);
            panner.set_rolloff_factor(2.0);
            // One channel in. rodio's `Spatial` places the SUM of a clip's
            // channels (its `ChannelVolume` works out their mean and drops
            // it), so a clip of more than one channel goes in through a
            // splitter, whose outputs the panner's one input sums the same
            // way; the browser's own down-mix would halve a stereo clip.
            panner.set_channel_count(1);
            panner.set_channel_count_mode(ChannelCountMode::Explicit);
            let at = params.position.unwrap_or(Vec3::ZERO);
            panner.position_x().set_value(at.x);
            panner.position_y().set_value(at.y);
            panner.position_z().set_value(at.z);
            let channels = buffer.number_of_channels();
            if channels > 1 {
                let splitter = context.create_channel_splitter_with_number_of_outputs(channels)?;
                gain.connect_with_audio_node(&splitter)?;
                for channel in 0..channels {
                    splitter.connect_with_audio_node_and_output(&panner, channel)?;
                }
            } else {
                gain.connect_with_audio_node(&panner)?;
            }
            panner.connect_with_audio_node(&context.destination())?;
            Some(panner)
        } else {
            gain.connect_with_audio_node(&context.destination())?;
            None
        };
        Ok(Voice {
            source: self.source(buffer, play, params.rate, &gain)?,
            gain,
            panner,
            passes: None,
        })
    }

    /// Start a source of `buffer` on `play` into `gain`.
    fn source(
        &self,
        buffer: &AudioBuffer,
        play: Play,
        rate: f32,
        gain: &GainNode,
    ) -> Result<Source, JsValue> {
        let node = self.context.create_buffer_source()?;
        node.set_buffer(Some(buffer));
        node.playback_rate().set_value(rate);
        node.connect_with_audio_node(gain)?;
        let ended = Rc::new(Cell::new(false));
        let flag = Rc::clone(&ended);
        let on_ended = Closure::<dyn FnMut()>::new(move || flag.set(true));
        // Through the parent: web-sys deprecates the buffer source's own
        // copies of the scheduled-source methods.
        let scheduled: &AudioScheduledSourceNode = &node;
        scheduled.set_onended(Some(on_ended.as_ref().unchecked_ref()));
        match play {
            Play::Loop { at, from, to } => {
                node.set_loop(true);
                node.set_loop_start(from);
                node.set_loop_end(to);
                node.start_with_when_and_grain_offset(0.0, at)?;
            }
            Play::Once { wait, from, to } => {
                let when = if wait > 0.0 {
                    self.context.current_time() + wait
                } else {
                    0.0
                };
                node.start_with_when_and_grain_offset_and_grain_duration(when, from, to - from)?;
            }
        }
        Ok(Source {
            node,
            ended,
            _on_ended: on_ended,
        })
    }
}

impl Backend for WebBackend {
    fn start(
        &mut self,
        id: AssetId<AudioSource>,
        clip: &AudioSource,
        start: &VoiceStart,
        params: &VoiceParams,
    ) -> Start {
        let buffer = match self.prepare(id, clip) {
            Clip::Ready(buffer) => buffer.clone(),
            Clip::Decoding(_) => return Start::Waiting,
            Clip::Refused => return Start::Refused,
        };
        // A sound with a place on the wall clock takes it when its source
        // starts, and until the page's first click that does not run.
        if start.clock.is_some() && self.context.state() != AudioContextState::Running {
            return Start::Waiting;
        }
        let (from, to) = window(start, buffer.duration());
        // Less than a sample to play: an empty source, which rodio ends at
        // once and repeats as silence.
        if to - from < 1.0 / f64::from(buffer.sample_rate()) {
            return Start::Nothing;
        }
        let (play, passes) = match start.clock.map(|clock| (clock, clock.place(unix_now()))) {
            Some((clock, place)) if clock.rests() => {
                let (play, pass) = Play::pass(&clock, place);
                let passes = Passes {
                    buffer: buffer.clone(),
                    clock,
                    pass,
                    rate: params.rate,
                };
                (play, Some(passes))
            }
            Some((clock, Place::Sounding { at, .. })) => {
                let from = clock.window().start;
                (Play::Loop { at, from, to }, None)
            }
            _ if start.looping => (Play::Loop { at: from, from, to }, None),
            _ => {
                let wait = 0.0;
                (Play::Once { wait, from, to }, None)
            }
        };
        match self.build(&buffer, play, start, params) {
            Ok(voice) => {
                let voice = Voice { passes, ..voice };
                let key = self.next;
                self.next += 1;
                self.voices.insert(key, voice);
                Start::Playing(key)
            }
            Err(error) => {
                warn!("web audio: a voice cannot start: {}", js_text(error));
                Start::Nothing
            }
        }
    }

    fn update(&mut self, voice: VoiceKey, old: &VoiceParams, new: &VoiceParams) {
        let Some(voice) = self.voices.get_mut(&voice) else {
            return;
        };
        let now = self.context.current_time();
        // An automation call fails only on a value that is not a finite
        // number, which `params_of` never passes on, so its result is moot.
        if new.gain != old.gain {
            let _ = voice
                .gain
                .gain()
                .set_target_at_time(new.gain, now, GAIN_EASE);
        }
        if new.rate != old.rate {
            if let Some(passes) = &mut voice.passes {
                passes.rate = new.rate;
            }
            let rate = voice.source.node.playback_rate();
            let _ = rate.cancel_scheduled_values(now);
            if new.rate == 0.0 {
                let _ = rate.set_value_at_time(old.rate, now);
                let _ = rate.set_value_at_time(0.0, now + PAUSE_SETTLE);
            } else {
                let _ = rate.set_value_at_time(new.rate, now);
            }
        }
        if let (Some(panner), Some(at)) = (&voice.panner, new.position)
            && old.position != Some(at)
        {
            let jump = old.position.is_none_or(|from| jumps(from, at));
            let axes = [
                (panner.position_x(), at.x),
                (panner.position_y(), at.y),
                (panner.position_z(), at.z),
            ];
            for (axis, value) in axes {
                if jump {
                    let _ = axis.cancel_scheduled_values(now);
                    let _ = axis.set_value_at_time(value, now);
                } else {
                    let _ = axis.set_target_at_time(value, now, PLACE_EASE);
                }
            }
        }
    }

    fn keep_time(&mut self, key: VoiceKey) {
        let Some(voice) = self.voices.get(&key) else {
            return;
        };
        let Some(passes) = &voice.passes else {
            return;
        };
        if !voice.source.ended.get() {
            return;
        }
        let place = passes.clock.after(passes.pass, unix_now());
        let (play, pass) = Play::pass(&passes.clock, place);
        match self.source(&passes.buffer, play, passes.rate, &voice.gain) {
            Ok(source) => {
                if let Some(voice) = self.voices.get_mut(&key) {
                    // The old one has ended, so nothing calls its handler.
                    voice.source = source;
                    if let Some(passes) = &mut voice.passes {
                        passes.pass = pass;
                    }
                }
            }
            Err(error) => warn!("web audio: a pass cannot start: {}", js_text(error)),
        }
    }

    fn ended(&self, voice: VoiceKey) -> bool {
        self.voices
            .get(&voice)
            .is_none_or(|voice| voice.passes.is_none() && voice.source.ended.get())
    }

    fn stop(&mut self, voice: VoiceKey) {
        let Some(voice) = self.voices.remove(&voice) else {
            return;
        };
        let scheduled: &AudioScheduledSourceNode = &voice.source.node;
        // The handler goes before the closure it names is dropped below.
        scheduled.set_onended(None);
        let now = self.context.current_time();
        let _ = voice.gain.gain().set_target_at_time(0.0, now, STOP_EASE);
        // A source that has ended already takes this without complaint. Once
        // it has stopped, nothing holds the nodes: a playing source keeps
        // itself and what it feeds alive, and nothing else refers to them.
        let _ = scheduled.stop_with_when(now + STOP_AFTER);
    }

    fn refuses(&self, id: AssetId<AudioSource>) -> bool {
        matches!(self.clips.get(&id), Some(Clip::Refused))
    }

    fn forget(&mut self, id: AssetId<AudioSource>) {
        self.clips.remove(&id);
    }
}

/// Have the browser decode a clip's bytes, off the main thread, into a
/// buffer of its own memory (see the module doc of [`super`] on why not
/// rodio). A copy of the bytes goes, which the browser takes over. A long
/// clip of our own comes back at its own rate ([`OWN_RATE_FROM_SECS`]).
fn decode(
    context: &AudioContext,
    decoders: &mut HashMap<u32, OfflineAudioContext>,
    clip: &AudioSource,
) -> Clip {
    let bytes = Uint8Array::from(&clip.bytes[..]);
    let own_rate = Pcm16::of(&clip.bytes)
        .filter(|wav| wav.secs() > OWN_RATE_FROM_SECS)
        .map(|wav| wav.rate)
        .filter(|rate| (*rate as f32) < context.sample_rate());
    if let Some(rate) = own_rate
        && !decoders.contains_key(&rate)
        // A browser may refuse a rate, and then the clip is kept at the
        // device's as it always was.
        && let Ok(decoder) =
            OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(
                1,
                1,
                rate as f32,
            )
    {
        decoders.insert(rate, decoder);
    }
    let decoder: &BaseAudioContext = own_rate
        .and_then(|rate| decoders.get(&rate))
        .map_or(context, |decoder| decoder);
    match decoder.decode_audio_data(&bytes.buffer()) {
        Ok(promise) => {
            let answer = Rc::new(OnceCell::new());
            let filled = Rc::clone(&answer);
            spawn_local(async move {
                let decoded = JsFuture::from(promise)
                    .await
                    .and_then(|decoded| decoded.dyn_into::<AudioBuffer>())
                    .map_err(js_text);
                // The one answer the cell gets, so it cannot be filled yet.
                let _ = filled.set(decoded);
            });
            Clip::Decoding(answer)
        }
        Err(error) => {
            warn!(
                "web audio: the browser cannot decode a clip ({}); bevy_audio plays it",
                js_text(error)
            );
            Clip::Refused
        }
    }
}

/// What the browser said went wrong.
fn js_text(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}
