//! What is painted on the Zeppelin: along either shoulder of her hull a
//! frieze in her world's own ornament, a roundel with its figure in the
//! middle of it, and that figure again on her fins; and the seams of her
//! cloth over the frame.
//!
//! She is the airship every theme can draw, so her frieze goes by the mood
//! and not by the theme: twelve of them, each its own drawing and its own
//! two paints ([`pair`]). It stands over the cheat line and well up her
//! shoulder, where both the one beside her and the one behind and over her
//! at play distance see it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::WearTier;
use crate::seeded_defaults::avatar::mood::Mood;

use super::super::super::craftwork::{Coat, Work, along, device};
use super::super::HullPlan;
use super::super::canvas::{Brush, Canvas, ngon};
use super::tail;

const fn paint(rgb: [f32; 3]) -> Coat {
    Coat::new(rgb, 0.60)
}

const INK: Coat = paint([0.030, 0.030, 0.045]);
const CREAM: Coat = paint([0.86, 0.77, 0.58]);

/// A strong colour and a light one of each mood's own.
pub(super) fn pair(mood: Mood) -> [Coat; 2] {
    let [strong, light] = match mood {
        Mood::Neon => [[0.30, 0.05, 0.42], [0.03, 0.60, 0.62]],
        Mood::Steam => [[0.36, 0.060, 0.030], [0.74, 0.47, 0.14]],
        Mood::Martial => [[0.50, 0.030, 0.030], [0.84, 0.54, 0.08]],
        Mood::Regal => [[0.25, 0.030, 0.16], [0.84, 0.56, 0.14]],
        Mood::Grubby => [[0.40, 0.13, 0.035], [0.80, 0.58, 0.12]],
        Mood::Historic => [[0.55, 0.17, 0.055], [0.86, 0.72, 0.46]],
        Mood::Coastal => [[0.020, 0.28, 0.34], [0.90, 0.36, 0.20]],
        Mood::NorseFey => [[0.030, 0.20, 0.13], [0.88, 0.52, 0.10]],
        Mood::Working => [[0.050, 0.055, 0.060], [0.90, 0.44, 0.02]],
        Mood::Sepulchral => [[0.050, 0.030, 0.070], [0.74, 0.68, 0.54]],
        Mood::Buccaneer => [[0.030, 0.030, 0.045], [0.62, 0.035, 0.040]],
        Mood::Agrarian => [[0.070, 0.24, 0.050], [0.88, 0.57, 0.12]],
    };
    [paint(strong), paint(light)]
}

/// The layers of the painting, lowest first.
const LOW: usize = 0;
const MID: usize = 1;
const TOP: usize = 2;

/// Where the painting's middle is: its share of the skin's length, and how
/// far over her widest line (degrees).
const MIDDLE: f32 = 0.42;
const SHOULDER: f32 = 30.0;
/// The roundel's radius (m, prototype frame).
const ROUNDEL: f32 = 0.150;
/// The units of the frieze to either end of the roundel: how far off its
/// middle each stands (m, prototype frame) and how large it is drawn. It
/// runs out toward her ends, in two sizes and no more: each is a drawing.
const UNITS: [(f32, f32); 4] = [(0.280, 1.20), (0.505, 1.20), (0.710, 1.0), (0.892, 1.0)];

/// Both shoulders' painting on a hull of the coat `hull`.
pub(super) fn painted(canvas: &Canvas, mood: Mood, hull: Coat) -> Work {
    let mut w = Work::new();
    let mid = MIDDLE * canvas.length();
    let [strong, light] = pair(mood);
    // What would drown on her cloth is painted in the other one.
    let bold = strong.clear_of(hull, light);
    let gay = light.clear_of(hull, CREAM.clear_of(hull, strong));
    // What lies on the strong one, and never on her cloth.
    let inlay = light.clear_of(bold, CREAM.clear_of(bold, INK));
    let k = canvas.k();
    let table = Canvas::table(k);
    let b = Brush::at_table(&table);
    // Her roundel is a carved boss, let into her shoulder: a disc as thick
    // as her round falls away under its edge.
    let mut boss = Work::new();
    b.figure(mood, strong, ROUNDEL * 0.66, [0.0; 2], LOW);
    table.hang(&mut boss);
    let deep = 0.034 * k;
    for (coat, r, high) in [(bold, ROUNDEL, 0.0), (light, ROUNDEL * 0.86, 0.004)] {
        boss.drum(
            coat,
            [r * k, deep],
            [0.0, 0.0, high * k - deep / 2.0],
            along(Vec3::Z),
            0.0,
        );
    }
    let places = [1.0f32, -1.0].map(|side| {
        let (s, c) = SHOULDER.to_radians().sin_cos();
        let turn = canvas.facing(mid, Vec3::new(side * c, s, 0.0));
        canvas.patch([turn, mid], Vec3::Y)
    });
    canvas.stamp(&mut w, &boss, [0.0; 2], &places);
    // What points the way out is turned round on the other side.
    let points = matches!(mood, Mood::Agrarian | Mood::Working | Mood::Neon);
    // The plates differ by turns; every other unit is one drawing a size.
    let turns = if mood == Mood::Grubby { 2 } else { 1 };
    for first in [0usize, 2] {
        let size = UNITS[first].1;
        for odd in 0..turns {
            Unit { b: &b, size }.draw(mood, [bold, gay, inlay], odd);
            let mut unit = Work::new();
            table.hang(&mut unit);
            let mut places = Vec::new();
            for (i, (off, _)) in UNITS[first..first + 2]
                .iter()
                .enumerate()
                .skip(odd)
                .step_by(turns)
            {
                for (side, way) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    let run = mid + way * off * k;
                    let (s, c) = SHOULDER.to_radians().sin_cos();
                    let turn = canvas.facing(run, Vec3::new(side * c, s, 0.0));
                    let place = canvas.patch([turn, run], Vec3::Y);
                    // A stranger's right is astern on her starboard side.
                    let turned = if points {
                        way * side < 0.0
                    } else {
                        // Half a cog hangs and stands by turns.
                        mood == Mood::Steam && i == 1
                    };
                    places.push(if turned { place.upended() } else { place });
                }
            }
            canvas.stamp(&mut w, &unit, [0.085 * size * k, 0.060 * size * k], &places);
        }
    }
    w
}

/// One unit of the frieze as it lies on the painter's table: its right is
/// the way out from the roundel.
struct Unit<'a> {
    b: &'a Brush<'a>,
    size: f32,
}

impl Unit<'_> {
    fn p(&self, u: f32, v: f32) -> [f32; 2] {
        [u * self.size, v * self.size]
    }

    fn fill(&self, coat: Coat, outline: &[[f32; 2]], over: usize) {
        let placed: Vec<[f32; 2]> = outline.iter().map(|&[u, v]| self.p(u, v)).collect();
        self.b.fill(coat, &placed, over);
    }

    fn boxed(&self, coat: Coat, [u0, v0]: [f32; 2], [u1, v1]: [f32; 2], over: usize) {
        self.fill(coat, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], over);
    }

    fn ribbon(&self, coat: Coat, path: &[[f32; 3]], over: usize) {
        let placed: Vec<[f32; 3]> = path
            .iter()
            .map(|&[u, v, wide]| {
                let [x, y] = self.p(u, v);
                [x, y, wide * self.size]
            })
            .collect();
        self.b.ribbon(coat, &placed, over);
    }

    /// A leaf from `[u, v]` out along `a` (radians), as long as `long`.
    fn leaf(&self, coat: Coat, [u, v]: [f32; 2], a: f32, [long, wide]: [f32; 2]) {
        let (s, c) = a.sin_cos();
        let at = |l: f32, t: f32| [u + l * c - t * s, v + l * s + t * c];
        self.fill(
            coat,
            &[
                at(0.0, 0.0),
                at(long * 0.45, -wide),
                at(long, 0.0),
                at(long * 0.45, wide),
            ],
            LOW,
        );
    }

    /// A lobe the same way, blunt and broadest near its end.
    fn lobe(&self, coat: Coat, [u, v]: [f32; 2], a: f32, [long, wide]: [f32; 2]) {
        let (s, c) = a.sin_cos();
        let at = |l: f32, t: f32| [u + l * c - t * s, v + l * s + t * c];
        self.fill(
            coat,
            &[
                at(0.0, 0.0),
                at(long * 0.72, -wide),
                at(long, -wide * 0.5),
                at(long, wide * 0.5),
                at(long * 0.72, wide),
            ],
            LOW,
        );
    }

    /// The `i`th unit out from the roundel.
    fn draw(&self, mood: Mood, [bold, gay, inlay]: [Coat; 3], i: usize) {
        match mood {
            // An ear of wheat, lying outward.
            Mood::Agrarian => {
                self.ribbon(bold, &[[-0.085, 0.0, 0.010], [0.045, 0.0, 0.010]], LOW);
                for (u, long) in [(-0.040f32, 0.056f32), (-0.005, 0.054), (0.030, 0.048)] {
                    for s in [-1.0f32, 1.0] {
                        self.leaf(gay, [u, 0.0], s * 0.75, [long, 0.013]);
                    }
                }
                self.leaf(gay, [0.045, 0.0], 0.0, [0.048, 0.012]);
            }
            // Two chevrons that point the way out.
            Mood::Working => {
                for (u, coat) in [(-0.045f32, bold), (0.030, gay)] {
                    for s in [-1.0f32, 1.0] {
                        self.fill(
                            coat,
                            &[
                                [u + 0.018, 0.0],
                                [u + 0.056, 0.0],
                                [u, s * 0.074],
                                [u - 0.038, s * 0.074],
                            ],
                            LOW,
                        );
                    }
                }
            }
            // A plate off something else, and its bolts.
            Mood::Grubby => {
                let tilt = [0.14f32, -0.10][i % 2];
                let (s, c) = tilt.sin_cos();
                let at = |u: f32, v: f32| [u * c - v * s, u * s + v * c];
                let coat = [bold, gay][i % 2];
                let bolt = [inlay, bold.clear_of(gay, INK)][i % 2];
                let [a, h] = [0.072, 0.058];
                self.fill(coat, &[at(-a, -h), at(a, -h), at(a, h), at(-a, h)], LOW);
                for (u, v) in [
                    (-0.056f32, -0.042f32),
                    (0.056, -0.042),
                    (0.056, 0.042),
                    (-0.056, 0.042),
                ] {
                    self.fill(bolt, &ngon(5, 0.009, 0.0, at(u, v)), MID);
                }
                self.ribbon(
                    bolt,
                    &[
                        [-0.030, -0.020, 0.009],
                        [-0.004, 0.012, 0.009],
                        [0.008, -0.010, 0.009],
                        [0.034, 0.024, 0.009],
                    ],
                    MID,
                );
            }
            // A meander.
            Mood::Historic => {
                for (a, b) in [
                    ([-0.090f32, -0.062f32], [0.090f32, -0.044f32]),
                    ([-0.085, -0.045], [-0.067, 0.062]),
                    ([-0.068, 0.044], [0.050, 0.062]),
                    ([0.032, -0.014], [0.050, 0.045]),
                    ([-0.030, -0.014], [0.033, 0.004]),
                ] {
                    self.boxed(bold, a, b, LOW);
                }
                self.fill(gay, &ngon(6, 0.013, 0.0, [0.074, 0.020]), LOW);
            }
            // A breaker, its crest and three beads of spray.
            Mood::Coastal => {
                self.fill(bold, &arc([0.0, -0.050], [0.088, 0.074], [0.0, PI], 8), LOW);
                self.fill(
                    inlay,
                    &arc([0.0, -0.050], [0.056, 0.046], [0.0, PI], 7),
                    MID,
                );
                self.fill(bold, &arc([0.0, -0.050], [0.028, 0.022], [0.0, PI], 5), TOP);
                for (u, v, r) in [
                    (-0.030f32, 0.052f32, 0.012f32),
                    (0.012, 0.064, 0.009),
                    (0.046, 0.044, 0.007),
                ] {
                    self.fill(gay, &ngon(6, r, 0.0, [u, v]), LOW);
                }
            }
            // Two strands that plait.
            Mood::NorseFey => {
                for (phase, coat, over) in [(0.0f32, bold, LOW), (PI, gay, MID)] {
                    let strand: Vec<[f32; 3]> = (0..=7)
                        .map(|j| {
                            let t = j as f32 / 7.0;
                            [-0.088 + 0.176 * t, 0.050 * (TAU * t + phase).sin(), 0.026]
                        })
                        .collect();
                    self.ribbon(coat, &strand, over);
                }
            }
            // A swag of rope between lozenges.
            Mood::Buccaneer => {
                self.fill(
                    gay,
                    &[[0.0, -0.072], [0.050, 0.0], [0.0, 0.072], [-0.050, 0.0]],
                    LOW,
                );
                self.fill(
                    bold,
                    &[[0.0, -0.036], [0.025, 0.0], [0.0, 0.036], [-0.025, 0.0]],
                    MID,
                );
                for s in [-1.0f32, 1.0] {
                    self.fill(bold, &ngon(7, 0.015, 0.0, [s * 0.076, 0.0]), LOW);
                }
            }
            // Traces that end in a dot.
            Mood::Neon => {
                for (v, bend, coat) in [
                    (0.045f32, -0.030f32, gay),
                    (0.0, 0.030, bold),
                    (-0.045, -0.026, gay),
                ] {
                    self.ribbon(
                        coat,
                        &[
                            [-0.088, v, 0.012],
                            [-0.010, v, 0.012],
                            [0.024, v + bend, 0.012],
                            [0.062, v + bend, 0.012],
                        ],
                        LOW,
                    );
                    self.fill(coat, &ngon(6, 0.014, 0.0, [0.068, v + bend]), LOW);
                }
            }
            // A lancet window with a light in it.
            Mood::Sepulchral => {
                self.fill(
                    bold,
                    &[
                        [-0.052, -0.072],
                        [0.052, -0.072],
                        [0.052, 0.014],
                        [0.032, 0.054],
                        [0.0, 0.086],
                        [-0.032, 0.054],
                        [-0.052, 0.014],
                    ],
                    LOW,
                );
                for s in [-1.0f32, 1.0] {
                    self.fill(
                        inlay,
                        &[
                            [s * 0.007, -0.058],
                            [s * 0.038, -0.058],
                            [s * 0.038, 0.004],
                            [s * 0.023, 0.028],
                            [s * 0.007, 0.006],
                        ],
                        MID,
                    );
                }
                self.fill(inlay, &ngon(6, 0.013, 0.0, [0.0, 0.046]), MID);
            }
            // A palmette on its bar, its lobes as round as a shell's: five
            // pointed leaves in a fan would be another plant.
            Mood::Regal => {
                self.boxed(gay, [-0.072, -0.062], [0.072, -0.044], LOW);
                for (j, long) in [0.088f32, 0.108, 0.120, 0.108, 0.088]
                    .into_iter()
                    .enumerate()
                {
                    let a = FRAC_PI_2 + (j as f32 - 2.0) * 0.56;
                    self.lobe([bold, gay][j % 2], [0.0, -0.050], a, [long, 0.024]);
                }
            }
            // Half a cog.
            Mood::Steam => {
                let y = -0.040;
                self.fill(bold, &arc([0.0, y], [0.062; 2], [0.0, PI], 8), LOW);
                for j in 0..5 {
                    let a = PI * (j as f32 + 0.5) / 5.0;
                    let (s, c) = a.sin_cos();
                    let at = |r: f32, t: f32| [r * c - t * s, y + r * s + t * c];
                    let tooth = [
                        at(0.054, -0.012),
                        at(0.084, -0.009),
                        at(0.084, 0.009),
                        at(0.054, 0.012),
                    ];
                    self.fill(bold, &tooth, LOW);
                }
                self.fill(inlay, &arc([0.0, y], [0.034; 2], [0.0, PI], 6), MID);
            }
            // Pennons, one colour and the other.
            Mood::Martial => {
                for (u, coat, dot) in [
                    (-0.045f32, bold, inlay),
                    (0.045, gay, bold.clear_of(gay, INK)),
                ] {
                    self.fill(
                        coat,
                        &[[u - 0.038, 0.066], [u + 0.038, 0.066], [u, -0.074]],
                        LOW,
                    );
                    self.fill(dot, &ngon(6, 0.012, 0.0, [u, 0.034]), MID);
                }
            }
        }
    }
}

/// The part `[from, to]` (radians) of an ellipse, corner by corner.
fn arc([x, y]: [f32; 2], [rx, ry]: [f32; 2], [from, to]: [f32; 2], n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| {
            let a = from + (to - from) * i as f32 / n as f32;
            [x + rx * a.cos(), y + ry * a.sin()]
        })
        .collect()
}

/// Her figure on her fins: on both faces of the upright one, and on the back
/// of the level pair, where the one behind her looks down on it.
pub(super) fn on_fins(w: &mut Work, plan: &HullPlan, mood: Mood, fins: Coat) {
    let k = plan.len(1.0);
    let [strong, light] = pair(mood);
    let coat = device::worn(mood, light.clear_of(fins, strong), fins);
    let [(_, zr, hr), (reach, zt, ht)] = tail::fin_stations(plan);
    let t = 0.72;
    let z = zr + (zt - zr) * t + 0.02 * k;
    let skin = (hr + (ht - hr) * t) * tail::FIN_THICK + 0.0025 * k;
    for (dir, face) in [
        (Vec3::Y, Vec3::X),
        (Vec3::Y, Vec3::NEG_X),
        (Vec3::X, Vec3::Y),
        (Vec3::NEG_X, Vec3::Y),
    ] {
        // On the level fins its top looks ahead.
        let up = if face == Vec3::Y { Vec3::Z } else { Vec3::Y };
        let turn = Quat::from_mat3(&bevy::math::Mat3::from_cols(up.cross(face), up, face));
        let mut figure = device::figure(mood, coat, 0.058 * k);
        figure.block(
            coat,
            [0.008 * k, 0.008 * k, 0.016 * k],
            [0.0, 0.0, -0.007 * k],
        );
        w.put(&figure, dir * reach * t + face * skin + Vec3::Z * z, turn);
    }
}

/// The seams of her cloth: rings where her frame's main rings are, and lines
/// along her stringers; the painted line over her frieze, which the cheat
/// line has under it; and what has been patched.
pub(super) fn seams(w: &mut Work, canvas: &Canvas, mood: Mood, hull: Coat, wear: WearTier) {
    let k = canvas.k();
    let long = canvas.length();
    let seam = if hull.luma() > 0.12 {
        hull.shade(0.62)
    } else {
        hull.shade(1.9)
    };
    let crown = canvas.facing(0.4 * long, Vec3::Y);
    let [strong, light] = pair(mood);
    let line = light.clear_of(hull, strong);
    // Along her back, over the painting, and along her belly.
    for (off, coat, wide) in [(3.7f32, line, 0.0085), (13.2, seam, 0.0042)] {
        for side in [-1.0f32, 1.0] {
            let turn = crown + side * off;
            canvas.rope(
                w,
                coat,
                [[turn, 0.03 * long], [turn, 0.93 * long]],
                11,
                wide * k,
            );
        }
    }
    // Her rings, over her back from line to line.
    for x in [0.10f32, 0.18, 0.62, 0.70] {
        let run = x * long;
        canvas.arch(w, seam, [crown, 3.7, run], 4, 0.0042 * k);
    }
    // The battens of her nose.
    for i in 0..8 {
        let turn = canvas.facets() * i as f32 / 8.0;
        canvas.rope(
            w,
            seam,
            [[turn, 0.016 * long], [turn, 0.075 * long]],
            3,
            0.0054 * k,
        );
    }
    let sewn: &[(f32, f32, f32, f32)] = match wear {
        WearTier::Pristine => &[],
        WearTier::Worn => &[(0.68, 1.0, 64.0, 0.2), (0.155, -1.0, 62.0, -0.2)],
        WearTier::Battered => &[
            (0.68, 1.0, 64.0, 0.2),
            (0.155, -1.0, 62.0, -0.2),
            (0.64, -1.0, 66.0, 0.1),
            (0.74, -1.0, 16.0, -0.25),
            (0.13, 1.0, 64.0, 0.3),
        ],
    };
    let coat = if hull.luma() > 0.25 {
        hull.shade(0.5)
    } else {
        CREAM.shade(0.8)
    };
    for &(x, side, up, askew) in sewn {
        let run = x * long;
        let (s, c) = up.to_radians().sin_cos();
        let turn = canvas.facing(run, Vec3::new(side * c, s, 0.0));
        let b = Brush {
            canvas,
            patch: canvas.patch([turn, run], Vec3::Y),
        };
        b.patch([coat, CREAM.clear_of(coat, INK)], [0.062, 0.050], askew);
    }
    canvas.hang(w);
}
