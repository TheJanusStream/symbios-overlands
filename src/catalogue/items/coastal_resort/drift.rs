//! What the fishing hamlet is knocked together from (#972): boards the sea
//! brought, bent posts, nets with their floats, fish on a line. The poor
//! half of the set is built of these, with the season's paint still on some.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{drum, id_quat, jitter, limb, plus, quat_x, quat_z, thrown};
use crate::pds::Generator;

use super::coats::{Coat, Hue};
use super::icing::{Icing, knob};

/// Upright boards side by side over `wide` metres in the middle of X, from
/// the origin up to `top` over each, facing the front: no two of a length,
/// here and there one in another colour from another life.
pub(in crate::catalogue::items) fn boarding(
    wide: f32,
    n: usize,
    top: impl Fn(f32) -> f32,
    hues: &[Hue],
    salt: usize,
) -> Icing {
    let step = wide / n as f32;
    let mut w = Icing::new();
    for i in 0..n {
        let x = (i as f32 - (n as f32 - 1.0) / 2.0) * step;
        let more = 0.045 * jitter(i, salt);
        let high = top(x) + more;
        let drop = 0.05 + 0.05 * jitter(i, salt + 1).abs();
        let pick = (jitter(i, salt + 2).abs() * 7.9) as usize;
        let coat = Coat::Paint(hues[if pick < hues.len() { pick } else { 0 }]);
        w.block_turned(
            coat,
            [step * 0.955, high + drop, 0.038],
            [x, (high - drop) / 2.0, -0.006 * (i % 3) as f32],
            quat_z(0.008 * jitter(i, salt + 3)),
        );
    }
    w
}

/// A bent post of driftwood from `foot` to `head`, `thick` below, bowed by
/// `bow`.
pub(in crate::catalogue::items) fn crooked(
    foot: [f32; 3],
    head: [f32; 3],
    thick: f32,
    bow: [f32; 2],
) -> Generator {
    let run: Vec<[f32; 4]> = (0..=4)
        .map(|i| {
            let t = i as f32 / 4.0;
            let out = (PI * t).sin() + 0.35 * (TAU * t).sin();
            let [x, y, z] = [0, 1, 2].map(|k| foot[k] + (head[k] - foot[k]) * t);
            [
                x + bow[0] * out,
                y,
                z + bow[1] * out,
                thick * (1.0 - 0.28 * t),
            ]
        })
        .collect();
    limb(&run, [8, 3], Coat::Lying(Hue::Drift, 0.07))
}

/// A float of cork and paint about the origin, hanging from its cord.
pub(in crate::catalogue::items) fn float(r: f32, hue: Hue) -> Icing {
    let mut w = Icing::new();
    w.set(&knob(Coat::Paint(hue), r), [0.0; 3], id_quat());
    w.block(
        Coat::Paint(Hue::OldWhite),
        [r * 1.72, r * 0.34, r * 1.72],
        [0.0, 0.0, 0.0],
    );
    w.bar(Coat::Rope, [0.0, r * 0.8, 0.0], [0.0, r * 2.2, 0.0], 0.014);
    w
}

/// The floats of a string of them.
pub(in crate::catalogue::items) fn floats(r: f32) -> Vec<Icing> {
    [
        Hue::OldPink,
        Hue::Lemon,
        Hue::OldBlue,
        Hue::OldWhite,
        Hue::Coral,
        Hue::Aqua,
    ]
    .map(|hue| float(r, hue))
    .to_vec()
}

/// A net hung up to dry: its upper edge lies along X at the origin, `wide`
/// across, and it falls `drop` in folds, longest at its middle.
pub(in crate::catalogue::items) fn net(wide: f32, drop: f32, [nx, ny]: [usize; 2]) -> Icing {
    let at = |i: f32, k: f32| {
        let [u, v] = [i / nx as f32, k / ny as f32];
        let sag = 0.16 * drop * (1.0 - (2.0 * u - 1.0).powi(2));
        [
            (u - 0.5) * wide * (1.0 - 0.10 * v),
            -v * drop - sag * (0.4 + 0.6 * v),
            0.07 * (TAU * 1.5 * u).sin() * (0.3 + v),
        ]
    };
    let mut w = Icing::new();
    for i in 0..nx {
        for k in 0..ny {
            // Every mesh a diamond, half a step on from the one above.
            let [i, k] = [i as f32, k as f32];
            w.bar(Coat::Net, at(i + 0.5, k), at(i, k + 0.5), 0.011);
            w.bar(Coat::Net, at(i + 0.5, k), at(i + 1.0, k + 0.5), 0.011);
            w.bar(Coat::Net, at(i, k + 0.5), at(i + 0.5, k + 1.0), 0.011);
            w.bar(Coat::Net, at(i + 1.0, k + 0.5), at(i + 0.5, k + 1.0), 0.011);
        }
    }
    let edge = 8;
    for i in 0..edge {
        let x = |i: usize| i as f32 * nx as f32 / edge as f32;
        w.bar(Coat::Rope, at(x(i), 0.0), at(x(i + 1), 0.0), 0.022);
        w.bar(
            Coat::Rope,
            at(x(i), ny as f32),
            at(x(i + 1), ny as f32),
            0.020,
        );
    }
    w
}

/// A fish hung up by its tail from the origin, `long`, flat to the front.
pub(in crate::catalogue::items) fn fish(long: f32, skin: Coat, fins: Coat) -> Icing {
    let mut w = Icing::new();
    let l = long;
    let body = [
        [0.0, -0.13],
        [0.10, -0.34],
        [0.145, -0.52],
        [0.125, -0.74],
        [0.055, -0.92],
        [0.0, -0.98],
        [-0.050, -0.93],
        [-0.095, -0.74],
        [-0.100, -0.52],
        [-0.070, -0.34],
    ];
    for e in [-1.0, 1.0] {
        w.sheet(skin, &body.map(|[x, y]| [x * l, y * l]), 0.023 * l * e);
    }
    w.block(
        skin,
        [0.10 * l, 0.62 * l, 0.030 * l],
        [0.012 * l, -0.52 * l, 0.0],
    );
    w.sheet(
        fins,
        &[
            [0.0, -0.17 * l],
            [0.115 * l, 0.02 * l],
            [0.0, -0.045 * l],
            [-0.115 * l, 0.02 * l],
        ],
        0.0,
    );
    w.sheet(
        fins,
        &[
            [0.11 * l, -0.36 * l],
            [0.235 * l, -0.42 * l],
            [0.215 * l, -0.52 * l],
            [0.24 * l, -0.62 * l],
            [0.12 * l, -0.72 * l],
        ],
        0.0,
    );
    w.sheet(
        fins,
        &[
            [-0.09 * l, -0.50 * l],
            [-0.17 * l, -0.50 * l],
            [-0.09 * l, -0.64 * l],
        ],
        0.0,
    );
    // Its spine, which the fins grow on.
    w.block(
        skin,
        [0.030 * l, 0.82 * l, 0.018 * l],
        [0.0, -0.53 * l, 0.0],
    );
    w.block(
        skin,
        [0.26 * l, 0.06 * l, 0.007 * l],
        [0.01 * l, -0.56 * l, 0.0],
    );
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Iron,
            [0.030 * l, 0.030 * l, 0.012 * l],
            [0.022 * l, -0.83 * l, e * 0.022 * l],
        );
    }
    w
}

/// `n` fish of `long` hung from a line between `a` and `b`.
pub(in crate::catalogue::items) fn catch(a: [f32; 3], b: [f32; 3], n: usize, long: f32) -> Icing {
    let silver = Coat::Paint(Hue::Sky);
    let hung = [
        fish(long, silver, Coat::Paint(Hue::OldBlue)),
        fish(
            long * 0.86,
            Coat::Paint(Hue::OldPink),
            Coat::Paint(Hue::Coral),
        ),
        fish(long * 0.94, silver, Coat::Paint(Hue::Deep)),
    ];
    super::beach::strung(a, b, 0.010 * n as f32, n, &hung)
}

/// A clay jar on `foot`, `high`, a painted band about it.
pub(in crate::catalogue::items) fn jar(foot: [f32; 3], high: f32, band: Hue) -> Vec<Generator> {
    let h = high;
    vec![
        thrown(
            &[
                (0.0, 0.0),
                (0.16 * h, 0.0),
                (0.29 * h, 0.28 * h),
                (0.31 * h, 0.52 * h),
                (0.20 * h, 0.78 * h),
                (0.15 * h, 0.88 * h),
                (0.21 * h, h),
                (0.16 * h, h),
                (0.11 * h, 0.88 * h),
                (0.0, 0.80 * h),
            ],
            16,
            foot,
            Coat::Paint(Hue::Peach),
        ),
        drum(
            0.305 * h,
            0.10 * h,
            16,
            plus(foot, [0.0, 0.46 * h, 0.0]),
            Coat::Paint(band),
        ),
    ]
}

/// Oars crossed behind something, their looms down, about the origin.
pub(in crate::catalogue::items) fn oars(long: f32, hue: Hue) -> Icing {
    let mut one = Icing::new();
    let coat = Coat::Paint(Hue::Drift);
    one.bar(
        coat,
        [0.0, -0.52 * long, 0.0],
        [0.0, 0.30 * long, 0.0],
        0.040,
    );
    one.stump(
        Coat::Paint(hue),
        [0.13, 0.30 * long, 0.022],
        [0.0, 0.42 * long, 0.0],
        quat_x(PI),
        0.35,
    );
    let mut w = Icing::new();
    w.set(&one, [0.0; 3], quat_z(0.62));
    w.set(&one, [0.0, 0.0, -0.045], quat_z(-0.62));
    w
}

/// Washing on a line from `a` to `b`: bathing suits in stripes and a towel.
pub(in crate::catalogue::items) fn washing(a: [f32; 3], b: [f32; 3], n: usize) -> Icing {
    let suit = |hue: Hue| {
        let mut w = Icing::new();
        let half = |y: f32| match y {
            y if y > -0.16 => 0.17,
            y if y > -0.40 => 0.155,
            _ => 0.18,
        };
        for i in 0..7 {
            let y = -0.02 - 0.085 * i as f32;
            let h = half(y);
            let coat = [Coat::Cloth(hue), Coat::Cloth(Hue::White)][i % 2];
            w.sheet(
                coat,
                &[
                    [-h, y],
                    [h, y],
                    [half(y - 0.085), y - 0.085],
                    [-half(y - 0.085), y - 0.085],
                ],
                0.0,
            );
        }
        for e in [-1.0, 1.0] {
            w.sheet(
                Coat::Cloth(hue),
                &[
                    [e * 0.18, -0.615],
                    [e * 0.02, -0.615],
                    [e * 0.045, -0.80],
                    [e * 0.185, -0.80],
                ],
                0.0,
            );
        }
        w
    };
    let mut towel = Icing::new();
    for i in 0..5 {
        let x = -0.24 + 0.12 * i as f32;
        towel.sheet(
            Coat::Cloth([Hue::Aqua, Hue::White][i % 2]),
            &[
                [x - 0.06, 0.0],
                [x + 0.06, 0.0],
                [x + 0.06, -0.92],
                [x - 0.06, -0.92],
            ],
            0.004 * (i % 2) as f32,
        );
    }
    super::beach::strung(
        a,
        b,
        0.16,
        n,
        &[suit(Hue::Coral), towel, suit(Hue::Turquoise)],
    )
}

/// A ladder on the origin that leans to the back, `high` along its rails.
pub(in crate::catalogue::items) fn ladder(high: f32) -> Icing {
    let wood = Coat::Paint(Hue::Drift);
    let mut w = Icing::new();
    for e in [-1.0, 1.0] {
        w.bar(wood, [e * 0.20, 0.0, 0.0], [e * 0.17, high, 0.0], 0.046);
    }
    let mut rung = Icing::new();
    rung.block(wood, [0.40, 0.032, 0.032], [0.0; 3]);
    let n = (high / 0.32) as usize;
    for i in 1..=n {
        w.set(&rung, [0.0, 0.32 * i as f32 - 0.06, 0.0], id_quat());
    }
    let mut leaned = Icing::new();
    leaned.set(&w, [0.0; 3], quat_x(0.24));
    leaned
}
