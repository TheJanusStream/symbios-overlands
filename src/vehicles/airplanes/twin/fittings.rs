//! What is painted on her and fixed to her: the figures and the lines of her
//! wing, the boots along its leading edge, her two fins, the faces of her
//! engines with the flaps of their cowls, the seams of her body, and what
//! wear has had mended.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{handle, hatch, shown, steps};
use super::super::super::craftwork::{Work, along, stock};
use super::super::foil::{Foil, Thin};
use super::super::trim::{self, EDGE, SEAM, SEAM_OFF};
use super::{Fit, FusePlan, NACELLE_X, NACELLE_Y, engines, gear, tail, wing};

/// Her surfaces: the wing, the stabiliser, and the port and the starboard
/// fin.
pub(super) struct Foils {
    pub(super) wing: Foil,
    pub(super) stab: Foil,
    pub(super) fins: [Foil; 2],
}

impl Foils {
    pub(super) fn new(plan: &FusePlan) -> Self {
        let fin = |side: f32| {
            Foil::new(
                &tail::fin_points(plan, side, 0.0),
                tail::FIN_WIDTH,
                Thin::Across,
            )
        };
        Self {
            wing: Foil::new(&wing::path(plan), wing::THICK, Thin::Up),
            stab: Foil::new(&tail::stab_path(plan), tail::STAB_THICK, Thin::Up),
            fins: [fin(1.0), fin(-1.0)],
        }
    }
}

/// What is painted on her wing and let into it, outboard of her engines.
pub(super) fn wing_paint(w: &mut Work, f: &Fit, foils: &Foils) {
    let (k, foil) = (f.k, &foils.wing);
    let paint = f.p.on(f.p.body);
    foil.figures(w, (f.out.mood, paint, 0.190 * k), [1.26 * k, 0.0]);
    for side in [1.0f32, -1.0] {
        let s = |x: f32| side * x * k;
        // Her owner's colour before her painted tip.
        let run = [[s(1.63), -EDGE], [s(1.63), EDGE]];
        foil.line(w, f.p.accent, run, 1.0, [0.060 * k, 0.006], (6, 0.0010));
        // Rubber along her leading edge, that shakes the ice off.
        let boot = [
            [s(0.90), 0.76],
            [s(1.54), 0.76],
            [s(1.54), EDGE],
            [s(0.90), EDGE],
        ];
        foil.field(w, f.p.dark, boot, 1.0, (2, 0.0035));
        for (a, b, t) in [(0.92f32, 1.56f32, -0.58f32), (0.92, 1.56, 0.34)] {
            let run = [[s(a), t], [s(b), t]];
            let thin = if t > 0.0 { [0.004, 0.005] } else { SEAM };
            foil.line(w, f.p.dark, run, 1.0, thin, (1, SEAM_OFF));
        }
        for x in [0.92f32, 1.56] {
            let run = [[s(x), -0.58], [s(x), -EDGE]];
            foil.line(w, f.p.dark, run, 1.0, SEAM, (2, SEAM_OFF));
        }
        // The walk beside her body, and a filler cap.
        let walk = [[s(0.38), -0.80], [s(0.38), 0.52]];
        foil.line(w, f.p.dark, walk, 1.0, [0.160 * k, 0.006], (3, 0.0010));
        let cap = [s(0.98), 0.50];
        let at = foil.at(cap, 1.0, 0.002);
        let up = along(foil.out(cap, 1.0));
        w.drum(f.p.metal, [0.026 * k, 0.012], at.to_array(), up, 0.0)
            .drum(f.p.accent, [0.014 * k, 0.022], at.to_array(), up, 0.2);
        if f.ornate() {
            for t in [0.68f32, -0.68] {
                let run = [[s(0.92), t], [s(1.54), t]];
                foil.line(w, stock::BRASS, run, 1.0, [0.010 * k, 0.005], (1, 0.0010));
            }
        }
    }
    let patches = [
        (1.02f32, -0.16f32),
        (-1.46, 0.22),
        (1.50, -0.30),
        (1.86, 0.05),
        (-1.84, -0.20),
    ]
    .map(|(x, t)| (x * k, t));
    trim::patches(w, f, foil, f.p.body, 0.110, &patches);
}

/// What is on her tail: the elevator's line, and on both faces of each fin
/// the rudder's and her figure.
pub(super) fn tail_paint(w: &mut Work, f: &Fit, foils: &Foils) {
    let k = f.k;
    let stab_y = tail::stab_y(f.plan);
    let y = |rise: f32| f.v(0.0, stab_y + rise, 0.0).y;
    for (side, fin) in [1.0f32, -1.0].into_iter().zip(&foils.fins) {
        let run = [[side * 0.10 * k, -0.30], [side * 0.62 * k, -0.30]];
        foils.stab.line(w, f.p.dark, run, 1.0, SEAM, (1, SEAM_OFF));
        for face in [1.0f32, -1.0] {
            let run = [[y(-0.06), -0.42], [y(0.30), -0.42]];
            fin.line(w, f.p.dark, run, face, SEAM, (3, SEAM_OFF));
            // Under the cap in her trim, and as large as there is room for.
            fin.emblem(
                w,
                (f.out.mood, f.p.on(f.p.body), 0.076 * k),
                [y(0.078), 0.18],
                face,
            );
        }
        let root = foils.stab.at([side * 0.42 * k, 0.10], 1.0, -0.004);
        let top = fin.at([y(0.22), 0.10], -side, -0.004);
        w.bar(f.p.metal, root.to_array(), top.to_array(), 0.004);
    }
    trim::patches(w, f, &foils.stab, f.p.body, 0.110, &[(0.36 * k, 0.12)]);
}

/// What is let into the skin of her body: the seams of her plates, her door
/// with its handle, and a hatch in her nose.
pub(super) fn skin(w: &mut Work, f: &Fit) {
    let z = |v: f32| f.z(v);
    let k = f.k;
    for at in [1.30f32, -0.76] {
        let ring = (z(at), [-1.20, FRAC_PI_2], 6);
        trim::hoop(w, f.shell, f.p.dark, ring, [0.005, 0.006], 0.0015);
    }
    for side in [1.0f32, -1.0] {
        let nose = [z(1.27), 0.66];
        w.put(
            &hatch(f.p.dark, f.p.metal, [0.090 * k, 0.055 * k]),
            f.shell.at(nose, side, 0.0005),
            shown(f.shell.out(nose, side)),
        );
    }
    // Her door, to port behind her wing.
    let line = |w: &mut Work, a: [f32; 2], b: [f32; 2], n: usize| {
        let run = steps([z(a[0]), a[1]], [z(b[0]), b[1]], n);
        f.shell.line(w, f.p.dark, &run, 1.0, [0.006, 0.007], 0.0035);
    };
    line(w, [-0.12, -0.56], [-0.12, 0.56], 3);
    line(w, [-0.27, -0.56], [-0.27, 0.56], 3);
    line(w, [-0.27, 0.56], [-0.12, 0.56], 1);
    line(w, [-0.27, -0.56], [-0.12, -0.56], 1);
    let at = [z(-0.235), 0.06];
    w.put(
        &handle(f.p.metal, 0.050 * k),
        f.shell.at(at, 1.0, 0.0),
        shown(f.shell.out(at, 1.0)),
    );
    f.plates(
        w,
        &[
            ([-0.96, -0.82, 0.20, 0.70], 1.0, 0.0),
            ([-0.50, -0.36, -0.50, -0.10], 1.0, 0.0),
            ([-0.90, -0.74, 0.40, 0.90], -1.0, 0.0),
        ],
    );
}

/// One of her engines from in front, the middle of its face at the origin: a
/// dark plate across the cowl, seven cylinders and their case on it, and the
/// flaps that stand a little open round the cowl's after edge, `back` behind.
fn engine(f: &Fit, back: f32) -> Work {
    let (plan, k) = (f.plan, f.k);
    let ahead = along(Vec3::Z);
    let mut cylinder = Work::new();
    cylinder.block(f.p.metal, [0.040 * k, 0.062 * k, 0.014 * k], {
        [0.0, plan.len(0.082), 0.0]
    });
    let fin = [0.044 * k, 0.014 * k, 0.016 * k];
    cylinder.block(stock::SHADE, fin, [0.0, plan.len(0.088), 0.0]);
    let mut flap = Work::new();
    let from = Vec3::new(0.0, plan.len(engines::COWL_R) - 0.004, -back);
    let to = from + Vec3::new(0.0, 0.010, -0.050) * k;
    flap.strip(f.p.second, [from, to], [0.070 * k, 0.006], Vec3::Y);
    let mut w = Work::new();
    let plate = [plan.len(engines::FACE_R), plan.len(engines::FACE_H)];
    w.drum(f.p.dark, plate, [0.0, 0.0, -plan.len(0.013)], ahead, 0.0)
        .drum(f.p.metal, [0.050 * k, 0.026 * k], [0.0; 3], ahead, 0.2)
        .dialled(&cylinder, 7)
        .dialled(&flap, 12);
    w
}

/// Her engines, their stacks' mouths, and the legs of her gear.
pub(super) fn works(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    trim::rods(w, f.p.metal, &gear::legs(plan));
    let [aft, fore] = engines::COWL_Z;
    let face = |side: f32| f.v(side * NACELLE_X, NACELLE_Y, fore - 0.012);
    let one = engine(f, face(1.0).z - f.z(aft + 0.010));
    for side in [1.0f32, -1.0] {
        w.put(&one, face(side), Quat::IDENTITY);
        // Her stack's lip.
        let (ex, ey, ez) = engines::exhaust_mouth(side);
        let mouth = f.v(ex, ey, ez);
        let way = Vec3::new(0.0, 0.5, -0.866);
        w.drum(
            f.p.metal,
            [0.023 * k, 0.014 * k],
            (mouth - way * 0.010 * k).to_array(),
            along(way),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.014 * k, 0.012 * k],
            (mouth - way * 0.003 * k).to_array(),
            along(way),
            0.0,
        );
    }
}
