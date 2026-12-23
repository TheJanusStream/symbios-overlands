//! What the land brings into town (#972): cactus in bloom, agave, red
//! rocks, dry grass, bleached skulls, and who lives among them - a vulture,
//! a crow, a horned lizard, a burro.
//!
//! A plant stands on the origin; a beast stands there too and looks to the
//! front (-Z). None is solid until [`firm`] makes it so.
//!
//! [`firm`]: crate::catalogue::items::util::firm

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    bind, blob_ellipsoid, blob_group, boss, carried, cushion, id_quat, jitter, limb, plus, prim,
    quat_mul, quat_x, quat_y, quat_z, round, tipped, turned,
};
use crate::pds::Generator;

use super::coats::Coat;
use super::joinery::{rod, rods};

/// A few small flowers round `at`, their cups up and out.
fn blooms(at: [f32; 3], out: f32, count: usize, size: f32, coat: Coat) -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..count {
        let turn = TAU * (i as f32 + 0.3) / count as f32;
        let foot = plus(at, round(turn, out, -0.4 * out));
        let tip = plus(foot, round(turn, 0.55 * size, 0.9 * size));
        parts.push(rod(tip, foot, [0.62 * size, 0.20 * size], coat));
        parts.push(rod(
            foot,
            plus(foot, round(turn, 0.62 * size, 1.05 * size)),
            [0.22 * size, 0.26 * size],
            Coat::Yellow,
        ));
    }
    parts
}

/// A saguaro `tall`, with arms: which way each reaches, how high it leaves
/// the stem and how high it ends, as shares of the whole. The first part is
/// its stem.
pub(in crate::catalogue::items) fn saguaro(tall: f32, arms: &[(f32, f32, f32)]) -> Vec<Generator> {
    let r = 0.055 * tall + 0.05;
    let h = tall;
    let mut parts = vec![limb(
        &[
            [0.0, 0.0, 0.0, r * 0.80],
            [0.01, 0.25 * h, 0.0, r * 0.96],
            [0.0, 0.60 * h, 0.01, r],
            [0.0, 0.90 * h, 0.0, r * 0.88],
            [0.0, 0.985 * h, 0.0, r * 0.45],
        ],
        [16, 4],
        Coat::Cactus,
    )];
    let mut flowers = blooms([0.0, h, 0.0], r * 0.42, 5, r * 0.52, Coat::Pink);
    for &(turn, from, to) in arms {
        let on = |out: f32, up: f32, thick: f32| {
            let [x, y, z] = round(turn, out, up * h);
            [x, y, z, thick]
        };
        let (a, bow) = (r * 0.66, r * 2.5);
        parts.push(limb(
            &[
                on(0.4 * r, from, a * 0.86),
                on(bow * 0.78, from + 0.012, a * 0.94),
                on(bow * 1.02, from + 0.095, a),
                on(bow, (from + to) / 2.0 + 0.04, a),
                on(bow, to - 0.02, a * 0.84),
                on(bow, to, a * 0.40),
            ],
            [14, 4],
            Coat::Cactus,
        ));
        flowers.extend(blooms(
            round(turn, bow, to * h),
            a * 0.40,
            3,
            r * 0.42,
            Coat::Pink,
        ));
    }
    parts.extend(flowers);
    parts
}

/// A prickly pear about `tall`: flat pads on pads, its fruit and flowers on
/// their edges.
pub(in crate::catalogue::items) fn prickly_pear(tall: f32, flower: Coat) -> Vec<Generator> {
    // Where a pad's middle stands, half its width, half its height, its lean
    // and its turn.
    const PADS: [(f32, f32, f32, f32, f32, f32); 7] = [
        (0.00, 0.22, 0.17, 0.24, 0.00, 0.1),
        (-0.205, 0.500, 0.15, 0.19, 0.45, -0.5),
        (0.185, 0.545, 0.16, 0.20, -0.38, 0.6),
        (-0.385, 0.735, 0.11, 0.14, 0.75, 0.2),
        (-0.140, 0.775, 0.12, 0.15, -0.05, -0.3),
        (0.140, 0.840, 0.11, 0.14, 0.12, 0.8),
        (0.395, 0.760, 0.12, 0.14, -0.62, 0.3),
    ];
    let mut parts = Vec::new();
    let mut flowers = Vec::new();
    for (i, (x, y, wide, high, lean, turn)) in PADS.into_iter().enumerate() {
        let at = [x * tall, y * tall, 0.012 * tall * jitter(i, 5)];
        let stand = quat_mul(quat_z(lean), quat_y(turn));
        parts.push(tipped(
            boss(
                [wide * tall, high * tall, 0.045 * tall],
                [8, 14],
                at,
                Coat::CactusFlat,
            ),
            stand,
        ));
        if i >= 3 {
            for k in [-0.5, 0.05, 0.55] {
                let edge = [wide * tall * f32::sin(k), high * tall * f32::cos(k), 0.0];
                let up = plus(at, turned(stand, edge.map(|v| v * 0.95)));
                let tip = plus(at, turned(stand, edge.map(|v| v * 1.28)));
                flowers.push(rod(tip, up, [0.036 * tall, 0.018 * tall], flower));
            }
        }
    }
    parts.extend(bind(flowers));
    parts
}

/// An agave of stiff grey leaves round a heart, each about `long`.
pub(in crate::catalogue::items) fn agave(long: f32) -> Generator {
    let mut parts = Vec::new();
    for i in 0..19 {
        let ring = i / 7;
        let turn = i as f32 * 2.4;
        let rise = [0.38, 0.85, 1.25][ring] + 0.10 * jitter(i, 2);
        let reach = long * [1.0, 0.92, 0.80][ring];
        let on = |t: f32, more: f32| {
            let up = 0.03 + t * reach * (rise + more).sin();
            round(turn, 0.03 + t * reach * (rise + more).cos(), up)
        };
        let half = 0.075 * long;
        parts.push(rod(
            on(0.42, 0.0),
            on(0.0, 0.0),
            [half, half * 0.62],
            Coat::Agave,
        ));
        parts.push(rod(
            on(0.41, 0.0),
            on(0.98, 0.10),
            [half, half * 0.12],
            Coat::Agave,
        ));
    }
    bind(parts).remove(0)
}

/// A barrel cactus, `half` its half width, with a crown of flowers.
pub(in crate::catalogue::items) fn barrel_cactus(half: f32) -> Vec<Generator> {
    let mut parts = vec![boss(
        [half, half * 1.12, half],
        [10, 16],
        [0.0, half * 0.92, 0.0],
        Coat::Cactus,
    )];
    parts.extend(bind(blooms(
        [0.0, half * 2.08, 0.0],
        half * 0.45,
        6,
        half * 0.34,
        Coat::Yellow,
    )));
    parts
}

/// A tuft of dry grass, `tall`.
pub(in crate::catalogue::items) fn tuft(tall: f32, salt: usize) -> Vec<Generator> {
    (0..8)
        .map(|i| {
            let turn = i as f32 * 2.4 + salt as f32;
            let lean = 0.32 + 0.22 * jitter(i, salt);
            let high = tall * (0.78 + 0.22 * jitter(i, salt + 7));
            rod(
                round(turn, 0.03, 0.0),
                round(turn, 0.03 + high * lean, high),
                [0.016, 0.010],
                Coat::Straw,
            )
        })
        .collect()
}

/// A rock of red sandstone in three beds that weathered unevenly, `size`
/// over all, turned by `turn` on `foot`; a `broad` one shows its grain. The
/// first part is its foot.
pub(in crate::catalogue::items) fn sandstone(
    size: [f32; 3],
    foot: [f32; 3],
    turn: f32,
    broad: bool,
) -> Vec<Generator> {
    let [wide, tall, deep] = size;
    let red = if broad { Coat::Rock } else { Coat::RockFlat };
    let beds = [
        (1.0, 0.0, 0.50, [0.0, 0.0], red),
        (0.84, 0.36, 0.24, [0.05, 0.03], Coat::PaleRock),
        (0.76, 0.52, 0.48, [-0.05, 0.02], red),
    ];
    let mut parts = Vec::new();
    for (i, (share, from, high, [x, z], coat)) in beds.into_iter().enumerate() {
        let half = [wide * share / 2.0, tall * high / 2.0, deep * share / 2.0];
        let at = [x * wide, tall * (from + high / 2.0), z * deep];
        parts.push(tipped(
            cushion(half, [0.38, 0.62], [8, 16], at, coat),
            quat_mul(quat_y(0.35 * jitter(i, 11)), quat_z(0.05 * jitter(i, 12))),
        ));
    }
    carried(parts, foot, quat_y(turn), 1.0)
}

/// A loose stone, `size` over all, half sunk where it lies.
pub(in crate::catalogue::items) fn stone(
    size: [f32; 3],
    at: [f32; 3],
    turn: f32,
    coat: Coat,
) -> Generator {
    let half = size.map(|side| side / 2.0);
    tipped(cushion(half, [0.55, 0.70], [6, 12], at, coat), quat_y(turn))
}

/// A longhorn's skull bleached by the sun, `wide` from horn to horn, looking
/// to the front: the middle of its brow at the origin.
pub(super) fn longhorn(wide: f32) -> Vec<Generator> {
    let u = wide;
    let bone = Coat::Bone;
    let mut parts = vec![
        rod(
            [0.0, 0.05 * u, 0.0],
            [0.0, -0.10 * u, -0.02 * u],
            [0.080 * u, 0.090 * u],
            bone,
        ),
        rod(
            [0.0, -0.09 * u, -0.02 * u],
            [0.0, -0.30 * u, -0.05 * u],
            [0.088 * u, 0.052 * u],
            bone,
        ),
        rod(
            [0.0, -0.29 * u, -0.05 * u],
            [0.0, -0.34 * u, -0.055 * u],
            [0.058 * u, 0.050 * u],
            bone,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(rod(
            [e * 0.055 * u, -0.055 * u, -0.07 * u],
            [e * 0.068 * u, -0.055 * u, -0.110 * u],
            [0.032 * u, 0.026 * u],
            Coat::Dark,
        ));
        parts.push(rod(
            [e * 0.022 * u, -0.285 * u, -0.09 * u],
            [e * 0.022 * u, -0.300 * u, -0.108 * u],
            [0.012 * u; 2],
            Coat::Dark,
        ));
        parts.push(rod(
            [0.0, 0.03 * u, 0.0],
            [e * 0.13 * u, 0.045 * u, 0.0],
            [0.050 * u, 0.040 * u],
            bone,
        ));
        parts.extend(rods(
            &[
                [e * 0.12 * u, 0.045 * u, 0.0, 0.040 * u],
                [e * 0.27 * u, 0.050 * u, -0.01 * u, 0.034 * u],
                [e * 0.40 * u, 0.115 * u, -0.04 * u, 0.024 * u],
                [e * 0.47 * u, 0.215 * u, -0.07 * u, 0.014 * u],
                [e * 0.50 * u, 0.300 * u, -0.09 * u, 0.008 * u],
            ],
            Coat::Horn,
        ));
    }
    bind(parts)
}

/// A vulture on its perch, waiting: hunched wings, a ruff, a bare red head.
pub(super) fn vulture(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let parts = vec![
        limb(
            &[
                [0.0, -0.10, 0.20, 0.030],
                [0.0, 0.08, 0.10, 0.090],
                [0.0, 0.26, 0.00, 0.125],
                [0.0, 0.40, -0.05, 0.085],
                [0.0, 0.47, -0.10, 0.050],
            ],
            [10, 3],
            Coat::Feather,
        ),
        boss(
            [0.075, 0.035, 0.075],
            [6, 12],
            [0.0, 0.46, -0.10],
            Coat::Bone,
        ),
        tipped(
            boss(
                [0.055, 0.26, 0.115],
                [8, 12],
                [0.115, 0.22, 0.05],
                Coat::Feather,
            ),
            quat_mul(quat_z(-0.10), quat_x(-0.42)),
        ),
        tipped(
            boss(
                [0.055, 0.26, 0.115],
                [8, 12],
                [-0.115, 0.22, 0.05],
                Coat::Feather,
            ),
            quat_mul(quat_z(0.10), quat_x(-0.42)),
        ),
        rod(
            [0.0, 0.46, -0.11],
            [0.0, 0.535, -0.17],
            [0.026, 0.040],
            Coat::Red,
        ),
        rod(
            [0.0, 0.545, -0.15],
            [0.0, 0.525, -0.225],
            [0.042, 0.028],
            Coat::Red,
        ),
        rod(
            [0.0, 0.525, -0.215],
            [0.0, 0.485, -0.285],
            [0.024, 0.010],
            Coat::Horn,
        ),
        rod(
            [0.05, 0.12, 0.0],
            [0.05, 0.0, -0.02],
            [0.022, 0.018],
            Coat::Bone,
        ),
        rod(
            [-0.05, 0.12, 0.0],
            [-0.05, 0.0, -0.02],
            [0.022, 0.018],
            Coat::Bone,
        ),
    ];
    carried(bind(parts), at, quat_y(turn), 1.0)
}

/// A crow, smaller, its head to one side.
pub(super) fn crow(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let parts = vec![
        limb(
            &[
                [0.0, 0.06, 0.22, 0.022],
                [0.0, 0.09, 0.10, 0.052],
                [0.0, 0.13, -0.02, 0.070],
                [0.0, 0.19, -0.08, 0.050],
                [0.0, 0.22, -0.12, 0.042],
            ],
            [10, 3],
            Coat::Feather,
        ),
        rod(
            [0.0, 0.22, -0.13],
            [0.0, 0.205, -0.22],
            [0.020, 0.010],
            Coat::Horn,
        ),
        rod(
            [0.025, 0.08, 0.0],
            [0.025, 0.0, -0.01],
            [0.010; 2],
            Coat::Horn,
        ),
        rod(
            [-0.025, 0.08, 0.0],
            [-0.025, 0.0, -0.01],
            [0.010; 2],
            Coat::Horn,
        ),
    ];
    carried(bind(parts), at, quat_y(turn), 1.0)
}

/// A horned lizard that basks, `long` from nose to tail.
pub(super) fn lizard(at: [f32; 3], turn: f32, long: f32) -> Vec<Generator> {
    let l = long;
    let skin = Coat::PaleRock;
    let mut parts = vec![limb(
        &[
            [0.0, 0.050 * l, -0.42 * l, 0.045 * l],
            [0.0, 0.075 * l, -0.32 * l, 0.075 * l],
            [0.0, 0.065 * l, -0.24 * l, 0.055 * l],
            [0.0, 0.080 * l, -0.06 * l, 0.125 * l],
            [0.0, 0.055 * l, 0.14 * l, 0.060 * l],
            [0.05 * l, 0.020 * l, 0.32 * l, 0.028 * l],
            [0.12 * l, 0.015 * l, 0.50 * l, 0.010 * l],
        ],
        [10, 3],
        skin,
    )];
    for e in [-1.0, 1.0] {
        for z in [-0.17, 0.08] {
            parts.extend(rods(
                &[
                    [e * 0.08 * l, 0.07 * l, z * l, 0.026 * l],
                    [e * 0.21 * l, 0.09 * l, (z - 0.03) * l, 0.022 * l],
                    [e * 0.24 * l, 0.0, (z - 0.07) * l, 0.018 * l],
                ],
                skin,
            ));
        }
        for i in 0..3 {
            let z = (-0.12 + 0.10 * i as f32) * l;
            parts.push(rod(
                [e * 0.09 * l, 0.10 * l, z],
                [e * 0.16 * l, 0.14 * l, z + 0.02 * l],
                [0.018 * l, 0.010],
                Coat::Horn,
            ));
        }
        parts.push(rod(
            [e * 0.05 * l, 0.12 * l, -0.29 * l],
            [e * 0.09 * l, 0.19 * l, -0.22 * l],
            [0.020 * l, 0.010],
            Coat::Horn,
        ));
    }
    carried(bind(parts), at, quat_y(turn), 1.0)
}

/// A burro that stands and thinks, 1.25 m to the tips of its ears: `load`
/// says whether it carries a blanket and packs.
pub(super) fn burro(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let coat = Coat::Burro;
    let body = prim(
        blob_group(
            vec![
                blob_ellipsoid([0.0, 0.80, -0.22], [0.19, 0.24, 0.26], 0.16),
                blob_ellipsoid([0.0, 0.78, 0.08], [0.21, 0.24, 0.32], 0.16),
                blob_ellipsoid([0.0, 0.82, 0.38], [0.19, 0.23, 0.22], 0.14),
                blob_ellipsoid([0.0, 0.98, -0.47], [0.10, 0.22, 0.12], 0.14),
                blob_ellipsoid([0.0, 1.10, -0.62], [0.10, 0.13, 0.13], 0.10),
                blob_ellipsoid([0.0, 0.98, -0.78], [0.075, 0.085, 0.17], 0.08),
            ],
            44,
            coat.into(),
        ),
        [0.0; 3],
        id_quat(),
    );
    let mut parts = vec![body];
    for e in [-1.0, 1.0] {
        for (z, knee) in [(-0.30, 0.02), (0.42, 0.05)] {
            let x = e * 0.12;
            parts.extend(rods(
                &[
                    [x, 0.72, z, 0.080],
                    [x, 0.40, z + knee, 0.050],
                    [x, 0.10, z, 0.036],
                ],
                coat,
            ));
            parts.push(rod(
                [x, 0.11, z],
                [x, 0.0, z - 0.02],
                [0.040, 0.055],
                Coat::Dark,
            ));
        }
        // Its long ears, one of them turned aside.
        let out = if e > 0.0 { 0.20 } else { 0.10 };
        parts.push(rod(
            [e * (0.06 + out * 0.4), 1.32, -0.56 + out * 0.3],
            [e * 0.05, 1.18, -0.58],
            [0.044, 0.026],
            coat,
        ));
        parts.push(rod(
            [e * (0.06 + out * 0.4), 1.315, -0.56 + out * 0.3],
            [e * (0.07 + out * 0.8), 1.45, -0.55 + out * 0.6],
            [0.044, 0.012],
            coat,
        ));
        parts.push(rod(
            [e * 0.085, 1.10, -0.70],
            [e * 0.105, 1.10, -0.72],
            [0.020, 0.014],
            Coat::Dark,
        ));
    }
    parts.push(cushion(
        [0.072, 0.075, 0.075],
        [0.9; 2],
        [8, 12],
        [0.0, 0.955, -0.885],
        Coat::Muzzle,
    ));
    parts.extend(rods(
        &[
            [0.0, 0.90, 0.57, 0.028],
            [0.0, 0.62, 0.66, 0.020],
            [0.0, 0.48, 0.66, 0.036],
            [0.0, 0.34, 0.65, 0.012],
        ],
        Coat::Dark,
    ));
    // The dark mane, and the cross on its back.
    parts.extend(rods(
        &[
            [0.0, 1.22, -0.55, 0.036],
            [0.0, 1.13, -0.38, 0.034],
            [0.0, 1.00, -0.22, 0.030],
        ],
        Coat::Dark,
    ));
    carried(bind(parts), at, quat_y(turn), 1.0)
}
