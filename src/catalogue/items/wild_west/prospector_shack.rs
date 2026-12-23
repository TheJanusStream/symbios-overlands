//! Prospector's shack - the landmark of a poor Wild West settlement. A hut
//! knocked together from whatever came to hand leans beside the mouth of its
//! mine: silver boards and one patch of every colour in town, a tin roof held
//! down with stones, a stovepipe with a crook in it. Before it stand the
//! sluice, the ore cart on its few yards of rail, and a burro.
//!
//! The mine is boarded up. The hut faces the front (-Z).

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::chimney_smoke;
use crate::catalogue::items::util::{
    attach, bind, bind_walls, carried, cushion, drum, firm, footing, id_quat, jitter, nest, plus,
    quat_mul, quat_x, quat_y, quat_z, slab, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::desert::{agave, burro, longhorn, prickly_pear, saguaro, sandstone, stone, tuft};
use super::joinery::{Wheel, cask, crate_box, lantern, pail, punched, rod, rods};
use super::signs::{cutout, mirrored};

pub struct ProspectorShack;

impl CatalogueEntry for ProspectorShack {
    fn slug(&self) -> &'static str {
        "prospector_shack"
    }
    fn name(&self) -> &'static str {
        "Prospector's Shack"
    }
    fn description(&self) -> &'static str {
        "Crooked hut of patched boards beside a boarded-up mine, with a sluice, an ore cart, a burro and the wash on a line."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The hut: its middle, its width, its depth, and its walls' height at the
/// back and in front.
const HUT: [f32; 3] = [-1.75, 0.16, 0.35];
const WIDE: f32 = 3.4;
const DEEP: f32 = 3.0;
const BACK: f32 = 2.10;
const FRONT: f32 = 2.72;

/// Odd boards nailed on a wall that faces the front, no two alike: they
/// cover it in uneven lengths. `skip` leaves an opening free.
fn odd_boards(
    wide: f32,
    tall: impl Fn(f32) -> f32,
    skip: impl Fn(f32) -> [f32; 2],
    salt: usize,
) -> Vec<Generator> {
    const COATS: [Coat; 9] = [
        Coat::Silver,
        Coat::Raw,
        Coat::Silver,
        Coat::Bark,
        Coat::Turquoise,
        Coat::Silver,
        Coat::Raw,
        Coat::Mustard,
        Coat::Silver,
    ];
    let mut parts = Vec::new();
    let count = (wide / 0.235).round() as usize;
    for i in 0..count {
        let k = i * 3 + salt * 7;
        let x = wide * ((i as f32 + 0.5) / count as f32 - 0.5);
        let top = tall(x) - 0.03 + 0.05 * jitter(k, 1);
        let foot = -0.06 + 0.06 * jitter(k, 2);
        let [low, high] = skip(x);
        let out = 0.030 + 0.007 * jitter(k, 3);
        for [a, b] in [[foot, low], [high, top]] {
            if b - a > 0.08 {
                parts.push(tipped(
                    slab(
                        [wide / count as f32 - 0.018, b - a, 0.035],
                        [x, (a + b) / 2.0, -out],
                        COATS[(i * 4 + salt) % 9],
                    ),
                    quat_z(0.012 * jitter(k, 4)),
                ));
            }
        }
    }
    parts
}

fn hut() -> Vec<Generator> {
    let mut parts = Vec::new();
    let none = |_: f32| [0.0, 0.0];
    // In front: the door and a window. Behind its boards each wall is one
    // dark solid.
    let holes = [[-0.75, 0.92, 0.0, 1.95], [0.72, 0.78, 0.95, 1.62]];
    let mut front = punched([WIDE - 0.10, FRONT - 0.04, 0.10], &holes, Coat::Dark);
    front.extend(odd_boards(
        WIDE,
        |_| FRONT,
        |x| match x {
            x if (x + 0.75).abs() < 0.52 => [0.0, 1.98],
            x if (x - 0.72).abs() < 0.46 => [0.92, 1.65],
            _ => [0.0, 0.0],
        },
        1,
    ));
    front.extend([
        slab([0.80, 0.70, 0.04], [0.72, 1.285, 0.09], Coat::Candlelit),
        slab([0.05, 0.70, 0.05], [0.72, 1.285, 0.02], Coat::Raw),
        slab([0.80, 0.05, 0.044], [0.72, 1.32, 0.02], Coat::Raw),
        slab([1.02, 0.09, 0.16], [0.72, 0.90, -0.07], Coat::Raw),
        slab([1.06, 0.10, 0.10], [0.72, 1.68, -0.05], Coat::Silver),
        tipped(
            slab([0.40, 0.76, 0.04], [1.36, 1.28, -0.10], Coat::Oxblood),
            quat_z(-0.09),
        ),
        // The door of three planks and two ledges, on leather hinges.
        firm(slab(
            [0.90, 1.94, 0.05],
            [-0.75, 0.97, 0.03],
            Coat::Upright(0.23),
        )),
        slab([0.84, 0.13, 0.04], [-0.75, 0.42, -0.012], Coat::Silver),
        slab([0.84, 0.13, 0.04], [-0.75, 1.56, -0.012], Coat::Silver),
        slab([0.12, 0.10, 0.10], [-0.42, 1.0, -0.03], Coat::Leather),
        slab([1.22, 0.13, 0.12], [-0.75, 2.04, -0.05], Coat::Raw),
    ]);
    for e in [-1.0, 1.0] {
        front.push(slab(
            [0.11, 2.06, 0.11],
            [-0.75 + e * 0.54, 1.0, -0.045],
            Coat::Raw,
        ));
    }
    front.extend(carried(
        longhorn(0.74),
        [-0.75, 2.36, -0.13],
        quat_x(-0.08),
        1.0,
    ));
    // Two horseshoe nails' worth of a tin patch.
    front.push(tipped(
        slab([0.52, 0.42, 0.02], [0.05, 0.62, -0.06], Coat::RustyTin),
        quat_z(0.12),
    ));
    parts.extend(carried(front, [0.0, 0.0, -DEEP / 2.0], id_quat(), 1.0));
    for e in [-1.0f32, 1.0] {
        let turn = quat_y(e * FRAC_PI_2);
        // The walls to the sides follow the roof: +X of the drawn wall is the
        // front for the one and the back for the other.
        let tall = move |x: f32| (FRONT + BACK) / 2.0 + e * x * (FRONT - BACK) / DEEP;
        let mut side = vec![firm(slab(
            [DEEP - 0.10, BACK - 0.03, 0.10],
            [0.0, BACK / 2.0, 0.05],
            Coat::Dark,
        ))];
        side.push(slab(
            [DEEP * 0.52, 0.42, 0.09],
            [e * DEEP * 0.22, BACK + 0.10, 0.05],
            Coat::Dark,
        ));
        side.extend(odd_boards(DEEP, tall, none, if e > 0.0 { 3 } else { 5 }));
        parts.extend(carried(side, [-e * WIDE / 2.0, 0.0, 0.0], turn, 1.0));
    }
    let mut back = vec![firm(slab(
        [WIDE - 0.10, BACK - 0.046, 0.10],
        [0.0, BACK / 2.0, 0.05],
        Coat::Dark,
    ))];
    back.extend(odd_boards(WIDE, |_| BACK, none, 8));
    parts.extend(carried(back, [0.0, 0.0, DEEP / 2.0], quat_y(PI), 1.0));
    for x in [-WIDE / 2.0, WIDE / 2.0] {
        for (z, tall) in [(-DEEP / 2.0, FRONT), (DEEP / 2.0, BACK)] {
            parts.push(slab(
                [0.15, tall, 0.15],
                [x, tall / 2.0 - 0.02, z],
                Coat::Bark,
            ));
        }
    }
    carried(parts, HUT, id_quat(), 1.0)
}

/// The roof: sheets of tin lapped anyhow, sloping to the back, held down by
/// stones and a wheel. One part, so that it falls as one.
fn roof() -> Generator {
    let lean = ((FRONT - BACK) / DEEP).atan();
    let turn = quat_x(lean);
    let middle = plus(HUT, [0.0, (FRONT + BACK) / 2.0 + 0.07, 0.0]);
    let beam = slab(
        [WIDE + 0.24, 0.12, 0.12],
        plus(middle, [0.0, -0.08, 0.0]),
        Coat::Bark,
    );
    let on = |x: f32, up: f32, z: f32| {
        plus(
            middle,
            crate::catalogue::items::util::turned(turn, [x, up, z]),
        )
    };
    let mut parts = vec![firm(tipped(
        slab(
            [WIDE + 0.50, 0.06, DEEP + 0.75],
            on(0.0, 0.0, -0.06),
            Coat::RustyTin,
        ),
        turn,
    ))];
    for (x, z, w, d, yaw, coat) in [
        (-0.95, -0.95, 1.35, 1.5, 0.05, Coat::Tin),
        (0.90, 0.60, 1.30, 1.7, -0.06, Coat::Tin),
        (0.55, -1.10, 0.95, 1.0, 0.10, Coat::Zinc),
    ] {
        parts.push(tipped(
            slab([w, 0.035, d], on(x, 0.055, z), coat),
            quat_mul(turn, quat_y(yaw)),
        ));
    }
    for (i, (x, z)) in [
        (-1.55, -1.55),
        (0.1, -1.62),
        (1.62, -0.9),
        (-0.7, 0.9),
        (1.35, 1.35),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(tipped(
            stone([0.32, 0.19, 0.26], on(x, 0.13, z), 0.0, Coat::PaleRock),
            quat_mul(turn, quat_y(i as f32)),
        ));
    }
    // The stovepipe, with a crook in it, and its hat.
    let foot = on(1.0, 0.0, 0.35);
    parts.extend(rods(
        &[
            [foot[0], foot[1] - 0.05, foot[2], 0.10],
            [foot[0], foot[1] + 0.52, foot[2], 0.10],
            [foot[0] + 0.16, foot[1] + 0.78, foot[2] - 0.03, 0.10],
            [foot[0] + 0.13, foot[1] + 1.32, foot[2] - 0.03, 0.095],
        ],
        Coat::Iron,
    ));
    let top = plus(foot, [0.13, 1.32, -0.03]);
    parts.push(rod(
        plus(top, [0.0, 0.10, 0.0]),
        plus(top, [0.02, 0.26, 0.0]),
        [0.20, 0.03],
        Coat::Iron,
    ));
    for x in [-0.08, 0.08] {
        parts.push(rod(
            plus(top, [x, -0.05, 0.0]),
            plus(top, [x, 0.13, 0.0]),
            [0.010; 2],
            Coat::Iron,
        ));
    }
    nest(beam, bind(parts))
}

/// The mine: a shoulder of red rock, a timbered mouth, two planks across it
/// and a skull as a warning; a track that runs out of it.
fn mine() -> Vec<Generator> {
    let at = [2.35, 0.0, 1.25];
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    // Red sandstone in its beds, the hard ones pale and standing out.
    let mut parts = Vec::new();
    for (half, spot, turn, coat) in [
        ([1.62, 0.58, 1.24], on(0.20, 0.50, 1.42), 0.10, Coat::Rock),
        (
            [1.50, 0.13, 1.14],
            on(0.22, 1.10, 1.44),
            0.16,
            Coat::PaleRock,
        ),
        ([1.42, 0.50, 1.06], on(0.16, 1.60, 1.42), 0.04, Coat::Rock),
        (
            [1.24, 0.12, 0.94],
            on(0.20, 2.10, 1.46),
            0.20,
            Coat::PaleRock,
        ),
        ([1.06, 0.44, 0.80], on(0.12, 2.54, 1.45), -0.10, Coat::Rock),
        (
            [1.28, 0.14, 0.96],
            on(0.10, 3.00, 1.42),
            0.14,
            Coat::PaleRock,
        ),
        ([0.82, 0.52, 0.95], on(-1.24, 0.44, 1.18), 0.40, Coat::Rock),
        (
            [0.68, 0.11, 0.80],
            on(-1.22, 0.98, 1.20),
            0.52,
            Coat::PaleRock,
        ),
        ([0.60, 0.30, 0.70], on(-1.20, 1.28, 1.20), 0.35, Coat::Rock),
        // A chimney of it with a loose cap.
        ([0.72, 0.42, 0.80], on(1.52, 0.36, 0.98), -0.30, Coat::Rock),
        ([0.31, 0.78, 0.35], on(1.72, 1.38, 1.10), 0.20, Coat::Rock),
        (
            [0.37, 0.09, 0.41],
            on(1.71, 1.62, 1.10),
            0.0,
            Coat::PaleRock,
        ),
        (
            [0.52, 0.19, 0.48],
            on(1.76, 2.24, 1.06),
            0.50,
            Coat::PaleRock,
        ),
    ] {
        parts.push(firm(tipped(
            cushion(half, [0.40, 0.55], [10, 18], spot, coat),
            quat_y(turn),
        )));
    }
    parts.extend(carried(
        prickly_pear(0.60, Coat::Pink),
        on(-1.25, 1.55, 1.20),
        quat_y(0.8),
        1.0,
    ));
    parts.extend(carried(
        vec![agave(0.42)],
        on(0.45, 3.12, 1.40),
        id_quat(),
        1.0,
    ));
    // The dark behind the timbers.
    parts.push(firm(slab(
        [1.34, 1.90, 0.10],
        on(0.0, 0.95, -0.02),
        Coat::Dark,
    )));
    for e in [-1.0, 1.0] {
        parts.push(firm(tipped(
            slab([0.24, 2.10, 0.26], on(e * 0.80, 1.02, -0.18), Coat::Raw),
            quat_z(e * 0.055),
        )));
        parts.push(tipped(
            slab([0.62, 0.14, 0.15], on(e * 0.50, 1.80, -0.20), Coat::Silver),
            quat_z(e * 0.78),
        ));
    }
    parts.push(slab([2.10, 0.27, 0.32], on(0.0, 2.14, -0.20), Coat::Raw));
    for (y, z, tilt) in [(0.72, -0.360, 0.22), (1.12, -0.405, -0.26)] {
        parts.push(firm(tipped(
            slab([1.66, 0.19, 0.05], on(0.0, y, z), Coat::Silver),
            quat_z(tilt),
        )));
    }
    parts.extend(carried(
        longhorn(0.62),
        on(0.0, 2.18, -0.42),
        id_quat(),
        1.0,
    ));
    // Sleepers and rails, and the cart on them.
    for i in 0..5 {
        parts.push(slab(
            [0.98, 0.07, 0.15],
            on(0.0, 0.035, -0.55 - 0.42 * i as f32),
            Coat::Silver,
        ));
    }
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.055, 0.07, 2.45],
            on(e * 0.32, 0.105, -1.35),
            Coat::Iron,
        ));
    }
    parts.push(slab([0.86, 0.18, 0.12], on(0.0, 0.20, -2.50), Coat::Raw));
    parts.extend(carried(cart(), on(0.0, 0.14, -1.55), id_quat(), 1.0));
    parts
}

/// An ore cart heaped with red rock that has a glint in it.
fn cart() -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [0.74, 0.44, 0.98],
        [0.0, 0.46, 0.0],
        Coat::OldBoards(0.15),
    ))];
    for e in [-1.0, 1.0] {
        parts.push(slab([0.80, 0.07, 0.05], [0.0, 0.68, e * 0.50], Coat::Iron));
        parts.push(slab([0.05, 0.062, 1.0], [e * 0.385, 0.68, 0.0], Coat::Iron));
        for f in [-1.0, 1.0] {
            parts.push(slab(
                [0.06, 0.46, 0.06],
                [e * 0.375, 0.46, f * 0.49],
                Coat::Iron,
            ));
            let hub = [e * 0.32, 0.15, f * 0.28];
            parts.push(tipped(
                drum(0.15, 0.05, 16, hub, Coat::Iron),
                quat_z(FRAC_PI_2),
            ));
            parts.push(tipped(
                drum(
                    0.05,
                    0.05,
                    8,
                    plus(hub, [e * 0.02, 0.0, 0.0]),
                    Coat::Oxblood,
                ),
                quat_z(FRAC_PI_2),
            ));
        }
    }
    for i in 0..13 {
        let turn = 2.4 * i as f32;
        let out = 0.085 * (i as f32).sqrt();
        let size = 0.20 + 0.04 * jitter(i, 7);
        let coat = [Coat::RockFlat, Coat::PaleRock, Coat::RockFlat, Coat::Gilt][i % 4];
        let size = if i % 4 == 3 { size * 0.45 } else { size };
        let up = 0.78 - 0.30 * out + if i % 4 == 3 { 0.08 } else { 0.0 };
        parts.push(tipped(
            slab(
                [size, size * 0.8, size],
                [out * turn.cos(), up, 1.35 * out * turn.sin()],
                coat,
            ),
            quat_mul(quat_y(turn), quat_z(0.5 * jitter(i, 9))),
        ));
    }
    parts
}

/// The sluice: a long trough on trestles that water runs down over riffles,
/// from a barrel to a pan with a glint in it.
fn sluice() -> Vec<Generator> {
    let mut parts = Vec::new();
    let [a, b]: [[f32; 2]; 2] = [[-2.95, 1.02], [0.10, 0.48]];
    let long = (b[0] - a[0]).hypot(b[1] - a[1]);
    let lean = quat_z(((b[1] - a[1]) / (b[0] - a[0])).atan());
    let z = -2.55;
    let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, z];
    let mut trough = vec![
        slab([long, 0.04, 0.40], [0.0, 0.0, 0.0], Coat::Raw),
        slab([long - 0.04, 0.02, 0.36], [0.0, 0.055, 0.0], Coat::Water),
    ];
    for e in [-1.0, 1.0] {
        trough.push(slab(
            [long + 0.02, 0.22, 0.035],
            [0.0, 0.08, e * 0.205],
            Coat::Silver,
        ));
    }
    for i in 0..9 {
        let x = long * (i as f32 / 9.0 - 0.42);
        trough.push(slab([0.035, 0.07, 0.372], [x, 0.05, 0.0], Coat::Raw));
    }
    parts.extend(carried(trough, middle, lean, 1.0));
    for t in [0.06, 0.52, 0.94] {
        let x = a[0] + (b[0] - a[0]) * t;
        let y = a[1] + (b[1] - a[1]) * t;
        for e in [-1.0, 1.0] {
            parts.push(rod(
                [x, 0.0, z + e * 0.38],
                [x, y + 0.02, z + e * 0.17],
                [0.036; 2],
                Coat::Bark,
            ));
        }
        parts.push(rod(
            [x, y * 0.4, z - 0.32],
            [x, y * 0.4, z + 0.32],
            [0.026; 2],
            Coat::Bark,
        ));
    }
    // The barrel that feeds it, on a crib of logs.
    for i in 0..4 {
        let along = i % 2 == 0;
        for e in [-1.0, 1.0] {
            let y = 0.09 + 0.15 * i as f32;
            let [p, q] = if along {
                [[-3.62, y, z + e * 0.27], [-2.92, y, z + e * 0.27]]
            } else {
                [
                    [-3.27 + e * 0.27, y, z - 0.35],
                    [-3.27 + e * 0.27, y, z + 0.35],
                ]
            };
            parts.push(rod(p, q, [0.085, 0.075], Coat::Bark));
        }
    }
    parts.extend(carried(
        cask(0.30, 0.74, Coat::Raw, Coat::Water),
        [-3.27, 0.62, z],
        id_quat(),
        1.0,
    ));
    // The pan at its foot, and a pail under the spill.
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.17, 0.0),
            (0.27, 0.075),
            (0.255, 0.075),
            (0.16, 0.02),
            (0.0, 0.02),
        ],
        22,
        [0.42, 0.0, z - 0.42],
        Coat::Steel,
    ));
    for i in 0..5 {
        let turn = 2.4 * i as f32;
        parts.push(tipped(
            slab(
                [0.035, 0.026, 0.03],
                [
                    0.42 + 0.07 * turn.cos(),
                    0.034,
                    z - 0.42 + 0.07 * turn.sin(),
                ],
                Coat::Gilt,
            ),
            quat_y(turn),
        ));
    }
    parts.extend(carried(
        pail(0.17, Coat::Zinc, Coat::Water),
        [0.30, 0.0, z + 0.02],
        quat_y(0.4),
        1.0,
    ));
    parts
}

fn build_tree() -> Generator {
    let floor = [WIDE + 0.5, 0.18, DEEP + 0.9];
    let mut root = firm(slab(
        floor,
        [HUT[0], 0.08, HUT[2] - 0.22],
        Coat::OldBoards(0.2),
    ));
    let mut parts = hut();
    parts.extend(mine());
    parts.extend(sluice());
    parts.extend(yard());
    // A pick against the wall, a crate, a wheel that has no wagon.
    let wall = HUT[2] - DEEP / 2.0;
    parts.push(rod(
        [-1.85, 0.16, wall - 0.36],
        [-1.72, 1.10, wall - 0.10],
        [0.022; 2],
        Coat::Raw,
    ));
    parts.extend(rods(
        &[
            [-2.06, 0.98, wall - 0.13, 0.012],
            [-1.74, 1.10, wall - 0.11, 0.032],
            [-1.42, 1.06, wall - 0.13, 0.012],
        ],
        Coat::Steel,
    ));
    parts.extend(carried(
        crate_box([0.52, 0.40, 0.42]),
        [-0.32, 0.16, wall - 0.32],
        quat_y(0.15),
        1.0,
    ));
    let old = Wheel {
        radius: 0.56,
        spokes: 10,
        dish: 0.04,
        wood: Coat::Silver,
        hub: Coat::Bark,
    };
    parts.extend(carried(
        old.of(),
        [HUT[0] - WIDE / 2.0 - 0.30, 0.55, 0.62],
        quat_mul(quat_y(FRAC_PI_2), quat_x(0.26)),
        1.0,
    ));
    parts.extend(burro([1.10, 0.0, -1.75], 0.75));
    parts.extend(pack([1.10, 0.0, -1.75], 0.75));
    parts.extend(carried(
        saguaro(2.7, &[(0.2, 0.36, 0.66), (PI, 0.46, 0.80)]),
        [4.05, 0.0, -0.95],
        quat_y(0.4),
        1.0,
    ));
    parts.extend(carried(
        prickly_pear(0.72, Coat::Yellow),
        [-4.10, -0.02, -0.75],
        quat_y(0.6),
        1.0,
    ));
    let mut rock = sandstone([0.85, 0.46, 0.66], [3.95, -0.02, -1.95], 0.5, false);
    rock[0] = firm(rock[0].clone());
    parts.extend(rock);
    for (x, z, salt) in [
        (-4.0, -1.5, 1),
        (0.95, 0.2, 3),
        (3.3, -1.9, 5),
        (0.3, 3.6, 6),
        (-0.6, -3.3, 8),
    ] {
        parts.extend(carried(tuft(0.36, salt), [x, 0.0, z], id_quat(), 1.0));
    }
    let mut whole = bind_walls(parts);
    whole.push(roof());
    let smoke = [HUT[0] + 1.13, HUT[1] + FRONT + 1.10, HUT[2] + 0.35];
    whole.push(chimney_smoke(smoke, 0x005E_EDA1_0C1A_14A7));
    whole.extend(lantern(
        [HUT[0] + 0.05, HUT[1] + 2.36, wall - 0.30],
        0.04,
        Some(1.9),
    ));
    whole.push(rod(
        [HUT[0] + 0.05, HUT[1] + 2.40, wall + 0.05],
        [HUT[0] + 0.05, HUT[1] + 2.37, wall - 0.36],
        [0.022; 2],
        Coat::Iron,
    ));
    attach(
        &mut root,
        footing(WIDE + 0.3, DEEP + 0.6, [HUT[0], HUT[2] - 0.2], 6.0),
    );
    attach(&mut root, footing(3.4, 2.2, [2.45, 2.2], 6.0));
    nest(root, whole)
}

/// Behind the hut: firewood between two stakes, a block with the axe in it,
/// a tub, and the week's wash on a line, long johns and all.
fn yard() -> Vec<Generator> {
    let wall = HUT[2] + DEEP / 2.0;
    let mut parts = Vec::new();
    let z = wall + 0.62;
    for (row, count) in [7, 6, 7, 6].into_iter().enumerate() {
        for i in 0..count {
            let k = row * 9 + i;
            let x = -2.62 + 0.175 * (i as f32 + if row % 2 == 0 { 0.0 } else { 0.5 });
            let y = 0.08 + 0.150 * row as f32;
            let long = 0.27 + 0.05 * jitter(k, 5);
            let coat = [Coat::Raw, Coat::Bark, Coat::Saddle, Coat::Raw, Coat::Silver][k % 5];
            parts.push(rod(
                [x, y, z - long],
                [x, y, z + long],
                [0.086, 0.078 + 0.010 * jitter(k, 6)],
                coat,
            ));
        }
    }
    for x in [-2.80, -1.41] {
        parts.push(rod([x, -0.2, z], [x, 0.92, z], [0.045, 0.035], Coat::Bark));
    }
    // The chopping block.
    let block = [-0.72, 0.0, z + 0.25];
    parts.push(drum(
        0.25,
        0.46,
        14,
        plus(block, [0.0, 0.20, 0.0]),
        Coat::Bark,
    ));
    parts.push(drum(
        0.235,
        0.03,
        14,
        plus(block, [0.0, 0.435, 0.0]),
        Coat::Raw,
    ));
    parts.push(rod(
        plus(block, [-0.02, 0.60, 0.0]),
        plus(block, [0.52, 0.92, 0.10]),
        [0.024, 0.020],
        Coat::Raw,
    ));
    parts.push(tipped(
        slab(
            [0.07, 0.24, 0.13],
            plus(block, [-0.04, 0.54, 0.0]),
            Coat::Steel,
        ),
        quat_z(-0.35),
    ));
    // The wash.
    let line = wall + 1.45;
    let [left, right] = [-3.55, -0.15];
    for x in [left, right] {
        parts.push(rod(
            [x, -0.3, line],
            [x, 1.98, line],
            [0.055, 0.040],
            Coat::Bark,
        ));
        parts.push(slab([0.09, 0.07, 0.62], [x, 1.86, line], Coat::Raw));
    }
    let low = |x: f32| 1.90 - 0.13 * (1.0 - ((x - 0.5 * (left + right)) / 1.7).powi(2));
    parts.push(rod(
        [left, 1.90, line],
        [-1.85, 1.77, line],
        [0.010; 2],
        Coat::Rope,
    ));
    parts.push(rod(
        [right, 1.90, line],
        [-1.85, 1.77, line],
        [0.010; 2],
        Coat::Rope,
    ));
    let johns = mirrored(&[
        [0.0, 0.01],
        [0.10, 0.03],
        [0.27, -0.03],
        [0.50, -0.42],
        [0.40, -0.50],
        [0.24, -0.26],
        [0.21, -0.66],
        [0.26, -1.24],
        [0.12, -1.26],
        [0.0, -0.74],
    ]);
    let shirt = mirrored(&[
        [0.0, 0.0],
        [0.12, 0.03],
        [0.28, -0.03],
        [0.56, -0.30],
        [0.45, -0.42],
        [0.27, -0.24],
        [0.29, -0.80],
        [0.0, -0.84],
    ]);
    let sock = [
        [-0.06, 0.0],
        [0.06, 0.0],
        [0.06, -0.26],
        [0.20, -0.30],
        [0.20, -0.38],
        [-0.02, -0.38],
        [-0.06, -0.30],
    ];
    parts.push(cutout(
        &johns,
        [-2.90, low(-2.90), line - 0.012],
        Coat::RedCloth,
    ));
    parts.push(cutout(
        &shirt,
        [-1.75, low(-1.75), line - 0.012],
        Coat::BlueCloth,
    ));
    for x in [-0.95, -0.66] {
        parts.push(cutout(&sock, [x, low(x), line - 0.012], Coat::White));
    }
    for i in 0..4 {
        let y = low(-2.90) - 0.12 - 0.14 * i as f32;
        parts.push(rod(
            [-2.90, y, line - 0.022],
            [-2.90, y, line + 0.022],
            [0.022; 2],
            Coat::Cream,
        ));
    }
    parts
}

/// The burro's load: a striped blanket, two packs, a kettle, a pick.
fn pack(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let mut parts = vec![
        tipped(
            drum(0.262, 0.50, 18, [0.0, 0.795, 0.10], Coat::Oxblood),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            drum(0.268, 0.07, 18, [0.0, 0.795, -0.06], Coat::Cream),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            drum(0.268, 0.07, 18, [0.0, 0.795, 0.26], Coat::Cream),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            drum(0.10, 0.56, 12, [0.0, 1.13, 0.10], Coat::BlueCloth),
            quat_z(FRAC_PI_2),
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(worn(
            [0.20, 0.36, 0.44],
            0.05,
            [e * 0.33, 0.80, 0.10],
            Coat::Burlap,
        ));
        parts.push(slab(
            [0.215, 0.08, 0.455],
            [e * 0.332, 0.92, 0.10],
            Coat::Leather,
        ));
        parts.push(tipped(
            drum(0.112, 0.03, 12, [e * 0.17, 1.13, 0.10], Coat::Rope),
            quat_z(FRAC_PI_2),
        ));
    }
    parts.push(rod(
        [-0.42, 1.0, 0.36],
        [0.36, 1.26, 0.20],
        [0.018; 2],
        Coat::Raw,
    ));
    parts.push(drum(0.085, 0.12, 12, [0.44, 0.74, 0.38], Coat::Iron));
    carried(parts, at, quat_y(turn), 1.0)
}
