//! All that is drawn about the blimp's car and tail: her window bars, door
//! and handling lines, the lacing and the figure on her fins, and the
//! balcony abaft the car, where the goods of her errand stand in the open.
//!
//! Measures are the prototype's metres times `k`.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::{Coat, Work, device, faced, load, ropework, sky_loads, stock};
use super::super::canvas::Canvas;
use super::super::kit::{SkyErrand, SkyKit};
use super::super::{BlimpColours, HullPlan};
use super::pictures::World;
use super::{CAR_FLAT, CAR_RES, CAR_SAMPLES, FIN_HALF, FIN_IN, FIN_X, car_axis, car_points};

/// The balcony: where it begins and ends abaft the car's nose, its half
/// breadth and how far under the car's axis its floor is.
const BALCONY: [f32; 2] = [0.62, 1.02];
const BALCONY_HALF: f32 = 0.128;
const BALCONY_DROP: f32 = 0.060;
const RAIL: f32 = 0.085;
/// How far what stands on it is let into its floor (m).
const BEDDED: f32 = 0.004;

/// What her fittings are drawn from.
pub(super) struct Fit<'a> {
    pub(super) plan: &'a HullPlan,
    pub(super) kit: &'a SkyKit,
    pub(super) c: &'a BlimpColours,
    pub(super) ornateness: OrnatenessTier,
}

/// Her fittings in two drawings: what belongs to the ship, what is stowed.
pub(super) fn all(f: &Fit, envelope: &Canvas) -> Vec<Work> {
    let mut ship = Work::new();
    car(&mut ship, f);
    tail(&mut ship, f, envelope);
    lines(&mut ship, f);
    balcony(&mut ship, f);
    let mut goods = Work::new();
    stow(&mut goods, f);
    vec![ship, goods]
}

/// Bars over the lit windows, a sill along them, the door aft of them.
fn car(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let squash = Vec3::new(CAR_FLAT, 1.0, 1.0);
    let skin = Canvas::squashed(&car_points(f.plan, 0.0), [CAR_RES, CAR_SAMPLES], k, squash);
    let long = skin.length();
    let trim = Coat::like(&f.c.stripe);
    let bar = Coat::like(&f.c.car).shade(0.55);
    for side in [-1.0f32, 1.0] {
        let turn = |run: f32, deg: f32| {
            let (s, c) = deg.to_radians().sin_cos();
            skin.facing(run, Vec3::new(side * c, s, 0.0))
        };
        for t in [0.215f32, 0.33, 0.445, 0.56, 0.675, 0.765] {
            let run = t * long;
            skin.rope(
                w,
                bar,
                [[turn(run, 0.0), run], [turn(run, 38.0), run]],
                3,
                0.0050 * k,
            );
        }
        for (deg, r) in [(1.0f32, 0.0055f32), (37.0, 0.0050)] {
            let [a, b] = [0.20 * long, 0.79 * long];
            skin.rope(w, bar, [[turn(a, deg), a], [turn(b, deg), b]], 8, r * k);
        }
        // A trim line right along her, in the owner's colour.
        let [a, b] = [0.10 * long, 0.86 * long];
        skin.rope(
            w,
            trim,
            [[turn(a, -16.0), a], [turn(b, -16.0), b]],
            10,
            0.0062 * k,
        );
        // The door's joints, its grip and a step under it.
        let [fore, aft] = [0.475 * long, 0.565 * long];
        for run in [fore, aft] {
            skin.rope(
                w,
                bar,
                [[turn(run, -4.0), run], [turn(run, -52.0), run]],
                4,
                0.0034 * k,
            );
        }
        let (at, out) = skin.at([turn(aft, -10.0), aft - 0.022 * k], 0.003 * k);
        w.block_turned(
            stock::BRASS,
            [0.024 * k, 0.008 * k, 0.010 * k],
            at.to_array(),
            faced(Vec3::Y, out),
        );
        let (at, _) = skin.at([turn(fore, -54.0), (fore + aft) / 2.0], 0.010 * k);
        w.block(bar, [0.050 * k, 0.010 * k, 0.060 * k], at.to_array());
    }
}

/// Lacing along the root of every fin, and her world's figure on both faces
/// of the upper two.
fn tail(w: &mut Work, f: &Fit, envelope: &Canvas) {
    let k = f.plan.len(1.0);
    let zc = f.plan.z(FIN_X);
    let lace = Coat::like(&f.c.stripe);
    let [half, span, chord] = FIN_HALF.map(|v| v * k);
    let fin = Coat::like(&f.c.fins);
    let [strong, light] = World::of(f.kit).pair();
    let mark = device::worn(f.kit.mood, strong.clear_of(fin, light), fin);
    for deg in [-45.0f32, 45.0, 135.0, -135.0] {
        let r = deg.to_radians();
        let out = Vec3::new(-r.sin(), r.cos(), 0.0);
        let ends = [zc + chord * 0.80, zc - chord * 0.55];
        let runs = ends.map(|z| envelope.run_at(|p| z - p.z));
        for s in [-1.0f32, 1.0] {
            // A strap of cloth to either side of the root, and its toggles.
            let at = |run: f32| {
                let radius = envelope.radius(run).max(0.05 * k);
                let off = (half + 0.020 * k) / radius;
                envelope.facing(run, Quat::from_rotation_z(s * off) * out)
            };
            envelope.rope(
                w,
                lace,
                [[at(runs[0]), runs[0]], [at(runs[1]), runs[1]]],
                5,
                0.0060 * k,
            );
        }
        if deg.abs() > 90.0 {
            continue;
        }
        let turn = Quat::from_rotation_z(r);
        let middle = out * (FIN_IN * k + span) + Vec3::Z * zc;
        for s in [-1.0f32, 1.0] {
            // Its shear carries the middle of a fin aft by half the sweep.
            let local = Vec3::new(s * (half * 0.80 + 0.004 * k), 0.060 * k, -0.060 * k);
            let face = turn * Quat::from_rotation_y(s * FRAC_PI_2);
            let mut figure = device::figure(f.kit.mood, mark, 0.090 * k);
            // Its stitch, for it stands a hair off the cloth.
            figure.block(
                mark,
                [0.008 * k, 0.008 * k, 0.014 * k],
                [0.0, 0.0, -0.005 * k],
            );
            w.put(&figure, middle + turn * local, face);
        }
    }
}

/// Her handling lines: two in a bight from the mooring cone to her belly,
/// their toggles ready for whoever catches her.
fn lines(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let nose = Vec3::new(0.0, -0.026 * k, f.plan.z(0.0) - 0.004 * k);
    for side in [-1.0f32, 1.0] {
        let x = 0.20;
        let r = f.plan.radius(x);
        let a = (-62f32).to_radians();
        let belly = Vec3::new(side * r * a.cos(), r * a.sin(), f.plan.z(x));
        let line = ropework::slack(nose, belly, 0.075 * k, 7);
        w.line(stock::HEMP, &line, 0.0052 * k);
        for i in [3, 5] {
            let way = (line[i] - line[i - 1]).normalize();
            w.rod(
                stock::CORK,
                (line[i] - way * 0.018 * k).to_array(),
                (line[i] + way * 0.018 * k).to_array(),
                0.011 * k,
                0.0,
            );
        }
        w.block(
            stock::IRON,
            [0.022 * k, 0.026 * k, 0.026 * k],
            belly.to_array(),
        );
    }
}

/// The point `x` across and `t` of the way aft on the balcony's floor.
fn on_balcony(f: &Fit, x: f32, t: f32) -> Vec3 {
    let k = f.plan.len(1.0);
    let (zf, cy) = car_axis(f.plan);
    Vec3::new(
        x * k,
        cy - BALCONY_DROP * k,
        zf - (BALCONY[0] + (BALCONY[1] - BALCONY[0]) * t) * k,
    )
}

/// The balcony abaft the car: a slatted floor on two bearers that run out of
/// her, a rail, and two stays to her belly.
fn balcony(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let body = Coat::like(&f.c.car);
    let dark = body.shade(0.5);
    let trim = Coat::like(&f.c.stripe);
    let pale = Coat::new([0.50, 0.35, 0.20], 0.80);
    let at = |x: f32, t: f32| on_balcony(f, x, t);
    let long = (BALCONY[1] - BALCONY[0]) * k;
    let middle = at(0.0, 0.5);
    for s in [-1.0f32, 1.0] {
        w.block(
            dark,
            [0.016 * k, 0.024 * k, long + 0.060 * k],
            (middle + Vec3::new(s * 0.055 * k, -0.018 * k, 0.030 * k)).to_array(),
        );
    }
    w.block(
        dark,
        [0.012 * k, 0.018 * k, long],
        (middle - Vec3::Y * 0.018 * k).to_array(),
    );
    for i in 0..9 {
        let t = (i as f32 + 0.5) / 9.0;
        w.block(
            pale,
            [2.0 * BALCONY_HALF * k, 0.012 * k, long / 9.0 * 0.86],
            (at(0.0, t) - Vec3::Y * 0.006 * k).to_array(),
        );
    }
    let edge = BALCONY_HALF - 0.008;
    let up = Vec3::Y * RAIL * k;
    let corners = [
        at(edge, 0.10),
        at(edge, 0.975),
        at(-edge, 0.975),
        at(-edge, 0.10),
    ];
    let mut feet = corners.to_vec();
    for x in [-edge, edge] {
        feet.extend([at(x, 0.40), at(x, 0.69)]);
    }
    feet.extend([at(-0.042, 0.975), at(0.042, 0.975)]);
    for foot in feet {
        w.line(dark, &[foot - Vec3::Y * 0.010 * k, foot + up], 0.0058 * k);
    }
    w.line(trim, &corners.map(|p| p + up), 0.0082 * k).line(
        dark,
        &corners.map(|p| p + up * 0.5),
        0.0040 * k,
    );
    // The stays: from the rail's after corners up to her belly.
    for s in [-1.0f32, 1.0] {
        let foot = at(s * edge, 0.975) + up;
        let x = s * 0.17 * k;
        let r = f.plan.radius(f.plan.x(foot.z));
        let head = Vec3::new(x, -(r * r - x * x).max(0.0).sqrt() + 0.006 * k, foot.z);
        w.line(stock::HEMP, &[foot, head], 0.0052 * k);
        let way = (head - foot).normalize();
        w.rod(
            stock::BRASS,
            (foot + way * 0.030 * k).to_array(),
            (foot + way * 0.066 * k).to_array(),
            0.010 * k,
            0.0,
        );
    }
    // Cloth laced to the rail aft, in her world's colour, with its figure.
    let [strong, light] = World::of(f.kit).pair();
    let tail = at(0.0, 0.975) + up * 0.52;
    w.block(
        strong,
        [2.0 * edge * k, RAIL * 0.80 * k, 0.008 * k],
        (tail - Vec3::Z * 0.006 * k).to_array(),
    );
    w.put(
        &device::figure(f.kit.mood, light, 0.032 * k),
        tail - Vec3::Z * 0.0125 * k,
        Quat::from_rotation_y(PI),
    );
    if f.ornateness == OrnatenessTier::Ornate {
        // Flags along the rails and the stays, and a lifebelt.
        let coats = [strong, light, stock::LIME];
        for s in [-1.0f32, 1.0] {
            let [a, b] = [at(s * edge, 0.970) + up, at(s * edge, 0.105) + up];
            let flags = sky_loads::bunting(&coats, a, b, 0.012 * k, 6, Vec3::X * s);
            w.put(&flags, Vec3::X * s * 0.0045 * k, Quat::IDENTITY);
        }
    }
    if f.ornateness != OrnatenessTier::Plain {
        // Ballast bags under the bearers' ends, clear of the keel.
        let bag = sky_loads::sandbag(stock::HEMP).scaled(0.62 * k);
        for s in [-1.0f32, 1.0] {
            for t in [0.30f32, 0.60] {
                w.put(
                    &bag,
                    at(s * (BALCONY_HALF - 0.001), t) - Vec3::Y * 0.004 * k,
                    Quat::IDENTITY,
                );
            }
        }
    }
}

/// The goods of her errand on the balcony.
fn stow(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let [strong, light] = World::of(f.kit).pair();
    let wood = Coat::new([0.30, 0.17, 0.08], 0.80);
    let boards = load::Kit {
        wood,
        pale: Coat::new([0.50, 0.35, 0.20], 0.80),
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    let mut put = |what: Work, [x, t]: [f32; 2], turn: f32, by: f32| {
        w.put(
            &what.scaled(k * by),
            on_balcony(f, x, t) - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    match f.kit.errand {
        SkyErrand::Outing => {
            put(
                sky_loads::tea_table(strong, stock::LIME),
                [0.060, 0.66],
                0.5,
                0.72,
            );
            put(sky_loads::hamper(), [-0.052, 0.76], PI, 0.72);
            put(sky_loads::dog(light), [-0.050, 0.36], PI, 0.85);
        }
        SkyErrand::Post => {
            put(sky_loads::mail_sack(strong), [-0.060, 0.74], PI, 0.80);
            put(sky_loads::mail_sack(light), [0.058, 0.52], 2.5, 0.76);
            put(sky_loads::parcels(strong), [0.056, 0.82], PI, 0.62);
        }
        SkyErrand::Survey => {
            put(sky_loads::camera(wood), [0.0, 0.72], PI, 1.0);
            put(sky_loads::charts(wood), [-0.070, 0.38], 0.0, 0.80);
        }
        SkyErrand::Freight => {
            put(
                load::crate_of_fruit(&boards),
                [-0.050, 0.78],
                FRAC_PI_2,
                0.72,
            );
            put(
                load::crate_of_fruit(&boards),
                [0.064, 0.70],
                0.1 + FRAC_PI_2,
                0.66,
            );
            put(load::goose(), [0.0, 0.36], PI, 0.80);
        }
        SkyErrand::Idle => {
            put(sky_loads::cat_bed(strong), [0.0, 0.70], 0.4, 0.86);
            put(ropework::coil(0.040, 1.0), [0.074, 0.34], 0.0, 1.0);
            put(load::herbs(0.08), [-0.080, 0.36], 0.4, 0.8);
        }
    }
}
