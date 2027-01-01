//! The throat: one syllable, sample by sample. A train of pulses at a pitch
//! that follows a line, breath beside it, both through a mouth of a few
//! resonances that move, and at last the loudness line laid over it as a
//! listener would measure it.

use std::f32::consts::{PI, TAU};

use super::RATE;

/// A line of points: the share of the syllable (0..1) and the value there.
pub(super) type Line = Vec<(f32, f32)>;

/// One resonance of a mouth: where, how wide (both Hz), how strong (linear).
pub(super) type Peak = [f32; 3];

/// How many resonances a mouth has at most.
pub(super) const PEAKS: usize = 5;

/// The grain of a voice: what makes two voices on one pitch differ.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grain {
    /// How much one pulse differs from the next in length and in strength
    /// (percent).
    pub jitter: f32,
    pub shimmer: f32,
    /// Every second pulse weaker by this much (percent): the octave below
    /// that a croak or a scream breaks into.
    pub sub: f32,
    /// A flutter of the loudness without a beat: about how fast (Hz), and
    /// how deep (percent). Croaks and roars.
    pub rough: (f32, f32),
    /// A steady tremble: how fast (Hz), how far the pitch goes (percent) and
    /// how far the loudness (percent). Sheep and goats.
    pub tremble: (f32, f32, f32),
    /// Where in the syllable the tremble begins (0..1).
    pub late: f32,
    /// A second voice beside the first, not in tune with it: its pitch
    /// against the first's and its strength, both in percent.
    pub second: (f32, f32),
    /// Above this (Hz) breath takes the place of the tone; nought: nowhere.
    pub fray: f32,
    /// How far the breath comes in puffs with the pulses (percent).
    pub puff: f32,
    /// How strong a whistle's octave and its twelfth are (percent).
    pub over: (f32, f32),
}

/// A voice with next to no grain.
pub(super) const SMOOTH: Grain = Grain {
    jitter: 0.3,
    shimmer: 2.0,
    sub: 0.0,
    rough: (0.0, 0.0),
    tremble: (0.0, 0.0, 0.0),
    late: 0.0,
    second: (0.0, 0.0),
    fray: 0.0,
    puff: 30.0,
    over: (3.0, 1.0),
};

impl Grain {
    /// How much of the tremble there is at a share of the syllable.
    fn shaken(&self, x: f32) -> f32 {
        if self.late > 0.0 {
            ((x - self.late) * 5.0).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
}

/// One syllable, ready to be sung.
pub(super) struct Syllable {
    /// How long (s).
    pub long: f32,
    /// Hz.
    pub pitch: Line,
    /// dB under the loudest.
    pub loud: Line,
    /// The share of breath in the source, 0..1 of its power.
    pub breath: Line,
    /// The mouth's positions; none: a whistle.
    pub mouth: Vec<(f32, [Peak; PEAKS])>,
    pub grain: Grain,
}

/// Chance from a number: the same number, the same chance (xorshift).
pub(super) struct Dice(u32);

impl Dice {
    pub fn new(seed: u32) -> Self {
        let mut dice = Self(seed.wrapping_mul(0x9E37_79B9) ^ 0x5BF0_3635 | 1);
        for _ in 0..4 {
            dice.next();
        }
        dice
    }

    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// Between -1 and 1, evenly.
    pub fn even(&mut self) -> f32 {
        (self.next() >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    }

    /// About nought, rarely past 1 or -1.
    pub fn near(&mut self) -> f32 {
        (self.even() + self.even() + self.even()) * 0.58
    }

    /// Somewhere between the two.
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.even() * 0.5 + 0.5)
    }
}

/// Reads a line from left to right.
struct Reader<'a> {
    line: &'a [(f32, f32)],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(line: &'a [(f32, f32)]) -> Self {
        Self { line, at: 0 }
    }

    fn read(&mut self, x: f32) -> f32 {
        while self.at + 1 < self.line.len() && self.line[self.at + 1].0 <= x {
            self.at += 1;
        }
        let Some(&(a, from)) = self.line.get(self.at) else {
            return 0.0;
        };
        match self.line.get(self.at + 1) {
            Some(&(b, to)) if x > a => from + (to - from) * (x - a) / (b - a),
            _ => from,
        }
    }
}

/// A low pass of one pole, for what wanders.
#[derive(Clone, Copy, Default)]
struct Slow(f32);

impl Slow {
    fn step(&mut self, x: f32, hz: f32) -> f32 {
        self.0 += (TAU * hz / RATE as f32).min(0.9) * (x - self.0);
        self.0
    }
}

/// A resonance that may move while it rings: the same band twice, one after
/// the other, so that it falls off by 12 dB an octave as a throat's does.
#[derive(Clone, Copy, Default)]
struct Ring {
    a: f32,
    b: f32,
    k: f32,
    strong: f32,
    low: [f32; 2],
    band: [f32; 2],
}

impl Ring {
    fn tune(&mut self, [hz, wide, strong]: Peak) {
        let g = (PI * (hz / RATE as f32).clamp(0.0005, 0.48)).tan();
        self.k = (wide / hz.max(1.0)).max(0.01);
        self.a = 1.0 / (1.0 + g * (g + self.k));
        self.b = g;
        self.strong = strong;
    }

    fn step(&mut self, mut x: f32) -> f32 {
        for (low, band) in self.low.iter_mut().zip(&mut self.band) {
            let v = self.a * (*band + self.b * (x - *low));
            let w = *low + self.b * v;
            *band = 2.0 * v - *band;
            *low = 2.0 * w - *low;
            x = v * self.k;
        }
        x * self.strong
    }
}

/// Where the source begins to fall by 6 dB an octave (Hz). The mouths are
/// measured against this same slope.
const SLOPE: f32 = 300.0;

/// A train of pulses with every overtone below the limit at one strength.
struct Pulses {
    at: f32,
    step: f32,
    many: f32,
    strong: f32,
    odd: bool,
}

impl Pulses {
    fn new() -> Self {
        Self {
            at: 1.0,
            step: 0.0,
            many: 3.0,
            strong: 1.0,
            odd: false,
        }
    }

    fn step(&mut self, hz: f32, grain: &Grain, dice: &mut Dice) -> f32 {
        self.at += self.step;
        if self.at >= 1.0 {
            self.at = (self.at - 1.0).clamp(0.0, 0.999);
            self.odd = !self.odd;
            let hz = (hz * (1.0 + 0.01 * grain.jitter * dice.near())).clamp(4.0, 9_000.0);
            self.step = hz / RATE as f32;
            self.many = 2.0 * (0.46 / self.step).floor().max(1.0) + 1.0;
            let weak = if self.odd { 0.01 * grain.sub } else { 0.0 };
            self.strong = (1.0 - weak) * (1.0 + 0.01 * grain.shimmer * dice.near());
        }
        let x = PI * (self.at - 0.5);
        let under = x.sin();
        let pulse = if under.abs() < 1e-4 {
            1.0
        } else {
            (self.many * x).sin() / (self.many * under)
        };
        pulse * self.many.sqrt() * self.strong
    }

    /// How open the throat stands just now, 0..1.
    fn open(&self) -> f32 {
        let x = (1.0 - (self.at - 0.5).abs() * 2.5).max(0.0);
        x * x * 3.0
    }
}

/// The syllable's samples, its loudest moment at the top of its loudness
/// line (0 dB there is a mean power of one).
pub(super) fn sing(say: &Syllable, dice: &mut Dice) -> Vec<f32> {
    let rate = RATE as f32;
    let n = (say.long * rate).max(48.0) as usize;
    let grain = &say.grain;
    let mut out = Vec::with_capacity(n);
    let (mut pitch, mut breath) = (Reader::new(&say.pitch), Reader::new(&say.breath));
    let (mut first, mut second) = (Pulses::new(), Pulses::new());
    let mut rings = [Ring::default(); PEAKS];
    let (mut tone_low, mut air_low) = (Slow::default(), Slow::default());
    let mut breath_low = Slow::default();
    let (mut drift, mut frayed) = (Slow::default(), [Slow::default(); 2]);
    let mut turn = dice.even().abs();
    let mut mouth_at = 0;
    let mut whistle = 0.0f32;
    let (mut hz, mut air) = (100.0, 0.0);
    for i in 0..n {
        let x = i as f32 / n as f32;
        let wander = drift.step(dice.even(), 3.0);
        if i % 24 == 0 {
            air = breath.read(x).clamp(0.0, 1.0);
            hz = pitch.read(x) * (1.0 + wander * 0.6);
            if grain.tremble.0 > 0.0 {
                turn = (turn + 24.0 * grain.tremble.0 / rate * (1.0 + 2.0 * wander)).fract();
                hz *= 1.0 + 0.01 * grain.tremble.1 * grain.shaken(x) * (TAU * turn).sin();
            }
            tune(&mut rings, &say.mouth, &mut mouth_at, x);
        }
        // Breath has nothing below the voice it comes with.
        let noise = dice.even() * 1.73;
        let noise = noise - breath_low.step(noise, hz.clamp(60.0, 700.0));
        if say.mouth.is_empty() {
            whistle = (whistle + hz / rate).fract();
            let over = |many: f32, by: f32| {
                if hz * many < 0.45 * rate {
                    0.014 * by
                } else {
                    0.0
                }
            };
            let (a, b) = (over(2.0, grain.over.0), over(3.0, grain.over.1));
            let wave = (TAU * whistle).sin() * 1.41
                + a * (2.0 * TAU * whistle).sin()
                + b * (3.0 * TAU * whistle).sin();
            out.push(wave * (1.0 - air).sqrt() + noise * air.sqrt() * 0.5);
            continue;
        }
        let mut tone = first.step(hz, grain, dice);
        if grain.second.1 > 0.0 {
            tone += 0.01 * grain.second.1 * second.step(hz * 0.01 * grain.second.0, grain, dice);
        }
        let puff = 0.01 * grain.puff;
        let noise = noise * (1.0 - puff + puff * first.open());
        let mut source = tone * (1.0 - air).sqrt() + noise * air.sqrt();
        if grain.fray > 0.0 {
            // Below the seam the source as it is, above it breath alone.
            let low = frayed[0].step(source, grain.fray);
            let low = frayed[1].step(low, grain.fray);
            let hiss = noise - air_low.step(noise, grain.fray);
            source = low + hiss;
        }
        let bent = tone_low.step(source, SLOPE);
        out.push(rings.iter_mut().map(|ring| ring.step(bent)).sum());
    }
    level(&mut out, say, dice);
    out
}

/// Sets the rings to where the mouth stands at a share of the syllable.
fn tune(rings: &mut [Ring; PEAKS], mouth: &[(f32, [Peak; PEAKS])], at: &mut usize, x: f32) {
    while *at + 1 < mouth.len() && mouth[*at + 1].0 <= x {
        *at += 1;
    }
    let Some((a, from)) = mouth.get(*at) else {
        return;
    };
    let (t, to) = match mouth.get(*at + 1) {
        Some((b, to)) if x > *a => ((x - a) / (b - a), to),
        _ => (0.0, from),
    };
    for (k, ring) in rings.iter_mut().enumerate() {
        let mix = |j: usize| from[k][j] + (to[k][j] - from[k][j]) * t;
        ring.tune([mix(0), mix(1), mix(2)]);
    }
}

/// Gives the samples the loudness that is asked for, whatever the pitch and
/// the mouth made of it, and then the tremble and the flutter.
fn level(out: &mut [f32], say: &Syllable, dice: &mut Dice) {
    let rate = RATE as f32;
    let n = out.len();
    let lowest = say.pitch.iter().map(|p| p.1).fold(1_000.0, f32::min);
    // As long as the ear of the measurement, and longer than a pulse.
    let memory = (-1.0 / (rate * (1.6 / lowest.max(8.0)).max(0.012))).exp();
    let mut power: Vec<f32> = Vec::with_capacity(n);
    let (mut sum, mut seen) = (0.0f32, 0.0f32);
    for s in out.iter() {
        sum = sum * memory + s * s;
        seen = seen * memory + 1.0;
        power.push(sum / seen);
    }
    (sum, seen) = (0.0, 0.0);
    for p in power.iter_mut().rev() {
        sum = sum * memory + *p;
        seen = seen * memory + 1.0;
        *p = sum / seen;
    }
    let mut loud = Reader::new(&say.loud);
    let (speed, deep) = say.grain.rough;
    let (beat, _, swell) = say.grain.tremble;
    let mut flutter = [Slow::default(); 2];
    let mut turn = dice.even().abs();
    let (soft_in, soft_out) = (
        rate * 0.003,
        (n as f32 * 0.12).clamp(rate * 0.008, rate * 0.06),
    );
    for (i, s) in out.iter_mut().enumerate() {
        let x = i as f32 / n as f32;
        let mut gain = (loud.read(x) * 0.115_129).exp() / (power[i] + 1e-12).sqrt();
        if deep > 0.0 {
            let a = flutter[0].step(dice.even(), speed * 1.6);
            let b = flutter[1].step(a, speed * 1.6);
            let wave = (b - 0.5 * a) * (rate / (speed * 10.0)).sqrt() * 1.6;
            gain *= (1.0 + 0.01 * deep * wave).clamp(0.03, 2.5);
        }
        if beat > 0.0 {
            turn = (turn + beat / rate).fract();
            gain *= 1.0 + 0.01 * swell * say.grain.shaken(x) * (TAU * turn).sin();
        }
        let edge = (i as f32 / soft_in).min((n - 1 - i) as f32 / soft_out);
        if edge < 1.0 {
            gain *= 0.5 - 0.5 * (PI * edge).cos();
        }
        *s *= gain;
    }
}
