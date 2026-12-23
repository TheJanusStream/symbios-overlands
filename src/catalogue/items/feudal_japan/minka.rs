//! Minka farmhouse - the poor Feudal-Japan landmark (#972). A roof of old
//! straw as high as two houses, smoke seeping through its gable; low earth
//! walls in a silvered frame; strings of persimmons drying under the eaves,
//! and the tree they came from.

use crate::catalogue::items::util::{
    attach, bind, boss, cut_round, firm, footing, jitter, limb, nest, plus, slab, thrown, tooth,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{paper_lantern, rock, stepping_stone};
use super::joinery::{screen, set, split_cloth, timber_frame};
use super::roofs::{Crest, Ends, Roof, Skin, bar};

pub struct Minka;

impl CatalogueEntry for Minka {
    fn slug(&self) -> &'static str {
        "minka"
    }
    fn name(&self) -> &'static str {
        "Minka Farmhouse"
    }
    fn description(&self) -> &'static str {
        "Farmhouse under a towering roof of old straw, smoke in its gable, persimmons drying at the eaves."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the house's walls' sides, its floor, and the top of its walls.
const HALF: [f32; 2] = [4.7, 3.2];
const HEAD: f32 = 3.40;

/// A string of persimmons, `count` of them, hanging from `at`.
fn persimmons([x, y, z]: [f32; 3], count: usize) -> Generator {
    let mut beads = vec![[x, y, z, 0.012]];
    for i in 0..count {
        let y = y - 0.16 - 0.185 * i as f32;
        beads.push([x + 0.012 * jitter(i, 3), y, z, 0.072]);
        beads.push([x, y - 0.0925, z, 0.014]);
    }
    limb(&beads, [8, 3], Coat::Persimmon)
}

/// A hen, `turn`ed on the ground at `at`.
fn hen(at: [f32; 3], turn: f32, coat: Coat, pecking: bool) -> Vec<Generator> {
    let drop = if pecking { 0.20 } else { 0.0 };
    let parts = vec![
        limb(
            &[
                [-0.24, 0.34, 0.0, 0.035],
                [-0.13, 0.25, 0.0, 0.085],
                [0.02, 0.22, 0.0, 0.115],
                [0.13, 0.28 - drop * 0.3, 0.0, 0.07],
                [0.17 + drop * 0.4, 0.37 - drop, 0.0, 0.045],
                [0.21 + drop * 0.5, 0.40 - drop * 1.2, 0.0, 0.030],
            ],
            [9, 3],
            coat,
        ),
        boss(
            [0.022, 0.035, 0.012],
            [4, 6],
            [0.20 + drop * 0.5, 0.445 - drop * 1.1, 0.0],
            Coat::Vermilion,
        ),
        limb(
            &[[0.02, 0.14, 0.03, 0.012], [0.02, 0.0, 0.035, 0.012]],
            [5, 2],
            Coat::OldBamboo,
        ),
        limb(
            &[[0.02, 0.14, -0.03, 0.012], [0.02, 0.0, -0.035, 0.012]],
            [5, 2],
            Coat::OldBamboo,
        ),
        limb(
            &[
                [0.23 + drop * 0.5, 0.40 - drop * 1.2, 0.0, 0.014],
                [0.28 + drop * 0.5, 0.385 - drop * 1.35, 0.0, 0.010],
            ],
            [5, 2],
            Coat::OldBamboo,
        ),
    ];
    set(parts, at, turn)
}

/// The persimmon tree, bare but for its fruit.
fn persimmon_tree(at: [f32; 3]) -> Vec<Generator> {
    let p = |x: f32, y: f32, z: f32, r: f32| [at[0] + x, at[1] + y, at[2] + z, r];
    let mut parts = vec![limb(
        &[
            p(0.0, -0.1, 0.0, 0.20),
            p(0.06, 0.8, 0.0, 0.145),
            p(-0.08, 1.6, 0.05, 0.115),
            p(0.10, 2.5, 0.0, 0.075),
            p(0.0, 3.4, 0.05, 0.02),
        ],
        [9, 3],
        Coat::Bark,
    )];
    let boughs = [
        ([-0.08, 1.6, 0.05], [-1.25, 2.55, 0.25]),
        ([0.0, 2.0, 0.02], [1.20, 2.75, -0.25]),
        ([0.10, 2.4, 0.0], [-0.65, 3.35, -0.35]),
        ([0.08, 2.7, 0.0], [0.75, 3.55, 0.35]),
    ];
    let mut fruit = 0;
    for (a, b) in boughs {
        let mid = [
            (a[0] + b[0]) * 0.55,
            a[1] + (b[1] - a[1]) * 0.35,
            (a[2] + b[2]) * 0.55,
        ];
        parts.push(limb(
            &[
                p(a[0], a[1], a[2], 0.065),
                p(mid[0], mid[1], mid[2], 0.045),
                p(b[0], b[1], b[2], 0.013),
            ],
            [6, 3],
            Coat::Bark,
        ));
        for (t, side) in [(0.55, 0.12), (0.8, -0.14), (1.0, 0.0)] {
            let along = |k: usize| mid[k] + (b[k] - mid[k]) * (t * 2.0 - 1.0_f32).max(0.0);
            let to = [along(0) + side, along(1) - 0.17, along(2) + side * 0.6];
            let r = 0.082 + 0.008 * jitter(fruit, 2);
            fruit += 1;
            parts.push(boss(
                [r, r * 0.86, r],
                [6, 9],
                plus(at, to),
                Coat::Persimmon,
            ));
            parts.push(limb(
                &[
                    p(to[0], to[1] + r * 0.6, to[2], 0.010),
                    p(along(0), along(1) + 0.01, along(2), 0.012),
                ],
                [4, 2],
                Coat::Bark,
            ));
        }
    }
    parts
}

fn build_tree() -> Generator {
    let [w, d] = HALF;
    let root = firm(slab(
        [2.0 * w + 0.9, 0.34, 2.0 * d + 0.7],
        [0.0, 0.05, 0.0],
        Coat::Granite,
    ));
    let mut parts = vec![footing(2.0 * w + 0.8, 2.0 * d + 0.6, [0.0, 0.0], 9.0)];
    let mut plain = Vec::new();
    // Earth walls, darker boards against the splash below.
    let high = HEAD + 0.25 - 0.2;
    parts.push(firm(slab(
        [2.0 * w, high, 2.0 * d],
        [0.0, 0.2 + high / 2.0, 0.0],
        Coat::Earth,
    )));
    parts.push(slab(
        [2.0 * w + 0.05, 0.86, 2.0 * d + 0.05],
        [0.0, 0.63, 0.0],
        Coat::SilverStaves(0.20),
    ));
    plain.extend(timber_frame(
        HALF,
        [0.2, HEAD + 0.2],
        [6, 4],
        &[1.08, 2.36, HEAD - 0.12],
        0.17,
        Coat::CedarPlain,
    ));
    let front = -d;
    // The way in: a dark opening half closed by a board door, a cloth over
    // it, a lantern beside.
    let door = -2.82;
    parts.push(slab(
        [1.66, 1.92, 0.06],
        [door, 1.18, front - 0.015],
        Coat::Dark,
    ));
    parts.push(firm(slab(
        [1.02, 1.90, 0.07],
        [door + 0.42, 1.17, front - 0.075],
        Coat::SilverStaves(0.17),
    )));
    for y in [0.55, 1.80] {
        plain.push(slab(
            [1.0, 0.075, 0.04],
            [door + 0.42, y, front - 0.115],
            Coat::CedarPlain,
        ));
    }
    plain.push(slab(
        [1.98, 0.15, 0.22],
        [door, 2.20, front - 0.07],
        Coat::CedarPlain,
    ));
    plain.push(slab(
        [1.90, 0.12, 0.26],
        [door, 0.24, front - 0.09],
        Coat::CedarPlain,
    ));
    parts.push(split_cloth(
        [1.62, 0.62],
        3,
        Coat::Indigo,
        None,
        [door, 2.09, front - 0.22],
    ));
    parts.extend(paper_lantern(
        [door - 1.22, 1.78, front - 0.42],
        [0.19, 0.46],
        0.62,
        Some(1.6),
    ));
    plain.push(bar(
        [door - 1.22, 2.40, front - 0.02],
        [door - 1.22, 2.40, front - 0.56],
        [0.06, 0.06],
        Coat::CedarPlain,
    ));
    // The living rooms: paper screens over a porch one sits on.
    let porch = 1.62;
    parts.extend(set(
        screen([5.0, 1.62], 4, [3, 5], Coat::CedarPlain),
        [porch, 0.56, front - 0.02],
        0.0,
    ));
    parts.push(firm(slab(
        [5.5, 0.10, 0.92],
        [porch, 0.50, front - 0.46],
        Coat::Silver(0.15),
    )));
    for i in 0..5 {
        let x = porch - 2.6 + 1.3 * i as f32;
        plain.push(slab(
            [0.12, 0.34, 0.12],
            [x, 0.30, front - 0.82],
            Coat::SilverPlain,
        ));
    }
    parts.push(firm(rock(
        [porch - 1.6, 0.20, front - 1.22],
        [0.52, 0.16, 0.28],
        0.1,
        Coat::Granite,
    )));
    // Straw sandals on the stone, a tea bowl and a tray on the porch.
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.085, 0.022, 0.23],
            [porch - 1.6 + 0.07 * e, 0.372, front - 1.20],
            Coat::StrawPlain,
        ));
    }
    plain.push(slab(
        [0.40, 0.03, 0.28],
        [porch + 1.9, 0.565, front - 0.62],
        Coat::Vermilion,
    ));
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.03, 0.0),
            (0.055, 0.05),
            (0.052, 0.075),
            (0.0, 0.05),
        ],
        10,
        [porch + 1.84, 0.575, front - 0.62],
        Coat::White,
    ));
    // Persimmons, peeled and strung, along a cane under the eaves.
    plain.push(bar(
        [-1.10, 2.46, front - 0.74],
        [4.70, 2.46, front - 0.74],
        [0.055, 0.055],
        Coat::OldBamboo,
    ));
    for x in [-0.95, 1.65, 4.55] {
        plain.push(bar(
            [x, 2.45, front - 0.74],
            [x, 3.0, front - 0.70],
            [0.03, 0.03],
            Coat::Cord,
        ));
    }
    for i in 0..11 {
        let x = -0.72 + 0.515 * i as f32 + 0.04 * jitter(i, 8);
        parts.push(persimmons([x, 2.45, front - 0.74], 4 + (i * 5 + 1) % 3));
    }
    // Windows with bars at the sides and the back, a rack of firewood.
    let pane = screen([1.8, 0.95], 2, [4, 3], Coat::CedarPlain);
    for x in [-2.8, 1.0] {
        parts.extend(set(pane.clone(), [x, 1.24, d + 0.02], std::f32::consts::PI));
    }
    for (e, turn) in [(-1.0, 0.5), (1.0, 1.5)] {
        let turn = turn * std::f32::consts::PI;
        parts.extend(set(pane.clone(), [e * (w + 0.02), 1.24, -0.6], turn));
    }
    for i in 0..26 {
        let (row, col) = (i / 7, i % 7);
        let x = w + 0.16 + 0.10 * (row % 2) as f32;
        let z = 0.72 + 0.26 * col as f32 + 0.12 * (row % 2) as f32;
        let y = 0.32 + 0.21 * row as f32;
        let r = 0.10 + 0.012 * jitter(i, 6);
        plain.push(slab(
            [0.72, 2.0 * r, 2.0 * r * 0.96],
            [x + 0.20, y, z],
            Coat::Bark,
        ));
        plain.push(slab(
            [0.02, 1.5 * r, 1.45 * r],
            [x + 0.562, y, z],
            Coat::HinokiPlain,
        ));
    }
    for z in [0.52, 2.62] {
        plain.push(slab(
            [0.09, 1.25, 0.09],
            [w + 0.42, 0.72, z],
            Coat::SilverPlain,
        ));
    }
    parts.extend(bind(plain));
    // The roof. Its gables stay open for the smoke.
    parts.push(
        Roof {
            half: [6.0, 4.45],
            run: 4.45,
            rise: 4.75,
            straight: 0.86,
            ends: Ends::Gablet(2.35, 0.55),
            lift: 0.30,
            reach: 3.0,
            over: 1.05,
            skin: Skin::OldStraw,
            frame: Coat::CedarPlain,
            tips: Coat::Dark,
            crest: Crest::Poles,
        }
        .on([0.0, HEAD, 0.0]),
    );
    // The yard: stones to the door, a water jar, a tub of radishes, hens.
    for (i, at) in [[-2.9, -4.3], [-2.55, -5.05], [-2.9, -5.8]]
        .into_iter()
        .enumerate()
    {
        parts.push(stepping_stone(at, 0.40, 0.10, i + 4));
    }
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.22, 0.0),
            (0.36, 0.32),
            (0.33, 0.58),
            (0.25, 0.66),
            (0.28, 0.72),
            (0.20, 0.70),
            (0.0, 0.62),
        ],
        14,
        [-4.35, 0.15, front - 0.62],
        Coat::DarkStone,
    )));
    let tub = [-0.42, 0.0, front - 1.28];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.30, 0.0),
            (0.35, 0.36),
            (0.31, 0.36),
            (0.29, 0.24),
            (0.0, 0.24),
        ],
        14,
        tub,
        Coat::HinokiPlain,
    )));
    for i in 0..5 {
        let a = 1.25 * i as f32;
        let at = plus(tub, [0.14 * a.cos(), 0.50, 0.14 * a.sin()]);
        parts.push(tooth(
            0.062,
            0.50,
            8,
            plus(at, [0.0, -0.05, 0.0]),
            Coat::White,
        ));
        parts.push(limb(
            &[
                [at[0], at[1] + 0.16, at[2], 0.030],
                [
                    at[0] + 0.05 * a.cos(),
                    at[1] + 0.42,
                    at[2] + 0.05 * a.sin(),
                    0.055,
                ],
                [
                    at[0] + 0.13 * a.cos(),
                    at[1] + 0.56,
                    at[2] + 0.13 * a.sin(),
                    0.012,
                ],
            ],
            [5, 2],
            Coat::Leaf,
        ));
    }
    parts.extend(hen([0.65, 0.0, -5.15], 0.6, Coat::Undyed, true));
    parts.extend(hen([1.55, 0.0, -4.85], 2.4, Coat::RedEarth, false));
    parts.extend(persimmon_tree([5.55, 0.0, -4.35]));
    let mut root = nest(root, parts);
    attach(
        &mut root,
        fx::hearth_smoke([3.75, HEAD + 3.6, 0.0], 0x70F0_CE11),
    );
    root
}
