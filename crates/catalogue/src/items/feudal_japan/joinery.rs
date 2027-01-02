//! What a carpenter and a paper maker add to a house (#972): brackets in
//! tiers, railings that wrap a storey, paper screens and lattices, split
//! cloths over a door with a crest of our own, straw ropes with paper
//! streamers.
//!
//! Most are drawn round the origin, looking to the front, and set down with
//! [`carried`]; plain wood is bound into few parts.

use std::f32::consts::{PI, TAU};

use crate::items::indoors::slid;
use crate::items::util::{
    bind, boss, carried, drum, id_quat, limb, number, plus, prim, quat_y, slab, turning, windblown,
    with_face,
};
use crate::making::bind_tight;
use crate::pds::generator::FaceKey;
use crate::pds::{Fp3, Fp4, Generator};

use super::coats::Coat;
use super::roofs::{bar, motif, sheet};

/// The four sides of a house: the turn that brings the front there, and
/// whether its width is the house's depth.
pub(super) const SIDES: [(f32, bool); 4] = [
    (0.0, false),
    (0.5 * PI, true),
    (PI, false),
    (1.5 * PI, true),
];

/// Three tiers of blocks and arms over a post's head, stepping out to carry
/// the eaves: 0.74 high and 0.80 out at `size` 1. It stands on the origin
/// and reaches to the front.
pub(super) fn bracket(size: f32, wood: Coat, ends: Coat) -> Vec<Generator> {
    let mut parts = vec![
        slab([0.36, 0.12, 0.36], [0.0, 0.15, 0.0], wood),
        slab([0.24, 0.10, 0.24], [0.0, 0.05, 0.0], wood),
        slab([1.06, 0.13, 0.15], [0.0, 0.275, 0.0], wood),
        slab([0.15, 0.135, 0.98], [0.0, 0.274, -0.29], wood),
        slab([0.80, 0.13, 0.14], [0.0, 0.545, -0.62], wood),
        slab([0.10, 0.09, 0.03], [0.0, 0.276, -0.79], ends),
    ];
    for x in [-0.42, 0.0, 0.42] {
        parts.push(slab([0.21, 0.13, 0.20], [x, 0.405, 0.0], wood));
    }
    parts.push(slab([0.20, 0.13, 0.21], [0.0, 0.41, -0.62], wood));
    for x in [-0.31, 0.31] {
        parts.push(slab([0.17, 0.12, 0.18], [x, 0.67, -0.62], wood));
    }
    for e in [-1.0, 1.0] {
        parts.push(slab([0.03, 0.09, 0.10], [e * 0.54, 0.276, 0.0], ends));
        parts.push(slab([0.03, 0.09, 0.09], [e * 0.41, 0.546, -0.62], ends));
    }
    grown_boxes(parts, size)
}

/// Plain boxes at `size`, their scale written into their own sides, so that
/// [`bind`] takes them.
pub(super) fn grown_boxes(parts: Vec<Generator>, size: f32) -> Vec<Generator> {
    carried(parts, [0.0; 3], id_quat(), size)
        .into_iter()
        .map(unscaled)
        .collect()
}

/// `part`, a plain box, with its scale written into its size.
fn unscaled(mut part: Generator) -> Generator {
    let by = part.transform.scale.0[0];
    if let crate::pds::GeneratorKind::Cuboid { size, .. } = &mut part.kind {
        *size = Fp3(size.0.map(|side| side * by));
        part.transform.scale = Fp3([1.0; 3]);
    }
    part
}

/// `at`, in the frame of a side, in the house's own.
pub(super) fn around(turn: f32, [x, y, z]: [f32; 3]) -> [f32; 3] {
    let (s, c) = turn.sin_cos();
    [x * c + z * s, y, -x * s + z * c]
}

/// A railing round a storey: `half` its half sides at the posts, `high`,
/// standing at `y`. Its rails cross at the corners and turn up a little.
/// `gate` leaves an opening this wide in the front. The posts' caps are
/// separate parts and come last.
pub(super) fn railing_ring(
    half: [f32; 2],
    y: f32,
    high: f32,
    gate: Option<f32>,
    wood: Coat,
) -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut caps = Vec::new();
    let thick = 0.05 + 0.05 * high;
    for (k, (turn, across)) in SIDES.into_iter().enumerate() {
        let [w, d] = if across { [half[1], half[0]] } else { half };
        let hair = 0.004 * (k % 2) as f32;
        let front = k == 0;
        let runs: Vec<[f32; 2]> = match gate.filter(|_| front) {
            Some(open) => vec![[-w - 0.22, -open / 2.0], [open / 2.0, w + 0.22]],
            None => vec![[-w - 0.22, w + 0.22]],
        };
        let mut rail = |a: f32, b: f32, up: f32, size: [f32; 2], coat: Coat| {
            parts.push(bar(
                around(turn, [a, y + up + hair, -d]),
                around(turn, [b, y + up + hair, -d]),
                size,
                coat,
            ));
        };
        for [a, b] in &runs {
            rail(*a, *b, 0.06, [thick * 1.1, thick], wood);
            rail(*a, *b, high * 0.62, [thick * 0.7, thick * 0.6], wood);
            rail(*a, *b, high, [thick, thick * 0.85], wood);
        }
        // Small posts between the rails, and an end that turns up.
        for [a, b] in runs {
            let steps = ((b - a) / (0.9 * high + 0.35)).round().max(1.0);
            for i in 1..steps as usize {
                let x = a + (b - a) * i as f32 / steps;
                let foot = around(turn, [x, y + high * 0.31, -d]);
                parts.push(slab([thick * 0.8, high * 0.6, thick * 0.8], foot, wood));
            }
        }
        for e in [-1.0, 1.0] {
            parts.push(bar(
                around(turn, [e * (w + 0.20), y + high + hair, -d]),
                around(turn, [e * (w + 0.42), y + high + 0.10, -d]),
                [thick * 0.9, thick * 0.8],
                wood,
            ));
        }
        let corner = around(turn, [w, y + high * 0.5, -d]);
        parts.push(slab([thick * 1.3, high, thick * 1.3], corner, wood));
        caps.push(plus(corner, [0.0, high * 0.5, 0.0]));
        if let Some(open) = gate.filter(|_| front) {
            for e in [-1.0, 1.0] {
                let at = around(turn, [e * open / 2.0, y + high * 0.54, -d]);
                parts.push(slab([thick * 1.5, high * 1.08, thick * 1.5], at, wood));
                caps.push(plus(at, [0.0, high * 0.54, 0.0]));
            }
        }
    }
    parts.extend(
        caps.into_iter()
            .map(|at| onion(at, thick * 1.35, Coat::Gold)),
    );
    parts
}

/// The onion-shaped cap of a post, `r` thick, standing at `at`: a few short
/// rods in one part, which a railing's own part can take in.
pub(super) fn onion(at: [f32; 3], r: f32, coat: Coat) -> Generator {
    let rods = [
        [0.0, 0.36, 0.95, 0.95],
        [0.35, 0.56, 0.95, 0.55],
        [0.54, 1.45, 0.55, 1.05],
        [1.43, 2.30, 1.05, 0.50],
        [2.28, 3.0, 0.50, 0.02],
    ]
    .map(|by| by.map(|v| v * r))
    .map(|[from, to, foot, top]| {
        limb(
            &[[0.0, from, 0.0, foot], [0.0, to, 0.0, top]],
            [10, 2],
            coat,
        )
    });
    let mut cap = bind(rods.to_vec()).remove(0);
    let on = cap.transform.translation.0;
    cap.transform.translation = Fp3(plus(on, at));
    cap
}

/// A sheet of lit paper `wide` and `high`, its middle at `at`: a grammar, so
/// that a house's windows go into one part with their bars.
pub(super) fn pane([wide, high]: [f32; 2], at: [f32; 3]) -> Generator {
    let [w, h] = [number(wide), number(high)];
    let rules = format!(
        "Lot-->Translate(-{w}/2,-{h}/2,-0.015) Size({w},{h},0.027) Mat(\"Paper\") I(\"Pane\")"
    );
    let mut sheet = motif(&rules, &[("Paper", Coat::Paper)], [wide, high, 0.03]);
    sheet.transform.translation = Fp3(at);
    sheet
}

/// Paper `wide` and `high` behind a lattice of thin wood, its foot at the
/// origin, looking to the front: `cols` by `rows` fields between the thick
/// uprights of `leaves` sliding leaves. The paper is the first part.
pub(super) fn screen(
    [wide, high]: [f32; 2],
    leaves: usize,
    [cols, rows]: [usize; 2],
    wood: Coat,
) -> Vec<Generator> {
    let mut paper = vec![pane([wide - 0.02, high - 0.02], [0.0, high / 2.0, 0.0])];
    let mut bars = Vec::new();
    let leaf = wide / leaves as f32;
    for i in 0..=leaves {
        let x = i as f32 * leaf - wide / 2.0;
        bars.push(slab([0.065, high, 0.07], [x, high / 2.0, -0.02], wood));
    }
    for (y, tall) in [(0.052, 0.10), (high - 0.042, 0.08)] {
        bars.push(slab([wide + 0.02, tall, 0.066], [0.0, y, -0.025], wood));
    }
    for i in 0..leaves {
        for c in 1..cols {
            let x = (i as f32 + c as f32 / cols as f32) * leaf - wide / 2.0;
            bars.push(slab(
                [0.022, high - 0.1, 0.03],
                [x, high / 2.0, -0.022],
                wood,
            ));
        }
    }
    for r in 1..rows {
        let y = 0.1 + (high - 0.18) * r as f32 / rows as f32;
        bars.push(slab([wide, 0.022, 0.026], [0.0, y, -0.022], wood));
    }
    paper.extend(bars);
    paper
}

/// A sliding leaf `wide` by `high`, its foot's middle at `foot`: paper on a
/// frame, a board below, seen from both sides. It goes `by` metres, or stands
/// where it is.
pub(super) fn sliding_leaf(
    [wide, high]: [f32; 2],
    foot: [f32; 3],
    [cols, rows]: [usize; 2],
    by: f32,
) -> Vec<Generator> {
    let at = |x: f32, y: f32, z: f32| [x, y, z];
    let board = 0.36;
    let mut panel = slab(
        [wide - 0.03, high - 0.03, 0.022],
        plus(foot, at(0.0, high / 2.0, 0.0)),
        Coat::Screen,
    );
    // Lit from within by night, toward the street and the garden alike.
    let out = if foot[2] < 0.0 {
        FaceKey::SideNz
    } else {
        FaceKey::SidePz
    };
    panel.kind = with_face(panel.kind, out, Coat::Paper.into());
    let wood = Coat::CedarPlain;
    let mut bars = vec![slab(
        [wide - 0.02, board, 0.030],
        at(0.0, board / 2.0, 0.0),
        wood,
    )];
    for e in [-1.0, 1.0] {
        bars.push(slab(
            [0.05, high, 0.046],
            at(e * (wide / 2.0 - 0.025), high / 2.0, 0.0),
            wood,
        ));
    }
    for (y, tall) in [(0.035, 0.07), (board + 0.02, 0.04), (high - 0.034, 0.06)] {
        bars.push(slab([wide - 0.01, tall, 0.042], at(0.0, y, 0.0), wood));
    }
    for c in 1..cols {
        let x = wide * (c as f32 / cols as f32 - 0.5);
        bars.push(slab(
            [0.018, high - board, 0.036],
            at(x, (high + board) / 2.0, 0.0),
            wood,
        ));
    }
    for r in 1..rows {
        let y = board + (high - board) * r as f32 / rows as f32;
        bars.push(slab([wide - 0.04, 0.018, 0.034], at(0.0, y, 0.0), wood));
    }
    // Drawn round their own origin, so that two leaves alike are one drawing.
    let bars = carried(bind_tight(bars), foot, id_quat(), 1.0);
    if by == 0.0 {
        let mut parts = vec![panel];
        parts.extend(bars);
        parts
    } else {
        vec![slid(panel, by, bars)]
    }
}

/// Upright bars side by side over `wide` by `high`, their feet at the
/// origin's height, with a rail across them at both ends and between.
pub(super) fn lattice([wide, high]: [f32; 2], pitch: f32, wood: Coat) -> Vec<Generator> {
    let count = (wide / pitch).round().max(2.0);
    let mut parts: Vec<Generator> = (0..=count as usize)
        .map(|i| wide * (i as f32 / count - 0.5))
        .map(|x| slab([0.042, high - 0.016, 0.045], [x, high / 2.0, 0.0], wood))
        .collect();
    for (k, y) in [0.028, 0.36 * high, 0.68 * high, high - 0.028]
        .into_iter()
        .enumerate()
    {
        let hair = 0.002 * k as f32;
        parts.push(slab(
            [wide + 0.05, 0.05, 0.06 + hair],
            [0.0, y, 0.005],
            wood,
        ));
    }
    parts
}

/// A crest of our own, white on the cloth it lies on: no family wears one of
/// these.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Mon {
    Crane,
    Wave,
    Leaves,
    Moon,
}

impl Mon {
    /// The crest, `r` its radius, looking to the front from `at`, `ink` on
    /// `ground`.
    pub fn drawn(self, at: [f32; 3], r: f32, ink: Coat, ground: Coat) -> Vec<Generator> {
        let circle = |r: f32, n: usize| -> Vec<[f32; 2]> {
            (0..n)
                .map(|i| (TAU * i as f32 / n as f32).sin_cos())
                .map(|(s, c)| [c * r, s * r])
                .collect()
        };
        let mut layers: Vec<(Vec<[f32; 2]>, Coat)> = Vec::new();
        match self {
            Mon::Crane => {
                layers.push((circle(r, 20), ink));
                layers.push((circle(r * 0.88, 20), ground));
                layers.push((CRANE.map(|p| p.map(|v| v * r)).to_vec(), ink));
            }
            Mon::Wave => {
                layers.push((circle(r, 20), ink));
                layers.push((circle(r * 0.88, 20), ground));
                layers.push((WAVE.map(|p| p.map(|v| v * r)).to_vec(), ink));
            }
            Mon::Leaves => {
                for k in 0..3 {
                    let turn = TAU * (k as f32 / 3.0 + 0.25);
                    let (s, c) = turn.sin_cos();
                    let leaf = LEAF.map(|[u, v]| [(u * c - v * s) * r, (u * s + v * c) * r]);
                    layers.push((leaf.to_vec(), ink));
                }
                layers.push((circle(r * 0.17, 8), ground));
            }
            Mon::Moon => {
                layers.push((circle(r, 20), ink));
                let bite = circle(r * 0.80, 18)
                    .into_iter()
                    .map(|[x, y]| [x + 0.17 * r, y + 0.10 * r])
                    .collect();
                layers.push((bite, ground));
                let star = circle(r * 0.20, 8)
                    .into_iter()
                    .map(|[x, y]| [x + 0.28 * r, y + 0.16 * r])
                    .collect();
                layers.push((star, ink));
            }
        }
        layers
            .into_iter()
            .enumerate()
            .map(|(i, (outline, coat))| {
                let mut part = sheet(&outline, coat);
                let out = -0.006 * i as f32;
                part.transform.translation = Fp3(plus(at, [0.0, 0.0, out]));
                part
            })
            .collect()
    }
}

/// A crane with its wings raised round it.
const CRANE: [[f32; 2]; 19] = [
    [0.02, -0.72],
    [0.16, -0.40],
    [0.44, -0.30],
    [0.70, 0.02],
    [0.74, 0.36],
    [0.52, 0.12],
    [0.54, 0.44],
    [0.34, 0.14],
    [0.30, 0.42],
    [0.12, 0.10],
    [0.10, 0.44],
    [0.24, 0.62],
    [-0.02, 0.56],
    [-0.08, 0.12],
    [-0.34, 0.50],
    [-0.36, 0.16],
    [-0.68, 0.36],
    [-0.62, -0.10],
    [-0.20, -0.38],
];

/// A breaking wave.
const WAVE: [[f32; 2]; 17] = [
    [-0.74, -0.30],
    [-0.52, -0.02],
    [-0.30, 0.34],
    [0.06, 0.60],
    [0.42, 0.52],
    [0.62, 0.22],
    [0.52, -0.02],
    [0.40, 0.20],
    [0.18, 0.26],
    [0.04, 0.08],
    [0.10, -0.16],
    [0.36, -0.26],
    [0.72, -0.22],
    [0.62, -0.48],
    [0.30, -0.68],
    [-0.20, -0.70],
    [-0.56, -0.54],
];

/// One of a clover's three leaves, its stalk at the middle, its outer edge
/// notched.
const LEAF: [[f32; 2]; 11] = [
    [0.08, 0.0],
    [0.24, -0.26],
    [0.52, -0.42],
    [0.82, -0.38],
    [0.96, -0.18],
    [0.80, 0.0],
    [0.96, 0.18],
    [0.82, 0.38],
    [0.52, 0.42],
    [0.24, 0.26],
    [0.10, 0.06],
];

/// A cloth split in strips, on a pole over a door: `wide` and `drop`, its
/// pole at the origin, looking to the front. It hangs on its pole and sways
/// in the wind; a crest or none runs over its strips.
pub(super) fn split_cloth(
    [wide, drop]: [f32; 2],
    strips: usize,
    cloth: Coat,
    crest: Option<Mon>,
    at: [f32; 3],
) -> Generator {
    let mut parts = Vec::new();
    let each = wide / strips as f32;
    for i in 0..strips {
        let x = (i as f32 + 0.5) * each - wide / 2.0;
        let long = drop - 0.012 * (i % 2) as f32;
        parts.push(slab(
            [each - 0.045, long, 0.022],
            [x, -long / 2.0 - 0.02, 0.003 * (i % 2) as f32],
            cloth,
        ));
    }
    let ground = match cloth {
        Coat::Undyed => Coat::White,
        Coat::Madder => Coat::DeepRed,
        _ => Coat::Tile,
    };
    if let Some(crest) = crest {
        let r = (drop * 0.32).min(wide * 0.2);
        let ink = if cloth == Coat::Undyed {
            Coat::Tile
        } else {
            Coat::White
        };
        let y = -0.02 - drop * 0.52;
        parts.extend(bind(crest.drawn([0.0, y, -0.017], r, ink, ground)));
    }
    let hub = slab([wide + 0.24, 0.05, 0.05], [0.0; 3], Coat::OldBamboo);
    let mut hung = turning(hub, [1.0, 0.0, 0.0], windblown(7.0), parts);
    hung.transform.translation = Fp3(at);
    hung
}

/// A straw rope, thick in the middle, that hangs from `a` to `b`, with paper
/// streamers from it.
pub(in crate::items) fn straw_rope(
    a: [f32; 3],
    b: [f32; 3],
    [sag, thick]: [f32; 2],
    streamers: usize,
) -> Vec<Generator> {
    let at = |t: f32| {
        let mut p = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        p[1] -= sag * 4.0 * t * (1.0 - t);
        p
    };
    let stations: Vec<[f32; 4]> = (0..=8)
        .map(|i| i as f32 / 8.0)
        .map(|t| {
            let [x, y, z] = at(t);
            [x, y, z, thick * (0.42 + 0.58 * (PI * t).sin())]
        })
        .collect();
    let mut parts = vec![limb(&stations, [8, 3], Coat::StrawPlain)];
    // The lay of its strands: a cord wound round it.
    let mut wound = Vec::new();
    for i in 1..14 {
        let t = i as f32 / 14.0;
        let [x, y, z] = at(t);
        let r = thick * (0.42 + 0.58 * (PI * t).sin());
        let lean = 0.55 * r;
        wound.push(bar(
            [x - lean, y - r * 0.98, z - r * 0.62],
            [x + lean, y + r * 0.98, z - r * 0.62],
            [0.02 + 0.10 * r, 0.02 + 0.10 * r],
            Coat::OldBamboo,
        ));
    }
    for i in 0..streamers {
        let t = (i as f32 + 0.5) / streamers as f32;
        let t = 0.10 + 0.80 * t;
        wound.extend(streamer(
            plus(at(t), [0.0, -0.5 * thick, 0.0]),
            0.30 + 1.2 * thick,
        ));
    }
    parts.extend(bind(wound));
    parts
}

/// A strip of white paper folded in steps, `long`, hanging from `at`.
pub(super) fn streamer(at: [f32; 3], long: f32) -> Vec<Generator> {
    let step = long / 3.0;
    (0..3)
        .map(|i| {
            let i = i as f32;
            let to = [
                step * (0.30 * i - 0.30),
                -step * (i * 0.86 + 0.5),
                -0.012 * i,
            ];
            slab([step * 0.62, step * 1.05, 0.012], plus(at, to), Coat::White)
        })
        .collect()
}

/// A tassel of straw under a rope.
pub(super) fn tassel(at: [f32; 3], long: f32) -> Generator {
    let [x, y, z] = at;
    limb(
        &[
            [x, y + 0.03, z, long * 0.09],
            [x, y - long * 0.2, z, long * 0.10],
            [x, y - long, z, long * 0.24],
        ],
        [8, 3],
        Coat::StrawPlain,
    )
}

/// A fish-shaped kite or a banner is one part; this is the banner: a cloth
/// `wide` and `high` along a pole's upper end, on an arm, that swings in the
/// wind. The pole stands at `at` and is `tall`.
pub(super) fn banner(
    at: [f32; 3],
    tall: f32,
    [wide, high]: [f32; 2],
    cloth: Coat,
    crest: Mon,
) -> Vec<Generator> {
    let pole = drum(
        0.045,
        tall,
        8,
        plus(at, [0.0, tall / 2.0, 0.0]),
        Coat::OldBamboo,
    );
    let arm_y = tall - 0.18;
    let ink = if cloth == Coat::Undyed {
        Coat::Tile
    } else {
        Coat::White
    };
    let ground = match cloth {
        Coat::Undyed => Coat::White,
        Coat::Madder => Coat::DeepRed,
        _ => Coat::Tile,
    };
    let middle = 0.05 + wide / 2.0;
    let r = wide * 0.36;
    let mut face = crest.drawn([middle, -high * 0.24, -0.018], r, ink, ground);
    // The same crest on the back.
    face.extend(carried(
        crest.drawn([-middle, -high * 0.24, -0.018], r, ink, ground),
        [0.0; 3],
        quat_y(PI),
        1.0,
    ));
    for k in 0..2 {
        let y = -high * (0.80 + 0.10 * k as f32);
        face.push(slab(
            [wide * 0.97, high * 0.045, 0.034],
            [middle, y, 0.0],
            ink,
        ));
    }
    let mut parts = vec![slab([wide, high, 0.024], [middle, -high / 2.0, 0.0], cloth)];
    parts.extend(bind(face));
    let hub = slab([wide + 0.14, 0.04, 0.04], [0.0; 3], Coat::OldBamboo);
    let mut hung = turning(hub, [1.0, 0.0, 0.0], windblown(9.0), parts);
    hung.transform.translation = Fp3(plus(at, [wide / 2.0, arm_y, 0.0]));
    for child in &mut hung.children {
        child.transform.translation.0[0] -= wide / 2.0;
    }
    vec![
        pole,
        hung,
        boss(
            [0.075; 3],
            [6, 10],
            plus(at, [0.0, tall + 0.04, 0.0]),
            Coat::Gold,
        ),
    ]
}

/// Slats of split bamboo on cords, hung before a window: `wide`, `high`, its
/// upper edge at the origin.
pub(super) fn blind([wide, high]: [f32; 2]) -> Vec<Generator> {
    let mut parts = vec![slab(
        [wide, high, 0.02],
        [0.0, -high / 2.0, 0.0],
        Coat::OldBamboo,
    )];
    let rows = (high / 0.11).round() as usize;
    for i in 0..=rows {
        let y = -high * i as f32 / rows as f32;
        let hair = 0.002 * (i % 3) as f32;
        parts.push(slab(
            [wide + 0.03, 0.022, 0.034 + hair],
            [0.0, y, 0.0],
            Coat::CypressEdge,
        ));
    }
    for x in [-0.3, 0.3] {
        parts.push(slab(
            [0.05, high * 0.98, 0.045],
            [x * wide, -high / 2.0, 0.0],
            Coat::Tile,
        ));
    }
    parts
}

/// `parts` turned about the upright axis by `turn` and moved `to`.
pub(super) fn set(parts: Vec<Generator>, to: [f32; 3], turn: f32) -> Vec<Generator> {
    carried(parts, to, quat_y(turn), 1.0)
}

/// `parts` laid over by `turn` and moved `to`.
pub(super) fn laid(parts: Vec<Generator>, to: [f32; 3], turn: Fp4) -> Vec<Generator> {
    carried(parts, to, turn, 1.0)
}

/// A post with a stone under it: `r` thick, from `foot` up to `top`.
pub(in crate::items) fn column(
    [x, z]: [f32; 2],
    [foot, top]: [f32; 2],
    r: f32,
    coat: Coat,
) -> Generator {
    prim(
        crate::items::util::solid(crate::items::util::cylinder_tapered(
            r,
            top - foot,
            12,
            0.0,
            coat.into(),
        )),
        [x, (foot + top) / 2.0, z],
        id_quat(),
    )
}

/// The posts and rails of a timber house standing proud of its walls: `half`
/// the walls' half sides, from `foot` to `top`, `posts` to the front and to
/// a side with the corners', a rail at each height of `rails`.
pub(super) fn timber_frame(
    half: [f32; 2],
    [foot, top]: [f32; 2],
    posts: [usize; 2],
    rails: &[f32],
    thick: f32,
    coat: Coat,
) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (k, (turn, across)) in SIDES.into_iter().enumerate() {
        let ([w, d], count) = if across {
            ([half[1], half[0]], posts[1])
        } else {
            (half, posts[0])
        };
        for i in 0..count - 1 {
            let x = w * (2.0 * i as f32 / (count - 1) as f32 - 1.0);
            let corner = i == 0;
            let side = if corner { thick * 1.25 } else { thick };
            let high = top - foot;
            parts.push(slab(
                [side, high, side],
                around(turn, [x, foot + high / 2.0, -d]),
                coat,
            ));
        }
        let hair = 0.004 * (k % 2) as f32;
        for &y in rails {
            parts.push(bar(
                around(turn, [-w - thick * 0.9, y + hair, -d]),
                around(turn, [w + thick * 0.9, y + hair, -d]),
                [thick * 0.78, thick * 0.9],
                coat,
            ));
        }
    }
    parts
}
