//! The armoured car's ladder: masses that read at play distance, never
//! trinkets (#1359 F6), and wear where the chase camera looks. Cumulatively:
//!
//! - the PostApoc **raider** carries her up-armour on every tier: two
//!   applique slabs bolted on her driver's plate and a slab on her near
//!   flank, all of them with their bolts;
//! - every machine: a side board between the wheels on either side, a tow
//!   cable down her far roof edge, and a shovel and a pick in their clips;
//! - **Adorned**: a STOWAGE BIN on each flank over the rear arch, JERRYCANS on
//!   the near front arch, and a BEDROLL lashed on the far one;
//! - **Ornate**: what her theme has on the turret where another would have a
//!   gun: a searchlight in town, a pair of loud horns at the works, a
//!   telescope in the ruins; and the hatch stands open;
//! - **Battered**: a panel patched in PRIMER on the near flank, and a
//!   sticking plaster on the turret.
//!
//! A worn machine's near-front rim in bare steel is drawn with the wheels.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::{ArmouredVariant, OrnatenessTier, ThemeArchetype, WearTier};

use super::super::super::craftwork::land_loads as goods;
use super::super::super::craftwork::{UPRIGHT, Work, fp4, stock};
use super::hull::Slope;
use super::{ARCH_OUT, Fit, NEAR, turret};

/// The side board's half-length, height and thickness (of the length).
const BOARD: [f32; 3] = [0.212, -0.034, 0.012];

/// The side boards' top (m), their middle's distance from the centreline and
/// their width: what is carried between the wheels stands there.
pub(super) fn board(fit: &Fit) -> (f32, f32, f32) {
    let plan = fit.plan;
    let outer = plan.track * 0.5 + plan.axle(true).w * ARCH_OUT * 0.96;
    let y = plan.at(BOARD[1]);
    let inner = plan.flank_x(0.0, y) - 0.004 * plan.length;
    (y, (outer + inner) / 2.0, outer - inner)
}

/// The variant's own masses, then the tier's, then the wear's.
pub(super) fn dress(w: &mut Work, fit: &Fit) {
    boards(w, fit);
    tools(w, fit);
    tow_cable(w, fit);
    if fit.plan.variant == ArmouredVariant::Raider {
        applique(w, fit);
    }
    if fit.o != OrnatenessTier::Plain {
        bedroll(w, fit);
        jerrycans(w, fit);
    }
    if fit.o == OrnatenessTier::Ornate {
        watch(w, fit);
    }
    if fit.wear == WearTier::Battered {
        patch(w, fit);
    }
}

/// The side boards between the arches, each on three brackets.
fn boards(w: &mut Work, fit: &Fit) {
    let (l, p) = (fit.plan.length, fit.p);
    let (y, x, wide) = board(fit);
    for s in [-1.0f32, 1.0] {
        w.block(
            p.arm,
            [wide, BOARD[2] * l, 2.0 * BOARD[0] * l],
            [s * x, y - BOARD[2] * l * 0.5, 0.0],
        );
        w.block(
            p.flash,
            [0.004 * l, BOARD[2] * l * 1.5, 2.0 * BOARD[0] * l],
            [s * (x + wide / 2.0), y - BOARD[2] * l * 0.5, 0.0],
        );
        for z in [-0.17f32, 0.0, 0.17] {
            let foot = fit.plan.flank_x(0.0, y - 0.034 * l) - 0.006 * l;
            w.bar(
                p.arm,
                [s * (x + wide * 0.40), y - BOARD[2] * l, z * l],
                [s * foot, y - 0.034 * l, z * l],
                0.010 * l,
            );
        }
    }
}

/// A shovel and a pick in their clips along the far edge of the rear roof,
/// where a hand finds them.
fn tools(w: &mut Work, fit: &Fit) {
    let (l, p) = (fit.plan.length, fit.p);
    let slope = Slope::of(fit.plan, -NEAR);
    let wood = stock::HEMP;
    let at = |z: f32, u: f32, o: f32| slope.at(z * l, u, o * l);
    // The pick, along the foot of the slope, its head aft.
    w.rod(
        wood,
        at(-0.215, 0.30, 0.012).to_array(),
        at(0.020, 0.30, 0.012).to_array(),
        0.0075 * l,
        0.0,
    );
    let head = at(-0.212, 0.30, 0.012);
    let up = (slope.at(0.0, 1.0, 0.0) - slope.at(0.0, 0.0, 0.0)).normalize();
    w.cane(
        stock::IRON,
        &[
            to(head - up * 0.052 * l + Vec3::Z * 0.014 * l, 0.003 * l),
            to(head, 0.010 * l),
            to(head + up * 0.052 * l + Vec3::Z * 0.014 * l, 0.003 * l),
        ],
    );
    for z in [-0.150f32, -0.030] {
        w.block_turned(
            p.arm,
            [0.014 * l, 0.030 * l, 0.022 * l],
            at(z, 0.30, 0.007).to_array(),
            slope.turn(),
        );
    }
}

fn to(p: Vec3, r: f32) -> [f32; 4] {
    [p.x, p.y, p.z, r]
}

/// The tow cable, looped along the near roof edge, a shackled eye at either
/// end - the one piece of kit every armoured car carries where you can see
/// it.
fn tow_cable(w: &mut Work, fit: &Fit) {
    let (l, p) = (fit.plan.length, fit.p);
    let slope = Slope::of(fit.plan, NEAR);
    let run: Vec<Vec3> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            let sag = if i % 2 == 0 { 0.0 } else { 0.10 };
            slope.at((-0.270 + 0.500 * t) * l, 0.97 - sag, 0.004 * l)
        })
        .collect();
    w.line(p.cable, &run, 0.0070 * l);
    for (i, q) in run.iter().enumerate().step_by(2) {
        w.block_turned(
            p.arm,
            [0.012 * l, 0.026 * l, 0.018 * l],
            q.to_array(),
            slope.turn(),
        );
        if i == 0 || i == 8 {
            let e = if i == 0 { -1.0 } else { 1.0 };
            let mut eye = Work::new();
            eye.annulus(p.cable, [0.016 * l, 0.008 * l, 0.010 * l], 8, 0.0);
            w.set(
                &eye,
                (*q + Vec3::Z * e * 0.020 * l).to_array(),
                slope.turn(),
            );
        }
    }
}

/// The top of an arch: its middle on the side `s` (m).
fn arch_top(fit: &Fit, front: bool, s: f32) -> (Vec3, f32) {
    let plan = fit.plan;
    let a = plan.axle(front);
    let mid = a.y + a.r * 1.10;
    let inner = plan.flank_x(a.z, mid) - a.r * 0.26;
    let outer = plan.track * 0.5 + a.w * ARCH_OUT;
    (
        Vec3::new(s * (outer * 0.62 + inner * 0.38), mid + a.r * 0.275, a.z),
        outer - inner,
    )
}

/// The lid of the bin on the side `s`: the middle of its top, its length and
/// its width (m).
pub(super) fn bin_lid(fit: &Fit, s: f32) -> (Vec3, [f32; 2]) {
    let l = fit.plan.length;
    let (at, wide) = arch_top(fit, false, s);
    let high = 0.052 * l * 1.06 - 0.003 * l;
    (at + Vec3::Y * high, [0.156 * l, wide * 0.657])
}

/// Adorned: a stowage bin on either rear arch, with a lid, a strap and two
/// catches: part of either flank, and one the mirror of the other.
pub(super) fn bin(w: &mut Work, fit: &Fit, s: f32) {
    let (l, p) = (fit.plan.length, fit.p);
    let (at, wide) = arch_top(fit, false, s);
    let (x, h, z) = (wide * 0.62, 0.052 * l, 0.150 * l);
    let y = at.y + h / 2.0 - 0.003 * l;
    w.block(p.bin, [x, h, z], [at.x, y, at.z]).block(
        p.bin,
        [x * 1.06, h * 0.20, z * 1.04],
        [at.x, y + h * 0.46, at.z],
    );
    for e in [-1.0f32, 1.0] {
        w.block(
            p.arm,
            [x * 1.09, h * 1.02, 0.010 * l],
            [at.x, y + 0.002 * l, at.z + e * z * 0.30],
        );
    }
}

/// Adorned: a bedroll and a rolled sheet on the far front arch, strapped down.
fn bedroll(w: &mut Work, fit: &Fit) {
    let (l, p, k) = (fit.plan.length, fit.p, fit.k);
    let (at, _) = arch_top(fit, true, -NEAR);
    let r = 0.024 * l;
    for (x, coat) in [(-0.018f32, p.roll), (0.024, p.bin)] {
        w.put(
            &goods::roll(coat, stock::SHADE, 0.170 * l / k, r / k).scaled(k),
            at + Vec3::new(x * l, -0.003 * l, 0.0),
            Quat::from_rotation_y(PI / 2.0),
        );
    }
}

/// Adorned: two cans in a tray on the near front arch.
fn jerrycans(w: &mut Work, fit: &Fit) {
    let (l, p) = (fit.plan.length, fit.p);
    let (at, _) = arch_top(fit, true, NEAR);
    let [wide, high, deep] = [0.036 * l, 0.086 * l, 0.062 * l];
    w.block(
        p.arm,
        [wide * 1.3, 0.020 * l, deep * 2.5],
        [at.x, at.y + 0.007 * l, at.z],
    );
    for (e, coat) in [(-1.0f32, p.can), (1.0, p.can.shade(1.5))] {
        let mut can = Work::new();
        can.block(coat, [wide, high, deep], [0.0, high / 2.0, 0.0]);
        for x in [-1.0f32, 0.0, 1.0] {
            can.block(
                coat,
                [wide * 0.13, high * 0.12, deep * 0.46],
                [x * wide * 0.30, high * 1.04, -deep * 0.10],
            );
        }
        for t in [-1.0f32, 1.0] {
            let turn = (deep * 0.70).atan2(high * 0.70);
            can.block_turned(
                p.arm,
                [wide * 1.05, high * 0.84, deep * 0.08],
                [0.0, high * 0.48, 0.0],
                fp4(Quat::from_rotation_x(t * turn)),
            );
        }
        w.set(
            &can,
            [at.x, at.y - 0.002 * l, at.z + e * deep * 0.60],
            UPRIGHT,
        );
    }
}

/// Ornate: what looks out from the turret. She carries no gun anywhere.
fn watch(w: &mut Work, fit: &Fit) {
    use ThemeArchetype::*;
    let p = fit.p;
    let (at, _) = turret::roof(fit.plan);
    let what = match fit.kit.style {
        PostApoc => goods::telescope(),
        IndustrialPark => goods::loud_horns(p.hull, p.arm),
        _ => goods::searchlight(p.hull, p.arm, p.glass),
    };
    w.put(
        &what.scaled(1.12 * fit.k),
        at - Vec3::Y * 0.003 * fit.plan.length,
        Quat::from_rotation_y(NEAR * -0.30),
    );
}

/// The raider's up-armour: two slabs bolted flat on the driver's plate and
/// not quite square with it, and a slab on the near flank - a hand's width
/// proud of each - and a raven who likes the view.
fn applique(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let zf = plan.nose();
    let (hw, crown) = (plan.half_width_at(zf), plan.crown_at(zf));
    let bolted = |wide: f32, high: f32, thick: f32| {
        let mut slab = Work::new();
        slab.block(p.plate, [wide, high, thick], [0.0; 3]);
        for (i, j) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            slab.block(
                p.arm,
                [0.014 * l, 0.014 * l, thick + 0.010 * l],
                [
                    i * (wide / 2.0 - 0.014 * l),
                    j * (high / 2.0 - 0.014 * l),
                    0.0,
                ],
            );
        }
        slab
    };
    for (x, y, wide, turn) in [
        (-0.50f32, -0.36f32, 0.70f32, 0.05f32),
        (0.44, -0.44, 0.62, -0.07),
    ] {
        w.put(
            &bolted(hw * wide, crown * 0.52, 0.016 * l),
            Vec3::new(hw * x, crown * y, plan.nose_z() + 0.002 * l),
            Quat::from_rotation_z(turn),
        );
    }
    let slope = Slope::of(plan, NEAR);
    let turn = Quat::from_array(slope.turn().0) * Quat::from_rotation_z(0.06);
    w.put(
        &bolted(0.120 * l, slope.high() * 0.86, 0.014 * l),
        slope.at(0.040 * l, 0.46, 0.006 * l),
        turn,
    );
}

/// Battered: a panel patched in primer on the near flank, and two strips of
/// sticking plaster on the turret, where the chase camera looks.
fn patch(w: &mut Work, fit: &Fit) {
    let (plan, p) = (fit.plan, fit.p);
    let l = plan.length;
    let slope = Slope::of(plan, NEAR);
    let mut panel = Work::new();
    let high = slope.high() * 0.60;
    panel.block(p.primer, [0.090 * l, high, 0.006 * l], [0.0; 3]);
    for (i, j) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        panel.block(
            p.arm,
            [0.009 * l, 0.009 * l, 0.010 * l],
            [i * 0.038 * l, j * (high / 2.0 - 0.008 * l), 0.0],
        );
    }
    w.put(
        &panel,
        slope.at(-0.225 * l, 0.56, 0.003 * l),
        Quat::from_array(slope.turn().0) * Quat::from_rotation_z(-0.08),
    );
    let (z, r, roof) = turret::ring(plan);
    let y = roof + 0.052 * l;
    for turn in [0.7f32, -0.7] {
        w.block_turned(
            stock::LIME,
            [0.016 * l, 0.062 * l, 0.006 * l],
            [r * 0.34, y, z - r * 0.960 + 0.0006 * l * turn],
            fp4(Quat::from_rotation_x(0.16) * Quat::from_rotation_z(turn)),
        );
    }
}

/// The raider's raven, for whoever has nobody else in the cupola.
pub(super) fn raven(w: &mut Work, fit: &Fit) {
    let (at, _) = arch_top(fit, false, -NEAR);
    if fit.plan.variant == ArmouredVariant::Raider {
        w.put(
            &goods::raven().scaled(1.3 * fit.k),
            at + Vec3::new(
                0.0,
                if fit.o == OrnatenessTier::Plain {
                    0.0
                } else {
                    0.050 * fit.plan.length
                },
                0.0,
            ),
            Quat::from_rotation_y(0.8),
        );
    }
}
