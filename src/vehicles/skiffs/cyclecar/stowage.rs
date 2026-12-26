//! What a cyclecar has aboard: the goods of her errand, and where each is
//! stowed.
//!
//! She is a cupboard with wheels, so nearly everything rides outside: on a
//! rack over the after bows of her canopy, where the chase camera looks down
//! on it, and in a pannier slung on either flank of the tail. A little goes on
//! the shelf behind the seat.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::machine_loads::{
    self as goods, BLUE, OXBLOOD, PINK, RED, STRAP, WICKER, YELLOW,
};
use super::super::super::craftwork::{Coat, Work, stock};
use super::errand::Errand;
use super::{Fit, pod};

/// How far what is stowed is let into what it stands on (m).
const BEDDED: f32 = 0.004;

const KRAFT: Coat = Coat::new([0.52, 0.36, 0.20], 0.92);
const GINGER: Coat = Coat::new([0.70, 0.32, 0.09], 0.95);

pub(super) fn stow(w: &mut Work, f: &Fit) {
    let (p, k) = (f.p, f.k);
    let shelf = pod::on_shelf(f);
    let mut put = |what: Work, at: Vec3, turn: f32| {
        w.put(
            &what.scaled(k),
            at - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    let up = |y: f32| Vec3::Y * y * k;
    let side = |x: f32| Vec3::X * x * k;
    match f.kit.errand {
        Errand::Parcels => {
            let top = roof_top(f);
            put(
                goods::parcel([0.25, 0.115, 0.17], KRAFT, stock::HEMP),
                top,
                PI,
            );
            put(
                goods::parcel([0.17, 0.080, 0.13], stock::LIME, RED),
                top + up(0.112) + side(0.025),
                0.35,
            );
            put(
                goods::parcel([0.10, 0.065, 0.085], BLUE, YELLOW),
                top + up(0.189) + side(0.005),
                -0.25,
            );
            put(
                goods::parcel([0.19, 0.12, 0.12], KRAFT.shade(1.25), RED),
                shelf,
                0.12,
            );
        }
        Errand::Breakfast => {
            let top = roof_top(f);
            put(goods::bottles(p.wood.shade(1.5)), top, PI);
            put(
                goods::parcel([0.15, 0.055, 0.11], PINK, stock::LIME),
                shelf,
                0.2,
            );
        }
        Errand::Kite => {
            let top = roof_top(f);
            put(goods::kite([RED, YELLOW], BLUE), top, 0.0);
        }
        Errand::Cat => {
            put(
                goods::sitting_cat([GINGER, stock::LIME], RED),
                shelf,
                PI - 0.25,
            );
            let top = roof_top(f);
            put(goods::dog_basket(BLUE), top, 0.0);
        }
        Errand::Office => {
            let top = roof_top(f);
            put(
                goods::suitcase([STRAP, p.bright], [0.25, 0.072, 0.17]),
                top,
                PI,
            );
            put(goods::bowler(OXBLOOD), top + up(0.070), 0.0);
        }
    }
    rack(w, f);
    match f.kit.errand {
        Errand::Parcels => {
            slung(
                w,
                f,
                &[
                    (1.0, goods::mail_bag(BLUE, YELLOW)),
                    (-1.0, goods::mail_bag(BLUE, YELLOW)),
                ],
            );
        }
        Errand::Breakfast => {
            let [mut a, mut b] = [goods::pannier(WICKER), goods::pannier(WICKER)];
            a.put(&goods::loaves(), Vec3::Y * 0.02, Quat::IDENTITY);
            b.put(&goods::papers(), Vec3::Y * 0.02, Quat::IDENTITY);
            slung(w, f, &[(1.0, a), (-1.0, b)]);
        }
        Errand::Office => {
            let mut a = goods::pannier(STRAP);
            a.put(
                &goods::umbrella(stock::SHADE, p.wood),
                Vec3::Y * 0.01,
                Quat::IDENTITY,
            );
            slung(w, f, &[(1.0, a)]);
        }
        Errand::Kite | Errand::Cat => {}
    }
}

/// How high the rack stands over the crown (m), its size, and where the
/// middle of it is along the pod (of the length).
const RACK_UP: f32 = 0.030;
const RACK: [f32; 2] = [0.29, 0.22];
const RACK_AT: f32 = -0.110;

/// The middle of the rack's top.
fn roof_top(f: &Fit) -> Vec3 {
    let z = f.plan.at(RACK_AT);
    let high = f.plan.crown_at(z + RACK[1] * f.k * 0.5);
    Vec3::new(0.0, high + RACK_UP * f.k, z)
}

/// A rack over the after bows: rails, slats, and four feet clamped to the
/// canopy's coaming bows.
fn rack(w: &mut Work, f: &Fit) {
    let (p, k) = (f.p, f.k);
    let at = roof_top(f);
    let y = at.y - 0.006 * k;
    let v = |x: f32, z: f32| Vec3::new(x * RACK[0] * 0.5 * k, y, at.z + z * RACK[1] * 0.5 * k);
    let ring = [
        v(-1.0, 1.0),
        v(-1.0, -1.0),
        v(1.0, -1.0),
        v(1.0, 1.0),
        v(-1.0, 1.0),
    ];
    w.line(p.bright, &ring, 0.007 * k);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.46;
        w.strip(
            p.wood.shade(1.5),
            [v(x, 1.0), v(x, -1.0)],
            [0.030 * k, 0.010 * k],
            Vec3::Y,
        );
    }
    // The feet: down to a rail of their own, which lies over the bows.
    for s in [-1.0f32, 1.0] {
        let a = 0.42;
        let on = |z: f32| f.on(z, s * a, 0.006 * k).0;
        let [aft, fore] = [super::CANOPY[0], RACK_AT + 0.060].map(|z| f.plan.at(z));
        let rail = [on(aft), on((aft + fore) * 0.5), on(fore)];
        w.line(p.bright, &rail, 0.0065 * k);
        for z in [-0.80f32, 0.80] {
            let top = v(s * 0.94, z);
            let foot = on(top.z.clamp(aft, fore));
            w.line(p.bright, &[top, foot], 0.0065 * k);
        }
    }
}

/// Bags slung on the flanks of the tail, each `(side, bag)` with its back to
/// the skin, and the strap over the tail that carries them.
fn slung(w: &mut Work, f: &Fit, bags: &[(f32, Work)]) {
    let k = f.k;
    let z = f.plan.at(-0.262);
    pod::over_the_tail(w, f, z, 1.32);
    for (s, bag) in bags {
        let (at, _) = f.on(z, s * 1.30, 0.0);
        // The back of a bag is at -Z of it: turned so that is inboard.
        let turn = Quat::from_rotation_y(s * FRAC_PI_2);
        let foot = Vec3::new(at.x - s * 0.018 * k, at.y - 0.115 * k, z);
        w.put(&bag.scaled(k), foot, turn);
    }
}
