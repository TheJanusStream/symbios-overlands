//! The buggy's engine, the hero mass from behind: an air-cooled flat four
//! hung behind the transaxle, as a VW's is - the transaxle between the rear
//! wheels, a cast case, two turned cylinder banks laid outboard with their
//! heads, the fan shroud, a chrome air-cleaner pot on its crown, headers down to a collector under the case,
//! and the STINGER swept up behind the engine to a flared mouth over the
//! shroud, raked aft - the line the chase camera sees.
//!
//! At a stock flat four's proportions it was a small black box between two
//! tyres each a third of the machine's width; drawn at 1.3 times them, with a
//! wide engine guard round it and the stinger raised over the shroud, it is
//! what the brief asked for.

use bevy::math::Vec3;

use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::{UPRIGHT, Work, along};
use super::{AxleLine, ENGINE, Fit};

/// Where the engine's parts sit, off the rear axle line (m).
pub(super) struct Engine {
    l: f32,
    /// The crankcase's centre.
    z: f32,
    y: f32,
    /// The case's full size.
    case: [f32; 3],
    /// The fan shroud's half extents, and its centre's height.
    shroud: [f32; 3],
    shroud_y: f32,
    /// The air cleaner's radius, height and foot.
    cleaner_r: f32,
    cleaner_h: f32,
    cleaner_y: f32,
    /// A cylinder bank's radius and length.
    cyl_r: f32,
    cyl_l: f32,
    /// The case's after face.
    rear: f32,
    /// The frame's tail, which the stinger sweeps up past.
    tail_z: f32,
}

impl Engine {
    /// The engine hung behind the rear axle.
    pub(super) fn new(l: f32, axle: AxleLine, tail_z: f32) -> Self {
        let k = ENGINE * l;
        let (z, y) = (axle.z - 0.112 * l, axle.y + 0.010 * l);
        let case = [0.090 * k, 0.075 * k, 0.110 * k];
        let shroud = [0.074 * k, 0.034 * k, 0.058 * k];
        let shroud_y = y + case[1] * 0.5 + shroud[1] * 0.80;
        Self {
            l,
            z,
            y,
            case,
            shroud,
            shroud_y,
            cleaner_r: 0.042 * k,
            cleaner_h: 0.036 * k,
            cleaner_y: shroud_y + shroud[1] * 0.85,
            cyl_r: 0.029 * k,
            cyl_l: 0.074 * k,
            rear: z - case[2] * 0.5,
            tail_z,
        }
    }

    /// The top of the engine: the air cleaner's lid (m over the datum). The
    /// engine guard stands over it.
    pub(super) fn peak(&self) -> f32 {
        self.cleaner_y + self.cleaner_h
    }

    /// The stinger's path: out of the collector under the case, back, and
    /// swept UP behind the engine to a flared mouth over the shroud's crown,
    /// raked aft.
    pub(super) fn stinger(&self) -> [([f32; 3], f32); 7] {
        let (l, t) = (self.l, self.tail_z);
        let low = self.y - self.case[1] * 0.5 - 0.012 * l;
        let crown = self.shroud_y + self.shroud[1];
        [
            ([0.0, low, self.z - 0.030 * l], 0.012 * l),
            ([0.0, low - 0.004 * l, self.rear - 0.012 * l], 0.012 * l),
            ([0.0, low + 0.016 * l, t + 0.016 * l], 0.013 * l),
            ([0.0, self.y + 0.030 * l, t + 0.002 * l], 0.015 * l),
            ([0.0, crown + 0.012 * l, t - 0.006 * l], 0.017 * l),
            ([0.0, crown + 0.052 * l, t - 0.020 * l], 0.021 * l),
            ([0.0, crown + 0.078 * l, t - 0.034 * l], 0.027 * l),
        ]
    }

    /// The stinger's mouth (root-local, m).
    pub(super) fn mouth(&self) -> [f32; 3] {
        let path = self.stinger();
        path[path.len() - 1].0
    }
}

/// The transaxle, the case, the finned banks, the shroud, the air cleaner,
/// the headers and the stinger. Battered: the exhaust gone to rust and a
/// replacement shroud in primer - wear where the camera looks.
pub(super) fn build(w: &mut Work, fit: &Fit) {
    let (f, p) = (fit.f, fit.p);
    let (l, e) = (f.l, &f.engine);
    let battered = fit.wear == WearTier::Battered;
    let pipe = if battered { p.rust } else { p.bright };
    let (back, side) = (along(Vec3::NEG_Z), along(Vec3::X));
    // The transaxle, along z between the rear wheels, its bell to the engine.
    let (from, to) = (f.rear.z - 0.050 * l, f.rear.z + 0.075 * l);
    let tr = 0.030 * l;
    w.drum(
        p.alloy,
        [tr, to - from],
        [0.0, f.rear.y, (from + to) * 0.5],
        along(Vec3::Z),
        0.35,
    )
    .drum(
        p.alloy,
        [tr * 1.45, 0.030 * l],
        [0.0, f.rear.y, from + 0.012 * l],
        along(Vec3::Z),
        0.2,
    );
    // The crankcase, bedded into the bell, with a sump.
    let [cw, ch, cd] = e.case;
    w.block(p.alloy, e.case, [0.0, e.y, e.z + 0.004 * l]).block(
        p.tin,
        [cw * 0.72, 0.016 * l, cd * 0.86],
        [0.0, e.y - ch * 0.5 - 0.006 * l, e.z],
    );
    // The two cylinder banks: a barrel in cooling fins, the head, and a
    // rocker cover in the colour of the rims.
    let (cl, cr) = (e.cyl_l, e.cyl_r);
    let mut fin = Work::new();
    fin.drum(p.tin, [cr * 1.12, cl * 0.055], [0.0; 3], side, 0.0);
    for s in [-1.0f32, 1.0] {
        let x = |t: f32| s * (cw * 0.36 + cl * t);
        let (y, z) = (e.y + 0.003 * l, e.z);
        w.drum(p.alloy, [cr * 0.80, cl * 0.74], [x(0.37), y, z], side, 0.0);
        for i in 0..5 {
            w.set(&fin, [x(0.20 + 0.115 * i as f32), y, z], UPRIGHT);
        }
        w.block(p.alloy, [cl * 0.24, cr * 2.2, cr * 2.6], [x(0.83), y, z])
            .block(
                p.accent,
                [cl * 0.12, cr * 1.6, cr * 2.9],
                [x(0.98), y - cr * 0.1, z],
            );
    }
    // The fan shroud: a pressed panel over both banks, ribbed, with the fan
    // in it, and the belt down to the crank.
    let shroud = if battered { p.primer } else { p.tin };
    let [sx, sy, sz] = e.shroud;
    let high = sy * 2.2;
    w.stump(
        shroud,
        [sx * 2.2, high, sz * 1.5],
        [0.0, e.shroud_y, e.z + 0.006 * l],
        UPRIGHT,
        0.26,
    );
    for x in [-0.62f32, -0.31, 0.31, 0.62] {
        w.stump(
            shroud,
            [sx * 0.10, high * 0.92, sz * 1.56],
            [x * sx, e.shroud_y, e.z + 0.006 * l],
            UPRIGHT,
            0.26,
        );
    }
    let aft = e.z - sz * 0.72;
    let crank = e.y - ch * 0.18;
    w.drum(
        p.bright,
        [sy * 0.72, 0.014 * l],
        [0.0, e.shroud_y, aft],
        back,
        0.1,
    )
    .drum(
        p.tin,
        [sy * 0.52, 0.018 * l],
        [0.0, e.shroud_y, aft],
        back,
        0.0,
    )
    .drum(
        p.bright,
        [sy * 0.60, 0.016 * l],
        [0.0, crank, e.rear - 0.002 * l],
        back,
        0.0,
    );
    for s in [-1.0f32, 1.0] {
        w.bar(
            p.lug,
            [s * sy * 0.62, e.shroud_y, aft - 0.004 * l],
            [s * sy * 0.52, crank, e.rear - 0.006 * l],
            0.007 * l,
        );
    }
    // The air cleaner, a chrome pot on the shroud's crown, its band in the
    // colour of the rims.
    let (ar, ah) = (e.cleaner_r, e.cleaner_h);
    let pot = |y: f32| [0.0, e.cleaner_y + ah * y, e.z + 0.006 * l];
    w.drum(p.tin, [ar * 0.45, ah * 0.5], pot(0.20), UPRIGHT, 0.0)
        .drum(p.accent, [ar * 0.92, ah * 0.60], pot(0.60), UPRIGHT, 0.0)
        .drum(p.bright, [ar, ah * 0.14], pot(0.36), UPRIGHT, 0.0)
        .drum(p.bright, [ar, ah * 0.18], pot(0.90), UPRIGHT, 0.3);
    // The headers: two out of each head, down and back in to the collector
    // under the case, where the stinger starts.
    let hx = cw * 0.36 + cl * 0.80;
    let low = e.y - ch * 0.5 - 0.012 * l;
    for s in [-1.0f32, 1.0] {
        for z in [-0.6f32, 0.6] {
            let from = e.z + z * cr;
            w.line(
                pipe,
                &[
                    Vec3::new(s * hx, e.y - cr * 0.6, from),
                    Vec3::new(s * hx * 0.96, low + 0.010 * l, from - 0.008 * l),
                    Vec3::new(s * hx * 0.60, low - 0.004 * l, e.z - 0.016 * l),
                    Vec3::new(s * 0.010 * l, low, e.z - 0.030 * l),
                ],
                0.0085 * l,
            );
        }
    }
    // The stinger, swept up behind the engine - the hero line from behind -
    // with a lip at its mouth and soot down its throat.
    let path = e.stinger();
    let run: Vec<[f32; 4]> = path.iter().map(|&([x, y, z], r)| [x, y, z, r]).collect();
    w.cane(pipe, &run);
    let [a, b] = [path[5], path[6]].map(|(p, _)| Vec3::from(p));
    let (way, wide) = ((b - a).normalize(), path[6].1);
    w.drum(
        pipe,
        [wide * 1.10, 0.008 * l],
        (b - way * 0.003 * l).to_array(),
        along(way),
        0.0,
    )
    .drum(
        p.lug,
        [wide * 0.84, 0.005 * l],
        (b + way * 0.002 * l).to_array(),
        along(way),
        0.0,
    );
}
