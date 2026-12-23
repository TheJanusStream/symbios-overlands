//! What she is out with: on her ramp, where whoever flies behind her looks
//! straight into it, in her hold, where it looks out at her windows, and
//! along her sides, where one sees it from ahead.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{
    BLOOMS, GAY, LEAF, awning, bale, bass_drum, bunting, calf, case, churn, deck_chair, flowers,
    music_stand, sheep, snare, sofa, standard_lamp, stores, suitcase, tea_table, tuba,
};
use super::super::super::craftwork::{UPRIGHT, Work, along, device, load, stock};
use super::super::sortie::Sortie;
use super::cabin::{ROOF_END, cabin_flank};
use super::gear::{SPONSON_HALF, sponson_middle};
use super::hold::{in_hold, on_ramp, ramp_turn};
use super::{Fit, cabin_section};

/// How far a load is let into the grating it is lashed to (m).
const BEDDED: f32 = 0.006;

/// What is lashed along the top of each sponson, small and the same on both
/// sides: from ahead her ramp is out of sight.
fn along_her_sides(w: &mut Work, f: &Fit) {
    let k = f.k;
    let (x, y) = sponson_middle(f.plan);
    let ahead = along(Vec3::Z);
    for side in [1.0f32, -1.0] {
        let on = |z: f32, up: f32| {
            let foot = f.v(side * (x + 0.016), y + SPONSON_HALF[1] + 0.004, z);
            foot + Vec3::Y * (up * k - BEDDED)
        };
        match f.out.sortie {
            // Two carpets, one behind the other.
            Sortie::Removal => {
                for (z, coat) in [(0.05f32, GAY[1]), (-0.27, GAY[0])] {
                    let at = on(z, 0.038);
                    w.drum(coat, [0.038 * k, 0.29 * k], at.to_array(), ahead, 0.0);
                    for e in [-0.085f32, 0.085] {
                        let at = at + Vec3::Z * e * k;
                        w.drum(
                            stock::HEMP,
                            [0.042 * k, 0.016 * k],
                            at.to_array(),
                            ahead,
                            0.0,
                        );
                    }
                }
            }
            Sortie::Livestock => {
                for z in [0.07f32, -0.14, -0.35] {
                    let one = bale(f.p.dark).scaled(0.95 * k);
                    w.put(&one, on(z, 0.0), Quat::from_rotation_y(FRAC_PI_2));
                }
            }
            // Cheeses, in their yellow and their red wax.
            Sortie::Market => {
                for (i, z) in [0.12f32, 0.01, -0.10, -0.21, -0.32].into_iter().enumerate() {
                    let coat = [GAY[0], GAY[2]][i % 2];
                    let tall = [0.050f32, 0.036][i % 2];
                    w.drum(
                        coat,
                        [0.046 * k, tall * k],
                        on(z, tall / 2.0).to_array(),
                        UPRIGHT,
                        0.08,
                    );
                }
            }
            // The side drums.
            Sortie::Band => {
                for (z, coat) in [(0.06f32, GAY[2]), (-0.22, GAY[1])] {
                    let r = 0.050;
                    for (coat, r, tall, up) in [
                        (coat, r, 0.072, 0.036f32),
                        (stock::BRASS, r + 0.004, 0.012, 0.010),
                        (stock::BRASS, r + 0.004, 0.012, 0.066),
                        (stock::LIME, r - 0.003, 0.012, 0.070),
                    ] {
                        w.drum(coat, [r * k, tall * k], on(z, up).to_array(), UPRIGHT, 0.0);
                    }
                }
            }
            // A flower box under her windows.
            _ => {
                w.block(
                    stock::CORK,
                    [0.072 * k, 0.046 * k, 0.54 * k],
                    on(-0.10, 0.023).to_array(),
                )
                .block(
                    LEAF,
                    [0.080 * k, 0.034 * k, 0.51 * k],
                    on(-0.10, 0.058).to_array(),
                );
                for i in 0..5 {
                    let z = -0.10 + 0.105 * (i as f32 - 2.0);
                    w.drum(
                        BLOOMS[i % 2],
                        [0.030 * k, 0.030 * k],
                        on(z, 0.084).to_array(),
                        UPRIGHT,
                        0.4,
                    );
                }
            }
        }
    }
}

pub(super) fn stow(w: &mut Work, f: &Fit) {
    along_her_sides(w, f);
    let (k, room) = (f.k, f.room);
    let turned = Quat::from_rotation_y;
    let kit = stores(&f.p.cabin);
    // What stands on the ramp leans with it; its front is to `+Z`, and hers
    // is ahead, so what looks out at the back is turned round.
    let ramp = |w: &mut Work, one: &Work, by: f32, x: f32, out: f32, turn: f32| {
        w.put(
            &one.scaled(by),
            on_ramp(f, x, out),
            ramp_turn() * turned(turn),
        );
    };
    let hold = |w: &mut Work, one: &Work, by: f32, x: f32, z: f32, turn: f32| {
        w.put(&one.scaled(by), in_hold(f, x, z), turned(turn));
    };
    match f.out.sortie {
        Sortie::Removal => {
            let plush = sofa(GAY[3], GAY[0], stock::CORK, 0.250);
            ramp(w, &plush, 1.15 * room, -0.16, 0.56, PI);
            let lamp = standard_lamp(stock::CORK, GAY[2], 0.360);
            ramp(w, &lamp, k, 0.76, 0.40, 0.0);
            // A carpet along the other side, rolled and tied.
            let at = in_hold(f, 0.62, -0.62) + Vec3::Y * 0.040 * k;
            let ahead = along(Vec3::Z);
            w.drum(
                GAY[2].shade(0.8),
                [0.038 * k, 0.46 * k],
                at.to_array(),
                ahead,
                0.0,
            );
            for z in [-0.12f32, 0.12] {
                let p = at + Vec3::Z * z * k;
                w.drum(
                    stock::HEMP,
                    [0.041 * k, 0.018 * k],
                    p.to_array(),
                    ahead,
                    0.0,
                );
            }
            hold(w, &load::chest(&kit), 1.25 * k, -0.40, -0.66, 0.1);
            hold(w, &load::lemon_tree(0.300, stock::CORK), k, 0.45, 0.36, 0.0);
            hold(w, &load::chest(&kit), 1.25 * k, 0.40, 0.10, -0.1);
            hold(w, &load::barrel(&kit), k, -0.45, -0.18, 0.0);
            w.put(
                &load::cat().scaled(1.25 * room),
                on_ramp(f, -0.44, 0.60) + Vec3::Y * 0.104 * room,
                ramp_turn() * turned(2.0),
            );
        }
        Sortie::Livestock => {
            let brown = f.p.cabin.hide;
            ramp(w, &calf(brown, f.p.dark), 1.35 * k, -0.26, 0.30, PI - 0.25);
            let can = churn(f.p.metal, f.p.accent);
            for (x, out) in [(0.72f32, 0.74f32), (0.70, 0.50), (0.30, 0.78)] {
                ramp(w, &can, k, x, out, 0.3 + x);
            }
            hold(w, &sheep(stock::SHADE), 1.45 * k, 0.30, 0.10, FRAC_PI_2);
            hold(
                w,
                &calf(f.p.dark, f.p.dark),
                1.15 * k,
                -0.30,
                0.36,
                -FRAC_PI_2,
            );
            for (x, z) in [(-0.40f32, -0.42f32), (0.42, -0.40), (0.42, -0.68)] {
                hold(w, &bale(f.p.dark), 1.1 * k, x, z, 0.1);
            }
        }
        Sortie::Market => {
            // Her awning over the back, from one jaw to the other.
            let (cy, _, h) = cabin_section(f.plan);
            let y = cy + 0.46 * h;
            let half = cabin_flank(f.plan, y, ROOF_END + 0.01);
            let coats = [f.p.accent.clear_of(stock::LIME, GAY[1]), stock::LIME];
            let cloth = awning(coats, 2.0 * f.plan.len(half), [0.150 * k, 0.050 * k], 7);
            w.put(&cloth, f.v(0.0, y, ROOF_END + 0.004), turned(PI));
            let fruit = load::crate_of_fruit(&kit);
            for (x, out) in [(-0.50f32, 0.80f32), (0.50, 0.80)] {
                ramp(w, &fruit, 1.05 * k, x, out, 0.0);
            }
            // The second row stands higher, on a box.
            let hinge = on_ramp(f, 0.0, 0.36);
            w.put(
                &{
                    let mut step = Work::new();
                    step.block(
                        kit.wood,
                        [0.360 * k, 0.080 * k, 0.130 * k],
                        [0.0, 0.040 * k, 0.0],
                    );
                    step
                },
                hinge,
                ramp_turn(),
            );
            let up = ramp_turn() * Vec3::Y * 0.077 * k;
            w.put(
                &load::fish().scaled(0.95 * k),
                on_ramp(f, -0.55, 0.36) + up,
                turned(0.0),
            )
            .put(
                &load::linen().scaled(0.85 * k),
                on_ramp(f, 0.02, 0.36) + up,
                turned(0.4),
            )
            .put(
                &flowers(f.p.metal, BLOOMS[1], 0.070).scaled(1.2 * k),
                on_ramp(f, 0.58, 0.36) + up,
                turned(0.0),
            );
            hold(w, &load::barrel(&kit), k, 0.45, -0.42, 0.0);
            hold(w, &load::barrel(&kit), k, -0.45, 0.10, 0.0);
            hold(
                w,
                &load::lemon_tree(0.300, stock::CORK),
                k,
                -0.45,
                0.36,
                0.0,
            );
            hold(w, &load::herbs(0.160), 1.3 * k, 0.45, 0.10, 0.0);
        }
        Sortie::Band => {
            let mark = device::figure(
                f.out.mood,
                device::worn(
                    f.out.mood,
                    f.p.accent.clear_of(stock::LIME, f.p.dark),
                    stock::LIME,
                ),
                0.066,
            );
            let drum = bass_drum(GAY[2], stock::BRASS, &mark, 0.108);
            ramp(w, &drum, 1.15 * k, -0.34, 0.56, 0.35);
            ramp(
                w,
                &tuba(stock::BRASS, f.p.dark, 0.300),
                k,
                0.56,
                0.58,
                PI + 0.4,
            );
            ramp(w, &music_stand(f.p.dark, 0.240), k, 0.46, 0.18, PI);
            hold(w, &snare(GAY[1], 0.080), 1.2 * k, -0.35, -0.66, 0.0);
            hold(w, &tuba(stock::BRASS, f.p.dark, 0.300), k, 0.35, 0.36, 0.3);
            hold(
                w,
                &case(f.p.dark, stock::BRASS, f.p.metal),
                1.5 * k,
                0.45,
                -0.42,
                0.2,
            );
            hold(
                w,
                &bass_drum(GAY[1], stock::BRASS, &mark, 0.100),
                k,
                -0.25,
                0.10,
                FRAC_PI_2,
            );
        }
        // Tea on the ramp: a table laid, two chairs, and flags over it.
        _ => {
            ramp(
                w,
                &tea_table(stock::LIME, f.p.metal),
                1.10 * k,
                0.0,
                0.52,
                0.3,
            );
            let sling = [f.p.accent.clear_of(stock::LIME, GAY[1]), stock::LIME];
            let chair = deck_chair(stock::CORK, sling);
            ramp(w, &chair, k, 0.66, 0.50, -FRAC_PI_2 - 0.5);
            ramp(w, &chair, k, -0.66, 0.50, FRAC_PI_2 + 0.5);
            let (cy, _, h) = cabin_section(f.plan);
            let z = ROOF_END + 0.006;
            let y = cy + 0.60 * h;
            let half = cabin_flank(f.plan, y, z);
            let path: Vec<Vec3> = (0..=6)
                .map(|i| {
                    let t = i as f32 / 3.0 - 1.0;
                    f.v(t * half, y - 0.045 * (1.0 - t * t), z)
                })
                .collect();
            w.put(
                &bunting(&[GAY[0], f.p.accent, stock::LIME], &path, 0.052 * k),
                Vec3::ZERO,
                Quat::IDENTITY,
            );
            let bag = suitcase(GAY[1], stock::CORK, stock::BRASS);
            hold(w, &bag, 1.3 * k, -0.40, -0.66, 0.2);
            hold(w, &load::lemon_tree(0.300, stock::CORK), k, 0.45, 0.10, 0.0);
            hold(
                w,
                &load::lemon_tree(0.290, stock::CORK),
                k,
                -0.45,
                0.36,
                0.0,
            );
            hold(
                w,
                &flowers(f.p.metal, BLOOMS[0], 0.110),
                1.3 * k,
                -0.45,
                -0.18,
                0.0,
            );
        }
    }
}
