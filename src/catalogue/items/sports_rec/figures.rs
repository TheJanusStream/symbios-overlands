//! Figures of moving bodies (#972), the set's only writing: a head and three
//! or four round strokes of one thickness, each stroke one curve from a hand
//! or a shoulder down to a foot. They are the outpost painters' cousins, not
//! the signs of any games that were held: free curves, no grid of angles.
//!
//! A figure is drawn in a square one unit wide round its foot, x to the
//! right and y up as one stands before it. It can be cut from sheet for a
//! sign ([`Figure::drawn`]) or modelled in the round
//! ([`Figure::modelled`]).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{boss, limb, number, prim};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind};

use super::coats::Coat;

/// What a figure does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Figure {
    Runner,
    Jumper,
    Swimmer,
    Kicker,
    Rower,
    Dancer,
    Server,
}

/// One round stroke: its curve, its half width, and whether it is the body
/// or what the body plays with.
struct Stroke {
    along: &'static [[f32; 2]],
    half: f32,
    body: bool,
}

const fn body(along: &'static [[f32; 2]]) -> Stroke {
    Stroke {
        along,
        half: 0.056,
        body: true,
    }
}

const fn toy(along: &'static [[f32; 2]], half: f32) -> Stroke {
    Stroke {
        along,
        half,
        body: false,
    }
}

/// A disc: its middle and radius, and whether it is a head.
type Disc = ([f32; 3], bool);

impl Figure {
    /// Its strokes, the hindmost first, and its discs.
    fn parts(self) -> (Vec<Stroke>, Vec<Disc>) {
        match self {
            Figure::Runner => (
                vec![
                    body(&[
                        [0.11, 0.73],
                        [0.03, 0.57],
                        [-0.03, 0.42],
                        [-0.13, 0.28],
                        [-0.29, 0.24],
                        [-0.45, 0.31],
                    ]),
                    body(&[
                        [-0.02, 0.46],
                        [0.14, 0.46],
                        [0.25, 0.37],
                        [0.24, 0.20],
                        [0.25, 0.07],
                        [0.35, 0.05],
                    ]),
                    body(&[
                        [-0.29, 0.49],
                        [-0.25, 0.63],
                        [-0.10, 0.71],
                        [0.10, 0.70],
                        [0.24, 0.60],
                        [0.38, 0.66],
                        [0.43, 0.78],
                    ]),
                ],
                vec![([0.17, 0.89, 0.085], true)],
            ),
            Figure::Jumper => (
                vec![
                    body(&[
                        [0.34, 0.84],
                        [0.21, 0.73],
                        [0.06, 0.62],
                        [0.00, 0.48],
                        [-0.05, 0.36],
                        [-0.17, 0.27],
                        [-0.31, 0.20],
                        [-0.37, 0.06],
                    ]),
                    body(&[[0.00, 0.44], [0.13, 0.34], [0.18, 0.20], [0.12, 0.05]]),
                    body(&[[-0.32, 0.77], [-0.22, 0.65], [-0.06, 0.60], [0.06, 0.60]]),
                ],
                vec![([-0.01, 0.79, 0.085], true), ([0.38, 0.98, 0.095], false)],
            ),
            Figure::Swimmer => (
                vec![
                    body(&[
                        [0.47, 0.44],
                        [0.37, 0.60],
                        [0.21, 0.67],
                        [0.05, 0.57],
                        [-0.12, 0.46],
                        [-0.44, 0.38],
                    ]),
                    toy(
                        &[
                            [-0.50, 0.22],
                            [-0.34, 0.27],
                            [-0.17, 0.22],
                            [0.00, 0.17],
                            [0.17, 0.22],
                            [0.34, 0.27],
                            [0.50, 0.22],
                        ],
                        0.042,
                    ),
                    toy(
                        &[
                            [-0.50, 0.07],
                            [-0.34, 0.12],
                            [-0.17, 0.07],
                            [0.00, 0.02],
                            [0.17, 0.07],
                            [0.34, 0.12],
                            [0.50, 0.07],
                        ],
                        0.042,
                    ),
                ],
                vec![([0.24, 0.45, 0.085], true)],
            ),
            Figure::Kicker => (
                vec![
                    body(&[
                        [-0.10, 0.72],
                        [-0.07, 0.58],
                        [-0.05, 0.44],
                        [-0.10, 0.28],
                        [-0.18, 0.12],
                        [-0.15, 0.04],
                    ]),
                    body(&[[-0.05, 0.46], [0.10, 0.43], [0.24, 0.34], [0.39, 0.33]]),
                    body(&[
                        [-0.43, 0.61],
                        [-0.29, 0.71],
                        [-0.10, 0.70],
                        [0.08, 0.61],
                        [0.25, 0.68],
                    ]),
                ],
                vec![([-0.05, 0.89, 0.085], true), ([0.40, 0.13, 0.095], false)],
            ),
            Figure::Rower => (
                vec![
                    toy(
                        &[
                            [-0.50, 0.21],
                            [-0.27, 0.10],
                            [0.0, 0.07],
                            [0.27, 0.10],
                            [0.50, 0.21],
                        ],
                        0.046,
                    ),
                    body(&[
                        [0.14, 0.60],
                        [0.09, 0.42],
                        [0.02, 0.28],
                        [-0.09, 0.36],
                        [-0.20, 0.38],
                        [-0.29, 0.24],
                    ]),
                    toy(&[[-0.30, 0.62], [0.05, 0.36], [0.45, 0.02]], 0.022),
                    body(&[[0.13, 0.57], [0.00, 0.52], [-0.14, 0.54], [-0.24, 0.58]]),
                ],
                vec![([0.17, 0.77, 0.085], true)],
            ),
            Figure::Dancer => (
                vec![
                    toy(
                        &[
                            [0.30, 0.93],
                            [0.44, 0.84],
                            [0.40, 0.68],
                            [0.26, 0.58],
                            [0.26, 0.44],
                            [0.40, 0.36],
                            [0.46, 0.22],
                            [0.36, 0.10],
                            [0.24, 0.12],
                        ],
                        0.024,
                    ),
                    body(&[
                        [0.03, 0.71],
                        [0.00, 0.56],
                        [0.00, 0.42],
                        [0.04, 0.24],
                        [0.02, 0.05],
                    ]),
                    body(&[[0.00, 0.45], [-0.13, 0.42], [-0.28, 0.49], [-0.42, 0.62]]),
                    body(&[
                        [-0.27, 0.80],
                        [-0.16, 0.69],
                        [0.02, 0.67],
                        [0.18, 0.76],
                        [0.28, 0.91],
                    ]),
                ],
                vec![([-0.01, 0.87, 0.085], true)],
            ),
            Figure::Server => (
                vec![
                    body(&[
                        [-0.07, 0.65],
                        [-0.05, 0.50],
                        [-0.02, 0.38],
                        [0.05, 0.22],
                        [0.02, 0.05],
                    ]),
                    body(&[[-0.03, 0.42], [-0.15, 0.29], [-0.30, 0.22], [-0.43, 0.28]]),
                    body(&[
                        [-0.33, 0.50],
                        [-0.23, 0.62],
                        [-0.07, 0.63],
                        [0.12, 0.71],
                        [0.23, 0.85],
                    ]),
                ],
                vec![
                    ([-0.05, 0.81, 0.085], true),
                    ([0.31, 1.01, 0.115], false),
                    ([0.50, 0.80, 0.05], false),
                ],
            ),
        }
    }

    /// Cut from sheet and set on a face, `high` tall, its foot's middle at
    /// `at`, its front along -Z once turned. One stroke stands a hair before
    /// the next.
    pub(in crate::catalogue::items) fn drawn(
        self,
        at: [f32; 3],
        turn: Fp4,
        high: f32,
        coats: [Coat; 2],
    ) -> Generator {
        const STEP: f32 = 0.006;
        let (strokes, discs) = self.parts();
        // One as tall as a grown-up shows its corners.
        let fine = high > 1.9;
        let sides = if fine { 28 } else { 18 };
        let mut sheets: Vec<(bool, f32, Vec<[f32; 2]>)> = strokes
            .iter()
            .zip(1u8..)
            .map(|(s, layer)| {
                (
                    s.body,
                    STEP * f32::from(layer),
                    outlined(
                        &curve(s.along, if fine || s.along.len() > 6 { 15 } else { 9 }),
                        s.half,
                    ),
                )
            })
            .collect();
        for ([x, y, r], head) in discs {
            let rim = (0..sides).map(|i| {
                let a = TAU * i as f32 / sides as f32;
                [x + r * a.cos(), y + r * a.sin()]
            });
            // A disc lies clear of the strokes, so close to the face.
            sheets.push((head, 0.5 * STEP, rim.collect()));
        }
        // The whole square is a little wider than one unit, for hands reach.
        const ROOM: f32 = 1.2;
        let side = number(ROOM * high);
        let mut rules = String::new();
        let mut names = Vec::new();
        for (i, (is_body, out, outline)) in sheets.iter().enumerate() {
            let corners: Vec<String> = outline
                .iter()
                .map(|[x, y]| {
                    let (u, v) = (0.5 - x / ROOM, (y + 0.05) / ROOM);
                    format!("({},{})", number(u), number(v))
                })
                .collect();
            rules.push_str(&format!(
                "\nS{i} --> Translate(-{side}/2,{},{}) Size({side},{side},0.001) Mat(\"{}\") Polygon({}) I(\"Sheet\")",
                number(-0.05 * high),
                number(-out),
                if *is_body { "A" } else { "B" },
                corners.join(","),
            ));
            names.push(format!("~1: S{i}"));
        }
        let kind = GeneratorKind::Shape {
            grammar_source: format!(
                "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}{rules}",
                names.join(" | ")
            ),
            root_rule: "Lot".to_string(),
            footprint: Fp3([0.001, 0.0, 0.001]),
            seed: 1,
            materials: [("A", coats[0]), ("B", coats[1])]
                .map(|(slot, coat)| (slot.to_string(), coat.into()))
                .into(),
            round_meshes: Vec::new(),
            solid_meshes: vec!["None".to_string()],
        };
        prim(kind, at, turn)
    }

    /// In the round, `high` tall, its foot's middle at the origin and its
    /// front along -Z: round limbs with round ends.
    pub(in crate::catalogue::items) fn modelled(
        self,
        high: f32,
        coats: [Coat; 2],
    ) -> Vec<Generator> {
        let (strokes, discs) = self.parts();
        let coat = |is_body: bool| if is_body { coats[0] } else { coats[1] };
        let mut parts = Vec::new();
        for (i, s) in strokes.iter().enumerate() {
            // Limbs pass before and behind the body, not through it.
            let z = [0.0, 0.03, -0.045, -0.02][i.min(3)] * high;
            let run: Vec<[f32; 4]> = curve(s.along, 11)
                .iter()
                .map(|[x, y]| [-x * high, y * high, z, s.half * high])
                .collect();
            for end in [run[0], run[run.len() - 1]] {
                let [x, y, z, r] = end;
                let r = r + 0.004;
                parts.push(boss([r; 3], [8, 12], [x, y, z], coat(s.body)));
            }
            parts.push(limb(&run, [10, 2], coat(s.body)));
        }
        for ([x, y, r], head) in discs {
            let at = [-x * high, y * high, -0.01 * high];
            parts.push(boss([r * high; 3], [12, 18], at, coat(head)));
            // A head that would hang in the air has a thin neck to the body.
            let far = |p: &[f32; 2]| (p[0] - x).hypot(p[1] - y);
            let near = strokes
                .iter()
                .filter(|s| s.body)
                .flat_map(|s| curve(s.along, 11))
                .min_by(|a, b| far(a).total_cmp(&far(b)));
            if let Some(near) = near.filter(|near| head && far(near) > r + 0.050) {
                let [nx, ny] = near;
                let thick = (0.026 * high).max(0.01);
                let run = [
                    [at[0], at[1], at[2], thick],
                    [-nx * high, ny * high, 0.0, thick],
                ];
                parts.push(limb(&run, [8, 2], coat(true)));
            }
        }
        parts
    }
}

/// `count` points of the smooth curve through `points`.
pub(super) fn curve(points: &[[f32; 2]], count: usize) -> Vec<[f32; 2]> {
    let last = points.len() - 1;
    (0..count)
        .map(|k| {
            let at = last as f32 * k as f32 / (count - 1) as f32;
            let i = (at as usize).min(last - 1);
            let t = at - i as f32;
            let p = [
                points[i.saturating_sub(1)],
                points[i],
                points[i + 1],
                points[(i + 2).min(last)],
            ];
            [0, 1].map(|axis| {
                let [a, b, c, d] = p.map(|point| point[axis]);
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            })
        })
        .collect()
}

/// The outline of a stroke `half` wide to each side along `run`, its ends
/// round.
pub(super) fn outlined(run: &[[f32; 2]], half: f32) -> Vec<[f32; 2]> {
    const CAP: usize = 4;
    let last = run.len() - 1;
    let heading = |i: usize| {
        let [a, b] = [run[i.saturating_sub(1)], run[(i + 1).min(last)]];
        (b[1] - a[1]).atan2(b[0] - a[0])
    };
    let off = |i: usize, a: f32| [run[i][0] + half * a.cos(), run[i][1] + half * a.sin()];
    let mut out: Vec<[f32; 2]> = (0..=last).map(|i| off(i, heading(i) - FRAC_PI_2)).collect();
    out.extend((1..CAP).map(|k| off(last, heading(last) - FRAC_PI_2 + PI * k as f32 / CAP as f32)));
    out.extend((0..=last).rev().map(|i| off(i, heading(i) + FRAC_PI_2)));
    out.extend((1..CAP).map(|k| off(0, heading(0) + FRAC_PI_2 + PI * k as f32 / CAP as f32)));
    out
}
