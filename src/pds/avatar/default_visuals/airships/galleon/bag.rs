//! What is painted on the galleon's gasbag, and the net that holds it.
//!
//! Five worlds sail galleons at home, and each has its own beast or badge
//! ([`World`]): the pirates' octopus lies on her with an arm down either
//! flank for every rope, the fairy tale's bag wears a stag, half moons and a
//! chart of stars, the tournament's a shield and a dagged curtain, the norse
//! one a serpent plaited in itself, and the lacquered one IS a carp, with
//! eyes, gills and scales. Any other theme borrows the nearest.

use std::f32::consts::{PI, TAU};

use bevy::math::Vec3;

use crate::seeded_defaults::avatar::mood::Mood;
use crate::seeded_defaults::{ThemeArchetype, WearTier};

use super::super::super::craftwork::{Coat, Work, along, device, stock};
use super::super::HullPlan;
use super::super::canvas::{Brush, Canvas, Patch, ngon};
use super::super::kit::SkyKit;
use super::{RIG_DEG, RIG_X};

const fn cloth(rgb: [f32; 3]) -> Coat {
    Coat::new(rgb, 0.75)
}

const CORAL: Coat = cloth([0.74, 0.17, 0.05]);
const SHELL: Coat = cloth([0.88, 0.70, 0.48]);
const INK: Coat = cloth([0.035, 0.035, 0.05]);
const MILK: Coat = cloth([0.86, 0.80, 0.66]);
const NIGHT: Coat = cloth([0.05, 0.075, 0.24]);
const GOLD: Coat = cloth([0.82, 0.52, 0.10]);
const GULES: Coat = cloth([0.52, 0.04, 0.035]);
const OCHRE: Coat = cloth([0.78, 0.44, 0.09]);
const VERMILION: Coat = cloth([0.72, 0.085, 0.03]);

/// Whose ship she is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum World {
    Pirate,
    Fable,
    Joust,
    Fjord,
    Lacquer,
}

impl World {
    pub(super) fn of(kit: &SkyKit) -> Self {
        match (kit.style, kit.mood) {
            (ThemeArchetype::Fantasy, _) => Self::Fable,
            (ThemeArchetype::FeudalJapan, _) => Self::Lacquer,
            (_, Mood::Buccaneer | Mood::Grubby | Mood::Working | Mood::Coastal) => Self::Pirate,
            (_, Mood::NorseFey) => Self::Fjord,
            (_, Mood::Martial | Mood::Agrarian | Mood::Regal) => Self::Joust,
            (_, Mood::Historic) => Self::Lacquer,
            (_, Mood::Sepulchral | Mood::Neon | Mood::Steam) => Self::Fable,
        }
    }

    /// A strong colour and a light one, for what is hung about her decks.
    pub(super) fn pair(self) -> [Coat; 2] {
        match self {
            Self::Pirate => [CORAL, SHELL],
            Self::Fable => [NIGHT, GOLD],
            Self::Joust => [GULES, GOLD],
            Self::Fjord => [GULES, MILK],
            Self::Lacquer => [VERMILION, MILK],
        }
    }
}

/// Everything painted on her bag, whose own colour is `bag`. The drawings
/// that would grow past what one grammar may hold come in two.
pub(super) fn paint(canvas: &Canvas, kit: &SkyKit, bag: Coat, wear: WearTier) -> Vec<Work> {
    let mut works = match World::of(kit) {
        World::Pirate => octopus(canvas, bag),
        World::Fable => heavens(canvas, bag),
        World::Joust => tournament(canvas, kit, bag),
        World::Fjord => serpent(canvas, bag),
        World::Lacquer => carp(canvas, bag),
    };
    patches(canvas, bag, wear);
    works.push(taken(canvas));
    works
}

/// What has been painted so far, as a drawing.
fn taken(canvas: &Canvas) -> Work {
    let mut w = Work::new();
    canvas.hang(&mut w);
    w
}

/// A brush on her back at the share `x` of the skin: a figure's X ahead, its
/// Y to her left.
fn back(canvas: &Canvas, x: f32) -> Brush<'_> {
    let run = x * canvas.length();
    let crown = canvas.facing(run, Vec3::Y);
    Brush {
        canvas,
        patch: canvas.patch([crown, run], Vec3::X),
    }
}

/// The same as far from there as `off` says, ahead and to her left.
fn back_at(canvas: &Canvas, x: f32, off: [f32; 2]) -> Brush<'_> {
    let from = back(canvas, x).patch;
    let to = from.on(off.map(|v| v * canvas.k()));
    Brush {
        canvas,
        patch: canvas.patch(to.to_array(), Vec3::X),
    }
}

/// A brush on her flank to `side`, looking `up` degrees over the horizon, at
/// the share `x` of the skin: a figure's Y up.
fn flank(canvas: &Canvas, x: f32, side: f32, up: f32) -> Brush<'_> {
    let run = x * canvas.length();
    let (s, c) = up.to_radians().sin_cos();
    let turn = canvas.facing(run, Vec3::new(side * c, s, 0.0));
    Brush {
        canvas,
        patch: canvas.patch([turn, run], Vec3::Y),
    }
}

/// An octopus asleep on her back, its arms down her flanks.
fn octopus(canvas: &Canvas, bag: Coat) -> Vec<Work> {
    let skin = CORAL.clear_of(bag, SHELL);
    let b = back(canvas, 0.40);
    // Its mantle lies aft, a little to one side.
    let oval = |n: usize, [x, y]: [f32; 2], [rx, ry]: [f32; 2]| -> Vec<[f32; 2]> {
        ngon(n, 1.0, 0.0, [0.0; 2])
            .into_iter()
            .map(|[u, v]| [x + u * rx, y + v * ry])
            .collect()
    };
    let table = Canvas::table(canvas.k());
    let suckers = [0.018f32, 0.014, 0.010].map(|r| {
        let t = Brush::at_table(&table);
        t.fill(SHELL.clear_of(skin, INK), &ngon(6, r, 0.0, [0.0; 2]), 1);
        let mut one = Work::new();
        table.hang(&mut one);
        one
    });
    for side in [-1.0f32, 1.0] {
        for i in 0..4 {
            let f = i as f32;
            let reach = [0.62, 0.76, 0.80, 0.66][i];
            let path: Vec<[f32; 3]> = (0..=8)
                .map(|j| {
                    let t = j as f32 / 8.0;
                    let x = 0.13 - 0.085 * f
                        + (0.42 - 0.30 * f) * t.powf(0.8)
                        + 0.055 * (t * 8.0 + f * 1.9).sin() * t.sqrt();
                    // The tip curls up again.
                    let curl = if t > 0.8 { (t - 0.8) * 0.9 } else { 0.0 };
                    let y = 0.07 + reach * t.powf(0.9) - curl;
                    [x, side * y, 0.082 * (1.0 - t) + 0.020]
                })
                .collect();
            b.ribbon(skin, &path, 0);
            for (j, sucker) in [2usize, 4, 6].into_iter().zip(&suckers) {
                b.sew(sucker, 0.010, [path[j][0], path[j][1]]);
            }
        }
    }
    let arms = taken(canvas);
    b.fill(skin, &oval(14, [-0.24, 0.0], [0.27, 0.175]), 1);
    b.fill(skin, &oval(12, [0.02, 0.0], [0.155, 0.150]), 1);
    // Spots on the mantle, two wide eyes that look ahead.
    for ([x, y], r) in [
        ([-0.36, 0.05], 0.034),
        ([-0.27, -0.07], 0.042),
        ([-0.20, 0.08], 0.026),
    ] {
        b.fill(SHELL.clear_of(skin, INK), &ngon(7, r, 0.0, [x, y]), 2);
    }
    for side in [-1.0f32, 1.0] {
        let at = [0.075, side * 0.098];
        b.fill(MILK, &ngon(10, 0.056, 0.0, at), 2);
        b.fill(INK, &oval(8, [0.092, side * 0.098], [0.022, 0.036]), 3);
    }
    vec![arms, taken(canvas)]
}

/// A golden stag in a roundel between two faces of the moon, and a chart of
/// stars over her back.
fn heavens(canvas: &Canvas, bag: Coat) -> Vec<Work> {
    let night = NIGHT.clear_of(bag, MILK);
    let star = GOLD.clear_of(night, NIGHT);
    let [b, other] = [1.0f32, -1.0].map(|side| flank(canvas, 0.44, side, 14.0));
    b.fill(star, &ngon(18, 0.262, 0.0, [0.0; 2]), 0);
    b.fill(night, &ngon(18, 0.238, 0.0, [0.0; 2]), 1);
    b.figure(Mood::NorseFey, star, 0.200, [0.0; 2], 2);
    // The half moons fore and aft.
    for (x, way) in [(0.18f32, 1.0f32), (0.70, -1.0)] {
        let b = flank(canvas, x, 1.0, 14.0);
        b.fill(night, &ngon(12, 0.085, 0.0, [0.0; 2]), 0);
        let half: Vec<[f32; 2]> = (0..=6)
            .map(|i| {
                let a = way * (PI * i as f32 / 6.0 - PI / 2.0);
                [0.068 * a.cos() * way, 0.068 * a.sin() * way]
            })
            .collect();
        b.fill(star, &half, 1);
    }
    let mut works = canvas.hang_twice(&b.patch, canvas, &other.patch, 1);
    // The chart: stars by pairs, a thread between them.
    let mut sky = Work::new();
    let w = &mut sky;
    let b = back(canvas, 0.45);
    let ink = NIGHT.clear_of(bag, GOLD);
    let chart: [[f32; 3]; 13] = [
        [0.98, 0.16, 0.056],
        [0.78, -0.02, 0.056],
        [0.56, 0.14, 0.056],
        [0.36, -0.10, 0.078],
        [0.14, 0.05, 0.056],
        [-0.02, -0.17, 0.056],
        [-0.22, 0.12, 0.078],
        [-0.42, -0.06, 0.056],
        [-0.62, 0.10, 0.056],
        [-0.84, -0.04, 0.056],
        [0.40, 0.28, 0.044],
        [-0.18, 0.30, 0.044],
        [-0.50, -0.24, 0.044],
    ];
    let threads: [[usize; 2]; 12] = [
        [0, 1],
        [1, 2],
        [2, 3],
        [3, 4],
        [4, 5],
        [4, 6],
        [6, 7],
        [7, 8],
        [8, 9],
        [2, 10],
        [6, 11],
        [7, 12],
    ];
    // The threads are cords, and every star is one of three sizes.
    let k = canvas.k();
    for ends in threads {
        let ends = ends.map(|i| {
            let [x, y, _] = chart[i];
            b.patch.on([x * k, y * k]).to_array()
        });
        canvas.rope(w, ink, ends, 5, 0.0045 * k);
    }
    let table = Canvas::table(k);
    for r in [0.078, 0.056, 0.044] {
        let star = Brush::at_table(&table);
        star.star([ink; 2], [5, 1], [r, r * 0.42], [0.0; 2]);
        let mut one = Work::new();
        table.hang(&mut one);
        let places: Vec<Patch> = chart
            .iter()
            .filter(|star| star[2] == r)
            .map(|&[x, y, _]| back_at(canvas, 0.45, [x, y]).patch)
            .collect();
        canvas.stamp(w, &one, [r * 0.6 * k; 2], &places);
    }
    works.push(sky);
    works
}

/// A shield on either flank, lozenges down her back and a dagged curtain
/// along the ropes.
fn tournament(canvas: &Canvas, kit: &SkyKit, bag: Coat) -> Vec<Work> {
    let coats = [GULES.clear_of(bag, MILK), GOLD.clear_of(bag, NIGHT)];
    let [a, b_] = coats;
    let [b, other] = [1.0f32, -1.0].map(|side| flank(canvas, 0.45, side, 14.0));
    let shield = |k: f32| -> Vec<[f32; 2]> {
        [
            [-0.215, 0.25],
            [0.215, 0.25],
            [0.215, 0.0],
            [0.150, -0.17],
            [0.0, -0.29],
            [-0.150, -0.17],
            [-0.215, 0.0],
        ]
        .map(|p| p.map(|v| v * k))
        .to_vec()
    };
    b.fill(b_, &shield(1.0), 0);
    let half = |s: f32| -> Vec<[f32; 2]> {
        shield(0.88)
            .iter()
            .map(|p| [p[0].max(0.0) * s, p[1]])
            .collect()
    };
    b.fill(a, &half(-1.0), 1);
    b.fill(MILK.clear_of(a, NIGHT), &half(1.0), 1);
    b.figure(
        kit.mood,
        device::worn(kit.mood, b_, MILK),
        0.135,
        [0.0, 0.015],
        2,
    );
    let mut works = canvas.hang_twice(&b.patch, canvas, &other.patch, 1);
    let mut cloths = Work::new();
    let w = &mut cloths;
    // The curtain where her ropes are made fast, and lozenges down her back:
    // each is cut once and sewn on many times.
    let table = Canvas::table(canvas.k());
    let b = Brush::at_table(&table);
    for (i, coat) in coats.into_iter().enumerate() {
        b.fill(
            coat,
            &[
                [-0.070, 0.045],
                [0.070, 0.045],
                [0.070, 0.0],
                [0.0, -0.115],
                [-0.070, 0.0],
            ],
            0,
        );
        let mut pennon = Work::new();
        table.hang(&mut pennon);
        let places: Vec<Patch> = (i..18)
            .step_by(2)
            .flat_map(|n| {
                let x = 0.10 + 0.76 * n as f32 / 17.0;
                [-1.0, 1.0].map(|side| flank(canvas, x, side, RIG_DEG + 8.0).patch)
            })
            .collect();
        canvas.stamp(w, &pennon, [0.070, 0.045].map(|v| v * canvas.k()), &places);
        b.fill(
            coat,
            &[[-0.13, 0.0], [0.0, -0.115], [0.13, 0.0], [0.0, 0.115]],
            0,
        );
        let mut lozenge = Work::new();
        table.hang(&mut lozenge);
        let places: Vec<Patch> = (1 - i..9)
            .step_by(2)
            .map(|n| back(canvas, 0.14 + 0.085 * n as f32).patch)
            .collect();
        canvas.stamp(w, &lozenge, [0.065, 0.060].map(|v| v * canvas.k()), &places);
    }
    works.push(cloths);
    works
}

/// A serpent along either flank, plaited in its own tail.
fn serpent(canvas: &Canvas, bag: Coat) -> Vec<Work> {
    let body = OCHRE.clear_of(bag, MILK);
    let edge = INK.clear_of(bag, MILK);
    let [b, other] = [1.0f32, -1.0].map(|side| flank(canvas, 0.46, side, 16.0));
    // Ahead is left on her starboard side as a stranger sees it. To port it
    // swims the other way: it has all the world to go round.
    let f = -1.0f32;
    let wave = |phase: f32, from: f32, to: f32, n: usize| -> Vec<[f32; 3]> {
        (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let x = from + (to - from) * t;
                let tall = 0.105 * (1.0 - 0.45 * t);
                [
                    f * x,
                    tall * (TAU * (0.86 - x) / 0.50 + phase).sin(),
                    0.052 * (1.0 - 0.55 * t),
                ]
            })
            .collect()
    };
    let wide = |path: &[[f32; 3]]| -> Vec<[f32; 3]> {
        path.iter().map(|p| [p[0], p[1], p[2] + 0.026]).collect()
    };
    let (first, second) = (wave(0.0, 0.86, -0.80, 21), wave(PI, 0.80, -0.75, 19));
    b.ribbon(edge, &wide(&first), 0);
    b.ribbon(body, &first, 1);
    b.ribbon(edge, &wide(&second), 2);
    b.ribbon(body, &second, 3);
    // The head: a long jaw open ahead, an eye, a crest.
    let at = |x: f32, y: f32| [f * (0.86 + x), y];
    b.fill(
        edge,
        &[
            at(-0.05, -0.052),
            at(0.10, -0.062),
            at(0.16, 0.0),
            at(0.09, 0.075),
            at(-0.05, 0.052),
        ],
        2,
    );
    b.fill(
        body,
        &[
            at(0.02, 0.0),
            at(0.19, 0.020),
            at(0.17, 0.062),
            at(0.06, 0.066),
            at(-0.04, 0.036),
        ],
        3,
    );
    b.fill(
        body,
        &[
            at(-0.04, -0.036),
            at(0.05, -0.056),
            at(0.165, -0.058),
            at(0.03, 0.002),
        ],
        3,
    );
    b.fill(edge, &ngon(6, 0.013, 0.0, at(0.065, 0.040)), 3);
    b.fill(
        body,
        &[at(-0.02, 0.050), at(-0.12, 0.115), at(-0.07, 0.036)],
        3,
    );
    canvas.hang_twice(&b.patch, canvas, &other.patch, 2)
}

/// The bag as a carp, like the ones that fly over every roof in May.
fn carp(canvas: &Canvas, bag: Coat) -> Vec<Work> {
    let mut w = Work::new();
    let line = MILK.clear_of(bag, INK);
    let red = VERMILION.clear_of(bag, MILK);
    let long = canvas.length();
    // Scales in rows, each one an arc open to the head.
    for row in 0..8 {
        let run = (0.34 + 0.062 * row as f32) * long;
        let facet = canvas.radius(run) * TAU / canvas.facets();
        let turn = if row % 2 == 0 { 0.0 } else { 2.0 };
        let half = 2.0 * facet / canvas.k();
        let deep = 0.062 * long / canvas.k() * 1.05;
        let crown = canvas.facing(run, Vec3::Y);
        let b = Brush {
            canvas,
            patch: canvas.patch([crown + turn, run], Vec3::X),
        };
        let arc: Vec<[f32; 2]> = (0..=6)
            .map(|i| {
                let a = PI * i as f32 / 6.0;
                [-deep * a.sin(), half * a.cos()]
            })
            .collect();
        let mut one = Work::new();
        b.cord(&mut one, line, &arc, 0.0085);
        w.dialled(&one, 8);
    }
    // Red cloths on its back, laid under the scales' own lines.
    for (x, blots) in [
        (
            0.36,
            [
                [0.20, -0.02],
                [0.10, -0.20],
                [-0.14, -0.16],
                [-0.24, 0.05],
                [-0.06, 0.20],
                [0.14, 0.15],
            ],
        ),
        (
            0.62,
            [
                [0.18, 0.05],
                [0.08, -0.13],
                [-0.13, -0.17],
                [-0.22, -0.02],
                [-0.10, 0.13],
                [0.09, 0.16],
            ],
        ),
        (
            0.83,
            [
                [0.10, 0.0],
                [0.05, -0.09],
                [-0.09, -0.08],
                [-0.13, 0.0],
                [-0.08, 0.08],
                [0.05, 0.09],
            ],
        ),
    ] {
        let b = back(canvas, x);
        b.fill(red, &blots, 1);
    }
    canvas.hang(&mut w);
    // Its eyes are bosses let into the bag, and bulge.
    let k = canvas.k();
    let table = Canvas::table(k);
    let b = Brush::at_table(&table);
    b.fill(INK, &ngon(12, 0.052, 0.0, [0.0; 2]), 1);
    b.fill(MILK, &ngon(6, 0.015, 0.0, [0.0, 0.026]), 2);
    let mut eye = Work::new();
    table.hang(&mut eye);
    for (coat, r, high) in [(line, 0.098f32, 0.004f32), (GOLD, 0.080, 0.010)] {
        let deep = 0.050;
        let middle = [0.0, 0.0, (high - deep / 2.0) * k];
        eye.drum(coat, [r * k, deep * k], middle, along(Vec3::Z), 0.0);
    }
    let eyes = [-1.0f32, 1.0].map(|side| flank(canvas, 0.145, side, 30.0).patch);
    canvas.stamp(&mut w, &eye, [0.0; 2], &eyes);
    // Its gills and its breast fins.
    for side in [-1.0f32, 1.0] {
        let b = flank(canvas, 0.28, side, 8.0);
        let gill: Vec<[f32; 3]> = (0..=8)
            .map(|i| {
                let a = (i as f32 / 8.0 - 0.5) * 2.2;
                [side * (0.13 * a.cos() - 0.09), 0.40 * a.sin(), 0.040]
            })
            .collect();
        b.ribbon(red, &gill, 1);
        // The breast fin, spread behind the gill.
        let b = flank(canvas, 0.36, side, -8.0);
        for (i, a) in [-0.62f32, -0.30, 0.02, 0.34].into_iter().enumerate() {
            let long = [0.20, 0.26, 0.28, 0.24][i];
            let [dx, dy] = [side * a.cos(), a.sin() - 0.12];
            let coat = [red, line][i % 2];
            let n = [-dy * 0.052, dx * 0.052];
            b.fill(
                coat,
                &[
                    [0.0, 0.0],
                    [dx * long * 0.7 + n[0], dy * long * 0.7 + n[1]],
                    [dx * long, dy * long],
                    [dx * long * 0.7 - n[0], dy * long * 0.7 - n[1]],
                ],
                1 + i % 2,
            );
        }
    }
    vec![w]
}

/// Her net: a hoop of rope over the bag from every pair of shrouds, and a
/// rope along each flank that the hoops are seized to.
pub(super) fn net(w: &mut Work, canvas: &Canvas, plan: &HullPlan) {
    let k = canvas.k();
    let share = |x: f32| canvas.run_at(|p| plan.z(x) - p.z);
    let (low, high) = (RIG_DEG.to_radians(), PI - RIG_DEG.to_radians());
    for x in RIG_X {
        let run = share(x);
        let crown = canvas.facing(run, Vec3::Y);
        let half = (high - low) / 2.0 / TAU * canvas.facets();
        canvas.arch(w, stock::HEMP, [crown, half, run], 12, 0.0055 * k);
    }
    for a in [low, high] {
        let way = Vec3::new(a.cos(), a.sin(), 0.0);
        let runs = [share(RIG_X[0]) - 0.02 * k, share(RIG_X[4]) + 0.02 * k];
        let turns = runs.map(|r| canvas.facing(r, way));
        canvas.rope(
            w,
            stock::HEMP,
            [[turns[0], runs[0]], [turns[1], runs[1]]],
            14,
            0.0075 * k,
        );
    }
}

/// The patches of a bag that has seen weather, sewn on with big stitches.
fn patches(canvas: &Canvas, bag: Coat, wear: WearTier) {
    const SEWN: [(f32, f32, f32, f32); 5] = [
        (0.70, 1.0, 22.0, 0.20),
        (0.24, -1.0, 40.0, -0.25),
        (0.74, -1.0, -6.0, 0.15),
        (0.20, 1.0, 4.0, 0.30),
        (0.58, 1.0, 52.0, -0.15),
    ];
    let n = match wear {
        WearTier::Pristine => 0,
        WearTier::Worn => 2,
        WearTier::Battered => 5,
    };
    let coat = if bag.luma() > 0.25 {
        bag.shade(0.55)
    } else {
        OCHRE.shade(0.8)
    };
    let thread = MILK.clear_of(coat, INK);
    for (x, side, up, askew) in SEWN.into_iter().take(n) {
        flank(canvas, x, side, up).patch([coat, thread], [0.075, 0.060], askew);
    }
}
