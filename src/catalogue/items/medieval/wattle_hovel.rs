//! Wattle hovel - the poor Medieval landmark. A cottar's one room under a
//! great sagging hat of old straw, held up by two curved crucks: mud walls
//! that show their hazel where they have fallen, a patched door, a candle in
//! the window, and a bed of cabbages inside a hurdle.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, carried, cushion, drum, firm, footing, glow, jitter, limb, nest, planted, plus, quat_mul,
    quat_x, quat_y, quat_z, slab, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{Roof, gable};
use super::coats::{Coat, FLAME};
use super::fx;
use super::stores::{bucket, round_log};

/// The floor, the walls' half length and depth, and their top.
const FLOOR: f32 = 0.26;
const HALF: [f32; 2] = [2.55, 1.55];
const TOP: f32 = 2.24;
/// How far the yard runs out before the door.
const YARD: f32 = 1.35;

pub struct WattleHovel;

impl CatalogueEntry for WattleHovel {
    fn slug(&self) -> &'static str {
        "wattle_hovel"
    }
    fn name(&self) -> &'static str {
        "Wattle Hovel"
    }
    fn description(&self) -> &'static str {
        "A cottar's room of hazel and mud under a great sagging thatch, with a candle and a bed of cabbages."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A crooked limb of grey wood through `stations`.
fn crook(stations: &[[f32; 4]]) -> Generator {
    limb(stations, [8, 4], Coat::GreyPost)
}

/// A cabbage: a heart among open leaves.
fn cabbage(at: [f32; 3], size: f32, salt: usize) -> Vec<Generator> {
    let mut parts = vec![boss(
        [size * 0.62; 3],
        [7, 10],
        plus(at, [0.0, size * 0.45, 0.0]),
        Coat::Leaf,
    )];
    for (i, turn) in turns(6) {
        let turn = turn + jitter(salt, 1);
        let lean = quat_z(0.62 + 0.12 * jitter(i + salt, 2));
        let leaf = cushion(
            [size * 0.56, size * 0.060, size * 0.42],
            [1.0; 2],
            [5, 9],
            [size * 0.62, size * 0.30, 0.0],
            Coat::Leaf,
        );
        parts.push(planted(
            leaf,
            plus(
                at,
                [
                    size * 0.62 * turn.cos(),
                    size * 0.34,
                    -size * 0.62 * turn.sin(),
                ],
            ),
            quat_mul(quat_y(turn), lean),
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let ground = firm(worn(
        [2.0 * x + 0.9, FLOOR + 0.06, 2.0 * z + 0.9 + YARD],
        0.10,
        [0.0, (FLOOR - 0.06) / 2.0, -YARD / 2.0],
        Coat::FieldStone,
    ));
    let mut parts = vec![footing(
        2.0 * x + 0.9,
        2.0 * z + 0.9 + YARD,
        [0.0, -YARD / 2.0],
        6.0,
    )];
    // Mud walls round one room.
    let high = TOP - FLOOR + 0.04;
    let mid = (TOP + FLOOR - 0.04) / 2.0;
    parts.push(firm(worn(
        [2.0 * x, high, 2.0 * z],
        0.12,
        [0.0, mid, 0.0],
        Coat::Mud,
    )));
    // Where the mud has fallen the hazel shows, with a ragged lip round it.
    for (at, half, turn) in [
        ([1.55, 0.72, -z], [0.52, 0.36], 0.0),
        ([-0.10, 1.52, -z], [0.30, 0.20], 0.0),
        ([-x, 0.95, 0.35], [0.55, 0.40], FRAC_PI_2),
        ([0.9, 1.25, z], [0.70, 0.42], 0.0),
        ([-1.4, 0.75, z], [0.42, 0.34], 0.0),
    ] {
        // Two lobes, for mud does not fall in a round.
        for (k, off, size) in [(0, [0.0, 0.0], 1.0), (1, [0.62, -0.42], 0.62)] {
            let along = [off[0] * half[0] * turn.cos(), off[0] * half[0] * turn.sin()];
            parts.push(tipped(
                cushion(
                    [half[0] * size, half[1] * size, 0.045 - 0.006 * k as f32],
                    [0.8, 0.8],
                    [8, 16],
                    plus(at, [along[0], off[1] * half[1], along[1]]),
                    Coat::Wattle,
                ),
                quat_y(turn),
            ));
        }
    }

    // The straw hat: thick, low over the walls, sunk in the middle.
    let roof = Roof {
        at: [0.0; 3],
        long: 2.0 * x + 1.10,
        run: 2.02,
        rise: 2.35,
        sag: 0.24,
        thick: 0.36,
    }
    .on_walls(z, TOP - 0.10);
    parts.extend(roof.slopes(Coat::OldThatch, true));
    parts.push(roof.ridge(0.21, Coat::Thatch));
    // New straw where it leaked, moss where it never dries.
    let on = |px: f32, t: f32, face: f32, out: f32| {
        let slope = roof.run.hypot(roof.rise);
        let away = roof.thick + out;
        [
            px,
            roof.ridge_at(px) - roof.rise * t + away * roof.run / slope,
            face * (roof.run * t + away * roof.rise / slope),
        ]
    };
    let lie = |face: f32| quat_x(face * roof.rise.atan2(roof.run));
    for (px, t, face, half, coat) in [
        (1.30, 0.42, -1.0, [0.62, 0.55], Coat::Thatch),
        (-1.75, 0.70, -1.0, [0.42, 0.40], Coat::Thatch),
        (-0.7, 0.48, 1.0, [0.70, 0.60], Coat::Thatch),
        (-0.55, 0.80, -1.0, [0.75, 0.26], Coat::Moss),
        (1.7, 0.76, 1.0, [0.82, 0.30], Coat::Moss),
        (-2.2, 0.22, -1.0, [0.45, 0.22], Coat::Moss),
    ] {
        parts.push(tipped(
            cushion(
                [half[0], 0.035, half[1]],
                [0.7, 0.45],
                [6, 20],
                on(px, t, face, 0.0),
                coat,
            ),
            lie(face),
        ));
    }
    // Withies pegged over the ridge, crossed.
    for i in 0..8 {
        let a = -2.72 + 0.68 * i as f32;
        for face in [-1.0, 1.0] {
            let [p, q] = [on(a, 0.015, face, 0.02), on(a + 0.34, 0.20, face, 0.0)];
            let r = on(a + 0.68, 0.015, face, 0.02);
            for [p, q] in [[p, q], [r, q]] {
                parts.push(limb(
                    &[[p[0], p[1], p[2], 0.022], [q[0], q[1], q[2], 0.022]],
                    [5, 2],
                    Coat::Withy,
                ));
            }
        }
    }

    // Gable ends: mud between two crucks, which are one tree split in two.
    let peak = roof.at[1] + roof.rise;
    for end in [-1.0, 1.0] {
        let tall = peak - TOP + 0.10;
        let mut side = vec![gable(
            [2.0 * z - 0.04, tall, 0.24],
            [0.0, TOP - 0.10, 0.10],
            Coat::Mud,
        )];
        for e in [-1.0, 1.0] {
            side.push(crook(&[
                [e * (z + 0.02), 0.10, -0.06, 0.125],
                [e * (z - 0.06), TOP * 0.55, -0.06, 0.120],
                [e * (z - 0.34), TOP * 1.02, -0.06, 0.112],
                [e * 0.62, TOP + tall * 0.55, -0.06, 0.100],
                [-e * 0.10, peak - 0.10, -0.06 - 0.03 * e, 0.085],
            ]));
        }
        side.push(crook(&[
            [-z * 0.80, TOP + 0.10, -0.07, 0.080],
            [0.0, TOP + 0.05, -0.07, 0.085],
            [z * 0.80, TOP + 0.13, -0.07, 0.075],
        ]));
        parts.extend(carried(
            side,
            [end * x, 0.0, 0.0],
            quat_y(-end * FRAC_PI_2),
            1.0,
        ));
    }

    // The door of three odd planks, ajar on its leather, and its frame.
    let door = [-1.10, FLOOR, -z];
    parts.push(slab(
        [0.96, 1.60, 0.08],
        plus(door, [0.0, 0.80, 0.0]),
        Coat::Dark,
    ));
    for (i, (w, h)) in [(0.30, 1.52), (0.27, 1.45), (0.31, 1.54)]
        .into_iter()
        .enumerate()
    {
        let px = -0.31 + 0.305 * i as f32;
        parts.push(tipped(
            slab(
                [w, h, 0.05],
                plus(door, [px, 0.03 + h / 2.0, -0.07]),
                if i == 1 { Coat::Withy } else { Coat::GreyWood },
            ),
            quat_z(0.012 * jitter(i, 4)),
        ));
    }
    for (y, turn) in [(0.35, 0.03), (1.18, -0.05)] {
        parts.push(tipped(
            slab(
                [0.86, 0.12, 0.05],
                plus(door, [0.0, y, -0.105]),
                Coat::GreyWood,
            ),
            quat_z(turn),
        ));
    }
    for e in [-1.0, 1.0] {
        parts.push(crook(&[
            [door[0] + e * 0.55, 0.08, -z - 0.05, 0.085],
            [door[0] + e * 0.57, 0.95, -z - 0.05, 0.078],
            [door[0] + e * 0.53, 1.90, -z - 0.05, 0.080],
        ]));
    }
    parts.push(crook(&[
        [door[0] - 0.78, 1.86, -z - 0.06, 0.085],
        [door[0], 1.80, -z - 0.07, 0.090],
        [door[0] + 0.80, 1.88, -z - 0.06, 0.080],
    ]));
    parts.push(firm(worn(
        [1.15, 0.12, 0.42],
        0.04,
        [door[0], FLOOR - 0.10, -z - 0.52],
        Coat::Dressing,
    )));

    // The window: no glass, a shutter propped up and a candle in it.
    let window = [0.72, 1.34, -z];
    parts.push(slab([0.62, 0.50, 0.06], window, Coat::Dark));
    for e in [-1.0, 0.0, 1.0] {
        parts.push(crook(&[
            [window[0] + e * 0.31, window[1] - 0.34, -z - 0.04, 0.034],
            [window[0] + e * 0.31, window[1] + 0.32, -z - 0.04, 0.034],
        ]));
    }
    for y in [-0.29, 0.28] {
        parts.push(crook(&[
            [window[0] - 0.46, window[1] + y, -z - 0.05, 0.046],
            [window[0] + 0.46, window[1] + y + 0.02, -z - 0.05, 0.042],
        ]));
    }
    let wick = [window[0] - 0.15, window[1] - 0.13, -z - 0.06];
    parts.push(drum(
        0.028,
        0.14,
        8,
        plus(wick, [0.0, -0.06, 0.0]),
        Coat::Cream,
    ));
    parts.push(lit(
        boss(
            [0.028, 0.050, 0.028],
            [7, 9],
            plus(wick, [0.0, 0.055, 0.0]),
            glow(FLAME, 3.0),
        ),
        Lamp::Flame { over: 1.2 },
    ));
    parts.push(tipped(
        slab(
            [0.70, 0.52, 0.045],
            [window[0], window[1] + 0.42, -z - 0.27],
            Coat::GreyWood,
        ),
        quat_x(0.95),
    ));

    // Smoke finds its way out by the ridge.
    parts.push(fx::hearth_smoke(
        [1.05, roof.ridge_at(1.05) + 0.40, 0.0],
        0x70F0_DA11,
    ));

    // The garden before the wall: two rows of cabbages inside a hurdle.
    let bed = [1.62, FLOOR - 0.06, -z - 1.05];
    parts.push(firm(worn(
        [2.10, 0.34, 1.10],
        0.10,
        plus(bed, [0.0, 0.05, 0.0]),
        Coat::Earth,
    )));
    for i in 0..8 {
        let at = [
            -0.72 + 0.48 * (i % 4) as f32,
            0.20,
            -0.24 + 0.46 * (i / 4) as f32 + 0.03 * jitter(i, 3),
        ];
        parts.extend(cabbage(plus(bed, at), 0.185 + 0.02 * jitter(i, 8), i));
    }
    for i in 0..9 {
        let px = -1.08 + 0.27 * i as f32;
        parts.push(crook(&[
            [bed[0] + px, -0.02, bed[2] - 0.62, 0.030],
            [
                bed[0] + px + 0.02 * jitter(i, 5),
                0.62 + 0.05 * jitter(i, 6),
                bed[2] - 0.62,
                0.024,
            ],
        ]));
    }
    parts.push(slab(
        [2.16, 0.34, 0.045],
        plus(bed, [0.0, 0.33, -0.62]),
        Coat::Wattle,
    ));

    // By the door: a log to sit on, a bucket.
    parts.extend(carried(
        round_log([0.0, 0.17, 0.0], [0.95, 0.17], Coat::GreyWood),
        [-2.10, FLOOR - 0.03, -z - 0.40],
        quat_y(0.10),
        1.0,
    ));
    parts.extend(bucket([-0.30, FLOOR - 0.01, -z - 0.32], 0.15, Coat::Water));

    nest(ground, parts)
}
