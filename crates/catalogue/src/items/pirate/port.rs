//! The port's own masonry (#972): coral stone washed white and pink. Sentry
//! boxes that hang on a wall's corners, windows with turquoise shutters,
//! arches, and the guns' old barrels set up as bollards.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::street::lit_from_dusk;
use crate::items::util::{
    carried, cushion, cut_round, firm, glow, id_quat, jitter, limb, quat_mul, quat_x, quat_y,
    quat_z, slab, thrown, tipped, worn,
};
use crate::pds::{Generator, SovereignMaterialSettings};

use super::coats::{CREAM, Coat, Hue, RED, TEAL};
use super::rig::{knob, plate, ring, rod, stamped, turned_up};

/// Candles behind a window, from dusk on.
pub(in crate::items) fn room_light() -> SovereignMaterialSettings {
    lit_from_dusk(glow([1.0, 0.50, 0.16], 1.4))
}

/// A round sentry box hung on a corner: a stepped corbel, a body with slits
/// all round, a dome with a ball on it. `at` is the middle of its floor.
pub(in crate::items) fn sentry_box(
    at: [f32; 3],
    r: f32,
    high: f32,
    wall: Coat,
    dome: Coat,
) -> Vec<Generator> {
    let h = high;
    let body = [
        (0.0, -1.85),
        (0.22, -1.80),
        (0.34, -1.45),
        (0.52, -1.38),
        (0.60, -1.00),
        (0.76, -0.93),
        (0.84, -0.55),
        (1.12, -0.42),
        (1.12, -0.10),
        (1.0, -0.04),
    ];
    let mut line: Vec<(f32, f32)> = body.iter().map(|(a, b)| (a * r, b * r)).collect();
    line.extend([
        (0.98 * r, h),
        (1.20 * r, h + 0.10),
        (1.20 * r, h + 0.22),
        (0.90 * r, h + 0.24),
        (0.0, h + 0.24),
    ]);
    let cap = [
        (0.0, 0.0),
        (1.06, 0.0),
        (1.04, 0.14),
        (0.86, 0.62),
        (0.50, 0.96),
        (0.16, 1.10),
        (0.13, 1.30),
        (0.0, 1.32),
    ]
    .map(|(a, b)| (a * r, h + 0.22 + b * r));
    let [x, y, z] = at;
    let mut parts = vec![
        firm(cut_round(&line, 18, at, wall)),
        thrown(&cap, 18, at, dome),
        ring([x, y - 0.26 * r, z], 1.17 * r, 0.12 * r, RED),
    ];
    parts.extend(knob([x, y + h + 0.22 + 1.42 * r, z], 0.17 * r, Coat::Gold));
    for i in 0..6 {
        let turn = TAU * (i as f32 + 0.5) / 6.0;
        let (s, c) = turn.sin_cos();
        let slit = vec![
            slab([0.30 * r, 0.44 * h, 0.05], [0.0; 3], CREAM),
            slab([0.16 * r, 0.36 * h, 0.05], [0.0, 0.0, -0.012], Coat::Dark),
        ];
        let at = [x + r * c, y + 0.60 * h, z + r * s];
        parts.extend(stamped(slit, at, quat_y(-turn - FRAC_PI_2)));
    }
    parts
}

/// A window in a wall whose face is z = 0 of its own frame, `size` its
/// opening: candlelight, a cross of bars, a frame, and shutters folded back.
/// All but its light is plain, for `bind`.
pub(in crate::items) fn window(
    at: [f32; 3],
    yaw: f32,
    size: [f32; 2],
    shutters: Option<Coat>,
) -> Vec<Generator> {
    let light = slab([size[0], size[1], 0.05], [0.0, 0.0, -0.008], room_light());
    let mut parts = open_window(at, yaw, size, shutters);
    parts.extend(carried(vec![light], at, quat_y(yaw), 1.0));
    parts
}

/// The same before a hole in the wall, with a room behind it instead of a
/// light: bars and no glass, as the coast is warm.
pub(in crate::items) fn open_window(
    at: [f32; 3],
    yaw: f32,
    [w, h]: [f32; 2],
    shutters: Option<Coat>,
) -> Vec<Generator> {
    let mut parts = vec![
        slab([0.045, h, 0.05], [0.0, 0.0, -0.030], CREAM),
        slab(
            [w + 0.34, 0.10, 0.20],
            [0.0, -h / 2.0 - 0.045, -0.07],
            CREAM,
        ),
        slab([w + 0.30, 0.13, 0.15], [0.0, h / 2.0 + 0.06, -0.055], CREAM),
    ];
    for u in [-1.0, 1.0] {
        parts.push(slab([w, 0.032, 0.045], [0.0, u * h / 6.0, -0.030], CREAM));
        parts.push(slab(
            [0.09, h, 0.12],
            [u * (w / 2.0 + 0.02), 0.0, -0.045],
            CREAM,
        ));
        if let Some(coat) = shutters {
            let wide = w / 2.0 - 0.02;
            let x = u * (w / 2.0 + 0.09 + wide / 2.0);
            parts.push(slab([wide, h - 0.02, 0.06], [x, 0.0, -0.022], coat));
            for v in [-0.33, 0.0, 0.33] {
                parts.push(slab(
                    [wide * 0.74, h * 0.23, 0.03],
                    [x, v * h, -0.048],
                    CREAM,
                ));
                parts.push(slab(
                    [wide * 0.60, h * 0.17, 0.03],
                    [x, v * h, -0.055],
                    coat,
                ));
            }
        }
    }
    stamped(parts, at, quat_y(yaw))
}

/// An arch of dressed stones round an opening `2 * r` wide that springs at
/// `at`, its face to the front: plain blocks standing `proud` of the wall.
pub(in crate::items) fn arch(
    at: [f32; 3],
    r: f32,
    [wide, deep]: [f32; 2],
    coats: [Coat; 2],
) -> Vec<Generator> {
    const STONES: usize = 9;
    (0..STONES)
        .map(|i| {
            let turn = PI * (i as f32 + 0.5) / STONES as f32;
            let (s, c) = turn.sin_cos();
            let key = i == STONES / 2;
            let out = r + wide / 2.0 + if key { 0.05 } else { 0.0 };
            let long = PI * (r + wide / 2.0) / STONES as f32;
            let deep = deep + if key { 0.10 } else { 0.012 * (i % 2) as f32 };
            tipped(
                slab(
                    [wide + if key { 0.12 } else { 0.0 }, long * 1.01, deep],
                    [at[0] + out * c, at[1] + out * s, at[2]],
                    coats[i % 2],
                ),
                quat_z(turn),
            )
        })
        .collect()
}

/// An old gun set muzzle up in the paving as a bollard, a ball in its mouth.
pub(in crate::items) fn bollard(at: [f32; 3], high: f32) -> Generator {
    let h = high;
    firm(cut_round(
        &[
            (0.0, 0.0),
            (0.215 * h, 0.0),
            (0.205 * h, 0.30 * h),
            (0.235 * h, 0.33 * h),
            (0.190 * h, 0.37 * h),
            (0.150 * h, 0.80 * h),
            (0.195 * h, 0.86 * h),
            (0.175 * h, 0.92 * h),
            (0.120 * h, 0.93 * h),
            (0.085 * h, 1.0 * h),
            (0.0, 1.02 * h),
        ],
        14,
        at,
        Coat::Iron,
    ))
}

/// A stout door of upright boards in a frame, its face at z = 0 of its own
/// frame, a ring for its handle; plain but for its boards.
pub(in crate::items) fn door(
    at: [f32; 3],
    yaw: f32,
    [w, h]: [f32; 2],
    leaf: Coat,
) -> Vec<Generator> {
    let leaf = firm(slab([w, h, 0.10], [0.0, h / 2.0, 0.03], leaf));
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.15, h + 0.16, 0.22],
            [e * (w / 2.0 + 0.06), h / 2.0 + 0.08, -0.02],
            CREAM,
        ));
        let y = h * (0.5 + 0.30 * e);
        parts.push(slab([w * 0.92, 0.075, 0.04], [0.0, y, -0.032], Coat::Iron));
    }
    parts.push(slab([w + 0.44, 0.18, 0.28], [0.0, h + 0.09, -0.03], CREAM));
    parts.push(plate(
        [0.30 * w, 0.46 * h, -0.035],
        0.085,
        0.05,
        Coat::Brass,
    ));
    parts.push(plate([0.30 * w, 0.46 * h, -0.045], 0.050, 0.05, Coat::Iron));
    let mut parts = stamped(parts, at, quat_y(yaw));
    parts.extend(carried(vec![leaf], at, quat_y(yaw), 1.0));
    parts
}

/// Bougainvillea over a wall: loose clumps of flowers and leaves on a few
/// twigs, all plain. `run` are the twigs' ends from their foot, `clump` how
/// far a clump reaches. Three clumps are drawn, each turned a new way
/// wherever it hangs.
pub(in crate::items) fn creeper(foot: [f32; 3], run: &[[f32; 3]], clump: f32) -> Vec<Generator> {
    const CLUMPS: usize = 8;
    const LEAVES: usize = 9;
    // Two throws in which every leaf holds to the others and to the twig.
    const THROWS: [usize; 2] = [139, 306];
    let bunch = |kind: usize| -> Vec<Generator> {
        let size = clump * [0.90, 1.15][kind];
        (0..LEAVES)
            .map(|b| {
                let n = LEAVES * kind + b;
                let salt = THROWS[kind];
                let off = [0, 1, 2].map(|a| 0.56 * size * jitter(n, salt + a));
                let turn = quat_mul(
                    quat_y(3.1 * jitter(n, salt + 11)),
                    quat_x(1.4 * jitter(n, salt + 12)),
                );
                let leaf = size * (0.54 + 0.20 * jitter(n, salt + 13));
                let coat = match b {
                    0 | 5 => Coat::Leaf,
                    3 => Coat::LightLeaf,
                    _ => Coat::Bloom,
                };
                tipped(slab([leaf, 0.022, 0.72 * leaf], off, coat), turn)
            })
            .collect()
    };
    let mut parts = Vec::new();
    for (k, end) in run.iter().enumerate() {
        parts.push(rod(foot, *end, 0.024, Coat::Plain(Hue::Oak)));
        for i in 0..CLUMPS {
            let t = 0.26 + 0.78 * i as f32 / (CLUMPS - 1) as f32;
            let salt = 13 * k + 3;
            let mid = [0, 1, 2]
                .map(|a| foot[a] + (end[a] - foot[a]) * t + 0.42 * clump * jitter(i, salt + a));
            let turn = quat_mul(
                quat_y(3.1 * jitter(i, salt + 5)),
                quat_z(0.9 * jitter(i, salt + 6)),
            );
            // Fullest at the twig's end.
            let kind = if t > 0.8 { 1 } else { (i + k) % 2 };
            parts.extend(stamped(bunch(kind), mid, turn));
        }
    }
    parts
}

/// A clay pot of green leaves for a doorstep, plain steps and leaves.
pub(in crate::items) fn pot(at: [f32; 3], r: f32) -> Vec<Generator> {
    let line = [
        (0.66, 0.0),
        (0.95, 1.24),
        (1.10, 1.26),
        (1.10, 1.45),
        (0.90, 1.47),
    ];
    let line = line.map(|(a, y)| (a * r, y * r));
    let mut parts = turned_up([0.0; 3], &line, Coat::Plain(Hue::Clay));
    let run = [[0.0, 1.40], [0.62, 2.75], [1.42, 3.20], [2.05, 2.72]];
    parts.extend(leaves(&run.map(|p| p.map(|v| v * r)), 0.46 * r, 7));
    stamped(parts, at, id_quat())
}

/// A tuft of `count` leaves out of one root, each through `run` - out and up
/// - and `wide` metres across, in two greens.
fn leaves(run: &[[f32; 2]], wide: f32, count: usize) -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..count {
        let turn = quat_y(TAU * i as f32 / count as f32 + 0.5 * jitter(i, 21));
        let size = 1.0 + 0.26 * jitter(i, 22);
        let last = run.len() - 2;
        for (k, pair) in run.windows(2).enumerate() {
            let [[a, b], [c, d]] = [pair[0], pair[1]].map(|p| p.map(|v| v * size));
            // Broadest in the middle, a point at the end.
            let wide = wide * if k == last { 0.55 } else { 1.0 };
            let long = (c - a).hypot(d - b) * 1.08;
            let leaf = tipped(
                slab(
                    [long, 0.012, wide],
                    [(a + c) / 2.0, (b + d) / 2.0, 0.0],
                    [Coat::Leaf, Coat::LightLeaf][i % 2],
                ),
                quat_z((d - b).atan2(c - a)),
            );
            parts.extend(carried(vec![leaf], [0.0; 3], turn, 1.0));
        }
    }
    parts
}

/// A round plate painted with a compass rose, its face to the front.
pub(in crate::items) fn compass(at: [f32; 3], r: f32) -> Vec<Generator> {
    let mut parts = vec![
        plate([0.0, 0.0, 0.02], 1.07 * r, 0.12, Coat::Gold),
        plate([0.0, 0.0, -0.01], 0.95 * r, 0.10, CREAM),
        plate([0.0, 0.0, -0.02], 0.10 * r, 0.16, Coat::Gold),
    ];
    for i in 0..8 {
        let (s, c) = (TAU * i as f32 / 8.0).sin_cos();
        let (long, wide, coat) = if i % 2 == 0 {
            (0.86 * r, 0.105 * r, RED)
        } else {
            (0.60 * r, 0.085 * r, TEAL)
        };
        parts.push(limb(
            &[
                [0.06 * r * c, 0.06 * r * s, -0.045, wide],
                [long * c, long * s, -0.045, 0.012],
            ],
            [6, 2],
            coat,
        ));
    }
    stamped(parts, at, id_quat())
}

/// A merlon with a round head, `size` its breadth, height and thickness, on
/// the wall's sill at `at`, its face to the front turned by `yaw`. Solid,
/// for `bind_walls`.
pub(in crate::items) fn merlon(
    at: [f32; 3],
    yaw: f32,
    [wide, high, thick]: [f32; 3],
    coat: Coat,
) -> Vec<Generator> {
    let r = wide / 2.0;
    let neck = high - r;
    let parts = vec![
        firm(slab(
            [wide, neck + 0.06, thick],
            [0.0, neck / 2.0 - 0.03, 0.0],
            coat,
        )),
        firm(plate([0.0, neck, 0.0], r - 0.004, thick - 0.008, coat)),
    ];
    carried(parts, at, quat_y(yaw), 1.0)
}

/// A corner of the quay, `high` metres over the ground: a block of coral
/// stone under a paved top, its foot deep in the ground. The first part is
/// the block, the root of what stands on it.
pub(in crate::items) fn quay([w, d]: [f32; 2], high: f32) -> (Generator, Generator) {
    const DEEP: f32 = 0.30;
    let body = high + DEEP - 0.09;
    (
        firm(worn(
            [w - 0.10, body, d - 0.10],
            0.07,
            [0.0, high - 0.09 - body / 2.0, 0.0],
            Coat::Coral,
        )),
        firm(worn(
            [w, 0.13, d],
            0.045,
            [0.0, high - 0.065, 0.0],
            Coat::Flags,
        )),
    )
}

/// How a bank of sand rounds off, upward and across.
const BANK: [f32; 2] = [0.75, 0.90];

/// How high such a bank lies at the place `x`, `z`.
pub(in crate::items) fn lie([a, b]: [f32; 2], high: f32, [x, z]: [f32; 2]) -> f32 {
    let [up, across] = BANK;
    let out = (x / a).abs().powf(2.0 / across) + (z / b).abs().powf(2.0 / across);
    high * (1.0 - out.powf(across / up)).max(0.0).powf(up / 2.0)
}

/// A low bank of sand, `half` its reach on X and Z, `high` over the ground:
/// a root one walks up onto.
pub(in crate::items) fn bank(half: [f32; 2], high: f32) -> Generator {
    firm(cushion(
        [half[0], high, half[1]],
        BANK,
        [10, 28],
        [0.0; 3],
        Coat::Sand,
    ))
}

/// Beach grass: a tuft of `count` blades that bend outward.
pub(in crate::items) fn tuft(at: [f32; 3], high: f32, count: usize) -> Vec<Generator> {
    // Tufts of nearly one height are one tuft, turned.
    let high = (high * 5.0).round() / 5.0;
    let run = [[0.0, -0.05], [0.16, 0.55], [0.44, 0.98]].map(|p| p.map(|v| v * high));
    let turn = quat_y(7.0 * at[0] + 3.0 * at[2]);
    stamped(leaves(&run, 0.075 * high, count), at, turn)
}
