//! What one sees through her canopy: a floor from her nose to the bulkhead,
//! two seats before a wide low panel, a side stick each, and behind them the
//! room she carries things in, with a net over its after wall.

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::Work;
use super::super::super::craftwork::air_loads::{headset, panel, seat, stick};
use super::super::super::craftwork::stock;
use super::Fit;
use super::fuselage::BULKHEAD;

/// The stations of her seats and her panel, half the way from one seat to
/// the other, and the middle of her hold (prototype frame).
const SEATS: f32 = 1.010;
const PANEL: f32 = 1.270;
const APART: f32 = 0.094;
const HOLD: f32 = 0.625;

/// How far what stands on the floor is let into it (m).
const BEDDED: f32 = 0.004;

/// The cabin floor's height (prototype frame).
fn floor(f: &Fit) -> f32 {
    let (y, _, h) = f.plan.pod_at(0.80);
    y - 0.50 * h
}

fn on_floor(f: &Fit, x: f32, z: f32) -> Vec3 {
    f.v(0.0, floor(f), z) + Vec3::new(x * f.room, -BEDDED, 0.0)
}

/// A place in her hold, `x` across and `z` fore of its middle.
pub(super) fn hold(f: &Fit, x: f32, z: f32) -> Vec3 {
    on_floor(f, x, HOLD + z)
}

/// Where one sits on the seat on `side`.
pub(super) fn on_seat(f: &Fit, side: f32) -> Vec3 {
    on_floor(f, side * APART, SEATS) + Vec3::Y * 0.098 * f.room
}

pub(super) fn cabin(w: &mut Work, f: &Fit) {
    let room = f.room;
    let c = &f.p.cabin;
    f.boards(
        w,
        &[BULKHEAD - 0.01, 0.55, 0.80, 1.00, 1.15, 1.25, 1.33],
        floor(f),
    );
    for side in [1.0f32, -1.0] {
        w.put(
            &seat(c).scaled(1.10 * room),
            on_floor(f, side * APART, SEATS),
            Quat::IDENTITY,
        )
        .put(
            &stick(c, 0.150 * room),
            on_floor(f, side * APART, SEATS + 0.140),
            Quat::IDENTITY,
        );
    }
    w.put(
        &panel(c, 0.300, 0.190).scaled(room),
        on_floor(f, 0.0, PANEL),
        Quat::IDENTITY,
    )
    .put(
        &headset(c).scaled(room),
        on_floor(f, -APART, SEATS) + Vec3::new(0.0, 0.374, -0.130) * room,
        Quat::IDENTITY,
    );
    // The net over the bulkhead, on its two rails.
    let back = f.v(0.0, floor(f), BULKHEAD) + Vec3::Z * 0.006;
    let (half, high) = (0.160 * room, 0.250 * room);
    for i in 0..5 {
        let t = i as f32 / 4.0;
        w.block(
            stock::HEMP,
            [0.006, high, 0.006],
            (back + Vec3::new((t * 2.0 - 1.0) * half, high / 2.0, 0.0)).to_array(),
        )
        .block(
            stock::HEMP,
            [2.0 * half, 0.006, 0.006],
            (back + Vec3::Y * high * (0.12 + 0.86 * t)).to_array(),
        );
    }
}
