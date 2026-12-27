//! What the airplanes carry beside the loads every flying craft shares
//! ([`super::air_loads`]): mostly what goes on a wing and shows from behind.
//!
//! The same rules: all of it stands on `y = 0` about its own middle and looks
//! to `+Z`, the way the craft flies, unless its own line says otherwise, and
//! is drawn for a machine about three metres long.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;

use super::super::common::{id_quat, prim, sweep, with_cut};
use super::air_loads::{LEAF, ball};
use super::boat_loads::facet;
use super::{Coat, UPRIGHT, Work, along, faced, flag, fp4, stock};

const FUR: Coat = Coat::new([0.50, 0.28, 0.11], 0.98);
const SNOW: Coat = Coat::new([0.86, 0.88, 0.90], 0.90);
const CARROT: Coat = Coat::new([0.86, 0.32, 0.04], 0.75);
const BUTTER: Coat = Coat::new([0.92, 0.66, 0.07], 0.45);
const TAN: Coat = Coat::new([0.80, 0.56, 0.24], 0.90);
const UMBER: Coat = Coat::new([0.33, 0.15, 0.05], 0.90);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A drum turned upside down: what widens to its top.
fn over() -> crate::pds::types::Fp4 {
    fp4(Quat::from_rotation_x(PI))
}

/// A body `r` thick about `at`, `long` between its shoulders along `way`, its
/// two ends rounded off.
fn barrel(w: &mut Work, coat: Coat, [r, long]: [f32; 2], at: Vec3, way: Vec3) {
    let way = way.normalize_or(Vec3::Z);
    w.drum(coat, [r, long], at.to_array(), along(way), 0.0);
    for end in [way, -way] {
        let from = at + end * (long / 2.0 + r * 0.20);
        w.drum(coat, [r, r * 0.42], from.to_array(), along(end), 0.24)
            .drum(
                coat,
                [r * 0.77, r * 0.34],
                (from + end * r * 0.36).to_array(),
                along(end),
                0.50,
            );
    }
}

/// Two eyes that look along `way` from about `at`, `apart` from one another.
fn eyes(w: &mut Work, coat: Coat, at: Vec3, apart: f32, size: f32) {
    for e in [-1.0f32, 1.0] {
        w.block(
            coat,
            [size, size * 1.3, size],
            (at + v(e * apart / 2.0, 0.0, 0.0)).to_array(),
        );
    }
}

// ----------------------------------------------------------- the high-wing

/// Half a canoe's beam and the height of its gunwale at the share `u` of its
/// half-length from the middle.
fn canoe_at(u: f32, beam: f32) -> (f32, f32) {
    let half = beam / 2.0;
    let r = half * (1.0 - u.abs().powf(2.6) * 0.92);
    (r, half + beam * 0.34 * u.abs().powi(3))
}

/// The hull of an open canoe `long` and `beam` wide, right way up.
pub(crate) fn canoe_hull(material: SovereignMaterialSettings, long: f32, beam: f32) -> Generator {
    const N: i32 = 4;
    let path: Vec<([f32; 3], f32)> = (-N..=N)
        .rev()
        .map(|i| {
            let u = i as f32 / N as f32;
            let (r, y) = canoe_at(u, beam);
            ([0.0, y, u * long / 2.0], r)
        })
        .collect();
    // A quarter of the section's turn is its crown: the lower half.
    let half = with_cut(sweep(&path, 11, 2, material), [0.5, 1.0], [0.0, 1.0], 0.93);
    prim(half, [0.0; 3], id_quat())
}

/// What is in her: gunwales, ribs, thwarts and two seats.
pub(crate) fn canoe([wood, rib, seat]: [Coat; 3], long: f32, beam: f32) -> Work {
    let mut w = Work::new();
    for side in [-1.0f32, 1.0] {
        let rail: Vec<Vec3> = (-6..=6)
            .map(|i| {
                let u = i as f32 / 6.0;
                let (r, y) = canoe_at(u, beam);
                v(side * (r - 0.003), y + 0.002, u * long / 2.0)
            })
            .collect();
        w.line(wood, &rail, 0.0075);
    }
    for (u, wide) in [(-0.62f32, 0.050), (0.0, 0.026), (0.58, 0.050)] {
        let (r, y) = canoe_at(u, beam);
        let coat = if wide > 0.03 { seat } else { wood };
        w.block(
            coat,
            [2.0 * r, 0.010, wide],
            [0.0, y - 0.004, u * long / 2.0],
        );
    }
    for u in [-0.40f32, -0.20, 0.20, 0.40] {
        let (r, y) = canoe_at(u, beam);
        let r = r * 0.945;
        let hoop: Vec<Vec3> = (0..=6)
            .map(|i| {
                let a = PI * i as f32 / 6.0;
                v(-r * a.cos(), y - r * a.sin(), u * long / 2.0)
            })
            .collect();
        for pair in hoop.windows(2) {
            let lap = (pair[1] - pair[0]) * 0.08;
            let face = v(0.0, y, u * long / 2.0) - (pair[0] + pair[1]) / 2.0;
            w.strip(rib, [pair[0] - lap, pair[1] + lap], [0.014, 0.006], face);
        }
    }
    w
}

/// A paddle that lies along `+Z`, its blade ahead.
pub(crate) fn paddle(wood: Coat, blade: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let from = -long / 2.0;
    w.rod(
        wood,
        [0.0, 0.0, from],
        [0.0, 0.0, -from - 0.090],
        0.008,
        0.0,
    )
    .block(wood, [0.052, 0.014, 0.016], [0.0, 0.0, from]);
    let leaf = [
        [-0.012, 0.0],
        [-0.036, 0.050],
        [-0.038, 0.120],
        [-0.022, 0.155],
        [0.022, 0.155],
        [0.038, 0.120],
        [0.036, 0.050],
        [0.012, 0.0],
    ];
    for off in [-0.003f32, 0.003] {
        w.sheet_turned(
            blade,
            &leaf,
            [0.0, off, -from - 0.150],
            faced(Vec3::Z, Vec3::Y),
        );
    }
    w
}

/// A sledge with its horns ahead and a bar to push it by behind, `long` on
/// the ice.
pub(crate) fn sledge(wood: Coat, iron: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let (half, wide) = (long / 2.0, 0.090);
    for side in [-1.0f32, 1.0] {
        let x = side * wide;
        let runner = [
            v(x, 0.010, -half),
            v(x, 0.010, half * 0.55),
            v(x, 0.026, half * 0.85),
            v(x, 0.070, half * 1.06),
            v(x, 0.104, half * 1.00),
        ];
        w.line(iron, &runner, 0.009);
        for z in [-0.82f32, -0.30, 0.22, 0.66] {
            w.rod(
                wood,
                [x, 0.008, z * half],
                [x * 0.94, 0.074, z * half],
                0.008,
                0.0,
            );
        }
        w.line(
            wood,
            &[
                v(x * 0.94, 0.070, -half * 0.95),
                v(x * 0.94, 0.070, half * 0.80),
                v(x, 0.090, half * 1.03),
            ],
            0.009,
        );
        w.line(
            wood,
            &[
                v(x * 0.94, 0.066, -half * 0.80),
                v(x * 0.94, 0.230, -half * 1.05),
            ],
            0.009,
        );
    }
    for i in 0..5 {
        let x = (i as f32 - 2.0) * wide * 0.44;
        w.block(
            wood,
            [wide * 0.34, 0.010, long * 0.86],
            [x, 0.080, -half * 0.08],
        );
    }
    for z in [-0.82f32, -0.30, 0.22, 0.66] {
        w.block(wood, [2.0 * wide, 0.014, 0.018], [0.0, 0.072, z * half]);
    }
    let bar = |w: &mut Work, y: f32, z: f32| {
        w.rod(wood, [-wide, y, z], [wide, y, z], 0.010, 0.0);
    };
    bar(&mut w, 0.226, -half * 1.05);
    bar(&mut w, 0.090, half * 1.03);
    w
}

/// Two skis side by side and flat, their tips turned up ahead, and two sticks
/// on them.
pub(crate) fn skis(coat: Coat, tip: Coat, dark: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let half = long / 2.0;
    for side in [-1.0f32, 1.0] {
        let x = side * 0.030;
        w.block(coat, [0.046, 0.010, long * 0.88], [x, 0.005, -long * 0.06])
            .strip(
                tip,
                [v(x, 0.005, half * 0.74), v(x, 0.026, half * 0.90)],
                [0.044, 0.010],
                Vec3::Y,
            )
            .strip(
                tip,
                [v(x, 0.023, half * 0.885), v(x, 0.062, half)],
                [0.036, 0.010],
                Vec3::Y,
            )
            .block(dark, [0.050, 0.018, 0.080], [x, 0.014, 0.0])
            .rod(
                dark,
                [x * 1.3, 0.020, -half * 0.70],
                [x * 0.5, 0.020, half * 0.62],
                0.005,
                0.0,
            )
            .drum(
                tip,
                [0.022, 0.007],
                [x * 1.3, 0.020, -half * 0.62],
                along(Vec3::Z),
                0.0,
            );
    }
    w
}

/// A watering can, its spout ahead.
pub(crate) fn watering_can(coat: Coat, brass: Coat) -> Work {
    let mut w = Work::new();
    w.drum(coat, [0.048, 0.090], [0.0, 0.045, 0.0], UPRIGHT, 0.0)
        .drum(
            coat.shade(0.7),
            [0.050, 0.008],
            [0.0, 0.086, 0.0],
            UPRIGHT,
            0.0,
        )
        .rod(coat, [0.0, 0.020, 0.040], [0.0, 0.110, 0.130], 0.012, 0.35)
        .drum(
            brass,
            [0.026, 0.018],
            [0.0, 0.114, 0.134],
            along(v(0.0, -1.0, -1.0)),
            0.45,
        )
        .line(
            coat.shade(0.7),
            &[
                v(0.0, 0.082, 0.038),
                v(0.0, 0.136, 0.020),
                v(0.0, 0.136, -0.040),
                v(0.0, 0.092, -0.084),
                v(0.0, 0.030, -0.044),
            ],
            0.007,
        );
    w
}

/// A snowman, 0.42 high, his carrot ahead.
pub(crate) fn snowman(dark: Coat, scarf: Coat) -> Work {
    let mut w = Work::new();
    w.put(&ball(SNOW, 0.092), Vec3::Y * 0.080, Quat::IDENTITY)
        .put(&ball(SNOW, 0.070), Vec3::Y * 0.204, Quat::IDENTITY)
        .put(&ball(SNOW, 0.055), Vec3::Y * 0.300, Quat::IDENTITY)
        .drum(scarf, [0.052, 0.026], [0.0, 0.258, 0.0], UPRIGHT, 0.0)
        .block_turned(
            scarf,
            [0.026, 0.092, 0.012],
            [0.026, 0.214, 0.064],
            fp4(Quat::from_rotation_z(0.18)),
        )
        .rod(CARROT, [0.0, 0.300, 0.044], [0.0, 0.292, 0.118], 0.012, 0.8)
        .put(
            &top_hat(dark, scarf).scaled(0.82),
            v(0.0, 0.338, -0.004),
            Quat::from_rotation_x(-0.12),
        );
    eyes(&mut w, dark, v(0.0, 0.320, 0.050), 0.034, 0.011);
    for y in [0.180f32, 0.222] {
        w.block(dark, [0.012; 3], [0.0, y, 0.066]);
    }
    for e in [-1.0f32, 1.0] {
        w.line(
            UMBER,
            &[
                v(e * 0.056, 0.212, 0.0),
                v(e * 0.120, 0.262, 0.010),
                v(e * 0.152, 0.320, 0.012),
            ],
            0.006,
        )
        .rod(
            UMBER,
            [e * 0.118, 0.260, 0.010],
            [e * 0.166, 0.268, 0.020],
            0.005,
            0.0,
        );
    }
    w
}

// ------------------------------------------------------------- the biplane

/// A top hat.
pub(crate) fn top_hat(dark: Coat, band: Coat) -> Work {
    let mut w = Work::new();
    w.drum(dark, [0.068, 0.008], [0.0, 0.004, 0.0], UPRIGHT, 0.0)
        .drum(dark, [0.046, 0.078], [0.0, 0.044, 0.0], over(), 0.12)
        .drum(band, [0.045, 0.018], [0.0, 0.017, 0.0], UPRIGHT, 0.0);
    w
}

/// A bear that walks a wing: on his feet, arms out, goggles down, and a scarf
/// the wind has got hold of.
pub(crate) fn wing_walker(dark: Coat, glass: Coat, scarf: Coat) -> Work {
    let mut w = Work::new();
    for e in [-1.0f32, 1.0] {
        w.rod(
            FUR,
            [e * 0.030, 0.0, 0.0],
            [e * 0.024, 0.090, 0.0],
            0.021,
            0.0,
        )
        .drum(
            dark,
            [0.023, 0.052],
            [e * 0.031, 0.016, 0.012],
            along(Vec3::Z),
            0.15,
        )
        .rod(
            FUR,
            [e * 0.030, 0.166, 0.0],
            [e * 0.126, 0.200, 0.006],
            0.017,
            0.0,
        )
        .put(
            &ball(FUR, 0.021),
            v(e * 0.130, 0.201, 0.006),
            Quat::IDENTITY,
        )
        .drum(
            FUR,
            [0.016, 0.012],
            [e * 0.031, 0.262, -0.002],
            along(Vec3::Z),
            0.0,
        )
        .drum(
            glass,
            [0.014, 0.010],
            [e * 0.017, 0.238, 0.036],
            along(Vec3::Z),
            0.0,
        );
    }
    w.drum(FUR, [0.050, 0.100], [0.0, 0.130, 0.0], UPRIGHT, 0.22)
        .drum(
            Coat::new([0.80, 0.77, 0.69], 0.98),
            [0.032, 0.060],
            [0.0, 0.124, 0.026],
            UPRIGHT,
            0.2,
        )
        .put(&ball(FUR, 0.042), Vec3::Y * 0.226, Quat::IDENTITY)
        .drum(
            Coat::new([0.80, 0.77, 0.69], 0.98),
            [0.018, 0.024],
            [0.0, 0.216, 0.042],
            along(Vec3::Z),
            0.3,
        )
        .block(dark, [0.013, 0.010, 0.009], [0.0, 0.222, 0.054])
        .drum(dark, [0.0425, 0.012], [0.0, 0.238, 0.0], UPRIGHT, 0.0)
        .drum(scarf, [0.043, 0.024], [0.0, 0.186, 0.0], UPRIGHT, 0.0);
    w
}

/// Tins on strings, `n` of them, that jump along behind the origin.
pub(crate) fn tins(metal: Coat, bands: [Coat; 3], n: usize) -> Work {
    let mut w = Work::new();
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32 - 0.5;
        let far = 0.24 + 0.075 * ((i * 7) % 4) as f32;
        let end = v(t * 0.32, -0.055 - 0.050 * ((i * 5) % 3) as f32, -far);
        w.line(
            stock::HEMP,
            &[Vec3::ZERO, end * 0.5 + v(0.0, 0.020, 0.0), end],
            0.004,
        );
        let way = v(t * 0.7, 0.35 * (i as f32 * 2.1).sin(), -1.0).normalize();
        let at = end + way * 0.024;
        w.drum(metal, [0.024, 0.056], at.to_array(), along(way), 0.0)
            .drum(
                bands[i % 3],
                [0.0255, 0.034],
                at.to_array(),
                along(way),
                0.0,
            );
    }
    w
}

/// A hopper full of seed.
pub(crate) fn hopper(coat: Coat, metal: Coat, seed: Coat) -> Work {
    let mut w = Work::new();
    w.stump(coat, [0.220, 0.150, 0.200], [0.0, 0.085, 0.0], over(), 0.42)
        .drum(metal, [0.040, 0.030], [0.0, 0.010, 0.0], UPRIGHT, 0.0);
    for (x, z, sx, sz) in [
        (0.0f32, 0.098f32, 0.226f32, 0.016f32),
        (0.0, -0.098, 0.226, 0.016),
        (0.108, 0.0, 0.016, 0.204),
        (-0.108, 0.0, 0.016, 0.204),
    ] {
        w.block(metal, [sx, 0.022, sz], [x, 0.160, z]);
    }
    w.stump(
        seed,
        [0.200, 0.056, 0.180],
        [0.0, 0.182, 0.0],
        UPRIGHT,
        0.72,
    );
    w
}

// ---------------------------------------------------------------- the twin

/// A penguin that has come along, with a scarf on.
pub(crate) fn penguin(dark: Coat, scarf: Coat) -> Work {
    let mut w = Work::new();
    w.drum(dark, [0.048, 0.070], [0.0, 0.042, 0.0], UPRIGHT, 0.0)
        .drum(dark, [0.048, 0.056], [0.0, 0.104, 0.0], UPRIGHT, 0.36)
        .drum(SNOW, [0.038, 0.072], [0.0, 0.044, 0.016], UPRIGHT, 0.0)
        .drum(SNOW, [0.038, 0.044], [0.0, 0.101, 0.016], UPRIGHT, 0.36)
        .put(&ball(dark, 0.034), v(0.0, 0.156, 0.002), Quat::IDENTITY)
        .drum(scarf, [0.037, 0.020], [0.0, 0.129, 0.002], UPRIGHT, 0.0)
        .block_turned(
            scarf,
            [0.020, 0.054, 0.010],
            [0.022, 0.106, 0.044],
            fp4(Quat::from_rotation_z(0.2)),
        )
        .rod(BUTTER, [0.0, 0.156, 0.026], [0.0, 0.150, 0.064], 0.010, 0.7);
    for e in [-1.0f32, 1.0] {
        w.block(CARROT, [0.032, 0.012, 0.052], [e * 0.022, 0.006, 0.018])
            .block_turned(
                dark,
                [0.012, 0.082, 0.034],
                [e * 0.049, 0.080, 0.0],
                fp4(Quat::from_rotation_z(e * 0.34)),
            )
            .block(SNOW, [0.010, 0.012, 0.010], [e * 0.017, 0.166, 0.030]);
    }
    w
}

/// An acacia `h` high in a tub, its crown as flat as they grow where giraffes
/// have been at them from below.
pub(crate) fn acacia(h: f32) -> Work {
    let mut w = Work::new();
    let pot = Coat::new([0.52, 0.22, 0.10], 0.9);
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(pot, [0.064, 0.080], [0.0, 0.040, 0.0], down, 0.2)
        .drum(pot, [0.068, 0.020], [0.0, 0.078, 0.0], UPRIGHT, 0.0);
    let fork = v(0.010, h * 0.50, 0.0);
    w.rod(UMBER, [0.0, 0.070, 0.0], fork.to_array(), 0.012, 0.2);
    for (x, z, up, r) in [
        (-0.066f32, 0.020f32, 0.80f32, 0.088f32),
        (0.064, -0.030, 0.88, 0.082),
        (0.020, 0.060, 0.97, 0.070),
    ] {
        let at = v(x, h * up, z);
        w.rod(UMBER, fork.to_array(), at.to_array(), 0.008, 0.0)
            .drum(LEAF, [r, 0.022], at.to_array(), UPRIGHT, 0.0)
            .drum(
                LEAF.shade(1.35),
                [r * 0.92, 0.026],
                (at + v(0.0, 0.022, 0.0)).to_array(),
                UPRIGHT,
                0.45,
            );
    }
    w
}

/// The neck and the head of a giraffe, `high` from the origin to its brow:
/// what is under them does not fit on this page either.
pub(crate) fn giraffe(dark: Coat, scarf: Coat, high: f32) -> Work {
    let mut w = Work::new();
    let n = 5;
    let at = |t: f32| v(0.0, high * t, 0.055 * high * (t * 2.6).sin());
    let r = |t: f32| 0.062 - 0.026 * t;
    for i in 0..n {
        let [t0, t1] = [i, i + 1].map(|i| i as f32 / n as f32);
        let (a, b) = (at(t0), at(t1));
        let way = (b - a).normalize();
        w.rod(
            TAN,
            (a - way * 0.006).to_array(),
            (b + way * 0.006).to_array(),
            r(t0),
            1.0 - r(t1) / r(t0),
        );
        // Its spots, and the mane down behind.
        let mid = (a + b) / 2.0;
        let thick = r((t0 + t1) / 2.0);
        for j in 0..4 {
            let a = TAU * (j as f32 + 0.5 * (i % 2) as f32) / 4.0 + 0.6;
            let out = v(a.sin(), 0.0, a.cos());
            if out.z < -0.86 {
                continue;
            }
            let up = high / n as f32 * [0.22f32, -0.20, 0.12, -0.24][j];
            let spot = mid + way * up + out * (thick * 0.93);
            let s = thick * [0.78f32, 0.64, 0.84, 0.70, 0.74][(i + j) % 5];
            w.block_turned(
                UMBER,
                [s, s * 1.25, 0.012],
                spot.to_array(),
                faced(way, out),
            );
        }
        w.strip(
            UMBER,
            [
                a + v(0.0, 0.0, -r(t0) * 0.94),
                b + v(0.0, 0.004, -r(t1) * 0.94),
            ],
            [0.014, 0.036],
            Vec3::NEG_Z,
        );
    }
    let head = at(1.0) + v(0.0, 0.014, 0.018);
    let nose = head + v(0.0, -0.018, 0.112);
    w.put(&ball(TAN, 0.042), head, Quat::IDENTITY)
        .rod(TAN, head.to_array(), nose.to_array(), 0.037, 0.32)
        .put(
            &ball(Coat::new([0.90, 0.76, 0.56], 0.9), 0.029),
            nose,
            Quat::IDENTITY,
        );
    for e in [-1.0f32, 1.0] {
        w.rod(
            TAN,
            (head + v(e * 0.015, 0.022, -0.012)).to_array(),
            (head + v(e * 0.019, 0.082, -0.022)).to_array(),
            0.007,
            0.0,
        )
        .put(
            &ball(UMBER, 0.012),
            head + v(e * 0.019, 0.086, -0.022),
            Quat::IDENTITY,
        )
        .block_turned(
            TAN,
            [0.056, 0.012, 0.026],
            (head + v(e * 0.056, 0.016, -0.018)).to_array(),
            fp4(Quat::from_rotation_z(e * 0.35)),
        )
        .block(
            dark,
            [0.012, 0.018, 0.016],
            (head + v(e * 0.036, 0.014, 0.026)).to_array(),
        )
        .block(
            dark,
            [0.007, 0.007, 0.006],
            (nose + v(e * 0.011, 0.008, 0.027)).to_array(),
        );
    }
    let knot = at(0.60);
    w.drum(
        scarf,
        [r(0.60) + 0.012, 0.050],
        knot.to_array(),
        UPRIGHT,
        0.0,
    )
    .put(
        &flag::streaming(scarf, [0.260, 0.046], 0.9, 4),
        knot + v(0.020, 0.0, -0.040),
        Quat::IDENTITY,
    );
    w
}

/// A present in its paper, `[x, y, z]`, with a ribbon both ways and a bow.
pub(crate) fn present(paper: Coat, ribbon: Coat, [x, y, z]: [f32; 3]) -> Work {
    let mut w = Work::new();
    let wide = 0.16 * x.min(z) + 0.006;
    w.block(paper, [x, y, z], [0.0, y / 2.0, 0.0])
        .block(ribbon, [wide, y + 0.006, z + 0.006], [0.0, y / 2.0, 0.0])
        .block(ribbon, [x + 0.006, y + 0.007, wide], [0.0, y / 2.0, 0.0]);
    let s = 0.30 * x.min(z) + 0.012;
    for e in [-1.0f32, 1.0] {
        for turn in [0.62f32, 0.05] {
            w.block_turned(
                ribbon,
                [s, 0.008, s * 0.55],
                [e * s * 0.42, y + 0.008 + 0.34 * s * turn, 0.0],
                fp4(Quat::from_rotation_z(e * turn)),
            );
        }
    }
    w
}

// --------------------------------------------------------------- the racer

/// A rubber duck.
pub(crate) fn rubber_duck(dark: Coat) -> Work {
    let mut w = Work::new();
    barrel(
        &mut w,
        BUTTER,
        [0.070, 0.036],
        v(0.0, 0.060, -0.010),
        Vec3::Z,
    );
    w.rod(
        BUTTER,
        [0.0, 0.072, -0.070],
        [0.0, 0.124, -0.118],
        0.034,
        0.8,
    )
    .drum(BUTTER, [0.044, 0.060], [0.0, 0.118, 0.040], UPRIGHT, 0.2)
    .put(&ball(BUTTER, 0.053), v(0.0, 0.176, 0.044), Quat::IDENTITY)
    .block_turned(
        CARROT,
        [0.044, 0.014, 0.048],
        [0.0, 0.176, 0.104],
        fp4(Quat::from_rotation_x(-0.18)),
    )
    .block_turned(
        CARROT.shade(0.8),
        [0.036, 0.010, 0.036],
        [0.0, 0.162, 0.098],
        fp4(Quat::from_rotation_x(0.10)),
    );
    for e in [-1.0f32, 1.0] {
        w.block(dark, [0.012, 0.018, 0.014], [e * 0.028, 0.196, 0.084])
            .stump(
                BUTTER.shade(0.86),
                [0.022, 0.100, 0.058],
                [e * 0.064, 0.074, -0.022],
                faced(v(0.0, 0.35, -1.0), v(0.0, 1.0, 0.35)),
                0.5,
            );
    }
    w
}

/// The cup that is raced for: two handles, on its plinth.
pub(crate) fn cup(metal: Coat, plinth: Coat) -> Work {
    let mut w = Work::new();
    w.block(plinth, [0.096, 0.036, 0.096], [0.0, 0.018, 0.0])
        .drum(metal, [0.036, 0.016], [0.0, 0.042, 0.0], UPRIGHT, 0.4)
        .drum(metal, [0.013, 0.050], [0.0, 0.070, 0.0], UPRIGHT, 0.0)
        .drum(metal, [0.021, 0.014], [0.0, 0.074, 0.0], UPRIGHT, 0.0)
        .drum(metal, [0.052, 0.040], [0.0, 0.112, 0.0], over(), 0.60)
        .drum(metal, [0.062, 0.076], [0.0, 0.168, 0.0], over(), 0.18)
        .drum(metal, [0.066, 0.012], [0.0, 0.208, 0.0], UPRIGHT, 0.0)
        .drum(
            metal.shade(0.45),
            [0.054, 0.010],
            [0.0, 0.211, 0.0],
            UPRIGHT,
            0.0,
        );
    for e in [-1.0f32, 1.0] {
        w.line(
            metal,
            &[
                v(e * 0.056, 0.192, 0.0),
                v(e * 0.098, 0.198, 0.0),
                v(e * 0.108, 0.164, 0.0),
                v(e * 0.086, 0.126, 0.0),
                v(e * 0.044, 0.118, 0.0),
            ],
            0.0075,
        );
    }
    w
}

/// A wreath of laurel about the origin, `r` to its stem, facing `+Z`, open at
/// the top and tied below with a bow.
pub(crate) fn laurel(leaf: Coat, bow: Coat, r: f32) -> Work {
    let mut w = Work::new();
    let at = |a: f32| v(r * a.sin(), -r * a.cos(), 0.0);
    for side in [-1.0f32, 1.0] {
        let stem: Vec<Vec3> = (0..=6).map(|i| at(side * 2.55 * i as f32 / 6.0)).collect();
        w.line(leaf.shade(0.7), &stem, 0.005);
        for i in 0..8 {
            let a = side * (0.22 + 2.35 * i as f32 / 7.0);
            let way = v(side * a.cos(), side * a.sin(), 0.0);
            let out = at(a) / r;
            for lean in [-0.62f32, 0.62] {
                let run = (way + out * lean).normalize();
                w.block_turned(
                    if lean > 0.0 { leaf } else { leaf.shade(1.35) },
                    [r * 0.13, r * 0.36, 0.008],
                    (at(a) + run * r * 0.15).to_array(),
                    faced(run, v(0.10 * lean, 0.10, 1.0)),
                );
            }
        }
    }
    for e in [-1.0f32, 1.0] {
        for (turn, long) in [(1.15f32, 0.34f32), (0.42, 0.52)] {
            let run = v(e * turn.sin(), -turn.cos(), 0.0);
            let from = at(0.0) + v(0.0, 0.0, 0.006);
            w.strip(
                bow,
                [from - run * 0.010, from + run * r * long],
                [r * 0.15, 0.008],
                Vec3::Z,
            );
        }
    }
    w
}

/// A bowl of noodles, `r` across half, with an egg in it and two sticks.
pub(crate) fn noodles(bowl: Coat, band: Coat, r: f32) -> Work {
    let k = r / 0.08;
    let mut w = Work::new();
    w.drum(bowl, [0.042, 0.016], [0.0, 0.008, 0.0], UPRIGHT, 0.0)
        .drum(bowl, [0.066, 0.040], [0.0, 0.034, 0.0], over(), 0.36)
        .drum(bowl, [0.080, 0.036], [0.0, 0.070, 0.0], over(), 0.17)
        .drum(band, [0.082, 0.010], [0.0, 0.085, 0.0], UPRIGHT, 0.0)
        .drum(
            Coat::new([0.46, 0.20, 0.05], 0.4),
            [0.073, 0.010],
            [0.0, 0.088, 0.0],
            UPRIGHT,
            0.0,
        );
    let pasta = Coat::new([0.90, 0.74, 0.38], 0.6);
    for i in 0..5 {
        let a = TAU * i as f32 / 5.0;
        let to = |b: f32, r: f32, y: f32| v(r * (a + b).cos(), y, r * (a + b).sin());
        w.line(
            pasta,
            &[
                to(0.0, 0.060, 0.092),
                to(0.5, 0.040, 0.100),
                to(1.3, 0.036, 0.097),
                to(1.9, 0.058, 0.092),
            ],
            0.0065,
        );
    }
    for (x, z) in [(0.022f32, -0.026f32), (-0.020, -0.034)] {
        w.drum(SNOW, [0.020, 0.016], [x, 0.101, z], UPRIGHT, 0.15)
            .drum(BUTTER, [0.010, 0.006], [x, 0.110, z], UPRIGHT, 0.0);
    }
    for (x, z) in [(0.034f32, 0.018f32), (0.022, 0.034), (0.040, 0.034)] {
        w.block(LEAF.shade(1.8), [0.014, 0.008, 0.014], [x, 0.099, z]);
    }
    for x in [0.0f32, 0.022] {
        w.rod(
            UMBER,
            [-0.030 + x, 0.086, 0.030],
            [-0.110 + x * 2.0, 0.196, -0.010],
            0.005,
            0.0,
        );
    }
    w.scaled(k)
}

/// A tortoise with its neck out, in no hurry.
pub(crate) fn tortoise(dark: Coat) -> Work {
    let mut w = Work::new();
    let skin = Coat::new([0.36, 0.38, 0.16], 0.9);
    let shell = Coat::new([0.30, 0.19, 0.07], 0.7);
    let plate = Coat::new([0.60, 0.42, 0.14], 0.7);
    w.drum(skin, [0.070, 0.014], [0.0, 0.024, 0.0], UPRIGHT, 0.0)
        .drum(shell, [0.078, 0.022], [0.0, 0.038, 0.0], UPRIGHT, 0.10)
        .drum(shell, [0.070, 0.028], [0.0, 0.062, 0.0], UPRIGHT, 0.34)
        .drum(shell, [0.046, 0.018], [0.0, 0.084, 0.0], UPRIGHT, 0.55)
        .drum(plate, [0.022, 0.008], [0.0, 0.093, 0.0], UPRIGHT, 0.0);
    for i in 0..6 {
        let a = TAU * (i as f32 + 0.5) / 6.0;
        let out = v(a.sin(), 0.95, a.cos()).normalize();
        w.block_turned(
            plate,
            [0.040, 0.034, 0.010],
            [0.056 * a.sin(), 0.068, 0.056 * a.cos()],
            faced(out.cross(Vec3::Y).cross(out), out),
        );
    }
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            w.rod(
                skin,
                [x * 0.044, 0.030, z * 0.044],
                [x * 0.064, 0.0, z * 0.062],
                0.015,
                0.0,
            );
        }
    }
    w.rod(skin, [0.0, 0.030, 0.060], [0.0, 0.080, 0.112], 0.015, 0.0)
        .put(&ball(skin, 0.022), v(0.0, 0.088, 0.120), Quat::IDENTITY)
        .rod(skin, [0.0, 0.028, -0.066], [0.0, 0.018, -0.098], 0.008, 0.6);
    eyes(&mut w, dark, v(0.0, 0.096, 0.137), 0.022, 0.007);
    w
}

/// A star about the origin, `r` to its points, that looks to `+Z`: caught
/// asleep.
pub(crate) fn star(dark: Coat, r: f32) -> Work {
    let mut w = Work::new();
    let rim: Vec<Vec3> = (0..10)
        .map(|i| {
            let a = TAU * i as f32 / 10.0;
            let r = if i % 2 == 0 { r } else { r * 0.50 };
            v(r * a.sin(), r * a.cos(), 0.0)
        })
        .collect();
    for face in [1.0f32, -1.0] {
        let middle = v(0.0, 0.0, face * r * 0.30);
        for i in 0..10 {
            let (a, b) = (rim[i], rim[(i + 1) % 10]);
            let coat = if i % 2 == 0 {
                BUTTER
            } else {
                BUTTER.shade(0.84)
            };
            facet(&mut w, coat, &[a, b, middle]);
        }
    }
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            dark,
            [r * 0.15, r * 0.045, r * 0.05],
            [e * r * 0.17, r * 0.05, r * 0.215],
            fp4(Quat::from_rotation_z(e * -0.25)),
        );
    }
    w
}

/// A net thrown over whatever stands in a box `[x, y, z]` on `y = 0`, its hem
/// on the floor.
pub(crate) fn thrown_net([x, y, z]: [f32; 3]) -> Work {
    let mut w = Work::new();
    let n = 4;
    // A cushion's roundness: high in the middle and steep at the hem.
    let at = |i: usize, j: usize| {
        let [a, b] = [i, j].map(|i| 2.0 * i as f32 / n as f32 - 1.0);
        let high = (1.0 - a.powi(4)) * (1.0 - b.powi(4));
        v(a * x / 2.0, y * high.sqrt() + 0.002, b * z / 2.0)
    };
    for i in 0..=n {
        for way in [true, false] {
            let run: Vec<Vec3> = (0..=n)
                .map(|j| if way { at(i, j) } else { at(j, i) })
                .collect();
            w.line(stock::HEMP, &run, 0.0045);
        }
    }
    w
}

/// A cushion of cloth, for whoever sleeps on it.
pub(crate) fn cushion(cloth: Coat, trim: Coat, [x, z]: [f32; 2]) -> Work {
    let mut w = Work::new();
    w.stump(cloth, [x, 0.024, z], [0.0, 0.010, 0.0], UPRIGHT, 0.10)
        .stump(
            cloth,
            [x * 0.90, 0.014, z * 0.90],
            [0.0, 0.028, 0.0],
            UPRIGHT,
            0.22,
        );
    for e in [-1.0f32, 1.0] {
        for f in [-1.0f32, 1.0] {
            w.block_turned(
                trim,
                [0.022, 0.020, 0.022],
                [e * x * 0.47, 0.010, f * z * 0.47],
                fp4(Quat::from_rotation_y(FRAC_PI_2 / 2.0)),
            );
        }
    }
    w
}
