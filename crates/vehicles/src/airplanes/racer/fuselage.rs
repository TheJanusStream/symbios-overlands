//! The fuselage: the one sweep, open under her canopy ([`super::canopy`] has
//! what stands over the hole and what is in it), and the racing stripe down
//! each flank, nose to tail.
//!
//! The stripe is a skin, the family's ([`skin`]): a second sweep over the
//! fuselage's own stations, trimmed fore and aft by arc length and round the
//! section by angle (`0` is `+X`, `0.25` the crown, `0.5` is `-X`) - its two
//! bands mirror-symmetric, so the same whichever way round a sweep's frame
//! turns.

use std::f32::consts::FRAC_PI_2;

use crate::pds::generator::Generator;

use super::super::{FusePlan, RacerColours, skin};
use super::Fit;

/// The hole her pilot sits in (prototype frame), and how far up her flank its
/// sides are (radians over her widest): inside the canopy's foot all round.
pub(super) const HOLE: [f32; 2] = [0.13, 0.51];
pub(super) const RIM: f32 = 1.02;

/// The fuselage: one sweep, cowl face to tail post, with the hole in it. The
/// first piece is what lies aft of the hole, then the tub under it. Her nose
/// is the whole sweep trimmed, not a piece with a path of its own: how far its
/// face leans toward the airscrew hangs on the stations it begins with.
pub(super) fn fuselage(kids: &mut Vec<Generator>, f: &Fit) {
    let [aft, fore] = HOLE;
    let lap = 0.008;
    let all = [-FRAC_PI_2, FRAC_PI_2];
    for (from, to, up) in [(-3.0, aft, all), (aft - lap, fore + lap, [-FRAC_PI_2, RIM])] {
        kids.push(f.shell.cut([f.z(from), f.z(to)], up, 0.0, f.c.body.clone()));
    }
    skin(kids, f.plan, (fore, 3.0), &[None], &f.c.body, 0.0);
}

/// The racing stripe down each flank, nose to tail, just over the widest:
/// the seed's accent, the fleet's identity slot.
pub(super) fn stripe(kids: &mut Vec<Generator>, plan: &FusePlan, c: &RacerColours) {
    skin(
        kids,
        plan,
        (-1.36, 1.42),
        &[Some((0.005, 0.045)), Some((0.455, 0.495))],
        &c.stripe,
        0.003,
    );
}
