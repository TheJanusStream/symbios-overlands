//! What lives in and round the shared street pieces (#972): the small
//! surprise that rewards coming close. All of it is drawn a metre long
//! round its own feet, looking to the front (-Z), and set down at its size.

use std::f32::consts::TAU;

use super::coats::Coat;
use crate::catalogue::items::util::{
    boss, carried, cone, cushion, id_quat, limb, plus, prim, quat_mul, quat_x, quat_y, quat_z,
    tipped,
};
use crate::pds::Generator;

/// A small bird's feathers and what it is doing.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bird {
    pub back: [f32; 3],
    pub breast: [f32; 3],
    /// How far it bends over, in radians: 0 looks about, 0.9 drinks.
    pub bow: f32,
}

impl Bird {
    /// A robin on the lookout.
    pub const ROBIN: Self = Self {
        back: [0.170, 0.120, 0.070],
        breast: [0.72, 0.195, 0.035],
        bow: 0.0,
    };
    /// A dove.
    pub const DOVE: Self = Self {
        back: [0.44, 0.445, 0.47],
        breast: [0.66, 0.60, 0.59],
        bow: 0.0,
    };
    /// A swallow.
    pub const SWALLOW: Self = Self {
        back: [0.030, 0.050, 0.115],
        breast: [0.78, 0.68, 0.54],
        bow: 0.0,
    };

    pub const fn bowed(self, bow: f32) -> Self {
        Self { bow, ..self }
    }
}

/// A bird, `long` from its bill to the end of its tail.
pub(super) fn bird(foot: [f32; 3], turn: f32, long: f32, kind: Bird) -> Vec<Generator> {
    const HIP: f32 = 0.38;
    let (back, breast) = (Coat::Paint(kind.back), Coat::Paint(kind.breast));
    let mut upper = vec![
        limb(
            &[
                [0.0, 0.35, 0.29, 0.045],
                [0.0, 0.40, 0.15, 0.125],
                [0.0, 0.46, 0.0, 0.175],
                [0.0, 0.55, -0.12, 0.165],
                [0.0, 0.66, -0.20, 0.125],
                [0.0, 0.745, -0.235, 0.115],
                [0.0, 0.82, -0.25, 0.055],
            ],
            [9, 2],
            back,
        ),
        boss([0.150, 0.180, 0.150], [7, 9], [0.0, 0.525, -0.155], breast),
        boss([0.082, 0.070, 0.080], [5, 7], [0.0, 0.685, -0.300], breast),
        limb(
            &[[0.0, 0.725, -0.33, 0.032], [0.0, 0.705, -0.46, 0.010]],
            [5, 2],
            Coat::Dark,
        ),
        tipped(
            cushion(
                [0.055, 0.014, 0.17],
                [0.5; 2],
                [4, 8],
                [0.0, 0.325, 0.42],
                back,
            ),
            quat_x(0.22),
        ),
    ];
    for side in [-1.0_f32, 1.0] {
        upper.push(tipped(
            cushion(
                [0.032, 0.085, 0.215],
                [0.9, 0.8],
                [5, 9],
                [side * 0.155, 0.475, 0.075],
                Coat::Paint(kind.back.map(|c| c * 0.62)),
            ),
            quat_mul(quat_y(side * 0.12), quat_x(0.52)),
        ));
        upper.push(boss(
            [0.017, 0.022, 0.022],
            [4, 6],
            [side * 0.100, 0.755, -0.285],
            Coat::Dark,
        ));
    }
    let down: Vec<Generator> = carried(upper, [0.0, -HIP, 0.0], id_quat(), 1.0);
    let mut parts = carried(down, [0.0, HIP, 0.0], quat_x(-kind.bow), 1.0);
    for side in [-0.07, 0.07] {
        parts.push(limb(
            &[
                [side, 0.38, 0.02, 0.022],
                [side * 1.1, 0.02, 0.0, 0.016],
                [side * 1.2, 0.0, -0.11, 0.014],
            ],
            [4, 2],
            Coat::RustPlain,
        ));
    }
    carried(parts, foot, quat_y(turn), long)
}

/// A cat asleep in a ring, `wide` across, its nose under its tail.
pub(super) fn sleeping_cat(foot: [f32; 3], turn: f32, wide: f32) -> Vec<Generator> {
    let ginger = Coat::Paint([0.62, 0.300, 0.095]);
    let dark = Coat::Paint([0.36, 0.135, 0.035]);
    let cream = Coat::Paint([0.82, 0.68, 0.50]);
    let ring = |a: f32, r: f32, y: f32, thick: f32| [r * a.cos(), y, r * a.sin(), thick];
    let mut parts = vec![
        // The back, from the rump round behind to the shoulders, and the
        // flank it closes in.
        limb(
            &[
                ring(-0.55, 0.270, 0.12, 0.095),
                ring(0.10, 0.275, 0.17, 0.165),
                ring(0.95, 0.265, 0.19, 0.190),
                ring(1.85, 0.260, 0.18, 0.178),
                ring(2.75, 0.260, 0.17, 0.160),
                ring(3.50, 0.250, 0.15, 0.110),
            ],
            [10, 3],
            ginger,
        ),
        boss([0.215, 0.135, 0.195], [7, 12], [0.0, 0.130, 0.0], ginger),
        // The head, chin on the ground, and its pale cheeks.
        boss(
            [0.150, 0.110, 0.130],
            [8, 12],
            [-0.155, 0.140, -0.285],
            ginger,
        ),
        boss(
            [0.082, 0.050, 0.062],
            [6, 9],
            [-0.125, 0.092, -0.375],
            cream,
        ),
        // The tail, round the front as far as the nose.
        limb(
            &[
                ring(-0.25, 0.390, 0.08, 0.060),
                ring(-0.70, 0.430, 0.062, 0.062),
                ring(-1.10, 0.440, 0.058, 0.060),
                ring(-1.42, 0.445, 0.058, 0.056),
            ],
            [8, 2],
            ginger,
        ),
        limb(
            &[
                ring(-1.36, 0.445, 0.058, 0.058),
                ring(-1.58, 0.448, 0.058, 0.052),
                ring(-1.72, 0.445, 0.058, 0.020),
            ],
            [8, 2],
            cream,
        ),
    ];
    // Stripes over the back, each a cord sunk in the fur.
    for a in [0.35_f32, 0.85, 1.35, 1.85, 2.35] {
        parts.push(limb(
            &[
                ring(a, 0.425, 0.190, 0.022),
                ring(a, 0.375, 0.300, 0.024),
                ring(a, 0.265, 0.358, 0.024),
                ring(a, 0.170, 0.310, 0.018),
            ],
            [5, 3],
            dark,
        ));
    }
    for (x, z, lean) in [(-0.245, -0.250, 0.30), (-0.085, -0.225, -0.20)] {
        let ear = cone(0.055, 0.11, 5, ginger.into());
        parts.push(prim(ear, [x, 0.262, z], quat_z(lean)));
    }
    carried(parts, foot, quat_y(turn), wide)
}

/// A snail, `long`.
pub(super) fn snail(foot: [f32; 3], turn: f32, long: f32) -> Vec<Generator> {
    let skin = Coat::Paint([0.50, 0.40, 0.26]);
    let mut parts = vec![limb(
        &[
            [0.0, 0.03, 0.50, 0.02],
            [0.0, 0.06, 0.20, 0.085],
            [0.0, 0.07, -0.15, 0.10],
            [0.0, 0.18, -0.38, 0.085],
            [0.0, 0.30, -0.46, 0.065],
        ],
        [6, 2],
        skin,
    )];
    let coil: Vec<[f32; 4]> = (0..12)
        .map(|i| {
            let t = i as f32 / 11.0;
            let turn = -1.3 - TAU * 1.9 * t;
            let r = 0.215 * (1.0 - t).powf(0.8);
            [
                0.07 * t,
                0.34 + r * turn.sin(),
                0.08 + r * turn.cos(),
                0.125 * (1.0 - t) + 0.045,
            ]
        })
        .collect();
    parts.push(limb(&coil, [7, 2], Coat::Paint([0.56, 0.27, 0.10])));
    for e in [-1.0_f32, 1.0] {
        parts.push(limb(
            &[
                [e * 0.03, 0.32, -0.47, 0.018],
                [e * 0.09, 0.46, -0.52, 0.014],
                [e * 0.10, 0.50, -0.53, 0.03],
            ],
            [4, 2],
            skin,
        ));
    }
    carried(parts, foot, quat_y(turn), long)
}

/// A moth at rest on an upright face that looks to the front, `wide` from
/// wing tip to wing tip.
pub(super) fn moth(at: [f32; 3], turn: f32, wide: f32) -> Vec<Generator> {
    let mut parts = vec![limb(
        &[
            [0.0, 0.17, -0.04, 0.045],
            [0.0, 0.02, -0.05, 0.060],
            [0.0, -0.24, -0.03, 0.020],
        ],
        [5, 2],
        Coat::Dark,
    )];
    for e in [-1.0_f32, 1.0] {
        for (half, at, lean) in [
            ([0.235, 0.120, 0.014], [0.25, 0.06, -0.020], 0.30),
            ([0.165, 0.125, 0.012], [0.17, -0.12, -0.012], -0.50),
        ] {
            let place = plus([0.0; 3], [e * at[0], at[1], at[2]]);
            parts.push(tipped(
                cushion(
                    half,
                    [1.0, 0.8],
                    [4, 8],
                    place,
                    Coat::Paint([0.20, 0.13, 0.075]),
                ),
                quat_z(e * lean),
            ));
        }
    }
    carried(parts, at, quat_y(turn), wide)
}
