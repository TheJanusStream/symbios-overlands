//! What she is out with: in her front cockpit, on the rack over her decking
//! behind the after one, and on her flanks under it. Drawn level; her stance
//! turns it with her.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{
    BLOOMS, GAY, balloons, bunting, flowers, gramophone, hamper, open_parasol, pannier, paper,
    parcel, sack, shown, stork, suitcase, teddy,
};
use super::super::super::craftwork::{Coat, Work, flag, load, stock};
use super::super::sortie::Sortie;
use super::cockpits::on_seat;
use super::{Fit, rotor};

/// How far a load is let into what it stands on (m).
const BEDDED: f32 = 0.004;

/// A saddler's leather.
const SADDLE: Coat = Coat::new([0.42, 0.20, 0.08], 0.65);

/// Her rack (prototype frame): its two ends and half its width.
const RACK: [f32; 2] = [-0.400, 0.170];
const RACK_HALF: f32 = 0.105;

/// The height of its slats: clear over the crown at its fore end, where her
/// decking is highest.
fn rack_y(f: &Fit) -> f32 {
    f.plan.crown(RACK[1]) + 0.022
}

/// The rack behind her after cockpit: slats on bearers, and a low rail.
pub(super) fn rack(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let y = rack_y(f);
    let mid = (RACK[0] + RACK[1]) / 2.0;
    let long = plan.stretch(RACK[1]) - plan.stretch(RACK[0]);
    let size = [plan.len(2.0 * RACK_HALF), plan.len(long)];
    let coats = [stock::CORK.shade(0.8), f.p.metal];
    f.slats(w, coats, f.v(0.0, y, mid), size, 5);
    for z in [RACK[0] + 0.01, RACK[1] - 0.01] {
        let low = plan.crown(z) - 0.020;
        for side in [1.0f32, -1.0] {
            w.rod(
                f.p.metal,
                plan.at(side * 0.030, low, z),
                plan.at(side * 0.060, y - 0.012, z),
                0.006 * k,
                0.0,
            );
        }
    }
    for side in [1.0f32, -1.0] {
        let x = side * RACK_HALF;
        let rail = [
            RACK[1] - 0.01,
            RACK[1] - 0.03,
            RACK[0] + 0.03,
            RACK[0] + 0.01,
        ];
        let up = [0.0f32, 0.040, 0.040, 0.0];
        let path: Vec<Vec3> = (0..4).map(|i| f.v(x, y - 0.012 + up[i], rail[i])).collect();
        w.line(f.p.metal, &path, 0.005 * k);
    }
}

pub(super) fn stow(w: &mut Work, f: &Fit) {
    let (plan, k, room) = (f.plan, f.k, f.room);
    let on_rack = |x: f32, z: f32| f.v(x, rack_y(f), z) - Vec3::Y * BEDDED;
    let turned = Quat::from_rotation_y;
    let seat = on_seat(f) - Vec3::Y * BEDDED;
    match f.out.sortie {
        Sortie::Post => {
            let mail = |i: usize| sack([stock::CORK, stock::HEMP][i % 2], f.p.accent);
            w.put(&mail(0).scaled(1.45 * room), seat, turned(0.3)).put(
                &mail(1).scaled(1.20 * k),
                on_rack(-0.020, 0.090),
                turned(1.1),
            );
            for (i, (x, z, up, size)) in [
                (0.0f32, -0.090f32, 0.0f32, [0.170f32, 0.095f32, 0.120f32]),
                (0.012, -0.095, 0.095, [0.120, 0.070, 0.090]),
                (-0.010, -0.270, 0.0, [0.150, 0.075, 0.160]),
                (0.020, -0.260, 0.075, [0.090, 0.055, 0.110]),
            ]
            .into_iter()
            .enumerate()
            {
                let at = on_rack(x, z) + Vec3::Y * up * k * 0.98;
                w.put(
                    &parcel(paper(i), size).scaled(k),
                    at,
                    turned([0.10f32, -0.30, 0.06, 0.45][i]),
                );
            }
            // A bag down each flank, hung from the rack's rail.
            for side in [1.0f32, -1.0] {
                let at = f.v(side * RACK_HALF, rack_y(f) + 0.006, -0.110);
                w.put(
                    &pannier(SADDLE, stock::BRASS).scaled(1.25 * k),
                    at,
                    shown(Vec3::X * side),
                );
            }
        }
        Sortie::Picnic => {
            w.put(
                &gramophone(SADDLE, stock::SHADE).scaled(1.35 * room),
                seat + Vec3::Y * 0.080 * room,
                turned(0.0),
            )
            .block(
                stock::LIME,
                [0.130 * room, 0.090 * room, 0.120 * room],
                (seat + Vec3::Y * 0.042 * room).to_array(),
            )
            .put(
                &hamper(f.p.accent).scaled(1.10 * k),
                on_rack(0.0, 0.080),
                turned(0.12),
            )
            .put(
                &open_parasol([stock::LIME, f.p.accent], stock::CORK, 0.230, 0.300).scaled(k),
                on_rack(0.0, -0.210),
                Quat::from_rotation_x(-0.10),
            );
            let kit = load::Kit {
                wood: SADDLE,
                pale: stock::CORK,
                dark: f.p.dark,
                cloth: GAY[3],
            };
            w.put(
                &load::blanket(&kit).scaled(0.95 * k),
                on_rack(0.0, -0.100),
                turned(0.0),
            )
            .put(
                &load::blanket(&load::Kit {
                    cloth: GAY[1],
                    ..kit
                })
                .scaled(0.95 * k),
                on_rack(0.0, -0.330),
                turned(0.0),
            );
        }
        Sortie::Birds => {
            w.put(
                &stork(stock::SHADE).scaled(1.25 * k),
                on_rack(0.0, -0.080),
                turned(0.0),
            );
            // A goose rides in front, and looks where they are going.
            w.block(
                stock::CORK,
                [0.110 * room, 0.120 * room, 0.110 * room],
                (seat + Vec3::Y * 0.058 * room).to_array(),
            )
            .put(
                &load::goose().scaled(0.95 * room),
                seat + Vec3::Y * 0.114 * room,
                turned(0.0),
            );
        }
        Sortie::Fair => {
            w.put(&balloons(0.42).scaled(k), on_rack(0.0, -0.040), turned(0.3))
                .put(
                    &suitcase(GAY[2], stock::LIME, stock::BRASS).scaled(0.95 * k),
                    on_rack(0.0, -0.250),
                    turned(0.05),
                );
            let coats = [f.p.accent, stock::LIME, GAY[0], GAY[3]];
            let top = Vec3::from(rotor::pylon_top(plan));
            let fin = f.v(0.0, plan.crown(-1.56) + 0.300, -1.56);
            let hung: Vec<Vec3> = (0..=11)
                .map(|i| {
                    let t = i as f32 / 11.0;
                    top.lerp(fin, t) - Vec3::Y * 0.240 * k * t * (1.0 - t)
                })
                .collect();
            w.put(
                &bunting(&coats, &hung, 0.075 * k),
                Vec3::ZERO,
                Quat::IDENTITY,
            )
            .put(
                &teddy(stock::SHADE).scaled(1.85 * room),
                seat + Vec3::Y * 0.050 * room,
                Quat::IDENTITY,
            )
            .block(
                stock::CORK,
                [0.110 * room, 0.056 * room, 0.110 * room],
                (seat + Vec3::Y * 0.026 * room).to_array(),
            );
        }
        // Off for a week, with one friend.
        _ => {
            w.block(
                stock::CORK,
                [0.110 * room, 0.056 * room, 0.110 * room],
                (seat + Vec3::Y * 0.026 * room).to_array(),
            )
            .put(
                &teddy(stock::SHADE).scaled(1.85 * room),
                seat + Vec3::Y * 0.050 * room,
                Quat::IDENTITY,
            );
            // Its scarf, in the wind.
            let neck = seat + Vec3::new(0.0, 0.205, 0.0) * room;
            w.block(
                f.p.accent,
                [0.086 * room, 0.022 * room, 0.086 * room],
                neck.to_array(),
            )
            .put(
                &flag::streaming(f.p.accent, [0.300, 0.046], 0.9, 5).scaled(room),
                neck + Vec3::new(0.030, 0.0, -0.036) * room,
                Quat::from_rotation_x(0.10),
            );
            w.put(
                &suitcase(SADDLE, f.p.dark, stock::BRASS).scaled(k),
                on_rack(0.0, 0.070),
                turned(0.04),
            )
            .put(
                &suitcase(GAY[3], stock::CORK, stock::BRASS).scaled(0.86 * k),
                on_rack(0.004, 0.065) + Vec3::Y * 0.066 * k,
                turned(-0.10),
            )
            .put(
                &flowers(f.p.metal, BLOOMS[1], 0.090).scaled(1.25 * k),
                on_rack(0.0, -0.110),
                turned(0.0),
            )
            .put(
                &sack(f.p.accent, stock::LIME).scaled(k),
                on_rack(0.0, -0.290),
                turned(PI / 3.0),
            );
        }
    }
}
