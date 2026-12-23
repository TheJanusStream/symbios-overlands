//! Market hall - a Medieval secondary building. The guild's chamber stands on
//! oak posts over an open floor where the market is kept: curved knees below,
//! painted joist ends along the jetty, cream daub and leaded casements
//! between them, and a great sagging roof of red tiles with two dormers and a
//! bell under a blue cone.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, carried, cut_round, drum, firm, footing, id_quat, nest, plus, quat_y, slab, thrown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{
    Framing, Roof, along, beam, casement, corners, dormer, finial, framed, knee, lantern, noses,
    shutters,
};
use super::coats::Coat;
use super::heraldry::{Charge, shield};
use super::stonework::spire;
use super::stores::{basket, cask, cheese, heap, loaf, sack, trestle};

/// The floor, and where the posts stand on X and Z.
const FLOOR: f32 = 0.28;
const POSTS: [f32; 2] = [3.62, 2.52];
/// The chamber's half width and depth, its floor and its plate.
const HALF: [f32; 2] = [4.15, 3.05];
const JETTY: f32 = 3.10;
const PLATE: f32 = 5.62;

pub struct MarketHall;

impl CatalogueEntry for MarketHall {
    fn slug(&self) -> &'static str {
        "market_hall"
    }
    fn name(&self) -> &'static str {
        "Market Hall"
    }
    fn description(&self) -> &'static str {
        "The guild's half-timbered chamber on oak posts over an open market floor, with a bell on the roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 34.0,
        }
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One long wall of the chamber: five bays, a casement in the second and
/// the fourth, great curved braces in the outer two.
fn long_wall() -> Vec<Generator> {
    let [x, _] = HALF;
    let tall = PLATE - JETTY;
    let framing = Framing {
        wide: 2.0 * x,
        tall,
        member: 0.17,
        posts: &[-2.52, -0.86, 0.86, 2.52],
        rails: &[0.82],
        knees: &[
            ([-x + 0.12, tall - 0.12], [1.0, -1.0], 1.42),
            ([x - 0.12, tall - 0.12], [-1.0, -1.0], 1.42),
            ([-2.44, 0.10], [1.0, 1.0], 0.62),
            ([2.44, 0.10], [-1.0, 1.0], 0.62),
            ([-0.94, 0.10], [-1.0, 1.0], 0.62),
            ([0.94, 0.10], [1.0, 1.0], 0.62),
        ],
    };
    let mut parts = framed(&framing, Coat::Cream, Coat::Oak);
    for (cx, paint) in [(-1.69, Coat::Vermilion), (1.69, Coat::Vermilion)] {
        let at = [cx, 1.60, 0.0];
        parts.extend(casement(at, [0.74, 1.06], [3, 5]));
        parts.extend(shutters(at, [0.60, 1.06], paint));
    }
    parts
}

fn build_tree() -> Generator {
    let [px, pz] = POSTS;
    let [x, z] = HALF;
    let size = [8.8, 6.8];
    let floor = firm(worn(
        [size[0], FLOOR + 0.05, size[1]],
        0.06,
        [0.0, (FLOOR - 0.05) / 2.0, 0.0],
        Coat::Paving,
    ));
    let mut parts = vec![footing(size[0], size[1], [0.0, 0.0], 7.0)];
    parts.push(firm(slab(
        [4.2, 0.15, 0.5],
        [0.0, 0.075, -size[1] / 2.0 - 0.2],
        Coat::Dressing,
    )));

    // Oak posts on stone pads, with their knees and the beams they bear.
    let under = JETTY - 0.34;
    for (i, at) in along(4, 2.0 * px).into_iter().enumerate() {
        for e in [-1.0, 1.0] {
            let foot = [at, FLOOR, e * pz];
            parts.push(firm(worn(
                [0.50, 0.36, 0.50],
                0.05,
                plus(foot, [0.0, 0.16, 0.0]),
                Coat::Dressing,
            )));
            parts.push(firm(beam(
                plus(foot, [0.0, 0.32, 0.0]),
                [at, under, e * pz],
                [0.26, 0.26],
                Coat::Oak,
            )));
            for f in [-1.0, 1.0] {
                if (i == 0 && f < 0.0) || (i == 3 && f > 0.0) {
                    continue;
                }
                parts.push(knee(
                    [at + f * 0.11, under + 0.02, e * pz],
                    [f, -1.0],
                    0.86,
                    [0.17, 0.15],
                    Coat::Oak,
                ));
            }
            if i == 0 || i == 3 {
                let brace = knee([0.11, 0.0, 0.0], [1.0, -1.0], 0.86, [0.17, 0.15], Coat::Oak);
                parts.extend(carried(
                    vec![brace],
                    [at, under + 0.02, e * pz],
                    quat_y(e * FRAC_PI_2),
                    1.0,
                ));
            }
        }
    }
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [2.0 * px + 0.5, 0.24, 0.24],
            [0.0, under + 0.10, e * pz],
            Coat::Oak,
        ));
        parts.push(slab(
            [0.23, 0.22, 2.0 * pz],
            [e * px, under + 0.10, 0.0],
            Coat::Oak,
        ));
    }
    // The chamber's floor juts out on its joists, their ends painted.
    parts.push(firm(slab(
        [2.0 * x, 0.20, 2.0 * z],
        [0.0, JETTY - 0.07, 0.0],
        Coat::Boards(0.25),
    )));
    for e in [-1.0, 1.0] {
        parts.extend(noses(
            &along(11, 2.0 * x - 0.5),
            JETTY - 0.24,
            e * (z - 0.02),
            0.17,
        ));
    }

    // The chamber.
    for turn in [0.0, PI] {
        let out = if turn == 0.0 { -z } else { z };
        parts.extend(carried(long_wall(), [0.0, JETTY, out], quat_y(turn), 1.0));
    }
    let tall = PLATE - JETTY;
    let end = Framing {
        wide: 2.0 * z - 0.10,
        tall,
        member: 0.17,
        posts: &[-0.86, 0.86],
        rails: &[0.82],
        knees: &[
            ([-z + 0.17, tall - 0.12], [1.0, -1.0], 1.42),
            ([z - 0.17, tall - 0.12], [-1.0, -1.0], 1.42),
        ],
    };
    for e in [-1.0, 1.0] {
        let mut side = framed(&end, Coat::Cream, Coat::Oak);
        side.extend(casement([0.0, 1.60, 0.0], [1.02, 1.06], [4, 5]));
        parts.extend(carried(
            side,
            [e * x, JETTY, 0.0],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts.extend(corners(
        [0.0, JETTY - 0.10, 0.0],
        [x, z],
        tall + 0.10,
        0.25,
        Coat::Oak,
    ));
    parts.extend(shield(
        [0.0, JETTY + 1.52, -z - 0.03],
        1.10,
        Coat::Lapis,
        (Charge::Lion, Coat::Gold),
    ));

    // The roof: red tiles, two dormers before, the bell on its ridge.
    let roof = Roof {
        at: [0.0; 3],
        long: 2.0 * x + 1.20,
        run: 3.72,
        rise: 3.95,
        sag: 0.26,
        thick: 0.15,
    }
    .on_walls(z, PLATE);
    parts.extend(roof.slopes(Coat::Tile, false));
    parts.push(roof.ridge(0.13, Coat::Tile));
    parts.extend(roof.barges(Coat::Oak));
    for e in [-1.0, 1.0] {
        parts.extend(roof.gable_end(e, 0.55, [z, PLATE - 0.02], Coat::Cream, Coat::Oak));
        let tip = e * (roof.long / 2.0 + 0.03);
        parts.push(finial(
            [tip, roof.ridge_at(tip) + 0.12, 0.0],
            0.85,
            Coat::Gold,
        ));
    }
    for dx in [-2.25, 2.25] {
        parts.extend(dormer(
            [dx, PLATE + 0.42, -2.62],
            [1.26, 1.10, 1.9],
            Coat::Rose,
            Coat::Tile,
        ));
    }
    let peak = roof.ridge_at(0.0);
    parts.push(firm(slab(
        [1.36, 0.62, 1.36],
        [0.0, peak + 0.10, 0.0],
        Coat::Oak,
    )));
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            parts.push(slab(
                [0.13, 1.30, 0.13],
                [e * 0.56, peak + 1.0, f * 0.56],
                Coat::Oak,
            ));
        }
    }
    let bell = [
        (0.0, 0.0),
        (0.30, 0.0),
        (0.25, 0.10),
        (0.185, 0.30),
        (0.150, 0.46),
        (0.0, 0.52),
    ];
    parts.push(thrown(&bell, 16, [0.0, peak + 0.78, 0.0], Coat::Bronze));
    parts.push(boss(
        [0.055; 3],
        [6, 8],
        [0.0, peak + 0.76, 0.0],
        Coat::Iron,
    ));
    parts.push(drum(0.03, 0.36, 6, [0.0, peak + 1.44, 0.0], Coat::Iron));
    parts.push(cut_round(
        &[(0.0, 0.0), (0.90, 0.0), (0.90, 0.12), (0.0, 0.12)],
        8,
        [0.0, peak + 1.58, 0.0],
        Coat::Oak,
    ));
    parts.extend(spire([0.0, peak + 1.68, 0.0], 1.08, 2.15, 8));

    // Market day on the floor.
    let mut bread = trestle([2.0, 0.86, 0.80]);
    for (lx, lz, up) in [
        (-0.72, -0.16, 0.0),
        (-0.42, 0.08, 0.0),
        (-0.12, -0.18, 0.0),
        (-0.44, -0.12, 0.13),
    ] {
        bread.extend(loaf([lx, 0.86 + 0.075 + up, lz], 0.145));
    }
    bread.push(cheese([0.36, 0.86, 0.0], 0.24, 0.14));
    bread.push(cheese([0.38, 1.0, 0.02], 0.19, 0.12));
    parts.extend(carried(bread, [-2.35, FLOOR, -1.45], id_quat(), 1.0));
    let mut fruit = trestle([1.9, 0.80, 0.80]);
    for (bx, coats) in [
        (-0.52, [Coat::Vermilion, Coat::Ochre]),
        (0.08, [Coat::Leaf, Coat::Leaf]),
    ] {
        let mut load = basket(0.25, 0.22, None);
        load.push(drum(0.21, 0.02, 14, [0.0, 0.18, 0.0], Coat::Hay));
        load.extend(heap(8, 0.22, 0.225, 0.066, &coats));
        fruit.extend(carried(load, [bx, 0.80, 0.0], id_quat(), 1.0));
    }
    parts.extend(carried(fruit, [2.35, FLOOR, -1.45], id_quat(), 1.0));
    parts.extend(carried(
        cask(0.38, 1.0),
        [2.75, FLOOR, 1.55],
        quat_y(0.4),
        1.0,
    ));
    parts.extend(carried(
        cask(0.38, 1.0),
        [1.92, FLOOR, 1.72],
        quat_y(1.4),
        1.0,
    ));
    for (sx, sz, turn) in [(-2.9, 1.6, 0.2), (-2.3, 1.75, -0.4), (-2.62, 1.15, 0.9)] {
        parts.extend(carried(
            sack(0.28, 0.78),
            [sx, FLOOR, sz],
            quat_y(turn),
            1.0,
        ));
    }
    parts.extend(lantern([0.0, under, -pz], 0.22, 2.0));
    nest(floor, parts)
}
