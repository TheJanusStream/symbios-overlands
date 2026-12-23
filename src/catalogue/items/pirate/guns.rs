//! The port's guns (#972): bronze barrels cast with rings and dolphins on
//! red carriages, and the shot stacked beside them.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    carried, cylinder_tapered, firm, id_quat, prim, quat_x, quat_y, quat_z, slab, tipped,
};
use crate::pds::Generator;

use super::coats::{Coat, Hue, RED};
use super::rig::{knob, rod, stamped, turned_up};

/// A gun 2.3 m from its knob to its muzzle, which points to the front turned
/// by `yaw`; `at` is the ground under its trunnions, `size` its scale. Its
/// bed is what a visitor walks into; the rest is one ornament, written once
/// for all guns of a size.
pub(in crate::catalogue::items) fn gun(at: [f32; 3], yaw: f32, size: f32) -> Vec<Generator> {
    let bed = firm(slab([0.46, 0.14, 1.36], [0.0, 0.33, 0.22], RED));
    let mut plain = carriage();
    plain.extend(barrel());
    let plain = carried(plain, [0.0; 3], id_quat(), size);
    let mut parts = carried(vec![bed], at, quat_y(yaw), size);
    parts.extend(stamped(plain, at, quat_y(yaw)));
    parts
}

/// Two stepped cheeks on a bed and four trucks.
fn carriage() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * 0.26;
        for (high, from, to) in [(0.44, -0.50, 0.11), (0.34, 0.11, 0.47), (0.22, 0.47, 0.88)] {
            parts.push(slab(
                [0.11, high, to - from],
                [x, 0.28 + high / 2.0, (from + to) / 2.0],
                RED,
            ));
        }
        // The cap over the trunnion.
        parts.push(slab([0.14, 0.05, 0.26], [x, 0.735, -0.20], Coat::Iron));
        for z in [-0.30, 0.66] {
            let r = if z < 0.0 { 0.20 } else { 0.17 };
            for (r, wide, coat) in [
                (r, 0.12, Coat::Plain(Hue::Yellow)),
                (r * 0.35, 0.17, Coat::Iron),
            ] {
                parts.push(tipped(
                    prim(
                        cylinder_tapered(r, wide, 14, 0.0, coat.into()),
                        [e * 0.40, if z < 0.0 { 0.20 } else { 0.17 }, z],
                        id_quat(),
                    ),
                    quat_z(FRAC_PI_2),
                ));
            }
        }
    }
    parts
}

/// The barrel, turned in steps as it was cast, its bore dark.
fn barrel() -> Vec<Generator> {
    let line = [
        (0.045, -0.86),
        (0.085, -0.81),
        (0.045, -0.71),
        (0.060, -0.66),
        (0.200, -0.62),
        (0.235, -0.60),
        (0.235, -0.54),
        (0.196, -0.53),
        (0.192, -0.20),
        (0.215, -0.19),
        (0.215, -0.13),
        (0.180, -0.12),
        (0.150, 0.90),
        (0.132, 1.28),
        (0.180, 1.42),
        (0.150, 1.50),
    ];
    let mut parts = turned_up([0.0; 3], &line, Coat::Bronze);
    parts.push(rod([0.0, 1.40, 0.0], [0.0, 1.504, 0.0], 0.080, Coat::Dark));
    // The dolphins she is lifted by.
    for e in [-1.0, 1.0] {
        let run = [
            [e * 0.09, -0.22, 0.17],
            [e * 0.09, -0.13, 0.27],
            [e * 0.09, 0.00, 0.27],
            [e * 0.09, 0.09, 0.17],
        ];
        for pair in run.windows(2) {
            parts.push(rod(pair[0], pair[1], 0.028, Coat::Bronze));
        }
    }
    // Raised a little at the muzzle.
    let mut parts = carried(parts, [0.0, 0.70, -0.16], quat_x(-FRAC_PI_2 + 0.05), 1.0);
    parts.push(rod(
        [-0.28, 0.69, -0.22],
        [0.28, 0.69, -0.22],
        0.078,
        Coat::Bronze,
    ));
    parts
}

/// Shot stacked in a pyramid, `r` each ball.
pub(in crate::catalogue::items) fn shot(at: [f32; 3], r: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (wide, layer) in [(3, 0.0), (2, 1.0), (1, 2.0)] {
        for i in 0..wide {
            for k in 0..wide {
                let off = |n: i32| 2.02 * (n as f32 - (wide - 1) as f32 / 2.0) * r;
                let spot = [off(i), r + layer * 1.42 * r, off(k)];
                parts.extend(knob(spot, r, Coat::Iron));
            }
        }
    }
    stamped(parts, at, id_quat())
}
