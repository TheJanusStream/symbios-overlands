//! Scrap heap - an Industrial-Park prop for the poor end: what a closed
//! works leaves behind the fence. A gear as tall as a child leans on a pile
//! of girders and pipe, a burst drum rusts beside it, and a birch has come
//! up through the middle and turned gold.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    bind, cut_round, firm, helix, id_quat, jitter, nest, plus, prim, quat_mul, quat_x, quat_y,
    quat_z, slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{barrel, collar, rod};
use super::ruin::{birch, tuft};

pub struct ScrapHeap;

impl CatalogueEntry for ScrapHeap {
    fn slug(&self) -> &'static str {
        "scrap_heap"
    }
    fn name(&self) -> &'static str {
        "Scrap Heap"
    }
    fn description(&self) -> &'static str {
        "Rusted girders, pipe and a great gear, with a young birch grown gold through the middle of them."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A girder `long` metres, its middle at `at`: a web between two flanges.
fn girder(at: [f32; 3], turn: Fp4, long: f32, coat: Coat) -> Vec<Generator> {
    let put = |p: [f32; 3]| plus(at, turned(turn, p));
    vec![
        tipped(slab([long - 0.03, 0.20, 0.03], put([0.0; 3]), coat), turn),
        tipped(slab([long, 0.035, 0.17], put([0.0, 0.10, 0.0]), coat), turn),
        tipped(
            slab([long, 0.035, 0.17], put([0.0, -0.10, 0.0]), coat),
            turn,
        ),
    ]
}

/// The great gear, `radius` across half, about `at`: a rim with its teeth,
/// six spokes and a hub.
fn gear(at: [f32; 3], turn: Fp4, radius: f32) -> Vec<Generator> {
    let put = |p: [f32; 3]| plus(at, turned(turn, p));
    let mut rim = cut_round(
        &[
            (radius * 0.80, -0.075),
            (radius * 0.92, -0.075),
            (radius * 0.92, 0.075),
            (radius * 0.80, 0.075),
            (radius * 0.80, -0.075),
        ],
        28,
        at,
        Coat::Rust,
    );
    rim.transform.rotation = turn;
    let mut out = vec![
        rim,
        collar(
            at,
            turned(turn, [0.0, 1.0, 0.0]),
            [radius * 0.2, 0.26],
            Coat::Steel,
        ),
    ];
    for i in 0..6 {
        let a = TAU * i as f32 / 6.0;
        let spoke = quat_mul(turn, quat_y(-a));
        let mid = put([a.cos() * radius * 0.48, 0.0, a.sin() * radius * 0.48]);
        out.push(tipped(
            slab([radius * 0.7, 0.05, 0.10], mid, Coat::Wood),
            spoke,
        ));
    }
    for i in 0..18 {
        let a = TAU * i as f32 / 18.0;
        let tooth = quat_mul(turn, quat_y(-a));
        let mid = put([a.cos() * radius * 0.955, 0.0, a.sin() * radius * 0.955]);
        out.push(tipped(
            slab([radius * 0.12, 0.13, 0.115], mid, Coat::Wood),
            tooth,
        ));
    }
    out
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    // Girders over each other, a red one still painted.
    parts.extend(girder([0.10, 0.18, 0.15], quat_y(0.25), 2.6, Coat::Wood));
    parts.extend(girder(
        [-0.05, 0.42, 0.25],
        quat_mul(quat_y(-0.75), quat_z(0.07)),
        2.3,
        Coat::Red,
    ));
    parts.extend(girder(
        [0.35, 0.62, 0.05],
        quat_mul(quat_y(0.95), quat_z(-0.12)),
        1.9,
        Coat::Wood,
    ));
    parts.extend(girder(
        [-0.62, 0.70, 0.35],
        quat_mul(quat_y(0.4), quat_z(0.52)),
        1.7,
        Coat::Steel,
    ));
    // Pipe in three paints.
    for (i, coat) in [Coat::Yellow, Coat::Green, Coat::Blue, Coat::Wood]
        .into_iter()
        .enumerate()
    {
        let (x, r) = (0.62 + 0.18 * i as f32, 0.075);
        let lift = 0.13 + 0.05 * jitter(i, 2).abs();
        parts.push(rod(
            [x, lift, -0.62 + 0.1 * jitter(i, 5)],
            [x - 0.32, lift + 0.42, 1.05 + 0.1 * jitter(i, 8)],
            r,
            coat,
        ));
    }
    // The gear, leaning back on them.
    let lean = quat_mul(quat_y(0.28), quat_x(1.30));
    parts.extend(gear([-0.38, 0.79, -0.56], lean, 0.80));

    // A drum on its side, another standing, dented.
    let mut drum = firm(barrel([1.14, 0.34, -0.86], Coat::Rust));
    drum.transform.rotation = quat_mul(quat_y(-0.5), quat_x(std::f32::consts::FRAC_PI_2));
    parts.push(drum);
    parts.push(firm(barrel([-1.14, 0.08, 0.72], Coat::Rust)));
    parts.push(collar(
        [-1.14, 0.52, 0.72],
        [0.0, 1.0, 0.0],
        [0.313, 0.2],
        Coat::Yellow,
    ));
    // A spring off a wagon.
    parts.push(prim(
        helix(0.16, 0.026, 0.13, 4.0, 10, Coat::Rust.into()),
        [-1.16, 0.34, -0.40],
        id_quat(),
    ));

    // What grows there.
    parts.extend(birch([0.16, 0.1, 0.62], 3.3, 5));
    for (i, at) in [
        [1.1, 0.08, 0.35],
        [-0.95, 0.08, -1.0],
        [0.55, 0.08, -1.12],
        [-0.6, 0.08, 1.05],
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(tuft(at, 0.30 + 0.06 * jitter(i, 4), i));
    }

    let mut bed = firm(cut_round(
        &[
            (0.0, 0.0),
            (1.49, 0.0),
            (1.38, 0.09),
            (0.9, 0.13),
            (0.0, 0.14),
        ],
        18,
        [0.0; 3],
        Coat::Setts,
    ));
    bed.transform.rotation = id_quat();
    nest(bed, bind(parts))
}
