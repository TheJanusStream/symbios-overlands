//! What is painted on her and fixed to her: the chequers and the figures of
//! her upper wing, her ailerons, her tail's lines, her engine's cylinders,
//! the cuffs of her struts, and what wear has had mended.
//!
//! She is the barnstormer of the four: seen from behind she is a big wing in
//! chequers over two open cockpits.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{radial_cylinder, steps};
use super::super::super::craftwork::{Coat, Work, along, fp4, stock};
use super::super::foil::{Foil, Thin};
use super::super::trim::{self, EDGE, SEAM, SEAM_OFF};
use super::{Fit, FusePlan, fuselage, gear, tail, wings};

/// Her four surfaces.
pub(super) struct Foils {
    pub(super) lower: Foil,
    pub(super) upper: Foil,
    pub(super) stab: Foil,
    pub(super) fin: Foil,
}

impl Foils {
    pub(super) fn new(plan: &FusePlan) -> Self {
        let [lower, upper] = wings::paths(plan);
        Self {
            lower: Foil::new(&lower, super::THICK, Thin::Up),
            upper: Foil::new(&upper, super::THICK, Thin::Up),
            stab: Foil::new(&tail::stab_path(plan), tail::STAB_THICK, Thin::Up),
            fin: Foil::new(&tail::fin_points(plan, 0.0), tail::FIN_WIDTH, Thin::Across),
        }
    }
}

/// The chequers on either half of her upper wing: from the first station to
/// the last, in so many columns, and in four rows of the chord (prototype
/// frame); and where her figure is.
const CHEQUERS: [f32; 2] = [1.18, 1.78];
const COLUMNS: usize = 4;
const FIGURE_X: f32 = 0.78;
const FIGURE: f32 = 0.185;

/// What is painted on her wings and let into them.
pub(super) fn wing_paint(w: &mut Work, f: &Fit, foils: &Foils) {
    let k = f.k;
    let ground = Coat::like(&f.c.wings);
    let paint = f.p.on(ground);
    let upper = &foils.upper;
    upper.figures(w, (f.out.mood, paint, FIGURE * k), [FIGURE_X * k, 0.02]);
    let mut port = Work::new();
    {
        let s = |x: f32| x * k;
        // Four rows of even breadth as the skin runs, seen from above.
        let wide = (CHEQUERS[1] - CHEQUERS[0]) / COLUMNS as f32;
        let row = |j: usize| -EDGE + 2.0 * EDGE * j as f32 / 4.0;
        for i in 0..COLUMNS {
            for j in (0..4).filter(|j| (i + j) % 2 == 0) {
                let [a, b] = [i, i + 1].map(|i| s(CHEQUERS[0] + wide * i as f32));
                let (lo, hi) = (row(j), row(j + 1));
                upper.field(
                    &mut port,
                    paint,
                    [[a, lo], [b, lo], [b, hi], [a, hi]],
                    1.0,
                    (if j == 0 || j == 3 { 3 } else { 1 }, 0.0035),
                );
            }
        }
        // A line of her owner's colour either side of them.
        for x in [CHEQUERS[0] - 0.040, CHEQUERS[1] + 0.040] {
            let run = [[s(x), -EDGE], [s(x), EDGE]];
            let size = [0.030 * k, 0.005];
            upper.line(&mut port, f.p.accent, run, 1.0, size, (5, 0.0020));
        }
    }
    upper.halves(w, &port);
    for side in [1.0f32, -1.0] {
        let s = |x: f32| side * x * k;
        // Her ailerons, upper and lower.
        for (foil, out) in [(upper, 1.86f32), (&foils.lower, 1.70)] {
            let run = [[s(0.62), -0.60], [s(out), -0.60]];
            foil.line(w, f.p.dark, run, 1.0, SEAM, (1, SEAM_OFF));
            for x in [0.62, out] {
                let run = [[s(x), -0.60], [s(x), -EDGE]];
                foil.line(w, f.p.dark, run, 1.0, SEAM, (2, SEAM_OFF));
            }
        }
        if f.ornate() {
            for t in [0.72f32, -0.68] {
                let run = [[s(0.20), t], [s(1.10), t]];
                upper.line(w, stock::BRASS, run, 1.0, [0.010 * k, 0.005], (1, 0.0010));
            }
        }
        let cap = upper.at([s(0.24), 0.30], 1.0, 0.002);
        w.drum(
            f.p.metal,
            [0.028 * k, 0.012],
            cap.to_array(),
            along(Vec3::Y),
            0.0,
        )
        .drum(
            f.p.accent,
            [0.016 * k, 0.022],
            cap.to_array(),
            along(Vec3::Y),
            0.2,
        );
    }
    let all = [
        (-1.04f32, 0.32f32),
        (-0.42, 0.10),
        (1.92, 0.05),
        (-1.94, -0.30),
        (1.03, -0.36),
    ]
    .map(|(x, t)| (x * k, t));
    trim::patches(w, f, upper, ground, 0.115, &all);
}

/// What is on her tail.
pub(super) fn tail_paint(w: &mut Work, f: &Fit, foils: &Foils) {
    let (foot, top) = (tail::fin_root(f.plan), tail::fin_top(f.plan).0);
    let at = trim::Tail {
        fin: [foot, top].map(|y| f.v(0.0, y, 0.0).y),
        stab: 0.66 * f.k,
        figure: 0.072 * f.k,
    };
    let coats = [Coat::like(&f.c.wings), f.p.body];
    trim::tail(w, f, [&foils.stab, &foils.fin], &at, coats);
}

/// What is let into the skin of her body: the stringers that show through
/// her cloth, the seams of her frames, the laces of her side.
pub(super) fn skin(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let ring = (z(1.00), [-0.90, PI / 2.0], 7);
    trim::hoop(w, f.shell, f.p.dark, ring, [0.005, 0.006], 0.0015);
    for side in [1.0f32, -1.0] {
        for up in [0.95f32, 1.28] {
            let run = steps([z(0.06), up], [z(-1.00), up], 2);
            f.shell.line(
                w,
                f.p.body.shade(0.72),
                &run,
                side,
                [0.008 * k, 0.006],
                0.001,
            );
        }
        // The panel she is got at through, laced shut.
        for i in 0..4 {
            let at = 0.02 - 0.090 * i as f32;
            let run = steps([z(at), -0.10], [z(at - 0.030), -0.34], 1);
            f.shell
                .line(w, stock::HEMP, &run, side, [0.007 * k, 0.006], 0.001);
        }
    }
    f.plates(
        w,
        &[
            ([-0.52, -0.40, -0.20, 0.16], 1.0, 0.0),
            ([-0.80, -0.62, 0.55, 0.92], 1.0, 0.0),
            ([-0.48, -0.34, 0.55, 0.92], -1.0, 0.0),
        ],
    );
}

/// The radial's cylinders with their fins, rods and leads, the straps round
/// her cowl, the struts and the wires between her wings with their cuffs, and
/// the legs of her gear.
pub(super) fn works(w: &mut Work, f: &Fit) {
    let (plan, k, g) = (f.plan, f.k, f.plan.girth());
    trim::rods(w, f.p.metal, &wings::rods(plan));
    trim::rods(w, f.p.metal, &gear::legs(plan));
    let (_, yc, _) = plan.stations().next().expect("the fuselage has stations");
    let middle = f.v(0.0, yc, fuselage::CRANK_Z);
    let size = [fuselage::CYL_R, fuselage::CYL_LEN].map(|v| plan.len(v * g));
    let one = radial_cylinder([f.p.metal, stock::SHADE], size[0], size[1], 3);
    let n = fuselage::CYLINDERS as usize;
    for i in 0..n {
        let turn = Quat::from_rotation_z(TAU * i as f32 / n as f32);
        let at = middle + turn * Vec3::Y * plan.len(fuselage::CYL_RING * g);
        w.put(&one, at, turn)
            .drum(f.p.dark, size, at.to_array(), fp4(turn), 0.0);
    }
    w.drum(
        f.p.second,
        [plan.len(0.056 * g), plan.len(0.020)],
        (middle + Vec3::Z * plan.len(0.066 * g)).to_array(),
        along(Vec3::Z),
        0.2,
    );
    let r = plan.len(fuselage::COWL_R * g);
    let sides = 14;
    let wide = 2.0 * r * (PI / sides as f32).tan() + 0.004;
    let mut rim = Work::new();
    rim.block(f.p.accent, [wide, 0.006, 0.018 * k], [0.0, r + 0.001, 0.0]);
    let z = fuselage::COWL_Z[1] - 0.034;
    for i in 0..sides {
        let turn = Quat::from_rotation_z(TAU * (i as f32 + 0.5) / sides as f32);
        w.put(&rim, f.v(0.0, yc, z), turn);
    }
    // Each post between her wings wears two cuffs in her second hue.
    for side in [1.0f32, -1.0] {
        let [lf, lr, uf, ur] = wings::post_ends(plan, side).map(Vec3::from);
        for (foot, head) in [(lf, uf), (lr, ur)] {
            let run = (head - foot).normalize();
            for t in [0.20f32, 0.80] {
                w.drum(
                    f.p.second,
                    [0.021 * k, 0.050 * k],
                    foot.lerp(head, t).to_array(),
                    along(run),
                    0.0,
                );
            }
        }
    }
}
