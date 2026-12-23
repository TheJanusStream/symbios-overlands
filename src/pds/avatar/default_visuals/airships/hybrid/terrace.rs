//! All that is drawn about the hybrid's cabin and her back: the bars of her
//! windows, her door, the lacing at her fins, the rings of her fans, and the
//! terrace in the valley between her two crowns, where her world keeps what
//! it loves and the goods of her errand stand in the open.
//!
//! Measures are the prototype's metres times `k`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::{
    Coat, UPRIGHT, Work, along, device, faced, fp4, load, ropework, sky_loads, stock,
};
use super::super::canvas::Canvas;
use super::super::kit::{SkyErrand, SkyKit};
use super::super::{HullPlan, HybridColours};
use super::murals::World;
use super::{CAB_FLAT, CAB_RES, CAB_SAMPLES, DUCT_LEN, DUCT_R, FIN_X, cab_points, fan_places};

/// The terrace: from and to (shares of her length), its half breadth, how
/// far under her crown its floor is, and its rail's height (m, prototype
/// frame).
const TERRACE: [f32; 2] = [0.285, 0.565];
const TERRACE_HALF: f32 = 0.118;
const TERRACE_DROP: f32 = 0.016;
const RAIL: f32 = 0.056;
const BEDDED: f32 = 0.004;

const LEAF: Coat = Coat::new([0.07, 0.24, 0.05], 0.90);
const EARTH: Coat = Coat::new([0.10, 0.055, 0.030], 0.95);
const CLAY: Coat = Coat::new([0.50, 0.18, 0.08], 0.85);
const WHITE: Coat = Coat::new([0.78, 0.76, 0.70], 0.45);
const ROCK: Coat = Coat::new([0.13, 0.15, 0.14], 0.70);
const GLYPH: Coat = Coat::new([0.52, 0.66, 0.24], 0.50);

/// What her fittings are drawn from.
pub(super) struct Fit<'a> {
    pub(super) plan: &'a HullPlan,
    pub(super) kit: &'a SkyKit,
    pub(super) c: &'a HybridColours,
    pub(super) ornateness: OrnatenessTier,
}

/// Her fittings in two drawings: what belongs to the ship, and the terrace
/// with all that stands on it.
pub(super) fn all(f: &Fit, lobes: &[(f32, Canvas)]) -> Vec<Work> {
    let mut ship = Work::new();
    cabin(&mut ship, f);
    rings(&mut ship, f);
    lacing(&mut ship, f, lobes);
    let mut top = Work::new();
    terrace(&mut top, f);
    world(&mut top, f);
    stow(&mut top, f);
    vec![ship, top]
}

/// Bars over the lit windows and the glass nose, a door with its step, and
/// a trim line right along her.
fn cabin(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let squash = Vec3::new(CAB_FLAT, 1.0, 1.0);
    let skin = Canvas::squashed(&cab_points(f.plan, 0.0), [CAB_RES, CAB_SAMPLES], k, squash);
    let long = skin.length();
    let bar = Coat::like(&f.c.cabin).shade(0.5);
    let trim = Coat::like(&f.c.stripe);
    let turn = |side: f32, run: f32, deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        skin.facing(run, Vec3::new(side * c, s, 0.0))
    };
    for side in [-1.0f32, 1.0] {
        for t in [0.352f32, 0.480, 0.608] {
            let run = t * long;
            let ends = [turn(side, run, 6.0), turn(side, run, 36.0)];
            skin.rope(w, bar, [[ends[0], run], [ends[1], run]], 3, 0.0050 * k);
        }
        for (deg, coat, r) in [(6.0f32, bar, 0.0052f32), (-14.0, trim, 0.0066)] {
            let [a, b] = [0.20 * long, 0.76 * long];
            skin.rope(
                w,
                coat,
                [[turn(side, a, deg), a], [turn(side, b, deg), b]],
                5,
                r * k,
            );
        }
        // The frames of the glass nose.
        for deg in [20.0f32, 58.0] {
            let [a, b] = [0.018 * long, 0.18 * long];
            let at = turn(side, b, deg);
            skin.rope(w, bar, [[at, a], [at, b]], 4, 0.0050 * k);
        }
        // The door's joints, its grip and its step.
        let [fore, aft] = [0.475 * long, 0.575 * long];
        for run in [fore, aft] {
            let ends = [turn(side, run, 2.0), turn(side, run, -48.0)];
            skin.rope(w, bar, [[ends[0], run], [ends[1], run]], 3, 0.0036 * k);
        }
        let (at, out) = skin.at([turn(side, aft, -6.0), aft - 0.024 * k], 0.003 * k);
        w.block_turned(
            stock::BRASS,
            [0.026 * k, 0.008 * k, 0.010 * k],
            at.to_array(),
            faced(Vec3::Y, out),
        );
        let (at, _) = skin.at([turn(side, fore, -50.0), (fore + aft) / 2.0], 0.012 * k);
        w.block(bar, [0.060 * k, 0.010 * k, 0.070 * k], at.to_array());
    }
    let ring: Vec<f32> = (0..=6).map(|i| i as f32 / 6.0 * PI).collect();
    let run = 0.18 * long;
    for pair in ring.windows(2) {
        let on = |a: f32| skin.facing(run, Vec3::new(a.cos(), a.sin(), 0.0));
        skin.rope(
            w,
            bar,
            [[on(pair[0]), run], [on(pair[1]), run]],
            1,
            0.0052 * k,
        );
    }
}

/// A ring in the owner's colour round either lip of every duct, and three
/// stays' feet on it.
fn rings(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let trim = Coat::like(&f.c.stripe);
    for at in fan_places(f.plan) {
        for s in [-1.0f32, 1.0] {
            let z = s * (DUCT_LEN / 2.0 - 0.001) * k;
            let mut ring = Work::new();
            ring.annulus(trim, [(DUCT_R - 0.004) * k, 0.010 * k, 0.012 * k], 24, 0.0);
            w.put(&ring, Vec3::from(at) + Vec3::Z * z, Quat::IDENTITY);
        }
    }
}

/// Lacing along the root of every fin, and two handling lines in a bight
/// under her bow.
fn lacing(w: &mut Work, f: &Fit, lobes: &[(f32, Canvas)]) {
    let k = f.plan.len(1.0);
    let lace = Coat::like(&f.c.stripe);
    let zc = f.plan.z(FIN_X);
    for (side, canvas) in lobes {
        for deg in [side * -25.0, side * -120.0] {
            let out = Quat::from_rotation_z(f32::to_radians(deg)) * Vec3::Y;
            let ends = [zc + 0.17 * k, zc - 0.15 * k];
            let runs = ends.map(|z| canvas.run_at(|p| z - p.z));
            for s in [-1.0f32, 1.0] {
                let at = |run: f32| {
                    let off = 0.042 * k / canvas.radius(run).max(0.05 * k);
                    canvas.facing(run, Quat::from_rotation_z(s * off) * out)
                };
                canvas.rope(
                    w,
                    lace,
                    [[at(runs[0]), runs[0]], [at(runs[1]), runs[1]]],
                    5,
                    0.0056 * k,
                );
            }
        }
        // From the lobe's shoulder to its flank under the bow.
        let on = |x: f32, deg: f32| {
            let run = canvas.run_at(|p| f.plan.z(x) - p.z);
            let (s, c) = deg.to_radians().sin_cos();
            canvas
                .at([canvas.facing(run, Vec3::new(side * c, s, 0.0)), run], 0.0)
                .0
        };
        let [a, b] = [on(0.045, -20.0), on(0.24, -42.0)];
        let path = ropework::slack(a, b, 0.085 * k, 5);
        let out = Vec3::X * *side * 0.035 * k;
        let path: Vec<Vec3> = path
            .iter()
            .enumerate()
            .map(|(i, p)| *p + out * (PI * i as f32 / 5.0).sin())
            .collect();
        w.line(stock::HEMP, &path, 0.0052 * k);
        for p in [a, b] {
            w.block(stock::IRON, [0.024 * k; 3], p.to_array());
        }
    }
}

/// The point `x` across and `t` of the way aft on the terrace's floor.
fn on_terrace(f: &Fit, x: f32, t: f32) -> Vec3 {
    let k = f.plan.len(1.0);
    let share = TERRACE[0] + (TERRACE[1] - TERRACE[0]) * t;
    Vec3::new(x * k, f.plan.girth() - TERRACE_DROP * k, f.plan.z(share))
}

/// The terrace: boards across the valley on two bearers let into her
/// crowns, a rail on posts, and a ladder's head at its after end.
fn terrace(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let body = Coat::like(&f.c.cabin);
    let dark = body.shade(0.5);
    let trim = Coat::like(&f.c.stripe);
    let pale = Coat::new([0.46, 0.33, 0.20], 0.80);
    let at = |x: f32, t: f32| on_terrace(f, x, t);
    let long = (at(0.0, 0.0) - at(0.0, 1.0)).z;
    for s in [-1.0f32, 1.0] {
        let p = at(s * TERRACE_HALF * 0.86, 0.5) - Vec3::Y * 0.022 * k;
        w.block(dark, [0.020 * k, 0.034 * k, long], p.to_array());
    }
    const BOARDS: usize = 13;
    for i in 0..BOARDS {
        let p = at(0.0, (i as f32 + 0.5) / BOARDS as f32) - Vec3::Y * 0.006 * k;
        let deep = long / BOARDS as f32 * 0.86;
        w.block(
            pale,
            [2.0 * TERRACE_HALF * k, 0.012 * k, deep],
            p.to_array(),
        );
    }
    let edge = TERRACE_HALF - 0.008;
    let up = Vec3::Y * RAIL * k;
    // One rail, set up on either side.
    let mut rail = Work::new();
    for i in 0..6 {
        let foot = at(0.0, 0.015 + 0.194 * i as f32);
        rail.line(dark, &[foot - Vec3::Y * 0.008 * k, foot + up], 0.0050 * k);
    }
    let run = [0.015, 0.985].map(|t| at(0.0, t));
    rail.line(trim, &run.map(|p| p + up), 0.0070 * k);
    rail.line(dark, &run.map(|p| p + up * 0.5), 0.0034 * k);
    for s in [-1.0f32, 1.0] {
        w.put(&rail, Vec3::X * s * edge * k, Quat::IDENTITY);
    }
    let fore = [at(-edge, 0.015) + up, at(edge, 0.015) + up];
    w.line(trim, &fore, 0.0070 * k);
    let [strong, light] = World::of(f.kit).pair();
    if f.ornateness != OrnatenessTier::Plain {
        // A board with her world's figure on the fore rail, to both sides.
        let p = at(0.0, 0.015) + up * 0.62;
        w.block(strong, [0.096 * k, 0.062 * k, 0.010 * k], p.to_array());
        for s in [1.0f32, -1.0] {
            let turn = Quat::from_rotation_y(if s > 0.0 { 0.0 } else { PI });
            let figure = device::figure(f.kit.mood, light, 0.026 * k);
            w.put(&figure, p + Vec3::Z * s * 0.0065 * k, turn);
        }
    }
    if f.ornateness == OrnatenessTier::Ornate {
        let coats = [strong, light, stock::LIME];
        let [a, b] = run.map(|p| p + up);
        let flags = sky_loads::bunting(&coats, a, b, 0.004 * k, 13, Vec3::X);
        for s in [-1.0f32, 1.0] {
            w.put(&flags, Vec3::X * s * (edge + 0.010) * k, Quat::IDENTITY);
        }
    }
}

/// What her world keeps on the fore half of the terrace.
fn world(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let mut put = |what: Work, [x, t]: [f32; 2], turn: f32| {
        w.put(
            &what.scaled(k),
            on_terrace(f, x, t) - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    match World::of(f.kit) {
        World::Garden => {
            put(bed([CLAY, LEAF], 0.17, true), [-0.066, 0.24], 0.0);
            put(bed([CLAY, LEAF], 0.17, false), [0.066, 0.24], 0.0);
            put(load::lemon_tree(0.13, EARTH).scaled(0.85), [0.0, 0.46], 0.0);
        }
        World::Station => {
            put(dish(), [0.0, 0.20], 0.5);
            put(capsule(), [0.046, 0.42], 0.3);
        }
        World::Yard => {
            put(container([0.42, 0.10, 0.040]), [-0.050, 0.24], 0.0);
            put(container([0.05, 0.22, 0.27]), [0.050, 0.27], 0.0);
            put(container([0.74, 0.40, 0.040]), [0.0, 0.48], FRAC_PI_2);
        }
        World::Neon => put(stall(), [0.0, 0.28], 0.0),
        World::Elder => {
            for (x, t, high) in [
                (-0.056f32, 0.15f32, 0.110f32),
                (0.052, 0.22, 0.090),
                (-0.030, 0.40, 0.076),
            ] {
                put(standing(high), [x, t], x * 9.0);
            }
        }
    }
}

/// A long bed of clay, earth in it, and what grows there.
fn bed([clay, leaf]: [Coat; 2], long: f32, flowers: bool) -> Work {
    let mut w = Work::new();
    w.block(clay, [0.052, 0.034, long], [0.0, 0.017, 0.0])
        .block(EARTH, [0.042, 0.006, long - 0.012], [0.0, 0.034, 0.0]);
    let n = 5;
    for i in 0..n {
        let z = long * ((i as f32 + 0.5) / n as f32 - 0.5);
        let mut bush = Work::new();
        for j in 0..3 {
            let turn = Quat::from_rotation_y(TAU * j as f32 / 3.0 + i as f32)
                * Quat::from_rotation_x(0.55);
            let mut one = Work::new();
            one.block(leaf, [0.010, 0.040, 0.005], [0.0, 0.018, 0.0]);
            bush.put(&one, Vec3::ZERO, turn);
        }
        if flowers {
            let bloom = [
                Coat::new([0.90, 0.52, 0.05], 0.7),
                Coat::new([0.72, 0.06, 0.10], 0.7),
            ][i % 2];
            bush.drum(leaf, [0.003, 0.046], [0.0, 0.022, 0.0], UPRIGHT, 0.0)
                .drum(bloom, [0.013, 0.008], [0.0, 0.046, 0.0], UPRIGHT, 0.0)
                .drum(EARTH, [0.005, 0.008], [0.0, 0.050, 0.0], UPRIGHT, 0.0);
        } else {
            bush.block(CLAY, [0.012, 0.012, 0.012], [0.010, 0.020, 0.006]);
        }
        w.put(&bush, Vec3::new(0.0, 0.034, z), Quat::IDENTITY);
    }
    w
}

/// A dish on its yoke, looking up and ahead.
fn dish() -> Work {
    let mut w = Work::new();
    w.drum(stock::IRON, [0.034, 0.012], [0.0, 0.006, 0.0], UPRIGHT, 0.0)
        .drum(WHITE, [0.012, 0.052], [0.0, 0.036, 0.0], UPRIGHT, 0.25);
    let look = Vec3::new(0.0, 0.62, 0.78);
    let mut bowl = Work::new();
    bowl.drum(WHITE, [0.020, 0.012], [0.0, 0.002, 0.0], UPRIGHT, 0.0)
        // Wide mouth up: a frustum stood on its head.
        .drum(
            WHITE,
            [0.062, 0.022],
            [0.0, 0.016, 0.0],
            fp4(Quat::from_rotation_x(PI)),
            0.55,
        )
        .drum(
            Coat::new([0.86, 0.30, 0.04], 0.6),
            [0.064, 0.004],
            [0.0, 0.0265, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(
            WHITE.shade(0.55),
            [0.056, 0.003],
            [0.0, 0.0295, 0.0],
            UPRIGHT,
            0.0,
        );
    let tip = Vec3::new(0.0, 0.066, 0.0);
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0;
        let foot = Vec3::new(0.050 * a.cos(), 0.028, 0.050 * a.sin());
        bowl.rod(stock::IRON, foot.to_array(), tip.to_array(), 0.0026, 0.0);
    }
    bowl.block(stock::IRON, [0.013, 0.014, 0.013], tip.to_array());
    w.put(
        &bowl,
        Vec3::new(0.0, 0.060, 0.0),
        Quat::from_rotation_arc(Vec3::Y, look.normalize()),
    );
    w
}

/// A little capsule that has been somewhere, on its cradle.
fn capsule() -> Work {
    let mut w = Work::new();
    w.block(stock::IRON, [0.070, 0.010, 0.070], [0.0, 0.005, 0.0])
        .drum(
            stock::SHADE,
            [0.038, 0.010],
            [0.0, 0.015, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(WHITE, [0.037, 0.046], [0.0, 0.043, 0.0], UPRIGHT, 0.45)
        .drum(
            Coat::new([0.86, 0.30, 0.04], 0.6),
            [0.021, 0.010],
            [0.0, 0.070, 0.0],
            UPRIGHT,
            0.2,
        )
        .drum(
            stock::SHADE,
            [0.010, 0.012],
            [0.0, 0.044, 0.028],
            along(Vec3::new(0.0, 0.35, 1.0).normalize()),
            0.0,
        );
    w
}

/// A freight box with ribbed sides and doors.
fn container(rgb: [f32; 3]) -> Work {
    let coat = Coat::new(rgb, 0.60);
    let rib = coat.shade(0.62);
    let mut w = Work::new();
    w.block(coat, [0.076, 0.066, 0.156], [0.0, 0.034, 0.0]);
    for i in 0..5 {
        let z = 0.030 * (i as f32 - 2.0);
        w.block(rib, [0.080, 0.056, 0.008], [0.0, 0.034, z]);
    }
    for s in [-1.0f32, 1.0] {
        w.block(rib, [0.004, 0.058, 0.160], [0.0, 0.034, 0.0])
            .block(rib, [0.079, 0.007, 0.159], [0.0, 0.034 + s * 0.0305, 0.0]);
    }
    w
}

/// A noodle stall: a counter with a pot on it, two stools, a striped roof.
fn stall() -> Work {
    let violet = Coat::new([0.28, 0.05, 0.42], 0.60);
    let cyan = Coat::new([0.03, 0.58, 0.62], 0.60);
    let mut w = Work::new();
    w.block(violet, [0.150, 0.044, 0.044], [0.0, 0.022, 0.0])
        .block(stock::LIME, [0.160, 0.006, 0.054], [0.0, 0.047, 0.0])
        .drum(
            stock::IRON,
            [0.018, 0.018],
            [-0.040, 0.058, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(
            stock::BRASS,
            [0.019, 0.004],
            [-0.040, 0.068, 0.0],
            UPRIGHT,
            0.0,
        );
    for x in [0.010f32, 0.044] {
        w.drum(
            Coat::new([0.62, 0.05, 0.05], 0.6),
            [0.010, 0.010],
            [x, 0.054, 0.006],
            UPRIGHT,
            0.0,
        );
    }
    for s in [-1.0f32, 1.0] {
        for z in [-0.018f32, 0.018] {
            w.drum(
                stock::IRON,
                [0.003, 0.110],
                [s * 0.070, 0.055, z],
                UPRIGHT,
                0.0,
            );
        }
        w.drum(
            stock::IRON,
            [0.004, 0.026],
            [s * 0.034, 0.013, -0.050],
            UPRIGHT,
            0.0,
        )
        .drum(
            cyan,
            [0.013, 0.008],
            [s * 0.034, 0.028, -0.050],
            UPRIGHT,
            0.0,
        );
    }
    for i in 0..6 {
        let x = 0.028 * (i as f32 - 2.5);
        let coat = [cyan, stock::LIME][i % 2];
        w.block_turned(
            coat,
            [0.0285, 0.006, 0.096],
            [x, 0.110, -0.004],
            fp4(Quat::from_rotation_x(-0.16)),
        );
    }
    w
}

/// A standing stone, a groove and a dot on both its faces.
fn standing(high: f32) -> Work {
    let mut w = Work::new();
    w.stump(
        ROCK,
        [0.046, high, 0.028],
        [0.0, high / 2.0, 0.0],
        UPRIGHT,
        0.28,
    )
    .block(ROCK.shade(0.7), [0.062, 0.010, 0.044], [0.0, 0.005, 0.0]);
    for s in [-1.0f32, 1.0] {
        w.block(
            GLYPH,
            [0.006, high * 0.36, 0.004],
            [0.0, high * 0.32, s * 0.0125],
        )
        .block(GLYPH, [0.012, 0.012, 0.004], [0.0, high * 0.66, s * 0.0115]);
    }
    w
}

/// The goods of her errand on the after half.
fn stow(w: &mut Work, f: &Fit) {
    let k = f.plan.len(1.0);
    let [strong, light] = World::of(f.kit).pair();
    let wood = Coat::new([0.30, 0.17, 0.08], 0.80);
    let hide = Coat::new([0.34, 0.15, 0.05], 0.60);
    let boards = load::Kit {
        wood,
        pale: Coat::new([0.50, 0.35, 0.20], 0.80),
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    let mut put = |what: Work, [x, t]: [f32; 2], turn: f32, by: f32| {
        w.put(
            &what.scaled(k * by),
            on_terrace(f, x, t) - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    match f.kit.errand {
        SkyErrand::Outing => {
            put(
                sky_loads::tea_table(strong, stock::LIME),
                [-0.030, 0.70],
                0.5,
                0.78,
            );
            put(sky_loads::luggage(hide, light), [0.050, 0.86], 0.3, 0.70);
        }
        SkyErrand::Post => {
            put(sky_loads::mail_sack(strong), [-0.050, 0.68], 0.4, 0.84);
            put(sky_loads::mail_sack(light), [0.044, 0.74], 2.5, 0.80);
            put(sky_loads::parcels(strong), [-0.010, 0.90], 0.2, 0.70);
        }
        SkyErrand::Survey => {
            put(sky_loads::telescope(wood), [0.0, 0.70], 0.6, 0.62);
            put(sky_loads::charts(wood), [-0.060, 0.88], 0.0, 0.76);
        }
        SkyErrand::Freight => {
            put(load::barrel(&boards), [-0.050, 0.68], 0.0, 0.72);
            put(load::barrel(&boards), [0.048, 0.72], 0.6, 0.72);
            put(load::crate_of_fruit(&boards), [0.0, 0.89], 0.1, 0.72);
        }
        SkyErrand::Idle => {
            put(sky_loads::cat_bed(strong), [-0.024, 0.74], 0.5, 0.86);
            put(ropework::coil(0.042, 1.0), [0.068, 0.90], 0.0, 1.0);
        }
    }
}
