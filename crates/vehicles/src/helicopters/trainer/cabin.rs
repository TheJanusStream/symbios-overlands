//! What one sees through her bubble: a floor, two seats side by side, a stick
//! each and the narrow panel between their knees.

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::Work;
use super::super::super::craftwork::air_loads::{headset, panel, pedals, seat, stick};
use super::Fit;
use super::bubble::BULKHEAD_Z;

/// The stations of her seats and her panel (prototype frame).
const SEATS: f32 = 1.115;
const PANEL: f32 = 1.40;

/// Half the way from one seat to the other, at the nominal girth.
const APART: f32 = 0.094;

/// How far what stands on the floor is let into it (m).
const BEDDED: f32 = 0.004;

/// The cabin floor's height (prototype frame): under the sill of her tub.
fn floor(f: &Fit) -> f32 {
    let (y, _, h) = f.plan.pod_at(1.25);
    y - 0.80 * h
}

/// A place on the floor.
fn on_floor(f: &Fit, x: f32, z: f32) -> Vec3 {
    let at = f.v(0.0, floor(f), z);
    at + Vec3::new(x * f.room, -BEDDED, 0.0)
}

/// Where one sits on the seat on `side`.
pub(super) fn on_seat(f: &Fit, side: f32) -> Vec3 {
    on_floor(f, side * APART, SEATS) + Vec3::Y * 0.105 * f.room
}

pub(super) fn cabin(w: &mut Work, f: &Fit) {
    let room = f.room;
    let c = &f.p.cabin;
    f.boards(
        w,
        &[BULKHEAD_Z - 0.01, 1.02, 1.12, 1.30, 1.36, 1.42, 1.47],
        floor(f),
    );
    let chair = seat(c).scaled(1.18 * room);
    for side in [1.0f32, -1.0] {
        w.put(&chair, on_floor(f, side * APART, SEATS), Quat::IDENTITY)
            .put(
                &stick(c, 0.170 * room),
                on_floor(f, side * APART, SEATS + 0.155),
                Quat::IDENTITY,
            )
            .put(
                &pedals(c).scaled(room),
                on_floor(f, side * APART * 0.78, PANEL - 0.05),
                Quat::IDENTITY,
            );
    }
    w.put(
        &panel(c, 0.17, 0.235).scaled(room),
        on_floor(f, 0.0, PANEL),
        Quat::IDENTITY,
    )
    .put(
        &headset(c).scaled(1.1 * room),
        on_floor(f, -APART, SEATS) + Vec3::new(0.0, 0.402, -0.140) * room,
        Quat::IDENTITY,
    );
}
