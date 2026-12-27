//! The engine bay behind the bubble: the open tube frame from the bulkhead
//! to the truss's root, the upright engine with a finned bank of cylinders
//! each side and its exhaust stack, the transmission and the mast rising out
//! of it, and the twin saddle tanks strapped high either side of the mast.
//!
//! All of it stands forward of the boom's root, so no stretch moves it.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;

use super::super::super::common::{cylinder, id_quat, prim, quat_x, quat_xyzw, sweep};
use super::super::super::craftwork::air_loads::{fan, fins};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, fp4, stock};
use super::super::{PodPlan, TrainerColours, dim};
use super::Fit;
use super::boom::frame_at;
use super::bubble::BULKHEAD_Z;
use super::rotor::MAST_TOP;

/// The engine's station, and the mast's over it (prototype frame).
pub(super) const ENGINE_Z: f32 = 0.66;

/// The engine block: its centre's height, its radius and its height.
const ENGINE_Y: f32 = 0.36;
const ENGINE_R: f32 = 0.095;
const ENGINE_H: f32 = 0.20;

/// Where the skids' aft cross tube meets the engine block's foot.
pub(super) const ENGINE_FOOT: f32 = ENGINE_Y - ENGINE_H * 0.5 - 0.01;

/// The exhaust stack's middle - under the starboard bank, `-X` - its rake
/// (degrees about `+X`: a turn of -150 carries its `+Y` down and aft) and
/// its length. Its upper end sits in the bank, where the prototype hung it
/// 4 cm clear of anything (`touch::assert_one_machine`).
const EXHAUST_AT: (f32, f32, f32) = (-0.11, 0.293, ENGINE_Z - 0.09);
const EXHAUST_RAKE_DEG: f32 = -150.0;
const EXHAUST_LEN: f32 = 0.12;

/// The transmission over the engine: its centre's height, radius and
/// height. It sits a centimetre down into the block, where the prototype
/// stood it on the block's top face (touching in a plane, which is no join).
const GEARBOX_Y: f32 = 0.50;
const GEARBOX_R: f32 = 0.058;
const GEARBOX_H: f32 = 0.10;

/// The saddle tanks, fore and aft, their height, how far out and their
/// radius (prototype frame).
const TANK_Z0: f32 = 0.86;
const TANK_Z1: f32 = 0.46;
const TANK_Y: f32 = 0.66;
const TANK_X: f32 = 0.175;
const TANK_R: f32 = 0.072;

/// The tube frame: four rods from the bulkhead to the truss's root, the
/// lower pair off the bubble's floor to the lower longerons, the upper pair
/// off its shoulders to the upper.
pub(super) fn frame(w: &mut Work, f: &Fit) {
    let plan = f.plan;
    let (fy, fr, fh) = plan.pod_at(BULKHEAD_Z);
    let floor = plan.sill(BULKHEAD_Z) + 0.03;
    let root = frame_at(0.0);
    let z = BULKHEAD_Z - 0.02;
    for side in [-1.0f32, 1.0] {
        w.rod(
            f.p.body,
            plan.at(side * fr * 0.75, floor, z),
            plan.at(side * root.lower_x, root.lower_y, root.z),
            dim(plan.len(0.012)),
            0.0,
        )
        .rod(
            f.p.body,
            plan.at(side * fr * 0.55, fy + fh * 0.55, z),
            plan.at(0.0, root.upper_y, root.z),
            dim(plan.len(0.011)),
            0.0,
        );
    }
}

/// The engine and what stands on it: the block, the exhaust stack, the
/// transmission and the mast up to the rotor head. Its cylinders are drawn
/// ([`works`]).
pub(super) fn engine(kids: &mut Vec<Generator>, plan: &PodPlan, c: &TrainerColours) {
    kids.push(prim(
        cylinder(plan.len(ENGINE_R), plan.len(ENGINE_H), 16, c.dark.clone()),
        plan.at(0.0, ENGINE_Y, ENGINE_Z),
        id_quat(),
    ));
    // Its stack, down and aft off the starboard bank - where an exhaust,
    // steam or ember aura leaves her.
    let (x, y, z) = EXHAUST_AT;
    kids.push(prim(
        cylinder(
            dim(plan.len(0.016)),
            plan.len(EXHAUST_LEN),
            10,
            c.dark.clone(),
        ),
        plan.at(x, y, z),
        quat_xyzw(quat_x(EXHAUST_RAKE_DEG.to_radians())),
    ));
    // The transmission over it, the mast rising out of its middle into the
    // rotor head - the prototype stood it on the box's top face, touching
    // in a plane, and it came away whole with the rotor
    // (`touch::assert_one_machine`).
    kids.push(prim(
        cylinder(
            plan.len(GEARBOX_R),
            plan.len(GEARBOX_H),
            16,
            c.metal.clone(),
        ),
        plan.at(0.0, GEARBOX_Y, ENGINE_Z),
        id_quat(),
    ));
    let foot = GEARBOX_Y;
    kids.push(prim(
        cylinder(
            dim(plan.len(0.021)),
            plan.len(MAST_TOP - foot),
            12,
            c.metal.clone(),
        ),
        plan.at(0.0, (MAST_TOP + foot) * 0.5, ENGINE_Z),
        id_quat(),
    ));
}

/// The stack's mouth, in the prototype frame: its lower end, half the
/// stack's length along its raked axis from its centre - where a burning
/// aura leaves her (`Trainer::fx_mount`).
pub(super) fn exhaust_mouth() -> (f32, f32, f32) {
    let rake = EXHAUST_RAKE_DEG.to_radians();
    let half = EXHAUST_LEN * 0.5;
    let (x, y, z) = EXHAUST_AT;
    // A turn of `rake` about +X carries the stack's +Y to (cos, sin) in
    // (y, z): down and aft for her -150 degrees.
    (x, y + half * rake.cos(), z + half * rake.sin())
}

/// The saddle tanks: a capsule each side, high beside the mast. Their straps
/// and the cradles they stand on are drawn ([`works`]).
pub(super) fn tanks(kids: &mut Vec<Generator>, plan: &PodPlan, c: &TrainerColours) {
    let mid = (TANK_Z0 + TANK_Z1) * 0.5;
    for side in [-1.0f32, 1.0] {
        let x = side * TANK_X;
        let pts = [
            (TANK_Z0, 0.035),
            (TANK_Z0 - 0.04, TANK_R),
            (mid, TANK_R),
            (TANK_Z1 + 0.04, TANK_R),
            (TANK_Z1, 0.035),
        ]
        .map(|(z, r)| (plan.at(x, TANK_Y, z), plan.len(r)));
        kids.push(prim(
            sweep(&pts, 16, 3, c.body.clone()),
            [0.0; 3],
            id_quat(),
        ));
    }
}

/// The lid of her battery.
const GAUGE: Coat = Coat::new([0.55, 0.10, 0.07], 0.6);

/// Where the badge of her mood hangs: on the outer face of each tank.
const BADGE: f32 = 0.066;

/// What an engine in the open shows: the fins of its cylinders, their covers
/// and leads, the cooling fan before it, a filter, an oil tank and a battery
/// on trays between the frame's tubes, and hoses; and on her tanks the
/// fillers, a gauge and her figure.
pub(super) fn works(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let ahead = Quat::from_rotation_x(FRAC_PI_2);
    let engine = f.v(0.0, ENGINE_Y, ENGINE_Z);
    let p = |x: f32, y: f32, z: f32| engine + Vec3::new(x, y, z) * plan.len(1.0);
    let bank = fins(f.p.metal, plan.len(0.030), plan.len(0.170), 5);
    let mid = (TANK_Z0 + TANK_Z1) * 0.5;
    for side in [1.0f32, -1.0] {
        // The tank's straps, in the scheme's second hue, and its cradle.
        for z in [TANK_Z0 - 0.09, TANK_Z1 + 0.09] {
            w.drum(
                f.p.second,
                [plan.len(TANK_R * 1.13), plan.len(0.016)],
                plan.at(side * TANK_X, TANK_Y, z),
                along(Vec3::Z),
                0.0,
            );
        }
        w.rod(
            f.p.metal,
            plan.at(side * TANK_X, TANK_Y - TANK_R + 0.004, mid),
            plan.at(side * 0.10, 0.40, mid),
            dim(plan.len(0.009)),
            0.0,
        );
        // Its bank of cylinder heads, turned along the engine, in fins.
        w.drum(
            f.p.metal,
            [plan.len(0.030), plan.len(0.18)],
            p(side * 0.11, 0.0, 0.0).to_array(),
            along(Vec3::Z),
            0.0,
        );
        w.put(&bank, p(side * 0.11, 0.0, 0.0), ahead).block(
            f.p.accent,
            [plan.len(0.018), plan.len(0.044), plan.len(0.150)],
            p(side * 0.148, 0.0, 0.0).to_array(),
        );
        // Three leads to a side, up to the magneto.
        for z in [-0.05f32, 0.0, 0.05] {
            w.rod(
                GAUGE,
                p(side * 0.112, 0.036, z).to_array(),
                p(side * 0.070, 0.110, z * 0.4).to_array(),
                0.004 * k,
                0.0,
            );
        }
        w.drum(
            f.p.dark,
            [plan.len(0.022), plan.len(0.036)],
            p(side * 0.066, 0.108, 0.0).to_array(),
            UPRIGHT,
            0.2,
        );
        // A sump bolt-row's worth of flange round the block.
        w.drum(
            f.p.metal,
            [plan.len(0.101), plan.len(0.010)],
            p(0.0, side * 0.070, 0.0).to_array(),
            UPRIGHT,
            0.0,
        );
    }
    // The fan on its shaft, ahead of the block and behind the bulkhead.
    w.rod(
        f.p.metal,
        p(0.0, 0.010, 0.080).to_array(),
        p(0.0, 0.010, 0.160).to_array(),
        0.014 * k,
        0.0,
    )
    .put(
        &fan([f.p.metal, f.p.second], plan.len(0.092), 8),
        p(0.0, 0.010, 0.150),
        ahead,
    );
    // The air filter behind it, on its pipe.
    w.rod(
        f.p.dark,
        p(0.0, 0.040, -0.080).to_array(),
        p(0.0, 0.075, -0.150).to_array(),
        0.018 * k,
        0.0,
    )
    .drum(
        f.p.second,
        [plan.len(0.044), plan.len(0.060)],
        p(0.0, 0.082, -0.160).to_array(),
        UPRIGHT,
        0.0,
    )
    .drum(
        f.p.metal,
        [plan.len(0.047), plan.len(0.012)],
        p(0.0, 0.116, -0.160).to_array(),
        UPRIGHT,
        0.3,
    );
    // The tray over the frame's lower tubes, the oil and the battery on it.
    let (_, fr, _) = plan.pod_at(BULKHEAD_Z);
    let floor = plan.sill(BULKHEAD_Z) + 0.03;
    let root = frame_at(0.0);
    let tube = |z: f32| {
        let t = (z - root.z) / (BULKHEAD_Z - 0.02 - root.z);
        (
            root.lower_x + (fr * 0.75 - root.lower_x) * t,
            root.lower_y + (floor - root.lower_y) * t,
        )
    };
    let z = 0.440;
    let (x, y) = tube(z);
    w.block(
        f.p.metal,
        [plan.len(2.0 * x + 0.030), 0.010 * k, plan.len(0.110)],
        plan.at(0.0, y + 0.012, z),
    )
    .drum(
        f.p.metal,
        [plan.len(0.044), plan.len(0.110)],
        plan.at(0.060, y + 0.068, z),
        UPRIGHT,
        0.10,
    )
    .drum(
        stock::BRASS,
        [plan.len(0.016), plan.len(0.018)],
        plan.at(0.060, y + 0.130, z),
        UPRIGHT,
        0.0,
    )
    .block(
        f.p.dark,
        [plan.len(0.080), plan.len(0.066), plan.len(0.086)],
        plan.at(-0.055, y + 0.047, z),
    )
    .block(
        GAUGE,
        [plan.len(0.084), plan.len(0.014), plan.len(0.090)],
        plan.at(-0.055, y + 0.082, z),
    );
    // Hoses from the oil up to the engine and from the tanks down to it.
    w.line(
        f.p.dark,
        &[
            f.v(0.060, y + 0.080, z + 0.040),
            f.v(0.085, y + 0.050, z + 0.090),
            f.v(0.060, ENGINE_Y - 0.030, ENGINE_Z - 0.070),
        ],
        0.008 * k,
    );
    for side in [1.0f32, -1.0] {
        let x = side * TANK_X;
        w.line(
            f.p.dark,
            &[
                f.v(x, TANK_Y - TANK_R + 0.006, TANK_Z1 + 0.120),
                f.v(side * 0.150, 0.500, TANK_Z1 + 0.140),
                f.v(side * 0.050, 0.480, ENGINE_Z - 0.020),
            ],
            0.007 * k,
        )
        .drum(
            f.p.metal,
            [plan.len(0.026), plan.len(0.026)],
            plan.at(x, TANK_Y + TANK_R + 0.002, TANK_Z0 - 0.150),
            UPRIGHT,
            0.0,
        )
        .drum(
            stock::BRASS,
            [plan.len(0.019), plan.len(0.022)],
            plan.at(x, TANK_Y + TANK_R + 0.016, TANK_Z0 - 0.150),
            UPRIGHT,
            0.2,
        );
        f.badge(
            w,
            f.v(
                x + side * (TANK_R + 0.001),
                TANK_Y,
                (TANK_Z0 + TANK_Z1) / 2.0,
            ),
            Vec3::X * side,
            BADGE * k,
        );
    }
    // The stack's clamp and its mouth.
    let rake = Quat::from_rotation_x(EXHAUST_RAKE_DEG.to_radians());
    let (x, y, z) = EXHAUST_AT;
    let down = rake * Vec3::Y;
    let mid = f.v(x, y, z);
    let end = mid + down * plan.len(EXHAUST_LEN / 2.0);
    w.drum(
        f.p.metal,
        [plan.len(0.021), 0.014 * k],
        (end - down * 0.010 * k).to_array(),
        fp4(rake),
        0.0,
    )
    .drum(
        stock::SHADE,
        [plan.len(0.012), 0.010 * k],
        (end - down * 0.002 * k).to_array(),
        fp4(rake),
        0.0,
    )
    .drum(
        f.p.metal,
        [plan.len(0.022), 0.016 * k],
        (mid - down * 0.020 * k).to_array(),
        along(down),
        0.0,
    );
}
