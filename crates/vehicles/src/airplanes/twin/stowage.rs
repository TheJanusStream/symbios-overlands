//! What she is out with: on the rack along her roof, in the hatch behind it,
//! which stands open because what is under it is too tall, on her wing, and
//! on her tail between the two fins, which is nearest to whoever flies her.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::air_loads::{
    BLOOMS, GAY, flowers, paper, parcel, sack, shown, steps, suitcase,
};
use super::super::super::craftwork::plane_loads::{
    acacia, cushion, giraffe, penguin, present, skis, sledge, snowman,
};
use super::super::super::craftwork::{Coat, Work, boat_loads, load, stock};
use super::super::fit::HIDE;
use super::super::flight::Flight;
use super::super::trim;
use super::fittings::Foils;
use super::fuselage::{HOLD, RIM};
use super::{Fit, tail};

/// How far a load is let into what it stands on (m).
const BEDDED: f32 = 0.004;

/// Her rack (prototype frame): its two ends and half its width. The beacon
/// of an ornate machine stands ahead of it.
const RACK: [f32; 2] = [-0.215, 0.245];
const RACK_HALF: f32 = 0.125;

/// The hold's floor, under the crown over its middle (prototype frame).
const DEEP: f32 = 0.250;

const ASH: Coat = Coat::new([0.60, 0.40, 0.20], 0.75);

/// A pigeon's coat, its bill and its breast.
const PIGEON: [Coat; 3] = [
    Coat::new([0.42, 0.45, 0.52], 0.80),
    Coat::new([0.72, 0.36, 0.26], 0.70),
    Coat::new([0.22, 0.36, 0.34], 0.55),
];

fn rack_y(f: &Fit) -> f32 {
    f.plan.crown(RACK[1]) + 0.022
}

/// A place on her rack, `z` ahead of its middle (prototype lengths).
fn on_rack(f: &Fit, x: f32, z: f32) -> Vec3 {
    let middle = f
        .v(0.0, rack_y(f), 0.0)
        .with_z((f.z(RACK[0]) + f.z(RACK[1])) / 2.0);
    middle + Vec3::new(x * f.k, -BEDDED, z * f.k)
}

/// A place on her roof ahead of the beacon.
fn on_roof(f: &Fit, z: f32) -> Vec3 {
    f.v(0.0, f.plan.crown(z), z) - Vec3::Y * 0.012 * f.k
}

/// A place on the hold's floor, `z` from its middle.
fn in_hold(f: &Fit, x: f32, z: f32) -> Vec3 {
    let middle = (HOLD[0] + HOLD[1]) / 2.0;
    f.v(x, f.plan.crown(middle) - DEEP, middle) + Vec3::new(0.0, -BEDDED, z * f.k)
}

/// The rack on her roof, and the hold behind it with its two flaps.
pub(super) fn rack(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let y = rack_y(f);
    let long = plan.stretch(RACK[1]) - plan.stretch(RACK[0]);
    let top = on_rack(f, 0.0, 0.0) + Vec3::Y * BEDDED;
    let size = [plan.len(2.0 * RACK_HALF), plan.len(long)];
    f.slats(w, [ASH, f.p.metal], top, size, 6);
    for z in [RACK[0] + 0.012, RACK[1] - 0.012] {
        let low = plan.crown(z) - 0.024;
        for side in [1.0f32, -1.0] {
            w.rod(
                f.p.metal,
                plan.at(side * 0.050, low, z),
                plan.at(side * 0.090, y - 0.012, z),
                0.007 * k,
                0.0,
            );
        }
    }
    for side in [1.0f32, -1.0] {
        let x = side * RACK_HALF;
        let ends = [
            RACK[1] - 0.012,
            RACK[1] - 0.03,
            RACK[0] + 0.03,
            RACK[0] + 0.012,
        ];
        let up = [0.0f32, 0.036, 0.036, 0.0];
        let path: Vec<Vec3> = (0..4).map(|i| f.v(x, y - 0.012 + up[i], ends[i])).collect();
        w.line(f.p.metal, &path, 0.006 * k);
    }
}

pub(super) fn hold(w: &mut Work, f: &Fit) {
    let k = f.k;
    let z = |v: f32| f.z(v);
    let middle = (HOLD[0] + HOLD[1]) / 2.0;
    f.boards(
        w,
        ASH.shade(0.62),
        &[HOLD[0] - 0.01, middle, HOLD[1] + 0.01],
        f.plan.crown(middle) - DEEP,
    );
    let size = [0.018 * k, 0.018 * k];
    let side = steps([z(HOLD[0]), RIM], [z(HOLD[1]), RIM], 2);
    f.shell.lines(w, f.p.frame, &side, size, 0.002);
    for at in HOLD {
        let hoop = (z(at), [RIM - 0.03, FRAC_PI_2], 3);
        trim::hoop(w, f.shell, f.p.frame, hoop, size, 0.003);
    }
    let long = f.plan.len(HOLD[1] - HOLD[0]) - 0.040 * k;
    let inner = f.p.second.clear_of(f.p.body, stock::LIME);
    for side in [1.0f32, -1.0] {
        let hinge = f.shell.at([z(middle), RIM], side, 0.006 * k);
        let way = Vec3::new(side * 0.86, 0.51, 0.0);
        let face = Vec3::new(-side * 0.51, 0.86, 0.0);
        let tip = hinge + way * 0.130 * k;
        w.strip(f.p.body, [hinge, tip], [long, 0.010], face).strip(
            inner,
            [
                hinge.lerp(tip, 0.14) + face * 0.006,
                hinge.lerp(tip, 0.88) + face * 0.006,
            ],
            [long * 0.84, 0.006],
            face,
        );
    }
}

pub(super) fn stow(w: &mut Work, f: &Fit, foils: &Foils) {
    let k = f.k;
    let turned = Quat::from_rotation_y;
    let rack = |x: f32, z: f32| on_rack(f, x, z);
    // On top of her stabiliser, and on her wing outboard of an engine.
    let perch = |x: f32| foils.stab.at([x * k, 0.10], 1.0, -0.002);
    let wing = |x: f32, t: f32| foils.wing.at([x * k, t], 1.0, -BEDDED);
    match f.out.flight {
        Flight::Mail => {
            let mail = |i: usize| sack([stock::CORK, stock::HEMP][i % 2], f.p.accent);
            for (i, (x, z, by)) in [(-0.045f32, 0.040f32, 1.30f32), (0.050, -0.030, 1.15)]
                .into_iter()
                .enumerate()
            {
                w.put(
                    &mail(i).scaled(by * k),
                    in_hold(f, x, z) + Vec3::Y * 0.090 * k,
                    Quat::from_rotation_z(0.10 - 0.24 * i as f32) * turned(i as f32),
                )
                .put(
                    &mail(i + 1).scaled(k),
                    in_hold(f, -x * 0.6, z * 1.4),
                    turned(0.4),
                );
            }
            for (i, (x, z, up, size)) in [
                (-0.052f32, 0.130f32, 0.0f32, [0.120f32, 0.090f32, 0.150f32]),
                (0.062, 0.120, 0.0, [0.100, 0.130, 0.130]),
                (0.010, -0.040, 0.0, [0.200, 0.080, 0.140]),
                (-0.010, 0.120, 0.128, [0.150, 0.070, 0.110]),
                (0.020, -0.050, 0.078, [0.110, 0.090, 0.110]),
                (-0.040, -0.160, 0.0, [0.110, 0.070, 0.090]),
            ]
            .into_iter()
            .enumerate()
            {
                w.put(
                    &parcel(paper(i), size).scaled(k),
                    rack(x, z) + Vec3::Y * up * k * 0.98,
                    turned([0.04f32, -0.06, 0.08, 0.30, -0.35, 0.10][i]),
                );
            }
            // The pigeons that used to do it have come to see.
            for (x, turn) in [
                (-0.50f32, 0.20f32),
                (-0.34, -0.50),
                (0.20, 0.35),
                (0.44, 2.60),
            ] {
                w.put(
                    &boat_loads::bird(PIGEON, false).scaled(0.95 * k),
                    perch(x),
                    turned(turn),
                );
            }
        }
        Flight::Expedition => {
            w.put(
                &sledge(ASH, f.p.metal, 0.48).scaled(1.05 * k),
                rack(0.0, 0.0),
                Quat::IDENTITY,
            );
            for (i, (z, by)) in [(0.120f32, 1.00f32), (-0.020, 1.10), (-0.150, 0.92)]
                .into_iter()
                .enumerate()
            {
                let coat = [GAY[2], GAY[0], GAY[3]][i];
                w.put(
                    &sack(coat, stock::LIME).scaled(by * k),
                    rack(0.012 * (i as f32 - 1.0), z) + Vec3::Y * 0.084 * k,
                    turned(i as f32 * 1.3),
                );
            }
            w.put(
                &skis(GAY[0], GAY[2], f.p.dark, 0.72).scaled(k),
                on_roof(f, 0.500) + Vec3::Y * 0.008 * k,
                Quat::IDENTITY,
            )
            .put(
                &snowman(f.p.dark, GAY[2]).scaled(0.95 * k),
                in_hold(f, 0.0, 0.0),
                turned(PI - 0.40),
            );
            // Five who would like to see a palm tree.
            let five = [(GAY[2], 1.40f32), (GAY[0], 1.20)]
                .map(|(scarf, by)| penguin(stock::SHADE, scarf).scaled(by * k));
            for (at, turn, i) in [
                (wing(1.00, -0.10), 2.70f32, 0usize),
                (wing(1.20, 0.05), 3.40, 1),
                (wing(-1.02, -0.05), -2.50, 0),
                (perch(0.26), 2.80, 1),
                (perch(-0.36), 3.60, 0),
            ] {
                w.put(&five[i], at, turned(turn));
            }
        }
        Flight::Zoo => {
            w.put(
                &giraffe(f.p.dark, GAY[2], 0.78).scaled(1.12 * k),
                in_hold(f, 0.0, 0.020),
                turned(-0.42),
            );
            // Its luggage, and its supper.
            let case = suitcase(HIDE, stock::LIME, stock::BRASS).scaled(1.15 * k);
            for (z, turn) in [(0.110f32, 0.06f32), (-0.090, -0.10)] {
                w.put(&case, rack(0.0, z), turned(turn));
            }
            w.put(
                &acacia(0.32).scaled(k),
                rack(-0.010, 0.110) + Vec3::Y * 0.064 * 1.15 * k,
                turned(0.5),
            );
            for (x, i) in [(-0.30f32, 0usize), (0.34, 2)] {
                w.put(
                    &boat_loads::bird(boat_loads::MACAW, i == 2).scaled(1.05 * k),
                    perch(x),
                    turned([2.8f32, 0.0, 3.5][i]),
                );
            }
        }
        Flight::Presents => {
            let papers = [
                (GAY[2], stock::LIME),
                (GAY[3], GAY[0]),
                (GAY[0], GAY[2]),
                (stock::LIME, GAY[2]),
                (BLOOMS[2], GAY[0]),
            ];
            for (i, (x, z, up, size)) in [
                (-0.056f32, 0.125f32, 0.0f32, [0.130f32, 0.110f32, 0.150f32]),
                (0.064, 0.120, 0.0, [0.100, 0.150, 0.130]),
                (0.0, -0.040, 0.0, [0.210, 0.120, 0.150]),
                (-0.040, 0.110, 0.108, [0.140, 0.080, 0.120]),
                (0.010, -0.030, 0.118, [0.130, 0.130, 0.120]),
                (0.0, -0.170, 0.0, [0.120, 0.090, 0.090]),
            ]
            .into_iter()
            .enumerate()
            {
                let (sheet, ribbon) = papers[(i * 2) % 5];
                w.put(
                    &present(sheet, ribbon, size).scaled(k),
                    rack(x, z) + Vec3::Y * up * k,
                    turned([0.05f32, -0.07, 0.04, 0.30, -0.24, 0.12][i]),
                );
            }
            for (i, (x, z, up, size)) in [
                (0.0f32, 0.0f32, 0.0f32, [0.190f32, 0.200f32, 0.200f32]),
                (-0.010, 0.010, 0.198, [0.140, 0.130, 0.150]),
            ]
            .into_iter()
            .enumerate()
            {
                let (sheet, ribbon) = papers[i + 3];
                w.put(
                    &present(sheet, ribbon, size).scaled(k),
                    in_hold(f, x, z) + Vec3::Y * up * k,
                    turned(0.15 - 0.4 * i as f32),
                );
            }
            // And she is done up as one herself, in a ribbon and a bow.
            let ribbon = GAY[2].clear_of(f.p.body, stock::LIME);
            let z = -0.90;
            for side in [1.0f32, -1.0] {
                let ring = steps([f.z(z), -FRAC_PI_2], [f.z(z), FRAC_PI_2], 9);
                f.shell
                    .line(w, ribbon, &ring, side, [0.070 * k, 0.008], 0.001);
            }
            w.put(
                &trim::bow(ribbon, GAY[0]).scaled(0.86 * k),
                f.v(0.0, f.plan.crown(z), z) - Vec3::Y * 0.006 * k,
                Quat::from_rotation_x(-0.10),
            );
        }
        _ => {
            // Nothing today, so it is washing day.
            let ends = [1.0f32, -1.0].map(|side| Vec3::from(tail::wire_end(f.plan, side)));
            w.put(
                &load::washing(ends[1], ends[0], 0.10, 1.35 * k),
                Vec3::ZERO,
                Quat::IDENTITY,
            );
            for (x, z, i, tall) in [
                (-0.040f32, 0.050f32, 1usize, 0.150f32),
                (0.050, 0.020, 0, 0.180),
                (0.0, -0.070, 3, 0.130),
            ] {
                w.put(
                    &flowers(f.p.metal, BLOOMS[i], tall).scaled(1.40 * k),
                    in_hold(f, x, z),
                    turned(i as f32),
                );
            }
            w.put(
                &cushion(f.p.accent, stock::BRASS, [0.190, 0.200]).scaled(k),
                rack(0.0, 0.080),
                turned(0.10),
            )
            .put(
                &load::cat().scaled(1.45 * k),
                rack(0.0, 0.080) + Vec3::Y * 0.034 * k,
                turned(2.4),
            )
            .put(
                &load::herbs(0.13).scaled(1.10 * k),
                rack(-0.060, -0.140),
                turned(0.0),
            )
            .put(
                &load::herbs(0.10).scaled(1.10 * k),
                rack(0.060, -0.140),
                turned(1.0),
            );
            // A box of flowers under her windows, either side.
            for side in [1.0f32, -1.0] {
                let at = [f.z(0.36), -0.36];
                let out = Vec3::X * side;
                w.put(
                    &boat_loads::window_box(ASH, 0.26, [BLOOMS[1], stock::LIME]).scaled(k),
                    f.shell.at(at, side, 0.016 * k),
                    shown(out),
                );
            }
        }
    }
}
