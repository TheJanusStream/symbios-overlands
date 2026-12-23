//! Loading dock - an Industrial-Park secondary structure: a brick goods shed
//! on a platform at the height of a lorry's bed. Three painted doors, each
//! with its picture, so that a carter who cannot read finds his own; one of
//! them stands open on the lit store. A canopy with a round nose hangs over
//! the platform on steel ties, and the works' lorry has drawn up alongside to
//! take a turbine's rotor away. Behind, two painted pipes run round the wall
//! under green windows, on either side of the works' hand.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    bind, cuboid_tapered_xz, cut_round, firm, footing, id_quat, nest, plus, prim, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{Picture, barrel, case, hazard, pipe, plate, rod, shade, stencil, valve};
use super::lorry::{lorry, rotor};

pub struct LoadingDock;

impl CatalogueEntry for LoadingDock {
    fn slug(&self) -> &'static str {
        "loading_dock"
    }
    fn name(&self) -> &'static str {
        "Loading Dock"
    }
    fn description(&self) -> &'static str {
        "A brick goods shed with three painted doors under a canopy, a lorry drawn up with a bright rotor on its bed."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The platform's length, depth and height.
const LONG: f32 = 12.0;
const DEEP: f32 = 7.0;
const DOCK: f32 = 1.2;
/// The shed's front wall and its height over the platform.
const FACE: f32 = -1.75;
const WALL: f32 = 4.3;
/// The middle of the shed, front to back, and half its depth.
const MID: f32 = (FACE + DEEP / 2.0 - 0.15) / 2.0;
const HALF: f32 = (DEEP / 2.0 - 0.15 - FACE) / 2.0;
/// The doors: their middles, half a width and height.
const DOORS: [f32; 3] = [-3.9, 0.0, 3.9];
const DOOR: [f32; 2] = [1.3, 2.9];

/// The shed's walls: piers between the doors, a wall over them, and brick in
/// two colours.
fn shed() -> Vec<Generator> {
    let top = DOCK + WALL;
    let mut out = Vec::new();
    let edge = LONG / 2.0 - 0.15;
    let spans = [
        (-edge, DOORS[0] - DOOR[0]),
        (DOORS[0] + DOOR[0], DOORS[1] - DOOR[0]),
        (DOORS[1] + DOOR[0], DOORS[2] - DOOR[0]),
        (DOORS[2] + DOOR[0], edge),
    ];
    for (a, b) in spans {
        let mid = (a + b) / 2.0;
        out.push(firm(slab(
            [b - a, DOOR[1], 0.4],
            [mid, DOCK + DOOR[1] / 2.0, FACE + 0.2],
            Coat::Buff,
        )));
        // A painted stripe at the height of the eye, and a white line on it.
        out.push(slab(
            [b - a + 0.04, 0.95, 0.4],
            [mid, DOCK + 0.50, FACE + 0.17],
            Coat::Oxblood,
        ));
        out.push(slab(
            [b - a + 0.05, 0.10, 0.4],
            [mid, DOCK + 1.02, FACE + 0.16],
            Coat::White,
        ));
    }
    let over = WALL - DOOR[1];
    out.push(firm(slab(
        [2.0 * edge, over, 0.42],
        [0.0, DOCK + DOOR[1] + over / 2.0, FACE + 0.2],
        Coat::Buff,
    )));
    // The sides and the back, with a band of the second brick under the eaves.
    for x in [-1.0, 1.0] {
        out.push(firm(slab(
            [0.4, WALL, 2.0 * HALF - 0.4],
            [x * (edge - 0.2), DOCK + WALL / 2.0, MID + 0.2],
            Coat::Buff,
        )));
        out.push(slab(
            [0.44, 0.5, 2.0 * HALF],
            [x * (edge - 0.2), top - 0.75, MID + 0.01],
            Coat::Oxblood,
        ));
        out.push(slab(
            [0.46, 0.95, 2.0 * HALF - 0.1],
            [x * (edge - 0.2), DOCK + 0.5, MID + 0.1],
            Coat::Oxblood,
        ));
        for z in [-1.0, 1.0] {
            out.push(slab(
                [0.10, 1.7, 1.25],
                [x * (edge + 0.01), DOCK + 2.35, MID + z * 1.15],
                Coat::White,
            ));
            out.push(slab(
                [0.12, 1.5, 1.05],
                [x * (edge + 0.02), DOCK + 2.35, MID + z * 1.15],
                Coat::GlassBrick,
            ));
        }
    }
    let back = MID + HALF;
    out.push(firm(slab(
        [2.0 * edge - 0.8, WALL, 0.4],
        [0.0, DOCK + WALL / 2.0, back - 0.2],
        Coat::Buff,
    )));
    out.push(slab(
        [2.0 * edge - 0.1, 0.5, 0.40],
        [0.0, top - 0.75, back - 0.16],
        Coat::Oxblood,
    ));
    out.push(slab(
        [2.0 * edge - 0.1, 0.93, 0.40],
        [0.0, DOCK + 0.49, back - 0.14],
        Coat::Oxblood,
    ));
    // Green windows in white frames, two on either side of the works' hand.
    for x in [-4.15, -2.15, 2.15, 4.15] {
        let y = DOCK + 2.42;
        out.push(slab([1.7, 1.7, 0.10], [x, y, back + 0.01], Coat::White));
        out.push(slab([1.5, 1.5, 0.12], [x, y, back + 0.02], Coat::Pane));
        for by in [-0.25, 0.25] {
            out.push(slab(
                [0.05, 1.46, 0.06],
                [x + by, y, back + 0.07],
                Coat::Steel,
            ));
            out.push(slab(
                [1.46, 0.05, 0.05],
                [x, y + by, back + 0.07],
                Coat::Steel,
            ));
        }
    }
    out.extend(plate(
        Picture::Hand,
        0.78,
        [0.0, DOCK + 2.45, back - 0.01],
        quat_y(2.0 * FRAC_PI_2),
    ));
    // Two pipes from the ledge up, along the wall and down again.
    let run = back + 0.12;
    for (x, high, coat) in [(5.45, 1.37, Coat::Blue), (5.12, 1.10, Coat::Yellow)] {
        let path = [
            [x, DOCK + 0.01, run],
            [x, DOCK + high, run],
            [-x, DOCK + high, run],
            [-x, DOCK + 0.01, run],
        ];
        out.extend(pipe(&path, 0.22, 0.08, coat));
    }
    out.extend(valve([1.6, DOCK + 1.10, run], [0.0, 0.0, 1.0], 0.17));
    out
}

/// The roof: three teeth of green glass over the store, zinc down the other
/// side, between a white coping.
fn roof() -> Vec<Generator> {
    let top = DOCK + WALL;
    let edge = LONG / 2.0 - 0.15;
    let mut out = vec![firm(slab(
        [2.0 * edge + 0.3, 0.24, 2.0 * HALF + 0.3],
        [0.0, top + 0.08, MID],
        Coat::White,
    ))];
    out.push(slab(
        [2.0 * edge - 0.2, 0.10, 2.0 * HALF - 0.2],
        [0.0, top + 0.18, MID],
        Coat::Setts,
    ));
    let wide = (2.0 * edge - 0.8) / 3.0;
    for i in 0..3 {
        let x = (i as f32 - 1.0) * wide;
        let base = top + 0.2;
        // A tooth is a prism: its ridge stands over one of its edges.
        let mut tooth = prim(
            cuboid_tapered_xz(
                [wide - 0.06, 1.7, 2.0 * HALF - 0.9],
                [0.985, 0.0],
                Coat::White.into(),
            ),
            [x, base + 0.85, MID],
            id_quat(),
        );
        if let Some(common) = tooth.kind.common_mut() {
            common.solid = true;
        }
        out.push(tooth);
        let half = wide / 2.0 - 0.03;
        let slope = (half * half + 1.7 * 1.7).sqrt();
        let lean = (1.7_f32).atan2(half);
        for (side, coat, thick) in [(-1.0, Coat::Zinc, 0.07), (1.0, Coat::GlassBrick, 0.09)] {
            let turn = crate::catalogue::items::util::quat_z(-side * lean);
            let at = [x + side * half * 0.5, base + 0.87, MID];
            let mut pane = slab([slope - 0.12, thick, 2.0 * HALF - 1.2], at, coat);
            pane.transform.rotation = turn;
            out.push(pane);
        }
        out.push(rod(
            [x, base + 1.72, MID - HALF + 0.42],
            [x, base + 1.72, MID + HALF - 0.42],
            0.07,
            Coat::Steel,
        ));
    }
    out
}

/// What fills door `i`: two leaves with their picture, or, in the middle, the
/// lit store behind them, its goods on the floor.
fn door(i: usize) -> Vec<Generator> {
    let x = DOORS[i];
    let [half, high] = DOOR;
    let mut out = vec![
        slab(
            [0.12, high, 0.46],
            [x - half - 0.01, DOCK + high / 2.0, FACE + 0.18],
            Coat::Steel,
        ),
        slab(
            [0.12, high, 0.46],
            [x + half + 0.01, DOCK + high / 2.0, FACE + 0.18],
            Coat::Steel,
        ),
        slab(
            [2.0 * half + 0.2, 0.16, 0.46],
            [x, DOCK + high, FACE + 0.16],
            Coat::Steel,
        ),
    ];
    let (coat, wears) = [
        (Coat::Blue, Picture::Gear),
        (Coat::Green, Picture::Hand),
        (Coat::Red, Picture::Flame),
    ][i];
    let leaf = |at: f32, z: f32| {
        firm(slab(
            [half - 0.05, high - 0.10, 0.09],
            [at, DOCK + high / 2.0 - 0.03, z],
            coat,
        ))
    };
    if i == 1 {
        // Slid aside before the piers, on a rail.
        for side in [-1.0, 1.0] {
            let at = x + side * (half + half * 0.5 - 0.02);
            out.push(leaf(at, FACE - 0.13));
            out.push(slab(
                [half - 0.2, 0.09, 0.03],
                [at, DOCK + 1.4, FACE - 0.18],
                Coat::White,
            ));
        }
        out.push(slab(
            [5.0, 0.10, 0.10],
            [x, DOCK + high + 0.02, FACE - 0.10],
            Coat::Steel,
        ));
        out.push(slab(
            [2.0 * half + 0.5, high + 0.26, 0.06],
            [x, DOCK + high / 2.0, FACE + 1.9],
            Coat::Room,
        ));
        for side in [-1.0, 1.0] {
            out.push(slab(
                [0.06, high + 0.2, 1.6],
                [x + side * (half + 0.2), DOCK + high / 2.0, FACE + 1.15],
                Coat::Milk,
            ));
        }
        out.push(slab(
            [2.0 * half + 0.4, 0.06, 1.52],
            [x, DOCK + high + 0.06, FACE + 1.13],
            Coat::White,
        ));
        out.extend(case([0.9, 0.75, 0.75], [x - 0.6, DOCK, FACE + 1.25], 0.1));
        out.extend(case(
            [0.7, 0.6, 0.6],
            [x - 0.62, DOCK + 0.76, FACE + 1.3],
            -0.15,
        ));
        out.push(firm(barrel([x + 0.45, DOCK, FACE + 1.2], Coat::Yellow)));
        out.push(firm(barrel([x + 0.85, DOCK, FACE + 0.72], Coat::Blue)));
    } else {
        for side in [-1.0, 1.0] {
            out.push(leaf(x + side * (half * 0.5 - 0.01), FACE + 0.14));
        }
        out.push(slab(
            [0.05, high - 0.2, 0.05],
            [x, DOCK + high / 2.0, FACE + 0.08],
            Coat::Steel,
        ));
        for y in [0.42, high - 0.42] {
            out.push(slab(
                [2.0 * half - 0.14, 0.09, 0.05],
                [x, DOCK + y, FACE + 0.085],
                Coat::White,
            ));
        }
        out.push(stencil(
            wears,
            Coat::White,
            1.15,
            [x, DOCK + high / 2.0, FACE + 0.082],
            id_quat(),
        ));
    }
    out
}

fn build_tree() -> Generator {
    let dock = firm(slab(
        [LONG, DOCK, DEEP],
        [0.0, DOCK / 2.0, 0.0],
        Coat::Concrete,
    ));
    let front = -DEEP / 2.0;
    let mut parts = vec![footing(LONG - 0.1, DEEP - 0.1, [0.0, 0.0], 8.0)];
    parts.push(hazard(
        [LONG - 0.3, 0.26],
        [0.0, DOCK - 0.18, front - 0.015],
        0.0,
    ));
    parts.push(slab(
        [LONG + 0.04, 0.10, 0.5],
        [0.0, DOCK - 0.03, front + 0.22],
        Coat::Steel,
    ));
    parts.extend(shed());
    parts.extend(roof());
    for i in 0..3 {
        parts.extend(door(i));
    }

    // The canopy, on ties, a round nose along its edge, lamps under it.
    let under = DOCK + 3.42;
    let nose = front - 0.75;
    let deep = FACE - nose;
    parts.push(firm(slab(
        [LONG - 0.34, 0.20, deep],
        [0.0, under + 0.1, (FACE + nose) / 2.0],
        Coat::Yellow,
    )));
    parts.push(slab(
        [LONG - 0.28, 0.05, deep - 0.02],
        [0.0, under + 0.215, (FACE + nose) / 2.0],
        Coat::Zinc,
    ));
    parts.push(rod(
        [-LONG / 2.0 + 0.12, under + 0.1, nose],
        [LONG / 2.0 - 0.12, under + 0.1, nose],
        0.135,
        Coat::White,
    ));
    for x in [-5.6, -1.95, 1.95, 5.6] {
        parts.push(rod(
            [x, under + 0.2, nose + 0.35],
            [x, DOCK + WALL - 0.1, FACE + 0.05],
            0.035,
            Coat::Steel,
        ));
        parts.push(slab(
            [0.09, 0.14, deep - 0.1],
            [x, under - 0.05, (FACE + nose) / 2.0],
            Coat::Steel,
        ));
    }
    for x in DOORS {
        let at = [x, under - 0.42, FACE - 1.35];
        parts.push(rod(
            [x, under, at[2]],
            [x, at[1] + 0.24, at[2]],
            0.02,
            Coat::Steel,
        ));
        parts.extend(shade(at, 0.27, Some(Lamp::Street { over: 4.2 })));
    }
    // A picture of the house's trade over the canopy.
    parts.extend(plate(
        Picture::Gear,
        0.5,
        [0.0, DOCK + WALL - 0.42, FACE - 0.02],
        id_quat(),
    ));

    // The goods on the platform.
    parts.extend(case([1.0, 0.8, 0.8], [2.0, DOCK, FACE - 0.62], 0.2));
    parts.push(firm(barrel([5.45, DOCK, FACE - 0.5], Coat::Red)));
    parts.push(firm(barrel([5.30, DOCK, FACE - 1.15], Coat::Yellow)));

    // Steps up at the right, with a rail.
    for i in 0..3 {
        let high = DOCK - 0.3 * (i + 1) as f32;
        parts.push(firm(slab(
            [0.38, high, 1.5],
            [LONG / 2.0 + 0.19 + 0.38 * i as f32, high / 2.0, -1.9],
            Coat::Stone,
        )));
    }
    for z in [-2.62, -1.18] {
        let foot = [LONG / 2.0 + 1.05, 0.28, z];
        let head = [LONG / 2.0 - 0.1, DOCK, z];
        let up = [0.0, 0.95, 0.0];
        parts.push(rod(foot, plus(foot, up), 0.03, Coat::Yellow));
        parts.push(rod(head, plus(head, up), 0.03, Coat::Yellow));
        parts.push(rod(plus(foot, up), plus(head, up), 0.03, Coat::Yellow));
    }

    // The lorry, drawn up along the platform with its bed before the left
    // door, and what it takes away.
    let bay = [-4.86, 0.0, front - 1.55];
    parts.extend(lorry(bay, FRAC_PI_2, Coat::Green));
    parts.extend(rotor(plus(bay, [1.45, 1.12, 0.0]), FRAC_PI_2, 3.0));
    // Wheel guides painted on the yard before the other bays.
    for x in [0.0, 3.9] {
        for side in [-1.0, 1.0] {
            parts.push(firm(cut_round(
                &[(0.0, 0.0), (0.16, 0.0), (0.13, 0.85), (0.0, 0.92)],
                10,
                [x + side * 1.55, 0.0, front - 0.3],
                Coat::Yellow,
            )));
        }
    }
    nest(dock, bind(parts))
}
