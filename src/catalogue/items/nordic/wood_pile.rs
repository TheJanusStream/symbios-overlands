//! Wood pile - a poor Nordic prop. The winter's birch, split and stacked
//! between stakes under a roof of bark and sods, with the chopping block and
//! the axe beside it and the farm's cat asleep on top.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    boss, cushion, cylinder_tapered, firm, jitter, limb, nest, plane, prim, quat_mul, quat_x,
    quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carving::Carving;
use super::coats::Coat;
use super::green::grass;
use super::roofs::pole;

pub struct WoodPile;

impl CatalogueEntry for WoodPile {
    fn slug(&self) -> &'static str {
        "wood_pile"
    }
    fn name(&self) -> &'static str {
        "Wood Pile"
    }
    fn description(&self) -> &'static str {
        "Split birch stacked under a bark roof with grass on it, a chopping block, and a cat asleep."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_POOR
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

/// The stack's middle on X, half its width and half a log's length.
const STACK: f32 = -0.30;
const HALF: f32 = 0.80;
const LOG: f32 = 0.30;

/// The logs, a sawn end on each: the big ones first, small ones between.
fn stack() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut log = |x: f32, y: f32, r: f32, i: usize| {
        let shove = 0.045 * jitter(i, 4);
        parts.push(prim(
            cylinder_tapered(
                r,
                2.0 * LOG,
                10,
                0.0,
                if i % 3 == 1 {
                    Coat::Tarred.into()
                } else {
                    Coat::Birch.into()
                },
            ),
            [x, y, shove],
            quat_x(FRAC_PI_2),
        ));
        for (e, turn) in [(-1.0, -FRAC_PI_2), (1.0, FRAC_PI_2)] {
            parts.push(prim(
                plane([2.0 * r, 2.0 * r], Coat::LogEnd.into()),
                [x, y, shove + e * (LOG + 0.009)],
                quat_mul(quat_x(turn), quat_y(1.7 * jitter(i, 6))),
            ));
        }
    };
    let mut i = 0;
    for row in 0..5 {
        let odd = row % 2;
        for c in 0..(6 - odd) {
            let r = 0.128 + 0.012 * jitter(i, 2);
            let x = STACK - 0.665 + 0.266 * (c as f32 + 0.5 * odd as f32);
            log(x, 0.17 + 0.232 * row as f32, r, i);
            i += 1;
        }
    }
    parts
}

/// The stakes that hold it and the bark roof on them, its sods grown over.
fn shed() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            let x = STACK + e * (HALF + 0.07);
            parts.push(firm(pole(
                [x, -0.12, f * 0.24],
                [x + e * 0.10, 1.62 + f * 0.12, f * 0.25],
                0.052,
                Coat::Tarred,
            )));
        }
    }
    let lean = 0.24;
    let on = |part: Generator| tipped(part, quat_x(-lean));
    parts.push(firm(on(slab(
        [2.20, 0.045, 1.16],
        [STACK, 1.55, 0.0],
        Coat::Birch,
    ))));
    parts.push(firm(on(cushion(
        [1.03, 0.085, 0.54],
        [0.5, 0.35],
        [8, 20],
        [STACK, 1.62, 0.0],
        Coat::Turf,
    ))));
    for z in [-0.52, 0.52] {
        let y = 1.60 + z * lean.tan() + 0.03;
        parts.push(tipped(
            prim(
                cylinder_tapered(0.045, 2.32, 8, 0.1, Coat::Tarred.into()),
                [STACK, y, z],
                quat_z(FRAC_PI_2),
            ),
            quat_z(FRAC_PI_2 + 0.02 * z),
        ));
    }
    let blades: Vec<_> = (0..14)
        .map(|i| {
            let x = STACK - 0.92 + 1.84 * (i as f32 + 0.5) / 14.0;
            let z = 0.36 * jitter(i, 12);
            [x, 1.675 + z * lean.tan(), z]
        })
        .collect();
    parts.extend(grass(&blades, 0.22, 3));
    parts
}

/// The cat, curled on the sods where the sun is.
fn cat(at: [f32; 3]) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| [at[0] + x, at[1] + y, at[2] + z];
    let mut parts = vec![
        boss(
            [0.19, 0.095, 0.14],
            [8, 14],
            on(0.0, 0.07, 0.0),
            Coat::Stone,
        ),
        boss(
            [0.078, 0.066, 0.070],
            [8, 12],
            on(0.155, 0.095, -0.085),
            Coat::Stone,
        ),
        limb(
            &[
                [-0.17, 0.05, 0.03, 0.036],
                [-0.19, 0.04, -0.09, 0.034],
                [-0.08, 0.035, -0.17, 0.030],
                [0.07, 0.04, -0.175, 0.024],
            ]
            .map(|[x, y, z, t]| {
                let [a, b, c] = on(x, y, z);
                [a, b, c, t]
            }),
            [7, 3],
            Coat::Chalk,
        ),
    ];
    for z in [-0.13, -0.05] {
        parts.push(tipped(
            crate::catalogue::items::util::tooth(0.026, 0.06, 5, on(0.145, 0.165, z), Coat::Stone),
            quat_x(0.0),
        ));
    }
    parts
}

/// The block with the axe in it, and what has been split round its foot.
fn chopping() -> Vec<Generator> {
    const BLOCK: [f32; 3] = [0.86, 0.0, -0.22];
    let [x, _, z] = BLOCK;
    let mut parts = vec![
        firm(prim(
            cylinder_tapered(0.27, 0.62, 14, 0.06, Coat::Birch.into()),
            [x, 0.22, z],
            quat_x(0.0),
        )),
        prim(
            plane([0.52, 0.52], Coat::LogEnd.into()),
            [x, 0.538, z],
            quat_y(0.4),
        ),
    ];
    let mut c = Carving::new();
    // The haft leans back out of the cut its blade stands in.
    c.bar(
        Coat::Honey,
        [0.10, 0.10, 0.0],
        [0.52, 0.62, 0.0],
        [0.042, 0.034],
    );
    c.stroke(
        Coat::Iron,
        [0.20, 0.17, 0.0],
        [0.045, -0.05, 0.0],
        [0.13, 0.045],
        0.0,
    );
    c.stroke(
        Coat::Steel,
        [0.045, -0.05, 0.0],
        [0.02, -0.085, 0.0],
        [0.15, 0.020],
        0.0,
    );
    for (i, [a, b, turn]) in [
        [-0.35, -0.34, 0.4],
        [0.02, -0.44, 1.5],
        [0.28, -0.30, 2.5],
        [-0.42, 0.10, 0.9],
    ]
    .into_iter()
    .enumerate()
    {
        let (s, co) = f32::sin_cos(turn);
        let y = -0.53 + 0.045 + 0.004 * i as f32;
        c.bar(
            Coat::Honey,
            [a - 0.20 * co, y, b - 0.20 * s],
            [a + 0.20 * co, y + 0.02, b + 0.20 * s],
            [0.12, 0.09],
        );
    }
    parts.push(c.at([x, 0.53, z], quat_y(0.0)));
    parts
}

fn build_tree() -> Generator {
    // The two sills the stack lies on, off the wet ground.
    let sill = firm(slab(
        [2.0 * HALF + 0.30, 0.10, 0.12],
        [STACK, 0.03, -0.17],
        Coat::Tarred,
    ));
    let mut parts = vec![firm(slab(
        [2.0 * HALF + 0.30, 0.10, 0.12],
        [STACK, 0.03, 0.17],
        Coat::Tarred,
    ))];
    // One solid heart for the whole stack: nobody walks between its logs.
    parts.push(firm(slab(
        [2.0 * HALF - 0.16, 1.04, 2.0 * LOG - 0.12],
        [STACK, 0.62, 0.0],
        Coat::Dark,
    )));
    parts.extend(stack());
    parts.extend(shed());
    parts.extend(cat([STACK + 0.35, 1.66, 0.02]));
    parts.extend(chopping());
    nest(sill, parts)
}
