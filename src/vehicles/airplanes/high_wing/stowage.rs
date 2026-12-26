//! What she is out with: on the middle of her wing, which is the first thing
//! anybody behind her sees, and in the hold behind it, whose two flaps stand
//! open because the load is always too tall.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;

use super::super::super::craftwork::air_loads::{
    BLOOMS, GAY, bale, big_fish, boots, calf, churn, deck_chair, fishing_rod, flowers, landing_net,
    open_parasol, steps, stores, tea_table,
};
use super::super::super::craftwork::plane_loads::{
    canoe, canoe_hull, cushion, paddle, skis, sledge, snowman, watering_can,
};
use super::super::super::craftwork::{Coat, Grain, Work, boat_loads, load, stock};
use super::super::flight::Flight;
use super::super::trim;
use super::fittings::Foils;
use super::fuselage::{HOLD, RIM};
use super::{CHORD, Fit};

/// How far a load is let into what it stands on (m).
const BEDDED: f32 = 0.004;

/// The hold's floor, under the crown over its middle (prototype frame).
const DEEP: f32 = 0.270;

/// A basket maker's wood, for what is carried on her roof.
const ASH: Coat = Coat::new([0.60, 0.40, 0.20], 0.75);

fn hold_y(f: &Fit) -> f32 {
    f.plan.crown((HOLD[0] + HOLD[1]) / 2.0) - DEEP
}

/// A place on the hold's floor, `z` from its middle.
fn in_hold(f: &Fit, x: f32, z: f32) -> Vec3 {
    let middle = (HOLD[0] + HOLD[1]) / 2.0;
    f.v(x, hold_y(f), middle) + Vec3::new(0.0, -BEDDED, z * f.k)
}

/// The hold: its floor, the coaming round its mouth, and its two flaps laid
/// open.
pub(super) fn hold(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    f.boards(
        w,
        ASH.shade(0.62),
        &[
            HOLD[0] - 0.01,
            HOLD[0] + 0.13,
            HOLD[1] - 0.12,
            HOLD[1] + 0.01,
        ],
        hold_y(f),
    );
    let size = [0.020 * k, 0.018 * k];
    let side = steps([z(HOLD[0]), RIM], [z(HOLD[1]), RIM], 2);
    f.shell.lines(w, f.p.frame, &side, size, 0.002);
    for at in HOLD {
        let hoop = (z(at), [RIM - 0.03, FRAC_PI_2], 3);
        trim::hoop(w, f.shell, f.p.frame, hoop, size, 0.003);
    }
    // Each flap is as long as the mouth and hangs out over her flank.
    let inner = f.p.second.clear_of(f.p.body, stock::LIME);
    let long = f.plan.len(HOLD[1] - HOLD[0]) - 0.050 * k;
    for side in [1.0f32, -1.0] {
        let hinge = f
            .shell
            .at([z((HOLD[0] + HOLD[1]) / 2.0), RIM], side, 0.006 * k);
        let way = Vec3::new(side * 0.80, 0.60, 0.0);
        let face = Vec3::new(-side * 0.60, 0.80, 0.0);
        let tip = hinge + way * 0.150 * k;
        w.strip(f.p.body, [hinge, tip], [long, 0.010], face).strip(
            inner,
            [
                hinge.lerp(tip, 0.14) + face * 0.006,
                hinge.lerp(tip, 0.88) + face * 0.006,
            ],
            [long * 0.84, 0.006],
            face,
        );
        for e in [-0.32f32, 0.32] {
            let at = hinge + Vec3::Z * e * long;
            w.bar(
                f.p.metal,
                at.to_array(),
                (at + way * 0.040 * k).to_array(),
                0.016 * k,
            );
        }
    }
}

/// Where the middle of her wing's top is, `x` across and `z` ahead of its
/// mid-chord (prototype lengths).
fn on_wing(f: &Fit, foils: &Foils, x: f32, z: f32) -> Vec3 {
    let share = z / (CHORD / 2.0);
    foils.wing.at([x * f.k, share], 1.0, -BEDDED)
}

/// The canoe's measures, and how high her keel is over the wing.
const CANOE: [f32; 2] = [1.36, 0.300];
const CHOCKS: f32 = 0.022;

fn canoe_foot(f: &Fit, foils: &Foils) -> Vec3 {
    on_wing(f, foils, 0.0, 0.0) + Vec3::new(0.0, CHOCKS * f.k, -0.060 * f.k)
}

/// What of her load is a shape of its own.
pub(super) fn great(kids: &mut Vec<Generator>, f: &Fit, foils: &Foils) {
    if f.out.flight == Flight::Lake {
        let coat = GAY[2].clear_of(f.p.body, GAY[3]);
        let boards = Grain::Boards.over(coat.into(), 16.0, 90.0);
        let mut hull = canoe_hull(boards, CANOE[0] * f.k, CANOE[1] * f.k);
        hull.transform.translation.0 = canoe_foot(f, foils).to_array();
        kids.push(hull);
    }
}

pub(super) fn stow(w: &mut Work, f: &Fit, foils: &Foils) {
    let k = f.k;
    let turned = Quat::from_rotation_y;
    let on = |x: f32, z: f32| on_wing(f, foils, x, z);
    match f.out.flight {
        Flight::Lake => {
            let foot = canoe_foot(f, foils);
            w.put(
                &canoe([ASH, ASH.shade(0.8), stock::CORK], CANOE[0], CANOE[1]).scaled(k),
                foot,
                Quat::IDENTITY,
            );
            // Two chocks under her, and a lashing at either.
            for z in [-0.26f32, 0.16] {
                let at = foot + Vec3::new(0.0, -0.004, z) * k;
                w.block(ASH, [0.210 * k, 0.048 * k, 0.036 * k], at.to_array());
                for side in [1.0f32, -1.0] {
                    let gunwale = at + Vec3::new(side * 0.143, 0.156, 0.0) * k;
                    let ring = on(side * 0.330, z - 0.060);
                    w.line(stock::HEMP, &[gunwale, ring], 0.006 * k);
                }
            }
            let oar = paddle(ASH, GAY[0], 0.86).scaled(k);
            let thwart = foot + Vec3::Y * 0.158 * k;
            w.put(
                &oar,
                thwart + Vec3::new(0.050, 0.002, 0.030) * k,
                turned(0.07),
            )
            .put(
                &oar,
                thwart + Vec3::new(-0.045, 0.004, -0.020) * k,
                turned(PI - 0.10),
            )
            .put(
                &big_fish(f.p.dark, 0.66).scaled(k),
                foot + Vec3::new(0.0, 0.150, -0.440) * k,
                Quat::from_rotation_y(PI) * Quat::from_rotation_x(0.10),
            );
            for (x, lean, long) in [
                (-0.070f32, 0.18f32, 0.86f32),
                (-0.030, 0.06, 0.94),
                (0.012, -0.10, 0.82),
            ] {
                w.put(
                    &fishing_rod(f.p.dark, long).scaled(k),
                    in_hold(f, x, 0.080),
                    Quat::from_rotation_z(lean) * Quat::from_rotation_x(-0.42),
                );
            }
            w.put(
                &landing_net(ASH, 0.56).scaled(k),
                in_hold(f, 0.080, -0.060),
                Quat::from_rotation_z(-0.30) * Quat::from_rotation_x(-0.16),
            )
            .put(
                &boots(GAY[3], stock::LIME).scaled(1.3 * k),
                in_hold(f, -0.060, -0.080),
                turned(0.4),
            );
        }
        Flight::Farm => {
            w.put(
                &calf(Coat::new([0.34, 0.17, 0.08], 0.95), f.p.dark).scaled(1.75 * k),
                in_hold(f, 0.0, -0.030),
                turned(PI - 0.30),
            );
            for (x, z, up, turn) in [
                (-0.115f32, 0.050f32, 0.0f32, 0.06f32),
                (0.170, 0.060, 0.0, -0.08),
                (0.020, 0.054, 0.114, 0.16),
            ] {
                w.put(
                    &bale(f.p.accent).scaled(1.35 * k),
                    on(x, z) + Vec3::Y * up * k,
                    turned(turn),
                );
            }
            w.put(
                &boat_loads::hen(stock::LIME).scaled(1.25 * k),
                on(0.020, 0.054) + Vec3::Y * 0.236 * k,
                turned(2.3),
            )
            .put(
                &churn(stock::LIME.shade(0.82), GAY[1]).scaled(1.25 * k),
                on(0.330, -0.110),
                turned(0.3),
            )
            .put(
                &churn(stock::LIME.shade(0.82), GAY[1]).scaled(1.25 * k),
                on(0.235, -0.150),
                turned(1.0),
            )
            .put(
                &boat_loads::hen(Coat::new([0.44, 0.17, 0.06], 0.9)).scaled(1.15 * k),
                on(-0.240, -0.130),
                turned(-2.4),
            );
        }
        Flight::Snow => {
            w.put(
                &snowman(f.p.dark, GAY[2]).scaled(1.12 * k),
                in_hold(f, 0.0, 0.0),
                turned(PI - 0.35),
            )
            .put(
                &sledge(ASH, f.p.metal, 0.60).scaled(1.15 * k),
                on(0.0, 0.010) - Vec3::Y * 0.004 * k,
                Quat::IDENTITY,
            )
            .put(
                &boat_loads::dog(Coat::new([0.60, 0.62, 0.66], 0.95), stock::LIME).scaled(1.30 * k),
                on(0.0, 0.010) + Vec3::Y * 0.092 * k,
                turned(PI + 0.25),
            )
            .put(
                &skis(GAY[1].clear_of(f.p.body, GAY[0]), GAY[0], f.p.dark, 0.98).scaled(k),
                on(0.270, 0.0) - Vec3::Y * 0.004,
                turned(-0.04),
            )
            .put(
                &skis(GAY[2], stock::LIME, f.p.dark, 0.86).scaled(k),
                on(-0.270, 0.0) - Vec3::Y * 0.004,
                turned(0.06),
            );
        }
        Flight::Orchard => {
            let kit = stores(&f.p.cabin);
            w.put(
                &load::lemon_tree(0.62, Coat::new([0.26, 0.15, 0.07], 0.95)).scaled(1.18 * k),
                in_hold(f, 0.0, -0.010),
                turned(0.4),
            );
            for (x, z, up, turn) in [
                (-0.150f32, 0.050f32, 0.0f32, 0.05f32),
                (0.090, 0.040, 0.0, -0.10),
                (-0.040, 0.046, 0.107, 0.20),
            ] {
                w.put(
                    &load::crate_of_fruit(&kit).scaled(1.18 * k),
                    on(x, z) + Vec3::Y * up * k,
                    turned(turn),
                );
            }
            w.put(
                &watering_can(GAY[3], stock::BRASS).scaled(1.25 * k),
                on(0.300, -0.030),
                turned(-2.2),
            )
            .put(
                &load::herbs(0.12).scaled(1.2 * k),
                on(-0.320, -0.040),
                turned(0.0),
            );
        }
        _ => {
            // Nothing today: somebody has moved in on her wing.
            let cloth = f.p.accent.clear_of(f.p.body, stock::LIME);
            w.put(
                &deck_chair(ASH, [GAY[2], stock::LIME]).scaled(1.55 * k),
                on(-0.170, 0.020),
                turned(PI + 0.35),
            )
            .put(
                &open_parasol([stock::LIME, GAY[2]], ASH, 0.270, 0.440).scaled(k),
                on(-0.030, 0.110),
                Quat::from_rotation_z(0.10) * Quat::from_rotation_x(0.06),
            )
            .put(
                &tea_table(stock::LIME, stock::BRASS).scaled(1.15 * k),
                on(0.090, -0.020),
                turned(0.4),
            )
            .put(
                &cushion(cloth, stock::BRASS, [0.190, 0.170]).scaled(k),
                on(0.330, -0.030),
                turned(0.2),
            )
            .put(
                &load::cat().scaled(1.25 * k),
                on(0.330, -0.030) + Vec3::Y * 0.034 * k,
                turned(2.6),
            );
            for (x, z, i, tall) in [
                (-0.060f32, 0.060f32, 1usize, 0.150f32),
                (0.066, 0.030, 0, 0.180),
                (0.0, -0.100, 3, 0.140),
            ] {
                w.put(
                    &flowers(f.p.metal, BLOOMS[i], tall).scaled(1.55 * k),
                    in_hold(f, x, z),
                    turned(i as f32),
                );
            }
        }
    }
}
