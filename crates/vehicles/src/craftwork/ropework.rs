//! Ropes and what they are made fast to. Every drawing stands on `y = 0`
//! about its own middle unless it says from where to where it runs, and its
//! size is `k` times that of a boat about three metres long.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec3};

use super::{Coat, UPRIGHT, Work, along, stock};

/// A point of a circle in the plane of X and Z.
fn round(radius: f32, turn: f32, y: f32) -> Vec3 {
    Vec3::new(radius * turn.cos(), y, radius * turn.sin())
}

/// `n` stretches of a slack line from `a` to `b` that hangs `sag` under its
/// chord in the middle.
pub(crate) fn slack(a: Vec3, b: Vec3, sag: f32, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            a.lerp(b, t) - Vec3::Y * 4.0 * sag * t * (1.0 - t)
        })
        .collect()
}

/// A wooden block round its own middle, its rope running up and down.
pub(crate) fn block(wood: Coat, k: f32) -> Work {
    let mut w = Work::new();
    w.block(wood, [0.026 * k, 0.046 * k, 0.040 * k], [0.0; 3])
        .drum(
            stock::IRON,
            [0.012 * k, 0.034 * k],
            [0.0; 3],
            along(Vec3::X),
            0.0,
        )
        .block(stock::IRON, [0.008 * k, 0.074 * k, 0.012 * k], [0.0; 3]);
    w
}

/// A tackle of `parts` ropes between two blocks at `a` and `b`.
pub(crate) fn tackle(wood: Coat, a: Vec3, b: Vec3, parts: usize, k: f32) -> Work {
    let mut w = Work::new();
    let one = block(wood, k);
    w.put(&one, a, Quat::IDENTITY).put(&one, b, Quat::IDENTITY);
    for i in 0..parts {
        let x = Vec3::X * (i as f32 - (parts as f32 - 1.0) / 2.0) * 0.010 * k;
        w.line(stock::HEMP, &[a + x, b + x * 1.5], 0.0045 * k);
    }
    w
}

/// One side of a mast's shrouds: from each foot on the deck edge a chain
/// plate, two deadeyes with their lanyard and the shroud up to `head`, and
/// `steps` ratlines across them.
pub(crate) fn shrouds(
    [rope, wood]: [Coat; 2],
    feet: &[Vec3],
    head: Vec3,
    steps: usize,
    k: f32,
) -> Work {
    let mut w = Work::new();
    let eye = along(Vec3::X);
    let mut low = Vec::new();
    for foot in feet {
        let way = (head - *foot).normalize();
        let [a, b] = [0.040, 0.105].map(|v| *foot + way * v * k);
        let plate = *foot + Vec3::new(foot.x.signum() * 0.013 * k, -0.076 * k, 0.0);
        w.strip(stock::IRON, [plate, a], [0.016 * k, 0.008 * k], Vec3::X)
            .strip(stock::HEMP, [a, b], [0.024 * k, 0.010 * k], Vec3::X);
        for at in [a, b] {
            w.drum(wood, [0.018 * k, 0.020 * k], at.to_array(), eye, 0.0);
        }
        w.line(rope, &[b, head], 0.0055 * k);
        low.push(b);
    }
    for i in 0..steps {
        let t = 0.05 + 0.76 * i as f32 / steps as f32;
        let rung: Vec<Vec3> = low.iter().map(|b| b.lerp(head, t)).collect();
        w.line(stock::HEMP, &[rung[0], rung[rung.len() - 1]], 0.0042 * k);
    }
    w
}

/// A coil of rope, laid down.
pub(crate) fn coil(radius: f32, k: f32) -> Work {
    const N: usize = 9;
    let mut turn = Work::new();
    let step = TAU / N as f32;
    let thick = 0.018 * k;
    turn.bar(
        stock::HEMP,
        round(radius, 0.0, thick / 2.0).to_array(),
        round(radius, step * 1.06, thick / 2.0).to_array(),
        thick,
    );
    let mut ring = Work::new();
    ring.round(&turn, N, 0.0);
    let mut w = Work::new();
    for (i, by) in [1.0, 0.80, 0.90].into_iter().enumerate() {
        // Smaller turns lie on larger ones, each let into the one below.
        w.put(
            &ring.scaled(by),
            Vec3::Y * thick * 0.85 * i as f32,
            Quat::from_rotation_y(0.3 * i as f32),
        );
    }
    w
}

/// A coil hung on a pin, its rope falling from above.
pub(crate) fn hank(wood: Coat, k: f32) -> Work {
    let mut w = Work::new();
    w.block(wood, [0.012 * k, 0.060 * k, 0.012 * k], [0.0; 3])
        .block(
            stock::HEMP,
            [0.020 * k, 0.105 * k, 0.046 * k],
            [0.0, -0.048 * k, 0.0],
        );
    w
}

/// A cleat, its horns along Z.
pub(crate) fn cleat(k: f32) -> Work {
    let mut w = Work::new();
    w.block(
        stock::IRON,
        [0.014 * k, 0.026 * k, 0.030 * k],
        [0.0, 0.010 * k, 0.0],
    )
    .block(
        stock::IRON,
        [0.012 * k, 0.012 * k, 0.086 * k],
        [0.0, 0.026 * k, 0.0],
    );
    w
}

/// An anchor lying flat, its crown ahead (+Z).
pub(crate) fn anchor(k: f32) -> Work {
    let p = |x: f32, z: f32| Vec3::new(x * k, 0.011 * k, z * k);
    let mut w = Work::new();
    w.line(stock::IRON, &[p(0.0, -0.13), p(0.0, 0.13)], 0.011 * k)
        .line(stock::IRON, &[p(-0.075, -0.11), p(0.075, -0.11)], 0.008 * k)
        .drum(
            stock::IRON,
            [0.018 * k, 0.010 * k],
            p(0.0, -0.140).to_array(),
            UPRIGHT,
            0.0,
        );
    for side in [-1.0f32, 1.0] {
        let arm = [p(0.0, 0.13), p(side * 0.060, 0.115), p(side * 0.095, 0.060)];
        w.line(stock::IRON, &arm, 0.011 * k).block_turned(
            stock::IRON,
            [0.046 * k, 0.014 * k, 0.050 * k],
            p(side * 0.092, 0.066).to_array(),
            super::fp4(Quat::from_rotation_y(side * 0.6)),
        );
    }
    w
}

/// A fender: hung from `over` on the rail down the side to `at`, its middle,
/// on the way `up`; `band` round its waist.
pub(crate) fn fender(band: Coat, from: Vec3, over: Vec3, at: Vec3, up: Vec3, k: f32) -> Work {
    let up = up.normalize();
    let r = 0.027 * k;
    let mut one = Work::new();
    one.drum(stock::LIME, [r, 0.070 * k], [0.0; 3], UPRIGHT, 0.0)
        .drum(band, [r * 1.04, 0.020 * k], [0.0; 3], UPRIGHT, 0.0);
    for turn in [0.0, PI] {
        let end = Quat::from_rotation_x(turn);
        one.drum(
            stock::LIME,
            [r, 0.022 * k],
            (end * Vec3::Y * 0.045 * k).to_array(),
            super::fp4(end),
            0.5,
        );
    }
    let mut w = Work::new();
    w.line(stock::HEMP, &[from, over, at + up * 0.050 * k], 0.0045 * k)
        .put(&one, at, Quat::from_rotation_arc(Vec3::Y, up));
    w
}

/// Swags of net rope from point to point of `rail`, floats strung on them.
pub(crate) fn floats(rail: &[Vec3], sag: f32, k: f32) -> Work {
    let net = Coat::new([0.10, 0.22, 0.24], 0.95);
    let mut w = Work::new();
    for pair in rail.windows(2) {
        let swag = slack(pair[0], pair[1], sag, 4);
        w.line(net, &swag, 0.007 * k);
        for s in swag.windows(2) {
            w.rod(
                stock::CORK,
                s[0].lerp(s[1], 0.26).to_array(),
                s[0].lerp(s[1], 0.74).to_array(),
                0.016 * k,
                0.0,
            );
        }
    }
    w
}

/// A hoop round a spar of `radius` whose axis is upright.
pub(crate) fn hoop(coat: Coat, radius: f32, high: f32) -> Work {
    let mut w = Work::new();
    w.drum(coat, [radius, high], [0.0; 3], UPRIGHT, 0.0);
    w
}
