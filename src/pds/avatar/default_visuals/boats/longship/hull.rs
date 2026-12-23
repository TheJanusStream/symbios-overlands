//! The longship's hull and what is built into it, read off the
//! [`HullProfile`]: her planking, her gunwale, the inside of an open boat,
//! and the row of shields on her rail.
//!
//! She is laid in clinker courses ([`course`]), each a shell a little prouder
//! than the one above it, dark and light by turns, so that her strakes are
//! seen from the chase camera and their laps from close by. Being open, she
//! has a second shell inside the first - her lining - whose cut rim is the
//! inner edge of her gunwale; ribs, benches and bottom boards stand on it.

use bevy::math::{Quat, Vec3};

use crate::pds::generator::{Generator, UvMapping};
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::coarse;
use super::super::super::craftwork::{
    Coat, Grain, UPRIGHT, Work, along, fp4,
    planked::{Skin, course},
    stock, thrown,
};
use super::super::LongshipColours;
use super::super::dim;
use super::super::profile::HullProfile;
use super::super::shape::{self, line, sweep};
use super::{Fit, Folk};

/// Where each course begins, in turns under the gunwale (0.25 is the keel),
/// and how proud of the hull's own size it stands. The last is the tarred
/// bottom, which comes up to the waterline amidships.
const COURSES: [[f32; 2]; 5] = [
    [0.0, 1.0],
    [0.034, 1.017],
    [0.066, 1.034],
    [0.098, 1.051],
    [0.128, 1.066],
];

/// The lining's size over the hull's, and that of its inner face: what the
/// inside of her is.
const LINING: f32 = 0.949;
pub(super) const BORE: f32 = 0.90;

/// The bottom boards, as a share of her inner depth amidships.
pub(super) const FLOOR: f32 = 0.72;

/// The run her shields and a galley's oars lie along, over the length: her
/// rowing stations.
const OAR_ZF: (f32, f32) = (-0.330, 0.330);

/// A shield's radius and the row's pitch, over the length: they lap.
const SHIELD_R: f32 = 0.0405;
const SHIELD_PITCH: f32 = 0.0815;

/// The canoe body's depth under the sheer at `z`.
pub(super) fn depth_at(hull: &HullProfile, z: f32) -> f32 {
    hull.half_beam_at(z) * hull.section
}

/// The skin of her planking.
pub(super) fn skin(hull: &HullProfile) -> Skin {
    Skin::new(&stations(hull), hull.section)
}

fn stations(hull: &HullProfile) -> Vec<([f32; 3], f32)> {
    let st = hull.stations();
    st.iter()
        .map(|s| ([0.0, s.sheer, s.z], s.half_beam))
        .collect()
}

/// The outer face of her planking `theta` radians under the gunwale.
pub(super) fn outside(skin: &Skin, z: f32, theta: f32, side: f32) -> Vec3 {
    let turns = theta / std::f32::consts::TAU;
    let proud = COURSES.iter().rev().find(|[from, _]| turns >= *from);
    skin.at(z, theta, side, proud.map_or(1.0, |[_, proud]| *proud))
}

/// The way that face looks there.
pub(super) fn outward(skin: &Skin, z: f32, theta: f32, side: f32) -> Vec3 {
    let at = skin.at(z, theta, side, 1.0);
    let round = skin.at(z, theta + 2e-2, side, 1.0) - at;
    let ahead = skin.at(z + 2e-2, theta, side, 1.0) - at;
    let n = round.cross(ahead).normalize_or(Vec3::X * side);
    n * (n.x * side).signum()
}

/// Half her inner width at the station `z` and the height `y`; nothing where
/// `y` lies under her inner bottom.
pub(super) fn room(hull: &HullProfile, z: f32, y: f32) -> f32 {
    let r = hull.half_beam_at(z) * BORE;
    let down = ((hull.sheer_z(z) - y) / (r * hull.section)).max(0.0);
    r * (1.0 - down * down).max(0.0).sqrt()
}

/// The height of her bottom boards, which lie level.
pub(super) fn floor_y(hull: &HullProfile) -> f32 {
    hull.sheer_z(0.0) - depth_at(hull, 0.0) * BORE * FLOOR
}

/// The top of the bottom boards over the point `x` at `z`.
pub(super) fn on_floor(hull: &HullProfile, x: f32, z: f32) -> Vec3 {
    let r = room(hull, z, floor_y(hull)) * 0.97;
    let crown = shape::DECK_CROWN * (r * r - x * x).max(0.0).sqrt();
    Vec3::new(x, floor_y(hull) + crown, z)
}

/// The root: a keelson from her inner bottom up into the bottom boards.
/// `apply_travel_pose` writes the root's place over, so its points are its
/// own.
pub(super) fn root(hull: &HullProfile, c: &LongshipColours) -> Generator {
    let l = hull.loa;
    let bottom = hull.sheer_z(0.0) - depth_at(hull, 0.0) * BORE;
    line(
        &[
            ([0.0, bottom - l * 0.004, 0.0], l * 0.018),
            ([0.0, floor_y(hull), 0.0], l * 0.018),
        ],
        6,
        &c.interior,
    )
}

/// `m` lighter or darker by `by`.
fn shaded(m: &SovereignMaterialSettings, by: f32) -> SovereignMaterialSettings {
    let mut m = m.clone();
    m.base_color = Fp3(m.base_color.0.map(|v| (v * by).min(1.0)));
    m
}

/// Her planking, her lining, her gunwale and her bottom boards.
pub(super) fn shell(kids: &mut Vec<Generator>, f: &Fit) {
    let (hull, c) = (f.hull, f.c);
    let st = stations(hull);
    let planks = |m: SovereignMaterialSettings| Grain::Wood.over(m, 9.0, 0.0);
    let coats = [
        planks(c.hull.clone()),
        planks(c.strake.clone()),
        planks(shaded(&c.hull, 0.94)),
        planks(shaded(&c.strake, 0.92)),
        c.antifoul.clone(),
    ];
    for ([from, proud], coat) in COURSES.into_iter().zip(coats) {
        let part = course(&st, hull.section, proud, from, 12, coat);
        kids.push(thrown(part, UvMapping::PlanarX));
    }
    let inside = Grain::Boards.over(shaded(&f.c.sole, 0.80), 14.0, 0.0);
    // Its chords lie inside the planking's, so it needs fewer of them.
    let lining = course(&st, hull.section, LINING, 0.0, 8, inside);
    kids.push(coarse(thrown(lining, UvMapping::PlanarX), 2));
    kids.push(gunwale(hull, c));

    let l = hull.loa;
    let y = floor_y(hull);
    let run: Vec<([f32; 3], f32)> = shape::run_z(hull, -0.40 * l, 0.40 * l)
        .into_iter()
        .filter_map(|z| {
            let half = room(hull, z, y);
            (half > l * 0.008).then_some(([0.0, y, z], half * 0.97))
        })
        .collect();
    if run.len() >= 2 {
        let boards = Grain::Boards.over(c.sole.clone(), 13.0, 90.0);
        let floor = sweep(
            &run,
            10,
            [1.0, shape::DECK_CROWN, 1.0],
            [0.0, 0.5],
            &boards,
            0.0,
        );
        kids.push(thrown(floor, UvMapping::PlanarY));
    }
}

/// The gunwale: one rail round her from post to post on either side.
fn gunwale(hull: &HullProfile, c: &LongshipColours) -> Generator {
    let l = hull.loa;
    let r = dim(l * 0.0078);
    let st = hull.stations();
    // Seven of her eleven stations a side, which keep the curve within a
    // third of the rail's own thickness: a sweep takes sixteen.
    let kept = [0usize, 1, 2, 3, 5, 7, 8, 9];
    let at = |side: f32, i: usize| {
        let s = st[i];
        let x = s.half_beam * (1.0 + LINING) * 0.5;
        ([side * x, s.sheer + l * 0.0025, s.z], r)
    };
    let mut run: Vec<_> = kept.iter().map(|&i| at(-1.0, i)).collect();
    run.extend(kept.iter().rev().map(|&i| at(1.0, i)));
    // The bend round the stem is drawn sharp and lies inside the post.
    run[7].0[2] = l * 0.5;
    run[7].0[1] = st[10].sheer + l * 0.0025;
    run[8].0[2] = l * 0.5;
    run[8].0[1] = st[10].sheer + l * 0.0025;
    run[7].0[0] = -r * 0.8;
    run[8].0[0] = r * 0.8;
    coarse(line(&run, 6, &c.rail), 3)
}

/// What an open boat shows inside: her ribs and the benches they carry, the
/// benches left out where `taken` says that something else stands.
pub(super) fn frames(w: &mut Work, f: &Fit, taken: &[[f32; 2]]) {
    let (hull, k, l) = (f.hull, f.k, f.hull.loa);
    let rib = |theta: f32, z: f32, side: f32| f.skin.at(z, theta, side, BORE - 0.004);
    for i in 0..11 {
        let z = (-0.40 + 0.08 * i as f32) * l;
        for side in [-1.0f32, 1.0] {
            let p = [0.03f32, 0.42, 0.86].map(|t| rib(t, z, side));
            for pair in p.windows(2) {
                let inward = Vec3::new(-side, 0.7, 0.0);
                let wide = [0.026 * k, 0.018 * k];
                w.strip(f.p.oak, [pair[0], pair[1]], wide, inward);
            }
        }
    }
    let y = hull.sheer_z(0.0) - 0.046 * k;
    for i in 0..8 {
        let zf = -0.36 + 0.10 * i as f32;
        if taken.iter().any(|[a, b]| (*a..=*b).contains(&zf)) {
            continue;
        }
        let z = zf * l;
        let y = y.max(hull.sheer_z(z) - 0.075 * k);
        let half = room(hull, z, y);
        let size = [2.0 * half + 0.006 * k, 0.018 * k, 0.074 * k];
        w.block(f.p.pale, size, [0.0, y, z]);
    }
}

/// The stations of a row laid along [`OAR_ZF`] at `pitch` of the length,
/// centre to centre: the shields', and a galley's bank of oars. At least two,
/// so a short hull still carries a row.
pub(super) fn row_stations(hull: &HullProfile, pitch: f32) -> Vec<f32> {
    let l = hull.loa;
    let (z0, z1) = (OAR_ZF.0 * l, OAR_ZF.1 * l);
    let n = (((z1 - z0) / (l * pitch) + 1e-3) as usize + 1).max(2);
    let step = (z1 - z0) / (n - 1) as f32;
    (0..n).map(|k| z0 + step * k as f32).collect()
}

/// A shield of radius `r` that looks along +Y, in `[ground, figure, iron]`: a
/// leather-bound rim, a painted board and a boss. `cut` picks its
/// pattern.
fn shield([ground, figure, iron]: [Coat; 3], cut: usize, r: f32, k: f32) -> Work {
    let mut w = Work::new();
    let t = 0.012 * k;
    let flat = fp4(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
    // Cut round out of sheets: a drum this large would show its corners.
    let round = |r: f32| -> Vec<[f32; 2]> {
        (0..16)
            .map(|i| std::f32::consts::TAU * i as f32 / 16.0)
            .map(|a| [r * a.cos(), r * a.sin()])
            .collect()
    };
    w.drum(stock::SHADE, [r * 0.97, t], [0.0; 3], UPRIGHT, 0.0);
    for (coat, r, up) in [(stock::SHADE, r, 0.0085), (ground, r * 0.90, 0.0115)] {
        w.sheet_turned(coat, &round(r), [0.0, up * k, 0.0], flat);
    }
    w.drum(
        iron,
        [r * 0.27, 0.030 * k],
        [0.0, t * 0.5 + 0.012 * k, 0.0],
        UPRIGHT,
        0.55,
    );
    // The painted parts are slices of the board, seen from over it.
    let slice = |from: f32, to: f32, twist: f32| {
        let n = 5;
        let mut p = vec![[0.0, 0.0]];
        let rim = r * 0.90;
        p.push([
            rim * 0.55 * (from + twist).cos(),
            rim * 0.55 * (from + twist).sin(),
        ]);
        for i in 0..=n {
            let a = from + 2.0 * twist + (to - from) * i as f32 / n as f32;
            p.push([rim * a.cos(), rim * a.sin()]);
        }
        p.push([
            rim * 0.55 * (to + twist).cos(),
            rim * 0.55 * (to + twist).sin(),
        ]);
        p
    };
    let quarter = std::f32::consts::FRAC_PI_2;
    let slices: Vec<Vec<[f32; 2]>> = match cut {
        // Quartered.
        0 => vec![
            slice(0.0, quarter, 0.0),
            slice(2.0 * quarter, 3.0 * quarter, 0.0),
        ],
        // Three blades that turn.
        1 => (0..3)
            .map(|i| slice(i as f32 * 2.094, i as f32 * 2.094 + 1.047, 0.42))
            .collect(),
        // Parted down the middle.
        _ => vec![slice(-quarter, 0.0, 0.0), slice(0.0, quarter, 0.0)],
    };
    let up = 0.0145 * k;
    for outline in slices {
        w.sheet_turned(figure, &outline, [0.0, up, 0.0], flat);
    }
    w
}

/// The shields along her rail, by turns in her two colours. On a battered
/// kit one of the near side's is bare timber: a mended shield in a row of
/// painted ones.
pub(super) fn shields(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let r = hull.loa * SHIELD_R;
    let cut = match f.kind.folk {
        Folk::Norse => 0,
        Folk::Fey => 1,
        Folk::Knightly => 0,
        Folk::Classical => 2,
    };
    let kinds = [
        shield([f.p.shield, f.p.other, f.p.iron], cut, r, k),
        shield([f.p.other, f.p.shield, f.p.iron], cut, r, k),
    ];
    let bare = shield([f.p.bare, f.p.oak, f.p.iron], 2, r, k);
    for (i, z) in row_stations(hull, SHIELD_PITCH).into_iter().enumerate() {
        for side in [-1.0f32, 1.0] {
            let odd = f.wear == WearTier::Battered && side > 0.0 && i == 2;
            let what = if odd { &bare } else { &kinds[i % 2] };
            let rail = hull.half_beam_at(z) + 0.030 * k;
            let at = Vec3::new(side * rail, hull.sheer_z(z) - 0.10 * r, z);
            // Each leans in a little at its head and lies on the next.
            let run = hull.half_beam_at(z + 0.05) - hull.half_beam_at(z - 0.05);
            let out = Vec3::new(side, 0.20, 0.05 - run / 0.10);
            let spin = Quat::from_rotation_y(0.35 * i as f32);
            let turn = Quat::from_rotation_arc(Vec3::Y, out.normalize());
            w.put(what, at, turn * spin);
            // The peg it hangs by, from her gunwale into the board.
            let peg = [at - Vec3::X * side * 0.060 * k, at];
            w.strip(f.p.oak, peg, [0.030 * k, 0.012 * k], Vec3::Y);
        }
    }
}

/// Rivets along the two upper laps, a hand apart: for who walks up to her.
pub(super) fn rivets(w: &mut Work, f: &Fit) {
    let (l, k) = (f.hull.loa, f.k);
    let mut one = Work::new();
    let across = 0.010 * k;
    one.stump(
        f.p.iron,
        [across, 0.008 * k, across],
        [0.0; 3],
        UPRIGHT,
        0.4,
    );
    for lap in [1usize, 2] {
        let theta = (COURSES[lap][0] + 0.007) * std::f32::consts::TAU;
        for i in 0..20 {
            let z = (-0.45 + 0.0474 * i as f32) * l;
            for side in [-1.0f32, 1.0] {
                let out = outward(&f.skin, z, theta, side);
                let at = outside(&f.skin, z, theta, side);
                w.set(&one, at.to_array(), along(out));
            }
        }
    }
}
