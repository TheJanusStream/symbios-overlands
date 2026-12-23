//! The steading's beasts (#972): the gripping, curling heads that end every
//! ridge, stem and post, and the ravens, gulls and goats that sit on them.
//!
//! A head is carved in the round as the ship graves' are: a long throat, an
//! upper jaw whose nose rolls back, a lower jaw that rolls down, a tongue
//! between, a great round eye under a brow that runs out into a lock of
//! mane. They look along +X; a caller turns them.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    blob_ellipsoid, blob_group, boss, carried, cushion, id_quat, limb, prim, quat_mul, quat_y,
    quat_z, tipped, tooth,
};
use crate::pds::{Fp4, Generator};

use super::carving::Carving;
use super::coats::Coat;

/// How a head is painted.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Hide {
    pub skin: Coat,
    /// Its brow and mane.
    pub mane: Coat,
}

/// Honey pine with a red mane, and tarred with a yellow one.
pub(in crate::catalogue::items) const HONEYED: Hide = Hide {
    skin: Coat::Honey,
    mane: Coat::Red,
};
pub(in crate::catalogue::items) const DARK: Hide = Hide {
    skin: Coat::Tarred,
    mane: Coat::Yellow,
};

/// A whole head: teeth, tongue, eyes and lock. Its throat comes up to the
/// origin from below and behind; it is about one long.
fn head(hide: Hide) -> Vec<Generator> {
    let mut parts = small_head(hide);
    parts.push(limb(
        &[
            [0.10, -0.01, 0.0, 0.05],
            [0.42, -0.03, 0.0, 0.05],
            [0.66, -0.01, 0.0, 0.042],
            [0.86, -0.10, 0.0, 0.035],
            [0.88, -0.24, 0.0, 0.02],
        ],
        [6, 3],
        Coat::Red,
    ));
    let mut fangs = Carving::new();
    for z in [-1.0, 1.0] {
        parts.push(boss(
            [0.050, 0.055, 0.03],
            [6, 10],
            [0.165, 0.185, z * 0.225],
            Coat::Black,
        ));
        // The brow, back over the eye into a lock.
        parts.push(limb(
            &[
                [0.40, 0.22, z * 0.11, 0.028],
                [0.16, 0.35, z * 0.18, 0.045],
                [-0.30, 0.10, z * 0.20, 0.045],
                [-0.46, 0.18, z * 0.20, 0.040],
                [-0.46, 0.33, z * 0.19, 0.034],
                [-0.34, 0.35, z * 0.19, 0.022],
            ],
            [6, 3],
            hide.mane,
        ));
        for (x, y, point) in [
            (0.36, 0.055, -0.055),
            (0.54, 0.035, -0.055),
            (0.42, -0.105, 0.055),
        ] {
            fangs.post(
                Coat::Chalk,
                [x, y - point, z * 0.075],
                [x, y + point, z * 0.075],
                0.030,
                0.9,
            );
        }
    }
    parts.push(fangs.at([0.0; 3], id_quat()));
    parts
}

/// The same in few parts, for the many that sit far up.
fn small_head(hide: Hide) -> Vec<Generator> {
    let mut parts = vec![
        cushion(
            [0.27, 0.24, 0.20],
            [0.9, 0.9],
            [8, 12],
            [0.03, 0.10, 0.0],
            hide.skin,
        ),
        limb(
            &[
                [0.05, 0.12, 0.0, 0.19],
                [0.34, 0.15, 0.0, 0.140],
                [0.60, 0.12, 0.0, 0.105],
                [0.80, 0.20, 0.0, 0.085],
                [0.82, 0.36, 0.0, 0.065],
                [0.69, 0.41, 0.0, 0.045],
                [0.64, 0.32, 0.0, 0.028],
            ],
            [8, 3],
            hide.skin,
        ),
        limb(
            &[
                [0.02, -0.04, 0.0, 0.15],
                [0.28, -0.15, 0.0, 0.105],
                [0.50, -0.24, 0.0, 0.080],
                [0.66, -0.24, 0.0, 0.060],
                [0.69, -0.14, 0.0, 0.040],
                [0.61, -0.11, 0.0, 0.025],
            ],
            [8, 3],
            hide.skin,
        ),
        // The crest, rolling back off the crown.
        limb(
            &[
                [0.14, 0.33, 0.0, 0.055],
                [-0.22, 0.38, 0.0, 0.080],
                [-0.40, 0.48, 0.0, 0.070],
                [-0.40, 0.66, 0.0, 0.055],
                [-0.25, 0.68, 0.0, 0.042],
                [-0.22, 0.57, 0.0, 0.026],
            ],
            [7, 3],
            hide.mane,
        ),
    ];
    for z in [-1.0, 1.0] {
        parts.push(boss(
            [0.095, 0.105, 0.05],
            [6, 12],
            [0.15, 0.18, z * 0.180],
            Coat::Chalk,
        ));
    }
    parts
}

/// The turn that makes what looks along +X look along `yaw` (0 is +X, a
/// quarter turn the front) and raises its nose by `lift`.
pub(in crate::catalogue::items) fn looking(yaw: f32, lift: f32) -> Fp4 {
    quat_mul(quat_y(yaw), quat_z(lift))
}

/// A head at the end of a throat that is drawn elsewhere.
pub(in crate::catalogue::items) fn beast_head(
    at: [f32; 3],
    turn: Fp4,
    size: f32,
    hide: Hide,
    whole: bool,
) -> Vec<Generator> {
    let parts = if whole { head(hide) } else { small_head(hide) };
    carried(parts, at, turn, size)
}

/// A finial: a throat that rears up out of `foot` in an S and a head on it,
/// `size` high to the brow, looking along `yaw`.
pub(in crate::catalogue::items) fn dragon(
    foot: [f32; 3],
    yaw: f32,
    size: f32,
    hide: Hide,
    whole: bool,
) -> Vec<Generator> {
    let throat = limb(
        &[
            [-0.30, -0.18, 0.0, 0.125],
            [-0.14, 0.08, 0.0, 0.130],
            [0.06, 0.32, 0.0, 0.120],
            [0.10, 0.56, 0.0, 0.105],
            [0.02, 0.76, 0.0, 0.098],
            [0.05, 0.92, 0.0, 0.095],
        ],
        [8, 3],
        hide.skin,
    );
    let mut parts = vec![throat];
    parts.extend(beast_head([0.09, 0.96, 0.0], id_quat(), 0.52, hide, whole));
    carried(parts, foot, quat_y(yaw), size)
}

/// A bird on its feet at `at`, about 0.75 long in life: `size` 1 is a raven.
pub(in crate::catalogue::items) fn bird(
    at: [f32; 3],
    yaw: f32,
    size: f32,
    gull: bool,
) -> Vec<Generator> {
    let (body, wing, bill) = if gull {
        (Coat::Chalk, Coat::Stone, Coat::Yellow)
    } else {
        (Coat::Black, Coat::Black, Coat::Iron)
    };
    let mut parts = vec![
        limb(
            &[
                [-0.30, 0.10, 0.0, 0.030],
                [-0.16, 0.14, 0.0, 0.080],
                [0.0, 0.19, 0.0, 0.105],
                [0.12, 0.27, 0.0, 0.085],
                [0.17, 0.36, 0.0, 0.068],
                [0.22, 0.38, 0.0, 0.045],
            ],
            [8, 3],
            body,
        ),
        tipped(
            tooth(0.028, 0.13, 6, [0.29, 0.372, 0.0], bill),
            quat_z(-FRAC_PI_2 - 0.12),
        ),
        tipped(
            cushion(
                [0.15, 0.012, 0.045],
                [0.4; 2],
                [4, 8],
                [-0.34, 0.075, 0.0],
                wing,
            ),
            quat_z(0.22),
        ),
    ];
    for z in [-1.0, 1.0] {
        parts.push(tipped(
            cushion(
                [0.20, 0.075, 0.022],
                [0.9; 2],
                [6, 10],
                [-0.08, 0.17, z * 0.090],
                wing,
            ),
            quat_z(0.22),
        ));
        parts.push(limb(
            &[
                [0.0, 0.12, z * 0.04, 0.012],
                [0.02, -0.01, z * 0.045, 0.012],
            ],
            [5, 2],
            bill,
        ));
    }
    carried(parts, at, quat_y(yaw), size)
}

/// A goat, or with `fleece` a sheep, standing at `at`, 0.95 long.
pub(in crate::catalogue::items) fn goat(at: [f32; 3], yaw: f32, fleece: bool) -> Vec<Generator> {
    let coat = if fleece { Coat::Fleece } else { Coat::Chalk };
    let dark = if fleece { Coat::Black } else { Coat::Chalk };
    let trunk = blob_group(
        vec![
            blob_ellipsoid([-0.20, 0.0, 0.0], [0.24, 0.20, 0.17], 0.08),
            blob_ellipsoid([0.10, 0.0, 0.0], [0.24, 0.19, 0.16], 0.08),
            blob_ellipsoid([0.32, 0.13, 0.0], [0.12, 0.17, 0.10], 0.08),
            blob_ellipsoid([-0.44, 0.10, 0.0], [0.05, 0.09, 0.04], 0.05),
        ],
        18,
        coat.into(),
    );
    let mut parts = vec![
        prim(trunk, [0.0, 0.55, 0.0], id_quat()),
        limb(
            &[
                [0.36, 0.78, 0.0, 0.085],
                [0.45, 0.82, 0.0, 0.088],
                [0.56, 0.76, 0.0, 0.058],
                [0.64, 0.71, 0.0, 0.040],
            ],
            [8, 3],
            dark,
        ),
    ];
    for z in [-1.0, 1.0] {
        for x in [-0.30, 0.20] {
            parts.push(limb(
                &[
                    [x, 0.50, z * 0.09, 0.055],
                    [x - 0.02, 0.26, z * 0.10, 0.032],
                    [x + 0.01, -0.02, z * 0.10, 0.030],
                ],
                [6, 2],
                dark,
            ));
        }
        parts.push(limb(
            &[
                [0.42, 0.88, z * 0.045, 0.026],
                [0.33, 1.00, z * 0.07, 0.024],
                [0.20, 1.02, z * 0.11, 0.018],
                [0.13, 0.95, z * 0.14, 0.010],
            ],
            [6, 3],
            Coat::Pitch,
        ));
    }
    carried(parts, at, quat_y(yaw), 1.0)
}

/// Looking along -X: what `looking` calls half a turn.
pub(in crate::catalogue::items) const BACK: f32 = PI;
