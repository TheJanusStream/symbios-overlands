//! What somebody has painted on the armoured car since she was given her new
//! job: her errand's own pattern on the four boxes over her wheels and across
//! her bow, the largest plain faces the chase camera sees of her.
//!
//! A flower wagon has daisies, a baker's car his checked cloth, the hives a
//! comb, the library a shelf of spines and the one that is still in sandbags
//! her old blots; and the one with nothing to do has dots, because there was
//! paint left.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::land_loads::{BLUE, FUR, LEAF, RED, YOLK, cut};
use super::super::super::craftwork::{Coat, Work, along, faced, stock};
use super::errand::ArmouredErrand;
use super::{ARCH_OUT, Fit, dressing};

/// How far a coat of paint stands off the plate (m).
const OFF: f32 = 0.0015;

/// Her errand's pattern on the outboard face of every arch, on the arches'
/// tops or on the lids of the bins that stand there, and across the roof ahead
/// of the turret.
pub(super) fn wear(w: &mut Work, fit: &Fit) {
    let plan = fit.plan;
    for front in [true, false] {
        let a = plan.axle(front);
        let mid = a.y + a.r * 1.10;
        let inner = plan.flank_x(a.z, mid);
        let outer = plan.track * 0.5 + a.w * ARCH_OUT;
        let side = pattern(fit, [a.r * 1.66, a.r * 0.40]);
        // An arch has its top free only where nothing is stowed on it; the
        // bins on the rear ones have lids instead.
        let bare = fit.o == OrnatenessTier::Plain;
        let field = if bare {
            [a.r * 1.60, (outer - inner) * 0.72]
        } else {
            dressing::bin_lid(fit, 1.0).1.map(|v| v * 0.88)
        };
        let top = pattern(fit, field);
        for s in [-1.0f32, 1.0] {
            let out = Vec3::X * s;
            w.set(&side, [s * (outer + OFF), mid, a.z], faced(Vec3::Y, out));
            let at = if bare {
                Vec3::new(s * (outer * 0.52 + inner * 0.48), mid + a.r * 0.275, a.z)
            } else if !front {
                dressing::bin_lid(fit, s).0
            } else {
                continue;
            };
            w.set(&top, (at + Vec3::Y * OFF).to_array(), faced(-out, Vec3::Y));
        }
    }
    let z = plan.at(0.170);
    let across = pattern(fit, [plan.half_width_at(z) * 0.86, plan.at(0.066)]);
    w.set(
        &across,
        [0.0, plan.crown_at(z) + OFF, z],
        faced(Vec3::Z, Vec3::Y),
    );
}

/// The pattern over a field `[long, high]` about the origin, to +Z.
fn pattern(fit: &Fit, [long, high]: [f32; 2]) -> Work {
    let mut w = Work::new();
    match fit.kit.errand {
        ArmouredErrand::Flowers => {
            for (x, y, r, petal) in [
                (-0.33f32, -0.04f32, 0.50f32, stock::LIME),
                (0.03, 0.10, 0.38, RED),
                (0.34, -0.06, 0.46, YOLK),
            ] {
                daisy(&mut w, [x * long, y * high], r * high, petal);
            }
        }
        ArmouredErrand::Bakery => {
            // His checked cloth, two rows of it.
            w.block(stock::LIME, [long, high * 0.84, 0.003], [0.0; 3]);
            let n = ((long / (high * 0.42)).round() as usize).max(4);
            let one = long / n as f32;
            for i in 0..n {
                let row = if i % 2 == 0 { 0.21 } else { -0.21 };
                w.block(
                    RED,
                    [one * 0.98, high * 0.41, 0.005],
                    [((i as f32 + 0.5) / n as f32 - 0.5) * long, row * high, 0.0],
                );
            }
        }
        ArmouredErrand::Bees => {
            let r = high * 0.27;
            let (dx, dy) = (r * 1.62, r * 0.94);
            for (i, (x, y)) in [
                (-2.0f32, 0.0f32),
                (-1.0, 1.0),
                (-1.0, -1.0),
                (0.0, 0.0),
                (1.0, 1.0),
                (1.0, -1.0),
                (2.0, 0.0),
            ]
            .into_iter()
            .enumerate()
            {
                let rim: Vec<[f32; 2]> = (0..6)
                    .map(|i| {
                        let t = TAU * i as f32 / 6.0;
                        [x * dx + r * 0.94 * t.cos(), y * dy + r * 0.94 * t.sin()]
                    })
                    .collect();
                // A cell or two is still full.
                cut(&mut w, if i % 3 == 1 { FUR } else { YOLK }, &rim, 0.0);
            }
        }
        ArmouredErrand::Library => {
            let coats = [RED, YOLK, LEAF, stock::LIME, BLUE, FUR];
            let n = 11;
            let one = long / n as f32;
            for i in 0..n {
                let tall = high * (0.62 + 0.24 * (i as f32 * 0.618).fract());
                w.block(
                    coats[(i * 5) % coats.len()],
                    [one * 0.88, tall, 0.004],
                    [
                        ((i as f32 + 0.5) / n as f32 - 0.5) * long,
                        (tall - high * 0.86) / 2.0,
                        0.0,
                    ],
                );
            }
            w.block(
                FUR.shade(0.6),
                [long * 1.02, high * 0.08, 0.005],
                [0.0, -high * 0.46, 0.0],
            );
        }
        ArmouredErrand::Bagged => {
            for (x, wide, turn, coat) in [
                (-0.30f32, 0.17f32, 0.3f32, fit.p.can),
                (0.02, 0.14, 2.1, fit.p.plate),
                (0.31, 0.18, 4.0, fit.p.can),
            ] {
                let n = 9;
                let rim: Vec<[f32; 2]> = (0..n)
                    .map(|i| {
                        let t = TAU * i as f32 / n as f32;
                        let hop = 0.72 + 0.28 * (3.0 * t + turn).sin();
                        [
                            (x + wide * hop * t.cos()) * long,
                            high * 0.46 * hop * t.sin(),
                        ]
                    })
                    .collect();
                cut(&mut w, coat, &rim, 0.0);
            }
        }
        ArmouredErrand::Kept => {
            for i in 0..5 {
                let x = (i as f32 - 2.0) * 0.205 * long;
                let y = if i % 2 == 0 { 0.10 } else { -0.14 } * high;
                w.drum(
                    [stock::LIME, YOLK, RED][i % 3],
                    [high * [0.27, 0.19][i % 2], 0.004],
                    [x, y, 0.0],
                    along(Vec3::Z),
                    0.0,
                );
            }
        }
    }
    w
}

/// A daisy of the reach `r` about `at`.
fn daisy(w: &mut Work, [x, y]: [f32; 2], r: f32, coat: Coat) {
    let mut petal = Work::new();
    petal.sheet(
        coat,
        &[
            [-r * 0.10, r * 0.20],
            [r * 0.10, r * 0.20],
            [r * 0.24, r * 0.74],
            [0.0, r],
            [-r * 0.24, r * 0.74],
        ],
        0.0,
    );
    let mut one = Work::new();
    one.dialled(&petal, 7).drum(
        if coat == YOLK { FUR } else { YOLK },
        [r * 0.30, 0.006],
        [0.0; 3],
        along(Vec3::Z),
        0.0,
    );
    w.set(&one, [x, y, 0.0], faced(Vec3::Y, Vec3::Z));
}
