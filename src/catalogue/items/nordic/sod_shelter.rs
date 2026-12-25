//! Sod shelter - a Nordic secondary for the poor. An old boat turned keel up
//! on three walls of cut sods, grass and flowers seeding themselves on both;
//! under it a sheepskin, a net, and a pot over a small fire.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::fire::{Blaze, Fire};
use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, boss, carried, cushion, drum, firm, footing, hoop, id_quat, limb, nest, quat_mul,
    quat_x, quat_y, quat_z, slab, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::bird;
use super::carving::Carving;
use super::coats::Coat;
use super::green::grass;
use super::hull::Hull;
use super::roofs::pole;

pub struct SodShelter;

impl CatalogueEntry for SodShelter {
    fn slug(&self) -> &'static str {
        "sod_shelter"
    }
    fn name(&self) -> &'static str {
        "Sod Shelter"
    }
    fn description(&self) -> &'static str {
        "An old boat turned keel up on walls of cut sods, with a sheepskin and a pot over a small fire beneath."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Nordic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::NORDIC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const HULL: Hull = Hull {
    half: 2.35,
    beam: 1.55,
    depth: 0.92,
    sheer: 0.42,
    rocker: 0.34,
    strakes: 7,
};
/// The height of its keel, turned up.
const KEEL: f32 = 2.62;

/// The boat, drawn keel down and turned over.
fn boat() -> Vec<Generator> {
    let mut parts: Vec<Generator> = HULL
        .planks(
            [Coat::TarStaves(0.08), Coat::Staves(0.08)],
            Coat::Blue,
            Coat::Tarred,
        )
        .into_iter()
        .enumerate()
        .map(|(i, part)| if i % 2 == 0 { firm(part) } else { part })
        .collect();
    for e in [-1.0, 1.0] {
        parts.push(HULL.stem(
            e,
            &[[0.06, 0.52, 0.10], [0.22, 0.95, 0.095], [0.34, 1.42, 0.080]],
            Coat::Tarred,
        ));
    }
    // The keel's plank on what is now the ridge, and ribs inside.
    parts.push(firm(limb(
        &[
            [-1.95, HULL.keel(1.95) - 0.06, 0.0, 0.075],
            [-0.9, HULL.keel(0.9) - 0.06, 0.0, 0.085],
            [0.9, HULL.keel(0.9) - 0.06, 0.0, 0.085],
            [1.95, HULL.keel(1.95) - 0.06, 0.0, 0.075],
        ],
        [8, 3],
        Coat::Tarred,
    )));
    for x in [-1.2, 0.0, 1.2] {
        let rib: Vec<[f32; 4]> = [-1.0_f32, -0.75, -0.45, 0.0, 0.45, 0.75, 1.0]
            .map(|up| {
                let [y, z] = HULL.skin(x, up.abs());
                [x, y + 0.09, up.signum() * (z - 0.09).max(0.0), 0.05]
            })
            .to_vec();
        parts.push(limb(&rib, [6, 3], Coat::Honey));
    }
    carried(
        parts,
        [0.0, KEEL, 0.05],
        quat_mul(quat_z(0.035), quat_x(PI)),
        1.0,
    )
}

/// Three walls of sods, a stone or two at their feet.
fn walls() -> Vec<Generator> {
    let sod =
        |half: [f32; 3], at: [f32; 3]| firm(cushion(half, [0.35, 0.3], [10, 24], at, Coat::Sods));
    vec![
        sod([2.05, 0.92, 0.42], [0.0, 0.72, 1.22]),
        sod([0.42, 0.78, 1.30], [-1.92, 0.60, 0.22]),
        sod([0.42, 0.78, 1.30], [1.92, 0.60, 0.22]),
    ]
}

/// What the shelter shelters.
fn within() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (x, lean) in [(-1.30, 0.05), (1.28, -0.06)] {
        parts.push(firm(pole(
            [x, 0.0, -1.18],
            [x + lean, 1.66, -1.18],
            0.075,
            Coat::Birch,
        )));
    }
    // A bed of planks with a fleece and a madder blanket.
    parts.push(firm(worn(
        [1.65, 0.30, 0.72],
        0.05,
        [-0.62, 0.33, 0.44],
        Coat::Pine(0.14),
    )));
    parts.push(cushion(
        [0.80, 0.09, 0.38],
        [0.6, 0.4],
        [6, 18],
        [-0.62, 0.51, 0.42],
        Coat::Fleece,
    ));
    parts.push(cushion(
        [0.42, 0.085, 0.41],
        [0.5, 0.3],
        [6, 16],
        [-0.92, 0.55, 0.41],
        Coat::Madder,
    ));
    // The fire in its ring of stones, a pot hung over it from three sticks.
    let at = [0.86, 0.0, -0.62];
    let mut stones = Carving::new();
    for i in 0..8 {
        let a = std::f32::consts::TAU * i as f32 / 8.0;
        let (s, c) = a.sin_cos();
        stones.plate(Coat::Stone, [0.30 * c, 0.24, 0.30 * s], [0.095, 0.08], 0.16);
    }
    parts.push(stones.at(at, id_quat()));
    parts.push(boss(
        [0.24, 0.09, 0.24],
        [6, 14],
        [at[0], 0.22, at[2]],
        Coat::Coals,
    ));
    parts.push(
        Fire::of(Blaze::Campfire, 0.8)
            .lit(Lamp::Flame { over: 0.6 })
            .at([at[0], 0.27, at[2]], 0x50D_F12E),
    );
    let mut tripod = Carving::new();
    for i in 0..3 {
        let a = 2.094 * i as f32 + 0.5;
        tripod.bar(
            Coat::Tarred,
            [0.52 * a.cos(), 0.14, 0.52 * a.sin()],
            [-0.03 * a.cos(), 1.32, -0.03 * a.sin()],
            [0.035, 0.035],
        );
    }
    tripod.bar(
        Coat::Iron,
        [0.0, 0.92, 0.0],
        [0.0, 1.27, 0.0],
        [0.014, 0.014],
    );
    parts.push(tripod.at(at, id_quat()));
    let pot = [
        (0.0, 0.0),
        (0.12, 0.01),
        (0.185, 0.10),
        (0.17, 0.20),
        (0.185, 0.23),
        (0.15, 0.21),
        (0.0, 0.16),
    ];
    parts.push(thrown(&pot, 16, [at[0], 0.70, at[2]], Coat::Iron));
    // A cask at the door, a string of fish, the oars it no longer needs.
    parts.push(firm(drum(
        0.24,
        0.62,
        14,
        [-1.62, 0.36, -1.32],
        Coat::Staves(0.07),
    )));
    for up in [0.18, 0.56] {
        parts.push(hoop(
            [0.243, 0.018],
            [5, 16],
            [-1.62, up, -1.32],
            Coat::Iron,
        ));
    }
    let mut c = Carving::new();
    for i in 0..5 {
        let x = 0.52 - 0.26 * i as f32;
        let y = 1.52 + 0.0615 * x.abs();
        c.stroke(
            Coat::Fish,
            [x, y - 0.30, 0.0],
            [x, y - 0.02, 0.0],
            [0.12, 0.035],
            0.75,
        );
        c.stroke(
            Coat::Fish,
            [x, y - 0.30, 0.0],
            [x, y - 0.42, 0.0],
            [0.12, 0.035],
            0.35,
        );
    }
    c.bar(
        Coat::Rope,
        [1.30, 1.58, 0.0],
        [0.0, 1.50, 0.0],
        [0.018, 0.018],
    );
    c.bar(
        Coat::Rope,
        [0.0, 1.50, 0.0],
        [-1.26, 1.58, 0.0],
        [0.018, 0.018],
    );
    parts.push(c.at([0.0, 0.0, -1.18], id_quat()));
    let mut oars = Carving::new();
    for (x, lean) in [(0.0, 0.10), (0.16, 0.0)] {
        oars.bar(
            Coat::Honey,
            [x, 0.0, 0.0],
            [x + lean, 2.0, 0.42],
            [0.05, 0.05],
        );
        oars.bar(
            Coat::Red,
            [x + lean, 1.55, 0.325],
            [x + lean * 1.1, 2.15, 0.45],
            [0.15, 0.035],
        );
    }
    parts.push(oars.at([1.62, 0.12, -1.58], quat_y(0.0)));
    parts
}

fn build_tree() -> Generator {
    let floor = firm(cushion(
        [2.40, 0.42, 1.72],
        [0.3, 0.35],
        [8, 28],
        [0.0, -0.20, 0.0],
        Coat::Turf,
    ));
    let mut parts = walls();
    parts.extend(boat());
    parts.extend(within());
    parts.push(firm(slab(
        [1.1, 0.10, 0.6],
        [0.2, 0.18, -1.62],
        Coat::Granite,
    )));
    parts.push(tipped(
        cushion(
            [0.42, 0.10, 0.30],
            [0.8, 0.5],
            [6, 12],
            [-0.55, 0.20, -1.70],
            Coat::Granite,
        ),
        quat_y(0.4),
    ));
    let mut tufts = Vec::new();
    for i in 0..9 {
        let x = -1.7 + 0.425 * i as f32;
        tufts.push([x, 1.40 - 0.08 * (i % 2) as f32, 1.52]);
    }
    for (x, z) in [
        (-2.0, -0.6),
        (-2.18, 0.1),
        (-2.1, 0.7),
        (2.05, -0.55),
        (2.2, 0.2),
        (2.08, 0.8),
    ] {
        tufts.push([x, 1.24, z]);
    }
    for (x, z) in [
        (-2.2, -1.25),
        (2.3, -0.95),
        (0.9, -1.55),
        (-1.05, -1.6),
        (2.1, 1.3),
    ] {
        tufts.push([x, 0.18, z]);
    }
    parts.extend(grass(&tufts, 0.32, 11));
    parts.extend(bird([-1.35, KEEL + 0.0, 0.06], -FRAC_PI_2 - 0.6, 0.8, true));
    let mut shelter = nest(floor, parts);
    attach(&mut shelter, footing(4.0, 2.7, [0.0, 0.0], 3.0));
    shelter
}
