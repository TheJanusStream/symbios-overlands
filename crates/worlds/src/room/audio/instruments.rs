//! What people play and work with. Each is one instrument, written at a
//! reference pitch a note retunes it from; [`super::people`] writes what is
//! played on it.

use bevy_symbios_audio::{
    AdsrCurve::{Exponential, Linear},
    AudioPatch, LfoShape, NodeId,
};

use super::kit::{Air, Graph, by, hz, semitones};
use super::nature::{Partial, struck};

/// A bowed string at A4: a saw through a wooden box, the bow's hiss, and a
/// vibrato that comes late.
pub(super) const FIDDLE: i32 = 69;
pub(super) fn fiddle(air: Air) -> AudioPatch {
    let f = hz(FIDDLE as f32);
    let mut g = Graph::new(11);
    let gate = g.gate();
    let env = g.env(gate, [0.055, 0.18, 0.8, 0.13], Exponential);
    let late = g.env(gate, [0.55, 0.01, 1.0, 0.1], Linear);
    let shake = g.lfo(5.6, LfoShape::Sine, 1.0, 0.0);
    let shake = g.shaped(shake, late);
    let string = g.saw(f, vec![by(shake, f * 0.0055)]);
    let noise = g.white();
    let noise = g.band(noise, 2_600.0, 0.9, vec![]);
    let bite = g.hit(0.004, 0.06);
    let noise = g.level(noise, 0.02, vec![by(bite, 0.1)]);
    let x = g.mix(&[(string, 1.0), (noise, 1.0)], 1.0);
    let a = g.band(x, 290.0, 1.6, vec![]);
    let b = g.band(x, 520.0, 2.0, vec![]);
    let c = g.band(x, 1_150.0, 1.8, vec![]);
    let d = g.band(x, 2_500.0, 1.5, vec![]);
    let x = g.mix(&[(a, 0.8), (b, 0.8), (c, 0.55), (d, 0.42), (x, 0.08)], 0.6);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A clay flute at C5: nearly a sine, breath round it, scooped a little from
/// below.
pub(super) const FLUTE: i32 = 72;
pub(super) fn flute(air: Air) -> AudioPatch {
    let f = hz(FLUTE as f32);
    let mut g = Graph::new(12);
    let gate = g.gate();
    let env = g.env(gate, [0.06, 0.12, 0.85, 0.14], Exponential);
    let late = g.env(gate, [0.6, 0.01, 1.0, 0.1], Linear);
    let shake = g.lfo(4.8, LfoShape::Sine, 1.0, 0.0);
    let shake = g.shaped(shake, late);
    let scoop = g.hit(0.001, 0.11);
    let bends = |k: f32| vec![by(shake, f * k * 0.007), by(scoop, -f * k * 0.045)];
    let a = g.sine(f, bends(1.0));
    let b = g.sine(f * 2.0, bends(2.0));
    let c = g.sine(f * 3.0, bends(3.0));
    let breath = g.white();
    let breath = g.band(breath, 1_250.0, 1.1, vec![]);
    let puff = g.hit(0.012, 0.1);
    let breath = g.level(breath, 0.05, vec![by(puff, 0.16)]);
    let x = g.mix(&[(a, 0.75), (b, 0.09), (c, 0.05), (breath, 1.0)], 0.6);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// Four throats on "oh" at A3, each a few cents off and with a vibrato of
/// its own.
pub(super) const CHOIR: i32 = 57;
pub(super) fn choir(air: Air) -> AudioPatch {
    let f = hz(CHOIR as f32);
    let mut g = Graph::new(13);
    let gate = g.gate();
    let env = g.env(gate, [0.32, 0.3, 0.85, 0.7], Exponential);
    let mut parts = Vec::new();
    for (cents, rate) in [(-9.0, 4.6), (-2.0, 5.3), (5.0, 4.9), (11.0, 5.7)] {
        let shake = g.lfo(rate, LfoShape::Sine, 1.0, 0.0);
        let throat = g.saw(f * semitones(cents / 100.0), vec![by(shake, f * 0.007)]);
        parts.push((throat, 0.25));
    }
    let breath = g.white();
    parts.push((breath, 0.04));
    let x = g.mix(&parts, 1.0);
    let a = g.band(x, 460.0, 3.5, vec![]);
    let b = g.band(x, 820.0, 5.0, vec![]);
    let c = g.band(x, 2_500.0, 6.0, vec![]);
    let d = g.low(x, 260.0, 0.7, vec![]);
    let x = g.mix(&[(a, 1.0), (b, 0.7), (c, 0.12), (d, 0.35)], 0.9);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A shell horn at F sharp 3: it speaks slowly and opens as it swells.
pub(super) const CONCH: i32 = 54;
pub(super) fn conch(air: Air) -> AudioPatch {
    let f = hz(CONCH as f32);
    let mut g = Graph::new(14);
    let gate = g.gate();
    let env = g.env(gate, [0.45, 0.4, 0.85, 0.5], Linear);
    let scoop = g.hit(0.001, 0.35);
    let horn = g.saw(f, vec![by(scoop, -f * 0.07)]);
    let breath = g.white();
    let breath = g.band(breath, 700.0, 0.8, vec![]);
    let x = g.mix(&[(horn, 1.0), (breath, 0.1)], 1.0);
    let x = g.low(x, 260.0, 1.1, vec![by(env, 640.0)]);
    let x = g.level(x, 0.0, vec![by(env, 0.5)]);
    let x = g.set_in(x, air);
    g.done(x)
}

/// An upright piano nobody tunes, at C4: two strings a note, five partials
/// and a felt knock.
pub(super) const PIANO: i32 = 60;
pub(super) fn piano(air: Air) -> AudioPatch {
    let f = hz(PIANO as f32);
    let mut g = Graph::new(15);
    let gate = g.gate();
    let damper = g.env(gate, [0.001, 0.01, 1.0, 0.12], Exponential);
    let long = g.hit(0.002, 2.3);
    let middle = g.hit(0.0015, 1.1);
    let short = g.hit(0.001, 0.4);
    let mut strings = Vec::new();
    for (ratio, loud, cents) in [(1.0, 0.55, 0.0), (1.0, 0.45, 9.0), (2.003, 0.5, 2.0)] {
        let string = g.sine(f * ratio * semitones(cents / 100.0), vec![]);
        strings.push((string, loud));
    }
    let low = g.mix(&strings, 1.0);
    let low = g.struck(low, long, 1.0);
    let a = g.sine(f * 2.99, vec![]);
    let b = g.sine(f * 4.02, vec![]);
    let high = g.mix(&[(a, 0.32), (b, 0.24)], 1.0);
    let high = g.struck(high, middle, 1.0);
    let a = g.sine(f * 5.06, vec![]);
    let b = g.sine(f * 7.15, vec![]);
    let felt = g.white();
    let felt = g.low(felt, 1_500.0, 0.7, vec![]);
    let top = g.mix(&[(a, 0.16), (b, 0.08), (felt, 0.05)], 1.0);
    let top = g.struck(top, short, 1.0);
    let x = g.mix(&[(low, 1.0), (high, 1.0), (top, 1.0)], 0.4);
    let x = g.shaped(x, damper);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A lute's gut string at C4: plucked, dark, and soon gone.
pub(super) const LUTE: i32 = 60;
pub(super) fn lute(air: Air) -> AudioPatch {
    const STRING: &[Partial] = &[
        (1.0, 1.0, 1.3),
        (2.0, 0.62, 0.9),
        (3.0, 0.4, 0.55),
        (4.0, 0.2, 0.35),
        (5.01, 0.12, 0.22),
        (6.02, 0.07, 0.15),
    ];
    struck(hz(LUTE as f32), STRING, Some((0.22, 1_300.0)), air)
}

/// A koto's silk string at D4: brighter than the lute's, and it rings.
pub(super) const KOTO: i32 = 62;
pub(super) fn koto(air: Air) -> AudioPatch {
    const STRING: &[Partial] = &[
        (1.0, 1.0, 2.2),
        (2.0, 0.55, 1.4),
        (3.0, 0.5, 0.9),
        (4.01, 0.28, 0.6),
        (5.02, 0.2, 0.4),
        (6.03, 0.12, 0.28),
        (8.06, 0.07, 0.16),
    ];
    struck(hz(KOTO as f32), STRING, Some((0.3, 2_600.0)), air)
}

/// A steel pan at C5: a struck bowl whose octave speaks a moment after it.
pub(super) const PAN: i32 = 72;
pub(super) fn pan(air: Air) -> AudioPatch {
    let f = hz(PAN as f32);
    let mut g = Graph::new(18);
    let mut parts = Vec::new();
    for (ratio, loud, up, down) in [
        (1.0, 1.0, 0.004, 0.75),
        (2.002, 0.7, 0.03, 0.5),
        (3.01, 0.16, 0.004, 0.2),
        (4.03, 0.12, 0.004, 0.13),
    ] {
        let tone = g.sine(f * ratio, vec![]);
        let env = g.hit(up, down);
        parts.push((g.struck(tone, env, loud), 1.0));
    }
    let stick = g.white();
    let stick = g.band(stick, 1_800.0, 1.2, vec![]);
    let env = g.hit(0.0008, 0.018);
    parts.push((g.struck(stick, env, 0.25), 1.0));
    let x = g.mix(&parts, 0.35);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A squeezebox at A4: two reeds a few cents apart, and the arm that shakes
/// them.
pub(super) const SQUEEZEBOX: i32 = 69;
pub(super) fn squeezebox(air: Air) -> AudioPatch {
    let f = hz(SQUEEZEBOX as f32);
    let mut g = Graph::new(19);
    let gate = g.gate();
    let env = g.env(gate, [0.022, 0.08, 0.8, 0.045], Exponential);
    let arm = g.lfo(5.2, LfoShape::Sine, 0.07, 0.93);
    let a = g.saw(f * semitones(-0.05), vec![]);
    let b = g.saw(f * semitones(0.06), vec![]);
    let x = g.mix(&[(a, 0.5), (b, 0.5)], 1.0);
    let c = g.band(x, 780.0, 1.2, vec![]);
    let d = g.band(x, 1_900.0, 1.4, vec![]);
    let e = g.low(x, 520.0, 0.7, vec![]);
    let x = g.mix(&[(c, 0.8), (d, 0.45), (e, 0.4)], 0.55);
    let x = g.shaped(x, arm);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A big skin drum: `f` its note, `secs` how long it booms, `slap` the hand.
pub(super) fn drum(f: f32, secs: f32, slap: f32, air: Air) -> AudioPatch {
    let mut g = Graph::new(17);
    let drop = g.hit(0.0005, 0.09);
    let a = g.sine(f, vec![by(drop, f * 0.55)]);
    let b = g.sine(f * 1.59, vec![by(drop, f * 0.5)]);
    let long = g.hit(0.002, secs);
    let short = g.hit(0.0015, secs * 0.4);
    let a = g.struck(a, long, 1.0);
    let b = g.struck(b, short, 0.45);
    let hand = g.white();
    let hand = g.low(hand, 1_100.0, 0.7, vec![]);
    let env = g.hit(0.001, 0.05);
    let hand = g.struck(hand, env, slap);
    let x = g.mix(&[(a, 0.55), (b, 0.55), (hand, 1.0)], 0.6);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A church bell: hum, prime, minor third, fifth, nominal and three above.
pub(super) const BELL: &[Partial] = &[
    (0.5, 0.55, 7.0),
    (1.0, 0.8, 5.0),
    (1.19, 0.55, 3.6),
    (1.5, 0.25, 2.6),
    (2.0, 0.7, 2.6),
    (2.52, 0.2, 1.4),
    (3.01, 0.28, 1.0),
    (4.1, 0.16, 0.6),
];
/// A temple's bell, struck with a beam: nearly all of it is its hum.
pub(super) const TEMPLE_BELL: &[Partial] = &[
    (1.0, 1.0, 8.0),
    (1.006, 0.6, 7.0),
    (2.42, 0.35, 3.2),
    (3.9, 0.12, 1.4),
];
pub(super) const SMALL_BELL: &[Partial] = &[(1.0, 1.0, 0.28), (1.52, 0.5, 0.2), (2.43, 0.3, 0.12)];
pub(super) const SHIP_BELL: &[Partial] = &[
    (1.0, 1.0, 1.7),
    (1.98, 0.6, 1.1),
    (2.74, 0.35, 0.6),
    (4.2, 0.18, 0.3),
];
pub(super) const GLASS: &[Partial] = &[(1.0, 1.0, 0.35), (1.58, 0.5, 0.2), (2.36, 0.25, 0.12)];
pub(super) const CHIME: &[Partial] = &[(1.0, 1.0, 1.6), (2.0, 0.22, 0.9), (3.97, 0.1, 0.4)];
pub(super) const ANVIL: &[Partial] = &[
    (1.0, 0.9, 0.5),
    (1.71, 0.7, 0.35),
    (2.66, 0.5, 0.22),
    (3.9, 0.3, 0.12),
];
pub(super) const BAMBOO: &[Partial] = &[(1.0, 1.0, 0.09), (2.3, 0.45, 0.05), (4.4, 0.15, 0.02)];
pub(super) const STONE: &[Partial] = &[(1.0, 1.0, 0.05), (1.83, 0.7, 0.035), (3.1, 0.3, 0.02)];

/// What a wall lets through: nothing of the top, and a little boom at the
/// bottom.
fn behind_a_wall(g: &mut Graph, x: NodeId, cutoff_hz: f32) -> NodeId {
    let x = g.low(x, cutoff_hz, 0.9, vec![]);
    g.low(x, cutoff_hz * 1.5, 0.6, vec![])
}

/// A dance hall's kick, its clap and its hat behind a wall that lets
/// `cutoff_hz` through.
pub(super) fn club_kick(cutoff_hz: f32) -> AudioPatch {
    let mut g = Graph::new(21);
    let drop = g.hit(0.0005, 0.06);
    let drop = g.shaped(drop, drop);
    let x = g.sine(50.0, vec![by(drop, 150.0)]);
    let env = g.hit(0.002, 0.3);
    let x = g.struck(x, env, 0.9);
    let x = behind_a_wall(&mut g, x, cutoff_hz);
    g.done(x)
}

pub(super) fn club_clap(cutoff_hz: f32) -> AudioPatch {
    let mut g = Graph::new(23);
    let x = g.white();
    let x = g.band(x, 1_300.0, 0.9, vec![]);
    let env = g.hit(0.002, 0.16);
    let x = g.struck(x, env, 0.6);
    let x = behind_a_wall(&mut g, x, cutoff_hz);
    g.done(x)
}

pub(super) fn club_hat(cutoff_hz: f32) -> AudioPatch {
    let mut g = Graph::new(22);
    let x = g.white();
    let x = g.high(x, 5_200.0, 0.8);
    let env = g.hit(0.001, 0.05);
    let x = g.struck(x, env, 0.25);
    let x = behind_a_wall(&mut g, x, cutoff_hz);
    g.done(x)
}

/// Its bass at A1.
pub(super) const CLUB_BASS: i32 = 33;
pub(super) fn club_bass(cutoff_hz: f32) -> AudioPatch {
    let f = hz(CLUB_BASS as f32);
    let mut g = Graph::new(24);
    let gate = g.gate();
    let env = g.env(gate, [0.006, 0.2, 0.6, 0.05], Exponential);
    let open = g.hit(0.003, 0.2);
    let a = g.saw(f, vec![]);
    let b = g.sine(f, vec![]);
    let a = g.low(a, 240.0, 1.4, vec![by(open, 700.0)]);
    let x = g.mix(&[(a, 0.5), (b, 0.5)], 0.8);
    let x = g.shaped(x, env);
    let x = behind_a_wall(&mut g, x, cutoff_hz);
    g.done(x)
}

/// Its synth at A3, for the tune: two saws a few cents apart and an octave
/// under them.
pub(super) const CLUB_SYNTH: i32 = 57;
pub(super) fn club_lead(cutoff_hz: f32) -> AudioPatch {
    let f = hz(CLUB_SYNTH as f32);
    let mut g = Graph::new(25);
    let gate = g.gate();
    let env = g.env(gate, [0.004, 0.25, 0.45, 0.1], Exponential);
    let a = g.saw(f * 0.9965, vec![]);
    let b = g.saw(f * 1.0035, vec![]);
    let c = g.triangle(f * 0.5, vec![]);
    let x = g.mix(&[(a, 0.4), (b, 0.4), (c, 0.3)], 0.5);
    let open = g.hit(0.004, 0.35);
    let x = g.low(x, 900.0, 1.2, vec![by(open, 2_200.0)]);
    let x = g.shaped(x, env);
    let x = behind_a_wall(&mut g, x, cutoff_hz);
    g.done(x)
}

/// The same synth as a whole triad, so that one note is one chord: `third`
/// is 3 semitones for a minor one and 4 for a major.
pub(super) fn club_chord(cutoff_hz: f32, third: i32) -> AudioPatch {
    let f = hz(CLUB_SYNTH as f32);
    let mut g = Graph::new(26);
    let gate = g.gate();
    let env = g.env(gate, [0.03, 0.5, 0.35, 0.25], Exponential);
    let mut parts = Vec::new();
    for (step, detune, loud) in [
        (0, 0.9965, 0.26),
        (third, 1.0035, 0.26),
        (7, 0.998, 0.26),
        (12, 1.002, 0.12),
    ] {
        parts.push((g.saw(f * semitones(step as f32) * detune, vec![]), loud));
    }
    let x = g.mix(&parts, 0.6);
    let open = g.hit(0.004, 0.35);
    let x = g.low(x, 900.0, 1.1, vec![by(open, 1_900.0)]);
    let x = g.shaped(x, env);
    let x = behind_a_wall(&mut g, x, cutoff_hz);
    g.done(x)
}

/// A room full of talk: `throats` whose pitch and mouths wander, and no word
/// in it.
pub(super) fn talk(seed: u32, throats: usize, air: Air) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [1.6, 0.1, 1.0, 1.8], Linear);
    let mut parts = Vec::new();
    for (k, f) in [112.0, 196.0, 134.0, 221.0, 98.0, 172.0]
        .into_iter()
        .take(throats)
        .enumerate()
    {
        let k = k as f32;
        let glide = g.wander(3.1 + 0.43 * k, 5.0);
        let voice = g.saw(f, vec![by(glide, f * 0.16)]);
        let mouth = g.wander(4.1 + 0.37 * k, 7.0);
        // Who speaks now: slower dice, which shut each throat about half the
        // time.
        let turn = g.wander(0.23 + 0.05 * k, 1.2);
        let a = g.band(voice, 520.0, 3.0, vec![by(mouth, 230.0)]);
        let b = g.band(voice, 1_450.0, 4.0, vec![by(mouth, -520.0)]);
        let x = g.mix(&[(a, 1.0), (b, 0.5)], 1.0);
        let x = g.level(x, 0.3, vec![by(mouth, 0.45)]);
        let x = g.level(x, 0.35, vec![by(turn, 0.6)]);
        parts.push((x, 0.5));
    }
    let x = g.mix(&parts, 0.6);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A neon tube's hum, with a bad contact in it.
pub(super) fn neon(seed: u32) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [0.8, 0.1, 1.0, 0.8], Linear);
    let s = g.saw(100.0, vec![]);
    let a = g.band(s, 1_300.0, 1.5, vec![]);
    let b = g.low(s, 220.0, 0.8, vec![]);
    let contact = g.wander(5.0, 30.0);
    let a = g.level(a, 0.55, vec![by(contact, 0.4)]);
    let x = g.mix(&[(a, 0.7), (b, 0.35)], 0.6);
    let x = g.shaped(x, env);
    g.done(x)
}

/// Something heavy on rails: far, near, far.
pub(super) fn train(seed: u32, rise: f32, fall: f32, air: Air) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [rise, 0.4, 0.9, fall], Exponential);
    let near = g.shaped(env, env);
    let noise = g.pink();
    let a = g.band(noise, 240.0, 0.8, vec![by(near, 620.0)]);
    let s = g.saw(74.0, vec![by(env, 16.0)]);
    let s = g.low(s, 300.0, 0.8, vec![]);
    let x = g.mix(&[(a, 1.1), (s, 0.25)], 0.8);
    let x = g.shaped(x, near);
    let x = g.set_in(x, air);
    g.done(x)
}

/// Something dragged over something: a broom on gravel, a stone on maize.
/// `band_hz` is the middle of it.
pub(super) fn scrape(seed: u32, band_hz: f32, air: Air) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [0.12, 0.1, 0.6, 0.18], Linear);
    let noise = g.white();
    let rough = g.wander(38.0, 50.0);
    let a = g.band(noise, band_hz, 1.1, vec![by(env, band_hz * 0.35)]);
    let b = g.band(noise, band_hz * 0.42, 1.2, vec![]);
    let x = g.mix(&[(a, 0.7), (b, 0.5)], 0.6);
    let x = g.level(x, 0.65, vec![by(rough, 0.4)]);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A mouthful of air through loose lips: a horse.
pub(super) fn snort(air: Air) -> AudioPatch {
    let mut g = Graph::new(40);
    let gate = g.gate();
    let env = g.env(gate, [0.05, 0.12, 0.6, 0.25], Exponential);
    let noise = g.white();
    let a = g.band(noise, 620.0, 1.0, vec![]);
    let b = g.band(noise, 1_700.0, 1.5, vec![]);
    let x = g.mix(&[(a, 1.0), (b, 0.4)], 0.8);
    let lips = g.lfo(23.0, LfoShape::Sine, 0.45, 0.55);
    let x = g.shaped(x, lips);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}
