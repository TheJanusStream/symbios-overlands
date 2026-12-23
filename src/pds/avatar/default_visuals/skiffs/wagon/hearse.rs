//! The hearse: a tall glazed body on the cart's running gear, a coachman's
//! box seat high at the front, and lanterns lit on every tier -
//! GothicHorror's wagon, always in mourning black.
//!
//! Its glass is LIGHT, not a volume (#1359 rule 4): candle-lit bands on both
//! sides and the back. What is seen of them is what the tracery leaves: a row
//! of lancets between turned columns, each with its curtains drawn aside. And
//! since the theme has more trades than one, what stands on the roof behind
//! the rail is her errand - this may be an undertaker's, but today it carries
//! books.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::land_loads::{self as goods, RED, pane};
use super::super::super::craftwork::{Coat, UPRIGHT, Work, fp4, stock};
use super::super::dim;
use super::bed::{self, Bench, BoxBed, shown};
use super::running_gear::{self, WAGON_WHEEL};
use super::stowage::{self, Goods, Place};
use super::{Bed, Bodywork, Books, FOUR_WHEELS, Fit, Form, WagonPlan, board, dressing};

const FORM: Form = Form {
    section: 0.55,
    bed: Bed::Fixed(-0.470, 0.370),
    seat: Some(0.290),
    axles: FOUR_WHEELS,
};

const LEVEL: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The glazed body's height over the bed's sides, as a fraction of the length.
const BODY_H: f32 = 0.23;

const STANDARDS: &[f32] = &[0.02, 0.26, 0.50, 0.74, 0.98];

/// What the curtains are made of.
const VELVET: Coat = Coat::new([0.23, 0.02, 0.05], 0.95);

pub(super) struct Hearse;

impl Hearse {
    /// The glazed body's forward end (m), a little aft of the box seat.
    fn body_front(plan: &WagonPlan) -> f32 {
        plan.seat_z() - plan.length * 0.050
    }

    fn lantern_set(plan: &WagonPlan) -> (f32, f32, f32) {
        let l = plan.length;
        (
            Self::body_front(plan) - l * 0.012,
            plan.depth() + l * BODY_H * 0.35,
            plan.half_w() + l * 0.050,
        )
    }
}

impl Bodywork for Hearse {
    fn form(&self) -> &'static Form {
        &FORM
    }

    fn build(&self, kids: &mut Vec<Generator>, books: &mut Books, f: &Fit) {
        let (plan, c, k, p) = (f.plan, f.c, f.k, f.p);
        let (l, hw) = (plan.length, plan.half_w());
        let h = plan.depth();
        let flanks = bed::box_bed(
            &mut books.frame,
            f,
            BoxBed {
                side: h,
                sheer: 0.0,
                tail: true,
                standards: STANDARDS,
            },
        );
        let ft = plan.floor_t();
        running_gear::axles(&mut books.frame, f, [1.7, 0.030], -ft * 0.2);
        running_gear::wheels(kids, f, WAGON_WHEEL);
        dressing::panels(&mut books.coach, f, &flanks, STANDARDS);
        let (a, fwd) = plan.bed_z();
        let body_f = Self::body_front(plan);
        let (ln, zc) = (body_f - a, (a + body_f) * 0.5);
        let ch = l * BODY_H;
        // The body stands on the flared sides, on a sill as wide as they are.
        let half = hw + 0.016 * k;
        kids.push(board(
            [half * 2.0, ch, ln],
            &c.paint,
            [0.0, h + ch * 0.5 - l * 0.004, zc],
            LEVEL,
            l * 0.010,
        ));
        // The glass, drawn as light.
        let (wy, wh) = (h + ch * 0.52, ch * 0.62);
        for s in [-1.0f32, 1.0] {
            kids.push(board(
                [dim(l * 0.006), wh, ln * 0.80],
                &c.lamp,
                [s * (half + l * 0.001), wy, zc],
                LEVEL,
                l * 0.002,
            ));
        }
        kids.push(board(
            [half * 1.4, wh, dim(l * 0.006)],
            &c.lamp,
            [0.0, wy, a - l * 0.001],
            LEVEL,
            l * 0.002,
        ));
        let gilt = p.gilt.clear_of(p.paint, stock::LIME);
        let skin = l * 0.004 + 0.003;
        for s in [-1.0f32, 1.0] {
            let at = Vec3::new(s * (half + skin), wy, zc);
            tracery(
                &mut books.coach,
                f,
                at,
                Vec3::X * s,
                [ln * 0.41, wh * 0.52],
                5,
                gilt,
            );
        }
        let at = Vec3::new(0.0, wy, a - skin);
        tracery(
            &mut books.coach,
            f,
            at,
            Vec3::NEG_Z,
            [half * 0.73, wh * 0.52],
            2,
            gilt,
        );
        let spared = dressing::spare_on_tail(&mut books.frame, f, h);
        if !spared {
            let at = Vec3::new(0.0, h * 0.46, a);
            dressing::crest(&mut books.coach, f, at, Vec3::NEG_Z, h * 0.34, hw * 0.88);
        }
        let ry = h + ch - l * 0.004;
        kids.push(board(
            [half * 2.14, dim(l * 0.016), ln + l * 0.030],
            &c.paint,
            [0.0, ry + l * 0.006, zc],
            LEVEL,
            l * 0.012,
        ));
        let deck = ry + l * 0.014;
        roof(&mut books.dress, f, [half, ln * 0.5, zc, deck], gilt);
        // The coachman's box: a bench high at the front on a riser bedded
        // into the sides it stands between.
        let rise = ch * 0.45;
        let z = plan.seat_z();
        let w = &mut books.frame;
        w.block(
            p.paint,
            [hw * 2.0 + l * 0.006, rise + l * 0.008, l * 0.08],
            [0.0, h + rise * 0.5 - l * 0.004, z],
        );
        let seat_y = h + rise + l * 0.05;
        bed::sprung_bench(
            w,
            f,
            Bench {
                z,
                base_y: h + rise,
                seat_y,
                base_x: hw * 0.9 - l * 0.012,
                width: hw * 2.0 * 0.96,
                back: false,
            },
        );
        bed::footboard(w, f, fwd - l * 0.010, h * 0.62, l * 0.11, 0.55);
        let (lz, y, x) = Self::lantern_set(plan);
        bed::lanterns(kids, &mut books.dress, f, [lz, y], [half - 0.010 * k, x]);
        stow(&mut books.goods, f, [half, ln * 0.5, zc, deck]);
        stowage::dog(
            &mut books.goods,
            f,
            Vec3::new(-0.15 * k, seat_y - 0.020 * k, z),
        );
    }

    fn lantern(&self, plan: &WagonPlan, _: OrnatenessTier) -> Option<[f32; 3]> {
        let (z, y, x) = Self::lantern_set(plan);
        Some(bed::lantern_at(plan, z, y, x))
    }

    fn perch(&self, plan: &WagonPlan) -> [f32; 3] {
        let l = plan.length;
        [0.0, plan.depth() + l * (BODY_H + 0.06), plan.seat_z()]
    }
}

/// A row of `n` lancets over the lit pane about `at` that looks `out`: the
/// wall over each pointed arch, its curtains drawn aside, and a turned column
/// between every two.
fn tracery(w: &mut Work, f: &Fit, at: Vec3, out: Vec3, [hl, hh]: [f32; 2], n: usize, gilt: Coat) {
    let (k, p) = (f.k, f.p);
    let s = hl / n as f32;
    let turn = shown(out);
    let mut bay = Work::new();
    for e in [-1.0f32, 1.0] {
        let q = |x: f32, y: f32| Vec3::new(e * x * s, y * hh, 0.0);
        // The spandrel, up to the point of the arch.
        let arch = [
            q(1.02, 1.0),
            q(0.0, 1.0),
            q(0.0, 0.92),
            q(0.34, 0.76),
            q(0.60, 0.50),
            q(0.74, 0.16),
            q(1.02, 0.16),
        ];
        pane(&mut bay, p.paint, &arch, Vec3::Y, Vec3::Z);
        let drape = [
            q(1.0, -1.0),
            q(0.56, -1.0),
            q(0.60, -0.50),
            q(0.72, -0.22),
            q(0.34, 0.30),
            q(0.10, 0.86),
            q(1.0, 0.86),
        ]
        .map(|v| v - Vec3::Z * 0.0015);
        pane(&mut bay, VELVET, &drape, Vec3::Y, Vec3::Z);
        bay.block(
            gilt,
            [s * 0.34, 0.014 * k, 0.010 * k],
            [e * s * 0.84, -0.24 * hh, 0.0],
        );
    }
    // What she carries, against the light: a long lid with a candle at every
    // window, and one lead down the middle of the glass.
    let lead = p.paint.shade(0.7);
    let q = |x: f32, y: f32| Vec3::new(x * s, y * hh, 0.0) - Vec3::Z * 0.0018;
    let lid = [
        q(-0.62, -1.0),
        q(0.62, -1.0),
        q(0.62, -0.62),
        q(-0.62, -0.62),
    ];
    pane(&mut bay, lead, &lid, Vec3::Y, Vec3::Z);
    let candle = [
        q(-0.09, -0.62),
        q(0.09, -0.62),
        q(0.07, -0.18),
        q(-0.07, -0.18),
    ];
    pane(&mut bay, lead, &candle, Vec3::Y, Vec3::Z);
    let flame = [q(-0.07, -0.10), q(0.0, -0.14), q(0.07, -0.10), q(0.0, 0.10)];
    pane(&mut bay, RED, &flame, Vec3::Y, Vec3::Z);
    w.block_turned(
        p.paint,
        [hl * 2.0 + 0.06 * k, 0.030 * k, 0.030 * k],
        (at - Vec3::Y * hh).to_array(),
        fp4(turn),
    );
    let mut column = Work::new();
    column
        .drum(
            p.paint.shade(1.8),
            [0.013 * k, hh * 1.9],
            [0.0; 3],
            UPRIGHT,
            0.0,
        )
        .drum(
            gilt,
            [0.021 * k, 0.020 * k],
            [0.0, hh * 0.20, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(
            gilt,
            [0.021 * k, 0.020 * k],
            [0.0, -hh * 0.92, 0.0],
            UPRIGHT,
            0.0,
        );
    let along = turn * Vec3::X;
    for i in 0..n {
        let x = (2 * i + 1) as f32 * s - hl;
        w.put(&bay, at + along * x, turn);
    }
    for i in 0..=n {
        let x = 2.0 * i as f32 * s - hl;
        w.put(&column, at + along * x + out * 0.006 * k, turn);
    }
}

/// The roof's edge: a cornice with a row of drops under it, a rail on turned
/// posts, an urn at each corner - on an Ornate hearse with its plume - and
/// whoever sits on the rail.
fn roof(w: &mut Work, f: &Fit, [half, hl, zc, deck]: [f32; 4], gilt: Coat) {
    let (k, p) = (f.k, f.p);
    let (x, z) = (half * 1.03, hl + 0.026 * k);
    let mut drop = Work::new();
    drop.sheet(
        p.paint.shade(1.8),
        &[
            [0.0, -0.052 * k],
            [0.026 * k, -0.018 * k],
            [0.026 * k, 0.012 * k],
            [-0.026 * k, 0.012 * k],
            [-0.026 * k, -0.018 * k],
        ],
        0.0,
    );
    let under = deck - f.plan.length * 0.016;
    let n = (hl * 2.0 / (0.075 * k)).round() as usize;
    for s in [-1.0f32, 1.0] {
        for i in 0..n {
            let at = Vec3::new(
                s * half * 1.055,
                under,
                zc - hl + hl * 2.0 * (i as f32 + 0.5) / n as f32,
            );
            w.put(&drop, at, shown(Vec3::X * s));
        }
    }
    let m = (half * 2.0 / (0.075 * k)).round() as usize;
    for i in 0..m {
        let x = half * (2.0 * (i as f32 + 0.5) / m as f32 - 1.0);
        w.put(
            &drop,
            Vec3::new(x, under, zc - hl - 0.040 * k),
            shown(Vec3::NEG_Z),
        );
    }
    let corners = [[-1.0f32, -1.0f32], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .map(|[a, b]| Vec3::new(a * (x - 0.05 * k), deck, zc + b * (z - 0.06 * k)));
    let rail = 0.075 * k;
    let mut post = Work::new();
    post.drum(
        gilt,
        [0.009 * k, rail],
        [0.0, rail * 0.5, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(
        gilt,
        [0.015 * k, 0.014 * k],
        [0.0, rail * 0.45, 0.0],
        UPRIGHT,
        0.0,
    );
    for i in 0..4 {
        let [a, b] = [corners[i], corners[(i + 1) % 4]];
        w.line(gilt, &[a + Vec3::Y * rail, b + Vec3::Y * rail], 0.009 * k);
        let n = if i % 2 == 0 { 3 } else { 6 };
        for j in 1..n {
            w.put(&post, a.lerp(b, j as f32 / n as f32), Quat::IDENTITY);
        }
    }
    let mut urn = Work::new();
    urn.drum(
        gilt,
        [0.026 * k, 0.090 * k],
        [0.0, 0.042 * k, 0.0],
        UPRIGHT,
        0.4,
    )
    .drum(
        gilt,
        [0.036 * k, 0.050 * k],
        [0.0, 0.108 * k, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.5,
    )
    .drum(
        gilt,
        [0.036 * k, 0.030 * k],
        [0.0, 0.146 * k, 0.0],
        UPRIGHT,
        0.7,
    );
    if f.o == OrnatenessTier::Ornate {
        let quill = [
            [-0.010, 0.0],
            [0.010, 0.0],
            [0.030, 0.070],
            [0.026, 0.120],
            [0.0, 0.150],
            [-0.026, 0.120],
            [-0.030, 0.070],
        ]
        .map(|q: [f32; 2]| q.map(|v| v * k));
        for i in 0..5 {
            let mut one = Work::new();
            one.sheet(stock::SHADE, &quill, 0.0);
            let turn = Quat::from_rotation_y(i as f32 * 1.26) * Quat::from_rotation_x(0.42);
            urn.put(&one, Vec3::Y * 0.150 * k, turn);
        }
    } else {
        urn.drum(
            gilt,
            [0.012 * k, 0.026 * k],
            [0.0, 0.168 * k, 0.0],
            UPRIGHT,
            0.6,
        );
    }
    for at in corners {
        w.put(&urn, at - Vec3::Y * 0.004 * k, Quat::IDENTITY);
    }
    let sits = corners[2].lerp(corners[3], 0.33) + Vec3::Y * (rail + 0.006 * k);
    w.put(
        &goods::raven().scaled(1.5 * k),
        sits,
        Quat::from_rotation_y(2.5),
    );
}

/// The errand on the roof, its face to whoever comes after.
fn stow(w: &mut Work, f: &Fit, [half, hl, zc, deck]: [f32; 4]) {
    let k = f.k;
    let g = Goods::of(f);
    // Never higher than a gateway leaves her.
    let by = (f.headroom(deck) / (0.48 * k)).min(1.0);
    let z = zc - hl + 0.24 * k;
    stowage::put(w, f, &g.main, Place::aft(0.0, deck, z), by);
    let x = (half - 0.17 * k).min(0.31 * k);
    stowage::put(
        w,
        f,
        &g.by[0],
        Place::turned(x, deck, z + 0.06 * k, PI - 0.3),
        by * 0.9,
    );
    stowage::put(
        w,
        f,
        &g.by[1],
        Place::turned(-x, deck, z + 0.05 * k, PI + 0.4),
        by * 0.9,
    );
    stowage::put(
        w,
        f,
        &g.more,
        Place::turned(0.06 * k, deck, zc + hl * 0.30, 1.9),
        by,
    );
}
