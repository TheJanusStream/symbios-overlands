//! Fae ring - a High-Fantasy secondary. Seven trees planted in a ring by
//! nobody have swirled together into a crown of blossom, open at the front;
//! wisteria and lanterns hang from it over a ring of shining mushrooms, and
//! in the middle a dark pool holds the stars, by day as well.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, battered, carried, cushion, cut_round, finish, firm, footing_disc, jitter, limb, nest,
    plus, quat_mul, quat_x, quat_y, round, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::growth::{NIGHT, Toadstool, tuft, wisteria};
use super::ornament::{crescent, lantern, rune};

pub struct FaeRing;

impl CatalogueEntry for FaeRing {
    fn slug(&self) -> &'static str {
        "fae_ring"
    }
    fn name(&self) -> &'static str {
        "Fae Ring"
    }
    fn description(&self) -> &'static str {
        "Seven blossoming trees swirled into a living crown over a ring of shining mushrooms and a pool of stars."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor of the ring, and the pool's middle radius and water line.
const FLOOR: f32 = 0.19;
const POOL: f32 = 1.12;
const WATER: f32 = 0.34;

/// Where a tree of the ring stands: eight places, the front one empty.
fn place(i: usize) -> f32 {
    TAU * (i as f32 + 1.0) / 8.0 - TAU / 4.0
}

/// A tree: how far round it has swirled, how far out and how high each
/// station of it lies, and how thick it is there.
const TREE: [[f32; 4]; 10] = [
    [0.00, 3.42, -0.15, 0.34],
    [0.00, 3.30, 0.35, 0.235],
    [0.05, 3.46, 1.10, 0.185],
    [0.02, 3.62, 1.90, 0.165],
    [0.12, 3.50, 2.70, 0.140],
    [0.30, 3.02, 3.40, 0.115],
    [0.54, 2.35, 3.80, 0.085],
    [0.82, 1.80, 3.78, 0.058],
    [1.06, 1.55, 3.50, 0.036],
    [1.10, 1.72, 3.28, 0.018],
];

fn on_tree(i: usize, station: usize) -> [f32; 3] {
    let [swirl, out, y, _] = TREE[station];
    let high = 1.0 + 0.07 * jitter(i, 4);
    round(place(i) + swirl, out, y * high)
}

fn tree(i: usize) -> Vec<Generator> {
    let line: Vec<[f32; 4]> = TREE
        .iter()
        .enumerate()
        .map(|(j, &[.., thick])| {
            let [x, y, z] = on_tree(i, j);
            [x, y, z, thick]
        })
        .collect();
    let fork = |j: usize, by: [f32; 3], thick: f32| {
        let [x, y, z] = plus(on_tree(i, j), by);
        [x, y, z, thick]
    };
    let [ox, _, oz] = round(place(i), 1.0, 0.0);
    let mut parts = vec![
        limb(&line, [9, 3], Coat::Bark),
        limb(
            &[
                fork(3, [0.0; 3], 0.10),
                fork(3, [ox * 0.30, 0.50, oz * 0.30], 0.075),
                fork(3, [ox * 0.55, 1.15, oz * 0.55], 0.045),
                fork(3, [ox * 0.50, 1.38, oz * 0.50], 0.020),
            ],
            [7, 3],
            Coat::Bark,
        ),
        tuft(
            plus(on_tree(i, 5), [0.0, 0.16, 0.0]),
            [0.95, 0.50, 0.95],
            14,
            i + 1,
            Coat::Blossom,
        ),
        tuft(
            plus(on_tree(i, 3), [ox * 0.50, 1.35, oz * 0.50]),
            [0.68, 0.40, 0.68],
            11,
            i + 21,
            [Coat::Leaf, Coat::Blossom][i % 2],
        ),
    ];
    for (j, long) in [(6, 0.62), (7, 0.80)] {
        let top = plus(on_tree(i, j), [0.0, -0.02, 0.0]);
        parts.push(wisteria(top, long + 0.12 * jitter(i, j), 0.13));
    }
    if i % 2 == 1 {
        // A lantern on a cord from every other tree.
        let from = on_tree(i, 5);
        let [x, y, z] = from;
        let cord = 0.55 + 0.15 * (i % 3) as f32;
        parts.push(limb(
            &[[x, y, z, 0.012], [x, y - cord, z, 0.012]],
            [5, 2],
            Coat::Wood,
        ));
        let light = Lamp::Flame { over: 1.8 };
        let hook = [x, y - cord + 0.02, z];
        parts.extend(lantern(hook, 0.55, (i != 3).then_some(light)));
    }
    parts
}

/// Water so still and dark that the sky stays in it.
fn night() -> SovereignMaterialSettings {
    finish([0.012, 0.030, 0.105], 0.06, 0.25)
}

/// The pool: a rim of worn stones, night-blue water, and the moon and stars
/// that lie in it.
fn pool() -> Vec<Generator> {
    let bed = [
        (POOL + 0.10, FLOOR - 0.12),
        (POOL + 0.02, WATER - 0.05),
        (POOL, WATER),
        (0.0, WATER),
    ];
    let mut parts = vec![firm(cut_round(&bed, 26, [0.0; 3], night()))];
    for (i, turn) in (0..11).map(|i| (i, TAU * i as f32 / 11.0)) {
        let half = [
            0.27 + 0.03 * jitter(i, 1),
            0.16 + 0.03 * jitter(i, 2),
            0.19 + 0.02 * jitter(i, 3),
        ];
        let at = round(turn, POOL + 0.13, WATER - 0.06);
        let stone = cushion(half, [0.6, 0.6], [6, 12], at, Coat::Rock);
        parts.push(firm(tipped(stone, quat_y(-turn - TAU / 4.0))));
    }
    // What the water keeps of the sky: a thin moon and seven stars.
    let mut moon = crescent([0.0; 3], 0.40, 0.085, 0.9, Coat::Candle);
    moon.transform.translation.0 = [-0.10, WATER, 0.05];
    moon.transform.rotation = quat_x(TAU / 4.0);
    parts.push(lit(moon, Lamp::Bulb { over: 0.8 }));
    for i in 0..8 {
        let out = 0.52 + 0.30 * jitter(i, 9).abs();
        let at = round(2.4 * i as f32 + 0.4, out, WATER);
        let r = 0.05 + 0.02 * (i % 3) as f32;
        parts.push(cushion([r, 0.010, r], [1.0, 2.4], [4, 16], at, Coat::Mana));
    }
    parts
}

fn build_tree() -> Generator {
    let floor = [
        (4.0, -0.30),
        (4.02, 0.02),
        (3.93, 0.13),
        (3.6, 0.17),
        (0.0, FLOOR),
    ];
    let floor = firm(cut_round(&floor, 32, [0.0; 3], Coat::Moss));
    let mut parts = pool();
    for i in 0..7 {
        parts.extend(tree(i));
    }
    // The mushrooms' own ring, and three old stones among the trees.
    for i in 0..13 {
        let turn = TAU * (i as f32 + 0.5) / 13.0 - TAU / 4.0;
        let grown = 0.5 + 0.5 * jitter(i, 11).abs();
        let stool = Toadstool {
            foot: round(turn, 2.42 + 0.13 * jitter(i, 12), FLOOR - 0.06),
            height: 0.24 + 0.34 * grown,
            radius: 0.10 + 0.12 * grown,
            turn: turn + 0.8 * jitter(i, 13),
            lean: 0.18,
            spots: 0,
            ..NIGHT
        };
        parts.extend(stool.build());
    }
    for (i, turn) in [0.40, 2.75, 1.96].into_iter().enumerate() {
        let tall = [1.15, 1.35, 0.85][i];
        let at = round(turn, 3.02, 0.02);
        let face = quat_mul(quat_y(-turn - TAU / 4.0 * 3.0), quat_x(-0.07));
        let mut stone = vec![firm(battered(
            [0.62, tall, 0.34],
            [0.0; 3],
            [0.42, 0.30],
            0.10,
            Coat::Rock,
        ))];
        let z = -0.17 + 0.34 * 0.15 * 0.5 - 0.004;
        stone.extend(rune(i, [0.0, tall * 0.52, z], 0.34, Coat::Mana));
        parts.extend(carried(stone, at, face, 1.0));
    }
    parts.push(footing_disc(3.5, 6.0));
    let mut ring = nest(floor, parts);
    let mut motes = fx::mana_motes([0.0, 0.6, 0.0], 0x0A1A_FA12);
    motes.audio = fx::fae_chime();
    attach(&mut ring, motes);
    attach(
        &mut ring,
        fx::ring_pulse([0.0, WATER + 0.03, 0.0], 0x0A1A_FA13),
    );
    ring
}
