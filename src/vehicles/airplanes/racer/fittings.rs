//! What is painted on her and fixed to her: scallops down from her leading
//! edge, a chequered band and a figure on either wing, her tail's lines, and
//! the seams of her body.
//!
//! She is the smallest of the four and has the least room, so she is told by
//! the loudest paint: what a machine is done up in that is meant to be known
//! at a glance, going past.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{louvres, shown, steps};
use super::super::super::craftwork::{Work, along, device, stock};
use super::super::foil::{Foil, Thin};
use super::super::trim::{self, EDGE, SEAM, SEAM_OFF};
use super::dressing::{DISC_FLAT, DISC_OUT, DISC_R, ROUNDEL_RISE, ROUNDEL_Z};
use super::{Fit, FusePlan, gear, nose, tail, wing};

/// Her three surfaces.
pub(super) struct Foils {
    pub(super) wing: Foil,
    pub(super) stab: Foil,
    fin: Foil,
}

impl Foils {
    pub(super) fn new(plan: &FusePlan) -> Self {
        Self {
            wing: Foil::new(&wing::path(plan), wing::THICK, Thin::Up),
            stab: Foil::new(&tail::stab_path(plan), tail::STAB_THICK, Thin::Up),
            fin: Foil::new(&tail::fin_points(plan, 0.0), tail::FIN_WIDTH, Thin::Across),
        }
    }
}

/// Her scallops: where on the span the first begins, how wide each is, and
/// how far aft each runs to its point (prototype lengths, shares of the
/// half-chord): shorter the further out.
const SCALLOP: f32 = 0.265;
const SCALLOP_WIDE: f32 = 0.200;
const POINTS: [f32; 3] = [-0.48, -0.20, 0.10];

/// The span stations of her figure, half its height, and her chequers' run.
const FIGURE_X: f32 = 1.050;
const FIGURE: f32 = 0.138;
const CHEQUERS: [f32; 2] = [1.262, 1.372];
const ROWS: usize = 6;

/// What is painted on her wing and let into it.
pub(super) fn wing_paint(w: &mut Work, f: &Fit, foils: &Foils) {
    let (k, foil) = (f.k, &foils.wing);
    let paint = f.p.on(f.p.body);
    foil.figures(w, (f.out.mood, paint, FIGURE * k), [FIGURE_X * k, 0.10]);
    for side in [1.0f32, -1.0] {
        let s = |x: f32| side * x * k;
        for (i, point) in POINTS.into_iter().enumerate() {
            let from = SCALLOP + SCALLOP_WIDE * i as f32;
            let to = from + SCALLOP_WIDE;
            let mid = (from + to) / 2.0;
            // Broad at the shoulder, so that it curves in to its point.
            let shoulder = 0.62 + 0.10 * point;
            let [a, b] = [from + 0.012, to - 0.012].map(s);
            let top = [[a, EDGE], [b, EDGE], [b, shoulder], [a, shoulder]];
            foil.field(w, paint, top, 1.0, (2, 0.0035));
            let run = [
                [a, shoulder],
                [b, shoulder],
                [s(mid), point],
                [s(mid), point],
            ];
            foil.field(w, paint, run, 1.0, (2, 0.0035));
            // A dark line between it and the next: her owner's colour there
            // made a flag of a red and white wing, or of a blue one.
            let line = [[s(to), EDGE], [s(to), point + 0.12]];
            foil.line(w, f.p.dark, line, 1.0, [0.011 * k, 0.005], (3, 0.0020));
        }
        // Chequers, on a band of their own.
        let row = |j: usize| -EDGE + 2.0 * EDGE * j as f32 / ROWS as f32;
        let mid = (CHEQUERS[0] + CHEQUERS[1]) / 2.0;
        let [near, far] = [CHEQUERS[0], CHEQUERS[1]].map(s);
        let band = [[near, -EDGE], [far, -EDGE], [far, EDGE], [near, EDGE]];
        foil.field(w, stock::LIME, band, 1.0, (6, 0.0030));
        for j in 0..ROWS {
            let x = [[CHEQUERS[0], mid], [mid, CHEQUERS[1]]][j % 2];
            let [a, b] = x.map(s);
            let field = [[a, row(j)], [b, row(j)], [b, row(j + 1)], [a, row(j + 1)]];
            foil.field(w, f.p.dark, field, 1.0, (1, 0.0060));
        }
        // Her flap and her aileron.
        let run = [[s(0.26), -0.62], [s(1.23), -0.62]];
        foil.line(w, f.p.dark, run, 1.0, SEAM, (1, SEAM_OFF));
        for x in [0.26f32, 0.70, 1.23] {
            let run = [[s(x), -0.62], [s(x), -EDGE]];
            foil.line(w, f.p.dark, run, 1.0, SEAM, (2, SEAM_OFF));
        }
        // Where she may be stood on, and where not.
        let walk = [[s(0.222), -0.56], [s(0.222), 0.60]];
        foil.line(w, f.p.dark, walk, 1.0, [0.045 * k, 0.006], (3, 0.0010));
        if f.ornate() {
            for t in [-0.66f32, -0.71] {
                let run = [[s(0.28), t], [s(1.21), t]];
                foil.line(w, stock::BRASS, run, 1.0, [0.007 * k, 0.005], (1, 0.0010));
            }
        }
    }
    let patches = [
        (0.62f32, -0.36f32),
        (-0.86, -0.36),
        (-0.40, -0.44),
        (1.46, 0.10),
        (0.98, -0.42),
        (-1.47, -0.10),
    ]
    .map(|(x, t)| (x * k, t));
    trim::patches(w, f, foil, f.p.body, 0.085, &patches);
}

/// What is on her tail.
pub(super) fn tail_paint(w: &mut Work, f: &Fit, foils: &Foils) {
    let at = trim::Tail {
        fin: tail::fin_ends(f.plan).map(|y| f.v(0.0, y, 0.0).y),
        stab: tail::STAB_HALF * f.k,
        figure: 0.070 * f.k,
    };
    trim::tail(w, f, [&foils.stab, &foils.fin], &at, [f.p.body; 2]);
}

/// What is let into the skin of her body: her cowl's seams, its buttons and
/// its gills, a line round her tail, what is painted on her roundels, and what
/// hangs under her: her gear's legs, her scoop's mouth, a pitot.
pub(super) fn skin(w: &mut Work, f: &Fit) {
    let k = f.k;
    trim::rods(w, f.p.metal, &gear::legs(f.plan));
    nose::mouth(w, f);
    if f.adorned() {
        trim::rods(w, f.p.metal, &[super::dressing::pitot(f.plan)]);
    }
    let z = |v: f32| f.z(v);
    let seam = [0.005, 0.005];
    for (at, n) in [(1.17f32, 7usize), (-0.60, 5)] {
        let ring = (z(at), [-1.10, FRAC_PI_2], n);
        trim::hoop(w, f.shell, f.p.dark, ring, seam, 0.0015);
    }
    // Two bands round her tail cone, in her scheme's second hue.
    for (at, wide) in [(-0.95f32, 0.060f32), (-0.88, 0.020)] {
        let ring = (z(at), [0.36, FRAC_PI_2], 4);
        let size = [wide * k, 0.006];
        trim::hoop(w, f.shell, f.p.on(f.p.body), ring, size, 0.0010);
    }
    if f.ornate() {
        super::dressing::lit_strips(w, f);
    }
    for side in [1.0f32, -1.0] {
        let hinge = steps([z(1.155), 0.62], [z(1.44), 0.62], 2);
        f.shell.line(w, f.p.dark, &hinge, side, seam, 0.0);
        for (at, up) in [(1.21f32, -0.35f32), (1.38, -0.35), (1.21, 0.46)] {
            let p = [z(at), up];
            w.drum(
                f.p.metal,
                [0.009 * k, 0.010],
                f.shell.at(p, side, 0.003).to_array(),
                along(f.shell.out(p, side)),
                0.0,
            );
        }
        let at = [z(1.30), 0.40];
        // A frame of the slats' own length: their ends lie in it.
        w.put(
            Work::new().block(stock::SHADE, [0.114 * k, 0.050 * k, 0.0106], [0.0; 3]),
            f.shell.at(at, side, 0.0),
            shown(f.shell.out(at, side)),
        )
        .put(
            &louvres(f.p.metal, [0.100 * k, 0.046 * k], 4),
            f.shell.at(at, side, 0.0),
            shown(f.shell.out(at, side)),
        );
        if f.adorned() {
            let y = f.plan.fuse_at(ROUNDEL_Z).0 + ROUNDEL_RISE;
            let out = f.plan.flank(ROUNDEL_Z, y) + DISC_OUT;
            let at = f.v(side * (out + DISC_R * DISC_FLAT), y, ROUNDEL_Z);
            let on = Quat::from_rotation_y(side * PI / 2.0);
            w.put(
                &device::figure(f.out.mood, stock::SHADE, 0.062 * k),
                at + Vec3::X * side * 0.001,
                on,
            );
        }
    }
    f.plates(
        w,
        &[
            ([-0.80, -0.66, 0.50, 1.10], 1.0, 0.0),
            ([0.98, 1.10, 0.20, 0.70], 1.0, 0.0),
            ([-0.16, -0.04, 0.45, 0.95], -1.0, 0.0),
            ([0.90, 1.04, -0.55, -0.20], -1.0, 0.0),
        ],
    );
}
