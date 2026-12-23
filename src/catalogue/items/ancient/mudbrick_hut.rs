//! Mudbrick hut - the AncientClassical *poor* landmark. A house of sun-dried
//! brick, whitewashed as high as the brush reached: a blue door under a reed
//! shade, a vaulted store beside it, a bread oven in the yard, and a ladder
//! up to the roof, where the family sleeps in summer.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, cushion, drum, firm, footing, id_quat, jitter, limb, nest, quat_mul, quat_x,
    quat_y, quat_z, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{Amphora, dove, jar, poppies};
use super::house::{Hole, RIGHT, pierced, poles, thatch, window};
use super::order::arch;
use super::relief::Relief;
use crate::catalogue::items::util::bind;

pub struct MudbrickHut;

impl CatalogueEntry for MudbrickHut {
    fn slug(&self) -> &'static str {
        "mudbrick_hut"
    }
    fn name(&self) -> &'static str {
        "Mudbrick Hut"
    }
    fn description(&self) -> &'static str {
        "Whitewashed mud-brick house: a blue door under a reed shade, a bread oven smoking, a ladder up to the roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ANCIENT_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 28.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The yard's trodden earth, and the roof.
const YARD: f32 = 0.20;
const ROOF: f32 = 2.62;
/// The house: its middle and half its width, its front and its back.
const MID: f32 = 0.85;
const HALF: f32 = 2.05;
const FRONT: f32 = -0.45;
const BACK: f32 = 2.65;

/// The walls: a front with a real doorway, a body behind it, brick showing
/// where the whitewash has gone, and a soft kerb round the roof.
fn walls() -> Vec<Generator> {
    let tall = ROOF - YARD + 0.10;
    let door = Hole {
        x: -0.62,
        wide: 0.98,
        sill: 0.0,
        head: 1.92,
    };
    let pane = Hole {
        x: 0.95,
        wide: 0.62,
        sill: 1.05,
        head: 1.68,
    };
    let mut parts = pierced(
        [2.0 * HALF, tall, 0.36],
        &[door, pane],
        [MID, YARD - 0.06, FRONT + 0.18],
        0.0,
        Coat::Whitewash,
    );
    parts.push(firm(slab(
        [2.0 * HALF - 0.02, tall - 0.04, BACK - FRONT - 0.34],
        [MID, YARD + tall / 2.0 - 0.06, (BACK + FRONT + 0.34) / 2.0],
        Coat::Whitewash,
    )));
    // The door: blue boards on a timber sill, under a log.
    parts.push(firm(slab(
        [1.0, 1.96, 0.08],
        [MID - 0.62, YARD + 0.92, FRONT + 0.22],
        Coat::Blue,
    )));
    let mut boards = Relief::new(1.0)
        .bar(Coat::Bark, [0.0, 1.98, -0.30], [1.44, 0.20, 0.20], 0.02)
        .bar(Coat::Bark, [0.0, -0.02, -0.18], [1.10, 0.10, 0.40], 0.0)
        .oval(Coat::Gold, [0.32, 0.92, -0.05], [0.035, 0.035], 0.05, 0.0);
    for i in 0..5 {
        let x = 0.196 * (i as f32 - 2.0);
        boards = boards.bar(
            Coat::Blue,
            [x, 0.93, -0.012 - 0.008 * (i % 2) as f32],
            [0.182, 1.82, 0.04],
            0.0,
        );
    }
    for y in [0.42, 1.50] {
        boards = boards.bar(Coat::Bark, [0.0, y, -0.04], [0.90, 0.09, 0.04], 0.0);
    }
    parts.push(boards.at([MID - 0.62, YARD, FRONT + 0.17], id_quat()));
    parts.push(window(
        [0.62, 0.62],
        [MID + 0.95, YARD + 1.30, FRONT + 0.075],
        0.0,
        [Coat::Bark, Coat::Bark],
    ));
    parts.push(window(
        [0.42, 0.42],
        [MID + HALF + 0.005, YARD + 1.75, 1.45],
        RIGHT,
        [Coat::Bark, Coat::Bark],
    ));
    // The bare foot of the wall, higher where the rain drives.
    let foot = [
        ([2.0 * HALF + 0.07, 0.44], [0.0, FRONT + 0.04, 0.24], true),
        ([2.0 * HALF + 0.07, 0.62], [0.0, BACK - 0.05, 0.24], false),
    ];
    for ([wide, high], [x, z, deep], before) in foot {
        if before {
            // Left and right of the door.
            let gap = MID - 0.62;
            let [left, right] = [MID - HALF - 0.035, MID + HALF + 0.035];
            for [from, to] in [[left, gap - 0.52], [gap + 0.52, right]] {
                parts.push(firm(worn(
                    [to - from, high, deep],
                    0.03,
                    [(from + to) / 2.0, YARD + high / 2.0 - 0.05, z],
                    Coat::MudBrick,
                )));
            }
        } else {
            parts.push(firm(worn(
                [wide, high, deep],
                0.03,
                [MID + x, YARD + high / 2.0 - 0.05, z],
                Coat::MudBrick,
            )));
        }
    }
    for (e, high) in [(-1.0, 0.50), (1.0, 0.54)] {
        parts.push(firm(worn(
            [0.24, high, BACK - FRONT],
            0.03,
            [
                MID + e * (HALF - 0.055),
                YARD + high / 2.0 - 0.05,
                (BACK + FRONT) / 2.0,
            ],
            Coat::MudBrick,
        )));
    }
    // Where the plaster fell.
    for ([x, y, z], [wide, high, deep]) in [
        ([MID + 1.72, 2.28, FRONT], [0.40, 0.26, 0.06]),
        ([MID + 1.50, 0.62, FRONT], [0.42, 0.30, 0.06]),
        ([MID + HALF, 0.86, 0.55], [0.06, 0.42, 0.50]),
        ([MID + HALF, 2.20, 2.20], [0.06, 0.32, 0.44]),
        ([MID - 1.0, 0.82, BACK], [0.66, 0.36, 0.06]),
        ([MID - 0.62, 1.12, BACK], [0.30, 0.24, 0.05]),
        ([MID + 1.45, 2.34, BACK], [0.44, 0.22, 0.06]),
    ] {
        parts.push(cushion(
            [wide, high, deep * 0.5],
            [0.7, 0.6],
            [6, 14],
            [x, y, z],
            Coat::MudBrick,
        ));
    }
    // Roof logs out through the front, and the kerb.
    parts.push(poles(
        [MID - 1.72, ROOF - 0.20, FRONT + 0.2],
        [MID - 1.72, ROOF - 0.22, FRONT - 0.34],
        [0.688, 0.0, 0.0],
        6,
        0.075,
        Coat::Bark,
    ));
    let [left, right] = [MID - HALF + 0.09, MID + HALF - 0.09];
    let [near, far] = [FRONT + 0.09, BACK - 0.09];
    let kerb = ROOF + 0.12;
    let run = |a: [f32; 2], b: [f32; 2], salt: usize| {
        let stations: Vec<[f32; 4]> = (0..=5)
            .map(|i| {
                let t = i as f32 / 5.0;
                [
                    a[0] + (b[0] - a[0]) * t,
                    kerb + 0.025 * jitter(i, salt),
                    a[1] + (b[1] - a[1]) * t,
                    0.15 + 0.012 * jitter(i, salt + 1),
                ]
            })
            .collect();
        limb(&stations, [10, 2], Coat::Whitewash)
    };
    parts.push(run([left, near], [right, near], 3));
    parts.push(run([left, far], [right, far], 5));
    parts.push(run([left, near], [left, far], 7));
    parts.push(run([right, near], [right, far], 9));
    parts
}

/// The reed shade before the door, on three crooked posts.
fn shade() -> Vec<Generator> {
    let [low, high] = [2.10, 2.32];
    let out = FRONT - 1.85;
    let mut parts = Vec::new();
    for (i, x) in [MID - 1.85, MID + 0.05, MID + 1.88].into_iter().enumerate() {
        let bow = 0.07 * jitter(i, 21);
        parts.push(firm(limb(
            &[
                [x + bow, YARD - 0.3, out + 0.04, 0.075],
                [x - bow, YARD + 0.75, out - bow, 0.062],
                [x + 1.4 * bow, YARD + 1.4, out + bow, 0.058],
                [x, low + 0.02, out, 0.052],
            ],
            [8, 3],
            Coat::Bark,
        )));
    }
    parts.push(limb(
        &[
            [MID - 2.25, low + 0.03, out, 0.050],
            [MID - 0.6, low + 0.07, out + 0.02, 0.058],
            [MID + 0.9, low + 0.02, out - 0.02, 0.055],
            [MID + 2.28, low + 0.05, out, 0.046],
        ],
        [8, 3],
        Coat::Bark,
    ));
    parts.push(poles(
        [MID - 1.95, high, FRONT + 0.05],
        [MID - 1.95, low + 0.09, out - 0.24],
        [0.65, 0.0, 0.0],
        7,
        0.036,
        Coat::Bark,
    ));
    let slope = ((high - low - 0.09) / 1.9_f32).atan();
    parts.extend(thatch(
        [4.28, 0.15, 2.02],
        [MID, (high + low) / 2.0 + 0.13, FRONT - 0.98],
        slope,
    ));
    // Garlic and figs hung up to dry.
    let mut strings = Relief::new(1.0);
    for (x, coat) in [(1.05, Coat::Cream), (1.22, Coat::Purple), (1.40, Coat::Red)] {
        for i in 0..5 {
            strings = strings.oval(
                coat,
                [
                    MID + x + 0.02 * jitter(i, 5),
                    low - 0.12 - 0.085 * i as f32,
                    out - 0.02,
                ],
                [0.045, 0.048],
                0.08,
                0.0,
            );
        }
        strings = strings.tube(
            Coat::Straw,
            [MID + x, low + 0.02, out],
            [MID + x, low - 0.46, out],
            [0.010, 0.010],
        );
    }
    parts.push(strings.at([0.0; 3], id_quat()));
    parts
}

/// The barrel-vaulted store, its hatch a wooden one.
fn store() -> Vec<Generator> {
    let [x, near, far] = [-2.08, 0.55, 2.55];
    let r = 0.88;
    let spring = YARD + 0.72;
    let mid = (near + far) / 2.0;
    let mut parts = vec![
        firm(tipped(
            drum(r, far - near, 28, [x, spring, mid], Coat::MudBrick),
            quat_x(FRAC_PI_2),
        )),
        firm(slab(
            [2.0 * r - 0.01, spring - YARD + 0.1, far - near - 0.02],
            [x, (spring + YARD) / 2.0 - 0.05, mid],
            Coat::MudBrick,
        )),
        arch(
            r - 0.13,
            [0.18, 0.14],
            13,
            Coat::Whitewash,
            [x, spring, near - 0.02],
            0.0,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.19, spring - YARD + 0.05, 0.16],
            [x + e * (r - 0.045), (spring + YARD) / 2.0, near - 0.02],
            Coat::Whitewash,
        )));
    }
    let mut hatch = Relief::new(1.0)
        .bar(Coat::Dark, [0.0, 0.50, 0.0], [0.78, 1.02, 0.03], 0.0)
        .bar(Coat::Bark, [0.0, 1.05, -0.06], [0.98, 0.13, 0.16], 0.0);
    for i in 0..4 {
        let x = 0.17 * (i as f32 - 1.5);
        hatch = hatch.bar(
            [Coat::Bark, Coat::Straw][i % 2],
            [x, 0.48, -0.03],
            [0.155, 0.94, 0.04],
            0.0,
        );
    }
    hatch = hatch.bar(Coat::Bark, [0.0, 0.66, -0.06], [0.70, 0.08, 0.04], 0.0);
    parts.push(hatch.at([x, YARD, near - 0.02], id_quat()));
    parts
}

/// The bread oven, its mouth to the yard.
fn oven() -> Vec<Generator> {
    let [x, z] = [-2.25, -1.45];
    let mut parts = vec![
        firm(worn(
            [1.30, 0.42, 1.20],
            0.06,
            [x, YARD + 0.15, z],
            Coat::MudBrick,
        )),
        firm(cushion(
            [0.55, 0.60, 0.52],
            [0.9, 1.0],
            [12, 24],
            [x, YARD + 0.40, z + 0.04],
            Coat::Whitewash,
        )),
        limb(
            &[
                [x, YARD + 0.92, z + 0.12, 0.13],
                [x, YARD + 1.14, z + 0.12, 0.10],
            ],
            [10, 2],
            Coat::Clay,
        ),
    ];
    parts.push(
        Relief::new(1.0)
            .oval(Coat::Clay, [0.0, 0.0, 0.0], [0.27, 0.27], 0.16, 0.0)
            .oval(Coat::Dark, [0.0, 0.0, -0.03], [0.20, 0.20], 0.14, 0.0)
            .bar(Coat::Clay, [0.0, -0.20, -0.08], [0.62, 0.06, 0.26], 0.0)
            .at([x, YARD + 0.58, z - 0.44], id_quat()),
    );
    parts.push(boss(
        [0.15, 0.09, 0.06],
        [6, 12],
        [x, YARD + 0.50, z - 0.52],
        Coat::Coals,
    ));
    // Loaves on the ledge.
    for (i, dx) in [-0.38, 0.38].into_iter().enumerate() {
        parts.push(boss(
            [0.13, 0.065, 0.12],
            [6, 12],
            [x + dx, YARD + 0.41, z - 0.36 + 0.06 * i as f32],
            Coat::PaleClay,
        ));
    }
    parts
}

/// What stands about: the ladder, the bed on the roof, jars, a bench.
fn yard() -> Vec<Generator> {
    let mut parts = Vec::new();
    let wall = MID + HALF;
    for z in [0.55, 1.02] {
        parts.push(limb(
            &[
                [wall + 0.86, YARD - 0.05, z, 0.042],
                [wall + 0.45, 1.70, z + 0.02, 0.038],
                [wall + 0.02, 3.32, z, 0.034],
            ],
            [7, 3],
            Coat::Bark,
        ));
    }
    let mut rungs = Relief::new(1.0);
    for i in 0..9 {
        let t = 0.07 + 0.105 * i as f32;
        let at = [0.86 - 0.84 * t, 0.10 + 3.22 * t, 0.0];
        rungs = rungs.tube(
            Coat::Straw,
            [at[0], at[1], -0.31],
            [at[0], at[1], 0.31],
            [0.026, 0.026],
        );
    }
    parts.push(rungs.at([wall, 0.0, 0.785], id_quat()));
    // On the roof: a shade of its own over a bed of straw.
    let [x, z] = [MID + 0.75, 1.55];
    for (i, [dx, dz]) in [[-0.95, -0.72], [0.95, -0.72], [-0.95, 0.72], [0.95, 0.72]]
        .into_iter()
        .enumerate()
    {
        let up = 1.32 + 0.14 * dz;
        let bow = 0.04 * jitter(i, 31);
        parts.push(limb(
            &[
                [x + dx, ROOF - 0.1, z + dz, 0.050],
                [x + dx + bow, ROOF + up * 0.5, z + dz - bow, 0.044],
                [x + dx, ROOF + up, z + dz, 0.040],
            ],
            [7, 3],
            Coat::Bark,
        ));
    }
    parts.extend(thatch([2.34, 0.14, 1.92], [x, ROOF + 1.38, z], 0.10));
    parts.push(cushion(
        [0.72, 0.10, 0.40],
        [0.4, 0.4],
        [8, 16],
        [x, ROOF + 0.10, z + 0.1],
        Coat::Red,
    ));
    parts.push(cushion(
        [0.17, 0.08, 0.30],
        [0.7, 0.5],
        [7, 12],
        [x + 0.48, ROOF + 0.24, z + 0.1],
        Coat::Cream,
    ));
    // The bench by the door, and what stands on and by it.
    parts.push(firm(worn(
        [1.66, 0.46, 0.46],
        0.06,
        [MID + 1.12, YARD + 0.20, FRONT - 0.20],
        Coat::Whitewash,
    )));
    parts.push(cushion(
        [0.56, 0.035, 0.20],
        [0.4, 0.3],
        [6, 14],
        [MID + 0.92, YARD + 0.455, FRONT - 0.22],
        Coat::Purple,
    ));
    let water = Amphora {
        foot: [MID + 1.72, YARD + 0.42, FRONT - 0.22],
        radius: 0.13,
        height: 0.44,
    };
    parts.extend(water.of(Coat::Clay));
    for (x, z, tall, lean, coat) in [
        (MID - 1.62, FRONT - 0.18, 0.86, 0.10, Coat::Clay),
        (MID - 1.32, FRONT - 0.24, 0.70, -0.12, Coat::PaleClay),
        (MID - 1.80, FRONT - 0.52, 0.62, 0.20, Coat::Clay),
    ] {
        parts.extend(jar(
            [x, YARD - 0.10, z],
            tall,
            quat_mul(quat_y(x * 3.0), quat_z(lean)),
            coat,
        ));
    }
    // A basket of olives.
    let [x, z] = [MID + 1.62, FRONT - 1.35];
    parts.push(firm(crate::catalogue::items::util::thrown(
        &[
            (0.0, 0.0),
            (0.17, 0.0),
            (0.25, 0.14),
            (0.24, 0.28),
            (0.21, 0.28),
            (0.0, 0.22),
        ],
        18,
        [x, YARD - 0.01, z],
        Coat::Reed,
    )));
    parts.push(boss(
        [0.20, 0.09, 0.20],
        [6, 14],
        [x, YARD + 0.24, z],
        Coat::Laurel,
    ));
    parts
}

fn build_tree() -> Generator {
    let ground = firm(worn(
        [7.3, 0.60, 5.9],
        0.10,
        [0.05, YARD - 0.30, 0.15],
        Coat::Earth,
    ));
    let mut parts = walls();
    parts.extend(shade());
    parts.extend(store());
    parts.extend(oven());
    parts.extend(yard());
    // The lamp in its niche by the door.
    let lamp = [MID + 0.17, YARD + 1.52, FRONT - 0.07];
    parts.push(worn(
        [0.26, 0.07, 0.20],
        0.02,
        [lamp[0], lamp[1] - 0.13, lamp[2]],
        Coat::MudBrick,
    ));
    parts.push(boss(
        [0.085, 0.040, 0.070],
        [6, 12],
        [lamp[0], lamp[1] - 0.065, lamp[2]],
        Coat::Clay,
    ));
    parts.push(lit(
        boss([0.026, 0.055, 0.026], [6, 8], lamp, Coat::Flame),
        Lamp::Flame { over: 1.6 },
    ));
    parts.extend(dove(
        [MID - 1.2, ROOF + 0.26, FRONT + 0.10],
        0.4,
        Coat::Cream,
    ));
    parts.extend(dove(
        [MID - 0.85, ROOF + 0.27, FRONT + 0.08],
        -0.6,
        Coat::PaleClay,
    ));
    parts.push(poppies([-1.25, YARD, -2.30], 7, 0.44, 3));
    parts.push(poppies([3.30, YARD, -1.75], 6, 0.40, 11));
    let mut hut = nest(ground, bind(parts));
    attach(&mut hut, footing(7.2, 5.8, [0.05, 0.15], 5.0));
    attach(
        &mut hut,
        fx::wisp([-2.25, YARD + 1.2, -1.33], 1.0, fx::SMOKE, 0x0B2E_AD01),
    );
    hut
}
