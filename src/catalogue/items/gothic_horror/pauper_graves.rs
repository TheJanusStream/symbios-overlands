//! Pauper's Graves - four mounds and a box still waiting for its hole. Boards
//! tied into crosses, no names; but somebody has left a rose, and a light
//! stands among them that nobody lit.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, cushion, firm, footing, jitter, limb, nest, quat_mul, quat_x, quat_y, quat_z, slab,
    thrown, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::haunts::{candle, lantern, long_bone, raven, rose, skull};
use super::tracery::{P, Tracery};

pub struct PauperGraves;

impl CatalogueEntry for PauperGraves {
    fn slug(&self) -> &'static str {
        "pauper_graves"
    }
    fn name(&self) -> &'static str {
        "Pauper's Graves"
    }
    fn description(&self) -> &'static str {
        "Four bare mounds under crosses of tied boards, a coffin on trestles, a bent thorn, one rose, and a light nobody lit."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The thorn's stem, its boughs and its twigs, `[x, y, z, radius]` from the
/// ground out.
const THORN: [&[[f32; 4]]; 7] = [
    &[
        [0.62, -0.20, 2.02, 0.15],
        [0.52, 0.55, 1.96, 0.105],
        [0.72, 1.20, 1.86, 0.085],
        [0.34, 1.95, 1.72, 0.065],
        [-0.40, 2.45, 1.50, 0.040],
        [-1.10, 2.42, 1.30, 0.012],
    ],
    &[
        [0.70, 1.20, 1.86, 0.065],
        [1.12, 1.80, 1.98, 0.042],
        [1.02, 2.40, 1.84, 0.012],
    ],
    &[
        [0.32, 1.96, 1.72, 0.048],
        [0.18, 2.50, 1.94, 0.030],
        [-0.34, 2.95, 1.86, 0.012],
    ],
    &[
        [1.10, 1.76, 1.97, 0.032],
        [1.48, 1.96, 1.76, 0.020],
        [1.62, 2.30, 1.70, 0.010],
    ],
    &[
        [-0.10, 2.27, 1.58, 0.036],
        [-0.42, 2.16, 1.20, 0.022],
        [-0.86, 2.24, 0.98, 0.010],
    ],
    &[
        [-0.40, 2.45, 1.50, 0.032],
        [-0.78, 2.72, 1.56, 0.020],
        [-1.22, 2.76, 1.42, 0.010],
    ],
    &[
        [0.53, 0.60, 1.95, 0.050],
        [0.20, 0.98, 2.06, 0.028],
        [0.02, 1.36, 1.98, 0.010],
    ],
];

/// A cross of two boards bound with cord, `h` high.
fn board_cross(h: f32) -> Tracery {
    let mut t = Tracery::new();
    let upright: Vec<P> = vec![
        [-0.055, -0.35],
        [0.055, -0.35],
        [0.060, h - 0.05],
        [0.020, h],
        [-0.015, h - 0.06],
        [-0.050, h + 0.01],
    ];
    t.cut(Coat::Wood, &upright, [-0.022, 0.022]);
    let y = h * 0.70;
    let arm = h * 0.30;
    let across: Vec<P> = vec![
        [-arm, y - 0.05],
        [arm - 0.04, y - 0.045],
        [arm, y + 0.015],
        [arm - 0.05, y + 0.055],
        [-arm + 0.03, y + 0.050],
    ];
    t.cut(Coat::Wood, &across, [-0.058, -0.006]);
    for turn in [0.78, -0.78] {
        t.block_turned(
            Coat::Bone,
            [0.17, 0.028, 0.105],
            [0.0, y, -0.018],
            quat_z(turn),
        );
    }
    t
}

/// The box on its two trestles, its lid a hand's breadth open.
fn coffin() -> Vec<Generator> {
    let at = [1.55, 0.62, 1.95];
    let mut t = Tracery::new();
    // Drawn from above: local Y runs along the box.
    let plan: Vec<P> = vec![
        [-0.17, -0.90],
        [0.17, -0.90],
        [0.31, 0.45],
        [0.19, 0.90],
        [-0.19, 0.90],
        [-0.31, 0.45],
    ];
    t.cut(Coat::Oak(0.15), &plan, [0.0, 0.34]);
    let lid: Vec<P> = plan.iter().map(|&[x, y]| [x * 1.07, y * 1.03]).collect();
    let mut top = Tracery::new();
    top.cut(Coat::Oak(0.15), &lid, [-0.045, 0.0]);
    top.block(Coat::Wood, [0.06, 1.05, 0.045], [0.0, 0.05, -0.050]);
    top.block(Coat::Wood, [0.34, 0.06, 0.045], [0.0, 0.30, -0.053]);
    t.add(top, [0.075, 0.02, -0.004], quat_z(0.09));
    t.solid(Coat::Oak(0.15), [0.36, 1.70, 0.28], [0.0, 0.0, 0.17]);
    // Lying down: its front face looks up.
    let lay = quat_mul(quat_y(0.35), quat_x(PI / 2.0));
    let mut parts = vec![t.at_turned([at[0], at[1] + 0.34, at[2]], lay)];
    for (s, far) in [(-1.0, 0.60), (1.0, 0.55)] {
        let (sin, cos) = 0.35_f32.sin_cos();
        let mut trestle = Tracery::new();
        trestle.solid(Coat::Wood, [0.92, 0.09, 0.10], [0.0, 0.562, 0.0]);
        for e in [-1.0, 1.0] {
            for front in [-1.0, 1.0] {
                trestle.strut(
                    Coat::Wood,
                    [e * 0.36, 0.56, 0.0],
                    [e * 0.42, -0.08, front * 0.20],
                    [0.055, 0.055],
                    0.0,
                    0.0,
                );
            }
        }
        parts.push(trestle.at_turned(
            [at[0] + s * far * sin, 0.0, at[2] + s * far * cos],
            quat_y(0.35 + 0.05 * s),
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mound = |x: f32, z: f32, w: f32, l: f32, coat: Coat| {
        firm(cushion(
            [w / 2.0, 0.30, l / 2.0],
            [0.9, 0.75],
            [9, 18],
            [x, 0.0, z],
            coat,
        ))
    };
    let first = mound(0.0, 0.30, 0.90, 1.75, Coat::Earth);
    let mut parts = vec![
        mound(-1.45, 0.15, 0.85, 1.65, Coat::Sward),
        mound(1.40, 0.20, 0.80, 1.55, Coat::Earth),
        mound(-0.75, 1.95, 1.40, 0.80, Coat::Sward),
    ];
    // The crosses at their heads, each leaning its own way.
    let mut crosses = Tracery::new();
    for (i, (x, z, h)) in [
        (0.0, -0.66, 1.25),
        (-1.48, -0.76, 1.05),
        (1.42, -0.66, 0.85),
        (-1.62, 1.95, 1.10),
    ]
    .into_iter()
    .enumerate()
    {
        let lean = quat_mul(
            quat_mul(quat_y(0.3 * jitter(i, 1)), quat_z(0.16 * jitter(i, 2))),
            quat_x(0.07 + 0.08 * jitter(i, 3)),
        );
        crosses.add(board_cross(h), [x, 0.06, z], lean);
    }
    parts.push(crosses.at([0.0; 3]));
    parts.extend(coffin());
    // Stones that keep the dogs off, round two of the mounds.
    for i in 0..11 {
        let a = i as f32 / 11.0 * 2.0 * PI + 0.2;
        let r = 0.075 + 0.025 * jitter(i, 4);
        let at = [0.50 * a.sin(), 0.03, 0.30 + 0.93 * a.cos()];
        let pebble = cushion([r * 1.2, r, r], [0.8; 2], [6, 9], at, Coat::Lichened);
        parts.push(tipped(pebble, quat_y(a)));
    }
    // The rose, and a candle in a cracked cup.
    let mut flower = Tracery::new();
    flower.strut(
        Coat::Ivy,
        [0.0; 3],
        [0.34, 0.015, 0.0],
        [0.014, 0.014],
        0.0,
        0.0,
    );
    flower.add(rose(Coat::Rose, 0.075), [0.0, 0.02, 0.0], quat_y(1.2));
    parts.push(flower.at_turned([0.10, 0.315, 0.12], quat_mul(quat_y(0.6), quat_z(-0.06))));
    let cup = [
        (0.0, 0.0),
        (0.055, 0.0),
        (0.075, 0.09),
        (0.066, 0.09),
        (0.05, 0.03),
        (0.0, 0.03),
    ];
    parts.push(thrown(&cup, 12, [0.22, 0.215, -0.24], Coat::Wax));
    parts.extend(candle([0.22, 0.24, -0.24], 0.11, None));
    // A skull the rain has washed out, and a bone or two.
    parts.extend(skull(
        [-0.70, 0.02, -0.55],
        quat_mul(quat_y(-0.5), quat_z(0.25)),
        1.0,
        Coat::Bone,
        Coat::Dark,
    ));
    for (i, (x, z, turn)) in [(-0.62, 0.95, 0.6), (-0.82, 1.18, -0.4)]
        .into_iter()
        .enumerate()
    {
        let lie = quat_mul(quat_y(turn), quat_z(-PI / 2.0));
        parts.push(long_bone(
            [x - 0.2, 0.045, z],
            lie,
            0.42,
            0.024,
            [Coat::Bone, Coat::OldBone][i],
        ));
    }
    // The leaning post with the light on it.
    let [x, z] = [-2.20, 0.75];
    parts.push(firm(limb(
        &[
            [x, -0.25, z, 0.075],
            [x + 0.03, 0.8, z - 0.02, 0.060],
            [x + 0.12, 1.75, z - 0.05, 0.052],
        ],
        [8, 3],
        Coat::Bark,
    )));
    let mut arm = Tracery::new();
    arm.strut(
        Coat::Wood,
        [0.0, 0.0, 0.0],
        [0.52, 0.10, 0.0],
        [0.05, 0.06],
        0.0,
        0.0,
    );
    arm.strut(
        Coat::Wood,
        [0.0, -0.32, 0.0],
        [0.30, 0.05, 0.0],
        [0.04, 0.045],
        0.0,
        0.0,
    );
    arm.block(Coat::Iron, [0.016, 0.20, 0.016], [0.45, 0.02, 0.0]);
    parts.push(arm.at([x + 0.10, 1.60, z - 0.05]));
    let at = [x + 0.55, 1.33, z - 0.05];
    parts.extend(lantern(
        at,
        0.50,
        Coat::Marsh,
        Some(Lamp::Flame { over: 1.1 }),
    ));
    parts.extend(raven([x + 0.12, 1.745, z - 0.05], 0.4, 0.95));
    // A thorn nobody planted, bent over the graves by the wind.
    for stations in THORN {
        parts.push(limb(stations, [6, 3], Coat::Bark));
    }
    // What is left of the paling at the back: no two boards of a height.
    let mut paling = Tracery::new();
    for i in 0..8 {
        let h = 0.80 + 0.22 * jitter(i, 11);
        let board: [P; 5] = [
            [-0.065, -0.25],
            [0.065, -0.25],
            [0.065, h - 0.09],
            [0.0, h],
            [-0.065, h - 0.09],
        ];
        let mut one = Tracery::new();
        one.cut(Coat::Wood, &board, [-0.014, 0.014]);
        let x = -2.22 + 0.26 * i as f32;
        paling.add(one, [x, 0.0, 2.24], quat_z(0.13 * jitter(i, 12)));
    }
    paling.strut(
        Coat::Wood,
        [-2.32, 0.58, 2.284],
        [-0.30, 0.42, 2.284],
        [0.07, 0.05],
        0.0,
        0.0,
    );
    parts.push(paling.at([0.0; 3]));
    // The spade, and tufts round the lot.
    let mut spade = Tracery::new();
    spade.cut(
        Coat::Iron,
        &[
            [-0.11, 0.30],
            [-0.10, 0.04],
            [0.0, -0.06],
            [0.10, 0.04],
            [0.11, 0.30],
        ],
        [-0.012, 0.012],
    );
    spade.block(Coat::Wood, [0.036, 0.95, 0.036], [0.0, 0.74, 0.0]);
    spade.block(Coat::Wood, [0.20, 0.045, 0.045], [0.0, 1.23, 0.0]);
    parts.push(spade.at_turned([1.45, 0.20, 0.45], quat_mul(quat_x(0.14), quat_z(-0.12))));
    for (i, (x, z)) in [
        (-2.15, -0.35),
        (0.72, -0.62),
        (0.70, 1.20),
        (-1.75, 1.35),
        (2.15, 0.65),
        (0.25, 2.35),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..3 {
            let a = 2.1 * k as f32 + jitter(i, 5);
            let out = 0.05 + 0.03 * jitter(i + k, 6);
            parts.push(tipped(
                slab(
                    [0.02, 0.30 + 0.06 * jitter(i, 7 + k), 0.045],
                    [x + out * a.sin(), 0.10, z + out * a.cos()],
                    Coat::Ivy,
                ),
                quat_mul(quat_y(a), quat_x(0.28)),
            ));
        }
    }
    let mut lot = nest(first, parts);
    attach(&mut lot, footing(4.9, 3.9, [0.0, 0.82], 4.0));
    attach(&mut lot, fx::marsh_light([-0.6, 0.45, 0.9], 0x60F0_9A07));
    lot
}
