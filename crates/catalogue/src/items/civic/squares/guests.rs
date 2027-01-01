//! Who visits a square's pieces (#2162), beside those of the shared street
//! pieces ([`super::super::life`]). Each is drawn a metre high round its own
//! feet, looking to the front (-Z), and set down at its size. What can be one
//! limb is one: two arms from shoulder to shoulder, two eyes on one rod.

use crate::items::util::{boss, carried, limb, quat_mul, quat_x, quat_y};
use crate::making::wrought::Wrought;
use crate::pds::Generator;

use super::super::coats::Coat;

/// A red squirrel sitting up with a nut, `high` from its feet to its ears.
pub(super) fn squirrel(foot: [f32; 3], turn: f32, high: f32) -> Vec<Generator> {
    let red = Coat::Paint([0.335, 0.125, 0.045]);
    let cream = Coat::Paint([0.80, 0.70, 0.55]);
    let mut parts = vec![
        limb(
            &[
                [0.0, 0.10, 0.11, 0.130],
                [0.0, 0.24, 0.08, 0.190],
                [0.0, 0.40, 0.03, 0.175],
                [0.0, 0.66, -0.05, 0.100],
                [0.0, 0.78, -0.09, 0.118],
                [0.0, 0.81, -0.17, 0.098],
                [0.0, 0.770, -0.285, 0.040],
            ],
            [10, 2],
            red,
        ),
        boss([0.115, 0.215, 0.110], [7, 9], [0.0, 0.41, -0.085], cream),
        // The tail, up behind the back and rolled out at its tip.
        limb(
            &[
                [0.0, 0.06, 0.19, 0.050],
                [0.0, 0.34, 0.43, 0.140],
                [0.0, 0.60, 0.40, 0.155],
                [0.0, 0.83, 0.37, 0.145],
                [0.0, 0.98, 0.46, 0.110],
                [0.0, 0.94, 0.58, 0.040],
            ],
            [9, 2],
            red,
        ),
        // Both arms, and the nut between the paws.
        limb(
            &[
                [-0.10, 0.56, -0.05, 0.045],
                [-0.135, 0.45, -0.16, 0.042],
                [-0.045, 0.50, -0.25, 0.034],
                [0.045, 0.50, -0.25, 0.034],
                [0.135, 0.45, -0.16, 0.042],
                [0.10, 0.56, -0.05, 0.045],
            ],
            [6, 2],
            red,
        ),
        boss(
            [0.050, 0.058, 0.050],
            [6, 8],
            [0.0, 0.545, -0.285],
            Coat::Terracotta,
        ),
        // The ears with their brushes.
        limb(
            &[
                [-0.105, 1.07, -0.06, 0.010],
                [-0.045, 0.85, -0.09, 0.045],
                [0.045, 0.85, -0.09, 0.045],
                [0.105, 1.07, -0.06, 0.010],
            ],
            [6, 2],
            red,
        ),
        limb(
            &[
                [-0.103, 0.825, -0.175, 0.026],
                [0.103, 0.825, -0.175, 0.026],
            ],
            [6, 2],
            Coat::Dark,
        ),
    ];
    for side in [-1.0_f32, 1.0] {
        parts.push(limb(
            &[
                [side * 0.13, 0.25, 0.07, 0.060],
                [side * 0.155, 0.19, -0.02, 0.105],
                [side * 0.155, 0.07, 0.05, 0.060],
                [side * 0.150, 0.035, -0.10, 0.040],
                [side * 0.150, 0.030, -0.22, 0.026],
            ],
            [7, 2],
            red,
        ));
    }
    carried(parts, foot, quat_y(turn), high)
}

/// What a small bird is made of, for a piece that has no coat to spare.
#[derive(Clone, Copy)]
pub(super) struct Plumage {
    pub back: Coat,
    pub breast: Coat,
    /// Its bill, its eyes and its legs.
    pub dark: Coat,
}

/// A sparrow on the lookout, its feet at `foot`, `high` from them to its
/// crown: [`super::super::life::bird`] in half as many parts.
pub(super) fn sparrow(foot: [f32; 3], turn: f32, high: f32, wears: Plumage) -> Vec<Generator> {
    let Plumage { back, breast, dark } = wears;
    // Bill, eyes, legs and the wings folded along the back, in one drawing.
    let mut small = Wrought::new();
    small.rod(dark, [0.0, 0.84, -0.42], [0.0, 0.80, -0.58], 0.055, 0.85);
    small.rod(
        dark,
        [-0.186, 0.880, -0.325],
        [0.186, 0.880, -0.325],
        0.030,
        0.0,
    );
    for side in [-1.0_f32, 1.0] {
        small.bar(
            dark,
            [side * 0.08, 0.34, 0.0],
            [side * 0.10, 0.0, -0.05],
            0.045,
        );
        small.stump(
            dark,
            [0.24, 0.62, 0.05],
            [side * 0.205, 0.510, 0.190],
            quat_mul(quat_x(1.95), quat_y(side * 1.25)),
            0.72,
        );
    }
    let parts = vec![
        // From the end of the tail to the brow.
        limb(
            &[
                [0.0, 0.34, 0.86, 0.045],
                [0.0, 0.40, 0.42, 0.085],
                [0.0, 0.50, 0.04, 0.262],
                [0.0, 0.66, -0.16, 0.215],
                [0.0, 0.85, -0.28, 0.180],
            ],
            [9, 2],
            back,
        ),
        boss([0.215, 0.265, 0.205], [7, 9], [0.0, 0.50, -0.130], breast),
        small.here(),
    ];
    carried(parts, foot, quat_y(turn), high)
}
