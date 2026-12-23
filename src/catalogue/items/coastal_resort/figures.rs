//! The creatures of the season (#972): the sea-horse that keeps its gates,
//! the gull that sits on everything, and the lifebelt that hangs beside it.

use std::f32::consts::PI;

use crate::catalogue::items::pirate::rig::stamped;
use crate::catalogue::items::util::{
    boss, carried, hoop, id_quat, limb, quat_mul, quat_x, quat_y, quat_z, tipped, upright,
};
use crate::pds::Generator;

use super::coats::{Coat, Hue, WHITE};
use super::icing::{Icing, knob};

/// A sea-horse a metre tall, looking along +X, standing on the curl of its
/// tail: scaled in `skin`, its fin and its little crown in `trim`. Set down
/// at `at`, turned by `yaw`, `size` times as tall.
pub(in crate::catalogue::items) fn sea_horse(
    at: [f32; 3],
    yaw: f32,
    size: f32,
    skin: Hue,
    trim: Coat,
) -> Vec<Generator> {
    let body = [
        [0.030, 0.925, 0.0, 0.050],
        [-0.040, 0.880, 0.0, 0.066],
        [-0.075, 0.780, 0.0, 0.074],
        [-0.035, 0.670, 0.0, 0.112],
        [0.010, 0.555, 0.0, 0.130],
        [-0.005, 0.430, 0.0, 0.106],
        [-0.065, 0.315, 0.0, 0.074],
        [-0.110, 0.200, 0.0, 0.054],
        [-0.085, 0.090, 0.0, 0.042],
        [0.005, 0.034, 0.0, 0.035],
        [0.095, 0.070, 0.0, 0.030],
        [0.105, 0.155, 0.0, 0.025],
        [0.045, 0.180, 0.0, 0.020],
        [0.020, 0.140, 0.0, 0.016],
    ];
    let head = [
        [-0.030, 0.930, 0.0, 0.058],
        [0.050, 0.915, 0.0, 0.066],
        [0.125, 0.865, 0.0, 0.043],
        [0.205, 0.815, 0.0, 0.027],
        [0.245, 0.795, 0.0, 0.034],
    ];
    let mut w = Icing::new();
    // The crown.
    for (i, x) in [-0.055, -0.015, 0.028].into_iter().enumerate() {
        let high = [0.075, 0.105, 0.080][i];
        w.bar(
            trim,
            [x * 0.8, 0.955, 0.0],
            [x * 1.6 - 0.010, 0.965 + high, 0.0],
            0.022,
        );
        w.set(
            &knob(trim, 0.020),
            [x * 1.6 - 0.010, 0.970 + high, 0.0],
            id_quat(),
        );
    }
    // The fin on its back, a fan with a scalloped edge, and the small one
    // behind its cheek.
    w.sheet(
        trim,
        &[
            [-0.120, 0.470],
            [-0.200, 0.440],
            [-0.225, 0.500],
            [-0.265, 0.520],
            [-0.255, 0.580],
            [-0.280, 0.630],
            [-0.240, 0.665],
            [-0.225, 0.720],
            [-0.170, 0.710],
            [-0.110, 0.690],
        ],
        0.0,
    );
    for e in [-1.0, 1.0] {
        w.bar(
            Coat::Paint(Hue::Deep),
            [0.052, 0.930, e * 0.052],
            [0.052, 0.930, e * 0.070],
            0.024,
        );
        w.sheet_turned(
            trim,
            &[
                [0.0, -0.035],
                [-0.085, -0.045],
                [-0.070, 0.0],
                [-0.085, 0.040],
                [0.0, 0.025],
            ],
            [-0.03, 0.80, e * 0.066],
            quat_y(-e * 0.45),
        );
    }
    let turn = quat_y(yaw);
    let mut parts = carried(
        vec![
            limb(&body, [10, 3], Coat::Scales(skin)),
            limb(&head, [9, 3], Coat::Paint(skin)),
        ],
        at,
        turn,
        size,
    );
    // Drawn at its size: what is bound may not be scaled.
    parts.push(w.scaled(size).part(at, turn));
    parts
}

/// A herring gull 0.4 m long standing at `at`, looking along +X turned by
/// `yaw`.
pub(in crate::catalogue::items) fn gull(at: [f32; 3], yaw: f32) -> Vec<Generator> {
    let mut parts = vec![limb(
        &[
            [-0.215, 0.165, 0.0, 0.010],
            [-0.120, 0.160, 0.0, 0.050],
            [0.0, 0.165, 0.0, 0.078],
            [0.085, 0.205, 0.0, 0.060],
            [0.110, 0.275, 0.0, 0.040],
            [0.128, 0.320, 0.0, 0.046],
            [0.150, 0.345, 0.0, 0.020],
        ],
        [9, 3],
        WHITE,
    )];
    let mut w = Icing::new();
    let grey = Coat::Paint(Hue::OldWhite);
    for e in [-1.0, 1.0] {
        w.block_turned(
            grey,
            [0.27, 0.085, 0.020],
            [-0.070, 0.185, e * 0.068],
            quat_mul(quat_y(-e * 0.16), quat_z(-0.12)),
        );
        w.block(Coat::Iron, [0.012, 0.012, 0.012], [0.152, 0.330, e * 0.036]);
        w.bar(
            Coat::Paint(Hue::Lemon),
            [0.0, 0.0, e * 0.030],
            [0.0, 0.110, e * 0.030],
            0.012,
        );
        w.block(
            Coat::Paint(Hue::Lemon),
            [0.055, 0.010, 0.030],
            [0.014, 0.006, e * 0.030],
        );
    }
    w.stump(
        Coat::Paint(Hue::Lemon),
        [0.026, 0.080, 0.022],
        [0.198, 0.316, 0.0],
        quat_z(-PI / 2.0),
        0.6,
    );
    parts.push(w.here());
    let mut parts = carried(parts, at, quat_y(yaw), 1.0);
    let ornament = parts.pop().expect("its wings");
    parts.extend(stamped(vec![ornament], [0.0; 3], id_quat()));
    parts
}

/// A lifebelt that faces the front about `at`, `r` to the middle of its
/// cord: white, four bands of `band` round it, a rope looped about it.
pub(in crate::catalogue::items) fn lifebelt(at: [f32; 3], r: f32, band: Coat) -> Vec<Generator> {
    let cord = 0.22 * r;
    let mut w = Icing::new();
    let mut one = Icing::new();
    one.block(band, [0.42 * r, 2.16 * cord, 2.16 * cord], [0.0, r, 0.0]);
    w.dialled(&one, 4);
    vec![
        tipped(hoop([r, cord], [8, 20], at, WHITE), upright()),
        w.part(at, quat_z(PI / 4.0)),
    ]
}

/// A shore crab at `at`, `size` times a hand's breadth across, looking to
/// the front turned by `yaw`.
pub(in crate::catalogue::items) fn crab(at: [f32; 3], yaw: f32, size: f32) -> Vec<Generator> {
    let red = Coat::Paint(Hue::Coral);
    let mut w = Icing::new();
    for e in [-1.0, 1.0] {
        for i in 0..4 {
            let z = -0.03 + 0.025 * i as f32;
            let out = 0.115 + 0.006 * (1.5 - (i as f32 - 1.5).abs());
            let spread = 0.030 * (i as f32 - 1.2);
            w.bar(
                red,
                [e * 0.05, 0.035, z],
                [e * out, 0.062, z + spread],
                0.012,
            );
            w.bar(
                red,
                [e * out, 0.062, z + spread],
                [e * (out + 0.030), 0.0, z + 1.6 * spread],
                0.009,
            );
        }
        w.bar(
            red,
            [e * 0.055, 0.04, -0.045],
            [e * 0.10, 0.055, -0.095],
            0.018,
        );
        w.stump(
            red,
            [0.048, 0.075, 0.030],
            [e * 0.085, 0.066, -0.135],
            quat_mul(quat_y(e * 0.5), quat_x(-1.3)),
            0.45,
        );
        w.bar(
            WHITE,
            [e * 0.022, 0.05, -0.055],
            [e * 0.026, 0.082, -0.066],
            0.008,
        );
        w.block(
            Coat::Iron,
            [0.014, 0.014, 0.014],
            [e * 0.026, 0.086, -0.067],
        );
    }
    let body = boss(
        [0.078 * size, 0.030 * size, 0.056 * size],
        [6, 14],
        [0.0, 0.047 * size, 0.0],
        red,
    );
    let turn = quat_y(yaw);
    let mut parts = carried(vec![body], at, turn, 1.0);
    parts.push(w.scaled(size).part(at, turn));
    parts
}
