//! What she is out with, strapped to her decking behind the canopy, where
//! there is no room for it, and on the roots of her wing.

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;

use super::super::super::craftwork::air_loads::{BLOOMS, GAY, LEAF, flying_cap, teddy};
use super::super::super::craftwork::plane_loads::{
    cup, cushion, laurel, noodles, rubber_duck, star, thrown_net, tortoise,
};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, boat_loads, flag, stock};
use super::super::fit::HIDE;
use super::super::flight::Flight;
use super::Fit;
use super::canopy::seat_at;
use super::fittings::Foils;

/// How far a load is let into what it stands on (m).
const BEDDED: f32 = 0.004;

/// Where her load stands (prototype frame): behind the canopy's fairing, and
/// ahead of her fin.
const LOAD: f32 = -0.44;

const BAMBOO: Coat = Coat::new([0.72, 0.52, 0.24], 0.80);

/// A place on her decking.
fn on_deck(f: &Fit, z: f32) -> Vec3 {
    f.v(0.0, f.plan.crown(z), z) - Vec3::Y * BEDDED
}

/// How her decking falls away there.
fn lie(f: &Fit, z: f32) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, f.shell.out([f.z(z), 1.57], 1.0))
}

/// A pad over her decking for something to stand on, `[wide, long]`, its top
/// `high` over her crown, and the two straps that hold it down.
fn pad(w: &mut Work, f: &Fit, z: f32, [wide, long]: [f32; 2], high: f32) -> Vec3 {
    let k = f.k;
    let (at, turn) = (on_deck(f, z), lie(f, z));
    let deep = 0.060 * k;
    w.block_turned(
        stock::CORK,
        [wide * k, deep, long * k],
        (at + turn * Vec3::Y * (high * k - deep / 2.0)).to_array(),
        super::super::super::craftwork::fp4(turn),
    );
    for e in [-1.0f32, 1.0] {
        let run = [f.z(z) + e * long * 0.36 * k, 0.0];
        for side in [1.0f32, -1.0] {
            let foot = f.shell.at([run[0], 0.20], side, -0.002);
            let head = at
                + turn
                    * Vec3::new(
                        side * wide * 0.47 * k,
                        high * k - 0.004,
                        e * long * 0.36 * k,
                    );
            w.strip(
                HIDE.shade(0.6),
                [foot, head],
                [0.022 * k, 0.006],
                f.shell.out([run[0], 0.80], side),
            );
        }
    }
    at + turn * Vec3::Y * (high * k - BEDDED)
}

/// A place on her wing's root, `x` out and at `t` of its half-chord.
fn on_wing(f: &Fit, foils: &Foils, x: f32, t: f32) -> Vec3 {
    foils.wing.at([x * f.k, t], 1.0, -BEDDED)
}

/// What flies from her.
pub(super) fn flies(kids: &mut Vec<Generator>, f: &Fit) {
    let k = f.k;
    let gay = f.p.accent.clear_of(f.p.body, GAY[2]);
    match f.out.flight {
        Flight::Cup => {
            // The two ends of the wreath's ribbon.
            let at = on_deck(f, LOAD + 0.130) + Vec3::Y * 0.070 * k;
            let tails = boat_loads::ribbons([GAY[2], stock::LIME], 0.62).scaled(k);
            kids.extend(boat_loads::flying(&tails, at + Vec3::X * 0.120 * k));
        }
        Flight::Duck => {
            let scarf = flag::streaming(GAY[2], [0.46, 0.070], 0.80, 6).scaled(k);
            let neck = on_deck(f, -0.40) + Vec3::new(0.0, 0.300, -0.020) * k;
            kids.extend(boat_loads::flying(&scarf, neck));
        }
        Flight::Kept => {
            let scarf = flag::streaming(gay, [0.44, 0.062], 0.80, 6).scaled(k);
            let neck = on_deck(f, LOAD) + Vec3::new(0.0, 0.190, 0.120) * k;
            kids.extend(boat_loads::flying(&scarf, neck));
        }
        _ => {}
    }
}

pub(super) fn stow(w: &mut Work, f: &Fit, foils: &Foils) {
    let k = f.k;
    let turned = Quat::from_rotation_y;
    match f.out.flight {
        Flight::Cup => {
            // The cup, and the wreath one looks at it through, leaning on the
            // canopy behind.
            let top = pad(w, f, LOAD, [0.200, 0.200], 0.018);
            w.put(
                &cup(stock::BRASS, stock::SHADE).scaled(1.55 * k),
                top,
                turned(0.35),
            );
            let r = 0.185 * k;
            let foot = on_deck(f, LOAD + 0.130);
            w.put(
                &laurel(LEAF.shade(1.5), GAY[2], r),
                foot + Vec3::Y * r * 0.98,
                turned(std::f32::consts::PI) * Quat::from_rotation_x(-0.10),
            );
        }
        Flight::Duck => {
            // She has one on behind, and three who would not stay at home.
            let at = on_deck(f, -0.40);
            let one = rubber_duck(f.p.dark).scaled(1.70 * k);
            w.put(&one, at - Vec3::Y * 0.030 * k, lie(f, -0.40)).put(
                &flying_cap(HIDE, f.p.glint, stock::BRASS).scaled(2.0 * k),
                at + Vec3::new(0.0, 0.345, 0.070) * k,
                Quat::IDENTITY,
            );
            for (i, z) in [-0.680f32, -0.850, -1.010].into_iter().enumerate() {
                w.put(
                    &rubber_duck(f.p.dark).scaled((0.78 - 0.06 * i as f32) * k),
                    on_deck(f, z) - Vec3::Y * 0.012 * k,
                    lie(f, z) * turned([0.0, 0.30, -0.35][i]),
                );
            }
        }
        Flight::Supper => {
            let top = pad(w, f, LOAD, [0.230, 0.230], 0.022);
            w.put(&noodles(GAY[2], stock::LIME, 0.190 * k), top, turned(-0.6));
            // Steamers on her wing, as many high as each side will take.
            for (side, n) in [(1.0f32, 3usize), (-1.0, 2)] {
                let foot = on_wing(f, foils, side * 0.360, -0.050);
                let r = 0.105 * k;
                for i in 0..n {
                    let at = foot + Vec3::Y * (0.030 + 0.056 * i as f32) * k;
                    w.drum(BAMBOO, [r, 0.054 * k], at.to_array(), UPRIGHT, 0.0)
                        .drum(
                            BAMBOO.shade(0.62),
                            [r * 1.05, 0.012 * k],
                            (at + Vec3::Y * 0.022 * k).to_array(),
                            UPRIGHT,
                            0.0,
                        );
                }
                let lid = foot + Vec3::Y * (0.056 * n as f32 + 0.004) * k;
                for (coat, r, high, up) in [
                    (BAMBOO.shade(1.15), r * 0.97, 0.022f32, 0.006f32),
                    (BAMBOO.shade(0.62), r * 0.20, 0.030, 0.018),
                ] {
                    w.drum(
                        coat,
                        [r, high * k],
                        (lid + Vec3::Y * up * k).to_array(),
                        UPRIGHT,
                        0.25,
                    );
                }
                for (a, b) in [([1.0f32, 0.0f32], 0.0f32), ([0.0, 1.0], 0.0)] {
                    let out = Vec3::new(a[0], b, a[1]) * r * 1.07;
                    let up = Vec3::Y * (0.056 * n as f32 + 0.016) * k;
                    for e in [1.0f32, -1.0] {
                        w.bar(
                            GAY[2],
                            (foot + out * e).to_array(),
                            (foot + out * e + up).to_array(),
                            0.007 * k,
                        );
                    }
                    w.bar(
                        GAY[2],
                        (foot + out + up).to_array(),
                        (foot - out + up).to_array(),
                        0.007 * k,
                    );
                }
            }
        }
        Flight::Star => {
            // It lies on its back, and is asleep.
            let top = pad(w, f, LOAD, [0.210, 0.250], 0.020);
            let lean = turned(std::f32::consts::PI - 0.30) * Quat::from_rotation_x(-0.75);
            w.put(&star(f.p.dark, 0.250 * k), top + Vec3::Y * 0.120 * k, lean)
                .put(
                    &thrown_net([0.40 * k, 0.33 * k, 0.40 * k]),
                    top - Vec3::Y * 0.020 * k,
                    Quat::IDENTITY,
                );
            // And some that are too small to be counted.
            let r = 0.066;
            let small = star(f.p.dark, r * k);
            for (x, t, turn) in [
                (0.34f32, -0.20f32, 0.4f32),
                (0.62, 0.05, 1.1),
                (-0.42, 0.0, -0.5),
                (-0.74, -0.25, 0.2),
            ] {
                let flat = Quat::from_rotation_y(turn) * Quat::from_rotation_x(-1.45);
                w.put(
                    &small,
                    on_wing(f, foils, x, t) + Vec3::Y * r * 0.22 * k,
                    flat,
                );
            }
        }
        _ => {
            // Somebody who has never been in a hurry before.
            let top = pad(w, f, LOAD, [0.220, 0.240], 0.016);
            w.put(
                &cushion(
                    f.p.accent.clear_of(f.p.body, GAY[2]),
                    stock::BRASS,
                    [0.270, 0.270],
                )
                .scaled(k),
                top,
                Quat::IDENTITY,
            )
            .put(
                &tortoise(f.p.dark).scaled(1.75 * k),
                top + Vec3::Y * 0.030 * k,
                Quat::IDENTITY,
            )
            .put(
                &flying_cap(HIDE, f.p.glint, stock::BRASS).scaled(0.92 * k),
                top + Vec3::new(0.0, 0.213, 0.210) * k,
                Quat::IDENTITY,
            );
            for (i, z) in [-0.760f32, -0.860].into_iter().enumerate() {
                let at = on_deck(f, z) + Vec3::Y * 0.012 * k;
                w.drum(
                    [BLOOMS[1], BLOOMS[3]][i],
                    [0.030 * k, 0.022 * k],
                    at.to_array(),
                    UPRIGHT,
                    0.3,
                );
            }
        }
    }
    if matches!(f.out.flight, Flight::Supper | Flight::Star) {
        // Whoever goes along sits in front.
        w.put(
            &teddy(f.p.dark).scaled(1.10 * f.room),
            seat_at(f) + Vec3::Y * 0.060 * f.room,
            Quat::IDENTITY,
        );
    }
}
