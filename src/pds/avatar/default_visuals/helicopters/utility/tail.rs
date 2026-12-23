//! The tail: the boom and the identity stripes along it, the raked fin and
//! the ventral fin, the stabiliser with its end plates and nav lights, and
//! the anti-collision beacon on the fin's top.
//!
//! Everything here stands on boom stations, so the blueprint's boom stretch
//! carries it ([`PodPlan::at`]); sizes are the prototype's, scaled.

use bevy::math::Vec3;

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;

use super::super::super::common::{
    cuboid, id_quat, prim, quat_x, quat_xyzw, sphere, sweep, with_cut, with_shape,
};
use super::super::super::craftwork::{Work, along, stock};
use super::super::{HelicopterColours, PodPlan, dim};
use super::Fit;

/// The boom, `(station, centreline height, radius)` from inside the pod's
/// rear to the fin.
const BOOM: [(f32, f32, f32); 4] = [
    (-0.50, 0.64, 0.080),
    (-0.95, 0.66, 0.065),
    (-1.45, 0.69, 0.048),
    (-1.66, 0.70, 0.040),
];

/// How far each stripe stands proud of the boom, and the angular band it
/// keeps: centred on a flank (`0.5` round a sweep's section from its
/// `0`), a fifth of the way round.
const STRIPE_PROUD: f32 = 0.003;
const STRIPE_BAND: [f32; 2] = [0.40, 0.60];

pub(super) fn boom(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    let pts: Vec<([f32; 3], f32)> = BOOM
        .iter()
        .map(|&(z, y, r)| (plan.at(0.0, y, z), plan.len(r)))
        .collect();
    kids.push(prim(
        sweep(&pts, 18, 3, c.body.clone()),
        [0.0; 3],
        id_quat(),
    ));
    // The identity stripes, from the boom's first station aft. Drawn nose to
    // tail, a sweep's angle `0.5` stands on `+X`; drawn tail to nose, on
    // `-X` - the frame is transported along the path, so reversing the path
    // mirrors it. One band, both flanks.
    let stripe: Vec<([f32; 3], f32)> = BOOM[1..]
        .iter()
        .map(|&(z, y, r)| (plan.at(0.0, y, z), plan.len(r + STRIPE_PROUD)))
        .collect();
    let reversed: Vec<([f32; 3], f32)> = stripe.iter().rev().copied().collect();
    for path in [stripe, reversed] {
        kids.push(prim(
            with_cut(
                sweep(&path, 18, 3, c.stripe.clone()),
                STRIPE_BAND,
                [0.0, 1.0],
                0.0,
            ),
            [0.0; 3],
            id_quat(),
        ));
    }
}

/// The fin's station and height, its span, and its rake aft (degrees about
/// `+X`; negative tips its top aft).
pub(super) const FIN: (f32, f32) = (-1.66, 0.86);
const FIN_SPAN: f32 = 0.34;
const FIN_RAKE_DEG: f32 = -18.0;

pub(super) fn fins(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    // The vertical fin, raked aft, its chord tapering to 55 % at the top.
    kids.push(prim(
        with_shape(
            cuboid(
                [dim(plan.len(0.018)), plan.len(FIN_SPAN), plan.len(0.16)],
                c.body.clone(),
            ),
            [0.0, 0.45],
            [0.0; 3],
            [0.0; 2],
        ),
        plan.at(0.0, FIN.1, FIN.0),
        quat_xyzw(quat_x(FIN_RAKE_DEG.to_radians())),
    ));
    // The short ventral fin under the boom's end, raked aft the other way,
    // fixed to the fin's station.
    kids.push(prim(
        cuboid(
            [dim(plan.len(0.016)), plan.len(0.14), plan.len(0.10)],
            c.body.clone(),
        ),
        plan.at_off(0.0, 0.60, FIN.0, 0.02),
        quat_xyzw(quat_x(20f32.to_radians())),
    ));
}

/// The stabiliser's station and half-span.
const STABILISER_Z: f32 = -1.28;
const STABILISER_HALF_SPAN: f32 = 0.23;

pub(super) fn stabiliser(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    kids.push(prim(
        cuboid(
            [
                plan.len(2.0 * STABILISER_HALF_SPAN),
                dim(plan.len(0.014)),
                plan.len(0.10),
            ],
            c.body.clone(),
        ),
        plan.at(0.0, 0.67, STABILISER_Z),
        id_quat(),
    ));
    // An end plate at each tip, in the scheme's second hue, and a nav light
    // on its outboard face: red to port - her left, `+X`, as she is drawn
    // nose `+Z` - and green to starboard, as on every aircraft. Both are
    // fixed to the stabiliser's station.
    for (side, light) in [(1.0f32, &c.port), (-1.0, &c.starboard)] {
        kids.push(prim(
            cuboid(
                [dim(plan.len(0.012)), plan.len(0.08), plan.len(0.09)],
                c.lower.clone(),
            ),
            plan.at_off(side * STABILISER_HALF_SPAN, 0.69, STABILISER_Z, -0.01),
            id_quat(),
        ));
        kids.push(lights::running(prim(
            sphere(dim(plan.len(0.012)), 3, light.clone()),
            plan.at_off(side * 0.237, 0.72, STABILISER_Z, 0.01),
            id_quat(),
        )));
    }
}

/// The beacon's radius, and how far its centre stands over the fin's top
/// face along the fin's raked span: half its radius, so it sits down into
/// the fin rather than balancing on it.
const BEACON_R: f32 = 0.016;
const BEACON_SEAT: f32 = BEACON_R * 0.5;

/// The red anti-collision beacon on the fin's top, seated on the fin's own
/// raked axis and fixed to its station - so it rides the fin wherever the
/// boom stretch takes it. (The prototype hung it at a station of its own,
/// 6 cm aft of the fin's, and at the longest boom the stretch drew it off.)
pub(super) fn beacon(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    // Up the fin's span, turned by its rake: a turn about +X carries +Y
    // toward +Z by its sine, so a negative rake carries it aft.
    let rake = FIN_RAKE_DEG.to_radians();
    let up = FIN_SPAN * 0.5 + BEACON_SEAT;
    kids.push(lights::strobe(prim(
        sphere(dim(plan.len(BEACON_R)), 3, c.beacon.clone()),
        plan.at_off(0.0, FIN.1 + up * rake.cos(), FIN.0, up * rake.sin()),
        id_quat(),
    )));
}

/// What a boom carries: the bands of its frames, the shaft that drives the
/// tail rotor in its bearings, an aerial, the bow that keeps the rotor off
/// the ground, and the fittings her lamps stand in.
pub(super) fn fittings(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let on = |z: f32| {
        let i = BOOM.windows(2).position(|p| z >= p[1].0).unwrap_or(2);
        let (a, b) = (BOOM[i], BOOM[i + 1]);
        let t = (z - a.0) / (b.0 - a.0);
        (a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
    };
    for z in [-0.56f32, -0.92, -1.55] {
        let (y, r) = on(z);
        w.drum(
            f.p.second,
            [plan.len(r + 0.006), 0.022 * k],
            plan.at(0.0, y, z),
            along(Vec3::new(0.0, -0.05, 1.0)),
            0.0,
        );
    }
    let over = |z: f32| {
        let (y, r) = on(z);
        f.v(0.0, y + r + 0.013, z)
    };
    let run: Vec<Vec3> = [-0.52f32, -0.95, -1.45, -1.60].map(over).to_vec();
    w.line(f.p.metal, &run, 0.006 * k);
    for z in [-0.64f32, -0.80, -1.08, -1.24, -1.40] {
        let at = over(z) - Vec3::Y * 0.004 * k;
        w.block(f.p.dark, [0.022 * k, 0.028 * k, 0.018 * k], at.to_array());
    }
    // The bow under the fins, clear of the blades beside it.
    let at = |y: f32, dz: f32| Vec3::from(plan.at_off(0.0, y, FIN.0, dz));
    w.line(
        f.p.metal,
        &[
            at(0.665, 0.30),
            at(0.545, 0.16),
            at(0.505, 0.04),
            at(0.520, -0.050),
            at(0.585, -0.070),
            at(0.690, -0.020),
        ],
        0.006 * k,
    );
    // The hinge of the rudder tab, and the feet of the stabiliser.
    let mut seam = Work::new();
    for y in [-0.075f32, 0.0, 0.075] {
        seam.block(
            f.p.dark,
            [plan.len(0.024), 0.012 * k, 0.020 * k],
            [0.0, plan.len(y), plan.len(-0.040)],
        );
    }
    let rake = bevy::math::Quat::from_rotation_x(FIN_RAKE_DEG.to_radians());
    w.put(&seam, f.v(0.0, FIN.1, FIN.0), rake);
    for side in [1.0f32, -1.0] {
        let tip = Vec3::from(plan.at_off(side * 0.236, 0.72, STABILISER_Z, 0.01));
        w.block(
            f.p.dark,
            [0.010 * k, 0.022 * k, 0.030 * k],
            (tip - Vec3::X * side * 0.007 * k).to_array(),
        );
        // A strut from the boom out to each half of it.
        let foot = f.v(side * 0.030, 0.635, STABILISER_Z);
        let out = f.v(side * 0.165, 0.664, STABILISER_Z);
        w.rod(f.p.metal, foot.to_array(), out.to_array(), 0.005 * k, 0.0)
            .block(
                f.p.accent,
                [0.075 * k, 0.004 + plan.len(0.014), 0.110 * k],
                f.v(side * 0.175, 0.670, STABILISER_Z).to_array(),
            );
    }
    // Her tail light's lens, cold: she burns no white one.
    w.drum(
        stock::LIME,
        [0.010 * k, 0.042 * k],
        at(0.700, -0.023).to_array(),
        along(Vec3::Z),
        0.3,
    );
}
