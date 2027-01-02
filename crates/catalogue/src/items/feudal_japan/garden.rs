//! What grows and stands in a garden (#972): pines pruned into clouds,
//! cherries in bloom, red maples, wisteria, bamboo; rocks and moss; carp;
//! and the lanterns, of stone and of paper.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::util::{
    bind, blade, blob_ellipsoid, blob_group, boss, carried, cushion, cut_round, drum, firm,
    id_quat, jitter, limb, plus, prim, quat_mul, quat_x, quat_y, quat_z, round, slab, thrown,
    tipped, turned, turns,
};
use crate::making::light::{Lamp, lit};
use crate::pds::{Fp3, Generator};

use super::coats::Coat;
use super::joinery::grown_boxes;
use super::roofs::{bar, motif, sheet};

/// The trees of the four seasons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Tree {
    /// Clouds of needles on a bent trunk.
    Pine,
    /// Round heads of blossom.
    Cherry,
    /// Flat layers of red leaves.
    Maple,
}

/// A limb that leaves the trunk at a station and carries a head of leaves
/// `wide` across at its end.
pub(in crate::items) struct Bough {
    pub on: usize,
    pub to: [f32; 3],
    pub wide: f32,
}

impl Tree {
    /// The shade and the light of its leaves, and how flat a head is.
    fn leaves(self) -> ([Coat; 2], f32) {
        match self {
            Tree::Pine => ([Coat::Pine, Coat::PineLight], 0.17),
            Tree::Cherry => ([Coat::Cherry, Coat::CherryLight], 0.30),
            Tree::Maple => ([Coat::MapleDeep, Coat::Maple], 0.19),
        }
    }

    /// A tree of this kind on a trunk of its own, `stations` from the ground
    /// up, with its `boughs`.
    pub fn grown(self, stations: &[[f32; 4]], boughs: &[Bough], salt: usize) -> Vec<Generator> {
        let ([shade, light], flat) = self.leaves();
        let mut parts = vec![limb(stations, [9, 3], Coat::Bark)];
        let mut limbs = Vec::new();
        for (i, bough) in boughs.iter().enumerate() {
            let [x, y, z, thick] = stations[bough.on];
            let [tx, ty, tz] = bough.to;
            let sag = 0.10 * (tx - x).hypot(tz - z);
            let middle = [
                x + (tx - x) * 0.55,
                y + (ty - y) * 0.35 - sag * 0.3,
                z + (tz - z) * 0.55,
                thick * 0.5,
            ];
            let tip = [tx, ty, tz, (thick * 0.28).max(0.012)];
            for run in [[[x, y, z, thick * 0.75], middle], [middle, tip]] {
                limbs.push(limb(&run, [6, 2], Coat::Bark));
            }
            let up = bough.wide * flat;
            let coat = match self {
                Tree::Pine => shade,
                _ if i % 2 == 0 => light,
                _ => shade,
            };
            let tufts = if self == Tree::Cherry { 10 } else { 0 };
            parts.push(cloud(
                [tx, ty + up * 0.5, tz],
                [bough.wide, up],
                salt + i,
                coat,
                tufts,
            ));
            // Loose leaves round the rim, or a crown is a smooth lump.
            if self == Tree::Maple {
                let other = if coat == light { shade } else { light };
                let at = [tx, ty + up * 0.5, tz];
                limbs.extend(sprays(at, [bough.wide, up], salt + 7 * i, [other, coat]));
            }
            // The light falls on the top of most clouds.
            if self != Tree::Cherry && i % 3 < 2 {
                let coat = if coat == light { Coat::Maple } else { light };
                let shift = [
                    0.06 * jitter(i, salt),
                    up * 1.12,
                    0.06 * jitter(i, salt + 1),
                ];
                let half = [bough.wide * 0.31, up * 0.52, bough.wide * 0.27];
                parts.push(boss(half, [7, 12], plus([tx, ty, tz], shift), coat));
            }
        }
        parts.extend(bind(limbs));
        parts
    }

    /// The usual shape of this kind, `size` 1 about four metres high, its
    /// foot at `at`, turned by `turn`.
    pub fn planted(self, at: [f32; 3], turn: f32, size: f32, salt: usize) -> Vec<Generator> {
        let bough = |on, to, wide| Bough { on, to, wide };
        let parts = match self {
            Tree::Pine => self.grown(
                &[
                    [0.0, -0.15, 0.0, 0.23],
                    [0.10, 0.45, 0.02, 0.17],
                    [0.42, 1.05, 0.06, 0.145],
                    [0.34, 1.75, 0.02, 0.115],
                    [-0.12, 2.40, -0.04, 0.09],
                    [-0.10, 3.10, 0.0, 0.06],
                    [0.10, 3.55, 0.0, 0.03],
                ],
                &[
                    bough(2, [1.45, 1.35, 0.10], 1.35),
                    bough(3, [-0.75, 1.95, 0.45], 1.20),
                    bough(3, [0.95, 2.25, -0.55], 1.10),
                    bough(4, [-1.10, 2.75, -0.30], 1.15),
                    bough(5, [0.70, 3.20, 0.30], 0.95),
                    bough(6, [0.05, 3.70, 0.0], 0.95),
                ],
                salt,
            ),
            Tree::Cherry => self.grown(
                &[
                    [0.0, -0.15, 0.0, 0.22],
                    [0.08, 0.60, 0.04, 0.165],
                    [-0.06, 1.25, 0.05, 0.14],
                    [0.10, 1.90, 0.0, 0.10],
                    [0.06, 2.70, 0.02, 0.05],
                ],
                &[
                    bough(2, [-1.25, 2.20, 0.25], 1.70),
                    bough(3, [1.30, 2.35, -0.15], 1.75),
                    bough(3, [-0.20, 2.45, -1.10], 1.45),
                    bough(3, [0.30, 2.40, 1.10], 1.50),
                    bough(4, [0.0, 3.10, 0.0], 1.85),
                ],
                salt,
            ),
            Tree::Maple => self.grown(
                &[
                    [0.0, -0.15, 0.0, 0.17],
                    [-0.10, 0.60, 0.02, 0.125],
                    [0.08, 1.25, 0.0, 0.10],
                    [0.02, 1.95, 0.04, 0.075],
                    [0.16, 2.75, 0.0, 0.035],
                ],
                &[
                    bough(1, [-1.20, 1.35, 0.20], 1.35),
                    bough(2, [1.25, 1.75, -0.10], 1.55),
                    bough(3, [-0.90, 2.25, -0.40], 1.45),
                    bough(3, [0.55, 2.35, 0.75], 1.30),
                    bough(4, [0.15, 2.95, -0.05], 1.40),
                ],
                salt,
            ),
        };
        carried(parts, at, quat_y(turn), size)
    }
}

/// A head of leaves: lumps melted into one flat cloud, `wide` across and
/// `high` to its middle.
pub(super) fn head(at: [f32; 3], [wide, high]: [f32; 2], salt: usize, coat: Coat) -> Generator {
    cloud(at, [wide, high], salt, coat, 0)
}

/// A [`head`] with `tufts` small lumps standing out of it, which break its
/// outline.
fn cloud(at: [f32; 3], [wide, high]: [f32; 2], salt: usize, coat: Coat, tufts: usize) -> Generator {
    let mut lumps = vec![blob_ellipsoid(
        [0.0, high * 0.12, 0.0],
        [wide * 0.34, high, wide * 0.31],
        0.05,
    )];
    for (i, turn) in turns(5) {
        let turn = turn + 0.35 * jitter(i, salt);
        let r = wide * (0.185 + 0.035 * jitter(i, salt + 2));
        let at = round(turn, wide * 0.31, high * 0.16 * jitter(i, salt + 4));
        lumps.push(blob_ellipsoid(at, [r, high * 0.80, r], wide * 0.045));
    }
    for (i, turn) in turns(tufts) {
        let turn = turn + 0.5 * jitter(i, salt + 6);
        let over = 0.42 + 0.72 * jitter(i, salt + 7);
        let r = wide * (0.142 + 0.028 * jitter(i, salt + 8));
        let at = round(turn, wide * 0.38 * over.cos(), high * 0.84 * over.sin());
        lumps.push(blob_ellipsoid(at, [r, r * 0.82, r], wide * 0.018));
    }
    let fine = if tufts > 0 { 30 } else { 20 };
    prim(blob_group(lumps, fine, coat.into()), at, id_quat())
}

/// Ragged sprays of maple leaves round the rim of a head at `at`, `wide`
/// across and `up` high to its middle, drooping outwards.
fn sprays(at: [f32; 3], [wide, up]: [f32; 2], salt: usize, coats: [Coat; 2]) -> Vec<Generator> {
    // Few sizes, so that equal sprays are written once.
    let s = (wide * 4.6).round() / 10.0;
    let outline: Vec<[f32; 2]> = (0..18)
        .map(|i| {
            let r = match i % 2 {
                0 => 0.50 + 0.10 * jitter(i, 5),
                _ => 0.27 + 0.07 * jitter(i, 6),
            };
            let turn = TAU * i as f32 / 18.0;
            [s * r * turn.cos(), s * r * turn.sin()]
        })
        .collect();
    turns(6)
        .map(|(i, turn)| {
            let turn = turn + 0.30 * jitter(i, salt + 8);
            let on = round(
                turn,
                wide * (0.37 + 0.03 * jitter(i, salt + 9)),
                up * (0.08 + 0.36 * jitter(i, salt + 10)),
            );
            let droop = 0.42 + 0.34 * jitter(i, salt + 11);
            let mut spray = tipped(
                sheet(&outline, coats[i % 2]),
                quat_mul(quat_y(FRAC_PI_2 - turn), quat_x(FRAC_PI_2 + droop)),
            );
            spray.transform.translation = Fp3(plus(at, on));
            spray
        })
        .collect()
}

/// Drooping clusters of wisteria at `spots`, each `[x, y, z, long]` from
/// where it hangs, paler towards the tip.
pub(super) fn racemes(spots: &[[f32; 4]]) -> Vec<Generator> {
    let all = spots
        .iter()
        .enumerate()
        .flat_map(|(i, &[x, y, z, long])| {
            // Three lengths, so that equal ones are written once.
            let long = (long * 6.0).round().max(1.0) / 6.0;
            carried(vec![raceme(long)], [x, y, z], quat_y(0.7 * i as f32), 1.0)
        })
        .collect();
    bind(all)
}

/// One cluster, `long`, hanging from the origin.
fn raceme(long: f32) -> Generator {
    let wide = 0.24 * long.min(0.7) + 0.02;
    let rules = [
        "Lot-->Size(3,1,1) Split(X){1:A|1:B|1:C}".to_string(),
        format!(
            "A-->Rotate(0,1,0,0) Mat(\"Deep\") D({wide},0,{},0.45)",
            0.42 * long
        ),
        format!(
            "B-->Translate(-1,0,0) Rotate(0,1,0,0) Mat(\"Deep\") D({},{},{},0.5)",
            0.76 * wide,
            0.34 * long,
            0.36 * long
        ),
        format!(
            "C-->Translate(-2,0,0) Rotate(0,1,0,0) Mat(\"Pale\") D({},{},{},0.85)",
            0.52 * wide,
            0.60 * long,
            0.40 * long
        ),
        "D(w,y,h,k)-->Translate(-w/2,y,-w/2) Size(w,h,w) Taper(k) I(\"Bar\")".to_string(),
    ];
    let coats = [("Deep", Coat::Wisteria), ("Pale", Coat::WisteriaLight)];
    motif(&rules.join("\n"), &coats, [0.2, long, 0.2])
}

/// A cane of bamboo from `foot`, `tall` and `r` thick, with its knots,
/// leaning by `lean` radians along `turn`.
pub(super) fn cane(
    foot: [f32; 3],
    tall: f32,
    r: f32,
    [lean, turn]: [f32; 2],
    coat: Coat,
) -> Generator {
    let knots = (tall / 0.42).round().clamp(2.0, 5.0) as usize;
    let mut outline = vec![(0.0, 0.0), (r, 0.0)];
    for k in 1..=knots {
        let y = tall * k as f32 / (knots as f32 + 0.35);
        let r = r * (1.0 - 0.10 * k as f32 / knots as f32);
        outline.extend([(r * 0.96, y - 0.02), (r * 1.16, y), (r * 0.96, y + 0.02)]);
    }
    outline.extend([(r * 0.88, tall), (0.0, tall)]);
    tipped(
        cut_round(&outline, 8, foot, coat),
        quat_mul(quat_y(-turn), quat_z(-lean)),
    )
}

/// A rock with a flat foot, `half` its half sides, its middle at `at`.
pub(in crate::items) fn rock(at: [f32; 3], half: [f32; 3], turn: f32, coat: Coat) -> Generator {
    tipped(cushion(half, [0.75, 0.62], [7, 11], at, coat), quat_y(turn))
}

/// A flat stone to step on, its top at `top`.
pub(super) fn stepping_stone([x, z]: [f32; 2], r: f32, top: f32, salt: usize) -> Generator {
    let half = [
        r * (1.0 + 0.16 * jitter(salt, 1)),
        0.16,
        r * (0.84 + 0.14 * jitter(salt, 2)),
    ];
    let turn = 1.6 * jitter(salt, 3);
    firm(tipped(
        cushion(
            half,
            [0.28, 0.72],
            [6, 14],
            [x, top - 0.16, z],
            Coat::Granite,
        ),
        quat_y(turn),
    ))
}

/// A carp at the water's face: it looks along `turn`, `long` from nose to
/// tail. Its back stands out of the water, its patches by `kind`.
pub(super) fn carp(at: [f32; 3], turn: f32, long: f32, kind: usize) -> Vec<Generator> {
    let [skin, patch] = [
        [Coat::White, Coat::KoiOrange],
        [Coat::KoiOrange, Coat::White],
        [Coat::White, Coat::Black],
        [Coat::Gold, Coat::KoiOrange],
    ][kind % 4];
    // The spine lies in a curve, the nose along +X.
    let bend =
        |x: f32| 0.55 * (x + 0.08) * (x + 0.08) * if kind.is_multiple_of(2) { 1.0 } else { -1.0 };
    let thick = |x: f32| match x {
        x if x > 0.38 => 0.042,
        x if x > 0.26 => 0.082,
        x if x > 0.0 => 0.110,
        x if x > -0.22 => 0.088,
        x if x > -0.36 => 0.050,
        _ => 0.028,
    };
    let stations: Vec<[f32; 4]> = [0.44, 0.34, 0.16, -0.06, -0.26, -0.42]
        .iter()
        .map(|&x| [x, 0.0, bend(x), thick(x)])
        .collect();
    let mut parts = vec![limb(&stations, [10, 3], skin)];
    for (x, r) in [(0.27, 0.075), (0.03, 0.115), (-0.21, 0.085)] {
        let z = bend(x) + 0.02;
        parts.push(boss([r, 0.045, r * 0.72], [5, 10], [x, 0.072, z], patch));
    }
    let tail = bend(-0.42);
    for e in [-1.0, 1.0] {
        let run = [[0.0, 0.0, 0.016], [0.10, 0.015, 0.018], [0.24, 0.02, 0.003]];
        let mut fin = blade(PI + 0.42 * e, &run, 3.2, [6, 2], skin.into());
        fin.transform.translation = Fp3([-0.40, 0.01, tail]);
        parts.push(fin);
        let run = [[0.0, 0.0, 0.012], [0.09, 0.012, 0.016], [0.17, 0.01, 0.003]];
        let mut fin = blade(e * 1.95, &run, 3.4, [6, 2], skin.into());
        fin.transform.translation = Fp3([0.20, 0.02, bend(0.20) + e * 0.07]);
        parts.push(fin);
    }
    // A blade's +Z is the turn's sine: the whole fish turns the other way.
    carried(parts, at, quat_y(-turn), long / 0.9)
}

/// A white crane standing in its thoughts: it looks along +X turned by
/// `turn`, `high` to its crown.
pub(super) fn crane(at: [f32; 3], turn: f32, high: f32) -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [-0.36, 0.60, 0.0, 0.020],
                [-0.18, 0.66, 0.0, 0.095],
                [0.04, 0.70, 0.0, 0.125],
                [0.20, 0.76, 0.0, 0.075],
                [0.27, 0.86, 0.0, 0.038],
            ],
            [10, 3],
            Coat::White,
        ),
        // The neck in its bend, black, the head white again.
        limb(
            &[
                [0.25, 0.84, 0.0, 0.040],
                [0.31, 0.96, 0.0, 0.030],
                [0.24, 1.10, 0.0, 0.028],
                [0.26, 1.22, 0.0, 0.032],
            ],
            [8, 3],
            Coat::Black,
        ),
        boss(
            [0.052, 0.040, 0.036],
            [6, 10],
            [0.285, 1.245, 0.0],
            Coat::White,
        ),
        boss(
            [0.028, 0.018, 0.022],
            [5, 8],
            [0.285, 1.282, 0.0],
            Coat::Vermilion,
        ),
        limb(
            &[[0.32, 1.245, 0.0, 0.016], [0.48, 1.215, 0.0, 0.010]],
            [6, 2],
            Coat::OldBamboo,
        ),
        // The dark plumes that fall over its tail.
        limb(
            &[
                [-0.12, 0.70, 0.0, 0.050],
                [-0.32, 0.64, 0.0, 0.070],
                [-0.46, 0.46, 0.0, 0.012],
            ],
            [8, 3],
            Coat::Black,
        ),
        limb(
            &[[0.02, 0.60, 0.035, 0.018], [0.03, 0.0, 0.035, 0.013]],
            [6, 2],
            Coat::Iron,
        ),
    ];
    // The other leg is drawn up.
    parts.push(limb(
        &[
            [0.02, 0.60, -0.035, 0.018],
            [0.12, 0.40, -0.035, 0.013],
            [-0.06, 0.36, -0.035, 0.010],
        ],
        [6, 2],
        Coat::Iron,
    ));
    carried(parts, at, quat_y(-turn), high / 1.30)
}

/// A lily pad with its notch turned by `turn`, and a flower on it or none.
pub(super) fn lily(at: [f32; 3], r: f32, turn: f32, flower: bool) -> Vec<Generator> {
    let outline: Vec<[f32; 2]> = std::iter::once([0.10 * r, 0.0])
        .chain((0..=12).map(|i| {
            let a = 0.24 + (TAU - 0.48) * i as f32 / 12.0;
            [r * a.cos(), r * a.sin()]
        }))
        .collect();
    let mut pad = sheet(&outline, Coat::LeafLight);
    pad.transform.rotation = quat_mul(quat_y(turn), quat_x(-FRAC_PI_2));
    pad.transform.translation = Fp3(at);
    let mut parts = vec![pad];
    if flower {
        let foot = plus(at, [0.1 * r, 0.0, 0.0]);
        for (i, turn) in turns(7) {
            let up = 0.10 + 0.03 * (i % 2) as f32;
            let run = [
                [0.01, 0.0, 0.010],
                [0.07, up * 0.6, 0.012],
                [0.09, up, 0.003],
            ];
            let mut petal = blade(turn, &run, 3.6, [6, 2], Coat::WisteriaLight.into());
            petal.transform.translation = Fp3(foot);
            parts.push(petal);
        }
        parts.push(boss(
            [0.028; 3],
            [5, 8],
            plus(foot, [0.0, 0.03, 0.0]),
            Coat::Gold,
        ));
    }
    parts
}

/// Irises: sword-shaped leaves in a fan and flowers over them, `high`.
pub(super) fn iris(at: [f32; 3], high: f32, flowers: usize, salt: usize) -> Vec<Generator> {
    let mut plain = Vec::new();
    for i in 0..9 {
        let turn = 2.4 * i as f32 + salt as f32;
        let tall = high * (0.74 + 0.14 * jitter(i, salt));
        let [x, _, z] = round(turn, 0.10 * high, 0.0);
        let outline = [
            [-0.026, 0.0],
            [0.026, 0.0],
            [0.030, 0.55 * tall],
            [0.0, tall],
            [-0.030, 0.55 * tall],
        ];
        let mut part = sheet(&outline, [Coat::Leaf, Coat::LeafLight][i % 2]);
        let swing = quat_mul(
            quat_y(FRAC_PI_2 - turn),
            quat_x(0.10 + 0.05 * (i % 3) as f32),
        );
        let to = turned(swing, part.transform.translation.0);
        part.transform.translation = Fp3(plus(plus(at, [x, -0.02, z]), to));
        part.transform.rotation = swing;
        plain.push(part);
    }
    for i in 0..flowers {
        let turn = 2.1 * i as f32 + 0.7 * salt as f32;
        let tall = high * (0.94 + 0.10 * i as f32 / flowers as f32);
        let [x, _, z] = round(turn, 0.13 * high, 0.0);
        let top = plus(at, [x, tall, z]);
        plain.push(bar(
            plus(at, [x * 0.4, 0.0, z * 0.4]),
            top,
            [0.016, 0.016],
            Coat::Leaf,
        ));
        let petal = [
            [0.0, 0.0],
            [0.055, -0.045],
            [0.060, -0.115],
            [0.0, -0.155],
            [-0.060, -0.115],
            [-0.055, -0.045],
        ];
        for k in 0..3 {
            let around = turn + TAU * k as f32 / 3.0;
            for (out, coat) in [(0.95, Coat::Wisteria), (2.75, Coat::WisteriaLight)] {
                let mut part = sheet(&petal, coat);
                let spin = around + if out > 2.0 { PI / 3.0 } else { 0.0 };
                let swing = quat_mul(quat_y(FRAC_PI_2 - spin), quat_x(-out));
                let to = turned(swing, part.transform.translation.0);
                part.transform.translation = Fp3(plus(top, to));
                part.transform.rotation = swing;
                plain.push(part);
            }
        }
    }
    bind(plain)
}

/// A lantern of cut stone on six sides, two metres high at `size` 1, its
/// foot at `at`. `over` is how high its flame stands over what it lights;
/// without it the lantern is out.
pub(in crate::items) fn stone_lantern(
    at: [f32; 3],
    size: f32,
    over: Option<f32>,
) -> Vec<Generator> {
    let stone = Coat::Granite;
    let mut parts = vec![
        // The foot, the shaft swelling between its rings, and the table that
        // carries the fire's chamber, cut from one block.
        firm(cut_round(
            &[
                (0.0, 0.0),
                (0.40, 0.0),
                (0.40, 0.10),
                (0.30, 0.14),
                (0.175, 0.22),
                (0.175, 0.28),
                (0.128, 0.31),
                (0.134, 0.55),
                (0.172, 0.58),
                (0.172, 0.64),
                (0.128, 0.67),
                (0.128, 0.93),
                (0.18, 1.0),
                (0.345, 1.11),
                (0.345, 1.20),
                (0.0, 1.22),
            ],
            6,
            [0.0; 3],
            stone,
        )),
        // The roof, its brim hollow and its top drawn in.
        firm(cut_round(
            &[
                (0.0, 1.55),
                (0.30, 1.55),
                (0.46, 1.60),
                (0.48, 1.655),
                (0.33, 1.71),
                (0.20, 1.80),
                (0.10, 1.90),
                (0.0, 1.90),
            ],
            6,
            [0.0; 3],
            stone,
        )),
        thrown(
            &[
                (0.0, 0.0),
                (0.10, 0.01),
                (0.13, 0.07),
                (0.07, 0.105),
                (0.105, 0.18),
                (0.075, 0.26),
                (0.0, 0.35),
            ],
            10,
            [0.0, 1.86, 0.0],
            stone,
        ),
    ];
    let glow = drum(0.175, 0.34, 6, [0.0, 1.385, 0.0], Coat::Lantern);
    parts.push(match over {
        Some(over) => lit(glow, Lamp::Flame { over }),
        None => glow,
    });
    // One side of the fire's chamber - a post, a stone cross in the window
    // beside it - and the curl that stands up at the roof's corner over it.
    let stone = Coat::Stone;
    let mut side = vec![
        slab([0.066, 0.36, 0.066], [0.205, 1.385, 0.0], stone),
        bar(
            [0.36, 1.665, 0.0],
            [0.53, 1.668, 0.0],
            [0.062, 0.062],
            stone,
        ),
        bar(
            [0.525, 1.655, 0.0],
            [0.555, 1.755, 0.0],
            [0.052, 0.056],
            stone,
        ),
        bar(
            [0.555, 1.745, 0.0],
            [0.500, 1.805, 0.0],
            [0.040, 0.044],
            stone,
        ),
    ];
    let window = PI / 6.0;
    for (size, out, y) in [
        ([0.020, 0.030, 0.20], 0.170, 1.385),
        ([0.026, 0.34, 0.026], 0.170, 1.385),
        ([0.05, 0.045, 0.215], 0.176, 1.235),
        ([0.05, 0.045, 0.215], 0.176, 1.535),
    ] {
        let mut stay = slab(size, round(window, out, y), stone);
        stay.transform.rotation = quat_y(-window);
        side.push(stay);
    }
    let side = bind(grown_boxes(side, size));
    let ring = turns(6)
        .flat_map(|(_, turn)| carried(side.clone(), at, quat_y(-turn), 1.0))
        .collect();
    let mut parts = carried(parts, at, id_quat(), size);
    parts.extend(bind(ring));
    parts
}

/// A paper lantern `[r, high]` hanging with its middle at `at`, its cord up
/// to `cord` over it: pleated, in black hoops. With `over` it lights what
/// lies so far below.
pub(in crate::items) fn paper_lantern(
    at: [f32; 3],
    size: [f32; 2],
    cord: f32,
    over: Option<f32>,
) -> Vec<Generator> {
    lantern_of(Coat::Lantern, at, size, cord, over)
}

/// The same of `paper`: a room's lanterns are paler than the street's.
pub(super) fn lantern_of(
    paper: Coat,
    at: [f32; 3],
    [r, high]: [f32; 2],
    cord: f32,
    over: Option<f32>,
) -> Vec<Generator> {
    // A small one indoors has fewer.
    let pleats = if paper == Coat::Lantern { 6 } else { 4 };
    let mut outline = vec![(0.0, -high / 2.0)];
    for k in 0..=2 * pleats {
        let t = k as f32 / pleats as f32 - 1.0;
        let swell = r * (0.62 + 0.38 * (1.0 - t.abs().powf(2.6)));
        let r = if k % 2 == 0 { swell - 0.035 * r } else { swell };
        outline.push((r, high / 2.0 * t));
    }
    outline.push((0.0, high / 2.0));
    let tassel = if paper == Coat::Lantern {
        Coat::Madder
    } else {
        Coat::DeepRed
    };
    let paper = cut_round(&outline, 14, at, paper);
    let paper = match over {
        Some(over) => lit(paper, Lamp::Flame { over }),
        None => paper,
    };
    let mut parts = vec![paper];
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        plain.push(drum(
            r * 0.66,
            high * 0.09,
            12,
            plus(at, [0.0, e * high * 0.53, 0.0]),
            Coat::Black,
        ));
    }
    if cord > 0.0 {
        plain.extend([
            bar(
                plus(at, [0.0, high * 0.5, 0.0]),
                plus(at, [0.0, cord, 0.0]),
                [0.022, 0.022],
                Coat::Cord,
            ),
            bar(
                plus(at, [0.0, -high * 0.5, 0.0]),
                plus(at, [0.0, -high * 0.5 - 0.7 * r, 0.0]),
                [0.05, 0.05],
                tassel,
            ),
        ]);
    }
    parts.extend(bind(plain));
    parts
}
