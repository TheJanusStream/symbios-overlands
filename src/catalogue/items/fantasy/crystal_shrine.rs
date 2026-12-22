//! Crystal shrine - a High-Fantasy secondary. Six slender stone stems rise
//! from round steps, branch into pointed arches and close over the middle
//! like a flower's ribs, a small slate hat on top. Under them golden claws
//! hold a great amethyst that sings, candles and small crystals round it.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cut_round, firm, footing_disc, hoop, limb, nest, quat_mul, quat_y, quat_z, round,
    thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::building::Hat;
use super::coats::Coat;
use super::fx;
use super::growth::{tuft, wisteria};
use super::ornament::{candle, crystal, glint, star};

pub struct CrystalShrine;

impl CatalogueEntry for CrystalShrine {
    fn slug(&self) -> &'static str {
        "crystal_shrine"
    }
    fn name(&self) -> &'static str {
        "Crystal Shrine"
    }
    fn description(&self) -> &'static str {
        "Six stone stems branch into a slate-hatted canopy over a great singing amethyst held in golden claws."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const STEMS: usize = 6;
/// The floor under the canopy, and how far out the stems stand on it.
const FLOOR: f32 = 0.78;
const RING: f32 = 1.86;
/// Where the arches spring.
const SPRING: f32 = 3.05;

/// The way to a stem: the front is between two of them.
fn way(i: usize) -> f32 {
    TAU * (i as f32 + 0.5) / STEMS as f32 - TAU / 4.0
}

/// A stem and the rib it goes over into, its collars, and the arch to the
/// next one.
fn stem(i: usize) -> Vec<Generator> {
    let turn = way(i);
    let on = |out: f32, y: f32, thick: f32| {
        let [x, y, z] = round(turn, out, y);
        [x, y, z, thick]
    };
    let foot = [
        (0.0, 0.0),
        (0.30, 0.0),
        (0.29, 0.10),
        (0.19, 0.20),
        (0.21, 0.27),
        (0.14, 0.36),
        (0.0, 0.40),
    ];
    let collar = |y: f32, r: f32| hoop([r, 0.036], [6, 14], round(turn, RING, y), Coat::Gold);
    let mut parts = vec![
        firm(thrown(
            &foot,
            14,
            round(turn, RING, FLOOR - 0.02),
            Coat::Smooth,
        )),
        firm(limb(
            &[
                on(RING, FLOOR + 0.20, 0.135),
                on(RING, FLOOR + 1.2, 0.118),
                on(RING, SPRING, 0.115),
            ],
            [10, 2],
            Coat::Smooth,
        )),
        limb(
            &[
                on(RING, SPRING - 0.05, 0.115),
                on(RING + 0.03, 3.55, 0.105),
                on(1.72, 4.05, 0.100),
                on(1.25, 4.55, 0.095),
                on(0.80, 4.95, 0.090),
                on(0.52, 5.42, 0.080),
                on(0.42, 5.75, 0.070),
            ],
            [8, 2],
            Coat::Pale,
        ),
        collar(FLOOR + 1.25, 0.128),
        collar(SPRING - 0.05, 0.135),
    ];
    // Crockets up the rib's back: buds of gold.
    for (out, y) in [(1.86, 3.95), (1.42, 4.52), (0.92, 4.98)] {
        parts.push(boss(
            [0.065, 0.085, 0.065],
            [6, 8],
            round(turn, out, y + 0.06),
            Coat::Gold,
        ));
    }
    // The arch to the next stem, on their chord, its point under a glint.
    let next = way(i + 1);
    let mid = (turn + next) / 2.0;
    let flat = RING * (TAU / STEMS as f32 / 2.0).cos();
    let half = RING * (TAU / STEMS as f32 / 2.0).sin();
    let arch: Vec<[f32; 4]> = [
        [-1.0, 0.0, 0.085],
        [-0.93, 0.34, 0.080],
        [-0.60, 0.72, 0.074],
        [-0.20, 0.95, 0.068],
        [0.0, 1.22, 0.060],
        [0.20, 0.95, 0.068],
        [0.60, 0.72, 0.074],
        [0.93, 0.34, 0.080],
        [1.0, 0.0, 0.085],
    ]
    .into_iter()
    .map(|[along, up, thick]| {
        let [cx, _, cz] = round(mid, flat, 0.0);
        let side = along * half;
        [
            cx - side * mid.sin(),
            SPRING + up,
            cz + side * mid.cos(),
            thick,
        ]
    })
    .collect();
    parts.push(limb(&arch, [7, 3], Coat::Smooth));
    let mut point = glint([0.0; 3], 0.19, Coat::Gold);
    point.transform.translation.0 = round(mid, flat, SPRING + 1.33);
    point.transform.rotation = quat_y(-mid - TAU / 4.0);
    parts.push(point);
    parts
}

/// The great crystal in its claws, the small ones that came up round it,
/// and the candles.
fn altar() -> Vec<Generator> {
    let foot = [
        (0.0, 0.0),
        (0.80, 0.0),
        (0.78, 0.12),
        (0.50, 0.20),
        (0.34, 0.42),
        (0.40, 0.56),
        (0.60, 0.68),
        (0.58, 0.76),
        (0.0, 0.76),
    ];
    let mut parts = vec![firm(thrown(
        &foot,
        22,
        [0.0, FLOOR - 0.02, 0.0],
        Coat::Smooth,
    ))];
    let table = FLOOR + 0.72;
    let mut great = crystal(
        [0.0, table + 0.06, 0.0],
        0.34,
        2.10,
        quat_z(0.05),
        Coat::AmethystGem,
    );
    great[0] = firm(great[0].clone());
    great[0].audio = fx::crystal_shimmer();
    parts.extend(great);
    for i in 0..5 {
        let turn = TAU * i as f32 / 5.0 + 0.3;
        let on = |out: f32, up: f32, thick: f32| {
            let [x, y, z] = round(turn, out, table + up);
            [x, y, z, thick]
        };
        parts.push(limb(
            &[
                on(0.30, -0.05, 0.055),
                on(0.55, 0.06, 0.062),
                on(0.62, 0.34, 0.055),
                on(0.50, 0.66, 0.042),
                on(0.36, 0.86, 0.018),
            ],
            [7, 3],
            Coat::Gold,
        ));
    }
    for i in 0..7 {
        let turn = TAU * i as f32 / 7.0;
        let lean = quat_mul(quat_y(-turn), quat_z(-0.45));
        let tall = 0.34 + 0.13 * (i % 3) as f32;
        // The one before the visitor shines, and lights the hall.
        let lamp = i == 5;
        let coat = match i % 2 {
            _ if lamp => Coat::Violetlight,
            0 => Coat::ManaGem,
            _ => Coat::AmethystGem,
        };
        let mut shard = crystal(round(turn, 0.76, FLOOR - 0.05), 0.075, tall, lean, coat);
        if lamp {
            shard[0] = lit(shard[0].clone(), Lamp::Bulb { over: 1.8 });
        }
        parts.extend(shard);
    }
    for (i, turn) in [-1.95, -1.68, -1.30, 0.3, 2.6].into_iter().enumerate() {
        let tall = [0.24, 0.14, 0.20, 0.17, 0.26][i];
        parts.extend(candle(round(turn, 1.32, FLOOR), tall, None));
    }
    parts
}

fn build_tree() -> Generator {
    let step = |r: f32, from: f32, top: f32, coat: Coat| {
        let line = [
            (r, from),
            (r, top - 0.07),
            (r + 0.05, top - 0.05),
            (r, top),
            (0.0, top),
        ];
        firm(cut_round(&line, 30, [0.0; 3], coat))
    };
    let base = step(3.0, -0.30, 0.26, Coat::Stone);
    let mut parts = vec![
        step(2.64, 0.10, 0.52, Coat::Stone),
        step(2.26, 0.30, FLOOR, Coat::Smooth),
        hoop([1.55, 0.022], [5, 36], [0.0, FLOOR, 0.0], Coat::Gold),
    ];
    for i in 0..STEMS {
        parts.extend(stem(i));
    }
    parts.extend(altar());
    // The hat over it all.
    let hat = Hat {
        eaves: [0.0, 5.62, 0.0],
        radius: 0.86,
        height: 2.15,
        lean: [0.42, 0.10],
        slates: Coat::Violet,
        trim: Coat::Gold,
    };
    parts.extend(hat.build());
    parts.push(hat.band(0.48));
    let [x, y, z] = hat.tip();
    parts.extend(star([x, y - 0.22, z], 0.21, Coat::Gold));
    // What grows on it: moss on the steps, wisteria on the back arches.
    for (i, (turn, reach)) in [(0.52, 0.34), (2.62, 0.40), (1.57, 0.30)]
        .into_iter()
        .enumerate()
    {
        parts.push(tuft(
            round(turn, 2.42, 0.56),
            [0.40, 0.17, 0.36],
            9,
            i,
            Coat::Leaf,
        ));
        parts.push(tuft(
            round(turn + 0.17, 2.72, 0.28),
            [reach, 0.13, 0.27],
            8,
            i + 3,
            Coat::Moss,
        ));
    }
    for i in 0..5 {
        let turn = way(1 + i) + 0.05 * (i as f32 - 2.0);
        parts.push(tuft(
            round(turn, 1.88, 3.55 + 0.1 * (i % 2) as f32),
            [0.36, 0.22, 0.36],
            8,
            i + 5,
            [Coat::Leaf, Coat::Blossom][i % 2],
        ));
        parts.push(wisteria(
            round(turn, 1.95, 3.48),
            0.62 + 0.10 * (i % 3) as f32,
            0.12,
        ));
    }
    parts.push(footing_disc(2.95, 5.0));
    let mut shrine = nest(base, parts);
    attach(
        &mut shrine,
        fx::crystal_shards([0.0, 3.0, 0.0], 0x0C15_7A15),
    );
    shrine
}
