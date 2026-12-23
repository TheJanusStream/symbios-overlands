//! Koi pond - a Feudal-Japan prop (#972). A round pool among mossy rocks: an
//! arched vermilion bridge over it, a red maple leaning across, carp at the
//! water's face, and a bamboo spout that fills it.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::WaterDrip;
use crate::catalogue::items::util::{
    bind, boss, cut_round, firm, hoop, jitter, limb, nest, round, slab, tipped, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{Bough, Tree, cane, carp, iris, lily, rock};
use super::joinery::{onion, set};
use super::roofs::bar;

pub struct KoiPond;

impl CatalogueEntry for KoiPond {
    fn slug(&self) -> &'static str {
        "koi_pond"
    }
    fn name(&self) -> &'static str {
        "Koi Pond"
    }
    fn description(&self) -> &'static str {
        "Carp circle in a dark pool under an arched vermilion bridge and a leaning red maple."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The pool's radius and the height of the water.
const POOL: f32 = 1.95;
const WATER: f32 = 0.24;
/// The bridge: half its span, how high it stands over its ends, and the turn
/// it crosses the pool at.
const SPAN: f32 = 2.10;
const ARCH: f32 = 0.66;
const CROSSING: f32 = 0.5;

/// The height of the bridge's deck `x` from its middle.
fn deck(x: f32) -> f32 {
    0.30 + ARCH * (1.0 - (x / SPAN).powi(2))
}

/// The bridge, along X, its middle over the origin.
fn bridge() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut plain = Vec::new();
    let steps = 9;
    let at = |k: f32| SPAN * (2.0 * k / steps as f32 - 1.0);
    for k in 0..steps {
        let (a, b) = (at(k as f32), at(k as f32 + 1.0));
        let wide = 0.88 - 0.006 * (k % 2) as f32;
        parts.push(firm(bar(
            [a - 0.02, deck(a) - 0.04, 0.0],
            [b + 0.02, deck(b) - 0.04, 0.0],
            [wide, 0.075],
            Coat::Vermilion,
        )));
        // Treads across it, and its two bowed beams.
        for i in 0..2 {
            let x = a + (b - a) * (i as f32 + 0.5) / 2.0;
            plain.push(slab(
                [0.055, 0.03, 0.80],
                [x, deck(x) + 0.008, 0.0],
                Coat::DeepRed,
            ));
        }
        for z in [-0.45, 0.45] {
            plain.push(bar(
                [a - 0.01, deck(a) - 0.10, z],
                [b + 0.01, deck(b) - 0.10, z],
                [0.075 - 0.004 * (k % 2) as f32, 0.17],
                Coat::DeepRed,
            ));
            for (up, thick) in [(0.62, 0.062), (0.36, 0.040)] {
                plain.push(bar(
                    [a - 0.01, deck(a) + up, z],
                    [b + 0.01, deck(b) + up, z],
                    [thick - 0.003 * (k % 2) as f32, thick],
                    Coat::Vermilion,
                ));
            }
        }
    }
    for z in [-0.45, 0.45] {
        for i in 0..5 {
            let x = SPAN * 0.94 * (i as f32 / 2.0 - 1.0);
            let end = i == 0 || i == 4;
            let (thick, high) = if end { (0.105, 0.86) } else { (0.062, 0.62) };
            let foot = deck(x) - 0.16;
            plain.push(slab(
                [thick, high + 0.12, thick],
                [x, foot + (high + 0.12) / 2.0, z],
                Coat::Vermilion,
            ));
            if end {
                plain.push(slab(
                    [thick + 0.02, 0.05, thick + 0.02],
                    [x, foot + high + 0.05, z],
                    Coat::Black,
                ));
                plain.push(onion([x, foot + high + 0.12, z], 0.062, Coat::Gold));
            }
        }
    }
    parts.extend(bind(plain));
    parts
}

fn build_tree() -> Generator {
    // The pool: a shore of earth with the water let into it.
    let root = firm(cut_round(
        &[
            (0.0, -0.35),
            (2.22, -0.35),
            (2.16, 0.10),
            (1.98, 0.17),
            (0.0, 0.17),
        ],
        24,
        [0.0; 3],
        Coat::DarkStone,
    ));
    let mut parts = vec![cut_round(
        &[(0.0, 0.0), (POOL, 0.0), (POOL, WATER), (0.0, WATER)],
        28,
        [0.0; 3],
        Coat::Water,
    )];
    // Rocks round it, large and small by turns, moss on every third.
    let count = 17;
    for (i, turn) in turns(count) {
        let r = 0.27 + 0.11 * jitter(i, 2);
        let coat = [Coat::Granite, Coat::DarkStone, Coat::Granite][i % 3];
        let at = round(turn + 0.05 * jitter(i, 4), 2.02 + 0.05 * jitter(i, 6), 0.14);
        parts.push(rock(
            at,
            [r * 1.15, r * (0.80 + 0.2 * jitter(i, 8)), r],
            1.4 * i as f32,
            coat,
        ));
        if i % 3 == 1 {
            let at = round(turn, 2.05, 0.18 + r * 0.55);
            parts.push(rock(
                at,
                [r * 0.8, r * 0.32, r * 0.72],
                0.9 * i as f32,
                Coat::Moss,
            ));
        }
    }
    parts.extend(set(bridge(), [0.0; 3], CROSSING));
    // The carp, circling, each in its ripple.
    let spots = [
        (0.70, 1.05, 0.86, 0),
        (2.35, 1.25, 0.70, 1),
        (3.75, 0.95, 0.80, 0),
        (4.75, 1.35, 0.72, 2),
        (5.75, 1.45, 0.66, 1),
    ];
    for (k, (turn, out, long, kind)) in spots.into_iter().enumerate() {
        let [x, y, z] = round(turn, out, WATER - 0.02);
        parts.extend(carp(
            [x, y, z],
            turn + FRAC_PI_2 + 0.35 * jitter(k, 3),
            long,
            kind,
        ));
        if k < 3 {
            for (r, up) in [(0.50, 0.004), (0.66, 0.003)] {
                parts.push(hoop(
                    [r * long, 0.010],
                    [4, 26],
                    [x, WATER + up, z],
                    Coat::Ripple,
                ));
            }
        }
    }
    let mut pads = Vec::new();
    for (i, (turn, out, r)) in [
        (1.35, 1.55, 0.26),
        (1.62, 1.28, 0.18),
        (4.20, 1.62, 0.24),
        (4.42, 1.50, 0.15),
        (2.95, 1.60, 0.20),
    ]
    .into_iter()
    .enumerate()
    {
        let at = round(turn, out, WATER + 0.012 + 0.002 * i as f32);
        pads.extend(lily(at, r, 1.7 * i as f32, i % 2 == 0 && i < 4));
    }
    parts.extend(bind(pads));
    // The maple leans over the water from behind.
    let bough = |on, to, wide| Bough { on, to, wide };
    parts.extend(Tree::Maple.grown(
        &[
            [1.75, 0.0, 1.45, 0.17],
            [1.72, 0.62, 1.38, 0.125],
            [1.42, 1.30, 1.12, 0.105],
            [0.92, 1.95, 0.88, 0.075],
            [0.55, 2.45, 0.72, 0.035],
        ],
        &[
            bough(2, [1.98, 1.85, 0.45], 1.10),
            bough(2, [1.20, 1.85, 1.85], 1.15),
            bough(3, [0.10, 2.05, 1.10], 1.05),
            bough(4, [0.35, 2.60, 0.50], 1.30),
            bough(3, [1.35, 2.45, 0.80], 1.20),
        ],
        7,
    ));
    // Leaves it let fall on the water.
    let mut fallen = Vec::new();
    for i in 0..7 {
        let turn = 0.6 + 0.35 * i as f32 + 0.2 * jitter(i, 12);
        let at = round(turn, 0.75 + 0.45 * jitter(i, 13).abs(), WATER + 0.008);
        let mut leaf = slab([0.085, 0.012, 0.070], at, Coat::Vermilion);
        leaf.transform.rotation = crate::catalogue::items::util::quat_y(1.3 * i as f32);
        fallen.push(leaf);
    }
    parts.extend(bind(fallen));
    // The spout: a cane on a forked post, water falling from it.
    parts.push(cane(
        [-1.62, 0.0, 1.30],
        0.95,
        0.055,
        [0.0, 0.0],
        Coat::Bamboo,
    ));
    parts.push(cane(
        [-1.95, 0.80, 1.56],
        1.0,
        0.048,
        [1.68, TAU - 0.67],
        Coat::Bamboo,
    ));
    parts.push(limb(
        &[
            [-1.17, 0.72, 0.95, 0.018],
            [-1.12, 0.55, 0.91, 0.020],
            [-1.11, WATER, 0.90, 0.026],
        ],
        [6, 3],
        Coat::Ripple,
    ));
    parts.push(hoop(
        [0.13, 0.012],
        [4, 16],
        [-1.11, WATER + 0.004, 0.90],
        Coat::Ripple,
    ));
    parts.push(tipped(
        boss(
            [0.07, 0.02, 0.07],
            [4, 10],
            [-1.11, WATER, 0.90],
            Coat::Ripple,
        ),
        crate::catalogue::items::util::id_quat(),
    ));
    parts.extend(iris([-1.98, 0.12, -1.05], 0.92, 3, 2));
    let mut root = nest(root, parts);
    // A carp breaking the surface now and then: a low plop, not a trickle.
    root.audio = WaterDrip {
        pitch_hz: 520.0,
        per_sec: 2,
        echo: 0.15,
    }
    .patch();
    root
}
