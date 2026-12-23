//! The buggy's skins: a bonnet over her front suspension, a panel on either
//! flank between the rails, and what somebody has painted on them. What is
//! painted is her theme's: flames at the roadside, a chequer at the track, a
//! sun over the sea at the resort, daisies in the suburbs, a patchwork with a
//! shark's grin in the ruins, a star and fringes out west.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, ThemeArchetype, WearTier};

use super::super::super::craftwork::land_loads::{self as goods, RED, YOLK, cut};
use super::super::super::craftwork::{Coat, Work, along, fp4, stock};
use super::{Fit, sweep};

/// The bonnet's crown over its half-width.
const CROWN: f32 = 0.52;

const SEA: Coat = Coat::new([0.05, 0.38, 0.42], 0.45);
const HIDE: Coat = Coat::new([0.40, 0.21, 0.09], 0.85);
const DUST: Coat = Coat::new([0.60, 0.47, 0.30], 1.0);

type P = [f32; 2];

/// A star of `n` points, `r` across half.
fn star(n: usize, r: f32, waist: f32) -> Vec<P> {
    (0..2 * n)
        .map(|i| {
            let a = FRAC_PI_2 + PI * i as f32 / n as f32;
            let r = if i % 2 == 0 { r } else { r * waist };
            [r * a.cos(), r * a.sin()]
        })
        .collect()
}

/// A daisy, `r` across half, lying in the plane of X and Y.
fn daisy(r: f32) -> Work {
    let mut petal = Work::new();
    petal.sheet(
        stock::LIME,
        &[
            [-r * 0.10, r * 0.20],
            [r * 0.10, r * 0.20],
            [r * 0.22, r * 0.72],
            [r * 0.12, r],
            [-r * 0.12, r],
            [-r * 0.22, r * 0.72],
        ],
        0.0,
    );
    let mut w = Work::new();
    w.dialled(&petal, 8).drum(
        YOLK,
        [r * 0.30, 0.010],
        [0.0, 0.0, 0.003],
        along(Vec3::Z),
        0.3,
    );
    w
}

/// The bonnet: one upper half-pipe from the front hoop to the nose, lying on
/// the shoulder rails. Its stations stand evenly: a sweep is smoothed through
/// them, and a long stretch beside a short one leaves the plan that
/// [`on_bonnet`] paints by.
pub(super) fn bonnet(fit: &Fit) -> Generator {
    let f = fit.f;
    let l = f.l;
    let from = f.dash_z + 0.004 * l;
    let mut points: Vec<([f32; 3], f32)> = (0..=4)
        .map(|i| from + (f.nose_z - from) * i as f32 / 4.0)
        .map(|z| ([0.0, f.plan.shoulder(z), z], f.plan.hw(z) * 0.99))
        .collect();
    let nose = f.nose_z + 0.022 * l;
    points.push((
        [0.0, f.plan.shoulder(f.nose_z) - 0.004 * l, nose],
        f.plan.hw(f.nose_z) * 0.50,
    ));
    sweep(
        &points,
        16,
        [1.0, CROWN, 1.0],
        [0.0, 0.5],
        0.92,
        fit.c.frame.clone(),
    )
}

/// The point on the bonnet over its path at `z`, `x` of its half-width from
/// the middle, and the way it looks there. The path falls toward the nose, and
/// a sweep's rings stand square to it: the crown lies well ahead of its `z`.
fn on_bonnet(fit: &Fit, x: f32, z: f32) -> (Vec3, Vec3) {
    let f = fit.f;
    let at = |z: f32| {
        let r = f.plan.hw(z) * 0.99;
        let up = r * (1.0 - x * x).max(0.0).sqrt();
        let step = 0.02 * f.l;
        let climb = (f.plan.shoulder(z + step) - f.plan.shoulder(z - step)) / (2.0 * step * CROWN);
        let over = Vec3::new(0.0, 1.0, -climb).normalize() * up;
        Vec3::new(x * r, f.plan.shoulder(z) + CROWN * over.y, z + over.z)
    };
    let e = 0.01 * f.l;
    let run = at(z + e) - at(z - e);
    let across = Vec3::new(1.0, -CROWN * x / (1.0 - x * x).max(0.05).sqrt(), 0.0);
    (at(z), run.cross(across).normalize())
}

/// A painted line down the bonnet, `x` of its half-width off the middle.
fn line_down(w: &mut Work, fit: &Fit, coat: Coat, x: f32, wide: f32) {
    let f = fit.f;
    let from = f.dash_z + 0.012 * f.l;
    let run: Vec<(Vec3, Vec3)> = (0..=7)
        .map(|i| on_bonnet(fit, x, from + (f.nose_z - from) * i as f32 / 7.0))
        .collect();
    for pair in run.windows(2) {
        let [(a, n), (b, m)] = [pair[0], pair[1]];
        let lap = (b - a).normalize() * 0.004;
        w.strip(coat, [a - lap, b + lap], [wide, 0.012], n + m);
    }
}

/// One flame, licking back from its root at the origin along -X.
fn flame(k: f32, d: f32) -> Vec<P> {
    [
        [0.10, 0.44],
        [-0.10, 0.40],
        [-0.42, 0.46],
        [-0.86, 0.36],
        [-0.48, 0.26],
        [-0.22, 0.18],
        [-0.55, 0.12],
        [-1.0, -0.06],
        [-0.55, -0.08],
        [-0.20, -0.08],
        [-0.40, -0.22],
        [-0.74, -0.36],
        [-0.30, -0.36],
        [0.10, -0.44],
    ]
    .map(|[x, y]: P| [d * x * k, y * k * 0.62])
    .to_vec()
}

/// What is painted on a flank of `[long, high]`, whose front is to `d` along
/// the drawing's own X.
fn picture(fit: &Fit, [long, high]: P, d: f32) -> Work {
    use ThemeArchetype::*;
    let p = fit.p;
    let mut w = Work::new();
    let (a, b) = (long / 2.0, high / 2.0);
    match fit.kit.style {
        CoastalResort => {
            // The sun goes down into the sea.
            let mut ray = Work::new();
            ray.sheet(
                YOLK,
                &[
                    [-0.05 * high, 0.36 * high],
                    [0.05 * high, 0.36 * high],
                    [0.0, 0.50 * high],
                ],
                0.0,
            );
            let mut sun = Work::new();
            sun.dialled(&ray, 10)
                .drum(YOLK, [0.30 * high, 0.008], [0.0; 3], along(Vec3::Z), 0.0);
            w.put(
                &sun,
                Vec3::new(d * a * 0.16, -0.02 * high, 0.002),
                Quat::IDENTITY,
            );
            for (i, (coat, y)) in [
                (stock::LIME, -0.02f32),
                (SEA, -0.08),
                (SEA.shade(0.6), -0.24),
            ]
            .into_iter()
            .enumerate()
            {
                let n = 12;
                let mut rim: Vec<P> = (0..=n)
                    .map(|j| {
                        let t = j as f32 / n as f32;
                        let crest = ((t * 4.0 + 0.3 * i as f32) * TAU).sin();
                        [(t - 0.5) * long * 0.98, (y + 0.045 * crest) * high]
                    })
                    .collect();
                rim.push([a * 0.98, -b * 0.96]);
                rim.push([-a * 0.98, -b * 0.96]);
                cut(&mut w, coat, &rim, 0.006 + 0.004 * i as f32);
            }
        }
        Suburban => {
            for (x, y, r) in [
                (0.42f32, 0.10f32, 0.36f32),
                (-0.12, -0.18, 0.27),
                (-0.56, 0.16, 0.31),
            ] {
                w.put(
                    &daisy(r * high),
                    Vec3::new(d * x * a, y * high, 0.005),
                    Quat::from_rotation_z(x),
                );
            }
            w.block(
                p.accent,
                [long * 0.97, high * 0.09, 0.008],
                [0.0, -b * 0.86, 0.0],
            );
        }
        PostApoc => {
            // Patched with what there was.
            for (x, y, wide, tall, turn, coat) in [
                (0.44f32, 0.10f32, 0.46f32, 0.66f32, 0.07f32, p.rust),
                (-0.20, -0.08, 0.40, 0.72, -0.05, p.primer),
                (-0.68, 0.14, 0.30, 0.56, 0.10, p.can),
            ] {
                let mut plate = Work::new();
                let [u, v] = [wide * long / 2.0, tall * high / 2.0];
                plate.block(coat, [2.0 * u, 2.0 * v, 0.010], [0.0; 3]);
                for (i, j) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                    plate.block(
                        stock::IRON,
                        [0.018, 0.018, 0.018],
                        [i * (u - 0.022), j * (v - 0.022), 0.0],
                    );
                }
                w.put(
                    &plate,
                    Vec3::new(d * x * a, y * high, 0.004),
                    Quat::from_rotation_z(turn),
                );
            }
        }
        WildWest => {
            let gold = YOLK.shade(0.8);
            w.block(HIDE, [long * 0.97, high * 0.86, 0.008], [0.0, 0.0, -0.001]);
            let mut mark = Work::new();
            mark.sheet(gold, &star(5, high * 0.27, 0.42), 0.007);
            // A horseshoe round it, open to the top so that no luck runs out.
            for i in 0..=9 {
                let t = FRAC_PI_2 + 0.55 + (TAU - 1.1) * i as f32 / 9.0;
                mark.block_turned(
                    stock::IRON,
                    [high * 0.095, high * 0.24, 0.012],
                    [high * 0.36 * t.cos(), high * 0.36 * t.sin(), 0.006],
                    fp4(Quat::from_rotation_z(t)),
                );
            }
            w.put(&mark, Vec3::new(d * a * 0.30, 0.0, 0.0), Quat::IDENTITY);
            let n = 12;
            for i in 0..n {
                let x = ((i as f32 + 0.5) / n as f32 - 0.5) * long * 0.96;
                let h = high * if i % 2 == 0 { 0.30 } else { 0.24 };
                w.stump(
                    HIDE.shade(0.62),
                    [long / n as f32 * 0.66, h, 0.010],
                    [x, b * 0.92 - h / 2.0, 0.008],
                    fp4(Quat::from_rotation_x(PI)),
                    0.7,
                );
            }
        }
        SportsRec => {
            // Two slanting stripes and a chequer along the sill.
            for (x, wide, coat) in [(0.30f32, 0.17f32, p.accent), (0.02, 0.07, stock::LIME)] {
                let [u, v] = [wide * long / 2.0, b * 0.97];
                let m = d * x * long;
                let lean = d * 0.16 * long;
                cut(
                    &mut w,
                    coat,
                    &[
                        [m - u - lean, -v],
                        [m + u - lean, -v],
                        [m + u + lean, v],
                        [m - u + lean, v],
                    ],
                    0.004,
                );
            }
            let n = 14;
            let s = long * 0.96 / n as f32;
            w.block(
                stock::LIME,
                [long * 0.96, 2.0 * s, 0.006],
                [0.0, -b * 0.96 + s, 0.004],
            );
            for i in 0..n {
                w.block(
                    stock::SHADE,
                    [s, s, 0.006],
                    [
                        (i as f32 + 0.5) * s - long * 0.48,
                        -b * 0.96 + s * (0.5 + (i % 2) as f32),
                        0.007,
                    ],
                );
            }
        }
        _ => {
            for (i, (coat, k)) in [(RED, 1.0f32), (stock::CORK, 0.80), (YOLK, 0.56)]
                .into_iter()
                .enumerate()
            {
                let mut one = Work::new();
                cut(&mut one, coat, &flame(high * 1.12 * k, d), 0.0);
                w.put(
                    &one,
                    Vec3::new(d * (a - high * 0.115 * k), 0.0, 0.004 + 0.004 * i as f32),
                    Quat::IDENTITY,
                );
            }
        }
    }
    w
}

/// The two flank panels, plain with a line along the foot on a plain buggy,
/// and painted on any other; dust on them where she is not new, and a
/// sticking plaster where she has been in the wars.
pub(super) fn flanks(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    let long = f.dash_z - f.main_z - 0.008 * l;
    let high = 2.0 * f.depth;
    let mid = (f.dash_z + f.main_z) / 2.0;
    for s in [-1.0f32, 1.0] {
        let d = -s;
        let mut side = Work::new();
        side.block(p.frame, [long, high, 0.008], [0.0; 3]);
        // What lies over all the paint there is.
        let over = if fit.o == OrnatenessTier::Plain {
            0.009
        } else {
            0.021
        };
        if fit.o == OrnatenessTier::Plain {
            side.block(
                p.accent,
                [long * 0.98, high * 0.12, 0.007],
                [0.0, -high * 0.24, 0.004],
            )
            .block(
                p.accent,
                [long * 0.98, high * 0.04, 0.007],
                [0.0, -high * 0.12, 0.004],
            );
        } else {
            side.put(
                &picture(fit, [long, high], d),
                Vec3::Z * 0.003,
                Quat::IDENTITY,
            );
        }
        if fit.wear != WearTier::Pristine {
            // Sand thrown up along the sill, higher aft.
            let n = 9;
            let mut rim: Vec<P> = (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    let hop = (i as f32 * 0.618 + 0.2).fract();
                    [
                        d * (0.5 - t) * long * 0.99,
                        high * (-0.47 + 0.10 * hop + 0.16 * t * t),
                    ]
                })
                .collect();
            rim.push([-d * long * 0.495, -high * 0.49]);
            rim.push([d * long * 0.495, -high * 0.49]);
            cut(&mut side, DUST, &rim, over);
        }
        if fit.wear == WearTier::Battered {
            for turn in [0.75f32, -0.75] {
                side.block_turned(
                    p.tape,
                    [high * 0.42, high * 0.13, over * 0.85],
                    [-d * long * 0.36, high * 0.22, over * 0.80 + 0.001 * turn],
                    fp4(Quat::from_rotation_z(turn)),
                );
            }
        }
        let x = f.plan.hw(mid) - 0.003 * l;
        w.put(
            &side,
            Vec3::new(s * x, 0.0, mid),
            Quat::from_rotation_y(s * FRAC_PI_2),
        );
    }
}

/// What is on the bonnet and the nose.
pub(super) fn nose(w: &mut Work, fit: &Fit) {
    use ThemeArchetype::*;
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    // A figure lying on the bonnet looks up out of it, its top aft.
    let lying = |z: f32| {
        let (at, up) = on_bonnet(fit, 0.0, z);
        (at, Quat::from_rotation_arc(Vec3::Z, up))
    };
    let xn = f.plan.hw(f.nose_z);
    let (lo, hi) = (f.plan.floor(f.nose_z), f.plan.shoulder(f.nose_z));
    let mid = (f.front.z + f.dash_z) / 2.0;
    if fit.o != OrnatenessTier::Plain || fit.kit.style == PostApoc {
        match fit.kit.style {
            CoastalResort => {
                line_down(w, fit, YOLK, -0.24, 0.014 * l);
                line_down(w, fit, SEA, 0.0, 0.018 * l);
                line_down(w, fit, YOLK, 0.24, 0.014 * l);
            }
            Suburban => {
                let (at, turn) = lying(mid);
                // The bonnet falls away under so wide a flower: it is nailed
                // on through its middle, the nail's end in the skin.
                let mut nail = Work::new();
                nail.drum(
                    YOLK,
                    [0.012 * l, 0.010 * l],
                    [0.0, 0.0, 0.0025 * l],
                    along(Vec3::Z),
                    0.0,
                );
                w.put(&daisy(0.058 * l), at + Vec3::Y * 0.004, turn)
                    .put(&nail, at, turn);
            }
            PostApoc => {
                // A grin on a plate across the nose hoop.
                let z = f.nose_z + 0.012 * l;
                let (wide, high) = (xn * 3.4, (hi - lo) + 0.050 * l);
                let mut grin = Work::new();
                grin.block(p.rust, [wide, high, 0.008 * l], [0.0; 3]);
                let front = 0.0055 * l;
                let mouth = |t: f32, up: f32| {
                    let y = -0.02 + up * 0.17 * (1.0 - t * t) + 0.16 * t * t;
                    [t * wide * 0.44, (y - 0.14) * high]
                };
                let mut rim: Vec<P> = (0..=6).map(|i| mouth(i as f32 / 3.0 - 1.0, -1.0)).collect();
                rim.extend((1..6).map(|i| mouth(1.0 - i as f32 / 3.0, 0.45)));
                cut(&mut grin, stock::SHADE, &rim, front);
                for i in 0..6 {
                    let t = (i as f32 - 2.5) / 3.3;
                    let [x, top] = mouth(t, 0.45);
                    let [_, foot] = mouth(t, -1.0);
                    let u = wide * 0.055;
                    let long = (top - foot) * 0.58;
                    grin.sheet(
                        stock::LIME,
                        &[[x - u, top], [x, top - long], [x + u, top]],
                        front + 0.002,
                    );
                    if i < 5 {
                        let [x, foot] = mouth(t + 0.15, -1.0);
                        grin.sheet(
                            stock::LIME,
                            &[[x - u, foot], [x + u, foot], [x, foot + long * 0.8]],
                            front + 0.003,
                        );
                    }
                }
                for s in [-1.0f32, 1.0] {
                    let at = [s * wide * 0.27, high * 0.26, front];
                    grin.drum(stock::LIME, [high * 0.15, 0.008], at, along(Vec3::Z), 0.0)
                        .drum(
                            stock::SHADE,
                            [high * 0.065, 0.012],
                            [at[0] - s * high * 0.04, at[1] - high * 0.02, front],
                            along(Vec3::Z),
                            0.0,
                        )
                        .block_turned(
                            p.rust,
                            [high * 0.36, high * 0.13, 0.018],
                            [at[0], at[1] + high * 0.12, front],
                            fp4(Quat::from_rotation_z(s * 0.42)),
                        );
                }
                w.put(&grin, Vec3::new(0.0, (lo + hi) / 2.0, z), Quat::IDENTITY);
            }
            WildWest => {
                let (at, up) = on_bonnet(fit, 0.0, f.front.z);
                w.put(
                    &goods::steer_skull().scaled(1.1 * fit.k),
                    at,
                    Quat::from_rotation_arc(Vec3::Z, (up + Vec3::Z * 0.6).normalize()),
                );
            }
            SportsRec => {
                line_down(w, fit, p.accent, -0.26, 0.026 * l);
                line_down(w, fit, p.accent, 0.26, 0.026 * l);
                let (at, turn) = lying(mid);
                w.put(&chequered(0.046 * l), at + Vec3::Y * 0.007, turn);
            }
            _ => {
                // Two trumpets, for the bends.
                for (x, long) in [(-0.35f32, 0.115f32), (0.35, 0.090)] {
                    let (at, up) = on_bonnet(fit, x, mid);
                    let y = at.y + up.y * 0.022 * l;
                    let (a, b) = (at.z - 0.030 * l, at.z - 0.030 * l + long * l);
                    w.rod(p.bright, [at.x, y, b], [at.x, y, a], 0.022 * l, 0.72)
                        .rod(
                            p.bright,
                            [at.x, y, b - 0.004 * l],
                            [at.x, y, b],
                            0.025 * l,
                            0.0,
                        )
                        .drum(
                            p.can_red,
                            [0.013 * l, 0.022 * l],
                            [at.x, y, a],
                            along(Vec3::Z),
                            0.0,
                        )
                        .block(
                            p.bright,
                            [0.010 * l, 0.030 * l, 0.016 * l],
                            [at.x, y - 0.016 * l, a + 0.014 * l],
                        );
                }
            }
        }
    }
    if fit.kit.style == Suburban {
        lashes(w, fit, [xn, hi]);
    }
}

/// A chequered roundel, `r` across half.
fn chequered(r: f32) -> Work {
    let mut w = Work::new();
    let axis = along(Vec3::Z);
    w.drum(stock::SHADE, [r, 0.006], [0.0; 3], axis, 0.0).drum(
        stock::LIME,
        [r * 0.86, 0.010],
        [0.0; 3],
        axis,
        0.0,
    );
    let s = r * 0.29;
    for i in 0..4 {
        for j in 0..4 {
            if (i + j) % 2 == 0 {
                w.block(
                    stock::SHADE,
                    [s, s, 0.014],
                    [(i as f32 - 1.5) * s, (j as f32 - 1.5) * s, 0.0],
                );
            }
        }
    }
    w
}

/// Lashes over both headlamps.
fn lashes(w: &mut Work, fit: &Fit, [xn, hi]: P) {
    let l = fit.f.l;
    let k = l / 2.7 * 0.80;
    for s in [-1.0f32, 1.0] {
        let at = Vec3::new(
            s * xn * 1.15,
            hi + 0.024 * l,
            fit.f.nose_z + 0.020 * l + 0.046 * k,
        );
        for i in 0..5 {
            let a = FRAC_PI_2 + (i as f32 - 2.0) * 0.36;
            let way = Vec3::new(a.cos(), a.sin(), 0.55).normalize();
            let root = at + Vec3::new(a.cos(), a.sin(), 0.0) * 0.088 * k;
            w.stump(
                stock::SHADE,
                [0.018 * k, 0.082 * k, 0.010 * k],
                (root + way * 0.036 * k).to_array(),
                along(way),
                0.6,
            );
        }
    }
}
