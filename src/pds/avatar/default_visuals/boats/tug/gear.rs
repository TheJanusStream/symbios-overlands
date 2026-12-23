//! What works the tug: the towing gear on her after deck - the hook on the
//! casing, the arches the tow line rides over, the H-bitt on the counter and
//! the Ornate hawser - or, on the harbour tender, a cargo derrick in its
//! place; and what every tug hangs round her: tyres along the sheer, and
//! fenders woven of old rope at the stem and the counter.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::machine_loads::band;
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, load, ropework, stock};
use super::super::profile::HullProfile;
use super::hull::{WALL, deck_edge, deck_y, inner_half_width};
use super::{Fit, TYRE_R, TYRE_W};

/// The two towing arches, forward one first, and their height over the deck,
/// as fractions of the length.
const ARCHES_ZF: [f32; 2] = [-0.285, -0.385];
const ARCH_H: f32 = 0.095;

/// The H-bitt on the counter, the Ornate hawser between the arches, and the
/// derrick boom's head over the working deck.
const BITTS_ZF: f32 = -0.445;
const HAWSER_ZF: f32 = -0.335;
const BOOM_ZF: f32 = -0.410;

/// The four stations the tyres hang at, aft to forward.
const TYRES_ZF: [f32; 4] = [-0.330, -0.170, -0.010, 0.150];

/// The towing hook on the casing's after end: a riveted bracket, a buffer
/// spring, and the hook, its point up.
pub(super) fn hook(w: &mut Work, f: &Fit) {
    let (o, k, iron) = (&f.works, f.k, stock::IRON);
    let l = f.hull.loa;
    let v = Vec3::new;
    let y = o.top - 0.022 * l;
    let z = o.za;
    w.block(
        iron,
        [0.110 * k, 0.090 * k, 0.018 * k],
        [0.0, y, z - 0.006 * k],
    );
    for x in [-1.0f32, 1.0] {
        for up in [-1.0f32, 1.0] {
            w.drum(
                f.p.brass,
                [0.009 * k, 0.010 * k],
                [x * 0.042 * k, y + up * 0.032 * k, z - 0.017 * k],
                along(Vec3::Z),
                0.0,
            );
        }
    }
    let shank = [v(0.0, y, z), v(0.0, y, z - 0.034 * l)];
    w.rod(
        iron,
        shank[0].to_array(),
        shank[1].to_array(),
        0.013 * k,
        0.0,
    );
    for i in 0..4 {
        w.drum(
            iron,
            [0.024 * k, 0.009 * k],
            [0.0, y, z - (0.030 + 0.018 * i as f32) * k],
            along(Vec3::Z),
            0.0,
        );
    }
    let crook: Vec<Vec3> = (0..=6)
        .map(|i| {
            let a = -FRAC_PI_2 + 1.30 * PI * i as f32 / 6.0;
            shank[1]
                + v(
                    0.0,
                    -0.026 * k + 0.030 * k * (1.0 + a.sin()) - 0.030 * k,
                    -0.030 * k * a.cos() - 0.004 * k,
                )
        })
        .collect();
    let mut way = vec![shank[1], shank[1] + v(0.0, -0.028 * k, -0.002 * k)];
    way.extend(crook);
    w.line(iron, &way, 0.0125 * k);
}

/// The towing bows: steel arches across the working deck from rail to rail
/// that the tow line rides over - a tug's own silhouette from astern, which
/// nothing else in the family has. A `battered` tug has lost the after one.
pub(super) fn arches(w: &mut Work, f: &Fit, battered: bool) {
    let hull = f.hull;
    let l = hull.loa;
    for (i, zf) in ARCHES_ZF.into_iter().enumerate() {
        if battered && i + 1 == ARCHES_ZF.len() {
            continue;
        }
        let z = zf * l;
        let x = hull.half_beam_at(z) * WALL;
        let y0 = hull.sheer_z(z) - l * 0.004;
        let top = deck_y(hull, z, 0.0) + l * ARCH_H;
        // A squared arch: straight up out of the rail and flat across.
        let way: Vec<Vec3> = (0..=10)
            .map(|i| {
                let a = PI * (1.0 - i as f32 / 10.0);
                let flat = |v: f32| v.signum() * v.abs().powf(0.62);
                Vec3::new(x * flat(a.cos()), y0 + (top - y0) * flat(a.sin()), z)
            })
            .collect();
        w.line(stock::IRON, &way, l * 0.0085);
        for side in [-1.0f32, 1.0] {
            w.block(
                stock::IRON,
                [0.030 * f.k, 0.020 * f.k, 0.080 * f.k],
                [side * x, y0 + 0.010 * f.k, z],
            );
        }
        // Where a wire has worn it bright.
        w.rod(
            f.p.brass,
            [-0.030 * l, top, z],
            [0.030 * l, top, z],
            l * 0.0100,
            0.0,
        );
    }
}

/// An H-bitt on the counter: two posts, a crossbar, and turns of a mooring
/// line round them.
pub(super) fn bitts(w: &mut Work, f: &Fit) {
    let (hull, iron, rope) = (f.hull, stock::IRON, Coat::like(&f.c.rope));
    let l = hull.loa;
    let z = BITTS_ZF * l;
    let x = deck_edge(hull, z) * 0.34;
    let (r, h) = (l * 0.014, l * 0.058);
    let y = deck_y(hull, z, x) - l * 0.006;
    for side in [-1.0f32, 1.0] {
        w.drum(iron, [r, h], [side * x, y + h / 2.0, z], UPRIGHT, 0.0)
            .drum(
                iron,
                [r * 1.35, h * 0.14],
                [side * x, y + h, z],
                UPRIGHT,
                0.25,
            );
        for i in 0..3 {
            let up = 0.18 + 0.115 * i as f32;
            w.drum(
                rope,
                [r * [1.42, 1.50, 1.44][i], h * 0.13],
                [side * x, y + h * up, z],
                UPRIGHT,
                0.0,
            );
        }
    }
    let bar = Vec3::new(x + r * 1.9, y + h * 0.66, z);
    w.rod(
        iron,
        (bar * Vec3::new(-1.0, 1.0, 1.0)).to_array(),
        bar.to_array(),
        l * 0.0075,
        0.0,
    );
}

/// Where a fender hangs at `zf`: bedded against the topsides a hand under
/// the rail. Its z, its centre's height, and the hull's half-width there.
fn hanging(hull: &HullProfile, zf: f32) -> (f32, f32, f32) {
    let l = hull.loa;
    let z = zf * l;
    let y = hull.sheer_z(z) - l * TYRE_R * 1.15;
    (z, y, inner_half_width(hull, z, hull.sheer_z(z) - y, 1.0))
}

/// Tyre fenders hung along the sheer, four a side, each a ring with its
/// tread, on two lanyards made fast inside the rail. A `battered` tug has
/// lost one.
pub(super) fn tyres(w: &mut Work, f: &Fit, battered: bool) {
    let hull = f.hull;
    let l = hull.loa;
    let (r, wide) = (l * TYRE_R, l * TYRE_W);
    let mut tyre = Work::new();
    tyre.annulus(f.p.tyre, [r * 0.76, r * 0.48, wide], 12, 0.0)
        .annulus(
            f.p.tyre.shade(1.7),
            [r * 0.62, r * 0.10, wide * 1.06],
            12,
            0.0,
        );
    for (i, zf) in TYRES_ZF.into_iter().enumerate() {
        let (z, y, xo) = hanging(hull, zf);
        for side in [-1.0f32, 1.0] {
            if battered && i == 1 && side > 0.0 {
                continue;
            }
            let at = Vec3::new(side * (xo + wide * 0.5 - l * 0.003), y, z);
            w.put(&tyre, at, Quat::from_rotation_y(side * FRAC_PI_2));
            let rail = Vec3::new(
                side * hull.half_beam_at(z) * WALL,
                hull.sheer_z(z) + l * 0.008,
                z,
            );
            for e in [-1.0f32, 1.0] {
                let low = at + Vec3::new(side * wide * 0.52, r * 0.66, e * r * 0.22);
                let edge = Vec3::new(low.x, rail.y - l * 0.006, z + e * r * 0.42);
                let out = Vec3::X * side;
                let run = [
                    (low, out),
                    (edge, out),
                    (rail + Vec3::new(0.0, 0.0, e * r * 0.50), Vec3::Y),
                ];
                band(w, stock::HEMP, &run, [0.012 * f.k, 0.009 * f.k]);
            }
        }
    }
}

/// Old rope woven round a core along `path`, `r` thick: short turns laid one
/// against the next, light and dark by turns.
fn woven(w: &mut Work, path: &[Vec3], r: f32) {
    let step = r * 1.05;
    let mut turn = 0usize;
    for pair in path.windows(2) {
        let run = pair[1] - pair[0];
        let n = (run.length() / step).round().max(1.0) as usize;
        let lap = run / n as f32 * 0.14;
        for i in 0..n {
            let a = pair[0] + run * (i as f32 / n as f32) - lap;
            let b = pair[0] + run * ((i + 1) as f32 / n as f32) + lap;
            let [by, thick] = [[1.0, 1.0], [0.70, 0.93]][turn % 2];
            w.rod(
                stock::HEMP.shade(by),
                a.to_array(),
                b.to_array(),
                r * thick,
                0.0,
            );
            turn += 1;
        }
    }
}

/// A rope fender round the stem head with a beard hanging from it, and
/// another round the counter - pale, fat, and in frame from astern.
pub(super) fn puddings(w: &mut Work, f: &Fit) {
    let hull = f.hull;
    let l = hull.loa;
    let v = Vec3::new;
    let r = l * 0.021;
    let stem = hull.stem_z();
    let at = |zf: f32, side: f32| {
        let z = zf * l;
        v(
            side * hull.half_beam_at(z) * 0.99,
            hull.sheer_z(z) - r * 0.45,
            z,
        )
    };
    let nose = v(0.0, hull.sheer_z(stem) - r * 0.3, stem + r * 0.35);
    let bow = [
        at(0.425, -1.0),
        at(0.460, -1.0),
        at(0.488, -1.0) + v(0.0, 0.0, r * 0.35),
        nose,
        at(0.488, 1.0) + v(0.0, 0.0, r * 0.35),
        at(0.460, 1.0),
        at(0.425, 1.0),
    ];
    woven(w, &bow, r);
    // The beard: strands off the fender's belly, the longest on the stem.
    let mut hang = |from: Vec3, long: f32, i: usize| {
        let sway = 0.012 * f.k * [0.4, -0.8, 0.1, 0.9, -0.3][i % 5];
        let foot = from + v(sway, -long, 0.004 * f.k);
        w.rod(
            stock::HEMP.shade([1.0, 0.70][i % 2]),
            from.to_array(),
            foot.to_array(),
            0.0105 * f.k,
            0.35,
        );
    };
    for i in 0..11 {
        let t = i as f32 / 5.0 - 1.0;
        let way = t.abs() * 2.9;
        let half = [bow[3], bow[4], bow[5], bow[6]];
        let n = way as usize;
        let mut from = half[n].lerp(half[n + 1], way - n as f32);
        from.x *= t.signum();
        let out = v(from.x, 0.0, (1.0 - t.abs()) * 0.10 * l).normalize_or(Vec3::Z);
        hang(
            from + out * r * 0.50 - Vec3::Y * r * 0.45,
            l * (0.060 - 0.034 * t.abs()),
            i,
        );
    }
    let r = l * 0.018;
    let hang = |z: f32| hull.sheer_z(z) - r * 0.9;
    let t = hull.transom_z();
    let [z0, z1, z2] = [-0.40 * l, -0.46 * l, -0.49 * l];
    let half = [
        v(hull.half_beam_at(z0), hang(z0), z0),
        v(hull.half_beam_at(z1), hang(z1), z1),
        v(hull.half_beam_at(z2) * 0.80, hang(z2), z2 - r * 0.3),
    ];
    let mirror = v(-1.0, 1.0, 1.0);
    let counter = [
        half[0] * mirror,
        half[1] * mirror,
        half[2] * mirror,
        v(0.0, hang(t), t - r * 0.55),
        half[2],
        half[1],
        half[0],
    ];
    woven(w, &counter, r);
}

/// Ornate, towing: a coil of towing hawser flat on the working deck between
/// the arches - pale manila on the dark deck.
pub(super) fn hawser(w: &mut Work, f: &Fit) {
    let l = f.hull.loa;
    let z = HAWSER_ZF * l;
    let x = -0.066 * l;
    let at = Vec3::new(x, deck_y(f.hull, z, x * 1.5) - l * 0.002, z);
    w.put(
        &ropework::coil(0.046 * l, 1.7 * f.k),
        at,
        Quat::from_rotation_z(-0.10),
    );
}

/// The harbour tender's cargo derrick, where a towing tug's gear stands: a
/// banded post abaft the casing, a boom raised aft over the working deck on
/// a topping lift, a crate of fruit slung from its head - high enough to read
/// as hanging - and a hand winch at the post's foot.
pub(super) fn derrick(w: &mut Work, f: &Fit) {
    let (hull, p, k, o) = (f.hull, f.p, f.k, &f.works);
    let l = hull.loa;
    let v = Vec3::new;
    let zp = o.za - l * 0.022;
    let yb = deck_y(hull, zp, 0.0) - l * 0.006;
    let h = l * 0.300;
    let r = l * 0.014;
    w.rod(p.derrick, [0.0, yb, zp], [0.0, yb + h, zp], r, 0.22)
        .drum(
            p.brass,
            [r * 1.05, 0.026 * k],
            [0.0, yb + h, zp],
            UPRIGHT,
            0.3,
        );
    for up in [0.03f32, 0.15, 0.92] {
        w.drum(
            stock::IRON,
            [r * (1.20 - 0.22 * up), 0.022 * k],
            [0.0, yb + h * up, zp],
            UPRIGHT,
            0.0,
        );
    }
    let zh = BOOM_ZF * l;
    let heel = v(0.0, yb + l * 0.050, zp - r * 0.5);
    let head = v(0.0, deck_y(hull, zh, 0.0) + l * 0.200, zh);
    w.rod(
        p.derrick,
        heel.to_array(),
        head.to_array(),
        l * 0.0095,
        0.30,
    )
    .drum(
        stock::IRON,
        [l * 0.0095, 0.024 * k],
        head.to_array(),
        along(head - heel),
        0.0,
    );
    let top = v(0.0, yb + h * 0.94, zp);
    w.put(
        &ropework::tackle(p.derrick, top, head, 2, k),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    // The fall: a tackle, a hook, a crate in its strops.
    let cs = l * 0.072;
    let ct = deck_y(hull, zh, 0.0) + l * 0.092;
    let eye = v(0.0, ct + 0.030 * l, zh);
    w.put(
        &ropework::tackle(p.derrick, head - Vec3::Y * 0.018 * k, eye, 3, 0.8 * k),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let kit = load::Kit {
        wood: p.cargo,
        pale: p.cargo.shade(1.35),
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    let foot = v(0.0, ct - cs * 0.80, zh);
    let turn = Quat::from_rotation_y(0.18);
    w.put(&load::crate_of_fruit(&kit).scaled(1.12 * k), foot, turn);
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            let low = foot + turn * v(x * 0.100, 0.055, z * 0.060) * k;
            w.bar(stock::HEMP, eye.to_array(), low.to_array(), 0.0075 * k);
        }
    }
    // The winch: a drum between two cheeks, wound, with a crank a side.
    let zw = zp - l * 0.045;
    let y = deck_y(hull, zw, 0.0);
    let axle = v(0.0, y + l * 0.022, zw);
    w.rod(
        stock::HEMP,
        (axle - Vec3::X * 0.026 * l).to_array(),
        (axle + Vec3::X * 0.026 * l).to_array(),
        0.013 * l,
        0.0,
    )
    .rod(
        stock::IRON,
        (axle - Vec3::X * 0.045 * l).to_array(),
        (axle + Vec3::X * 0.045 * l).to_array(),
        0.0045 * l,
        0.0,
    );
    for x in [-1.0f32, 1.0] {
        w.drum(
            stock::IRON,
            [0.019 * l, 0.004 * l],
            (axle + Vec3::X * x * 0.027 * l).to_array(),
            along(Vec3::X),
            0.0,
        )
        .block(
            stock::IRON,
            [0.004 * l, 0.034 * l, 0.022 * l],
            [x * 0.034 * l, y + 0.013 * l, zw],
        );
        let a = 0.9 + x * 0.5;
        let grip = axle + v(x * 0.045 * l, 0.024 * l * a.sin(), 0.024 * l * a.cos());
        w.bar(
            stock::IRON,
            (axle + Vec3::X * x * 0.045 * l).to_array(),
            grip.to_array(),
            0.008 * k,
        )
        .rod(
            p.derrick,
            (grip - Vec3::X * x * 0.002 * l).to_array(),
            (grip + Vec3::X * x * 0.016 * l).to_array(),
            0.009 * k,
            0.0,
        );
    }
    // Its fall comes down off the boom's heel.
    w.bar(
        stock::HEMP,
        (axle + v(0.0, 0.012 * l, 0.004 * l)).to_array(),
        (heel + v(0.0, 0.0, -0.004 * l)).to_array(),
        0.0075 * k,
    );
}
