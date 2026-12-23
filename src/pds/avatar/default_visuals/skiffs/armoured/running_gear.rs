//! The armoured car's running gear: a boxy arch over each wheel, a beam
//! between each axle's hubs, the four wheels, the spare bolted to her stern
//! plate and the exhaust pipe down her near flank.
//!
//! A wheel is two turned nodes and one drawing, the buggy's: a tyre whose profile ends off
//! the axis is capped with a full disc (the disc-cap trap, #1359), so the rim
//! has to stand proud of BOTH end caps.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::livery::ArmouredColours;
use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::{Work, along, fp4, stock, thrift};
use super::{
    ARCH_OUT, ArmouredPlan, Fit, NEAR, NO_TURN, outboard, plate, rim_profile, side, solid,
    tyre_profile,
};

/// The exhaust pipe's stations along the machine (of the length), forward to
/// aft, and where on the upper flank facet it runs.
const PIPE: [f32; 5] = [0.150, 0.0, -0.200, -0.380, -0.470];
const PIPE_T: f32 = 0.10;

/// Boxy arches: one squared box over each wheel, bedded into the hull's own
/// drawn flank, its outboard face past the tyre and its underside clear of
/// the tyre's crown.
///
/// The brief's "boxy wheel arches" - and a box over a round wheel is the one
/// shape that reads as armour rather than as a mudguard. **Bedded at the
/// arch's OWN height**, not at a fraction of the widest line: above the chine
/// the hexagon has already drawn in, and four arches cut to the chine hung in
/// the air at the first render.
pub(super) fn arches(kids: &mut Vec<Generator>, plan: &ArmouredPlan, c: &ArmouredColours) {
    for front in [true, false] {
        let a = plan.axle(front);
        let top = a.y + a.r * 1.10;
        let inner = plan.flank_x(a.z, top) - a.r * 0.26;
        let outer = plan.track * 0.5 + a.w * ARCH_OUT;
        for s in [-1.0f32, 1.0] {
            kids.push(plate(
                [outer - inner, a.r * 0.55, a.r * 2.20],
                &c.hull,
                [s * (outer + inner) * 0.5, top, a.z],
                NO_TURN,
                0.16,
            ));
        }
    }
}

/// A beam between each axle's hubs, dipping through the hull's belly - the
/// roadster's front beam and live rear axle - with the differential on it and
/// the springs over it.
///
/// It is what the wheels hang on, and what makes them part of the machine
/// rather than four discs beside it; at 22.9 degrees of look-down it is
/// hidden under the arch.
pub(super) fn axle_beams(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    for front in [true, false] {
        let a = plan.axle(front);
        let hub = plan.track * 0.5 - a.w * 0.30;
        let dip = plan.at(0.010);
        w.line(
            p.arm,
            &[
                Vec3::new(-hub, a.y, a.z),
                Vec3::new(-hub * 0.42, a.y - dip, a.z),
                Vec3::new(hub * 0.42, a.y - dip, a.z),
                Vec3::new(hub, a.y, a.z),
            ],
            0.015 * l,
        )
        .drum(
            p.arm,
            [0.036 * l, 0.050 * l],
            [0.0, a.y - dip, a.z],
            along(Vec3::X),
            0.0,
        );
    }
}

/// What is on a wheel of radius `r` and half-width `w`, round the origin and
/// looking along +Z: bars across the tread, a bolted ring and a hub.
fn dressed(fit: &Fit, r: f32, w: f32) -> Work {
    let p = fit.p;
    let axis = along(Vec3::Z);
    let mut out = Work::new();
    let deep = r * 0.070;
    let mut lug = Work::new();
    for s in [-1.0f32, 1.0] {
        lug.block_turned(
            p.lug,
            [r * 0.13, deep * 1.5, w * 1.02],
            [s * r * 0.10, r - deep * 0.87, s * w * 0.46],
            fp4(Quat::from_rotation_y(s * 0.35)),
        );
    }
    out.dialled(&lug, 12);
    let lip = r * CARCASS * 0.58;
    let mut bolt = Work::new();
    bolt.block(
        p.arm,
        [r * 0.066, r * 0.066, w * 0.16],
        [0.0, lip * 0.80, w * 0.95],
    );
    out.dialled(&bolt, 8)
        .drum(
            p.arm,
            [lip * 0.40, w * 0.30],
            [0.0, 0.0, w * 1.06],
            axis,
            0.22,
        )
        .drum(
            p.flash,
            [lip * 0.20, w * 0.10],
            [0.0, 0.0, w * 1.22],
            axis,
            0.0,
        );
    out
}

/// The tyre's carcass over the wheel's radius: the bars of the tread stand
/// proud of it, and they are what stands on the ground.
const CARCASS: f32 = 0.96;

/// The four wheels on the plan's anchors, the front pair first. A worn
/// machine's near-FRONT rim - the one the chase quarter shows whole - is bare
/// steel: a mismatched wheel, where the camera looks.
pub(super) fn wheels(kids: &mut Vec<Generator>, fit: &Fit) {
    let (plan, c) = (fit.plan, fit.c);
    let worn = fit.wear != WearTier::Pristine;
    for (at, r) in plan.wheels() {
        let w = r * super::TYRE_W;
        let lay = outboard(at[0]);
        let odd = worn && at[2] > 0.0 && side(at[0]) == NEAR;
        let rim = if odd { &c.odd_rim } else { &c.rim };
        let inner = r * CARCASS;
        let mut parts = vec![
            solid(&tyre_profile(inner, w), 20, false, &c.tyre, at, lay),
            solid(&rim_profile(inner, w), 12, false, rim, at, lay),
        ];
        // The drawing stands in the machine's frame, as every part does that
        // is handed to a road wheel.
        let mut on = Work::new();
        on.put(
            &dressed(fit, r, w),
            Vec3::ZERO,
            Quat::from_rotation_y(side(at[0]) * FRAC_PI_2),
        );
        for mut part in thrift(&[on], 2) {
            part.transform.translation.0 = at;
            parts.push(part);
        }
        // Rolling, and steering on the front axle (#1604).
        kids.push(super::super::road_wheel(
            at,
            r,
            plan.steers(at),
            parts,
            &c.tyre,
        ));
    }
}

/// The spare wheel, bolted flat to the stern plate - the face the chase
/// camera at the usual quarter looks straight at, so it is where a spare
/// reads - under two straps. It reaches INSIDE the plate: a plate hull's
/// stern is a plane, not a swept form's ball.
pub(super) fn spare(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let a = plan.axle(false);
    let (rs, ws) = (a.r * 0.92, a.w * 0.86);
    let zt = plan.tail_z() - ws * 0.75;
    let axis = along(Vec3::Z);
    let mut wheel = dressed(fit, rs, ws);
    wheel
        .drum(p.tyre, [rs * 0.985, ws * 1.70], [0.0; 3], axis, 0.0)
        .drum(p.tyre, [rs * 0.84, ws * 1.96], [0.0; 3], axis, 0.0)
        .drum(p.rim, [rs * 0.55, ws * 2.02], [0.0; 3], axis, 0.0);
    w.put(
        &wheel,
        Vec3::new(0.0, plan.crown_at(plan.tail_z()) * 0.10, zt),
        Quat::from_rotation_y(PI),
    );
}

/// A pipe down the near flank under the arch line, its silencer in a guard of
/// hoops and its mouth aft - so the aura she trails leaves a pipe that is
/// actually drawn.
pub(super) fn exhaust(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let pts = PIPE.map(|zf| {
        let z = plan.at(zf);
        let (x, y) = plan.flank(z, PIPE_T);
        Vec3::new(NEAR * x * 1.02, y - plan.crown_at(z) * 0.30, z)
    });
    w.line(p.arm, &pts, 0.012 * l);
    let [a, b] = [pts[3], pts[4]];
    w.rod(
        p.arm,
        a.lerp(b, 0.10).to_array(),
        a.lerp(b, 0.62).to_array(),
        0.021 * l,
        0.0,
    )
    .rod(
        p.rust,
        a.lerp(b, 0.72).to_array(),
        b.to_array(),
        0.0150 * l,
        0.0,
    )
    .rod(
        stock::SHADE,
        a.lerp(b, 0.95).to_array(),
        (b - Vec3::Z * 0.002 * l).to_array(),
        0.0115 * l,
        0.0,
    );
}

/// Where that pipe's mouth is (root-local, m) - the mount every aura she can
/// pick issues from, whichever one the seed picked.
pub(super) fn pipe_mouth(plan: &ArmouredPlan) -> [f32; 3] {
    let z = plan.at(PIPE[PIPE.len() - 1]);
    let (x, y) = plan.flank(z, PIPE_T);
    [
        NEAR * x * 1.02,
        y - plan.crown_at(z) * 0.30,
        z - plan.at(0.010),
    ]
}
