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
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioScheduledSourceNode, ChannelCountMode,
    DistanceModelType, GainNode, PannerNode, PanningModelType,
};

use super::{Backend, Start, VoiceKey, VoiceParams, VoiceStart, jumps, window};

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

/// A voice that is stopped fades with this time constant, in seconds, and
/// its source ends [`STOP_AFTER`] later, so a voice cut off mid-sound does
/// not click.
const STOP_EASE: f64 = 0.005;

/// See [`STOP_EASE`].
const STOP_AFTER: f64 = 0.03;

/// The browser's audio graph and the voices playing in it.
pub(super) struct WebBackend {
    context: AudioContext,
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

/// One voice: its source, its gain and, when it is placed, its panner.
struct Voice {
    source: AudioBufferSourceNode,
    gain: GainNode,
    panner: Option<PannerNode>,
    /// Set by the source's `ended` event.
    ended: Rc<Cell<bool>>,
    /// The `ended` handler, kept for as long as the source may call it.
    _on_ended: Closure<dyn FnMut()>,
}

impl WebBackend {
    /// A new audio context. The page's script (`index.html`) resumes every
    /// context the page makes at the first click or key, as the browser
    /// allows only then; until that, the context's clock stands still and
    /// its voices wait.
    pub(super) fn new() -> Result<Self, String> {
        Ok(Self {
            context: AudioContext::new().map_err(js_text)?,
            clips: HashMap::new(),
            voices: HashMap::new(),
            next: 0,
        })
    }

    /// Where the clip `id` is: its decoding starts the first time it is
    /// asked for, and the browser's answer is taken once it has come.
    fn prepare(&mut self, id: AssetId<AudioSource>, clip: &AudioSource) -> &Clip {
        let context = &self.context;
        let entry = self
            .clips
            .entry(id)
            .or_insert_with(|| decode(context, clip));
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

    /// Build a voice's nodes and start its source on the part `from..to` of
    /// `buffer`.
    fn build(
        &self,
        buffer: &AudioBuffer,
        (from, to): (f64, f64),
        start: &VoiceStart,
        params: &VoiceParams,
    ) -> Result<Voice, JsValue> {
        let context = &self.context;
        let source = context.create_buffer_source()?;
        source.set_buffer(Some(buffer));
        if start.looping {
            source.set_loop(true);
            source.set_loop_start(from);
            source.set_loop_end(to);
        }
        source.playback_rate().set_value(params.rate);
        let gain = context.create_gain()?;
        gain.gain().set_value(params.gain);
        source.connect_with_audio_node(&gain)?;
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
        let ended = Rc::new(Cell::new(false));
        let flag = Rc::clone(&ended);
        let on_ended = Closure::<dyn FnMut()>::new(move || flag.set(true));
        // Through the parent: web-sys deprecates the buffer source's own
        // copies of the scheduled-source methods.
        let scheduled: &AudioScheduledSourceNode = &source;
        scheduled.set_onended(Some(on_ended.as_ref().unchecked_ref()));
        if start.looping {
            source.start_with_when_and_grain_offset(0.0, from)?;
        } else {
            source.start_with_when_and_grain_offset_and_grain_duration(0.0, from, to - from)?;
        }
        Ok(Voice {
            source,
            gain,
            panner,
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
        let (from, to) = window(start, buffer.duration());
        // Less than a sample to play: an empty source, which rodio ends at
        // once and repeats as silence.
        if to - from < 1.0 / f64::from(buffer.sample_rate()) {
            return Start::Nothing;
        }
        match self.build(&buffer, (from, to), start, params) {
            Ok(voice) => {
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
        let Some(voice) = self.voices.get(&voice) else {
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
            let rate = voice.source.playback_rate();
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

    fn ended(&self, voice: VoiceKey) -> bool {
        self.voices
            .get(&voice)
            .is_none_or(|voice| voice.ended.get())
    }

    fn stop(&mut self, voice: VoiceKey) {
        let Some(voice) = self.voices.remove(&voice) else {
            return;
        };
        let scheduled: &AudioScheduledSourceNode = &voice.source;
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
/// rodio). A copy of the bytes goes, which the browser takes over.
fn decode(context: &AudioContext, clip: &AudioSource) -> Clip {
    let bytes = Uint8Array::from(&clip.bytes[..]);
    match context.decode_audio_data(&bytes.buffer()) {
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
