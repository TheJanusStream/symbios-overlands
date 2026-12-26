//! Clockwork (#972): toothed wheels that mesh. Two wheels touch at their
//! pitch circles, so they share a module - the pitch circle's width by the
//! tooth - and turn against each other at the ratio of their teeth.
//!
//! A world's turning parts are read off the clock of the world, which has
//! run for billions of seconds: two rates that are only nearly in ratio
//! would have drifted apart long ago. A rate is therefore a whole number of
//! sixteenths of a degree a second, which a float holds exactly, and
//! [`Run::meshed`] checks that it is.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{aim_y, quat_mul, quat_y, quat_z};
use crate::pds::{Fp4, Generator, Spin};

use super::coats::Coat;
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::P;

/// What a wheel is made of and like.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Wheel {
    /// How deep it is.
    pub thick: f32,
    /// How many arms carry its rim; none is a solid disc.
    pub arms: usize,
    /// Its teeth and rim, its arms, and the boss on its shaft.
    pub coats: [Coat; 3],
}

/// Where a wheel stands in the plane of its train, and how it turns there.
/// Angles run from +X to +Y, which is clockwise for whoever stands in front.
#[derive(Clone, Copy, Debug)]
pub(in crate::catalogue::items) struct Run {
    pub at: P,
    pub teeth: usize,
    pub module: f32,
    /// Where one of its teeth points when the clock reads 0.
    phase: f32,
    /// In degrees a second.
    pub rate: f32,
}

impl Run {
    pub fn new(at: P, teeth: usize, module: f32, rate: f32) -> Self {
        assert_eq!(rate * 16.0, (rate * 16.0).round(), "{rate} drifts");
        Self {
            at,
            teeth,
            module,
            phase: PI / 2.0,
            rate,
        }
    }

    /// The radius of its pitch circle.
    pub fn radius(&self) -> f32 {
        self.module * self.teeth as f32 / 2.0
    }

    /// The wheel of `teeth` teeth this one drives, which stands `toward` it.
    pub fn meshed(&self, teeth: usize, toward: f32) -> Self {
        let far = self.module * (self.teeth + teeth) as f32 / 2.0;
        let at = [
            self.at[0] + far * toward.cos(),
            self.at[1] + far * toward.sin(),
        ];
        let rate = -self.rate * self.teeth as f32 / teeth as f32;
        let other = Self::new(at, teeth, self.module, rate);
        // A tooth of the one meets a gap of the other.
        let along = self.radius() * (self.phase - toward) + PI * self.module / 2.0;
        Self {
            phase: toward + PI - along / other.radius(),
            ..other
        }
    }

    /// A wheel on the same shaft, with teeth of its own.
    pub fn shaft(&self, teeth: usize, module: f32) -> Self {
        Self {
            teeth,
            module,
            ..*self
        }
    }
}

impl Wheel {
    /// The wheel `run` says, at the depth `z` of the train's plane.
    pub fn on(&self, run: &Run, z: f32) -> Generator {
        self.turned_on(run, [run.at[0], run.at[1], z], quat_z(0.0))
    }

    /// The same at `at`, the plane of its train turned by `turn`.
    pub fn turned_on(&self, run: &Run, at: [f32; 3], turn: Fp4) -> Generator {
        let mut part = self.still(run, at, turn);
        part.spin = Some(Spin::about(
            [0.0, 0.0, 1.0],
            crate::catalogue::items::util::steady(run.rate),
        ));
        part
    }

    /// The same, standing still.
    pub fn still(&self, run: &Run, at: [f32; 3], turn: Fp4) -> Generator {
        self.drawn(run.teeth, run.module)
            .part(at, quat_mul(turn, quat_z(run.phase - PI / 2.0)))
    }

    /// A wheel round the origin that faces the front, a tooth upright.
    pub fn drawn(&self, teeth: usize, m: f32) -> Wrought {
        let [metal, paint, boss] = self.coats;
        // In whole steps of 4 mm, so that no two faces of the rim come nearer
        // than 2 mm once they are written.
        let thick = (self.thick * 250.0).round() / 250.0;
        let r = m * teeth as f32 / 2.0;
        let root = r - 1.15 * m;
        let pitch = PI * m;
        let step = TAU / teeth as f32;
        let rim = if self.arms == 0 { 0.8 * m } else { 1.5 * m };
        let mut pair = Wrought::new();
        for i in 0..2 {
            let turn = quat_z(step * i as f32);
            // No face of two neighbours lies in one plane.
            let deep = thick - 0.004 * i as f32;
            for (from, to, wide, less) in [
                (root - rim, root, 2.03 * root * (step / 2.0).tan(), 0.0),
                (root - 0.3 * m, r - 0.25 * m, 0.60 * pitch, 0.008),
                (r - 0.5 * m, r + 0.88 * m, 0.38 * pitch, 0.016),
            ] {
                let mid = (from + to) / 2.0;
                let at = crate::catalogue::items::util::turned(turn, [0.0, mid, 0.0]);
                pair.block_turned(metal, [wide, to - from, deep - less], at, turn);
            }
        }
        let mut w = Wrought::new();
        w.dialled(&pair, teeth / 2);
        let hub = (0.20 * r).max(0.9 * m).min(0.5 * root);
        let inner = root - rim;
        if self.arms == 0 {
            w.coin(paint, [inner + 0.2 * m, thick * 0.62], [0.0; 3]);
        } else {
            // An arm sweeps like a stem, and leaves the hub broad.
            let bow = 0.13 * r;
            let path: Vec<P> = (0..=5)
                .map(|i| {
                    let t = i as f32 / 5.0;
                    let y = hub * 0.6 + (inner + 0.3 * m - hub * 0.6) * t;
                    [bow * (TAU * t).sin() * (1.0 - 0.35 * t), y]
                })
                .collect();
            let mut arm = Wrought::new();
            let wide = (0.17 * r).min(1.8 * m);
            arm.strap(paint, &path, [wide * 1.25, wide * 0.75], thick * 0.55, 0.0);
            w.dialled(&arm, self.arms);
            w.coin(metal, [hub, thick * 1.12], [0.0; 3]);
        }
        w.coin(boss, [hub * 0.62, thick * 1.5], [0.0; 3]);
        w.coin(metal, [hub * 0.30, thick * 1.9], [0.0; 3]);
        w
    }
}

/// Wheels on one shaft as one part, each at its own depth in the train.
pub(in crate::catalogue::items) fn on_shaft(wheels: &[(Run, f32, Wheel)]) -> Generator {
    let (first, ..) = wheels[0];
    let mut all = Wrought::new();
    for (run, z, wheel) in wheels {
        assert!(run.at == first.at && run.rate == first.rate, "{run:?}");
        all.set(
            &wheel.drawn(run.teeth, run.module),
            [0.0, 0.0, *z],
            quat_z(run.phase - PI / 2.0),
        );
    }
    let mut part = all.part([first.at[0], first.at[1], 0.0], quat_z(0.0));
    part.spin = Some(Spin::about(
        [0.0, 0.0, 1.0],
        crate::catalogue::items::util::steady(first.rate),
    ));
    part
}

/// A shaft from `a` to `b` with a collar at both ends.
pub(in crate::catalogue::items) fn shaft(
    a: [f32; 3],
    b: [f32; 3],
    radius: f32,
    coats: [Coat; 2],
) -> Wrought {
    let mut w = Wrought::new();
    w.rod(coats[0], a, b, radius, 0.0);
    let run = [0, 1, 2].map(|i| b[i] - a[i]);
    let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
    let way = run.map(|v| v / long);
    for (end, inward) in [(a, 1.0), (b, -1.0)] {
        let at = [0, 1, 2].map(|i| end[i] + way[i] * inward * radius);
        w.drum(coats[1], [radius * 1.9, radius * 1.6], at, aim_y(way), 0.0);
    }
    w
}

/// A train's plane turned to look along the X axis: its +X is then the
/// world's +Z.
pub(in crate::catalogue::items) fn sideways() -> Fp4 {
    quat_y(-PI / 2.0)
}
