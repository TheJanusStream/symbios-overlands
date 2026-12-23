//! The chariot: two high wheels, a D-shaped car open at the back, and a pole
//! rising to a yoke at the nose - AncientClassical's wagon.
//!
//! The first two-wheeler in the family. The two-wheel anchor set is simply
//! one paired axle, and the BALANCE POINT is the car centred on it
//! ([`super::Bed::OnAxle`]), whatever the seed's wheelbase. Four spokes to a
//! wheel, the Greek wheel; six at Ornate.
//!
//! Her breastwork is where a potter would have painted: the sun on her
//! breast and on both flanks between two bands of the key pattern. And what
//! once carried a hero carries a sheep to market.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::catalogue::items::steampunk::wrought::{leaf, moved};
use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::common::quat_y;
use super::super::super::craftwork::land_loads::{self as goods, LEAF};
use super::super::super::craftwork::{Coat, Work, along, device, fp4, stock};
use super::super::dim;
use super::super::plan::Axle;
use super::bed::shown;
use super::errand::WagonErrand;
use super::running_gear::{self, NAVE_HALF_LENGTH, WheelStyle};
use super::stowage::{self, Goods, Place};
use super::{Bed, Bodywork, Books, Fit, Form, WagonPlan, board, line, turned};

/// One axle a little aft of centre, so the pole has the length ahead of it.
const AXLES: &[Axle] = &[Axle {
    at: -0.83,
    paired: true,
    radius: 1.0,
}];

const FORM: Form = Form {
    section: 1.05,
    bed: Bed::OnAxle(0.135),
    seat: None,
    axles: AXLES,
};

const LEVEL: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The nave's size over a wagon's: a chariot's hub is its strongest part.
const NAVE: f32 = 1.2;

/// The breastwork's kept arc, as a fraction of a full turn: the front and
/// both flanks, open at the back.
const ARC: f32 = 0.62;

pub(super) struct Chariot;

impl Bodywork for Chariot {
    fn form(&self) -> &'static Form {
        &FORM
    }

    fn nave(&self) -> f32 {
        NAVE_HALF_LENGTH * NAVE
    }

    fn build(&self, kids: &mut Vec<Generator>, books: &mut Books, f: &Fit) {
        let (plan, c, k) = (f.plan, f.c, f.k);
        let (l, hw) = (plan.length, plan.half_w());
        let (a, fwd) = plan.bed_z();
        let zc = (a + fwd) * 0.5;
        let ft = plan.floor_t();
        // The floor: a D - a turned disc cut to its front half, and a board
        // behind it.
        let rr = (fwd - a) * 0.5;
        kids.push(board(
            [hw * 2.0, ft, rr],
            &c.timber,
            [0.0, 0.0, zc - rr * 0.5],
            LEVEL,
            l * 0.004,
        ));
        kids.push(turned(
            &[
                (0.0, -ft * 0.5),
                (hw, -ft * 0.5),
                (hw, ft * 0.5),
                (0.0, ft * 0.5),
            ],
            24,
            false,
            &c.timber,
            [0.0, 0.0, zc],
            LEVEL,
            0.0,
            [0.0, 0.5],
        ));
        // The breastwork: ONE turned wall, bored thin and cut to the front
        // arc and the flanks. A Lathe's cut starts on its local +X and runs
        // toward +Z, so the quarter turn that centres the kept arc on the
        // nose is the arc's own middle less a right angle.
        let bh = plan.depth() * 1.05;
        kids.push(turned(
            &[(hw, 0.0), (hw * 1.03, bh * 0.6), (hw * 0.98, bh)],
            28,
            true,
            &c.boards,
            [0.0, 0.0, zc],
            quat_y(ARC * PI - FRAC_PI_2),
            0.93,
            [0.0, ARC],
        ));
        let rail: Vec<([f32; 3], f32)> = (0..9)
            .map(|i| {
                let ang = -ARC * PI + 2.0 * ARC * PI * i as f32 / 8.0;
                (
                    [ang.sin() * hw * 0.975, bh, zc + ang.cos() * hw * 0.975],
                    dim(l * 0.008),
                )
            })
            .collect();
        kids.push(line(&rail, 6, &c.brightwork));
        painted(&mut books.coach, f, [hw, bh, zc]);
        // Two bronze straps up the back edges, and a mat of rushes.
        for s in [-1.0f32, 1.0] {
            let ang = s * ARC * PI;
            let foot = Vec3::new(ang.sin() * hw * 0.975, 0.0, zc + ang.cos() * hw * 0.975);
            books
                .frame
                .line(stock::BRASS, &[foot, foot + Vec3::Y * bh], 0.020 * k);
        }
        books.frame.block(
            goods::STRAW,
            [hw * 1.5, 0.012 * k, rr * 1.5],
            [0.0, ft * 0.5 + 0.004 * k, zc - rr * 0.18],
        );
        running_gear::axles(&mut books.frame, f, [1.6, 0.030], ft * 0.2);
        running_gear::wheels(
            kids,
            f,
            WheelStyle {
                spokes: if f.o == OrnatenessTier::Ornate { 6 } else { 4 },
                broad: 0.12,
                tyre: true,
                nave: NAVE,
            },
        );
        pole(kids, &mut books.dress, f, [zc, rr, bh]);
        stow(&mut books.goods, f, [hw, bh, zc, rr]);
        if f.w != WearTier::Pristine {
            // A crack in the wall, sewn up with cord.
            for i in 0..4 {
                let y = bh * (0.30 + 0.13 * i as f32);
                let (at, out) = on_wall([hw, bh, zc], 1.05 + 0.03 * (i % 2) as f32, y, 0.001);
                books.coach.block_turned(
                    stock::HEMP,
                    [0.070 * k, 0.010 * k, 0.010 * k],
                    at.to_array(),
                    fp4(shown(out) * Quat::from_rotation_z(0.3 - 0.6 * (i % 2) as f32)),
                );
            }
        }
    }

    fn lantern(&self, _: &WagonPlan, _: OrnatenessTier) -> Option<[f32; 3]> {
        None
    }

    fn perch(&self, plan: &WagonPlan) -> [f32; 3] {
        let (a, f) = plan.bed_z();
        [0.0, plan.depth() * 1.05 + plan.length * 0.12, (a + f) * 0.5]
    }
}

/// The point on the outside of the breastwork `[hw, bh, zc]` at the angle
/// `ang` from the nose and the height `y`, `off` outside it, and the way it
/// looks there.
fn on_wall([hw, bh, zc]: [f32; 3], ang: f32, y: f32, off: f32) -> (Vec3, Vec3) {
    let t = y / bh;
    // The wall's three turned stations.
    let r = hw
        * if t < 0.6 {
            1.0 + 0.05 * t
        } else {
            1.03 - 0.125 * (t - 0.6)
        };
    let out = Vec3::new(ang.sin(), 0.0, ang.cos());
    (Vec3::new(0.0, y, zc) + out * (r + off), out)
}

/// Two bands of the key pattern round the breastwork, and between them the
/// sun three times.
fn painted(w: &mut Work, f: &Fit, wall: [f32; 3]) {
    let (k, p) = (f.k, f.p);
    let [hw, bh, _] = wall;
    let coat = p.gilt.clear_of(p.paint, stock::LIME);
    let s = bh * 0.090;
    // One key: a hook that turns in on itself.
    let mut key = Work::new();
    for ([x, y], [wide, high]) in [
        ([0.0f32, -0.85f32], [2.3f32, 0.30f32]),
        ([-0.85, 0.0], [0.30, 1.7]),
        ([-0.10, 0.85], [1.6, 0.30]),
        ([0.60, 0.30], [0.30, 1.1]),
        ([0.25, -0.20], [0.80, 0.30]),
    ] {
        key.block(coat, [wide * s, high * s, 0.018], [x * s, y * s, 0.0]);
    }
    let n = 2 * ((ARC * PI * hw * 0.92) / (s * 2.35)).round() as usize;
    for i in 0..n {
        let ang = (2.0 * (i as f32 + 0.5) / n as f32 - 1.0) * ARC * PI * 0.94;
        for y in [0.115f32, 0.875] {
            let (at, out) = on_wall(wall, ang, y * bh, -0.001);
            w.put(&key, at, shown(out));
        }
    }
    let half = (bh * 0.25).min(0.17 * k);
    for middle in [0.0f32, 1.28, -1.28] {
        let on =
            |[across, up]: [f32; 2]| on_wall(wall, middle + across / hw, bh * 0.495 + up, 0.003);
        w.put(
            &device::laid(f.kit.mood(), coat, half, on),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    }
    // A red ground behind each sun would drown it: a laurel leaf either side
    // instead.
    for middle in [0.64f32, -0.64] {
        for (i, turn) in [1.2f32, FRAC_PI_2, PI - 1.2].into_iter().enumerate() {
            let one = moved(&leaf(bh * 0.40, bh * 0.10, 0.0), turn, [0.0, -bh * 0.20]);
            let mut blade = Work::new();
            blade.sheet(p.trim, &one, 0.0012 * i as f32);
            let (at, out) = on_wall(wall, middle, bh * 0.495, 0.003);
            w.put(&blade, at, shown(out));
        }
    }
}

/// The pole, out of the floor's front and rising gently to the yoke, a ram's
/// head at its end, the straps of the yoke and the reins.
fn pole(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, [zc, rr, bh]: [f32; 3]) {
    let (plan, c, k, p) = (f.plan, f.c, f.k, f.p);
    let (l, hw, ft) = (plan.length, plan.half_w(), plan.floor_t());
    let fwd = plan.bed_z().1;
    let pr = dim(l * 0.017);
    let nose = 0.47 * l;
    let tip = [0.0, l * 0.050, nose - l * 0.02];
    kids.push(line(
        &[
            ([0.0, -ft * 0.2, zc - rr * 0.2], pr),
            ([0.0, 0.0, fwd], pr),
            ([0.0, l * 0.018, (fwd + nose) * 0.5], pr * 0.92),
            (tip, pr * 0.85),
        ],
        8,
        &c.timber,
    ));
    let bar = |u: f32| Vec3::new(u * hw * 1.2, l * 0.042 + l * 0.022 * u * u, nose - l * 0.06);
    let yoke: Vec<([f32; 3], f32)> = (0..5)
        .map(|i| (bar(-1.0 + 2.0 * i as f32 / 4.0).to_array(), dim(l * 0.011)))
        .collect();
    kids.push(line(&yoke, 6, &c.timber));
    // The lashing where they cross, and a collar of wool either side.
    let cross = bar(0.0);
    for x in [-0.03f32, 0.0, 0.03] {
        w.drum(
            stock::HEMP,
            [pr * 1.5, 0.018 * k],
            (cross + Vec3::X * x * k).to_array(),
            along(Vec3::X),
            0.0,
        );
    }
    for u in [-0.56f32, 0.56] {
        w.rod(
            goods::RED,
            bar(u * 0.72).to_array(),
            bar(u * 1.28).to_array(),
            l * 0.018,
            0.0,
        );
    }
    for u in [-1.0f32, 1.0] {
        w.drum(
            p.gilt,
            [l * 0.015, l * 0.022],
            bar(u).to_array(),
            along(Vec3::X),
            0.0,
        );
    }
    // The ram.
    let gold = if f.o == OrnatenessTier::Ornate {
        stock::BRASS
    } else {
        p.ash
    };
    let head = Vec3::from(tip) + Vec3::Z * 0.018 * k;
    let look = Vec3::new(0.0, -0.45, 1.0);
    w.drum(
        gold,
        [0.036 * k, 0.080 * k],
        head.to_array(),
        along(look),
        0.35,
    );
    for s in [-1.0f32, 1.0] {
        let eye = head + Vec3::new(s * 0.040, 0.012, -0.010) * k;
        let run: Vec<Vec3> = (0..9)
            .map(|i| {
                let a = 1.9 - i as f32 * 0.72;
                let r = (0.036 - 0.0032 * i as f32) * k;
                eye + Vec3::new(s * 0.0035 * i as f32 * k, a.sin() * r, -a.cos() * r)
            })
            .collect();
        w.line(p.gilt, &run, 0.011 * k)
            .line(p.gilt, &[run[0], head], 0.010 * k);
        // The reins, from the yoke's ends to the rail.
        let from = bar(s * 0.56) + Vec3::Y * 0.016 * k;
        let to = Vec3::new(s * hw * 0.30, bh + 0.004 * k, zc + hw * 0.925);
        w.line(
            p.seat,
            &super::super::super::craftwork::ropework::slack(from, to, 0.07 * k, 5),
            0.006 * k,
        );
    }
}

/// The errand on her floor, and a wreath of laurel over the rail when there
/// is nothing to carry.
fn stow(w: &mut Work, f: &Fit, [hw, bh, zc, rr]: [f32; 4]) {
    let k = f.k;
    let g = Goods::of(f);
    let y = f.plan.floor_t() * 0.5 + 0.010 * k;
    let by = (hw / (0.40 * k)).min(1.0);
    if f.kit.errand == WagonErrand::Kept {
        let mut one = Work::new();
        one.sheet(LEAF, &leaf(0.085 * k, 0.034 * k, 0.012 * k), 0.0);
        let r = 0.115 * k;
        // Over the back of the wall, where whoever comes after sees it.
        let mid = Vec3::new(0.0, bh * 0.62, zc + hw * 0.90);
        let turn = Quat::from_rotation_y(PI);
        let mut wreath = Work::new();
        wreath.annulus(LEAF, [r, 0.016 * k, 0.014 * k], 12, 0.0);
        for i in 0..18 {
            let a = i as f32 * 2.0 * PI / 18.0;
            let at = Vec3::new(a.cos() * r, a.sin() * r, 0.004 + 0.003 * (i % 3) as f32);
            wreath.put(
                &one,
                at,
                Quat::from_rotation_z(a + 1.1 + 0.9 * (i % 2) as f32),
            );
        }
        wreath.block(
            goods::RED,
            [0.050 * k, 0.030 * k, 0.026 * k],
            [0.0, -r, 0.0],
        );
        w.put(&wreath, mid, turn).line(
            stock::HEMP,
            &[
                mid + Vec3::Y * r,
                Vec3::new(0.0, bh + 0.004 * k, zc + hw * 0.965),
            ],
            0.006 * k,
        );
        stowage::put(
            w,
            f,
            &goods::dog(goods::FUR),
            Place::turned(0.10 * k, y, zc - rr * 0.30, 0.3),
            1.5 * by,
        );
        stowage::put(
            w,
            f,
            &g.by[0],
            Place::turned(-hw * 0.42, y, zc - rr * 0.10, 1.3),
            by,
        );
        return;
    }
    stowage::put(w, f, &g.main, Place::aft(0.0, y, zc - rr * 0.38), 1.05 * by);
    stowage::put(
        w,
        f,
        &g.by[0],
        Place::turned(hw * 0.44, y, zc + rr * 0.34, PI - 0.4),
        by,
    );
    let jar = goods::amphora(CLAY, stock::SHADE, 0.36);
    stowage::put(
        w,
        f,
        &jar,
        Place::turned(-hw * 0.42, y, zc + rr * 0.30, 0.8),
        by,
    );
}

const CLAY: Coat = Coat::new([0.55, 0.24, 0.12], 0.90);
