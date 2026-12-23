//! Her square rig: one mast amidships, one yard, one great sail before the
//! wind, and the vane at her masthead.
//!
//! # The cap counts the DRAWN top, not the masthead
//!
//! A square rig crosses its yard below the masthead, so the mast is the
//! tallest thing she carries and the air-draft cap is held by construction.
//! But the vane stands over it: the room the cap leaves is the room less the
//! tallest fitting's own reach ([`FITTING_REACH`]).
//!
//! # The sail
//!
//! It is one sweep that runs ATHWART her, from arm to arm of the yard, and its
//! section is a stretch of a flattened ring: from just under the yard, where
//! the cloth leaves it, over the belly to the foot, which stands well ahead of
//! the yard, as the foot of a drawing sail does. So the head lies straight on
//! its spar and all the rest is wind. A band of the same sweep, a hair
//! thicker, is a stripe that lies on the cloth exactly, on both its sides.

use std::f32::consts::TAU;

use bevy::math::{Mat3, Quat, Vec3};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use crate::pds::generator::{Generator, UvMapping};
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{OrnatenessTier, WearTier};
use crate::world_builder::{SpineStation, spine_stations};

use super::super::super::common::{id_quat, prim, sweep, with_cut};
use super::super::super::craftwork::{
    Coat, Grain, UPRIGHT, Work, boat_loads, device, faced, flag, ropework, thrown,
};
use super::super::profile::HullProfile;
use super::super::shape::{band, line};
use super::super::{AIR_DRAFT_CAP, AIR_DRAFT_MARGIN, hover};
use super::hull::floor_y;
use super::{Fit, Folk};

/// Where she steps her mast, over the length: a square rig steps amidships.
const MAST_ZF: f32 = 0.020;

/// The mast over the length, and how far up it the yard is hoisted.
const MAST_PER_LOA: f32 = 0.560;
const YARD_F: f32 = 0.88;

/// The sail's full width over the length, and how far her foot clears the
/// gunwale.
const SAIL_W: f32 = 0.620;
const SAIL_CLEAR: f32 = 0.050;

/// The sail's section: where on its ring the cloth leaves the yard and where
/// its foot is, in radians over and under the way ahead, and how deep the ring
/// is over its height.
const HEAD: f32 = 1.16;
const FOOT: f32 = 0.66;
const BELLY: f32 = 0.46;

/// The seams between her panels, as shares of the half width.
const SEAMS: [f32; 8] = [-1.0, -0.74, -0.48, -0.16, 0.16, 0.48, 0.74, 1.0];
const RINGS: u32 = 2;

/// How thick the cloth is over its ring's radius, and a stripe's shell round
/// it: outer size and hollow.
const WALL: f32 = 0.05;
const STRIPE: [f32; 2] = [1.010, 0.930];

/// How far the vane and the ornate banner stand over the masthead, over the
/// length: what the cap has to leave room for.
const FITTING_REACH: f32 = 0.020;

/// Sub-stream salt of where the sail is patched.
const PATCH_SALT: u64 = 0x51A7_C0DE_1064_54A1;

/// Her rig, resolved against the air-draft cap.
pub(super) struct Rig {
    /// Where the mast is stepped, and the height of the bottom boards there.
    pub(super) step_z: f32,
    pub(super) step_y: f32,
    /// The mast's top, and the yard crossed below it.
    pub(super) top: f32,
    pub(super) yard_y: f32,
    /// Half the sail's width, and its hoist under the yard.
    half: f32,
    hoist: f32,
    mast_r: f32,
}

impl Rig {
    pub(super) fn new(hull: &HullProfile) -> Self {
        let l = hull.loa;
        let step_z = MAST_ZF * l;
        let step_y = floor_y(hull);
        let room =
            AIR_DRAFT_CAP - hover(hull.draft) - AIR_DRAFT_MARGIN - step_y - l * FITTING_REACH;
        let height = (MAST_PER_LOA * l).min(room);
        let yard_y = step_y + height * YARD_F;
        let foot = hull.sheer_z(step_z) + l * SAIL_CLEAR;
        Self {
            step_z,
            step_y,
            top: step_y + height,
            yard_y,
            half: SAIL_W * l * 0.5,
            hoist: (yard_y - foot).max(l * 0.10),
            mast_r: l * 0.0120,
        }
    }

    /// The mast's radius at the height `y`.
    pub(super) fn mast_at(&self, y: f32) -> f32 {
        let t = ((y - self.step_y) / (self.top - self.step_y)).clamp(0.0, 1.0);
        self.mast_r * (1.25 - 0.55 * t)
    }

    /// The yard's middle, on the fore side of the mast, and its arm on `side`.
    pub(super) fn yard(&self, side: f32) -> Vec3 {
        let ahead = self.mast_r * 1.9;
        Vec3::new(side * self.half * 1.04, self.yard_y, self.step_z + ahead)
    }

    /// Where the stays meet at the masthead.
    pub(super) fn hounds(&self) -> Vec3 {
        Vec3::new(
            0.0,
            self.top - 0.045 * (self.top - self.step_y),
            self.step_z,
        )
    }
}

#[cfg(test)]
pub(super) fn top_of_rig(hull: &HullProfile) -> f32 {
    Rig::new(hull).top
}

/// Whether the air-draft cap clamped this hull's mast: what makes the cap a
/// real bound on her. It binds on her long hulls.
#[cfg(test)]
pub(super) fn mast_is_capped(hull: &HullProfile) -> bool {
    Rig::new(hull).top - Rig::new(hull).step_y < MAST_PER_LOA * hull.loa - 1e-9
}

/// The sail as it is drawn, and any point on it.
pub(super) struct Cloth {
    path: Vec<([f32; 3], f32)>,
    rings: Vec<SpineStation>,
    half: f32,
    /// The radius of its ring.
    r: f32,
}

impl Cloth {
    fn new(r: &Rig, k: f32) -> Self {
        let radius = r.hoist / (HEAD.sin() + FOOT.sin());
        let y = r.yard_y - 0.010 * k - radius * HEAD.sin();
        let z = r.yard(0.0).z + 0.012 * k - BELLY * radius * HEAD.cos();
        let path: Vec<([f32; 3], f32)> = SEAMS
            .iter()
            .map(|&f| ([f * r.half, y, z / BELLY], radius))
            .collect();
        let points: Vec<(Vec3, f32)> = path.iter().map(|&(p, r)| (p.into(), r)).collect();
        Self {
            rings: spine_stations(&points, RINGS),
            path,
            half: r.half,
            r: radius,
        }
    }

    /// The point at the share `across` of the half width (+1 the port arm of
    /// the yard, +X) and `angle` radians over the way ahead, on the shell
    /// `by` times the ring's size.
    fn on(&self, across: f32, angle: f32, by: f32) -> Vec3 {
        let x = across * self.half;
        let ring = |s: &SpineStation| {
            let up = s.binormal;
            let p = s.pos + (up * angle.sin() - s.normal * angle.cos()) * s.radius * by;
            Vec3::new(p.x, p.y, p.z * BELLY)
        };
        let i = self.rings.windows(2).position(|p| x <= p[1].pos.x);
        let i = i.unwrap_or(self.rings.len() - 2);
        let (a, b) = (&self.rings[i], &self.rings[i + 1]);
        let t = (x - a.pos.x) / (b.pos.x - a.pos.x);
        ring(a).lerp(ring(b), t)
    }

    /// The angle of the point the share `down` of the hoist under the head.
    fn angle(&self, down: f32) -> f32 {
        let y = HEAD.sin() - down * (HEAD.sin() + FOOT.sin());
        y.clamp(-1.0, 1.0).asin()
    }

    /// The point there, `off` outside the outer (`face` 1, ahead) or the
    /// inner (-1, aft) side of the cloth.
    pub(super) fn at(&self, across: f32, down: f32, face: f32, off: f32) -> Vec3 {
        let by = if face > 0.0 { 1.0 } else { 1.0 - WALL };
        let angle = self.angle(down);
        self.on(across, angle, by) + self.normal(across, down) * face * off
    }

    /// The way its outer side looks there: ahead.
    pub(super) fn normal(&self, across: f32, down: f32) -> Vec3 {
        let a = self.angle(down);
        let up = self.on(across, a + 0.03, 1.0) - self.on(across, a - 0.03, 1.0);
        let n = Vec3::X.cross(up).normalize_or(Vec3::Z);
        n * n.z.signum()
    }

    fn hoist(&self) -> f32 {
        self.r * (HEAD.sin() + FOOT.sin())
    }

    /// The cloth, or a stripe's shell round it.
    fn sheet(&self, m: SovereignMaterialSettings, [by, hollow]: [f32; 2]) -> Generator {
        let path: Vec<_> = self.path.iter().map(|&(p, r)| (p, r * by)).collect();
        // The ring's own zero looks aft, a quarter of it is up.
        let cut = [0.5 - HEAD / TAU, 0.5 + FOOT / TAU];
        let mut node = prim(
            with_cut(sweep(&path, 11, RINGS, m), cut, [0.0, 1.0], hollow),
            [0.0; 3],
            id_quat(),
        );
        node.transform.scale = Fp3([1.0, 1.0, BELLY]);
        node
    }
}

/// The mast, the yard, the sail, all her ropes and what is at her masthead.
/// Gives back the sail.
pub(super) fn rig(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, r: &Rig) -> Cloth {
    let k = f.k;
    let spar = &f.c.spar;
    let at = |y: f32| ([0.0, y, r.step_z], r.mast_at(y));
    kids.push(line(
        &[at(r.step_y - 0.012 * k), at(r.yard_y), at(r.top)],
        8,
        spar,
    ));
    let yard = |s: f32| (r.yard(s).to_array(), 0.028 * k * (1.0 - 0.45 * s.abs()));
    kids.push(line(
        &[yard(-1.0), yard(-0.5), yard(0.0), yard(0.5), yard(1.0)],
        7,
        spar,
    ));
    let cloth = Cloth::new(r, k);
    let wool = |m: &SovereignMaterialSettings| Grain::Cloth.over(m.clone(), 4.4, 0.0);
    kids.push(thrown(
        cloth.sheet(wool(&f.c.sail), [1.0, 1.0 - WALL]),
        UvMapping::PlanarZ,
    ));
    // A plain sail has a stripe amid it, where a grander one bears a figure.
    let mut stripes = vec![(1usize, 2usize), (5, 6)];
    if f.ornateness == OrnatenessTier::Plain {
        stripes.push((3, 4));
    }
    for (a, b) in stripes {
        // A band keeps the pattern of the whole, so its seams run on.
        let one = band(cloth.sheet(wool(&f.c.stripe), STRIPE), a, b);
        kids.push(thrown(one, UvMapping::PlanarZ));
    }
    ropes(w, f, r, &cloth);
    masthead(kids, w, f, r);
    cloth
}

fn ropes(w: &mut Work, f: &Fit, r: &Rig, cloth: &Cloth) {
    let (hull, k, l) = (f.hull, f.k, f.hull.loa);
    let hemp = f.p.rope;
    // Her edges are roped, and the head is laced to the yard.
    let edge = |across: f32, down: f32| {
        (cloth.at(across, down, 1.0, 0.0) + cloth.at(across, down, -1.0, 0.0)) / 2.0
    };
    for side in [-1.0f32, 1.0] {
        let leech: Vec<Vec3> = (0..=7).map(|i| edge(side, i as f32 / 7.0)).collect();
        w.line(hemp, &leech, 0.011 * k);
    }
    w.line(hemp, &[edge(-1.0, 1.0), edge(1.0, 1.0)], 0.011 * k);
    let mut loop_ = Work::new();
    loop_.block(hemp, [0.014 * k, 0.070 * k, 0.066 * k], [0.0; 3]);
    for i in 0..12 {
        let s = (i as f32 + 0.5) / 6.0 - 1.0;
        w.put(
            &loop_,
            r.yard(s * 0.955) - Vec3::Y * 0.006 * k,
            Quat::IDENTITY,
        );
    }
    // The parrel that holds the yard to the mast.
    let hug = r.yard(0.0);
    let round = r.mast_at(r.yard_y) + 0.012 * k;
    w.drum(
        f.p.dark,
        [round, 0.050 * k],
        [0.0, hug.y + 0.004 * k, r.step_z],
        UPRIGHT,
        0.0,
    )
    .block(
        f.p.dark,
        [0.050 * k, 0.074 * k, 0.074 * k],
        [0.0, hug.y, hug.z],
    );
    let top = r.hounds();
    let rail = |zf: f32, side: f32| {
        let z = zf * l;
        Vec3::new(side * hull.half_beam_at(z), hull.sheer_z(z) + 0.006 * k, z)
    };
    for side in [-1.0f32, 1.0] {
        // Shrouds, three a side, abaft the mast.
        for (i, zf) in [-0.030f32, -0.070, -0.110].into_iter().enumerate() {
            let head = top - Vec3::Y * 0.020 * k * i as f32;
            let foot = rail(zf, side);
            w.line(f.p.tar, &[foot, head], 0.0065 * k).block(
                f.p.dark,
                [0.020 * k, 0.050 * k, 0.030 * k],
                (foot + (head - foot).normalize() * 0.045 * k).to_array(),
            );
        }
        // The brace from the yardarm and the sheet from the clew, both aft.
        let cleat = |zf: f32| rail(zf, side) - Vec3::X * side * 0.012 * k;
        let arm = r.yard(side);
        w.line(
            hemp,
            &ropework::slack(arm, cleat(-0.345), 0.035 * k, 5),
            0.0050 * k,
        );
        let clew = edge(side, 1.0);
        w.line(
            hemp,
            &ropework::slack(clew, cleat(-0.235), 0.020 * k, 3),
            0.0060 * k,
        );
        w.drum(
            f.p.dark,
            [0.020 * k, 0.026 * k],
            clew.to_array(),
            UPRIGHT,
            0.0,
        );
        for zf in [-0.345, -0.235] {
            w.put(
                &ropework::cleat(k),
                cleat(zf) - Vec3::Y * 0.004 * k,
                Quat::IDENTITY,
            );
        }
    }
    // Stays to both her ends, and the halyard down to the foot of the mast.
    for way in [-1.0f32, 1.0] {
        let z = way * 0.492 * l;
        let foot = Vec3::new(0.0, hull.sheer_z(z) + 0.008 * k, z);
        w.line(f.p.tar, &[foot, top], 0.0070 * k);
    }
    let pin = Vec3::new(
        0.0,
        r.step_y + 0.260 * k,
        r.step_z - r.mast_at(r.step_y) - 0.004 * k,
    );
    let block = r.hounds() - Vec3::Z * (r.mast_at(top.y) + 0.012 * k);
    w.line(hemp, &[block, pin], 0.0055 * k)
        .put(&ropework::block(f.p.dark, k), block, Quat::IDENTITY)
        .put(&ropework::hank(f.p.dark, k * 1.2), pin, Quat::IDENTITY);
}

/// The masthead: a truck, the weather vane every longship has - her accent,
/// cut as a Norse one is, with ribbons on it - and an ornate one's banner.
fn masthead(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, r: &Rig) {
    let (k, l) = (f.k, f.hull.loa);
    let vane = Coat::like(&f.c.vane);
    let truck = Vec3::new(0.0, r.top, r.step_z);
    w.drum(
        f.p.gilt,
        [r.mast_at(r.top) + 0.006 * k, 0.020 * k],
        (truck - Vec3::Y * 0.006 * k).to_array(),
        UPRIGHT,
        0.0,
    );
    // Its staff ends under what the cap was left for.
    let head = truck + Vec3::Y * l * FITTING_REACH * 0.82;
    w.line(f.p.gilt, &[truck - Vec3::Y * 0.02 * k, head], 0.006 * k);
    let edge = head.y - truck.y;
    let quadrant = [
        [0.0, edge],
        [0.0, -0.090 * k],
        [0.060 * k, -0.082 * k],
        [0.115 * k, -0.056 * k],
        [0.150 * k, -0.014 * k],
        [0.165 * k, edge],
    ];
    // The drawing's X runs aft.
    let aft = Mat3::from_cols(Vec3::NEG_Z, Vec3::Y, Vec3::X);
    let turn = super::super::super::craftwork::fp4(Quat::from_mat3(&aft));
    let hung = truck - Vec3::Z * r.mast_at(r.top) * 0.8;
    w.sheet_turned(vane, &quadrant, hung.to_array(), turn);
    w.strip(
        f.p.gilt,
        [
            hung + Vec3::new(0.0, edge - 0.006 * k, 0.0),
            hung + Vec3::new(0.0, edge - 0.006 * k, -0.165 * k),
        ],
        [0.012 * k, 0.008 * k],
        Vec3::X,
    );
    for (z, y) in [(0.035f32, 0.087f32), (0.085, 0.068), (0.130, 0.036)] {
        let from = hung - Vec3::new(0.0, y - 0.006, z) * k;
        let to = from - Vec3::new(0.0, 0.055, 0.012) * k;
        w.strip(f.p.gilt, [from, to], [0.012 * k, 0.004 * k], Vec3::X);
    }
    if f.ornateness == OrnatenessTier::Ornate {
        let hoist = Vec3::new(0.0, r.top - 0.155 * k, r.step_z);
        kids.push(flag::pennant(vane, hoist, [0.62 * k, 0.085 * k]));
    }
}

/// What is painted on the sail from Adorned on, on both its sides: a wyrm
/// that bites its tail for the Norse, the figure of her mood for the others.
pub(super) fn figure(w: &mut Work, f: &Fit, cloth: &Cloth) {
    if f.ornateness == OrnatenessTier::Plain {
        return;
    }
    let half = 0.315 * f.k;
    let mark = match f.kind.folk {
        Folk::Classical => device::worn(Mood::Regal, f.p.mark, Coat::like(&f.c.sail)),
        _ => f.p.mark,
    };
    for face in [1.0f32, -1.0] {
        // Where each of its pieces lies: flat on a round belly, it is held
        // there by a stitch through its middle.
        let stitches = std::cell::RefCell::new(Vec::new());
        let on = |[across, up]: [f32; 2]| {
            // Across is to the right of whoever looks at that side.
            let x = across * face / cloth.half;
            let down = 0.47 - up / cloth.hoist();
            let out = cloth.normal(x, down) * face;
            let at = cloth.at(x, down, face, 0.0045);
            stitches.borrow_mut().push((at, out));
            (at, out)
        };
        let one = match f.kind.folk {
            Folk::Norse => boat_loads::wyrm(mark, half, on),
            Folk::Fey => device::laid(Mood::NorseFey, mark, half, on),
            Folk::Knightly => device::laid(Mood::Martial, mark, half, on),
            Folk::Classical => device::laid(Mood::Regal, mark, half, on),
        };
        w.put(&one, Vec3::ZERO, Quat::IDENTITY);
        for (at, out) in stitches.into_inner() {
            let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
            let at = (at - out * 0.004).to_array();
            w.block_turned(mark, [0.008, 0.008, 0.012], at, faced(up, out));
        }
    }
}

/// Patches on a worn sail, more of them on a battered one.
pub(super) fn patches(w: &mut Work, f: &Fit, cloth: &Cloth) {
    let n = match f.wear {
        WearTier::Pristine => return,
        WearTier::Worn => 2,
        WearTier::Battered => 5,
    };
    let mut rng = ChaCha8Rng::seed_from_u64(f.seed ^ PATCH_SALT);
    let mut roll = || (rng.next_u32() >> 8) as f32 / (1 << 24) as f32;
    let k = f.k;
    for i in 0..n {
        // Low on the cloth, under the figure, one to each stretch of it.
        let across = 1.7 * (i as f32 + 0.25 + 0.5 * roll()) / n as f32 - 0.85;
        let down = 0.80 + 0.12 * roll();
        let size = [0.115 + 0.05 * roll(), 0.095 + 0.04 * roll()].map(|v| v * k);
        let coat = f.p.patches[i % 2];
        let turn = 0.12 * (roll() - 0.5);
        for face in [1.0f32, -1.0] {
            let out = cloth.normal(across, down) * face;
            let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y) + Vec3::X * turn;
            // In two halves, for the cloth is hollow.
            for half in [-0.25f32, 0.25] {
                let down = down - half * size[1] / cloth.hoist();
                let out = cloth.normal(across, down) * face;
                w.block_turned(
                    coat,
                    [
                        size[0],
                        size[1] * 0.53,
                        0.014 - 0.002 * (half > 0.0) as u8 as f32,
                    ],
                    cloth.at(across, down, face, 0.002).to_array(),
                    faced(up, out),
                );
            }
        }
    }
}
