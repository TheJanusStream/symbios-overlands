//! The buggy's cockpit: the small seat pod inside the frame, the two
//! high-back buckets standing in it, whose backs are the first thing in the
//! cockpit from the chase camera, and the dash with its wheel and clocks.

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::land_loads::RED;
use super::super::super::craftwork::{UPRIGHT, Work, along, fp4, stock};
use super::{Fit, NEAR, SECTION, sweep};

/// The pod's half-width inside the frame's.
const POD_W: f32 = 0.94;
/// How deep the pod is bored: a real tub, the seats standing in its floor.
const POD_HOLLOW: f32 = 0.80;

/// How far a bucket leans back.
const LEAN: f32 = 0.22;

/// The roadster's tub idiom: one bored LOWER half-pipe on the plan's own
/// stations, its cut rim on the datum, from the main hoop to the dash - its
/// ends rounded in a short station from each end, so the bore closes.
pub(super) fn pod(fit: &Fit) -> Generator {
    let f = fit.f;
    let l = f.l;
    let (aft, fwd) = (f.main_z + 0.004 * l, f.dash_z - 0.004 * l);
    let run = f.plan.run(aft, fwd);
    let last = run.len() - 1;
    let mut points: Vec<([f32; 3], f32)> = run
        .iter()
        .enumerate()
        .map(|(i, &(p, r))| {
            let end = if i == 0 || i == last { 0.45 } else { 1.0 };
            (p, r * (POD_W * end))
        })
        .collect();
    let near_aft = aft + 0.035 * l;
    points.insert(1, ([0.0, 0.0, near_aft], f.plan.hw(near_aft) * POD_W));
    let near_fwd = fwd - 0.035 * l;
    points.insert(
        points.len() - 1,
        ([0.0, 0.0, near_fwd], f.plan.hw(near_fwd) * POD_W),
    );
    sweep(
        &points,
        12,
        [1.0, SECTION / POD_W, 1.0],
        [0.5, 1.0],
        POD_HOLLOW,
        fit.c.pod.clone(),
    )
}

/// Where the seat of the side `s` has its cushion's top, at its back.
pub(super) fn seat_at(fit: &Fit, s: f32) -> Vec3 {
    let f = fit.f;
    Vec3::new(
        s * f.plan.hw(f.main_z) * 0.47,
        -f.depth * POD_HOLLOW * 0.96 + 0.034 * f.l,
        f.main_z + 0.052 * f.l,
    )
}

/// A bucket: a shell, a cushion and a back with bolsters, a head rest and a
/// harness, drawn round the top of its cushion.
fn bucket(fit: &Fit, taped: bool) -> Work {
    let (l, p) = (fit.f.l, fit.p);
    let wide = fit.f.plan.hw(fit.f.main_z) * 0.80;
    let mut w = Work::new();
    // The cushion stands in the pod, down to its floor.
    w.block(
        p.seat,
        [wide * 0.92, 0.036 * l, 0.115 * l],
        [0.0, -0.018 * l, 0.045 * l],
    );
    let mut back = Work::new();
    let h = 0.190 * l;
    back.block(p.pod, [wide, h, 0.010 * l], [0.0, h * 0.44, -0.012 * l])
        .block(
            p.seat,
            [wide * 0.62, h * 0.86, 0.020 * l],
            [0.0, h * 0.44, 0.0],
        )
        .stump(
            p.seat,
            [wide * 0.54, 0.044 * l, 0.022 * l],
            [0.0, h * 0.98, -0.002 * l],
            UPRIGHT,
            0.2,
        )
        // The stripe down the shell, which is what the camera has.
        .block(
            p.accent,
            [wide * 0.20, h * 0.97, 0.012 * l],
            [0.0, h * 0.44, -0.0125 * l],
        );
    for s in [-1.0f32, 1.0] {
        back.block_turned(
            p.seat,
            [wide * 0.20, h * 0.78, 0.034 * l],
            [s * wide * 0.41, h * 0.40, 0.006 * l],
            fp4(Quat::from_rotation_y(-s * 0.35)),
        )
        .block(
            RED,
            [wide * 0.12, h * 0.80, 0.004 * l],
            [s * wide * 0.17, h * 0.46, 0.0115 * l],
        );
    }
    back.block(
        p.bright,
        [wide * 0.16, 0.014 * l, 0.007 * l],
        [0.0, h * 0.10, 0.012 * l],
    );
    if taped {
        // Silver tape, twice round and once askew.
        for (y, turn) in [(0.62f32, 0.06f32), (0.70, -0.16)] {
            back.block_turned(
                p.tape,
                [wide * 1.03, 0.017 * l, 0.028 * l],
                [0.0, h * y, -0.006 * l],
                fp4(Quat::from_rotation_z(turn)),
            );
        }
    }
    w.put(&back, Vec3::ZERO, Quat::from_rotation_x(-LEAN));
    w
}

/// The two buckets, the dash across the front hoop and the steering wheel. A
/// battered buggy's near seat is taped across its back - wear where the
/// camera looks.
pub(super) fn build(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let l = f.l;
    let taped = fit.wear == WearTier::Battered;
    let seat = bucket(fit, false);
    for s in [-1.0f32, 1.0] {
        if taped && s == NEAR {
            w.put(&bucket(fit, true), seat_at(fit, s), Quat::IDENTITY);
        } else {
            w.put(&seat, seat_at(fit, s), Quat::IDENTITY);
        }
    }
    // The dash, from rail to rail behind the front hoop, and three clocks.
    let hw = f.plan.hw(f.dash_z);
    let (y, z) = (f.plan.shoulder(f.dash_z) * 0.72, f.dash_z - 0.014 * l);
    w.block(p.frame, [hw * 1.98, 0.056 * l, 0.012 * l], [0.0, y, z]);
    let back = along(Vec3::NEG_Z);
    for (x, r) in [(0.20f32, 0.013f32), (0.47, 0.020), (0.74, 0.013)] {
        w.drum(
            p.bright,
            [r * l * 1.2, 0.010 * l],
            [x * hw, y, z - 0.008 * l],
            back,
            0.0,
        )
        .drum(
            stock::LIME,
            [r * l, 0.012 * l],
            [x * hw, y, z - 0.009 * l],
            back,
            0.0,
        )
        .block_turned(
            RED,
            [0.004 * l, r * l * 0.9, 0.013 * l],
            [x * hw + r * l * 0.25, y + r * l * 0.2, z - 0.0095 * l],
            fp4(Quat::from_rotation_z(-0.8)),
        );
    }
    // The wheel, a deep dish on its column.
    let at = seat_at(fit, NEAR) + Vec3::new(0.0, 0.098 * l, 0.150 * l);
    let tilt = Quat::from_rotation_x(0.42);
    let mut rim = Work::new();
    let r = 0.044 * l;
    rim.annulus(p.lug, [r, 0.010 * l, 0.012 * l], 12, 0.0).coin(
        p.accent,
        [0.012 * l, 0.012 * l],
        [0.0; 3],
    );
    let mut spoke = Work::new();
    spoke.bar(p.bright, [0.0; 3], [0.0, r, 0.0], 0.007 * l);
    rim.dialled(&spoke, 3);
    w.put(&rim, at, tilt)
        .rod(p.lug, at.to_array(), [at.x, y, z], 0.006 * l, 0.0);
}
