//! The ox-cart: FeudalJapan's gissha - a lacquered cabin between two big
//! wheels, under a swept barrel roof whose eaves sweep UP front and back, on
//! two long shafts to a crossbar.
//!
//! The roof is the cart's tilt idiom turned to a different end: one swept
//! upper half-pipe, flared and raised at both ends, flattened by its own node
//! scale. The cane blinds hang front and back, so the one the chase camera
//! sees first is the pale panel at her stern - and under its edge the hems of
//! many silk sleeves are let out, one colour over the other, as the ladies of
//! the court did to be known by them. The side window is lit.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::craftwork::land_loads::{self as goods, pane};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, along, stock};
use super::super::dim;
use super::super::plan::Axle;
use super::bed::shown;
use super::errand::WagonErrand;
use super::running_gear::{self, NAVE_HALF_LENGTH, WheelStyle};
use super::stowage::{self, Goods, Place};
use super::{Bed, Bodywork, Books, Fit, Form, WagonPlan, board, half_pipe, line};

/// One axle under the cabin's middle; its wheels a little bigger than a
/// wagon's, as a gissha's are.
const AXLES: &[Axle] = &[Axle {
    at: -0.53,
    paired: true,
    radius: 1.04,
}];

const FORM: Form = Form {
    section: 0.60,
    bed: Bed::OnAxle(0.230),
    seat: None,
    axles: AXLES,
};

const LEVEL: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The cabin's height, as a fraction of the length.
const CABIN_H: f32 = 0.26;
/// The roof's node scale on y: a low barrel, not a dome.
const ROOF_SCALE_Y: f32 = 0.55;
/// The nave's size over a wagon's.
const NAVE: f32 = 1.3;
/// How deep the roof's barrel is bored: its shell's inside narrower than the
/// cabin, so the roof bears on the cabin's top edges (#1723). Bored 0.90 the
/// inside was wider than the cabin and its edges hung 1.8 mm outside the
/// cabin's walls - the roof rested on nothing.
const ROOF_HOLLOW: f32 = 0.88;

/// The silks, from the outermost in.
const SILKS: [Coat; 5] = [
    Coat::new([0.62, 0.12, 0.10], 0.70),
    Coat::new([0.82, 0.46, 0.44], 0.70),
    Coat::new([0.84, 0.78, 0.62], 0.70),
    Coat::new([0.22, 0.42, 0.22], 0.70),
    Coat::new([0.34, 0.14, 0.36], 0.70),
];

pub(super) struct OxCart;

impl OxCart {
    /// The roof's swept stations: the cabin's length and an overhang each
    /// way, the eaves flared and lifted at both ends.
    fn roof(plan: &WagonPlan) -> Vec<([f32; 3], f32)> {
        let (l, hw) = (plan.length, plan.half_w());
        let (a, f) = plan.bed_z();
        let (ln, ch, oh) = (f - a, l * CABIN_H, l * 0.07);
        (0..7)
            .map(|i| {
                let t = i as f32 / 6.0;
                let e = (2.0 * t - 1.0).powi(4);
                (
                    [
                        0.0,
                        ch - l * 0.004 + l * 0.045 * e,
                        a - oh + (ln + 2.0 * oh) * t,
                    ],
                    hw * (1.12 + 0.10 * e),
                )
            })
            .collect()
    }
}

impl Bodywork for OxCart {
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
        let (zc, ln) = ((a + fwd) * 0.5, fwd - a);
        let ft = plan.floor_t();
        let ch = l * CABIN_H;
        kids.push(board(
            [hw * 2.0, ch, ln],
            &c.paint,
            [0.0, ch * 0.5, zc],
            LEVEL,
            l * 0.006,
        ));
        for s in [-1.0f32, 1.0] {
            kids.push(board(
                [dim(l * 0.006), ch * 0.34, ln * 0.34],
                &c.lamp,
                [s * (hw + l * 0.001), ch * 0.62, zc - ln * 0.08],
                LEVEL,
                l * 0.002,
            ));
        }
        for (z, out) in [(a, -1.0f32), (fwd, 1.0)] {
            kids.push(board(
                [hw * 1.6, ch * 0.78, dim(l * 0.008)],
                &c.blind,
                [0.0, ch * 0.55, z + out * l * 0.002],
                LEVEL,
                l * 0.002,
            ));
        }
        let roof = Self::roof(plan);
        kids.push(half_pipe(
            &roof,
            ROOF_SCALE_Y,
            ROOF_HOLLOW,
            [0.0, 0.5],
            &c.paint,
        ));
        let gold = Coat::like(&c.brightwork);
        cabin(&mut books.coach, f, gold, [ch, zc, ln]);
        ridge(kids, &mut books.dress, f, &roof, gold);
        books
            .frame
            .block(f.p.timber, [hw * 2.0, ft, ln], [0.0, 0.0, zc]);
        running_gear::axles(&mut books.frame, f, [1.7, 0.034], ft * 0.2);
        running_gear::wheels(
            kids,
            f,
            WheelStyle {
                spokes: 16,
                broad: 0.075,
                tyre: false,
                nave: NAVE,
            },
        );
        shafts(kids, &mut books.dress, f, gold);
        stow(&mut books.goods, f);
        if f.kit.errand == WagonErrand::Kept {
            let at = Vec3::new(0.14 * k, ft * 0.5 + 0.030 * k, fwd + 0.20 * k);
            stowage::put(
                &mut books.goods,
                f,
                &goods::dog(goods::FUR),
                Place { at, turn: 0.2 },
                1.3,
            );
        }
    }

    fn lantern(&self, _: &WagonPlan, _: OrnatenessTier) -> Option<[f32; 3]> {
        None
    }

    fn perch(&self, plan: &WagonPlan) -> [f32; 3] {
        let (a, f) = plan.bed_z();
        [0.0, plan.length * (CABIN_H + 0.12), (a + f) * 0.5]
    }
}

/// What the lacquer carries: gilt corner irons, a lattice over the lit
/// window, a spray of plum on each side, the bound blinds with their tassels,
/// and the silks.
fn cabin(w: &mut Work, f: &Fit, gold: Coat, [ch, zc, ln]: [f32; 3]) {
    let (plan, k, p) = (f.plan, f.k, f.p);
    let (l, hw) = (plan.length, plan.half_w());
    let (a, fwd) = plan.bed_z();
    let red = p.wheel;
    // Two belts round her and four posts, all red over the black.
    for y in [0.028 * k, ch * 0.955] {
        for s in [-1.0f32, 1.0] {
            w.block(red, [0.020 * k, 0.040 * k, ln + 0.012 * k], [s * hw, y, zc]);
        }
        for z in [a, fwd] {
            w.block(red, [hw * 2.0, 0.040 * k, 0.018 * k], [0.0, y, z]);
        }
    }
    for s in [-1.0f32, 1.0] {
        for z in [a + 0.004 * k, fwd - 0.004 * k] {
            w.block(
                red,
                [0.036 * k, ch * 0.94, 0.036 * k],
                [s * (hw - 0.006 * k), ch * 0.5, z],
            );
            for y in [0.030 * k, ch * 0.5, ch * 0.945] {
                w.block(
                    gold,
                    [0.044 * k, 0.052 * k, 0.044 * k],
                    [s * (hw - 0.006 * k), y, z],
                );
            }
        }
        // The lattice.
        let (wz, wy) = (zc - ln * 0.08, ch * 0.62);
        let (hl, hh) = (ln * 0.17, ch * 0.17);
        let x = s * (hw + l * 0.004 + 0.006 * k);
        for e in [-1.0f32, 1.0] {
            w.block(
                red,
                [0.018 * k, 0.026 * k, hl * 2.0 + 0.05 * k],
                [x, wy + e * hh, wz],
            )
            .block(red, [0.018 * k, hh * 2.0, 0.026 * k], [x, wy, wz + e * hl]);
        }
        for i in 1..7 {
            let z = wz - hl + hl * 2.0 * i as f32 / 7.0;
            w.block(stock::SHADE, [0.012 * k, hh * 2.0, 0.012 * k], [x, wy, z]);
        }
        for y in [-0.33f32, 0.33] {
            w.block(
                stock::SHADE,
                [0.014 * k, 0.010 * k, hl * 2.0],
                [x, wy + y * hh, wz],
            );
        }
        // Plum blossom on its branch, in gold.
        let out = Vec3::X * s;
        let at = Vec3::new(s * (hw + 0.003), ch * 0.26, zc + ln * 0.05);
        w.put(&plum(gold, ln * 0.40, ch * 0.18, k), at, shown(out));
        let at = Vec3::new(s * (hw + 0.003), ch * 0.66, zc + ln * 0.33);
        w.put(&blossom(gold, 0.075 * k), at, shown(out));
    }
    // The blinds: their cane, their binding and a tassel either side; and on
    // the after one the silks let out under its edge.
    for (z, out) in [(a, -1.0f32), (fwd, 1.0)] {
        let face = z + out * (l * 0.006 + 0.002);
        for i in 0..9 {
            let y = ch * (0.20 + 0.70 * (i as f32 + 0.5) / 9.0);
            w.block(f.p.ash, [hw * 1.58, 0.006 * k, 0.008], [0.0, y, face]);
        }
        for x in [-0.80f32, -0.27, 0.27, 0.80] {
            w.block(
                red,
                [0.036 * k, ch * 0.76, 0.012],
                [x * hw, ch * 0.55, face],
            );
        }
        w.block(red, [hw * 1.66, 0.050 * k, 0.016], [0.0, ch * 0.90, face]);
        for x in [-0.53f32, 0.53] {
            let top = Vec3::new(x * hw, ch * 0.875, face + out * 0.012 * k);
            w.line(gold, &[top, top - Vec3::Y * 0.15 * k], 0.006 * k)
                .drum(
                    gold,
                    [0.018 * k, 0.026 * k],
                    (top - Vec3::Y * 0.16 * k).to_array(),
                    UPRIGHT,
                    0.4,
                )
                .drum(
                    goods::RED,
                    [0.026 * k, 0.085 * k],
                    (top - Vec3::Y * 0.21 * k).to_array(),
                    UPRIGHT,
                    0.45,
                );
        }
        if out < 0.0 {
            for (i, coat) in SILKS.into_iter().enumerate() {
                let drop = ch * (0.215 - 0.030 * i as f32);
                let z = face - 0.004 - 0.005 * (5 - i) as f32 * k;
                for s in [-1.0f32, 1.0] {
                    let q = |x: f32, y: f32| Vec3::new(s * x * hw, y, z);
                    let top = ch * 0.23;
                    let low = top - drop - 0.02 * k;
                    let sleeve = [
                        q(0.02, top),
                        q(0.02, low + 0.045 * k),
                        q(0.22, low + 0.008 * k),
                        q(0.46, low),
                        q(0.68 + 0.02 * i as f32, low + 0.030 * k),
                        q(0.76, top),
                    ];
                    pane(w, coat, &sleeve, Vec3::Y, Vec3::NEG_Z);
                }
            }
        }
    }
}

/// A flower of five petals, `r` across half, facing +Z.
fn blossom(coat: Coat, r: f32) -> Work {
    let mut petal = Work::new();
    petal.sheet(
        coat,
        &[
            [0.0, r * 0.14],
            [r * 0.30, r * 0.46],
            [r * 0.24, r * 0.86],
            [0.0, r * 0.96],
            [-r * 0.24, r * 0.86],
            [-r * 0.30, r * 0.46],
        ],
        0.0,
    );
    let mut w = Work::new();
    w.dialled(&petal, 5)
        .drum(coat, [r * 0.17, 0.008], [0.0; 3], along(Vec3::Z), 0.0);
    w
}

/// A branch of plum `hl` half across and `hh` half high.
fn plum(coat: Coat, hl: f32, hh: f32, k: f32) -> Work {
    let mut w = Work::new();
    let run = [
        [-hl, -hh * 0.7],
        [-hl * 0.45, -hh * 0.1],
        [hl * 0.15, -hh * 0.25],
        [hl * 0.8, hh * 0.45],
    ];
    w.strap(coat, &run, [0.022 * k, 0.010 * k], 0.008, 0.0)
        .strap(
            coat,
            &[[-hl * 0.45, -hh * 0.1], [-hl * 0.20, hh * 0.75]],
            [0.014 * k, 0.008 * k],
            0.008,
            0.001,
        );
    let flower = blossom(coat, 0.050 * k);
    for [x, y, by] in [
        [-0.20f32, 0.80, 1.0],
        [0.18, -0.10, 1.1],
        [0.80, 0.50, 1.0],
        [-0.72, -0.20, 0.9],
        [0.48, 0.45, 0.7],
    ] {
        w.put(
            &flower.scaled(by),
            Vec3::new(x * hl, y * hh, 0.0015),
            Quat::from_rotation_z(x * 4.0),
        );
    }
    w
}

/// The roof's ribs and eaves: gilt drops along both edges, a ridge pole with
/// a curl at either end - gilt all along on an Ornate cart - and a bell under
/// each upswept corner.
fn ridge(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, roof: &[([f32; 3], f32)], gold: Coat) {
    let (l, k) = (f.plan.length, f.k);
    let crown = |i: usize, off: f32| {
        let (p, r) = roof[i];
        Vec3::new(0.0, p[1] + r * ROOF_SCALE_Y + off, p[2])
    };
    if f.o == OrnatenessTier::Ornate {
        // A gilt ridge along the crown, stopping short of the eaves so it
        // cannot stand off their upswept ends.
        let run: Vec<([f32; 3], f32)> = roof[1..6]
            .iter()
            .map(|&(p, r)| ([0.0, p[1] + r * ROOF_SCALE_Y * 0.97, p[2]], dim(l * 0.009)))
            .collect();
        kids.push(line(&run, 6, &f.c.brightwork));
    }
    // Ribs over the barrel, one a station.
    for (i, &(p, r)) in roof.iter().enumerate() {
        let ends = i == 0 || i == 6;
        let coat = if ends { gold } else { f.p.wheel };
        let r = r * 1.004;
        let z = p[2]
            + if i == 0 {
                0.012 * k
            } else if i == 6 {
                -0.012 * k
            } else {
                0.0
            };
        let arc: Vec<Vec3> = (0..=8)
            .map(|j| {
                let a = 0.02 + (PI - 0.04) * j as f32 / 8.0;
                Vec3::new(a.cos() * r, p[1] + a.sin() * r * ROOF_SCALE_Y, z)
            })
            .collect();
        for s in arc.windows(2) {
            let mid = (s[0] + s[1]) * 0.5 - Vec3::new(0.0, p[1] - r * 0.4, z);
            let lap = (s[1] - s[0]) * 0.03;
            w.strip(
                coat,
                [s[0] - lap, s[1] + lap],
                [if ends { 0.040 } else { 0.022 } * k, 0.018 * k],
                mid,
            );
        }
        if ends {
            // A bell at either corner.
            for s in [-1.0f32, 1.0] {
                let at = Vec3::new(s * r * 0.97, p[1], z);
                w.line(
                    gold,
                    &[at + Vec3::Y * 0.004, at - Vec3::Y * 0.050 * k],
                    0.005 * k,
                )
                .drum(
                    gold,
                    [0.024 * k, 0.044 * k],
                    (at - Vec3::Y * 0.066 * k).to_array(),
                    UPRIGHT,
                    0.45,
                )
                .block(
                    goods::RED,
                    [0.020 * k, 0.060 * k, 0.004],
                    (at - Vec3::Y * 0.115 * k).to_array(),
                );
            }
        }
    }
    for (i, way) in [(0usize, -1.0f32), (6, 1.0)] {
        let from = crown(i, 0.0) - Vec3::Z * way * 0.05 * k;
        let run = [
            from,
            from + Vec3::new(0.0, 0.040, way * 0.060) * k,
            from + Vec3::new(0.0, 0.092, way * 0.070) * k,
            from + Vec3::new(0.0, 0.110, way * 0.030) * k,
        ];
        w.cane(
            gold,
            &run.iter()
                .enumerate()
                .map(|(j, v)| [v.x, v.y, v.z, (0.022 - 0.004 * j as f32) * k])
                .collect::<Vec<_>>(),
        );
    }
    if f.w != WearTier::Pristine {
        // Straw over a leak, held down with bamboo.
        let (p, r) = roof[2];
        for (i, a) in [0.95f32, 1.25].into_iter().enumerate() {
            let at = Vec3::new(
                a.cos() * r,
                p[1] + a.sin() * r * ROOF_SCALE_Y,
                p[2] + 0.05 * k,
            );
            let out = Vec3::new(a.cos(), a.sin() / ROOF_SCALE_Y, 0.0).normalize();
            let mut mat = Work::new();
            mat.block(
                goods::STRAW,
                [0.15 * k, 0.22 * k, 0.020 * k + 0.004 * i as f32],
                [0.0; 3],
            )
            .block(
                f.p.ash,
                [0.155 * k, 0.014 * k, 0.036 * k],
                [0.0, 0.06 * k, 0.0],
            );
            w.put(&mat, at, shown(out));
        }
    }
}

/// Two shafts forward to a crossbar, shod with gilt, a red cord wound about
/// the yoke, and the bench the driver steps up by, which is a luggage shelf.
fn shafts(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, gold: Coat) {
    let (plan, c, k) = (f.plan, f.c, f.k);
    let (l, hw, ft) = (plan.length, plan.half_w(), plan.floor_t());
    let (a, fwd) = plan.bed_z();
    let zc = (a + fwd) * 0.5;
    let sr = dim(l * 0.012);
    let nose = 0.49 * l;
    for s in [-1.0f32, 1.0] {
        let x = s * hw * 0.78;
        kids.push(line(
            &[
                ([x, -ft * 0.2, zc], sr),
                ([x, 0.0, fwd], sr),
                ([x, l * 0.03, (fwd + nose) * 0.5], sr),
                ([x * 0.92, l * 0.075, nose - l * 0.012], sr * 0.9),
            ],
            8,
            &c.timber,
        ));
        let end = Vec3::new(x * 0.92, l * 0.075, nose - l * 0.012);
        w.drum(
            gold,
            [sr * 1.35, 0.060 * k],
            (end - Vec3::new(0.0, 0.008, 0.030) * k).to_array(),
            along(Vec3::new(0.0, 0.25, 1.0)),
            0.0,
        )
        .drum(
            gold,
            [l * 0.015, 0.040 * k],
            [s * hw * 0.99, l * 0.085, nose - l * 0.012],
            along(Vec3::X),
            0.0,
        );
        for i in 0..4 {
            let at = [
                x * 0.92 + s * (0.012 + 0.018 * i as f32 - 0.03) * k,
                l * 0.083,
                nose - l * 0.012,
            ];
            w.drum(goods::RED, [l * 0.016, 0.014 * k], at, along(Vec3::X), 0.0);
        }
    }
    kids.push(line(
        &[
            ([-hw, l * 0.085, nose - l * 0.012], dim(l * 0.011)),
            ([hw, l * 0.085, nose - l * 0.012], dim(l * 0.011)),
        ],
        6,
        &c.timber,
    ));
    let y = ft * 0.5 + 0.014 * k;
    let deep = 0.34 * k;
    w.block(
        f.p.wheel,
        [hw * 1.72, 0.024 * k, deep],
        [0.0, y, fwd + deep * 0.5 + 0.004 * k],
    );
}

/// The errand on the shelf before the blind, and what hangs under the eaves
/// astern.
fn stow(w: &mut Work, f: &Fit) {
    let (plan, k) = (f.plan, f.k);
    let hw = plan.half_w();
    let (a, fwd) = plan.bed_z();
    let g = Goods::of(f);
    let y = plan.floor_t() * 0.5 + 0.026 * k;
    let z = fwd + 0.18 * k;
    stowage::put(w, f, &g.main, Place::turned(-0.08 * k, y, z, 0.0), 0.95);
    let x = hw * 0.62;
    stowage::put(w, f, &g.by[0], Place::turned(x, y, z, 0.3), 0.85);
    // A shelf astern under the blind for the rest.
    let s = plan.floor_t();
    w.block(
        f.p.wheel,
        [hw * 1.7, 0.024 * k, 0.20 * k],
        [0.0, -s * 0.1, a - 0.095 * k],
    );
    for e in [-1.0f32, 1.0] {
        stowage::put(
            w,
            f,
            &g.by[usize::from(e > 0.0)],
            Place::turned(e * hw * 0.62, 0.0, a - 0.105 * k, PI + e * 0.2),
            0.75,
        );
    }
}
