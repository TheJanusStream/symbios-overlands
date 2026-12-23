//! The junk's stern: the high flat transom the chase camera looks at, the
//! painting on it, the lit windows of her stern cabin on her quarters, and the big slotted rudder hung under it - on show, because
//! she hovers.
//!
//! # The transom is its own board
//!
//! The stern's section is shallow and rides clear of the water, and a plug's
//! end cap is no bigger than the section it closes, so the high flat face is
//! a [`board`] of its own aft of the plug: the stern's section from the flat
//! bottom to the sheer, flaring to a taffrail [`TAFFRAIL`] over it.
//!
//! # The rudder is her draft
//!
//! The finless allowance under her canoe body IS the rudder's depth, so her
//! derived draft covers it and her hover clears it by a quarter of a draft,
//! by construction: its foot is minus her draft ([`rudder_foot`]). The blade
//! is SOLID - no boolean cut exists - and its six slots, the fenestrated
//! junk rudder's, are dark diamonds a hair proud of both faces. It keeps all
//! six at every wear: a missing slot did not read at 12 m.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;
use crate::seeded_defaults::avatar::mood::Mood;

use super::super::super::common::{cuboid, prim, quat_x, quat_xyzw};
use super::super::super::craftwork::{UPRIGHT, Work, along, coarse, device, faced, fp4, stock};
use super::super::profile::HullProfile;
use super::super::shape::{flat_sweep, line};
use super::super::{JunkColours, dim};
use super::hull::{Board, board, poop_deck, side_point};
use super::{Fit, Shore};

/// The transom board's thickness and how far it stands over the sheer, as
/// fractions of the length.
const TRANSOM_T: f32 = 0.012;
const TAFFRAIL: f32 = 0.070;

/// The rudder blade's chord and its stock's radius, as fractions of the
/// length.
const RUDDER_CHORD: f32 = 0.130;
const STOCK_R: f32 = 0.013;

/// The radius of the painting's disc, as a fraction of the length.
const ROUNDEL_R: f32 = 0.058;

/// The quarter windows' stations, as fractions of the length: two a side,
/// abreast the poop.
const WINDOWS_ZF: [f32; 2] = [-0.445, -0.365];

/// The transom board's after face: the rudder's stock lies on it, and the
/// painting is on it.
fn transom_aft(hull: &HullProfile) -> f32 {
    hull.transom_z() - 0.003 - hull.loa * TRANSOM_T
}

/// The rudder's foot: minus her draft, so the hover clears it by
/// construction.
pub(super) fn rudder_foot(hull: &HullProfile) -> f32 {
    -hull.draft
}

/// The high flat transom: a board across her stern aft of the plug - aft
/// of her last station, where the profile reads the stern's own - from the
/// flat bottom to the sheer, a little outside the shell, and flaring to the
/// taffrail over it.
pub(super) fn transom(kids: &mut Vec<Generator>, hull: &HullProfile, c: &JunkColours) {
    let l = hull.loa;
    let t = hull.transom_z();
    let sh = hull.sheer_z(t);
    kids.push(board(
        hull,
        &c.transom,
        &Board {
            z: t - 0.003 - l * TRANSOM_T * 0.5,
            y0: hull.keel_at(t) - l * 0.002,
            y1: sh,
            wall: 1.0,
            grow: 1.012,
            thick: TRANSOM_T,
            cap: Some((sh + l * TAFFRAIL, hull.half_beam_at(t) * 1.045)),
        },
    ));
}

/// The rudder hung on the transom: a stock from over the taffrail down the
/// transom's face to the foot, a tiller forward over the poop, the blade
/// abaft the stock, and its six slots.
pub(super) fn rudder(kids: &mut Vec<Generator>, hull: &HullProfile, c: &JunkColours) {
    let l = hull.loa;
    let t = hull.transom_z();
    let rs = l * STOCK_R;
    let zs = transom_aft(hull) - rs * 0.7;
    let top = hull.sheer_z(t) + l * TAFFRAIL + l * 0.012;
    let foot = rudder_foot(hull);
    kids.push(line(
        &[
            ([0.0, top, zs], rs),
            ([0.0, foot + l * 0.006, zs], rs * 0.85),
        ],
        8,
        &c.rudder,
    ));
    let zt = t + l * 0.17;
    kids.push(line(
        &[
            ([0.0, top - l * 0.006, zs], l * 0.007),
            ([0.0, poop_deck(hull) + l * 0.045, zt], l * 0.0055),
        ],
        6,
        &c.rudder,
    ));
    // The blade: a flattened sweep down the stock, narrow under the stern
    // and full over the foot. Its lower three stations stand on ONE
    // vertical, so the foot's chord is level at the draft: a path leaning
    // into its last segment tilts the rings the mesher lays near its end,
    // and the blade's after corner drooped under the foot.
    let chord = l * RUDDER_CHORD;
    let blade_top = hull.keel_at(t) + l * 0.004;
    let h = blade_top - foot;
    let zc = zs - chord * 0.50 + rs * 0.4;
    let blade = [
        ([0.0, blade_top, zs - chord * 0.30 + rs * 0.4], chord * 0.30),
        ([0.0, blade_top - h * 0.40, zc], chord * 0.50),
        ([0.0, foot + h * 0.08, zc], chord * 0.50),
        ([0.0, foot, zc], chord * 0.46),
    ];
    let blade = flat_sweep(
        &blade,
        16,
        0,
        l * 0.006 / (chord * 0.5),
        &c.rudder,
        [0.0; 3],
    );
    kids.push(coarse(blade, 4));
    // The slots: two columns of three down the blade's middle.
    let d = dim(l * 0.030);
    for row in 0..3 {
        for col in 0..2 {
            let y = foot + h * (0.22 + 0.22 * row as f32);
            let z = zs - chord * (0.30 + 0.32 * col as f32) + rs * 0.4;
            kids.push(prim(
                cuboid([dim(l * 0.012 + 0.004), d, d], c.inlay.clone()),
                [0.0, y, z],
                quat_xyzw(quat_x(FRAC_PI_4)),
            ));
        }
    }
}

/// The way a drawing in X across and Y up is shown on the transom: from
/// astern, where her starboard side is on the right.
fn astern() -> Quat {
    Quat::from_rotation_y(PI)
}

/// Her identity from the chase camera: the painting on the transom, in a
/// carved frame that follows the board - the sun over the waves, the moth
/// before the moon, or the face of the day, by the shore she is from. What is
/// painted twice as large as life here is all of her that is seen by who
/// sails behind her.
pub(super) fn painting(w: &mut Work, f: &Fit) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    let t = hull.transom_z();
    let (hb, sh) = (hull.half_beam_at(t), hull.sheer_z(t));
    let face = transom_aft(hull);
    let r = l * ROUNDEL_R;
    let at = Vec3::new(0.0, sh + l * 0.004, face);
    let aft = along(Vec3::NEG_Z);
    let mut disc = |coat, r: f32, proud: f32| {
        let at = at - Vec3::Z * proud * k;
        w.drum(coat, [r, 0.010 * k], at.to_array(), aft, 0.0);
    };
    disc(f.p.ring, r * 1.12, 0.001);
    disc(f.p.mark, r, 0.005);
    let mut art = Work::new();
    match f.kind.shore {
        // Waves that roll up under the sun, white on the hull.
        Shore::Isles => {
            for (row, n) in [(0usize, 6usize), (1, 5), (2, 4)] {
                let y = -r * (0.62 + 0.42 * row as f32);
                let pitch = r * 0.72;
                for i in 0..n {
                    let x = (i as f32 - (n as f32 - 1.0) * 0.5) * pitch;
                    for (by, coat) in [(0.52f32, stock::LIME), (0.34, f.p.sea), (0.17, stock::LIME)]
                    {
                        let shell: Vec<[f32; 2]> = (0..=8)
                            .map(|a| PI * a as f32 / 8.0)
                            .map(|a| [x + r * by * a.cos(), y + r * by * 0.86 * a.sin()])
                            .collect();
                        let z = 0.012 + 0.0035 * row as f32 - (by - 0.52) * 0.008;
                        art.sheet(coat, &shell, z * k);
                    }
                }
            }
        }
        Shore::Gothic => {
            disc(stock::LIME, r * 0.84, 0.008);
            art.set(
                &device::figure(Mood::Sepulchral, f.p.dark, r * 0.80),
                [0.0, 0.0, 0.016 * k],
                UPRIGHT,
            );
            // Bare twigs either side of the moon.
            for side in [-1.0f32, 1.0] {
                let p = |x: f32, y: f32| [side * r * x, r * y, 0.004 * k];
                art.bar(f.p.ring, p(0.96, -0.46), p(1.52, 0.10), 0.012 * k)
                    .bar(f.p.ring, p(1.50, 0.06), p(1.62, 0.66), 0.010 * k)
                    .bar(f.p.ring, p(1.30, -0.19), p(1.80, -0.10), 0.009 * k)
                    .bar(f.p.ring, p(1.51, 0.28), p(1.98, 0.50), 0.008 * k);
            }
        }
        // A face with a stepped crown of rays.
        Shore::Temple => {
            for i in 0..12 {
                let turn = Quat::from_rotation_z(TAU * i as f32 / 12.0);
                let long = if i % 3 == 0 { 0.50 } else { 0.34 };
                let ray = [
                    [-r * 0.17, r * 1.04],
                    [r * 0.17, r * 1.04],
                    [r * 0.17, r * (1.04 + long * 0.5)],
                    [r * 0.07, r * (1.04 + long * 0.5)],
                    [r * 0.07, r * (1.04 + long)],
                    [-r * 0.07, r * (1.04 + long)],
                    [-r * 0.07, r * (1.04 + long * 0.5)],
                    [-r * 0.17, r * (1.04 + long * 0.5)],
                ];
                art.sheet_turned(f.p.ring, &ray, [0.0, 0.0, 0.004 * k], fp4(turn));
            }
            for side in [-1.0f32, 1.0] {
                art.block(
                    f.p.dark,
                    [r * 0.34, r * 0.20, 0.008 * k],
                    [side * r * 0.40, r * 0.22, 0.012 * k],
                )
                .block(
                    stock::LIME,
                    [r * 0.12, r * 0.12, 0.008 * k],
                    [side * r * 0.40, r * 0.22, 0.015 * k],
                )
                .block(
                    f.p.ring,
                    [r * 0.18, r * 0.42, 0.010 * k],
                    [side * r * 0.86, -r * 0.18, 0.012 * k],
                );
            }
            art.block(
                f.p.ring,
                [r * 0.18, r * 0.44, 0.014 * k],
                [0.0, 0.0, 0.012 * k],
            )
            .block(
                f.p.dark,
                [r * 0.66, r * 0.22, 0.008 * k],
                [0.0, -r * 0.48, 0.012 * k],
            )
            .block(
                stock::LIME,
                [r * 0.50, r * 0.09, 0.008 * k],
                [0.0, -r * 0.45, 0.015 * k],
            );
        }
    }
    w.put(&art, at, astern());

    // The frame: a moulding from the taffrail down both edges and across the
    // foot, and the carved taffrail with a horn at either corner.
    let deep = hb * hull.section;
    let cap = l * TAFFRAIL;
    let z = face + 0.002 * k;
    for side in [-1.0f32, 1.0] {
        let edge = [
            Vec3::new(side * hb * 1.010, sh + cap, z),
            Vec3::new(side * hb * 0.985, sh, z),
            Vec3::new(side * hb * 0.485, sh - deep * 0.98, z),
        ];
        w.line(f.p.ring, &edge, 0.0105 * k);
        let horn: Vec<[f32; 4]> = [
            [hb * 0.60, 0.004, 0.016],
            [hb * 0.92, 0.014, 0.018],
            [hb * 1.06, 0.040, 0.015],
            [hb * 1.05, 0.072, 0.010],
        ]
        .iter()
        .map(|[x, up, r]| [side * x, sh + cap + up * l * 0.8, z + 0.012 * k, r * k])
        .collect();
        w.cane(f.p.rail, &horn);
        let [x, y, z, _] = horn[3];
        w.drum(
            f.p.ring,
            [0.016 * k, 0.026 * k],
            [x, y, z],
            along(Vec3::Y),
            0.0,
        );
    }
    w.rod(
        f.p.ring,
        [-hb * 0.49, sh - deep * 0.98, z],
        [hb * 0.49, sh - deep * 0.98, z],
        0.0105 * k,
        0.0,
    )
    .block(
        f.p.rail,
        [hb * 1.96, 0.030 * k, 0.050 * k],
        [0.0, sh + cap, t - 0.004 * k],
    );
}

/// The stern cabin's lit windows on her QUARTERS, two a side on the flared
/// topsides abreast the poop, a hand under the sheer, each behind a lattice -
/// the chase camera sees the near quarter's, and the transom is left to the
/// painting. Lit bands, no glass.
pub(super) fn quarter_windows(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, c, l, k) = (f.hull, f.c, f.hull.loa, f.k);
    let [long, high] = [l * 0.054, l * 0.032];
    // The stern cabin's light, on the centreline amid its windows (#1924),
    // lit from the first of them.
    let zm = WINDOWS_ZF.iter().sum::<f32>() / WINDOWS_ZF.len() as f32 * l;
    for (i, zf) in WINDOWS_ZF.into_iter().enumerate() {
        let z = zf * l;
        for side in [-1.0f32, 1.0] {
            let (p, n) = side_point(hull, z, 0.34, side);
            let pane = prim(
                cuboid(
                    [dim(high), dim(l * 0.004 + 0.004), dim(long)],
                    c.window.clone(),
                ),
                (p - n * l * 0.0015).to_array(),
                faced(n, Vec3::Z),
            );
            kids.push(if i == 0 && side < 0.0 {
                lights::cabin(pane, [0.0, p.y, zm])
            } else {
                pane
            });
            let out = n;
            let up = out.cross(Vec3::Z).normalize() * out.cross(Vec3::Z).y.signum();
            let ahead = up.cross(out) * up.cross(out).z.signum();
            let on = |a: f32, b: f32| p + ahead * a + up * b + out * 0.007 * k;
            let (a, b) = (long * 0.5, high * 0.5);
            for (e, wide) in [
                (-1.0f32, 0.016f32),
                (1.0, 0.016),
                (-0.34, 0.007),
                (0.34, 0.007),
            ] {
                let ends = [on(a * e, -b - 0.008 * k), on(a * e, b + 0.008 * k)];
                w.strip(f.p.rail, ends, [wide * k, 0.016 * k], out);
            }
            for (e, wide) in [(-1.0f32, 0.016f32), (1.0, 0.022), (0.0, 0.007)] {
                let ends = [on(-a - 0.010 * k, b * e), on(a + 0.010 * k, b * e)];
                w.strip(f.p.rail, ends, [wide * k, 0.019 * k], out);
            }
        }
    }
}
