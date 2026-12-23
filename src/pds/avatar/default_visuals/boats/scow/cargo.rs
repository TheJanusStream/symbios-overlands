//! What the scow carries in her hold: one match over [`ScowLoad`], since
//! every load stands on the same floor in the same well.
//!
//! ORNATENESS is the load's height - from the chase camera the deckhouse
//! hides the hold's after end, so a load has to pile high to read, and a
//! Plain load mostly hiding behind the house is what a light load should do.
//! Pine crates, not dark oak: dark cargo on the dark hold floor never read.

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::{OrnatenessTier, ScowLoad};

use super::super::super::craftwork::{Coat, Work, boat_loads, load};
use super::super::profile::HullProfile;
use super::hull::{floor_depth, inner_half_width};
use super::{Fit, hold_z, piled};

/// A packing crate's side, as a fraction of the length.
const CRATE: f32 = 0.118;

/// The hold's floor box: every load stands on it.
pub(super) struct Hold {
    /// The stowage's after and forward ends, a little inside the hold's.
    z0: f32,
    z1: f32,
    /// Its half-width, clear of the shell's inner face.
    pub(super) w: f32,
    /// The floor's top.
    pub(super) y: f32,
}

impl Hold {
    pub(super) fn new(hull: &HullProfile, floor_y: f32) -> Self {
        let l = hull.loa;
        let (za, zf) = hold_z(hull);
        let depth = floor_depth(hull) - l * 0.03;
        Self {
            z0: za + l * 0.02,
            z1: zf - l * 0.02,
            w: inner_half_width(hull, za, depth).min(inner_half_width(hull, zf, depth)) - l * 0.006,
            y: floor_y,
        }
    }

    /// A point on the floor: `u` aft (0) to forward (1), `v` port (-1) to
    /// starboard (1).
    pub(super) fn at(&self, u: f32, v: f32) -> [f32; 3] {
        [v * self.w, self.y, self.z0 + (self.z1 - self.z0) * u]
    }
}

/// How far one thing is let into what it stands on (m).
const BEDDED: f32 = 0.003;

/// Stow her load for the ornateness tier. Returns its top over its after half
/// - what a battered scow's tarp is thrown over.
pub(super) fn stow(w: &mut Work, f: &Fit, hold: &Hold) -> f32 {
    match f.kind.load {
        // The frontier scow carries freight; her stern wheel is her own.
        ScowLoad::Freight | ScowLoad::Sternwheel => freight(w, f, hold),
        ScowLoad::Hay => hay(w, f, hold),
        ScowLoad::Scrap => scrap(w, f, hold),
    }
}

/// Set `what` down on `at`, turned.
fn stand(w: &mut Work, what: &Work, at: [f32; 3], turn: f32) {
    let at = Vec3::from(at) - Vec3::Y * BEDDED;
    w.put(what, at, Quat::from_rotation_y(turn));
}

/// Crates and casks - every grimy theme's load, and the frontier's. Plain:
/// two crates and two casks. Adorned: a second pair of crates and one stacked
/// on the first. Ornate: another on the second and a third tier on top.
fn freight(w: &mut Work, f: &Fit, hold: &Hold) -> f32 {
    let l = f.hull.loa;
    let cs = (l * CRATE).min(hold.w * 0.96);
    let ch = cs * 0.86;
    let marks = [f.p.blade, f.p.drums[1]];
    let packing = |size: [f32; 3], mark: usize| {
        boat_loads::packing_case(f.p.pale, f.p.wood, marks[mark % 2], size)
    };
    let mut top = hold.y;
    for (i, v) in [-0.5f32, 0.5].into_iter().enumerate() {
        let one = packing([cs, ch, cs * 0.94], i);
        stand(w, &one, hold.at(0.22, v), 0.05 - 0.09 * i as f32);
        top = top.max(hold.y + ch);
    }
    let kit = load::Kit {
        wood: f.p.cask,
        ..f.kit()
    };
    let cask = load::barrel(&kit).scaled(f.k * 1.15);
    for v in [-0.40f32, 0.40] {
        stand(w, &cask, hold.at(0.80, v), v);
    }
    if piled(f.ornateness) {
        for (i, v) in [-0.5f32, 0.5].into_iter().enumerate() {
            let one = packing([cs, ch * 0.92, cs * 0.94], i + 1);
            stand(w, &one, hold.at(0.52, v), -0.04 + 0.07 * i as f32);
        }
        let [x, y, z] = hold.at(0.22, 0.0);
        let one = packing([cs * 1.3, ch * 0.9, cs * 0.9], 0);
        stand(w, &one, [x, y + ch - BEDDED, z], 0.08);
        top = top.max(y + ch * 1.9);
    }
    if f.ornateness == OrnatenessTier::Ornate {
        let [x, y, z] = hold.at(0.52, 0.0);
        let one = packing([cs * 1.2, ch * 0.8, cs * 0.85], 1);
        stand(w, &one, [x, y + ch * 0.92 - BEDDED, z], -0.10);
        let y2 = y + ch * 1.72;
        let [x, _, z] = hold.at(0.37, 0.0);
        let one = packing([cs * 0.8, ch * 0.7, cs * 0.75], 1);
        stand(w, &one, [x, y2 - 2.0 * BEDDED, z], 0.22);
        top = top.max(y2 + ch * 0.7);
    }
    top
}

/// The farm barge's bales in a stepped stack: one course Plain, two Adorned,
/// a three-high haystack Ornate - the stack barge's read - with a fork stuck
/// in it and the hens that came along.
fn hay(w: &mut Work, f: &Fit, hold: &Hold) -> f32 {
    const SIX: &[(f32, f32)] = &[
        (0.17, -0.5),
        (0.17, 0.5),
        (0.50, -0.5),
        (0.50, 0.5),
        (0.83, -0.5),
        (0.83, 0.5),
    ];
    const FOUR: &[(f32, f32)] = &[(0.33, -0.5), (0.33, 0.5), (0.67, -0.5), (0.67, 0.5)];
    // A single course of four spreads wider than four stacked on six.
    const FOUR_ALONE: &[(f32, f32)] = &[(0.30, -0.5), (0.30, 0.5), (0.70, -0.5), (0.70, 0.5)];
    const TWO: &[(f32, f32)] = &[(0.50, -0.5), (0.50, 0.5)];
    let (l, k) = (f.hull.loa, f.k);
    let (bl, bw, bh) = (l * 0.125, (l * 0.080).min(hold.w * 0.48), l * 0.062);
    let courses: &[&[(f32, f32)]] = match f.ornateness {
        OrnatenessTier::Plain => &[FOUR_ALONE],
        OrnatenessTier::Adorned => &[SIX, TWO],
        OrnatenessTier::Ornate => &[SIX, FOUR, TWO],
    };
    let step = bh - l * 0.003;
    let mut top = hold.y;
    for (n, course) in courses.iter().enumerate() {
        for (i, &(u, v)) in course.iter().enumerate() {
            let [x, y, z] = hold.at(u, v * 0.98);
            let one = boat_loads::bale(f.p.hay[(i + n) % 2], f.p.dark, [bw * 1.02, bh, bl], i + n);
            let y = y + n as f32 * step;
            stand(
                w,
                &one,
                [x, y, z],
                0.10 * ((i * 5 + n * 3) % 5) as f32 - 0.20,
            );
            if u <= 0.55 {
                top = top.max(y + bh);
            }
        }
    }
    let last = courses.len() - 1;
    let crown = |u: f32, v: f32, n: usize| {
        let [x, y, z] = hold.at(u, v);
        [x, y + n as f32 * step + bh, z]
    };
    let hen = |coat: usize| boat_loads::hen([Coat::new([0.46, 0.17, 0.06], 0.9), f.p.cream][coat]);
    let (u, v) = courses[last][0];
    stand(w, &hen(0).scaled(k), crown(u, v, last), 2.2);
    let (u, v) = courses[last][1];
    stand(
        w,
        &boat_loads::fork(f.p.wood, f.p.iron).scaled(k),
        crown(u, v, last),
        0.6,
    );
    let (u, v) = courses[0][courses[0].len() - 1];
    stand(w, &hen(1).scaled(k), crown(u, v, 0), -0.7);
    top
}

/// The wasteland's scrap, sorted by what colour it is as nobody asked: drums
/// with what goes in each of them, a stack of tyres, sheet iron propped
/// against the side; piled higher with the tiers, and on top of an Ornate
/// heap the dog that somebody made of it.
fn scrap(w: &mut Work, f: &Fit, hold: &Hold) -> f32 {
    let (l, k) = (f.hull.loa, f.k);
    let (r, h) = (l * 0.036, l * 0.095);
    let drum = |n: usize| boat_loads::sorted(f.p.drums[n], f.p.iron, [r, h], n);
    let mut top = hold.y + h;
    stand(w, &drum(0), hold.at(0.18, -0.50), 0.4);
    let [tx, y, tz] = hold.at(0.50, 0.45);
    let (tyre_r, tyre_w) = (l * 0.048, l * 0.024);
    let count = if piled(f.ornateness) { 3 } else { 2 };
    let stack = boat_loads::tyres(f.p.tyre, [tyre_r, tyre_w], count);
    stand(w, &stack, [tx, y, tz], 0.0);
    let sheet = |coat: Coat, size: [f32; 2]| boat_loads::corrugated(coat, size);
    let lean = |turn: f32, back: f32| Quat::from_rotation_y(turn) * Quat::from_rotation_x(back);
    let one = sheet(f.p.sheet, [l * 0.15, l * 0.12]);
    let foot = Vec3::from(hold.at(0.74, -0.62)) - Vec3::Y * BEDDED;
    w.put(&one, foot, lean(std::f32::consts::FRAC_PI_2, -0.35));
    if piled(f.ornateness) {
        stand(w, &drum(1), hold.at(0.86, 0.50), 1.1);
        stand(w, &drum(2), hold.at(0.18, 0.30), 2.3);
    }
    if f.ornateness == OrnatenessTier::Ornate {
        let y = y + tyre_w * count as f32 - BEDDED;
        let dog = boat_loads::tin_dog(f.p.sheet, f.p.rust, f.p.drums[2]).scaled(k);
        stand(w, &dog, [tx, y, tz], 0.7);
        let foot = Vec3::from(hold.at(0.44, -0.62)) - Vec3::Y * BEDDED;
        w.put(
            &sheet(f.p.car, [l * 0.13, l * 0.13]),
            foot,
            lean(std::f32::consts::FRAC_PI_2, -0.30),
        );
        top = top.max(hold.y + l * 0.13);
    }
    top
}
