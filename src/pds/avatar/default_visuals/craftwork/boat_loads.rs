//! What the longship, the junk and the scow carry and wear, beside the
//! [`load`](super::load)s they share with the sloop: each a drawing that
//! stands on `y = 0` about its own middle, at the size it has on a boat about
//! three metres long. The same rules hold: three or four coats a load, shared
//! within a voyage, and every piece touches the next.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::spin::{Spin, SpinTerm};
use crate::pds::types::Fp;

use super::load::Kit;
use super::{Coat, UPRIGHT, Work, along, bound, faced, fp4, ropework, stock};

pub(crate) const FOX: Coat = Coat::new([0.46, 0.215, 0.085], 0.95);
pub(crate) const PELT: Coat = Coat::new([0.30, 0.17, 0.085], 0.95);
const AMBER: Coat = Coat::new([0.85, 0.42, 0.04], 0.25);
const SOAPSTONE: Coat = Coat::new([0.34, 0.37, 0.35], 0.75);
const CLAY: Coat = Coat::new([0.58, 0.27, 0.13], 0.90);
const STRAW: Coat = Coat::new([0.62, 0.46, 0.20], 0.95);
const LEAF: Coat = Coat::new([0.13, 0.26, 0.06], 0.90);
const ROSE: Coat = Coat::new([0.66, 0.08, 0.10], 0.80);
const GOLD: Coat = Coat::new([0.88, 0.60, 0.08], 0.70);
const CRUST: Coat = Coat::new([0.38, 0.14, 0.045], 0.45);
const BREAD: Coat = Coat::new([0.62, 0.36, 0.13], 0.85);
const HORN: Coat = Coat::new([0.20, 0.14, 0.09], 0.50);

const DOWN: f32 = PI;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn turned_over() -> crate::pds::types::Fp4 {
    fp4(Quat::from_rotation_x(DOWN))
}

/// A share from 0 to 1 that hops about with `i`.
fn hop(i: usize) -> f32 {
    (i as f32 * 0.618_034 + 0.31).fract()
}

/// Flat pieces laid on a face that is not flat, piece by piece, as
/// [`device::laid`](super::device::laid) lays a mood's figure: `on` says where
/// the point `[across, up]` lies and which way the face looks there.
fn laid(
    pieces: &[Vec<[f32; 2]>],
    coat: Coat,
    half: f32,
    on: impl Fn([f32; 2]) -> (Vec3, Vec3),
) -> Work {
    let mut w = Work::new();
    for piece in pieces {
        let n = piece.len() as f32;
        let middle = [0, 1].map(|k| piece.iter().map(|p| p[k]).sum::<f32>() / n);
        let (at, out) = on(middle.map(|m| m * half));
        let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
        let outline: Vec<[f32; 2]> = piece
            .iter()
            .map(|p| [0, 1].map(|k| (p[k] - middle[k]) * half))
            .collect();
        w.sheet_turned(coat, &outline, at.to_array(), faced(up, out));
    }
    w
}

/// A wyrm that lies in a ring and bites its tail, four lozenges in its lap,
/// `half` across from its middle to its edge.
pub(crate) fn wyrm(coat: Coat, half: f32, on: impl Fn([f32; 2]) -> (Vec3, Vec3)) -> Work {
    let polar = |r: f32, a: f32| [r * a.cos(), r * a.sin()];
    const N: usize = 13;
    // From behind the jaws round to the tip of the tail within them.
    let a = |i: usize| 1.05 - (TAU - 0.62) * i as f32 / N as f32;
    let thick = |i: usize| {
        let t = i as f32 / N as f32;
        0.055 + 0.125 * (1.0 - t).powf(0.7)
    };
    let mut o: Vec<Vec<[f32; 2]>> = (0..N)
        .map(|i| {
            let (b, c) = (i, i + 1);
            vec![
                polar(0.74 - thick(b), a(b)),
                polar(0.74 - thick(c), a(c)),
                polar(0.74 + thick(c), a(c)),
                polar(0.74 + thick(b), a(b)),
            ]
        })
        .collect();
    // The head, along the ring from where the neck ends: a brow, two jaws
    // agape round the tip of the tail, and a crest.
    let (c, d) = (1.05f32.cos(), 1.05f32.sin());
    let at = |along: f32, out: f32| {
        [
            0.74 * c - d * along + c * out,
            0.74 * d + c * along + d * out,
        ]
    };
    o.push(vec![
        at(-0.10, 0.05),
        at(0.00, 0.23),
        at(0.17, 0.29),
        at(0.36, 0.20),
        at(0.60, 0.17),
        at(0.57, 0.06),
        at(0.30, 0.05),
    ]);
    o.push(vec![
        at(-0.10, 0.02),
        at(0.28, 0.00),
        at(0.50, -0.16),
        at(0.42, -0.23),
        at(0.18, -0.21),
        at(0.00, -0.19),
    ]);
    o.push(vec![at(0.02, 0.20), at(-0.26, 0.44), at(0.16, 0.27)]);
    o.push(vec![at(-0.12, 0.17), at(-0.36, 0.30), at(-0.02, 0.20)]);
    for i in 0..4 {
        let t = i as f32 * FRAC_PI_2;
        o.push(vec![
            polar(0.09, t),
            polar(0.20, t - 0.6),
            polar(0.40, t),
            polar(0.20, t + 0.6),
        ]);
    }
    laid(&o, coat, half, on)
}

/// A garland of leaves with flowers on it, from `a` to `b`, hanging `sag`.
pub(crate) fn garland(a: Vec3, b: Vec3, sag: f32, n: usize, k: f32) -> Work {
    let line = ropework::slack(a, b, sag, n);
    let mut w = Work::new();
    for (i, pair) in line.windows(2).enumerate() {
        let way = pair[1] - pair[0];
        let thick = 0.017 * k - 0.002 * (i % 2) as f32;
        w.rod(
            LEAF,
            (pair[0] - way * 0.04).to_array(),
            (pair[1] + way * 0.04).to_array(),
            thick,
            0.0,
        );
        let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
        for (t, coat) in [(0.25f32, ROSE), (0.75, [stock::LIME, GOLD][i % 2])] {
            let out = (side * (hop(i * 2) - 0.5) + v(0.0, 0.35, 0.0)).normalize_or(Vec3::Y);
            let at = pair[0].lerp(pair[1], t) + out * thick * 0.6;
            w.drum(
                coat,
                [0.023 * k, 0.026 * k],
                at.to_array(),
                along(out),
                0.35,
            );
        }
    }
    w
}

/// Pelts rolled and stacked, three of them, each of another beast.
pub(crate) fn furs(cord: Coat) -> Work {
    let mut w = Work::new();
    let across = along(Vec3::X);
    let r = 0.052;
    for (i, (coat, at)) in [
        (PELT, v(0.0, r, -r * 0.98)),
        (FOX, v(0.008, r, r * 0.98)),
        (stock::LIME, v(-0.006, r * 2.62, 0.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let long = 0.25 - 0.012 * i as f32;
        w.drum(coat, [r, long], at.to_array(), across, 0.0).drum(
            cord,
            [r + 0.003, 0.014],
            (at + Vec3::X * 0.03).to_array(),
            across,
            0.0,
        );
        // The brush of it hangs out at the end.
        let tail = [
            at + v(long * 0.48, 0.01, 0.0),
            at + v(long * 0.48 + 0.035, -0.010, 0.012),
            at + v(long * 0.48 + 0.045, -0.055 + 0.01 * i as f32, 0.02),
        ];
        w.line(coat, &tail, 0.015);
    }
    w
}

/// A pelt laced into a drying frame, leaning on its prop.
pub(crate) fn stretched(wood: Coat, coat: Coat) -> Work {
    let mut flat = Work::new();
    let [w2, h] = [0.150f32, 0.360f32];
    for x in [-w2, w2] {
        flat.line(
            wood,
            &[v(x * 1.06, 0.0, 0.0), v(x * 0.94, h + 0.03, 0.0)],
            0.010,
        );
    }
    for y in [0.045, h - 0.005] {
        flat.line(wood, &[v(-w2 - 0.03, y, 0.0), v(w2 + 0.03, y, 0.0)], 0.009);
    }
    let hide = [
        [-0.036, 0.075],
        [0.0, 0.060],
        [0.036, 0.075],
        [0.074, 0.074],
        [0.120, 0.062],
        [0.096, 0.115],
        [0.080, 0.190],
        [0.094, 0.255],
        [0.124, 0.320],
        [0.068, 0.300],
        [0.030, 0.312],
        [0.018, 0.345],
        [-0.018, 0.345],
        [-0.030, 0.312],
        [-0.068, 0.300],
        [-0.124, 0.320],
        [-0.094, 0.255],
        [-0.080, 0.190],
        [-0.096, 0.115],
        [-0.120, 0.062],
        [-0.074, 0.074],
    ];
    flat.sheet(coat, &hide, 0.0);
    // Laced to the frame at its paws and its head.
    for (a, b) in [
        ([-0.112, 0.070], [-0.155, 0.045]),
        ([0.112, 0.070], [0.155, 0.045]),
        ([-0.116, 0.310], [-0.143, 0.352]),
        ([0.116, 0.310], [0.143, 0.352]),
        ([0.0, 0.335], [0.0, 0.356]),
        ([0.0, 0.070], [0.0, 0.045]),
        ([0.084, 0.200], [0.150, 0.195]),
        ([-0.084, 0.200], [-0.150, 0.195]),
    ] {
        flat.line(
            stock::HEMP,
            &[v(a[0], a[1], 0.0), v(b[0], b[1], 0.0)],
            0.0035,
        );
    }
    let mut w = Work::new();
    let lean = Quat::from_rotation_x(-0.22);
    w.put(&flat, Vec3::ZERO, lean);
    let head = lean * v(0.0, h - 0.005, -0.006);
    w.line(wood, &[head, v(0.0, 0.006, -0.20)], 0.008);
    w
}

/// An open cask heaped with amber.
pub(crate) fn amber(kit: &Kit) -> Work {
    let [r, h] = [0.070f32, 0.115f32];
    let mut w = Work::new();
    w.drum(kit.wood, [r, h], [0.0, h / 2.0, 0.0], turned_over(), 0.14);
    for y in [0.25, 0.80] {
        w.drum(
            kit.dark,
            [r * (0.90 + 0.13 * y), 0.012],
            [0.0, y * h, 0.0],
            UPRIGHT,
            0.0,
        );
    }
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let out = r * 0.62 * (i as f32 / 8.0).sqrt();
        let at = v(out * a.cos(), h + 0.012 - 0.18 * out, out * a.sin());
        let turn = fp4(Quat::from_rotation_y(a) * Quat::from_rotation_x(0.6 * hop(i)));
        let size = [0.040, 0.034, 0.034].map(|s| s * (0.8 + 0.4 * hop(i + 3)));
        w.block_turned(AMBER, size, at.to_array(), turn);
    }
    w
}

/// A tower of soapstone bowls, the top one askew.
pub(crate) fn bowls() -> Work {
    let mut w = Work::new();
    let mut y = 0.0;
    for (i, r) in [0.078f32, 0.066, 0.058, 0.050].into_iter().enumerate() {
        let h = r * 0.62;
        let tilt = if i == 3 { 0.16 } else { 0.0 };
        let mut one = Work::new();
        one.drum(SOAPSTONE, [r, h], [0.0, h / 2.0, 0.0], turned_over(), 0.34)
            .drum(stock::SHADE, [r * 0.86, 0.006], [0.0, h, 0.0], UPRIGHT, 0.0)
            .block(SOAPSTONE, [r * 2.36, 0.013, 0.022], [0.0, h * 0.74, 0.0]);
        w.put(
            &one,
            Vec3::Y * y,
            Quat::from_rotation_y(i as f32 * 0.9) * Quat::from_rotation_z(tilt),
        );
        y += h * 0.52;
    }
    w
}

/// Wine jars bedded in straw in a rack, `n` of them side by side, a painted
/// band round each.
pub(crate) fn amphorae(kit: &Kit, band: Coat, n: usize) -> Work {
    let pitch = 0.098;
    let wide = pitch * n as f32 + 0.02;
    let mut w = Work::new();
    for z in [-0.056, 0.056] {
        w.block(kit.wood, [wide, 0.024, 0.012], [0.0, 0.085, z])
            .block(kit.wood, [wide - 0.004, 0.022, 0.012], [0.0, 0.020, z]);
    }
    for x in [-1.0f32, 1.0] {
        for z in [-0.056, 0.056] {
            let at = [x * (wide / 2.0 - 0.010), 0.045, z];
            w.block(kit.dark, [0.018, 0.13, 0.018], at);
        }
        w.block(
            kit.dark,
            [0.014, 0.020, 0.115],
            [x * (wide / 2.0 - 0.010), 0.050, 0.0],
        );
    }
    w.block(STRAW, [wide - 0.012, 0.079, 0.104], [0.0, 0.028, 0.0]);
    let mut jar = Work::new();
    jar.drum(CLAY, [0.043, 0.120], [0.0, 0.090, 0.0], turned_over(), 0.62)
        .drum(CLAY, [0.043, 0.070], [0.0, 0.185, 0.0], UPRIGHT, 0.55)
        .drum(CLAY, [0.017, 0.075], [0.0, 0.245, 0.0], UPRIGHT, 0.0)
        .drum(CLAY, [0.025, 0.014], [0.0, 0.284, 0.0], UPRIGHT, 0.0)
        .drum(
            stock::SHADE,
            [0.016, 0.004],
            [0.0, 0.292, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(band, [0.0445, 0.022], [0.0, 0.146, 0.0], UPRIGHT, 0.0);
    for e in [-1.0f32, 1.0] {
        let ear = [
            v(e * 0.014, 0.268, 0.0),
            v(e * 0.040, 0.262, 0.0),
            v(e * 0.044, 0.225, 0.0),
            v(e * 0.030, 0.192, 0.0),
        ];
        jar.line(CLAY, &ear, 0.0065);
    }
    for i in 0..n {
        let x = pitch * (i as f32 - (n as f32 - 1.0) / 2.0);
        let turn = Quat::from_rotation_x(0.05 * (hop(i) - 0.5))
            * Quat::from_rotation_y(0.5 + 1.1 * i as f32);
        w.put(&jar, v(x, 0.0, 0.0), turn);
    }
    w
}

/// A boar on the spit over a pan of embers, an apple in its mouth.
pub(crate) fn roast() -> Work {
    let iron = stock::IRON;
    let mut w = Work::new();
    let y = 0.215;
    w.block(iron, [0.17, 0.020, 0.30], [0.0, 0.030, 0.0]);
    for x in [-0.07, 0.07] {
        for z in [-0.13, 0.13] {
            w.block(iron, [0.014, 0.030, 0.014], [x, 0.012, z]);
        }
    }
    for i in 0..7 {
        let at = [0.05 * (hop(i) - 0.5) * 1.8, 0.046, -0.10 + 0.034 * i as f32];
        let turn = fp4(Quat::from_rotation_y(i as f32 * 1.3));
        let coat = if i % 2 == 0 { ROSE } else { GOLD };
        w.block_turned(coat, [0.030, 0.020, 0.075], at, turn);
    }
    for z in [-0.215f32, 0.215] {
        for x in [-1.0f32, 1.0] {
            w.line(
                iron,
                &[v(x * 0.055, 0.0, z), v(-x * 0.012, y + 0.030, z)],
                0.0065,
            );
        }
    }
    w.line(iron, &[v(0.0, y, -0.25), v(0.0, y, 0.24)], 0.0075)
        .line(
            iron,
            &[
                v(0.0, y, 0.236),
                v(0.0, y - 0.05, 0.236),
                v(0.0, y - 0.05, 0.275),
            ],
            0.006,
        );
    // The boar, its head aft where the hungry sit.
    let long = |s: f32| along(v(0.0, 0.0, s));
    w.drum(
        CRUST,
        [0.068, 0.150],
        [0.0, y - 0.004, 0.030],
        long(1.0),
        0.25,
    )
    .drum(
        CRUST,
        [0.068, 0.085],
        [0.0, y - 0.004, -0.085],
        long(-1.0),
        0.30,
    )
    .drum(
        CRUST,
        [0.049, 0.095],
        [0.0, y - 0.004, -0.165],
        long(-1.0),
        0.55,
    )
    .drum(
        CRUST,
        [0.023, 0.030],
        [0.0, y - 0.008, -0.220],
        long(-1.0),
        0.0,
    )
    .drum(
        ROSE,
        [0.020, 0.030],
        [0.0, y - 0.018, -0.240],
        along(v(0.2, 1.0, 0.0)),
        0.25,
    );
    for x in [-1.0f32, 1.0] {
        let ear = fp4(Quat::from_rotation_z(-0.5 * x));
        w.stump(
            CRUST,
            [0.030, 0.050, 0.014],
            [x * 0.030, y + 0.044, -0.140],
            ear,
            0.75,
        );
        for z in [-0.075f32, 0.075] {
            let knee = v(x * 0.060, y - 0.045, z + 0.020 * z.signum());
            w.rod(
                CRUST,
                v(x * 0.040, y - 0.020, z).to_array(),
                knee.to_array(),
                0.022,
                0.3,
            )
            .rod(
                CRUST,
                knee.to_array(),
                (knee + v(0.0, -0.022, -0.040)).to_array(),
                0.013,
                0.2,
            );
        }
    }
    w.line(
        CRUST,
        &[
            v(0.0, y + 0.02, 0.102),
            v(0.012, y + 0.05, 0.118),
            v(-0.004, y + 0.062, 0.110),
        ],
        0.006,
    );
    w
}

/// A board on trestles with a loaf, a cheese, a jug and a drinking horn.
pub(crate) fn table(kit: &Kit, bright: Coat) -> Work {
    let [wide, y, deep] = [0.26f32, 0.125f32, 0.13f32];
    let mut w = Work::new();
    w.block(kit.pale, [wide, 0.014, deep], [0.0, y, 0.0]);
    for x in [-0.09f32, 0.09] {
        for z in [-1.0f32, 1.0] {
            w.line(
                kit.dark,
                &[v(x, 0.0, z * 0.055), v(x, y - 0.004, -z * 0.018)],
                0.007,
            );
        }
    }
    let top = y + 0.007;
    // The cheese, a wedge gone.
    let mut cut: Vec<[f32; 2]> = vec![[0.0, 0.0]];
    cut.extend((0..=9).map(|i| {
        let a = 0.5 + (TAU - 1.0) * i as f32 / 9.0;
        [0.042 * a.cos(), 0.042 * a.sin()]
    }));
    let flat = fp4(Quat::from_rotation_x(-FRAC_PI_2));
    for h in [0.004, 0.012, 0.020, 0.028] {
        w.sheet_turned(GOLD, &cut, [0.035, top + h, -0.012], flat);
    }
    w.drum(
        GOLD,
        [0.036, 0.026],
        [0.033, top + 0.013, -0.012],
        UPRIGHT,
        0.0,
    );
    w.drum(
        BREAD,
        [0.032, 0.090],
        [-0.060, top + 0.018, 0.028],
        along(v(1.0, 0.0, 0.3)),
        0.3,
    );
    w.drum(
        CLAY,
        [0.026, 0.060],
        [-0.085, top + 0.028, -0.028],
        UPRIGHT,
        0.35,
    )
    .drum(
        CLAY,
        [0.021, 0.016],
        [-0.085, top + 0.062, -0.028],
        turned_over(),
        0.2,
    )
    .line(
        CLAY,
        &[
            v(-0.068, top + 0.055, -0.028),
            v(-0.050, top + 0.045, -0.028),
            v(-0.062, top + 0.018, -0.028),
        ],
        0.005,
    );
    w.put(
        &horn(bright),
        v(0.095, top, 0.022),
        Quat::from_rotation_y(0.5),
    );
    w
}

/// A drinking horn in its stand.
pub(crate) fn horn(bright: Coat) -> Work {
    let mut w = Work::new();
    let run: Vec<[f32; 4]> = (0..6)
        .map(|i| {
            let a = 0.15 + i as f32 * 0.36;
            let r = 0.075;
            let [z, y] = [0.040 - r * a.sin(), 0.095 - r * (1.0 - a.cos()) - 0.012];
            [0.0, y, z, 0.024 - 0.0038 * i as f32]
        })
        .collect();
    w.cane(HORN, &run);
    let [a, b] = [run[0], run[1]].map(|p| v(p[0], p[1], p[2]));
    let way = (a - b).normalize();
    w.drum(bright, [0.027, 0.014], a.to_array(), along(way), 0.0)
        .drum(
            stock::LIME,
            [0.022, 0.010],
            (a + way * 0.008).to_array(),
            along(way),
            0.0,
        );
    let tip = run[5];
    w.drum(
        bright,
        [0.008, 0.014],
        [tip[0], tip[1], tip[2]],
        UPRIGHT,
        0.4,
    );
    // Two feet under its belly.
    let belly = v(run[2][0], run[2][1], run[2][2]);
    for x in [-1.0f32, 1.0] {
        w.line(bright, &[belly, v(x * 0.024, 0.0, belly.z + 0.014)], 0.005);
    }
    w.line(bright, &[belly, v(0.0, 0.0, belly.z - 0.030)], 0.005);
    w
}

/// A nanny goat, `up` on her hind legs with her forefeet on a ledge that is
/// 0.13 over the floor, or standing on all four.
pub(crate) fn goat(coat: Coat, patch: Coat, up: bool) -> Work {
    let mut body = Work::new();
    // Drawn standing, her hips over the origin, looking along +Z.
    let long = |s: f32| along(v(0.0, 0.0, s));
    body.drum(coat, [0.050, 0.110], [0.0, 0.0, 0.050], long(1.0), 0.10)
        .drum(patch, [0.052, 0.070], [0.0, 0.0, -0.005], long(-1.0), 0.18)
        .drum(coat, [0.047, 0.050], [0.0, 0.003, 0.125], long(1.0), 0.35);
    let neck = [
        v(0.0, 0.012, 0.120),
        v(0.0, 0.075, 0.165),
        v(0.0, 0.105, 0.172),
    ];
    body.rod(coat, neck[0].to_array(), neck[2].to_array(), 0.034, 0.35);
    let head = v(0.0, 0.112, 0.182);
    let face = v(0.0, -0.42, 1.0).normalize();
    body.drum(
        coat,
        [0.026, 0.072],
        (head + face * 0.018).to_array(),
        along(face),
        0.40,
    )
    .drum(
        patch,
        [0.0165, 0.012],
        (head + face * 0.056).to_array(),
        along(face),
        0.0,
    );
    let beard = head + face * 0.040 - Vec3::Y * 0.028;
    body.stump(
        coat,
        [0.012, 0.042, 0.016],
        beard.to_array(),
        turned_over(),
        0.8,
    );
    for x in [-1.0f32, 1.0] {
        body.stump(
            patch,
            [0.013, 0.044, 0.020],
            (head + v(x * 0.034, 0.006, -0.010)).to_array(),
            along(v(x, -0.15, -0.2)),
            0.6,
        );
        let horn = [
            [x * 0.012, 0.020, -0.004, 0.0080],
            [x * 0.018, 0.052, -0.020, 0.0065],
            [x * 0.026, 0.066, -0.048, 0.0035],
        ]
        .map(|p| [head.x + p[0], head.y + p[1], head.z + p[2], p[3]]);
        body.cane(HORN, &horn);
        let eye = head + v(x * 0.022, 0.006, 0.014);
        body.block(stock::SHADE, [0.008, 0.008, 0.010], eye.to_array());
    }
    body.stump(
        coat,
        [0.016, 0.040, 0.010],
        [0.0, 0.046, -0.042],
        fp4(Quat::from_rotation_x(-0.5)),
        0.5,
    );
    let mut w = Work::new();
    let hip = v(0.0, 0.125, 0.0);
    let lean = if up {
        Quat::from_rotation_x(-0.62)
    } else {
        Quat::IDENTITY
    };
    w.put(&body, hip, lean);
    let shoulder = hip + lean * v(0.0, -0.010, 0.118);
    for x in [-1.0f32, 1.0] {
        let hind = hip + v(x * 0.028, -0.010, -0.018);
        w.rod(coat, hind.to_array(), [hind.x, 0.060, -0.032], 0.021, 0.45)
            .rod(
                coat,
                [hind.x, 0.064, -0.032],
                [hind.x, 0.006, -0.022],
                0.011,
                0.1,
            )
            .block(HORN, [0.020, 0.026, 0.024], [hind.x, 0.001, -0.020]);
        let from = shoulder + v(x * 0.026, 0.0, 0.0);
        let hoof = if up {
            v(from.x, 0.137, from.z + 0.060)
        } else {
            v(from.x, 0.007, from.z + 0.004)
        };
        w.rod(coat, from.to_array(), hoof.to_array(), 0.016, 0.4)
            .block(
                HORN,
                [0.020, 0.014, 0.024],
                (hoof + v(0.0, 0.0, 0.003)).to_array(),
            );
    }
    // A bell, for she wanders.
    let throat = hip + lean * v(0.0, 0.040, 0.158);
    w.drum(
        stock::BRASS,
        [0.014, 0.024],
        throat.to_array(),
        UPRIGHT,
        0.4,
    );
    w
}

/// An upright loom with a banded cloth half woven on it and its warp held
/// down by rings of clay.
pub(crate) fn loom(wood: Coat, bands: [Coat; 3]) -> Work {
    let [wide, high] = [0.30f32, 0.400f32];
    let mut flat = Work::new();
    for x in [-1.0f32, 1.0] {
        flat.line(
            wood,
            &[v(x * wide / 2.0, -0.020, 0.0), v(x * wide / 2.0, high, 0.0)],
            0.0115,
        );
    }
    flat.line(
        wood,
        &[
            v(-wide / 2.0 - 0.03, high - 0.018, 0.012),
            v(wide / 2.0 + 0.03, high - 0.018, 0.012),
        ],
        0.0125,
    )
    .line(
        wood,
        &[
            v(-wide / 2.0 - 0.01, 0.145, 0.008),
            v(wide / 2.0 + 0.01, 0.145, 0.008),
        ],
        0.008,
    );
    let cloth = wide - 0.050;
    let mut y = high - 0.022;
    for (i, h) in [0.050f32, 0.020, 0.034, 0.020, 0.050, 0.016, 0.022]
        .into_iter()
        .enumerate()
    {
        let coat = bands[[0, 1, 2, 1, 0, 2, 1][i]];
        flat.block(
            coat,
            [cloth - 0.002 * (i % 2) as f32, h + 0.008, 0.010],
            [0.0, y - h / 2.0, 0.016],
        );
        y -= h;
    }
    for i in 0..7 {
        let x = cloth * (i as f32 / 6.0 - 0.5) * 0.92;
        flat.block(
            stock::LIME,
            [0.005, y - 0.034, 0.005],
            [x, (y + 0.050) / 2.0, 0.016],
        )
        .drum(
            CLAY,
            [0.017, 0.013],
            [x, 0.048, 0.016],
            along(v(0.35 * (hop(i) - 0.5), 0.0, 1.0)),
            0.0,
        );
    }
    let mut w = Work::new();
    let lean = Quat::from_rotation_x(-0.12);
    w.put(&flat, Vec3::ZERO, lean);
    for x in [-1.0f32, 1.0] {
        let top = lean * v(x * wide / 2.0, high * 0.86, -0.006);
        w.line(wood, &[top, v(x * wide / 2.0, -0.016, -0.156)], 0.008);
    }
    w
}

/// A cradle on rockers, a blanket tucked in it and a small head on the
/// pillow.
pub(crate) fn cradle(kit: &Kit, blanket: Coat) -> Work {
    let [wide, high, long] = [0.115f32, 0.078f32, 0.200f32];
    let y = 0.030;
    let mut w = Work::new();
    w.block(kit.pale, [wide, 0.012, long], [0.0, y + 0.006, 0.0]);
    for x in [-1.0f32, 1.0] {
        let lean = fp4(Quat::from_rotation_z(-0.16 * x));
        let side = [x * (wide / 2.0 + 0.002), y + high / 2.0, 0.0];
        w.block_turned(kit.wood, [0.010, high, long], side, lean);
    }
    for (z, h) in [(-0.5f32, 0.135f32), (0.5, 0.090)] {
        let end = [
            [-wide * 0.52, 0.0],
            [wide * 0.52, 0.0],
            [wide * 0.62, h * 0.72],
            [wide * 0.28, h * 0.92],
            [0.0, h],
            [-wide * 0.28, h * 0.92],
            [-wide * 0.62, h * 0.72],
        ];
        for off in [-0.003, 0.003] {
            w.sheet(
                kit.wood,
                &end.map(|p| [p[0], p[1] + y - 0.002]),
                z * long + off,
            );
        }
        let rocker: Vec<Vec3> = (-2..=2)
            .map(|i| {
                let x = i as f32 * 0.044;
                v(x, 0.008 + 2.6 * x * x, z * (long - 0.030))
            })
            .collect();
        for pair in rocker.windows(2) {
            w.strip(kit.dark, [pair[0], pair[1]], [0.018, 0.014], Vec3::Y);
        }
        w.block(
            kit.dark,
            [0.030, 0.026, 0.012],
            [0.0, 0.022, z * (long - 0.030)],
        );
    }
    w.block(
        blanket,
        [wide * 0.98, 0.050, long * 0.66],
        [0.0, y + 0.052, long * 0.14],
    )
    .block(
        stock::LIME,
        [wide * 1.00, 0.016, 0.034],
        [0.0, y + 0.074, -long * 0.16],
    )
    .block(
        stock::LIME,
        [wide * 0.80, 0.030, 0.050],
        [0.0, y + 0.050, -long * 0.36],
    )
    .drum(
        BREAD,
        [0.024, 0.036],
        [0.0, y + 0.078, -long * 0.33],
        along(v(0.0, 0.3, 1.0)),
        0.25,
    );
    w
}

/// A dog asleep, its nose on its paws.
pub(crate) fn dog(coat: Coat, patch: Coat) -> Work {
    let mut w = Work::new();
    let long = |s: f32| along(v(0.0, 0.0, s));
    w.drum(coat, [0.052, 0.120], [0.0, 0.044, -0.020], long(1.0), 0.18)
        .drum(
            patch,
            [0.054, 0.060],
            [0.0, 0.044, -0.075],
            long(-1.0),
            0.35,
        )
        .drum(coat, [0.036, 0.060], [0.0, 0.052, 0.060], long(1.0), 0.15)
        .drum(patch, [0.030, 0.052], [0.0, 0.047, 0.105], long(1.0), 0.30)
        .drum(coat, [0.018, 0.040], [0.0, 0.036, 0.140], long(1.0), 0.20)
        .block(stock::SHADE, [0.012, 0.009, 0.008], [0.0, 0.043, 0.162]);
    for x in [-1.0f32, 1.0] {
        w.line(
            coat,
            &[v(x * 0.034, 0.016, 0.040), v(x * 0.026, 0.012, 0.150)],
            0.0125,
        )
        .line(
            coat,
            &[v(x * 0.040, 0.022, -0.080), v(x * 0.056, 0.012, -0.020)],
            0.017,
        )
        .stump(
            patch,
            [0.012, 0.040, 0.026],
            [x * 0.030, 0.050, 0.092],
            fp4(Quat::from_rotation_z(PI - 0.35 * x)),
            0.4,
        );
    }
    let tail = [
        v(0.0, 0.030, -0.100),
        v(0.045, 0.014, -0.130),
        v(0.090, 0.012, -0.095),
    ];
    w.line(coat, &tail, 0.012);
    w
}

/// A chequered board on a low stand with a king and his men, a game half
/// played.
pub(crate) fn game(kit: &Kit, men: Coat) -> Work {
    let mut w = Work::new();
    let y = 0.085;
    w.block(kit.dark, [0.150, 0.014, 0.150], [0.0, y, 0.0])
        .block(
            kit.wood,
            [0.100, y - 0.002, 0.100],
            [0.0, y / 2.0 - 0.001, 0.0],
        );
    let step = 0.027;
    for i in 0..5usize {
        for j in 0..5usize {
            if (i + j) % 2 == 0 {
                let at = [(i as f32 - 2.0) * step, y + 0.007, (j as f32 - 2.0) * step];
                w.block(kit.pale, [step, 0.006, step], at);
            }
        }
    }
    for (i, j, tall, coat) in [
        (2, 2, 0.034, stock::BRASS),
        (1, 2, 0.022, stock::LIME),
        (3, 1, 0.022, stock::LIME),
        (2, 3, 0.022, stock::LIME),
        (0, 1, 0.022, men),
        (4, 3, 0.022, men),
        (0, 4, 0.022, men),
        (3, 4, 0.022, men),
    ] {
        let at = [
            (i as f32 - 2.0) * step,
            y + 0.003 + tall / 2.0,
            (j as f32 - 2.0) * step,
        ];
        w.drum(coat, [0.0085, tall], at, UPRIGHT, 0.45);
    }
    w
}

/// `n` oars laid up along +Z on two crutches, blades by turns fore and aft.
pub(crate) fn sweeps(shaft: Coat, blade: Coat, crutch: Coat, long: f32, n: usize) -> Work {
    let mut w = Work::new();
    let y = 0.150;
    let wide = 0.030 * n as f32;
    for z in [-0.24f32, 0.24] {
        for x in [-1.0f32, 1.0] {
            w.line(
                crutch,
                &[
                    v(x * 0.030, 0.0, z * long),
                    v(x * (wide / 2.0 + 0.012), y + 0.035, z * long),
                ],
                0.009,
            );
        }
        w.block(
            crutch,
            [wide + 0.040, 0.018, 0.022],
            [0.0, y - 0.022, z * long],
        );
    }
    for i in 0..n {
        let x = 0.030 * (i as f32 - (n as f32 - 1.0) / 2.0);
        let up = y - 0.002 + 0.006 * (i % 2) as f32;
        let way = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let at = |t: f32| v(x + 0.006 * way * t, up, way * long * t);
        w.line(shaft, &[at(-0.48), at(0.50)], 0.0115);
        let end = [at(0.36), at(0.50)];
        w.strip(blade, end, [0.054, 0.009], v(0.8, 1.0, 0.0));
    }
    w
}

// ------------------------------------------------------ with less of it

// ------------------------------------------------------------ on the junk

/// A flat piece of cloth with its corners at `points`, which lie in one plane
/// or so near it that nobody can tell.
pub(crate) fn facet(w: &mut Work, coat: Coat, points: &[Vec3]) {
    let n = points.len();
    let middle = points.iter().sum::<Vec3>() / n as f32;
    // The normal of the whole outline.
    let normal = (0..n)
        .map(|i| (points[i] - middle).cross(points[(i + 1) % n] - middle))
        .sum::<Vec3>()
        .normalize_or(Vec3::X);
    let across = (points[1] - points[0])
        .reject_from_normalized(normal)
        .normalize_or(normal.any_orthonormal_vector());
    let up = normal.cross(across);
    let outline: Vec<[f32; 2]> = points
        .iter()
        .map(|p| [(*p - middle).dot(across), (*p - middle).dot(up)])
        .collect();
    w.sheet_turned(coat, &outline, middle.to_array(), faced(up, normal));
}

/// `what`, drawn about the point it hangs from, swinging there a little.
pub(crate) fn flying(what: &Work, at: Vec3) -> Vec<Generator> {
    let mut parts = bound(std::slice::from_ref(what));
    for part in &mut parts {
        part.transform.translation.0 = at.to_array();
        part.spin = Some(Spin {
            terms: vec![SpinTerm::Wobble {
                amplitude: Fp(11.0),
                period: Fp(3.1),
            }],
            ..Default::default()
        });
    }
    parts
}

/// The cord a streamer hangs by, from the origin to its mouth.
fn leash(w: &mut Work, to: Vec3) {
    // It begins inside the spar, or it would only just not touch it.
    w.line(stock::HEMP, &[to * -0.14, to], 0.004);
}

/// A paper carp that swims in the wind astern of the peak, `long` from its
/// mouth to its tail.
pub(crate) fn carp(coat: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let at = |t: f32| {
        let bend = 0.05 * long * (t * 5.0).sin();
        v(
            bend,
            -0.10 * long - 0.22 * long * t,
            -0.08 * long - 0.92 * long * t,
        )
    };
    leash(&mut w, at(0.0));
    // How far along, how fat, and what it is painted.
    const N: usize = 7;
    let fat = [0.105f32, 0.125, 0.130, 0.120, 0.098, 0.070, 0.045, 0.028];
    for i in 0..N {
        let (a, b) = (at(i as f32 * 0.115), at((i + 1) as f32 * 0.115));
        let [r0, r1] = [fat[i], fat[i + 1]].map(|r| r * long);
        // Drawn from its thicker end, which is what a drum narrows from.
        let (from, to, r, thin) = if r0 >= r1 {
            (a, b, r0, 1.0 - r1 / r0)
        } else {
            (b, a, r1, 1.0 - r0 / r1)
        };
        let paint = match i {
            0 => stock::LIME,
            _ if i % 2 == 1 => coat,
            _ => coat.shade(0.72),
        };
        let lap = (to - from) * 0.05;
        w.rod(
            paint,
            (from - lap).to_array(),
            (to + lap).to_array(),
            r,
            thin,
        );
    }
    w.drum(
        stock::SHADE,
        [0.085 * long, 0.006],
        (at(0.0) + v(0.0, 0.0, 0.002)).to_array(),
        along(at(0.0) - at(0.1)),
        0.0,
    );
    for side in [-1.0f32, 1.0] {
        let eye = at(0.075) + v(side * 0.108 * long, 0.045 * long, 0.0);
        let out = along(v(side, 0.35, 0.0));
        w.drum(stock::LIME, [0.040 * long, 0.012], eye.to_array(), out, 0.0)
            .drum(
                stock::SHADE,
                [0.021 * long, 0.018],
                eye.to_array(),
                out,
                0.0,
            );
        let fin = at(0.33) + v(side * 0.08 * long, -0.05 * long, 0.0);
        facet(
            &mut w,
            stock::LIME,
            &[
                fin,
                fin + v(side * 0.10, -0.05, -0.05) * long,
                fin + v(side * 0.03, -0.04, -0.17) * long,
            ],
        );
    }
    let back = at(0.42) + v(0.0, 0.10 * long, 0.0);
    facet(
        &mut w,
        stock::LIME,
        &[
            back + v(0.0, -0.03, 0.12) * long,
            back + v(0.0, 0.075, -0.02) * long,
            back + v(0.0, -0.03, -0.12) * long,
        ],
    );
    let tail = at(0.79);
    facet(
        &mut w,
        coat,
        &[
            tail,
            tail + v(0.02, 0.10, -0.20) * long,
            tail + v(0.03, 0.0, -0.13) * long,
            tail + v(0.02, -0.13, -0.19) * long,
        ],
    );
    w
}

/// Three long ribbons, forked at their ends, by turns in the two `coats`.
pub(crate) fn ribbons(coats: [Coat; 2], long: f32) -> Work {
    let mut w = Work::new();
    for (n, (wide, l, fall, coat)) in [
        (0.16f32, 1.0f32, 0.18f32, coats[0]),
        (0.10, 0.86, 0.40, coats[1]),
        (0.09, 0.70, 0.02, coats[1]),
    ]
    .into_iter()
    .enumerate()
    {
        const N: usize = 6;
        let p = |i: usize| {
            let t = i as f32 / N as f32;
            let wave = 0.07 * (t * 7.5 + n as f32 * 1.4).sin() * t.sqrt();
            v(wave, -fall * t * t.sqrt() - 0.05 * t, -t * l) * long
        };
        for i in 0..N {
            let (a, b) = (p(i), p(i + 1));
            let half = |i: usize| {
                v(
                    0.0,
                    wide * 0.5 * long * (1.0 - 0.35 * i as f32 / N as f32),
                    0.0,
                )
            };
            let (h, g) = (half(i), half(i + 1));
            let lap = (b - a) * 0.04;
            if i + 1 < N {
                facet(&mut w, coat, &[a + h, b + g + lap, b - g + lap, a - h]);
            } else {
                facet(
                    &mut w,
                    coat,
                    &[a + h, b + g * 1.4, a.lerp(b, 0.35), b - g * 1.4, a - h],
                );
            }
        }
    }
    w.drum(stock::BRASS, [0.013, 0.17 * long], [0.0; 3], UPRIGHT, 0.0);
    w
}

/// A plumed serpent of cloth: a square head with a ruff of feathers, a banded
/// body that winds, and a rattle.
pub(crate) fn plumed([coat, bright]: [Coat; 2], long: f32) -> Work {
    let mut w = Work::new();
    const N: usize = 8;
    let at = |i: usize| {
        let t = i as f32 / N as f32;
        v(
            0.09 * (t * 9.0).sin() * t.sqrt(),
            -0.16 - 0.24 * t + 0.05 * (t * 8.0).cos(),
            -0.12 - 0.98 * t,
        ) * long
    };
    leash(&mut w, at(0));
    for i in 0..N {
        let (a, b) = (at(i), at(i + 1));
        let r = 0.085 * long * (1.0 - 0.72 * i as f32 / N as f32);
        let lap = (b - a) * 0.08;
        let paint = [LEAF.shade(1.5), coat, bright][i % 3];
        w.rod(paint, (a - lap).to_array(), (b + lap).to_array(), r, 0.10);
        // A crest along its back.
        if i > 0 {
            facet(
                &mut w,
                [ROSE, bright][i % 2],
                &[
                    a + v(0.0, r * 0.8, 0.0),
                    a.lerp(b, 0.9) + v(0.0, r * 2.1, 0.0),
                    b + v(0.0, r * 0.7, 0.0),
                ],
            );
        }
    }
    let head = at(0);
    let turn = Quat::from_rotation_x(-0.25);
    let mut h = Work::new();
    h.block(
        coat,
        [0.17, 0.10, 0.20].map(|s| s * long),
        [0.0, 0.02 * long, 0.10 * long],
    )
    .block(
        coat,
        [0.14, 0.045, 0.17].map(|s| s * long),
        [0.0, -0.075 * long, 0.075 * long],
    )
    .block(
        stock::LIME,
        [0.12, 0.035, 0.012].map(|s| s * long),
        [0.0, -0.040 * long, 0.185 * long],
    );
    for side in [-1.0f32, 1.0] {
        h.block(
            stock::LIME,
            [0.02, 0.05, 0.05].map(|s| s * long),
            [side * 0.085 * long, 0.035 * long, 0.12 * long],
        );
    }
    let plume = [
        [-0.030, 0.0],
        [0.030, 0.0],
        [0.045, 0.14],
        [0.0, 0.25],
        [-0.045, 0.14],
    ]
    .map(|p: [f32; 2]| p.map(|s| s * long));
    for i in 0..7 {
        let a = -1.5 + 0.5 * i as f32;
        let lean = Quat::from_rotation_z(-a) * Quat::from_rotation_x(-0.55);
        h.sheet_turned(
            [LEAF.shade(1.5), ROSE, bright][i % 3],
            &plume,
            [0.0, 0.01 * long, -0.004 * i as f32],
            fp4(lean),
        );
    }
    w.put(&h, head, turn);
    w
}

/// A vase `h` tall in `[body, figure]`: a foot, a full belly, a narrow neck
/// and a lip, with two bands and a row of dabs round the belly.
pub(crate) fn vase([body, figure]: [Coat; 2], h: f32) -> Work {
    let mut w = Work::new();
    let r = h * 0.34;
    // Radii from the foot up, at even steps of the height.
    let run = [0.50f32, 0.74, 0.94, 1.0, 0.90, 0.58, 0.34, 0.36, 0.50];
    for (i, pair) in run.windows(2).enumerate() {
        let (y0, y1) = (i as f32 * h / 8.0, (i + 1) as f32 * h / 8.0 + 0.002);
        let (a, b, turn) = if pair[0] >= pair[1] {
            (pair[0], pair[1], UPRIGHT)
        } else {
            (pair[1], pair[0], turned_over())
        };
        let coat = if i == 5 { figure } else { body };
        w.drum(
            coat,
            [a * r, y1 - y0],
            [0.0, (y0 + y1) * 0.5, 0.0],
            turn,
            1.0 - b / a,
        );
    }
    w.drum(
        stock::SHADE,
        [r * 0.38, 0.004],
        [0.0, h + 0.002, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(
        figure,
        [r * 0.55, h * 0.04],
        [0.0, h * 0.02, 0.0],
        UPRIGHT,
        0.0,
    );
    let petal = [[0.0, -0.75], [0.42, 0.0], [0.0, 0.75], [-0.42, 0.0]]
        .map(|p: [f32; 2]| p.map(|s| s * r * 0.55));
    let mut dab = Work::new();
    dab.sheet(figure, &petal, r * 1.012).drum(
        figure,
        [r * 0.10, r * 0.20],
        [r * 0.345, 0.0, r * 0.855],
        along(v(0.38, 0.0, 0.92)),
        0.0,
    );
    let mut belt = Work::new();
    belt.round(&dab, 8, 0.0);
    w.put(&belt, v(0.0, h * 0.40, 0.0), Quat::IDENTITY);
    w
}

/// An open crate with three pots of `glaze` standing in straw.
pub(crate) fn packed(kit: &Kit, glaze: [Coat; 2]) -> Work {
    let [wide, h, deep] = [0.21f32, 0.10f32, 0.17f32];
    let mut w = Work::new();
    w.block(
        STRAW,
        [wide - 0.016, h * 0.84, deep - 0.016],
        [0.0, h * 0.42, 0.0],
    );
    for y in [0.020f32, 0.055, 0.088] {
        for z in [-1.0f32, 1.0] {
            w.block(
                kit.pale,
                [wide, 0.026, 0.010],
                [0.0, y, z * (deep / 2.0 - 0.005)],
            );
        }
        for x in [-1.0f32, 1.0] {
            w.block(
                kit.pale,
                [0.010, 0.026, deep - 0.012],
                [x * (wide / 2.0 - 0.005), y, 0.0],
            );
        }
    }
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            w.block(
                kit.dark,
                [0.016, h + 0.006, 0.016],
                [
                    x * (wide / 2.0 - 0.012),
                    h / 2.0 + 0.003,
                    z * (deep / 2.0 - 0.012),
                ],
            );
        }
    }
    for i in 0..9 {
        let a = i as f32 * 0.7;
        let at = v(0.075 * a.cos(), h * 0.86, 0.058 * a.sin());
        w.strip(
            STRAW,
            [
                at,
                at + v(0.030 * (a * 2.0).cos(), 0.026, 0.030 * (a * 2.0).sin()),
            ],
            [0.016, 0.004],
            v(a.sin(), 0.3, a.cos()),
        );
    }
    w.set(&vase(glaze, 0.13), [-0.050, h * 0.40, 0.020], UPRIGHT)
        .set(
            &vase([glaze[1], glaze[0]], 0.10),
            [0.050, h * 0.50, -0.028],
            UPRIGHT,
        );
    // A stack of bowls.
    for i in 0..3 {
        w.drum(
            glaze[i % 2],
            [0.036, 0.020],
            [0.052, h * 0.86 + 0.012 * i as f32, 0.040],
            turned_over(),
            0.45,
        );
    }
    w
}

/// Two bales of straw matting, one on the other, corded.
pub(crate) fn bales(kit: &Kit) -> Work {
    let mut w = Work::new();
    for (i, (size, turn)) in [
        ([0.19f32, 0.075f32, 0.13f32], 0.0f32),
        ([0.16, 0.065, 0.12], 0.25),
    ]
    .into_iter()
    .enumerate()
    {
        let mut one = Work::new();
        let [x, y, z] = size;
        one.drum(
            STRAW,
            [y / 2.0, x],
            [0.0, y / 2.0, -z * 0.24],
            along(Vec3::X),
            0.0,
        )
        .drum(
            STRAW,
            [y / 2.0, x],
            [0.0, y / 2.0, z * 0.24],
            along(Vec3::X),
            0.0,
        )
        .block(STRAW, [x, y - 0.002, z * 0.5], [0.0, y / 2.0, 0.0]);
        for e in [-0.28f32, 0.28] {
            one.block(
                kit.dark,
                [0.010, y + 0.006, z * 0.52],
                [e * x, y / 2.0, 0.0],
            );
        }
        w.put(
            &one,
            v(0.0, 0.072 * i as f32, 0.0),
            Quat::from_rotation_y(turn),
        );
    }
    w
}

/// A paper parasol on a bamboo stick, standing in a stone, ribbed in `dark`.
pub(crate) fn parasol(coat: Coat, trim: Coat, dark: Coat) -> Work {
    const N: usize = 10;
    let [reach, y, rise] = [0.215f32, 0.40f32, 0.085f32];
    let mut w = Work::new();
    w.drum(SOAPSTONE, [0.045, 0.034], [0.0, 0.017, 0.0], UPRIGHT, 0.2);
    let mut top = Work::new();
    let rim = |i: usize, r: f32, up: f32| {
        let a = TAU * i as f32 / N as f32;
        v(r * a.cos(), up, r * a.sin())
    };
    for i in 0..N {
        let (a, b) = (
            rim(i, reach * 0.74, rise * 0.36),
            rim(i + 1, reach * 0.74, rise * 0.36),
        );
        facet(&mut top, coat, &[v(0.0, rise, 0.0), a, b]);
        facet(
            &mut top,
            trim,
            &[a, b, rim(i + 1, reach, 0.0), rim(i, reach, 0.0)],
        );
        top.line(
            dark,
            &[v(0.0, rise, 0.0), rim(i, reach * 1.03, -0.002)],
            0.0045,
        );
    }
    top.drum(dark, [0.013, 0.034], [0.0, rise + 0.008, 0.0], UPRIGHT, 0.4);
    let lean = Quat::from_rotation_z(-0.13) * Quat::from_rotation_x(-0.08);
    w.rod(
        BREAD,
        [0.0, 0.02, 0.0],
        (lean * v(0.0, y + rise, 0.0)).to_array(),
        0.0085,
        0.0,
    );
    w.put(&top, lean * v(0.0, y, 0.0), lean);
    w
}

/// A low table laid for two: a pot with a cane handle, cups, a dish of cakes,
/// and a cushion on either side.
pub(crate) fn tea(kit: &Kit, glaze: [Coat; 2], cloth: Coat) -> Work {
    let mut w = Work::new();
    let y = 0.062;
    w.block(kit.dark, [0.17, 0.014, 0.12], [0.0, y, 0.0]);
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            w.block(kit.dark, [0.016, y, 0.016], [x * 0.070, y / 2.0, z * 0.046]);
        }
    }
    let top = y + 0.006;
    let pot = v(0.012, top, 0.0);
    w.drum(
        glaze[1],
        [0.030, 0.022],
        (pot + v(0.0, 0.011, 0.0)).to_array(),
        turned_over(),
        0.25,
    )
    .drum(
        glaze[1],
        [0.030, 0.018],
        (pot + v(0.0, 0.030, 0.0)).to_array(),
        UPRIGHT,
        0.45,
    )
    .drum(
        glaze[0],
        [0.008, 0.012],
        (pot + v(0.0, 0.043, 0.0)).to_array(),
        UPRIGHT,
        0.0,
    )
    .rod(
        glaze[1],
        (pot + v(-0.024, 0.014, 0.0)).to_array(),
        (pot + v(-0.050, 0.034, 0.0)).to_array(),
        0.007,
        0.4,
    );
    let hoop: Vec<Vec3> = (0..=6)
        .map(|i| {
            let a = PI * i as f32 / 6.0;
            pot + v(0.027 * a.cos(), 0.028 + 0.036 * a.sin(), 0.0)
        })
        .collect();
    w.line(BREAD, &hoop, 0.004);
    for (x, z) in [(-0.056f32, 0.030f32), (0.058, -0.032), (-0.050, -0.034)] {
        w.drum(
            glaze[0],
            [0.013, 0.018],
            [x, top + 0.009, z],
            turned_over(),
            0.35,
        );
    }
    w.drum(
        glaze[0],
        [0.024, 0.006],
        [0.058, top + 0.003, 0.026],
        UPRIGHT,
        0.0,
    );
    for i in 0..3 {
        let a = i as f32 * 2.1;
        w.drum(
            [ROSE, LEAF.shade(1.8), GOLD][i],
            [0.008, 0.013],
            [
                0.058 + 0.011 * a.cos(),
                top + 0.011,
                0.026 + 0.011 * a.sin(),
            ],
            UPRIGHT,
            0.4,
        );
    }
    for z in [-1.0f32, 1.0] {
        w.block(cloth, [0.095, 0.026, 0.085], [0.0, 0.013, z * 0.112]);
        // Between cushion and table, or they would stand apart.
        w.block(kit.pale, [0.13, 0.006, 0.12], [0.0, 0.003, z * 0.080]);
    }
    w
}

/// Five cushions in a heap.
pub(crate) fn cushions(a: Coat, b: Coat) -> Work {
    let mut w = Work::new();
    let size = [0.115f32, 0.030f32, 0.105f32];
    for (i, (x, y, z, t)) in [
        (-0.050f32, 0.015f32, -0.02f32, 0.1f32),
        (0.052, 0.015, 0.02, -0.2),
        (-0.030, 0.043, 0.0, 0.5),
        (0.046, 0.043, 0.0, 0.2),
        (0.010, 0.071, 0.0, 0.8),
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [a, b, stock::LIME][i % 3];
        w.block_turned(coat, size, [x, y, z], fp4(Quat::from_rotation_y(t)));
        w.drum(coat.shade(0.6), [0.008, 0.034], [x, y, z], UPRIGHT, 0.0);
    }
    w
}

/// A clay stove with its kettle on, and the tea caddy beside it.
pub(crate) fn stove(iron: Coat, glaze: [Coat; 2]) -> Work {
    let mut w = Work::new();
    w.drum(CLAY, [0.062, 0.100], [0.0, 0.050, 0.0], turned_over(), 0.12)
        .drum(
            CLAY.shade(0.7),
            [0.066, 0.014],
            [0.0, 0.096, 0.0],
            UPRIGHT,
            0.0,
        )
        .block(stock::SHADE, [0.044, 0.036, 0.020], [0.0, 0.040, 0.050]);
    w.drum(iron, [0.046, 0.026], [0.0, 0.115, 0.0], turned_over(), 0.2)
        .drum(iron, [0.046, 0.026], [0.0, 0.140, 0.0], UPRIGHT, 0.5)
        .drum(iron, [0.009, 0.016], [0.0, 0.158, 0.0], UPRIGHT, 0.0)
        .rod(iron, [-0.036, 0.118, 0.0], [-0.074, 0.146, 0.0], 0.010, 0.4);
    let hoop: Vec<Vec3> = (0..=6)
        .map(|i| {
            let a = PI * i as f32 / 6.0;
            v(0.042 * a.cos(), 0.130 + 0.058 * a.sin(), 0.0)
        })
        .collect();
    w.line(iron, &hoop, 0.005);
    w.drum(
        glaze[1],
        [0.034, 0.070],
        [0.086, 0.035, 0.010],
        UPRIGHT,
        0.0,
    )
    .drum(
        glaze[0],
        [0.036, 0.014],
        [0.086, 0.074, 0.010],
        UPRIGHT,
        0.3,
    );
    w
}

/// A bird's `[feathers, bill, breast]`.
pub(crate) const CORMORANT: [Coat; 3] = [
    Coat::new([0.030, 0.040, 0.045], 0.45),
    Coat::new([0.75, 0.48, 0.12], 0.60),
    Coat::new([0.70, 0.66, 0.58], 0.90),
];
pub(crate) const RAVEN: [Coat; 3] = [
    Coat::new([0.022, 0.022, 0.032], 0.35),
    Coat::new([0.10, 0.09, 0.09], 0.50),
    Coat::new([0.060, 0.060, 0.090], 0.50),
];
pub(crate) const MACAW: [Coat; 3] = [
    Coat::new([0.62, 0.045, 0.030], 0.70),
    Coat::new([0.80, 0.74, 0.62], 0.60),
    Coat::new([0.05, 0.19, 0.46], 0.70),
];

/// A bird that stands on `y = 0` and looks to +Z, its wings hung out to dry
/// when `spread`.
pub(crate) fn bird([coat, bill, breast]: [Coat; 3], spread: bool) -> Work {
    let mut w = Work::new();
    for x in [-1.0f32, 1.0] {
        w.block(bill, [0.012, 0.084, 0.012], [x * 0.016, 0.026, 0.0])
            .block(bill, [0.020, 0.010, 0.034], [x * 0.018, 0.001, 0.008]);
    }
    let body = [
        v(0.0, 0.040, -0.030),
        v(0.0, 0.092, -0.004),
        v(0.0, 0.145, 0.014),
    ];
    w.rod(coat, body[1].to_array(), body[0].to_array(), 0.040, 0.45)
        .rod(coat, body[1].to_array(), body[2].to_array(), 0.040, 0.50)
        .rod(breast, [0.0, 0.066, 0.012], [0.0, 0.132, 0.024], 0.026, 0.3);
    // The neck in its bend, the head, the hooked bill.
    let neck = [
        v(0.0, 0.135, 0.012),
        v(0.0, 0.178, 0.030),
        v(0.0, 0.215, 0.014),
    ];
    w.line(coat, &neck, 0.016);
    w.rod(coat, [0.0, 0.214, 0.000], [0.0, 0.224, 0.044], 0.022, 0.25)
        .rod(bill, [0.0, 0.222, 0.038], [0.0, 0.224, 0.086], 0.009, 0.4)
        .block(bill, [0.008, 0.016, 0.008], [0.0, 0.216, 0.084]);
    for x in [-1.0f32, 1.0] {
        w.drum(
            breast,
            [0.006, 0.050],
            [0.0, 0.228, 0.026],
            along(Vec3::X),
            0.0,
        );
        let root = v(x * 0.030, 0.132, 0.0);
        if spread {
            let wing = [
                root + v(0.0, 0.010, 0.0),
                v(x * 0.085, 0.178, -0.012),
                v(x * 0.165, 0.150, -0.022),
                v(x * 0.172, 0.085, -0.028),
                v(x * 0.135, 0.092, -0.024),
                v(x * 0.118, 0.056, -0.028),
                v(x * 0.085, 0.076, -0.020),
                v(x * 0.062, 0.046, -0.022),
                v(x * 0.022, 0.072, -0.006),
            ];
            facet(&mut w, coat, &wing);
            w.line(coat, &[root, wing[1], wing[2]], 0.007);
        } else {
            facet(
                &mut w,
                coat.shade(1.5),
                &[
                    root + v(x * 0.008, 0.0, 0.010),
                    v(x * 0.043, 0.080, 0.024),
                    v(x * 0.020, 0.018, -0.075),
                    v(x * 0.041, 0.100, -0.022),
                ],
            );
        }
    }
    facet(
        &mut w,
        coat,
        &[
            v(-0.018, 0.050, -0.030),
            v(0.018, 0.050, -0.030),
            v(0.026, 0.004, -0.092),
            v(-0.026, 0.004, -0.092),
        ],
    );
    w
}

/// A bar on two trestles with two birds on it, one of them drying its wings.
pub(crate) fn perch(kit: &Kit, feathers: [Coat; 3]) -> Work {
    let mut w = Work::new();
    let y = 0.150;
    for z in [-1.0f32, 1.0] {
        for x in [-1.0f32, 1.0] {
            w.rod(
                kit.wood,
                [x * 0.059, -0.014, z * 0.13],
                [-x * 0.012, y + 0.030, z * 0.13],
                0.010,
                0.0,
            );
        }
    }
    w.rod(kit.wood, [0.0, y, -0.18], [0.0, y, 0.18], 0.012, 0.0);
    let side = Quat::from_rotation_y(FRAC_PI_2);
    w.put(&bird(feathers, true), v(0.0, y + 0.008, -0.062), side)
        .put(
            &bird(feathers, false),
            v(0.0, y + 0.008, 0.095),
            side * Quat::from_rotation_y(0.35),
        );
    w
}

/// A round-bellied fish basket with its lid ajar and two tails out of it.
pub(crate) fn creel(kit: &Kit) -> Work {
    let mut w = Work::new();
    let h = 0.115;
    w.drum(
        STRAW,
        [0.080, h * 0.5],
        [0.0, h * 0.25, 0.0],
        turned_over(),
        0.18,
    )
    .drum(STRAW, [0.080, h * 0.5], [0.0, h * 0.75, 0.0], UPRIGHT, 0.32)
    .drum(
        STRAW.shade(0.6),
        [0.082, 0.010],
        [0.0, h * 0.5, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(
        STRAW.shade(0.6),
        [0.060, 0.012],
        [0.0, h, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(
        stock::SHADE,
        [0.050, 0.004],
        [0.0, h + 0.006, 0.0],
        UPRIGHT,
        0.0,
    );
    let lean = fp4(Quat::from_rotation_z(0.75));
    w.drum(STRAW, [0.056, 0.012], [0.062, h + 0.026, 0.0], lean, 0.0);
    let silver = Coat::metal([0.60, 0.64, 0.66], 0.35, 0.4);
    for (x, z, t) in [(-0.018f32, 0.014f32, 0.35f32), (0.004, -0.020, -0.2)] {
        let up = Quat::from_rotation_z(t) * Vec3::Y;
        let foot = v(x, h - 0.02, z);
        w.rod(
            silver,
            foot.to_array(),
            (foot + up * 0.070).to_array(),
            0.012,
            0.6,
        );
        let tip = foot + up * 0.060;
        facet(
            &mut w,
            silver,
            &[
                tip,
                tip + v(-0.026, 0.040, 0.0),
                tip + v(0.0, 0.024, 0.0),
                tip + v(0.026, 0.040, 0.0),
            ],
        );
    }
    w.line(
        kit.dark,
        &[
            v(-0.075, h * 0.55, 0.0),
            v(-0.098, h * 0.9, 0.03),
            v(-0.056, h, 0.0),
        ],
        0.005,
    );
    w
}

/// A bamboo cage with a bird in it.
pub(crate) fn cage(bamboo: Coat, feathers: [Coat; 3]) -> Work {
    let [r, h] = [0.092f32, 0.20f32];
    let mut w = Work::new();
    w.drum(
        bamboo.shade(0.6),
        [r + 0.006, 0.018],
        [0.0, 0.009, 0.0],
        UPRIGHT,
        0.0,
    );
    let mut stave = Work::new();
    let arch: Vec<Vec3> = [[r, 0.012], [r, h], [r * 0.66, h + 0.050], [0.0, h + 0.072]]
        .map(|[x, y]| v(x, y, 0.0))
        .to_vec();
    stave.line(bamboo, &arch, 0.0035);
    w.round(&stave, 12, 0.0);
    for y in [h * 0.5, h] {
        let ring: Vec<Vec3> = (0..=12)
            .map(|i| {
                let a = TAU * i as f32 / 12.0;
                v(r * a.cos(), y, r * a.sin())
            })
            .collect();
        w.line(bamboo, &ring, 0.0040);
    }
    w.drum(bamboo, [0.010, 0.030], [0.0, h + 0.080, 0.0], UPRIGHT, 0.0);
    w.put(
        &bird(feathers, false).scaled(0.80),
        v(0.0, 0.016, 0.004),
        Quat::from_rotation_y(0.4),
    );
    w
}

/// Flowers, light and full.
pub(crate) const BLOSSOM: [Coat; 2] = [
    Coat::new([0.86, 0.50, 0.58], 0.85),
    Coat::new([0.90, 0.78, 0.80], 0.85),
];
pub(crate) const NIGHT_ROSE: [Coat; 2] = [
    Coat::new([0.28, 0.015, 0.060], 0.75),
    Coat::new([0.62, 0.60, 0.70], 0.80),
];
pub(crate) const MARIGOLD: [Coat; 2] = [
    Coat::new([0.90, 0.36, 0.03], 0.85),
    Coat::new([0.92, 0.62, 0.06], 0.85),
];

/// A crooked little tree in flower, `h` tall, in a glazed trough.
pub(crate) fn plum(glaze: [Coat; 2], flower: [Coat; 2], h: f32) -> Work {
    let mut w = Work::new();
    let r = h * 0.19 + 0.022;
    let tall = r * 0.80;
    w.drum(
        glaze[1],
        [r, tall],
        [0.0, tall / 2.0 + 0.004, 0.0],
        turned_over(),
        0.22,
    )
    .drum(glaze[0], [r * 1.06, 0.016], [0.0, tall, 0.0], UPRIGHT, 0.0)
    .drum(
        PELT.shade(0.4),
        [r * 0.92, 0.008],
        [0.0, tall + 0.007, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(glaze[0], [r * 0.80, 0.010], [0.0, 0.005, 0.0], UPRIGHT, 0.0);
    let bark = Coat::new([0.12, 0.085, 0.070], 0.95);
    let up = h - tall;
    let p = |x: f32, y: f32, z: f32| v(x * up, tall + y * up, z * up);
    let trunk = [
        p(0.0, 0.0, 0.0),
        p(0.10, 0.22, 0.02),
        p(-0.06, 0.46, -0.02),
        p(0.05, 0.70, 0.03),
    ];
    let thick = h * 0.038 + 0.003;
    w.line(bark, &trunk, thick);
    let limbs: [(usize, Vec3, Vec3); 6] = [
        (1, p(0.34, 0.40, 0.10), p(0.50, 0.42, 0.18)),
        (2, p(-0.32, 0.62, -0.08), p(-0.48, 0.60, -0.16)),
        (2, p(-0.12, 0.66, 0.30), p(-0.10, 0.74, 0.44)),
        (3, p(0.26, 0.86, -0.12), p(0.40, 0.86, -0.22)),
        (3, p(-0.06, 0.96, 0.04), p(-0.20, 1.02, 0.02)),
        (3, p(0.16, 0.84, 0.26), p(0.18, 0.80, 0.40)),
    ];
    for (n, (from, a, b)) in limbs.into_iter().enumerate() {
        w.line(bark, &[trunk[from], a, b], thick * 0.52);
        for (j, (t, size)) in [(0.0f32, 1.0f32), (0.55, 0.84), (1.0, 0.92)]
            .into_iter()
            .enumerate()
        {
            let at = a.lerp(b, t);
            let i = n * 3 + j;
            let out = v(hop(i) - 0.5, 0.75, hop(i + 7) - 0.5).normalize();
            let r = h * 0.092 * size;
            w.drum(
                flower[i % 2],
                [r, r * 1.10],
                (at + out * r * 0.35).to_array(),
                along(out),
                0.42,
            );
        }
    }
    // Fallen petals on the rim.
    for i in 0..3 {
        let a = i as f32 * 2.2 + 0.4;
        w.drum(
            flower[i % 2],
            [0.010, 0.006],
            [r * 0.7 * a.cos(), tall + 0.012, r * 0.7 * a.sin()],
            UPRIGHT,
            0.0,
        );
    }
    w
}

// ------------------------------------------------------------ on the scow

/// A packing case of `size`: boards, a batten round every edge, a brace
/// across each side and a daub of paint, `mark`, so that it can be found.
pub(crate) fn packing_case(pale: Coat, wood: Coat, mark: Coat, [x, y, z]: [f32; 3]) -> Work {
    let mut w = Work::new();
    let t = 0.010;
    let b = 0.024;
    w.block(pale, [x - 2.0 * t, y - t, z - 2.0 * t], [0.0, y / 2.0, 0.0]);
    let edge = pale.shade(0.80);
    for e in [-1.0f32, 1.0] {
        for g in [-1.0f32, 1.0] {
            w.block(
                edge,
                [b, y, b],
                [e * (x - b) / 2.0, y / 2.0, g * (z - b) / 2.0],
            );
            let up = y / 2.0 + g * (y - b) / 2.0;
            w.block(edge, [x - 2.0 * b, b, t], [0.0, up, e * (z - t) / 2.0]);
            w.block(edge, [t, b, z - 2.0 * b], [e * (x - t) / 2.0, up, 0.0]);
        }
        let (h, d) = ((y - b) / 2.0, (z - b) / 2.0);
        let at = |s: f32| v(e * (x / 2.0 - t * 0.7), y / 2.0 + s * h, s * e * d);
        w.strip(wood, [at(-0.94), at(0.94)], [b * 0.9, t * 0.8], Vec3::X);
        let (h, d) = ((y - b) / 2.0, (x - b) / 2.0);
        let at = |s: f32| v(-s * e * d, y / 2.0 + s * h, e * (z / 2.0 - t * 0.7));
        w.strip(wood, [at(-0.94), at(0.94)], [b * 0.9, t * 0.8], Vec3::Z);
    }
    for i in [-1.0f32, 0.0, 1.0] {
        w.block(
            edge,
            [x - b, t * 0.8, z * 0.27],
            [0.0, y - t * 0.3, i * z * 0.33],
        );
    }
    let ring: Vec<[f32; 2]> = (0..8)
        .map(|i| {
            let a = TAU * (i as f32 + 0.5) / 8.0;
            [y * 0.17 * a.cos(), y * 0.17 * a.sin()]
        })
        .collect();
    w.sheet_turned(
        mark,
        &ring,
        [x * 0.12, y + t * 0.2, 0.0],
        fp4(Quat::from_rotation_x(-FRAC_PI_2)),
    );
    w
}

/// A bale of `size` in two cords, with straw standing out of it.
pub(crate) fn bale(coat: Coat, cord: Coat, [x, y, z]: [f32; 3], n: usize) -> Work {
    let mut w = Work::new();
    w.block(coat, [x, y * 0.86, z * 0.96], [0.0, y / 2.0, 0.0])
        .block(coat, [x * 0.93, y, z * 0.90], [0.0, y / 2.0, 0.0])
        .block(coat, [x * 0.90, y * 0.80, z], [0.0, y / 2.0, 0.0]);
    for e in [-0.24f32, 0.24] {
        w.block(cord, [x + 0.004, y + 0.004, 0.007], [0.0, y / 2.0, e * z]);
    }
    for i in 0..6 {
        let s = [-1.0f32, 1.0][i % 2];
        let at = v(
            s * x * 0.46,
            y * (0.25 + 0.6 * hop(i + n)),
            z * (hop(i * 2 + n) - 0.5) * 0.8,
        );
        let out = v(s, hop(i + 3 * n) - 0.3, hop(i * 5 + n) - 0.5).normalize();
        w.strip(
            coat.shade(1.2),
            [at, at + out * 0.040],
            [0.010, 0.004],
            v(0.0, 0.3, 1.0),
        );
    }
    w
}

/// A hen, pecking about.
pub(crate) fn hen(coat: Coat) -> Work {
    let mut w = Work::new();
    for x in [-1.0f32, 1.0] {
        w.block(GOLD, [0.008, 0.052, 0.008], [x * 0.016, 0.010, 0.0])
            .block(GOLD, [0.020, 0.010, 0.026], [x * 0.016, 0.000, 0.006]);
    }
    w.rod(coat, [0.0, 0.060, 0.012], [0.0, 0.066, -0.046], 0.040, 0.42)
        .rod(coat, [0.0, 0.060, 0.004], [0.0, 0.098, 0.050], 0.038, 0.52)
        .rod(coat, [0.0, 0.092, 0.044], [0.0, 0.132, 0.056], 0.018, 0.15)
        .rod(coat, [0.0, 0.130, 0.044], [0.0, 0.132, 0.074], 0.017, 0.2)
        .rod(GOLD, [0.0, 0.128, 0.070], [0.0, 0.122, 0.092], 0.007, 0.6);
    facet(
        &mut w,
        coat,
        &[
            v(0.0, 0.062, -0.020),
            v(0.0, 0.110, -0.060),
            v(0.0, 0.128, -0.082),
            v(0.0, 0.104, -0.094),
            v(0.0, 0.066, -0.072),
        ],
    );
    facet(
        &mut w,
        ROSE,
        &[
            v(0.0, 0.140, 0.040),
            v(0.0, 0.160, 0.044),
            v(0.0, 0.153, 0.053),
            v(0.0, 0.168, 0.060),
            v(0.0, 0.156, 0.068),
            v(0.0, 0.160, 0.076),
            v(0.0, 0.142, 0.076),
        ],
    );
    w.block(ROSE, [0.006, 0.018, 0.010], [0.0, 0.112, 0.072]);
    for x in [-1.0f32, 1.0] {
        facet(
            &mut w,
            coat.shade(0.72),
            &[
                v(x * 0.037, 0.078, 0.018),
                v(x * 0.041, 0.048, 0.008),
                v(x * 0.022, 0.056, -0.050),
                v(x * 0.029, 0.082, -0.030),
            ],
        );
        w.drum(
            stock::SHADE,
            [0.0040, 0.006],
            [x * 0.0155, 0.137, 0.062],
            along(Vec3::X),
            0.0,
        );
    }
    w
}

/// A hay fork standing in what it was stuck in.
pub(crate) fn fork(wood: Coat, iron: Coat) -> Work {
    let mut w = Work::new();
    let way = v(0.16, 1.0, -0.10).normalize();
    let on = |t: f32| way * t;
    w.rod(wood, on(0.030).to_array(), on(0.42).to_array(), 0.0085, 0.0);
    let side = way.cross(Vec3::Z).normalize();
    for x in [-1.0f32, 0.0, 1.0] {
        w.line(
            iron,
            &[
                on(0.075),
                on(0.045) + side * x * 0.030,
                on(-0.040) + side * x * 0.030,
            ],
            0.0045,
        );
    }
    w
}

/// A drum of `[radius, height]` with what goes in it, all of its own colour:
/// bent pipe, sheet, wheels.
pub(crate) fn sorted(coat: Coat, iron: Coat, [r, h]: [f32; 2], n: usize) -> Work {
    let mut w = Work::new();
    w.drum(coat, [r, h], [0.0, h / 2.0, 0.0], UPRIGHT, 0.0);
    for y in [0.02f32, 0.33, 0.67, 0.98] {
        w.drum(
            coat.shade(0.72),
            [r * 1.045, h * 0.045],
            [0.0, h * y, 0.0],
            UPRIGHT,
            0.0,
        );
    }
    w.drum(
        stock::SHADE,
        [r * 0.90, 0.006],
        [0.0, h + 0.003, 0.0],
        UPRIGHT,
        0.0,
    );
    for i in 0..4 {
        let a = i as f32 * 1.7 + n as f32;
        let foot = v(r * 0.45 * a.cos(), h - 0.01, r * 0.45 * a.sin());
        let lean = v(0.45 * a.cos(), 1.0, 0.45 * a.sin()).normalize();
        let long = h * (0.42 + 0.30 * hop(i + n));
        let paint = [coat.shade(1.35), coat, iron, coat.shade(0.8)][i];
        match (i + n) % 3 {
            0 => {
                w.rod(
                    paint,
                    foot.to_array(),
                    (foot + lean * long).to_array(),
                    r * 0.11,
                    0.0,
                );
                w.rod(
                    paint,
                    (foot + lean * long * 0.95).to_array(),
                    (foot + lean * long + v(a.sin(), 0.1, a.cos()) * r * 0.5).to_array(),
                    r * 0.11,
                    0.0,
                );
            }
            1 => {
                w.strip(
                    paint,
                    [foot, foot + lean * long],
                    [r * 0.60, 0.007],
                    v(a.sin(), 0.0, a.cos()),
                );
            }
            _ => {
                w.rod(
                    paint,
                    foot.to_array(),
                    (foot + lean * long * 0.8).to_array(),
                    r * 0.08,
                    0.0,
                )
                .drum(
                    paint,
                    [r * 0.42, 0.014],
                    (foot + lean * long * 0.8).to_array(),
                    along(v(a.sin(), 0.4, a.cos())),
                    0.0,
                );
            }
        }
    }
    w
}

/// Tyres of `[radius, width]` in a stack, none quite over the next.
pub(crate) fn tyres(coat: Coat, [r, wide]: [f32; 2], n: usize) -> Work {
    let mut w = Work::new();
    for i in 0..n {
        let mut one = Work::new();
        // Each gives a little under the next.
        one.annulus(coat, [r * 0.76, r * 0.46, wide * 1.06], 12, 0.0);
        let slip = v(
            0.006 * (i as f32 * 2.1).cos(),
            wide * (i as f32 + 0.46),
            0.006 * (i as f32 * 2.1).sin(),
        );
        w.put(&one, slip, Quat::from_rotation_x(FRAC_PI_2));
        w.drum(
            stock::SHADE,
            [r * 0.62, 0.006],
            (slip - Vec3::Y * 0.2 * wide).to_array(),
            UPRIGHT,
            0.0,
        );
    }
    w
}

/// A sheet of corrugated iron `[wide, high]`, standing on its edge in X and Y.
pub(crate) fn corrugated(coat: Coat, [wide, high]: [f32; 2]) -> Work {
    let mut w = Work::new();
    const N: usize = 9;
    let p = |i: usize, y: f32| {
        v(
            (i as f32 / N as f32 - 0.5) * wide,
            y,
            [0.007, -0.007][i % 2],
        )
    };
    for i in 0..N {
        facet(
            &mut w,
            coat,
            &[p(i, 0.0), p(i + 1, 0.0), p(i + 1, high), p(i, high)],
        );
    }
    w
}

/// A dog made of what was in the heap: a can for a body, a funnel for a nose
/// and a spring for a tail.
pub(crate) fn tin_dog(tin: Coat, rust: Coat, collar: Coat) -> Work {
    let mut w = Work::new();
    w.rod(tin, [0.0, 0.092, -0.060], [0.0, 0.092, 0.055], 0.034, 0.0);
    for z in [-0.045f32, 0.040] {
        w.rod(
            rust,
            [0.0, 0.092, z - 0.004],
            [0.0, 0.092, z + 0.004],
            0.0365,
            0.0,
        );
        for x in [-1.0f32, 1.0] {
            w.line(
                rust,
                &[
                    v(x * 0.022, 0.080, z),
                    v(x * 0.032, 0.044, z - 0.010),
                    v(x * 0.030, 0.0, z),
                ],
                0.0075,
            )
            .block(rust, [0.020, 0.010, 0.028], [x * 0.030, 0.005, z + 0.006]);
        }
    }
    w.rod(tin, [0.0, 0.100, 0.045], [0.0, 0.142, 0.068], 0.015, 0.0)
        .rod(collar, [0.0, 0.112, 0.052], [0.0, 0.122, 0.058], 0.020, 0.0)
        .block(tin, [0.050, 0.042, 0.052], [0.0, 0.160, 0.078])
        .rod(rust, [0.0, 0.153, 0.100], [0.0, 0.150, 0.138], 0.018, 0.45)
        .drum(
            stock::SHADE,
            [0.009, 0.010],
            [0.0, 0.150, 0.141],
            along(Vec3::Z),
            0.0,
        );
    for x in [-1.0f32, 1.0] {
        w.drum(
            stock::LIME,
            [0.010, 0.008],
            [x * 0.014, 0.168, 0.105],
            along(Vec3::Z),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.004, 0.012],
            [x * 0.014, 0.168, 0.106],
            along(Vec3::Z),
            0.0,
        )
        .strip(
            rust,
            [v(x * 0.020, 0.176, 0.068), v(x * 0.044, 0.212, 0.060)],
            [0.024, 0.005],
            Vec3::Z,
        );
    }
    w.line(
        rust,
        &[
            v(0.0, 0.110, -0.056),
            v(0.0, 0.140, -0.084),
            v(0.012, 0.172, -0.078),
            v(0.020, 0.186, -0.092),
        ],
        0.0055,
    );
    w
}

/// A box of flowers `long` in X, its top edge at the origin's height, seen
/// from +Z.
pub(crate) fn window_box(coat: Coat, long: f32, flower: [Coat; 2]) -> Work {
    let mut w = Work::new();
    w.block(coat, [long, 0.042, 0.044], [0.0, 0.0, 0.0]).block(
        coat.shade(0.7),
        [long + 0.010, 0.010, 0.050],
        [0.0, 0.020, 0.0],
    );
    let n = ((long / 0.045) as usize).max(3);
    for i in 0..n {
        let x = (i as f32 + 0.5 - n as f32 / 2.0) * long / n as f32;
        let [a, b] = [hop(i), hop(i + 5)];
        w.drum(
            LEAF.shade(1.3),
            [0.021, 0.034],
            [x, 0.034, 0.004 * (a - 0.5)],
            UPRIGHT,
            0.35,
        );
        for (j, t) in [(0usize, a), (1, b)] {
            let at = v(
                x + 0.022 * (t - 0.5),
                0.043 + 0.012 * t,
                0.012 - 0.022 * j as f32 + 0.008 * b,
            );
            w.drum(
                flower[(i + j) % 2],
                [0.0125, 0.014],
                at.to_array(),
                along(v(t - 0.5, 1.0, 0.5)),
                0.3,
            );
        }
        if i % 2 == 0 {
            let from = v(x, 0.032, 0.010);
            w.strip(
                LEAF.shade(1.3),
                [from, from + v(0.008, -0.056, 0.032)],
                [0.016, 0.004],
                Vec3::Z,
            );
        }
    }
    w
}

pub(crate) const GERANIUM: Coat = Coat::new([0.72, 0.05, 0.05], 0.85);

/// An armchair with a high back, wings, a cushion and an antimacassar.
pub(crate) fn armchair(coat: Coat, lace: Coat, wood: Coat) -> Work {
    let mut w = Work::new();
    let deep = coat.shade(0.78);
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            w.block(wood, [0.018, 0.052, 0.018], [x * 0.075, 0.010, z * 0.066]);
        }
        w.block(coat, [0.040, 0.090, 0.150], [x * 0.092, 0.078, 0.004])
            .rod(
                coat,
                [x * 0.092, 0.126, -0.066],
                [x * 0.092, 0.126, 0.084],
                0.024,
                0.0,
            )
            .block_turned(
                deep,
                [0.022, 0.120, 0.060],
                [x * 0.084, 0.195, -0.052],
                fp4(Quat::from_rotation_x(-0.14)),
            );
    }
    w.block(deep, [0.176, 0.050, 0.150], [0.0, 0.058, 0.004])
        .block(coat, [0.146, 0.036, 0.136], [0.0, 0.098, 0.018]);
    let lean = Quat::from_rotation_x(-0.14);
    w.block_turned(coat, [0.170, 0.215, 0.040], [0.0, 0.170, -0.074], fp4(lean))
        .rod(
            coat,
            [-0.084, 0.276, -0.090],
            [0.084, 0.276, -0.090],
            0.026,
            0.0,
        )
        .block_turned(lace, [0.090, 0.060, 0.046], [0.0, 0.252, -0.084], fp4(lean));
    for x in [-0.040f32, 0.040] {
        w.drum(
            deep,
            [0.007, 0.006],
            (lean * v(x, 0.0, 0.021) + v(0.0, 0.180, -0.076)).to_array(),
            fp4(lean * Quat::from_rotation_x(FRAC_PI_2)),
            0.0,
        );
    }
    w
}

/// Three carpets, rolled and tied, two and one, lying along X.
pub(crate) fn carpets([a, b, cord]: [Coat; 3]) -> Work {
    let mut w = Work::new();
    for (i, (z, y, long, coat)) in [
        (-0.040f32, 0.034f32, 0.40f32, a),
        (0.038, 0.034, 0.36, b),
        (0.0, 0.089, 0.38, a.shade(1.25)),
    ]
    .into_iter()
    .enumerate()
    {
        let r = 0.038 - 0.002 * i as f32;
        let x = 0.012 * (i as f32 - 1.0);
        w.drum(coat, [r, long], [x, y, z], along(Vec3::X), 0.0);
        for e in [-1.0f32, 1.0] {
            w.drum(
                cord,
                [r * 0.78, 0.004],
                [x + e * long / 2.0, y, z],
                along(Vec3::X),
                0.0,
            )
            .drum(
                coat.shade(0.6),
                [r * 0.48, 0.008],
                [x + e * long / 2.0, y, z],
                along(Vec3::X),
                0.0,
            )
            .drum(
                cord,
                [r + 0.003, 0.012],
                [x + e * long * 0.28, y, z],
                along(Vec3::X),
                0.0,
            );
        }
    }
    w
}

/// An upright piano under a cloth that is too short for it, with a stool.
pub(crate) fn piano(wood: Coat, cloth: Coat, ivory: Coat) -> Work {
    let [x, y, z] = [0.27f32, 0.215f32, 0.095f32];
    let mut w = Work::new();
    w.block(wood, [x, y, z], [0.0, y / 2.0 + 0.006, -0.02])
        .block(wood, [x, 0.020, 0.060], [0.0, 0.108, 0.050])
        .block(ivory, [x - 0.044, 0.008, 0.038], [0.0, 0.121, 0.052]);
    for i in 0..12 {
        if i % 7 == 2 || i % 7 == 6 {
            continue;
        }
        w.block(
            wood,
            [0.007, 0.010, 0.022],
            [(i as f32 - 5.5) * 0.0185, 0.124, 0.044],
        );
    }
    for e in [-1.0f32, 1.0] {
        w.block(
            wood,
            [0.018, 0.108, 0.018],
            [e * (x / 2.0 - 0.012), 0.054, 0.068],
        )
        .block(
            wood,
            [0.018, 0.034, 0.066],
            [e * (x / 2.0 - 0.009), 0.122, 0.050],
        );
    }
    // The cloth: over the top, and down the front and the back in points.
    let top = y + 0.012;
    w.block(cloth, [x + 0.020, 0.010, z + 0.018], [0.0, top, -0.02]);
    for (s, drop) in [(1.0f32, 0.060f32), (-1.0, 0.130)] {
        let z = -0.02 + s * (z / 2.0 + 0.009);
        let mut hem = vec![v(x / 2.0 + 0.008, top, z), v(-x / 2.0 - 0.008, top, z)];
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            let y = top - drop * (0.62 + 0.38 * ((i % 2) as f32));
            hem.push(v(
                (t - 0.5) * (x + 0.024),
                y,
                z + s * 0.010 * (i % 2) as f32,
            ));
        }
        facet(&mut w, cloth, &hem);
    }
    for e in [-1.0f32, 1.0] {
        let px = e * (x / 2.0 + 0.009);
        facet(
            &mut w,
            cloth,
            &[
                v(px, top, 0.034),
                v(px, top, -0.074),
                v(px * 1.02, top - 0.110, -0.050),
                v(px * 1.03, top - 0.070, -0.010),
                v(px * 1.02, top - 0.120, 0.024),
            ],
        );
    }
    w.drum(wood, [0.040, 0.014], [0.03, 0.072, 0.135], UPRIGHT, 0.0)
        .drum(cloth, [0.036, 0.012], [0.03, 0.082, 0.135], UPRIGHT, 0.2)
        .rod(wood, [0.03, 0.0, 0.135], [0.03, 0.070, 0.135], 0.010, 0.0)
        .block(wood, [0.030, 0.012, 0.110], [0.03, 0.010, 0.085])
        .block(wood, [0.070, 0.012, 0.018], [0.03, 0.006, 0.135]);
    w
}

/// A tall clock, its hands at some hour nobody can check.
pub(crate) fn clock(wood: Coat, face: Coat, brass: Coat) -> Work {
    let mut w = Work::new();
    w.block(wood, [0.100, 0.060, 0.066], [0.0, 0.030, 0.0])
        .block(wood, [0.072, 0.200, 0.050], [0.0, 0.150, 0.0])
        .block(wood, [0.104, 0.096, 0.066], [0.0, 0.290, 0.0])
        .drum(wood, [0.052, 0.066], [0.0, 0.336, 0.0], along(Vec3::Z), 0.0)
        .drum(brass, [0.010, 0.020], [0.0, 0.394, 0.0], UPRIGHT, 0.5)
        .drum(
            brass,
            [0.043, 0.008],
            [0.0, 0.298, 0.032],
            along(Vec3::Z),
            0.0,
        )
        .drum(
            face,
            [0.037, 0.008],
            [0.0, 0.298, 0.035],
            along(Vec3::Z),
            0.0,
        )
        .bar(
            stock::SHADE,
            [0.0, 0.298, 0.040],
            [0.016, 0.312, 0.040],
            0.004,
        )
        .bar(
            stock::SHADE,
            [0.0, 0.298, 0.041],
            [-0.010, 0.326, 0.041],
            0.004,
        )
        .block(stock::SHADE, [0.040, 0.140, 0.006], [0.0, 0.150, 0.025])
        .bar(brass, [0.0, 0.210, 0.029], [0.006, 0.120, 0.029], 0.004)
        .drum(
            brass,
            [0.014, 0.006],
            [0.006, 0.116, 0.029],
            along(Vec3::Z),
            0.0,
        );
    w
}

/// Pans and pots hung from a rail `long` in X; they are seen from +Z, and the
/// rail's own brackets reach back 0.05.
pub(crate) fn pots(coats: [Coat; 3], wood: Coat, long: f32) -> Work {
    let mut w = Work::new();
    w.rod(
        wood,
        [-long / 2.0, 0.0, 0.0],
        [long / 2.0, 0.0, 0.0],
        0.0075,
        0.0,
    );
    for e in [-0.46f32, 0.0, 0.46] {
        w.bar(
            wood,
            [e * long, 0.004, 0.0],
            [e * long, 0.010, -0.058],
            0.012,
        );
    }
    let front = along(Vec3::Z);
    for i in 0..6 {
        let x = (i as f32 - 2.5) * long / 6.2;
        let coat = coats[i % 3];
        let drop = 0.060 + 0.030 * hop(i);
        w.bar(coat, [x, 0.009, 0.004], [x, -drop, 0.004], 0.008);
        let y = -drop - 0.030;
        match i % 3 {
            // A frying pan.
            0 => {
                w.drum(coat, [0.040, 0.014], [x, y - 0.006, 0.004], front, 0.15)
                    .drum(
                        stock::SHADE,
                        [0.032, 0.004],
                        [x, y - 0.006, 0.012],
                        front,
                        0.0,
                    );
            }
            // A saucepan, seen from under.
            1 => {
                w.drum(coat, [0.032, 0.040], [x, y, 0.014], front, 0.12)
                    .drum(coat.shade(0.6), [0.020, 0.004], [x, y, 0.035], front, 0.0);
            }
            // A ladle and a jug.
            _ => {
                w.drum(coat, [0.024, 0.052], [x, y - 0.004, 0.004], UPRIGHT, 0.25)
                    .drum(
                        coat,
                        [0.019, 0.010],
                        [x, y + 0.026, 0.004],
                        turned_over(),
                        0.2,
                    );
            }
        }
    }
    w
}

/// A tinker's wheel in its trestle, with its crank and its tin of water.
pub(crate) fn grindstone(wood: Coat, stone: Coat, iron: Coat) -> Work {
    let mut w = Work::new();
    let y = 0.150;
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            w.bar(
                wood,
                [x * 0.036, y + 0.010, z * 0.010],
                [x * 0.050, 0.0, z * 0.085],
                0.016,
            );
        }
        w.bar(
            wood,
            [x * 0.044, 0.050, -0.066],
            [x * 0.044, 0.050, 0.066],
            0.012,
        );
    }
    w.block(wood, [0.100, 0.012, 0.050], [0.0, 0.054, 0.0])
        .drum(stone, [0.076, 0.030], [0.0, y, 0.0], along(Vec3::X), 0.0)
        .drum(iron, [0.018, 0.040], [0.0, y, 0.0], along(Vec3::X), 0.0)
        .rod(iron, [-0.050, y, 0.0], [0.074, y, 0.0], 0.007, 0.0)
        .bar(iron, [0.070, y, 0.0], [0.074, y + 0.036, 0.022], 0.009)
        .rod(
            wood,
            [0.070, y + 0.034, 0.022],
            [0.106, y + 0.034, 0.022],
            0.009,
            0.0,
        )
        .bar(
            iron,
            [0.040, y + 0.004, -0.010],
            [0.040, y + 0.128, -0.010],
            0.008,
        )
        .drum(
            iron,
            [0.024, 0.032],
            [0.022, y + 0.136, -0.010],
            UPRIGHT,
            0.0,
        );
    w
}

/// Three kettles and an anvil's worth of lids.
pub(crate) fn kettles(coats: [Coat; 3]) -> Work {
    let mut w = Work::new();
    for (i, (x, z, r)) in [
        (-0.050f32, -0.030f32, 0.046f32),
        (0.050, -0.010, 0.038),
        (-0.010, 0.056, 0.032),
    ]
    .into_iter()
    .enumerate()
    {
        let coat = coats[i];
        let mut one = Work::new();
        one.drum(
            coat,
            [r, r * 0.80],
            [0.0, r * 0.40, 0.0],
            turned_over(),
            0.10,
        )
        .drum(coat, [r, r * 0.56], [0.0, r * 1.06, 0.0], UPRIGHT, 0.55)
        .drum(
            stock::SHADE,
            [r * 0.20, r * 0.26],
            [0.0, r * 1.42, 0.0],
            UPRIGHT,
            0.0,
        )
        .rod(
            coat,
            [r * 0.80, r * 0.55, 0.0],
            [r * 1.65, r * 1.25, 0.0],
            r * 0.22,
            0.45,
        );
        let hoop: Vec<Vec3> = (0..=5)
            .map(|j| {
                let a = PI * j as f32 / 5.0;
                v(r * 0.80 * a.cos(), r * (1.05 + 0.95 * a.sin()), 0.0)
            })
            .collect();
        one.line(coat, &hoop, 0.0050);
        w.put(
            &one,
            v(x, 0.0, z),
            Quat::from_rotation_y(i as f32 * 2.0 + 0.4),
        );
    }
    w.block(coats[2], [0.12, 0.022, 0.11], [0.0, -0.005, 0.006]);
    w
}

/// A scarecrow with its arms out, looking to +Z, in `[shirt, straw, wood]`.
pub(crate) fn scarecrow([shirt, straw, wood]: [Coat; 3]) -> Work {
    let mut w = Work::new();
    w.rod(wood, [0.0, 0.0, 0.0], [0.0, 0.40, 0.0], 0.011, 0.0)
        .block(wood, [0.090, 0.032, 0.090], [0.0, 0.000, 0.0])
        .rod(wood, [-0.165, 0.292, 0.0], [0.165, 0.284, 0.0], 0.0085, 0.0);
    w.stump(
        shirt,
        [0.112, 0.150, 0.062],
        [0.0, 0.232, 0.0],
        UPRIGHT,
        0.12,
    )
    .block(shirt.shade(0.6), [0.116, 0.014, 0.066], [0.0, 0.170, 0.0]);
    for x in [-1.0f32, 1.0] {
        w.rod(
            shirt,
            [x * 0.035, 0.292, 0.0],
            [x * 0.135, 0.280, 0.0],
            0.026,
            0.25,
        );
        for i in 0..4 {
            let out = v(x, 0.5 - 0.42 * i as f32, 0.25 * (i % 2) as f32).normalize();
            let at = v(x * 0.128, 0.281, 0.0);
            w.strip(straw, [at, at + out * 0.052], [0.009, 0.005], Vec3::Z);
        }
    }
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 0.022;
        w.strip(
            straw,
            [
                v(x, 0.170, 0.004),
                v(x * 1.5, 0.112, 0.010 * (i % 2) as f32),
            ],
            [0.014, 0.005],
            Vec3::Z,
        );
    }
    w.drum(
        straw.shade(1.15),
        [0.042, 0.074],
        [0.0, 0.350, 0.0],
        UPRIGHT,
        0.12,
    )
    .drum(
        straw.shade(0.75),
        [0.082, 0.010],
        [0.0, 0.386, 0.0],
        fp4(Quat::from_rotation_z(0.10)),
        0.0,
    )
    .drum(
        straw.shade(0.75),
        [0.046, 0.050],
        [0.002, 0.412, 0.0],
        fp4(Quat::from_rotation_z(0.10)),
        0.35,
    )
    .drum(
        shirt.shade(0.7),
        [0.048, 0.014],
        [0.0, 0.397, 0.0],
        fp4(Quat::from_rotation_z(0.10)),
        0.0,
    );
    for x in [-1.0f32, 1.0] {
        w.drum(
            stock::SHADE,
            [0.0065, 0.012],
            [x * 0.015, 0.360, 0.036],
            along(Vec3::Z),
            0.0,
        );
        w.bar(
            stock::SHADE,
            [x * -0.002, 0.333, 0.036],
            [x * 0.020, 0.340, 0.031],
            0.012,
        );
    }
    w.rod(ROSE, [0.0, 0.350, 0.036], [0.0, 0.347, 0.060], 0.008, 0.6);
    // A crow that has never been afraid of it.
    w.put(
        &bird(RAVEN, false).scaled(0.52),
        v(0.108, 0.297, 0.0),
        Quat::from_rotation_y(-0.6),
    );
    w
}

/// A planted box: cabbages in two rows, or salad and tomatoes on canes.
pub(crate) fn bed(wood: Coat, kind: usize) -> Work {
    let [x, z] = [0.22f32, 0.15f32];
    let mut w = Work::new();
    w.block(wood, [x, 0.070, z], [0.0, 0.017, 0.0]).block(
        PELT.shade(0.35),
        [x - 0.020, 0.008, z - 0.020],
        [0.0, 0.053, 0.0],
    );
    let leaf = LEAF.shade(1.9);
    if kind == 0 {
        for i in 0..6 {
            let at = v(
                (i % 3) as f32 * 0.068 - 0.068,
                0.056,
                [-0.034, 0.034][i / 3],
            );
            for j in 0..6 {
                let a = j as f32 * TAU / 6.0 + i as f32;
                let out = v(a.cos(), 0.55, a.sin());
                let tip = at + out * 0.034;
                let side = v(-a.sin(), 0.0, a.cos()) * 0.018;
                facet(
                    &mut w,
                    leaf.shade(0.8),
                    &[at, at + out * 0.020 + side, tip, at + out * 0.020 - side],
                );
            }
            w.drum(
                leaf,
                [0.022, 0.026],
                [at.x, at.y + 0.014, at.z],
                UPRIGHT,
                0.30,
            );
        }
    } else {
        for i in 0..3 {
            let cx = (i as f32 - 1.0) * 0.070;
            w.rod(
                BREAD,
                [cx, 0.050, 0.0],
                [cx + 0.006, 0.245, 0.0],
                0.0045,
                0.0,
            );
            for j in 0..7 {
                let a = j as f32 * 2.4 + i as f32;
                // On the cane, which leans a little.
                let up = 0.078 + 0.023 * j as f32;
                let at = v(cx + 0.030 * (up - 0.050), up, 0.0);
                let out = v(a.cos(), 0.15, a.sin());
                let side = v(-a.sin(), 0.35, a.cos()) * 0.015;
                facet(
                    &mut w,
                    leaf.shade(0.7),
                    &[
                        at - out * 0.006,
                        at + out * 0.026 + side,
                        at + out * 0.046,
                        at + out * 0.026 - side,
                    ],
                );
                if j % 2 == 1 {
                    w.drum(
                        GERANIUM,
                        [0.0125, 0.021],
                        (at + out * 0.022 - Vec3::Y * 0.008).to_array(),
                        UPRIGHT,
                        0.25,
                    );
                }
            }
        }
    }
    w
}

/// Bean poles tied into a tent, the beans half way up them.
pub(crate) fn beans(cane: Coat) -> Work {
    let mut w = Work::new();
    let r = 0.080;
    w.drum(
        PELT.shade(0.5),
        [r + 0.016, 0.040],
        [0.0, 0.020, 0.0],
        turned_over(),
        0.12,
    );
    let head = v(0.0, 0.330, 0.0);
    for i in 0..5 {
        let a = TAU * i as f32 / 5.0;
        let foot = v(r * a.cos(), 0.036, r * a.sin());
        w.rod(
            cane,
            foot.to_array(),
            (head + (head - foot) * 0.10).to_array(),
            0.0050,
            0.0,
        );
        for j in 0..6 {
            let at = foot.lerp(head, 0.10 + 0.135 * j as f32);
            let b = a + (j as f32) * 1.9;
            let out = v(b.cos(), 0.1, b.sin());
            let side = v(-b.sin(), 0.5, b.cos()) * 0.017;
            facet(
                &mut w,
                LEAF.shade([1.2, 1.7][j % 2]),
                &[
                    at - out * 0.008,
                    at + out * 0.022 + side,
                    at + out * 0.044,
                    at + out * 0.022 - side,
                ],
            );
            if j == 2 || j == 4 {
                w.drum(
                    GERANIUM,
                    [0.0085, 0.012],
                    (at + out * 0.010).to_array(),
                    UPRIGHT,
                    0.2,
                );
            }
        }
    }
    w.drum(
        stock::HEMP,
        [0.014, 0.018],
        (head - Vec3::Y * 0.004).to_array(),
        UPRIGHT,
        0.0,
    );
    w
}

/// A deck chair in striped cloth that looks to +Z, a straw hat on it.
pub(crate) fn deck_chair(wood: Coat, [a, b]: [Coat; 2], straw: Coat) -> Work {
    let mut w = Work::new();
    let half = 0.082;
    let (low, high) = (v(0.0, 0.050, 0.110), v(0.0, 0.285, -0.120));
    for x in [-1.0f32, 1.0] {
        let e = Vec3::X * x * half;
        w.strip(
            wood,
            [e + low + v(0.0, -0.048, 0.024), e + high],
            [0.016, 0.014],
            Vec3::X,
        )
        .strip(
            wood,
            [
                e * 0.90 + v(0.0, 0.004, -0.115),
                e * 0.90 + v(0.0, 0.160, 0.050),
            ],
            [0.016, 0.012],
            Vec3::X,
        )
        .rod(
            wood,
            (e * 1.04 + v(0.0, 0.118, 0.012)).to_array(),
            (e * 0.80 + v(0.0, 0.118, 0.012)).to_array(),
            0.007,
            0.0,
        );
    }
    for p in [low, high, v(0.0, 0.160, 0.050), v(0.0, 0.006, -0.112)] {
        w.rod(
            wood,
            (p - Vec3::X * half).to_array(),
            (p + Vec3::X * half).to_array(),
            0.0080,
            0.0,
        );
    }
    // The cloth sags between its two bars.
    let run: Vec<Vec3> = (0..=5)
        .map(|i| {
            let t = i as f32 / 5.0;
            low.lerp(high, t)
                + v(0.0, -0.045, -0.045) * 4.0 * t * (1.0 - t) * 0.72
                + v(0.0, 0.006, 0.004)
        })
        .collect();
    for s in 0..5 {
        let coat = [a, b][s % 2];
        let (x0, x1) = (
            (s as f32 / 5.0 - 0.5) * 1.72 * half,
            ((s + 1) as f32 / 5.0 - 0.5) * 1.72 * half,
        );
        for p in run.windows(2) {
            facet(
                &mut w,
                coat,
                &[
                    p[0] + Vec3::X * x0,
                    p[0] + Vec3::X * x1,
                    p[1] + Vec3::X * x1,
                    p[1] + Vec3::X * x0,
                ],
            );
        }
    }
    let hat = fp4(Quat::from_rotation_z(0.9) * Quat::from_rotation_x(-0.3));
    let at = high + v(half * 0.86, 0.012, 0.0);
    w.drum(straw, [0.058, 0.008], at.to_array(), hat, 0.0)
        .drum(
            straw,
            [0.032, 0.036],
            (at + v(-0.016, 0.014, 0.0)).to_array(),
            hat,
            0.25,
        )
        .drum(
            a,
            [0.034, 0.010],
            (at + v(-0.006, 0.006, 0.0)).to_array(),
            hat,
            0.0,
        );
    w
}

/// A fishing rod in a stand that leans out to +Z, its line down to the water,
/// which lies `down` under the foot, and a float on it.
pub(crate) fn rod(wood: Coat, float: Coat, down: f32) -> Work {
    let mut w = Work::new();
    w.drum(wood, [0.034, 0.034], [0.0, -0.001, 0.0], UPRIGHT, 0.0)
        .rod(wood, [0.0, 0.0, 0.0], [0.0, 0.120, 0.030], 0.012, 0.0);
    let run = [
        v(0.0, 0.080, 0.010),
        v(0.0, 0.240, 0.140),
        v(0.0, 0.345, 0.290),
        v(0.0, 0.375, 0.420),
    ];
    let cane: Vec<[f32; 4]> = run
        .iter()
        .zip([0.0085f32, 0.0065, 0.0050, 0.0035])
        .map(|(p, r)| [p.x, p.y, p.z, r])
        .collect();
    w.cane(wood, &cane);
    w.drum(
        stock::BRASS,
        [0.017, 0.016],
        [0.014, 0.130, 0.056],
        along(Vec3::X),
        0.0,
    );
    let end = v(0.0, 0.050 - down, 0.440);
    w.line(stock::LIME, &[run[3] - Vec3::Y * 0.002, end], 0.0025)
        .drum(
            float,
            [0.014, 0.022],
            (end + Vec3::Y * 0.006).to_array(),
            UPRIGHT,
            0.4,
        )
        .drum(
            stock::LIME,
            [0.014, 0.018],
            (end - Vec3::Y * 0.012).to_array(),
            turned_over(),
            0.4,
        );
    w
}

/// A pram dinghy turned over on two chocks, along Z.
pub(crate) fn skiff(coat: Coat, wood: Coat) -> Work {
    let mut w = Work::new();
    let zs = [-0.20f32, -0.07, 0.08, 0.20];
    let half = [0.072f32, 0.092, 0.088, 0.052];
    let ring = |i: usize| {
        let (z, r) = (zs[i], half[i]);
        let lift = 0.016 * (i as f32 - 1.3).abs();
        [
            v(-r, 0.022 + lift * 0.3, z),
            v(-r * 0.72, 0.074 + lift * 0.1, z),
            v(0.0, 0.094 - lift * 0.5, z),
            v(r * 0.72, 0.074 + lift * 0.1, z),
            v(r, 0.022 + lift * 0.3, z),
        ]
    };
    for i in 0..3 {
        let (a, b) = (ring(i), ring(i + 1));
        for j in 0..4 {
            let paint = if j == 0 || j == 3 {
                coat
            } else {
                coat.shade(1.2)
            };
            facet(&mut w, paint, &[a[j], a[j + 1], b[j + 1], b[j]]);
        }
        for j in [0usize, 4] {
            w.line(wood, &[a[j], b[j]], 0.008);
        }
        w.line(wood, &[a[2], b[2]], 0.009);
    }
    for i in [0usize, 3] {
        facet(&mut w, wood, &ring(i));
    }
    for z in [-0.11f32, 0.12] {
        w.block(wood, [0.200, 0.022, 0.026], [0.0, 0.011, z]);
        w.block(wood, [0.170, 0.014, 0.020], [0.0, 0.026, z]);
    }
    w
}
