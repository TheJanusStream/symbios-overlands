//! What a junk wears on every voyage: her eyes, the two horns at her bow, the
//! balustrade round her poop, her ground tackle; and from Adorned on the
//! lantern on its crook and the mat shelter over her main deck.
//!
//! The EYE on each bow is her oculus, white with an iris in the seed's accent
//! and a dark pupil, cut as the shore she is from cuts it. The bow is the far
//! end from the chase camera, so it reads from the bow quarter and never from
//! behind her; the painting on her transom is her identity there (see
//! `stern`).
//!
//! WEAR is on her mainsail, where the camera looks (see `rig`).

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::{Generator, UvMapping};
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::{Grain, Work, along, faced, load, ropework, stock, thrown};
use super::super::profile::HullProfile;
use super::super::shape::{UPRIGHT, line, sweep, turned};
use super::hull::{POOP_ZF, deck_edge, deck_y, main_deck, poop_deck, side_point};
use super::{Fit, Shore};

/// The eyes' station and radius, as fractions of the length.
const EYE_ZF: f32 = 0.415;
const EYE_R: f32 = 0.050;

/// The mat shelter's after and fore ends, as fractions of the length: over
/// the main deck abaft the mainmast, under the boom.
pub(super) const SHELTER: (f32, f32) = (-0.235, -0.075);

/// How high the poop's balustrade stands over the sheer, over the length.
const RAIL: f32 = 0.046;

/// A point on deck.
pub(super) fn on_deck(hull: &HullProfile, x: f32, z: f32) -> Vec3 {
    Vec3::new(x, deck_y(hull, z, x), z)
}

/// An eye on each bow, laid on the flared topsides a hand under the sheer.
pub(super) fn eyes(w: &mut Work, f: &Fit) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    let r = l * EYE_R;
    let z = EYE_ZF * l;
    // How long and how high the white is, how it slants, and the pupil.
    let (white, slant, pupil): ([f32; 2], f32, [f32; 2]) = match f.kind.shore {
        Shore::Isles => ([1.12, 0.80], 0.12, [0.40, 0.40]),
        Shore::Gothic => ([1.20, 0.66], 0.34, [0.16, 0.58]),
        Shore::Temple => ([1.05, 0.88], 0.0, [0.34, 0.34]),
    };
    let round = |rx: f32, ry: f32, n: usize| -> Vec<[f32; 2]> {
        (0..n)
            .map(|i| {
                let a = TAU * (i as f32 + 0.5) / n as f32;
                [rx * a.cos(), ry * a.sin()]
            })
            .collect()
    };
    let n = if f.kind.shore == Shore::Temple { 8 } else { 14 };
    for side in [-1.0f32, 1.0] {
        let (at, out) = side_point(hull, z, 0.42, side);
        // Along the planking to the bow, which closes in.
        let ahead = (side_point(hull, z + 0.03, 0.42, side).0
            - side_point(hull, z - 0.03, 0.42, side).0)
            .normalize();
        let out = (out - ahead * out.dot(ahead)).normalize();
        let up = out.cross(ahead) * out.cross(ahead).y.signum();
        let up = (up + ahead * slant).normalize();
        let shell = Quat::from_array(faced(up, out).0);
        let mut layer = |coat, outline: Vec<[f32; 2]>, proud: f32| {
            w.sheet_turned(
                coat,
                &outline,
                (at + out * (0.006 + proud) * k).to_array(),
                faced(up, out),
            );
        };
        layer(
            f.p.dark,
            round(r * white[0] * 1.14, r * white[1] * 1.18, n),
            0.000,
        );
        layer(stock::LIME, round(r * white[0], r * white[1], n), 0.004);
        layer(f.p.mark, round(r * 0.60, r * 0.60, n), 0.008);
        layer(f.p.dark, round(r * pupil[0], r * pupil[1], 8), 0.012);
        let glint = shell * Vec3::new(r * 0.18, r * 0.20, 0.0);
        w.drum(
            stock::LIME,
            [r * 0.11, 0.005 * k],
            (at + glint + out * 0.018 * k).to_array(),
            along(out),
            0.0,
        );
        // What holds the painted layers to the planking.
        w.drum(
            f.p.dark,
            [r * 0.10, 0.030 * k],
            (at + out * 0.004 * k).to_array(),
            along(out),
            0.0,
        );
    }
}

/// The bow: the headboard with its painted panel, and the two horns her sides
/// run up into over it.
pub(super) fn bow(w: &mut Work, f: &Fit) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    let b = hull.stem_z();
    let (hb, sh) = (hull.half_beam_at(b), hull.sheer_z(b));
    let face = b + 0.006 * k;
    let deep = hb * hull.section;
    // Three planks across the headboard, the middle one painted.
    for (i, t) in [0.16f32, 0.42, 0.68].into_iter().enumerate() {
        let half = hb * (1.0 - 0.5 * t) * 0.93;
        let coat = if i == 1 { f.p.mark } else { f.p.rail };
        w.block(
            coat,
            [2.0 * half, deep * 0.17, 0.016 * k],
            [0.0, sh - deep * t, face],
        );
    }
    for side in [-1.0f32, 1.0] {
        let run = [
            Vec3::new(side * hb * 0.95, sh - 0.020 * l, b - 0.030 * l),
            Vec3::new(side * hb * 0.96, sh + 0.020 * l, b + 0.004 * l),
            Vec3::new(side * hb * 0.98, sh + 0.050 * l, b + 0.018 * l),
            Vec3::new(side * hb * 1.02, sh + 0.074 * l, b + 0.020 * l),
        ];
        let cane: Vec<[f32; 4]> = run
            .iter()
            .zip([0.020f32, 0.020, 0.017, 0.011])
            .map(|(p, r)| [p.x, p.y, p.z, r * k])
            .collect();
        w.cane(f.p.rail, &cane);
        w.drum(
            f.p.ring,
            [0.017 * k, 0.030 * k],
            run[3].to_array(),
            along(Vec3::Y),
            0.4,
        );
    }
    w.rod(
        f.p.rail,
        [-hb * 0.99, sh + 0.024 * l, b + 0.005 * l],
        [hb * 0.99, sh + 0.024 * l, b + 0.005 * l],
        0.013 * k,
        0.0,
    );
}

/// Her ground tackle and what every deck has: an anchor with a wooden stock
/// on the fore deck, its warp, a water jar, the hatch.
pub(super) fn gear(w: &mut Work, f: &Fit) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    w.put(
        &ropework::anchor(k),
        on_deck(hull, 0.12 * k, 0.425 * l) + Vec3::Y * 0.004 * k,
        Quat::from_rotation_y(1.2),
    );
    w.put(
        &ropework::coil(0.048 * k, 1.25 * k),
        on_deck(hull, -0.13 * k, 0.420 * l) - Vec3::Y * 0.007 * k,
        Quat::IDENTITY,
    );
    // The hatch between the masts: a coaming and four boards over it.
    let at = on_deck(hull, 0.0, 0.205 * l);
    let [wide, long] = [0.30 * k, 0.24 * k];
    w.block(
        f.p.dark,
        [wide, 0.050 * k, long],
        (at + Vec3::Y * 0.006 * k).to_array(),
    );
    for i in 0..4 {
        let z = at.z + (i as f32 - 1.5) * long * 0.27;
        w.block(
            f.p.pale,
            [wide * 1.08, 0.014 * k, long * 0.25],
            [0.0, at.y + 0.036 * k, z],
        );
    }
    // Two steps up to the poop.
    let z = POOP_ZF * l;
    let (low, high) = (deck_y(hull, z + 0.03 * l, 0.0), poop_deck(hull));
    for (i, out) in [0.050f32, 0.022].into_iter().enumerate() {
        let y = low + (high - low) * (i as f32 + 0.9) / 3.0;
        w.block(
            f.p.pale,
            [0.20 * k, y - low + 0.020 * k, 0.050 * k],
            [-0.20 * k, (y + low) * 0.5, z + out * k + 0.006 * k],
        );
    }
}

/// The balustrade round the poop: posts with gilt knobs, two rails, and
/// crossed laths between them.
pub(super) fn balustrade(w: &mut Work, f: &Fit) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    let (z0, z1) = (hull.transom_z() + 0.012 * l, POOP_ZF * l);
    const N: usize = 5;
    for side in [-1.0f32, 1.0] {
        let foot = |i: usize| {
            let z = z0 + (z1 - z0) * i as f32 / (N - 1) as f32;
            Vec3::new(side * hull.half_beam_at(z) * 0.955, hull.sheer_z(z), z)
        };
        let up = |p: Vec3, by: f32| p + Vec3::Y * by * l;
        for i in 0..N {
            let p = foot(i);
            w.bar(
                f.p.rail,
                up(p, -0.006).to_array(),
                up(p, RAIL + 0.006).to_array(),
                0.018 * k,
            );
            w.drum(
                f.p.ring,
                [0.014 * k, 0.018 * k],
                up(p, RAIL + 0.008).to_array(),
                along(Vec3::Y),
                0.3,
            );
        }
        for i in 1..N {
            let (a, b) = (foot(i - 1), foot(i));
            w.strip(
                f.p.mark,
                [up(a, RAIL), up(b, RAIL)],
                [0.026 * k, 0.014 * k],
                Vec3::Y,
            );
            w.line(f.p.rail, &[up(a, 0.010), up(b, RAIL - 0.006)], 0.0050 * k);
            w.line(f.p.rail, &[up(b, 0.010), up(a, RAIL - 0.006)], 0.0050 * k);
        }
    }
}

/// Adorned: a stern lantern on a crook over the starboard quarter, clear of
/// an Ornate junk's mizzen to port, its paper lit the colour a flame is.
pub(super) fn lantern(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    let t = hull.transom_z();
    let z = t + l * 0.035;
    let x = hull.half_beam_at(z) * 0.78;
    let y0 = poop_deck(hull) - l * 0.004;
    let top = hull.sheer_z(t) + l * 0.150;
    let tip = Vec3::new(x * 0.94, top - l * 0.006, t - l * 0.052);
    let crook = [
        ([x, y0, z], 0.0046),
        ([x, top - l * 0.035, z], 0.0043),
        ([x * 0.99, top + l * 0.004, z - l * 0.020], 0.0040),
        ([x * 0.96, top + l * 0.016, z - l * 0.055], 0.0036),
        (tip.to_array(), 0.0032),
    ];
    let run: Vec<_> = crook.map(|(p, r)| (p, l * r)).to_vec();
    kids.push(line(&run, 8, &f.c.iron));
    let (r, h) = (l * 0.020, l * 0.044);
    let hang = tip - Vec3::Y * (h + l * 0.012);
    w.line(
        f.p.iron,
        &[tip + Vec3::Y * 0.002 * l, hang + Vec3::Y * h * 0.96],
        0.006 * k,
    );
    // Its lids, two ribs and the tassel under it.
    for (y, by) in [(0.02f32, 0.52f32), (0.98, 0.52), (0.33, 1.02), (0.67, 1.02)] {
        let deep = if by < 0.9 { 0.012 } else { 0.004 };
        w.drum(
            f.p.iron,
            [by * r, deep * k],
            (hang + Vec3::Y * h * y).to_array(),
            along(Vec3::Y),
            0.0,
        );
    }
    w.drum(
        f.p.mark,
        [0.012 * k, 0.060 * k],
        (hang - Vec3::Y * 0.030 * k).to_array(),
        along(Vec3::Y),
        0.6,
    );
    // Its flame, white astern (#1924).
    kids.push(lights::own_lantern(turned(
        &[(r * 0.50, 0.0), (r, h * 0.28), (r, h * 0.72), (r * 0.50, h)],
        14,
        true,
        &f.c.lamp,
        hang.to_array(),
        UPRIGHT,
        0.0,
    )));
}

/// Adorned: a woven-mat shelter over the main deck abaft the mainmast, open
/// at both ends, with bamboo hoops over it and the watch's bed in it.
pub(super) fn mat_shelter(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    let (z0, z1) = (SHELTER.0 * l, SHELTER.1 * l);
    let zs = [z0, (z0 + z1) * 0.5, z1];
    let r = zs
        .iter()
        .map(|&z| deck_edge(hull, z, main_deck(hull, z)))
        .fold(f32::INFINITY, f32::min)
        * 0.74;
    let y = zs
        .iter()
        .map(|&z| main_deck(hull, z))
        .fold(f32::NEG_INFINITY, f32::max)
        - l * 0.004;
    let hgt = l * 0.075;
    let mat = Grain::Cloth.over(f.c.mat.clone(), 26.0, 90.0);
    let barrel = sweep(
        &[([0.0, y, z0], r), ([0.0, y, z1], r)],
        14,
        [1.0, hgt / r, 1.0],
        [0.0, 0.5],
        &mat,
        0.90,
    );
    kids.push(thrown(barrel, UvMapping::PlanarY));
    let arch = |z: f32, grow: f32| -> Vec<Vec3> {
        (0..=8)
            .map(|i| {
                let a = 0.03 + (PI - 0.06) * i as f32 / 8.0;
                Vec3::new(r * grow * a.cos(), y + hgt * grow * a.sin(), z)
            })
            .collect()
    };
    for t in [0.02f32, 0.35, 0.67, 0.98] {
        w.line(f.p.batten, &arch(z0 + (z1 - z0) * t, 1.005), 0.0085 * k);
    }
    for a in [0.55f32, PI * 0.5, PI - 0.55] {
        let p = Vec3::new(r * a.cos(), y + hgt * a.sin() + 0.004 * k, 0.0);
        w.rod(
            f.p.batten,
            [p.x, p.y, z0 - 0.02 * k],
            [p.x, p.y, z1 + 0.02 * k],
            0.0065 * k,
            0.0,
        );
    }
    let bed = Vec3::new(0.0, deck_y(hull, zs[1], 0.0), zs[1]);
    w.block(
        f.p.mark,
        [0.26 * k, 0.034 * k, (z1 - z0) * 0.94],
        (bed + Vec3::Y * 0.012 * k).to_array(),
    );
    w.put(
        &load::blanket(&f.kit()).scaled(k),
        Vec3::new(0.0, bed.y + 0.026 * k, z1 - 0.05 * k),
        Quat::IDENTITY,
    );
}

/// Battered: the battens she will need next, lashed down on the poop.
pub(super) fn spares(w: &mut Work, f: &Fit) {
    if f.wear != WearTier::Battered {
        return;
    }
    let (hull, k) = (f.hull, f.k);
    let z = -0.40 * hull.loa;
    let at = |x: f32, z: f32, up: f32| on_deck(hull, x * k, z) + Vec3::Y * up * k;
    // Spare battens and a rolled mat along the port side of the poop.
    for (x, up) in [(-0.13f32, 0.010f32), (-0.155, 0.010), (-0.142, 0.026)] {
        w.rod(
            f.p.batten,
            at(x, z - 0.16 * k, up).to_array(),
            at(x, z + 0.18 * k, up).to_array(),
            0.012 * k,
            0.0,
        );
    }
    for dz in [-0.09f32, 0.10] {
        w.block(
            stock::HEMP,
            [0.060 * k, 0.040 * k, 0.012 * k],
            at(-0.142, z + dz * k, 0.018).to_array(),
        );
    }
}
