//! What she is out with: on the rack either side of her engine, in her second
//! seat, and lashed along her truss.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{
    BLOOMS, GAY, beach_ball, big_fish, boots, cone, fishing_rod, flowers, hamper, hive,
    landing_net, parasol, stood, tea, teddy,
};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, load, stock};
use super::super::sortie::Sortie;
use super::Fit;
use super::boom::frame_at;
use super::cabin::on_seat;
use super::skids::{RACK_Y, rack_x};

/// How far a load is let into what it stands on (m).
const BEDDED: f32 = 0.004;

/// What rubber boots come in.
const RUBBER: Coat = Coat::new([0.10, 0.30, 0.14], 0.45);

/// A drawing `long` along its Y, lashed along her truss on `side`, its foot
/// `from` of the way along it and `over` its upper longeron.
fn along_truss(w: &mut Work, f: &Fit, one: &Work, side: f32, from: f32) {
    let at = |t: f32| {
        let q = frame_at(t);
        let (x, y) = (q.lower_x * 0.62, (q.lower_y + q.upper_y) / 2.0);
        f.v(side * (x + 0.012), y, q.z)
    };
    let (foot, end) = (at(from), at(from + 0.35));
    w.put(one, foot, stood(end - foot));
    for t in [from + 0.06, from + 0.30] {
        let p = at(t);
        w.block(
            f.p.dark,
            [0.034 * f.k, 0.034 * f.k, 0.014 * f.k],
            p.to_array(),
        );
    }
}

pub(super) fn stow(w: &mut Work, f: &Fit) {
    let k = f.k;
    let rack = |side: f32, z: f32| f.v(side * rack_x(f.plan), RACK_Y, z) - Vec3::Y * BEDDED;
    let turned = Quat::from_rotation_y;
    let seat = on_seat(f, -1.0) - Vec3::Y * BEDDED;
    match f.out.sortie {
        Sortie::Florist => {
            for (side, blooms) in [(1.0f32, [0, 2, 1]), (-1.0, [1, 3, 0])] {
                for (i, bloom) in blooms.into_iter().enumerate() {
                    let pail = flowers(f.p.metal, BLOOMS[bloom], 0.090).scaled(1.45 * k);
                    let z = 0.50 + 0.145 * i as f32;
                    w.put(&pail, rack(side, z), turned(i as f32 * 1.7 + side));
                }
            }
            let bouquet = flowers(stock::CORK, BLOOMS[2], 0.100).scaled(1.3 * f.room);
            w.put(&bouquet, seat, turned(0.8));
        }
        Sortie::Bees => {
            let boxes = [
                (1.0f32, 0.565f32, 0usize),
                (1.0, 0.745, 1),
                (-1.0, 0.565, 3),
                (-1.0, 0.745, 0),
            ];
            for (side, z, paint) in boxes {
                let one = hive(GAY[paint], f.p.metal, stock::SHADE).scaled(1.12 * k);
                w.put(&one, rack(side, z), turned(side * FRAC_PI_2));
            }
            // Honey on the seat, in a tub with its lid.
            for (x, up) in [(-0.032f32, 0.0f32), (0.034, 0.0), (0.0, 0.066)] {
                let at = seat + Vec3::new(x, up + 0.034, 0.0) * f.room;
                w.drum(
                    GAY[0],
                    [0.031 * f.room, 0.068 * f.room],
                    at.to_array(),
                    UPRIGHT,
                    0.0,
                )
                .drum(
                    stock::LIME,
                    [0.032 * f.room, 0.014 * f.room],
                    (at + Vec3::Y * 0.030 * f.room).to_array(),
                    UPRIGHT,
                    0.0,
                );
            }
        }
        Sortie::Lesson => {
            // The pupil sits on two books, to see out.
            for (i, coat) in [GAY[1], GAY[2]].into_iter().enumerate() {
                w.block_turned(
                    coat,
                    [0.110 * f.room, 0.034 * f.room, 0.090 * f.room],
                    (seat + Vec3::Y * (0.013 + 0.026 * i as f32) * f.room).to_array(),
                    super::super::super::craftwork::fp4(turned(0.2 * i as f32)),
                );
            }
            let pupil = teddy(stock::SHADE).scaled(1.45 * f.room);
            w.put(&pupil, seat + Vec3::Y * 0.046 * f.room, Quat::IDENTITY);
            for (side, z, high) in [
                (1.0f32, 0.53f32, 0.26f32),
                (1.0, 0.73, 0.26),
                (-1.0, 0.53, 0.26),
                (-1.0, 0.73, 0.26),
            ] {
                w.put(&cone(f.p.dark, high * k), rack(side, z), turned(0.0));
            }
        }
        Sortie::Angling => {
            for side in [1.0f32, -1.0] {
                let rod = fishing_rod(f.p.dark, 1.10).scaled(k);
                along_truss(w, f, &rod, side, 0.03);
            }
            w.put(
                &big_fish(f.p.dark, 0.46).scaled(k),
                rack(-1.0, 0.64),
                turned(0.0),
            )
            .put(
                &boots(RUBBER, f.p.dark).scaled(1.25 * k),
                rack(1.0, 0.53),
                turned(0.4),
            )
            .put(
                &hamper(stock::LIME).scaled(0.95 * k),
                rack(1.0, 0.74),
                turned(FRAC_PI_2),
            );
            let lean = Quat::from_rotation_z(-0.10) * Quat::from_rotation_x(0.12);
            w.put(&landing_net(stock::CORK, 0.36).scaled(f.room), seat, lean);
        }
        // Off for the day by herself.
        _ => {
            let ball = beach_ball(0.088).scaled(k);
            w.put(&ball, rack(-1.0, 0.56), turned(0.4))
                .put(
                    &hamper(stock::LIME).scaled(1.1 * k),
                    rack(1.0, 0.72),
                    turned(FRAC_PI_2),
                )
                .put(
                    &tea(stock::LIME, f.p.metal).scaled(1.3 * k),
                    rack(1.0, 0.54),
                    turned(0.3),
                )
                .put(
                    &flowers(f.p.metal, BLOOMS[0], 0.090).scaled(1.35 * k),
                    rack(-1.0, 0.76),
                    turned(0.2),
                );
            let shade = parasol([stock::LIME, f.p.accent], stock::CORK, 0.95).scaled(k);
            along_truss(w, f, &shade, 1.0, 0.03);
            w.put(&load::cat().scaled(1.3 * f.room), seat, turned(PI));
        }
    }
}
