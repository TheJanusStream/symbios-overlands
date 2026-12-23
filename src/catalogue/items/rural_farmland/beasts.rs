//! Who lives on the farm (#972): geese, hens, a cat on every warm spot, a
//! belted cow, the crow that is afraid of nobody.
//!
//! Each beast is drawn round its own foot with its front to -Z, of a few
//! swept limbs: a goose is one line from its tail to its beak.

use crate::catalogue::items::util::{
    boss, carried, cushion, id_quat, limb, quat_y, quat_z, slab, tipped,
};
use crate::pds::Generator;

use super::carpentry::{rod, stood};
use super::coats::Coat;
use super::quilts::cutout;

/// Two eyes on a head: how far apart, how high, how far forward.
fn eyes([x, y, z]: [f32; 3], size: f32) -> Vec<Generator> {
    [-1.0, 1.0]
        .map(|e| {
            rod(
                [e * (x - 0.4 * size), y, z + 0.1 * size],
                [e * (x + 0.5 * size), y, z - 0.2 * size],
                [size; 2],
                Coat::Dark,
            )
        })
        .to_vec()
}

/// What a goose is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Goose {
    Watching,
    Walking,
    Grazing,
}

/// A white goose 0.85 m tall.
pub(super) fn goose(does: Goose) -> Vec<Generator> {
    let mut line = vec![
        [0.0, 0.47, 0.36, 0.014],
        [0.0, 0.42, 0.25, 0.070],
        [0.0, 0.37, 0.10, 0.135],
        [0.0, 0.35, -0.06, 0.148],
        [0.0, 0.38, -0.18, 0.115],
        [0.0, 0.46, -0.25, 0.068],
    ];
    let neck: &[[f32; 4]] = match does {
        Goose::Watching => &[
            [0.0, 0.58, -0.255, 0.044],
            [0.0, 0.72, -0.245, 0.037],
            [0.0, 0.81, -0.275, 0.042],
            [0.0, 0.83, -0.325, 0.047],
            [0.0, 0.82, -0.375, 0.030],
        ],
        Goose::Walking => &[
            [0.0, 0.54, -0.31, 0.044],
            [0.0, 0.63, -0.40, 0.037],
            [0.0, 0.68, -0.48, 0.041],
            [0.0, 0.68, -0.54, 0.046],
            [0.0, 0.66, -0.59, 0.029],
        ],
        Goose::Grazing => &[
            [0.0, 0.47, -0.35, 0.044],
            [0.0, 0.36, -0.45, 0.037],
            [0.0, 0.22, -0.48, 0.040],
            [0.0, 0.14, -0.49, 0.046],
            [0.0, 0.09, -0.50, 0.029],
        ],
    };
    line.extend(neck);
    let [head, beak] = [neck[3], neck[4]];
    let along = [beak[1] - head[1], beak[2] - head[2]];
    let on = |t: f32| [0.0, beak[1] + along[0] * t, beak[2] + along[1] * t];
    let mut parts = vec![
        limb(&line, [10, 2], Coat::Goose),
        rod(on(-0.1), on(1.35), [0.026, 0.012], Coat::Beak),
    ];
    parts.extend(eyes([0.040, head[1] + 0.012, head[2] - 0.012], 0.010));
    for e in [-1.0f32, 1.0] {
        // A wing folded along its side, its tips crossed over the tail.
        parts.push(limb(
            &[
                [e * 0.100, 0.43, -0.16, 0.030],
                [e * 0.128, 0.42, -0.04, 0.062],
                [e * 0.112, 0.43, 0.10, 0.058],
                [e * 0.060, 0.47, 0.26, 0.030],
                [e * 0.020, 0.50, 0.38, 0.010],
            ],
            [8, 2],
            Coat::Goose,
        ));
        let step = if does == Goose::Walking {
            e * 0.07
        } else {
            0.0
        };
        parts.push(rod(
            [e * 0.07, 0.26, 0.02],
            [e * 0.07, 0.02, step],
            [0.020, 0.014],
            Coat::Beak,
        ));
        parts.push(slab(
            [0.085, 0.018, 0.12],
            [e * 0.07, 0.010, step - 0.035],
            Coat::Beak,
        ));
    }
    parts
}

/// A russet hen, `pecking` or looking about.
pub(super) fn hen(pecking: bool) -> Vec<Generator> {
    let mut line = vec![
        [0.0, 0.37, 0.19, 0.012],
        [0.0, 0.31, 0.13, 0.050],
        [0.0, 0.24, 0.05, 0.095],
        [0.0, 0.215, -0.04, 0.100],
    ];
    let neck: [[f32; 4]; 3] = if pecking {
        [
            [0.0, 0.215, -0.13, 0.060],
            [0.0, 0.12, -0.20, 0.036],
            [0.0, 0.065, -0.225, 0.034],
        ]
    } else {
        [
            [0.0, 0.28, -0.115, 0.062],
            [0.0, 0.36, -0.135, 0.038],
            [0.0, 0.405, -0.155, 0.036],
        ]
    };
    line.extend(neck);
    let head = neck[2];
    let [y, z] = [head[1], head[2]];
    let toward = if pecking {
        [-0.050, -0.020]
    } else {
        [-0.012, -0.060]
    };
    let comb = [
        [-0.050, 0.0],
        [0.050, 0.0],
        [0.055, 0.045],
        [0.030, 0.030],
        [0.012, 0.055],
        [-0.010, 0.030],
        [-0.035, 0.045],
    ];
    let mut parts = vec![
        limb(&line, [10, 2], Coat::Hen),
        rod(
            [0.0, y, z],
            [0.0, y + toward[0], z + toward[1]],
            [0.020, 0.010],
            Coat::Beak,
        ),
        tipped(
            cutout(&comb, [0.0, 0.0, 0.0], Coat::Comb),
            quat_y(std::f32::consts::FRAC_PI_2),
        ),
        rod(
            [0.0, y - 0.02, z - 0.03],
            [0.0, y - 0.065, z - 0.035],
            [0.014, 0.018],
            Coat::Comb,
        ),
    ];
    // The comb stands on its head, along it.
    parts[2].transform.translation = crate::pds::Fp3([0.0, y + 0.024, z + 0.05]);
    for e in [-1.0f32, 1.0] {
        parts.push(cushion(
            [0.026, 0.060, 0.095],
            [1.0; 2],
            [6, 10],
            [e * 0.092, 0.245, 0.03],
            Coat::Crust,
        ));
        parts.push(rod(
            [e * 0.045, 0.14, 0.0],
            [e * 0.045, 0.0, -0.01],
            [0.012, 0.010],
            Coat::Beak,
        ));
    }
    parts
}

/// A cat that sits, 0.42 m tall, its tail laid round its feet.
pub(super) fn cat(coat: Coat) -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [0.0, 0.015, 0.075, 0.075],
                [0.0, 0.09, 0.065, 0.108],
                [0.0, 0.19, 0.020, 0.090],
                [0.0, 0.27, -0.015, 0.062],
                [0.0, 0.33, -0.030, 0.050],
            ],
            [12, 2],
            coat,
        ),
        boss([0.062, 0.054, 0.056], [8, 12], [0.0, 0.365, -0.050], coat),
        boss(
            [0.030, 0.022, 0.020],
            [6, 8],
            [0.0, 0.348, -0.098],
            Coat::Goose,
        ),
        boss(
            [0.046, 0.085, 0.030],
            [6, 10],
            [0.0, 0.215, -0.062],
            Coat::Goose,
        ),
        limb(
            &[
                [0.03, 0.030, 0.160, 0.026],
                [0.12, 0.026, 0.120, 0.026],
                [0.145, 0.026, 0.000, 0.025],
                [0.09, 0.026, -0.110, 0.023],
                [0.0, 0.026, -0.140, 0.014],
            ],
            [8, 2],
            coat,
        ),
    ];
    for e in [-1.0f32, 1.0] {
        parts.push(rod(
            [e * 0.036, 0.395, -0.050],
            [e * 0.048, 0.455, -0.045],
            [0.026, 0.010],
            coat,
        ));
        parts.push(rod(
            [e * 0.040, 0.17, -0.045],
            [e * 0.036, 0.012, -0.085],
            [0.030, 0.024],
            coat,
        ));
    }
    parts.extend(eyes([0.026, 0.375, -0.104], 0.009));
    parts
}

/// A cow's head and neck, the middle of the neck's root at the origin: it
/// looks out over a door or a rail.
fn cow_head() -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [0.0, -0.10, 0.10, 0.250],
                [0.0, 0.08, -0.18, 0.185],
                [0.0, 0.20, -0.38, 0.150],
                [0.0, 0.20, -0.52, 0.142],
                [0.0, 0.08, -0.70, 0.112],
                [0.0, -0.04, -0.85, 0.092],
            ],
            [12, 2],
            Coat::Cow,
        ),
        cushion(
            [0.105, 0.080, 0.075],
            [0.9; 2],
            [8, 12],
            [0.0, -0.075, -0.890],
            Coat::Muzzle,
        ),
        // The blaze down its face.
        limb(
            &[
                [0.0, 0.285, -0.545, 0.050],
                [0.0, 0.150, -0.725, 0.040],
                [0.0, 0.030, -0.875, 0.045],
            ],
            [8, 2],
            Coat::Goose,
        ),
    ];
    for e in [-1.0f32, 1.0] {
        parts.push(limb(
            &[
                [e * 0.10, 0.24, -0.42, 0.030],
                [e * 0.22, 0.23, -0.41, 0.052],
                [e * 0.33, 0.17, -0.42, 0.012],
            ],
            [8, 2],
            Coat::Cow,
        ));
        parts.push(limb(
            &[
                [e * 0.07, 0.31, -0.44, 0.032],
                [e * 0.17, 0.38, -0.45, 0.026],
                [e * 0.20, 0.49, -0.50, 0.010],
            ],
            [8, 2],
            Coat::Horn,
        ));
        parts.push(rod(
            [e * 0.040, -0.06, -0.945],
            [e * 0.044, -0.06, -0.972],
            [0.018, 0.014],
            Coat::Dark,
        ));
    }
    parts.extend(eyes([0.128, 0.175, -0.590], 0.022));
    parts
}

/// The cow that looks out over something whose top is at `at`.
pub(super) fn cow_looking_out(at: [f32; 3], yaw: f32) -> Vec<Generator> {
    stood(cow_head(), at, yaw)
}

/// A belted cow, 1.35 m at the shoulder, a bell round her neck.
pub(super) fn cow() -> Vec<Generator> {
    let mut parts = carried(cow_head(), [0.0, 1.10, -0.72], id_quat(), 0.92);
    parts.push(limb(
        &[
            [0.0, 1.14, 0.98, 0.090],
            [0.0, 1.03, 0.86, 0.320],
            [0.0, 0.96, 0.45, 0.375],
            [0.0, 0.92, 0.00, 0.400],
            [0.0, 0.96, -0.45, 0.365],
            [0.0, 1.05, -0.78, 0.250],
        ],
        [14, 2],
        Coat::Cow,
    ));
    parts.push(limb(
        &[
            [0.0, 0.945, 0.24, 0.391],
            [0.0, 0.922, 0.00, 0.412],
            [0.0, 0.940, -0.24, 0.396],
        ],
        [14, 2],
        Coat::Goose,
    ));
    parts.push(boss(
        [0.15, 0.12, 0.17],
        [8, 12],
        [0.0, 0.56, 0.56],
        Coat::Muzzle,
    ));
    for (x, z, back) in [
        (-0.20, -0.58, 0.0),
        (0.20, -0.52, 0.0),
        (-0.22, 0.70, 0.06),
        (0.22, 0.76, 0.06),
    ] {
        parts.push(limb(
            &[
                [x * 0.84, 0.88, z, 0.140],
                [x * 0.96, 0.68, z, 0.112],
                [x, 0.42, z + back, 0.066],
                [x, 0.12, z + back * 0.4, 0.052],
            ],
            [8, 2],
            Coat::Cow,
        ));
        parts.push(rod(
            [x, 0.0, z + back * 0.4 - 0.01],
            [x, 0.13, z + back * 0.4],
            [0.075, 0.056],
            Coat::Dark,
        ));
    }
    parts.push(limb(
        &[
            [0.0, 1.20, 1.00, 0.030],
            [0.02, 1.00, 1.12, 0.022],
            [0.03, 0.60, 1.12, 0.020],
            [0.03, 0.46, 1.12, 0.050],
            [0.03, 0.30, 1.11, 0.012],
        ],
        [8, 2],
        Coat::Cow,
    ));
    // Her bell on its strap.
    parts.push(rod(
        [0.0, 1.216, -0.957],
        [0.0, 1.242, -1.000],
        [0.170, 0.164],
        Coat::Leather,
    ));
    parts.push(rod(
        [0.0, 1.085, -1.055],
        [0.0, 0.955, -1.070],
        [0.042, 0.075],
        Coat::Copper,
    ));
    parts
}

/// A crow that sits on `at`, looking `yaw`.
pub(super) fn crow(at: [f32; 3], yaw: f32) -> Vec<Generator> {
    let coat = Coat::Crow;
    let mut parts = vec![
        limb(
            &[
                [0.0, 0.075, 0.24, 0.012],
                [0.0, 0.095, 0.14, 0.030],
                [0.0, 0.110, 0.05, 0.058],
                [0.0, 0.140, -0.04, 0.060],
                [0.0, 0.195, -0.09, 0.044],
                [0.0, 0.225, -0.12, 0.036],
            ],
            [10, 2],
            coat,
        ),
        rod(
            [0.0, 0.225, -0.14],
            [0.0, 0.205, -0.22],
            [0.022, 0.010],
            Coat::Iron,
        ),
    ];
    for e in [-1.0f32, 1.0] {
        parts.push(limb(
            &[
                [e * 0.046, 0.150, -0.05, 0.020],
                [e * 0.058, 0.125, 0.04, 0.034],
                [e * 0.025, 0.095, 0.19, 0.010],
            ],
            [8, 2],
            coat,
        ));
        parts.push(rod(
            [e * 0.022, 0.07, 0.02],
            [e * 0.022, 0.0, 0.0],
            [0.010; 2],
            Coat::Iron,
        ));
    }
    parts.extend(
        eyes([0.031, 0.237, -0.133], 0.008)
            .into_iter()
            .map(|mut eye| {
                if let Some(common) = eye.kind.common_mut() {
                    common.material = Coat::Gold.into();
                }
                eye
            }),
    );
    stood(parts, at, yaw)
}

/// Feathers of a tail that is no more: an old hat has them.
pub(super) fn feather(at: [f32; 3], lean: f32, coat: Coat) -> Generator {
    let vane = [
        [0.0, 0.0],
        [0.020, 0.05],
        [0.034, 0.14],
        [0.022, 0.24],
        [0.0, 0.29],
        [-0.022, 0.20],
        [-0.020, 0.06],
    ];
    carried(vec![cutout(&vane, [0.0; 3], coat)], at, quat_z(lean), 1.0).remove(0)
}
