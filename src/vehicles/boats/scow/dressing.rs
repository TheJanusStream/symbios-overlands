//! The scow's wear ladder, on the deck and the gear, never the topsides -
//! from the chase camera they roll away under the deck edge (#1365). Worn: a
//! quadrant of the foredeck re-laid in pale new boards. Battered: that, a
//! patch of tarred felt over half the roof, a weathered tarp thrown over the
//! load, and - in the parts that draw them - the stovepipe knocked askew and
//! one paddle board gone from the stern wheel. From Adorned on she hangs out
//! her washing.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;

use super::super::super::craftwork::{Work, load, stock};
use super::super::ScowColours;
use super::super::profile::HullProfile;
use super::super::shape::{DECK_CROWN, PATCH_CUT, run_z, sweep};
use super::cargo::Hold;
use super::house::House;
use super::{Fit, hold_z};

/// Worn: a quadrant of the foredeck re-laid in new pale boards, a hair proud
/// of the deck.
pub(super) fn deck_patch(kids: &mut Vec<Generator>, hull: &HullProfile, c: &ScowColours) {
    let l = hull.loa;
    let zf = hold_z(hull).1;
    let pts: Vec<_> = run_z(hull, zf + l * 0.03, zf + l * 0.12)
        .into_iter()
        .map(|z| {
            (
                [0.0, hull.sheer_z(z) - l * 0.002 + l * 0.0015, z],
                hull.half_beam_at(z) * 0.985,
            )
        })
        .collect();
    kids.push(sweep(
        &pts,
        8,
        [1.0, DECK_CROWN * 1.02, 1.0],
        PATCH_CUT,
        &c.patch,
        0.0,
    ));
}

/// Battered: a patch of tarred felt over half the barrel roof.
pub(super) fn roof_patch(
    kids: &mut Vec<Generator>,
    hull: &HullProfile,
    c: &ScowColours,
    h: &House,
) {
    let l = hull.loa;
    let eave = h.top - l * 0.002;
    let r = h.roof_r * 1.012;
    kids.push(sweep(
        &[
            ([0.0, eave, h.za + h.ln * 0.10], r),
            ([0.0, eave, h.za + h.ln * 0.55], r),
        ],
        12,
        [1.0, h.roof_s * 1.02, 1.0],
        [0.25, 0.5],
        &c.felt,
        0.0,
    ));
}

/// Battered: a weathered tarp thrown over the after half of the load - a
/// cloth ON the stack, not a vault over the hold (a gunwale-to-gunwale tarp
/// is a covered wagon): an upper half-pipe whose flat underside lies halfway
/// up the stack and whose crown clears its `top`, so the lower courses show
/// under its hem, and whose ends taper so it rounds down over the stack.
pub(super) fn tarp_over(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, hold: &Hold, top: f32) {
    let (l, c, k) = (f.hull.loa, f.c, f.k);
    let (z0, z1) = (hold.at(0.0, 0.0)[2], hold.at(0.60, 0.0)[2]);
    let base = hold.y + (top - hold.y) * 0.5;
    let r = hold.w * 0.97;
    let s = (top + l * 0.018 - base) / r;
    kids.push(sweep(
        &[
            ([0.0, base, z0], r * 0.78),
            ([0.0, base, (z0 + z1) * 0.5], r),
            ([0.0, base, z1], r * 0.78),
        ],
        12,
        [1.0, s, 1.0],
        [0.0, 0.5],
        &c.tarp,
        0.0,
    ));
    // Two ropes over it, made fast to the hold's ribs.
    for t in [0.28f32, 0.72] {
        let z = z0 + (z1 - z0) * t;
        let grow = r * (0.78 + 0.22 * (1.0 - (2.0 * t - 1.0).abs())) * 1.035;
        let run: Vec<Vec3> = (0..=8)
            .map(|i| {
                let a = PI * i as f32 / 8.0;
                Vec3::new(grow * a.cos(), base + s * grow * a.sin(), z)
            })
            .collect();
        w.line(stock::HEMP, &run, 0.0055 * k);
        for side in [0usize, 8] {
            let foot = run[side] - Vec3::Y * 0.05 * k;
            let head = run[side] + Vec3::Y * 0.012 * k;
            w.line(stock::HEMP, &[head, foot], 0.0050 * k);
        }
    }
}

/// Adorned: her washing, from the stovepipe to a pole on her port quarter.
pub(super) fn washing(w: &mut Work, f: &Fit, lean: f32) {
    let (hull, k) = (f.hull, f.k);
    let z = hull.transom_z() + 0.085 * k;
    let x = -hull.half_beam_at(z) * 0.80;
    let foot = f.deck(x, z);
    let head = foot + Vec3::new(-0.01 * k, 0.60 * k, -0.02 * k);
    w.rod(
        f.p.wood,
        (foot - Vec3::Y * 0.024 * k).to_array(),
        (head + Vec3::Y * 0.03 * k).to_array(),
        0.0095 * k,
        0.2,
    );
    let [px, py, pz] = f.house.stovepipe_top(hull, lean);
    let pipe = Vec3::new(px, py - 0.085 * k, pz);
    w.put(
        &load::washing(head, pipe, 1.0, k),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
}
