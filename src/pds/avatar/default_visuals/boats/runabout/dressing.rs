//! The runabout's ladder of secondary masses by ornateness and wear (#1372):
//! the pieces more than one variant carries. Each is a MASS that reads at
//! play distance, and each wear mark is on a DECK, because at the chase
//! camera's 22.9 degree down-angle a boat's topsides roll away under her deck
//! edge - a primer patch on the topsides was drawn three times in phase 1
//! and never showed (#1365's lesson, rendered again).

use bevy::math::Vec3;

use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::machine_loads::band;
use super::super::super::craftwork::{Coat, flag, stock};
use super::super::RunaboutColours;
use super::super::profile::HullProfile;
use super::hull::{DECK_CROWN, UPRIGHT, line, panel, run_z, sole_depth, sweep};
use super::trim::lashed;
use super::{Fit, Pens};

/// The primer panel's angular band on the deck's UPPER half-pipe: one
/// quadrant, the centreline to just inside the deck edge - on the side the
/// chase camera sees after the travel yaw (checked by render).
const PRIMER_CUT: [f32; 2] = [0.25, 0.49];

/// A pennant on a raked chrome staff at the transom - the launch's Adorned
/// mark.
pub(super) fn flagstaff(kids: &mut Vec<Generator>, hull: &HullProfile, c: &RunaboutColours) {
    let l = hull.loa;
    let t = hull.transom_z();
    let y = hull.sheer_z(t);
    let top = [0.0, y + l * 0.16, t - l * 0.04];
    kids.push(line(
        &[
            ([0.0, y - l * 0.004, t + l * 0.012], l * 0.0055),
            (top, l * 0.0045),
        ],
        6,
        &c.chrome,
    ));
    kids.push(flag::pennant(
        Coat::like(&c.flag),
        Vec3::new(0.0, top[1] - l * 0.020, top[2] + l * 0.004),
        [l * 0.075, l * 0.042],
    ));
}

/// A canvas canopy on two chrome hoops over the cockpit from `za` to `zf` -
/// the Ornate launch's big mass - striped, and scalloped all round.
pub(super) fn surrey_top(kids: &mut Vec<Generator>, w: &mut Pens, f: &Fit, (za, zf): (f32, f32)) {
    let (hull, c) = (f.hull, f.c);
    let l = hull.loa;
    let h = l * 0.25;
    let r = l * 0.0055;
    let mut hoops = [(0.0f32, 0.0f32, 0.0f32); 2];
    for (i, z) in [zf - l * 0.045, za + l * 0.015].into_iter().enumerate() {
        let hb = hull.half_beam_at(z) * 0.94;
        let y = hull.sheer_z(z);
        kids.push(line(
            &[
                ([-hb, y - l * 0.004, z], r),
                ([-hb * 0.97, y + h, z], r),
                ([0.0, y + h + l * 0.020, z], r),
                ([hb * 0.97, y + h, z], r),
                ([hb, y - l * 0.004, z], r),
            ],
            8,
            &c.chrome,
        ));
        hoops[i] = (z, hb, y + h);
    }
    let [(z1, hb1, y1), (z2, hb2, y2)] = hoops;
    let over = l * 0.03;
    let canopy = [
        ([0.0, y2 + l * 0.004, z2 - over], hb2 * 1.02),
        (
            [0.0, (y1 + y2) * 0.5 + l * 0.004, (z1 + z2) * 0.5],
            (hb1 + hb2) * 0.51,
        ),
        ([0.0, y1 + l * 0.004, z1 + over], hb1 * 1.02),
    ];
    kids.push(sweep(
        &canopy,
        12,
        [1.0, 0.16, 1.0],
        [0.0, 0.5],
        &c.canvas,
        0.0,
    ));
    // The cloth over the hoops, from its after edge (0) to its forward one.
    let (from, to) = (z2 - over, z1 + over);
    let cloth = |t: f32, x: f32| {
        let r = (hb2 + (hb1 - hb2) * t) * 1.02;
        let y = y2 + (y1 - y2) * t + l * 0.004;
        let up = 0.16 * (1.0 - x * x).max(0.0).sqrt();
        Vec3::new(r * x, y + r * up, from + (to - from) * t)
    };
    let other = f.p.accent.clear_of(Coat::like(&c.canvas), stock::LIME);
    let w = &mut w.trim;
    for x in [-0.72f32, -0.36, 0.0, 0.36, 0.72] {
        let out = Vec3::new(0.16 * x / (1.0 - x * x).sqrt(), 1.0, 0.0).normalize();
        let run: Vec<(Vec3, Vec3)> = (0..=2)
            .map(|i| (cloth(i as f32 / 2.0, x) + out * 0.002, out))
            .collect();
        band(w, other, &run, [0.066 * f.k, 0.006]);
    }
    // Scallops, in turn of the two.
    let own = Coat::like(&c.canvas);
    let drop = 0.052 * f.k;
    // The bolt rope they are sewn to, along the cloth's sides.
    for x in [-1.0f32, 1.0] {
        w.bar(
            own,
            cloth(0.004, x).to_array(),
            cloth(0.996, x).to_array(),
            0.012 * f.k,
        );
    }
    let mut hem = |a: Vec3, b: Vec3, n: usize| {
        for i in 0..n {
            let [p, q] = [i, i + 1].map(|j| a.lerp(b, j as f32 / n as f32) + Vec3::Y * 0.012);
            // Each a hair wide, or the grammar's rounding opens the joints.
            let half = (q - p) * 0.515;
            let [p, q] = [(p + q) / 2.0 - half, (p + q) / 2.0 + half];
            let mut c = vec![q, p];
            c.extend((1..4).map(|j| {
                let t = std::f32::consts::PI * j as f32 / 4.0;
                (p + q) / 2.0 - half * t.cos() - Vec3::Y * drop * t.sin().powf(0.7)
            }));
            let out = half.cross(Vec3::Y);
            super::super::super::craftwork::machine_loads::pane(
                w,
                if i % 2 == 0 { other } else { own },
                &c,
                out,
                0.0,
            );
        }
    };
    for x in [-1.0f32, 1.0] {
        hem(cloth(0.0, x), cloth(1.0, x), 9);
    }
    for t in [0.0f32, 1.0] {
        // Along the cloth's own arch, a pair of scallops a stretch.
        for i in 0..4 {
            let [a, b] = [i, i + 1].map(|j| {
                // Within the cloth's flat end by a hair.
                cloth(t, (j as f32 / 2.0 - 1.0) * 0.999) + Vec3::Z * (0.5 - t) * 0.006
            });
            hem(a, b, 2);
        }
    }
}

/// A replaced foredeck panel in grey primer: one quadrant of the crowned
/// deck's own sweep from `z0` to `z1`, a hair proud of it.
fn primer_panel(hull: &HullProfile, c: &RunaboutColours, z0: f32, z1: f32) -> Generator {
    let l = hull.loa;
    let pts: Vec<_> = run_z(hull, z0, z1)
        .into_iter()
        .map(|z| {
            (
                [0.0, hull.sheer_z(z) - l * 0.002 + l * 0.0015, z],
                hull.half_beam_at(z) * 0.985,
            )
        })
        .collect();
    sweep(
        &pts,
        8,
        [1.0, DECK_CROWN * 1.02, 1.0],
        PRIMER_CUT,
        &c.primer,
        0.0,
    )
}

/// Where the engine hatch a tarp is lashed over lies: its centre, its length
/// and the height of its top.
pub(super) struct Hatch {
    pub(super) z: f32,
    pub(super) len: f32,
    pub(super) top: f32,
}

/// The monohull wear ladder. Worn: a primer panel let into the foredeck.
/// Battered: that, a tarp lashed over the engine hatch, and a fuel can in the
/// cockpit. Returns the top of what lies aft - the hatch, or the tarp on it.
pub(super) fn wear_ladder(
    kids: &mut Vec<Generator>,
    w: &mut Pens,
    f: &Fit,
    (za, zf): (f32, f32),
    hatch: &Hatch,
) -> f32 {
    let (hull, c, wear) = (f.hull, f.c, f.ctx.wear);
    let l = hull.loa;
    if matches!(wear, WearTier::Worn | WearTier::Battered) {
        kids.push(primer_panel(hull, c, 0.14 * l, 0.34 * l));
    }
    if wear != WearTier::Battered {
        return hatch.top;
    }
    let hb = hull.half_beam_at(hatch.z);
    let tarp = [
        (
            [0.0, hatch.top - l * 0.012, hatch.z - hatch.len * 0.55],
            hb * 0.58,
        ),
        ([0.0, hatch.top - l * 0.004, hatch.z], hb * 0.66),
        (
            [0.0, hatch.top - l * 0.012, hatch.z + hatch.len * 0.45],
            hb * 0.58,
        ),
    ];
    kids.push(sweep(&tarp, 10, [1.0, 0.30, 1.0], [0.0, 0.5], &c.tarp, 0.0));
    let over = |t: f32, x: f32| {
        let bulge = 1.0 - t * t;
        let r = hb * (0.58 + 0.08 * bulge);
        let y = hatch.top - l * (0.012 - 0.008 * bulge);
        let z = hatch.z + hatch.len * if t < 0.0 { 0.55 * t } else { 0.45 * t };
        Vec3::new(r * x, y + 0.30 * r * (1.0 - x * x).max(0.0).sqrt(), z)
    };
    lashed(&mut w.trim, &over, &[-0.62, 0.58], f.k);
    let z = za + l * 0.12;
    let x = hull.half_beam_at(z) * 0.52;
    let can = l * 0.050;
    let sole = hull.sheer_z((za + zf) * 0.5) - sole_depth(hull);
    kids.push(panel(
        [can * 0.55, can * 1.2, can * 0.95],
        &c.can,
        [x, sole + can * 0.6, z],
        UPRIGHT,
        l * 0.004,
    ));
    over(0.0, 0.0).y
}
