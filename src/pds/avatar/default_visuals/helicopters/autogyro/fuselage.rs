//! The fuselage: the one sweep, cut open where her two cockpits are
//! ([`super::cockpits`] has what is in them), and the cheat line down each
//! flank.
//!
//! The line is the family's idiom (`trainer::bubble`): a second sweep to a flank
//! over the fuselage's OWN stations, a few millimetres proud, with its
//! section scale, trimmed fore and aft by arc length ([`PodPlan::along`])
//! and round the section by angle (`0.25` is the crown).

use std::f32::consts::FRAC_PI_2;

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;

use super::super::super::common::{id_quat, prim, sweep, with_cut};
use super::super::super::craftwork::air_loads::Shell;
use super::super::{AutogyroColours, PodPlan};

/// The facets round the fuselage's section, and round a skin's - a skin's
/// are finer, so its cut edges stay crisp.
pub(super) const FUSE_RES: u32 = 28;
const SKIN_RES: u32 = 3;

/// The two cockpits' runs, front then rear (prototype frame): the front
/// one under the pylon; and how far up her flank their sills are (radians
/// over its widest).
pub(super) const COCKPITS: [(f32, f32); 2] = [(0.66, 0.94), (0.26, 0.54)];
pub(super) const RIM: f32 = 0.78;

/// A sweep over the fuselage's own stations, `proud` (prototype metres)
/// over it, with its section scale.
fn over_fuselage(
    plan: &PodPlan,
    proud: f32,
    res: u32,
    material: SovereignMaterialSettings,
) -> Generator {
    let mut g = prim(
        sweep(&plan.pod_sweep(proud), res, 4, material),
        [0.0; 3],
        id_quat(),
    );
    g.transform.scale = Fp3([1.0, plan.section(), 1.0]);
    g
}

/// A skin laid on the fuselage between prototype stations `z0 < z1`, one
/// sweep per angular band.
fn skin(
    kids: &mut Vec<Generator>,
    plan: &PodPlan,
    (z0, z1): (f32, f32),
    bands: &[(f32, f32)],
    material: &SovereignMaterialSettings,
    proud: f32,
) {
    // The sweep runs nose first, so the forward station is the smaller
    // fraction.
    let (t0, t1) = (plan.along(z1), plan.along(z0));
    for &(a, b) in bands {
        let mut g = over_fuselage(plan, proud, SKIN_RES, material.clone());
        g.kind = with_cut(g.kind, [a, b], [t0, t1], 0.94);
        kids.push(g);
    }
}

/// The fuselage: one sweep, crankcase to tail post, with two holes in its
/// decking. The first piece is what lies aft of them, where the root's hub
/// hides; then the tub under them, the bridge between them, and her nose.
pub(super) fn fuselage(kids: &mut Vec<Generator>, plan: &PodPlan, c: &AutogyroColours) {
    let shell = Shell::new(&plan.pod_sweep(0.0), plan.section(), FUSE_RES);
    let [(front_aft, front_fore), (rear_aft, rear_fore)] = COCKPITS;
    let lap = 0.008;
    let all = [-FRAC_PI_2, FRAC_PI_2];
    for (aft, fore, up) in [
        (-3.0, rear_aft, all),
        (rear_aft - lap, front_fore + lap, [-FRAC_PI_2, RIM]),
        (rear_fore, front_aft, [RIM, FRAC_PI_2]),
        (front_fore, 3.0, all),
    ] {
        let run = [aft, fore].map(|z| plan.at(0.0, 0.0, z)[2]);
        kids.push(shell.cut(run, up, 0.0, c.body.clone()));
    }
}

/// The cheat line: a stripe down each flank, firewall to tail - the seed's
/// accent, the fleet's identity slot.
pub(super) fn skins(kids: &mut Vec<Generator>, plan: &PodPlan, c: &AutogyroColours) {
    skin(
        kids,
        plan,
        (-1.55, 1.10),
        &[(0.035, 0.075), (0.425, 0.465)],
        &c.stripe,
        0.003,
    );
}
