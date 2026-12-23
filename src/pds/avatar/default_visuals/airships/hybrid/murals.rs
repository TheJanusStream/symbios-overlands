//! What is painted on the hybrid: a mural along the outer shoulder of either
//! lobe, the frames of the panels on her two crowns, and her seams.
//!
//! She is as broad as a whale and the painters know it. Five worlds fly her
//! at home ([`World`]): the space station's planets, the solar garden's
//! sunflowers and bees, the yard's whale with a crate on its back, the neon
//! city's cat in shades, the monoliths' eye among its moons. Any other theme
//! borrows the nearest.
//!
//! A mural is laid out in metres of the prototype about its own middle, 1.5
//! long and 0.30 high.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::Vec3;

use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{ThemeArchetype, WearTier};

use super::super::super::craftwork::{Coat, Work};
use super::super::canvas::{Brush, Canvas, ngon};
use super::super::kit::SkyKit;

const fn paint(rgb: [f32; 3]) -> Coat {
    Coat::new(rgb, 0.60)
}

const INK: Coat = paint([0.030, 0.030, 0.045]);
const CREAM: Coat = paint([0.86, 0.78, 0.60]);
const SUN: Coat = paint([0.93, 0.56, 0.05]);
const ORANGE: Coat = paint([0.86, 0.27, 0.03]);
const LEAF: Coat = paint([0.07, 0.27, 0.06]);
const COCOA: Coat = paint([0.17, 0.060, 0.022]);
const TEAL: Coat = paint([0.02, 0.28, 0.32]);
const RUSTY: Coat = paint([0.52, 0.13, 0.045]);
const SLATE: Coat = paint([0.10, 0.17, 0.22]);
const CYAN: Coat = paint([0.03, 0.58, 0.62]);
const PINK: Coat = paint([0.85, 0.10, 0.38]);
const VIOLET: Coat = paint([0.28, 0.05, 0.42]);
const STONE: Coat = paint([0.16, 0.20, 0.17]);
const LICHEN: Coat = paint([0.52, 0.66, 0.24]);

/// Whose hybrid she is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum World {
    Station,
    Garden,
    Yard,
    Neon,
    Elder,
}

impl World {
    pub(super) fn of(kit: &SkyKit) -> Self {
        use ThemeArchetype::*;
        match (kit.style, kit.mood) {
            (SpaceOutpost, _) => Self::Station,
            (Solarpunk, _) => Self::Garden,
            (IndustrialPark, _) => Self::Yard,
            (Cyberpunk, _) => Self::Neon,
            (AlienMonolithic, _) => Self::Elder,
            (_, Mood::Agrarian | Mood::Coastal | Mood::Regal) => Self::Garden,
            (_, Mood::Neon) => Self::Neon,
            (_, Mood::Historic | Mood::NorseFey | Mood::Sepulchral) => Self::Elder,
            (_, Mood::Working | Mood::Grubby | Mood::Steam | Mood::Buccaneer) => Self::Yard,
            (_, Mood::Martial) => Self::Station,
        }
    }

    /// A strong colour and a light one, for what is hung about her.
    pub(super) fn pair(self) -> [Coat; 2] {
        match self {
            Self::Station => [ORANGE, CREAM],
            Self::Garden => [LEAF, SUN],
            Self::Yard => [RUSTY, SUN],
            Self::Neon => [VIOLET, CYAN],
            Self::Elder => [STONE, LICHEN],
        }
    }
}

const LOW: usize = 0;
const MID: usize = 1;
const TOP: usize = 2;
const LAST: usize = 3;

/// Where a mural's middle is: its share of the skin's length, and how far
/// over the lobe's widest line (degrees).
const MIDDLE: f32 = 0.45;
const SHOULDER: f32 = 25.0;

/// The mural on the outer shoulder of either lobe, on a hull of the coat
/// `hull`. `lobes` are their sides and skins.
pub(super) fn mural(lobes: &[(f32, Canvas); 2], world: World, hull: Coat) -> Vec<Work> {
    let [(b, _), (other, port)] = lobes.each_ref().map(|(side, canvas)| {
        let mid = MIDDLE * canvas.length();
        let (s, c) = SHOULDER.to_radians().sin_cos();
        let turn = canvas.facing(mid, Vec3::new(side * c, s, 0.0));
        let patch = canvas.patch([turn, mid], Vec3::Y);
        (Brush { canvas, patch }, canvas)
    });
    let dark = INK.clear_of(hull, CREAM);
    match world {
        World::Station => planets(&b, dark),
        World::Garden => sunflowers(&b, hull),
        World::Yard => whale(&b, -1.0, hull),
        World::Neon => cat(&b, dark),
        World::Elder => eye(&b, hull),
    }
    b.canvas.hang_twice(&b.patch, port, &other.patch, 1)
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

/// A great planet with its ring, two moons and the stars between.
fn planets(b: &Brush, dark: Coat) {
    b.fill(ORANGE, &ngon(22, 0.142, 0.0, [0.0; 2]), LOW);
    for (y, high) in [(0.060f32, 0.024f32), (-0.074, 0.030)] {
        let half = |v: f32| (0.140f32 * 0.140 - v * v).max(0.0).sqrt() * 0.98;
        let [lo, hi] = [y - high / 2.0, y + high / 2.0];
        b.fill(
            CREAM,
            &[
                [-half(lo), lo],
                [half(lo), lo],
                [half(hi), hi],
                [-half(hi), hi],
            ],
            MID,
        );
    }
    // Its ring, before it and out to either side.
    let tilt = |[x, y]: [f32; 2]| {
        let (s, c) = 0.20f32.sin_cos();
        [x * c - y * s, x * s + y * c]
    };
    let ring: Vec<[f32; 3]> = arc([0.0; 2], [0.250, 0.056], [PI, TAU], 12)
        .into_iter()
        .map(|p| {
            let [x, y] = tilt(p);
            [x, y, 0.022]
        })
        .collect();
    b.ribbon(SUN, &ring, TOP);
    for s in [-1.0f32, 1.0] {
        let [x0, y0] = tilt([s * 0.250, 0.0]);
        let [x1, y1] = tilt([s * 0.150, 0.040]);
        b.ribbon(SUN, &[[x0, y0, 0.022], [x1, y1, 0.013]], TOP);
    }
    for (x, y, r, coat, spot) in [
        (0.455f32, 0.052f32, 0.072f32, TEAL, CREAM),
        (-0.440, -0.040, 0.054, CREAM.clear_of(dark, SUN), TEAL),
    ] {
        b.fill(coat, &ngon(14, r, 0.0, [x, y]), LOW);
        for (u, v, q) in [
            (-0.35f32, 0.25f32, 0.24f32),
            (0.32, -0.12, 0.30),
            (-0.12, -0.50, 0.17),
        ] {
            b.fill(spot, &ngon(7, r * q, 0.0, [x + r * u, y + r * v]), MID);
        }
    }
    for (x, y, r) in [
        (-0.300f32, 0.092f32, 0.030f32),
        (0.315, -0.075, 0.026),
        (0.600, -0.055, 0.030),
        (-0.590, 0.070, 0.034),
        (-0.650, -0.070, 0.022),
        (0.290, 0.118, 0.018),
    ] {
        b.star([SUN; 2], [4, LOW], [r, r * 0.30], [x, y]);
    }
}

/// Three sunflowers on one bending stem, and the bees that visit.
fn sunflowers(b: &Brush, hull: Coat) {
    let stem: Vec<[f32; 3]> = (0..=14)
        .map(|i| {
            let t = i as f32 / 14.0;
            [
                -0.64 + 1.28 * t,
                -0.085 + 0.030 * (t * TAU * 1.5).sin(),
                0.020,
            ]
        })
        .collect();
    b.ribbon(LEAF, &stem, LOW);
    for (i, x) in [-0.56f32, -0.30, -0.12, 0.16, 0.32, 0.58]
        .into_iter()
        .enumerate()
    {
        let a = [2.2f32, 0.9, 2.4, 0.7, 2.3, 0.8][i];
        let (s, c) = a.sin_cos();
        let at = |l: f32, t: f32| [x + l * c - t * s, -0.085 + l * s + t * c];
        b.fill(
            LEAF,
            &[
                at(0.0, 0.0),
                at(0.050, -0.028),
                at(0.118, 0.0),
                at(0.050, 0.028),
            ],
            LOW,
        );
    }
    // One flower and one bee, cut once.
    const HEAD: f32 = 0.108;
    let k = b.canvas.k();
    let table = Canvas::table(k);
    let t = Brush::at_table(&table);
    let mut petal = Work::new();
    for (j, coat) in [SUN, ORANGE].into_iter().enumerate() {
        let (s, c) = (TAU * j as f32 / 12.0).sin_cos();
        let at = |l: f32, t: f32| [HEAD * (l * c - t * s), HEAD * (l * s + t * c)];
        t.fill(
            coat,
            &[
                at(0.30, -0.13),
                at(0.68, -0.17),
                at(1.0, 0.0),
                at(0.68, 0.17),
                at(0.30, 0.13),
            ],
            MID,
        );
    }
    table.hang(&mut petal);
    t.fill(COCOA, &ngon(12, HEAD * 0.46, 0.0, [0.0; 2]), TOP);
    t.fill(RUSTY, &ngon(8, HEAD * 0.24, 0.0, [0.0; 2]), LAST);
    let mut head = Work::new();
    head.dialled(&petal, 6);
    table.hang(&mut head);
    for (x, y) in [(-0.43f32, 0.026f32), (0.015, 0.036), (0.450, 0.030)] {
        b.ribbon(LEAF, &[[x + 0.010, -0.090, 0.017], [x, y, 0.017]], LOW);
        b.sew(&head, HEAD * 0.6, [x, y]);
    }
    let wing = CREAM.clear_of(hull, SLATE);
    for lean in [0.35f32, 1.05] {
        let (s, c) = (FRAC_PI_2 - lean).sin_cos();
        let at = |l: f32, t: f32| [l * c - t * s, l * s + t * c];
        t.fill(
            wing,
            &[
                at(0.0, 0.0),
                at(0.030, -0.013),
                at(0.046, 0.0),
                at(0.030, 0.013),
            ],
            LOW,
        );
    }
    let body: Vec<[f32; 2]> = ngon(10, 1.0, 0.0, [0.0; 2])
        .into_iter()
        .map(|[u, v]| [0.034 * u, 0.020 * v])
        .collect();
    t.fill(SUN, &body, MID);
    for u in [-0.012f32, 0.008] {
        t.oblong(INK, [u - 0.004, -0.018], [u + 0.004, 0.018], TOP);
    }
    t.fill(INK, &ngon(6, 0.012, 0.0, [-0.033, 0.0]), TOP);
    let mut bee = Work::new();
    table.hang(&mut bee);
    for (x, y) in [(-0.225f32, 0.095f32), (0.255, 0.070), (0.625, 0.105)] {
        b.sew(&bee, 0.030, [x, y]);
    }
}

/// A whale under way with a crate on its back, and the sea it swims in.
fn whale(b: &Brush, ahead: f32, hull: Coat) {
    let skin = SLATE.clear_of(hull, TEAL);
    let p = |u: f32, v: f32| [ahead * u, v];
    let all = |pts: &[[f32; 2]]| -> Vec<[f32; 2]> { pts.iter().map(|&[u, v]| p(u, v)).collect() };
    // Its head and back, its belly, and the small of its tail.
    b.fill(
        skin,
        &all(&[
            [-0.12, -0.105],
            [0.24, -0.112],
            [0.345, -0.080],
            [0.385, -0.020],
            [0.355, 0.040],
            [0.26, 0.078],
            [0.06, 0.084],
            [-0.12, 0.052],
        ]),
        LOW,
    );
    b.fill(
        skin,
        &all(&[
            [-0.115, 0.053],
            [-0.115, -0.105],
            [-0.30, -0.030],
            [-0.30, 0.020],
        ]),
        LOW,
    );
    b.fill(
        skin,
        &all(&[
            [-0.295, 0.022],
            [-0.295, -0.030],
            [-0.41, 0.040],
            [-0.405, 0.070],
        ]),
        LOW,
    );
    for (u, v) in [(-0.555f32, 0.110f32), (-0.430, 0.150)] {
        b.fill(
            skin,
            &all(&[
                [-0.398, 0.048],
                [-0.395, 0.072],
                [(u - 0.40) / 2.0, v + 0.004],
                [u, v],
            ]),
            LOW,
        );
    }
    // Its white throat and the pleats in it, its smile, its eye, its fin.
    let throat = CREAM;
    b.fill(
        throat,
        &all(&[
            [-0.06, -0.099],
            [0.24, -0.104],
            [0.332, -0.074],
            [0.355, -0.040],
            [0.10, -0.052],
        ]),
        MID,
    );
    for i in 0..3 {
        let v = -0.064 - 0.013 * i as f32;
        b.ribbon(
            skin,
            &[
                [ahead * 0.06, v, 0.004],
                [ahead * (0.315 - 0.02 * i as f32), v + 0.004, 0.004],
            ],
            TOP,
        );
    }
    b.ribbon(
        INK,
        &[
            [ahead * 0.366, -0.034, 0.008],
            [ahead * 0.26, -0.038, 0.008],
            [ahead * 0.205, -0.014, 0.006],
        ],
        TOP,
    );
    b.fill(CREAM, &ngon(9, 0.017, 0.0, p(0.222, 0.014)), MID);
    b.fill(INK, &ngon(6, 0.010, 0.0, p(0.227, 0.014)), TOP);
    b.fill(
        RUSTY,
        &all(&[
            [0.090, -0.040],
            [0.030, -0.046],
            [-0.045, -0.128],
            [0.020, -0.110],
        ]),
        LAST,
    );
    // The crate on its back, roped on.
    b.fill(
        SUN,
        &all(&[
            [-0.070, 0.066],
            [0.075, 0.074],
            [0.072, 0.150],
            [-0.073, 0.142],
        ]),
        MID,
    );
    for (u, coat) in [(-0.030f32, RUSTY), (0.032, RUSTY)] {
        b.fill(
            coat,
            &all(&[
                [u - 0.006, 0.066],
                [u + 0.006, 0.068],
                [u + 0.004, 0.148],
                [u - 0.008, 0.147],
            ]),
            TOP,
        );
    }
    // What it blows, and the waves.
    let spray = CREAM.clear_of(hull, TEAL);
    for (lean, long) in [(-0.45f32, 0.050f32), (0.0, 0.062), (0.45, 0.050)] {
        let (s, c) = lean.sin_cos();
        let root = p(0.215, 0.080);
        let tip = p(0.215 + long * s, 0.084 + long * c);
        b.ribbon(
            spray,
            &[[root[0], root[1], 0.008], [tip[0], tip[1], 0.020]],
            LOW,
        );
    }
    for i in 0..7 {
        let x = -0.60 + 0.20 * i as f32;
        let y = -0.138;
        b.fill(TEAL, &arc([x, y], [0.104, 0.030], [0.0, PI], 6), LAST);
    }
}

/// A cat in shades over the roofs of the city.
fn cat(b: &Brush, dark: Coat) {
    let head = [
        [-0.080f32, -0.112f32],
        [0.080, -0.112],
        [0.138, -0.060],
        [0.146, 0.014],
        [0.108, 0.072],
        [-0.108, 0.072],
        [-0.146, 0.014],
        [-0.138, -0.060],
    ];
    b.fill(VIOLET, &head, LOW);
    for s in [-1.0f32, 1.0] {
        b.fill(
            VIOLET,
            &[[s * 0.140, 0.020], [s * 0.128, 0.150], [s * 0.036, 0.070]],
            LOW,
        );
        b.fill(
            PINK,
            &[[s * 0.120, 0.058], [s * 0.116, 0.118], [s * 0.066, 0.076]],
            MID,
        );
        for v in [-0.052f32, -0.072] {
            b.ribbon(
                CYAN,
                &[[s * 0.050, v, 0.006], [s * 0.196, v * 1.6 + 0.045, 0.005]],
                MID,
            );
        }
        // The shades, a glint in each.
        b.fill(
            CYAN,
            &[
                [s * 0.008, 0.030],
                [s * 0.128, 0.038],
                [s * 0.112, -0.022],
                [s * 0.030, -0.028],
            ],
            MID,
        );
        b.fill(
            CREAM,
            &[
                [s * 0.042, 0.026],
                [s * 0.058, 0.027],
                [s * 0.044, -0.014],
                [s * 0.030, -0.014],
            ],
            TOP,
        );
    }
    b.ribbon(CYAN, &[[-0.140, 0.028, 0.012], [0.140, 0.028, 0.012]], TOP);
    b.fill(
        PINK,
        &[[-0.013, -0.044], [0.013, -0.044], [0.0, -0.062]],
        MID,
    );
    for s in [-1.0f32, 1.0] {
        b.ribbon(
            PINK,
            &[
                [0.0, -0.062, 0.007],
                [s * 0.018, -0.080, 0.007],
                [s * 0.040, -0.070, 0.006],
            ],
            MID,
        );
    }
    // The roofs to either side, their windows lit in paint: four houses, and
    // each of them stands there twice.
    let table = Canvas::table(b.canvas.k());
    for (i, (high, xs)) in [
        (0.105f32, [-0.66f32, 0.55]),
        (0.175, [-0.55, 0.66]),
        (0.130, [-0.44, 0.32]),
        (0.195, [-0.32, 0.43]),
    ]
    .into_iter()
    .enumerate()
    {
        let t = Brush::at_table(&table);
        let (wall, half) = ([dark, VIOLET][i % 2], high / 2.0);
        t.oblong(wall, [-0.049, -half], [0.049, half], LOW);
        let lit = [CYAN, PINK, SUN][i % 3];
        for j in 0..2 {
            let y = 0.024 - half + 0.042 * j as f32;
            let right = 0.032 - 0.030 * ((i + j) % 2) as f32;
            t.oblong(lit, [-0.032, y], [right, y + 0.016], MID);
        }
        let mut house = Work::new();
        table.hang(&mut house);
        for x in xs {
            b.sew(&house, half, [x, half - 0.130]);
        }
    }
}

/// An eye among its moons, standing stones to either side of it.
fn eye(b: &Brush, hull: Coat) {
    let stone = STONE.clear_of(hull, LICHEN);
    let glyph = LICHEN.clear_of(hull, STONE);
    let lid = |k: f32| -> Vec<[f32; 2]> {
        let up = arc(
            [0.0, -0.140 * k],
            [0.250 * k, 0.260 * k],
            [0.57, PI - 0.57],
            8,
        );
        let mut out = up.clone();
        out.extend(up.iter().rev().map(|[x, y]| [*x, -y]));
        out
    };
    b.fill(stone, &lid(1.0), LOW);
    b.fill(LICHEN, &lid(0.80), MID);
    b.fill(STONE, &ngon(14, 0.066, 0.0, [0.0; 2]), TOP);
    b.fill(
        SUN,
        &[[0.0, -0.048], [0.013, 0.0], [0.0, 0.048], [-0.013, 0.0]],
        LAST,
    );
    // Rays over it and under it.
    for i in 0..3 {
        for s in [-1.0f32, 1.0] {
            let a = FRAC_PI_2 + (i as f32 - 1.0) * 0.55;
            let (sn, c) = a.sin_cos();
            let at = |r: f32, t: f32| [(r * c - t * sn) * 1.2, s * (r * sn + t * c)];
            b.fill(
                glyph,
                &[at(0.130, -0.012), at(0.166, 0.0), at(0.130, 0.012)],
                LOW,
            );
        }
    }
    // A full moon and a new one, and three stones to either side.
    let table = Canvas::table(b.canvas.k());
    let t = Brush::at_table(&table);
    let cut = |draw: &dyn Fn(&Brush)| {
        draw(&t);
        let mut one = Work::new();
        table.hang(&mut one);
        one
    };
    const R: f32 = 0.042;
    let full = cut(&|t| {
        t.fill(glyph, &ngon(12, R, 0.0, [0.0; 2]), LOW);
    });
    let sickle = cut(&|t| {
        let mut moon = arc([0.0; 2], [R, R], [-FRAC_PI_2, FRAC_PI_2], 7);
        moon.extend(arc([0.0; 2], [R * 0.45, R], [FRAC_PI_2, -FRAC_PI_2], 5));
        t.fill(glyph, &moon, LOW);
    });
    for s in [-1.0f32, 1.0] {
        b.sew(&full, R * 0.6, [s * 0.320, 0.066]);
        b.sew(&sickle, R * 0.6, [s * 0.470, 0.066]);
    }
    for (i, high) in [0.150f32, 0.118].into_iter().enumerate() {
        let stand = cut(&|t| {
            t.fill(
                stone,
                &[
                    [-0.036, -high / 2.0],
                    [0.036, -high / 2.0],
                    [0.028, high / 2.0 - 0.014],
                    [-0.028, high / 2.0],
                ],
                LOW,
            );
            t.fill(LICHEN, &ngon(6, 0.012, 0.0, [0.0, high * 0.12]), MID);
        });
        let places: &[f32] = [&[-0.405, 0.405][..], &[-0.525, -0.285, 0.285, 0.525]][i];
        for x in places {
            b.sew(&stand, 0.036, [*x, -0.140 + high / 2.0]);
        }
    }
}

/// The frames of the panels on a lobe's crown, the battens of its nose, its
/// seams, and what has been patched.
pub(super) fn seams(
    w: &mut Work,
    [canvas, panel]: [&Canvas; 2],
    side: f32,
    [hull, top]: [Coat; 2],
    wear: WearTier,
) {
    let k = canvas.k();
    let long = canvas.length();
    let tone = |c: Coat| {
        if c.luma() > 0.12 {
            c.shade(0.58)
        } else {
            c.shade(2.2)
        }
    };
    let frame = tone(top);
    // The panel runs from .17 to .33 of a turn about the crown, and is cut
    // by the way along her axis.
    let share = |x: f32| {
        let [bow, stern] = [0.0, 1.0].map(|t| panel.at([0.0, t * panel.length()], 0.0).0.z);
        panel.run_at(|p| bow + (stern - bow) * x - p.z)
    };

    let crown = canvas.facing(0.45 * long, Vec3::Y);
    let half = 0.08 * canvas.facets();
    for off in [-1.0f32, 0.0, 1.0] {
        let turn = crown + off * half;
        panel.rope(
            w,
            frame,
            [[turn, share(0.142)], [turn, share(0.798)]],
            9,
            0.0046 * k,
        );
    }
    for i in 0..=4 {
        let run = share(0.142 + 0.164 * i as f32);
        panel.arch(w, frame, [crown, half, run], 2, 0.0044 * k);
    }
    // The battens of her nose.
    let seam = tone(hull);
    for i in 0..4 {
        let a = (-60.0 + 45.0 * i as f32).to_radians();
        let out = Vec3::new(side * a.cos(), a.sin(), 0.0);
        let [a, b] = [0.022, 0.095].map(|x| x * long);
        let turn = canvas.facing(b, out);
        canvas.rope(w, seam, [[turn, a], [turn, b]], 3, 0.0060 * k);
    }
    let sewn: &[(f32, f32, f32)] = match (wear, side > 0.0) {
        (WearTier::Pristine, _) => &[],
        (WearTier::Worn, true) => &[(0.78, 20.0, 0.2)],
        (WearTier::Worn, false) => &[(0.13, 28.0, -0.2)],
        (WearTier::Battered, true) => &[(0.78, 20.0, 0.2), (0.16, 34.0, 0.15), (0.60, -34.0, -0.2)],
        (WearTier::Battered, false) => &[(0.13, 28.0, -0.2), (0.76, 34.0, 0.25)],
    };
    let coat = if hull.luma() > 0.25 {
        hull.shade(0.5)
    } else {
        CREAM.shade(0.8)
    };
    for &(x, up, askew) in sewn {
        let run = x * long;
        let (s, c) = f32::to_radians(up).sin_cos();
        let turn = canvas.facing(run, Vec3::new(side * c, s, 0.0));
        let b = Brush {
            canvas,
            patch: canvas.patch([turn, run], Vec3::Y),
        };
        b.patch([coat, CREAM.clear_of(coat, INK)], [0.070, 0.055], askew);
    }
    canvas.hang(w);
}
