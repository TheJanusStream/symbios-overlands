//! The colony's signs (#972): pictures cut from sheet and painted, never
//! words. Where a town would write "water" there is a drop, and a bed has a
//! moon over it.
//!
//! A [`Picture`] is drawn in a square one unit wide round its middle, x to
//! the right and y up as one stands before it. It is one `Shape` node with
//! nothing solid in it, so [`bind`](crate::catalogue::items::util::bind)
//! writes many of them into one part.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{drum, number, plus, prim, quat_mul, quat_x, tipped};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind};

use super::coats::Coat;
use super::shells::ahead;

/// What a sign shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Picture {
    /// Home: a planet and its ring.
    Planet,
    /// The port: a rocket that lifts off.
    Rocket,
    /// The garden, water, food, the sun's work, beds, power, and the voice
    /// that is sent far.
    Leaf,
    Drop,
    Orange,
    Sun,
    Moon,
    Bolt,
    Wave,
    /// What stands behind a porthole: a cat, a plant in a pot.
    Cat,
    Pot,
}

/// A sheet of the picture: its colour, and its outline.
pub(super) type Sheet = (Coat, Vec<[f32; 2]>);

/// An even many-sided outline, squashed by `flat` and turned by `lean`.
pub(super) fn oval([x, y]: [f32; 2], r: f32, flat: f32, lean: f32, sides: usize) -> Vec<[f32; 2]> {
    (0..sides)
        .map(|i| {
            let a = TAU * i as f32 / sides as f32;
            let (u, v) = (r * a.cos(), r * flat * a.sin());
            [
                x + u * lean.cos() - v * lean.sin(),
                y + u * lean.sin() + v * lean.cos(),
            ]
        })
        .collect()
}

/// A band along an oval from `from` to `to` turns, `wide` across.
pub(super) fn arc(
    [x, y]: [f32; 2],
    [r, flat, lean]: [f32; 3],
    [from, to]: [f32; 2],
    wide: f32,
) -> Vec<[f32; 2]> {
    const STEPS: usize = 9;
    let at = |r: f32, flat: f32, i: usize| {
        let a = TAU * (from + (to - from) * i as f32 / STEPS as f32);
        let (u, v) = (r * a.cos(), r * flat * a.sin());
        [
            x + u * lean.cos() - v * lean.sin(),
            y + u * lean.sin() + v * lean.cos(),
        ]
    };
    let inner = (r - wide) / r * flat * if flat < 0.6 { 0.72 } else { 1.0 };
    let outside = (0..=STEPS).map(|i| at(r, flat, i));
    let inside = (0..=STEPS).rev().map(|i| at(r - wide, inner, i));
    outside.chain(inside).collect()
}

impl Picture {
    /// Its sheets, the hindmost first.
    fn sheets(self) -> Vec<Sheet> {
        match self {
            Picture::Planet => vec![
                (
                    Coat::White,
                    arc([0.0, 0.0], [0.47, 0.30, 0.35], [0.0, 0.5], 0.09),
                ),
                (Coat::Orange, oval([0.0, 0.0], 0.27, 1.0, 0.0, 20)),
                (
                    Coat::Amber,
                    arc([0.0, 0.0], [0.27, 1.0, 0.35], [0.04, 0.46], 0.13),
                ),
                (
                    Coat::White,
                    arc([0.0, 0.0], [0.47, 0.30, 0.35], [0.5, 1.0], 0.09),
                ),
            ],
            Picture::Rocket => vec![
                (
                    Coat::Red,
                    vec![
                        [-0.27, -0.26],
                        [-0.10, 0.02],
                        [0.10, 0.02],
                        [0.27, -0.26],
                        [0.0, -0.16],
                    ],
                ),
                (
                    Coat::Amber,
                    vec![
                        [-0.08, -0.20],
                        [0.08, -0.20],
                        [0.05, -0.36],
                        [0.0, -0.47],
                        [-0.05, -0.36],
                    ],
                ),
                (
                    Coat::White,
                    vec![
                        [-0.10, -0.22],
                        [-0.14, 0.00],
                        [-0.12, 0.20],
                        [-0.06, 0.36],
                        [0.0, 0.46],
                        [0.06, 0.36],
                        [0.12, 0.20],
                        [0.14, 0.00],
                        [0.10, -0.22],
                    ],
                ),
                (Coat::Sky, oval([0.0, 0.10], 0.065, 1.0, 0.0, 12)),
            ],
            Picture::Leaf => vec![
                (
                    Coat::Fresh,
                    vec![
                        [0.0, -0.18],
                        [0.12, -0.12],
                        [0.33, 0.02],
                        [0.40, 0.26],
                        [0.17, 0.20],
                        [0.04, 0.04],
                    ],
                ),
                (
                    Coat::Fresh,
                    vec![
                        [0.0, -0.10],
                        [-0.05, 0.10],
                        [-0.20, 0.34],
                        [-0.40, 0.36],
                        [-0.36, 0.12],
                        [-0.18, -0.06],
                    ],
                ),
                (
                    Coat::White,
                    vec![
                        [-0.03, -0.42],
                        [0.03, -0.42],
                        [0.025, -0.05],
                        [-0.025, -0.02],
                    ],
                ),
            ],
            Picture::Drop => vec![
                (
                    Coat::White,
                    vec![
                        [0.0, 0.42],
                        [-0.13, 0.17],
                        [-0.25, -0.05],
                        [-0.24, -0.22],
                        [-0.13, -0.35],
                        [0.0, -0.39],
                        [0.13, -0.35],
                        [0.24, -0.22],
                        [0.25, -0.05],
                        [0.13, 0.17],
                    ],
                ),
                (
                    Coat::Sky,
                    arc([0.0, -0.13], [0.17, 1.0, 0.0], [0.55, 0.92], 0.06),
                ),
            ],
            Picture::Orange => vec![
                (Coat::Fruit, oval([0.0, -0.06], 0.31, 0.96, 0.0, 20)),
                (
                    Coat::Fresh,
                    vec![[0.0, 0.20], [0.10, 0.36], [0.30, 0.40], [0.22, 0.24]],
                ),
                (
                    Coat::Amber,
                    arc([0.0, -0.06], [0.23, 1.0, 0.0], [0.30, 0.46], 0.05),
                ),
            ],
            Picture::Sun => {
                let rays = (0..10).map(|i| {
                    let a = TAU * i as f32 / 10.0;
                    let at = |r: f32, d: f32| [r * (a + d).cos(), r * (a + d).sin()];
                    let long = if i % 2 == 0 { 0.46 } else { 0.38 };
                    (
                        Coat::Amber,
                        vec![at(0.26, -0.18), at(long, 0.0), at(0.26, 0.18)],
                    )
                });
                rays.chain([(Coat::Orange, oval([0.0, 0.0], 0.21, 1.0, 0.0, 16))])
                    .collect()
            }
            Picture::Moon => vec![
                (Coat::Amber, {
                    let mut out: Vec<[f32; 2]> = (0..=10)
                        .map(|i| {
                            let a = 0.9 + 4.5 * i as f32 / 10.0;
                            [0.34 * a.cos(), 0.34 * a.sin()]
                        })
                        .collect();
                    out.extend((1..10).rev().map(|i| {
                        let a = 1.45 + 3.4 * i as f32 / 10.0;
                        [0.15 + 0.27 * a.cos(), 0.02 + 0.27 * a.sin()]
                    }));
                    out
                }),
                (Coat::White, star([0.20, 0.08], 0.10)),
                (Coat::White, star([0.32, 0.30], 0.07)),
            ],
            Picture::Bolt => vec![(
                Coat::Amber,
                vec![
                    [0.10, 0.44],
                    [-0.22, -0.06],
                    [-0.02, -0.06],
                    [-0.12, -0.44],
                    [0.22, 0.10],
                    [0.02, 0.10],
                ],
            )],
            Picture::Wave => vec![
                (Coat::Orange, oval([-0.24, -0.24], 0.09, 1.0, 0.0, 12)),
                (
                    Coat::White,
                    arc([-0.24, -0.24], [0.30, 1.0, 0.0], [0.0, 0.25], 0.08),
                ),
                (
                    Coat::White,
                    arc([-0.24, -0.24], [0.49, 1.0, 0.0], [0.0, 0.25], 0.08),
                ),
                (
                    Coat::White,
                    arc([-0.24, -0.24], [0.68, 1.0, 0.0], [0.0, 0.25], 0.08),
                ),
            ],
            Picture::Cat => vec![(
                Coat::Navy,
                vec![
                    [-0.24, -0.46],
                    [-0.25, -0.18],
                    [-0.16, 0.02],
                    [-0.17, 0.16],
                    [-0.17, 0.34],
                    [-0.08, 0.25],
                    [0.02, 0.25],
                    [0.11, 0.34],
                    [0.12, 0.14],
                    [0.08, 0.02],
                    [0.18, -0.20],
                    [0.24, -0.36],
                    [0.36, -0.30],
                    [0.40, -0.12],
                    [0.45, -0.14],
                    [0.42, -0.38],
                    [0.30, -0.46],
                ],
            )],
            Picture::Pot => vec![
                (
                    Coat::Shade,
                    vec![
                        [0.0, -0.20],
                        [-0.30, 0.02],
                        [-0.42, 0.24],
                        [-0.18, 0.18],
                        [0.02, -0.02],
                    ],
                ),
                (
                    Coat::Shade,
                    vec![[0.0, -0.20], [-0.09, 0.14], [0.0, 0.44], [0.10, 0.16]],
                ),
                (
                    Coat::Shade,
                    vec![
                        [0.0, -0.20],
                        [0.03, 0.02],
                        [0.20, 0.20],
                        [0.42, 0.20],
                        [0.30, 0.00],
                    ],
                ),
                (
                    Coat::Navy,
                    vec![[-0.20, -0.16], [0.20, -0.16], [0.14, -0.46], [-0.14, -0.46]],
                ),
            ],
        }
    }

    /// Its sheets one before the other, `size` times as large.
    pub fn layers(self, size: f32) -> Vec<Vec<Sheet>> {
        let larger =
            |outline: Vec<[f32; 2]>| outline.iter().map(|at| at.map(|v| size * v)).collect();
        let sheets = self.sheets().into_iter();
        sheets
            .map(|(coat, outline)| vec![(coat, larger(outline))])
            .collect()
    }

    /// The picture, `wide`, its middle at `at`, looking along `turn`.
    pub fn at(self, at: [f32; 3], turn: Fp4, wide: f32) -> Generator {
        painted(&self.layers(1.0), at, turn, wide)
    }

    /// The picture on a round plate in `field` with a white rim, `wide` in
    /// all, its back at `at` on a wall that looks along `turn`.
    pub fn plate(self, at: [f32; 3], turn: Fp4, wide: f32, field: Coat) -> [Generator; 2] {
        const THICK: f32 = 0.075;
        let rim = if field == Coat::White {
            Coat::Orange
        } else {
            Coat::White
        };
        let mut layers = vec![
            vec![(rim, oval([0.0, 0.0], 0.5, 1.0, 0.0, 28))],
            vec![(field, oval([0.0, 0.0], 0.425, 1.0, 0.0, 28))],
        ];
        layers.extend(self.layers(0.80));
        [
            tipped(
                drum(
                    0.486 * wide,
                    THICK,
                    24,
                    plus(at, ahead(turn, 0.45 * THICK)),
                    rim,
                ),
                quat_mul(turn, quat_x(-FRAC_PI_2)),
            ),
            painted(&layers, plus(at, ahead(turn, THICK)), turn, wide),
        ]
    }
}

/// Layers of sheets, each a hair before the last, in a square `wide` whose
/// middle is at `at`. What lies in one layer lies side by side.
pub(super) fn painted(layers: &[Vec<Sheet>], at: [f32; 3], turn: Fp4, wide: f32) -> Generator {
    /// How far one layer stands before the last.
    const STEP: f32 = 0.008;
    let mut rules = String::new();
    let mut all = Vec::new();
    let mut coats: Vec<Coat> = Vec::new();
    for (i, layer) in layers.iter().enumerate() {
        for (coat, outline) in layer {
            if !coats.contains(coat) {
                coats.push(*coat);
            }
            // One's right hand before the sign is toward -X.
            let corners: Vec<String> = outline
                .iter()
                .map(|[x, y]| format!("({},{})", number(0.5 - x), number(0.5 + y)))
                .collect();
            let name = format!("S{}", all.len());
            rules.push_str(&format!(
                "\n{name} --> Translate({}, {}, {}) Size({w}, {w}, 0.001) Mat(\"{coat:?}\") Polygon({}) I(\"Sheet\")",
                number(-wide / 2.0),
                number(-wide / 2.0),
                number(-STEP * (i + 1) as f32),
                corners.join(","),
                w = number(wide),
            ));
            all.push(format!("~1: {name}"));
        }
    }
    let kind = GeneratorKind::Shape {
        grammar_source: format!(
            "Lot --> Size(0.001, 0.001, 0.001) Split(Z) {{ {} }}{rules}",
            all.join(" | ")
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: 1,
        materials: coats
            .into_iter()
            .map(|coat| (format!("{coat:?}"), coat.into()))
            .collect::<HashMap<_, _>>(),
        round_meshes: Vec::new(),
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, at, turn)
}

/// A small star of four points.
fn star([x, y]: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    (0..8)
        .map(|i| {
            let a = TAU * i as f32 / 8.0;
            let r = if i % 2 == 0 { r } else { 0.36 * r };
            [x + r * a.sin(), y + r * a.cos()]
        })
        .collect()
}
