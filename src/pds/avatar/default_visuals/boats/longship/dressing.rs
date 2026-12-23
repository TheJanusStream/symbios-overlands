//! What she is steered, rowed and slept with: the steering oar that IS her
//! draft, the crew's tent aft, a galley's ram and bank of oars.
//!
//! | tier     | adds                                                          |
//! |----------|---------------------------------------------------------------|
//! | every    | posts, shields, benches, the striped sail, the vane            |
//! | Adorned  | a beast on her stem ([`posts`](super::posts)), a figure on the sail, the tent |
//! | Ornate   | gilding, and a banner at the masthead                          |
//! | Worn     | patches on the sail                                            |
//! | Battered | more of them, and one bare shield in the row                   |
//!
//! The steering oar is on the starboard quarter, and her blade's foot is
//! minus the derived draft by construction - the profile's allowance IS its
//! depth under the canoe body - so her hover clears her lowest part.

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::{Work, along, coarse, fp4, stock};
use super::super::MIN_DIM;
use super::super::profile::HullProfile;
use super::super::shape::{flat_sweep, line};
use super::Fit;
use super::hull::{depth_at, on_floor, row_stations};

/// The steering oar's station and the chord of her blade, over the length.
const STEER_ZF: f32 = -0.400;
const STEER_CHORD: f32 = 0.105;

/// The tent's after and fore ends, over the length: over her after quarter,
/// abaft what she carries.
pub(super) const TENT: [f32; 2] = [-0.395, -0.195];

/// The galley's ram: how far she reaches past her forefoot, over the length.
const RAM_L: f32 = 0.135;

/// The galley's bank of oars, centre to centre over the length.
const BANK_PITCH: f32 = 0.0815;

/// Her lowest point (m, under her waterline): the steering oar's blade foot.
pub(super) fn blade_foot(hull: &HullProfile) -> f32 {
    -hull.draft
}

/// The steering oar: a stock over the gunwale in its withy, a carved tiller
/// inboard, and a broad blade abaft the stock whose foot is her draft.
pub(super) fn steering_oar(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, c, k) = (f.hull, f.c, f.k);
    let l = hull.loa;
    let z = STEER_ZF * l;
    let hw = hull.half_beam_at(z) * 0.97;
    let foot = blade_foot(hull);
    let ch = l * STEER_CHORD;
    let head = [hw + l * 0.018, hull.sheer_z(z) + l * 0.060, z];
    let heel = [hw + l * 0.050, foot + ch * 0.20, z - l * 0.026];
    kids.push(line(&[(head, l * 0.0088), (heel, l * 0.0070)], 6, &c.oar));
    let pts: Vec<([f32; 3], f32)> = (0..4)
        .map(|i| {
            let t = 0.42 + 0.58 * i as f32 / 3.0;
            let p: [f32; 3] = std::array::from_fn(|n| head[n] + (heel[n] - head[n]) * t);
            let w = (ch * (0.42 + 0.58 * (std::f32::consts::PI * (t * 1.10).min(1.0)).sin()) * 0.5)
                .max(l * 0.006);
            ([p[0], p[1].max(foot + w), p[2] - ch * 0.40], w)
        })
        .collect();
    let widest = pts.iter().map(|&(_, r)| r).fold(0.0f32, f32::max);
    let blade = flat_sweep(
        &pts,
        12,
        0,
        l * 0.0068 / widest,
        &c.blade,
        [head[0] + l * 0.016, 0.0, 0.0],
    );
    kids.push(coarse(blade, 4));
    // The tiller, a serpent's neck with a knob, and the withy.
    let head = Vec3::from(head);
    let way = |x: f32, y: f32, z: f32| head + Vec3::new(-x * (head.x - 0.02 * k), y * k, z * k);
    let tiller = [
        way(0.0, -0.022, 0.0),
        way(0.35, -0.002, 0.030),
        way(0.68, 0.012, 0.075),
        way(0.92, 0.030, 0.115),
    ];
    w.line(f.p.pale, &tiller, 0.0115 * k).drum(
        f.p.gilt,
        [0.019 * k, 0.034 * k],
        tiller[3].to_array(),
        along(tiller[3] - tiller[2]),
        0.35,
    );
    let down = (Vec3::from(heel) - head).normalize();
    for (t, coat, r) in [
        (0.0f32, f.p.gilt, 0.031f32),
        (0.075, f.p.rope, 0.032),
        (0.095, f.p.rope, 0.031),
        (0.115, f.p.rope, 0.032),
    ] {
        let at = head + down * t * k;
        w.drum(coat, [r * k, 0.017 * k], at.to_array(), along(down), 0.0);
    }
    // The block it rocks on, from the rail out to the stock, on a knee that
    // stands over her gunwale.
    let at = head + down * 0.095 * k;
    let sheer = hull.sheer_z(z) - 0.030 * k;
    w.block(
        f.p.dark,
        [0.044 * k, at.y - sheer, 0.056 * k],
        [hull.half_beam_at(z) - 0.004 * k, (at.y + sheer) / 2.0, z],
    );
    let rail = Vec3::new(hull.half_beam_at(z) - 0.012 * k, at.y, z);
    w.strip(f.p.dark, [rail, at], [0.060 * k, 0.045 * k], Vec3::Y);
}

/// The crew's tent over her after quarter, from Adorned on: crossed boards at
/// either end with carved heads, a ridge pole, and striped wool to the
/// gunwales, open at the ends. Under it lie furs to sleep on.
pub(super) fn tent(w: &mut Work, f: &Fit) {
    if f.ornateness == OrnatenessTier::Plain {
        return;
    }
    let (hull, k, l) = (f.hull, f.k, f.hull.loa);
    let [za, zb] = TENT.map(|z| z * l);
    let half = hull.half_beam_at(za * 0.72 + zb * 0.28) * 1.02;
    let eave = hull.sheer_z(za) + 0.012 * k;
    let ridge = eave + half * 1.12;
    let point = |side: f32, t: f32, z: f32| {
        // From the ridge (0) to the eave (1), with a little sag.
        let sag = 0.055 * half * (std::f32::consts::PI * t).sin();
        Vec3::new(side * half * t, ridge + (eave - ridge) * t - sag, z)
    };
    const STRIPES: usize = 7;
    let wide = (zb - za) / STRIPES as f32;
    for i in 0..STRIPES {
        let coat = if i % 2 == 1 { f.p.stripe } else { f.p.tent };
        let z = za + wide * (i as f32 + 0.5);
        for side in [-1.0f32, 1.0] {
            for pair in [0.0f32, 0.5, 1.0].windows(2) {
                let [a, b] = [point(side, pair[0], z), point(side, pair[1], z)];
                let over = (b - a) * 0.02;
                let face = Vec3::new(side, 1.0, 0.0);
                w.strip(coat, [a - over, b + over], [wide, 0.008], face);
            }
        }
    }
    let pole = [za - 0.050 * k, zb + 0.050 * k].map(|z| Vec3::new(0.0, ridge + 0.004 * k, z));
    w.line(f.p.oak, &pole, 0.012 * k);
    for z in [za - 0.014 * k, zb + 0.014 * k] {
        for side in [-1.0f32, 1.0] {
            // From the gunwale on one side past the ridge to a carved head.
            let foot = Vec3::new(side * hull.half_beam_at(z) * 0.96, hull.sheer_z(z), z);
            let eaves = Vec3::new(side * half * 0.99, eave, z);
            let z_off = Vec3::Z * side * 0.006 * k;
            let top = Vec3::new(0.0, ridge, z);
            let way = (top - eaves).normalize();
            let tip = top + way * 0.125 * k;
            let board = [0.034 * k, 0.012 * k];
            w.strip(
                f.p.pale,
                [eaves - way * 0.03 * k + z_off, tip + z_off],
                board,
                Vec3::Z,
            )
            .strip(f.p.pale, [foot, eaves], [0.030 * k, 0.012 * k], Vec3::Z);
            // The head looks out over the water: a brow, a jaw.
            let out = Vec3::new(-side, 0.10, 0.0).normalize();
            let snout = tip + out * 0.052 * k + z_off;
            w.strip(
                f.p.gilt,
                [tip - way * 0.012 * k + z_off, snout],
                [0.030 * k, 0.016 * k],
                Vec3::Z,
            );
        }
    }
    // A bed of furs, with a pillow for the helmsman. Her bottom climbs under
    // the tent, so the bed lies as high as its after end has room for it.
    let z = za + (zb - za) * 0.52;
    let long = 0.36 * k;
    let end = z - long * 0.5;
    let inside = hull.sheer_z(end) - super::hull::depth_at(hull, end) * super::hull::BORE * 0.74;
    let foot = on_floor(hull, 0.0, z).y.max(inside);
    let room = super::hull::room(hull, end, foot).max(0.05 * k);
    // On two boards from side to side, for the bottom has fallen away there.
    for z in [end + 0.05 * k, z + 0.10 * k] {
        let across = 2.0 * super::hull::room(hull, z, foot) + 0.012 * k;
        let board = [across, 0.022 * k, 0.045 * k];
        w.block(f.p.oak, board, [0.0, foot + 0.002 * k, z]);
    }
    w.block(
        f.p.fur,
        [room * 1.8, 0.050 * k, long],
        [0.0, foot + 0.025 * k, z],
    );
    w.block_turned(
        stock::LIME,
        [room * 1.5, 0.042 * k, 0.10 * k],
        [0.0, foot + 0.062 * k, z - 0.10 * k],
        fp4(Quat::from_rotation_x(0.2)),
    );
}

/// The galley's ram: a bronze beak off her forefoot at the waterline, broad
/// and thin, with three fins.
pub(super) fn ram(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let hull = f.hull;
    let l = hull.loa;
    let u = l * RAM_L;
    let (_aft, fwd) = hull.waterline();
    let zr = fwd - l * 0.055;
    let y0 = hull.keel_at(zr) + l * 0.008;
    let root_w = (hull.half_beam_at(zr) * 0.55).max(l * 0.014);
    let pts = [
        ([0.0, y0, zr], root_w),
        ([0.0, y0 - u * 0.04, zr + u * 0.42], u * 0.30),
        ([0.0, y0 - u * 0.07, zr + u * 0.86], u * 0.22),
        ([0.0, y0 - u * 0.08, zr + u * 1.06], u * 0.105),
    ];
    let widest = pts.iter().map(|&(_, r)| r).fold(0.0f32, f32::max);
    let thick = (l * 0.011).max(MIN_DIM * 1.1);
    let bronze = f.p.bronze.into();
    kids.push(flat_sweep(
        &pts,
        12,
        1,
        thick / (2.0 * widest),
        &bronze,
        [0.0, y0, 0.0],
    ));
    // The fins over and under it, and a wale that carries the blow aft.
    for (y, wide) in [(0.115f32, 0.34f32), (-0.105, 0.26)] {
        w.block(
            f.p.bronze,
            [wide * u, 0.016 * f.k, 0.62 * u],
            [0.0, y0 - 0.05 * u + y * u, zr + 0.60 * u],
        );
    }
    w.block(
        f.p.bronze,
        [0.030 * f.k, 0.30 * u, 0.78 * u],
        [0.0, y0 - 0.045 * u, zr + 0.58 * u],
    );
}

/// The galley's bank: oars run out through ports under the shields, blades
/// level over the water, each with its leather at the port.
pub(super) fn oars(w: &mut Work, f: &Fit) {
    let (hull, k, l) = (f.hull, f.k, f.hull.loa);
    let mut one = [Work::new(), Work::new()];
    for (side, oar) in [-1.0f32, 1.0].into_iter().zip(&mut one) {
        // From the port outward, down and a little aft.
        let way = Vec3::new(side * l * 0.115, -l * 0.034, -l * 0.085);
        let inboard = -way * 0.42;
        oar.rod(
            f.p.oak,
            inboard.to_array(),
            way.to_array(),
            0.0115 * k,
            0.25,
        );
        let dir = way.normalize();
        let [a, b] = [way - dir * 0.115 * k, way + dir * 0.004 * k];
        oar.strip(f.p.pale, [a, b], [0.052 * k, 0.009 * k], Vec3::Y)
            .strip(
                f.p.shield,
                [b - dir * 0.034 * k, b - dir * 0.004 * k],
                [0.054 * k, 0.012 * k],
                Vec3::Y,
            )
            .block_turned(
                stock::SHADE,
                [0.036 * k, 0.030 * k, 0.036 * k],
                [0.0; 3],
                along(dir),
            );
    }
    for z in row_stations(hull, BANK_PITCH) {
        // Between two shields, close under the rail.
        let z = z + 0.5 * BANK_PITCH * l * (1.0 - 2.0 * (z > 0.0) as u8 as f32);
        let deep = depth_at(hull, z);
        for (side, oar) in [-1.0f32, 1.0].into_iter().zip(&one) {
            let theta = (0.030 * l / deep).min(0.9).asin();
            let at = super::hull::outside(&f.skin, z, theta, side);
            w.put(oar, at, Quat::IDENTITY);
        }
    }
}
