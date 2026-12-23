//! What a wagon's bed is built from: the plank box with its painted sides,
//! the sprung bench, the driver's toe board, and the lanterns.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Mat3, Quat, Vec3};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;

use super::super::super::common::{cylinder, prim};
use super::super::super::craftwork::land_loads::pane;
use super::super::super::craftwork::{Work, along, fp4, lamp, stock};
use super::super::dim;
use super::{Coat, Fit, WagonPlan};

const UPRIGHT: crate::pds::types::Fp4 = super::super::super::craftwork::UPRIGHT;

/// How far a side leans out for every metre it is high.
const LEAN: f32 = 0.16;

/// The turn that shows a flat drawing on a face that looks `out`.
pub(super) fn shown(out: Vec3) -> Quat {
    let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
    Quat::from_mat3(&Mat3::from_cols(up.cross(out), up, out))
}

/// One side of a wagon's box: a plane that leans out, its top edge rising to
/// both ends.
#[derive(Clone, Copy, Debug)]
pub(super) struct Flank {
    hw: f32,
    /// The side's height amidships, and how much more it is at the ends (m).
    pub(super) h: f32,
    sheer: f32,
    lean: f32,
    pub(super) a: f32,
    pub(super) f: f32,
    pub(super) s: f32,
}

impl Flank {
    /// The side `s` of a box of sides `h` high whose ends stand `sheer`
    /// higher.
    pub(super) fn new(plan: &WagonPlan, h: f32, sheer: f32, s: f32) -> Self {
        let (a, f) = plan.bed_z();
        Self {
            hw: plan.half_w(),
            h,
            sheer,
            lean: LEAN,
            a,
            f,
            s,
        }
    }

    /// The height of the top edge at `z`.
    pub(super) fn top(&self, z: f32) -> f32 {
        let e = (2.0 * (z - self.a) / (self.f - self.a) - 1.0).clamp(-1.0, 1.0);
        self.h + self.sheer * e.powi(4)
    }

    /// Half the box's width at the height `y`.
    pub(super) fn half(&self, y: f32) -> f32 {
        self.hw + self.lean * y
    }

    /// The point `y` up at the station `z`, `off` outside the boards.
    pub(super) fn at(&self, z: f32, y: f32, off: f32) -> Vec3 {
        Vec3::new(self.s * self.half(y), y, z) + self.out() * off
    }

    /// The way the boards look.
    pub(super) fn out(&self) -> Vec3 {
        Vec3::new(self.s, -self.lean, 0.0).normalize()
    }

    /// The turn that shows a flat drawing on it.
    pub(super) fn shown(&self) -> Quat {
        shown(self.out())
    }

    /// The boards themselves, `off` outside, from the floor to the top edge.
    fn boards(&self, w: &mut Work, coat: Coat, foot: f32, off: f32) {
        const N: usize = 8;
        let mut rim = vec![self.at(self.f, foot, off), self.at(self.a, foot, off)];
        rim.extend((0..=N).map(|i| {
            let z = self.a + (self.f - self.a) * i as f32 / N as f32;
            self.at(z, self.top(z), off)
        }));
        pane(w, coat, &rim, Vec3::Z, self.out());
    }
}

/// What a box is, besides its floor.
#[derive(Clone, Copy, Debug)]
pub(super) struct BoxBed {
    /// Side height (m).
    pub(super) side: f32,
    /// How much higher the sides stand at both ends (m).
    pub(super) sheer: f32,
    /// A tailboard across the back.
    pub(super) tail: bool,
    /// Where the frame's standards are, as shares of the bed's length.
    pub(super) standards: &'static [f32],
}

/// The floor, two sides that lean out, a front board and a tailboard, in the
/// scheme's colour, all held in a frame of ash: a rail along each top edge, a
/// sill, standards, and corner posts with iron on them.
pub(super) fn box_bed(w: &mut Work, f: &Fit, b: BoxBed) -> [Flank; 2] {
    let (plan, p, k) = (f.plan, f.p, f.k);
    let (a, fwd) = plan.bed_z();
    let (ft, foot) = (plan.floor_t(), -plan.floor_t() * 0.5);
    let th = 0.026 * k;
    w.block(
        p.timber,
        [plan.half_w() * 2.0 - 0.004 * k, ft, fwd - a - 0.004 * k],
        [0.0, 0.0, (a + fwd) * 0.5],
    );
    let flanks = [-1.0f32, 1.0].map(|s| Flank::new(plan, b.side, b.sheer, s));
    for fl in &flanks {
        fl.boards(w, p.boards, foot, 0.0);
        fl.boards(w, p.boards, foot, -th);
        // The rail over the top edge, station by station.
        const N: usize = 6;
        let z = |i: usize| a + (fwd - a) * i as f32 / N as f32;
        for i in 0..N {
            let on = |z: f32| fl.at(z, fl.top(z) + 0.006 * k, -th * 0.5);
            let [p0, p1] = [on(z(i)), on(z(i + 1))];
            let lap = (p1 - p0) * 0.012;
            w.strip(
                p.frame,
                [p0 - lap, p1 + lap],
                [0.052 * k, (0.022 + 0.002 * (i % 2) as f32) * k],
                Vec3::Y,
            );
        }
        w.strip(
            p.frame,
            [fl.at(a, foot, 0.0), fl.at(fwd, foot, 0.0)],
            [0.040 * k, 0.026 * k],
            fl.out(),
        );
        for t in b.standards {
            let z = a + (fwd - a) * t;
            w.strip(
                p.frame,
                [
                    fl.at(z, foot - 0.020 * k, 0.004 * k),
                    fl.at(z, fl.top(z), 0.004 * k),
                ],
                [0.040 * k, 0.024 * k],
                fl.out(),
            );
        }
    }
    // The boards across, let into the sides.
    let across = |w: &mut Work, z: f32, high: f32, out: f32| {
        for off in [0.0, -th] {
            let half = |y: f32| flanks[1].half(y) - 0.002 * k;
            let rim = [
                [-half(foot), foot],
                [half(foot), foot],
                [half(high), high],
                [-half(high), high],
            ]
            .map(|[x, y]| Vec3::new(x, y, z + out * off));
            pane(w, p.boards, &rim, Vec3::X, Vec3::Z * out);
        }
        // Its capping.
        let half = flanks[1].half(high) - 0.010 * k;
        w.block(
            p.ash,
            [half * 2.0, 0.024 * k, 0.046 * k],
            [0.0, high, z - out * th * 0.5],
        );
    };
    across(w, fwd - 0.002 * k, flanks[0].top(fwd) * 0.99, 1.0);
    if b.tail {
        across(w, a + 0.002 * k, b.side * 0.92, -1.0);
    }
    // Corner posts, an iron strap round each.
    for fl in &flanks {
        for (z, out) in [(a, 1.0f32), (fwd, -1.0)] {
            let z = z + out * 0.012 * k;
            let top = fl.top(z) + 0.026 * k;
            w.strip(
                p.ash,
                [
                    fl.at(z, foot - 0.026 * k, -th * 0.4),
                    fl.at(z, top, -th * 0.4),
                ],
                [0.050 * k, 0.050 * k],
                fl.out(),
            )
            .strip(
                stock::IRON,
                [
                    fl.at(z, b.side * 0.30, -th * 0.4),
                    fl.at(z, b.side * 0.42, -th * 0.4),
                ],
                [0.056 * k, 0.056 * k],
                fl.out(),
            );
        }
    }
    flanks
}

/// Where a sprung bench stands.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bench {
    /// Station (m).
    pub(super) z: f32,
    /// The top of whatever carries it - the side tops, a riser (m).
    pub(super) base_y: f32,
    /// The seat's top (m).
    pub(super) seat_y: f32,
    /// How far out the springs' feet stand (m).
    pub(super) base_x: f32,
    /// The seat's width (m).
    pub(super) width: f32,
    /// A back rest.
    pub(super) back: bool,
}

/// A bench on two pairs of C springs: a board, its cushion with a welt round
/// it and buttons in it, a railed back, from the springs' feet on whatever
/// carries it up to the seat.
pub(super) fn sprung_bench(w: &mut Work, f: &Fit, b: Bench) {
    let (l, k, p) = (f.plan.length, f.k, f.p);
    let deep = l * 0.080;
    let (z, wide) = (b.z, b.width);
    let board = b.seat_y - 0.066 * k;
    w.block(p.ash, [wide, 0.022 * k, deep + 0.016 * k], [0.0, board, z])
        .block(
            p.seat,
            [wide - 0.020 * k, 0.046 * k, deep],
            [0.0, board + 0.032 * k, z],
        )
        .block(
            p.seat.shade(0.62),
            [wide - 0.012 * k, 0.010 * k, deep + 0.008 * k],
            [0.0, board + 0.034 * k, z],
        );
    // Three swells of stuffing.
    for i in -1..=1 {
        let x = i as f32 * wide * 0.32;
        w.drum(
            p.seat,
            [deep * 0.44, wide * 0.29],
            [x, board + 0.032 * k, z],
            along(Vec3::X),
            0.0,
        );
    }
    let sd = deep * 0.5;
    if b.back {
        let foot = z - sd - 0.004 * k;
        let lean = |y: f32| foot - 0.22 * y;
        for i in 0..5 {
            let x = (i as f32 / 4.0 - 0.5) * (wide - 0.05 * k);
            w.bar(
                p.ash,
                [x, board, lean(0.0)],
                [x, board + 0.190 * k, lean(0.190 * k)],
                0.022 * k,
            );
        }
        let rail = Vec3::new(0.0, board + 0.185 * k, lean(0.185 * k));
        w.block_turned(
            p.ash,
            [wide, 0.052 * k, 0.026 * k],
            rail.to_array(),
            fp4(Quat::from_rotation_x(-0.22)),
        );
    }
    let rise = board - b.base_y;
    for s in [-1.0f32, 1.0] {
        let x = s * (wide * 0.5 - l * 0.030);
        for e in [-1.0f32, 1.0] {
            let bow = [
                Vec3::new(s * b.base_x, b.base_y - 0.012 * k, z),
                Vec3::new(
                    s * b.base_x * 0.6 + x * 0.4,
                    b.base_y + rise * 0.22,
                    z + e * sd * 0.72,
                ),
                Vec3::new(x, b.base_y + rise * 0.62, z + e * sd * 0.72),
                Vec3::new(x, board, z + e * sd * 0.10),
            ];
            for pair in bow.windows(2) {
                w.strip(
                    stock::IRON,
                    [pair[0], pair[1]],
                    [0.030 * k, 0.010 * k],
                    Vec3::Z * e,
                );
            }
        }
    }
}

/// The driver's toe board, sloping up and forward from `z0` at `lift` over
/// the floor, `reach` long at `angle` (rad) above level, with a rail to put a
/// boot against and the brake lever beside it.
pub(super) fn footboard(w: &mut Work, f: &Fit, z0: f32, lift: f32, reach: f32, angle: f32) {
    let (k, p) = (f.k, f.p);
    let half = f.plan.half_w() * 0.95;
    let turn = Quat::from_rotation_x(-angle);
    let on = |d: f32, up: f32| Vec3::new(0.0, lift, z0) + turn * Vec3::new(0.0, up, d);
    let n = 4;
    for i in 0..n {
        let d = reach * (i as f32 + 0.5) / n as f32;
        w.block_turned(
            p.ash,
            [half * 2.0, 0.020 * k, reach / n as f32 - 0.006 * k],
            on(d, 0.0).to_array(),
            fp4(turn),
        );
    }
    for x in [-0.7f32, 0.7] {
        w.block_turned(
            stock::IRON,
            [0.034 * k, 0.010 * k, reach],
            (on(reach * 0.5, -0.013 * k) + Vec3::X * x * half).to_array(),
            fp4(turn),
        );
    }
    w.block_turned(
        stock::IRON,
        [half * 2.0, 0.030 * k, 0.012 * k],
        on(reach - 0.004 * k, 0.014 * k).to_array(),
        fp4(turn),
    );
    // The brake lever, with a leather grip.
    let foot = on(reach * 0.12, 0.0) - Vec3::X * half * 0.82;
    let top = foot + Vec3::new(-0.006, 0.300, 0.075) * k;
    w.line(stock::IRON, &[foot, top], 0.010 * k).line(
        p.seat,
        &[foot.lerp(top, 0.76), foot.lerp(top, 1.02)],
        0.016 * k,
    );
}

/// Where the near lantern hangs for a pair set at station `z`, on irons from
/// `y_base`, `x_out` out from the centreline (m).
pub(super) fn lantern_at(plan: &WagonPlan, z: f32, y_base: f32, x_out: f32) -> [f32; 3] {
    [x_out, y_base + plan.length * 0.07, z]
}

/// How much larger a wagon's lantern is than a boat's lamp.
const LANTERN: f32 = 1.75;

/// Two lanterns on irons off the bed's corners, `x_in` out from the
/// centreline where the irons leave her: her mood's own lamp round a flame.
pub(super) fn lanterns(
    kids: &mut Vec<Generator>,
    w: &mut Work,
    f: &Fit,
    [z, y_base]: [f32; 2],
    [x_in, x_out]: [f32; 2],
) {
    let (plan, k) = (f.plan, f.k);
    let size = LANTERN * k;
    let [wide, high] = lamp::FLAME.map(|v| v * size);
    // A flame in each lantern (#1925), at its own lamp.
    let ground = -plan.datum_height();
    let housing = lamp::housing(f.kit.mood(), [stock::IRON, stock::BRASS, stock::LIME]);
    for s in [-1.0f32, 1.0] {
        let [x, y, _] = lantern_at(plan, z, y_base, s * x_out);
        let foot = y - 0.044 * size;
        let run = [
            Vec3::new(s * x_in, y_base - 0.010 * k, z),
            Vec3::new(x, y_base + (foot - y_base) * 0.35, z),
            Vec3::new(x, foot + 0.006 * k, z),
        ];
        w.line(stock::IRON, &run, 0.011 * k).put(
            &housing.scaled(size),
            Vec3::new(x, y, z),
            Quat::from_rotation_y(FRAC_PI_2),
        );
        let glass = cylinder(dim(wide / 2.0), dim(high), 10, f.c.lamp.clone());
        kids.push(lights::lantern(prim(glass, [x, y, z], UPRIGHT), ground));
    }
}
