//! The fuselage: the one sweep, nose tip to tail cone, open where her canopy
//! and her cabin's long panes are ([`super::fittings`] draws the frames in
//! the holes and the light in them); the cheat line laid on it; and the
//! transmission fairing on the roof with its two exhausts.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::types::Fp3;

use super::super::super::common::{
    cylinder, id_quat, prim, quat_mul, quat_x, quat_xyzw, quat_y, sweep, with_cut,
};
use super::super::super::craftwork::air_loads::Shell;
use super::super::{CoaxialColours, PodPlan, dim};

/// The facets round the fuselage's section, and over a cheat line's, which is
/// a few degrees of it.
const FUSE_RES: u32 = 28;
const SKIN_RES: u32 = 3;

/// Where her panes end (stations, prototype frame): aft at the bulkhead,
/// between her cabin and her canopy at the frame that carries her mast, and
/// fore at the nose cap; and under and over them the sill and the eave, in
/// radians over her flank's widest.
pub(super) const BULKHEAD: f32 = 0.380;
pub(super) const CANOPY: f32 = 0.930;
pub(super) const TIP: f32 = 1.385;
pub(super) const SILL: f32 = 0.10;
pub(super) const EAVE: f32 = 1.02;

/// Her skin in the drawn frame.
pub(super) fn shell(plan: &PodPlan) -> Shell {
    Shell::new(&plan.pod_sweep(0.0), plan.section(), FUSE_RES)
}

/// The fuselage: one sweep, nose tip to the tail cone, and open where it is
/// glazed. The first piece is what lies aft of her cabin, where the root's
/// hub hides; then her tub, the roof over her cabin, and the tip of her nose.
pub(super) fn fuselage(kids: &mut Vec<Generator>, plan: &PodPlan, c: &CoaxialColours) {
    let shell = shell(plan);
    let lap = 0.008;
    let all = [-FRAC_PI_2, FRAC_PI_2];
    for (aft, fore, up) in [
        (-3.0, BULKHEAD, all),
        (BULKHEAD - lap, TIP + lap, [-FRAC_PI_2, SILL]),
        (BULKHEAD - lap, CANOPY, [EAVE, FRAC_PI_2]),
        (TIP, 3.0, all),
    ] {
        let run = [aft, fore].map(|z| plan.at(0.0, 0.0, z)[2]);
        kids.push(shell.cut(run, up, 0.0, c.body.clone()));
    }
}

/// The cheat line, nose to tail just under each flank's widest - the seed's
/// accent, the fleet's identity slot: a second sweep over the fuselage's OWN
/// stations to a flank, a few millimetres proud.
pub(super) fn skins(kids: &mut Vec<Generator>, plan: &PodPlan, c: &CoaxialColours) {
    // The sweep runs nose first, so the forward station is the smaller
    // fraction.
    let run = [plan.along(1.32), plan.along(-1.40)];
    for band in [[0.975, 0.995], [0.505, 0.525]] {
        let line = sweep(&plan.pod_sweep(0.004), SKIN_RES, 4, c.stripe.clone());
        let mut g = prim(with_cut(line, band, run, 0.94), [0.0; 3], id_quat());
        g.transform.scale = Fp3([1.0, plan.section(), 1.0]);
        kids.push(g);
    }
}

/// The transmission fairing on the roof (prototype frame): its stations
/// `(z, radius)` nose to tail, each centred [`FAIRING_SINK`] under the
/// crown, its section drawn [`FAIRING_SQUASH`] as tall as it is wide.
pub(super) const FAIRING: [(f32, f32); 8] = [
    (0.98, 0.035),
    (0.86, 0.095),
    (0.70, 0.14),
    (0.50, 0.155),
    (0.30, 0.145),
    (0.12, 0.11),
    (-0.02, 0.06),
    (-0.10, 0.025),
];
pub(super) const FAIRING_SINK: f32 = 0.035;
pub(super) const FAIRING_SQUASH: f32 = 0.85;

/// The fairing: a low hump along the roof that the mast rises out of.
pub(super) fn fairing(kids: &mut Vec<Generator>, plan: &PodPlan, c: &CoaxialColours) {
    let pts: Vec<([f32; 3], f32)> = FAIRING
        .iter()
        .map(|&(z, r)| {
            let [x, y, z] = plan.at(0.0, plan.crown(z) - FAIRING_SINK, z);
            ([x, y / FAIRING_SQUASH, z], plan.len(r))
        })
        .collect();
    let mut g = prim(sweep(&pts, 20, 3, c.body.clone()), [0.0; 3], id_quat());
    g.transform.scale = Fp3([1.0, FAIRING_SQUASH, 1.0]);
    kids.push(g);
}

/// The exhausts (prototype frame): each one's `x` either side, station, rise
/// over the crown, radius and length, and its turn - raked 80 degrees from
/// upright to point aft, then yawed 25 degrees outboard.
const EXHAUST_X: f32 = 0.10;
const EXHAUST_Z: f32 = 0.16;
const EXHAUST_RISE: f32 = 0.02;
const EXHAUST_R: f32 = 0.030;
const EXHAUST_LEN: f32 = 0.10;
const EXHAUST_RAKE_DEG: f32 = -80.0;
const EXHAUST_YAW_DEG: f32 = 25.0;

/// An exhaust's turn on the `side` (`1` port, `-1` starboard): its `+Y`
/// laid aft by the rake, then yawed outboard.
fn exhaust_turn(side: f32) -> [f32; 4] {
    quat_mul(
        quat_y((-side * EXHAUST_YAW_DEG).to_radians()),
        quat_x(EXHAUST_RAKE_DEG.to_radians()),
    )
}

/// The two exhausts at the fairing's tail, starboard (`-X`) first, each
/// pointing aft and outboard.
pub(super) fn exhausts(kids: &mut Vec<Generator>, plan: &PodPlan, c: &CoaxialColours) {
    for side in [-1.0f32, 1.0] {
        kids.push(prim(
            cylinder(
                dim(plan.len(EXHAUST_R)),
                plan.len(EXHAUST_LEN),
                12,
                c.dark.clone(),
            ),
            plan.at(
                side * EXHAUST_X,
                plan.crown(EXHAUST_Z) + EXHAUST_RISE,
                EXHAUST_Z,
            ),
            quat_xyzw(exhaust_turn(side)),
        ));
    }
}

/// The middle of the exhaust on `side` and the way it blows (drawn frame).
pub(super) fn exhaust_line(plan: &PodPlan, side: f32) -> (Vec3, Vec3) {
    let y = plan.crown(EXHAUST_Z) + EXHAUST_RISE;
    let way = Quat::from_array(exhaust_turn(side)) * Vec3::Y;
    (Vec3::from(plan.at(side * EXHAUST_X, y, EXHAUST_Z)), way)
}

/// The port exhaust's mouth, in the drawn frame: its `+Y` end, the
/// exhaust's own half-length along its turned axis from its centre - where
/// an exhaust aura leaves her (`Coaxial::fx_mount`). Rigid off the
/// exhaust's station: the mouth points aft past the cabin's rear, where the
/// boom stretch starts, and the exhaust is drawn whole.
pub(super) fn exhaust_mouth(plan: &PodPlan) -> [f32; 3] {
    let out = Quat::from_array(exhaust_turn(1.0)) * Vec3::Y * (EXHAUST_LEN * 0.5);
    plan.at_off(
        EXHAUST_X + out.x,
        plan.crown(EXHAUST_Z) + EXHAUST_RISE + out.y,
        EXHAUST_Z,
        out.z,
    )
}
