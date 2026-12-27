//! The landing gear: two skid tubes with up-turned toes, and two arched
//! cross tubes that reach up into the belly.
//!
//! The skid bottoms are the prototype frame's `y = 0`: the ground she rests
//! on, and the floor of her box (`helicopters::travel_drop`).

use bevy::math::Vec3;

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;

use super::super::super::common::{id_quat, prim, spine};
use super::super::super::craftwork::{UPRIGHT, Work, along, coarse, stock};
use super::super::{HelicopterColours, PodPlan, dim};
use super::Fit;

/// The skid tubes' radius and the cross tubes' (m, prototype frame).
pub(super) const SKID_R: f32 = 0.018;
const CROSS_R: f32 = 0.016;

/// The cross tubes' stations: under the front doors and the cabin's rear.
pub(super) const CROSS_Z: [f32; 2] = [0.40, -0.22];

/// Half the skid track (prototype frame): it grows with the cabin, so a
/// fuller machine stands on a wider stance.
pub(super) fn track(plan: &PodPlan) -> f32 {
    0.31 * plan.girth()
}

/// A tube along `pts`, at the prototype's coarse sampling.
fn tube(pts: &[([f32; 3], f32)], material: SovereignMaterialSettings) -> Generator {
    coarse(prim(spine(pts, 10, material), [0.0; 3], id_quat()), 3)
}

pub(super) fn skids(kids: &mut Vec<Generator>, plan: &PodPlan, c: &HelicopterColours) {
    let track = track(plan);
    let skid_r = dim(plan.len(SKID_R));
    for side in [-1.0f32, 1.0] {
        let x = side * track;
        let pts = [
            (x, SKID_R, -0.55),
            (x, SKID_R, 0.40),
            (x, 0.035, 0.62),
            (x, 0.10, 0.74),
        ]
        .map(|(x, y, z)| (plan.at(x, y, z), skid_r));
        kids.push(tube(&pts, c.metal.clone()));
    }
    let cross_r = dim(plan.len(CROSS_R));
    for z in CROSS_Z {
        // Up into the belly: 2 cm inside the keel, so the gear is carried.
        let belly = plan.sill(z) + 0.02;
        let pts = [
            (-track, 0.02),
            (-track * 0.9, 0.16),
            (-track * 0.55, belly),
            (track * 0.55, belly),
            (track * 0.9, 0.16),
            (track, 0.02),
        ]
        .map(|(x, y)| (plan.at(x, y, z), cross_r));
        kids.push(tube(&pts, c.metal.clone()));
    }
}

/// The top of the boards along her skids, and how far off her centreline
/// their middle lies (prototype frame): where her load is lashed.
pub(super) const BOARD_Y: f32 = 0.105;
pub(super) fn board_x(plan: &PodPlan) -> f32 {
    track(plan) - 0.035
}

/// What is clamped to her skids: shoes under them, collars where the cross
/// tubes meet them, and a slatted board either side to stand on and to lash
/// a load to.
pub(super) fn fittings(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let x = track(plan);
    for side in [1.0f32, -1.0] {
        for z in [-0.42f32, 0.09] {
            w.block(
                f.p.dark,
                [0.030 * k, 0.012 * k, 0.200 * k],
                f.v(side * x, 0.0065, z).to_array(),
            );
        }
        for z in CROSS_Z {
            w.drum(
                f.p.dark,
                [plan.len(SKID_R + 0.008), 0.044 * k],
                plan.at(side * x, SKID_R + 0.008, z),
                along(Vec3::Z),
                0.0,
            );
        }
        // A slatted board, each of its bearers on a post from the skid.
        let bx = side * board_x(plan);
        for z in [-0.185f32, 0.365] {
            w.rod(
                f.p.metal,
                plan.at(side * x, 0.030, z),
                plan.at(side * (x - 0.004), BOARD_Y - 0.012, z),
                0.007 * k,
                0.0,
            );
        }
        let size = [0.124 * k, plan.len(0.57)];
        f.slats(w, [f.p.metal, f.p.dark], f.v(bx, BOARD_Y, 0.09), size, 3);
        // A towing eye on the toe.
        w.drum(
            stock::LIME,
            [0.012 * k, 0.014 * k],
            plan.at(side * x, 0.100, 0.738),
            UPRIGHT,
            0.0,
        );
    }
}
