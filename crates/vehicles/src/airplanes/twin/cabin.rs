//! What one sees through her panes: the cockpit with its two seats and its
//! panel behind a real windscreen, and who is travelling with her behind the
//! lit windows of her cabin.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{panel, seat, shown, steps, stick};
use super::super::super::craftwork::{Work, stock};
use super::Fit;
use super::fuselage::{EAVE, FACE, PILLAR, SILL, WALL, WINDOWS, window_at};

/// The stations of her seats and her panel (prototype frame), and half the
/// way from one seat to the other at girth 1.
const SEATS: f32 = 0.875;
const PANEL: f32 = 1.055;
const APART: f32 = 0.076;

fn on_floor(f: &Fit, x: f32, z: f32) -> Vec3 {
    let (y, _, h) = f.plan.fuse_at(0.98);
    f.v(x * f.plan.girth(), y - 0.45 * h, z) - Vec3::Y * 0.004
}

/// The frames of her panes, and the light in them.
pub(super) fn frames(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let frame = f.p.frame;
    let size = [0.020 * k, 0.012 * k];
    let hoop = |at: f32, to: f32, n: usize| steps([z(at), SILL], [z(at), to], n);
    f.shell
        .lines(w, frame, &hoop(FACE, FRAC_PI_2, 3), size, 0.002);
    f.shell
        .lines(w, frame, &hoop(PILLAR, FRAC_PI_2, 3), size, 0.002);
    f.shell.lines(w, frame, &hoop(WALL, EAVE, 2), size, 0.001);
    let sill = steps([z(WALL), SILL], [z(FACE), SILL], 3);
    f.shell
        .lines(w, frame, &sill, [0.018 * k, 0.014 * k], -0.001);
    let eave = steps([z(WALL), EAVE], [z(PILLAR), EAVE], 2);
    f.shell
        .lines(w, frame, &eave, [0.016 * k, 0.012 * k], -0.001);
    let post = steps([z(PILLAR), FRAC_PI_2], [z(FACE), FRAC_PI_2], 3);
    f.shell.line(w, frame, &post, 1.0, size, 0.002);
    for side in [1.0f32, -1.0] {
        for (from, wide) in [(1.015f32, 0.040f32), (1.070, 0.014)] {
            let run = [[z(from), 1.25], [z(from + 0.075), SILL]];
            f.shell.glint(w, f.p.glint, run, side, wide * k, 2);
        }
        let run = [[z(0.85), EAVE], [z(0.90), SILL]];
        f.shell.glint(w, f.p.glint, run, side, 0.030 * k, 1);
    }
}

/// Her cockpit, drawn level.
pub(super) fn cockpit(w: &mut Work, f: &Fit) {
    let room = f.room;
    let c = &f.p.cabin;
    let (y, _, h) = f.plan.fuse_at(0.98);
    f.boards(
        w,
        c.dark,
        &[WALL - 0.01, 0.92, 1.04, FACE + 0.01],
        y - 0.45 * h,
    );
    for side in [1.0f32, -1.0] {
        w.put(
            &seat(c).scaled(0.90 * room),
            on_floor(f, side * APART, SEATS),
            Quat::IDENTITY,
        )
        .put(
            &stick(c, 0.120 * room),
            on_floor(f, side * APART, SEATS + 0.100),
            Quat::IDENTITY,
        );
    }
    w.put(
        &panel(c, 0.26, 0.205).scaled(room),
        on_floor(f, 0.0, PANEL),
        Quat::IDENTITY,
    );
}

/// Whoever sits in the `i`th window, cut out against its light: a bear, a
/// cat and somebody in a hat.
fn traveller(i: usize) -> Option<Work> {
    let mut w = Work::new();
    let dark = stock::SHADE;
    let round = |r: f32, x: f32, y: f32| -> Vec<[f32; 2]> {
        (0..6)
            .map(|i| {
                let a = TAU * (i as f32 + 0.5) / 6.0;
                [x + r * a.cos(), y + r * a.sin()]
            })
            .collect()
    };
    w.sheet(
        dark,
        &[
            [-0.022, -0.028],
            [0.022, -0.028],
            [0.016, -0.010],
            [-0.016, -0.010],
        ],
        0.0,
    )
    .sheet(dark, &round(0.0145, 0.0, 0.002), 0.0);
    match i {
        0 => {
            w.sheet(dark, &round(0.0065, -0.012, 0.014), 0.0).sheet(
                dark,
                &round(0.0065, 0.012, 0.014),
                0.0,
            );
        }
        2 => {
            for e in [-1.0f32, 1.0] {
                w.sheet(
                    dark,
                    &[[e * 0.013, 0.006], [e * 0.012, 0.024], [e * 0.002, 0.012]],
                    0.0,
                );
            }
        }
        3 => {
            w.block(dark, [0.046, 0.005, 0.004], [0.0, 0.012, 0.0])
                .block(dark, [0.026, 0.018, 0.004], [0.0, 0.020, 0.0]);
        }
        _ => return None,
    }
    Some(w)
}

/// Her cabin's windows (#1625 Q-B): a row of lit panes down each flank, a
/// little over the centreline, each set into the flank where it stands - the
/// fleet's window light - with a frame, curtains, and somebody who looks out.
pub(super) fn windows(w: &mut Work, f: &Fit) {
    let k = f.k;
    let curtain = f.p.accent.clear_of(f.p.cabin.dial, stock::LIME);
    let (_, [deep, high, long]) = window_at(f.plan, 0, 1.0);
    let mut one = Work::new();
    one.block(f.p.cabin.dial, [long, high, deep], [0.0, 0.0, -deep / 2.0]);
    for e in [-1.0f32, 1.0] {
        let side = [0.009 * k, high + 0.014 * k, 0.010];
        let sill = [long, 0.009 * k, 0.011];
        let cloth = [long * 0.17, high * 0.96, 0.006];
        one.block(f.p.frame, side, [e * long / 2.0, 0.0, 0.0005])
            .block(f.p.frame, sill, [0.0, e * high / 2.0, 0.0005])
            .block(curtain, cloth, [e * long * 0.37, 0.0, 0.0005]);
    }
    for i in 0..WINDOWS {
        for side in [1.0f32, -1.0] {
            let (at, _) = window_at(f.plan, i, side);
            let out = Vec3::X * side;
            let face = Vec3::from(at) + out * deep / 2.0;
            w.put(&one, face, shown(out));
            if let Some(who) = traveller(i) {
                w.put(&who.scaled(k), face + out * 0.002, shown(out));
            }
        }
    }
}
