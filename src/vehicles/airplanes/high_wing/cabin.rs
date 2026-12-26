//! What one sees through her panes: the frames round them and the light in
//! them, a floor, two seats before a hooded panel, a stick, and a lamp in
//! the roof.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{panel, seat, steps, stick};
use super::super::super::craftwork::{UPRIGHT, Work};
use super::super::trim;
use super::Fit;
use super::fuselage::{BULKHEAD, EAVE, FACE, PILLAR, POST, SILL};

/// The stations of her seats and her panel (prototype frame), and half the
/// way from one seat to the other at girth 1.
const SEATS: f32 = 0.46;
const PANEL: f32 = 0.86;
const APART: f32 = 0.086;

/// How far the seats are let into the floor (m).
const BEDDED: f32 = 0.004;

/// A place on the cabin's floor.
fn on_floor(f: &Fit, x: f32, z: f32) -> Vec3 {
    let (y, _, h) = f.plan.fuse_at(0.40);
    f.v(x * f.plan.girth(), y - 0.60 * h, z) - Vec3::Y * BEDDED
}

/// The frames of her panes, and the light in them.
pub(super) fn frames(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let frame = f.p.frame;
    let size = [0.022 * k, 0.012 * k];
    let hoop = |at: f32, to: f32, n: usize| steps([z(at), SILL], [z(at), to], n);
    // The windscreen's hoop at its foot and at the wing, the doors' posts.
    f.shell
        .lines(w, frame, &hoop(FACE, FRAC_PI_2, 4), size, 0.002);
    f.shell
        .lines(w, frame, &hoop(PILLAR, FRAC_PI_2, 4), size, 0.002);
    for (at, off) in [(POST, 0.002), (BULKHEAD, 0.001)] {
        let post = (z(at), [SILL, EAVE], 2);
        trim::hoop(w, f.shell, frame, post, size, off);
    }
    let sill = steps([z(BULKHEAD), SILL], [z(FACE), SILL], 5);
    f.shell
        .lines(w, frame, &sill, [0.020 * k, 0.014 * k], -0.001);
    let post = steps([z(PILLAR), FRAC_PI_2], [z(FACE), FRAC_PI_2], 4);
    f.shell.line(w, frame, &post, 1.0, size, 0.002);
    // Light in the panes, slanting one way, broad and narrow.
    for side in [1.0f32, -1.0] {
        for (from, wide) in [(0.85f32, 0.050f32), (0.92, 0.018)] {
            let run = [[z(from), 1.20], [z(from + 0.10), SILL]];
            f.shell.glint(w, f.p.glint, run, side, wide * k, 2);
        }
        for (from, wide) in [(0.54f32, 0.036f32), (0.20, 0.036), (0.27, 0.014)] {
            let run = [[z(from), EAVE], [z(from + 0.10), SILL]];
            f.shell.glint(w, f.p.glint, run, side, wide * k, 1);
        }
    }
}

/// What is in her, drawn level.
pub(super) fn cabin(w: &mut Work, f: &Fit) {
    let (plan, room) = (f.plan, f.room);
    let c = &f.p.cabin;
    let (y, _, h) = plan.fuse_at(0.40);
    f.boards(
        w,
        c.dark,
        &[BULKHEAD - 0.01, 0.34, 0.58, 0.80, 0.96],
        y - 0.60 * h,
    );
    let chair = seat(c).scaled(1.2 * room);
    for side in [1.0f32, -1.0] {
        w.put(&chair, on_floor(f, side * APART, SEATS), Quat::IDENTITY);
    }
    w.put(
        &stick(c, 0.170 * room),
        on_floor(f, APART, SEATS + 0.170),
        Quat::IDENTITY,
    )
    .put(
        &panel(c, 0.30, 0.240).scaled(1.15 * room),
        on_floor(f, 0.0, PANEL),
        Quat::IDENTITY,
    );
    // A lamp in the roof, its lens no bigger than a lantern's.
    let roof = f.v(0.0, plan.crown(0.30), 0.30) - Vec3::Y * 0.012 * f.k;
    w.drum(c.metal, [0.024 * f.k, 0.014], roof.to_array(), UPRIGHT, 0.0)
        .drum(
            c.dial,
            [0.017 * f.k, 0.012],
            (roof - Vec3::Y * 0.009).to_array(),
            UPRIGHT,
            0.0,
        );
}
