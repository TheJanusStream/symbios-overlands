//! The buckboard: a low flat bed slung between high wheels, a sprung seat on
//! a riser box, and a dash board at the front - the WildWest's light wagon.
//! Its crown is the SEAT's top, since its sides are only a hand high, so the
//! plan's section is the seat's height over the floor.
//!
//! Her bed is a tray, so her errand is all there is to see on it; a steer's
//! skull looks ahead from the dash and a lasso hangs on the seat.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::craftwork::land_loads as goods;
use super::super::super::craftwork::{Work, fp4, load, ropework, stock};
use super::super::plan::Axle;
use super::bed::{self, Bench, BoxBed, Flank};
use super::errand::WagonErrand;
use super::running_gear::{self, WAGON_WHEEL};
use super::stowage::{self, Goods, Place};
use super::{Bed, Bodywork, Books, Fit, Form, NEAR, WagonPlan, dressing};

/// The front wheels nearly the rear's size: a buckboard's bed is low and
/// narrow, so they turn clear under it without being small.
const AXLES: &[Axle] = &[
    Axle {
        at: 1.0,
        paired: true,
        radius: 0.90,
    },
    Axle {
        at: -1.0,
        paired: true,
        radius: 1.0,
    },
];

const FORM: Form = Form {
    section: 0.95,
    bed: Bed::Fixed(-0.400, 0.370),
    seat: Some(0.100),
    axles: AXLES,
};

/// The low sides' height, as a fraction of the length.
const LOW_SIDE: f32 = 0.045;

const STANDARDS: &[f32] = &[0.02, 0.34, 0.66, 0.98];

pub(super) struct Buckboard;

impl Buckboard {
    fn lantern_set(plan: &WagonPlan) -> (f32, f32, f32) {
        let l = plan.length;
        (
            plan.bed_z().1 - l * 0.02,
            l * LOW_SIDE,
            plan.half_w() + l * 0.030,
        )
    }
}

impl Bodywork for Buckboard {
    fn form(&self) -> &'static Form {
        &FORM
    }

    fn build(&self, kids: &mut Vec<Generator>, books: &mut Books, f: &Fit) {
        let (plan, k, p) = (f.plan, f.k, f.p);
        let (l, hw) = (plan.length, plan.half_w());
        let lo = l * LOW_SIDE;
        let flanks = bed::box_bed(
            &mut books.frame,
            f,
            BoxBed {
                side: lo,
                sheer: 0.0,
                tail: false,
                standards: STANDARDS,
            },
        );
        let ft = plan.floor_t();
        running_gear::axles(&mut books.frame, f, [1.7, 0.030], -ft * 0.2);
        running_gear::wheels(kids, f, WAGON_WHEEL);
        // The seat stands on a riser box, not on the low sides: it is the
        // tallest thing on her and the crown the plan publishes.
        let z = plan.seat_z();
        let riser = (plan.depth() - 0.225 * k).max(lo + 0.05 * k);
        let w = &mut books.frame;
        let (wide, deep) = (hw * 1.7, l * 0.075);
        w.block(p.paint, [wide, riser, deep], [0.0, riser * 0.5, z]);
        for x in [-0.5f32, 0.5] {
            w.block(
                p.ash,
                [0.034 * k, riser + 0.012 * k, deep + 0.020 * k],
                [x * wide, riser * 0.5, z],
            );
        }
        bed::sprung_bench(
            w,
            f,
            Bench {
                z,
                base_y: riser,
                seat_y: plan.depth(),
                base_x: hw * 0.85 - l * 0.012,
                width: hw * 2.0 * 1.04,
                back: true,
            },
        );
        // Her crest, on the back of the riser, over the load.
        let half = (riser * 0.40).min(0.10 * k);
        let at = Vec3::new(0.0, riser * 0.52, z - deep * 0.5);
        dressing::crest(&mut books.coach, f, at, Vec3::NEG_Z, half, wide * 0.46);
        dash(&mut books.frame, f, lo);
        dressing::panels(&mut books.coach, f, &flanks, STANDARDS);
        let a = plan.bed_z().0;
        if f.o != OrnatenessTier::Plain {
            let (z, y, x) = Self::lantern_set(plan);
            bed::lanterns(kids, &mut books.dress, f, [z, y], [flanks[1].half(y), x]);
        }
        cask_standing(&mut books.dress, f, z + deep * 0.5 + 0.12 * k);
        stow(&mut books.goods, f, &flanks, [a, z - deep * 0.5]);
        // A lasso over the end of the seat, and the dog beside it.
        let coil = ropework::coil(0.085 * k, k);
        let peg = Vec3::new(
            hw * 0.96,
            plan.depth() + 0.085 * k,
            z - l * 0.040 - 0.034 * k,
        );
        books
            .goods
            .put(&coil, peg, Quat::from_rotation_x(-PI / 2.0 - 0.22));
        stowage::dog(
            &mut books.goods,
            f,
            Vec3::new(-0.14 * k, plan.depth() - 0.020 * k, z),
        );
    }

    fn lantern(&self, plan: &WagonPlan, o: OrnatenessTier) -> Option<[f32; 3]> {
        (o != OrnatenessTier::Plain).then(|| {
            let (z, y, x) = Self::lantern_set(plan);
            bed::lantern_at(plan, z, y, x)
        })
    }

    fn perch(&self, plan: &WagonPlan) -> [f32; 3] {
        [0.0, plan.depth() + plan.length * 0.16, plan.seat_z()]
    }
}

/// The dash: a leathered board raked steeply up at the bed's front on two
/// irons, a rail over it, and on it the skull of a steer.
fn dash(w: &mut Work, f: &Fit, lo: f32) {
    let (plan, k, p) = (f.plan, f.k, f.p);
    let l = plan.length;
    let fwd = plan.bed_z().1;
    let turn = Quat::from_rotation_x(0.50);
    let foot = Vec3::new(0.0, lo * 0.4, fwd - 0.004 * k);
    let on = |x: f32, y: f32, z: f32| foot + turn * Vec3::new(x, y, z);
    let (half, high) = (plan.half_w() * 0.95, l * 0.105);
    let face = |w: &mut Work, coat, [x, y, z]: [f32; 3], at: Vec3| {
        w.block_turned(coat, [x, y, z], at.to_array(), fp4(turn));
    };
    face(
        w,
        p.seat,
        [half * 2.0, high, 0.020 * k],
        on(0.0, high * 0.5, 0.0),
    );
    face(
        w,
        p.ash,
        [half * 2.0 + 0.03 * k, 0.034 * k, 0.034 * k],
        on(0.0, high, 0.0),
    );
    for x in [-0.78f32, 0.0, 0.78] {
        face(
            w,
            stock::IRON,
            [0.026 * k, high + 0.02 * k, 0.034 * k],
            on(x * half, high * 0.48, 0.0),
        );
    }
    let skull = goods::steer_skull().scaled(1.15 * k);
    w.put(&skull, on(0.0, high * 0.86, 0.030 * k), turn);
    // The brake lever on the near side.
    let at = Vec3::new(plan.half_w() * 0.9, 0.0, fwd - 0.26 * k);
    let top = at + Vec3::new(0.0, 0.34 * k + lo * 0.5, 0.09 * k);
    w.line(stock::IRON, &[at, top], 0.010 * k).line(
        p.seat,
        &[at.lerp(top, 0.76), at.lerp(top, 1.02)],
        0.016 * k,
    );
}

/// The Ornate cask, standing before the seat, for the low sides have no room
/// to hang one.
fn cask_standing(w: &mut Work, f: &Fit, z: f32) {
    if f.o == OrnatenessTier::Ornate {
        let y = f.plan.floor_t() * 0.5;
        let x = -NEAR * f.plan.half_w() * 0.55;
        let barrel = load::barrel(&stowage::kit(f));
        stowage::put(w, f, &barrel, Place::turned(x, y, z, 0.0), 1.35);
    }
}

/// The whole errand on the flat of the bed, from the tail `a` to the riser.
fn stow(w: &mut Work, f: &Fit, flanks: &[Flank; 2], [a, z1]: [f32; 2]) {
    let (plan, k) = (f.plan, f.k);
    let g = Goods::of(f);
    let y = plan.floor_t() * 0.5;
    let half = plan.half_w();
    let at = |t: f32| a + (z1 - a) * t;
    stowage::put(w, f, &g.main, Place::aft(0.0, y, at(0.20)), 1.15);
    stowage::put(
        w,
        f,
        &g.by[0],
        Place::turned(half * 0.62, y, at(0.52), PI - 0.5),
        1.15,
    );
    stowage::put(
        w,
        f,
        &g.by[1],
        Place::turned(-half * 0.60, y, at(0.50), PI + 0.4),
        1.15,
    );
    stowage::put(
        w,
        f,
        &g.more,
        Place::turned(half * 0.36, y, at(0.80), 2.9),
        1.15,
    );
    if f.w != WearTier::Pristine {
        // The Worn mass: a sack more than she was built for.
        let sack = goods::sack(f.p.sack);
        stowage::put(
            w,
            f,
            &sack,
            Place::turned(-half * 0.45, y, at(0.78), 0.6),
            1.25,
        );
    }
    if f.w == WearTier::Battered {
        // And a tailboard that is only a rope any more.
        let [p0, p1] =
            [&flanks[0], &flanks[1]].map(|fl| fl.at(a + 0.012 * k, fl.h * 0.9, -0.012 * k));
        w.line(
            stock::HEMP,
            &ropework::slack(p0, p1, 0.05 * k, 5),
            0.010 * k,
        );
    }
    if f.kit.errand != WagonErrand::Kept {
        // What hangs, hangs from the back of the seat.
        let z = plan.seat_z() - plan.length * 0.040 - 0.075 * k;
        let y = plan.depth() + 0.095 * k;
        let [p0, p1] = [-0.80f32, 0.66].map(|x| Vec3::new(x * half, y, z));
        for end in [p0, p1] {
            w.line(
                stock::IRON,
                &[end, end + Vec3::new(0.0, 0.010, 0.050) * k],
                0.008 * k,
            );
        }
        stowage::hang(w, f, &g.hung, [p0, p1], 5, Vec3::NEG_Z);
    }
}
