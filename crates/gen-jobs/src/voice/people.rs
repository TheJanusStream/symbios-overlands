//! People: a talk across a square whose words nobody catches. Syllables made
//! up as they come, between the places where real vowels lie (Peterson and
//! Barney's measurements), on a melody that falls in a statement and rises in
//! a question.

use super::score::finish;
use super::throat::{Dice, PEAKS, Peak, SMOOTH, Syllable, sing};
use super::{LINES, SPEAKERS};

/// Somebody's voice.
struct Speaker {
    /// The pitch the melody moves about (Hz).
    pitch: f32,
    /// The mouth against a man's.
    mouth: f32,
    /// Seconds to an unstressed syllable.
    pace: f32,
    /// How lively the melody is.
    lively: f32,
    /// The share of breath.
    breath: f32,
    /// How uneven the pulses are (percent): an old voice more.
    jitter: f32,
}

const fn speaker(
    pitch: f32,
    mouth: f32,
    pace: f32,
    lively: f32,
    breath: f32,
    jitter: f32,
) -> Speaker {
    Speaker {
        pitch,
        mouth,
        pace,
        lively,
        breath,
        jitter,
    }
}

/// From the deepest man to the youngest, a sixth of an octave or so apart.
static VOICES: [Speaker; SPEAKERS as usize] = [
    speaker(84.0, 0.95, 0.185, 0.8, 0.04, 0.6),
    speaker(98.0, 1.00, 0.165, 1.0, 0.03, 0.5),
    speaker(115.0, 0.98, 0.205, 0.9, 0.10, 1.6),
    speaker(134.0, 1.04, 0.155, 1.2, 0.05, 0.5),
    speaker(157.0, 1.11, 0.175, 0.9, 0.09, 0.6),
    speaker(184.0, 1.15, 0.160, 1.1, 0.06, 0.4),
    speaker(213.0, 1.17, 0.180, 1.2, 0.10, 0.8),
    speaker(248.0, 1.26, 0.150, 1.3, 0.06, 0.4),
];

/// The vowels of a man's mouth: three resonances (Hz), and how strong each
/// is heard (dB).
static VOWELS: [[i16; 6]; 11] = [
    [270, 2290, 3010, -4, -24, -28],
    [390, 1990, 2550, -3, -23, -27],
    [530, 1840, 2480, -2, -17, -24],
    [660, 1720, 2410, -1, -12, -22],
    [730, 1090, 2440, -1, -5, -28],
    [570, 840, 2410, 0, -7, -34],
    [440, 1020, 2240, -1, -12, -34],
    [300, 870, 2240, -3, -19, -43],
    [640, 1190, 2390, -1, -10, -27],
    [490, 1350, 1690, -5, -15, -20],
    [500, 1500, 2500, -2, -14, -26],
];

/// The colourless vowel most unstressed syllables come down to.
const SCHWA: usize = 10;

/// What stands before a vowel.
#[derive(Clone, Copy, PartialEq)]
enum Onset {
    None,
    /// A gap and a small burst.
    Stop,
    /// A hiss: where it lies (Hz).
    Hiss(f32),
    /// Breath through the coming vowel.
    Breath,
    /// The mouth shut, the nose open.
    Hum,
    /// A glide from another vowel.
    Glide(usize),
}

/// One syllable of a sentence.
struct Beat {
    onset: Onset,
    vowel: usize,
    /// Where a vowel of two sounds goes.
    to: usize,
    /// Closed by a hum.
    hum: bool,
    stress: bool,
    /// How long it is quiet after it (s): a comma.
    rest: f32,
}

/// How a phrase ends.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Falls,
    Rises,
}

/// Takes down the lines of a sentence, in seconds first.
struct Writer<'a> {
    voice: &'a Speaker,
    now: f32,
    pitch: Vec<(f32, f32)>,
    loud: Vec<(f32, f32)>,
    breath: Vec<(f32, f32)>,
    mouth: Vec<(f32, [Peak; PEAKS])>,
}

impl Writer<'_> {
    fn vowel(&self, k: usize, open: f32) -> [Peak; PEAKS] {
        let v = VOWELS[k].map(f32::from);
        let mid = VOWELS[SCHWA].map(f32::from);
        let wide = self.voice.mouth;
        let mut peaks = [[0.0; 3]; PEAKS];
        for j in 0..3 {
            // A lazy mouth stays nearer its middle.
            let hz = (mid[j] + (v[j] - mid[j]) * open) * wide;
            let strong = mid[j + 3] + (v[j + 3] - mid[j + 3]) * open;
            peaks[j] = [hz, 110.0 + 0.055 * hz, heard(strong, hz)];
        }
        peaks[3] = [3_550.0 * wide, 1_100.0, heard(-30.0, 3_550.0)];
        // What the chest gives under the first resonance.
        let low = (self.voice.pitch * 1.4).clamp(130.0, 290.0);
        peaks[4] = [low, low * 1.1, heard(-1.0, low)];
        peaks
    }

    fn hum(&self, back: bool) -> [Peak; PEAKS] {
        let wide = self.voice.mouth;
        let second = if back { 1_050.0 } else { 1_500.0 };
        [
            [265.0 * wide, 120.0, 1.0],
            [second * wide, 250.0, heard(-26.0, second)],
            [2_300.0 * wide, 400.0, heard(-32.0, 2_300.0)],
            [3_550.0 * wide, 700.0, heard(-44.0, 3_550.0)],
            [200.0, 180.0, heard(-6.0, 200.0)],
        ]
    }

    /// A hiss at a place, over the mouth that comes after it.
    fn hiss(&self, hz: f32, next: [Peak; PEAKS]) -> [Peak; PEAKS] {
        let mut peaks = next;
        for peak in &mut peaks {
            peak[2] *= 0.06;
        }
        peaks[3] = [hz * self.voice.mouth.sqrt(), hz * 0.45, heard(0.0, hz)];
        peaks
    }

    fn sound(&mut self, after: f32, loud: f32, breath: f32, mouth: [Peak; PEAKS]) {
        self.now += after;
        self.loud.push((self.now, loud));
        self.breath.push((self.now, breath));
        self.mouth.push((self.now, mouth));
    }

    fn onset(&mut self, beat: &Beat, next: [Peak; PEAKS], dice: &mut Dice) {
        let airy = self.voice.breath;
        match beat.onset {
            Onset::None => self.sound(0.018, -14.0, airy, next),
            Onset::Stop => {
                let shut = dice.between(0.035, 0.065);
                self.sound(0.012, -34.0, 0.5, next);
                self.sound(shut, -36.0, 0.8, next);
                let place = [1_600.0, 2_600.0, 4_000.0][dice.next() as usize % 3];
                let burst = self.hiss(place, next);
                self.sound(0.004, -17.0, 0.95, burst);
                self.sound(0.014, -15.0, 0.6, next);
            }
            Onset::Hiss(hz) => {
                let long = dice.between(0.05, 0.085);
                let mouth = self.hiss(hz, next);
                self.sound(0.025, -24.0, 0.97, mouth);
                self.sound(long, -21.0, 0.97, mouth);
                self.sound(0.018, -15.0, 0.3, next);
            }
            Onset::Breath => {
                self.sound(0.02, -20.0, 0.9, next);
                self.sound(0.045, -14.0, 0.7, next);
            }
            Onset::Hum => {
                let mouth = self.hum(dice.even() > 0.0);
                self.sound(0.022, -9.0, airy * 0.5, mouth);
                self.sound(dice.between(0.035, 0.06), -8.0, airy * 0.5, mouth);
            }
            Onset::Glide(from) => {
                let mouth = self.vowel(from, 1.0);
                self.sound(0.025, -9.0, airy, mouth);
                self.sound(0.03, -7.0, airy, mouth);
            }
        }
    }

    /// One phrase: its melody leans down all the way, rises on what is
    /// stressed, and at its end says whether it asks.
    fn phrase(&mut self, beats: &[Beat], end: End, dice: &mut Dice) {
        let base = self.voice.pitch;
        let lively = self.voice.lively;
        let airy = self.voice.breath;
        let many = beats.len().max(1) as f32;
        for (i, beat) in beats.iter().enumerate() {
            let last = i + 1 == beats.len();
            let along = i as f32 / many;
            let open = if beat.stress { 1.0 } else { 0.55 };
            let (from, to) = (self.vowel(beat.vowel, open), self.vowel(beat.to, open));
            self.onset(beat, from, dice);
            let mut long = self.voice.pace * dice.between(0.85, 1.15) * 0.62;
            if beat.stress {
                long *= 1.45;
            }
            if last {
                long *= 1.7;
            }
            let top = if beat.stress { 0.0 } else { -6.5 } - 4.0 * along + 1.5 * dice.near();
            let lean = 1.12 - 0.24 * along;
            let lift = if beat.stress { 0.20 * lively } else { 0.02 };
            let hz = base * (lean + lift * (1.0 - 0.4 * along) + 0.03 * lively * dice.near());
            self.pitch.push((self.now, hz * 0.96));
            self.sound(long * 0.3, top, airy, from);
            self.pitch.push((self.now, hz));
            self.sound(long * 0.4, top - 1.0, airy, to);
            if last {
                let (bend, tail) = match end {
                    End::Falls => (0.86, 0.72),
                    End::Rises => (1.0, 1.0 + 0.42 * lively),
                };
                self.pitch.push((self.now, hz * bend));
                self.pitch.push((self.now + long * 0.45, base * tail));
            }
            if beat.hum {
                let mouth = self.hum(dice.even() > 0.0);
                self.sound(0.03, top - 8.0, airy * 0.5, mouth);
                self.sound(0.05, top - 10.0, airy * 0.5, mouth);
            }
            let fade = if last { -14.0 } else { -7.0 };
            self.sound(long * 0.3, top + fade, airy * 1.5, to);
            if beat.rest > 0.0 || last {
                self.sound(0.05, -38.0, 0.6, to);
                self.sound(beat.rest, -42.0, 0.6, to);
            }
        }
    }

    fn say(mut self, dice: &mut Dice) -> Vec<f32> {
        let long = self.now.max(0.1);
        for line in [&mut self.pitch, &mut self.loud, &mut self.breath] {
            for point in line.iter_mut() {
                point.0 /= long;
            }
        }
        for point in &mut self.mouth {
            point.0 /= long;
        }
        let mut grain = SMOOTH;
        grain.jitter = self.voice.jitter;
        grain.shimmer = 4.0 + 4.0 * self.voice.jitter;
        grain.fray = 4_200.0;
        let syllable = Syllable {
            long,
            pitch: self.pitch,
            loud: self.loud,
            breath: self.breath,
            mouth: self.mouth,
            grain,
        };
        let mut out = sing(&syllable, dice);
        finish(&mut out);
        out
    }
}

/// How strong a resonance has to be to be heard at so many dB: the source
/// falls by 6 dB an octave from 300 Hz, and this takes it back.
fn heard(db: f32, hz: f32) -> f32 {
    (db * 0.115_129).exp() * (1.0 + (hz / 300.0) * (hz / 300.0)).sqrt()
}

fn writer(speaker: u8) -> Option<Writer<'static>> {
    Some(Writer {
        voice: VOICES.get(usize::from(speaker))?,
        now: 0.0,
        pitch: Vec::new(),
        loud: vec![(0.0, -40.0)],
        breath: vec![(0.0, 0.5)],
        mouth: Vec::new(),
    })
}

/// A syllable as chance has it; two of a kind seldom follow each other.
fn beat(stress: bool, before: Onset, dice: &mut Dice) -> Beat {
    let mut onset = before;
    while onset == before {
        onset = match dice.next() % 12 {
            0..=3 => Onset::Stop,
            4 => Onset::Hiss(5_600.0),
            5 => Onset::Hiss(3_000.0),
            6 => Onset::Breath,
            7 | 8 => Onset::Hum,
            9 => Onset::Glide(7),
            10 => Onset::Glide(0),
            _ => Onset::None,
        };
    }
    let vowel = if stress || dice.next().is_multiple_of(3) {
        dice.next() as usize % SCHWA
    } else {
        SCHWA
    };
    let two = stress && dice.next().is_multiple_of(3);
    Beat {
        onset,
        vowel,
        to: if two {
            [0, 7][dice.next() as usize % 2]
        } else {
            vowel
        },
        hum: dice.next().is_multiple_of(5),
        stress,
        rest: 0.0,
    }
}

/// How many syllables the phrases of each line have, and how each ends.
static SCRIPT: [&[(u8, End)]; LINES as usize] = [
    &[(6, End::Rises)],
    &[(8, End::Rises)],
    &[(5, End::Falls)],
    &[(2, End::Falls), (4, End::Falls)],
    &[(13, End::Falls)],
    &[(7, End::Rises), (8, End::Falls)],
    &[(5, End::Falls), (9, End::Falls)],
    &[(15, End::Falls)],
    &[(4, End::Rises), (5, End::Rises), (6, End::Falls)],
    &[(10, End::Falls), (4, End::Falls)],
    &[(8, End::Falls), (7, End::Rises)],
    &[(6, End::Rises), (10, End::Falls)],
];

/// One murmured sentence. The line is the same sentence in every mouth.
pub(super) fn murmur(speaker: u8, line: u8) -> Option<Vec<f32>> {
    let phrases = SCRIPT.get(usize::from(line))?;
    let mut writer = writer(speaker)?;
    let mut words = Dice::new(0x51AB + 977 * u32::from(line));
    let mut dice = Dice::new(1 + u32::from(line) * 31 + u32::from(speaker) * 1_009);
    let mut before = Onset::None;
    for (k, &(many, end)) in phrases.iter().enumerate() {
        let mut beats: Vec<Beat> = Vec::new();
        let mut since = words.next() % 2;
        for _ in 0..many {
            // A stress on every second or third syllable, as people do.
            let stress = since > words.next() % 2;
            since = if stress { 0 } else { since + 1 };
            beats.push(beat(stress, before, &mut words));
            before = beats[beats.len() - 1].onset;
        }
        if k + 1 < phrases.len()
            && let Some(last) = beats.last_mut()
        {
            last.rest = words.between(0.14, 0.32);
        }
        writer.phrase(&beats, end, &mut dice);
    }
    Some(writer.say(&mut dice))
}

fn short(speaker: u8, seed: u32, beats: &[Beat], end: End) -> Option<Vec<f32>> {
    let mut writer = writer(speaker)?;
    let mut dice = Dice::new(seed + 131 * u32::from(speaker));
    writer.phrase(beats, end, &mut dice);
    Some(writer.say(&mut dice))
}

fn plain(onset: Onset, vowel: usize, to: usize, stress: bool) -> Beat {
    Beat {
        onset,
        vowel,
        to,
        hum: false,
        stress,
        rest: 0.0,
    }
}

/// A short hello: two syllables, or one drawn out.
pub(super) fn hello(speaker: u8) -> Option<Vec<f32>> {
    let first = plain(Onset::Breath, [2, 8, 3][usize::from(speaker) % 3], 2, false);
    let second = plain(Onset::Glide(9), 5, 7, true);
    let end = if speaker % 3 == 1 {
        End::Rises
    } else {
        End::Falls
    };
    if speaker % 4 == 3 {
        return short(speaker, 77, &[plain(Onset::Breath, 2, 0, true)], end);
    }
    short(speaker, 71, &[first, second], end)
}

/// Startled: one short open sound.
pub(super) fn startled(speaker: u8) -> Option<Vec<f32>> {
    short(speaker, 83, &[plain(Onset::None, 5, 7, true)], End::Falls)
}

/// Pleased: two hums, the second the higher.
pub(super) fn pleased(speaker: u8) -> Option<Vec<f32>> {
    let mut beats = [
        plain(Onset::Hum, 7, 7, false),
        plain(Onset::Breath, 8, 7, true),
    ];
    beats[1].hum = true;
    short(speaker, 89, &beats, End::Rises)
}
