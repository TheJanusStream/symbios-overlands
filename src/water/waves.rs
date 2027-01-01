//! The waves on the sea (#2161): one set of them, worked out here and
//! handed to `water.wesl`, so that what floats rides the very water that is
//! drawn.
//!
//! **Six waves**, each a Gerstner wave: water that goes round in circles,
//! which sharpens the crests and flattens the troughs. Their lengths, their
//! heights at a [`WaterSurface::wave_scale`] of 1 and their bearings round the
//! prevailing one are [`SEA`]; each runs as fast as a wave of its length does
//! on deep water, times the record's `wave_speed`.
//!
//! **The same for everybody.** The waves are a function of the place and of
//! UTC, as a windmill's angle is (`world_builder::spin`): two people in one
//! world see one sea, and a boat somebody else steers lies in the water
//! rather than over it. The shader has no such clock, only the seconds since
//! the game began, so it is told how far the two are apart ([`ahead`]). The
//! clock starts again each [`ROUND_S`], and every wave goes a whole number of
//! times into that, so nothing shows when it does.
//!
//! **What holds them down.** Little of a wave is left where the water is
//! shallow, or where there is no room for the wind to raise it: in a
//! harbour, behind an island, on a pond. Both are read off the chart
//! ([`super::chart`]), by [`Wave::share`].

use std::f32::consts::TAU;

use bevy::math::{Vec2, Vec3, Vec4};

use super::chart::Sounding;
use crate::pds::WaterSurface;

/// How many waves there are. `water.wesl` holds the same number.
pub const WAVES: usize = 6;

/// How long the waves' clock runs before it starts again (s): Bevy's own
/// (`Time::DEFAULT_WRAP_PERIOD`), so that the two start again together.
pub const ROUND_S: f64 = 3600.0;

/// The waves of a sea at `wave_scale` 1: how long (m), how high over the
/// level (m), how far off the prevailing bearing (rad), and where in its run
/// it stands at the clock's zero (rad). Each is about as steep as the last,
/// as a wind raises them; no two lengths are near a simple ratio of one
/// another, so the pattern never repeats to the eye.
const SEA: [(f32, f32, f32, f32); WAVES] = [
    (21.0, 0.420, 0.00, 0.000),
    (13.1, 0.270, 0.52, 2.137),
    (8.30, 0.170, -0.61, 4.712),
    (5.10, 0.100, 1.13, 1.853),
    (3.17, 0.055, -1.31, 3.050),
    (1.93, 0.030, 2.21, 0.713),
];

/// How much higher the hardest storm makes the waves, as a share of what they
/// are in fair weather.
const STORM_RAISES: f32 = 1.6;

/// Gravity (m/s^2): what a wave's speed goes by.
const G: f32 = 9.81;

/// The most the six together may fold the water, of the share at which a
/// crest stands on its point. Over it the surface would run through itself.
const FOLD_MOST: f32 = 0.8;

/// The most a record's `wave_scale` counts: a storm's sea, three metres over
/// its level and three under it. The limit of the field itself is from when
/// the waves were only painted on.
const SCALE_MOST: f32 = 3.0;

/// How many of its own lengths of open water a wave needs to stand at its
/// full height.
pub const ROOM: f32 = 12.0;

/// How the depth holds a wave down: its share is the depth times its
/// wavenumber times this, up to all of it. A wave twenty metres long stands
/// at its full height over four metres of water, one of two over half a one.
pub const FEELS: f32 = 0.8;

/// The most of the depth under it the water may rise or fall by, all six
/// waves together. A wave breaks at about four tenths of its depth.
pub const DEPTH_SHARE: f32 = 0.4;

/// One of the waves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wave {
    /// Where it runs, times its wavenumber (rad/m).
    pub k: Vec2,
    /// How fast its phase goes round (rad/s).
    pub omega: f32,
    /// Its phase at the clock's zero.
    pub phase: f32,
    /// How high it rises over the level (m).
    pub height: f32,
    /// How far it carries the water to and fro (m).
    pub reach: f32,
}

impl Wave {
    /// The share of it that is left over `at`.
    pub fn share(&self, at: Sounding) -> f32 {
        let k = self.k.length();
        let room = (at.fetch * k / (ROOM * TAU)).clamp(0.0, 1.0);
        let deep = (at.depth * k * FEELS).clamp(0.0, 1.0);
        room * deep
    }

    /// As the shader takes it.
    pub fn on_gpu(&self) -> [Vec4; 2] {
        [
            Vec4::new(self.k.x, self.k.y, self.omega, self.phase),
            Vec4::new(self.height, self.reach, self.k.length(), 0.0),
        ]
    }
}

/// The waves of one body of water.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Waves(pub [Wave; WAVES]);

impl Waves {
    /// The waves of `surface`.
    pub fn of(surface: &WaterSurface) -> Self {
        // A river that runs is no sea: as in the shader, a fifth is left.
        let still = 1.0 - 0.8 * surface.flow_amount.0.clamp(0.0, 1.0);
        let scale = surface.wave_scale.0.min(SCALE_MOST) * still;
        let toward = Vec2::from_array(surface.wave_direction.0).normalize_or(Vec2::X);
        let folds: f32 = SEA.iter().map(|(l, h, ..)| h * scale * TAU / l).sum();
        let chop = surface.wave_choppiness.0.clamp(0.0, 1.0);
        let chop = chop.min(FOLD_MOST / folds.max(f32::EPSILON));
        // A whole number of times into the clock's round.
        let step = TAU / ROUND_S as f32;
        Self(SEA.map(|(length, height, off, phase)| {
            let k = TAU / length;
            let omega = (G * k).sqrt() * surface.wave_speed.0;
            let height = height * scale;
            Wave {
                k: Vec2::from_angle(off).rotate(toward) * k,
                omega: (omega / step).round() * step,
                phase,
                height,
                reach: height * chop,
            }
        }))
    }

    /// These with a wind that blows `gusts` hard on them, 0 to 1: higher,
    /// and where they were. Water that stands still stays so.
    pub fn stirred(&self, gusts: f32) -> Self {
        let asked = 1.0 + STORM_RAISES * gusts.clamp(0.0, 1.0);
        let scale = self.0[0].height / SEA[0].1;
        let higher = asked.min((SCALE_MOST / scale.max(f32::EPSILON)).max(1.0));
        let folds: f32 = self.0.iter().map(|w| w.reach * higher * w.k.length()).sum();
        let wider = higher * (FOLD_MOST / folds.max(f32::EPSILON)).min(1.0);
        Self(self.0.map(|wave| Wave {
            height: wave.height * higher,
            reach: wave.reach * wider,
            ..wave
        }))
    }

    /// Where the longest of them runs.
    pub fn toward(&self) -> Vec2 {
        self.0[0].k.normalize_or(Vec2::X)
    }

    /// Whether the water stands still.
    pub fn are_none(&self) -> bool {
        self.0.iter().all(|wave| wave.height <= 0.0)
    }

    /// How far the water that rests at `rest` is from there at `clock`,
    /// over `at`: to and fro, and up and down.
    pub fn moved(&self, rest: Vec2, clock: f32, at: Sounding) -> Vec3 {
        let mut moved = Vec3::ZERO;
        let mut most = 0.0;
        for wave in &self.0 {
            let share = wave.share(at);
            let (sin, cos) = (wave.k.dot(rest) - wave.omega * clock + wave.phase).sin_cos();
            let along = wave.k.normalize_or_zero() * (wave.reach * share * cos);
            moved += Vec3::new(along.x, wave.height * share * sin, along.y);
            most += wave.height * share;
        }
        moved * held(most, at.depth)
    }

    /// How far the water over `place` stands above its level at `clock`:
    /// the height of the drawn surface there. What is there now rested a
    /// little to the side, so that is looked for first.
    pub fn lift(&self, place: Vec2, clock: f32, at: Sounding) -> f32 {
        let mut rest = place;
        for _ in 0..3 {
            let moved = self.moved(rest, clock, at);
            rest = place - Vec2::new(moved.x, moved.z);
        }
        self.moved(rest, clock, at).y
    }
}

/// What is left of waves that would rise by `most` over `depth` of water.
fn held(most: f32, depth: f32) -> f32 {
    let room = depth.max(0.0) * DEPTH_SHARE;
    if most > room { room / most } else { 1.0 }
}

/// The waves' clock at UTC second `now` (`world_builder::spin::SpinClock`).
pub fn clock(now: f64) -> f32 {
    now.rem_euclid(ROUND_S) as f32
}

/// How far clock `a` runs ahead of clock `b`, the short way round (s).
pub fn ahead(a: f32, b: f32) -> f32 {
    let round = ROUND_S as f32;
    let apart = (a - b).rem_euclid(round);
    if apart > round * 0.5 {
        apart - round
    } else {
        apart
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::types::Fp;

    fn lively(scale: f32) -> Waves {
        Waves::of(&WaterSurface {
            wave_scale: Fp(scale),
            wave_choppiness: Fp(0.6),
            ..WaterSurface::default()
        })
    }

    /// The clock's round holds each wave a whole number of times: nothing
    /// jumps when it starts again.
    #[test]
    fn no_wave_jumps_when_the_clock_starts_again() {
        let waves = lively(1.0);
        let place = Vec2::new(31.0, -12.0);
        let last = waves.moved(place, ROUND_S as f32, Sounding::OPEN);
        let first = waves.moved(place, 0.0, Sounding::OPEN);
        assert!((last - first).length() < 0.02, "{last} {first}");
        assert!(waves.0.iter().all(|w| w.omega > 0.5), "{waves:?}");
    }

    /// What floats at a place is as high as the water drawn there, which has
    /// come from a little to the side.
    #[test]
    fn what_floats_lies_on_the_drawn_water() {
        let waves = lively(1.2);
        for k in 0..400 {
            let rest = Vec2::new(k as f32 * 0.37, k as f32 * -0.21);
            let clock = k as f32 * 0.83;
            let moved = waves.moved(rest, clock, Sounding::OPEN);
            let drawn_at = rest + Vec2::new(moved.x, moved.z);
            let lift = waves.lift(drawn_at, clock, Sounding::OPEN);
            assert!((lift - moved.y).abs() < 0.03, "{k}: {lift} {}", moved.y);
        }
    }

    /// No wave runs through itself, whatever a record asks for: the water
    /// never turns back over the water beside it.
    #[test]
    fn no_wave_folds_over() {
        let waves = lively(crate::pds::sanitize::limits::MAX_WAVE_SCALE);
        let folds: f32 = waves.0.iter().map(|w| w.reach * w.k.length()).sum();
        assert!(folds <= FOLD_MOST + 1.0e-4, "{folds}");
    }

    /// A storm raises the sea, never so far that it folds over, and leaves each
    /// wave where it is.
    #[test]
    fn a_storm_raises_the_waves() {
        let waves = lively(0.4);
        assert_eq!(waves.stirred(0.0), waves);
        let wild = waves.stirred(1.0);
        for (calm, wild) in waves.0.iter().zip(&wild.0) {
            assert!(wild.height > 2.0 * calm.height, "{calm:?} {wild:?}");
            assert_eq!(
                (calm.k, calm.omega, calm.phase),
                (wild.k, wild.omega, wild.phase)
            );
        }
        let wildest = lively(SCALE_MOST).stirred(1.0);
        let folds: f32 = wildest.0.iter().map(|w| w.reach * w.k.length()).sum();
        assert!(folds <= FOLD_MOST + 1.0e-4, "{folds}");
        assert!(wildest.0[0].height <= SCALE_MOST * SEA[0].1 + 1.0e-4);
        assert!(lively(0.0).stirred(1.0).are_none());
    }

    /// The sea lies down in the shallows and where the wind has no room, the
    /// long waves first.
    #[test]
    fn shallows_and_harbours_are_calm() {
        let waves = lively(1.0);
        let highest = |at: Sounding| {
            (0..600)
                .map(|k| waves.moved(Vec2::ZERO, k as f32 * 0.31, at).y.abs())
                .fold(0.0, f32::max)
        };
        let open = highest(Sounding::OPEN);
        assert!(open > 0.5, "{open}");
        let shallow = highest(Sounding {
            depth: 0.3,
            ..Sounding::OPEN
        });
        assert!(shallow <= 0.3 * DEPTH_SHARE + 1.0e-3, "{shallow}");
        let harbour = Sounding {
            fetch: 25.0,
            ..Sounding::OPEN
        };
        assert!(highest(harbour) < open * 0.35);
        let left = waves.0.map(|w| w.share(harbour));
        assert!(left.windows(2).all(|w| w[0] <= w[1]), "{left:?}");
        assert_eq!(highest(Sounding::default()), 0.0);
    }

    #[test]
    fn clocks_are_compared_the_short_way_round() {
        assert_eq!(ahead(10.0, 5.0), 5.0);
        assert!((ahead(1.0, 3599.0) - 2.0).abs() < 1.0e-3);
        assert!((ahead(3599.0, 1.0) + 2.0).abs() < 1.0e-3);
        assert_eq!(clock(1.8e9 + 0.5), 0.5);
    }

    /// The shader holds its own copies of these: `water.wesl` works out the
    /// very waves a boat is lifted by.
    #[test]
    fn the_shader_holds_the_same_numbers() {
        let src = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/shaders/water.wesl"
        ))
        .expect("water.wesl is a tracked asset");
        for line in [
            format!("const WAVES: u32 = {WAVES}u;"),
            format!("const WAVE_ROUND_S: f32 = {ROUND_S:.1};"),
            format!("const WAVE_ROOM: f32 = {ROOM:.1};"),
            format!("const WAVE_FEELS: f32 = {FEELS:.1};"),
            format!("const WAVE_DEPTH_SHARE: f32 = {DEPTH_SHARE:.1};"),
        ] {
            assert!(src.contains(&line), "water.wesl does not say `{line}`");
        }
    }
}
