//! What is painted on her and fixed to her: her wing's bands, figures and
//! hinge lines, her tail's, the fins of her cylinders, and what wear has had
//! mended.
//!
//! The camera flies behind her and above, so the top of her wing is the page
//! she is told by: a figure either side, a band before her painted tips, and
//! the patches of a machine that has been through something.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{fins, handle, louvres, shown, steps};
use super::super::super::craftwork::{Work, along, stock};
use super::super::foil::{Foil, Thin};
use super::super::trim::{self, EDGE};
use super::{Fit, FusePlan, gear, tail, wing};

/// Her three surfaces.
pub(super) struct Foils {
    pub(super) wing: Foil,
    pub(super) stab: Foil,
    pub(super) fin: Foil,
}

impl Foils {
    pub(super) fn new(plan: &FusePlan) -> Self {
        Self {
            wing: Foil::new(&wing::path(plan), super::THICK, Thin::Up),
            stab: Foil::new(&tail::stab_path(plan), tail::STAB_THICK, Thin::Up),
            fin: Foil::new(&tail::fin_points(plan, 0.0), tail::FIN_WIDTH, Thin::Across),
        }
    }
}

/// The span stations of her figures, and half their height (prototype).
const FIGURE_X: f32 = 1.10;
const FIGURE: f32 = 0.245;

/// What is painted on her wing and let into it.
pub(super) fn wing_paint(w: &mut Work, f: &Fit, foils: &Foils) {
    let (k, foil) = (f.k, &foils.wing);
    let paint = f.p.on(f.p.body);
    foil.figures(w, (f.out.mood, paint, FIGURE * k), [FIGURE_X * k, 0.02]);
    // The band before her painted tip, in her owner's colour.
    let mut band = Work::new();
    let run = [[1.59 * k, -EDGE], [1.59 * k, EDGE]];
    let size = [0.070 * k, 0.006];
    foil.line(&mut band, f.p.accent, run, 1.0, size, (7, 0.0010));
    foil.halves(w, &band);
    for side in [1.0f32, -1.0] {
        let s = |x: f32| side * x * k;
        // Her aileron and her flap, by their hinge lines and their gaps.
        let seam = trim::SEAM;
        for [a, b] in [
            [[0.42, -0.60], [1.50, -0.60]],
            [[1.68, -0.60], [2.16, -0.60]],
        ] {
            let run = [[s(a[0]), a[1]], [s(b[0]), b[1]]];
            foil.line(w, f.p.dark, run, 1.0, seam, (1, 0.0015));
        }
        for x in [0.42f32, 0.95] {
            let run = [[s(x), -0.60], [s(x), -EDGE]];
            foil.line(w, f.p.dark, run, 1.0, seam, (2, 0.0015));
        }
        // The horns they are pulled by, and the filler cap of a tank.
        for x in [0.68f32, 1.90] {
            let at = foil.at([s(x), -0.52], 1.0, 0.0);
            w.block(f.p.metal, [0.008 * k, 0.030 * k, 0.030 * k], at.to_array());
        }
        let at = [s(0.52), 0.42];
        let cap = foil.at(at, 1.0, 0.002);
        let up = along(foil.out(at, 1.0));
        w.drum(f.p.metal, [0.032 * k, 0.012], cap.to_array(), up, 0.0)
            .drum(f.p.accent, [0.018 * k, 0.022], cap.to_array(), up, 0.2);
        if f.adorned() {
            // Her leading edge in her second hue as far as the struts.
            let band = [
                [s(0.40), 0.66],
                [s(1.50), 0.66],
                [s(1.50), EDGE],
                [s(0.40), EDGE],
            ];
            foil.field(w, paint, band, 1.0, (2, 0.0035));
        }
        if f.ornate() {
            for (from, to, t) in [(0.40f32, 1.50f32, 0.61f32), (0.42, 1.50, -0.66)] {
                let run = [[s(from), t], [s(to), t]];
                foil.line(w, stock::BRASS, run, 1.0, [0.010 * k, 0.005], (1, 0.0010));
            }
        }
    }
    let patches = [
        (0.78f32, -0.12f32),
        (-1.42, 0.30),
        (-0.62, -0.32),
        (1.86, 0.10),
        (1.40, -0.36),
        (-1.90, -0.20),
    ]
    .map(|(x, t)| (x * k, t));
    trim::patches(w, f, foil, f.p.body, 0.145, &patches);
}

/// What is on her tail.
pub(super) fn tail_paint(w: &mut Work, f: &Fit, foils: &Foils) {
    let (foot, top) = (tail::fin_root(f.plan), tail::fin_top(f.plan).0);
    let at = trim::Tail {
        fin: [foot, top].map(|y| f.v(0.0, y, 0.0).y),
        stab: 0.74 * f.k,
        figure: 0.082 * f.k,
    };
    let coats = [f.p.body; 2];
    trim::tail(w, f, [&foils.stab, &foils.fin], &at, coats);
}

/// What is let into the skin of her body: the seams of her cowl, of her
/// doors and of her frames, a handle, and louvres.
pub(super) fn skin(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let seam = [0.005, 0.006];
    for (at, from, n) in [
        (1.12f32, -1.30f32, 8usize),
        (-0.62, -0.90, 6),
        (-0.98, -0.90, 6),
    ] {
        let ring = (z(at), [from, FRAC_PI_2], n);
        trim::hoop(w, f.shell, f.p.dark, ring, seam, 0.0015);
    }
    for side in [1.0f32, -1.0] {
        // The cowl is hinged along its top, and buttoned down.
        let hinge = steps([z(1.12), 1.05], [z(1.36), 1.05], 3);
        f.shell.line(w, f.p.dark, &hinge, side, seam, 0.0015);
        for at in [1.17f32, 1.32] {
            let p = [z(at), 0.02];
            w.drum(
                f.p.metal,
                [0.010 * k, 0.010],
                f.shell.at(p, side, 0.004).to_array(),
                along(f.shell.out(p, side)),
                0.0,
            );
        }
        // Her door: its seam down from the sill, and its handle.
        for at in [0.15f32, 0.50] {
            let line = steps([z(at), 0.18], [z(at), -0.70], 3);
            f.shell.line(w, f.p.dark, &line, side, seam, 0.0015);
        }
        let foot = steps([z(0.15), -0.70], [z(0.50), -0.70], 3);
        f.shell.line(w, f.p.dark, &foot, side, seam, 0.0015);
        let at = [z(0.21), 0.02];
        w.put(
            &handle(f.p.metal, 0.070 * k),
            f.shell.at(at, side, 0.0),
            shown(f.shell.out(at, side)),
        );
        let at = [z(1.20), -0.42];
        w.put(
            &louvres(f.p.metal, [0.090 * k, 0.050 * k], 3),
            f.shell.at(at, side, 0.0),
            shown(f.shell.out(at, side)),
        );
    }
    // What has been riveted over, on the flanks behind her wing.
    f.plates(
        w,
        &[
            ([-0.58, -0.46, -0.30, 0.10], 1.0, 0.0),
            ([-0.90, -0.74, 0.55, 1.05], 1.0, 0.0),
            ([0.62, 0.76, -0.62, -0.22], -1.0, 0.0),
            ([-0.60, -0.46, 0.60, 1.05], -1.0, 0.0),
        ],
    );
}

/// The fins of the cylinder that looks out of each of her cowl's cheeks, her
/// stack's mouth, her struts and their collars, the legs of her gear, an
/// aerial and its wire.
pub(super) fn works(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    trim::rods(w, f.p.metal, &wing::struts(plan));
    trim::rods(w, f.p.metal, &gear::legs(plan));
    for side in [1.0f32, -1.0] {
        let (at, r) = super::fuselage::head(plan, side);
        let turn = Quat::from_rotation_z(-side * FRAC_PI_2);
        w.put(
            &fins(f.p.metal, r * 1.16, 0.060 * k, 4),
            Vec3::from(at) - Vec3::X * side * 0.020 * k,
            turn,
        )
        .drum(
            f.p.accent,
            [0.011 * k, 0.030 * k],
            (Vec3::from(at) + Vec3::X * side * 0.042 * k).to_array(),
            along(Vec3::X * side),
            0.3,
        );
        // A fitting where each strut meets the wing, and its foot.
        for [foot, top] in wing::strut_ends(plan, side) {
            let run = (Vec3::from(top) - Vec3::from(foot)).normalize();
            for (at, r) in [
                (Vec3::from(top) - run * 0.030 * k, 0.021 * k),
                (Vec3::from(foot) + run * 0.030 * k, 0.021 * k),
            ] {
                w.drum(f.p.dark, [r, 0.026 * k], at.to_array(), along(run), 0.0);
            }
        }
    }
    // The aerial: a mast behind her hatch, and its wire to her fin.
    let z = -0.50;
    let foot = f.v(0.0, plan.crown(z) - 0.012, z);
    let head = foot + Vec3::new(0.0, 0.150, -0.030) * k;
    let (top, station) = tail::fin_top(plan);
    let far = f.v(0.0, top - 0.030, station);
    w.rod(f.p.metal, foot.to_array(), head.to_array(), 0.007 * k, 0.3)
        .bar(f.p.dark, head.to_array(), far.to_array(), 0.004)
        .drum(
            stock::LIME,
            [0.010 * k, 0.026 * k],
            head.lerp(far, 0.90).to_array(),
            along(far - head),
            0.0,
        );
}
