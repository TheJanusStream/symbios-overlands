//! The running gear: the axles on their springs, the track rod and the torque
//! tube.
//!
//! Without these the wheels stand BESIDE the machine with nothing joining them
//! to it. It could not be caught by eye, because the chase camera looks down
//! and nothing under a car is ever in frame at play distance - see
//! `common::touch`, the test-only helper that catches it by arithmetic. For
//! the same reason all of it is drawn, in one dark coat.

use bevy::math::Vec3;

use super::super::super::craftwork::machine_loads::wire;
use super::super::super::craftwork::{Work, along, stock};
use super::Fit;

/// Axle tube radius, as a fraction of the length.
const AXLE_R: f32 = 0.0125;

/// How far under the body's own sill the LIVE rear axle dips at the
/// centreline, as a fraction of the length: a live axle hangs below the frame,
/// and at hub height the elliptical body has already closed in to a third of
/// its beam, so a straight beam is swallowed by the coachwork it passes under.
const AXLE_DROP: f32 = 0.011;

/// How far the dropped FRONT beam dips under the sill, as a fraction of its
/// own mid radius (#1367 defect 2): half its own radius is an overlap the beam
/// carries by construction, at every size, and the dip still shows.
const BEAM_DIP_OF_RADIUS: f32 = 0.5;

/// The axles, their springs, the track rod and the torque tube.
pub(super) fn build(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let l = plan.length;
    let (r, iron) = (l * AXLE_R, stock::IRON);
    let half_track = plan.track * 0.5;
    let axle_y = plan.axle_y();
    let stations = plan.axle_stations();
    let (front, rear) = (stations[0], stations[stations.len() - 1]);
    let v = Vec3::new;

    // A dropped front beam, hub to hub.
    let dip = r * 0.92 * BEAM_DIP_OF_RADIUS;
    let fy = plan.sill_at(front) - dip;
    let beam = [-1.0f32, -0.62, 0.62, 1.0].map(|x| {
        let y = if x.abs() < 1.0 { fy } else { axle_y };
        v(x * half_track, y, front)
    });
    w.line(iron, &beam, r);
    // A live rear axle, with a banjo housing over the differential - the one
    // lump of machinery under a car that reads at 109 px/m.
    let ry = plan.sill_at(rear) - AXLE_DROP * l;
    let live = [-1.0f32, -0.50, 0.50, 1.0].map(|x| {
        let y = if x.abs() < 1.0 { ry } else { axle_y };
        v(x * half_track, y, rear)
    });
    w.line(iron, &live, r);
    w.drum(
        iron,
        [r * 2.6, r * 3.4],
        [0.0, ry, rear],
        along(Vec3::X),
        0.0,
    )
    .drum(
        iron,
        [r * 1.7, r * 7.0],
        [0.0, ry, rear],
        along(Vec3::X),
        0.0,
    );
    // Track rod ahead of the front beam, with an arm back to either hub.
    let rod_y = axle_y - r * 0.7;
    let ends = [-1.0f32, 1.0].map(|x| v(x * half_track * 0.90, rod_y, front + l * 0.045));
    w.line(iron, &ends, r * 0.42);
    for (end, side) in ends.into_iter().zip([-1.0f32, 1.0]) {
        w.line(
            iron,
            &[end, v(side * half_track * 0.95, axle_y, front)],
            r * 0.5,
        );
    }
    // Torque tube forward off the banjo into the body.
    let mid = rear * 0.45;
    let into = v(0.0, plan.sill_at(mid) + r * 0.4, mid);
    w.rod(iron, [0.0, ry, rear + r], into.to_array(), r * 1.30, 0.35);
    // A leaf spring a corner, shackled to the sill: half an ellipse over the
    // front axle, and only the forward half of one under the rear, for abaft
    // it the tail has gone up out of a shackle's reach.
    for (z, at, over) in [(front, fy, 1.0f32), (rear, ry, -1.0)] {
        let ends: &[f32] = if over > 0.0 { &[-1.0, 1.0] } else { &[1.0] };
        for side in [-1.0f32, 1.0] {
            let x = side * (half_track * 0.44).min(plan.half_width_at(z) * 0.72);
            let seat = v(x, at + over * r * 0.95, z);
            for (i, share) in [1.0f32, 0.72, 0.46].into_iter().enumerate() {
                let reach = 0.100 * l * share;
                let drop = over * (0.011 * l * share + 0.008 * k * i as f32);
                for &e in ends {
                    let end = v(x, seat.y + drop, z + e * reach);
                    let from = seat + Vec3::Y * over * 0.008 * k * i as f32;
                    w.strip(iron, [from, end], [0.026 * k, 0.008 * k], Vec3::Y);
                }
            }
            for &e in ends {
                let end = v(x, seat.y + over * 0.011 * l, z + e * 0.100 * l);
                let up = f.under(x, z + e * 0.100 * l) + Vec3::Y * 0.035 * k;
                wire(w, iron, &[end, up], 0.009 * k);
            }
        }
    }
}
