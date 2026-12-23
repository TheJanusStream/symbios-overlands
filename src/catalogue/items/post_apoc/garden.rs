//! What grows here (#972): sunflowers, tomatoes on canes, lettuces, poppies,
//! creepers, and grass wherever nobody walks. All of it is leaves and petals
//! cut flat, a few outlines repeated, so that `bind` writes a whole garden
//! into one part.
//!
//! Every plant is drawn round its own foot in one of a few sizes and set
//! down as a stamped copy: a row of them costs a record the rules of one.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    drum, id_quat, jitter, plus, quat_mul, quat_x, quat_y, quat_z, tipped, turned,
};
use crate::pds::{Fp4, Generator};

use super::coats::{CORAL, Coat, SUN};
use super::salvage::{rod, stamped};
use super::stencils::{cut, petals, star};

/// A spray of five pointed leaves, its foot at the middle of its lower edge.
const SPRAY: [[f32; 2]; 23] = [
    [0.47, 0.0],
    [0.53, 0.0],
    [0.62, 0.20],
    [0.80, 0.14],
    [1.0, 0.34],
    [0.82, 0.44],
    [0.63, 0.40],
    [0.78, 0.56],
    [0.80, 0.82],
    [0.62, 0.72],
    [0.55, 0.54],
    [0.58, 0.78],
    [0.49, 1.0],
    [0.39, 0.80],
    [0.44, 0.54],
    [0.33, 0.74],
    [0.13, 0.80],
    [0.18, 0.54],
    [0.36, 0.38],
    [0.17, 0.42],
    [0.0, 0.28],
    [0.20, 0.12],
    [0.38, 0.20],
];

/// Seven blades of grass from one tuft.
const GRASS: [[f32; 2]; 15] = [
    [0.40, 0.0],
    [0.60, 0.0],
    [0.82, 0.34],
    [1.0, 0.52],
    [0.74, 0.42],
    [0.66, 0.36],
    [0.74, 0.86],
    [0.58, 0.44],
    [0.50, 1.0],
    [0.44, 0.44],
    [0.28, 0.80],
    [0.34, 0.36],
    [0.10, 0.62],
    [0.0, 0.40],
    [0.22, 0.30],
];

/// A sunflower's broad leaf, its stalk at the foot.
const BROAD: [[f32; 2]; 9] = [
    [0.46, 0.0],
    [0.54, 0.0],
    [0.92, 0.22],
    [1.0, 0.44],
    [0.80, 0.74],
    [0.5, 1.0],
    [0.20, 0.74],
    [0.0, 0.44],
    [0.08, 0.22],
];

/// A leaf or spray cut to `outline` that grows from `foot`, turned to `yaw`
/// and leaned `out` from upright.
fn leaf(
    outline: &[[f32; 2]],
    [w, h]: [f32; 2],
    foot: [f32; 3],
    yaw: f32,
    out: f32,
    coat: Coat,
) -> Generator {
    // Leaned toward the front, then turned: it grows out along the yaw.
    let turn = quat_mul(quat_y(yaw), quat_x(-out));
    let middle = plus(foot, turned(turn, [0.0, h / 2.0, 0.0]));
    cut(outline, [w, h], middle, turn, coat)
}

/// One spray `size` across about `at`: for a roof or a rib a creeper has
/// grown over.
pub(super) fn spray(size: f32, at: [f32; 3], turn: Fp4, coat: Coat) -> Generator {
    cut(&SPRAY, [size; 2], at, turn, coat)
}

/// The same scatter as [`jitter`], in one of three steps, so that plants of
/// one bed share their rules.
fn step(i: usize, salt: usize) -> f32 {
    (jitter(i, salt) * 1.49).round()
}

/// `v` to the nearest `notch`: plants of nearly one size are of one, and a
/// record holds the rules of each size once.
fn sized(v: f32, notch: f32) -> f32 {
    (v / notch).round().max(1.0) * notch
}

/// The plant `parts`, drawn round its own foot, planted at `foot` and turned
/// to `yaw`.
fn planted(parts: Vec<Generator>, foot: [f32; 3], yaw: f32) -> Vec<Generator> {
    stamped(parts, foot, quat_y(yaw))
}

/// A bush of `n` sprays, about `r` across its half and `h` high, darker
/// below than on top.
pub(super) fn bush(foot: [f32; 3], r: f32, h: f32, n: usize, salt: usize) -> Vec<Generator> {
    let [r, h] = [sized(r, 0.08), sized(h, 0.08)];
    let sprays = (0..n)
        .map(|i| {
            let low = i % 3 != 0;
            let yaw = TAU * 0.382 * i as f32;
            let size = h * if low { 0.80 } else { 1.0 };
            let coat = match i % 5 {
                0 | 2 | 3 => Coat::Leaf,
                1 => Coat::Shade,
                _ => Coat::Shoot,
            };
            let out = if low { 0.95 } else { 0.38 };
            let from = turned(quat_y(yaw), [0.0, 0.0, -0.30 * r]);
            leaf(&SPRAY, [0.95 * size, size], from, yaw, out, coat)
        })
        .collect();
    planted(sprays, foot, salt as f32)
}

/// A lettuce, or a cabbage where it is large.
pub(super) fn lettuce(foot: [f32; 3], r: f32, salt: usize) -> Vec<Generator> {
    let r = sized(r, 0.04);
    let leaves = (0..7)
        .map(|i| {
            let inner = i >= 4;
            let yaw = TAU * 0.27 * i as f32;
            let coat = if inner { Coat::Shoot } else { Coat::Leaf };
            let size = if inner { 0.85 * r } else { 1.2 * r };
            let out = if inner { 0.45 } else { 1.05 };
            leaf(&BROAD, [1.1 * r, size], [0.0; 3], yaw, out, coat)
        })
        .collect();
    planted(leaves, foot, salt as f32)
}

/// Grass where a wall or a tyre meets the ground.
pub(super) fn grass(foot: [f32; 3], h: f32, salt: usize) -> Vec<Generator> {
    let h = sized(h, 0.08);
    let blades = (0..3)
        .map(|i| {
            let yaw = 1.05 * i as f32;
            let coat = if i == 1 { Coat::Shoot } else { Coat::Leaf };
            leaf(&GRASS, [1.1 * h, h], [0.0; 3], yaw, 0.12, coat)
        })
        .collect();
    planted(blades, foot, salt as f32)
}

/// A sunflower `h` high whose head, `r` across its half, looks along `yaw`
/// (0 is the front) and a little up.
pub(super) fn sunflower(foot: [f32; 3], h: f32, r: f32, yaw: f32) -> Vec<Generator> {
    let [h, r] = [sized(h, 0.1), sized(r, 0.03)];
    let mut parts = vec![
        rod([0.0; 3], [0.0, 0.60 * h, 0.05], 0.022, Coat::Stem),
        rod([0.0, 0.59 * h, 0.05], [0.0, h, -0.03], 0.018, Coat::Stem),
    ];
    // Two pairs of leaves, the upper one a sixth of a turn on.
    let apart = sized(0.14 * h, 0.06);
    let pair = [(FRAC_PI_2, 0.0, Coat::Leaf), (-1.07, apart, Coat::Shade)]
        .map(|(yaw, y, coat)| leaf(&BROAD, [1.25 * r, 1.7 * r], [0.0, y, 0.0], yaw, 1.15, coat));
    for (k, y) in [0.26, 0.55].into_iter().enumerate() {
        parts.extend(planted(pair.to_vec(), [0.0, y * h, 0.045], k as f32));
    }
    let ring = star(11, 0.60);
    let flat = |radius: f32, thick: f32, out: f32, coat: Coat| {
        tipped(
            drum(radius, thick, 16, [0.0, 0.0, -out], coat),
            quat_x(FRAC_PI_2),
        )
    };
    let head = vec![
        cut(&ring, [2.0 * r; 2], [0.0; 3], id_quat(), SUN),
        cut(
            &ring,
            [1.76 * r; 2],
            [0.0, 0.0, -0.018],
            quat_z(0.29),
            Coat::Lemon,
        ),
        flat(0.46 * r, 0.05, 0.02, Coat::Seeds),
        flat(0.24 * r, 0.05, 0.028, Coat::Wood),
        flat(0.40 * r, 0.04, -0.012, Coat::Stem),
    ];
    parts.extend(stamped(head, [0.0, h, -0.05], quat_x(0.30)));
    planted(parts, foot, yaw)
}

/// `n` flowers of five petals on thin stalks, strewn within `r` of `foot`
/// and about `h` high.
pub(super) fn flowers(
    foot: [f32; 3],
    r: f32,
    h: f32,
    n: usize,
    coats: [Coat; 2],
    salt: usize,
) -> Vec<Generator> {
    let [r, h] = [sized(r, 0.04), sized(h, 0.06)];
    let blossoms = coats.map(|coat| {
        vec![
            cut(&petals(5), [0.17; 2], [0.0; 3], id_quat(), coat),
            tipped(
                drum(0.026, 0.030, 8, [0.0, 0.0, -0.006], Coat::Seeds),
                quat_x(FRAC_PI_2),
            ),
        ]
    });
    let mut parts = Vec::new();
    for i in 0..n {
        let turn = TAU * 0.382 * i as f32;
        let out = r * ((i as f32 + 0.5) / n as f32).sqrt();
        let high = h * (1.0 + 0.16 * step(i, 2));
        let [x, z] = [out * turn.cos(), out * turn.sin()];
        let top = [1.12 * x, high, 1.12 * z];
        parts.push(rod([0.8 * x, 0.0, 0.8 * z], top, 0.010, Coat::Stem));
        let up = quat_mul(quat_y(-turn + FRAC_PI_2), quat_x(1.05));
        parts.extend(stamped(blossoms[(i % 3 == 1) as usize].clone(), top, up));
    }
    planted(parts, foot, salt as f32)
}

/// A tomato plant up its cane, `h` high, with `n` fruits.
pub(super) fn tomato(foot: [f32; 3], h: f32, n: usize, salt: usize) -> Vec<Generator> {
    let h = sized(h, 0.1);
    let mut parts = vec![rod([0.0; 3], [0.0, 1.12 * h, 0.0], 0.012, Coat::Wood)];
    let high = |i: usize| h * (0.06 + 0.13 * i as f32);
    let yaw = |i: usize| TAU * 0.382 * i as f32;
    let wide = |i: usize| h * [0.42, 0.32, 0.22][i / 3];
    for i in 0..7 {
        let coat = if i % 3 == 1 { Coat::Shade } else { Coat::Leaf };
        let foot = [0.0, high(i), 0.0];
        parts.push(leaf(&SPRAY, [wide(i); 2], foot, yaw(i), 0.95, coat));
    }
    // The lowest leaf hides what hangs under it: the fruits begin above.
    for i in 1..=n.min(6) {
        // Each under a leaf of its own.
        let turn = quat_mul(quat_y(yaw(i)), quat_x(-0.95));
        let on = plus(
            [0.0, high(i), 0.0],
            turned(turn, [0.0, 0.42 * wide(i), 0.0]),
        );
        let ripe = if i % 3 == 2 { SUN } else { Coat::Tomato };
        parts.push(drum(0.042, 0.066, 10, plus(on, [0.0, -0.018, 0.0]), ripe));
    }
    planted(parts, foot, salt as f32)
}

/// A creeper over a wall that faces the front once turned by `turn`: tufts
/// of three sprays that lie on the wall along `path`, its points given on
/// the wall, and the stem that carries them.
pub(super) fn creeper(
    path: &[[f32; 2]],
    size: f32,
    at: [f32; 3],
    turn: Fp4,
    salt: usize,
) -> Vec<Generator> {
    // Two makes of tuft, their sprays one over the other up the wall or
    // side by side along it.
    let tuft = |k: usize, level: bool| -> Vec<Generator> {
        let coats = [
            [Coat::Shade, Coat::Leaf, Coat::Shoot],
            [Coat::Leaf, Coat::Shoot, Coat::Leaf],
        ];
        (0..3)
            .map(|i| {
                let along = 0.42 * size * (i as f32 - 1.0);
                let off = 0.22 * size * jitter(i, 3 * k + 1);
                let [x, y] = if level { [along, off] } else { [off, along] };
                let out = 0.010 + 0.011 * i as f32 + 0.004 * k as f32 + 0.05 * size;
                let lie = quat_mul(quat_x(-0.10), quat_z(1.1 * jitter(i, k + 2)));
                spray(size, [x, y, -out], lie, coats[k][i])
            })
            .collect()
    };
    let mut parts = Vec::new();
    let mut count = salt;
    for pair in path.windows(2) {
        let [[ax, ay], [bx, by]] = [pair[0], pair[1]];
        let run = [bx - ax, by - ay];
        let out = -0.012 - 0.05 * size;
        parts.push(rod([ax, ay, out], [bx, by, out], 0.014, Coat::Stem));
        let n = (run[0].hypot(run[1]) / (1.26 * size)).ceil().max(1.0) as usize;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let wild = [jitter(count, salt), jitter(count, salt + 1)];
            let [x, y] = [0, 1].map(|k| pair[0][k] + run[k] * t + 0.10 * size * wild[k]);
            let level = run[0].abs() > run[1].abs();
            let one = tuft(count % 2, level);
            parts.extend(stamped(one, [x, y, 0.0], id_quat()));
            count += 1;
        }
    }
    stamped(parts, at, turn)
}

/// A box of soil for a sill or a wall's foot is the piece's own; what stands
/// in it, `long` metres along X, is this: greens and flowers by turns.
pub(super) fn row(foot: [f32; 3], long: f32, size: f32, salt: usize) -> Vec<Generator> {
    let n = (long / (1.1 * size)).round().max(1.0) as usize;
    let mut parts = Vec::new();
    for i in 0..n {
        let x = long * ((i as f32 + 0.5) / n as f32 - 0.5);
        let at = plus(foot, [x, 0.0, 0.0]);
        match (i + salt) % 3 {
            0 => parts.extend(bush(at, 0.4 * size, size, 6, 1)),
            1 => parts.extend(flowers(at, 0.45 * size, 1.15 * size, 4, [CORAL, SUN], 2)),
            _ => parts.extend(lettuce(at, 0.60 * size, 3)),
        }
    }
    parts
}
