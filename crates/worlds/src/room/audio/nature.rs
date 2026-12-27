//! What is not people: the voices of air, water, animals and things that
//! move by themselves. Each is one instrument, written at a pitch of its own
//! that a note retunes; [`super::wild`] writes what they say and when.

use bevy_symbios_audio::{
    AdsrCurve::{Exponential, Linear},
    AudioPatch, Connection, LfoShape,
};

use super::kit::{Air, Graph, by};

/// The pitch a [`whistle`] is written at.
pub(super) const WHISTLE_HZ: f32 = 2_000.0;

/// One breath of wind in one band. The band wanders a little, and another
/// seed wanders otherwise. `rise` and `fall` in seconds.
pub(super) fn gust(seed: u32, band_hz: f32, q: f32, rise: f32, fall: f32) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [rise, 0.1, 1.0, fall], Linear);
    let noise = g.pink();
    let drift = g.wander(0.7, 1.0);
    let x = g.band(noise, band_hz, q, vec![by(drift, band_hz * 0.3)]);
    let x = g.shaped(x, env);
    g.done(x)
}

/// Wind over an edge of rock: a hollow note that wanders and fades.
pub(super) fn moan(seed: u32, band_hz: f32, air: Air) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [2.6, 0.1, 1.0, 3.4], Linear);
    let noise = g.pink();
    let drift = g.wander(0.5, 1.0);
    let a = g.band(noise, band_hz, 9.0, vec![by(drift, band_hz * 0.22)]);
    let b = g.band(noise, band_hz * 2.02, 11.0, vec![by(drift, band_hz * 0.4)]);
    let x = g.mix(&[(a, 1.0), (b, 0.25)], 1.6);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// One wave: its body comes, then the hiss of it breaking, then the water
/// draws back.
pub(super) fn wave(seed: u32, air: Air) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let body = g.env(gate, [1.7, 0.6, 0.6, 2.6], Linear);
    let foam = g.env(gate, [2.3, 0.3, 0.8, 4.2], Exponential);
    let foam = g.shaped(foam, foam);
    let noise = g.pink();
    let a = g.low(noise, 260.0, 0.8, vec![by(body, 260.0)]);
    let a = g.shaped(a, body);
    let b = g.band(noise, 1_500.0, 0.5, vec![by(foam, 900.0)]);
    let b = g.shaped(b, foam);
    let x = g.mix(&[(a, 1.4), (b, 0.8)], 0.8);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A small wave of still water against a stone.
pub(super) fn lap(seed: u32, air: Air) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [0.16, 0.2, 0.5, 0.55], Linear);
    let noise = g.pink();
    let drift = g.wander(7.0, 9.0);
    let a = g.band(noise, 420.0, 1.6, vec![by(env, 260.0), by(drift, 160.0)]);
    let b = g.band(noise, 1_250.0, 1.2, vec![by(drift, 400.0)]);
    let x = g.mix(&[(a, 1.0), (b, 0.3)], 1.0);
    let x = g.shaped(x, env);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A whistled note at [`WHISTLE_HZ`] that slides by `slide` (a ratio less
/// one) in `slide_s`; `shake` is a trill, its rate and its depth.
pub(super) fn whistle(slide: f32, slide_s: f32, shake: Option<(f32, f32)>, air: Air) -> AudioPatch {
    let mut g = Graph::new(31);
    let gate = g.gate();
    let env = g.env(gate, [0.014, 0.05, 0.8, 0.035], Exponential);
    let along = g.env(gate, [slide_s, 0.01, 1.0, 0.1], Linear);
    let trill = shake.map(|(rate, depth)| (g.lfo(rate, LfoShape::Sine, 1.0, 0.0), depth));
    let bends = |k: f32| -> Vec<Connection> {
        let mut bends = vec![by(along, WHISTLE_HZ * k * slide)];
        bends.extend(trill.map(|(lfo, depth)| by(lfo, WHISTLE_HZ * k * depth)));
        bends
    };
    let a = g.sine(WHISTLE_HZ, bends(1.0));
    let b = g.sine(WHISTLE_HZ * 2.0, bends(2.0));
    let x = g.mix(&[(a, 0.5), (b, 0.03)], 1.0);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A gull's cry at 820 Hz: up, over and down, through the nose.
pub(super) fn gull(air: Air) -> AudioPatch {
    const F: f32 = 820.0;
    let mut g = Graph::new(32);
    let gate = g.gate();
    let env = g.env(gate, [0.03, 0.1, 0.8, 0.12], Exponential);
    let up = g.hit(0.07, 0.38);
    let s = g.saw(F, vec![by(up, F * 0.55)]);
    let a = g.band(s, 1_500.0, 2.5, vec![]);
    let b = g.band(s, 2_700.0, 3.0, vec![]);
    let x = g.mix(&[(a, 1.0), (b, 0.5)], 0.5);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A raven's croak at 250 Hz: the gull's cry with gravel in its throat and
/// none of its slide.
pub(super) fn raven(air: Air) -> AudioPatch {
    const F: f32 = 250.0;
    let mut g = Graph::new(42);
    let gate = g.gate();
    let env = g.env(gate, [0.025, 0.08, 0.75, 0.09], Exponential);
    let gravel = g.wander(70.0, 90.0);
    let fall = g.env(gate, [0.3, 0.01, 1.0, 0.1], Linear);
    let s = g.saw(F, vec![by(gravel, F * 0.3), by(fall, F * -0.14)]);
    let a = g.band(s, 1_050.0, 3.0, vec![]);
    let b = g.band(s, 1_750.0, 3.5, vec![]);
    let x = g.mix(&[(a, 1.0), (b, 0.6)], 0.6);
    let x = g.level(x, 0.7, vec![by(gravel, 0.4)]);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A cricket's chirp: a thin tone cut `rate_hz` times a second.
pub(super) fn cricket(tone_hz: f32, rate_hz: f32) -> AudioPatch {
    let mut g = Graph::new(33);
    let gate = g.gate();
    let env = g.env(gate, [0.02, 0.02, 1.0, 0.03], Linear);
    let s = g.sine(tone_hz, vec![]);
    let cut = g.lfo(rate_hz, LfoShape::Sine, 0.5, 0.5);
    let cut = g.shaped(cut, cut);
    let x = g.shaped(s, cut);
    let x = g.level(x, 0.0, vec![by(env, 0.35)]);
    g.done(x)
}

/// Cicadas in a canopy: a band of noise that pulses fast and swells slowly.
pub(super) fn cicadas(seed: u32, band_hz: f32, rate_hz: f32) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [3.5, 0.5, 0.9, 5.0], Linear);
    let noise = g.white();
    let a = g.band(noise, band_hz, 9.0, vec![]);
    let b = g.band(noise, band_hz * 1.31, 12.0, vec![]);
    let x = g.mix(&[(a, 1.0), (b, 0.5)], 1.0);
    let pulse = g.lfo(rate_hz, LfoShape::Sine, 0.4, 0.6);
    let x = g.shaped(x, pulse);
    let x = g.shaped(x, env);
    g.done(x)
}

/// A frog at 180 Hz: a low tone chopped into a croak.
pub(super) fn frog(air: Air) -> AudioPatch {
    let mut g = Graph::new(35);
    let gate = g.gate();
    let env = g.env(gate, [0.02, 0.05, 0.8, 0.05], Exponential);
    let s = g.saw(180.0, vec![]);
    let chop = g.lfo(29.0, LfoShape::Sine, 0.5, 0.5);
    let x = g.shaped(s, chop);
    let a = g.band(x, 520.0, 4.0, vec![]);
    let b = g.band(x, 1_250.0, 5.0, vec![]);
    let x = g.mix(&[(a, 1.0), (b, 0.4)], 0.8);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A roar across a valley - howling monkeys', or a lion's lower down: saw
/// and breath that swell and die.
pub(super) fn roar(air: Air) -> AudioPatch {
    let mut g = Graph::new(36);
    let gate = g.gate();
    let env = g.env(gate, [1.4, 0.6, 0.8, 1.6], Linear);
    let shake = g.wander(2.3, 3.0);
    let s = g.saw(92.0, vec![by(env, 38.0), by(shake, 9.0)]);
    let noise = g.pink();
    let x = g.mix(&[(s, 0.8), (noise, 0.9)], 1.0);
    let a = g.band(x, 380.0, 2.5, vec![by(env, 220.0)]);
    let b = g.band(x, 900.0, 3.0, vec![]);
    let x = g.mix(&[(a, 1.0), (b, 0.4)], 0.9);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A coyote or a wolf: up to its note in `rise` seconds, held with a shake,
/// and down at the end. It holds about 580 Hz; a wolf is retuned under it.
pub(super) fn howl(rise: f32, air: Air) -> AudioPatch {
    const F: f32 = 340.0;
    let mut g = Graph::new(37);
    let gate = g.gate();
    let env = g.env(gate, [0.18, 0.2, 0.85, 0.5], Linear);
    let up = g.env(gate, [rise, 0.9, 0.82, 0.55], Exponential);
    let shake = g.lfo(5.1, LfoShape::Sine, 1.0, 0.0);
    let bends = |k: f32| vec![by(up, F * k * 0.85), by(shake, F * k * 0.012)];
    let a = g.sine(F, bends(1.0));
    let b = g.sine(F * 2.0, bends(2.0));
    let c = g.sine(F * 3.0, bends(3.0));
    let x = g.mix(&[(a, 0.6), (b, 0.22), (c, 0.08)], 0.7);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// Dry metal or wood turning on itself: a squeak that climbs by `climb` (a
/// ratio less one) in `len` seconds.
pub(super) fn creak(f: f32, climb: f32, len: f32, air: Air) -> AudioPatch {
    let mut g = Graph::new(38);
    let gate = g.gate();
    let env = g.env(gate, [len * 0.4, 0.05, 0.7, 0.1], Linear);
    let along = g.env(gate, [len, 0.01, 1.0, 0.1], Exponential);
    let judder = g.wander(17.0, 25.0);
    let s = g.saw(f, vec![by(along, f * climb), by(judder, f * 0.05)]);
    let a = g.band(s, f * 2.6, 4.0, vec![]);
    let b = g.band(s, f * 5.1, 5.0, vec![]);
    let x = g.mix(&[(a, 0.8), (b, 0.35)], 0.6);
    let x = g.level(x, 0.35, vec![by(judder, 0.5)]);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A drop into water: a tone that jumps up as it dies.
pub(super) fn drop(air: Air) -> AudioPatch {
    const F: f32 = 900.0;
    let mut g = Graph::new(39);
    let gate = g.gate();
    let jump = g.env(gate, [0.05, 0.01, 1.0, 0.1], Linear);
    let s = g.sine(F, vec![by(jump, F * 0.7)]);
    let env = g.hit(0.002, 0.075);
    let x = g.struck(s, env, 0.5);
    let x = g.set_in(x, air);
    g.done(x)
}

/// The ground far down: a rumble that comes, shakes and sinks.
pub(super) fn rumble(seed: u32, air: Air) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [0.5, 1.2, 0.5, 3.6], Exponential);
    let noise = g.pink();
    let shake = g.wander(3.0, 4.0);
    let a = g.low(noise, 95.0, 0.9, vec![by(shake, 30.0)]);
    let b = g.band(noise, 170.0, 1.2, vec![by(shake, 60.0)]);
    let x = g.mix(&[(a, 1.6), (b, 0.8)], 1.2);
    let x = g.level(x, 0.75, vec![by(shake, 0.4)]);
    let x = g.shaped(x, env);
    let x = g.set_in(x, air);
    g.done(x)
}

/// Steam out of a crack in the ground.
pub(super) fn steam(seed: u32) -> AudioPatch {
    let mut g = Graph::new(seed);
    let gate = g.gate();
    let env = g.env(gate, [0.7, 0.3, 0.7, 1.8], Linear);
    let noise = g.white();
    let drift = g.wander(4.0, 5.0);
    let a = g.band(noise, 2_600.0, 0.8, vec![by(drift, 700.0)]);
    let b = g.band(noise, 700.0, 0.9, vec![]);
    let x = g.mix(&[(a, 0.6), (b, 0.5)], 0.5);
    let x = g.level(x, 0.75, vec![by(drift, 0.35)]);
    let x = g.shaped(x, env);
    g.done(x)
}

/// Ice giving somewhere under the snow: a crack, and the note that runs
/// away through it, falling.
pub(super) fn ice(air: Air) -> AudioPatch {
    const F: f32 = 420.0;
    let mut g = Graph::new(43);
    let fall = g.hit(0.0006, 0.11);
    let env = g.hit(0.001, 0.55);
    let s = g.sine(F, vec![by(fall, F * 5.0)]);
    let s = g.struck(s, env, 0.6);
    let noise = g.white();
    let noise = g.band(noise, 2_200.0, 1.1, vec![]);
    let snap = g.hit(0.0005, 0.03);
    let noise = g.struck(noise, snap, 0.8);
    let x = g.mix(&[(s, 1.0), (noise, 1.0)], 0.6);
    let x = g.set_in(x, air);
    g.done(x)
}

/// A partial of a struck thing: its ratio to the note, how loud it is and
/// how long it rings (s).
pub(super) type Partial = (f32, f32, f32);

/// Struck wood, metal or stone. `knock` is the blow itself: how loud, and
/// the middle of its band.
pub(super) fn struck(
    f: f32,
    partials: &[Partial],
    knock: Option<(f32, f32)>,
    air: Air,
) -> AudioPatch {
    let mut g = Graph::new(16);
    let mut parts = Vec::new();
    for &(ratio, loud, secs) in partials {
        // Nothing the bake's own rate cannot hold.
        if f * ratio > 9_500.0 {
            continue;
        }
        let tone = g.sine(f * ratio, vec![]);
        let env = g.hit(0.0015, secs);
        parts.push((g.struck(tone, env, loud), 1.0));
    }
    if let Some((loud, band_hz)) = knock {
        let noise = g.white();
        let noise = g.band(noise, band_hz, 1.0, vec![]);
        let env = g.hit(0.0008, 0.035);
        parts.push((g.struck(noise, env, loud), 1.0));
    }
    let x = g.mix(&parts, 0.35);
    let x = g.set_in(x, air);
    g.done(x)
}

pub(super) const HOLLOW_WOOD: &[Partial] = &[(1.0, 1.0, 0.16), (2.71, 0.3, 0.06), (4.9, 0.1, 0.03)];
pub(super) const PEBBLE: &[Partial] = &[(1.0, 1.0, 0.035), (1.64, 0.6, 0.025), (2.8, 0.3, 0.015)];
