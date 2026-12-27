//! The fuselage: the one sweep, cut open where her cockpit is glazed and
//! where her hold is, and what is laid on it - the painted crown, the cheat
//! line down each flank and the cabin's row of lit windows down each side.
//!
//! The skins are the family's ([`skin`]): second sweeps over the fuselage's
//! own stations, trimmed fore and aft by arc length and round the section
//! by angle (`0` is `+X`, `0.25` the crown, `0.5` is `-X`) - each set of
//! bands mirror-symmetric, so the same whichever way round a sweep's frame
//! turns. The cabin's windows are panes set into the flank, not skins: a
//! row of them as skins would be a sweep a window.

use std::f32::consts::FRAC_PI_2;

use crate::pds::generator::Generator;

use super::super::{FusePlan, TwinColours, skin};
use super::Fit;

/// The cabin's windows (prototype frame): how many a side, the first's
/// station and the step between them aft (each riding the cabin's
/// stretch), how far over the centreline they stand, each pane's depth,
/// height and length, and how far its middle stands inside the flank: its
/// outer face 3 mm proud of it, its inner face 2.7 cm in.
pub(super) const WINDOWS: usize = 5;
const WINDOW_Z: f32 = 0.62;
const WINDOW_STEP: f32 = 0.15;
const WINDOW_RISE: f32 = 0.06;
const WINDOW: [f32; 3] = [0.030, 0.065, 0.085];
const WINDOW_IN: f32 = 0.012;

/// Where her cockpit's panes end: aft at its back wall, fore in the nose's
/// fall, and between them the pillar the windscreen meets the side windows
/// at (stations, prototype frame).
pub(super) const WALL: f32 = 0.80;
pub(super) const PILLAR: f32 = 0.98;
pub(super) const FACE: f32 = 1.17;

/// Under and over them: the sill and the eave (radians over the flank).
pub(super) const SILL: f32 = 0.40;
pub(super) const EAVE: f32 = 0.95;

/// The mouth of the hold in her roof, and how far up her flank its sides
/// are.
pub(super) const HOLD: [f32; 2] = [-0.60, -0.27];
pub(super) const RIM: f32 = 0.80;

/// The paint on her crown: from her cockpit to her hold, so far down.
const CROWN: f32 = 0.92;

/// The fuselage: one sweep, nose tip to tail post, in the pieces that are
/// covered. The first is what lies aft of her hold; then the tub under it,
/// her cabin, where the root's hub hides, the cockpit's tub, its roof and
/// her nose; and over her cabin the crown in her second hue, as an airliner
/// has it.
pub(super) fn fuselage(kids: &mut Vec<Generator>, f: &Fit) {
    let lap = 0.008;
    let all = [-FRAC_PI_2, FRAC_PI_2];
    for (aft, fore, up) in [
        (-3.0, HOLD[0], all),
        (HOLD[0] - lap, HOLD[1] + lap, [-FRAC_PI_2, RIM]),
        (HOLD[1], WALL, all),
        (WALL - lap, FACE + lap, [-FRAC_PI_2, SILL]),
        (WALL - lap, PILLAR, [EAVE, FRAC_PI_2]),
        (FACE, 3.0, all),
    ] {
        kids.push(
            f.shell
                .cut([f.z(aft), f.z(fore)], up, 0.0, f.c.body.clone()),
        );
    }
    kids.push(f.shell.cut(
        [f.z(HOLD[1]), f.z(WALL)],
        [CROWN, FRAC_PI_2],
        f.plan.len(0.004),
        f.c.trim.clone(),
    ));
}

/// Every skin: the cheat line under the windows, nose to tail - the seed's
/// accent, the fleet's identity slot. Her windscreen and the cockpit's side
/// windows are holes now, and framed ([`super::cabin`]).
pub(super) fn skins(kids: &mut Vec<Generator>, plan: &FusePlan, c: &TwinColours) {
    skin(
        kids,
        plan,
        (-1.30, 1.30),
        &[Some((0.965, 0.985)), Some((0.515, 0.535))],
        &c.stripe,
        0.003,
    );
}

/// The middle of the `i`th of the cabin's windows on `side`, and its size,
/// as drawn.
pub(super) fn window_at(plan: &FusePlan, i: usize, side: f32) -> ([f32; 3], [f32; 3]) {
    let z = WINDOW_Z - i as f32 * WINDOW_STEP;
    let y = plan.fuse_at(z).0 + WINDOW_RISE;
    let x = side * (plan.flank(z, y) - WINDOW_IN);
    (plan.at(x, y, z), WINDOW.map(|v| plan.len(v)))
}
