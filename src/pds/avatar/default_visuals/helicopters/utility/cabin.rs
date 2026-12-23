//! What one sees through her panes: a floor, two seats before a hooded
//! panel, a stick each, a bench behind them and a lamp in the roof.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{bench, headset, panel, pedals, seat, stick};
use super::super::super::craftwork::{UPRIGHT, Work};
use super::Fit;
use super::pod::BULKHEAD;

/// The stations of her seats, her panel and her bench (prototype frame).
const SEATS: f32 = 0.47;
const PANEL: f32 = 0.90;
const BENCH: f32 = 0.075;

/// Half the way from one front seat to the other, at girth 1.
const APART: f32 = 0.088;

/// How far the seats are let into the floor (m).
const BEDDED: f32 = 0.004;

/// The cabin floor's height (prototype frame).
fn floor(f: &Fit) -> f32 {
    let (y, _, h) = f.plan.pod_at(0.40);
    y - 0.62 * h
}

/// A place on the floor.
fn on_floor(f: &Fit, x: f32, z: f32) -> Vec3 {
    f.v(x * f.plan.girth(), floor(f), z) - Vec3::Y * BEDDED
}

/// The seat of the front seat on `side`, and the bench's at `x` across.
pub(super) fn front_seat(f: &Fit, side: f32) -> Vec3 {
    on_floor(f, side * APART, SEATS) + Vec3::Y * 0.105 * f.room
}
pub(super) fn back_seat(f: &Fit, x: f32) -> Vec3 {
    on_floor(f, x, BENCH + 0.010) + Vec3::Y * 0.111 * f.room
}

pub(super) fn cabin(w: &mut Work, f: &Fit) {
    let (plan, room) = (f.plan, f.room);
    let c = &f.p.cabin;
    f.boards(
        w,
        &[BULKHEAD - 0.01, 0.30, 0.56, 0.74, 0.88, 0.98],
        floor(f),
    );
    let chair = seat(c).scaled(1.2 * room);
    for side in [1.0f32, -1.0] {
        w.put(&chair, on_floor(f, side * APART, SEATS), Quat::IDENTITY)
            .put(
                &stick(c, 0.170 * room),
                on_floor(f, side * APART, SEATS + 0.175),
                Quat::from_rotation_y(0.0),
            )
            .put(
                &pedals(c).scaled(room),
                on_floor(f, side * APART, PANEL - 0.05),
                Quat::IDENTITY,
            );
    }
    // The lever between the seats, and the panel ahead of them.
    let lever = on_floor(f, 0.0, SEATS - 0.04);
    w.rod(
        c.metal,
        lever.to_array(),
        (lever + Vec3::new(0.0, 0.085, 0.120) * room).to_array(),
        0.007 * room,
        0.0,
    )
    .rod(
        c.dark,
        (lever + Vec3::new(0.0, 0.070, 0.099) * room).to_array(),
        (lever + Vec3::new(0.0, 0.092, 0.130) * room).to_array(),
        0.012 * room,
        0.0,
    )
    .put(
        &panel(c, 0.30, 0.225).scaled(room),
        on_floor(f, 0.0, PANEL),
        Quat::IDENTITY,
    )
    .put(
        &bench(c, 0.40).scaled(1.2 * room),
        on_floor(f, 0.0, BENCH),
        Quat::IDENTITY,
    );
    // A lamp in the roof over the bench, its lens no bigger than a lantern's.
    let roof = f.v(0.0, plan.crown(0.20), 0.20) - Vec3::Y * 0.022 * f.k;
    w.drum(c.metal, [0.024 * f.k, 0.014], roof.to_array(), UPRIGHT, 0.0)
        .drum(
            c.dial,
            [0.017 * f.k, 0.012],
            (roof - Vec3::Y * 0.009).to_array(),
            UPRIGHT,
            0.0,
        );
    // A headset over the back of the starboard seat.
    w.put(
        &headset(c).scaled(room),
        on_floor(f, -APART, SEATS) + Vec3::new(0.0, 0.406, -0.142) * room,
        Quat::from_rotation_y(FRAC_PI_2 * 0.1),
    );
}
