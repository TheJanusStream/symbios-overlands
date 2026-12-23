//! What the roads and the kitchens left behind (#972), drawn so that it can
//! still be told: tyres, hub caps, bicycle wheels, the doors of cars, oil
//! drums, a bathtub, umbrellas, spoons - and what its people make of them:
//! windmills, quilts of painted sheet, shingles of road signs, windows of
//! bottle ends, strings of lamps in jars.
//!
//! What stands in a piece more than once is made round its own origin and
//! set down as a [`stamped`] copy, so that its rules are written once.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    bind, carried, cushion, cut_round, drum, hoop, id_quat, jitter, limb, number, numbers, plus,
    prim, quat_mul, quat_x, quat_y, quat_z, slab, steady, tipped, turned, turning, turns, up_along,
    windblown, with_cut,
};
use crate::pds::{Fp4, Generator, GeneratorKind};

use super::coats::{BONE, CORAL, Coat, Hue, SUN, TURQUOISE};
use super::stencils::{cut, dot, drawn};

/// `parts`, made round their own origin, as one ornament at `at` turned by
/// `turn`.
pub(super) fn stamped(parts: Vec<Generator>, at: [f32; 3], turn: Fp4) -> Vec<Generator> {
    carried(bind(parts), at, turn, 1.0)
}

/// `bind` for a whole piece: what is stamped more than once lies side by
/// side, so that its rules are written in one book and not in each.
pub(super) fn bound(mut parts: Vec<Generator>) -> Vec<Generator> {
    fn stamp(part: &Generator) -> &str {
        match &part.kind {
            GeneratorKind::Shape { grammar_source, .. } => grammar_source,
            _ => "",
        }
    }
    parts.sort_by(|a, b| stamp(a).cmp(stamp(b)));
    bind(parts)
}

/// A straight round rod, pipe or pole.
pub(super) fn rod(
    [ax, ay, az]: [f32; 3],
    [bx, by, bz]: [f32; 3],
    thick: f32,
    coat: Coat,
) -> Generator {
    limb(&[[ax, ay, az, thick], [bx, by, bz, thick]], [8, 2], coat)
}

/// A wire that hangs `drop` below its ends' line at its middle.
pub(super) fn sag(a: [f32; 3], b: [f32; 3], drop: f32, thick: f32, coat: Coat) -> Generator {
    let run: Vec<[f32; 4]> = (0..=4)
        .map(|i| {
            let [x, y, z] = hung(a, b, drop, i as f32 / 4.0);
            [x, y, z, thick]
        })
        .collect();
    limb(&run, [5, 3], coat)
}

/// The place `t` of the way along a wire from `a` to `b`.
pub(super) fn hung(a: [f32; 3], b: [f32; 3], drop: f32, t: f32) -> [f32; 3] {
    let [x, y, z] = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    [x, y - drop * 4.0 * t * (1.0 - t), z]
}

/// A box in a coat with a texture, that `bind` can gather as well.
pub(super) fn plate(size: [f32; 3], at: [f32; 3], turn: Fp4, coat: Coat) -> Generator {
    let rules = format!("Lot --> Size({}) Mat(\"A\") I(\"Bar\")", numbers(&size));
    let kind = drawn(rules, size, &[("A", coat)], &[]);
    let corner = turned(turn, size.map(|side| -side / 2.0));
    prim(kind, plus(at, corner), turn)
}

// ---------------------------------------------------------------------------
// Off the road
// ---------------------------------------------------------------------------

/// A tyre `r` by `w` that lies about `at` until it is turned, its tread cut
/// by two grooves. Painted ones show their paint; bare ones are rubber.
pub(super) fn tyre(r: f32, w: f32, at: [f32; 3], turn: Fp4, coat: Coat) -> Generator {
    let outline = [
        (0.60, -0.40),
        (0.68, -0.50),
        (0.90, -0.49),
        (1.00, -0.34),
        (1.00, -0.18),
        (0.95, -0.16),
        (0.95, 0.16),
        (1.00, 0.18),
        (1.00, 0.34),
        (0.90, 0.49),
        (0.68, 0.50),
        (0.60, 0.40),
        (0.60, -0.40),
    ]
    .map(|(out, up)| (out * r, up * w));
    tipped(cut_round(&outline, 22, at, coat), turn)
}

/// An empty tyre, its hole open: one that stands on edge or hangs.
pub(super) fn ring(r: f32, w: f32, at: [f32; 3], turn: Fp4, coat: Coat) -> Generator {
    let mut part = tipped(hoop([0.80 * r, 0.20 * r], [10, 26], at, coat), turn);
    part.transform.scale.0[1] = w / (0.40 * r);
    part
}

/// The steel wheel in a tyre and its hub cap, facing up until it is turned.
pub(super) fn rim(r: f32, at: [f32; 3], turn: Fp4, coat: Coat) -> Vec<Generator> {
    let outline = [
        (0.0, 0.0),
        (0.62, 0.0),
        (0.62, 0.10),
        (0.56, 0.12),
        (0.48, 0.03),
        (0.0, 0.03),
    ]
    .map(|(out, up)| (out * r, up * r));
    vec![
        tipped(cut_round(&outline, 22, at, coat), turn),
        hub_cap(0.40 * r, plus(at, turned(turn, [0.0, 0.02 * r, 0.0])), turn),
    ]
}

/// A chrome hub cap `r` across its half, domed toward +Y until it is turned.
pub(super) fn hub_cap(r: f32, at: [f32; 3], turn: Fp4) -> Generator {
    let outline = [
        (0.0, 0.0),
        (1.0, 0.0),
        (0.97, 0.13),
        (0.80, 0.20),
        (0.72, 0.17),
        (0.45, 0.30),
        (0.0, 0.36),
    ]
    .map(|(out, up)| (out * r, up * r));
    tipped(cut_round(&outline, 18, at, Coat::Chrome), turn)
}

/// A bicycle wheel about the origin that faces the front: its tyre, its rim
/// and eight long spokes through the hub.
fn bicycle_wheel(r: f32) -> Vec<Generator> {
    let mut parts = vec![
        tipped(
            hoop([r, 0.022], [6, 28], [0.0; 3], Coat::Rubber),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            hoop([r - 0.035, 0.012], [5, 28], [0.0; 3], Coat::Chrome),
            quat_x(FRAC_PI_2),
        ),
    ];
    for i in 0..6 {
        let (s, c) = (TAU * i as f32 / 12.0 + 0.1).sin_cos();
        let (x, y) = ((r - 0.03) * c, (r - 0.03) * s);
        let z = 0.004 * (i % 3) as f32 - 0.004;
        parts.push(rod([-x, -y, z], [x, y, z], 0.010, Coat::Steel));
    }
    parts
}

/// A windmill on a bicycle wheel's hub at `at`: sails cut from painted tin,
/// two coats by turns, going round at `rate` degrees a second. Its axle
/// runs back (+Z) to where it is held.
pub(super) fn windmill(r: f32, at: [f32; 3], coats: [Coat; 2], rate: f32) -> Generator {
    const SAIL: [[f32; 2]; 6] = [
        [0.36, 0.0],
        [0.64, 0.0],
        [1.0, 0.80],
        [0.86, 1.0],
        [0.10, 0.94],
        [0.0, 0.76],
    ];
    let mut parts = bicycle_wheel(0.62 * r);
    let long = 0.78 * r;
    for (i, turn) in turns(8) {
        let stand = quat_mul(quat_z(turn), quat_y(0.50));
        let middle = turned(quat_z(turn), [0.0, 0.22 * r + long / 2.0, -0.03]);
        parts.push(cut(&SAIL, [0.40 * r, long], middle, stand, coats[i % 2]));
    }
    let mut parts = bind(carried(parts, at, id_quat(), 1.0));
    parts.push(hub_cap(
        0.17 * r,
        plus(at, [0.0, 0.0, -0.05]),
        quat_x(-FRAC_PI_2),
    ));
    let hub = slab([0.07, 0.07, 0.14], plus(at, [0.0, 0.0, 0.01]), Coat::Iron);
    turning(hub, [0.0, 0.0, 1.0], steady(rate), parts)
}

/// The door of a car, a metre wide, about the middle of its height and
/// facing the front; its hinges are on +X. The window has its glass or none.
pub(super) fn car_door(coat: Coat, glass: Option<Coat>) -> Vec<Generator> {
    const PANE: [[f32; 2]; 5] = [
        [0.0, 0.0],
        [1.0, 0.0],
        [0.80, 0.94],
        [0.70, 1.0],
        [0.04, 1.0],
    ];
    let mut parts = vec![
        cushion(
            [0.50, 0.32, 0.055],
            [0.28, 0.22],
            [8, 20],
            [0.0, -0.22, 0.0],
            coat,
        ),
        // The window's frame, bent from one tube.
        limb(
            &[
                [-0.46, 0.04, 0.0, 0.024],
                [-0.45, 0.42, 0.0, 0.024],
                [-0.39, 0.50, 0.0, 0.024],
                [0.24, 0.51, 0.0, 0.024],
                [0.33, 0.45, 0.0, 0.024],
                [0.47, 0.04, 0.0, 0.024],
            ],
            [6, 3],
            coat,
        ),
        slab([0.90, 0.022, 0.03], [0.0, -0.02, -0.050], Coat::Chrome),
        slab([0.15, 0.034, 0.05], [-0.33, -0.10, -0.060], Coat::Chrome),
        slab([0.92, 0.05, 0.03], [0.0, -0.40, -0.043], BONE),
        // The card inside, its winder and its pocket.
        slab([0.78, 0.42, 0.02], [0.0, -0.20, 0.052], Coat::Dark),
        slab([0.56, 0.14, 0.03], [-0.04, -0.33, 0.062], Coat::Wood),
        rod(
            [0.20, -0.12, 0.06],
            [0.28, -0.04, 0.075],
            0.012,
            Coat::Chrome,
        ),
    ];
    if let Some(glass) = glass {
        parts.push(cut(
            &PANE,
            [0.88, 0.47],
            [0.0, 0.265, 0.004],
            id_quat(),
            glass,
        ));
    }
    parts
}

/// The same door as it is seen from some way off: flat, of sheet and wire
/// that `bind` gathers.
pub(super) fn door_leaf(coat: Coat, glass: Coat) -> Vec<Generator> {
    const PANE: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.76, 1.0], [0.04, 1.0]];
    let wire = [[-0.47, 0.06], [-0.44, 0.48], [0.25, 0.50], [0.47, 0.06]];
    let mut parts = vec![
        slab([0.98, 0.62, 0.07], [0.0, -0.22, 0.0], coat),
        slab([0.90, 0.022, 0.03], [0.0, -0.02, -0.046], Coat::Chrome),
        slab([0.15, 0.034, 0.05], [-0.33, -0.10, -0.050], Coat::Chrome),
        slab([0.90, 0.05, 0.03], [0.0, -0.40, -0.036], BONE),
        cut(&PANE, [0.88, 0.44], [0.0, 0.27, 0.004], id_quat(), glass),
    ];
    for pair in wire.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|[x, y]| [x, y, 0.0]);
        parts.push(rod(a, b, 0.024, coat));
    }
    parts
}

/// An oil drum 0.88 m high on `foot`, painted, with a band of a second coat
/// round its middle; open at the top if it is `open`.
pub(super) fn oil_drum(foot: [f32; 3], coat: Coat, band: Coat, open: bool) -> Vec<Generator> {
    let lid = if open { 0.62 } else { 0.85 };
    let outline = [
        (0.0, 0.0),
        (0.29, 0.0),
        (0.30, 0.025),
        (0.29, 0.04),
        (0.29, 0.27),
        (0.308, 0.29),
        (0.29, 0.31),
        (0.29, 0.56),
        (0.308, 0.58),
        (0.29, 0.60),
        (0.29, 0.84),
        (0.302, 0.86),
        (0.29, 0.88),
        (0.275, 0.86),
        (0.275, lid),
        (0.0, lid),
    ];
    let mut parts = vec![
        cut_round(&outline, 22, foot, coat),
        drum(0.302, 0.19, 24, plus(foot, [0.0, 0.435, 0.0]), band),
    ];
    if !open {
        parts.push(drum(
            0.035,
            0.03,
            10,
            plus(foot, [0.17, 0.86, 0.04]),
            Coat::Steel,
        ));
        parts.push(drum(
            0.020,
            0.03,
            8,
            plus(foot, [-0.17, 0.86, -0.06]),
            Coat::Steel,
        ));
    }
    parts
}

/// What [`oil_drum`] measures round and up.
pub(super) const DRUM: [f32; 2] = [0.308, 0.88];

/// A bathtub on lion's feet, 1.6 m long on X, its foot at the origin: the
/// enamel, a rolled rim, the taps; full to the brim of `fill`.
pub(super) fn bathtub(coat: Coat, fill: Coat) -> Vec<Generator> {
    let mut bowl = cushion(
        [0.78, 0.50, 0.37],
        [0.55, 0.62],
        [14, 26],
        [0.0, 0.62, 0.0],
        coat,
    );
    bowl.kind = with_cut(bowl.kind, [0.0, 1.0], [0.0, 0.5], 0.0);
    let ring: Vec<[f32; 4]> = (0..=8)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / 8.0).sin_cos();
            let k = |v: f32| v.signum() * v.abs().powf(0.62);
            [0.785 * k(c), 0.62, 0.375 * k(s), 0.030]
        })
        .collect();
    let mut parts = vec![
        bowl,
        limb(&ring, [7, 3], BONE),
        cushion(
            [0.73, 0.06, 0.32],
            [0.4, 0.62],
            [6, 24],
            [0.0, 0.60, 0.0],
            fill,
        ),
        rod([0.70, 0.60, 0.05], [0.70, 0.80, 0.05], 0.016, Coat::Chrome),
        rod([0.70, 0.79, 0.05], [0.56, 0.76, 0.05], 0.014, Coat::Chrome),
        rod([0.70, 0.72, -0.05], [0.70, 0.72, 0.15], 0.014, Coat::Chrome),
    ];
    for x in [-0.48, 0.48] {
        for z in [-0.20, 0.20] {
            parts.push(rod([x, 0.0, z * 1.25], [x, 0.24, z], 0.035, Coat::Iron));
        }
    }
    parts
}

/// A washing machine's drum lying open to the front: punched steel, its
/// holes dark, about its own middle.
pub(super) fn wash_drum(r: f32, deep: f32, coat: Coat) -> Vec<Generator> {
    let h = deep / 2.0;
    let outline = [
        (0.0, -h),
        (r - 0.03, -h),
        (r, -h + 0.03),
        (r, h - 0.03),
        (r - 0.02, h),
        (r - 0.10, h),
        (r - 0.10, h - 0.02),
        (r - 0.03, h - 0.03),
        (r - 0.03, -h + 0.03),
        (0.0, -h + 0.03),
    ];
    let mut parts = vec![cut_round(&outline, 24, [0.0; 3], coat)];
    for (i, turn) in turns(12) {
        for k in 0..3 {
            let turn = turn + 0.26 * (k % 2) as f32;
            let y = (k as f32 - 1.0) * 0.27 * deep;
            let at = [r * turn.cos(), y, r * turn.sin()];
            let _ = i;
            parts.push(tipped(
                drum(0.022, 0.012, 8, at, Coat::Dark),
                up_along([turn.cos(), 0.0, turn.sin()]),
            ));
        }
    }
    parts
}

// ---------------------------------------------------------------------------
// What is made of it
// ---------------------------------------------------------------------------

/// A lamp in a jar, hung by its lid under `at`.
pub(super) fn jar(at: [f32; 3], coat: Coat) -> Vec<Generator> {
    vec![
        bulb(plus(at, [0.0, -0.09, 0.0]), [0.085, 0.12], coat),
        drum(0.034, 0.03, 8, plus(at, [0.0, -0.022, 0.0]), Coat::Iron),
    ]
}

/// A glowing cylinder `wide` by `high` about `at`, that `bind` gathers.
pub(super) fn bulb(at: [f32; 3], [wide, high]: [f32; 2], coat: Coat) -> Generator {
    let size = [wide, high, wide];
    let rules = format!("Lot --> Size({}) Mat(\"A\") I(\"Disc\")", numbers(&size));
    let kind = drawn(rules, size, &[("A", coat)], &["Disc"]);
    prim(kind, plus(at, size.map(|side| -side / 2.0)), id_quat())
}

/// A string of `n` jars from `a` to `b`, sagging by `drop`: mostly warm,
/// every fourth berry red or mint.
pub(super) fn lights(a: [f32; 3], b: [f32; 3], drop: f32, n: usize) -> Vec<Generator> {
    let mut parts = vec![sag(a, b, drop, 0.010, Coat::Dark)];
    for i in 0..n {
        let coat = match i % 4 {
            1 => Coat::Berry,
            3 => Coat::Mint,
            _ => Coat::Bulb,
        };
        let t = (i as f32 + 0.5) / n as f32;
        parts.extend(jar(hung(a, b, drop, t), coat));
    }
    parts
}

/// Bunting cut from tins and shirts, from `a` to `b`.
pub(super) fn bunting(a: [f32; 3], b: [f32; 3], drop: f32, n: usize) -> Vec<Generator> {
    const FLAG: [[f32; 2]; 3] = [[0.5, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let coats = [SUN, TURQUOISE, BONE, CORAL];
    let mut parts = vec![sag(a, b, drop, 0.010, Coat::Dark)];
    let along = quat_y(-(b[2] - a[2]).atan2(b[0] - a[0]));
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let at = plus(hung(a, b, drop, t), [0.0, -0.115, 0.0]);
        parts.push(cut(&FLAG, [0.20, 0.25], at, along, coats[i % 4]));
    }
    parts
}

/// Spoons and forks on threads under a pan's lid that hangs at `at`; they
/// swing in the wind.
pub(super) fn chimes(at: [f32; 3], n: usize) -> Generator {
    const SPOON: [[f32; 2]; 10] = [
        [0.5, 0.0],
        [0.92, 0.10],
        [1.0, 0.24],
        [0.80, 0.38],
        [0.60, 0.44],
        [0.68, 1.0],
        [0.32, 1.0],
        [0.40, 0.44],
        [0.0, 0.24],
        [0.08, 0.10],
    ];
    let mut parts = Vec::new();
    for (i, turn) in turns(n) {
        let [x, z] = [0.10 * turn.cos(), 0.10 * turn.sin()];
        let long = 0.16 + 0.05 * (i % 3) as f32;
        parts.push(rod([x, -0.02, z], [x, -long, z], 0.010, Coat::Steel));
        parts.push(cut(
            &SPOON,
            [0.055, 0.20],
            [x, -long - 0.09, z],
            quat_y(turn + 0.6),
            Coat::Chrome,
        ));
    }
    let parts = bind(carried(parts, at, id_quat(), 1.0));
    let lid = drum(0.14, 0.03, 16, at, Coat::Steel);
    turning(lid, [1.0, 0.0, 0.0], windblown(9.0), parts)
}

/// An open umbrella of eight gores in two coats, its crown at the origin and
/// its ferrule up; `r` across its half. It stands on `stick` metres of its
/// own stick.
pub(super) fn umbrella(r: f32, coats: [Coat; 2], stick: f32) -> Vec<Generator> {
    let high = 0.38 * r;
    // Each gore is two flat pieces: a steep skirt under a flat crown.
    let ([in_r, in_y], [out_r, out_y]) = ([0.62 * r, -0.26 * high], [r, -high]);
    let half = std::f32::consts::PI / 8.0;
    let mut parts = Vec::new();
    for (i, turn) in turns(8) {
        let wide = |out: f32| 2.0 * out * half.tan();
        let gore = [([0.0, 0.0], [in_r, in_y]), ([in_r, in_y], [out_r, out_y])];
        for ([r0, y0], [r1, y1]) in gore {
            let long = (r1 - r0).hypot(y1 - y0);
            let share = wide(r0) / wide(r1);
            let mut outline = vec![[0.0, 0.0], [1.0, 0.0], [0.5 + share / 2.0, 1.0]];
            if share > 0.01 {
                outline.push([0.5 - share / 2.0, 1.0]);
            }
            // Laid down to its slope, then turned round the stick.
            let slope = quat_x((r1 - r0).atan2(y0 - y1));
            let stand = quat_mul(quat_y(turn), slope);
            let middle = turned(quat_y(turn), [0.0, (y0 + y1) / 2.0, -(r0 + r1) / 2.0]);
            parts.push(cut(&outline, [wide(r1), long], middle, stand, coats[i % 2]));
        }
    }
    parts.push(rod([0.0, -stick, 0.0], [0.0, 0.10, 0.0], 0.016, Coat::Wood));
    parts
}

/// A quilt of painted sheets `w` by `h` about the origin, facing the front:
/// `cols` by `rows` patches that lap over one another, each a little askew
/// and none in one plane with its neighbours; some wear ribs, some rivets.
pub(super) fn quilt(
    [w, h]: [f32; 2],
    [cols, rows]: [usize; 2],
    coats: &[Coat],
    salt: usize,
) -> Vec<Generator> {
    let mut parts = Vec::new();
    let (cw, ch) = (w / cols as f32, h / rows as f32);
    let seam = |i: usize, n: usize, step: f32, salt: usize| -> f32 {
        let loose = if i == 0 || i == n {
            0.0
        } else {
            0.24 * jitter(i, salt)
        };
        (i as f32 + loose - n as f32 / 2.0) * step
    };
    for j in 0..rows {
        let [y0, y1] = [j, j + 1].map(|k| seam(k, rows, ch, salt));
        for i in 0..cols {
            let [x0, x1] = [i, i + 1].map(|k| seam(k, cols, cw, salt + 7 * j + 1));
            let pick = i * 2 + j * 3 + (jitter(i + 9 * j, salt + 3) > 0.45) as usize;
            let coat = coats[pick % coats.len()];
            let out = 0.009 * ((i + 2 * j) % 4) as f32;
            let at = [(x0 + x1) / 2.0, (y0 + y1) / 2.0, -out];
            let skew = quat_z(0.022 * jitter(i + 5 * j, salt + 4));
            let size = [x1 - x0 + 0.03, y1 - y0 + 0.03, 0.020];
            parts.push(tipped(slab(size, at, coat), skew));
            let kind = (jitter(3 * i + j, salt + 5) * 2.0 + 2.0) as usize;
            let on = |x: f32, y: f32, z: f32| plus(at, turned(skew, [x, y, z]));
            let (dx, dy) = (size[0] / 2.0 - 0.045, size[1] / 2.0 - 0.045);
            if kind == 0 {
                // Ribs, as a van's side has them.
                let n = ((size[0] / 0.20) as usize).clamp(2, 4);
                for k in 0..n {
                    let x = size[0] * ((k as f32 + 0.5) / n as f32 - 0.5);
                    let rib = slab([0.045, size[1] - 0.06, 0.022], on(x, 0.0, -0.014), coat);
                    parts.push(tipped(rib, skew));
                }
            } else if kind == 1 {
                for [x, y] in [[-dx, -dy], [dx, -dy], [-dx, dy], [dx, dy]] {
                    parts.push(dot(0.020, 0.014, on(x, y, -0.012), Coat::Steel));
                }
            }
        }
    }
    parts
}

/// Road signs cut into shingles: `w` wide and `long` down the slope, lying
/// level with their ridge at +Z until they are turned; five coats at random.
pub(super) fn shingles(
    [w, long]: [f32; 2],
    at: [f32; 3],
    turn: Fp4,
    coats: [Coat; 5],
    seed: u64,
) -> Generator {
    let rules = format!(
        "Lot --> Size({},0.02,{}) Repeat(Z, 0.34) {{ Course }}\n\
         Course --> Along(split.i)\n\
         Along(k) --> Translate(0.17 * (k - 2 * floor(k / 2)), 0, 0) Size(scope.x - 0.17, scope.y, scope.z) Repeat(X, 0.42) {{ One }}\n\
         One --> 24% A1 | 24% B1 | 20% C1 | 18% D1 | 14% E1\n\
         A1 --> Mat(\"A\") Tile(0.018)\n\
         B1 --> Mat(\"B\") Tile(0.022)\n\
         C1 --> Mat(\"C\") Tile(0.026)\n\
         D1 --> Mat(\"D\") Tile(0.020)\n\
         E1 --> Mat(\"E\") Tile(0.024)\n\
         Tile(h) --> Translate(0.006, 0.045, -0.05) Rotate(0.9972, 0.075, 0, 0) Size(scope.x - 0.012, h, scope.z + 0.09) I(\"Bar\")",
        number(w),
        number(long)
    );
    let slots = ["A", "B", "C", "D", "E"];
    let coats: Vec<(&str, Coat)> = slots.into_iter().zip(coats).collect();
    let mut kind = drawn(rules, [w, 0.02, long], &coats, &[]);
    if let GeneratorKind::Shape { seed: s, .. } = &mut kind {
        *s = seed;
    }
    let corner = turned(turn, [-w / 2.0, 0.0, -long / 2.0]);
    prim(kind, plus(at, corner), turn)
}

/// A window `w` by `h` of bottles laid in mortar, their ends to the front;
/// green, honey and clear, with the light of the room in them from dusk.
pub(super) fn bottles([w, h]: [f32; 2], at: [f32; 3], turn: Fp4, seed: u64) -> Generator {
    let step = 0.135;
    let rules = format!(
        "Lot --> Size({w},{h},0.05) Row0\n\
         Row0 --> Repeat(Y, {step}) {{ Row1 }}\n\
         Row1 --> Row(split.i)\n\
         Row(k) --> Translate({half} * (k - 2 * floor(k / 2)), 0, 0) Size(scope.x - {half}, scope.y, scope.z) Repeat(X, {step}) {{ One }}\n\
         One --> 40% G | 32% H | 28% P\n\
         G --> Mat(\"G\") End\n\
         H --> Mat(\"H\") End\n\
         P --> Mat(\"P\") End\n\
         End --> Translate(scope.x / 2 - 0.054, scope.y / 2 + 0.054, 0) Rotate(0.70711, 0.70711, 0, 0) Size(0.108, 0.07, 0.108) I(\"Disc\")",
        w = number(w),
        h = number(h),
        half = number(step / 2.0),
    );
    let coats = [("G", Coat::Green), ("H", Coat::Honey), ("P", Coat::Pale)];
    let mut kind = drawn(rules, [w, h, 0.05], &coats, &["Disc"]);
    if let GeneratorKind::Shape { seed: s, .. } = &mut kind {
        *s = seed;
    }
    let corner = turned(turn, [-w / 2.0, -h / 2.0, 0.0]);
    prim(kind, plus(at, corner), turn)
}

/// Rubble at the foot of things: `n` broken lumps strewn within `half` of
/// `at`, the largest `size` across.
pub(super) fn rubble(
    at: [f32; 3],
    half: [f32; 2],
    size: f32,
    n: usize,
    salt: usize,
) -> Vec<Generator> {
    (0..n)
        .map(|i| {
            let j = |k: usize| jitter(i, salt + k);
            let s = size * (0.55 + 0.45 * j(0).abs());
            let sides = [s, s * (0.55 + 0.2 * j(1)), s * (0.75 + 0.2 * j(2))];
            let foot = plus(at, [half[0] * j(3), sides[1] * 0.30, half[1] * j(4)]);
            let turn = quat_mul(quat_y(3.0 * j(5)), quat_x(0.30 * j(6)));
            tipped(slab(sides, foot, Coat::Broken), turn)
        })
        .collect()
}

/// A pot of tin or clay with something growing: `grown` stands on its soil.
pub(super) fn pot(r: f32, h: f32, at: [f32; 3], coat: Coat) -> Vec<Generator> {
    vec![
        limb(
            &[
                [at[0], at[1], at[2], 0.80 * r],
                [at[0], at[1] + h, at[2], r],
            ],
            [14, 2],
            coat,
        ),
        drum(
            r * 0.94,
            0.03,
            14,
            plus(at, [0.0, h + 0.002, 0.0]),
            Coat::Soil,
        ),
    ]
}

/// The five paints a roof of road signs is made of.
pub(super) const SIGNS: [Coat; 5] = [
    Coat::Paint(Hue::Way),
    SUN,
    BONE,
    CORAL,
    Coat::Paint(Hue::Country),
];
