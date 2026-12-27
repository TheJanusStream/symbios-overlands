//! What one sees through her panes and over her ramp: two seats before a wide
//! panel, her hold's floor from the cockpit to her tail, lamps in its roof,
//! and the ramp let half down on its two chains.

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{headset, panel, seat, stick};
use super::super::super::craftwork::{UPRIGHT, Work, along, stock};
use super::cabin::{RAMP_Z, SLICE, cabin_flank, cabin_roof};
use super::{Fit, cabin_section};

/// The stations of her seats and her panel, and half the way from one seat
/// to the other (prototype frame).
const SEATS: f32 = 1.080;
const PANEL: f32 = 1.330;
const APART: f32 = 0.092;

/// How far what stands on a floor is let into it (m).
const BEDDED: f32 = 0.004;

/// The ramp: its length and how far it is let down (degrees).
const RAMP_LEN: f32 = 0.450;
const RAMP_DOWN_DEG: f32 = 7.0;

/// Her one floor's height (prototype frame).
fn floor(f: &Fit) -> f32 {
    let (cy, _, h) = cabin_section(f.plan);
    cy - 0.68 * h
}

/// Half the ramp's width (prototype frame, at her girth).
fn ramp_half(f: &Fit) -> f32 {
    cabin_flank(f.plan, floor(f), RAMP_Z) - 0.020
}

fn on_floor(f: &Fit, x: f32, z: f32) -> Vec3 {
    f.v(0.0, floor(f), z) + Vec3::new(x * f.room, -BEDDED, 0.0)
}

/// A place in her hold: `x` across, as a share of half her floor, at the
/// station `z`.
pub(super) fn in_hold(f: &Fit, x: f32, z: f32) -> Vec3 {
    f.v(x * ramp_half(f), floor(f), z) - Vec3::Y * BEDDED
}

/// How the ramp lies, and a place on it: `x` across as a share of half its
/// width, `out` along it from its hinge as a share of its length.
pub(super) fn ramp_turn() -> Quat {
    Quat::from_rotation_x(-RAMP_DOWN_DEG.to_radians())
}
pub(super) fn on_ramp(f: &Fit, x: f32, out: f32) -> Vec3 {
    let along = Vec3::new(x * ramp_half(f), 0.0, -out * RAMP_LEN) * f.k;
    f.v(0.0, floor(f), RAMP_Z) + ramp_turn() * (along - Vec3::Y * BEDDED)
}

pub(super) fn cabin(w: &mut Work, f: &Fit) {
    let (plan, room) = (f.plan, f.room);
    let c = &f.p.cabin;
    let y = floor(f);
    // The cockpit's floor lies in her nose, the hold's in her cabin.
    f.boards(w, &[0.90, 1.10, 1.25, 1.36, 1.45], y);
    let half = cabin_flank(plan, y, 0.0) - 0.004;
    let (fore, aft) = (f.v(0.0, y, 0.92), f.v(0.0, y, RAMP_Z - 0.01));
    let long = fore.z - aft.z;
    w.block(
        c.dark,
        [plan.len(2.0 * half), 0.012, long],
        [0.0, fore.y - 0.006, aft.z + long / 2.0],
    );
    for x in [-0.5f32, 0.5] {
        w.block(
            c.metal,
            [0.014 * f.k, 0.004, long * 0.96],
            [plan.len(x * half), fore.y + 0.0005, aft.z + long / 2.0],
        );
    }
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
        &panel(c, 0.290, 0.200).scaled(room),
        on_floor(f, 0.0, PANEL),
        Quat::IDENTITY,
    )
    .put(
        &headset(c).scaled(room),
        on_floor(f, APART, SEATS) + Vec3::new(0.0, 0.374, -0.130) * room,
        Quat::IDENTITY,
    );
    // Three lamps down her roof, and a net over the wall behind her cockpit.
    for z in [0.50f32, -0.03, -0.55] {
        let at = f.v(0.0, 0.965 * roof(f), z);
        w.drum(c.metal, [0.030 * f.k, 0.018], at.to_array(), UPRIGHT, 0.0)
            .drum(
                c.dial,
                [0.022 * f.k, 0.012],
                (at - Vec3::Y * 0.011).to_array(),
                UPRIGHT,
                0.0,
            );
    }
    let (wide, high) = (plan.len(2.0 * half) * 0.86, 0.250 * f.k);
    let foot = f.v(0.0, y, SLICE + 0.02);
    for i in 0..5 {
        let t = i as f32 / 4.0;
        w.block(
            stock::HEMP,
            [0.006, high, 0.006],
            (foot + Vec3::new((t - 0.5) * wide, high / 2.0, 0.0)).to_array(),
        )
        .block(
            stock::HEMP,
            [wide, 0.006, 0.006],
            (foot + Vec3::Y * high * (0.10 + 0.88 * t)).to_array(),
        );
    }
}

/// Her roof's height amidships (prototype frame).
fn roof(f: &Fit) -> f32 {
    cabin_roof(f.plan, 0.0, 0.0)
}

/// Her ramp, its ribs, its lip, and the chains that hold it.
pub(super) fn ramp(w: &mut Work, f: &Fit) {
    let k = f.k;
    let half = ramp_half(f) * k;
    let long = RAMP_LEN * k;
    let mut one = Work::new();
    one.block(
        f.p.metal,
        [2.0 * half, 0.016 * k, long],
        [0.0, -0.008 * k, -long / 2.0],
    );
    for i in 0..6 {
        let z = -long * (0.08 + 0.150 * i as f32);
        one.block(f.p.dark, [1.80 * half, 0.006, 0.014 * k], [0.0, 0.001, z]);
    }
    for side in [1.0f32, -1.0] {
        one.block(
            f.p.body,
            [0.014 * k, 0.040 * k, long],
            [side * (half - 0.005 * k), 0.0, -long / 2.0],
        );
    }
    // The lip, in warning stripes, and the hinge.
    for i in 0..6 {
        let x = (i as f32 - 2.5) * half / 3.0;
        one.block(
            [f.p.accent, f.p.dark][i % 2],
            [half / 3.0, 0.024 * k, 0.026 * k],
            [x, -0.008 * k, -long],
        );
    }
    one.drum(
        f.p.dark,
        [0.012 * k, 2.0 * half],
        [0.0, -0.006 * k, 0.0],
        along(Vec3::X),
        0.0,
    );
    w.put(&one, f.v(0.0, floor(f), RAMP_Z), ramp_turn());
    let (cy, _, _) = cabin_section(f.plan);
    for side in [1.0f32, -1.0] {
        let y = cy + 0.045;
        let z = RAMP_Z - 0.130;
        let hook = f.v(side * (cabin_flank(f.plan, y, z) - 0.004), y, z);
        let eye = on_ramp(f, side * 0.97, 0.80) + Vec3::Y * 0.006;
        w.rod(
            stock::BRASS,
            hook.to_array(),
            eye.to_array(),
            0.005 * k,
            0.0,
        );
    }
}
