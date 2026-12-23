//! What is painted on the blimp: a picture along the band on either flank -
//! she is a billboard, and at night the sign behind it lights it up - and the
//! seams and battens of her envelope.
//!
//! Six worlds fly blimps at home ([`World`]): the ball game's, the beach's,
//! the ice-cream parlour's of the suburb, the diner's at the roadside, the
//! noodle bar's of the neon city, and somebody's hand-painted sun on what is
//! left of a blimp. A picture and never a word: nothing on it is a letter.
//! Any other theme borrows the nearest.
//!
//! Every scene is laid out in metres of the prototype about the middle of
//! the band, 1.4 long and 0.24 high, X aft on her starboard side and ahead
//! on her other, so that a stranger sees it the right way up and never
//! mirrored.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::Vec3;

use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{ThemeArchetype, WearTier};

use super::super::super::craftwork::{Coat, Work};
use super::super::canvas::{Brush, Canvas, ngon};
use super::super::kit::SkyKit;
use super::BAND_RUN;

const fn paint(rgb: [f32; 3]) -> Coat {
    Coat::new(rgb, 0.60)
}

const INK: Coat = paint([0.030, 0.030, 0.045]);
const CREAM: Coat = paint([0.88, 0.79, 0.60]);
const ORANGE: Coat = paint([0.86, 0.26, 0.03]);
const RED: Coat = paint([0.62, 0.035, 0.035]);
const SUN: Coat = paint([0.93, 0.58, 0.06]);
const SEA: Coat = paint([0.02, 0.28, 0.38]);
const LEAF: Coat = paint([0.06, 0.25, 0.06]);
const CRUST: Coat = paint([0.62, 0.29, 0.07]);
const PINK: Coat = paint([0.90, 0.30, 0.40]);
const MINT: Coat = paint([0.36, 0.72, 0.52]);
const COCOA: Coat = paint([0.17, 0.060, 0.022]);
const CYAN: Coat = paint([0.03, 0.56, 0.62]);
const VIOLET: Coat = paint([0.30, 0.05, 0.42]);
const RUST: Coat = paint([0.40, 0.13, 0.035]);

/// Whose billboard she is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum World {
    Ballgame,
    Beach,
    Parlour,
    Diner,
    Noodles,
    Scrap,
}

impl World {
    pub(super) fn of(kit: &SkyKit) -> Self {
        use ThemeArchetype::*;
        match (kit.style, kit.mood) {
            (SportsRec, _) => Self::Ballgame,
            (Suburban, _) => Self::Parlour,
            (Roadside, _) => Self::Diner,
            (_, Mood::Coastal | Mood::Buccaneer) => Self::Beach,
            (_, Mood::Neon | Mood::Sepulchral) => Self::Noodles,
            (_, Mood::Grubby | Mood::Working | Mood::Historic) => Self::Scrap,
            (_, Mood::Agrarian | Mood::Regal) => Self::Parlour,
            (_, Mood::Steam | Mood::Martial | Mood::NorseFey) => Self::Ballgame,
        }
    }

    /// A strong colour and a light one, for what is hung about her.
    pub(super) fn pair(self) -> [Coat; 2] {
        match self {
            Self::Ballgame => [ORANGE, CREAM],
            Self::Beach => [SEA, SUN],
            Self::Parlour => [PINK, MINT],
            Self::Diner => [RED, CREAM],
            Self::Noodles => [VIOLET, CYAN],
            Self::Scrap => [RUST, SUN],
        }
    }
}

/// Both flanks' pictures, on the band's own colour `band`.
pub(super) fn pictures(canvas: &Canvas, kit: &SkyKit, band: Coat) -> Vec<Work> {
    let mid = (BAND_RUN[0] + BAND_RUN[1]) / 2.0 * canvas.length();
    let [b, other] = [1.0f32, -1.0].map(|side| {
        let (s, c) = 1f32.to_radians().sin_cos();
        let turn = canvas.facing(mid, Vec3::new(side * c, s, 0.0));
        Brush {
            canvas,
            patch: canvas.patch([turn, mid], Vec3::Y),
        }
    });
    let dark = INK.clear_of(band, CREAM);
    match World::of(kit) {
        World::Ballgame => ballgame(&b, -1.0, dark),
        World::Beach => beach(&b, band),
        World::Parlour => parlour(&b, band),
        World::Diner => diner(&b, band),
        World::Noodles => noodles(&b),
        World::Scrap => scrap(&b, dark),
    }
    canvas.hang_twice(&b.patch, canvas, &other.patch, 1)
}

/// The layers a picture is painted on: over the band, its stripe and sign.
const LOW: usize = 1;
const MID: usize = 2;
const TOP: usize = 3;
const LAST: usize = 4;

/// A half disc over the line `y`, or under it for a negative `r`.
fn dome([x, y]: [f32; 2], rx: f32, ry: f32, n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| {
            let a = PI * i as f32 / n as f32;
            [x + rx * a.cos(), y + ry * a.sin()]
        })
        .collect()
}

/// A ball in flight, the wind behind it, a cup at either end.
fn ballgame(b: &Brush, ahead: f32, dark: Coat) {
    let at = |x: f32| ahead * x;
    b.fill(dark, &ngon(18, 0.122, 0.0, [at(0.10), 0.0]), LOW);
    b.fill(ORANGE, &ngon(18, 0.110, 0.0, [at(0.10), 0.0]), MID);
    b.ribbon(
        dark,
        &[[at(-0.01), 0.0, 0.010], [at(0.21), 0.0, 0.010]],
        TOP,
    );
    b.ribbon(
        dark,
        &[[at(0.10), -0.109, 0.010], [at(0.10), 0.109, 0.010]],
        TOP,
    );
    for s in [-1.0f32, 1.0] {
        let seam: Vec<[f32; 3]> = (0..=6)
            .map(|i| {
                let a = (i as f32 / 6.0 - 0.5) * 1.9;
                [
                    at(0.10) + s * (0.142 - 0.096 * a.cos()),
                    0.094 * a.sin(),
                    0.010,
                ]
            })
            .collect();
        b.ribbon(dark, &seam, TOP);
    }
    // Never red: on the pale sign in its blue frame that is a flag.
    for (i, y) in [0.072f32, 0.024, -0.024, -0.072].into_iter().enumerate() {
        let long = [0.32, 0.44, 0.38, 0.26][i];
        let coat = [SUN, ORANGE][i % 2];
        b.fill(
            coat,
            &[
                [at(-0.045), y - 0.015],
                [at(-0.045), y + 0.015],
                [at(-0.045 - long), y],
            ],
            LOW,
        );
    }
    for x in [-0.62f32, 0.42, 0.62] {
        cup(b, x, dark);
    }
}

fn cup(b: &Brush, x: f32, dark: Coat) {
    b.fill(
        SUN,
        &[
            [x - 0.022, -0.02],
            [x + 0.022, -0.02],
            [x + 0.058, 0.085],
            [x - 0.058, 0.085],
        ],
        LOW,
    );
    b.oblong(SUN, [x - 0.009, -0.062], [x + 0.009, -0.018], LOW);
    b.oblong(dark, [x - 0.042, -0.092], [x + 0.042, -0.060], LOW);
    for s in [-1.0f32, 1.0] {
        let ear: Vec<[f32; 3]> = (0..=4)
            .map(|i| {
                let a = FRAC_PI_2 - PI * i as f32 / 4.0;
                [
                    x + s * (0.046 + 0.036 * a.cos()),
                    0.040 + 0.030 * a.sin(),
                    0.011,
                ]
            })
            .collect();
        b.ribbon(SUN, &ear, LOW);
    }
}

/// A sail on the waves between two palms, the sun going down behind it.
fn beach(b: &Brush, band: Coat) {
    b.fill(SUN, &dome([0.26, -0.070], 0.135, 0.150, 10), LOW);
    b.oblong(SEA, [-0.66, -0.120], [0.66, -0.066], MID);
    for i in 0..11 {
        let x = -0.60 + 0.12 * i as f32;
        b.fill(SEA, &dome([x, -0.067], 0.052, 0.022, 5), MID);
        b.fill(CREAM, &dome([x, -0.106], 0.034, 0.012, 4), TOP);
    }
    // The boat.
    b.fill(
        RED,
        &[
            [-0.150, -0.050],
            [-0.115, -0.084],
            [0.075, -0.084],
            [0.115, -0.050],
        ],
        TOP,
    );
    b.fill(
        COCOA,
        &[
            [-0.018, -0.052],
            [-0.010, -0.052],
            [-0.010, 0.115],
            [-0.018, 0.115],
        ],
        TOP,
    );
    b.fill(ORANGE, &[[0.0, -0.040], [0.098, -0.040], [0.0, 0.108]], TOP);
    b.fill(
        CREAM.clear_of(band, PINK),
        &[[-0.028, -0.040], [-0.028, 0.082], [-0.112, -0.040]],
        TOP,
    );
    for (x, lean) in [(-0.50f32, 0.05f32), (0.53, -0.05)] {
        let crown = [x + lean, 0.070];
        b.ribbon(
            COCOA,
            &[
                [x, -0.080, 0.026],
                [x + lean * 0.35, -0.005, 0.020],
                [crown[0], crown[1], 0.014],
            ],
            TOP,
        );
        for a in [-0.35f32, 0.30, 1.05, 2.05, 2.85, 3.55] {
            let tip = [
                crown[0] + 0.115 * a.cos(),
                crown[1] + 0.050 * a.sin() - 0.022,
            ];
            let mid = [
                crown[0] + 0.062 * a.cos(),
                crown[1] + 0.050 * a.sin() + 0.012,
            ];
            b.ribbon(
                LEAF,
                &[
                    [crown[0], crown[1], 0.016],
                    [mid[0], mid[1], 0.028],
                    [tip[0], tip[1], 0.004],
                ],
                TOP,
            );
        }
        b.fill(
            CRUST,
            &ngon(6, 0.015, 0.0, [crown[0], crown[1] - 0.012]),
            LAST,
        );
    }
    // Two gulls.
    for (x, y, k) in [(-0.26f32, 0.070f32, 1.0f32), (-0.34, 0.036, 0.7)] {
        let coat = INK.clear_of(band, CREAM);
        b.ribbon(
            coat,
            &[
                [x - 0.052 * k, y + 0.020 * k, 0.004],
                [x - 0.026 * k, y + 0.026 * k, 0.012 * k],
                [x, y, 0.014 * k],
                [x + 0.026 * k, y + 0.026 * k, 0.012 * k],
                [x + 0.052 * k, y + 0.020 * k, 0.004],
            ],
            LOW,
        );
    }
}

/// Five cones and a sundae, a flavour each.
fn parlour(b: &Brush, band: Coat) {
    let milk = CREAM.clear_of(band, SUN);
    let cones = [
        [PINK, COCOA],
        [MINT, PINK],
        [COCOA, milk],
        [SUN, MINT],
        [milk, RED],
    ];
    for (i, scoops) in cones.into_iter().enumerate() {
        let x = -0.56 + 0.28 * i as f32;
        b.fill(
            CRUST,
            &[[x, -0.128], [x + 0.047, -0.004], [x - 0.047, -0.004]],
            LOW,
        );
        // Waffles.
        for (p, q) in [
            ([-0.030f32, -0.018f32], [0.012f32, -0.092f32]),
            ([0.030, -0.018], [-0.012, -0.092]),
        ] {
            b.ribbon(
                COCOA,
                &[[x + p[0], p[1], 0.006], [x + q[0], q[1], 0.006]],
                MID,
            );
        }
        b.fill(scoops[0], &ngon(12, 0.052, 0.0, [x, 0.026]), MID);
        b.fill(scoops[1], &ngon(12, 0.043, 0.0, [x + 0.006, 0.076]), TOP);
        // What has run down, a cherry, a wafer.
        b.oblong(scoops[0], [x - 0.030, -0.026], [x - 0.014, 0.010], MID);
        if i % 2 == 0 {
            b.fill(RED, &ngon(7, 0.014, 0.0, [x + 0.010, 0.121]), LAST);
        } else {
            b.ribbon(
                CRUST,
                &[[x + 0.022, 0.085, 0.017], [x + 0.055, 0.135, 0.017]],
                LAST,
            );
        }
        // Between every two, a sprinkle star.
        if i < 4 {
            let y = [0.05, -0.05][i % 2];
            let coat = [RED, PINK][i % 2];
            b.star([coat; 2], [5, LOW], [0.030, 0.013], [x + 0.140, y]);
        }
    }
}

/// A burger between a ring of dough and a cup of coffee.
fn diner(b: &Brush, band: Coat) {
    let lace = CREAM.clear_of(band, SUN);
    b.fill(CRUST, &dome([0.0, 0.026], 0.160, 0.096, 10), MID);
    b.fill(
        LEAF,
        &[
            [-0.178, 0.004],
            [0.178, 0.004],
            [0.166, 0.030],
            [-0.166, 0.030],
        ],
        MID,
    );
    for i in 0..6 {
        let x = -0.142 + 0.057 * i as f32;
        b.fill(LEAF, &dome([x, 0.006], 0.030, -0.016, 4), MID);
    }
    b.oblong(SUN, [-0.158, -0.018], [0.158, -0.001], TOP);
    b.fill(SUN, &[[-0.05, -0.016], [0.05, -0.016], [0.0, -0.052]], LAST);
    b.oblong(COCOA, [-0.160, -0.052], [0.160, -0.016], MID);
    b.fill(
        CRUST,
        &[
            [-0.140, -0.106],
            [0.140, -0.106],
            [0.160, -0.050],
            [-0.160, -0.050],
        ],
        MID,
    );
    for (x, y) in [
        (-0.085f32, 0.070f32),
        (-0.030, 0.096),
        (0.030, 0.075),
        (0.085, 0.082),
        (0.0, 0.052),
    ] {
        b.fill(CREAM, &ngon(5, 0.010, 0.4, [x, y]), TOP);
    }
    // The ring, iced and sprinkled.
    let ring = |r: f32, wide: f32| -> Vec<[f32; 3]> {
        (0..=14)
            .map(|i| {
                let a = TAU * i as f32 / 14.0;
                [-0.42 + r * a.cos(), r * a.sin(), wide]
            })
            .collect()
    };
    b.ribbon(CRUST, &ring(0.078, 0.080), LOW);
    b.ribbon(PINK, &ring(0.078, 0.052), MID);
    for i in 0..9 {
        let a = TAU * i as f32 / 9.0;
        let r = 0.078 + 0.014 * [1.0, -1.0, 0.2][i % 3];
        let p = [-0.42 + r * a.cos(), r * a.sin()];
        let d = [0.010 * (a * 3.0).cos(), 0.010 * (a * 3.0).sin()];
        b.ribbon(
            [MINT, SUN, RED][i % 3],
            &[
                [p[0] - d[0], p[1] - d[1], 0.008],
                [p[0] + d[0], p[1] + d[1], 0.008],
            ],
            TOP,
        );
    }
    // The cup, and what rises from it.
    b.fill(
        RED,
        &[
            [0.345, 0.034],
            [0.365, -0.088],
            [0.475, -0.088],
            [0.495, 0.034],
        ],
        LOW,
    );
    b.oblong(lace, [0.350, -0.018], [0.490, 0.004], MID);
    b.fill(
        COCOA,
        &[
            [0.350, 0.030],
            [0.490, 0.030],
            [0.484, 0.044],
            [0.356, 0.044],
        ],
        MID,
    );
    let ear: Vec<[f32; 3]> = (0..=5)
        .map(|i| {
            let a = FRAC_PI_2 - PI * i as f32 / 5.0;
            [0.484 + 0.040 * a.cos(), -0.026 + 0.034 * a.sin(), 0.014]
        })
        .collect();
    b.ribbon(RED, &ear, LOW);
    b.oblong(RED, [0.330, -0.104], [0.510, -0.090], LOW);
    for x in [0.385f32, 0.420, 0.455] {
        let steam: Vec<[f32; 3]> = (0..=5)
            .map(|i| {
                let t = i as f32 / 5.0;
                [
                    x + 0.012 * (t * 6.0).sin(),
                    0.052 + 0.066 * t,
                    0.010 - 0.005 * t,
                ]
            })
            .collect();
        let coat = lace;
        b.ribbon(coat, &steam, LOW);
    }
}

/// A bowl of noodles, sticks and all, two fish that come to look.
fn noodles(b: &Brush) {
    let bowl: Vec<[f32; 2]> = dome([0.0, 0.006], 0.200, -0.126, 12);
    b.fill(VIOLET, &bowl, LOW);
    b.oblong(CYAN, [-0.212, 0.0], [0.212, 0.020], MID);
    b.oblong(CYAN, [-0.070, -0.130], [0.070, -0.114], MID);
    // A band of waves on the bowl.
    for i in 0..5 {
        let x = -0.112 + 0.056 * i as f32;
        b.fill(PINK, &dome([x, -0.060], 0.025, 0.024, 5), MID);
    }
    for i in 0..5 {
        let x = -0.150 + 0.060 * i as f32;
        let coil: Vec<[f32; 3]> = (0..=6)
            .map(|j| {
                let a = PI * j as f32 / 6.0;
                [x + 0.030 + 0.046 * a.cos(), 0.018 + 0.040 * a.sin(), 0.013]
            })
            .collect();
        b.ribbon(SUN, &coil, MID);
    }
    // An egg, a leaf, the sticks.
    b.fill(CREAM, &dome([-0.085, 0.018], 0.052, 0.050, 8), TOP);
    b.fill(ORANGE, &dome([-0.085, 0.018], 0.027, 0.028, 6), LAST);
    b.fill(
        LEAF,
        &[
            [0.010, 0.018],
            [0.060, 0.018],
            [0.052, 0.090],
            [0.018, 0.090],
        ],
        TOP,
    );
    for s in [0.0f32, 0.030] {
        b.ribbon(
            RED,
            &[
                [0.090 + s, 0.012, 0.012],
                [0.250 + s, 0.132 - s * 0.4, 0.009],
            ],
            LAST,
        );
    }
    for s in [-1.0f32, 1.0] {
        let x = s * 0.47;
        // It looks at the bowl.
        let p = |u: f32, v: f32| [x - s * u, v];
        let body: Vec<[f32; 2]> = ngon(12, 1.0, 0.0, [0.0; 2])
            .into_iter()
            .map(|[u, v]| p(0.112 * u, 0.062 * v))
            .collect();
        b.fill(CYAN, &body, LOW);
        b.fill(
            CYAN,
            &[
                p(-0.085, 0.0),
                p(-0.190, 0.072),
                p(-0.160, 0.0),
                p(-0.190, -0.072),
            ][..3],
            LOW,
        );
        b.fill(
            CYAN,
            &[p(-0.085, 0.0), p(-0.160, 0.0), p(-0.190, -0.072)],
            LOW,
        );
        b.fill(
            PINK,
            &[p(-0.040, 0.052), p(0.040, 0.054), p(-0.020, 0.105)],
            LOW,
        );
        for u in [-0.055f32, -0.010] {
            b.ribbon(
                PINK,
                &[
                    [p(u, 0.0)[0], 0.050, 0.014],
                    [p(u + 0.022, 0.0)[0], 0.0, 0.016],
                    [p(u, 0.0)[0], -0.050, 0.014],
                ],
                MID,
            );
        }
        b.fill(CREAM, &ngon(9, 0.024, 0.0, p(0.062, 0.014)), MID);
        b.fill(INK, &ngon(6, 0.013, 0.0, p(0.068, 0.014)), TOP);
    }
}

/// A sun that somebody has painted by hand on the best plates they had.
fn scrap(b: &Brush, dark: Coat) {
    for (x, half, coat, tilt) in [
        (-0.50f32, [0.150f32, 0.098f32], RUST, 0.06f32),
        (-0.20, [0.135, 0.110], SEA, -0.05),
        (0.18, [0.200, 0.115], RUST, 0.03),
        (0.52, [0.130, 0.092], LEAF, -0.08),
    ] {
        let (s, c) = tilt.sin_cos();
        let at = |u: f32, v: f32| [x + u * c - v * s, u * s + v * c];
        let [a, h] = half;
        b.fill(coat, &[at(-a, -h), at(a, -h), at(a, h), at(-a, h)], LOW);
        for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = at(u * (a - 0.016), v * (h - 0.016));
            b.fill(dark, &ngon(5, 0.008, 0.0, p), MID);
        }
    }
    for i in 0..12 {
        let a = TAU * i as f32 / 12.0 + 0.1;
        let (s, c) = a.sin_cos();
        let long = [0.128, 0.112, 0.122][i % 3];
        b.fill(
            SUN,
            &[
                [0.080 * c - 0.014 * s, 0.080 * s + 0.014 * c],
                [0.080 * c + 0.014 * s, 0.080 * s - 0.014 * c],
                [long * c, long * s],
            ],
            MID,
        );
    }
    b.fill(SUN, &ngon(14, 0.076, 0.0, [0.0; 2]), MID);
    for s in [-1.0f32, 1.0] {
        b.fill(INK, &ngon(6, 0.010, 0.0, [s * 0.026, 0.018]), TOP);
        b.fill(PINK, &ngon(6, 0.012, 0.0, [s * 0.046, -0.010]), TOP);
    }
    let smile: Vec<[f32; 3]> = (0..=6)
        .map(|i| {
            let a = PI * (1.12 + 0.76 * i as f32 / 6.0);
            [0.040 * a.cos(), 0.004 + 0.040 * a.sin(), 0.009]
        })
        .collect();
    b.ribbon(INK, &smile, TOP);
    // A flower in a tin, left, and a kite, right.
    b.oblong(CREAM, [-0.530, -0.085], [-0.470, -0.030], MID);
    b.ribbon(
        LEAF,
        &[[-0.500, -0.032, 0.010], [-0.495, 0.036, 0.008]],
        MID,
    );
    for i in 0..6 {
        let a = TAU * i as f32 / 6.0;
        b.fill(
            PINK,
            &ngon(
                6,
                0.018,
                0.0,
                [-0.495 + 0.026 * a.cos(), 0.046 + 0.026 * a.sin()],
            ),
            TOP,
        );
    }
    b.fill(SUN, &ngon(6, 0.014, 0.0, [-0.495, 0.046]), LAST);
    b.fill(
        CREAM,
        &[
            [0.52, 0.076],
            [0.565, 0.022],
            [0.52, -0.052],
            [0.475, 0.022],
        ],
        MID,
    );
    b.fill(RED, &[[0.52, 0.076], [0.565, 0.022], [0.52, 0.022]], TOP);
    b.fill(RED, &[[0.52, -0.052], [0.475, 0.022], [0.52, 0.022]], TOP);
}

/// Her seams, the battens round her nose and what has been patched.
pub(super) fn seams(w: &mut Work, canvas: &Canvas, hull: Coat, wear: WearTier) {
    let k = canvas.k();
    let long = canvas.length();
    let seam = if hull.luma() > 0.12 {
        hull.shade(0.62)
    } else {
        hull.shade(1.9)
    };
    // Down her back and her belly, clear of the bands on her flanks.
    let crown = canvas.facing(0.4 * long, Vec3::Y);
    for off in [0.0f32, 4.2, 11.6] {
        for side in [-1.0f32, 1.0] {
            if off == 0.0 && side < 0.0 {
                continue;
            }
            let turn = crown + side * off;
            canvas.rope(
                w,
                seam,
                [[turn, 0.10 * long], [turn, 0.95 * long]],
                13,
                0.0034 * k,
            );
        }
    }
    for i in 0..12 {
        let turn = canvas.facets() * i as f32 / 12.0;
        canvas.rope(
            w,
            seam,
            [[turn, 0.010 * long], [turn, 0.095 * long]],
            4,
            0.0060 * k,
        );
    }
    let sewn: &[(f32, f32, f32, f32)] = match wear {
        WearTier::Pristine => &[],
        WearTier::Worn => &[(0.66, 1.0, 52.0, 0.2), (0.24, -1.0, 58.0, -0.2)],
        WearTier::Battered => &[
            (0.66, 1.0, 52.0, 0.2),
            (0.24, -1.0, 58.0, -0.2),
            (0.74, -1.0, 30.0, 0.1),
            (0.40, 1.0, 62.0, -0.3),
            (0.15, 1.0, 20.0, 0.25),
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
        b.patch([coat, CREAM.clear_of(coat, INK)], [0.070, 0.055], askew);
    }
    canvas.hang(w);
}
