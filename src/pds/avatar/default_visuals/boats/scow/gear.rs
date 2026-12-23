//! What works the scow: her stern gear - a steering sweep, or on the
//! frontier a small stern wheel - the quant pole she is poled with, the
//! samson post it rests on, and the fire drum burning on a scrap or frontier
//! scow's foredeck. Every piece reads at 12 m, and every rotated one is at
//! uniform scale.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use super::super::super::common::{quat_x, quat_z};
use super::super::super::craftwork::{Work, along, boat_loads::facet, faced, ropework, stock};
use super::super::ScowColours;
use super::super::profile::HullProfile;
use super::super::shape::{UPRIGHT, line, panel, turned};
use super::hull::{deck_y, side_point};
use super::{BITTS_ZF, FIRE_ZF, Fit};

/// The samson post's height over the foredeck, as a fraction of the length.
const POST_H: f32 = 0.050;

/// The sweep's loom runs 30 degrees down astern from its crutch.
const SWEEP_DOWN: f32 = PI / 6.0;

/// A samson post on the foredeck, the pin through it and the mooring line laid
/// down beside it.
pub(super) fn bitts(w: &mut Work, f: &Fit) {
    let (l, k) = (f.hull.loa, f.k);
    let z = BITTS_ZF * l;
    let at = f.deck(0.0, z);
    let h = l * POST_H;
    let wide = l * 0.028;
    w.block(
        f.p.post,
        [wide, h + l * 0.010, wide],
        [0.0, at.y + h * 0.5 - l * 0.004, z],
    )
    .drum(
        f.p.iron,
        [0.009 * k, wide * 2.4],
        [0.0, at.y + h * 0.52, z],
        along(Vec3::X),
        0.0,
    );
    for i in 0..2 {
        let y = at.y + h * (0.20 + 0.13 * i as f32);
        w.block(
            stock::HEMP,
            [
                wide + 0.014 * k,
                0.012 * k,
                wide + (0.014 - 0.003 * i as f32) * k,
            ],
            [0.0, y, z],
        );
    }
    let coil = f.deck(0.115 * k, z - 0.030 * k);
    w.put(
        &ropework::coil(0.060 * k, k),
        coil - Vec3::Y * 0.002 * k,
        Quat::IDENTITY,
    );
    w.line(
        stock::HEMP,
        &[
            Vec3::new(wide * 0.5, at.y + h * 0.26, z),
            f.deck(0.050 * k, z - 0.010 * k) + Vec3::Y * 0.006 * k,
            coil + Vec3::Y * 0.010 * k,
        ],
        0.006 * k,
    );
}

/// The quant pole - her propulsion, drawn - lying from the deckhouse roof to
/// the samson post, its foot shod.
pub(super) fn pole(w: &mut Work, f: &Fit) {
    let (l, h) = (f.hull.loa, f.house);
    let z1 = BITTS_ZF * l;
    let y1 = f.deck(0.0, z1).y + l * POST_H + l * 0.001;
    let z0 = h.za + h.ln * 0.2;
    let xr = h.hw * 0.62;
    let a = Vec3::new(-xr, h.roof_y(xr) + l * 0.005, z0);
    let b = Vec3::new(0.0, y1, z1 + l * 0.03);
    w.rod(f.p.wood, a.to_array(), b.to_array(), l * 0.0062, 0.0);
    let way = (b - a).normalize();
    w.rod(
        f.p.iron,
        (b - way * 0.004).to_array(),
        (b + way * l * 0.030).to_array(),
        l * 0.0072,
        0.75,
    );
    for t in [0.10f32, 0.18] {
        let p = a.lerp(b, t);
        w.drum(
            f.p.blade,
            [l * 0.0078, l * 0.016],
            p.to_array(),
            along(way),
            0.0,
        );
    }
}

/// What she lies against a quay with: old tyres on ropes where the world has
/// any, and bundles of rope where it has none.
pub(super) fn fenders(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let zs: &[f32] = if f.wear == WearTier::Battered {
        &[-0.24, 0.20]
    } else {
        &[-0.24, -0.02, 0.20]
    };
    for zf in zs {
        for side in [-1.0f32, 1.0] {
            let z = zf * hull.loa;
            let (at, out) = side_point(hull, z, 0.46, side);
            let (rim, _) = side_point(hull, z, 0.02, side);
            let up = Vec3::new(-out.y * side, out.x * side, 0.0);
            let from = rim + Vec3::new(-side * 0.022 * k, 0.014 * k, 0.0);
            let over = rim + Vec3::new(side * 0.004 * k, 0.012 * k, 0.0);
            if f.kind.modern {
                let r = 0.074 * k;
                let mut tyre = Work::new();
                tyre.annulus(f.p.tyre, [r * 0.76, r * 0.46, 0.040 * k], 12, 0.0);
                let at = at + out * 0.020 * k;
                w.set(&tyre, at.to_array(), faced(up, out));
                w.line(stock::HEMP, &[from, over, at + up * r * 0.92], 0.0050 * k);
            } else {
                let one = ropework::fender(f.p.blade, from, over, at + out * 0.022 * k, up, k);
                w.put(&one, Vec3::ZERO, Quat::IDENTITY);
            }
        }
    }
}

/// A steering sweep: a forked crutch on the transom, the loom from a handle
/// over the steering deck through its rope grommets and down astern, and a
/// painted blade in the water - the seed's accent, with two bands.
pub(super) fn sweep_oar(w: &mut Work, f: &Fit) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    let zc = hull.transom_z() + l * 0.025;
    let dy = deck_y(hull, zc, 0.0);
    let pivot = Vec3::new(0.0, dy + l * 0.075, zc);
    // The post's foot is let 2.5 % of the length under `deck_y`. That is the
    // crowned deck's top as the formula has it, but the after deck is drawn
    // lower this near the transom - its section is laid square to a path the
    // deck's own crown scale makes steep there - and the foot used to stand
    // 0.8 % under the formula and 2 cm over the deck that is drawn (#1393).
    w.bar(
        f.p.post,
        [0.0, dy - l * 0.025, zc],
        [0.0, pivot.y - l * 0.012, zc],
        l * 0.024,
    );
    for side in [-1.0f32, 1.0] {
        w.bar(
            f.p.iron,
            [side * l * 0.004, pivot.y - l * 0.020, zc],
            [side * l * 0.018, pivot.y + l * 0.018, zc],
            l * 0.007,
        );
    }
    // The loom, handle forward and blade aft, through the pivot.
    let way = Vec3::new(0.0, -SWEEP_DOWN.sin(), -SWEEP_DOWN.cos());
    let on = |along: f32| pivot + way * l * along;
    w.rod(
        f.p.wood,
        on(-0.10).to_array(),
        on(0.35).to_array(),
        l * 0.0082,
        0.12,
    )
    .rod(
        f.p.wood,
        on(-0.13).to_array(),
        on(-0.09).to_array(),
        l * 0.0064,
        0.0,
    );
    for t in [-0.014f32, 0.0, 0.014] {
        let thick = l * if t == 0.0 { 0.0118 } else { 0.0108 };
        w.drum(
            stock::HEMP,
            [thick, l * 0.0135],
            on(t).to_array(),
            along(way),
            0.0,
        );
    }
    // The blade: a board along the loom, widening to a square end.
    let flat = |a: f32, b: f32, half: [f32; 2], thick: f32, coat, w: &mut Work| {
        let (p, q) = (on(a), on(b));
        let across = way.cross(Vec3::X) * l;
        for x in [-0.5f32, 0.5] {
            let off = Vec3::X * x * thick * k;
            facet(
                w,
                coat,
                &[
                    p - across * half[0] + off,
                    q - across * half[1] + off,
                    q + across * half[1] + off,
                    p + across * half[0] + off,
                ],
            );
        }
    };
    flat(0.30, 0.345, [0.008, 0.026], 0.012, f.p.blade, w);
    flat(0.344, 0.455, [0.026, 0.032], 0.012, f.p.blade, w);
    flat(0.366, 0.380, [0.0276, 0.0284], 0.016, f.p.cream, w);
    flat(0.424, 0.438, [0.0304, 0.0312], 0.016, f.p.cream, w);
}

/// A small stern wheel on two wheel beams run aft from the quarters: an
/// axle, a hub, two iron rims (bored Lathe bands) in the seed's accent and
/// eight paddles as four boards through the axle - one board missing on a
/// battered wheel. Her bottom paddle is just in the water. Eight spokes a
/// side, and a splash board over it all.
pub(super) fn paddle_wheel(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, c, k) = (f.hull, f.c, f.k);
    let broken = f.wear == WearTier::Battered;
    let l = hull.loa;
    let t = hull.transom_z();
    let r = l * 0.085;
    let wide = hull.half_beam_at(t) * 2.0 * 0.66;
    let xb = wide * 0.5 + l * 0.012;
    let z_ax = t - r - l * 0.022;
    let y_ax = r - l * 0.022;
    let zb = t + l * 0.10;
    for side in [-1.0f32, 1.0] {
        kids.push(line(
            &[
                ([side * xb, hull.sheer_z(zb) - l * 0.004, zb], l * 0.011),
                ([side * xb, y_ax + l * 0.012, t - l * 0.01], l * 0.010),
                ([side * xb, y_ax, z_ax - r * 0.30], l * 0.010),
            ],
            8,
            &c.beam,
        ));
    }
    kids.push(line(
        &[
            ([-xb - l * 0.004, y_ax, z_ax], l * 0.0075),
            ([xb + l * 0.004, y_ax, z_ax], l * 0.0075),
        ],
        6,
        &c.iron,
    ));
    kids.push(turned(
        &[(r * 0.26, -wide * 0.30), (r * 0.26, wide * 0.30)],
        12,
        false,
        &c.iron,
        [0.0, y_ax, z_ax],
        quat_z(FRAC_PI_2),
        0.0,
    ));
    for side in [-1.0f32, 1.0] {
        kids.push(turned(
            &[(r, -l * 0.005), (r, l * 0.005)],
            20,
            false,
            &c.wheel,
            [side * wide * 0.47, y_ax, z_ax],
            quat_z(FRAC_PI_2),
            0.86,
        ));
    }
    for i in 0..4 {
        if broken && i == 1 {
            continue;
        }
        kids.push(panel(
            [wide * 0.96, 0.012, r * 1.96],
            &c.paddle,
            [0.0, y_ax, z_ax],
            quat_x(PI * i as f32 / 4.0 + PI / 8.0),
            0.0,
        ));
    }
    for side in [-1.0f32, 1.0] {
        for i in 0..4 {
            let a = PI * i as f32 / 4.0 + PI / 8.0;
            let to = Vec3::new(0.0, a.sin(), a.cos()) * r * 0.95;
            let hub = Vec3::new(side * wide * 0.455, y_ax, z_ax);
            w.bar(
                f.p.post,
                (hub - to).to_array(),
                (hub + to).to_array(),
                0.014 * k,
            );
        }
        // The splash board's brackets.
        w.bar(
            f.p.post,
            [side * xb, y_ax, z_ax + r * 0.05],
            [side * xb, y_ax + r * 1.16, z_ax + r * 0.20],
            0.018 * k,
        );
    }
    let over = [
        Vec3::new(0.0, y_ax + r * 1.05, z_ax + r * 0.62),
        Vec3::new(0.0, y_ax + r * 1.17, z_ax + r * 0.12),
        Vec3::new(0.0, y_ax + r * 1.02, z_ax - r * 0.42),
    ];
    for pair in over.windows(2) {
        let run = pair[1] - pair[0];
        let up = run.cross(Vec3::X).normalize() * -1.0;
        w.strip(
            f.p.blade,
            [pair[0], pair[1]],
            [2.0 * xb + 0.03 * k, 0.012 * k],
            up,
        );
    }
}

/// The fire drum's radius and height, as fractions of the length.
const DRUM_R: f32 = 0.028;
const DRUM_H: f32 = 0.060;

/// Where the fire drum stands on the foredeck.
fn drum_foot(hull: &HullProfile) -> [f32; 3] {
    let z = FIRE_ZF * hull.loa;
    [0.0, deck_y(hull, z, 0.0) - hull.loa * 0.004, z]
}

/// The fire drum's mouth - the Embers mount.
pub(super) fn fire_mouth(hull: &HullProfile) -> [f32; 3] {
    let [x, y, z] = drum_foot(hull);
    [x, y + hull.loa * DRUM_H, z]
}

/// A fire drum on the foredeck, burning: a rusted drum with a rolled hoop,
/// bored open, and the embers glowing inside its mouth.
pub(super) fn brazier(kids: &mut Vec<Generator>, hull: &HullProfile, c: &ScowColours) {
    let l = hull.loa;
    let foot = drum_foot(hull);
    let (r, h) = (l * DRUM_R, l * DRUM_H);
    kids.push(turned(
        &[
            (r, 0.0),
            (r, h * 0.5),
            (r * 1.04, h * 0.52),
            (r, h * 0.55),
            (r, h),
        ],
        12,
        false,
        &c.drum_fire,
        foot,
        UPRIGHT,
        0.86,
    ));
    kids.push(turned(
        &[(r * 0.90, h * 0.80), (r * 0.90, h * 0.90)],
        12,
        false,
        &c.ember,
        foot,
        UPRIGHT,
        0.0,
    ));
}
