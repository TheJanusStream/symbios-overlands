//! The ladder of secondary masses by ornateness - #1613 recommendation 7,
//! agreed: an adorned machine carries a pitot tube on her nose and a step on
//! each skid; an ornate one a searchlight under her cabin and a cargo hook
//! under her belly as well, and her figure is gilt. Every machine wears the
//! figure of her mood on both flanks. Wear is the
//! [`MaterialKit`](crate::seeded_defaults::MaterialKit)'s grime on every
//! surface, as the owner took it, and what has been mended: plates riveted
//! over holes, tape across a cracked pane.

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::common::{cuboid, cylinder, id_quat, prim, quat_x, quat_xyzw};
use super::super::super::craftwork::air_loads::steps as between;
use super::super::super::craftwork::{Work, stock};
use super::super::{HelicopterColours, PodPlan, dim};
use super::Fit;
use super::skids::{CROSS_Z, track};

pub(super) fn dress(
    kids: &mut Vec<Generator>,
    plan: &PodPlan,
    c: &HelicopterColours,
    ornateness: OrnatenessTier,
) {
    if ornateness == OrnatenessTier::Plain {
        return;
    }
    pitot(kids, plan, c);
    steps(kids, plan, c);
    if ornateness == OrnatenessTier::Ornate {
        searchlight(kids, plan, c);
        hook(kids, plan, c);
    }
}

/// A pitot tube out of the nose, along `+Z`, its root buried in the nose
/// cone.
fn pitot(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    let (y, _, _) = plan.pod_at(1.16);
    kids.push(prim(
        cylinder(dim(plan.len(0.008)), plan.len(0.14), 8, c.metal.clone()),
        plan.at(0.0, y + 0.015, 1.22),
        quat_xyzw(quat_x(90f32.to_radians())),
    ));
}

/// A step plate on each front cross tube's leg, inside the skid track.
fn steps(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    let x = track(plan) * 0.88;
    for side in [-1.0f32, 1.0] {
        kids.push(prim(
            cuboid(
                [plan.len(0.09), dim(plan.len(0.012)), plan.len(0.07)],
                c.metal.clone(),
            ),
            plan.at(side * x, 0.165, CROSS_Z[0]),
            id_quat(),
        ));
    }
}

/// The searchlight's station: under the cabin's floor, on the keel just
/// aft of the chin windows.
const SEARCHLIGHT_Z: f32 = 0.78;

/// The searchlight: a housing half buried in the keel, aimed down and
/// ahead, and its lens - the fleet's lit window light.
fn searchlight(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    // A turn of 130 degrees about +X carries the housing's +Y to point down
    // and forward.
    let aim = 130f32.to_radians();
    let centre = (plan.sill(SEARCHLIGHT_Z) + 0.005, SEARCHLIGHT_Z);
    kids.push(prim(
        cylinder(dim(plan.len(0.045)), plan.len(0.07), 12, c.dark.clone()),
        plan.at(0.0, centre.0, centre.1),
        quat_xyzw(quat_x(aim)),
    ));
    let reach = 0.036;
    // Her landing light (#1924).
    kids.push(lights::landing_light(
        prim(
            cylinder(
                dim(plan.len(0.038)),
                dim(plan.len(0.012)),
                12,
                c.lamp.clone(),
            ),
            plan.at(
                0.0,
                centre.0 + reach * aim.cos(),
                centre.1 + reach * aim.sin(),
            ),
            quat_xyzw(quat_x(aim)),
        ),
        -plan.datum_height(),
    ));
}

/// The cargo hook's station: under the mast, between the cross tubes.
const HOOK_Z: f32 = 0.10;

/// The cargo hook: a block half buried in the belly, and the hook below it.
fn hook(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    let y = plan.sill(HOOK_Z) - 0.012;
    kids.push(prim(
        cuboid(
            [plan.len(0.06), plan.len(0.05), plan.len(0.09)],
            c.dark.clone(),
        ),
        plan.at(0.0, y, HOOK_Z),
        id_quat(),
    ));
    kids.push(prim(
        cylinder(dim(plan.len(0.012)), plan.len(0.05), 8, c.metal.clone()),
        plan.at(0.0, y - 0.045, HOOK_Z),
        id_quat(),
    ));
}

/// What a hard life leaves on her: plates over holes, and on a battered
/// machine more of them and tape across a pane.
pub(super) fn mended(w: &mut Work, f: &Fit) {
    let z = |v: f32| f.z(v);
    // Her lower paint is a coat of its own over the shell.
    let paint = f.plan.len(0.004);
    let plates = [
        ([-0.40, -0.30, -0.30, 0.02], 1.0, 0.0),
        ([0.14, 0.27, -0.78, -0.44], -1.0, paint),
        ([0.66, 0.78, -0.39, -0.18], 1.0, 0.0),
        ([-0.38, -0.26, 0.55, 0.92], -1.0, 0.0),
        ([0.38, 0.52, -0.78, -0.44], 1.0, paint),
    ];
    f.plates(w, &plates);
    if f.wear == WearTier::Battered {
        let tape = [0.022 * f.k, 0.004];
        for line in [
            [[z(0.66), 0.62], [z(0.92), 0.12]],
            [[z(0.70), 0.16], [z(0.86), 0.62]],
        ] {
            let line = between(line[0], line[1], 3);
            f.shell.line(w, stock::CORK, &line, 1.0, tape, 0.0);
        }
    }
}
