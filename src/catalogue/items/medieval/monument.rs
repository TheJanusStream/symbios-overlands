//! Owner's page - the Medieval identity monument (#975): one leaf of a book of
//! hours, stood up in stone and gold. The room owner's likeness holds the
//! place of the month's picture; over it the half round of the heavens, blue
//! with gold stars about a sun; round both a border of vines on vellum. The
//! back is the book's red cover with its bosses.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    battered, boss, carried, cut_round, firm, footing, id_quat, jitter, limb, nest, pfp_panel,
    plus, prim, quat_x, quat_y, quat_z, slab, tipped, tube, turns, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{bracket, lantern};
use super::coats::Coat;
use super::heraldry::{Charge, leaf, star, sun};
use super::stonework::gilded_point;

/// The owner's picture.
const PANEL: f32 = 1.70;
const PANEL_AT: [f32; 3] = [0.0, 2.28, -0.250];
/// The page: its middle, and its width and height.
const PAGE: [f32; 3] = [0.0, 2.95, 0.0];
const SIZE: [f32; 2] = [2.86, 3.90];
/// The face of its vellum.
const FACE: f32 = -0.170;
/// Where the heavens' half round springs, and its radius.
const SKY: f32 = 3.33;
const ROUND: f32 = 0.93;

pub struct MedievalMonument;

impl CatalogueEntry for MedievalMonument {
    fn slug(&self) -> &'static str {
        "medieval_monument"
    }
    fn name(&self) -> &'static str {
        "Owner's Page"
    }
    fn description(&self) -> &'static str {
        "A leaf of a book of hours in stone and gold: your likeness under the starry heavens, among vines."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The half round of the heavens: blue, a sun in it and stars about the sun,
/// under a double arch of gold.
fn heavens() -> Vec<Generator> {
    let at = [0.0, SKY, FACE];
    let half = |out: f32, inside: f32, deep: f32, z: f32, coat: Coat| {
        prim(
            with_cut(
                tube(out, inside, deep, 48, coat.into()),
                [0.0, 0.5],
                [0.0, 1.0],
                0.0,
            ),
            plus(at, [0.0, 0.0, z]),
            quat_x(-FRAC_PI_2),
        )
    };
    let mut parts = vec![
        half(ROUND + 0.02, 0.02, 0.08, -0.005, Coat::Lapis),
        half(ROUND + 0.09, ROUND - 0.01, 0.16, -0.02, Coat::Gold),
        half(0.60, 0.565, 0.05, -0.045, Coat::Gold),
        slab(
            [2.0 * ROUND + 0.18, 0.075, 0.15],
            plus(at, [0.0, -0.01, -0.02]),
            Coat::Gold,
        ),
    ];
    parts.extend(carried(
        sun(Coat::Gold, 14),
        plus(at, [0.0, 0.27, -0.055]),
        id_quat(),
        0.46,
    ));
    for i in 0..7 {
        let turn = PI * (i as f32 + 0.5) / 7.0;
        let to = plus(at, [0.76 * turn.cos(), 0.04 + 0.72 * turn.sin(), -0.05]);
        parts.extend(carried(
            star(Coat::Gold),
            to,
            quat_z(0.3 * jitter(i, 2)),
            0.155,
        ));
    }
    parts
}

/// A vine that climbs one side of the page from its foot, `e` the side:
/// a stem in waves, a leaf or a flower in every bend.
fn vine(e: f32) -> Vec<Generator> {
    let foot = [e * 1.165, PAGE[1] - SIZE[1] / 2.0 + 0.30];
    let tall = SIZE[1] - 0.55;
    let stem = |t: f32| {
        let wave = 0.085 * (t * 5.0 * PI).sin();
        [foot[0] + e * wave, foot[1] + tall * t]
    };
    let z = FACE - 0.015;
    let stations: Vec<[f32; 4]> = (0..16)
        .map(|i| {
            let [x, y] = stem(i as f32 / 15.0);
            [x, y, z, 0.017]
        })
        .collect();
    let mut parts = vec![limb(&stations, [6, 3], Coat::Green)];
    const BLOOMS: [Coat; 3] = [Coat::Vermilion, Coat::Lapis, Coat::Rose];
    for i in 0..10 {
        let t = (i as f32 + 0.5) / 10.0;
        let [x, y] = stem(t);
        let way = if i % 2 == 0 { 1.0 } else { -1.0 };
        let tip = [x + way * 0.15, y + 0.10];
        if i % 3 == 2 {
            for k in 0..5 {
                let turn = k as f32 * 2.0 * PI / 5.0;
                parts.push(boss(
                    [0.036, 0.036, 0.022],
                    [6, 8],
                    [
                        tip[0] + 0.040 * turn.cos(),
                        tip[1] + 0.040 * turn.sin(),
                        z - 0.012,
                    ],
                    BLOOMS[i % BLOOMS.len()],
                ));
            }
            parts.push(boss(
                [0.026, 0.026, 0.03],
                [6, 8],
                [tip[0], tip[1], z - 0.022],
                Coat::Gold,
            ));
            parts.push(limb(
                &[[x, y, z, 0.011], [tip[0], tip[1], z, 0.010]],
                [5, 2],
                Coat::Green,
            ));
        } else {
            let mut one = leaf(
                &[
                    [x, y, 0.010],
                    [x + way * 0.055, y + 0.028, 0.046],
                    [x + way * 0.115, y + 0.065, 0.040],
                    [tip[0] + way * 0.02, tip[1] + 0.02, 0.003],
                ],
                0.35,
                [6, 3],
                if i % 2 == 0 { Coat::Gold } else { Coat::Green },
            );
            one.transform.translation = Fp3([0.0, 0.0, z - 0.006]);
            parts.push(one);
        }
    }
    parts
}

fn build_tree(did: &str) -> Generator {
    let base = firm(worn(
        [4.0, 0.36, 2.0],
        0.05,
        [0.0, 0.16, 0.0],
        Coat::Dressing,
    ));
    let mut parts = vec![footing(4.0, 2.0, [0.0, 0.0], 2.6)];
    parts.push(firm(worn(
        [3.4, 0.30, 1.4],
        0.05,
        [0.0, 0.46, 0.0],
        Coat::Dressing,
    )));
    parts.push(firm(battered(
        [3.0, 0.50, 0.86],
        [0.0, 0.58, 0.0],
        [0.06, 0.16],
        0.04,
        Coat::Ashlar,
    )));

    // The leaf: a gilded frame, the red cover behind and the vellum before.
    let [w, h] = SIZE;
    parts.push(firm(worn(
        [w + 0.24, h + 0.24, 0.24],
        0.05,
        plus(PAGE, [0.0, 0.0, 0.02]),
        Coat::Gold,
    )));
    parts.push(slab(
        [w, h, 0.24],
        plus(PAGE, [0.0, 0.0, FACE + 0.12]),
        Coat::White,
    ));
    parts.push(slab(
        [w, h, 0.24],
        plus(PAGE, [0.0, 0.0, 0.06]),
        Coat::Vermilion,
    ));
    for (x, y, size) in [
        (0.0, h / 2.0 - 0.13, [w - 0.16, 0.035]),
        (0.0, -h / 2.0 + 0.13, [w - 0.16, 0.035]),
        (w / 2.0 - 0.09, 0.0, [0.035, h - 0.2]),
        (-w / 2.0 + 0.09, 0.0, [0.035, h - 0.2]),
    ] {
        let thick = if size[0] > size[1] { 0.040 } else { 0.034 };
        parts.push(slab(
            [size[0], size[1], thick],
            [x, PAGE[1] + y, FACE],
            Coat::Lapis,
        ));
    }

    // The likeness in its own frame, the heavens over it.
    let [px, py, pz] = PANEL_AT;
    parts.push(slab(
        [PANEL + 0.20, PANEL + 0.20, 0.11],
        [px, py, FACE - 0.010],
        Coat::Gold,
    ));
    parts.push(slab(
        [PANEL + 0.08, PANEL + 0.08, 0.08],
        [px, py, pz + 0.045],
        Coat::Lapis,
    ));
    parts.push(pfp_panel(did, PANEL, PANEL_AT));
    parts.extend(heavens());
    parts.extend(vine(-1.0));
    parts.extend(vine(1.0));
    // A line of text under the picture, its first letter painted.
    parts.push(slab(
        [0.17, 0.17, 0.05],
        [-0.80, 1.215, FACE - 0.01],
        Coat::Vermilion,
    ));
    parts.extend(carried(
        star(Coat::Gold),
        [-0.80, 1.215, FACE - 0.04],
        id_quat(),
        0.14,
    ));
    for (i, wide) in [0.30, 0.18, 0.36, 0.24, 0.20].into_iter().enumerate() {
        let x = [-0.52, -0.23, 0.09, 0.45, 0.72][i];
        parts.push(slab([wide, 0.055, 0.03], [x, 1.255, FACE], Coat::Dark));
        parts.push(slab(
            [wide * 0.8, 0.045, 0.03],
            [x - 0.03, 1.165, FACE],
            Coat::Dark,
        ));
    }
    // Gilded points at the page's head, a lily in the middle.
    let head = PAGE[1] + h / 2.0 + 0.11;
    for e in [-1.0, 1.0] {
        parts.push(gilded_point(
            [e * (w / 2.0 + 0.02), head - 0.02, 0.02],
            0.62,
        ));
    }
    parts.extend(carried(
        Charge::Lily.of(Coat::Gold),
        [0.0, head + 0.36, 0.02],
        id_quat(),
        0.80,
    ));

    // The cover: a boss to each corner, straps, and a star in the middle.
    let back = 0.18;
    let mut cover = vec![];
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            let at = [e * (w / 2.0 - 0.32), PAGE[1] + f * (h / 2.0 - 0.32), -back];
            cover.push(slab([0.52, 0.52, 0.05], at, Coat::Gold));
            cover.push(boss(
                [0.13, 0.13, 0.10],
                [8, 14],
                plus(at, [0.0, 0.0, -0.02]),
                Coat::Bronze,
            ));
        }
        cover.push(slab(
            [0.10, h - 1.1, 0.045],
            [e * (w / 2.0 - 0.32), PAGE[1], -back],
            Coat::Gold,
        ));
        cover.push(slab(
            [w - 1.1, 0.10, 0.045],
            [0.0, PAGE[1] + e * (h / 2.0 - 0.32), -back],
            Coat::Gold,
        ));
    }
    cover.extend(carried(
        star(Coat::Gold),
        [0.0, PAGE[1], -back - 0.02],
        id_quat(),
        1.35,
    ));
    cover.push(boss(
        [0.17, 0.17, 0.12],
        [8, 16],
        [0.0, PAGE[1], -back - 0.03],
        Coat::Lapis,
    ));
    parts.extend(carried(cover, [0.0; 3], quat_y(PI), 1.0));

    // A pot of lilies to one side, a lantern on its iron to the other.
    let pot = [-1.55, 0.33, -0.55];
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.15, 0.0),
            (0.23, 0.30),
            (0.26, 0.42),
            (0.21, 0.42),
            (0.18, 0.34),
            (0.0, 0.34),
        ],
        14,
        pot,
        Coat::Lapis,
    ));
    for (i, turn) in turns(5) {
        let lean = [0.17 * turn.cos(), 0.17 * turn.sin()];
        let tall = 0.72 + 0.16 * jitter(i, 4);
        let tip = plus(pot, [lean[0] * 1.5, 0.34 + tall, lean[1] * 1.3]);
        parts.push(limb(
            &[
                [
                    pot[0] + lean[0] * 0.3,
                    pot[1] + 0.30,
                    pot[2] + lean[1] * 0.3,
                    0.014,
                ],
                [
                    pot[0] + lean[0],
                    pot[1] + 0.30 + tall * 0.6,
                    pot[2] + lean[1],
                    0.012,
                ],
                [tip[0], tip[1], tip[2], 0.010],
            ],
            [5, 3],
            Coat::Leaf,
        ));
        parts.push(tipped(
            cut_round(
                &[
                    (0.012, 0.0),
                    (0.035, 0.05),
                    (0.085, 0.13),
                    (0.070, 0.13),
                    (0.0, 0.05),
                ],
                6,
                plus(tip, [0.0, -0.01, 0.0]),
                Coat::White,
            ),
            quat_z(-lean[0] * 2.2),
        ));
    }
    let arm = [w / 2.0 + 0.10, 3.55, -0.02];
    let tip = plus(arm, [0.46, 0.0, 0.0]);
    parts.extend(bracket(arm, tip));
    parts.extend(lantern(plus(tip, [-0.04, 0.0, 0.0]), 0.12, 2.8));
    nest(base, parts)
}
