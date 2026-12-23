//! The ladder of secondary masses by ornateness - #1625 Q-F, agreed. An
//! adorned machine carries a pitot under her nose and an aerial mast on her
//! roof with a wire from its top to each fin; an ornate one a beacon on her
//! roof and a fuel tank on each wingtip in the trim colour, as the post-war
//! Twin Beech did - her nav lights moved out onto them
//! ([`super::wing::lights`]). Wear has no ladder of its own: it is the
//! [`MaterialKit`](crate::seeded_defaults::MaterialKit)'s grime on every
//! surface.

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;
use crate::seeded_defaults::OrnatenessTier;

use super::super::super::common::{id_quat, prim, sphere, sweep};
use super::super::super::craftwork::Work;
use super::super::{FusePlan, MIN_DIM, TwinColours, dim};
use super::Fit;
use super::tail::wire_end;
use super::wing::{HALF_SPAN, chord_at, wing_le, wing_y};

/// What of it is a node of its own.
pub(super) fn dress(
    kids: &mut Vec<Generator>,
    plan: &FusePlan,
    c: &TwinColours,
    ornateness: OrnatenessTier,
) {
    if ornateness == OrnatenessTier::Ornate {
        beacon(kids, plan, c);
        tanks(kids, plan, c);
    }
}

/// What of it is drawn.
pub(super) fn drawn(w: &mut Work, f: &Fit) {
    if f.adorned() {
        pitot(w, f);
        aerial(w, f);
    }
}

/// The pitot (prototype frame): its root's station, `x`, how far over the
/// belly it stands, and its tip ahead of it and down - a tube raked forward
/// and down under her nose.
const PITOT_Z: f32 = 1.30;
const PITOT_X: f32 = 0.06;
const PITOT_RISE: f32 = 0.03;
const PITOT_AHEAD: f32 = 0.16;

/// A pitot under her nose, raked forward and down.
fn pitot(w: &mut Work, f: &Fit) {
    let plan = f.plan;
    let belly = plan.sill(PITOT_Z);
    let root = plan.at(PITOT_X, belly + PITOT_RISE, PITOT_Z);
    let tip = plan.at(PITOT_X, belly - PITOT_RISE, PITOT_Z + PITOT_AHEAD);
    w.rod(f.p.metal, root, tip, dim(plan.len(MIN_DIM)), 0.0);
}

/// The aerial mast (prototype frame): its foot's station and how far into
/// the roof it stands, its top over the roof and aft of its foot, and its
/// radius.
const MAST_Z: f32 = 0.70;
const MAST_SINK: f32 = 0.02;
const MAST_RISE: f32 = 0.13;
const MAST_AFT: f32 = 0.04;
const MAST_R: f32 = 0.012;

/// The aerial's mast on the cabin's roof, raked aft, and the wires from its
/// top aft to each fin, port (`+X`) first.
fn aerial(w: &mut Work, f: &Fit) {
    let plan = f.plan;
    let roof = plan.crown(MAST_Z);
    let top = |over: f32| plan.at_off(0.0, roof + over, MAST_Z, -MAST_AFT);
    let foot = plan.at(0.0, roof - MAST_SINK, MAST_Z);
    w.rod(f.p.metal, foot, top(MAST_RISE), dim(plan.len(MAST_R)), 0.0);
    for side in [1.0f32, -1.0] {
        w.bar(
            f.p.metal,
            top(MAST_RISE - 0.006),
            wire_end(plan, side),
            0.005,
        );
    }
}

/// The beacon (prototype frame): its station on the cabin's roof and how
/// far its middle stands over it - its lowest point in the roof.
const BEACON_Z: f32 = 0.30;
const BEACON_OVER: f32 = 0.012;

/// The anti-collision beacon on the cabin's roof.
fn beacon(kids: &mut Vec<Generator>, plan: &FusePlan, c: &TwinColours) {
    kids.push(lights::strobe(prim(
        sphere(dim(plan.len(0.026)), 2, c.beacon.clone()),
        plan.at(0.0, plan.crown(BEACON_Z) + BEACON_OVER, BEACON_Z),
        id_quat(),
    )));
}

/// A tip tank (prototype frame): its middle's `x`, a centimetre in from the
/// wingtip, and its stations `(dz from the tip's mid-chord, radius)` nose to
/// tail.
pub(super) const TANK_X: f32 = HALF_SPAN - 0.01;
pub(super) const TANK: [(f32, f32); 6] = [
    (0.30, 0.020),
    (0.22, 0.055),
    (0.08, 0.072),
    (-0.08, 0.070),
    (-0.22, 0.050),
    (-0.32, 0.020),
];

/// A tank on each wingtip in the trim colour, port (`+X`) first: a sweep
/// along her through the tip, hung rigidly off the tip's leading edge.
fn tanks(kids: &mut Vec<Generator>, plan: &FusePlan, c: &TwinColours) {
    let y = wing_y(HALF_SPAN);
    let mid = -0.5 * chord_at(HALF_SPAN);
    for side in [1.0f32, -1.0] {
        let points: Vec<([f32; 3], f32)> = TANK
            .iter()
            .map(|&(dz, r)| {
                (
                    plan.at_off(side * TANK_X, y, wing_le(HALF_SPAN), mid + dz),
                    plan.len(r),
                )
            })
            .collect();
        kids.push(prim(
            sweep(&points, 10, 2, c.trim.clone()),
            [0.0; 3],
            id_quat(),
        ));
    }
}
