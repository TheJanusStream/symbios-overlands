//! The vocabulary the seeded sounds are written in: a small builder for
//! patches ([`Graph`]), a score of notes in time ([`Score`]), and draws that
//! come out the same on every platform.
//!
//! Every number here ends in a record that native and browser clients must
//! write alike, so the maths goes through `libm` (#1132, #1706) and the draws
//! are the seeded derivers' own. Only node kinds an older program knows are
//! used: one that meets an unknown kind refuses to save the world.

use bevy_symbios_audio::{
    AdsrCurve, AdsrEnvelope, AntiAlias, AudioPatch, BiquadBandpass, BiquadHighpass, BiquadLowpass,
    Connection, Event, Gain, Gate, GraphNode, Instrument, Lfo, LfoShape, Mix, NodeGraph, NodeId,
    NodeKind, PinkNoise, PitchMode, Reverb, SawPolarity, SawtoothOsc, SequenceRecipe, SineOsc,
    Track, TriangleOsc, WhiteNoise,
};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use crate::seeded_defaults::scene::range_f32;

/// A stream of its own for the sound called `name` in the world of `seed`,
/// so that adding a sound moves no other.
pub(super) fn stream(seed: u64, name: &str) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed ^ crate::seeded_defaults::fnv1a_64(name))
}

/// Uniform in `[lo, hi)`.
pub(super) fn between(rng: &mut ChaCha8Rng, (lo, hi): (f32, f32)) -> f32 {
    range_f32(rng, lo, hi)
}

/// A whole number from `lo` to `hi`, both of them included.
pub(super) fn whole(rng: &mut ChaCha8Rng, lo: i32, hi: i32) -> i32 {
    lo + (rng.next_u32() % (hi - lo + 1).max(1) as u32) as i32
}

/// One of `items`.
pub(super) fn pick<'a, T>(rng: &mut ChaCha8Rng, items: &'a [T]) -> &'a T {
    &items[rng.next_u32() as usize % items.len()]
}

/// The frequency ratio of `semitones`.
pub(super) fn semitones(semitones: f32) -> f32 {
    libm::powf(2.0, semitones / 12.0)
}

/// The frequency of a MIDI note.
pub(super) fn hz(note: f32) -> f32 {
    440.0 * semitones(note - 69.0)
}

/// Decibels as a factor.
pub(super) fn decibels(db: f32) -> f32 {
    libm::powf(10.0, db / 20.0)
}

/// `x` on the record's own grain, a ten-thousandth.
fn grain(x: f32) -> f32 {
    libm::roundf(x * 1e4) / 1e4
}

pub(super) fn from(id: NodeId) -> Connection {
    Connection::from_node(id)
}

pub(super) fn by(id: NodeId, amount: f32) -> Connection {
    Connection::modulation(id, amount)
}

/// How a sound is dulled and set in its surroundings before it leaves its
/// emitter: a lowpass, and a reverb's room and share.
#[derive(Clone, Copy, Debug)]
pub(super) struct Air {
    pub dull_hz: f32,
    pub room: f32,
    pub wet: f32,
}

/// Close by, in the open.
pub(super) const NEAR: Air = Air {
    dull_hz: 9_000.0,
    room: 0.3,
    wet: 0.08,
};
/// Among trees.
pub(super) const WOOD: Air = Air {
    dull_hz: 5_000.0,
    room: 0.65,
    wet: 0.24,
};
/// Across a valley: dull, and more echo than sound.
pub(super) const FAR: Air = Air {
    dull_hz: 2_000.0,
    room: 0.9,
    wet: 0.42,
};

/// A patch under construction.
pub(super) struct Graph {
    nodes: Vec<GraphNode>,
    seed: u32,
}

impl Graph {
    pub fn new(seed: u32) -> Self {
        Self {
            nodes: Vec::new(),
            seed,
        }
    }

    fn add(&mut self, kind: NodeKind, inputs: Vec<(&str, Connection)>) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        let mut node = GraphNode {
            id,
            kind,
            inputs: Default::default(),
        };
        for (port, connection) in inputs {
            node = node.with_input(port, connection);
        }
        self.nodes.push(node);
        id
    }

    pub fn done(self, output: NodeId) -> AudioPatch {
        AudioPatch {
            seed: self.seed,
            graph: NodeGraph {
                nodes: self.nodes,
                output,
            },
        }
    }

    pub fn gate(&mut self) -> NodeId {
        self.add(NodeKind::Gate(Gate { invert: false }), vec![])
    }

    /// An envelope held by the note: `[attack, decay, sustain, release]`.
    pub fn env(&mut self, gate: NodeId, adsr: [f32; 4], curve: AdsrCurve) -> NodeId {
        let [attack_s, decay_s, sustain_level, release_s] = adsr;
        self.add(
            NodeKind::Adsr(AdsrEnvelope {
                attack_s,
                decay_s,
                sustain_level,
                release_s,
                curve,
            }),
            vec![("gate", from(gate))],
        )
    }

    /// A struck envelope: up in `attack_s` and down to nothing in `decay_s`,
    /// whatever the note does.
    pub fn hit(&mut self, attack_s: f32, decay_s: f32) -> NodeId {
        self.add(
            NodeKind::Adsr(AdsrEnvelope {
                attack_s,
                decay_s,
                sustain_level: 0.0,
                release_s: 0.05,
                curve: AdsrCurve::Exponential,
            }),
            vec![("gate", Connection::constant(1.0))],
        )
    }

    pub fn sine(&mut self, freq_hz: f32, bends: Vec<Connection>) -> NodeId {
        self.add(
            NodeKind::Sine(SineOsc {
                freq_hz,
                phase_offset: 0.0,
                amplitude: 1.0,
            }),
            ports("freq", bends),
        )
    }

    pub fn triangle(&mut self, freq_hz: f32, bends: Vec<Connection>) -> NodeId {
        self.add(
            NodeKind::Triangle(TriangleOsc {
                freq_hz,
                amplitude: 1.0,
                anti_alias: AntiAlias::PolyBlep,
            }),
            ports("freq", bends),
        )
    }

    pub fn saw(&mut self, freq_hz: f32, bends: Vec<Connection>) -> NodeId {
        self.add(
            NodeKind::Sawtooth(SawtoothOsc {
                freq_hz,
                polarity: SawPolarity::Up,
                amplitude: 1.0,
                anti_alias: AntiAlias::PolyBlep,
            }),
            ports("freq", bends),
        )
    }

    pub fn lfo(&mut self, rate_hz: f32, shape: LfoShape, depth: f32, offset: f32) -> NodeId {
        self.add(
            NodeKind::Lfo(Lfo {
                rate_hz,
                shape,
                depth,
                offset,
            }),
            vec![],
        )
    }

    /// A slow wander about nought, never the same way twice: steps drawn
    /// `rate_hz` times a second, rounded off.
    pub fn wander(&mut self, rate_hz: f32, smooth_hz: f32) -> NodeId {
        let steps = self.lfo(rate_hz, LfoShape::Random, 1.0, 0.0);
        self.low(steps, smooth_hz, 0.6, vec![])
    }

    pub fn white(&mut self) -> NodeId {
        self.add(NodeKind::WhiteNoise(WhiteNoise { amplitude: 1.0 }), vec![])
    }

    pub fn pink(&mut self) -> NodeId {
        self.add(NodeKind::PinkNoise(PinkNoise { amplitude: 1.0 }), vec![])
    }

    /// `x` at `gain`, plus what `moves` add to it.
    pub fn level(&mut self, x: NodeId, gain: f32, moves: Vec<Connection>) -> NodeId {
        let mut inputs = vec![("in", from(x))];
        inputs.extend(ports("gain", moves));
        self.add(NodeKind::Gain(Gain { gain }), inputs)
    }

    /// `x` shaped by the envelope `env`.
    pub fn shaped(&mut self, x: NodeId, env: NodeId) -> NodeId {
        self.level(x, 0.0, vec![from(env)])
    }

    /// `x` times the envelope twice, times `amount`: nearer to how a struck
    /// thing dies away.
    pub fn struck(&mut self, x: NodeId, env: NodeId, amount: f32) -> NodeId {
        let once = self.shaped(x, env);
        self.level(once, 0.0, vec![by(env, amount)])
    }

    pub fn mix(&mut self, parts: &[(NodeId, f32)], gain: f32) -> NodeId {
        self.add(
            NodeKind::Mix(Mix { gain }),
            parts.iter().map(|&(id, a)| ("in", by(id, a))).collect(),
        )
    }

    pub fn low(&mut self, x: NodeId, cutoff_hz: f32, q: f32, moves: Vec<Connection>) -> NodeId {
        let mut inputs = vec![("in", from(x))];
        inputs.extend(ports("cutoff_hz", moves));
        self.add(
            NodeKind::BiquadLowpass(BiquadLowpass { cutoff_hz, q }),
            inputs,
        )
    }

    pub fn high(&mut self, x: NodeId, cutoff_hz: f32, q: f32) -> NodeId {
        self.add(
            NodeKind::BiquadHighpass(BiquadHighpass { cutoff_hz, q }),
            vec![("in", from(x))],
        )
    }

    pub fn band(&mut self, x: NodeId, center_hz: f32, q: f32, moves: Vec<Connection>) -> NodeId {
        let mut inputs = vec![("in", from(x))];
        inputs.extend(ports("center_hz", moves));
        self.add(
            NodeKind::BiquadBandpass(BiquadBandpass { center_hz, q }),
            inputs,
        )
    }

    /// `x` dulled and set in its surroundings.
    pub fn set_in(&mut self, x: NodeId, air: Air) -> NodeId {
        let x = if air.dull_hz < NEAR.dull_hz {
            self.low(x, air.dull_hz, 0.6, vec![])
        } else {
            x
        };
        if air.wet <= 0.0 {
            return x;
        }
        self.add(
            NodeKind::Reverb(Reverb {
                room_size: air.room,
                damping: 0.45,
                mix: air.wet,
            }),
            vec![("in", from(x))],
        )
    }
}

fn ports(port: &'static str, connections: Vec<Connection>) -> Vec<(&'static str, Connection)> {
    connections.into_iter().map(|c| (port, c)).collect()
}

/// `patch` with its output at `gain`.
fn at_gain(patch: &mut AudioPatch, gain: f32) {
    let id = NodeId(patch.graph.nodes.len() as u32);
    let node = GraphNode {
        id,
        kind: NodeKind::Gain(Gain { gain: grain(gain) }),
        inputs: Default::default(),
    };
    let output = patch.graph.output;
    patch.graph.nodes.push(node.with_input("in", from(output)));
    patch.graph.output = id;
}

/// Notes in time for instruments of their own. Times are in beats - seconds
/// at 60 a minute, which is how all but the music is written.
pub(super) struct Score {
    bpm: f32,
    instruments: Vec<Instrument>,
    events: Vec<Event>,
}

/// When a note sounds and for how long: its onset, how long it is held, and
/// how long it rings on, in beats.
#[derive(Clone, Copy)]
pub(super) struct When(pub f32, pub f32, pub f32);

impl Score {
    pub fn new(bpm: f32) -> Self {
        Self {
            bpm,
            instruments: Vec::new(),
            events: Vec::new(),
        }
    }

    /// A score in seconds.
    pub fn seconds() -> Self {
        Self::new(60.0)
    }

    pub fn voice(&mut self, id: &str, patch: AudioPatch) {
        self.instruments.push(Instrument {
            id: id.to_string(),
            patch,
        });
    }

    /// One note. `pitch` retunes the instrument's oscillators and leaves its
    /// length alone.
    pub fn at(&mut self, id: &str, When(time, gate, ring): When, volume: f32, pitch: f32) {
        debug_assert!(
            self.instruments.iter().any(|i| i.id == id),
            "no instrument {id}"
        );
        self.events.push(Event {
            time_beats: grain(time.max(0.0)),
            instrument_id: id.to_string(),
            pitch_multiplier: grain(pitch),
            volume: grain(volume.clamp(0.0, 1.0)),
            gate_beats: grain(gate),
            release_beats: grain(ring),
            pitch_mode: PitchMode::TimePreserving,
        });
    }

    /// Bring every instrument to `db` decibels over how it was written: what
    /// sets how loud a whole sound is.
    pub fn louder(&mut self, db: f32) {
        for instrument in &mut self.instruments {
            at_gain(&mut instrument.patch, decibels(db));
        }
    }

    /// A loop of `beats` that has no seam: a note that rings on past its end
    /// is written once more a loop earlier, into a run-up as long as the
    /// longest such note needs. The looped part is then the same wherever it
    /// is entered, and asks for no crossfade - which makes noise dip by about
    /// 3 dB each time round.
    pub fn looped(mut self, beats: f32) -> SequenceRecipe {
        let over = |e: &Event| e.time_beats + e.gate_beats + e.release_beats > beats;
        self.events.retain(|e| e.time_beats < beats);
        let run = self
            .events
            .iter()
            .filter(|e| over(e))
            .map(|e| beats - e.time_beats)
            .fold(0.0, f32::max);
        let run = if run > 0.0 {
            libm::ceilf(run + 0.5)
        } else {
            0.0
        };
        let mut events = Vec::with_capacity(self.events.len());
        for event in self.events.drain(..) {
            if over(&event) {
                let mut before = event.clone();
                before.time_beats = grain(event.time_beats + run - beats);
                events.push(before);
            }
            let mut now = event;
            now.time_beats = grain(now.time_beats + run);
            events.push(now);
        }
        self.events = events;
        self.recipe(run + beats, Some(run))
    }

    /// The score played once through, for a sound that rests between two
    /// passes: it ends when its last note has rung out.
    pub fn once(self) -> SequenceRecipe {
        let end = self
            .events
            .iter()
            .map(|e| e.time_beats + e.gate_beats + e.release_beats)
            .fold(0.0, f32::max);
        self.recipe(grain(end), None)
    }

    /// A track an instrument, as the editor's timeline shows them best.
    fn recipe(mut self, beats: f32, loop_start_beats: Option<f32>) -> SequenceRecipe {
        self.events
            .sort_by(|a, b| a.time_beats.total_cmp(&b.time_beats));
        let tracks = self
            .instruments
            .iter()
            .map(|instrument| Track {
                events: self
                    .events
                    .iter()
                    .filter(|e| e.instrument_id == instrument.id)
                    .cloned()
                    .collect(),
            })
            .collect();
        SequenceRecipe {
            bpm: self.bpm,
            sample_rate: crate::config::interaction::audio::WORLD_BED_SAMPLE_RATE,
            duration_beats: beats,
            loop_start_beats,
            loop_crossfade_beats: 0.0,
            instruments: self.instruments,
            tracks,
        }
    }
}
