//! What a rover carries: what stands on her back, and the arm at her bow
//! with what it needs for it.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::RoverVariant;

use super::super::super::craftwork::land_loads::{BLUE, LEAF, RED, STRAW, YOLK, bee};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, flag, fp4, stock};
use super::errand::RoverErrand;
use super::instruments::{Shell, slab_top};
use super::{Fit, NEAR};

const RUST: Coat = Coat::new([0.46, 0.18, 0.08], 0.95);
const OCHRE: Coat = Coat::new([0.70, 0.44, 0.16], 0.95);
const VIOLET: Coat = Coat::new([0.44, 0.18, 0.62], 0.25);
const TEAL: Coat = Coat::new([0.10, 0.56, 0.54], 0.25);
const ROSE: Coat = Coat::new([0.86, 0.30, 0.44], 0.40);

/// Where her load stands: on the foredeck between the panel and the mast, on
/// the slab's roof, or in a saddle on the shell's back.
fn stand(w: &mut Work, fit: &Fit) -> Vec3 {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    match plan.variant {
        RoverVariant::Surveyor => Vec3::new(-NEAR * 0.004 * l, plan.top(), 0.062 * l),
        RoverVariant::Monolith => Vec3::new(0.0, slab_top(plan) - 0.001 * l, -0.045 * l),
        RoverVariant::Carapace => {
            let s = Shell::of(plan);
            let z = -0.110 * l;
            let y = s.crown(z) + 0.012 * l;
            w.block(
                p.arm,
                [0.170 * l, 0.012 * l, 0.150 * l],
                [0.0, y - 0.006 * l, z],
            );
            for e in [-1.0f32, 1.0] {
                for d in [-1.0f32, 1.0] {
                    w.rod(
                        p.arm,
                        [e * 0.074 * l, y - 0.006 * l, z + d * 0.064 * l],
                        [e * 0.092 * l, s.crown(z) - 0.034 * l, z + d * 0.070 * l],
                        0.0080 * l,
                        0.0,
                    );
                }
            }
            Vec3::new(0.0, y, z)
        }
    }
}

/// Everything of her errand.
pub(super) fn load(w: &mut Work, fit: &Fit) {
    let (k, p) = (fit.k, fit.p);
    let at = stand(w, fit);
    let (what, turn) = match fit.kit.errand {
        RoverErrand::Cores => (cores(p.frame, p.arm), 0.0),
        RoverErrand::Seedling => (seedling(p.frame), 0.0),
        RoverErrand::Ribbons => (ribbons(p.frame, p.strip), 0.0),
        RoverErrand::Crystals => (crystals(), 0.4),
        RoverErrand::Kept => (pup([p.body, p.arm, p.strip]), PI - 0.35),
    };
    w.put(
        &what.scaled(k),
        at - Vec3::Y * 0.004 * k,
        Quat::from_rotation_y(turn),
    );
    arm(w, fit);
}

/// Four cores in a rack, tall as a table, and what they are made of.
fn cores(metal: Coat, dark: Coat) -> Work {
    let mut w = Work::new();
    let h = 0.440;
    w.block(dark, [0.380, 0.030, 0.150], [0.0, 0.015, 0.0]);
    for y in [0.130f32, 0.360] {
        for z in [-0.052f32, 0.052] {
            w.block(metal, [0.380, 0.020, 0.012], [0.0, y, z]);
        }
    }
    for e in [-1.0f32, 1.0] {
        w.block(metal, [0.016, h, 0.110], [e * 0.182, h / 2.0, 0.0]);
    }
    let strata = [RUST, OCHRE, stock::LIME, stock::HEMP, TEAL, stock::SHADE];
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.086;
        let mut y = 0.028;
        for j in 0..5 {
            let hop = ((i * 5 + j) as f32 * 0.618 + 0.3).fract();
            let long = 0.050 + 0.060 * hop;
            w.drum(
                strata[(i * 2 + j * 5) % 6],
                [0.034, long + 0.002],
                [x, y + long / 2.0, 0.0],
                UPRIGHT,
                0.0,
            );
            y += long;
        }
        w.drum(metal, [0.038, 0.026], [x, y + 0.010, 0.0], UPRIGHT, 0.0)
            .drum(
                [RED, YOLK, BLUE, LEAF][i],
                [0.024, 0.022],
                [x, y + 0.030, 0.0],
                UPRIGHT,
                0.2,
            );
    }
    w
}

/// A seedling under a glass that is all ribs, for nobody could see it
/// otherwise: two leaves, a bud, and a bee that has found it already.
fn seedling(metal: Coat) -> Work {
    let mut w = Work::new();
    let over = fp4(Quat::from_rotation_x(PI));
    w.drum(metal, [0.176, 0.026], [0.0, 0.013, 0.0], UPRIGHT, 0.0)
        .drum(RUST, [0.092, 0.120], [0.0, 0.080, 0.0], over, 0.25)
        .drum(RUST, [0.098, 0.026], [0.0, 0.134, 0.0], UPRIGHT, 0.0)
        .drum(
            stock::SHADE,
            [0.084, 0.006],
            [0.0, 0.146, 0.0],
            UPRIGHT,
            0.0,
        )
        .cane(
            LEAF.shade(1.7),
            &[
                [0.0, 0.140, 0.0, 0.013],
                [0.014, 0.230, 0.006, 0.011],
                [0.0, 0.320, 0.0, 0.009],
            ],
        );
    for (e, y, long) in [
        (1.0f32, 0.240f32, 0.120f32),
        (-1.0, 0.280, 0.100),
        (0.6, 0.310, 0.070),
    ] {
        let mut leaf = Work::new();
        leaf.petal(
            LEAF.shade(1.7),
            &[
                [0.0, 0.0, 0.006],
                [long * 0.35, long * 0.30, long * 0.26],
                [long * 0.75, long * 0.38, long * 0.22],
                [long, long * 0.22, 0.001],
            ],
        );
        w.put(
            &leaf,
            Vec3::new(0.0, y, 0.0),
            Quat::from_rotation_y(if e > 0.0 { e - 1.2 } else { PI - 0.3 }),
        );
    }
    w.drum(ROSE, [0.028, 0.050], [0.0, 0.340, 0.0], UPRIGHT, 0.55)
        .drum(YOLK, [0.012, 0.012], [0.0, 0.366, 0.0], UPRIGHT, 0.0)
        .put(
            &bee().scaled(1.3),
            Vec3::new(0.022, 0.352, 0.012),
            Quat::from_rotation_y(0.8),
        );
    // The dome: eight ribs and two hoops.
    let mut rib = Work::new();
    let r = 0.158;
    let run: Vec<Vec3> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            if t < 0.5 {
                Vec3::new(0.0, 0.020 + 0.500 * t, r)
            } else {
                let a = (t - 0.5) * PI;
                Vec3::new(0.0, 0.270 + 0.172 * a.sin(), r * a.cos())
            }
        })
        .collect();
    rib.line(metal, &run, 0.0052);
    w.round(&rib, 8, 0.0);
    let hoop = |y: f32, r: f32| {
        let mut h = Work::new();
        h.annulus(metal, [r, 0.010, 0.010], 16, 0.0);
        (h, y)
    };
    for (h, y) in [hoop(0.270, r), hoop(0.160, r)] {
        w.put(&h, Vec3::new(0.0, y, 0.0), Quat::from_rotation_x(PI / 2.0));
    }
    w.drum(metal, [0.026, 0.016], [0.0, 0.446, 0.0], UPRIGHT, 0.0)
        .drum(metal, [0.012, 0.030], [0.0, 0.462, 0.0], UPRIGHT, 0.3);
    w
}

/// A mast of ribbons with a wind-wheel on top.
fn ribbons(metal: Coat, trim: Coat) -> Work {
    let mut w = Work::new();
    let h = 0.560;
    w.drum(metal, [0.080, 0.024], [0.0, 0.012, 0.0], UPRIGHT, 0.2)
        .rod(metal, [0.0, 0.010, 0.0], [0.0, h + 0.030, 0.0], 0.012, 0.3)
        .drum(trim, [0.030, 0.016], [0.0, h - 0.085, 0.0], UPRIGHT, 0.0);
    for (i, coat) in [RED, OCHRE, YOLK, TEAL, VIOLET, ROSE]
        .into_iter()
        .enumerate()
    {
        let y = h - 0.110 - 0.050 * i as f32;
        let long = 0.400 - 0.030 * ((i * 5) % 6) as f32;
        let fan = (i as f32 - 2.5) * 0.20;
        w.put(
            &flag::streaming(coat, [long, 0.036], 0.7, 5),
            Vec3::new(0.0, y, -0.006),
            Quat::from_rotation_y(fan) * Quat::from_rotation_x(-0.10),
        );
    }
    // The wheel: six sails in turn, seen from behind.
    let mut wheel = Work::new();
    for i in 0..6 {
        let mut sail = Work::new();
        let coat = [ROSE, YOLK, TEAL][i % 3];
        sail.sheet(
            coat,
            &[[0.0, 0.0], [0.050, 0.040], [0.046, 0.094], [0.0, 0.104]],
            0.0,
        );
        wheel.put(
            &sail,
            Vec3::ZERO,
            Quat::from_rotation_z(TAU * i as f32 / 6.0) * Quat::from_rotation_y(0.25),
        );
    }
    wheel.drum(metal, [0.016, 0.030], [0.0; 3], along(Vec3::Z), 0.0);
    w.put(
        &wheel,
        Vec3::new(0.0, h + 0.020, -0.016),
        Quat::from_rotation_y(PI),
    );
    w
}

/// Crystals in a crate of straw, the largest as long as an arm.
fn crystals() -> Work {
    let mut w = Work::new();
    let (wide, high, deep) = (0.330f32, 0.120f32, 0.230f32);
    w.block(
        OCHRE.shade(0.55),
        [wide * 0.96, high * 0.7, deep * 0.94],
        [0.0, high * 0.36, 0.0],
    );
    for y in [0.028f32, 0.094] {
        for s in [-1.0f32, 1.0] {
            w.block(OCHRE, [wide, 0.042, 0.014], [0.0, y, s * deep / 2.0])
                .block(OCHRE, [0.014, 0.042, deep], [s * wide / 2.0, y, 0.0]);
        }
    }
    for i in 0..9 {
        let a = i as f32 * 2.4;
        w.block_turned(
            STRAW,
            [0.090, 0.012, 0.030],
            [0.110 * a.cos(), high * 0.76, 0.076 * a.sin()],
            fp4(Quat::from_rotation_y(a * 1.7) * Quat::from_rotation_z(0.3 * a.sin())),
        );
    }
    for (x, z, long, r, lean, coat) in [
        (0.010f32, 0.0f32, 0.360f32, 0.052f32, 0.10f32, VIOLET),
        (0.082, 0.026, 0.240, 0.038, -0.42, TEAL),
        (-0.080, 0.012, 0.260, 0.040, 0.46, ROSE),
        (-0.030, -0.066, 0.170, 0.030, 0.30, VIOLET.shade(1.6)),
        (0.052, -0.062, 0.150, 0.028, -0.30, TEAL.shade(1.5)),
        (-0.116, -0.040, 0.120, 0.024, 0.70, ROSE.shade(1.2)),
    ] {
        // Six-sided: three slabs across one another, and a point.
        let mut one = Work::new();
        let side = r * 1.15;
        for i in 0..3 {
            let q = Quat::from_rotation_y(PI * i as f32 / 3.0);
            one.block_turned(
                coat,
                [side, long * 0.78, r * 1.98],
                [0.0, long * 0.39, 0.0],
                fp4(q),
            )
            .stump(
                coat,
                [side, long * 0.24, r * 1.98],
                [0.0, long * 0.89, 0.0],
                fp4(q),
                0.86,
            );
        }
        w.put(
            &one,
            Vec3::new(x, high * 0.52, z),
            Quat::from_rotation_z(lean) * Quat::from_rotation_x(-lean * 0.4 + z),
        );
    }
    w
}

/// The pup: a rover of her own kind, no bigger than a cat, in a scarf. It
/// looks along +Z.
fn pup([paint, dark, trim]: [Coat; 3]) -> Work {
    let mut w = Work::new();
    let ahead = along(Vec3::Z);
    let side = along(Vec3::X);
    // Three little wheels a side, and the body on them.
    for e in [-1.0f32, 1.0] {
        for z in [-0.080f32, 0.0, 0.080] {
            w.drum(dark, [0.038, 0.036], [e * 0.096, 0.038, z], side, 0.0)
                .drum(trim, [0.017, 0.042], [e * 0.096, 0.038, z], side, 0.0);
        }
    }
    w.block(dark, [0.180, 0.024, 0.200], [0.0, 0.046, 0.0])
        .block(paint, [0.150, 0.100, 0.200], [0.0, 0.100, 0.0])
        .block(stock::LIME, [0.120, 0.050, 0.010], [0.0, 0.100, 0.100])
        .drum(RED, [0.044, 0.030], [0.0, 0.158, 0.060], UPRIGHT, 0.0);
    for i in 0..2 {
        w.put(
            &flag::streaming(RED, [0.130 - 0.03 * i as f32, 0.034], 0.8, 3),
            Vec3::new(-0.030 + 0.012 * i as f32, 0.152 - 0.012 * i as f32, 0.030),
            Quat::from_rotation_y(0.5 - 0.3 * i as f32),
        );
    }
    // The head, a little to one side, all eyes.
    let mut head = Work::new();
    head.block(paint, [0.140, 0.088, 0.096], [0.0, 0.044, 0.0])
        .block(dark, [0.150, 0.012, 0.106], [0.0, 0.080, 0.0]);
    for e in [-1.0f32, 1.0] {
        head.drum(dark, [0.040, 0.030], [e * 0.038, 0.050, 0.050], ahead, 0.0)
            .drum(
                stock::LIME,
                [0.034, 0.032],
                [e * 0.038, 0.050, 0.052],
                ahead,
                0.0,
            )
            .drum(
                stock::SHADE,
                [0.019, 0.034],
                [e * 0.034, 0.048, 0.053],
                ahead,
                0.0,
            )
            .drum(
                stock::LIME,
                [0.006, 0.036],
                [e * 0.034 + 0.007, 0.056, 0.053],
                ahead,
                0.0,
            );
    }
    head.rod(
        dark,
        [0.040, 0.080, -0.020],
        [0.062, 0.160, -0.034],
        0.005,
        0.0,
    )
    .drum(trim, [0.013, 0.022], [0.062, 0.162, -0.034], UPRIGHT, 0.0);
    w.put(
        &head,
        Vec3::new(0.0, 0.166, 0.062),
        Quat::from_rotation_z(0.18),
    );
    // A stub of a tail that would wag.
    w.line(
        dark,
        &[
            Vec3::new(0.0, 0.130, -0.092),
            Vec3::new(0.0, 0.176, -0.128),
            Vec3::new(0.014, 0.216, -0.126),
        ],
        0.009,
    );
    w
}

/// The arm at her bow, folded, with a hand at its end and in it what the
/// errand needs.
fn arm(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let x = -NEAR * plan.half_w() * 0.62;
    let z0 = plan.nose_z();
    let shoulder = Vec3::new(x, plan.top() * 0.4, z0 + 0.022 * l);
    let elbow = Vec3::new(x, plan.top() + 0.118 * l, z0 + 0.012 * l);
    let wrist = Vec3::new(x * 0.72, plan.top() + 0.060 * l, z0 + 0.116 * l);
    let side = along(Vec3::X);
    // Its bracket on the bow plate.
    w.block(
        p.arm,
        [0.052 * l, 0.050 * l, 0.040 * l],
        [x, plan.top() * 0.2, z0 + 0.008 * l],
    )
    .bar(p.frame, shoulder.to_array(), elbow.to_array(), 0.020 * l)
    .bar(p.frame, elbow.to_array(), wrist.to_array(), 0.016 * l);
    for (at, r) in [(shoulder, 0.022f32), (elbow, 0.020), (wrist, 0.015)] {
        w.drum(p.arm, [r * l, 0.036 * l], at.to_array(), side, 0.0)
            .drum(p.strip, [r * l * 0.5, 0.040 * l], at.to_array(), side, 0.0);
    }
    // A cable along it, let out for the bends.
    w.line(
        RED,
        &[
            shoulder + Vec3::new(0.012, 0.010, 0.022) * l,
            shoulder.lerp(elbow, 0.6) + Vec3::new(0.012, 0.0, 0.026) * l,
            elbow + Vec3::new(0.012, 0.020, 0.004) * l,
            elbow.lerp(wrist, 0.5) + Vec3::new(0.012, 0.018, 0.0) * l,
            wrist + Vec3::new(0.008, 0.012, 0.0) * l,
        ],
        0.0036 * l,
    );
    // The hand: three fingers round what it holds.
    let grip = wrist + Vec3::new(0.0, -0.030, 0.020) * l;
    w.bar(p.frame, wrist.to_array(), grip.to_array(), 0.014 * l);
    for e in [-1.0f32, 1.0] {
        w.bar(
            p.arm,
            grip.to_array(),
            (grip + Vec3::new(e * 0.018, -0.010, 0.006) * l).to_array(),
            0.007 * l,
        )
        .bar(
            p.arm,
            (grip + Vec3::new(e * 0.018, -0.008, 0.006) * l).to_array(),
            (grip + Vec3::new(e * 0.009, -0.036, 0.010) * l).to_array(),
            0.006 * l,
        );
    }
    let mut tool = Work::new();
    match fit.kit.errand {
        RoverErrand::Cores => {
            // A drill: a stem with its thread, and a crown.
            tool.rod(p.arm, [0.0, 0.075, 0.0], [0.0, -0.170, 0.0], 0.012, 0.0)
                .drum(YOLK, [0.030, 0.050], [0.0, -0.030, 0.0], UPRIGHT, 0.0);
            for i in 0..4 {
                tool.block_turned(
                    p.frame,
                    [0.054, 0.008, 0.020],
                    [0.0, -0.080 - 0.024 * i as f32, 0.0],
                    fp4(Quat::from_rotation_y(0.8 * i as f32) * Quat::from_rotation_z(0.35)),
                );
            }
        }
        RoverErrand::Seedling => {
            // The watering can, with a rose on its spout.
            let can = Coat::new([0.12, 0.44, 0.40], 0.40);
            tool.drum(can, [0.052, 0.084], [0.0, -0.080, 0.0], UPRIGHT, 0.12)
                .rod(can, [0.036, -0.102, 0.0], [0.122, -0.030, 0.0], 0.012, 0.0)
                .drum(
                    can,
                    [0.024, 0.016],
                    [0.126, -0.027, 0.0],
                    along(Vec3::new(0.8, 0.6, 0.0)),
                    0.0,
                )
                .line(
                    can,
                    &[
                        Vec3::new(0.030, -0.040, 0.0),
                        Vec3::new(0.0, -0.004, 0.0),
                        Vec3::new(-0.066, -0.026, 0.0),
                        Vec3::new(-0.046, -0.090, 0.0),
                    ],
                    0.006,
                );
        }
        RoverErrand::Ribbons => {
            tool.rod(p.frame, [0.0, 0.075, 0.0], [0.0, -0.110, 0.0], 0.005, 0.0);
            for (i, coat) in [ROSE, TEAL].into_iter().enumerate() {
                tool.put(
                    &flag::streaming(coat, [0.150, 0.026], 0.6, 4),
                    Vec3::new(0.0, -0.070 - 0.026 * i as f32, 0.0),
                    Quat::from_rotation_y(0.4 - 0.5 * i as f32),
                );
            }
        }
        RoverErrand::Crystals => {
            // A glass to look at them with.
            tool.rod(p.arm, [0.0, 0.075, 0.0], [0.0, -0.060, 0.0], 0.009, 0.0)
                .put(
                    &{
                        let mut ring = Work::new();
                        ring.annulus(stock::BRASS, [0.054, 0.012, 0.014], 14, 0.0)
                            .annulus(stock::LIME, [0.046, 0.016, 0.008], 14, 0.0);
                        ring
                    },
                    Vec3::new(0.0, -0.112, 0.0),
                    Quat::from_rotation_y(0.5),
                );
        }
        RoverErrand::Kept => {
            // A duster, for after the drive.
            tool.rod(RED, [0.0, 0.075, 0.0], [0.0, -0.060, 0.0], 0.009, 0.0);
            for (i, coat) in [YOLK, ROSE, YOLK].into_iter().enumerate() {
                tool.drum(
                    coat,
                    [0.046 - 0.006 * (i % 2) as f32, 0.036],
                    [0.0, -0.066 - 0.028 * i as f32, 0.0],
                    UPRIGHT,
                    0.3,
                );
            }
        }
    }
    w.put(
        &tool.scaled(fit.k),
        grip + Vec3::new(0.0, -0.020, 0.001) * l,
        Quat::from_rotation_y(PI * 0.5),
    );
}
