//! What hangs, stands and grows in the night market (#972), shared by every
//! piece: paper lanterns and their strings, ducts, fans, a cooler, a water
//! tank, washing, a shrine with its incense, pots of green, stools.
//!
//! The parts come back as a plain list in the piece's own frame. Hand the
//! whole list to [`packed`](super::pack::packed) before it is nested: nearly
//! everything here is a box, a rod or a [`Sketch`], which it writes into a
//! few nodes, coat by coat.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{
    blob_capsule, blob_cone, blob_ellipsoid, blob_group, boss, carried, drum, hoop, id_quat,
    jitter, limb, plus, prim, quat_mul, quat_x, quat_y, slab, tipped, turned, turns, up_along,
    upright,
};
use crate::pds::Generator;

use super::coats::Coat;
use super::tubes::Sketch;

/// A paper lantern hung at `at`, its own string's lower end, `r` wide: a
/// belly of ribbed paper between two black rings, and a tassel.
pub(super) fn lantern(sketch: &mut Sketch, at: [f32; 3], r: f32, paper: Coat) {
    sketch.paper(paper, at, r, false);
}

/// A long lantern, the kind outside a cookshop: a drum of paper.
pub(super) fn long_lantern(sketch: &mut Sketch, at: [f32; 3], r: f32, paper: Coat) {
    sketch.paper(paper, at, r, true);
}

/// The point `t` of the way along a cable from `a` to `b` that sags by `sag`
/// at its middle.
pub(super) fn hung(a: [f32; 3], b: [f32; 3], sag: f32, t: f32) -> [f32; 3] {
    let [x, y, z] = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
    [x, y - 4.0 * sag * t * (1.0 - t), z]
}

/// A cable from `a` to `b`, sagging by `sag`, in `n` straight lengths.
pub(super) fn cable(
    sketch: &mut Sketch,
    coat: Coat,
    a: [f32; 3],
    b: [f32; 3],
    sag: f32,
    n: usize,
    r: f32,
) {
    let run: Vec<[f32; 3]> = (0..=n)
        .map(|i| hung(a, b, sag, i as f32 / n as f32))
        .collect();
    sketch.line(coat, &run, r);
}

/// A string of `n` lanterns, `r` wide, from `a` to `b`.
pub(super) fn string(
    sketch: &mut Sketch,
    a: [f32; 3],
    b: [f32; 3],
    sag: f32,
    n: usize,
    r: f32,
    papers: &[Coat],
) {
    cable(sketch, Coat::Iron, a, b, sag, (n + 1).max(5), 0.012);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        lantern(sketch, hung(a, b, sag, t), r, papers[i % papers.len()]);
    }
}

/// A cooler on a wall that faces the front: its case about `at`, its fan
/// behind a ring, its brackets.
pub(super) fn cooler(at: [f32; 3], case: Coat) -> Vec<Generator> {
    let front = at[2] - 0.17;
    let mut parts = vec![
        slab([0.86, 0.62, 0.34], at, case),
        tipped(
            drum(0.25, 0.03, 16, plus(at, [0.12, 0.0, -0.175]), Coat::Dark),
            quat_x(PI / 2.0),
        ),
        slab([0.94, 0.05, 0.40], plus(at, [0.0, -0.33, 0.0]), Coat::Iron),
    ];
    for (_, turn) in turns(3) {
        let (s, c) = (turn + 0.3).sin_cos();
        parts.push(limb(
            &[
                [at[0] + 0.12, at[1], front - 0.02, 0.035],
                [
                    at[0] + 0.12 + 0.21 * c,
                    at[1] + 0.21 * s,
                    front - 0.02,
                    0.045,
                ],
            ],
            [6, 2],
            Coat::Zinc,
        ));
    }
    for k in 0..3 {
        let y = at[1] - 0.16 + 0.16 * k as f32;
        parts.push(slab(
            [0.14, 0.05, 0.02],
            [at[0] - 0.29, y, front - 0.005],
            Coat::Iron,
        ));
    }
    parts
}

/// A round duct through `points`, `r` thick, with a collar at every bend.
pub(super) fn duct(points: &[[f32; 3]], r: f32, coat: Coat) -> Vec<Generator> {
    let mut parts = Vec::new();
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let run = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let past = |p: [f32; 3], by: f32| plus(p, run.map(|v| v / long * by));
        let ([ax, ay, az], [bx, by, bz]) = (past(a, -r * 0.45), past(b, r * 0.45));
        parts.push(limb(&[[ax, ay, az, r], [bx, by, bz, r]], [12, 2], coat));
        for end in [past(a, r * 1.25), past(b, -r * 1.25)] {
            let ([ax, ay, az], [bx, by, bz]) = (past(end, -0.03), past(end, 0.03));
            parts.push(limb(
                &[[ax, ay, az, r * 1.13], [bx, by, bz, r * 1.13]],
                [12, 2],
                Coat::Iron,
            ));
        }
    }
    parts
}

/// A water tank on four legs, its foot at `at`: a hooped tub `r` wide and `h`
/// high under a pointed lid.
pub(super) fn tank(at: [f32; 3], r: f32, h: f32, legs: f32, tub: Coat) -> Vec<Generator> {
    let mut parts = Vec::new();
    let s = r * 0.72;
    for [x, z] in [[-s, -s], [s, -s], [s, s], [-s, s]] {
        parts.push(slab(
            [0.08, legs + 0.1, 0.08],
            plus(at, [x, legs / 2.0, z]),
            Coat::Iron,
        ));
    }
    for [x, z, w, d] in [[0.0, -s, 2.0 * s, 0.05], [0.0, s, 2.0 * s, 0.05]] {
        parts.push(slab(
            [w, 0.05, d],
            plus(at, [x, legs * 0.45, z]),
            Coat::Iron,
        ));
    }
    parts.push(drum(
        r * 1.05,
        0.10,
        18,
        plus(at, [0.0, legs + 0.05, 0.0]),
        Coat::Iron,
    ));
    let foot = plus(at, [0.0, legs + 0.1, 0.0]);
    parts.push(drum(r, h, 18, plus(foot, [0.0, h / 2.0, 0.0]), tub));
    for k in [0.12, 0.5, 0.88] {
        parts.push(drum(
            r * 1.03,
            0.06,
            18,
            plus(foot, [0.0, h * k, 0.0]),
            Coat::Iron,
        ));
    }
    let top = plus(foot, [0.0, h, 0.0]);
    parts.push(limb(
        &[
            [top[0], top[1], top[2], r * 1.1],
            [top[0], top[1] + r * 0.6, top[2], 0.04],
        ],
        [18, 2],
        Coat::Red,
    ));
    parts
}

/// Washing on a line from `a` to `b`: shirts, a sheet, trousers, `n` of them.
pub(super) fn washing(a: [f32; 3], b: [f32; 3], n: usize, salt: usize) -> Vec<Generator> {
    const DYES: [Coat; 5] = [Coat::Cream, Coat::Pink, Coat::Yellow, Coat::Blue, Coat::Red];
    let mut line = Sketch::default();
    let sag = 0.05 * (b[0] - a[0]).hypot(b[2] - a[2]);
    cable(&mut line, Coat::Cream, a, b, sag, 4, 0.008);
    let turn = quat_y(-(b[2] - a[2]).atan2(b[0] - a[0]));
    let wide = (b[0] - a[0]).hypot(b[2] - a[2]) / n as f32;
    let mut parts = vec![line.at([0.0; 3])];
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let at = hung(a, b, sag, t);
        let dye = DYES[(i * 2 + salt) % DYES.len()];
        let long = wide * (0.95 + 0.35 * jitter(i, salt));
        let mut hang = |size: [f32; 3], by: [f32; 3], coat: Coat| {
            let place = plus(at, turned(turn, by));
            parts.push(tipped(slab(size, place, coat), turn));
        };
        match (i + salt) % 3 {
            // a shirt: its body and its arms
            0 => {
                let w = wide * 0.46;
                hang([w, long, 0.02], [0.0, -long / 2.0 - 0.006, 0.0], dye);
                hang(
                    [wide * 0.86, long * 0.26, 0.026],
                    [0.0, -long * 0.13, 0.0],
                    dye,
                );
            }
            1 => hang(
                [wide * 0.80, long * 1.1, 0.02],
                [0.0, -long * 0.55, 0.0],
                dye,
            ),
            // trousers
            _ => {
                let w = wide * 0.24;
                hang([w * 2.2, long * 0.3, 0.026], [0.0, -long * 0.15, 0.0], dye);
                for side in [-0.57, 0.57] {
                    hang([w, long, 0.02], [w * side, -long / 2.0 - 0.006, 0.0], dye);
                }
            }
        }
    }
    parts
}

/// A pot of green standing on `foot`: `size` its height, blades and a clump.
pub(super) fn plant(foot: [f32; 3], size: f32, pot: Coat, salt: usize) -> Vec<Generator> {
    let [x, y, z] = foot;
    let r = size * 0.24;
    let mut parts = vec![limb(
        &[[x, y, z, r * 0.72], [x, y + size * 0.34, z, r]],
        [10, 2],
        pot,
    )];
    let top = y + size * 0.30;
    for (i, turn) in turns(6) {
        let turn = turn + 0.5 * jitter(i, salt);
        let up = size * (0.55 + 0.18 * jitter(i, salt + 3));
        let out = size * (0.30 + 0.10 * jitter(i, salt + 7));
        let (s, c) = turn.sin_cos();
        // Two lengths of a blade: up, and over.
        let knee = [x + out * 0.45 * c, top + up * 0.75, z + out * 0.45 * s];
        let tip = [x + out * 1.2 * c, top + up, z + out * 1.2 * s];
        parts.push(limb(
            &[
                [x + 0.02 * c, top, z + 0.02 * s, size * 0.022],
                [knee[0], knee[1], knee[2], size * 0.045],
            ],
            [5, 2],
            Coat::Frond,
        ));
        parts.push(limb(
            &[
                [knee[0], knee[1], knee[2], size * 0.045],
                [tip[0], tip[1], tip[2], 0.01],
            ],
            [5, 2],
            Coat::Frond,
        ));
    }
    parts
}

/// A clump of leaves about `at`.
pub(super) fn clump(at: [f32; 3], r: f32, coat: Coat) -> Generator {
    boss([r, r * 0.78, r * 0.92], [6, 9], at, coat)
}

/// A stool on one leg, its foot at `at`.
pub(super) fn stool(at: [f32; 3], h: f32, seat: Coat) -> Vec<Generator> {
    vec![
        drum(0.13, 0.03, 14, plus(at, [0.0, 0.015, 0.0]), Coat::Iron),
        drum(0.025, h, 8, plus(at, [0.0, h / 2.0, 0.0]), Coat::Chrome),
        drum(0.165, 0.07, 14, plus(at, [0.0, h, 0.0]), seat),
        drum(
            0.172,
            0.02,
            14,
            plus(at, [0.0, h - 0.03, 0.0]),
            Coat::Chrome,
        ),
    ]
}

/// A household shrine that faces the front, its foot at `at` and `size` high:
/// a red house with a swept roof, a lit niche, a bowl of incense.
pub(super) fn shrine(at: [f32; 3], size: f32) -> Vec<Generator> {
    let s = |by: [f32; 3]| plus(at, by.map(|v| v * size));
    let k = |v: [f32; 3]| v.map(|v| v * size);
    let mut lit = Sketch::default();
    lit.bar(Coat::Bulb, s([0.0, 0.36, -0.02]), k([0.26, 0.34, 0.02]));
    for x in [-0.09, 0.0, 0.09] {
        lit.rod(
            Coat::Wood,
            s([x * 0.5, 0.16, -0.27]),
            s([x, 0.38, -0.27]),
            (0.008 * size).max(0.004),
        );
        lit.bar(
            Coat::Lantern,
            s([x, 0.385, -0.27]),
            k([0.018, 0.018, 0.018]),
        );
    }
    let mut parts = vec![
        lit.at([0.0; 3]),
        slab(k([0.62, 0.12, 0.56]), s([0.0, 0.06, -0.05]), Coat::Red),
        slab(k([0.44, 0.50, 0.26]), s([0.0, 0.36, 0.12]), Coat::Red),
        slab(k([0.05, 0.46, 0.05]), s([-0.20, 0.35, -0.10]), Coat::Yellow),
        slab(k([0.05, 0.46, 0.05]), s([0.20, 0.35, -0.10]), Coat::Yellow),
        slab(k([0.09, 0.07, 0.07]), s([0.0, 0.25, -0.05]), Coat::Yellow),
        drum(
            0.075 * size,
            0.09 * size,
            12,
            s([0.0, 0.16, -0.27]),
            Coat::Yellow,
        ),
    ];
    parts.extend(eaves(
        s([0.0, 0.60, 0.02]),
        k([0.72, 0.17, 0.52]),
        Coat::Enamel,
    ));
    parts
}

/// A small hipped roof whose corners sweep up: `size` its width, height and
/// depth, its eaves about `at`.
pub(super) fn eaves(at: [f32; 3], size: [f32; 3], coat: Coat) -> Vec<Generator> {
    let [w, h, d] = size;
    let mut parts = vec![
        slab([w, h * 0.28, d], at, coat),
        slab(
            [w * 0.80, h * 0.36, d * 0.72],
            plus(at, [0.0, h * 0.27, 0.0]),
            coat,
        ),
        slab(
            [w * 0.58, h * 0.42, d * 0.40],
            plus(at, [0.0, h * 0.55, 0.0]),
            coat,
        ),
        slab(
            [w * 0.66, h * 0.16, d * 0.14],
            plus(at, [0.0, h * 0.82, 0.0]),
            Coat::Red,
        ),
    ];
    for sx in [-1.0, 1.0] {
        let end = plus(at, [sx * w * 0.33, h * 0.82, 0.0]);
        let tip = plus(at, [sx * w * 0.44, h * 1.18, 0.0]);
        parts.push(limb(
            &[
                [end[0] - sx * 0.05 * w, end[1], end[2], h * 0.09],
                [tip[0], tip[1], tip[2], h * 0.05],
            ],
            [6, 2],
            Coat::Red,
        ));
        for sz in [-1.0, 1.0] {
            let root = plus(at, [sx * w * 0.40, h * 0.06, sz * d * 0.38]);
            let tip = plus(at, [sx * w * 0.60, h * 0.52, sz * d * 0.58]);
            parts.push(limb(
                &[
                    [root[0], root[1], root[2], h * 0.12],
                    [tip[0], tip[1], tip[2], h * 0.05],
                ],
                [6, 2],
                coat,
            ));
        }
    }
    parts
}

/// A dish that listens to the sky, its foot at `at`, turned by `yaw`.
pub(super) fn dish(at: [f32; 3], r: f32, yaw: f32) -> Vec<Generator> {
    let look = quat_mul(quat_y(yaw), quat_x(-0.95));
    let hub = plus(at, [0.0, r * 1.1, 0.0]);
    let on = |by: f32| plus(hub, turned(look, [0.0, r * by, 0.0]));
    let cone = |low: f32, high: f32, thin: f32, wide: f32| {
        let ([a, b, c], [d, e, f]) = (on(low), on(high));
        let run = [[a, b, c, r * thin], [d, e, f, r * wide]];
        limb(&run, [8, 2], Coat::Cream)
    };
    let mut parts = vec![
        drum(
            r * 0.07,
            r * 1.1,
            8,
            plus(at, [0.0, r * 0.55, 0.0]),
            Coat::Iron,
        ),
        cone(0.0, 0.12, 0.20, 0.72),
        cone(0.12, 0.30, 0.72, 1.0),
        bar(on(0.30), on(0.78), r * 0.03, Coat::Iron),
        bar(on(0.74), on(0.88), r * 0.09, Coat::Red),
    ];
    parts.push(tipped(
        hoop([r * 0.97, r * 0.045], [6, 18], on(0.31), Coat::Iron),
        look,
    ));
    parts
}

/// A ring that faces the front, about `at`.
pub(super) fn ring(at: [f32; 3], r: f32, cord: f32, coat: Coat) -> Generator {
    tipped(hoop([r, cord], [6, 28], at, coat), upright())
}

/// A closed ring of `n` rods round `at` that faces the front, for a sketch.
pub(super) fn circle(sketch: &mut Sketch, coat: Coat, at: [f32; 3], r: f32, n: usize, cord: f32) {
    let run: Vec<[f32; 3]> = (0..=n)
        .map(|i| {
            let turn = TAU * i as f32 / n as f32;
            plus(at, [r * turn.cos(), r * turn.sin(), 0.0])
        })
        .collect();
    sketch.line(coat, &run, cord);
}

/// A tarpaulin or awning in `n` strips across, from its high edge to its low
/// one, bellying down between them.
pub(super) fn awning(high: [f32; 3], low: [f32; 3], wide: f32, stripes: &[Coat]) -> Vec<Generator> {
    let n = stripes.len();
    let each = wide / n as f32;
    let drop = high[1] - low[1];
    let run = low[2] - high[2];
    let mut parts = Vec::new();
    for (i, coat) in stripes.iter().enumerate() {
        let x = high[0] - wide / 2.0 + each * (i as f32 + 0.5);
        let long = drop.hypot(run);
        let middle = [x, (high[1] + low[1]) / 2.0, (high[2] + low[2]) / 2.0];
        let turn = quat_x(drop.atan2(run.abs()) * run.signum());
        // Neighbours by a hair at two heights: their edges never fight.
        let thick = 0.035 + 0.006 * (i % 2) as f32;
        parts.push(tipped(
            slab([each + 0.004, thick, long], middle, *coat),
            turn,
        ));
        parts.push(slab(
            [each + 0.004, 0.17 + 0.03 * (i % 2) as f32, thick * 0.8],
            [x, low[1] - 0.07, low[2]],
            *coat,
        ));
    }
    parts
}

/// A straight round bar from `a` to `b`.
pub(super) fn bar(a: [f32; 3], b: [f32; 3], r: f32, coat: Coat) -> Generator {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    limb(&[[ax, ay, az, r], [bx, by, bz, r]], [8, 2], coat)
}

/// A cat that sits, its paws at `at`, `size` high, looking along `yaw` (0 is
/// the front), with eyes that catch the light.
pub(super) fn cat(at: [f32; 3], size: f32, yaw: f32, fur: Coat) -> Vec<Generator> {
    let lump = |at: [f32; 3], half: [f32; 3]| boss(half, [8, 12], at, fur);
    let ear = |x: f32| {
        limb(
            &[[x, 0.86, -0.17, 0.080], [x * 1.12, 1.03, -0.17, 0.008]],
            [6, 2],
            fur,
        )
    };
    let mut parts = vec![
        lump([0.0, 0.25, 0.08], [0.22, 0.25, 0.26]),
        lump([0.0, 0.48, -0.05], [0.155, 0.27, 0.17]),
        lump([0.0, 0.76, -0.17], [0.175, 0.15, 0.16]),
        lump([0.0, 0.71, -0.30], [0.075, 0.055, 0.055]),
        lump([-0.085, 0.17, -0.20], [0.058, 0.20, 0.065]),
        lump([0.085, 0.17, -0.20], [0.058, 0.20, 0.065]),
        ear(-0.105),
        ear(0.105),
        bar([0.17, 0.06, 0.22], [0.26, 0.06, 0.02], 0.045, fur),
        bar([0.26, 0.06, 0.02], [0.20, 0.06, -0.18], 0.040, fur),
    ];
    let mut eyes = Sketch::default();
    for x in [-0.075, 0.075] {
        eyes.bar(Coat::Acid, [x, 0.79, -0.325], [0.052, 0.040, 0.03]);
    }
    parts.push(eyes.at([0.0; 3]));
    carried(parts, at, quat_y(yaw), size)
}

/// A [`cat`] as large as a guardian, of one piece.
pub(super) fn great_cat(at: [f32; 3], size: f32, yaw: f32, fur: Coat) -> Vec<Generator> {
    let k = |v: [f32; 3]| v.map(|v| v * size);
    let lump =
        |at: [f32; 3], half: [f32; 3], blend: f32| blob_ellipsoid(k(at), k(half), blend * size);
    let ear = |x: f32| {
        blob_cone(
            k([x, 0.94, -0.17]),
            0.085 * size,
            0.09 * size,
            0.012 * size,
            0.03 * size,
        )
    };
    let body = blob_group(
        vec![
            lump([0.0, 0.24, 0.08], [0.21, 0.24, 0.25], 0.08),
            lump([0.0, 0.46, -0.05], [0.15, 0.24, 0.16], 0.10),
            lump([0.0, 0.76, -0.17], [0.175, 0.15, 0.16], 0.05),
            lump([0.0, 0.70, -0.31], [0.07, 0.05, 0.05], 0.04),
            lump([-0.085, 0.17, -0.20], [0.055, 0.18, 0.06], 0.04),
            lump([0.085, 0.17, -0.20], [0.055, 0.18, 0.06], 0.04),
            ear(-0.105),
            ear(0.105),
            blob_capsule(
                k([0.20, 0.06, 0.16]),
                0.045 * size,
                0.17 * size,
                quat_x(PI / 2.0),
                0.05 * size,
            ),
            blob_capsule(
                k([0.25, 0.06, -0.08]),
                0.040 * size,
                0.09 * size,
                quat_x(PI / 2.0),
                0.05 * size,
            ),
        ],
        34,
        fur.into(),
    );
    let turn = quat_y(yaw);
    let mut eyes = Sketch::default();
    for x in [-0.075, 0.075] {
        eyes.bar(Coat::Acid, k([x, 0.79, -0.319]), k([0.052, 0.040, 0.03]));
    }
    vec![prim(body, at, turn), tipped(eyes.at(at), turn)]
}

/// A crow perched at `at`, `size` long, looking along `yaw`.
pub(super) fn crow(at: [f32; 3], size: f32, yaw: f32) -> Generator {
    let k = |v: [f32; 3]| v.map(|v| v * size);
    // No lump of a blob is thinner than a centimetre.
    let lump = |at: [f32; 3], half: [f32; 3], blend: f32| {
        blob_ellipsoid(k(at), k(half).map(|v| v.max(0.0105)), blend * size)
    };
    let body = blob_group(
        vec![
            lump([0.0, 0.26, 0.0], [0.15, 0.17, 0.24], 0.08),
            lump([0.0, 0.46, -0.19], [0.11, 0.11, 0.12], 0.07),
            lump([0.0, 0.44, -0.33], [0.030, 0.035, 0.11], 0.03),
            lump([0.0, 0.20, 0.32], [0.085, 0.035, 0.20], 0.06),
            lump([-0.05, 0.05, -0.02], [0.022, 0.09, 0.022], 0.02),
            lump([0.05, 0.05, -0.02], [0.022, 0.09, 0.022], 0.02),
        ],
        30,
        Coat::Rubber.into(),
    );
    prim(body, at, quat_y(yaw))
}

/// A window that faces the front, its middle at `at` on the wall: a frame
/// that stands proud, a pane set back in it, a bar across, a small hood.
pub(super) fn window(at: [f32; 3], [w, h]: [f32; 2], pane: Coat, frame: Coat) -> Vec<Generator> {
    let mut lit = Sketch::default();
    lit.bar(pane, plus(at, [0.0, 0.0, -0.012]), [w, h, 0.03]);
    vec![
        lit.at([0.0; 3]),
        slab(
            [w + 0.16, 0.08, 0.12],
            plus(at, [0.0, h / 2.0 + 0.03, -0.05]),
            frame,
        ),
        slab(
            [w + 0.22, 0.07, 0.16],
            plus(at, [0.0, -h / 2.0 - 0.02, -0.07]),
            frame,
        ),
        slab(
            [0.08, h, 0.10],
            plus(at, [-w / 2.0 - 0.02, 0.0, -0.045]),
            frame,
        ),
        slab(
            [0.08, h, 0.10],
            plus(at, [w / 2.0 + 0.02, 0.0, -0.045]),
            frame,
        ),
        slab([0.04, h, 0.05], plus(at, [w * 0.12, 0.0, -0.03]), frame),
        slab([w, 0.04, 0.045], plus(at, [0.0, h * 0.18, -0.03]), frame),
    ]
}

/// A box of green on a sill, `w` long, its foot at `at`.
pub(super) fn flowers(at: [f32; 3], w: f32, salt: usize) -> Vec<Generator> {
    let mut parts = vec![slab(
        [w, 0.16, 0.18],
        plus(at, [0.0, 0.08, 0.0]),
        Coat::Wood,
    )];
    let n = (w / 0.19).round().max(2.0) as usize;
    for i in 0..n {
        let x = -w / 2.0 + w * (i as f32 + 0.5) / n as f32;
        let up = 0.24 + 0.08 * jitter(i, salt);
        let lean = 0.07 * jitter(i, salt + 1);
        let out = 0.07 * jitter(i, salt + 2) - 0.02;
        let foot = plus(at, [x, 0.13, 0.0]);
        let head = plus(at, [x + lean, 0.13 + up * 0.7, out]);
        parts.push(bar(foot, head, 0.022, Coat::Frond));
        let leaf = [0.18, 0.13, 0.16];
        let turn = quat_mul(
            quat_y(0.9 * jitter(i, salt + 3)),
            quat_x(0.6 * jitter(i, salt + 4)),
        );
        parts.push(tipped(slab(leaf, head, Coat::Frond), turn));
        if i % 2 == salt % 2 {
            parts.push(tipped(
                slab([0.085; 3], plus(head, [0.02, 0.08, -0.05]), Coat::Blossom),
                quat_mul(turn, quat_y(0.6)),
            ));
        }
    }
    parts
}

/// A handrail between posts from `a` to `b`, which lie level.
pub(super) fn rail(a: [f32; 3], b: [f32; 3], h: f32, coat: Coat) -> Vec<Generator> {
    let run = (b[0] - a[0]).hypot(b[2] - a[2]);
    let n = (run / 0.32).round().max(1.0) as usize;
    let mut parts = vec![
        bar(plus(a, [0.0, h, 0.0]), plus(b, [0.0, h, 0.0]), 0.028, coat),
        bar(
            plus(a, [0.0, h * 0.5, 0.0]),
            plus(b, [0.0, h * 0.5, 0.0]),
            0.014,
            coat,
        ),
    ];
    // The end posts stand a hand's breadth in: two rails share a corner, and
    // two posts in one place would flicker.
    let inset = (0.025 / run).min(0.3);
    for i in 0..=n {
        let t = (i as f32 / n as f32).clamp(inset, 1.0 - inset);
        let at = hung(a, b, 0.0, t);
        parts.push(bar(at, plus(at, [0.0, h, 0.0]), 0.016, coat));
    }
    parts
}

/// A ladder that leans from `foot` to `head`, its rungs along `side`.
pub(super) fn ladder(foot: [f32; 3], head: [f32; 3], side: [f32; 3], coat: Coat) -> Vec<Generator> {
    let far = side.map(|v| -v);
    let mut parts = vec![
        bar(plus(foot, side), plus(head, side), 0.024, coat),
        bar(plus(foot, far), plus(head, far), 0.024, coat),
    ];
    let run = (0..3)
        .map(|i| (head[i] - foot[i]).powi(2))
        .sum::<f32>()
        .sqrt();
    let n = (run / 0.34).floor() as usize;
    for i in 0..n {
        let at = hung(foot, head, 0.0, (i as f32 + 0.6) / n as f32);
        parts.push(bar(plus(at, side), plus(at, far), 0.016, coat));
    }
    parts
}

/// Cloth stretched over `x` and `z`, as high as `height` says at each point,
/// in `n` by `m` patches `thick` thick: a tarpaulin of many mendings. `coat` says what
/// the patch in each column and row is.
pub(super) fn canopy(
    [x0, x1]: [f32; 2],
    [z0, z1]: [f32; 2],
    [n, m]: [usize; 2],
    thick: f32,
    height: impl Fn(f32, f32) -> f32,
    coat: impl Fn(usize, usize) -> Coat,
) -> Vec<Generator> {
    let (dx, dz) = ((x1 - x0) / n as f32, (z1 - z0) / m as f32);
    let mut parts = Vec::new();
    for i in 0..n {
        for k in 0..m {
            let (x, z) = (x0 + dx * (i as f32 + 0.5), z0 + dz * (k as f32 + 0.5));
            let up = |x: f32, z: f32| height(x, z);
            let along = (up(x + dx / 2.0, z) - up(x - dx / 2.0, z)) / dx;
            let across = (up(x, z + dz / 2.0) - up(x, z - dz / 2.0)) / dz;
            let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
                .map(|(a, b)| up(x + a * dx, z + b * dz));
            let y = corners.iter().sum::<f32>() / 4.0;
            // Neighbours by a hair at two heights: their faces never fight.
            let lift = 0.006 * ((i + k) % 2) as f32 + 0.003 * (i % 2) as f32;
            let size = [
                dx * (1.0 + along * along).sqrt() + 0.012,
                thick,
                dz * (1.0 + across * across).sqrt() + 0.012,
            ];
            let turn = up_along([-along, 1.0, -across]);
            parts.push(tipped(slab(size, [x, y + lift, z], coat(i, k)), turn));
        }
    }
    parts
}

/// A tiled roof whose corners sweep up: its eaves `w` by `d` about `at`, its
/// ridge `h` over them and along X, `n` rows of tiles across.
pub(super) fn pagoda(
    at: [f32; 3],
    [w, h, d]: [f32; 3],
    n: usize,
    tile: Coat,
    rib: Coat,
) -> Vec<Generator> {
    let (a, b) = (w / 2.0, d / 2.0);
    // Hollow slopes, steep at the ridge; the ends lift, most at the eaves.
    let up = |x: f32, z: f32| {
        let (u, v) = ((x / a).abs(), 1.0 - (z / b).abs());
        h * (0.35 * v + 0.65 * v * v) + 0.45 * h * u.powi(4) * (1.0 - 0.6 * v)
    };
    let mut tiles = Vec::new();
    for side in [[-b, 0.0], [0.0, b]] {
        tiles.extend(canopy([-a, a], side, [n, 3], 0.045, up, |_, _| tile));
    }
    let mut parts = carried(tiles, at, id_quat(), 1.0);
    let r = (w * 0.0075).max(0.012);
    let on = |x: f32, z: f32| plus(at, [x, up(x, z) + 0.035, z]);
    let col = |i: usize| -a + w * i as f32 / n as f32;
    for i in 0..=n {
        let x = col(i) * 0.995;
        for (k, side) in [-1.0, 1.0].into_iter().cycle().take(6).enumerate() {
            let (out, inner) = ((3 - k / 2) as f32 / 3.0, (2 - k / 2) as f32 / 3.0);
            parts.push(bar(on(x, side * b * out), on(x, side * b * inner), r, rib));
        }
    }
    for i in 0..n {
        let (p, q) = (col(i), col(i + 1));
        // Where the run is straight two lengths lie in one line: every
        // second one is a hair thicker.
        let over = 1.0 + 0.05 * (i % 2) as f32;
        for z in [-b, b] {
            parts.push(bar(on(p, z), on(q, z), r * 1.5 * over, Coat::Red));
        }
        parts.push(bar(on(p, 0.0), on(q, 0.0), r * 2.6 * over, Coat::Red));
    }
    for side in [-1.0, 1.0] {
        let end = on(side * a, 0.0);
        let horn = plus(end, [side * w * 0.035, h * 0.34, 0.0]);
        parts.push(bar(end, horn, r * 2.0, Coat::Red));
        for z in [-b, b] {
            let end = on(side * a, z);
            let tip = plus(end, [side * w * 0.03, h * 0.22, z.signum() * w * 0.02]);
            parts.push(bar(end, tip, r * 1.6, Coat::Red));
        }
    }
    // What the slopes lie on.
    parts.push(slab(
        [w * 0.86, h * 0.30, d * 0.72],
        plus(at, [0.0, h * 0.02, 0.0]),
        Coat::Red,
    ));
    parts.push(slab(
        [w * 0.80, h * 0.42, d * 0.36],
        plus(at, [0.0, h * 0.26, 0.0]),
        Coat::Red,
    ));
    parts
}
