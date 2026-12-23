//! Compost heap - a poor Solarpunk prop. A round pen of woven willow with
//! last year's leaves in it, where the pumpkins that nobody planted have
//! climbed out over the rim, and a fork is left standing.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    assemble, bind, boss, drum, firm, jitter, limb, round, soil, strut, textured, thrown, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{
    Fp, Fp3, Fp64, Generator, SovereignForestFloorConfig, SovereignMaterialSettings,
    SovereignTextureConfig,
};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::plants::{Garden, Plant, outward};

pub struct CompostHeap;

impl CatalogueEntry for CompostHeap {
    fn slug(&self) -> &'static str {
        "compost_heap"
    }
    fn name(&self) -> &'static str {
        "Compost Heap"
    }
    fn description(&self) -> &'static str {
        "Pen of woven willow full of old leaves, with pumpkins climbing out and a fork left in it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_POOR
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

/// Old leaves, brown and yellow.
fn litter() -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        1.1,
        SovereignTextureConfig::ForestFloor(SovereignForestFloorConfig {
            litter_scale: Fp64(5.0),
            coverage: Fp64(0.9),
            color_humus: Fp3([0.10, 0.060, 0.030]),
            color_leaf: Fp3([0.62, 0.36, 0.08]),
            color_leaf_old: Fp3([0.30, 0.16, 0.055]),
            normal_strength: Fp(3.0),
            ..Default::default()
        }),
    )
}

const POSTS: usize = 11;
const PEN: f32 = 0.66;

fn build_tree() -> Generator {
    // The heap is the root: a mound that fills the pen.
    let mut parts = vec![firm(thrown(
        &[
            (0.0, 0.0),
            (0.60, 0.0),
            (0.62, 0.34),
            (0.50, 0.55),
            (0.26, 0.70),
            (0.0, 0.74),
        ],
        18,
        [0.0; 3],
        litter(),
    ))];
    let mut stakes = Vec::new();
    for (i, a) in turns(POSTS) {
        let lean = 0.03 * jitter(i, 1);
        let top = 0.74 + 0.07 * jitter(i, 2);
        stakes.push(strut(
            round(a, PEN, 0.0),
            round(a + lean, PEN + 0.03, top),
            0.026,
            6,
            Coat::Bog.into(),
        ));
    }
    parts.extend(bind(stakes));
    // The withies go before one stake and behind the next; the next row the
    // other way about. The front is lower, where the fork goes in.
    for row in 0..6 {
        let up = 0.07 + 0.105 * row as f32;
        let ends = if row > 3 { [0.10, 0.90] } else { [0.0, 1.0] };
        for half in 0..2 {
            let n = 14;
            let withy: Vec<[f32; 4]> = (0..=n)
                .map(|k| {
                    let share = (half as f32 + k as f32 / n as f32) / 2.0;
                    let share = ends[0] + (ends[1] - ends[0]) * share;
                    let a = -TAU / 4.0 + share * TAU;
                    let weave = ((a * POSTS as f32 / 2.0) + row as f32 * TAU / 2.0).sin();
                    let [x, y, z] = round(a, PEN + 0.035 * weave, up + 0.018 * jitter(k, row + 7));
                    [x, y, z, 0.030]
                })
                .collect();
            let coat = match (row + half) % 3 {
                0 => Coat::Honey,
                1 => Coat::Ash,
                _ => Coat::Clay,
            };
            parts.push(limb(&withy, [5, 2], coat));
        }
    }
    // The fork.
    let (foot, grip) = ([0.16, 0.60, -0.10], [0.30, 1.52, 0.06]);
    parts.push(strut(foot, grip, 0.018, 7, Coat::Ash.into()));
    parts.push(strut(
        [0.24, 1.53, 0.09],
        [0.36, 1.53, 0.03],
        0.020,
        7,
        Coat::Ash.into(),
    ));
    parts.push(strut(
        [0.08, 0.66, -0.06],
        [0.24, 0.66, -0.13],
        0.016,
        6,
        Coat::Shade.into(),
    ));
    // A basket of the day's peelings beside it.
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.13, 0.0),
            (0.19, 0.22),
            (0.17, 0.23),
            (0.12, 0.17),
            (0.0, 0.17),
        ],
        14,
        [-0.62, 0.0, -0.62],
        Coat::Straw,
    )));
    for (i, a) in turns(5) {
        let coat = [
            Coat::Coral,
            Coat::Saffron,
            Coat::Pane(super::coats::Glass::Leaf),
        ][i % 3];
        let [x, y, z] = round(a, 0.075, 0.205 + 0.01 * jitter(i, 4));
        parts.push(boss(
            [0.055, 0.045, 0.05],
            [5, 8],
            [x - 0.62, y, z - 0.62],
            coat,
        ));
    }
    parts.push(drum(0.80, 0.05, 20, [0.0, 0.0, 0.0], soil()));

    let mut bed = Garden::new(3).sides(8).all([
        (Plant::Pumpkin(3.0), [-0.12, 0.70, -0.08], 160.0),
        (Plant::Nasturtium(5.0), [0.45, 0.60, 0.30], 120.0),
        (Plant::Tuft(1.0), [-0.30, 0.62, 0.28], 0.0),
    ]);
    for (i, a) in turns(6) {
        let at = round(a + 0.3 + 0.2 * jitter(i, 5), 0.84, 0.0);
        bed = bed.with(Plant::Tuft(0.9 + 0.3 * jitter(i, 6)), at, outward(a));
    }
    parts.push(bed.grown());
    assemble(parts)
}
