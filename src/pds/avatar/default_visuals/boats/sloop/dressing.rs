//! What a sloop wears and is worked with: her ground tackle and fenders, the
//! figure of her mood on transom, bows and mainsail, her lamp, and what a
//! hard life has left on her.
//!
//! | tier     | adds                                                        |
//! |----------|-------------------------------------------------------------|
//! | every    | anchor, warp, bitts, cleats, bobstay, fenders; the figure on transom and bows |
//! | Adorned  | the figure on the mainsail, a scroll at the stem, a lamp on the quarter |
//! | Ornate   | gilding, and the lamp burns                                 |
//! | Worn     | a few patches on the mainsail                               |
//! | Battered | more of them, a tarp lashed over the coachroof, two cans, and a fender lost |
//!
//! At 109 px a metre a ball on a post is a pixel and a grime pattern is a
//! smear, so every one of these is a shape or a colour that can be told from
//! the chase camera, and what cannot be told is drawn once for the player who
//! walks up to her.

use bevy::math::{Mat3, Quat, Vec3};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::common::{cylinder, prim};
use super::super::super::craftwork::{
    UPRIGHT, Work, along, device, fp4, lamp, ropework, sail::Sail, stock,
};
use super::super::dim;
use super::Fit;
use super::hull::{has_transom, on_deck, on_transom, outward, skin, toe_rail};

/// Sub-stream salt of where a sail is patched.
const PATCH_SALT: u64 = 0x9A7C_5E17_9A7C_5E17;

/// The turn that shows a flat drawing on a face that looks `out`.
fn shown(out: Vec3) -> Quat {
    let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
    Quat::from_mat3(&Mat3::from_cols(up.cross(out), up, out))
}

/// Anchor and warp on the fore deck, the bitts, the bobstay, cleats and the
/// toe rail.
pub(super) fn ground_tackle(w: &mut Work, f: &Fit) {
    let (hull, k, loa) = (f.hull, f.k, f.hull.loa);
    let bright = f.p.bright;
    toe_rail(w, hull, bright, k);
    let at = on_deck(hull, -0.055 * k, 0.335 * loa);
    w.put(
        &ropework::anchor(k),
        at + Vec3::Y * 0.004 * k,
        Quat::from_rotation_y(0.35) * Quat::from_rotation_x(-0.05),
    )
    .put(
        &ropework::coil(0.070 * k, k),
        on_deck(hull, 0.100 * k, 0.268 * loa) - Vec3::Y * 0.002 * k,
        Quat::IDENTITY,
    );
    // The bitts at the heel of the bowsprit and the iron that gammons it.
    let heel = on_deck(hull, 0.034 * k, 0.418 * loa);
    for side in [-1.0f32, 1.0] {
        w.block(
            bright,
            [0.026 * k, 0.086 * k, 0.026 * k],
            [side * heel.x, heel.y + 0.036 * k, heel.z],
        );
    }
    w.block(
        bright,
        [0.13 * k, 0.020 * k, 0.022 * k],
        [0.0, heel.y + 0.052 * k, heel.z],
    );
    let [_, stem_y, stem_z] = hull.bow_fitting();
    w.drum(
        stock::IRON,
        [0.032 * k, 0.026 * k],
        [0.0, stem_y + 0.006 * k, stem_z - 0.010 * k],
        along(Vec3::new(0.0, 0.1, 1.0)),
        0.0,
    );
    // The bobstay, from the bowsprit's end to the forefoot.
    let low = 0.482 * loa;
    let forefoot = Vec3::new(0.0, hull.keel_at(low) + 0.024 * k, low);
    w.line(
        stock::IRON,
        &[f.rig.bobstay() - Vec3::Y * 0.004 * k, forefoot],
        0.0055 * k,
    );
    for zf in [-0.455f32, 0.385] {
        for side in [-1.0f32, 1.0] {
            let z = zf * loa;
            let x = side * (hull.half_beam_at(z) * 0.70).max(0.045 * k);
            w.put(&ropework::cleat(k), on_deck(hull, x, z), Quat::IDENTITY);
        }
    }
}

/// Fenders hung over the side, two a side where she has lost none.
pub(super) fn fenders(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    for (zf, side) in [
        (-0.02f32, 1.0f32),
        (-0.02, -1.0),
        (-0.30, 1.0),
        (-0.30, -1.0),
    ] {
        if f.wear == WearTier::Battered && zf < -0.1 && side > 0.0 {
            continue;
        }
        let z = zf * hull.loa;
        let half = hull.half_beam_at(z);
        let y = hull.sheer_z(z);
        let from = Vec3::new(side * (half - 0.020 * k), y + 0.020 * k, z);
        let over = Vec3::new(side * (half + 0.030 * k), y + 0.004 * k, z);
        let at = skin(hull, z, 0.46, side) + outward(hull, z, 0.46, side) * 0.024 * k;
        let up = skin(hull, z, 0.30, side) - skin(hull, z, 0.62, side);
        w.put(
            &ropework::fender(f.p.trim, from, over, at, up, k),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    }
}

/// The figure of her mood where a boat wears one: either side of her rudder
/// and on her bows.
pub(super) fn figures(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let mood = f.kit.mood;
    if has_transom(hull) {
        let s = hull.stations()[0];
        let r = s.half_beam;
        let one = device::figure(mood, f.p.gilt, r * 0.21);
        for side in [-1.0f32, 1.0] {
            let (at, out) = on_transom(hull, side * r * 0.47, s.sheer - r * 0.42);
            w.put(&one, at + out * 0.003 * k, shown(out));
        }
        // A carved board under her taffrail, with nothing written on it.
        let (board, out) = on_transom(hull, 0.0, s.sheer - 0.040 * k);
        w.block_turned(
            f.p.tar,
            [r * 1.5, 0.030 * k, 0.012 * k],
            (board + out * 0.003 * k).to_array(),
            fp4(shown(out)),
        );
        for x in [-0.72f32, 0.72] {
            w.drum(
                f.p.gilt,
                [0.013 * k, 0.018 * k],
                (board + out * 0.003 * k + Vec3::X * x * r).to_array(),
                along(out),
                0.0,
            );
        }
    }
    // On the bows she is round both ways, so there it is laid on piece by
    // piece, all of it within the one strake: a lap through it would sink a
    // half of it.
    let z = 0.375 * hull.loa;
    let deep = hull.half_beam_at(z) * hull.section;
    let half = (0.056 * k).min(deep * 0.160);
    for side in [-1.0f32, 1.0] {
        let on = |[across, up]: [f32; 2]| {
            let z = z - across * side;
            let theta = 0.298 - up / deep;
            let out = outward(hull, z, theta, side);
            (skin(hull, z, theta, side) + out * 0.003, out)
        };
        let one = device::laid(mood, f.p.bow, half, on);
        w.put(&one, Vec3::ZERO, Quat::IDENTITY);
    }
}

/// The same on both sides of the mainsail, amid the cloth and over the reefs.
pub(super) fn sail_figure(w: &mut Work, f: &Fit, main: &Sail) {
    let (half, up, aft) = if main.throat() < 1.0 {
        (0.235, 0.50, 0.50)
    } else {
        (0.215, 0.44, 0.47)
    };
    let paint = main.painted(f.kit.mood, f.p.mark, half * f.k, up, aft);
    w.put(&paint, Vec3::ZERO, Quat::IDENTITY);
}

/// A scroll carved at the stem, under the bowsprit.
pub(super) fn scroll(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let [_, stem_y, stem_z] = hull.bow_fitting();
    let eye = Vec3::new(0.0, stem_y - 0.058 * k, stem_z + 0.040 * k);
    let mut run = vec![
        Vec3::new(0.0, stem_y - 0.180 * k, stem_z - 0.030 * k),
        Vec3::new(0.0, stem_y - 0.115 * k, stem_z + 0.012 * k),
    ];
    run.extend((0..8).map(|i| {
        let a = -1.35 + i as f32 * 0.80;
        let r = 0.034 * k * (1.0 - 0.10 * i as f32);
        eye + Vec3::new(0.0, a.sin(), a.cos()) * r
    }));
    for (i, pair) in run.windows(2).enumerate() {
        // Broad where it leaves the stem and fine at the eye, each a hair
        // off its neighbours or their faces would flicker.
        let wide = (0.026 - 0.0012 * i as f32 - 0.002 * (i % 2) as f32) * k;
        let run = pair[1] - pair[0];
        w.strip(
            f.p.bow,
            [pair[0], pair[1] + run * 0.12],
            [wide, 0.013 * k],
            run.cross(Vec3::X),
        );
    }
}

/// Her lamp, on a post on the starboard quarter - off the centreline, because
/// the tiller sweeps the middle of that deck. On an Ornate boat it burns: her
/// stern light, white astern (#1924).
pub(super) fn quarter_lamp(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let z = -0.468 * hull.loa;
    let x = -(hull.half_beam_at(z) - 0.050 * k).max(0.030 * k);
    let foot = on_deck(hull, x, z);
    let top = foot + Vec3::Y * 0.205 * k;
    let flame = top + Vec3::Y * 0.045 * k;
    // Blacked like the inside of the companionway, whose book she goes in.
    let coats = [stock::SHADE, stock::BRASS, f.p.roof];
    let post = [foot - Vec3::Y * 0.004 * k, top + Vec3::Y * 0.006 * k];
    w.line(stock::SHADE, &post, 0.006 * k).put(
        &lamp::housing(f.kit.mood, coats).scaled(k),
        flame,
        Quat::IDENTITY,
    );
    let [wide, high] = lamp::FLAME.map(|v| v * k);
    if f.ornateness == OrnatenessTier::Ornate {
        let glass = cylinder(dim(wide / 2.0), dim(high), 8, f.c.window.clone());
        kids.push(lights::running(prim(glass, flame.to_array(), UPRIGHT)));
    } else {
        w.drum(
            f.p.glass,
            [wide / 2.0, high],
            flame.to_array(),
            UPRIGHT,
            0.0,
        );
    }
}

/// What a hard life leaves: patches on the mainsail, and on a Battered boat a
/// tarp lashed over the fore end of the coachroof and two cans beside the
/// cockpit.
pub(super) fn mended(w: &mut Work, f: &Fit, main: &Sail) {
    let k = f.k;
    let n = match f.wear {
        WearTier::Pristine => return,
        WearTier::Worn => 2,
        WearTier::Battered => 5,
    };
    let mut rng = ChaCha8Rng::seed_from_u64(f.seed ^ PATCH_SALT);
    let roll = || (rng.next_u32() >> 8) as f32 / (1 << 24) as f32;
    let cloths = [f.p.tarp, stock::LIME];
    w.put(
        &main.patched(&cloths, n, 0.135 * k, roll),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    if f.wear < WearTier::Battered {
        return;
    }
    // Three flats of cloth over the camber, a rope across each end.
    let [a, b] = [0.60f32, 0.90];
    let half = [a, b].map(|t| f.house.half_roof(t));
    let across = [-1.03f32, -0.55, 0.0, 0.55, 1.03];
    let on = |t: f32, half: f32, x: f32, off: f32| {
        f.house.roof(x.clamp(-1.0, 1.0) * half, t)
            + Vec3::new((x - x.clamp(-1.0, 1.0)) * half, off, 0.0)
    };
    for x in across.windows(2) {
        let [p, q] = [x[0], x[1]]
            .map(|x| (on(a, half[0], x, 0.006 * k) + on(b, half[1], x, 0.006 * k)) / 2.0);
        let long = on(b, half[1], 0.0, 0.0).z - on(a, half[0], 0.0, 0.0).z;
        w.strip(f.p.tarp, [p, q], [long, 0.010 * k], Vec3::Y);
    }
    for (t, half) in [(a + 0.04, half[0]), (b - 0.04, half[1])] {
        let lash: Vec<Vec3> = across
            .iter()
            .map(|&x| on(t, half * 0.99, x, 0.014 * k))
            .collect();
        w.line(stock::HEMP, &lash, 0.005 * k);
    }
    for (side, zf) in [(1.0f32, -0.300f32), (-1.0, -0.375)] {
        let z = zf * f.hull.loa;
        let deck = 2.0 * f.hull.half_beam * super::hull::SIDE_DECK;
        let x = side * (f.hull.half_beam_at(z) * super::hull::DECK_INSET - deck * 0.5);
        let at = Vec3::new(x, super::hull::deck_y(f.hull, z), z);
        let mut can = Work::new();
        can.block(
            stock::IRON,
            [0.060 * k, 0.110 * k, 0.090 * k],
            [0.0, 0.062 * k, 0.0],
        )
        .block(
            stock::IRON,
            [0.018 * k, 0.026 * k, 0.060 * k],
            [0.0, 0.126 * k, 0.0],
        )
        .drum(
            stock::IRON,
            [0.011 * k, 0.024 * k],
            [0.0, 0.124 * k, 0.034 * k],
            UPRIGHT,
            0.0,
        );
        w.put(&can, at, Quat::from_rotation_y(0.2 * side));
    }
}
