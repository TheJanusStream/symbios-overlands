//! The pod: her shell with its panes cut out of it, the frames and the light
//! in them, the seams and hatches on her skin, and the engine fairing and
//! exhaust stack on her roof.
//!
//! # One sweep, five pieces
//!
//! The pod is the agreed sweep over [`PodPlan`]'s stations. What is metal is
//! cut from it (`air_loads::Shell::cut`): the body aft of the doors, whose
//! fore end closes as the cabin's bulkhead, the tub, the roof and the nose
//! cap; and what is glass is what is left open between them. The two-tone's
//! lower band is a sixth, a few millimetres proud. Every strip and sheet laid
//! on her reads its place off the same shell, so nothing sinks into it.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;

use super::super::super::common::{cylinder, id_quat, prim, quat_x, quat_xyzw, sweep};
use super::super::super::craftwork::air_loads::{
    Shell, handle, hatch, louvres, shown, steps, stood,
};
use super::super::super::craftwork::{UPRIGHT, Work, along, stock};
use super::super::{HelicopterColours, PodPlan, dim};
use super::Fit;

/// The facets round the pod's section.
const POD_RES: u32 = 28;

/// Where her panes end: aft at the bulkhead, fore at the nose cap, and
/// between them the post the windscreen meets the doors at and the one
/// between the doors (stations, prototype frame).
pub(super) const BULKHEAD: f32 = -0.02;
const PILLAR: f32 = 0.31;
const POST: f32 = 0.60;
const CAP: f32 = 1.10;

/// Under and over them: the sill and the eave, in radians over the flank.
pub(super) const SILL: f32 = -0.16;
const EAVE: f32 = 0.84;

/// Where the two-tone's lower band ends (radians over the flank).
const WAIST: f32 = -0.40;

/// The exhaust stack's station, its rise over the crown, its rake aft
/// (degrees, about `+X`; negative tips its top aft), and its length.
const EXHAUST_Z: f32 = -0.40;
const EXHAUST_RISE: f32 = 0.05;
const EXHAUST_RAKE_DEG: f32 = -35.0;
const EXHAUST_LEN: f32 = 0.12;

/// The pod's skin in the drawn frame.
pub(super) fn shell(plan: &PodPlan) -> Shell {
    Shell::new(&plan.pod_sweep(0.0), plan.section(), POD_RES)
}

/// Her shell in its pieces. The first is the body aft of her doors, which
/// the root's hub hides in.
pub(super) fn pod(kids: &mut Vec<Generator>, f: &Fit) {
    let z = |a: f32, b: f32| [f.z(a), f.z(b)];
    let all = [-FRAC_PI_2, FRAC_PI_2];
    let lap = 0.008;
    for (run, up) in [
        (z(-1.0, BULKHEAD), all),
        (z(BULKHEAD - lap, CAP + lap), [-FRAC_PI_2, SILL]),
        (z(BULKHEAD - lap, POST), [EAVE, FRAC_PI_2]),
    ] {
        kids.push(f.shell.cut(run, up, 0.0, f.c.body.clone()));
    }
    // The nose cap goes a hair inside the tub's lap, not edge to edge.
    kids.push(f.shell.cut(z(CAP, 1.3), all, -0.002, f.c.body.clone()));
    kids.push(f.shell.cut(
        z(-0.55, 1.10),
        [-FRAC_PI_2, WAIST],
        f.plan.len(0.004),
        f.c.lower.clone(),
    ));
}

/// The frames of her panes, and the light in them.
pub(super) fn frames(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let frame = f.p.frame;
    let size = [0.022 * k, 0.012 * k];
    // Let deeper into the skin where that curves away under it.
    let deep = [0.024 * k, 0.018 * k];
    let hoop = |at: f32, from: f32, to: f32, n: usize| steps([z(at), from], [z(at), to], n);
    // The windscreen's own hoop and the nose cap's, the posts of the doors.
    f.shell
        .lines(w, frame, &hoop(POST, SILL, FRAC_PI_2, 5), size, 0.002);
    f.shell
        .lines(w, frame, &hoop(CAP, SILL, FRAC_PI_2, 4), deep, 0.0);
    f.shell
        .lines(w, frame, &hoop(PILLAR, SILL, EAVE, 2), size, 0.002);
    f.shell.lines(
        w,
        frame,
        &hoop(BULKHEAD, SILL, EAVE, 2),
        [0.016 * k, 0.010 * k],
        0.002,
    );
    // The sill all the way, the eave, and the post amid the windscreen.
    let sill = steps([z(BULKHEAD), SILL], [z(CAP), SILL], 6);
    f.shell
        .lines(w, frame, &sill, [0.020 * k, 0.014 * k], -0.001);
    let eave = steps([z(BULKHEAD), EAVE], [z(POST), EAVE], 3);
    f.shell
        .lines(w, frame, &eave, [0.016 * k, 0.012 * k], -0.001);
    let post = steps([z(POST), FRAC_PI_2], [z(CAP), FRAC_PI_2], 5);
    f.shell.line(w, frame, &post, 1.0, size, 0.002);
    // Light in the panes, slanting one way, broad and narrow.
    for side in [1.0f32, -1.0] {
        for (from, wide) in [(0.70f32, 0.050f32), (0.77, 0.018)] {
            let run = [[z(from), 0.95], [z(from + 0.20), SILL]];
            f.shell.glint(w, f.p.glint, run, side, wide * k, 2);
        }
        for (from, wide) in [(0.37f32, 0.034f32), (0.075, 0.034), (0.125, 0.014)] {
            let run = [[z(from), EAVE], [z(from + 0.11), SILL]];
            f.shell.glint(w, f.p.glint, run, side, wide * k, 1);
        }
    }
}

/// What is let into her skin: tinted lights in the roof and in the chin, the
/// seams of her doors with their handles, a hatch and the rings of her
/// frames.
pub(super) fn panels(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    for side in [1.0f32, -1.0] {
        let roof = [[z(0.36), z(0.55)], [1.00, 1.42]];
        f.shell.field(w, f.p.glass, roof, side, [2, 2], 0.006);
        let chin = [[z(0.80), z(1.06)], [-1.22, -0.46]];
        f.shell
            .field(w, f.p.glass, chin, side, [3, 3], 0.004 * k + 0.007);
        // Two doors to a side, their seams run down from the sill.
        let seam = [0.005, 0.005];
        for at in [BULKHEAD + 0.02, PILLAR, POST] {
            let line = steps([z(at), SILL], [z(at), -0.80], 2);
            f.shell
                .line(w, f.p.dark, &line, side, seam, 0.004 * k + 0.001);
        }
        let foot = steps([z(BULKHEAD + 0.02), -0.80], [z(POST), -0.80], 3);
        f.shell
            .line(w, f.p.dark, &foot, side, seam, 0.004 * k + 0.001);
        for at in [PILLAR - 0.045, POST - 0.045] {
            let run = [[z(at - 0.025), -0.27], [z(at + 0.025), -0.27]];
            f.shell
                .line(w, f.p.metal, &run, side, [0.012 * k, 0.014 * k], 0.002);
        }
        // A handle to climb in by, behind the after door.
        let at = [z(BULKHEAD - 0.035), 0.22];
        w.put(
            &handle(f.p.metal, 0.085 * k),
            f.shell.at(at, side, 0.0),
            shown(f.shell.out(at, side)),
        );
        // The seam of a frame round her tail cone.
        let ring = steps([z(-0.42), WAIST], [z(-0.42), FRAC_PI_2 - 0.35], 6);
        f.shell
            .line(w, f.p.dark, &ring, side, [0.005, 0.007], 0.0020);
    }
    // The hatch of her hold, to starboard and low.
    let at = [z(-0.27), -0.62];
    w.put(
        &hatch(f.p.dark, f.p.metal, [0.13 * k, 0.09 * k]),
        f.shell.at(at, -1.0, 0.0005),
        shown(f.shell.out(at, -1.0)),
    );
}

/// What stands on her roof: louvres and intakes on the fairing, the collar of
/// the stack, a wiper, and an aerial.
pub(super) fn works(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    for side in [1.0f32, -1.0] {
        let out = Vec3::new(side, 0.42, 0.0).normalize();
        let vent = louvres(f.p.metal, [0.150 * k, 0.062 * k], 4);
        let z = -0.10;
        let at = f.v(0.0, plan.crown(z) - 0.06, z) + out * plan.len(0.123);
        w.put(&vent, at, shown(out));
        // An intake either side of the mast, open ahead.
        let ahead = Vec3::new(side * 0.55, 0.45, 1.0).normalize();
        let at = f.v(side * 0.058, plan.crown(0.21) + 0.026, 0.215);
        w.drum(
            f.p.metal,
            [0.030 * k, 0.034 * k],
            at.to_array(),
            along(ahead),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.023 * k, 0.038 * k],
            at.to_array(),
            along(ahead),
            0.0,
        );
    }
    // The stack's collar and its burnt mouth.
    let rake = Quat::from_rotation_x(EXHAUST_RAKE_DEG.to_radians());
    let stack = f.v(0.0, plan.crown(EXHAUST_Z) + EXHAUST_RISE, EXHAUST_Z);
    let mut pipe = Work::new();
    pipe.drum(
        f.p.metal,
        [plan.len(0.043), 0.014 * k],
        [0.0, -0.010 * k, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(
        f.p.metal,
        [plan.len(0.040), 0.012 * k],
        [0.0, plan.len(EXHAUST_LEN / 2.0) - 0.006 * k, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(
        stock::SHADE,
        [plan.len(0.029), 0.010 * k],
        [0.0, plan.len(EXHAUST_LEN / 2.0) - 0.002 * k, 0.0],
        UPRIGHT,
        0.0,
    );
    w.put(&pipe, stack, rake);
    // A whip aerial on the roof, leaning back.
    let foot = f.v(0.10, plan.crown(0.50) - 0.030, 0.50);
    let lean = stood(Vec3::new(0.18, 1.0, -0.55));
    let mut whip = Work::new();
    whip.drum(
        f.p.dark,
        [0.012 * k, 0.030 * k],
        [0.0, 0.0, 0.0],
        UPRIGHT,
        0.3,
    )
    .rod(f.p.dark, [0.0; 3], [0.0, 0.140 * k, 0.0], 0.004 * k, 0.0);
    w.put(&whip, foot, lean);
}

/// The engine and transmission fairing on the roof, read off the crown:
/// `(station, radius)` nose to rear, each centred 6 cm under the crown.
const FAIRING: [(f32, f32); 5] = [
    (0.32, 0.05),
    (0.18, 0.115),
    (-0.10, 0.125),
    (-0.36, 0.10),
    (-0.52, 0.06),
];

pub(super) fn fairing(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    let pts: Vec<([f32; 3], f32)> = FAIRING
        .iter()
        .map(|&(z, r)| (plan.at(0.0, plan.crown(z) - 0.06, z), plan.len(r)))
        .collect();
    let kind = sweep(&pts, 20, 4, c.body.clone());
    kids.push(prim(kind, [0.0; 3], id_quat()));
}

/// The exhaust stack at the fairing's rear, raked aft.
pub(super) fn exhaust(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    kids.push(prim(
        cylinder(
            dim(plan.len(0.035)),
            plan.len(EXHAUST_LEN),
            14,
            c.dark.clone(),
        ),
        plan.at(0.0, plan.crown(EXHAUST_Z) + EXHAUST_RISE, EXHAUST_Z),
        quat_xyzw(quat_x(EXHAUST_RAKE_DEG.to_radians())),
    ));
}

/// The stack's mouth, in the prototype frame: its top end, the stack's own
/// half-length along its raked axis from its centre - where an exhaust
/// aura leaves her (`Utility::fx_mount`).
pub(super) fn exhaust_mouth(plan: &PodPlan) -> (f32, f32, f32) {
    let rake = EXHAUST_RAKE_DEG.to_radians();
    let half = EXHAUST_LEN * 0.5;
    // A turn of `rake` about +X carries the stack's +Y toward +Z by its sine.
    (
        0.0,
        plan.crown(EXHAUST_Z) + EXHAUST_RISE + half * rake.cos(),
        EXHAUST_Z + half * rake.sin(),
    )
}
