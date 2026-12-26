//! The landing gear: two tall skid tubes with up-turned toes, and two
//! arched cross tubes - the front one up into the bubble's floor, the aft
//! one up to the engine block's foot.
//!
//! The skid bottoms are the prototype frame's `y = 0`: the ground she rests
//! on, and the floor of her box (`helicopters::travel_drop`).

use bevy::math::Vec3;

use crate::pds::generator::Generator;

use super::super::super::common::{id_quat, prim, sweep};
use super::super::super::craftwork::{Work, along, stock};
use super::super::{PodPlan, TrainerColours, dim};
use super::Fit;
use super::bay::ENGINE_FOOT;
use super::bubble::BULKHEAD_Z;

/// The skid tubes' radius and the cross tubes' (m, prototype frame).
pub(super) const SKID_R: f32 = 0.016;
const CROSS_R: f32 = 0.014;

/// The cross tubes' stations: under the bubble and under the engine.
pub(super) const CROSS_Z: [f32; 2] = [1.20, 0.62];

/// Half the skid track over her girth: the prototype's 0.36 at the nominal
/// 1.22, growing with the bubble so the skids stand outboard of it at every
/// girth, as the utility's track grows with her cabin.
const TRACK_PER_GIRTH: f32 = 0.36 / 1.22;

/// Half the skid track (prototype frame).
pub(super) fn track(plan: &PodPlan) -> f32 {
    TRACK_PER_GIRTH * plan.girth()
}

/// The skid tube's stations, `(z, y)` tail to toe. No gap is over twice its
/// neighbour's: one long run beside the toe's short ones dipped the tube
/// under the ground ahead of the bend (a Spine is a UNIFORM Catmull-Rom,
/// #1616). The toe turns up short of the bubble's nose, which is her box's.
const SKID: [(f32, f32); 7] = [
    (-0.12, SKID_R),
    (0.30, SKID_R),
    (0.72, SKID_R),
    (1.10, SKID_R),
    (1.32, 0.026),
    (1.48, 0.060),
    (1.58, 0.110),
];

pub(super) fn skids(kids: &mut Vec<Generator>, plan: &PodPlan, c: &TrainerColours) {
    let track = track(plan);
    let skid_r = dim(plan.len(SKID_R));
    for side in [-1.0f32, 1.0] {
        let pts = SKID.map(|(z, y)| (plan.at(side * track, y, z), skid_r));
        kids.push(prim(
            sweep(&pts, 10, 3, c.metal.clone()),
            [0.0; 3],
            id_quat(),
        ));
    }
    let cross_r = dim(plan.len(CROSS_R));
    for z in CROSS_Z {
        // Up into the bubble's floor, or to the engine's foot; a station at
        // the middle keeps the long span across from looping past it.
        let top = if z > BULKHEAD_Z {
            plan.sill(z)
        } else {
            ENGINE_FOOT
        };
        let pts = [
            (-track, 0.02),
            (-track * 0.92, 0.17),
            (-track * 0.55, top),
            (0.0, top),
            (track * 0.55, top),
            (track * 0.92, 0.17),
            (track, 0.02),
        ]
        .map(|(x, y)| (plan.at(x, y, z), cross_r));
        kids.push(prim(
            sweep(&pts, 10, 3, c.metal.clone()),
            [0.0; 3],
            id_quat(),
        ));
    }
}

/// The top of the rack either side of her engine, and how far off her
/// centreline its middle lies (prototype frame): where her load is lashed.
pub(super) const RACK_Y: f32 = 0.222;
const RACK: [f32; 2] = [0.440, 0.850];
const RACK_IN: f32 = 0.150;
pub(super) fn rack_x(plan: &PodPlan) -> f32 {
    (RACK_IN + track(plan) - 0.004) / 2.0
}

/// What is clamped to her skids: shoes, collars, the racks behind her cabin
/// on the after cross tube with a strut to the skid at either end, and the
/// little wheels she is pushed about on.
pub(super) fn fittings(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let x = track(plan);
    let half = x - 0.004 - rack_x(plan);
    for side in [1.0f32, -1.0] {
        for z in [0.10f32, 0.92] {
            w.block(
                f.p.dark,
                [0.028 * k, 0.012 * k, 0.190 * k],
                f.v(side * x, 0.0065, z).to_array(),
            );
        }
        for z in CROSS_Z {
            w.drum(
                f.p.dark,
                [plan.len(SKID_R + 0.007), 0.040 * k],
                plan.at(side * x, SKID_R + 0.007, z),
                along(Vec3::Z),
                0.0,
            );
        }
        let rx = side * rack_x(plan);
        let mid = (RACK[0] + RACK[1]) / 2.0;
        let top = plan.at(rx, RACK_Y, mid).into();
        let size = [plan.len(2.0 * half), plan.len(RACK[1] - RACK[0])];
        f.slats(w, [f.p.metal, f.p.dark], top, size, 5);
        // It lies on the after cross tube.
        w.block(
            f.p.dark,
            [plan.len(2.0 * half), 0.018 * k, 0.018 * k],
            plan.at(rx, RACK_Y - 0.016, CROSS_Z[1]),
        );
        // A rail round the outer side, and the struts.
        for (z, foot) in [(RACK[0] + 0.01, 0.36f32), (RACK[1] - 0.01, 0.90)] {
            w.rod(
                f.p.metal,
                plan.at(side * x, 0.026, foot),
                plan.at(side * (x - 0.010), RACK_Y - 0.012, z),
                0.008 * k,
                0.0,
            );
        }
        // The wheels, up off the ground on their arm.
        let hub = f.v(side * (x - 0.034), 0.052, 0.200);
        w.drum(
            f.p.dark,
            [0.042 * k, 0.026 * k],
            hub.to_array(),
            along(Vec3::X),
            0.0,
        )
        .drum(
            f.p.second,
            [0.020 * k, 0.030 * k],
            hub.to_array(),
            along(Vec3::X),
            0.0,
        )
        .rod(
            f.p.metal,
            hub.to_array(),
            plan.at(side * x, 0.030, 0.200),
            0.008 * k,
            0.0,
        );
        // A towing eye on the toe.
        w.drum(
            stock::LIME,
            [0.012 * k, 0.014 * k],
            plan.at(side * x, 0.110, 1.578),
            along(Vec3::Y),
            0.0,
        );
    }
}
