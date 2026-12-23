//! What the ships' carvers left on the town, and what lives there (#972):
//! mermaids, a kraken's arms, the sun with a face, dolphins, scrolls and
//! shells, and the parrots that nobody carved.
//!
//! Every figure is drawn round the origin with its face to the front (-Z)
//! and set down by [`carried`]: a [`Mark`] is the place, the turn and the
//! size of one.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    blade, boss, carried, cushion, drum, id_quat, limb, planted, quat_mul, quat_x, quat_y, quat_z,
    slab, tipped, up_along,
};
use crate::pds::{Fp4, Generator};

use super::coats::{BLUE, CREAM, Coat, Hue, RED, YELLOW};
use super::rig::{plate, rod, stamped, turned_up};

/// Where a figure is set down, how it is turned and how large it is.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Mark {
    pub at: [f32; 3],
    pub turn: Fp4,
    pub size: f32,
}

impl Mark {
    /// One that looks to the front.
    pub fn front(at: [f32; 3], size: f32) -> Self {
        Self {
            at,
            turn: id_quat(),
            size,
        }
    }

    /// One turned by `yaw`.
    pub fn yawed(at: [f32; 3], yaw: f32, size: f32) -> Self {
        Self {
            at,
            turn: quat_y(yaw),
            size,
        }
    }

    fn set(self, parts: Vec<Generator>) -> Vec<Generator> {
        carried(parts, self.at, self.turn, self.size)
    }
}

/// How a mermaid holds an arm: its elbow and its hand, on her left (+X) and
/// right side, in her own frame.
pub(in crate::catalogue::items) type Arm = [[f32; 3]; 2];

/// An arm raised to carry what is over her head, and one laid on her hip.
pub(in crate::catalogue::items) const RAISED: Arm = [[0.40, 1.66, -0.05], [0.27, 2.06, -0.06]];
pub(in crate::catalogue::items) const AT_REST: Arm = [[0.36, 1.26, 0.02], [0.17, 1.08, -0.15]];

/// A mermaid 1.95 m tall, standing on the curl of her tail, her hair in
/// waves down to her waist.
pub(in crate::catalogue::items) fn mermaid(
    mark: Mark,
    arms: [Arm; 2],
    hair: Coat,
) -> Vec<Generator> {
    let mut parts = vec![
        // Her tail, from the hips down, round and out to one side.
        limb(
            &[
                [0.0, 1.06, 0.0, 0.135],
                [0.0, 0.88, -0.03, 0.172],
                [0.02, 0.66, -0.06, 0.150],
                [0.08, 0.44, -0.04, 0.115],
                [0.10, 0.25, 0.04, 0.085],
                [0.00, 0.10, 0.08, 0.062],
                [-0.15, 0.08, 0.03, 0.045],
                [-0.27, 0.17, -0.02, 0.030],
            ],
            [12, 3],
            Coat::Scales,
        ),
        limb(
            &[
                [0.0, 1.00, 0.0, 0.130],
                [0.0, 1.16, -0.005, 0.104],
                [0.0, 1.34, -0.010, 0.132],
                [0.0, 1.47, 0.0, 0.122],
                [0.0, 1.55, 0.0, 0.058],
                [0.0, 1.66, -0.015, 0.048],
            ],
            [12, 3],
            Coat::Skin,
        ),
        boss(
            [0.098, 0.128, 0.108],
            [9, 14],
            [0.0, 1.74, -0.020],
            Coat::Skin,
        ),
        tipped(
            drum(0.163, 0.050, 16, [0.0, 1.035, -0.002], Coat::Gold),
            quat_x(0.10),
        ),
        // Hair: a cap, two long locks and a shorter one behind.
        cushion(
            [0.116, 0.122, 0.112],
            [0.95; 2],
            [8, 14],
            [0.0, 1.785, 0.022],
            hair,
        ),
        limb(
            &[
                [0.0, 1.80, 0.09, 0.095],
                [0.02, 1.55, 0.15, 0.105],
                [-0.03, 1.30, 0.17, 0.085],
                [0.03, 1.08, 0.18, 0.030],
            ],
            [9, 3],
            hair,
        ),
        tipped(
            drum(0.120, 0.030, 16, [0.0, 1.835, 0.012], Coat::Gold),
            quat_x(-0.20),
        ),
        slab([0.034, 0.048, 0.030], [0.0, 1.862, -0.110], RED),
        slab([0.054, 0.018, 0.024], [0.0, 1.690, -0.112], RED),
        slab([0.022, 0.044, 0.034], [0.0, 1.735, -0.122], Coat::Skin),
    ];
    for e in [-1.0, 1.0] {
        let fluke = [
            [0.0, 0.0, 0.026],
            [0.10, 0.06, 0.034],
            [0.22, 0.09, 0.024],
            [0.31, 0.06, 0.004],
        ];
        parts.push(planted(
            blade(0.0, &fluke, 3.0, [8, 3], Coat::Scales.into()),
            [-0.26, 0.16, -0.02],
            quat_z(PI - 0.75 + e * 0.62),
        ));
        // Plain steps, no stamp: her size is her mark's.
        parts.extend(turned_up(
            [e * 0.066, 1.309, -0.105],
            &[(0.020, 0.0), (0.060, 0.04), (0.060, 0.092), (0.020, 0.132)],
            Coat::Plain(Hue::Pink),
        ));
        parts.push(slab(
            [0.030, 0.020, 0.018],
            [e * 0.040, 1.765, -0.116],
            Coat::Tar,
        ));
        parts.push(limb(
            &[
                [e * 0.07, 1.82, 0.02, 0.055],
                [e * 0.145, 1.66, 0.02, 0.060],
                [e * 0.165, 1.48, -0.07, 0.056],
                [e * 0.135, 1.30, -0.10, 0.044],
                [e * 0.165, 1.14, -0.09, 0.014],
            ],
            [8, 3],
            hair,
        ));
        let [elbow, hand] = arms[(e > 0.0) as usize];
        parts.push(limb(
            &[
                [e * 0.07, 1.480, 0.0, 0.062],
                [e * 0.175, 1.455, 0.0, 0.056],
                [e * elbow[0], elbow[1], elbow[2], 0.043],
                [e * hand[0], hand[1], hand[2], 0.031],
            ],
            [8, 3],
            Coat::Skin,
        ));
    }
    mark.set(parts)
}

/// A kraken's arm through `path`, suckers down the side that `toward` looks.
pub(in crate::catalogue::items) fn kraken_arm(
    path: &[[f32; 4]],
    toward: [f32; 3],
    coat: Coat,
) -> Vec<Generator> {
    let mut parts = vec![limb(path, [11, 4], coat)];
    for pair in path.windows(2) {
        for t in [0.25, 0.75] {
            let [x, y, z, r] = [0, 1, 2, 3].map(|k| pair[0][k] + (pair[1][k] - pair[0][k]) * t);
            if r < 0.035 {
                continue;
            }
            let [a, b, c] = toward.map(|k| k * r * 0.93);
            let mut sucker = drum(r * 0.42, r * 0.30, 10, [x + a, y + b, z + c], CREAM);
            sucker.transform.rotation = up_along(toward);
            parts.push(sucker);
        }
    }
    parts
}

/// A spiral in the plane of X and Y, `out` its first radius, wound inward
/// through `turns` from `start` round `hub`; it ends in a knob.
pub(in crate::catalogue::items) fn scroll(
    hub: [f32; 3],
    [out, thick]: [f32; 2],
    start: f32,
    turns: f32,
    coat: Coat,
) -> Generator {
    const LAST: usize = 11;
    let run: Vec<[f32; 4]> = (0..=LAST)
        .map(|i| {
            let t = i as f32 / LAST as f32;
            let r = out * (1.0 - 0.80 * t);
            let (s, c) = (start + TAU * turns * t).sin_cos();
            let swell = if i == LAST { 1.0 } else { 1.0 - 0.60 * t };
            [hub[0] + r * c, hub[1] + r * s, hub[2], thick * swell]
        })
        .collect();
    limb(&run, [8, 2], coat)
}

/// The sun with a face, `r` its disc's radius, two kinds of rays round it.
/// Its round cheeks are one solid of its own, all else is an ornament that
/// a second sun of the size shares.
pub(in crate::catalogue::items) fn sun(at: [f32; 3], r: f32, rays: usize) -> Vec<Generator> {
    let mut parts = vec![
        tipped(
            drum(1.05, 0.13, 28, [0.0, 0.0, 0.02], Coat::OldGold),
            quat_x(FRAC_PI_2),
        ),
        plate([0.0, 0.0, -0.10], 0.92, 0.26, Coat::Gold),
        // The nose, broad at its tip.
        limb(
            &[[0.0, 0.26, -0.22, 0.050], [0.0, -0.10, -0.29, 0.125]],
            [8, 2],
            Coat::Gold,
        ),
    ];
    // The smile, and the brows over the eyes.
    let smile = [
        [-0.50, -0.22],
        [-0.29, -0.41],
        [0.0, -0.48],
        [0.29, -0.41],
        [0.50, -0.22],
    ];
    for pair in smile.windows(2) {
        let [[a, b], [c, d]] = [pair[0], pair[1]];
        parts.push(rod([a, b, -0.24], [c, d, -0.24], 0.055, RED));
    }
    for e in [-1.0, 1.0] {
        parts.push(plate([e * 0.36, 0.17, -0.20], 0.165, 0.14, CREAM));
        parts.push(plate([e * 0.34, 0.16, -0.22], 0.085, 0.14, BLUE));
        parts.push(plate([e * 0.58, -0.13, -0.18], 0.12, 0.14, RED));
        for [[a, b], [c, d]] in [[[0.12, 0.34], [0.36, 0.42]], [[0.35, 0.42], [0.60, 0.32]]] {
            parts.push(rod(
                [e * a, b, -0.24],
                [e * c, d, -0.24],
                0.045,
                Coat::OldGold,
            ));
        }
    }
    for i in 0..rays {
        let turn = TAU * (i as f32 + 0.5) / rays as f32;
        let (s, c) = turn.sin_cos();
        let (long, wide, coat) = if i % 2 == 0 {
            (1.62, 0.17, Coat::Gold)
        } else {
            (1.40, 0.13, YELLOW)
        };
        parts.push(limb(
            &[
                [0.88 * c, 0.88 * s, 0.03, wide],
                [long * c, long * s, 0.03, 0.012 / r.min(1.0)],
            ],
            [6, 2],
            coat,
        ));
    }
    let parts = carried(parts, [0.0; 3], id_quat(), r);
    stamped(parts, at, id_quat())
}

/// A parrot 0.55 m tall from its feet to its crown, its tail hanging below
/// the perch: scarlet with blue and yellow wings, or `green`.
pub(in crate::catalogue::items) fn parrot(mark: Mark, green: bool) -> Vec<Generator> {
    let [body, wing] = if green {
        [Coat::Leaf, Coat::LightLeaf]
    } else {
        [RED, BLUE]
    };
    let mut parts = vec![
        limb(
            &[
                [0.0, 0.03, 0.115, 0.045],
                [0.0, 0.14, 0.055, 0.098],
                [0.0, 0.27, 0.0, 0.106],
                [0.0, 0.38, -0.020, 0.078],
                [0.0, 0.47, -0.035, 0.082],
                [0.0, 0.535, -0.035, 0.045],
            ],
            [10, 3],
            body,
        ),
        limb(
            &[
                [0.0, 0.485, -0.095, 0.042],
                [0.0, 0.470, -0.150, 0.034],
                [0.0, 0.425, -0.165, 0.012],
            ],
            [7, 3],
            Coat::Shell,
        ),
        planted(
            blade(
                FRAC_PI_2,
                &[
                    [0.0, 0.0, 0.022],
                    [0.07, -0.20, 0.022],
                    [0.10, -0.40, 0.016],
                    [0.12, -0.56, 0.004],
                ],
                3.0,
                [7, 2],
                body.into(),
            ),
            [0.0, 0.06, 0.11],
            id_quat(),
        ),
    ];
    for e in [-1.0, 1.0] {
        // A folded wing: its coverts yellow, its feathers the other colour.
        parts.push(tipped(
            cushion(
                [0.030, 0.150, 0.085],
                [0.9; 2],
                [8, 12],
                [e * 0.095, 0.215, 0.050],
                wing,
            ),
            quat_mul(quat_x(0.42), quat_z(e * 0.10)),
        ));
        parts.push(tipped(
            cushion(
                [0.030, 0.070, 0.070],
                [0.9; 2],
                [6, 10],
                [e * 0.098, 0.300, 0.012],
                YELLOW,
            ),
            quat_x(0.35),
        ));
        for (out, r, coat) in [(0.066, 0.032, Coat::Shell), (0.078, 0.014, Coat::Tar)] {
            parts.push(tipped(
                drum(r, 0.022, 10, [e * out, 0.490, -0.072], coat),
                quat_z(FRAC_PI_2),
            ));
        }
        parts.push(rod(
            [e * 0.045, -0.01, 0.0],
            [e * 0.045, 0.10, 0.045],
            0.016,
            Coat::Tar,
        ));
    }
    mark.set(parts)
}

/// A dolphin 2 m long, leaping toward +X out of the origin's left: its body
/// bent in one bow.
pub(in crate::catalogue::items) fn dolphin(mark: Mark, coat: Coat, belly: Coat) -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [-0.98, -0.42, 0.0, 0.040],
                [-0.84, -0.10, 0.0, 0.085],
                [-0.55, 0.20, 0.0, 0.165],
                [-0.18, 0.38, 0.0, 0.225],
                [0.20, 0.36, 0.0, 0.225],
                [0.52, 0.20, 0.0, 0.170],
                [0.70, 0.06, 0.0, 0.105],
                [0.90, -0.12, 0.0, 0.040],
            ],
            [12, 3],
            coat,
        ),
        limb(
            &[
                [-0.56, 0.12, 0.0, 0.115],
                [-0.18, 0.26, 0.0, 0.175],
                [0.18, 0.25, 0.0, 0.180],
                [0.48, 0.10, 0.0, 0.130],
                [0.84, -0.13, 0.0, 0.030],
            ],
            [10, 3],
            belly,
        ),
        // The fin on its back.
        planted(
            blade(
                PI,
                &[[0.0, 0.0, 0.10], [0.10, 0.16, 0.075], [0.26, 0.30, 0.008]],
                0.45,
                [8, 3],
                coat.into(),
            ),
            [0.0, 0.52, 0.0],
            id_quat(),
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(planted(
            blade(
                e * 0.85,
                &[
                    [0.0, 0.0, 0.028],
                    [0.18, -0.05, 0.036],
                    [0.40, -0.16, 0.006],
                ],
                2.8,
                [8, 3],
                coat.into(),
            ),
            [-0.98, -0.40, 0.0],
            quat_mul(quat_y(PI), quat_z(-0.55)),
        ));
        parts.push(planted(
            blade(
                e * 2.0,
                &[
                    [0.0, 0.0, 0.026],
                    [0.16, -0.08, 0.034],
                    [0.36, -0.22, 0.005],
                ],
                2.6,
                [8, 3],
                coat.into(),
            ),
            [0.36, 0.16, e * 0.15],
            id_quat(),
        ));
        parts.push(boss(
            [0.024, 0.024, 0.016],
            [6, 8],
            [0.62, 0.14, e * 0.120],
            Coat::Tar,
        ));
    }
    mark.set(parts)
}

/// A scallop shell standing on its hinge, `r` high: a fan of ribs, plain
/// ones for `bind`.
pub(in crate::catalogue::items) fn scallop(at: [f32; 3], r: f32, ribs: usize) -> Vec<Generator> {
    let [x, y, z] = [0.0; 3];
    let mut parts: Vec<Generator> = (0..ribs)
        .map(|i| {
            let u = 2.0 * i as f32 / (ribs - 1) as f32 - 1.0;
            let (s, c) = (u * 1.25).sin_cos();
            let long = r * (1.0 - 0.10 * u * u);
            let wide = r * 1.30 / ribs as f32;
            let coat = [Coat::Shell, Coat::Plain(Hue::Pink)][i % 2];
            let deep = 0.02 * r * (i % 2) as f32;
            limb(
                &[
                    [x + long * s, y + long * c, z - deep, wide],
                    [x + 0.10 * r * s, y + 0.06 * r, z - deep, 0.03 * r + 0.008],
                ],
                [7, 2],
                coat,
            )
        })
        .collect();
    parts.push(slab(
        [r * 0.62, r * 0.17, r * 0.20],
        [x, y + 0.075 * r, z],
        Coat::Shell,
    ));
    stamped(parts, at, id_quat())
}

/// A starfish lying on `at`, plain rods for `bind`.
pub(in crate::catalogue::items) fn starfish(at: [f32; 3], r: f32, turn: f32) -> Vec<Generator> {
    let arms = (0..5)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / 5.0).sin_cos();
            limb(
                &[
                    [0.0, 0.16 * r, 0.0, 0.24 * r],
                    [r * c, 0.05 * r, r * s, 0.07 * r],
                ],
                [6, 2],
                Coat::Plain(Hue::Red),
            )
        })
        .collect();
    stamped(arms, at, quat_y(-turn))
}
