//! What an armoured car carries in peace: the sign on her flanks, the goods on
//! her side boards, her deck, and who sits on the cupola's lid.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::land_loads::{
    self as goods, BLUE, LEAF, RED, STRAW, YOLK, cut,
};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, fp4, load, stock};
use super::errand::ArmouredErrand;
use super::hull::{CASE_BASE, CASE_Z0, Slope};
use super::{Fit, NEAR, dressing, turret};

const WOOD: Coat = Coat::new([0.36, 0.20, 0.09], 0.85);
const SAND: Coat = Coat::new([0.56, 0.46, 0.29], 1.0);

fn kit() -> load::Kit {
    load::Kit {
        wood: WOOD,
        pale: SAND,
        dark: stock::SHADE,
        cloth: stock::LIME,
    }
}

/// The sign's station (of the length) and its length.
const SIGN: [f32; 2] = [-0.055, 0.145];

/// The sign on the flank `s`: a cream board with a picture of what she
/// brings, so that nobody has to read.
pub(super) fn sign(w: &mut Work, fit: &Fit, s: f32) {
    let l = fit.plan.length;
    let slope = Slope::of(fit.plan, s);
    let (long, high) = (SIGN[1] * l, slope.high() * 0.72);
    let mut board = Work::new();
    board
        .block(
            fit.p.flash,
            [long * 1.06, high * 1.12, 0.005 * l],
            [0.0, 0.0, 0.0],
        )
        .block(stock::LIME, [long, high, 0.008 * l], [0.0, 0.0, 0.0]);
    let mut picture = picture(fit.kit.errand, slope.fore());
    picture = picture.scaled(high);
    board.put(&picture, Vec3::Z * 0.0042 * l, Quat::IDENTITY);
    w.set(
        &board,
        slope.at(SIGN[0] * l, 0.58, 0.003 * l).to_array(),
        slope.turn(),
    );
}

/// The picture on a sign a metre high and two across, its front to `d` along
/// its own X.
fn picture(errand: ArmouredErrand, d: f32) -> Work {
    let mut w = Work::new();
    let t = 0.030;
    let axis = along(Vec3::Z);
    match errand {
        ArmouredErrand::Library => {
            // An open book.
            for e in [-1.0f32, 1.0] {
                cut(
                    &mut w,
                    BLUE,
                    &[
                        [0.0, -0.34],
                        [e * 0.74, -0.24],
                        [e * 0.74, 0.34],
                        [0.0, 0.24],
                    ],
                    0.0,
                );
                cut(
                    &mut w,
                    SAND.shade(1.5),
                    &[
                        [e * 0.02, -0.24],
                        [e * 0.66, -0.15],
                        [e * 0.66, 0.36],
                        [e * 0.02, 0.28],
                    ],
                    t,
                );
                for y in [0.18f32, 0.06, -0.06] {
                    w.block_turned(
                        stock::SHADE,
                        [0.44, 0.034, t],
                        [e * 0.33, y, t],
                        fp4(Quat::from_rotation_z(e * 0.13)),
                    );
                }
            }
        }
        ArmouredErrand::Bakery => {
            // A pretzel.
            let run = |a: f32| {
                let (x, y) = (0.52 * a.sin(), 0.38 * (2.0 * a + 0.5).cos());
                [d * x * (1.0 + 0.10 * (3.0 * a).cos()), y]
            };
            let path: Vec<[f32; 2]> = (0..=14)
                .map(|i| run(-PI + 0.42 + (TAU - 0.84) * i as f32 / 14.0))
                .collect();
            w.strap(WOOD.shade(1.2), &path, [0.13, 0.13], t * 2.0, t);
            for i in [2usize, 5, 7, 9, 12] {
                w.block(
                    stock::LIME,
                    [0.05, 0.05, t],
                    [path[i][0], path[i][1], t * 2.2],
                );
            }
        }
        ArmouredErrand::Flowers => {
            for (x, y, r, coat) in [
                (-0.50f32, 0.06f32, 0.26f32, RED),
                (0.04, 0.14, 0.32, YOLK),
                (0.56, 0.04, 0.25, BLUE),
            ] {
                let mut petal = Work::new();
                petal.block(coat, [r * 0.62, r * 0.72, t], [0.0, r * 0.62, 0.0]);
                let mut one = Work::new();
                one.dialled(&petal, 6)
                    .drum(SAND, [r * 0.34, t * 2.0], [0.0; 3], axis, 0.0);
                w.block(LEAF, [0.05, 0.50 + y, t], [d * x, -0.22 + y / 2.0, 0.0])
                    .put(&one, Vec3::new(d * x, y, t), Quat::from_rotation_z(d * x));
            }
        }
        ArmouredErrand::Bees => {
            // One bee, flying forward.
            w.drum(YOLK, [0.26, t], [-0.12 * d, -0.08, 0.0], axis, 0.0)
                .block(YOLK, [0.30, 0.52, t], [0.08 * d, -0.08, 0.0])
                .drum(
                    stock::SHADE,
                    [0.20, t * 1.4],
                    [0.36 * d, -0.04, 0.0],
                    axis,
                    0.0,
                );
            for x in [-0.20f32, 0.0, 0.18] {
                w.block(stock::SHADE, [0.075, 0.47, t], [x * d, -0.08, t * 0.6]);
            }
            for (x, turn) in [(-0.10f32, 0.5f32), (0.10, -0.2)] {
                w.drum(stock::HEMP, [0.15, t], [x * d, 0.30, t * 0.4], axis, 0.0)
                    .block_turned(
                        stock::HEMP,
                        [0.12, 0.24, t],
                        [x * d, 0.20, t * 0.3],
                        fp4(Quat::from_rotation_z(turn * d)),
                    );
            }
        }
        ArmouredErrand::Bagged => {
            // The print of a paw, which is all she has ever chased.
            w.drum(RED, [0.21, t], [0.0, -0.16, 0.0], axis, 0.0).block(
                RED,
                [0.50, 0.17, t],
                [0.0, -0.24, 0.0],
            );
            for (x, y) in [
                (-0.34f32, 0.08f32),
                (-0.13, 0.25),
                (0.13, 0.25),
                (0.34, 0.08),
            ] {
                w.drum(RED, [0.095, t], [x, y, 0.0], axis, 0.0);
            }
        }
        ArmouredErrand::Kept => {
            // A cup, and it is hot.
            cut(
                &mut w,
                BLUE,
                &[[-0.32, 0.06], [0.32, 0.06], [0.20, -0.30], [-0.20, -0.30]],
                0.0,
            );
            w.block(BLUE, [0.86, 0.07, t], [0.0, -0.36, 0.0]).annulus(
                BLUE,
                [0.13, 0.06, t],
                8,
                0.0,
            );
            let mut ear = Work::new();
            ear.annulus(BLUE, [0.12, 0.06, t], 8, 0.0);
            w.put(&ear, Vec3::new(0.36 * d, -0.08, 0.0), Quat::IDENTITY);
            for x in [-0.14f32, 0.12] {
                w.strap(
                    SAND.shade(0.6),
                    &[
                        [x, 0.12],
                        [x + 0.06, 0.22],
                        [x - 0.02, 0.31],
                        [x + 0.05, 0.42],
                    ]
                    .map(|[x, y]| [d * x, y]),
                    [0.055, 0.03],
                    t,
                    0.0,
                );
            }
        }
    }
    w
}

/// Everything of her errand that stands on her.
pub(super) fn load(w: &mut Work, fit: &Fit) {
    let (plan, p, k) = (fit.plan, fit.p, fit.k);
    let l = plan.length;
    let kit = kit();
    let (by, bx, _) = dressing::board(fit);
    let crown = plan.crown_at(0.0);
    let deck = Vec3::new(
        0.0,
        crown * CASE_BASE + 0.004 * l,
        (plan.tail_z() + plan.at(CASE_Z0)) * 0.5,
    );
    // The roof behind the turret, the step over that deck.
    let step = Vec3::new(0.0, crown, plan.at(CASE_Z0) + 0.058 * l);
    let (lid, wide) = turret::cupola_top(plan);
    let lid = lid + Vec3::Y * 0.007 * l;
    let set = |w: &mut Work, what: &Work, at: Vec3, turn: f32, by: f32| {
        w.put(
            &what.scaled(by * k),
            at - Vec3::Y * 0.003 * l,
            Quat::from_rotation_y(turn),
        );
    };
    // What stands on the side boards, looking out, `n` a side.
    let along_boards = |w: &mut Work, what: &[Work], n: usize, by_: f32| {
        for s in [-1.0f32, 1.0] {
            for i in 0..n {
                let z = ((i as f32 + 0.5) / n as f32 - 0.5) * 0.400 * l;
                set(
                    w,
                    &what[(i + usize::from(s > 0.0)) % what.len()],
                    Vec3::new(s * bx, by, z),
                    s * FRAC_PI_2,
                    by_,
                );
            }
        }
    };
    match fit.kit.errand {
        ArmouredErrand::Library => {
            // Her shelves open aft, and the step has more on it.
            set(w, &goods::bookcase(&kit, 0.56, 2), deck, PI, 1.0);
            for x in [-0.052f32, 0.052] {
                set(w, &goods::bookpile(), step + Vec3::X * x * l, x * 9.0, 1.0);
            }
            along_boards(
                w,
                &[goods::bookpile(), load::chest(&kit).scaled(0.8)],
                4,
                1.0,
            );
            set(w, &goods::owl(&kit), lid, PI - 0.4, 1.6);
        }
        ArmouredErrand::Bakery => {
            for (x, turn) in [(-0.098f32, 0.3f32), (0.0, 1.4), (0.098, 2.0)] {
                set(
                    w,
                    &goods::baguettes(&kit),
                    deck + Vec3::X * x * l,
                    turn,
                    1.0,
                );
            }
            set(w, &goods::tray(&kit, 0.50), step, 0.0, 1.0);
            along_boards(w, &[goods::tray(&kit, 0.36)], 3, 1.0);
            set(
                w,
                &goods::bakers_hat(0.90 * wide / k),
                lid - Vec3::Y * 0.010 * l,
                0.0,
                1.0,
            );
        }
        ArmouredErrand::Flowers => {
            for (x, h) in [
                (-0.110f32, 0.40f32),
                (-0.036, 0.52),
                (0.040, 0.44),
                (0.112, 0.36),
            ] {
                set(
                    w,
                    &goods::sunflower(RED.shade(1.1), h),
                    deck + Vec3::X * x * l,
                    PI,
                    1.0,
                );
            }
            set(w, &goods::flower_box(WOOD, 0.52), step, PI, 1.0);
            along_boards(w, &[goods::flower_box(WOOD, 0.36)], 3, 1.0);
            set(w, &load::lemon_tree(0.34, WOOD), lid, 0.0, 1.0);
        }
        ArmouredErrand::Bees => {
            set(
                w,
                &goods::hive(),
                deck + Vec3::new(-0.066 * l, 0.0, 0.0),
                PI,
                1.25,
            );
            set(
                w,
                &goods::hive(),
                deck + Vec3::new(0.070 * l, 0.0, 0.0),
                PI - 0.2,
                1.05,
            );
            for i in 0..5 {
                let x = (i as f32 - 2.0) * 0.036 * l;
                set(
                    w,
                    &goods::jar([RED, stock::LIME][i % 2]),
                    step + Vec3::X * x,
                    0.0,
                    1.0,
                );
            }
            along_boards(
                w,
                &[
                    goods::jar(RED),
                    goods::flower_box(WOOD, 0.20),
                    goods::jar(stock::LIME),
                ],
                6,
                1.05,
            );
            set(w, &goods::straw_hat(1.25 * wide / k, RED), lid, 0.5, 1.0);
        }
        ArmouredErrand::Bagged => {
            // Bags round the back of the turret, two high, and on the boards.
            let (z, r, roof) = turret::ring(plan);
            let bag = goods::sandbag(SAND, 0.230);
            for (row, n) in [(0usize, 5usize), (1, 4)] {
                for i in 0..n {
                    let a = PI + (i as f32 - (n - 1) as f32 / 2.0) * 0.60;
                    let out = r * 1.10 + 0.020 * l - 0.006 * l * row as f32;
                    let x = a.sin() * out;
                    let y = roof + 0.060 * k * row as f32;
                    if x.abs() < 0.105 * l {
                        set(w, &bag, Vec3::new(x, y, z + a.cos() * out), a, 1.0);
                    }
                }
            }
            for (i, x) in [(0usize, -0.078f32), (1, 0.0), (2, 0.078)] {
                set(
                    w,
                    &bag,
                    deck + Vec3::new(x * l, 0.0, 0.020 * l),
                    0.06 * i as f32,
                    1.0,
                );
            }
            for x in [-0.040f32, 0.040] {
                set(
                    w,
                    &bag,
                    deck + Vec3::new(x * l, 0.062 * k, 0.020 * l),
                    0.0,
                    1.0,
                );
            }
            net(w, fit, deck, step);
            along_boards(w, &[bag], 4, 1.0);
            set(w, &goods::helmet(0.92 * wide / k), lid, 0.0, 1.0);
        }
        ArmouredErrand::Kept => {
            let table = deck + Vec3::new(-0.060 * l, 0.0, 0.0);
            set(w, &goods::tea(0.52, [stock::LIME, RED]), table, 0.0, 1.0);
            set(
                w,
                &load::cat(),
                deck + Vec3::new(0.095 * l, 0.0, 0.0),
                0.7,
                1.5,
            );
            set(
                w,
                &goods::chair(&kit),
                step + Vec3::new(0.040 * l, 0.0, -0.004 * l),
                PI,
                0.9,
            );
            set(
                w,
                &goods::bucket(&kit),
                Vec3::new(NEAR * bx, by, 0.140 * l),
                0.0,
                1.0,
            );
            set(
                w,
                &goods::kettle(RED).scaled(1.0),
                Vec3::new(-NEAR * bx, by + 0.128 * k, 0.120 * l),
                0.4,
                1.0,
            );
            set(w, &goods::hen(STRAW), lid, PI + 0.5, 1.5);
        }
    }
    // A mast at the turret's far quarter, bent by the wind, with whatever is
    // dearest to her on it.
    if fit.o != OrnatenessTier::Plain {
        let (z, r, _) = turret::ring(plan);
        let (top, _) = turret::roof(plan);
        let foot = Vec3::new(-NEAR * r * 0.52, top.y - 0.004 * l, z - r * 0.52);
        let h = 0.190 * l;
        w.cane(
            p.arm,
            &[
                [foot.x, foot.y, foot.z, 0.0060 * l],
                [foot.x, foot.y + h * 0.55, foot.z - 0.006 * l, 0.0042 * l],
                [foot.x, foot.y + h, foot.z - 0.028 * l, 0.0030 * l],
            ],
        )
        .drum(
            p.arm,
            [0.012 * l, 0.016 * l],
            [foot.x, foot.y + 0.006 * l, foot.z],
            UPRIGHT,
            0.0,
        );
        for (i, coat) in [p.flash, stock::LIME, p.flash].into_iter().enumerate() {
            let t = 0.92 - 0.12 * i as f32;
            let at = foot + Vec3::new(0.0, h * t, -0.028 * l * t * t);
            w.put(
                &super::super::super::craftwork::flag::streaming(
                    coat,
                    [(0.090 - 0.014 * i as f32) * l, 0.017 * l],
                    0.5,
                    3,
                ),
                at,
                Quat::from_rotation_y(0.18 * (i as f32 - 1.0)),
            );
        }
    }
}

/// A net over the step and down to the deck, with leaves in it.
fn net(w: &mut Work, fit: &Fit, deck: Vec3, step: Vec3) {
    let l = fit.plan.length;
    let green = Coat::new([0.14, 0.17, 0.07], 0.95);
    let half = 0.128 * l;
    let edge = Vec3::new(
        0.0,
        fit.plan.crown_at(0.0) + 0.034 * l,
        fit.plan.at(CASE_Z0) - 0.006 * l,
    );
    let low = Vec3::new(0.0, deck.y + 0.004 * l, fit.plan.tail_z() + 0.004 * l);
    let high = Vec3::new(0.0, step.y + 0.002 * l, step.z + 0.010 * l);
    let on = |x: f32, t: f32| {
        let p = if t < 0.5 {
            high.lerp(edge, t * 2.0)
        } else {
            edge.lerp(low, t * 2.0 - 1.0)
        };
        p + Vec3::X * x * half
    };
    for i in 0..=6 {
        let x = i as f32 / 3.0 - 1.0;
        w.line(green, &[on(x, 0.0), on(x, 0.5), on(x, 1.0)], 0.0030 * l);
    }
    for j in 0..=5 {
        let t = j as f32 / 5.0;
        w.line(green, &[on(-1.0, t), on(1.0, t)], 0.0030 * l);
    }
    for i in 0..18 {
        let x = (i as f32 * 0.618).fract() * 2.0 - 1.0;
        let t = ((i % 6) as f32) / 5.0;
        let at = on(x * 0.96, t);
        w.block_turned(
            [LEAF, green, LEAF.shade(1.6)][i % 3],
            [0.036 * l, 0.005 * l, 0.026 * l],
            at.to_array(),
            fp4(Quat::from_rotation_y(i as f32) * Quat::from_rotation_x(0.35)),
        );
    }
}
