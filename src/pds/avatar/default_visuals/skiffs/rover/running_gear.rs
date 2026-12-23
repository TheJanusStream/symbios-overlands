//! The rover's running gear: a rocker and a bogie a side through shared
//! joints, one differential bar athwart both rocker pivots, a stub axle at
//! every hub, and six small drum wheels.
//!
//! **Every member is drawn THROUGH a joint another member also runs
//! through** - the dune buggy's law (#1374). Each arm ends ON a centreline
//! another arm passes along, so the connectedness guard registers a joint
//! between thin tubes that nothing has been fattened to make.
//!
//! A wheel is two turned nodes, the buggy's - a tyre whose profile ends off
//! the axis is capped with a full disc (the disc-cap trap, #1359), so the rim
//! has to stand proud of BOTH end caps - and one drawing on them. The cleats
//! were left out in #1378, when they cost 60 nodes: they are one repeated bar
//! of that drawing now, let into the tyre so that they stand ON the ground
//! line and not under it.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::land_loads::YOLK;
use super::super::super::craftwork::{Coat, Work, along, fp4, thrift};
use super::{
    ARM_R, AxleLine, Fit, RoverPlan, TYRE_W, outboard, rim_profile, side, solid, tyre_profile,
};

/// How far up from the rear hub's line toward the datum the bogie's pivot
/// stands.
///
/// The bogie pivots midway between the two wheels it carries and about half
/// way up toward the deck; the rocker pivots where the front wheel's load
/// and the bogie's two balance, which is A THIRD of the way from the bogie's
/// pivot to the front hub - and on the datum, so the differential bar
/// through both rocker pivots runs through the deck itself.
const BOGIE_UP: f32 = 0.52;

/// The rocker-bogie's joints on one side, read off the plan.
///
/// A landmark struct rather than a bag of loose numbers, because the five
/// points travel together: three hubs, the bogie's pivot and the rocker's,
/// and every member of the linkage is two of them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bogie {
    /// The plane the rocker and the bogie lie in (m from the centreline).
    x: f32,
    front: AxleLine,
    mid: AxleLine,
    rear: AxleLine,
    /// The BOGIE's pivot: midway between the mid and rear stations, part way
    /// up from their hubs toward the deck.
    zq: f32,
    yq: f32,
    /// The ROCKER's pivot, ON THE DATUM (`y = 0`) - which is why the
    /// differential bar through both of them runs through the deck itself.
    zp: f32,
}

impl Bogie {
    pub(super) fn of(plan: &RoverPlan) -> Self {
        let (front, mid, rear) = (plan.axle(1.0), plan.axle(0.0), plan.axle(-1.0));
        let zq = (mid.z + rear.z) * 0.5;
        Self {
            x: plan.arm_x(),
            front,
            mid,
            rear,
            zq,
            yq: rear.y * (1.0 - BOGIE_UP),
            zp: zq + (front.z - zq) / 3.0,
        }
    }

    /// The ROCKER on side `s`: front hub - knee - the rocker's pivot - and
    /// on down to the bogie's pivot, so the two arms share a joint.
    fn rocker(&self, plan: &RoverPlan, s: f32) -> [([f32; 3], f32); 3] {
        let r = ARM_R * plan.length;
        [
            ([s * self.x, self.front.y, self.front.z], r),
            ([s * self.x, 0.0, self.zp], r * 1.15),
            ([s * self.x, self.yq, self.zq], r),
        ]
    }

    /// The BOGIE on side `s`: mid hub - the bogie's pivot - rear hub.
    fn bogie(&self, plan: &RoverPlan, s: f32) -> [([f32; 3], f32); 3] {
        let r = ARM_R * plan.length * 0.92;
        [
            ([s * self.x, self.mid.y, self.mid.z], r),
            ([s * self.x, self.yq, self.zq], r * 1.10),
            ([s * self.x, self.rear.y, self.rear.z], r),
        ]
    }
}

/// The whole linkage: a rocker and a bogie a side, the differential bar and
/// six stub axles, with a turned joint at every pivot, a motor at every hub
/// and a cable to each.
pub(super) fn rocker_bogie(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let f = Bogie::of(plan);
    let r = ARM_R * l;
    let side_on = along(Vec3::X);
    for s in [-1.0f32, 1.0] {
        let rocker = f.rocker(plan, s);
        let bogie = f.bogie(plan, s);
        for arm in [rocker, bogie] {
            let run = arm.map(|(at, r)| [at[0], at[1], at[2], r]);
            w.cane(p.arm, &run);
        }
        // The joints: a drum across each, and its cap in the seed's colour.
        for (i, (at, _)) in [rocker[1], rocker[2]].into_iter().enumerate() {
            let big = if i == 0 { 1.9 } else { 1.6 };
            w.drum(p.arm, [r * big, r * 2.6], at, side_on, 0.0).drum(
                p.strip,
                [r * big * 0.56, r * 2.9],
                at,
                side_on,
                0.0,
            );
        }
        // A cable down the rocker, clipped twice.
        let [a, b] = [rocker[1].0, rocker[0].0].map(Vec3::from);
        let off = Vec3::new(s * 0.2, 1.0, 0.25).normalize() * r * 1.25;
        w.line(
            YOLK,
            &[a + off, a.lerp(b, 0.5) + off * 0.94, b + off * 0.9],
            0.0042 * l,
        );
        for t in [0.30f32, 0.70] {
            w.drum(
                p.frame,
                [r * 1.34, 0.010 * l],
                a.lerp(b, t).to_array(),
                along(b - a),
                0.0,
            );
        }
    }
    // The DIFFERENTIAL BAR: one tube athwart the machine through both
    // rockers' pivots and the deck between them. It is what hangs the
    // running gear on the rover, and at the narrow-track corner - where the
    // arm plane is INSIDE the deck's flank - it is the only thing that does.
    w.rod(
        p.arm,
        [-f.x - r, 0.0, f.zp],
        [f.x + r, 0.0, f.zp],
        r * 1.2,
        0.0,
    );
    // A STUB AXLE at every hub, drawn from inboard of the arm plane THROUGH
    // the arm's own end joint and on into the rim, and the motor on it.
    for (at, rad) in plan.wheels() {
        let s = side(at[0]);
        let hub = at[0].abs() - rad * TYRE_W * 0.30;
        w.rod(
            p.arm,
            [s * (f.x - r), at[1], at[2]],
            [s * hub, at[1], at[2]],
            r * 0.95,
            0.0,
        )
        .rod(
            p.frame,
            [s * (f.x - r * 0.4), at[1], at[2]],
            [s * (f.x + r * 1.6), at[1], at[2]],
            r * 1.55,
            0.0,
        );
    }
}

/// The tyre's carcass over the wheel's radius: the cleats stand proud of it,
/// and they are what stands on the ground.
const CARCASS: f32 = 0.95;

/// What is on a wheel of radius `r` and half-width `w`, round the origin and
/// looking along +Z: cleats across the tread, and six bent spokes before the
/// rim, which is lit on every seed she has, so that it shines between them.
fn dressed(fit: &Fit, r: f32, w: f32) -> Work {
    let p = fit.p;
    let axis = along(Vec3::Z);
    let mut out = Work::new();
    let deep = r * 0.095;
    let mut cleat = Work::new();
    for s in [-1.0f32, 1.0] {
        cleat.block_turned(
            p.lug,
            [r * 0.075, deep, w * 1.02],
            [s * r * 0.05, r - deep * 0.55, s * w * 0.46],
            fp4(Quat::from_rotation_y(s * 0.24)),
        );
    }
    out.dialled(&cleat, 14);
    let lip = r * CARCASS * 0.58;
    let mut spoke = Work::new();
    spoke
        .bar(
            p.arm,
            [0.0, lip * 0.10, w * 1.14],
            [lip * 0.20, lip * 0.62, w * 1.12],
            lip * 0.19,
        )
        .bar(
            p.arm,
            [lip * 0.18, lip * 0.56, w * 1.12],
            [0.0, lip * 1.06, w * 0.95],
            lip * 0.19,
        );
    out.dialled(&spoke, 6)
        .annulus(p.arm, [lip * 1.03, lip * 0.13, w * 0.14], 14, w * 0.95)
        .drum(
            p.arm,
            [lip * 0.30, w * 0.20],
            [0.0, 0.0, w * 1.12],
            axis,
            0.25,
        );
    if fit.wear != WearTier::Pristine {
        // Dust up to the rims.
        out.annulus(
            DUST,
            [r * 0.78, r * 0.22, (w * 0.05).max(0.008)],
            14,
            w * 0.935,
        );
    }
    out
}

/// Red dust, as the deck has it.
const DUST: Coat = Coat::new([0.52, 0.31, 0.19], 1.0);

/// The six wheels on the plan's anchors, the front axle first and `-x`
/// before `+x`. A worn machine's near-REAR rim - the one the chase quarter
/// shows whole - is bare steel: on a kit as luminous as every one of hers,
/// that is a DEAD rim among five lit ones, which is the cyclecar's rule and
/// reads at 12 m.
pub(super) fn wheels(kids: &mut Vec<Generator>, fit: &Fit) {
    let (plan, c) = (fit.plan, fit.c);
    let wheels = plan.wheels();
    let odd = (fit.wear != WearTier::Pristine).then(|| wheels.len() - 1);
    for (i, (at, r)) in wheels.into_iter().enumerate() {
        let w = r * TYRE_W;
        let lay = outboard(at[0]);
        let rim = if Some(i) == odd { &c.odd_rim } else { &c.rim };
        let inner = r * CARCASS;
        let mut parts = vec![
            solid(&tyre_profile(inner, w), 18, false, &c.tyre, at, lay),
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
        // Rolling, and the front pair steering (#1604).
        kids.push(super::super::road_wheel(
            at,
            r,
            plan.steers(at),
            parts,
            &c.tyre,
        ));
    }
}
