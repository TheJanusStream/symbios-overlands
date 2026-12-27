//! The canopy over her cockpit: a bubble one looks through, framed, with a
//! dark fairing behind it whose lower sides are lit (#1629 Q-B) - and what is
//! under it: a seat, a panel and a stick.
//!
//! The bubble is the prototype's own, read as a shell of its own: its fairing
//! is a piece of it, and its frames and the light in it lie on it.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;

use super::super::super::common::{id_quat, prim, sweep, with_cut};
use super::super::super::craftwork::Work;
use super::super::super::craftwork::air_loads::{Shell, panel, seat, steps, stick};
use super::super::{FusePlan, trim};
use super::Fit;
use super::fuselage::HOLE;

/// The canopy (prototype frame): its stations `(z, rise of its centre over
/// the crown, radius)` nose to tail, a true racer's - a bubble whose lower
/// half sits in the fuselage - drawn [`SCALE`] as large in her full
/// proportion (#1629 Q-I), and its facets and samples.
const CANOPY: [(f32, f32, f32); 7] = [
    (0.62, -0.035, 0.030),
    (0.52, 0.000, 0.085),
    (0.38, 0.025, 0.115),
    (0.22, 0.030, 0.120),
    (0.06, 0.020, 0.105),
    (-0.10, -0.005, 0.075),
    (-0.24, -0.035, 0.035),
];
const SCALE: f32 = 1.10;
const RES: u32 = 20;
const LIT_RES: u32 = 3;
const SAMPLES: u32 = 3;

/// Where the bubble ends and the fairing begins, the windscreen's bow, and
/// how far under its widest the bubble is framed: where it meets her skin.
pub(super) const BACK: f32 = 0.12;
const BOW: f32 = 0.385;
const FOOT: f32 = -0.74;

/// The fairing's lit sides: their bands round its section, each from just
/// over its widest to 40 degrees up - mirror-symmetric about its crown - and
/// how proud of it they lie (prototype frame).
const LIT: [(f32, f32); 2] = [(0.02, 0.11), (0.39, 0.48)];
const LIT_PROUD: f32 = 0.004;

/// The canopy's stations as sweep points in the drawn frame, each radius
/// `proud` (prototype metres) over its own.
fn points(plan: &FusePlan, proud: f32) -> Vec<([f32; 3], f32)> {
    CANOPY
        .iter()
        .map(|&(z, rise, r)| {
            (
                plan.at(0.0, plan.crown(z) + rise * SCALE, z),
                plan.len(r * SCALE + proud),
            )
        })
        .collect()
}

/// Her bubble's skin.
pub(super) fn shell(plan: &FusePlan) -> Shell {
    Shell::new(&points(plan, 0.0), 1.0, RES)
}

/// What of the canopy is solid: the fairing behind the bubble, its two lit
/// sides - the fleet's lit window, where the trainer's side panes are - and
/// the decking before the windscreen, matt so that it does not dazzle.
pub(super) fn canopy(kids: &mut Vec<Generator>, f: &Fit, bubble: &Shell) {
    let all = [-FRAC_PI_2, FRAC_PI_2];
    kids.push(bubble.cut([f.z(-1.0), f.z(BACK)], all, 0.0, f.c.glass.clone()));
    let matt = [f.z(0.56), f.z(1.10)];
    let up = [1.16, FRAC_PI_2];
    kids.push(f.shell.cut(matt, up, 0.0035, f.c.dark.clone()));
    let lit = points(f.plan, LIT_PROUD);
    // How far along the canopy's own line each station stands, as a share of
    // its length: what a sweep's fore-and-aft trim reads.
    let mut run = vec![0.0f32];
    for w in lit.windows(2) {
        let [a, b] = [w[0].0, w[1].0];
        let d = ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        run.push(run[run.len() - 1] + d);
    }
    let total = run[run.len() - 1];
    let along = [
        (run[3] + (run[4] - run[3]) * 0.68) / total,
        run[run.len() - 2] / total,
    ];
    for (a, b) in LIT {
        kids.push(prim(
            with_cut(
                sweep(&lit, LIT_RES, SAMPLES, f.c.lamp.clone()),
                [a, b],
                along,
                0.0,
            ),
            [0.0; 3],
            id_quat(),
        ));
    }
}

/// The bubble's frames, and the light in it.
pub(super) fn frames(w: &mut Work, f: &Fit, bubble: &Shell) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let coat = f.p.frame;
    let size = [0.017 * k, 0.011 * k];
    for at in [BOW, BACK + 0.004] {
        let hoop = (z(at), [FOOT, FRAC_PI_2], 6);
        trim::hoop(w, bubble, coat, hoop, size, 0.0005);
    }
    let sill = steps([z(BACK), FOOT + 0.30], [z(0.53), FOOT + 0.30], 4);
    bubble.lines(w, coat, &sill, [0.022 * k, 0.014 * k], 0.0);
    // The windscreen comes to a foot on her decking.
    bubble.lines(
        w,
        coat,
        &steps([z(0.545), FOOT], [z(0.545), FRAC_PI_2], 3),
        size,
        0.0,
    );
    let spine = steps([z(BOW), FRAC_PI_2], [z(0.545), FRAC_PI_2], 2);
    bubble.line(w, coat, &spine, 1.0, size, 0.0);
    for side in [1.0f32, -1.0] {
        // Each from a hoop down to the sill, or it would float.
        for (hoop, foot, wide) in [(BACK + 0.004, 0.23f32, 0.036f32), (BOW, 0.47, 0.024)] {
            let run = [[z(hoop), 1.20], [z(foot), FOOT + 0.30]];
            bubble.glint(w, f.p.glint, run, side, wide * k, 3);
        }
    }
}

/// Where she is sat in, in the drawn frame.
pub(super) fn seat_at(f: &Fit) -> Vec3 {
    let (y, _, h) = f.plan.fuse_at(0.30);
    f.v(0.0, y + 0.20 * h, 0.250) - Vec3::Y * 0.004
}

/// What is under it, drawn level.
pub(super) fn inside(w: &mut Work, f: &Fit) {
    let room = f.room;
    let c = &f.p.cabin;
    let (y, _, h) = f.plan.fuse_at(0.30);
    let [aft, fore] = HOLE;
    f.boards(w, c.dark, &[aft - 0.01, 0.30, fore + 0.01], y + 0.20 * h);
    w.put(&seat(c).scaled(0.78 * room), seat_at(f), Quat::IDENTITY)
        .put(
            &stick(c, 0.100 * room),
            seat_at(f) + Vec3::Z * 0.088 * room,
            Quat::IDENTITY,
        )
        .put(
            &panel(c, 0.20, 0.180).scaled(0.92 * room),
            seat_at(f).with_z(f.z(0.475)),
            Quat::IDENTITY,
        );
    // A mirror on the windscreen's bow, to see who is behind.
    let at = f.v(0.0, f.plan.crown(BOW) + 0.150 * SCALE, BOW);
    w.block(
        c.metal,
        [0.052 * room, 0.018 * room, 0.010],
        (at - Vec3::Z * 0.004).to_array(),
    )
    .block(
        f.p.glint,
        [0.044 * room, 0.011 * room, 0.014],
        (at - Vec3::Z * 0.006).to_array(),
    );
}
