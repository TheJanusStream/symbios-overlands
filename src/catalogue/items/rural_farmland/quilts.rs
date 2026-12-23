//! The farm's folk art (#972): barn quilts, hex stars, hearts and tulips,
//! and the beasts of the weather vanes.
//!
//! A quilt square is a board with patches on it, each a flat sheet of any
//! outline ([`cutout`]) that [`bind`]
//! packs away: a patch that comes back is written down once and turned. A
//! large quilt is worth walking up to; a small one is one star.
//!
//! An outline is drawn as the street sees it: X to the reader's right, Y up.
//! Everything faces the front (-Z), and none of it is solid.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::catalogue::items::util::{
    bind, carried, id_quat, number, plus, prim, quat_y, quat_z, slab, turning,
};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::carpentry::rod;
use super::coats::Coat;

/// A sheet cut to `outline`, whose origin lies at `at`. A sheet has two
/// sides and no thickness: set it a little before what it hangs on.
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
fn sized(outline: &[[f32; 2]], [wide, tall]: [f32; 2]) -> Vec<[f32; 2]> {
    outline
        .iter()
        .map(|&[x, y]| [(x - 0.5) * wide, y * tall])
        .collect()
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

/// Patches laid round the origin, `half` the unit their outlines are drawn
/// in.
struct Sewing {
    half: f32,
    parts: Vec<Generator>,
}

impl Sewing {
    /// One patch `up` layers over the ground cloth, turned by `turn`.
    fn patch(&mut self, outline: &[[f32; 2]], up: usize, turn: f32, coat: Coat) {
        let outline: Vec<[f32; 2]> = outline
            .iter()
            .map(|p| p.map(|side| side * self.half))
            .collect();
        let sheet = cutout(&outline, [0.0, 0.0, -0.006 - 0.004 * up as f32], coat);
        self.parts
            .extend(carried(vec![sheet], [0.0; 3], quat_z(turn), 1.0));
    }

    /// The same, `n` times round.
    fn ring(&mut self, outline: &[[f32; 2]], up: usize, n: usize, from: f32, coats: &[Coat]) {
        for i in 0..n {
            let turn = from + TAU * i as f32 / n as f32;
            self.patch(outline, up, turn, coats[i % coats.len()]);
        }
    }
}

/// What is sewn or painted on a square, one that every farm wife knows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Block {
    /// The great star of many small diamonds, its rings in all five colours.
    LoneStar,
    /// The star of eight diamonds.
    EightStar,
    /// The star with a square in its middle, and a pinwheel in that.
    Sawtooth,
    Pinwheel,
    /// Bars round a red hearth.
    LogCabin,
    /// Geese flying out along both diagonals.
    Geese,
}

/// How long a side of the star's diamonds is when it fills its square.
const DIAMOND: f32 = 0.585_786;

/// A diamond of the eight-pointed star, its corner at the origin.
fn diamond(side: f32) -> [[f32; 2]; 4] {
    let across = side / 2f32.sqrt();
    [
        [0.0, 0.0],
        [side, 0.0],
        [side + across, across],
        [across, across],
    ]
}

impl Block {
    /// The patches, `half` a side's half, in three colours: they lie on a
    /// ground whose face is at Z = 0.
    pub fn sewn(self, half: f32, [first, second, third]: [Coat; 3]) -> Vec<Generator> {
        let mut on = Sewing {
            half,
            parts: Vec::new(),
        };
        match self {
            Self::LoneStar => {
                const ROWS: usize = 3;
                let side = DIAMOND * 0.97 / ROWS as f32;
                let coats = [Coat::Gold, first, second, third, first];
                let one = diamond(side);
                for k in 0..8 {
                    let turn = FRAC_PI_4 * k as f32;
                    for i in 0..ROWS {
                        for j in 0..ROWS {
                            let along = side * j as f32 / 2f32.sqrt();
                            let by = [side * i as f32 + along, along];
                            let outline = one.map(|[x, y]| [x + by[0], y + by[1]]);
                            on.patch(&outline, 0, turn, coats[i + j]);
                        }
                    }
                }
            }
            Self::EightStar => {
                let [o, a, tip, b] = diamond(DIAMOND * 0.97);
                on.ring(&[o, a, b], 0, 8, 0.0, &[third]);
                on.ring(&[a, tip, b], 0, 8, 0.0, &[first, second]);
            }
            Self::Sawtooth => {
                let point = [[-0.5, 0.5], [0.0, 0.5], [-0.5, 1.0]];
                let other = [[0.0, 0.5], [0.5, 0.5], [0.5, 1.0]];
                on.ring(&point, 0, 4, 0.0, &[first]);
                on.ring(&other, 0, 4, 0.0, &[first]);
                on.ring(&[[0.0, 0.0], [0.5, 0.0], [0.5, 0.5]], 0, 4, 0.0, &[second]);
                on.ring(&[[0.0, 0.0], [0.5, 0.5], [0.0, 0.5]], 0, 4, 0.0, &[third]);
            }
            Self::Pinwheel => {
                on.ring(
                    &[[0.0, 0.0], [0.96, 0.0], [0.96, 0.96]],
                    0,
                    4,
                    0.0,
                    &[first],
                );
                on.ring(
                    &[[0.0, 0.0], [0.48, 0.48], [0.0, 0.96]],
                    0,
                    4,
                    0.0,
                    &[second],
                );
                on.ring(
                    &[[0.0, 0.96], [0.48, 0.48], [0.96, 0.96]],
                    0,
                    4,
                    0.0,
                    &[third],
                );
            }
            Self::LogCabin => {
                let hearth = [[-0.18, -0.18], [0.18, -0.18], [0.18, 0.18], [-0.18, 0.18]];
                on.patch(&hearth, 0, 0.0, Coat::Red);
                for ring in 0..3 {
                    let from = 0.20 + 0.26 * ring as f32;
                    let to = from + 0.24;
                    let log = [[-from, from], [to, from], [to, to], [-from, to]];
                    for k in 0..4 {
                        let coat = match (k < 2, ring) {
                            (true, 1) => Coat::Gold,
                            (true, _) => first,
                            (false, 1) => third,
                            (false, _) => second,
                        };
                        on.patch(&log, 0, FRAC_PI_2 * k as f32, coat);
                    }
                }
            }
            Self::Geese => {
                let heart = [[-0.17, -0.17], [0.17, -0.17], [0.17, 0.17], [-0.17, 0.17]];
                on.patch(&heart, 0, FRAC_PI_4, Coat::Gold);
                for flight in 0..3 {
                    let y = 0.26 + 0.24 * flight as f32;
                    let goose = [[-0.23, y], [0.23, y], [0.0, y + 0.22]];
                    let coat = [first, second, third][flight];
                    on.ring(&goose, 0, 4, 0.0, &[coat]);
                    let small = [[-0.15, 0.46 + y], [0.15, 0.46 + y], [0.0, 0.60 + y]];
                    if flight < 2 {
                        on.ring(&small, 0, 4, FRAC_PI_4, &[coat]);
                    }
                }
            }
        }
        on.parts
    }

    /// The square painted on its own framed board, its middle at `at`, its
    /// back 2 cm in the wall: `half` is the board's half side, and the board's
    /// frame and ground have a paint each.
    pub fn board(
        self,
        half: f32,
        at: [f32; 3],
        [frame, ground]: [Coat; 2],
        coats: [Coat; 3],
    ) -> Vec<Generator> {
        let whole = 2.0 * half;
        let mut parts = vec![
            slab([whole, whole, 0.07], [0.0, 0.0, 0.035], frame),
            slab(
                [whole * 0.87, whole * 0.87, 0.07],
                [0.0, 0.0, 0.028],
                ground,
            ),
        ];
        parts.extend(carried(
            self.sewn(half * 0.84, coats),
            [0.0, 0.0, -0.007],
            id_quat(),
            1.0,
        ));
        carried(bind(parts), plus(at, [0.0, 0.0, -0.05]), id_quat(), 1.0)
    }
}

/// What is painted on a round sign.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hex {
    /// Six petals, as a pair of compasses draws them.
    Rosette,
    /// The compass of sixteen points.
    Compass,
}

impl Hex {
    /// A round sign on a wall, its middle at `at`: a rim, a ground, the
    /// figure in three paints.
    pub fn sign(
        self,
        radius: f32,
        at: [f32; 3],
        [rim, ground]: [Coat; 2],
        [first, second, third]: [Coat; 3],
    ) -> Vec<Generator> {
        let mut sewing = Sewing {
            half: radius * 0.90,
            parts: Vec::new(),
        };
        match self {
            Self::Rosette => {
                let petal = lens(0.90, 0.215);
                // Neighbours lap at the eye, so they lie on two layers.
                sewing.ring(&petal, 0, 3, FRAC_PI_2, &[first]);
                sewing.ring(&petal, 1, 3, FRAC_PI_2 + PI / 3.0, &[first]);
                let small = lens(0.62, 0.10);
                sewing.ring(&small, 2, 6, FRAC_PI_2 + PI / 6.0, &[second]);
                let bead = arc([0.0, 0.085], [0.0, TAU], 8);
                let beads: Vec<[f32; 2]> = bead[..8].iter().map(|[x, y]| [x + 0.80, *y]).collect();
                sewing.ring(&beads, 0, 6, FRAC_PI_2, &[third]);
                let eye = arc([0.0, 0.17], [0.0, TAU], 12);
                sewing.patch(&eye[..12], 3, 0.0, third);
            }
            Self::Compass => {
                for (n, long, waist, from, up, coats) in [
                    (8, 0.66, 0.34, PI / 8.0, 0, [third, third]),
                    (4, 0.82, 0.24, FRAC_PI_4, 1, [second, third]),
                    (4, 1.0, 0.24, 0.0, 2, [first, second]),
                ] {
                    // Each half ends where its neighbour's begins.
                    let [hx, hy] = [(PI / n as f32).sin(), (PI / n as f32).cos()];
                    let hip = [waist * hx, waist * hy];
                    sewing.ring(&[[0.0, 0.0], hip, [0.0, long]], up, n, from, &[coats[0]]);
                    sewing.ring(
                        &[[0.0, 0.0], [0.0, long], [-hip[0], hip[1]]],
                        up,
                        n,
                        from,
                        &[coats[1]],
                    );
                }
                let eye = arc([0.0, 0.10], [0.0, TAU], 10);
                sewing.patch(&eye[..10], 3, 0.0, Coat::Gold);
            }
        }
        let mut parts = vec![
            rod([0.0, 0.0, 0.03], [0.0, 0.0, -0.035], [radius; 2], rim),
            rod(
                [0.0, 0.0, 0.02],
                [0.0, 0.0, -0.045],
                [radius * 0.91; 2],
                ground,
            ),
        ];
        let sewn = carried(sewing.parts, [0.0, 0.0, -0.045], id_quat(), 1.0);
        parts.extend(sewn);
        carried(bind(parts), at, id_quat(), 1.0)
    }
}

/// A petal pointed at both ends, from the origin up to `long`, `half` as
/// wide as that at its middle.
fn lens(long: f32, half: f32) -> Vec<[f32; 2]> {
    const STEPS: usize = 5;
    let side = |i: usize, e: f32| {
        let t = i as f32 / STEPS as f32;
        [e * half * (PI * t).sin(), long * t]
    };
    (0..=STEPS)
        .map(|i| side(i, 1.0))
        .chain((1..STEPS).rev().map(|i| side(i, -1.0)))
        .collect()
}

/// A small figure cut from a board, in shares of its own box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Figure {
    Heart,
    Tulip,
    /// The beasts of the vanes, that look to the reader's right.
    Cock,
    Horse,
    Whale,
}

const HEART: &[[f32; 2]] = &[
    [0.5, 0.0],
    [0.80, 0.33],
    [0.97, 0.60],
    [0.97, 0.82],
    [0.84, 0.97],
    [0.67, 0.98],
    [0.5, 0.80],
    [0.33, 0.98],
    [0.16, 0.97],
    [0.03, 0.82],
    [0.03, 0.60],
    [0.20, 0.33],
];
const TULIP: &[[f32; 2]] = &[
    [0.46, 0.0],
    [0.54, 0.0],
    [0.55, 0.14],
    [0.78, 0.20],
    [0.96, 0.40],
    [0.72, 0.34],
    [0.56, 0.28],
    [0.56, 0.42],
    [0.76, 0.50],
    [0.86, 0.68],
    [0.86, 1.0],
    [0.66, 0.80],
    [0.5, 1.0],
    [0.34, 0.80],
    [0.14, 1.0],
    [0.14, 0.68],
    [0.24, 0.50],
    [0.44, 0.42],
    [0.44, 0.28],
    [0.28, 0.34],
    [0.04, 0.40],
    [0.22, 0.20],
    [0.45, 0.14],
];
const COCK: &[[f32; 2]] = &[
    [0.52, 0.0],
    [0.60, 0.0],
    [0.60, 0.13],
    [0.72, 0.20],
    [0.83, 0.34],
    [0.86, 0.50],
    [0.82, 0.63],
    [0.88, 0.60],
    [0.90, 0.72],
    [1.0, 0.77],
    [0.89, 0.83],
    [0.88, 0.94],
    [0.82, 0.90],
    [0.77, 1.0],
    [0.73, 0.91],
    [0.66, 0.94],
    [0.67, 0.84],
    [0.60, 0.68],
    [0.46, 0.58],
    [0.38, 0.70],
    [0.36, 0.84],
    [0.26, 0.96],
    [0.12, 0.96],
    [0.02, 0.84],
    [0.0, 0.64],
    [0.07, 0.74],
    [0.09, 0.56],
    [0.16, 0.64],
    [0.18, 0.44],
    [0.28, 0.24],
    [0.42, 0.14],
    [0.52, 0.13],
];
const HORSE: &[[f32; 2]] = &[
    [0.62, 0.02],
    [0.68, 0.02],
    [0.70, 0.25],
    [0.82, 0.24],
    [0.87, 0.09],
    [0.93, 0.11],
    [0.90, 0.30],
    [0.77, 0.38],
    [0.79, 0.52],
    [0.84, 0.64],
    [0.94, 0.58],
    [1.0, 0.64],
    [0.91, 0.82],
    [0.83, 0.90],
    [0.81, 1.0],
    [0.72, 0.90],
    [0.60, 0.68],
    [0.46, 0.62],
    [0.24, 0.66],
    [0.10, 0.62],
    [0.0, 0.46],
    [0.02, 0.24],
    [0.11, 0.44],
    [0.18, 0.44],
    [0.17, 0.30],
    [0.06, 0.10],
    [0.12, 0.05],
    [0.27, 0.23],
    [0.35, 0.18],
    [0.41, 0.02],
    [0.47, 0.02],
    [0.44, 0.28],
    [0.60, 0.29],
];
const WHALE: &[[f32; 2]] = &[
    [0.98, 0.36],
    [0.92, 0.58],
    [0.76, 0.70],
    [0.54, 0.68],
    [0.34, 0.54],
    [0.20, 0.52],
    [0.16, 0.66],
    [0.20, 0.88],
    [0.10, 0.80],
    [0.0, 0.88],
    [0.02, 0.70],
    [0.09, 0.56],
    [0.10, 0.40],
    [0.24, 0.24],
    [0.46, 0.14],
    [0.72, 0.10],
    [0.92, 0.16],
    [0.97, 0.26],
    [0.80, 0.30],
];

impl Figure {
    /// The figure, `size` wide and tall, its foot's middle at `at`.
    pub fn cut(self, size: [f32; 2], at: [f32; 3], coat: Coat) -> Generator {
        let outline = match self {
            Self::Heart => HEART,
            Self::Tulip => TULIP,
            Self::Cock => COCK,
            Self::Horse => HORSE,
            Self::Whale => WHALE,
        };
        cutout(&sized(outline, size), at, coat)
    }

    /// The figure on a weather vane that stands `tall` over `foot`: a post
    /// and four arms that stand still, and the beast on its arrow, `wide`,
    /// that turns into the wind.
    pub fn vane(self, foot: [f32; 3], tall: f32, wide: f32) -> Vec<Generator> {
        let on = |x: f32, y: f32, z: f32| plus(foot, [x, y, z]);
        let coat = Coat::Copper;
        let arm = wide * 0.30;
        let mut parts = vec![
            rod(
                on(0.0, 0.0, 0.0),
                on(0.0, tall, 0.0),
                [0.030, 0.020],
                Coat::Iron,
            ),
            rod(
                on(0.0, tall * 0.62, 0.0),
                on(0.0, tall * 0.62 + 0.10, 0.0),
                [0.075, 0.045],
                coat,
            ),
        ];
        for k in 0..4 {
            let turn = quat_y(FRAC_PI_2 * k as f32);
            let one = vec![
                rod([0.0; 3], [0.0, 0.0, -arm], [0.013; 2], Coat::Iron),
                rod(
                    [0.0, 0.0, -arm + 0.02],
                    [0.0, 0.0, -arm - 0.06],
                    [0.035, 0.012],
                    coat,
                ),
            ];
            parts.extend(carried(one, on(0.0, tall * 0.45, 0.0), turn, 1.0));
        }
        let high = match self {
            Self::Whale => wide * 0.42,
            Self::Horse => wide * 0.74,
            _ => wide * 0.84,
        };
        // The arrow under its feet: its point to the wind, a feather behind.
        let y = foot[1] + tall;
        let [x, z] = [foot[0], foot[2]];
        let half = wide * 0.62;
        let point = [[0.0, 0.09], [0.20, 0.0], [0.0, -0.09]].map(|p| p.map(|s| s * wide));
        let feather = [
            [0.0, 0.0],
            [-0.07, 0.08],
            [-0.24, 0.08],
            [-0.17, 0.0],
            [-0.24, -0.08],
            [-0.07, -0.08],
        ]
        .map(|p| p.map(|s| s * wide));
        let mut beast = vec![
            rod([x - half, y, z], [x + half, y, z], [0.015; 2], coat),
            cutout(&point, [x - half + 0.02, y, z], coat),
            cutout(&feather, [x + half - 0.06 * wide, y, z], coat),
        ];
        // The whale's belly is not the outline's lowest line: it swims on the
        // arrow all the same.
        let foot_of = if self == Self::Whale {
            -0.09 * high
        } else {
            0.004
        };
        beast.push(self.cut([wide, high], [x, y + foot_of, z], coat));
        if self == Self::Whale {
            let spout = [
                [0.0, 0.0],
                [0.03, 0.10],
                [0.10, 0.17],
                [0.17, 0.12],
                [0.16, 0.20],
                [0.08, 0.23],
                [0.01, 0.18],
                [-0.06, 0.23],
                [-0.14, 0.20],
                [-0.15, 0.12],
                [-0.08, 0.17],
                [-0.02, 0.10],
            ]
            .map(|p| p.map(|s| s * wide));
            beast.push(cutout(&spout, [x - 0.24 * wide, y + high * 0.58, z], coat));
        }
        parts.push(turning(
            slab([0.05; 3], [x, y, z], coat),
            [0.0, 1.0, 0.0],
            crate::catalogue::items::util::vane([1.0, 0.0, 0.0]),
            crate::catalogue::items::util::bind(beast),
        ));
        parts
    }
}
