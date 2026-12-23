//! The coachroof: a low house with varnished sides under a cambered canvas
//! top, three round ports a side, grab rails, and in its after end a
//! companionway one can look down into.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::{Generator, UvMapping};
use crate::pds::types::{Fp2, Fp3};

use super::super::super::common::{bevel, cylinder, prim, quat_x, quat_xyzw, with_shape};
use super::super::super::craftwork::{Coat, Grain, Work, along, stock, thrown};
use super::super::profile::HullProfile;
use super::super::{BoatColours, dim};
use super::Paints;
use super::hull::{COCKPIT, OPEN, line, sweep};

/// How much narrower the house is at its fore end, and how far its sides bow
/// out between.
const TAPER: f32 = 0.34;
const BOW: f32 = 0.10;

/// The camber of its top, as the squash of the round it is a cap of.
const CAMBER: f32 = 0.20;

/// Where the ports sit along it, as shares of its length.
const PORTS: [f32; 3] = [0.20, 0.50, 0.78];

/// Half the width of the companionway.
const GAP: f32 = 0.125;

/// The house's own measures, all read off the hull it stands on.
pub(super) struct House {
    k: f32,
    /// Its ends, and where the companionway begins abaft it.
    z0: f32,
    z1: f32,
    after: f32,
    /// Half its width at its after end.
    half: f32,
    /// How far its sides stand over the sheer.
    tall: f32,
    /// The height of its eave at either end, and of the sheer under it.
    eave: [f32; 2],
    sheer: [f32; 2],
}

impl House {
    pub(super) fn new(hull: &HullProfile, k: f32) -> Self {
        let loa = hull.loa;
        let after = COCKPIT.1 * loa;
        let (z0, z1) = (after + OPEN * loa, 0.215 * loa);
        let tall = 0.0414 * loa;
        let sheer = [hull.sheer_z(z0), hull.sheer_z(z1)];
        Self {
            k,
            z0,
            z1,
            after,
            half: 0.62 * hull.half_beam,
            tall,
            eave: [sheer[0] + tall, sheer[1] + tall * 0.86],
            sheer,
        }
    }

    fn long(&self) -> f32 {
        self.z1 - self.z0
    }

    /// Half the width of the sides at the share `t` of its length.
    fn half_at(&self, t: f32) -> f32 {
        self.half * (1.0 - TAPER * t + BOW * (PI * t).sin())
    }

    fn eave_at(&self, t: f32) -> f32 {
        self.eave[0] + (self.eave[1] - self.eave[0]) * t - 0.004 * self.k
    }

    /// The point of the top over `x` at the share `t` of its length.
    pub(super) fn roof(&self, x: f32, t: f32) -> Vec3 {
        let half = self.half_at(t) * 1.05;
        let y = self.eave_at(t) + CAMBER * (half * half - x * x).max(0.0).sqrt();
        Vec3::new(x, y, self.z0 + self.long() * t)
    }

    /// Half the width the top has at the share `t` of its length.
    pub(super) fn half_roof(&self, t: f32) -> f32 {
        self.half_at(t) * 1.05
    }

    /// The middle of the port at the share `t` on `side`, and the way it
    /// looks.
    fn port(&self, t: f32, side: f32) -> (Vec3, Vec3) {
        let step = 0.01;
        let slope = (self.half_at(t + step) - self.half_at(t)) / (step * self.long());
        let y = self.sheer[0] + (self.sheer[1] - self.sheer[0]) * t + self.tall * 0.50;
        (
            Vec3::new(
                side * (self.half_at(t) + 0.001),
                y,
                self.z0 + self.long() * t,
            ),
            Vec3::new(side, 0.0, -slope).normalize(),
        )
    }

    /// The house, its top and the hood, and what is fitted to them in `w`.
    pub(super) fn build(
        &self,
        kids: &mut Vec<Generator>,
        w: &mut Work,
        c: &BoatColours,
        p: &Paints,
    ) {
        let (k, long) = (self.k, self.long());
        // A box laid along her with its shoulders rounded. Its own Y runs
        // ahead, so that is the way it narrows.
        let high = 0.20 * k;
        let fall = (self.eave[0] - self.eave[1]).atan2(long);
        let mut sides = with_shape(
            bevel(
                [2.0 * self.half, long, high].map(dim),
                0.045 * k,
                3,
                Grain::Wood.over(c.brightwork.clone(), 14.0, 90.0),
            ),
            [TAPER, 0.0],
            [0.0; 3],
            [0.0; 2],
        );
        if let Some(t) = sides.torture_mut() {
            t.bulge = Fp2([BOW, 0.0]);
        }
        let middle = [
            0.0,
            (self.eave[0] + self.eave[1] - high) / 2.0,
            (self.z0 + self.z1) / 2.0,
        ];
        kids.push(thrown(
            prim(sides, middle, quat_xyzw(quat_x(FRAC_PI_2 + fall))),
            UvMapping::PlanarX,
        ));
        // Canvas laid over it, a little past the sides all round.
        let top: Vec<([f32; 3], f32)> = [0.0f32, 0.3, 0.6, 0.85, 1.0]
            .iter()
            .map(|&t| {
                let z = self.z0 + long * t * 1.02;
                ([0.0, self.eave_at(t), z], self.half_roof(t))
            })
            .collect();
        let mut canvas = c.canvas.clone();
        canvas.base_color = Fp3(p.roof.rgb());
        let top = sweep(
            &top,
            12,
            3,
            [1.0, CAMBER, 1.0],
            [0.0, 0.5],
            Grain::Cloth.over(canvas, 10.0, 90.0),
        );
        kids.push(thrown(top, UvMapping::PlanarY));
        self.companionway(w, p);
        self.rails(w, p);
        self.lit(kids, w, c, p);
        self.hood(kids, c);
    }

    /// The companionway between its two cheeks: dark inside, with treads
    /// going down, its hatch slid forward on the runners.
    fn companionway(&self, w: &mut Work, p: &Paints) {
        let k = self.k;
        let (gap, open) = (GAP * k, self.z0 - self.after);
        let (base, tall, za) = (self.sheer[0], self.tall, self.after);
        let inside = stock::SHADE;
        let half = self.half_roof(0.0);
        for side in [-1.0f32, 1.0] {
            let wide = self.half - gap;
            let mid = za + open / 2.0;
            w.block(
                p.bright,
                [wide, tall + 0.10 * k, open + 0.010 * k],
                [side * (gap + wide / 2.0), base + tall / 2.0 - 0.05 * k, mid],
            );
            // The top carried on over the cheek, in three flats.
            let xs = [gap - 0.012 * k, gap + wide * 0.55, half * 0.93, half];
            for x in xs.windows(2) {
                let [a, b] = [x[0], x[1]].map(|x| {
                    let mut at = self.roof(side * x, 0.0);
                    at.z = mid - 0.006 * k;
                    at
                });
                w.strip(p.roof, [a, b], [open + 0.040 * k, 0.012 * k], Vec3::Y);
            }
            w.block(
                inside,
                [0.006 * k, tall + 0.30 * k, open],
                [side * (gap - 0.002 * k), base + tall / 2.0 - 0.13 * k, mid],
            )
            .block(
                p.bright,
                [0.022 * k, tall + 0.12 * k, 0.022 * k],
                [
                    side * (gap + 0.004 * k),
                    base + tall / 2.0 - 0.02 * k,
                    za - 0.006 * k,
                ],
            )
            .block(
                p.bright,
                [0.018 * k, 0.024 * k, open + 0.27 * k],
                [
                    side * (gap + 0.012 * k),
                    base + tall + 0.052 * k,
                    za + (open + 0.25 * k) / 2.0,
                ],
            );
        }
        w.block(
            inside,
            [2.0 * gap, tall + 0.34 * k, 0.006 * k],
            [0.0, base + tall / 2.0 - 0.12 * k, za + open - 0.002 * k],
        )
        .block(
            inside,
            [2.0 * gap, 0.010 * k, open],
            [0.0, base - 0.24 * k, za + open / 2.0],
        );
        for i in 0..3 {
            let i = i as f32;
            w.block(
                p.pale,
                [2.0 * gap, 0.014 * k, 0.055 * k],
                [
                    0.0,
                    base - (0.03 + 0.075 * i) * k,
                    za + (0.06 + 0.045 * i) * k,
                ],
            );
        }
        // The washboard left standing, and the hatch.
        let hatch = za + open + 0.115 * k;
        let over = base + tall + 0.070 * k;
        w.block(
            p.bright,
            [2.0 * gap + 0.010 * k, 0.055 * k, 0.016 * k],
            [0.0, base + 0.016 * k, za - 0.002 * k],
        )
        .block(
            p.roof,
            [2.0 * gap + 0.050 * k, 0.020 * k, 0.25 * k],
            [0.0, over, hatch],
        )
        .block(
            p.bright,
            [2.0 * gap + 0.056 * k, 0.026 * k, 0.020 * k],
            [0.0, over, hatch - 0.125 * k],
        );
    }

    /// A grab rail down either side of the top, on three feet.
    fn rails(&self, w: &mut Work, p: &Paints) {
        let k = self.k;
        for side in [-1.0f32, 1.0] {
            let feet = [0.28f32, 0.55, 0.82].map(|t| {
                let x = side * self.half_roof(t) * 0.70;
                self.roof(x, t) + Vec3::Y * 0.024 * k
            });
            for foot in feet {
                w.block(
                    p.bright,
                    [0.016 * k, 0.036 * k, 0.030 * k],
                    (foot - Vec3::Y * 0.014 * k).to_array(),
                );
            }
            let [a, b, c] = feet;
            let ends = [a + (a - b) * 0.25, b, c + (c - b) * 0.22];
            for pair in ends.windows(2) {
                w.bar(p.bright, pair[0].to_array(), pair[1].to_array(), 0.016 * k);
            }
        }
    }

    /// The ports: brass rims round lit glass. One pane is a part of its own,
    /// for a light is hung on a part, and it is the cabin's.
    fn lit(&self, kids: &mut Vec<Generator>, w: &mut Work, c: &BoatColours, p: &Paints) {
        let k = self.k;
        for t in PORTS {
            for side in [-1.0f32, 1.0] {
                let (at, out) = self.port(t, side);
                w.drum(
                    stock::BRASS,
                    [0.036 * k, 0.018 * k],
                    at.to_array(),
                    along(out),
                    0.0,
                );
                let pane = at + out * 0.004 * k;
                if t == PORTS[1] && side < 0.0 {
                    let glass = cylinder(dim(0.026 * k), dim(0.018 * k), 10, c.window.clone());
                    let glass = prim(glass, pane.to_array(), along(out));
                    let within = [0.0, at.y, at.z];
                    kids.push(lights::cabin(glass, within));
                } else {
                    w.drum(
                        p.glass,
                        [0.026 * k, 0.018 * k],
                        pane.to_array(),
                        along(out),
                        0.0,
                    );
                }
            }
        }
    }

    /// The spray hood, folded down on the after edge of the top.
    fn hood(&self, kids: &mut Vec<Generator>, c: &BoatColours) {
        let k = self.k;
        let half = self.half_roof(0.0);
        let roll: Vec<([f32; 3], f32)> = [-0.98f32, -0.80, -0.35, 0.35, 0.80, 0.98]
            .iter()
            .map(|&f| {
                let mut at = self.roof(f * half, 0.0);
                let end = f.abs() > 0.9;
                at.y += if end { 0.018 } else { 0.030 } * k;
                at.z = self.after + 0.016 * k;
                (at.to_array(), dim(if end { 0.021 } else { 0.030 } * k))
            })
            .collect();
        kids.push(line(&roll, 8, c.awning.clone()));
    }

    /// The mast's canvas coat, where it comes through the top.
    pub(super) fn mast_coat(&self, w: &mut Work, coat: Coat, z: f32) {
        let k = self.k;
        let t = (z - self.z0) / self.long();
        let mut coat_ = Work::new();
        coat_.drum(
            coat,
            [0.052 * k, 0.034 * k],
            [0.0; 3],
            super::super::super::craftwork::UPRIGHT,
            0.35,
        );
        w.put(
            &coat_,
            self.roof(0.0, t.min(1.0)) + Vec3::Y * 0.012 * k,
            Quat::IDENTITY,
        );
    }
}
