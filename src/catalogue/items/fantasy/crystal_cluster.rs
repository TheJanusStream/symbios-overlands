//! Crystal cluster - a High-Fantasy prop. Tall amethysts burst out of a
//! split boulder, small teal ones round their feet, splinters of light
//! falling from them; moss has taken the stone, and a snail the moss.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, cushion, firm, nest, quat_mul, quat_x, quat_y, quat_z, round, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::growth::{RED, Toadstool, snail, tuft};
use super::ornament::crystal;

pub struct CrystalCluster;

impl CatalogueEntry for CrystalCluster {
    fn slug(&self) -> &'static str {
        "crystal_cluster"
    }
    fn name(&self) -> &'static str {
        "Crystal Cluster"
    }
    fn description(&self) -> &'static str {
        "Tall amethysts bursting from a split mossy boulder, small teal crystals and a snail at their feet."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The great crystals: where each stands, half its width, its height, and
/// how far it leans about X and Z.
const GREAT: [([f32; 2], f32, f32, [f32; 2]); 5] = [
    ([0.02, 0.06], 0.200, 1.72, [0.05, -0.05]),
    ([-0.25, 0.10], 0.140, 1.25, [0.12, 0.34]),
    ([0.29, 0.02], 0.150, 1.12, [-0.10, -0.38]),
    ([0.06, -0.24], 0.115, 0.86, [-0.42, -0.10]),
    ([-0.08, 0.34], 0.120, 0.95, [0.45, 0.10]),
];

/// The halves of the boulder they split, and what broke off it.
fn boulder() -> Vec<Generator> {
    [
        ([-0.46, 0.17, 0.10], [0.36, 0.30, 0.46], [0.12, 0.3, 0.30]),
        (
            [0.50, 0.15, -0.06],
            [0.32, 0.27, 0.42],
            [-0.10, -0.2, -0.32],
        ),
        ([0.12, 0.13, 0.52], [0.36, 0.22, 0.24], [0.30, 0.1, 0.05]),
        ([-0.08, 0.08, -0.58], [0.26, 0.14, 0.17], [-0.10, 0.6, 0.0]),
        ([0.56, 0.05, -0.56], [0.13, 0.09, 0.11], [0.1, 0.9, 0.2]),
    ]
    .into_iter()
    .map(|(at, half, [x, y, z])| {
        let stone = cushion(half, [0.7, 0.55], [8, 14], at, Coat::Rock);
        firm(tipped(
            stone,
            quat_mul(quat_y(y), quat_mul(quat_x(x), quat_z(z))),
        ))
    })
    .collect()
}

fn build_tree() -> Generator {
    let ground = cushion(
        [0.86, 0.13, 0.80],
        [0.8, 1.0],
        [8, 20],
        [0.0, 0.0, 0.0],
        Coat::Moss,
    );
    let mut parts = boulder();
    for (i, ([x, z], r, h, [ax, az])) in GREAT.into_iter().enumerate() {
        let lean = quat_mul(quat_x(ax), quat_z(az));
        let mut shard = crystal([x, 0.06, z], r, h, lean, Coat::AmethystGem);
        shard[0] = firm(shard[0].clone());
        if i == 0 {
            shard[0].audio = fx::crystal_shimmer();
        }
        parts.extend(shard);
    }
    for i in 0..7 {
        let turn = 0.55 + 0.9 * i as f32;
        let out = 0.42 + 0.07 * (i % 3) as f32;
        let tall = 0.30 + 0.09 * ((i * 2) % 4) as f32;
        // Each leans away from the middle.
        let lean = quat_mul(quat_y(-turn), quat_z(-0.62));
        // Two of them shine, the one in front for them all.
        let coat = [Coat::ManaGem, Coat::Mana][usize::from(i == 1 || i == 4)];
        let mut shard = crystal(round(turn, out, 0.14), 0.055, tall, lean, coat);
        if i == 4 {
            shard[0] = lit(shard[0].clone(), Lamp::Bulb { over: 1.0 });
        }
        parts.extend(shard);
    }
    parts.push(tuft(
        [-0.52, 0.40, 0.04],
        [0.26, 0.09, 0.30],
        6,
        1,
        Coat::Moss,
    ));
    parts.push(tuft(
        [0.48, 0.36, 0.16],
        [0.20, 0.08, 0.22],
        5,
        2,
        Coat::Moss,
    ));
    for (foot, height, radius, turn) in [
        ([-0.52, 0.06, -0.42], 0.20, 0.095, 2.6),
        ([-0.66, 0.05, -0.30], 0.13, 0.065, 3.4),
    ] {
        let stool = Toadstool {
            foot,
            height,
            radius,
            turn,
            spots: 5,
            ..RED
        };
        parts.extend(stool.build());
    }
    parts.extend(snail([0.26, 0.10, -0.66], 0.9, 0.24));
    let mut cluster = nest(firm(ground), parts);
    attach(
        &mut cluster,
        fx::crystal_shards([0.0, 1.1, 0.0], 0x0C15_7A11),
    );
    cluster
}
