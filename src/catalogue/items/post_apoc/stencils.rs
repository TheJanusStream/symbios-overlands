//! Pictures of the kit (#972): what its people cut out of cardboard and
//! spray through - a sun, an open hand, a fish - and the signs of the roads
//! they came by, whose pictures and arrows need no words.
//!
//! A picture is a flat sheet cut to an outline and seen from both sides
//! ([`cut`]); all of them are drawn round the origin facing the front (-Z)
//! and left to `bind`.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    drum, id_quat, number, numbers, plus, prim, quat_x, tipped, turned,
};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind, SovereignMaterialSettings};

use super::coats::{BONE, CORAL, Coat, Hue, SUN};

/// A grammar of plain ornament, nothing in it solid: one rule a line, its
/// coats named by their slots.
pub(super) fn drawn(
    rules: String,
    room: [f32; 3],
    coats: &[(&str, Coat)],
    round: &[&str],
) -> GeneratorKind {
    GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3(room),
        seed: 1,
        materials: coats
            .iter()
            .map(|(slot, coat)| (slot.to_string(), (*coat).into()))
            .collect(),
        round_meshes: round.iter().map(|mesh| mesh.to_string()).collect(),
        // Never drawn: an empty list would say that nobody has thought about
        // what is solid here.
        solid_meshes: vec!["None".to_string()],
    }
}

/// A flat sheet cut to `outline`, whose corners are shares of its width and
/// height from its lower corner on -X: `w` by `h` about `at`, facing the
/// front once turned by `turn`.
pub(super) fn cut(
    outline: &[[f32; 2]],
    [w, h]: [f32; 2],
    at: [f32; 3],
    turn: Fp4,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let corners: Vec<String> = outline
        .iter()
        .map(|[x, y]| format!("({},{})", number(*x), number(*y)))
        .collect();
    let rules = format!(
        "Lot --> Size({}, 0) Mat(\"A\") Cut\nCut --> Polygon({}) I(\"Sheet\")",
        numbers(&[w, h]),
        corners.join(",")
    );
    let mut kind = drawn(rules, [w, 0.0, 0.02], &[], &[]);
    if let GeneratorKind::Shape { materials, .. } = &mut kind {
        *materials = HashMap::from([("A".to_string(), coat.into())]);
    }
    let corner = turned(turn, [-w / 2.0, -h / 2.0, 0.0]);
    prim(kind, plus(at, corner), turn)
}

/// The same, square to the front.
fn flat(outline: &[[f32; 2]], size: [f32; 2], at: [f32; 3], coat: Coat) -> Generator {
    cut(outline, size, at, id_quat(), coat)
}

/// A regular outline: `n` points out to the edge, and between each two a
/// corner at the share `inner` of it. With `inner` 1 it has `2 n` sides.
pub(super) fn star(n: usize, inner: f32) -> Vec<[f32; 2]> {
    (0..2 * n)
        .map(|i| {
            let far = if i % 2 == 0 { 0.5 } else { 0.5 * inner };
            let (s, c) = (TAU * i as f32 / (2 * n) as f32).sin_cos();
            [0.5 + far * s, 0.5 + far * c]
        })
        .collect()
}

/// A flower's outline: `n` round petals.
pub(super) fn petals(n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .flat_map(|i| {
            [(-0.36, 0.30), (-0.22, 0.48), (0.22, 0.48), (0.36, 0.30)].map(|(turn, far)| {
                let (s, c) = (TAU * (i as f32 + turn) / n as f32).sin_cos();
                [0.5 + far * s, 0.5 + far * c]
            })
        })
        .collect()
}

/// A disc that faces the front, plain enough for `bind`.
pub(super) fn dot(
    r: f32,
    thick: f32,
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    tipped(drum(r, thick, 20, at, coat), quat_x(FRAC_PI_2))
}

/// A sun `r` to the tips of its rays, long ones and short.
pub(super) fn sun(r: f32, at: [f32; 3], rays: Coat, heart: Coat) -> Vec<Generator> {
    let side = [2.0 * r; 2];
    let short = [1.62 * r; 2];
    let turn = crate::catalogue::items::util::quat_z(TAU / 24.0);
    vec![
        cut(
            &star(12, 0.60),
            short,
            plus(at, [0.0, 0.0, -0.004]),
            turn,
            heart,
        ),
        flat(&star(12, 0.56), side, plus(at, [0.0, 0.0, -0.010]), rays),
        dot(0.50 * r, 0.02, plus(at, [0.0, 0.0, -0.017]), heart),
        dot(0.38 * r, 0.02, plus(at, [0.0, 0.0, -0.025]), rays),
    ]
}

const HAND: [[f32; 2]; 21] = [
    [0.30, 0.0],
    [0.68, 0.0],
    [0.78, 0.28],
    [0.98, 0.48],
    [0.90, 0.57],
    [0.74, 0.45],
    [0.76, 0.84],
    [0.66, 0.87],
    [0.62, 0.52],
    [0.585, 0.52],
    [0.58, 0.97],
    [0.47, 0.98],
    [0.46, 0.52],
    [0.43, 0.52],
    [0.36, 0.90],
    [0.25, 0.87],
    [0.32, 0.48],
    [0.29, 0.46],
    [0.16, 0.70],
    [0.07, 0.64],
    [0.20, 0.28],
];

/// An open hand, `h` high.
pub(super) fn hand(h: f32, at: [f32; 3], turn: Fp4, coat: Coat) -> Generator {
    cut(&HAND, [0.86 * h, h], at, turn, coat)
}

const FISH: [[f32; 2]; 12] = [
    [0.0, 0.10],
    [0.20, 0.40],
    [0.40, 0.16],
    [0.62, 0.05],
    [0.84, 0.16],
    [1.0, 0.46],
    [0.86, 0.80],
    [0.62, 0.95],
    [0.40, 0.86],
    [0.20, 0.60],
    [0.0, 0.92],
    [0.07, 0.50],
];

/// A fish `w` long, its nose toward +X.
pub(super) fn fish(w: f32, at: [f32; 3], turn: Fp4, coat: Coat) -> Vec<Generator> {
    let eye = plus(at, turned(turn, [0.33 * w, 0.05 * w, -0.008]));
    vec![
        cut(&FISH, [w, 0.46 * w], at, turn, coat),
        dot(0.030 * w, 0.010, eye, Coat::Dark),
    ]
}

const ARROW: [[f32; 2]; 7] = [
    [0.34, 0.0],
    [0.66, 0.0],
    [0.66, 0.50],
    [1.0, 0.50],
    [0.5, 1.0],
    [0.0, 0.50],
    [0.34, 0.50],
];

/// An arrow `h` long that points up until it is turned.
pub(super) fn arrow(h: f32, at: [f32; 3], turn: Fp4, coat: Coat) -> Generator {
    cut(&ARROW, [0.68 * h, h], at, turn, coat)
}

/// The signs a road leaves behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Sign {
    /// A blue disc with an arrow, turned so far from upright.
    Way(f32),
    /// A red ring round white.
    Ring,
    /// A red-edged triangle with a hill in it.
    Hill,
    /// A yellow diamond with a bend in it.
    Bend,
    /// A red octagon with an open hand.
    Halt,
}

/// A road sign `size` across about `at`, its back bare steel.
pub(super) fn sign(what: Sign, size: f32, at: [f32; 3], turn: Fp4) -> Vec<Generator> {
    let s = size;
    let at_out = |x: f32, y: f32, out: f32| plus(at, turned(turn, [x * s, y * s, -out]));
    let sheet = |outline: &[[f32; 2]], share: [f32; 2], place: [f32; 3], coat: Coat| {
        cut(outline, share.map(|side| side * s), place, turn, coat)
    };
    let round = star(9, 0.985);
    let octagon: Vec<[f32; 2]> = (0..8)
        .map(|i| {
            let (sn, c) = (TAU * (i as f32 + 0.5) / 8.0).sin_cos();
            [0.5 + 0.54 * sn, 0.5 + 0.54 * c]
        })
        .collect();
    const TRIANGLE: [[f32; 2]; 6] = [
        [0.06, 0.0],
        [0.94, 0.0],
        [1.0, 0.09],
        [0.54, 1.0],
        [0.46, 1.0],
        [0.0, 0.09],
    ];
    const DIAMOND: [[f32; 2]; 4] = [[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]];
    let back = |outline: &[[f32; 2]], share: [f32; 2]| {
        sheet(outline, share, at_out(0.0, 0.0, -0.012), Coat::Steel)
    };
    let quarter = |turns: f32| {
        crate::catalogue::items::util::quat_mul(turn, crate::catalogue::items::util::quat_z(turns))
    };
    match what {
        Sign::Way(points) => vec![
            back(&round, [1.0; 2]),
            sheet(&round, [1.0; 2], at, BONE),
            sheet(
                &round,
                [0.92; 2],
                at_out(0.0, 0.0, 0.008),
                Coat::Paint(Hue::Way),
            ),
            cut(
                &ARROW,
                [0.46 * s, 0.66 * s],
                at_out(0.0, 0.0, 0.016),
                quarter(points),
                BONE,
            ),
        ],
        Sign::Ring => vec![
            back(&round, [1.0; 2]),
            sheet(&round, [1.0; 2], at, CORAL),
            sheet(&round, [0.72; 2], at_out(0.0, 0.0, 0.008), BONE),
        ],
        Sign::Hill => vec![
            back(&TRIANGLE, [1.0, 0.88]),
            sheet(&TRIANGLE, [1.0, 0.88], at, CORAL),
            sheet(&TRIANGLE, [0.68, 0.60], at_out(0.0, -0.045, 0.008), BONE),
            sheet(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]],
                [0.36, 0.22],
                at_out(0.02, -0.19, 0.016),
                Coat::Dark,
            ),
        ],
        Sign::Bend => vec![
            back(&DIAMOND, [1.0; 2]),
            sheet(&DIAMOND, [1.0; 2], at, Coat::Dark),
            sheet(&DIAMOND, [0.90; 2], at_out(0.0, 0.0, 0.008), SUN),
            sheet(
                &[
                    [0.0, 0.0],
                    [0.34, 0.0],
                    [0.34, 0.34],
                    [0.72, 0.58],
                    [0.72, 0.72],
                    [1.0, 0.72],
                    [0.56, 1.0],
                    [0.12, 0.72],
                    [0.40, 0.72],
                    [0.0, 0.46],
                ],
                [0.36, 0.52],
                at_out(0.0, 0.0, 0.016),
                Coat::Dark,
            ),
        ],
        Sign::Halt => vec![
            back(&octagon, [0.96; 2]),
            sheet(&octagon, [0.96; 2], at, BONE),
            sheet(&octagon, [0.87; 2], at_out(0.0, 0.0, 0.008), CORAL),
            sheet(&HAND, [0.46, 0.54], at_out(0.0, 0.01, 0.016), BONE),
        ],
    }
}

/// A motorway's board `w` by `h` about `at`, in white lines on blue or
/// green: a road that forks, and an arrow along each way.
pub(super) fn board([w, h]: [f32; 2], at: [f32; 3], coat: Coat) -> Vec<Generator> {
    const ROUNDED: [[f32; 2]; 8] = [
        [0.03, 0.0],
        [0.97, 0.0],
        [1.0, 0.05],
        [1.0, 0.95],
        [0.97, 1.0],
        [0.03, 1.0],
        [0.0, 0.95],
        [0.0, 0.05],
    ];
    let on = |x: f32, y: f32, out: f32| plus(at, [x * w, y * h, -out]);
    let mut parts = vec![
        flat(&ROUNDED, [w, h], at, coat),
        flat(&ROUNDED, [w - 0.10, h - 0.10], on(0.0, 0.0, 0.008), BONE),
        flat(&ROUNDED, [w - 0.18, h - 0.18], on(0.0, 0.0, 0.016), coat),
    ];
    // The viewer's right is -X.
    const FORK: [[f32; 2]; 16] = [
        [0.44, 0.0],
        [0.58, 0.0],
        [0.58, 0.72],
        [0.70, 0.72],
        [0.51, 1.0],
        [0.32, 0.72],
        [0.44, 0.72],
        [0.44, 0.44],
        [0.26, 0.60],
        [0.26, 0.70],
        [0.33, 0.70],
        [0.18, 0.90],
        [0.04, 0.70],
        [0.12, 0.70],
        [0.12, 0.52],
        [0.44, 0.22],
    ];
    parts.push(flat(
        &FORK,
        [(0.62 * h).min(0.5 * w), 0.72 * h],
        on(0.20, 0.0, 0.024),
        BONE,
    ));
    let slant = crate::catalogue::items::util::quat_z(0.79);
    parts.push(cut(
        &ARROW,
        [0.34 * h, 0.50 * h],
        on(-0.22, 0.14, 0.024),
        slant,
        BONE,
    ));
    parts.push(flat(
        &ROUNDED,
        [0.42 * w, 0.12 * h],
        on(-0.24, -0.28, 0.024),
        BONE,
    ));
    parts
}
