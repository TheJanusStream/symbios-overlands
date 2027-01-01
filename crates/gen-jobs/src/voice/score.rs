//! How a call is written down, and how one take of it is made: numbers read
//! off real calls, a little different every time as an animal's are.

use super::RATE;
use super::throat::{Dice, Grain, Line, PEAKS, Peak, SMOOTH, Syllable, sing};

/// One syllable as it is written in the tables: rows of whole numbers, short
/// enough to lay a row beside its measurement. A line is pairs of numbers,
/// where in the syllable (percent) and the value there.
pub(super) struct Note {
    /// How long it is, how long it is quiet after it (both ms; less than
    /// nought: the next begins that much before its end), and how often it
    /// comes at the least and at the most.
    pub time: [i16; 4],
    /// What changes from one time to the next: the pitch (percent), the
    /// length (percent), the loudness (dB). None: nothing.
    pub fall: &'static [i16],
    /// Hz.
    pub pitch: &'static [i16],
    /// dB under the loudest.
    pub loud: &'static [i16],
    /// Percent of the source that is breath.
    pub breath: &'static [i16],
    /// Four numbers a row: which trait of the grain, and what of it.
    pub grain: &'static [i16],
    /// The mouth's positions: where in the syllable, then up to five
    /// resonances of three numbers each (Hz, width in Hz, dB). None: a
    /// whistle.
    pub mouth: &'static [&'static [i16]],
}

/// The tables' own notation, one row of numbers a line: a call's name and how
/// often the whole of it comes, then its notes.
macro_rules! calls {
    ($($(#[$about:meta])* $name:ident $least:literal $most:literal {
        $(note $ms:literal $rest:literal $low:literal $high:literal;
          $(fall $($fall:literal)*;)?
          pitch $($pitch:literal)*;
          loud $($loud:literal)*;
          breath $($breath:literal)*;
          $(grain [$($grain:tt)*];)?
          $(mouth $([$($mouth:literal)*])+;)?)+
    })+) => {
        $($(#[$about])*
        pub(super) static $name: Call = Call {
            rounds: [$least, $most],
            notes: &[$(Note {
                time: [$ms, $rest, $low, $high],
                fall: &[$($($fall),*)?],
                pitch: &[$($pitch),*],
                loud: &[$($loud),*],
                breath: &[$($breath),*],
                grain: &[$($($grain),*)?],
                mouth: &[$($(&[$($mouth),*]),+)?],
            }),+],
        };)+
    };
}
pub(super) use calls;

/// How unlike the pulses are: in length (tenths of a percent), in strength
/// (percent), and how much weaker every second one is (percent).
pub(super) const RAGGED: i16 = 0;
/// A flutter without a beat: about how fast (Hz), how deep (percent).
pub(super) const ROUGH: i16 = 1;
/// A tremble: how fast (tenths of a Hz), how far the pitch and the loudness
/// go (percent).
pub(super) const TREMBLE: i16 = 2;
/// A second voice: its pitch against the first's, its strength (percent).
pub(super) const SECOND: i16 = 3;
/// Breath alone above this (Hz), and how far it puffs with the pulses
/// (percent).
pub(super) const AIR: i16 = 4;
/// A whistle's octave and twelfth (percent).
pub(super) const OVER: i16 = 5;
/// Where in the syllable the tremble begins (percent); it is whole a fifth
/// of the syllable later.
pub(super) const LATE: i16 = 6;

fn grain(rows: &[i16]) -> Grain {
    let mut grain = SMOOTH;
    for &[what, a, b, c] in rows.as_chunks().0 {
        let [a, b, c] = [a, b, c].map(f32::from);
        match what {
            RAGGED => (grain.jitter, grain.shimmer, grain.sub) = (a * 0.1, b, c),
            ROUGH => grain.rough = (a, b),
            TREMBLE => grain.tremble = (a * 0.1, b, c),
            SECOND => grain.second = (a, b),
            LATE => grain.late = a * 0.01,
            AIR => (grain.fray, grain.puff) = (a, b),
            _ => grain.over = (a, b),
        }
    }
    grain
}

/// A call: its syllables in their order, and how often the whole comes.
pub(super) struct Call {
    pub notes: &'static [Note],
    pub rounds: [i16; 2],
}

/// A call against the animal it was measured on: its pitch, its mouth and
/// its length, each as a factor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Size {
    pub pitch: f32,
    pub mouth: f32,
    pub long: f32,
}

/// The longest a call may be (s).
pub(super) const LONGEST: f32 = 7.8;

fn line(pairs: &[i16], by: impl Fn(f32) -> f32) -> Line {
    let point = |&[at, v]: &[i16; 2]| (f32::from(at) * 0.01, by(f32::from(v)));
    pairs.as_chunks().0.iter().map(point).collect()
}

fn mouth(row: &[i16], wide: f32) -> (f32, [Peak; PEAKS]) {
    let mut peaks = [[1_000.0, 200.0, 0.0]; PEAKS];
    for (peak, p) in peaks.iter_mut().zip(row[1..].as_chunks().0) {
        let [hz, width, db] = p.map(f32::from);
        *peak = [hz * wide, width * wide, (db * 0.115_129).exp()];
    }
    (f32::from(row[0]) * 0.01, peaks)
}

/// A number of times between the two.
fn times(low: i16, high: i16, dice: &mut Dice) -> u32 {
    low.max(0) as u32 + dice.next() % ((high - low).max(0) as u32 + 1)
}

/// One take of a call.
pub(super) fn perform(call: &Call, size: Size, dice: &mut Dice) -> Vec<f32> {
    let pitch = size.pitch * (1.0 + 0.045 * dice.even());
    let long = size.long * (1.0 + 0.12 * dice.even());
    let gape = size.mouth * (1.0 + 0.025 * dice.even());
    let mut out: Vec<f32> = Vec::new();
    let mut quiet = 0.0;
    'all: for _ in 0..times(call.rounds[0], call.rounds[1], dice) {
        for note in call.notes {
            let [ms, rest, least, most] = note.time;
            for turn in 0..times(least, most, dice) {
                let turn = turn as f32;
                let change = |k: usize| f32::from(*note.fall.get(k).unwrap_or(&0)) * turn;
                let long = long * (1.0 + 0.01 * change(1)).max(0.3) * (1.0 + 0.07 * dice.even());
                let long = long * f32::from(ms) * 0.001;
                let gap = (quiet * RATE as f32).max(0.0) as usize;
                let over = (-quiet * RATE as f32).max(0.0) as usize;
                if (out.len() + gap) as f32 / RATE as f32 + long > LONGEST {
                    break 'all;
                }
                out.extend(std::iter::repeat_n(0.0, gap));
                let hz = pitch * (1.0 + 0.01 * change(0)).max(0.3) * (1.0 + 0.02 * dice.near());
                // The line itself bends a little from one time to the next.
                let (bend, tip) = (0.03 * dice.near(), dice.between(0.2, 0.8));
                let mut melody = line(note.pitch, |v| v * hz);
                for point in &mut melody {
                    point.1 *= 1.0 + bend * (1.0 - 3.0 * (point.0 - tip).abs());
                }
                let down = change(2) + dice.near();
                let syllable = Syllable {
                    long,
                    pitch: melody,
                    loud: line(note.loud, |v| v + down),
                    breath: line(note.breath, |v| v * 0.01),
                    mouth: note.mouth.iter().map(|m| mouth(m, gape)).collect(),
                    grain: grain(note.grain),
                };
                let mut sung = sing(&syllable, dice);
                // One that runs into the last begins under its end.
                let over = over.min(out.len()).min(sung.len());
                let from = out.len() - over;
                for (s, new) in out[from..].iter_mut().zip(sung.drain(..over)) {
                    *s += new;
                }
                out.append(&mut sung);
                quiet = f32::from(rest) * 0.001 * size.long * (1.0 + 0.2 * dice.even());
            }
        }
    }
    finish(&mut out);
    out
}

/// Brings a call to one loudness whatever its shape: its loudest sixth of a
/// second decides, single peaks give way softly.
pub(super) fn finish(out: &mut [f32]) {
    let step = RATE as usize / 40;
    let power: Vec<f32> = out
        .chunks(step)
        .map(|part| part.iter().map(|s| s * s).sum::<f32>() / step as f32)
        .collect();
    let loudest = (0..power.len())
        .map(|i| power[i..power.len().min(i + 7)].iter().sum::<f32>() / 7.0)
        .fold(1e-12, f32::max);
    let gain = 0.36 / loudest.sqrt();
    let mut top = 1e-6f32;
    for s in out.iter_mut() {
        *s = (*s * gain).tanh();
        top = top.max(s.abs());
    }
    for s in out.iter_mut() {
        *s *= 0.9 / top;
    }
}
