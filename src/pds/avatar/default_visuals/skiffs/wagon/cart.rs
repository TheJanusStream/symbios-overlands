//! The cart: a plank box on four wheels, the front pair smaller, its sides
//! leaning out and rising to both ends, a sprung bench at the front, and from
//! Adorned up a tilt over five hoops and a pair of lanterns - the covered
//! wagon. The floor of every wagon theme that has no vehicle of its own, and
//! so the body with the most worlds to dress in.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::OrnatenessTier;
use crate::seeded_defaults::ThemeArchetype::*;

use super::super::super::craftwork::land_loads::{self as goods, RED, STRAW};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, load, stock};
use super::bed::{self, Bench, BoxBed, Flank};
use super::errand::WagonErrand;
use super::running_gear::{self, WAGON_WHEEL};
use super::stowage::{self, Goods, Place};
use super::{Bed, Bodywork, Books, FOUR_WHEELS, Fit, Form, WagonPlan, dressing, tilt};

const FORM: Form = Form {
    section: 0.72,
    bed: Bed::Fixed(-0.470, 0.370),
    seat: Some(0.290),
    axles: FOUR_WHEELS,
};

/// Her frame's standards, as shares of the bed.
const STANDARDS: &[f32] = &[0.02, 0.26, 0.50, 0.74, 0.98];

/// Whether a cart on this tier carries its tilt and lanterns.
pub(super) fn tilted(o: OrnatenessTier) -> bool {
    o != OrnatenessTier::Plain
}

pub(super) struct Cart;

impl Cart {
    /// Where its lantern pair hangs: at the bed's front corners, on irons off
    /// the side tops.
    fn lantern_set(plan: &WagonPlan) -> (f32, f32, f32) {
        let l = plan.length;
        (
            plan.bed_z().1 - l * 0.02,
            plan.depth(),
            plan.half_w() + l * 0.050,
        )
    }
}

impl Bodywork for Cart {
    fn form(&self) -> &'static Form {
        &FORM
    }

    fn build(&self, kids: &mut Vec<Generator>, books: &mut Books, f: &Fit) {
        let (plan, k) = (f.plan, f.k);
        let l = plan.length;
        let h = plan.depth();
        let flanks = bed::box_bed(
            &mut books.frame,
            f,
            BoxBed {
                side: h,
                sheer: l * 0.028,
                tail: true,
                standards: STANDARDS,
            },
        );
        let ft = plan.floor_t();
        running_gear::axles(&mut books.frame, f, [1.7, 0.030], -ft * 0.2);
        running_gear::wheels(kids, f, WAGON_WHEEL);
        let (z, top) = (plan.seat_z(), flanks[1].top(plan.seat_z()));
        let seat_y = h + l * 0.067;
        bed::sprung_bench(
            &mut books.frame,
            f,
            Bench {
                z,
                base_y: top,
                seat_y: seat_y.max(top + 0.13 * k),
                base_x: flanks[1].half(top) - 0.012 * k,
                width: plan.half_w() * 2.0 * 0.96,
                back: true,
            },
        );
        let fwd = plan.bed_z().1;
        bed::footboard(
            &mut books.frame,
            f,
            fwd - l * 0.010,
            h * 0.62,
            l * 0.11,
            0.55,
        );
        dressing::panels(&mut books.coach, f, &flanks, STANDARDS);
        let spared = dressing::spare_on_tail(&mut books.frame, f, h);
        let a = plan.bed_z().0;
        if !spared {
            let at = Vec3::new(0.0, h * 0.45, a);
            dressing::crest(
                &mut books.coach,
                f,
                at,
                Vec3::NEG_Z,
                h * 0.34,
                plan.half_w() * 0.88,
            );
        }
        if tilted(f.o) {
            tilt::pitch(kids, &mut books.dress, f, &flanks, z - l * 0.060);
            let (z, y, x) = Self::lantern_set(plan);
            let set = [z, y];
            bed::lanterns(kids, &mut books.dress, f, set, [flanks[1].half(y), x]);
        } else {
            corner_posts(&mut books.dress, f, &flanks);
        }
        dressing::cask(&mut books.dress, f, &flanks[1], a + (fwd - a) * 0.62);
        fittings(&mut books.dress, f, &flanks, spared);
        stow(&mut books.goods, f, &flanks);
        let seat = seat_y.max(top + 0.13 * k) - 0.020 * k;
        stowage::dog(&mut books.goods, f, Vec3::new(-0.15 * k, seat, z));
    }

    fn lantern(&self, plan: &WagonPlan, o: OrnatenessTier) -> Option<[f32; 3]> {
        tilted(o).then(|| {
            let (z, y, x) = Self::lantern_set(plan);
            bed::lantern_at(plan, z, y, x)
        })
    }

    fn perch(&self, plan: &WagonPlan) -> [f32; 3] {
        [0.0, plan.depth() + plan.length * 0.16, plan.seat_z()]
    }
}

/// What an open cart's four corners carry, in place of a tilt: her world's
/// knob.
fn corner_posts(w: &mut Work, f: &Fit, flanks: &[Flank; 2]) {
    let k = f.k;
    let mut knob = Work::new();
    let p = f.p;
    knob.block(
        p.ash,
        [0.040 * k, 0.080 * k, 0.040 * k],
        [0.0, 0.040 * k, 0.0],
    );
    match f.kit.style {
        Nordic => {
            // A beast that looks ahead or astern.
            knob.strip(
                p.ash,
                [Vec3::Y * 0.07 * k, Vec3::new(0.0, 0.15, 0.030) * k],
                [0.036 * k, 0.034 * k],
                Vec3::Z,
            )
            .strip(
                p.wheel,
                [
                    Vec3::new(0.0, 0.142, 0.010) * k,
                    Vec3::new(0.0, 0.158, 0.105) * k,
                ],
                [0.034 * k, 0.030 * k],
                Vec3::Y,
            )
            .strip(
                p.wheel,
                [
                    Vec3::new(0.0, 0.12, 0.030) * k,
                    Vec3::new(0.0, 0.118, 0.090) * k,
                ],
                [0.028 * k, 0.018 * k],
                Vec3::Y,
            );
        }
        Mesoamerican => {
            for (i, wide) in [0.075f32, 0.052, 0.030].into_iter().enumerate() {
                knob.block(
                    [RED, goods::YOLK, RED][i],
                    [wide * k, 0.024 * k, wide * k],
                    [0.0, (0.086 + 0.022 * i as f32) * k, 0.0],
                );
            }
        }
        PostApoc => {
            knob.drum(
                stock::IRON,
                [0.036 * k, 0.070 * k],
                [0.0, 0.110 * k, 0.0],
                UPRIGHT,
                0.0,
            )
            .drum(
                p.wheel,
                [0.037 * k, 0.034 * k],
                [0.0, 0.110 * k, 0.0],
                UPRIGHT,
                0.0,
            );
        }
        _ => {
            knob.drum(
                p.wheel,
                [0.034 * k, 0.014 * k],
                [0.0, 0.086 * k, 0.0],
                UPRIGHT,
                0.0,
            )
            .drum(
                p.gilt,
                [0.028 * k, 0.026 * k],
                [0.0, 0.102 * k, 0.0],
                super::super::super::craftwork::fp4(Quat::from_rotation_x(PI)),
                0.3,
            )
            .drum(
                p.gilt,
                [0.028 * k, 0.036 * k],
                [0.0, 0.132 * k, 0.0],
                UPRIGHT,
                0.75,
            );
        }
    }
    for fl in flanks {
        for (z, turn) in [(fl.a + 0.012 * k, PI), (fl.f - 0.012 * k, 0.0)] {
            let at = fl.at(z, fl.top(z) + 0.016 * k, -0.012 * k);
            w.put(&knob, at, Quat::from_rotation_y(turn));
        }
    }
}

/// What each world has nailed, hung or stood on her beside the paint.
fn fittings(w: &mut Work, f: &Fit, flanks: &[Flank; 2], spared: bool) {
    let (plan, k, p) = (f.plan, f.k, f.p);
    let (a, _) = plan.bed_z();
    let h = plan.depth();
    let seat = plan.seat_z();
    let axis = along(Vec3::Z);
    // The step up to the bench, on both sides.
    for fl in flanks {
        let z = seat - 0.02 * k;
        let foot = fl.at(z, -0.115 * k, 0.050 * k);
        for e in [-0.045f32, 0.045] {
            let top = fl.at(z + e * k, 0.012 * k, 0.012 * k);
            w.line(stock::IRON, &[top, foot + Vec3::Z * e * k], 0.007 * k);
        }
        w.block(p.ash, [0.075 * k, 0.016 * k, 0.130 * k], foot.to_array());
    }
    match f.kit.style {
        Nordic => {
            // Round shields along the rail, quartered, no two alike.
            let kinds: Vec<Work> = [
                [RED, stock::LIME],
                [p.wheel, stock::LIME],
                [stock::LIME, goods::BLUE],
            ]
            .iter()
            .map(|[one, two]| shield(*one, *two, 0.128 * k))
            .collect();
            for fl in flanks {
                for (i, t) in [0.335f32, 0.50, 0.665].into_iter().enumerate() {
                    let z = fl.a + (fl.f - fl.a) * t;
                    let j = if fl.s > 0.0 { i } else { 2 - i };
                    w.put(&kinds[j], fl.at(z, h * 0.70, 0.012 * k + 0.006), fl.shown());
                }
            }
        }
        Pirate => {
            if !spared {
                let wheel = goods::ships_wheel(p.ash, stock::BRASS, 0.20 * k);
                w.put(
                    &wheel,
                    Vec3::new(0.0, h * 0.56, a - 0.022 * k),
                    Quat::from_rotation_y(PI),
                );
            }
            let perch = Vec3::new(
                0.17 * k,
                h + plan.length * 0.067 + 0.126 * k,
                seat - plan.length * 0.040 - 0.044 * k,
            );
            w.put(
                &goods::parrot().scaled(1.35 * k),
                perch,
                Quat::from_rotation_y(2.4),
            );
        }
        Steampunk => {
            // She has no horse: she is wound up.
            if !spared {
                let mut key = Work::new();
                key.drum(
                    stock::BRASS,
                    [0.030 * k, 0.17 * k],
                    [0.0, 0.0, 0.060 * k],
                    axis,
                    0.0,
                )
                .drum(stock::BRASS, [0.062 * k, 0.020 * k], [0.0; 3], axis, 0.0);
                for e in [-1.0f32, 1.0] {
                    let mut wing = Work::new();
                    wing.annulus(stock::BRASS, [0.066 * k, 0.034 * k, 0.026 * k], 10, 0.0);
                    key.put(&wing, Vec3::new(e * 0.078, 0.0, 0.140) * k, Quat::IDENTITY);
                }
                let turn = Quat::from_rotation_y(PI) * Quat::from_rotation_z(0.35);
                w.put(&key, Vec3::new(0.0, h * 0.50, a - 0.004 * k), turn);
            }
        }
        PostApoc => {
            // Fuel nobody has any more, and tins that ring.
            let fl = &flanks[1];
            let mut can = Work::new();
            can.block(RED, [0.105, 0.150, 0.050], [0.0, 0.0, 0.030])
                .block(RED, [0.070, 0.024, 0.030], [0.0, 0.084, 0.030])
                .strap(
                    Coat::new([0.34, 0.05, 0.03], 0.9),
                    &[[-0.040, -0.060], [0.040, 0.060]],
                    [0.012; 2],
                    0.056,
                    0.030,
                )
                .block(stock::IRON, [0.112, 0.014, 0.056], [0.0, -0.030, 0.030]);
            let z = fl.a + (fl.f - fl.a) * 0.74;
            w.put(&can.scaled(k), fl.at(z, h * 0.52, 0.004), fl.shown());
        }
        RuralFarmland => {
            // The evening's milk, on a shelf under the tail.
            let y = -0.010 * k;
            w.block(
                p.ash,
                [plan.half_w() * 1.5, 0.020 * k, 0.130 * k],
                [0.0, y, a - 0.060 * k],
            );
            if !spared {
                let churn = goods::churn(Coat::metal([0.55, 0.57, 0.58], 0.35, 0.5));
                for x in [-0.26f32, 0.26] {
                    w.put(
                        &churn.scaled(1.1 * k),
                        Vec3::new(x * k, y + 0.006 * k, a - 0.064 * k),
                        Quat::IDENTITY,
                    );
                }
            }
        }
        _ => {}
    }
    // Every wagon has somewhere to put a bucket: under the after axle.
    let (z, y) = plan.axle_lines()[1];
    let pail = goods::bucket(&stowage::kit(f)).scaled(0.95 * k);
    let at = Vec3::new(0.18 * k, y - 0.150 * k, z);
    w.put(&pail, at, Quat::IDENTITY).line(
        stock::HEMP,
        &[
            at + Vec3::new(-0.050, 0.080, 0.0) * k,
            Vec3::new(0.18 * k, y, z),
            at + Vec3::new(0.050, 0.080, 0.0) * k,
        ],
        0.005 * k,
    );
}

/// A round shield of two colours, `r` across half, looking along +Z.
fn shield(one: Coat, two: Coat, r: f32) -> Work {
    let mut w = Work::new();
    let axis = along(Vec3::Z);
    w.drum(one, [r, 0.016], [0.0; 3], axis, 0.0);
    // Two opposite quarters in the other colour.
    for q in [0.0f32, PI] {
        let mut fan = vec![[0.0, 0.0]];
        fan.extend((0..=4).map(|i| {
            let a = q + FRAC_PI_2 * i as f32 / 4.0;
            [r * 0.95 * a.cos(), r * 0.95 * a.sin()]
        }));
        w.sheet(two, &fan, 0.012);
    }
    w.annulus(stock::IRON, [r * 0.97, r * 0.10, 0.022], 12, 0.002)
        .drum(
            stock::IRON,
            [r * 0.24, 0.044],
            [0.0, 0.0, 0.010],
            axis,
            0.45,
        );
    w
}

/// Her goods: a counter behind the tailboard for whoever comes after, a row
/// of what hangs along each side, and on an open cart the whole bed.
fn stow(w: &mut Work, f: &Fit, flanks: &[Flank; 2]) {
    let (plan, k, p) = (f.plan, f.k, f.p);
    let a = plan.bed_z().0;
    let h = plan.depth();
    let g = Goods::of(f);
    let inner = flanks[1].half(h * 0.8) - 0.034 * k;
    // The counter stands on two trestles.
    let y = h * 0.80;
    let (deep, z) = (0.34 * k, a + 0.20 * k);
    w.block(
        p.ash,
        [inner * 2.0, 0.020 * k, deep],
        [0.0, y - 0.010 * k, z],
    );
    for s in [-1.0f32, 1.0] {
        w.block(
            p.ash,
            [0.030 * k, y, deep * 0.8],
            [s * inner * 0.8, y * 0.5, z],
        );
    }
    stowage::put(w, f, &g.main, Place::aft(0.0, y, z + 0.02 * k), 1.0);
    let x = (inner - 0.10 * k).min(0.34 * k);
    if x > 0.24 * k {
        stowage::put(
            w,
            f,
            &g.by[0],
            Place::turned(x, y, z - 0.03 * k, PI - 0.2),
            0.95,
        );
        stowage::put(
            w,
            f,
            &g.by[1],
            Place::turned(-x, y, z - 0.02 * k, PI + 0.3),
            0.95,
        );
    }
    let long = plan.seat_z() - plan.length * 0.07 - (a + 0.42 * k);
    if tilted(f.o) {
        // More of it behind, where a look inside finds it.
        let y = plan.floor_t() * 0.5;
        stowage::put(
            w,
            f,
            &g.more,
            Place::turned(0.12 * k, y, a + 0.62 * k, 2.8),
            1.2,
        );
    } else {
        // An open bed, strawed, and loaded to the bench.
        let y = h * 0.42;
        let mid = a + 0.42 * k + long * 0.5;
        w.block(STRAW, [inner * 1.96, y, long], [0.0, y * 0.5, mid]);
        let sprig = |w: &mut Work, x: f32, z: f32, turn: f32| {
            w.block_turned(
                STRAW,
                [0.20 * k, 0.030 * k, 0.085 * k],
                [x, y + 0.004 * k, z],
                super::super::super::craftwork::fp4(
                    Quat::from_rotation_y(turn) * Quat::from_rotation_z(0.10),
                ),
            );
        };
        for i in 0..7 {
            let t = (i as f32 + 0.5) / 7.0;
            sprig(
                w,
                inner * 0.62 * (i as f32 * 2.4).sin(),
                a + 0.46 * k + long * t,
                i as f32 * 1.3,
            );
        }
        let one = |t: f32| a + 0.42 * k + long * t;
        stowage::put(
            w,
            f,
            &g.more,
            Place::turned(inner * 0.42, y, one(0.20), 1.8),
            1.25,
        );
        stowage::put(
            w,
            f,
            &g.more,
            Place::turned(-inner * 0.46, y, one(0.30), 1.2),
            1.25,
        );
        stowage::put(
            w,
            f,
            &load::barrel(&stowage::kit(f)),
            Place::turned(-inner * 0.5, y, one(0.80), 0.0),
            1.25,
        );
        stowage::put(
            w,
            f,
            &g.by[0],
            Place::turned(inner * 0.40, y, one(0.58), 2.2),
            1.25,
        );
        stowage::put(
            w,
            f,
            &g.by[1],
            Place::turned(-inner * 0.36, y, one(0.56), 1.0),
            1.2,
        );
    }
    // Along both sides, between the wheels, clear of the cask.
    for fl in flanks {
        let at = |t: f32| fl.at(fl.a + (fl.f - fl.a) * t, h * 0.94, 0.040 * k);
        let run: [f32; 2] = if f.kit.style == Nordic {
            [0.76, 0.90]
        } else if fl.s > 0.0 && (f.o == OrnatenessTier::Ornate || f.kit.style == PostApoc) {
            [0.36, 0.52]
        } else {
            [0.36, 0.72]
        };
        let n = ((run[1] - run[0]) / 0.085).round() as usize;
        if f.kit.errand == WagonErrand::Kept && fl.s < 0.0 {
            // The broom rides along the far side.
            let broom = goods::broom(&stowage::kit(f), 0.62).scaled(k);
            w.put(
                &broom,
                at(0.70) - Vec3::Y * 0.10 * k - fl.out() * 0.020 * k,
                Quat::from_rotation_x(-FRAC_PI_2),
            );
            continue;
        }
        let [p0, p1] = run.map(at);
        for end in [p0, p1] {
            w.line(stock::IRON, &[end, end - fl.out() * 0.050 * k], 0.008 * k);
        }
        stowage::hang(w, f, &g.hung, [p0, p1], n, Vec3::X * fl.s);
    }
}
