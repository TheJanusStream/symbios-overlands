//! What her prims carry: the band her windows are in and their rims, the
//! frames of her windscreen, the seams of her skin, the jaw round her ramp,
//! the shaft down her roof, the mouths and louvres of her engines, the grips
//! of her rotors and what her sponsons and her wheels are fitted with.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::air_loads::{
    blade_paint, handle, hatch, louvres, rotor_head, sheet_through, shown, steps, swash_plate,
};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, device, stock};
use super::super::{PodPlan, dim};
use super::cabin::{BAND, BROW, RAMP_Z, SCREEN, SLICE, cabin_roof, skin};
use super::gear::{HUB_W, SPONSON_HALF, WHEEL_R, WHEEL_Z, sponson_middle, wheel_x};
use super::pylons::{ENGINE_X, PYLON, PYLON_EW, PYLON_NS, PYLON_Z, engine_y, pylon_y};
use super::rotor::{self, FRONT_Z, REAR_Z};
use super::{Fit, cabin_section};

/// Hang on each rotor's hub what turns with it.
pub(super) fn turning(kids: &mut [Generator], f: &Fit) {
    let mut phase = [0.0f32, rotor::REAR_PHASE_DEG].into_iter();
    for hub in kids.iter_mut().filter(|c| c.spin.is_some()) {
        let phase = phase.next().unwrap_or(0.0);
        let gear = blades(f, phase, phase != 0.0);
        hub.children.push(gear.here());
    }
}

/// How far under her two rotors' hubs their plates are, the front first
/// (prototype frame).
const PLATES: [f32; 2] = [0.082, 0.060];

/// A rotor's grips and the paint on its blades, the first of them `phase`
/// degrees round from `+Z`; the rear one turns the other way.
fn blades(f: &Fit, phase: f32, rear: bool) -> Work {
    let plan = f.plan;
    let n = rotor::BLADES as usize;
    let from = phase.to_radians() - FRAC_PI_2;
    let down = PLATES[usize::from(rear)] * 0.95;
    let mut w = Work::new();
    let coats = [f.p.metal, f.p.dark, f.p.metal];
    w.put(
        &rotor_head(coats, n, plan.len(0.27), [0.074, down].map(|v| plan.len(v))),
        Vec3::ZERO,
        Quat::from_rotation_y(from),
    );
    let paint = blade_paint(
        [if rear { f.p.second } else { f.p.accent }, f.p.metal],
        plan.len(rotor::ROTOR_R),
        plan.len(rotor::BLADE_CHORD),
        dim(plan.len(rotor::BLADE_THICK)),
    );
    let over = Quat::from_rotation_x(if rear { PI } else { 0.0 });
    for i in 0..n {
        let turn = Quat::from_rotation_y(from + TAU * i as f32 / n as f32)
            * Quat::from_rotation_z(rotor::CONING_DEG.to_radians())
            * over;
        w.put(&paint, Vec3::ZERO, turn);
    }
    w
}

/// Her cabin's windows (prototype frame): their stations nose to ramp, all
/// stretched.
const WINDOWS_Z: [f32; 6] = [0.62, 0.36, 0.10, -0.16, -0.42, -0.68];

/// The band her windows are in, in her second colour: a pillar between each
/// two, the corners that make a square hole a round one, and a rim round it
/// with light in it. Behind the last it runs on into the jaw her ramp shuts
/// against.
pub(super) fn band(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let (cy, _, h) = cabin_section(plan);
    let [low, high] = BAND.map(|v| cy + v);
    let mid = (low + high) / 2.0;
    let r = plan.len((high - low) / 2.0);
    let coat = f.p.second;
    for side in [1.0f32, -1.0] {
        let at = |z: f32| skin(plan, [z, mid], side).0;
        // Drawn stations: the fore end, each window's two edges, the hinge.
        let mut edges = vec![f.z(SLICE)];
        for z in WINDOWS_Z {
            edges.extend([f.z(z) + r, f.z(z) - r]);
        }
        edges.push(f.z(RAMP_Z));
        let flat = at(0.0);
        for pair in edges.chunks(2) {
            let long = pair[0] - pair[1];
            if long > 0.004 {
                w.block(
                    coat,
                    [0.010 * k, 2.0 * r + 0.006, long + 0.002],
                    [flat.x - side * 0.005 * k, flat.y, (pair[0] + pair[1]) / 2.0],
                );
            }
        }
        let mut ring = Work::new();
        ring.annulus(f.p.frame, [r * 0.97, 0.016 * k, 0.018 * k], 8, 0.0);
        let cut = r * 0.414;
        for (a, b) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            ring.sheet(
                coat,
                &[[a * r, b * r], [a * r, b * cut], [a * cut, b * r]],
                -0.003 * k,
            );
        }
        // One slant of light, on the side the sun comes from.
        ring.sheet(
            f.p.glint,
            &[
                [-0.62 * r, -0.62 * r],
                [-0.18 * r, -0.92 * r],
                [0.62 * r, 0.62 * r],
                [0.22 * r, 0.92 * r],
            ],
            0.0,
        );
        for z in WINDOWS_Z {
            w.put(&ring, at(z), shown(Vec3::X * side));
        }
        // The jaw: from the hinge aft, down to a slant, and its metal edge.
        let jaw = |z: f32, y: f32| skin(plan, [z, y], side).0;
        let (belly, aft) = (cy - 0.80 * h, RAMP_Z - 0.240);
        let foot = |t: f32| belly + (low - belly) * t;
        let n = 2;
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| i as f32 / n as f32);
            let z = |t: f32| RAMP_Z + 0.004 + (aft - RAMP_Z) * t;
            sheet_through(
                w,
                coat,
                [
                    jaw(z(a), foot(a)),
                    jaw(z(b), foot(b)),
                    jaw(z(b), low + 0.004),
                    jaw(z(a), low + 0.004),
                ],
            );
            sheet_through(
                w,
                coat,
                [
                    jaw(z(a), low),
                    jaw(z(b), low),
                    jaw(z(b), high),
                    jaw(z(a), high),
                ],
            );
            w.bar(
                f.p.frame,
                jaw(z(a), foot(a)).to_array(),
                jaw(z(b), foot(b)).to_array(),
                0.014 * k,
            );
        }
        w.bar(
            f.p.frame,
            jaw(aft, low - 0.006).to_array(),
            jaw(aft, high + 0.004).to_array(),
            0.014 * k,
        );
        // The hinge post, from her belly up to the eave.
        for (a, b) in [(belly, low), (low, high)] {
            w.bar(
                f.p.frame,
                jaw(RAMP_Z, a).to_array(),
                jaw(RAMP_Z, b).to_array(),
                0.014 * k,
            );
        }
    }
}

/// The frames of her windscreen, the light in it, and the lights in her chin.
pub(super) fn frames(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let frame = f.p.frame;
    let size = [0.020 * k, 0.012 * k];
    let hoop = |at: f32, n: usize| steps([z(at), BROW], [z(at), FRAC_PI_2], n);
    f.shell.lines(w, frame, &hoop(SCREEN[0], 5), size, 0.002);
    f.shell.lines(w, frame, &hoop(SCREEN[1], 3), size, 0.002);
    let sill = steps([z(SCREEN[0]), BROW], [z(SCREEN[1]), BROW], 5);
    f.shell.lines(w, frame, &sill, size, 0.001);
    let post = steps([z(SCREEN[0]), FRAC_PI_2], [z(SCREEN[1]), FRAC_PI_2], 4);
    f.shell.line(w, frame, &post, 1.0, size, 0.002);
    let raked = steps([z(SCREEN[0]), 0.95], [z(SCREEN[1]), 0.70], 4);
    f.shell
        .lines(w, frame, &raked, [0.015 * k, 0.012 * k], 0.002);
    for side in [1.0f32, -1.0] {
        for (from, to, wide, n) in [
            (
                [1.245f32, 0.94f32],
                [1.330f32, BROW - 0.03],
                0.040f32,
                2usize,
            ),
            ([1.300, 0.88], [1.375, BROW - 0.03], 0.013, 2),
            ([1.250, 1.56], [1.350, 0.835], 0.034, 2),
        ] {
            let run = [[z(from[0]), from[1]], [z(to[0]), to[1]]];
            f.shell.glint(w, f.p.glint, run, side, wide * k, n);
        }
        let chin = [[z(1.290), z(1.480)], [-1.15, -0.48]];
        f.shell.field(w, f.p.glass, chin, side, [2, 2], 0.005);
        // A wiper on each half, its pin ahead of the glass.
        let arm = steps([z(1.575), 1.20], [z(1.330), 1.06], 2);
        f.shell
            .line(w, f.p.dark, &arm, side, [0.007 * k, 0.007 * k], 0.010 * k);
        let [foot, pin] = [-0.004, 0.013].map(|off| f.shell.at(arm[0], side, off * k));
        w.bar(f.p.dark, foot.to_array(), pin.to_array(), 0.014 * k);
    }
}

/// What is let into her cabin's skin: the seams of her frames, her crew's
/// door with the figure of her mood on it, and her hatches.
pub(super) fn panels(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let (cy, _, h) = cabin_section(plan);
    for side in [1.0f32, -1.0] {
        let seam = |w: &mut Work, coat: Coat, line: &[[f32; 2]], size: [f32; 2]| {
            for pair in line.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|p| skin(plan, p, side));
                w.strip(coat, [a.0, b.0], size, (a.1 + b.1).normalize());
            }
        };
        let thin = [0.005, 0.005];
        for z in [0.70f32, 0.23, -0.29, -0.86] {
            let line = steps([z, cy - 0.010], [z, cy - 0.86 * h], 3);
            seam(w, f.p.dark, &line, thin);
        }
        let low = cy - 0.44 * h;
        seam(w, f.p.dark, &steps([0.70, low], [-0.86, low], 1), thin);
        // The crew's door.
        let (top, foot) = (cy + 0.58 * h, cy - 0.62 * h);
        for z in [0.735f32, 0.870] {
            seam(w, f.p.dark, &steps([z, foot], [z, top], 3), thin);
        }
        seam(w, f.p.dark, &steps([0.735, foot], [0.870, foot], 1), thin);
        seam(w, f.p.dark, &steps([0.735, top], [0.870, top], 1), thin);
        let grip = [[0.752, cy - 0.036], [0.790, cy - 0.036]];
        seam(w, f.p.metal, &grip, [0.014 * k, 0.018 * k]);
        let half = 0.062 * k;
        let one = device::laid(f.out.mood, f.p.figure, half, |[across, over]| {
            let p = [0.803 - across * side / k, cy + 0.060 + over / k];
            let (at, out) = skin(plan, p, side);
            (at + out * 0.004, out)
        });
        w.put(&one, Vec3::ZERO, Quat::IDENTITY);
        let (at, out) = skin(plan, [0.915, cy + 0.03], side);
        w.put(&handle(f.p.metal, 0.110 * k), at, shown(out));
    }
}

/// The point of the upright rounded tower her rear rotor stands on at the
/// shares `[up, fore]` of its half-height and half-length, on `side`.
fn tower(plan: &PodPlan, [up, fore]: [f32; 2], side: f32) -> Vec3 {
    let kept = (1.0 - up.abs().powf(2.0 / PYLON_NS)).max(0.0);
    let x = (kept.powf(PYLON_NS / PYLON_EW) - fore.abs().powf(2.0 / PYLON_EW)).max(0.0);
    Vec3::from(plan.at_off(
        side * PYLON[0] * x.powf(PYLON_EW * 0.5),
        pylon_y(plan) + PYLON[1] * up,
        PYLON_Z,
        PYLON[2] * fore,
    ))
}

/// What stands on her: the shaft down her roof, what her masts and her
/// engines carry, and the steps up her tower.
pub(super) fn works(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    // The shaft's cover from one rotor to the other, in lengths clamped
    // together, a grating beside it to walk on.
    let top = cabin_roof(plan, 0.0, 0.0);
    let (fore, aft) = (f.z(0.88), f.z(-0.72));
    let y = f.v(0.0, top, 0.0).y;
    let long = fore - aft;
    w.stump(
        f.p.body,
        [0.104 * k, 0.034 * k, long],
        [0.0, y + 0.013 * k, (fore + aft) / 2.0],
        UPRIGHT,
        0.0,
    )
    .block(
        f.p.second,
        [0.070 * k, 0.034 * k, long],
        [0.0, y + 0.021 * k, (fore + aft) / 2.0],
    );
    for i in 0..5 {
        let z = aft + long * (0.08 + 0.21 * i as f32);
        w.block(
            f.p.dark,
            [0.110 * k, 0.044 * k, 0.014 * k],
            [0.0, y + 0.012 * k, z],
        );
    }
    for side in [1.0f32, -1.0] {
        w.block(
            f.p.dark,
            [0.050 * k, 0.006, long * 0.80],
            [side * 0.092 * k, y + 0.001, (fore + aft) / 2.0],
        );
    }
    let coats = [f.p.metal, f.p.dark, stock::LIME];
    for (hub, z, down) in [
        (rotor::front_hub(plan), FRONT_Z, PLATES[0]),
        (rotor::rear_hub(plan), REAR_Z, PLATES[1]),
    ] {
        w.put(
            &swash_plate(coats, plan.len(0.076), plan.len(down)),
            f.v(0.0, hub - down * 0.95, z),
            Quat::IDENTITY,
        );
    }
    // Louvres in the brow of the hump, and an intake in that of the tower.
    let brow = tower(plan, [0.05, 0.97], 1.0) * Vec3::new(0.0, 1.0, 1.0);
    w.put(
        &louvres(f.p.metal, [0.120 * k, 0.130 * k], 5),
        brow + Vec3::Z * 0.004 * k,
        Quat::from_rotation_x(-0.06),
    );
    for side in [1.0f32, -1.0] {
        // Steps up her tower to the rear rotor, and three slanting bands.
        for i in 0..4 {
            let share = [-0.36 + 0.29 * i as f32, 0.62];
            let at = tower(plan, share, side);
            w.put(
                &handle(f.p.metal, 0.060 * k),
                at,
                shown(Vec3::new(side, 0.0, 0.25).normalize()),
            );
        }
        for i in 0..3 {
            let shift = -0.13 * i as f32;
            let line = [0.38f32, 0.54, 0.68, 0.80]
                .map(|up| tower(plan, [up, -0.10 + shift - 0.36 * (up - 0.38)], side));
            for pair in line.windows(2) {
                let out = Vec3::new(side, 0.45, 0.0).normalize();
                w.strip(
                    [f.p.second, f.p.accent, f.p.second][i],
                    [pair[0], pair[1]],
                    [0.030 * k, 0.010],
                    out,
                );
            }
        }
        engine(w, f, side);
    }
    // A whip over the hump, and a lamp's cage on the tower's back.
    let foot = f.v(0.060, top + 0.020, 0.80);
    w.drum(
        f.p.dark,
        [0.013 * k, 0.040 * k],
        foot.to_array(),
        UPRIGHT,
        0.3,
    )
    .rod(
        f.p.dark,
        foot.to_array(),
        (foot + Vec3::new(0.020, 0.090, -0.060) * k).to_array(),
        0.004 * k,
        0.0,
    );
}

/// What an engine is fitted with: its mouth and its pipe, two bands, and a
/// panel of louvres.
fn engine(w: &mut Work, f: &Fit, side: f32) {
    let (plan, k) = (f.plan, f.k);
    let at = |dz: f32| plan.at_off(side * ENGINE_X, engine_y(plan), PYLON_Z, dz);
    let aft = along(Vec3::Z);
    for (coat, r, long, dz) in [
        (f.p.metal, 0.043f32, 0.030f32, 0.334f32),
        (stock::SHADE, 0.033, 0.012, 0.3465),
        (f.p.metal, 0.012, 0.022, 0.350),
        (f.p.dark, 0.0625, 0.016, 0.200),
        (f.p.dark, 0.0625, 0.016, -0.060),
        (f.p.metal, 0.052, 0.050, -0.345),
        (stock::SHADE, 0.042, 0.012, -0.367),
    ] {
        w.drum(coat, [plan.len(r), plan.len(long)], at(dz), aft, 0.0);
    }
    let out = Vec3::new(side, 0.35, 0.0).normalize();
    w.put(
        &louvres(f.p.metal, [0.150 * k, 0.046 * k], 3),
        Vec3::from(at(0.070)) + out * plan.len(0.0545),
        shown(out),
    );
}

/// What her sponsons and her wheels are fitted with.
pub(super) fn gear(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let (x, y) = sponson_middle(plan);
    let across = along(Vec3::X);
    for side in [1.0f32, -1.0] {
        // A grating along the top, and the fillers of her tanks.
        let top = y + SPONSON_HALF[1];
        let (fore, aft) = (f.z(0.46), f.z(-0.66));
        w.block(
            f.p.dark,
            [0.046 * k, 0.008, fore - aft],
            [
                plan.len(side * (x + 0.008)),
                f.v(0.0, top, 0.0).y,
                (fore + aft) / 2.0,
            ],
        );
        for z in [0.30f32, -0.50] {
            w.drum(
                f.p.accent,
                [0.018 * k, 0.018 * k],
                f.v(side * (x + 0.012), top + 0.004, z).to_array(),
                UPRIGHT,
                0.15,
            );
        }
        let face = f.v(side * (x + SPONSON_HALF[0]), y, -0.10) - Vec3::X * side * 0.002;
        w.put(
            &hatch(f.p.dark, f.p.metal, [0.170 * k, 0.060 * k]),
            face,
            shown(Vec3::X * side),
        );
        for z in WHEEL_Z {
            let hub = f.v(side * wheel_x(plan), WHEEL_R, z);
            let out = |t: f32| (hub + Vec3::X * side * plan.len(t)).to_array();
            w.drum(
                f.p.second,
                [0.036 * k, 0.012 * k],
                out(HUB_W / 2.0),
                across,
                0.0,
            )
            .drum(
                f.p.dark,
                [0.014 * k, 0.022 * k],
                out(HUB_W / 2.0 + 0.002),
                across,
                0.0,
            );
            // The torque link behind the leg.
            let up = f.v(side * wheel_x(plan), y - SPONSON_HALF[1] * 0.6, z);
            let knee = (hub + up) / 2.0 - Vec3::Z * 0.060 * k;
            w.bar(f.p.dark, up.to_array(), knee.to_array(), 0.012 * k)
                .bar(f.p.dark, knee.to_array(), hub.to_array(), 0.012 * k);
        }
    }
}

/// The plates of a hard life, on her cabin's flanks and on her roof.
pub(super) fn mended(w: &mut Work, f: &Fit) {
    let plan = f.plan;
    let n = match f.wear {
        WearTier::Pristine => 0,
        WearTier::Worn => 2,
        WearTier::Battered => 5,
    };
    let (cy, _, h) = cabin_section(plan);
    for (i, (z0, z1, low, high, side)) in [
        (0.560f32, 0.400f32, -0.72f32, -0.46f32, 1.0f32),
        (0.080, -0.110, -0.74, -0.42, -1.0),
        (-0.330, -0.450, -0.70, -0.48, 1.0),
        (0.660, 0.520, -0.76, -0.40, -1.0),
        (-0.600, -0.780, -0.72, -0.44, -1.0),
    ]
    .into_iter()
    .take(n)
    .enumerate()
    {
        let coat = [f.p.metal, stock::LIME.shade(0.72), f.p.dark][i % 3];
        let at = |z: f32, v: f32| {
            let (p, out) = skin(plan, [z, cy + v * h], side);
            p + out * 0.004
        };
        let amid = (low + high) / 2.0;
        for (a, b) in [(low, amid), (amid, high)] {
            sheet_through(w, coat, [at(z0, a), at(z1, a), at(z1, b), at(z0, b)]);
        }
        for (z, v) in [(0.10f32, 0.12f32), (0.90, 0.12), (0.10, 0.88), (0.90, 0.88)] {
            let p = at(z0 + (z1 - z0) * z, low + (high - low) * v);
            w.block(stock::SHADE, [0.008 * f.k; 3], p.to_array());
        }
    }
}
