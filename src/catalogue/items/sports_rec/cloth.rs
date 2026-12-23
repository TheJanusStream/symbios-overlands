//! Tent roofs, the set's crown (#972): curved strips of cloth or clear sheet
//! between white masts and cables.
//!
//! A [`sail`] is a thin box laid along the chord between two edges. The
//! shape's own deforms make a tent of it: a shear and the opposite bend hang
//! it in a parabola, a taper narrows it, a pinch draws its sides in. So one
//! strip is one part, smooth along its run, and a whole roof is a row of
//! them with a hand's breadth of sky between, which is what makes clear
//! sheets of panels that are not.

use std::f32::consts::{PI, TAU};

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::util::{cuboid_tapered, limb, prim, strut};
use crate::pds::{Fp, Fp2, Fp3, Fp4, Generator};

use super::coats::Coat;

/// One strip from the middle of an edge to the middle of the edge across.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sail {
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// Which way each of its edges runs; between them it turns.
    pub across: [[f32; 3]; 2],
    /// How long each edge is.
    pub wide: [f32; 2],
    /// How far its middle hangs under the chord (m); less than nothing is a
    /// vault.
    pub sag: f32,
    /// How much wider than its ends' mean its middle is (m).
    pub belly: f32,
    pub thick: f32,
}

pub(super) fn sail(cloth: Sail, coat: Coat) -> Generator {
    // The box narrows along its run, so it starts at its wider edge.
    let [a, b] = cloth.across.map(Vec3::from);
    let (from, to, wide, across, far) = if cloth.wide[0] >= cloth.wide[1] {
        (cloth.from, cloth.to, cloth.wide, a, b)
    } else {
        (cloth.to, cloth.from, [cloth.wide[1], cloth.wide[0]], b, a)
    };
    let run = Vec3::from(to) - Vec3::from(from);
    let long = run.length();
    let y = run / long;
    let mut x = (across - y * across.dot(y)).normalize();
    if x.cross(y).y < 0.0 {
        x = -x;
    }
    let z = x.cross(y);
    // How far the far edge is turned against the near one, the short way.
    let twist = far.dot(z).atan2(far.dot(x));
    let twist = (twist + 1.5 * PI).rem_euclid(PI) - PI / 2.0;
    let turn = Quat::from_mat3(&Mat3::from_cols(x, y, z)).normalize();
    let mut kind = cuboid_tapered([wide[0], long, cloth.thick], 0.0, coat.into());
    if let Some(torture) = kind.torture_mut() {
        torture.taper = Fp2([(1.0 - wide[1] / wide[0]).min(0.99), 0.0]);
        torture.bulge = Fp2([cloth.belly / wide[0], 0.0]);
        torture.twist = Fp(if twist.abs() < 1e-4 { 0.0 } else { twist });
        torture.shear = Fp2([0.0, -4.0 * cloth.sag]);
        torture.bend = Fp3([0.0, 0.0, 4.0 * cloth.sag]);
    }
    let middle = (Vec3::from(from) + Vec3::from(to)) / 2.0;
    prim(kind, middle.into(), Fp4(turn.to_array()))
}

/// A pointed tent: its eave a ring of `eave` = radius and height round the
/// foot of `top`, its cloth hung from a ring of `neck` round the mast there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tent {
    pub top: [f32; 3],
    pub neck: f32,
    pub eave: [f32; 2],
    pub gores: usize,
    pub sag: f32,
}

impl Tent {
    /// Where corner `i` of its eave is.
    pub(super) fn corner(&self, i: usize) -> [f32; 3] {
        let turn = TAU * i as f32 / self.gores as f32;
        let [r, y] = self.eave;
        [
            self.top[0] + r * turn.sin(),
            y,
            self.top[2] + r * turn.cos(),
        ]
    }

    /// Its gores, their coats by turns.
    pub(super) fn cloth(&self, coats: &[Coat]) -> Vec<Generator> {
        let half = PI / self.gores as f32;
        let [r, low] = self.eave;
        let rise = self.top[1] - low;
        let run = (r - self.neck) * half.cos();
        // The hang draws the cloth in toward the mast, and so narrower.
        let inward = self.sag * rise / rise.hypot(run);
        (0..self.gores)
            .map(|i| {
                let turn = TAU * (i as f32 + 0.5) / self.gores as f32;
                let out = [turn.sin(), turn.cos()].map(|v| v * half.cos());
                let [x, _, z] = self.top;
                let cloth = Sail {
                    from: [x + r * out[0], low, z + r * out[1]],
                    to: [x + self.neck * out[0], self.top[1], z + self.neck * out[1]],
                    across: [[turn.cos(), 0.0, -turn.sin()]; 2],
                    wide: [2.0 * r * half.sin(), 2.0 * self.neck * half.sin()],
                    sag: self.sag,
                    belly: -2.0 * half.tan() * inward,
                    thick: 0.03,
                };
                sail(cloth, coats[i % coats.len()])
            })
            .collect()
    }

    /// The rope sewn into its eave.
    pub(super) fn rim(&self, thick: f32, coat: Coat) -> Vec<Generator> {
        (0..self.gores)
            .map(|i| strut(self.corner(i), self.corner(i + 1), thick, 6, coat.into()))
            .collect()
    }
}

/// A long roof of strips side by side, each from a back edge to a front one,
/// both edges given as points at a share of their length.
#[derive(Clone, Copy, Debug)]
pub(super) struct Canopy {
    pub strips: usize,
    /// The sky left between two strips (m).
    pub gap: f32,
    pub sag: f32,
    pub thick: f32,
}

impl Canopy {
    pub(super) fn cloth(
        &self,
        back: impl Fn(f32) -> [f32; 3],
        front: impl Fn(f32) -> [f32; 3],
        coat: impl Fn(usize) -> Coat,
    ) -> Vec<Generator> {
        (0..self.strips)
            .map(|i| {
                let ends = [i, i + 1].map(|k| k as f32 / self.strips as f32);
                let edge = |of: &dyn Fn(f32) -> [f32; 3]| {
                    let [a, b] = ends.map(|u| Vec3::from(of(u)));
                    ((a + b) / 2.0, b - a)
                };
                let (from, back_run) = edge(&back);
                let (to, front_run) = edge(&front);
                // Neighbours differ a hair in thickness, for they meet.
                let cloth = Sail {
                    from: from.into(),
                    to: to.into(),
                    across: [back_run.into(), front_run.into()],
                    wide: [back_run, front_run].map(|run| (run.length() - self.gap).max(0.02)),
                    sag: self.sag,
                    belly: 0.0,
                    thick: self.thick - 0.004 * (i % 2) as f32,
                };
                sail(cloth, coat(i))
            })
            .collect()
    }

    /// The cable sewn into one of its edges, a piece to every bay between
    /// two of its hanging points.
    pub(super) fn edge(
        &self,
        of: impl Fn(f32) -> [f32; 3],
        bays: usize,
        thick: f32,
    ) -> Vec<Generator> {
        // A point where two strips meet, or half as far apart.
        let strips = (self.strips / bays).max(1);
        let steps = strips * 5_usize.div_ceil(strips);
        (0..bays)
            .map(|bay| {
                let run: Vec<[f32; 4]> = (0..=steps)
                    .map(|k| {
                        let u = (bay as f32 + k as f32 / steps as f32) / bays as f32;
                        let [x, y, z] = of(u);
                        [x, y, z, thick]
                    })
                    .collect();
                limb(&run, [8, 2], Coat::White)
            })
            .collect()
    }
}

/// How an edge hangs between the points that hold it: 1 at each of them, 0
/// midway, `bays` of them along the share `u`.
pub(super) fn cusp(u: f32, bays: usize) -> f32 {
    let t = u * bays as f32;
    let off = 2.0 * (t - t.floor() - 0.5);
    off * off
}

/// An upright board that hangs in a curve: the fascia of a hung roof, `high`
/// at every point, its middle line from `from` to `to`.
pub(super) fn fascia(
    from: [f32; 3],
    to: [f32; 3],
    [high, thick]: [f32; 2],
    sag: f32,
    coat: Coat,
) -> Generator {
    let [a, b] = [Vec3::from(from), Vec3::from(to)];
    let long = (b - a).length();
    let y = (b - a) / long;
    let x = (Vec3::Y - y * y.y).normalize();
    let turn = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))).normalize();
    let mut kind = cuboid_tapered([high, long, thick], 0.0, coat.into());
    if let Some(torture) = kind.torture_mut() {
        torture.shear = Fp2([-4.0 * sag, 0.0]);
        torture.bend = Fp3([4.0 * sag, 0.0, 0.0]);
    }
    prim(kind, ((a + b) / 2.0).into(), Fp4(turn.to_array()))
}

/// A mast from `foot` to `tip`: thickest at two fifths of its height, as a
/// spar is, `thick` there.
pub(super) fn mast(foot: [f32; 3], tip: [f32; 3], thick: f32, coat: Coat) -> Generator {
    let at = |t: f32, r: f32| {
        let [x, y, z] = [0, 1, 2].map(|k| foot[k] + (tip[k] - foot[k]) * t);
        [x, y, z, (r * thick).max(0.012)]
    };
    limb(
        &[
            at(0.0, 0.62),
            at(0.18, 0.88),
            at(0.42, 1.0),
            at(0.72, 0.8),
            at(1.0, 0.34),
        ],
        [12, 3],
        coat,
    )
}

/// A straight cable.
pub(super) fn cable(from: [f32; 3], to: [f32; 3], thick: f32) -> Generator {
    strut(from, to, thick, 6, Coat::White.into())
}

/// A rope that hangs `sag` under its ends' chord at its middle.
pub(super) fn rope(from: [f32; 3], to: [f32; 3], sag: f32, thick: f32, coat: Coat) -> Generator {
    const STEPS: usize = 7;
    let stations: Vec<[f32; 4]> = (0..=STEPS)
        .map(|i| {
            let [x, y, z] = hung(from, to, sag, i as f32 / STEPS as f32);
            [x, y, z, thick]
        })
        .collect();
    limb(&stations, [6, 2], coat)
}

/// The point at share `t` of a rope from `from` to `to`.
pub(super) fn hung(from: [f32; 3], to: [f32; 3], sag: f32, t: f32) -> [f32; 3] {
    let [x, y, z] = [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * t);
    [x, y - 4.0 * sag * t * (1.0 - t), z]
}

/// A level sheet that rolls: `size` its run along X and its depth along Z,
/// `rise` how far it swells up over its first half as one stands before it
/// and dips over the second.
pub(super) fn billow(at: [f32; 3], size: [f32; 2], thick: f32, rise: f32, coat: Coat) -> Generator {
    // Its length runs to -X, the right hand of one who stands before it, and
    // its thin side up.
    let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y));
    let mut kind = cuboid_tapered([size[1], size[0], thick], 0.0, coat.into());
    if let Some(torture) = kind.torture_mut() {
        torture.s_bend = Fp2([0.0, rise]);
    }
    prim(kind, at, Fp4(turn.normalize().to_array()))
}
