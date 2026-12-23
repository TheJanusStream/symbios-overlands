//! What a roadster has aboard: the goods of her errand, and where each is
//! stowed.
//!
//! The chase camera rides behind her, so the piece that tells the errand
//! stands aft: on a rack over the tail deck, on the trunk an Ornate boat-tail
//! has there, on the back seat of a tourer - or on the roof of a closed one,
//! whose back seat nobody can see. A second piece rides beside the driver, a
//! third on a running board where the ladder of the tiers has left one free.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::{OrnatenessTier, RoadsterTop, WearTier};

use super::super::super::craftwork::machine_loads::{
    self as goods, OXBLOOD, PINK, RED, TAN, YELLOW, wire,
};
use super::super::super::craftwork::{Coat, Work, load, stock};
use super::coachwork::{self, NEAR_SIDE};
use super::errand::Errand;
use super::{Fit, TailMount, cockpit, dressing, hardtop};

/// How far what is stowed is let into what it stands on (m).
const BEDDED: f32 = 0.004;

pub(super) fn stow(w: &mut Work, f: &Fit) {
    let (p, k) = (f.p, f.k);
    let open = f.top == RoadsterTop::Open;
    let hold = hold(w, f);
    let seat = cockpit::on_seat(f, 1.0);
    let board = board(f);
    let mut put = |what: Work, at: Vec3, turn: f32| {
        w.put(
            &what.scaled(k),
            at - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    let up = |y: f32| Vec3::Y * y * k;
    let kit = load::Kit {
        wood: p.wood,
        pale: p.pale,
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    // Everything on the hold shows its front aft, where the player is.
    match f.kit.errand {
        Errand::Touring => {
            put(
                goods::suitcase([TAN, p.bright], [0.36, 0.095, 0.20]),
                hold,
                PI,
            );
            put(
                goods::suitcase([OXBLOOD, p.bright], [0.29, 0.080, 0.17]),
                hold + up(0.093),
                PI + 0.10,
            );
            put(
                goods::hat_box(stock::LIME, RED, 0.068),
                hold + up(0.170) + Vec3::X * 0.045 * k,
                0.4,
            );
            if open {
                put(load::blanket(&kit), seat, 0.25);
            }
            if let Some(at) = board {
                put(
                    goods::suitcase([TAN, p.bright], [0.24, 0.13, 0.085]),
                    at,
                    FRAC_PI_2,
                );
            }
        }
        Errand::Picnic => {
            put(goods::hamper(), hold, PI);
            if open {
                put(goods::croquet(p.pale), seat, PI);
            }
            if let Some(at) = board {
                if open {
                    put(load::blanket(&kit), at, FRAC_PI_2);
                } else {
                    put(goods::croquet(p.pale), at, FRAC_PI_2);
                }
            }
        }
        Errand::Dog => {
            let fur = [
                Coat::new([0.66, 0.60, 0.48], 0.95),
                Coat::new([0.30, 0.15, 0.06], 0.95),
                RED,
            ];
            if open {
                put(goods::dog(fur, p.bright).scaled(1.12), seat, 0.0);
                put(goods::dog_basket(RED), hold, PI);
            } else {
                // In her basket on the outside: she would not have it closed.
                put(goods::dog_basket(RED), hold, PI);
                put(goods::dog(fur, p.bright), hold + up(0.072), 0.0);
            }
        }
        Errand::Flowers => {
            put(goods::flower_crate(p.pale), hold, 0.0);
            if open {
                put(
                    goods::bouquet(stock::LIME, PINK),
                    seat + Vec3::new(0.030, 0.0, 0.0) * k,
                    0.0,
                );
                put(
                    goods::bouquet(stock::LIME, YELLOW),
                    seat + Vec3::new(-0.055, 0.0, -0.040) * k,
                    0.8,
                );
            }
            if let Some(at) = board {
                put(goods::flower_crate(p.pale).scaled(0.9), at, FRAC_PI_2);
            }
            // A wreath hung on the radiator.
            let plan = f.plan;
            let at = Vec3::new(
                0.0,
                plan.crown_at(plan.nose_z()) * 0.10,
                plan.radiator_z() + 0.020 * k,
            );
            put(goods::wreath(0.088), at, 0.0);
        }
        Errand::Polished => {
            put(goods::wash_pail(ZINC, TAN), hold + Vec3::X * -0.05 * k, PI);
            put(
                goods::ball_of_waste(stock::LIME),
                hold + Vec3::X * 0.08 * k,
                0.0,
            );
            if let Some(at) = board {
                put(
                    goods::suitcase([p.wood, p.bright], [0.24, 0.085, 0.12]),
                    at,
                    FRAC_PI_2,
                );
            }
        }
    }
}

const ZINC: Coat = Coat::metal([0.56, 0.60, 0.62], 0.38, 0.5);

/// The middle of the place her chief load stands on, and the rack under it
/// where that place needs one.
fn hold(w: &mut Work, f: &Fit) -> Vec3 {
    let (plan, k) = (f.plan, f.k);
    let l = plan.length;
    let open = f.top == RoadsterTop::Open;
    if let Some(bench) = plan.bench_z() {
        if open {
            return Vec3::new(0.0, cockpit::on_bench(f, bench), bench + 0.060 * l);
        }
        // Over the doors, where the roof is highest.
        let top = hardtop::roof(plan);
        let y = top.y + 0.024 * k;
        rack(
            w,
            f,
            Vec3::new(0.0, y, top.z),
            [0.40 * k, 0.22 * k],
            |x, z| Vec3::new(x * 0.8, top.y - 0.030 * k, z * 0.7 + top.z * 0.3),
        );
        return Vec3::new(0.0, y, top.z);
    }
    if matches!(plan.tail_mount(), TailMount::Deck { .. }) && f.ornateness == OrnatenessTier::Ornate
    {
        let (size, foot) = dressing::trunk_place(plan);
        return foot + Vec3::Y * size[1];
    }
    let z = -0.384 * l;
    let y = plan.crown_at(-0.350 * l) + 0.012 * k;
    rack(w, f, Vec3::new(0.0, y, z), [0.36 * k, 0.082 * l], |x, z| {
        let x = x.clamp(-0.6 * plan.half_width_at(z), 0.6 * plan.half_width_at(z));
        Vec3::new(x, plan.crown_at(z) * 0.74, z)
    });
    Vec3::new(0.0, y, z)
}

/// A plated rack `[wide, deep]` whose slats' tops are at `at`, on four legs
/// that end where `foot` says for the corner over it.
fn rack(w: &mut Work, f: &Fit, at: Vec3, [wide, deep]: [f32; 2], foot: impl Fn(f32, f32) -> Vec3) {
    let (p, k) = (f.p, f.k);
    let y = at.y - 0.004 * k;
    let v = |x: f32, z: f32| Vec3::new(at.x + x * wide * 0.5, y, at.z + z * deep * 0.5);
    let ring = [
        v(-1.0, 1.0),
        v(-1.0, -1.0),
        v(1.0, -1.0),
        v(1.0, 1.0),
        v(-1.0, 1.0),
    ];
    wire(w, p.bright, &ring, 0.008 * k);
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 0.36;
        w.strip(
            p.pale,
            [v(x, 1.0), v(x, -1.0)],
            [0.030 * k, 0.010 * k],
            Vec3::Y,
        );
    }
    for x in [-0.72f32, 0.72] {
        for z in [-1.0f32, 1.0] {
            let top = v(x, z);
            wire(w, p.bright, &[top, foot(top.x, top.z)], 0.007 * k);
        }
    }
}

/// The middle of a running board's top that nothing else stands on, or `None`
/// where the side-mount has one and the jerrycan the other.
fn board(f: &Fit) -> Option<Vec3> {
    let side = if f.ornateness == OrnatenessTier::Plain {
        NEAR_SIDE
    } else if f.wear < WearTier::Battered {
        -NEAR_SIDE
    } else {
        return None;
    };
    let b = coachwork::board(f.plan);
    let inner = b.inner.max(f.plan.side_at(0.0, b.top) + 0.010 * f.k);
    Some(Vec3::new(
        side * (inner + b.outer) * 0.5,
        b.top + 0.003 * f.k,
        (b.front + b.back) * 0.5,
    ))
}
