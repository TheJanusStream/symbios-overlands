//! The university town's signs (#972), which its pieces carry in stone, gilt
//! and paint: the owl, the open book and the lamp of learning, and with them
//! its brass lantern - and the leaves that lie about all of them, for it is
//! October.
//!
//! Each is drawn round the origin, facing the front (-Z); a piece sets it
//! down with [`carried`](crate::catalogue::items::util::carried).

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    blade, boss, cone, cushion, cut_round, disc, id_quat, jitter, limb, planted, plus, prim,
    quat_mul, quat_x, quat_z, slab, thrown, tipped, turns,
};
use crate::pds::Generator;

use super::coats::Coat;

/// An owl a metre high on its own feet, in `feathers`: carved, cast or
/// gilt, its eyes and beak in `bright`.
pub(super) fn owl(feathers: Coat, bright: Coat) -> Vec<Generator> {
    let mut parts = vec![
        thrown(
            &[
                (0.0, 0.0),
                (0.15, 0.02),
                (0.25, 0.20),
                (0.27, 0.38),
                (0.22, 0.58),
                (0.25, 0.70),
                (0.25, 0.80),
                (0.17, 0.90),
                (0.0, 0.93),
            ],
            14,
            [0.0; 3],
            feathers,
        ),
        // The beak.
        prim(
            cone(0.035, 0.12, 6, bright.into()),
            [0.0, 0.70, -0.265],
            quat_x(PI - 0.35),
        ),
    ];
    for e in [-1.0_f32, 1.0] {
        // The face's round, the eye and its dark.
        let [x, y] = [e * 0.115, 0.76];
        parts.push(disc(0.125, 0.06, 14, [x, y, -0.225], feathers));
        parts.push(disc(0.070, 0.03, 12, [x, y, -0.255], bright));
        parts.push(disc(0.034, 0.03, 8, [x, y, -0.265], Coat::Dark));
        parts.push(prim(
            cone(0.065, 0.20, 5, feathers.into()),
            [e * 0.155, 0.93, -0.06],
            quat_z(-e * 0.35),
        ));
        // A folded wing, and the claws.
        parts.push(tipped(
            cushion(
                [0.055, 0.27, 0.17],
                [1.0, 0.8],
                [8, 12],
                [e * 0.245, 0.36, 0.02],
                feathers,
            ),
            quat_z(e * 0.10),
        ));
        parts.push(boss(
            [0.075, 0.035, 0.09],
            [6, 8],
            [e * 0.10, 0.03, -0.17],
            bright,
        ));
    }
    parts
}

/// An open book a metre wide, lying on its back on y = 0, its foot to the
/// front: a cover, two swelling leaves and the lines on them.
pub(super) fn open_book(cover: Coat, lines: bool) -> Vec<Generator> {
    let mut parts = vec![slab([1.0, 0.04, 0.72], [0.0, 0.02, 0.0], cover)];
    for e in [-1.0_f32, 1.0] {
        parts.push(tipped(
            cushion(
                [0.235, 0.055, 0.325],
                [0.7, 0.2],
                [8, 16],
                [e * 0.235, 0.075, 0.0],
                Coat::Paper,
            ),
            quat_z(e * 0.05),
        ));
        for i in 0..if lines { 3 } else { 0 } {
            parts.push(tipped(
                slab(
                    [0.30 - 0.06 * (i % 2) as f32, 0.012, 0.030],
                    [e * 0.235, 0.130, 0.16 - 0.15 * i as f32],
                    Coat::Blue,
                ),
                quat_z(e * 0.05),
            ));
        }
    }
    parts
}

/// The lamp of learning, a metre from handle to spout on its foot: a shallow
/// brass bowl, and its flame, `over` metres above what it lights.
pub(super) fn oil_lamp(over: f32) -> Vec<Generator> {
    vec![
        thrown(
            &[
                (0.0, 0.0),
                (0.17, 0.0),
                (0.15, 0.04),
                (0.05, 0.09),
                (0.05, 0.14),
                (0.24, 0.22),
                (0.27, 0.30),
                (0.19, 0.38),
                (0.0, 0.42),
            ],
            16,
            [0.0; 3],
            Coat::Brass,
        ),
        limb(
            &[
                [0.18, 0.27, 0.0, 0.085],
                [0.36, 0.30, 0.0, 0.060],
                [0.48, 0.38, 0.0, 0.050],
            ],
            [8, 4],
            Coat::Brass,
        ),
        limb(
            &[
                [-0.22, 0.32, 0.0, 0.03],
                [-0.40, 0.42, 0.0, 0.03],
                [-0.44, 0.27, 0.0, 0.03],
                [-0.24, 0.22, 0.0, 0.03],
            ],
            [6, 4],
            Coat::Brass,
        ),
        boss([0.05; 3], [6, 8], [0.0, 0.44, 0.0], Coat::Brass),
        lit(
            thrown(
                &[
                    (0.0, 0.0),
                    (0.055, 0.05),
                    (0.065, 0.11),
                    (0.03, 0.22),
                    (0.0, 0.32),
                ],
                8,
                [0.48, 0.39, 0.0],
                Coat::Lamp,
            ),
            Lamp::Flame { over },
        ),
    ]
}

/// A six-sided brass lantern 0.62 high on y = 0: a glowing glass between a
/// floor and a hat, six bars round it. Its glass is the lamp, `over` metres
/// above what it lights; `None` hangs one that has no light of its own.
pub(super) fn lantern(metal: Coat, over: Option<f32>) -> Vec<Generator> {
    let glass = cut_round(
        &[(0.0, 0.0), (0.090, 0.0), (0.135, 0.34), (0.0, 0.34)],
        6,
        [0.0, 0.05, 0.0],
        Coat::Lamp,
    );
    let mut parts = vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.07, 0.0),
                (0.115, 0.03),
                (0.115, 0.055),
                (0.0, 0.055),
            ],
            6,
            [0.0; 3],
            metal,
        ),
        match over {
            Some(over) => lit(glass, Lamp::Bulb { over }),
            None => glass,
        },
        cut_round(
            &[
                (0.0, 0.0),
                (0.185, 0.0),
                (0.185, 0.03),
                (0.075, 0.13),
                (0.075, 0.16),
                (0.0, 0.20),
            ],
            6,
            [0.0, 0.385, 0.0],
            metal,
        ),
        boss([0.036, 0.05, 0.036], [6, 8], [0.0, 0.61, 0.0], Coat::Gilt),
    ];
    parts.extend(turns(6).map(|(_, turn)| {
        let bar = |out: f32, y: f32| [out * turn.cos(), y, out * turn.sin(), 0.011];
        limb(&[bar(0.095, 0.04), bar(0.142, 0.40)], [4, 2], metal)
    }));
    parts
}

/// Fallen leaves, one to each of `spots`, as they came down: scarlet, russet
/// and gold in turn, each up to a hand long. `salt` keeps two pieces' leaves
/// from lying alike.
pub(super) fn fallen(spots: &[[f32; 3]], salt: usize) -> Vec<Generator> {
    spots
        .iter()
        .enumerate()
        .map(|(i, &at)| {
            let coat = [Coat::Scarlet, Coat::Gold, Coat::Russet][(i + salt) % 3];
            let long = 0.17 + 0.04 * jitter(i, salt);
            let leaf = blade(
                PI * jitter(i, salt + 7),
                &[
                    [0.0, 0.0, 0.004],
                    [0.35 * long, 0.10 * long, 0.007],
                    [0.70 * long, 0.12 * long, 0.006],
                    [long, 0.02 * long, 0.002],
                ],
                8.0,
                [6, 2],
                coat.into(),
            );
            planted(
                leaf,
                plus(at, [0.0, 0.006, 0.0]),
                quat_mul(quat_x(0.12 * jitter(i, salt + 3)), id_quat()),
            )
        })
        .collect()
}
