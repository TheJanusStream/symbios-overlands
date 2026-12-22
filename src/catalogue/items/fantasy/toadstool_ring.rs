//! Toadstool ring - a High-Fantasy *poor* prop. Red toadstools have come up
//! in a ring overnight, big and small, and in the middle of it stands what
//! the little folk left: a stump for a table, two acorn cups and a candle.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{boss, cushion, cut_round, firm, jitter, nest, round, thrown};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::growth::{RED, Toadstool, snail, tuft};
use super::ornament::candle;

pub struct ToadstoolRing;

impl CatalogueEntry for ToadstoolRing {
    fn slug(&self) -> &'static str {
        "toadstool_ring"
    }
    fn name(&self) -> &'static str {
        "Toadstool Ring"
    }
    fn description(&self) -> &'static str {
        "Red toadstools in a ring in the moss, a stump laid as a table for the little folk in its middle."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_POOR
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

/// Each toadstool of the ring: its height and its cap's radius.
const RING: [[f32; 2]; 9] = [
    [0.66, 0.30],
    [0.30, 0.13],
    [0.46, 0.22],
    [0.22, 0.10],
    [0.58, 0.25],
    [0.34, 0.17],
    [0.18, 0.08],
    [0.50, 0.24],
    [0.28, 0.12],
];

/// The table, and what is on it.
fn table() -> Vec<Generator> {
    let stump = [
        (0.23, 0.02),
        (0.17, 0.12),
        (0.15, 0.27),
        (0.155, 0.31),
        (0.0, 0.32),
    ];
    let mut parts = vec![
        firm(cut_round(&stump, 14, [0.0; 3], Coat::Bark)),
        cut_round(
            &[(0.14, 0.30), (0.135, 0.328), (0.0, 0.33)],
            14,
            [0.0; 3],
            Coat::Cream,
        ),
    ];
    for [x, z] in [[-0.075, -0.03], [0.07, 0.05]] {
        let cup = [
            (0.0, 0.0),
            (0.028, 0.010),
            (0.036, 0.035),
            (0.028, 0.033),
            (0.0, 0.02),
        ];
        parts.push(thrown(&cup, 10, [x, 0.33, z], Coat::Wood));
    }
    parts.extend(candle([0.02, 0.33, -0.06], 0.07, None));
    // Pebbles for stools.
    for i in 0..4 {
        let turn = TAU * i as f32 / 4.0 + 0.6;
        parts.push(cushion(
            [0.065, 0.05, 0.06],
            [0.7, 0.9],
            [6, 10],
            round(turn, 0.33, 0.12),
            Coat::Rock,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let ground = cushion([1.0, 0.13, 0.98], [0.7, 1.0], [8, 22], [0.0; 3], Coat::Moss);
    let mut parts = table();
    for (i, [height, radius]) in RING.into_iter().enumerate() {
        let turn = TAU * i as f32 / RING.len() as f32 - 1.1;
        let stool = Toadstool {
            foot: round(turn, 0.74 + 0.06 * jitter(i, 1), 0.05),
            height,
            radius,
            // They lean out, each its own way.
            turn: turn + 0.6 * jitter(i, 2),
            lean: 0.20 + 0.10 * jitter(i, 3),
            spots: if radius > 0.15 { 9 } else { 5 },
            ..RED
        };
        parts.extend(stool.build());
    }
    for (i, turn) in [0.35, 2.3, 3.9, 5.6].into_iter().enumerate() {
        parts.push(tuft(
            round(turn, 0.62, 0.11),
            [0.17, 0.08, 0.15],
            6,
            i + 1,
            [Coat::Leaf, Coat::Moss][i % 2],
        ));
    }
    for i in 0..9 {
        let at = round(2.1 * i as f32, 0.44 + 0.05 * (i % 5) as f32, 0.135);
        parts.push(boss(
            [0.024, 0.018, 0.024],
            [4, 6],
            at,
            [Coat::Cream, Coat::Blossom][i % 2],
        ));
    }
    parts.extend(snail([0.42, 0.09, -0.52], 2.4, 0.22));
    nest(firm(ground), parts)
}
