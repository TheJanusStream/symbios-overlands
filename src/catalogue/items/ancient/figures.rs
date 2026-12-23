//! The painted town's people of marble and bronze (#972): a goddess in her
//! folds, victory with her wings, and a god of bronze.
//!
//! A figure is drawn about 1.8 m high on the origin, facing the front (-Z),
//! and is set down at its size with [`carried`]. None is solid.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    blade, blob_capsule, blob_cone, blob_ellipsoid, blob_group, boss, carried, disc, hoop, id_quat,
    limb, planted, prim, quat_mul, quat_x, quat_z, tipped, tooth, upright,
};
use crate::pds::{Fp4, Generator};

use super::coats::Coat;
use super::relief::Relief;

/// What a goddess holds.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Holds {
    /// A spear upright in her right hand and a round shield at her left.
    Arms,
    /// A wreath held up and out before her.
    Wreath,
    /// Her right hand at the lip of a jar on her shoulder.
    Jar,
    /// Nothing: she bears a beam on her head, her arms at her sides.
    Beam,
}

#[derive(Clone, Copy)]
pub(super) struct Goddess {
    pub gown: Coat,
    pub mantle: Coat,
    pub holds: Holds,
    pub wings: bool,
}

/// Two bones and a hand: a limb from the shoulder over the elbow.
fn arm(shoulder: [f32; 3], elbow: [f32; 3], hand: [f32; 3], coat: Coat) -> [Generator; 2] {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    let on = |[x, y, z]: [f32; 3], thick: f32| [x, y, z, thick];
    [
        limb(
            &[
                on(shoulder, 0.052),
                on(mix(shoulder, elbow, 0.5), 0.047),
                on(elbow, 0.038),
                on(mix(elbow, hand, 0.4), 0.038),
                on(hand, 0.026),
            ],
            [9, 3],
            coat,
        ),
        boss([0.036, 0.042, 0.036], [6, 10], hand, coat),
    ]
}

/// A head at the top of a neck, its hair and its painted eyes.
fn head(skin: Coat, hair: Coat) -> Vec<Generator> {
    let face = vec![
        blob_ellipsoid([0.0, 1.635, 0.0], [0.078, 0.108, 0.090], 0.02),
        blob_ellipsoid([0.0, 1.570, -0.035], [0.046, 0.045, 0.045], 0.03),
        blob_ellipsoid([0.0, 1.615, -0.092], [0.013, 0.032, 0.020], 0.012),
        blob_capsule([0.0, 1.50, 0.005], 0.046, 0.07, id_quat(), 0.025),
        blob_ellipsoid([0.0, 1.425, 0.0], [0.135, 0.045, 0.075], 0.04),
    ];
    let mut parts = vec![prim(blob_group(face, 26, skin.into()), [0.0; 3], id_quat())];
    let mut tresses = vec![
        blob_ellipsoid([0.0, 1.675, 0.028], [0.092, 0.095, 0.088], 0.02),
        blob_ellipsoid([0.0, 1.640, 0.120], [0.055, 0.050, 0.048], 0.03),
    ];
    for e in [-1.0, 1.0] {
        tresses.push(blob_ellipsoid(
            [e * 0.075, 1.660, -0.030],
            [0.026, 0.052, 0.040],
            0.02,
        ));
        tresses.push(blob_ellipsoid(
            [e * 0.034, 1.722, -0.055],
            [0.045, 0.024, 0.030],
            0.02,
        ));
    }
    parts.push(prim(
        blob_group(tresses, 24, hair.into()),
        [0.0; 3],
        id_quat(),
    ));
    for e in [-1.0, 1.0] {
        parts.push(boss(
            [0.014, 0.010, 0.010],
            [5, 8],
            [e * 0.030, 1.640, -0.083],
            Coat::Black,
        ));
    }
    parts.push(boss(
        [0.018, 0.010, 0.010],
        [5, 8],
        [0.0, 1.571, -0.079],
        Coat::Red,
    ));
    parts
}

/// Wings from the shoulders: long feathers under short ones, in gold and
/// cream.
fn wings() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let long = 1.12 - 0.58 * t;
            let run = [
                [0.0, 0.0, 0.010],
                [long * 0.4, 0.0, 0.017],
                [long * 0.78, 0.0, 0.015],
                [long, 0.0, 0.003],
            ];
            let feather = blade(
                0.0,
                &run,
                5.0,
                [8, 3],
                [Coat::Gold, Coat::Cream][i % 2].into(),
            );
            // From nearly upright round to level.
            let up = 1.18 - 1.45 * t;
            let flat = quat_x(FRAC_PI_2);
            let turn = if e > 0.0 {
                quat_mul(quat_z(up), flat)
            } else {
                quat_mul(quat_z(PI - up), flat)
            };
            let foot = [
                e * (0.10 + 0.11 * t),
                1.36 - 0.10 * t,
                0.125 + 0.012 * i as f32,
            ];
            parts.push(planted(feather, foot, turn));
        }
        let bow = [
            [e * 0.06, 1.24, 0.12, 0.030],
            [e * 0.18, 1.42, 0.15, 0.055],
            [e * 0.30, 1.62, 0.16, 0.050],
            [e * 0.40, 1.86, 0.16, 0.030],
        ];
        parts.push(limb(&bow, [8, 4], Coat::Gold));
    }
    parts
}

impl Goddess {
    /// Drawn on the origin.
    pub fn drawn(&self) -> Vec<Generator> {
        let still = self.holds == Holds::Beam;
        // The gown: a flared skirt with a knee before it, the folds that fall
        // from the belt, the bloused waist and the breast.
        let mut folds = vec![
            blob_cone([0.0, 0.50, 0.0], 0.235, 0.50, 0.135, 0.05),
            blob_ellipsoid([-0.075, 0.62, -0.075], [0.085, 0.20, 0.085], 0.05),
            blob_ellipsoid([0.0, 1.02, 0.0], [0.168, 0.085, 0.128], 0.03),
            blob_ellipsoid([0.0, 1.20, 0.0], [0.150, 0.170, 0.105], 0.05),
            blob_ellipsoid([-0.066, 1.27, -0.075], [0.058, 0.058, 0.055], 0.03),
            blob_ellipsoid([0.066, 1.27, -0.075], [0.058, 0.058, 0.055], 0.03),
            blob_ellipsoid([-0.155, 1.375, 0.0], [0.060, 0.050, 0.060], 0.03),
            blob_ellipsoid([0.155, 1.375, 0.0], [0.060, 0.050, 0.060], 0.03),
        ];
        for (x, z, r) in [
            (0.03, -0.215, 0.030),
            (0.10, -0.190, 0.028),
            (0.165, -0.130, 0.030),
            (-0.185, -0.095, 0.028),
            (0.205, 0.02, 0.030),
            (-0.205, 0.05, 0.030),
            (-0.03, 0.215, 0.032),
            (0.12, 0.180, 0.030),
        ] {
            folds.push(blob_capsule([x, 0.36, z], r, 0.36, id_quat(), 0.022));
        }
        let mut parts = vec![prim(
            blob_group(folds, 44, self.gown.into()),
            [0.0; 3],
            id_quat(),
        )];
        // The mantle, over one shoulder and round the hips.
        parts.push(limb(
            &[
                [-0.13, 0.62, 0.17, 0.035],
                [0.02, 0.98, 0.15, 0.055],
                [0.17, 1.33, 0.07, 0.058],
                [0.145, 1.425, -0.01, 0.050],
                [0.10, 1.26, -0.125, 0.050],
                [-0.03, 1.05, -0.150, 0.056],
                [-0.170, 0.90, -0.08, 0.062],
                [-0.200, 0.80, 0.06, 0.058],
                [-0.06, 0.74, 0.19, 0.050],
            ],
            [9, 4],
            self.mantle,
        ));
        if !still {
            // Its end hangs over the left arm.
            parts.push(limb(
                &[
                    [0.20, 1.06, -0.06, 0.045],
                    [0.245, 0.90, -0.05, 0.060],
                    [0.255, 0.62, -0.03, 0.055],
                    [0.270, 0.42, -0.03, 0.018],
                ],
                [8, 3],
                self.mantle,
            ));
        }
        parts.push(tipped(
            hoop([0.158, 0.016], [6, 20], [0.0, 1.085, 0.0], Coat::Gold),
            id_quat(),
        ));
        parts.push(hoop(
            [0.235, 0.014],
            [6, 24],
            [0.0, 0.055, 0.0],
            self.mantle,
        ));
        for e in [-1.0, 1.0] {
            parts.push(boss(
                [0.042, 0.030, 0.085],
                [6, 10],
                [e * 0.075, 0.022, -0.235],
                Coat::Skin,
            ));
        }
        parts.extend(head(Coat::Skin, Coat::Hair));
        let skin = Coat::Skin;
        let [right, left] = [-1.0, 1.0].map(|e: f32| [e * 0.185, 1.375, 0.0]);
        match self.holds {
            Holds::Arms => {
                parts.extend(arm(right, [-0.36, 1.20, -0.05], [-0.42, 1.40, -0.20], skin));
                parts.extend(arm(left, [0.27, 1.12, 0.02], [0.32, 0.92, -0.14], skin));
                parts.push(limb(
                    &[[-0.43, 0.01, -0.225, 0.014], [-0.43, 2.28, -0.225, 0.014]],
                    [7, 2],
                    Coat::Bark,
                ));
                parts.push(boss(
                    [0.032, 0.13, 0.012],
                    [6, 10],
                    [-0.43, 2.38, -0.225],
                    Coat::Gold,
                ));
                parts.extend(shield([0.36, 0.44, -0.24], 0.42));
                parts.extend(helmet());
            }
            Holds::Wreath => {
                parts.extend(arm(right, [-0.33, 1.30, -0.18], [-0.30, 1.56, -0.36], skin));
                parts.extend(arm(left, [0.33, 1.22, -0.10], [0.28, 1.12, -0.32], skin));
                parts.push(tipped(
                    hoop([0.15, 0.030], [8, 20], [-0.28, 1.70, -0.40], Coat::Gold),
                    upright(),
                ));
                // A palm branch in the other hand.
                parts.push(limb(
                    &[
                        [0.27, 0.94, -0.33, 0.012],
                        [0.30, 1.40, -0.33, 0.014],
                        [0.40, 1.80, -0.30, 0.040],
                        [0.56, 2.02, -0.28, 0.012],
                    ],
                    [7, 4],
                    Coat::Laurel,
                ));
            }
            Holds::Jar => {
                parts.extend(arm(right, [-0.36, 1.46, -0.03], [-0.24, 1.68, -0.02], skin));
                parts.extend(arm(left, [0.27, 1.12, 0.02], [0.25, 0.88, -0.10], skin));
            }
            Holds::Beam => {
                for (e, shoulder) in [(-1.0, right), (1.0, left)] {
                    parts.extend(arm(
                        shoulder,
                        [e * 0.255, 1.10, 0.02],
                        [e * 0.245, 0.84, -0.06],
                        skin,
                    ));
                }
            }
        }
        if self.holds != Holds::Arms {
            parts.push(tipped(
                hoop([0.090, 0.010], [6, 18], [0.0, 1.715, 0.012], Coat::Gold),
                quat_x(-0.25),
            ));
        }
        if self.wings {
            parts.extend(wings());
        }
        parts
    }

    /// Set down at `foot`, `size` times 1.8 m high, turned by `turn`.
    pub fn at(&self, foot: [f32; 3], size: f32, turn: Fp4) -> Vec<Generator> {
        carried(self.drawn(), foot, turn, size)
    }
}

/// A round shield leaning at her side, a gorgon's face in its middle.
fn shield(at: [f32; 3], radius: f32) -> Vec<Generator> {
    let [x, y, z] = at;
    let mut parts = vec![
        disc(radius, 0.06, 28, at, Coat::Gold),
        disc(radius * 0.86, 0.05, 28, [x, y, z - 0.022], Coat::Blue),
        disc(radius * 0.44, 0.05, 20, [x, y, z - 0.040], Coat::Gold),
        boss(
            [radius * 0.26, radius * 0.28, 0.05],
            [8, 14],
            [x, y, z - 0.055],
            Coat::Cream,
        ),
    ];
    let mut face = Relief::new(radius);
    for e in [-1.0, 1.0] {
        face = face.oval(
            Coat::Black,
            [e * 0.10, 0.07, -0.24],
            [0.05, 0.035],
            0.06,
            0.0,
        );
    }
    face = face.oval(Coat::Red, [0.0, -0.10, -0.23], [0.10, 0.05], 0.06, 0.0);
    for i in 0..10 {
        let turn = i as f32 * 0.628 + 0.3;
        let (sin, cos) = turn.sin_cos();
        face = face.oval(
            Coat::Red,
            [0.65 * sin, 0.65 * cos, -0.115],
            [0.055, 0.12],
            0.05,
            turn,
        );
    }
    parts.push(face.at(at, id_quat()));
    parts
}

/// A gold helmet with a red crest, pushed back from the face.
fn helmet() -> Vec<Generator> {
    let mut parts = vec![boss(
        [0.106, 0.105, 0.112],
        [9, 16],
        [0.0, 1.705, 0.022],
        Coat::Gold,
    )];
    let run = [
        [-0.055, 1.77, 0.030],
        [-0.060, 1.88, 0.038],
        [0.05, 1.905, 0.040],
        [0.16, 1.84, 0.038],
        [0.22, 1.68, 0.030],
        [0.23, 1.50, 0.012],
    ];
    let crest: Vec<[f32; 4]> = run.iter().map(|&[z, y, t]| [0.0, y, z, t]).collect();
    parts.push(limb(&crest, [8, 4], Coat::Red));
    parts.push(tipped(
        tooth(0.022, 0.09, 6, [0.0, 1.735, -0.090], Coat::Gold),
        quat_x(-0.4),
    ));
    parts
}

/// A god of bronze, his right arm raised over his head with a torch.
pub(super) fn bronze_god(foot: [f32; 3], size: f32, coat: Coat) -> Vec<Generator> {
    let lean = |angle: f32| quat_z(angle);
    let body = vec![
        blob_capsule([-0.095, 0.70, -0.01], 0.075, 0.17, lean(0.05), 0.04),
        blob_capsule([0.100, 0.70, -0.03], 0.075, 0.17, lean(-0.06), 0.04),
        blob_capsule([-0.105, 0.27, 0.015], 0.052, 0.19, id_quat(), 0.03),
        blob_capsule([0.120, 0.27, 0.02], 0.052, 0.19, lean(0.06), 0.03),
        blob_ellipsoid([-0.105, 0.03, -0.04], [0.045, 0.035, 0.105], 0.02),
        blob_ellipsoid([0.130, 0.03, -0.04], [0.045, 0.035, 0.105], 0.02),
        blob_ellipsoid([0.0, 0.95, 0.0], [0.150, 0.110, 0.105], 0.05),
        blob_ellipsoid([0.0, 1.12, 0.0], [0.130, 0.130, 0.092], 0.05),
        blob_ellipsoid([-0.072, 1.31, -0.035], [0.105, 0.080, 0.080], 0.04),
        blob_ellipsoid([0.072, 1.31, -0.035], [0.105, 0.080, 0.080], 0.04),
        blob_ellipsoid([0.0, 1.38, 0.02], [0.190, 0.060, 0.080], 0.04),
        blob_capsule([0.0, 1.49, 0.0], 0.050, 0.06, id_quat(), 0.03),
        blob_ellipsoid([0.0, 1.635, -0.005], [0.080, 0.105, 0.092], 0.02),
        blob_ellipsoid([0.0, 1.580, -0.060], [0.052, 0.060, 0.045], 0.03),
        blob_ellipsoid([0.0, 1.690, 0.020], [0.100, 0.075, 0.100], 0.02),
    ];
    let mut parts = vec![prim(blob_group(body, 44, coat.into()), [0.0; 3], id_quat())];
    parts.extend(arm(
        [-0.195, 1.385, 0.01],
        [-0.40, 1.52, -0.02],
        [-0.34, 1.80, -0.08],
        coat,
    ));
    parts.extend(arm(
        [0.195, 1.385, 0.01],
        [0.32, 1.15, 0.03],
        [0.40, 0.95, -0.10],
        coat,
    ));
    // A cloak from the shoulder over the arm.
    parts.push(limb(
        &[
            [-0.12, 1.42, 0.08, 0.040],
            [0.10, 1.40, 0.10, 0.055],
            [0.28, 1.18, 0.10, 0.060],
            [0.36, 0.90, 0.06, 0.065],
            [0.39, 0.55, 0.06, 0.050],
            [0.40, 0.34, 0.06, 0.015],
        ],
        [9, 3],
        Coat::Verdigris,
    ));
    parts.push(limb(
        &[
            [-0.33, 1.68, -0.08, 0.018],
            [-0.34, 1.98, -0.09, 0.034],
            [-0.34, 2.06, -0.09, 0.052],
        ],
        [8, 2],
        Coat::Gold,
    ));
    // Rays about his head: he is the sun as well.
    let mut rays = Relief::new(size);
    for i in 0..7 {
        let lean = (i as f32 - 3.0) * 0.42;
        let (sin, cos) = lean.sin_cos();
        rays = rays.oval(
            Coat::Gold,
            [0.20 * sin, 1.70 + 0.20 * cos, 0.02],
            [0.020, 0.13],
            0.020,
            lean,
        );
    }
    let mut parts = carried(parts, foot, id_quat(), size);
    parts.push(rays.at(foot, id_quat()));
    parts
}
