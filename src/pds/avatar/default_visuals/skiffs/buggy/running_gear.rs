//! The buggy's running gear: the suspension between the frame and the hub
//! anchors, and the wheels on them.
//!
//! Every wheel is carried - the roadster's missing axles were the owner's
//! first complaint of the epic (#1364). A front wheel hangs on a lower and
//! an upper A-arm and a red coilover; a rear wheel on a trailing arm, an
//! axle shaft out of the transaxle and a coilover off the rear stay. Every
//! arm ends inside its wheel's rim, at the hub: the long-travel look, fat
//! wheels standing clear of a narrow frame.
//!
//! A wheel is two turned nodes and one drawing: lugs, spokes and bolts. **A Lathe whose profile ends off the axis is
//! capped with a full disc** (the disc-cap trap, #1359), so the tyre is a
//! drum, and the rim stands proud of BOTH its end caps: the far wheels'
//! inboard faces are seen through the open frame, and a rim that reads there
//! saves the roadster's inboard brake drum.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::seeded_defaults::{BuggyVariant, WearTier};

use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, bound, fp4, stock};
use super::{Fit, NEAR, outboard, rim_profile, side, solid, tyre_half_width, tyre_profile};

/// The tyre's carcass over the wheel's radius: the lugs stand proud of it,
/// and they are what stands on the ground.
const CARCASS: f32 = 0.955;

/// A coilover from `a`, on the frame, to `b`, on the arm.
fn coilover(w: &mut Work, fit: &Fit, a: Vec3, b: Vec3) {
    let l = fit.f.l;
    let run = b - a;
    let turn = along(run);
    let mid = a + run * 0.46;
    let coil = run.length() * 0.62;
    w.rod(fit.p.bright, a.to_array(), b.to_array(), 0.0065 * l, 0.0);
    for i in 0..6 {
        let at = mid + run.normalize() * coil * (i as f32 / 5.0 - 0.5);
        w.drum(
            fit.p.spring,
            [0.0155 * l, coil * 0.10],
            at.to_array(),
            turn,
            0.0,
        );
    }
}

/// The front A-arms, the coilovers, the trailing arms and the axle shafts.
pub(super) fn suspension(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    let arm = 0.0085 * l;
    let v = |p: [f32; 3]| Vec3::from(p);
    for s in [-1.0f32, 1.0] {
        // FRONT: the lower and the upper A-arm, each a V off two rail joints
        // to the hub, and a coilover off the shoulder rail to the lower
        // arm's outer end.
        let hub_x = s * (f.half_track - 0.55 * f.front.w);
        let low = Vec3::new(hub_x, f.front.y - 0.010 * l, f.front.z);
        let high = Vec3::new(hub_x, f.front.y + 0.022 * l, f.front.z);
        w.line(
            p.frame,
            &[v(f.lower(f.arm_fore, s)), low, v(f.lower(f.arm_aft, s))],
            arm,
        )
        .line(
            p.frame,
            &[v(f.upper(f.arm_fore, s)), high, v(f.upper(f.arm_aft, s))],
            arm * 0.9,
        )
        .rod(
            p.alloy,
            (low - Vec3::Y * 0.012 * l).to_array(),
            (high + Vec3::Y * 0.012 * l).to_array(),
            arm * 1.3,
            0.0,
        );
        coilover(w, fit, v(f.upper(f.front.z, s)), low);
        // REAR: a trailing arm off the floor rail's pivot, the axle shaft
        // out of the transaxle, and a coilover off the rear stay.
        let hub = Vec3::new(s * (f.half_track - 0.55 * f.rear.w), f.rear.y, f.rear.z);
        let pivot = f.plan.hw(f.pivot_z);
        w.line(
            p.frame,
            &[
                v(f.lower(f.pivot_z, s)),
                Vec3::new(
                    s * (pivot + 0.35 * (f.half_track - pivot)),
                    (f.plan.floor(f.pivot_z) + f.rear.y) * 0.5,
                    f.rear.z + 0.080 * l,
                ),
                hub,
            ],
            0.011 * l,
        )
        .rod(
            p.alloy,
            [s * 0.020 * l, f.rear.y, f.rear.z],
            hub.to_array(),
            0.0075 * l,
            0.0,
        )
        // The rubber boot on the shaft.
        .rod(
            p.lug,
            [s * 0.026 * l, f.rear.y, f.rear.z],
            [s * 0.060 * l, f.rear.y, f.rear.z],
            0.017 * l,
            0.5,
        );
        coilover(w, fit, v(f.stay_mid(s)), hub);
    }
}

/// What is on a wheel of radius `r` and half-width `w`, round the origin and
/// looking along +Z: the lugs of the tread, paddles on the back wheels, and
/// what her variant has in its rims.
fn dressed(fit: &Fit, r: f32, w: f32, rim: Coat, paddles: bool) -> Work {
    let p = fit.p;
    let mut out = Work::new();
    let mut lug = Work::new();
    let deep = r * 0.075;
    let up = r - deep * 0.55;
    let (n, slant) = if paddles { (14, 0.42) } else { (12, 0.0) };
    if paddles {
        for s in [-1.0f32, 1.0] {
            lug.block_turned(
                p.lug,
                [r * 0.105, deep, w * 1.06],
                [0.0, up - deep * 0.10, s * w * 0.44],
                fp4(Quat::from_rotation_y(s * slant)),
            );
        }
    } else {
        lug.block(p.lug, [r * 0.17, deep, w * 0.62], [0.0, up, 0.0]);
        for s in [-1.0f32, 1.0] {
            lug.block_turned(
                p.lug,
                [r * 0.15, deep * 1.2, w * 0.62],
                [r * 0.20, up - deep * 0.30, s * w * 0.66],
                fp4(Quat::from_rotation_x(s * 0.24)),
            );
        }
    }
    out.dialled(&lug, n);
    let lip = r * CARCASS * 0.58;
    let face = w * 0.93;
    let axis = along(Vec3::Z);
    match fit.f.plan.variant {
        // A bolted beadlock ring and five fat spokes.
        BuggyVariant::Rail => {
            out.annulus(p.bright, [lip * 0.96, r * 0.075, w * 0.12], 14, w * 0.98);
            let mut spoke = Work::new();
            spoke
                .stump(
                    p.bright,
                    [lip * 0.36, lip * 0.80, w * 0.16],
                    [0.0, lip * 0.52, face],
                    UPRIGHT,
                    0.35,
                )
                .drum(
                    stock::IRON,
                    [r * 0.026, w * 0.10],
                    [lip * 0.57, lip * 0.78, w * 1.02],
                    axis,
                    0.0,
                );
            out.dialled(&spoke, 5);
        }
        // A white wall and a bright moon cap.
        BuggyVariant::Beach => {
            out.annulus(
                stock::LIME,
                [r * 0.74, r * 0.16, (w * 0.06).max(0.008)],
                18,
                w * 0.96,
            )
            .drum(
                p.bright,
                [lip * 0.62, w * 0.36],
                [0.0, 0.0, w * 1.06],
                axis,
                0.45,
            )
            .drum(rim, [lip * 0.26, w * 0.12], [0.0, 0.0, w * 1.24], axis, 0.3);
        }
        // Pressed steel with holes in it, and nuts.
        BuggyVariant::Raider => {
            let mut hole = Work::new();
            hole.drum(
                stock::SHADE,
                [lip * 0.15, w * 0.05],
                [0.0, lip * 0.72, face],
                axis,
                0.0,
            )
            .drum(
                stock::IRON,
                [r * 0.026, w * 0.12],
                [lip * 0.14, lip * 0.36, w * 1.04],
                axis,
                0.0,
            );
            out.dialled(&hole, 8).drum(
                p.rust,
                [lip * 0.24, w * 0.24],
                [0.0, 0.0, w * 1.08],
                axis,
                0.2,
            );
        }
    }
    out
}

/// The four wheels on the plan's anchors, front axle first. A worn buggy's
/// near rear wheel - the one the chase quarter shows whole - rolls on the
/// mismatched rim.
pub(super) fn wheels(kids: &mut Vec<Generator>, fit: &Fit) {
    let (f, c) = (fit.f, fit.c);
    let worn = fit.wear != WearTier::Pristine;
    for (at, r) in f.plan.wheels() {
        let w = tyre_half_width(at[2], r);
        let lay = outboard(at[0]);
        let odd = worn && at[2] < 0.0 && side(at[0]) == NEAR;
        let rim: &SovereignMaterialSettings = if odd { &c.odd_rim } else { &c.rim };
        let inner = r * CARCASS;
        let mut parts = vec![
            solid(&tyre_profile(inner, w), 22, false, &c.tyre, at, lay),
            solid(&rim_profile(inner, w), 18, false, rim, at, lay),
        ];
        // The drawing stands in the machine's frame, as every part does that
        // is handed to a road wheel.
        let mut on = Work::new();
        on.put(
            &dressed(fit, r, w, Coat::like(rim), at[2] < 0.0),
            Vec3::ZERO,
            Quat::from_rotation_y(side(at[0]) * FRAC_PI_2),
        );
        for mut part in bound(&[on]) {
            part.transform.translation.0 = at;
            parts.push(part);
        }
        // Rolling, and steering on the front axle (#1604).
        kids.push(super::super::road_wheel(
            at,
            r,
            f.plan.steers(at),
            parts,
            &c.tyre,
        ));
    }
}

/// A spare wheel of radius `r` and half-width `w` round the origin, its face
/// to +Z: the front wheel, which does not turn.
pub(super) fn spare(fit: &Fit, r: f32, w: f32) -> Work {
    let p = fit.p;
    let axis = along(Vec3::Z);
    let mut out = dressed(fit, r, w, p.rim, false);
    out.drum(p.tyre, [r * 0.985, w * 1.70], [0.0; 3], axis, 0.0)
        .drum(p.tyre, [r * 0.84, w * 1.96], [0.0; 3], axis, 0.0)
        .drum(p.rim, [r * 0.55, w * 2.02], [0.0; 3], axis, 0.0);
    out
}
