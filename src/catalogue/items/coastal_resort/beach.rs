//! What stands about on a promenade (#972): date palms, oleander in tubs,
//! parasols with scalloped rims, strings of round bulbs and of pennants, a
//! lamp with three globes, a heap of raked sand.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::Vec3;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cushion, cut_round, firm, id_quat, jitter, limb, plus, quat_mul, quat_x, quat_y, quat_z,
    round, thrown,
};
use crate::pds::Generator;

use super::coats::{Coat, Hue, TURQUOISE, WHITE};
use super::icing::{Icing, basis, knob, scallops};

/// One feather of a palm out along +X from the origin, `long` metres: a rib
/// that rises by `lift` and falls over, and to either side of it a ragged web
/// that hangs, longest in its middle.
fn feather(long: f32, lift: f32, coats: [Coat; 2]) -> Icing {
    const PARTS: usize = 5;
    const TEETH: usize = 4;
    let rib = |t: f32| {
        Vec3::new(
            long * t * (1.0 - 0.16 * t * t),
            long * (lift * t - (0.62 + 0.55 * lift) * t * t),
            0.0,
        )
    };
    let mut w = Icing::new();
    for i in 0..PARTS {
        let [t0, t1] = [i, i + 1].map(|k| 0.05 + 0.95 * k as f32 / PARTS as f32);
        let [a, b] = [rib(t0), rib(t1)];
        let along = b - a;
        let run = along.length();
        w.bar(
            coats[1],
            a.to_array(),
            b.to_array(),
            long * 0.020 * (1.15 - t0),
        );
        let reach = |t: f32| long * 0.30 * (PI * (0.10 + 0.86 * t)).sin().max(0.12);
        let mut comb = vec![[0.0, 0.0], [run, 0.0]];
        for k in (0..TEETH).rev() {
            let [u, v] = [(k + 1) as f32, k as f32].map(|k| k / TEETH as f32);
            let far = reach(t0 + (t1 - t0) * u);
            // Its tip lies further on than its root; between two of them the
            // web is torn nearly to the rib.
            comb.push([run * u + far * 0.62, far]);
            comb.push([run * v + 0.12 * far, far * 0.24]);
        }
        for e in [-1.0, 1.0] {
            let out = [0.0, -0.62, e];
            w.sheet_turned(
                coats[(i + (e > 0.0) as usize) % 2],
                &comb,
                a.to_array(),
                basis(along.to_array(), out),
            );
        }
    }
    w
}

/// A date palm on `foot`, `high` to its crown: a thick scaly trunk that
/// leans a little by `lean`, a round head of arching feathers, `reach` long,
/// and clusters of dates under it.
pub(in crate::catalogue::items) fn palm(
    foot: [f32; 3],
    high: f32,
    reach: f32,
    lean: [f32; 2],
) -> Vec<Generator> {
    let r = 0.075 * reach;
    let bend = |t: f32| {
        let u = t * t;
        [
            foot[0] + lean[0] * u,
            foot[1] + high * t,
            foot[2] + lean[1] * u,
        ]
    };
    let trunk: Vec<[f32; 4]> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            let [x, y, z] = bend(t);
            let thick = match i {
                0 => 1.55 * r,
                5 => 1.12 * r,
                6 => 0.80 * r,
                _ => r,
            };
            [x, y - 0.08 * (1.0 - t), z, thick]
        })
        .collect();
    let mut parts = vec![limb(&trunk, [11, 3], Coat::Trunk)];
    let old = [Coat::LightLeaf, Coat::Leaf];
    let young = [Coat::Leaf, Coat::LightLeaf];
    let rings: [(usize, f32, f32, f32); 3] = [
        (7, 1.25, 0.86, 0.15),
        (9, 0.70, 1.0, 0.0),
        (8, 0.15, 0.92, -0.10),
    ];
    let mut crown = Icing::new();
    for (k, (n, lift, share, tilt)) in rings.into_iter().enumerate() {
        let one = feather(reach * share, lift, [young, old, old][k]);
        for i in 0..n {
            let turn = TAU * (i as f32 + 0.37 * k as f32) / n as f32 + 0.16 * jitter(i, 40 + k);
            let hang = tilt + 0.13 * jitter(i, 50 + k);
            crown.set(
                &one,
                [0.0, 0.02 * k as f32, 0.0],
                quat_mul(quat_y(turn), quat_z(hang)),
            );
        }
    }
    let mut dates = Icing::new();
    dates.bar(
        Coat::Dates,
        [0.6 * r, 0.0, 0.0],
        [0.24 * reach, -0.10 * reach, 0.0],
        0.022,
    );
    dates.stump(
        Coat::Dates,
        [0.10 * reach, 0.17 * reach, 0.10 * reach],
        [0.24 * reach, -0.17 * reach, 0.0],
        id_quat(),
        0.55,
    );
    crown.round(&dates, 5, 0.4);
    parts.push(crown.part(bend(1.0), id_quat()));
    parts
}

/// An oleander in flower, `r` across half and `h` high from the origin up:
/// loose tufts of narrow leaves, blossoms in `bloom` among them.
pub(in crate::catalogue::items) fn oleander(r: f32, h: f32, bloom: Coat, n: usize) -> Icing {
    let mut tuft = Icing::new();
    for i in 0..5 {
        let turn = TAU * i as f32 / 5.0;
        let long = r * (0.62 + 0.10 * jitter(i, 5));
        let wide = r * 0.115;
        tuft.sheet_turned(
            [Coat::Leaf, Coat::LightLeaf][i % 2],
            &[
                [-wide * 0.4, 0.0],
                [wide * 0.4, 0.0],
                [wide, long * 0.55],
                [0.0, long],
                [-wide, long * 0.55],
            ],
            [0.0; 3],
            quat_mul(quat_y(turn), quat_x(-0.72 - 0.25 * jitter(i, 6))),
        );
    }
    // The twig it grows on reaches back into the heart of the bush.
    tuft.bar(Coat::Leaf, [0.0, -0.78 * r, 0.0], [0.0; 3], r * 0.07);
    let mut blown = Icing::new();
    blown.set(&tuft, [0.0; 3], id_quat());
    for i in 0..2 {
        blown.stump(
            bloom,
            [r * 0.24, r * [0.14, 0.11][i], r * 0.24],
            [0.0, 0.10 * r, 0.0],
            quat_y(0.785 * i as f32),
            0.45,
        );
    }
    let mut w = Icing::new();
    for i in 0..2 {
        let less = 1.0 - 0.06 * i as f32;
        w.stump(
            Coat::Leaf,
            [1.10 * r * less, 0.52 * h * less, 1.10 * r * less],
            [0.0, 0.58 * h, 0.0],
            quat_y(0.785 * i as f32),
            0.40,
        );
    }
    for i in 0..3 {
        let turn = TAU * i as f32 / 3.0;
        w.bar(
            Coat::Trunk,
            [0.0; 3],
            round(turn, r * 0.42, h * 0.62),
            r * 0.07,
        );
    }
    // Spread over the dome of the bush, no two alike.
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let up = 1.0 - 1.15 * t;
        let turn = 2.399 * i as f32;
        let out = (1.0 - up * up).max(0.0).sqrt() * r * (0.78 + 0.16 * jitter(i, 7));
        let [x, y, z] = round(turn, out, h * (0.62 + 0.36 * up));
        let lean = quat_mul(quat_y(-turn), quat_z(-0.9 * (1.0 - up)));
        let one = if i % 3 != 1 { &blown } else { &tuft };
        w.set(one, [x, y, z], lean);
    }
    w
}

/// A white tub with a turquoise band on `foot`, `r` its rim, and what grows
/// in it.
pub(in crate::catalogue::items) fn tub(
    foot: [f32; 3],
    r: f32,
    bloom: Coat,
    grown: [f32; 2],
) -> Vec<Generator> {
    let h = 1.35 * r;
    let line = [
        (0.0, 0.0),
        (0.70 * r, 0.0),
        (0.74 * r, 0.08 * h),
        (0.86 * r, 0.72 * h),
        (r * 1.06, 0.80 * h),
        (r * 1.06, h),
        (r * 0.90, h),
        (r * 0.86, 0.90 * h),
        (0.0, 0.90 * h),
    ];
    let mut band = Icing::new();
    let mut one = Icing::new();
    one.set(
        &scallops(
            2.0 * r * 0.89 * (PI / 12.0).tan() * 1.01,
            0.26 * h,
            1,
            [TURQUOISE; 2],
        ),
        [0.0, 0.80 * h, -r * 0.91],
        id_quat(),
    );
    band.round(&one, 12, 0.0);
    vec![
        firm(cut_round(&line, 16, foot, WHITE)),
        band.part(foot, id_quat()),
        oleander(grown[0], grown[1], bloom, 13).part(plus(foot, [0.0, 0.86 * h, 0.0]), id_quat()),
    ]
}

/// The cloth of a parasol round the origin, which is the middle of its rim:
/// `n` gores by turns in the two `coats`, `r` out and `h` high, a scalloped
/// skirt `skirt` deep, and its ribs beneath.
pub(in crate::catalogue::items) fn canopy(
    r: f32,
    h: f32,
    n: usize,
    skirt: f32,
    coats: [Coat; 2],
) -> Icing {
    let half = (PI / n as f32).tan() * 1.003;
    let line = [
        [0.03, 1.0],
        [0.30, 0.90],
        [0.62, 0.62],
        [0.86, 0.27],
        [1.0, 0.0],
    ];
    let gore = |coat: Coat| {
        let run = line.map(|[x, y]| [x * r, y * h, x * r * half]);
        let mut w = Icing::new();
        w.petal(coat, &run);
        w.sheet_turned(
            coat,
            &[
                [-r * half, 0.0],
                [r * half, 0.0],
                [r * half, -skirt * 0.45],
                [r * half * 0.62, -skirt * 0.85],
                [0.0, -skirt],
                [-r * half * 0.62, -skirt * 0.85],
                [-r * half, -skirt * 0.45],
            ],
            [r, 0.002, 0.0],
            quat_y(FRAC_PI_2),
        );
        w
    };
    let mut pair = Icing::new();
    let step = TAU / n as f32;
    pair.set(&gore(coats[0]), [0.0; 3], id_quat());
    pair.set(&gore(coats[1]), [0.0; 3], quat_y(step));
    let mut rib = Icing::new();
    rib.bar(
        WHITE,
        [0.02, h * 0.52, 0.0],
        [r * 0.66, h * 0.53, 0.0],
        0.018,
    );
    pair.set(&rib, [0.0; 3], quat_y(step / 2.0));
    let mut w = Icing::new();
    w.round(&pair, n / 2, 0.0);
    w
}

/// Something hung along a line from `a` to `b` that sags by `drop` in its
/// middle: `n` times `hung`, each facing the way of the line, and the line
/// itself.
pub(in crate::catalogue::items) fn strung(
    a: [f32; 3],
    b: [f32; 3],
    drop: f32,
    n: usize,
    hung: &[Icing],
) -> Icing {
    let at = |t: f32| {
        let [x, y, z] = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        [x, y - drop * 4.0 * t * (1.0 - t), z]
    };
    let yaw = -(b[2] - a[2]).atan2(b[0] - a[0]);
    let mut w = Icing::new();
    let cords = (n / 2).clamp(4, 10);
    // On the line as it is drawn, a few straight bits.
    let on = |t: f32| {
        let i = (t * cords as f32).floor();
        let [p, q] = [i, i + 1.0].map(|k| Vec3::from(at(k / cords as f32)));
        p.lerp(q, t * cords as f32 - i).to_array()
    };
    for i in 0..cords {
        let [t0, t1] = [i, i + 1].map(|k| k as f32 / cords as f32);
        w.bar(Coat::Rope, at(t0), at(t1), 0.016);
    }
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        w.set(&hung[i % hung.len()], on(t), quat_y(yaw));
    }
    w
}

/// A round bulb in its socket, hanging from the origin.
pub(in crate::catalogue::items) fn bulb(r: f32) -> Icing {
    let mut w = Icing::new();
    w.block(
        TURQUOISE,
        [0.7 * r, 0.9 * r, 0.7 * r],
        [0.0, -0.40 * r, 0.0],
    );
    w.set(&knob(Coat::Bulb, r), [0.0, -1.65 * r, 0.0], id_quat());
    w
}

/// A pennant hanging from the origin, `wide` across and `long`.
pub(in crate::catalogue::items) fn pennant(coat: Coat, wide: f32, long: f32) -> Icing {
    let mut w = Icing::new();
    w.sheet(
        coat,
        &[[-wide / 2.0, 0.0], [0.0, -long], [wide / 2.0, 0.0]],
        0.0,
    );
    w
}

/// The pennants of a string of them.
pub(in crate::catalogue::items) fn pennants(wide: f32, long: f32) -> Vec<Icing> {
    [
        Hue::Coral,
        Hue::White,
        Hue::Turquoise,
        Hue::Lemon,
        Hue::Rose,
        Hue::White,
    ]
    .map(|hue| pennant(Coat::Paint(hue), wide, long))
    .to_vec()
}

/// A lamp of the promenade on `foot`, `high` to its middle globe: a slender
/// fluted post, two arms that curl like a wave, three globes of milk glass.
/// The middle one is a lamp if `over` says how high it stands over what it
/// lights.
pub(in crate::catalogue::items) fn lamp_post(
    foot: [f32; 3],
    high: f32,
    yaw: f32,
    over: Option<f32>,
) -> Vec<Generator> {
    let line = [
        (0.0, 0.0),
        (0.19, 0.0),
        (0.19, 0.10),
        (0.13, 0.16),
        (0.10, 0.42),
        (0.125, 0.50),
        (0.060, 0.60),
        (0.045, high - 0.42),
        (0.085, high - 0.36),
        (0.050, high - 0.28),
        (0.11, high - 0.17),
        (0.0, high - 0.17),
    ];
    let mut w = Icing::new();
    let mut arm = Icing::new();
    let path = [
        [0.02, high - 0.72],
        [0.16, high - 0.80],
        [0.32, high - 0.74],
        [0.40, high - 0.58],
        [0.40, high - 0.43],
    ];
    arm.strap(TURQUOISE, &path, [0.050, 0.038], 0.045, 0.0);
    let curl = [
        [0.04, high - 0.50],
        [0.17, high - 0.52],
        [0.25, high - 0.60],
        [0.22, high - 0.68],
        [0.15, high - 0.65],
    ];
    arm.strap(TURQUOISE, &curl, [0.034, 0.022], 0.035, 0.0);
    arm.stump(
        TURQUOISE,
        [0.13, 0.07, 0.13],
        [0.40, high - 0.41, 0.0],
        quat_x(PI),
        0.5,
    );
    w.pair(&arm, [0.0; 3]);
    w.set(&knob(Coat::Gold, 0.045), [0.0, high + 0.19, 0.0], id_quat());
    let turn = quat_y(yaw);
    for e in [-1.0, 1.0] {
        w.set(
            &knob(Coat::Globe, 0.132),
            [e * 0.40, high - 0.26, 0.0],
            id_quat(),
        );
    }
    let middle = boss(
        [0.17; 3],
        [8, 12],
        plus(foot, [0.0, high, 0.0]),
        Coat::Globe,
    );
    vec![
        firm(cut_round(&line, 10, foot, WHITE)),
        match over {
            Some(over) => lit(middle, Lamp::Bulb { over }),
            None => middle,
        },
        w.part(foot, turn),
    ]
}

/// A heap of raked sand about the origin, `rx` by `rz` and `high` in its
/// middle, thin at its edge: walked over, not into.
pub(in crate::catalogue::items) fn heap([rx, rz]: [f32; 2], high: f32) -> Generator {
    cushion(
        [rx, high, rz],
        [1.0, 0.85],
        [8, 24],
        [0.0, 0.0, 0.0],
        Coat::Sand,
    )
}

/// A glass with a straw and a slice of lemon on `foot`.
pub(in crate::catalogue::items) fn lemonade(foot: [f32; 3]) -> Vec<Generator> {
    let line = [(0.0, 0.0), (0.026, 0.0), (0.034, 0.11), (0.0, 0.11)];
    let mut w = Icing::new();
    w.bar(
        Coat::Paint(Hue::Coral),
        [0.0, 0.08, 0.0],
        [0.035, 0.19, 0.0],
        0.010,
    );
    w.block_turned(
        Coat::Paint(Hue::Lemon),
        [0.055, 0.055, 0.010],
        [-0.034, 0.115, 0.0],
        quat_z(0.6),
    );
    vec![
        thrown(&line, 10, foot, Coat::Paint(Hue::Lemon)),
        w.part(foot, id_quat()),
    ]
}

/// A beach ball about the origin: gores in the colours of the season.
pub(in crate::catalogue::items) fn ball(r: f32) -> Icing {
    const GORES: usize = 8;
    let half = (PI / GORES as f32).tan() * 1.004;
    let run: Vec<[f32; 3]> = (0..=8)
        .map(|i| {
            let (s, c) = (PI * i as f32 / 8.0).sin_cos();
            [r * s, r * c, (r * s * half).max(0.001)]
        })
        .collect();
    let mut w = Icing::new();
    let hues = [
        Hue::Coral,
        Hue::White,
        Hue::Turquoise,
        Hue::White,
        Hue::Lemon,
        Hue::White,
        Hue::Sky,
        Hue::White,
    ];
    for (i, hue) in hues.into_iter().enumerate() {
        let mut gore = Icing::new();
        gore.petal(Coat::Paint(hue), &run);
        w.set(&gore, [0.0; 3], quat_y(TAU * i as f32 / GORES as f32));
    }
    w
}

/// A tin pail on the origin, `r` its rim, its bail thrown back.
pub(in crate::catalogue::items) fn pail(foot: [f32; 3], r: f32, coat: Coat) -> Vec<Generator> {
    let h = 1.9 * r;
    let mut w = Icing::new();
    let line = crate::catalogue::items::steampunk::wrought::arc([0.0; 2], r, [0.0, PI], 9);
    w.strap(Coat::Iron, &line, [0.012; 2], 0.012, 0.0);
    vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.72 * r, 0.0),
                (r, h),
                (1.07 * r, h),
                (1.07 * r, h + 0.10 * r),
                (0.93 * r, h + 0.10 * r),
                (0.70 * r, 0.30 * h),
                (0.0, 0.30 * h),
            ],
            14,
            foot,
            coat,
        ),
        w.part(plus(foot, [0.0, h + 0.05 * r, 0.0]), quat_x(-0.9)),
    ]
}

/// A flag on a pole at the origin, flying toward +X from the height 0 down:
/// `long` by `high`, its upper half in the first of the `coats`, a ripple
/// through it.
pub(in crate::catalogue::items) fn flag(long: f32, high: f32, coats: [Coat; 2]) -> Icing {
    const FOLDS: usize = 6;
    let step = long / FOLDS as f32;
    let z = |i: usize| 0.075 * long * (1.35 * i as f32).sin() * (0.25 + i as f32 / FOLDS as f32);
    let y = |i: usize| -0.030 * long * (i as f32 / FOLDS as f32).powi(2);
    let mut w = Icing::new();
    for i in 0..FOLDS {
        let [a, b] = [
            [step * i as f32, y(i), z(i)],
            [step * (i + 1) as f32, y(i + 1), z(i + 1)],
        ];
        let run = Vec3::from(b) - Vec3::from(a);
        let long = run.length() + 0.004;
        for (k, coat) in coats.into_iter().enumerate() {
            let [top, foot] = [-0.5 * high * k as f32, -0.5 * high * (k + 1) as f32];
            w.sheet_turned(
                coat,
                &[[0.0, top], [long, top], [long, foot], [0.0, foot]],
                a,
                basis(run.to_array(), [0.0, 1.0, 0.0]),
            );
        }
    }
    w
}

/// A striped skirt round something: `n` gores by turns in the two `coats`
/// that fall `fall` from the radius `r[0]` to `r[1]` about the origin, with
/// tongues `drop` deep at their edge.
pub(in crate::catalogue::items) fn skirt(
    r: [f32; 2],
    fall: f32,
    n: usize,
    drop: f32,
    coats: [Coat; 2],
) -> Icing {
    let half = (PI / n as f32).tan() * 1.003;
    let gore = |coat: Coat| {
        let run = [0.0, 0.5, 1.0].map(|t: f32| {
            let out = r[0] + (r[1] - r[0]) * t;
            [out, -fall * t * (1.35 - 0.35 * t), out * half]
        });
        // The upper half runs on a little under the lower, or light shows in
        // the fold.
        let [a, m, b] = run;
        let on = |k: usize| m[k] + (m[k] - a[k]) * 0.012;
        let mut w = Icing::new();
        w.petal(coat, &[a, [on(0), on(1), on(2)]]);
        w.petal(coat, &[m, b]);
        w.set(
            &scallops(2.0 * r[1] * half, drop, 1, [coat; 2]),
            [r[1], -fall + 0.002, 0.0],
            quat_y(-FRAC_PI_2),
        );
        w
    };
    let mut pair = Icing::new();
    pair.set(&gore(coats[0]), [0.0; 3], id_quat());
    pair.set(&gore(coats[1]), [0.0; 3], quat_y(TAU / n as f32));
    let mut w = Icing::new();
    w.round(&pair, n / 2, 0.0);
    w
}

/// A bench of the promenade on the origin, `long`, its back toward +Z: white
/// slats between two sides that curl like waves.
pub(in crate::catalogue::items) fn bench(long: f32) -> Icing {
    let mut w = Icing::new();
    for i in 0..4 {
        w.block(
            WHITE,
            [long, 0.030, 0.095],
            [0.0, 0.445, -0.19 + 0.115 * i as f32],
        );
    }
    for i in 1..4 {
        w.block_turned(
            WHITE,
            [long, 0.085, 0.028],
            [0.0, 0.565 + 0.112 * i as f32, 0.225 + 0.028 * i as f32],
            quat_x(0.24),
        );
    }
    let mut end = Icing::new();
    let foot = [
        [0.23, 0.0],
        [0.20, 0.22],
        [0.10, 0.40],
        [-0.16, 0.42],
        [-0.25, 0.26],
        [-0.22, 0.0],
    ];
    end.strap(TURQUOISE, &foot, [0.050, 0.050], 0.055, 0.0);
    let arm = [
        [0.33, 0.98],
        [0.25, 0.72],
        [0.10, 0.655],
        [-0.12, 0.66],
        [-0.25, 0.63],
        [-0.29, 0.54],
        [-0.23, 0.47],
        [-0.16, 0.52],
    ];
    end.strap(TURQUOISE, &arm, [0.050, 0.036], 0.055, 0.0);
    for e in [-1.0, 1.0] {
        // The drawing's X is the bench's depth.
        w.set(
            &end,
            [e * (long / 2.0 - 0.06), 0.0, 0.0],
            quat_y(-FRAC_PI_2),
        );
    }
    w
}

/// A paper windmill on its stick, `high` over the origin, facing the front.
pub(in crate::catalogue::items) fn pinwheel(high: f32, coats: [Coat; 2]) -> Icing {
    let r = 0.32 * high;
    let mut sail = Icing::new();
    sail.sheet(
        coats[0],
        &[
            [0.0, 0.0],
            [0.30 * r, 0.62 * r],
            [0.0, r],
            [-0.05 * r, 0.5 * r],
        ],
        -0.006,
    );
    sail.sheet(
        coats[1],
        &[[0.0, 0.0], [0.62 * r, 0.42 * r], [0.30 * r, 0.62 * r]],
        -0.012,
    );
    let mut w = Icing::new();
    w.dialled(&sail, 6);
    w.block(Coat::Gold, [0.18 * r, 0.18 * r, 0.03], [0.0, 0.0, -0.014]);
    let mut all = Icing::new();
    all.set(&w, [0.0, high - r, -0.012], id_quat());
    all.bar(WHITE, [0.0; 3], [0.0, high - r, 0.0], 0.016);
    all
}
