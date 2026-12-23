//! The town's signs (#972). Hardly anyone here reads, so a house says its
//! trade with a gilt picture: a boot, a mortar, a golden bull, a steaming
//! cup. A picture is cut from a board, a flat sheet of any outline that
//! [`bind`](crate::catalogue::items::util::bind) packs away; the sunburst
//! over a crown is made of the same sheets.
//!
//! An outline is drawn as the street sees it: X to the reader's right, Y up.
//! Everything faces the front (-Z), and none of it is solid.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{cushion, id_quat, limb, number, prim, slab};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::coats::Coat;
use super::joinery::{rod, rods};

/// A sheet cut to `outline`, whose origin lies at `at`. A sheet has two
/// sides and no thickness: set it 2 cm before what it hangs on.
pub(super) fn cutout(outline: &[[f32; 2]], at: [f32; 3], coat: Coat) -> Generator {
    let span = |axis: usize| {
        let of = outline.iter().map(|p| p[axis]);
        of.fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(v), hi.max(v)])
    };
    let [[left, right], [low, high]] = [span(0), span(1)];
    let size = [right - left, high - low];
    // The street sees +X on its left.
    let points: Vec<String> = outline
        .iter()
        .rev()
        .map(|&[x, y]| {
            let share = [(right - x) / size[0], (y - low) / size[1]];
            format!("({},{})", number(share[0]), number(share[1]))
        })
        .collect();
    let [wide, tall] = size.map(number);
    let kind = GeneratorKind::Shape {
        grammar_source: format!(
            "Lot --> Size({wide},{tall},0) Mat(\"A\") Polygon({}) I(\"Leaf\")",
            points.join(",")
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([size[0].max(0.1), 0.0, 0.1]),
        seed: 1,
        materials: HashMap::from([("A".to_string(), coat.into())]),
        round_meshes: Vec::new(),
        // A mesh nobody draws: nothing here stands in anyone's way.
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, [at[0] - right, at[1] + low, at[2]], id_quat())
}

/// `outline`, given in shares of its box, as large as `size`, its foot's
/// middle at the origin.
pub(super) fn sized(outline: &[[f32; 2]], [wide, tall]: [f32; 2]) -> Vec<[f32; 2]> {
    outline
        .iter()
        .map(|&[x, y]| [(x - 0.5) * wide, y * tall])
        .collect()
}

/// Half an outline and its mirror image: `half` runs from the middle at the
/// top round to the middle at the foot, X from 0.
pub(super) fn mirrored(half: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let other = half.iter().rev().filter(|p| p[0] > 0.001);
    let other = other.map(|&[x, y]| [-x, y]);
    half.iter().copied().chain(other).collect()
}

/// Part of a ring round the origin, from `inner` to `outer`, from turn
/// `from` to turn `to` in `steps`; with `inner` 0 it is a slice.
pub(super) fn arc([inner, outer]: [f32; 2], [from, to]: [f32; 2], steps: usize) -> Vec<[f32; 2]> {
    let on = |radius: f32, i: usize| {
        let turn = from + (to - from) * i as f32 / steps as f32;
        [radius * turn.cos(), radius * turn.sin()]
    };
    let mut out: Vec<[f32; 2]> = (0..=steps).map(|i| on(outer, i)).collect();
    if inner > 0.0 {
        out.extend((0..=steps).rev().map(|i| on(inner, i)));
    } else if (to - from).abs() < TAU - 0.01 {
        out.push([0.0, 0.0]);
    }
    out
}

/// A star of five points round the origin.
pub(super) fn star(radius: f32) -> Vec<[f32; 2]> {
    (0..10)
        .map(|i| {
            let out = if i % 2 == 0 { radius } else { radius * 0.42 };
            let turn = PI / 2.0 + PI * i as f32 / 5.0;
            [out * turn.cos(), out * turn.sin()]
        })
        .collect()
}

/// What a sign shows, its foot at the origin, in shares of its own box.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Picture {
    Boot,
    Bull,
    Cup,
    Horseshoe,
    Hat,
}

impl Picture {
    fn outline(self) -> Vec<[f32; 2]> {
        match self {
            Self::Boot => vec![
                [0.12, 1.0],
                [0.30, 0.94],
                [0.44, 0.94],
                [0.62, 1.0],
                [0.60, 0.70],
                [0.58, 0.45],
                [0.68, 0.35],
                [0.87, 0.28],
                [0.99, 0.18],
                [1.0, 0.09],
                [0.97, 0.05],
                [0.62, 0.05],
                [0.48, 0.13],
                [0.36, 0.13],
                [0.34, 0.0],
                [0.12, 0.0],
                [0.09, 0.18],
                [0.08, 0.34],
                [0.16, 0.56],
                [0.16, 0.80],
            ],
            Self::Bull => mirrored(&[
                [0.0, 0.67],
                [0.12, 0.69],
                [0.24, 0.72],
                [0.36, 0.78],
                [0.42, 0.88],
                [0.42, 1.0],
                [0.49, 0.88],
                [0.49, 0.74],
                [0.41, 0.61],
                [0.26, 0.55],
                [0.37, 0.50],
                [0.34, 0.42],
                [0.20, 0.45],
                [0.16, 0.26],
                [0.14, 0.10],
                [0.08, 0.01],
                [0.0, 0.0],
            ])
            .into_iter()
            .map(|[x, y]| [x + 0.5, y])
            .collect(),
            Self::Cup => vec![
                [0.06, 0.58],
                [0.72, 0.58],
                [0.72, 0.52],
                [0.90, 0.52],
                [0.98, 0.42],
                [0.95, 0.26],
                [0.82, 0.18],
                [0.64, 0.17],
                [0.56, 0.08],
                [0.78, 0.05],
                [0.78, 0.0],
                [0.0, 0.0],
                [0.0, 0.05],
                [0.22, 0.08],
                [0.12, 0.20],
            ],
            Self::Horseshoe => arc([0.31, 0.50], [-1.05, PI + 1.05], 14)
                .into_iter()
                .map(|[x, y]| [x + 0.5, y + 0.5])
                .collect(),
            Self::Hat => vec![
                [0.0, 0.30],
                [0.10, 0.12],
                [0.32, 0.0],
                [0.68, 0.0],
                [0.90, 0.12],
                [1.0, 0.30],
                [0.88, 0.24],
                [0.75, 0.24],
                [0.72, 0.70],
                [0.64, 0.98],
                [0.50, 0.84],
                [0.36, 0.98],
                [0.28, 0.70],
                [0.25, 0.24],
                [0.12, 0.24],
            ],
        }
    }

    /// The picture, `size` wide and tall, its foot's middle at `at`.
    pub fn of(self, size: [f32; 2], at: [f32; 3], coat: Coat) -> Vec<Generator> {
        let mut parts = vec![cutout(&sized(&self.outline(), size), at, coat)];
        let on = |x: f32, y: f32| [at[0] - (x - 0.5) * size[0], at[1] + y * size[1], at[2]];
        match self {
            // Two threads of steam.
            Self::Cup => {
                for x in [0.26, 0.48] {
                    let curl = [
                        [x, 0.66],
                        [x + 0.05, 0.76],
                        [x - 0.02, 0.86],
                        [x + 0.05, 1.0],
                        [x + 0.10, 0.97],
                        [x + 0.05, 0.87],
                        [x + 0.12, 0.76],
                        [x + 0.06, 0.65],
                    ];
                    parts.push(cutout(&sized(&curl, size), at, coat));
                }
            }
            // Its nails.
            Self::Horseshoe => {
                for i in 0..6 {
                    let turn = -0.6 + (PI + 1.2) * i as f32 / 5.0;
                    let [x, y, z] = on(0.5 + 0.405 * turn.cos(), 0.5 + 0.405 * turn.sin());
                    let half = 0.018 * size[0];
                    parts.push(rod(
                        [x, y, z + 0.005],
                        [x, y, z - 0.012],
                        [half; 2],
                        Coat::Dark,
                    ));
                }
            }
            // Its band.
            Self::Hat => {
                let band = [[0.252, 0.26], [0.748, 0.26], [0.735, 0.40], [0.265, 0.40]];
                let [x, y, z] = at;
                parts.push(cutout(
                    &sized(&band, size),
                    [x, y, z - 0.008],
                    Coat::Oxblood,
                ));
            }
            _ => {}
        }
        parts
    }
}

/// The half sun over a crown: `rays` beams by turns in two paints round a
/// gilt disc, `radius` high over `at`, on a board of its own.
pub(super) fn sunburst(
    radius: f32,
    rays: usize,
    at: [f32; 3],
    [first, second]: [Coat; 2],
) -> Vec<Generator> {
    let [x, y, z] = at;
    let mut parts = Vec::new();
    let step = PI / rays as f32;
    for i in 0..rays {
        let from = step * i as f32;
        let coat = if i % 2 == 0 { first } else { second };
        // By turns a long beam and a short one, the short ones behind.
        let long = if i % 2 == 0 { radius } else { radius * 0.90 };
        let back = if i % 2 == 0 { 0.012 } else { 0.0 };
        let middle = from + step / 2.0;
        let beam = [
            [0.20 * radius * from.cos(), 0.20 * radius * from.sin()],
            [0.93 * long * from.cos(), 0.93 * long * from.sin()],
            [long * middle.cos(), long * middle.sin()],
            [
                0.93 * long * (from + step).cos(),
                0.93 * long * (from + step).sin(),
            ],
            [
                0.20 * radius * (from + step).cos(),
                0.20 * radius * (from + step).sin(),
            ],
        ];
        parts.push(cutout(&beam, [x, y, z - back], coat));
    }
    let sun = arc([0.0, 0.26 * radius], [0.0, PI], 12);
    parts.push(cutout(&sun, [x, y, z - 0.03], Coat::Gilt));
    parts
}

/// A golden bull's head, `wide` from horn to horn, that looks to the front:
/// the middle of its brow at `at`.
pub(super) fn golden_bull(at: [f32; 3], wide: f32) -> Vec<Generator> {
    let u = wide;
    let on = |x: f32, y: f32, z: f32| [at[0] + x * u, at[1] + y * u, at[2] + z * u];
    let gilt = Coat::Gilt;
    let mut parts = vec![
        // The skull, its long face, its muzzle.
        cushion(
            [0.150 * u, 0.150 * u, 0.130 * u],
            [0.8; 2],
            [10, 16],
            on(0.0, 0.0, -0.05),
            gilt,
        ),
        limb(
            &[
                [at[0], at[1] + 0.02 * u, at[2] - 0.09 * u, 0.125 * u],
                [at[0], at[1] - 0.17 * u, at[2] - 0.15 * u, 0.095 * u],
                [at[0], at[1] - 0.32 * u, at[2] - 0.19 * u, 0.082 * u],
            ],
            [14, 4],
            gilt,
        ),
        cushion(
            [0.100 * u, 0.062 * u, 0.070 * u],
            [0.9; 2],
            [8, 14],
            on(0.0, -0.355, -0.215),
            gilt,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [
                    at[0] + e * 0.10 * u,
                    at[1] + 0.08 * u,
                    at[2] - 0.04 * u,
                    0.052 * u,
                ],
                [
                    at[0] + e * 0.30 * u,
                    at[1] + 0.09 * u,
                    at[2] - 0.05 * u,
                    0.044 * u,
                ],
                [
                    at[0] + e * 0.45 * u,
                    at[1] + 0.17 * u,
                    at[2] - 0.11 * u,
                    0.028 * u,
                ],
                [
                    at[0] + e * 0.50 * u,
                    at[1] + 0.31 * u,
                    at[2] - 0.16 * u,
                    0.010 * u,
                ],
            ],
            [10, 4],
            Coat::Bone,
        ));
        // An ear under each horn, an eye, a nostril.
        parts.extend(rods(
            &[
                [
                    at[0] + e * 0.12 * u,
                    at[1] + 0.02 * u,
                    at[2] - 0.04 * u,
                    0.030 * u,
                ],
                [
                    at[0] + e * 0.22 * u,
                    at[1] - 0.01 * u,
                    at[2] - 0.05 * u,
                    0.042 * u,
                ],
                [
                    at[0] + e * 0.30 * u,
                    at[1] - 0.05 * u,
                    at[2] - 0.06 * u,
                    0.010 * u,
                ],
            ],
            gilt,
        ));
        parts.push(rod(
            on(e * 0.088, -0.045, -0.150),
            on(e * 0.105, -0.045, -0.185),
            [0.026 * u, 0.018 * u],
            Coat::Dark,
        ));
        parts.push(rod(
            on(e * 0.042, -0.350, -0.24),
            on(e * 0.045, -0.350, -0.29),
            [0.020 * u, 0.016 * u],
            Coat::Dark,
        ));
    }
    parts
}

/// A gilt boot `tall` that stands on `at`, its toe to the reader's right: a
/// shaft with a pale band and two pulls, an instep, a sole and a heel, a
/// spur behind.
pub(super) fn golden_boot(at: [f32; 3], tall: f32) -> Vec<Generator> {
    let u = tall;
    let on = |x: f32, y: f32, z: f32| [at[0] + x * u, at[1] + y * u, at[2] + z * u];
    let run = |stations: &[[f32; 3]]| -> Vec<[f32; 4]> {
        let place = |&[x, y, r]: &[f32; 3]| [at[0] + x * u, at[1] + y * u, at[2], r * u];
        stations.iter().map(place).collect()
    };
    let gilt = Coat::Gilt;
    let mut parts = vec![
        limb(
            &run(&[
                [0.055, 1.000, 0.178],
                [0.050, 0.860, 0.160],
                [0.060, 0.600, 0.150],
                [0.075, 0.380, 0.128],
                [0.070, 0.230, 0.142],
                [0.060, 0.110, 0.130],
            ]),
            [18, 4],
            gilt,
        ),
        limb(
            &run(&[
                [0.080, 0.190, 0.135],
                [-0.080, 0.175, 0.128],
                [-0.220, 0.130, 0.112],
                [-0.360, 0.105, 0.092],
                [-0.470, 0.095, 0.050],
            ]),
            [16, 4],
            gilt,
        ),
        slab(
            [0.66 * u, 0.035 * u, 0.225 * u],
            on(-0.150, 0.045, 0.0),
            Coat::Saddle,
        ),
        slab(
            [0.17 * u, 0.071 * u, 0.215 * u],
            on(0.115, 0.0235, 0.0),
            Coat::Leather,
        ),
        rod(
            on(0.053, 0.955, 0.0),
            on(0.055, 1.012, 0.0),
            [0.182 * u, 0.190 * u],
            Coat::Oxblood,
        ),
        rod(
            on(0.051, 0.90, 0.0),
            on(0.052, 0.93, 0.0),
            [0.172 * u, 0.176 * u],
            Coat::Cream,
        ),
        // The spur's strap and its wheel.
        rod(
            on(0.067, 0.250, 0.0),
            on(0.069, 0.285, 0.0),
            [0.148 * u; 2],
            Coat::Oxblood,
        ),
        rod(
            on(0.200, 0.262, 0.0),
            on(0.300, 0.250, 0.0),
            [0.020 * u, 0.014 * u],
            Coat::Brass,
        ),
        rod(
            on(0.315, 0.250, -0.008),
            on(0.315, 0.250, 0.008),
            [0.050 * u; 2],
            Coat::Brass,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.055 * u, 0.13 * u, 0.018 * u],
            on(0.055, 1.02, e * 0.185),
            Coat::Oxblood,
        ));
    }
    // A star on the shaft's side, which is its front here.
    parts.push(cutout(
        &star(0.085 * u),
        on(0.055, 0.700, -0.166),
        Coat::Oxblood,
    ));
    parts
}
