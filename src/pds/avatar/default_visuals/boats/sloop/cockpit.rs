//! The cockpit: an open well one looks down into, with a bench along either
//! side, a grating over its sole, a coaming round it, and the tiller.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use super::super::super::craftwork::{Work, along, faced, fp4, stock};
use super::super::profile::HullProfile;
use super::Paints;
use super::hull::{COCKPIT, DECK_INSET, SIDE_DECK};

/// How many stretches her sides are drawn in.
const N: usize = 6;

/// The well's own measures.
pub(super) struct Well<'a> {
    hull: &'a HullProfile,
    k: f32,
    after: f32,
    fore: f32,
    /// Where the foot well begins: as far aft as she is deep enough for it.
    /// Between there and the after end the bench goes right across.
    heel: f32,
    /// The heights of the deck edge amid it, the benches and the sole.
    rim: f32,
    seat: f32,
    sole: f32,
}

impl<'a> Well<'a> {
    pub(super) fn new(hull: &'a HullProfile, k: f32) -> Self {
        let rim = hull.sheer_z(-0.27 * hull.loa);
        let mut well = Self {
            hull,
            k,
            after: COCKPIT.0 * hull.loa,
            fore: COCKPIT.1 * hull.loa,
            heel: COCKPIT.0 * hull.loa,
            rim,
            seat: rim - 0.105 * k,
            sole: rim - 0.27 * k,
        };
        while well.within(well.heel, well.sole) < 0.10 * k && well.heel < well.fore - 0.4 * k {
            well.heel += 0.02 * k;
        }
        well
    }

    /// Half the width inside her planking at the height `y` over `z`; nothing
    /// where that is under her bottom.
    fn within(&self, z: f32, y: f32) -> f32 {
        let half = self.hull.half_beam_at(z);
        let down = (self.hull.sheer_z(z) - y) / (half * self.hull.section);
        (1.0 - down * down).max(0.0).sqrt() * half * 0.95
    }

    /// Half the width between the side decks at `z`.
    fn between(&self, z: f32) -> f32 {
        let deck = 2.0 * self.hull.half_beam * SIDE_DECK * 0.92;
        (self.hull.half_beam_at(z) * DECK_INSET - deck).max(0.05 * self.k)
    }

    /// How far out a bench reaches at `z`: to the planking at the height of
    /// the bearer under it, where she is the narrower.
    fn out(&self, z: f32) -> f32 {
        self.within(z, self.seat - 0.020 * self.k)
            .min(self.hull.half_beam_at(z) * DECK_INSET - 0.03 * self.k)
            .max(0.03 * self.k)
    }

    /// Where the lining stands at `z`: under the side deck's inner edge, or
    /// at the planking where she is narrower than that.
    fn lining(&self, z: f32) -> f32 {
        (self.between(z) + 0.012 * self.k).min(self.out(z) - 0.008 * self.k)
    }

    /// Half the width of the foot well at `z`.
    fn foot(&self, z: f32) -> f32 {
        (self.between(z) * 0.45)
            .clamp(0.045 * self.k, 0.12 * self.k)
            .min(self.within(z, self.sole))
    }

    /// The middle of the bench on `side` at the share `zf` of her length.
    pub(super) fn bench(&self, side: f32, zf: f32) -> Vec3 {
        let z = zf * self.hull.loa;
        Vec3::new(side * (self.foot(z) + self.out(z)) / 2.0, self.seat, z)
    }

    pub(super) fn build(&self, w: &mut Work, p: &Paints) {
        let (k, zf) = (self.k, self.fore);
        let zs: Vec<f32> = (0..=N)
            .map(|i| self.heel + (zf - self.heel) * i as f32 / N as f32)
            .collect();
        // A sheet laid level at `y` between two lines along her.
        let flat = fp4(Quat::from_rotation_x(FRAC_PI_2));
        let level = |w: &mut Work, coat, y: f32, a: &dyn Fn(f32) -> f32, b: &dyn Fn(f32) -> f32| {
            let mut outline: Vec<[f32; 2]> = zs.iter().map(|&z| [a(z), z]).collect();
            outline.extend(zs.iter().rev().map(|&z| [b(z), z]));
            w.sheet_turned(coat, &outline, [0.0, y, 0.0], flat);
        };
        level(
            w,
            stock::SHADE,
            self.sole,
            &|z| self.foot(z) + 0.010 * k,
            &|z| -self.foot(z) - 0.010 * k,
        );
        for side in [-1.0f32, 1.0] {
            // Two broad slats a bench, over a dark bearer.
            let across = |z: f32, f: f32| {
                let foot = self.foot(z) - 0.008 * k;
                side * (foot + (self.out(z) - foot) * f)
            };
            for [a, b] in [[0.0f32, 0.46], [0.54, 1.0]] {
                level(w, p.pale, self.seat, &|z| across(z, a), &|z| across(z, b));
            }
            level(
                w,
                stock::SHADE,
                self.seat - 0.012 * k,
                &|z| side * self.foot(z),
                &|z| side * self.out(z),
            );
            // Its lit front, and the lining from its back up to the deck.
            for pair in [[0usize, 2], [2, 4], [4, 6]] {
                let [a, b] = pair.map(|i| zs[i]);
                let run =
                    |x: &dyn Fn(f32) -> f32, y: f32| [a, b].map(|z| Vec3::new(side * x(z), y, z));
                w.strip(
                    p.bright,
                    run(&|z| self.foot(z), (self.seat + self.sole) / 2.0),
                    [self.seat - self.sole, 0.014 * k],
                    Vec3::X,
                )
                .strip(
                    p.lining,
                    run(
                        &|z| self.lining(z),
                        (self.seat + self.rim) / 2.0 + 0.005 * k,
                    ),
                    [self.rim - self.seat + 0.020 * k, 0.014 * k],
                    Vec3::X,
                );
            }
        }
        if self.heel > self.after {
            self.stern_bench(w, p);
        }
        self.grating(w, p);
        self.ends(w, p);
        self.coaming(w, p);
    }

    /// The bench across her stern where the foot well does not reach it.
    fn stern_bench(&self, w: &mut Work, p: &Paints) {
        let (k, za, zh) = (self.k, self.after, self.heel);
        let [a, b] = [self.out(za), self.out(zh)];
        w.sheet_turned(
            p.pale,
            &[[-a, za], [a, za], [b, zh], [-b, zh]],
            [0.0, self.seat, 0.0],
            fp4(Quat::from_rotation_x(FRAC_PI_2)),
        )
        .block(
            p.bright,
            [
                2.0 * self.foot(zh) + 0.020 * k,
                self.seat - self.sole,
                0.014 * k,
            ],
            [0.0, (self.seat + self.sole) / 2.0, zh],
        );
        for side in [-1.0f32, 1.0] {
            let y = (self.seat + self.rim) / 2.0 + 0.005 * k;
            let run = [za, zh].map(|z| Vec3::new(side * self.lining(z), y, z));
            let high = self.rim - self.seat + 0.020 * k;
            w.strip(p.lining, run, [high, 0.014 * k], Vec3::X);
        }
    }

    fn grating(&self, w: &mut Work, p: &Paints) {
        let (k, za, zf) = (self.k, self.heel, self.fore);
        let n = ((zf - za) / (0.085 * k)).round().max(3.0);
        for i in 0..=n as usize {
            let z = za + 0.04 * k + (zf - za - 0.08 * k) * i as f32 / n;
            w.block(
                p.pale,
                [2.0 * self.foot(z), 0.014 * k, 0.026 * k],
                [0.0, self.sole + 0.012 * k, z],
            );
        }
        for x in [-0.6f32, 0.0, 0.6] {
            w.block(
                p.pale,
                [0.018 * k, 0.018 * k, zf - za - 0.06 * k],
                [
                    x * self.foot(za + 0.1 * k),
                    self.sole + 0.010 * k,
                    (za + zf) / 2.0,
                ],
            );
        }
    }

    /// The bulkheads: whole abaft the well, and either side of the
    /// companionway ahead of it.
    fn ends(&self, w: &mut Work, p: &Paints) {
        let (k, za, zf) = (self.k, self.after, self.fore);
        // Cut to her own section, or its corners would show through her
        // planking where she is fine aft.
        let top = self.hull.sheer_z(za);
        let foot = if self.heel > za {
            self.seat - 0.02 * k
        } else {
            self.sole
        };
        let side: Vec<[f32; 2]> = [0.0f32, 0.5, 0.8, 1.0]
            .iter()
            .map(|t| {
                let y = top + (foot - top) * t;
                let wide = self.within(za, y).min(self.between(za) + 0.02 * k);
                [wide.max(0.004), y]
            })
            .collect();
        let mut outline: Vec<[f32; 2]> = side.iter().rev().copied().collect();
        outline.extend(side.iter().map(|p| [-p[0], p[1]]));
        w.sheet(p.bright, &outline, za + 0.006 * k);
        let (gap, wide) = (0.12 * k, self.between(zf) + 0.02 * k);
        for side in [-1.0f32, 1.0] {
            w.block(
                p.bright,
                [wide - gap, self.rim - self.sole + 0.02 * k, 0.014 * k],
                [
                    side * (gap + wide) / 2.0,
                    (self.rim + self.sole) / 2.0 + 0.01 * k,
                    zf - 0.006 * k,
                ],
            );
        }
        w.block(
            stock::SHADE,
            [2.0 * gap + 0.010 * k, 0.27 * k, 0.010 * k],
            [0.0, self.sole + 0.13 * k, zf - 0.006 * k],
        );
    }

    /// The coaming: a board on edge round three sides of the well.
    fn coaming(&self, w: &mut Work, p: &Paints) {
        let (k, loa) = (self.k, self.hull.loa);
        let at = |side: f32, z: f32| {
            Vec3::new(side * self.between(z), self.hull.sheer_z(z) + 0.022 * k, z)
        };
        let along = [self.fore, -0.236 * loa, -0.339 * loa, self.after];
        let mut ring: Vec<Vec3> = along.iter().map(|&z| at(-1.0, z)).collect();
        ring.extend(along.iter().rev().map(|&z| at(1.0, z)));
        for pair in ring.windows(2) {
            let run = pair[1] - pair[0];
            let over = run.normalize_or(Vec3::X) * 0.006 * k;
            w.strip(
                p.bright,
                [pair[0] - over, pair[1] + over],
                [0.066 * k, 0.020 * k],
                run.cross(Vec3::Y),
            );
        }
    }

    /// The tiller: a swept bar let into the rudder's head, its grip turned.
    pub(super) fn tiller(&self, w: &mut Work, p: &Paints) {
        let k = self.k;
        let loa = self.hull.loa;
        let [_, head, stern] = self.hull.stern_fitting();
        let at = |up: f32, z: f32| Vec3::new(0.0, head + up * k, stern + z * k);
        let path = [
            Vec3::new(0.0, head - loa * 0.018, stern - 0.010 * k),
            at(0.060, 0.10),
            at(0.098, 0.48),
            at(0.106, 0.58),
        ];
        w.rod(
            p.bright,
            path[0].to_array(),
            path[1].to_array(),
            0.017 * k,
            0.12,
        )
        .rod(
            p.bright,
            path[1].to_array(),
            path[2].to_array(),
            0.015 * k,
            0.2,
        )
        .rod(
            p.bright,
            path[2].to_array(),
            path[3].to_array(),
            0.011 * k,
            0.0,
        );
        let way = path[3] - path[2];
        w.drum(
            stock::BRASS,
            [0.015 * k, 0.012 * k],
            path[2].to_array(),
            along(way),
            0.0,
        )
        .drum(
            p.bright,
            [0.018 * k, 0.038 * k],
            path[3].to_array(),
            along(way),
            0.35,
        );
        // The brass that holds it in the rudder's head.
        w.block_turned(
            stock::BRASS,
            [0.044 * k, 0.050 * k, 0.050 * k],
            path[0].to_array(),
            faced(path[1] - path[0], Vec3::X),
        );
    }
}
