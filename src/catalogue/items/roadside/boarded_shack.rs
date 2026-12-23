//! Boarded Shack - a poor Roadside secondary. A coffee stand in the shape of
//! an enamelled coffee pot, spout, lid and all, that closed long ago: its
//! door is planked over, its enamel chipped to rust. Somebody lives in it
//! all the same - there is light behind the boards, and the spout smokes.
//! The door faces the road (-Z).

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{
    attach, bind, cut_round, drum, firm, footing_disc, jitter, limb, nest, quat_mul, quat_x,
    quat_y, quat_z, round, slab, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{self, Coat};
use super::signs::{self, Pen};
use super::{desert, fx};

pub struct BoardedShack;

impl CatalogueEntry for BoardedShack {
    fn slug(&self) -> &'static str {
        "boarded_shack"
    }
    fn name(&self) -> &'static str {
        "Boarded Shack"
    }
    fn description(&self) -> &'static str {
        "Closed coffee stand shaped like a giant enamel pot, planked over; light behind the boards, a smoking spout."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 28.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The pot's outline from its foot to the rim of the lid: radius and height.
const POT: [(f32, f32); 9] = [
    (1.62, 0.16),
    (1.72, 0.30),
    (1.74, 0.62),
    (1.66, 1.30),
    (1.50, 2.05),
    (1.33, 2.72),
    (1.26, 3.00),
    (1.30, 3.10),
    (1.22, 3.16),
];
const ENAMEL: Coat = Coat::Faded([0.33, 0.57, 0.48]);
const CREAM: Coat = Coat::Faded(coats::CREAM);

/// The pot's radius at height `y`.
fn wide(y: f32) -> f32 {
    let at = POT
        .windows(2)
        .find(|pair| y <= pair[1].1)
        .unwrap_or(&POT[7..]);
    let ((r0, y0), (r1, y1)) = (at[0], at[1]);
    r0 + (r1 - r0) * ((y - y0) / (y1 - y0)).clamp(0.0, 1.0)
}

fn build_tree() -> Generator {
    let mut root = footing_disc(2.2, 4.0);
    let slab_ = firm(cut_round(
        &[
            (0.0, -0.1),
            (2.42, -0.1),
            (2.42, 0.13),
            (2.34, 0.18),
            (0.0, 0.18),
        ],
        28,
        [0.0; 3],
        Coat::Concrete,
    ));
    let mut parts = pot();
    parts.push(boards());
    parts.extend(porch());
    parts.extend(belongings());
    attach(&mut root, nest(slab_, bind(parts)));
    root
}

fn pot() -> Vec<Generator> {
    let mut outline = vec![(0.0, 0.16)];
    outline.extend(POT);
    outline.push((0.0, 3.16));
    let band = |low: f32, high: f32, more: f32, coat: Coat| {
        let mut run: Vec<(f32, f32)> = [low, (low + high) / 2.0, high]
            .map(|y| (wide(y) + more, y))
            .to_vec();
        run.insert(0, (0.0, low));
        run.push((0.0, high));
        cut_round(&run, 32, [0.0; 3], coat)
    };
    let mut parts = vec![
        firm(thrown(&outline, 32, [0.0; 3], ENAMEL)),
        band(0.17, 0.36, 0.030, Coat::Rust),
        band(1.02, 1.12, 0.020, CREAM),
        band(1.18, 1.24, 0.020, Coat::Faded([0.50, 0.075, 0.06])),
        band(2.66, 2.74, 0.022, Coat::Faded([0.50, 0.075, 0.06])),
        // The lid sits a little askew, its knob the size of a melon.
        tipped(
            thrown(
                &[
                    (0.0, -0.05),
                    (1.34, -0.05),
                    (1.38, 0.02),
                    (1.18, 0.22),
                    (0.72, 0.50),
                    (0.30, 0.62),
                    (0.13, 0.68),
                    (0.12, 0.76),
                    (0.26, 0.88),
                    (0.24, 1.04),
                    (0.0, 1.12),
                ],
                32,
                [0.04, 3.18, 0.0],
                Coat::Faded([0.50, 0.075, 0.06]),
            ),
            quat_z(-0.055),
        ),
        // The spout on the visitor's right, the handle on the left.
        limb(
            &[
                [-1.35, 1.05, 0.0, 0.46],
                [-1.95, 1.45, 0.0, 0.36],
                [-2.28, 2.05, 0.0, 0.27],
                [-2.48, 2.62, 0.0, 0.22],
                [-2.78, 2.98, 0.0, 0.19],
            ],
            [16, 4],
            ENAMEL,
        ),
        limb(
            &[[-2.72, 2.90, 0.0, 0.235], [-2.83, 3.03, 0.0, 0.225]],
            [16, 2],
            Coat::Rust,
        ),
        limb(
            &[
                [1.20, 2.72, 0.0, 0.10],
                [1.85, 2.92, 0.0, 0.13],
                [2.32, 2.62, 0.0, 0.14],
                [2.42, 1.95, 0.0, 0.13],
                [2.12, 1.35, 0.0, 0.12],
                [1.55, 1.10, 0.0, 0.10],
            ],
            [12, 4],
            Coat::Faded([0.50, 0.075, 0.06]),
        ),
        fx::stove_smoke([-2.86, 3.10, 0.0], 0x5A0C),
    ];
    // Where the enamel has chipped: rust in ragged patches, and the speckle
    // the pot was made with.
    let mut chips = Pen::new();
    for i in 0..26 {
        let turn = 2.399_963 * i as f32;
        let y = 0.5 + 2.1 * (0.5 + 0.5 * jitter(i, 3));
        let size = if i % 5 == 0 {
            0.24
        } else {
            0.05 + 0.02 * jitter(i, 9)
        };
        let ragged: Vec<[f32; 2]> = (0..8)
            .map(|k| {
                let a = TAU * k as f32 / 8.0;
                let r = size * (0.78 + 0.30 * jitter(i * 8 + k, 5));
                [r * a.sin(), r * a.cos()]
            })
            .collect();
        let lean = ((wide(y - 0.05) - wide(y + 0.05)) / 0.1).atan();
        let at = round(turn, wide(y) + 0.008 + size * size * 0.20, y);
        let stand = quat_mul(quat_y(PI / 2.0 - turn), quat_x(-lean));
        let coat = if i % 5 == 0 { Coat::Rust } else { CREAM };
        chips.sheet_turned(coat, &ragged, at, stand);
    }
    parts.push(chips.here());
    parts
}

/// The doorway and the serving hatch, both planked over by somebody in a
/// hurry, the light of a lamp between the planks.
fn boards() -> Generator {
    let mut pen = Pen::new();
    let mut door = Pen::new();
    door.block(Coat::Room, [1.06, 1.86, 0.10], [0.0, 0.93, 0.0]);
    door.block(Coat::Cream, [0.12, 2.02, 0.26], [-0.58, 0.98, 0.0]);
    door.block(Coat::Cream, [0.12, 2.02, 0.26], [0.58, 0.98, 0.0]);
    door.block(Coat::Cream, [1.34, 0.13, 0.27], [0.0, 1.98, 0.0]);
    for (i, (y, lean, coat)) in [
        (0.20, 0.03, Coat::Board),
        (0.46, -0.02, Coat::Drift),
        (0.71, 0.05, Coat::Board),
        (0.98, -0.03, Coat::Faded([0.42, 0.50, 0.40])),
        (1.27, 0.02, Coat::Drift),
        (1.52, -0.06, Coat::Board),
        (1.80, 0.04, Coat::Drift),
    ]
    .into_iter()
    .enumerate()
    {
        let long = 1.36 + 0.12 * jitter(i, 21);
        let at = [0.03 * jitter(i, 22), y, 0.15 + 0.004 * i as f32];
        door.block_turned(coat, [long, 0.185, 0.030], at, quat_z(lean));
    }
    door.block_turned(
        Coat::Board,
        [0.17, 2.15, 0.030],
        [0.05, 0.98, 0.212],
        quat_z(-0.62),
    );
    pen.set(&door, [0.0, 0.17, -1.66], signs::front());
    let mut hatch = Pen::new();
    hatch.block(Coat::Room, [1.00, 0.72, 0.10], [0.0, 0.0, 0.0]);
    for (x, y, w, h) in [
        (0.0, 0.42, 1.24, 0.11),
        (0.0, -0.42, 1.24, 0.11),
        (-0.56, 0.0, 0.11, 0.80),
        (0.56, 0.0, 0.11, 0.80),
    ] {
        hatch.block(Coat::Cream, [w, h, 0.24 - 0.01 * w], [x, y, 0.0]);
    }
    for (i, (y, lean)) in [(0.24, 0.05), (-0.03, -0.04), (-0.27, 0.03)]
        .into_iter()
        .enumerate()
    {
        let coat = [Coat::Drift, Coat::Board, Coat::Drift][i];
        hatch.block_turned(
            coat,
            [1.26, 0.18, 0.030],
            [0.0, y, 0.135 + 0.004 * i as f32],
            quat_z(lean),
        );
    }
    for (turn, y) in [(-PI / 2.0 + 1.05, 1.72), (PI / 2.0 + 0.45, 1.66)] {
        let at = round(turn, wide(y) - 0.02, y);
        let face = quat_mul(quat_y(PI / 2.0 - turn), quat_x(-0.20));
        pen.set(&hatch, at, face);
    }
    pen.here()
}

/// Two sheets of iron on crooked poles over the door, a step, and the sign's
/// old arrow with its dead bulbs.
fn porch() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, (x, z, coat)) in [
        (-0.46, -2.18, [0.50, 0.42, 0.36]),
        (0.50, -2.14, [0.24, 0.42, 0.38]),
    ]
    .into_iter()
    .enumerate()
    {
        let sheet = slab(
            [1.02, 0.03, 1.28],
            [x, 2.42 + 0.03 * i as f32, z],
            coats::corrugated(coat),
        );
        let turn = quat_mul(quat_z([0.05, -0.04][i]), quat_x(-0.20));
        parts.push(tipped(sheet, turn));
    }
    let mut pen = Pen::new();
    pen.rod(
        Coat::Board,
        [-0.92, -0.05, -2.62],
        [-0.86, 2.34, -2.66],
        0.045,
        0.1,
    );
    pen.rod(
        Coat::Board,
        [0.93, -0.05, -2.58],
        [0.98, 2.36, -2.62],
        0.045,
        0.1,
    );
    pen.rod(
        Coat::Board,
        [-1.08, 2.29, -2.64],
        [1.12, 2.35, -2.62],
        0.040,
        0.0,
    );
    // The arrow leans on the pot now.
    let mut arrow = Pen::new();
    let spine = signs::flowing(
        &[[-0.95, 0.42], [-0.40, 0.62], [0.20, 0.46], [0.62, 0.02]],
        3,
    );
    let cut = signs::ribbon(&spine, [0.26, 0.38], Some([0.46, 0.38]));
    signs::board(
        &mut arrow,
        &cut,
        0.10,
        [Coat::Faded([0.50, 0.075, 0.06]), Coat::Rust, CREAM],
    );
    signs::bulbs(
        &mut arrow,
        Coat::Unlit,
        &signs::spaced(&spine, 7),
        0.045,
        0.04,
    );
    let lean = quat_mul(quat_y(PI - 0.55), quat_x(-0.12));
    pen.set(&arrow, [1.42, 0.66, -1.50], lean);
    parts.push(pen.here());
    parts.push(firm(slab(
        [1.25, 0.16, 0.42],
        [0.0, 0.24, -2.05],
        Coat::Board,
    )));
    parts
}

/// What the tenant has: a chair of crates, a barrel for the rain, a line
/// with the washing, a row of cans with something green in them.
fn belongings() -> Vec<Generator> {
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (0.28, 0.0),
                (0.28, 0.27),
                (0.294, 0.29),
                (0.28, 0.31),
                (0.28, 0.57),
                (0.294, 0.59),
                (0.28, 0.61),
                (0.28, 0.86),
                (0.25, 0.86),
                (0.25, 0.80),
                (0.0, 0.80),
            ],
            20,
            [-1.62, 0.14, -1.42],
            Coat::Faded([0.55, 0.26, 0.10]),
        )),
        drum(0.25, 0.02, 20, [-1.62, 0.955, -1.42], Coat::Sky),
        desert::drift([1.45, 0.26, 0.62], [0.9, 0.06, 1.95], 0.35),
        desert::drift([0.95, 0.18, 0.48], [-1.55, 0.06, 1.70], -0.7),
        desert::drift([0.70, 0.13, 0.36], [1.75, 0.10, -1.65], 0.8),
        firm(worn(
            [0.46, 0.42, 0.42],
            0.02,
            [1.35, 0.38, -2.02],
            Coat::Board,
        )),
    ];
    let mut pen = Pen::new();
    // The line runs from the handle to a pole.
    let (a, b) = ([2.30, 2.62, 0.10], [1.75, 2.28, 2.45]);
    pen.rod(
        Coat::Board,
        [1.75, 0.0, 2.45],
        [1.72, 2.40, 2.47],
        0.040,
        0.15,
    );
    let sag = |t: f32| {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t - 0.55 * t * (1.0 - t),
            a[2] + (b[2] - a[2]) * t,
        ]
    };
    let line: Vec<[f32; 4]> = (0..=6)
        .map(|i| sag(i as f32 / 6.0))
        .map(|[x, y, z]| [x, y, z, 0.010])
        .collect();
    pen.cane(Coat::Dark, &line);
    let way = quat_y((a[2] - b[2]).atan2(b[0] - a[0]));
    for (t, cloth, coat) in [
        (
            0.24,
            vec![[-0.24, 0.0], [0.24, 0.0], [0.22, -0.62], [-0.22, -0.60]],
            Coat::Faded(coats::ROSE),
        ),
        (
            0.50,
            vec![
                [-0.20, 0.0],
                [0.20, 0.0],
                [0.24, -0.72],
                [0.05, -0.74],
                [0.0, -0.30],
                [-0.05, -0.74],
                [-0.24, -0.72],
            ],
            Coat::Faded([0.13, 0.20, 0.33]),
        ),
        (
            0.75,
            vec![[-0.22, 0.0], [0.22, 0.0], [0.24, -0.44], [-0.24, -0.46]],
            CREAM,
        ),
    ] {
        pen.sheet_turned(coat, &cloth, sag(t), way);
    }
    for (i, x) in [-0.42_f32, -0.15, 0.13].into_iter().enumerate() {
        let at = [1.35 + 0.16 * (i as f32 - 1.0), 0.585, -2.02 + 0.08 * x];
        let can = [
            Coat::Faded([0.50, 0.075, 0.06]),
            Coat::Rust,
            Coat::Faded(coats::AMBER),
        ][i];
        pen.rod(can, at, [at[0], at[1] + 0.13, at[2]], 0.055, 0.0);
        for k in 0..4 {
            let tip = round(1.7 * k as f32 + i as f32, 0.055, 0.0);
            let green = Coat::Paint([0.10, 0.30, 0.10]);
            pen.rod(
                green,
                [at[0], at[1] + 0.11, at[2]],
                [
                    at[0] + tip[0],
                    at[1] + 0.27 + 0.02 * k as f32,
                    at[2] + tip[2],
                ],
                0.016,
                0.5,
            );
        }
    }
    parts.push(pen.here());
    parts.extend(desert::set_down(desert::tuft(0.42, 6), [-0.95, 0.08, 1.98]));
    parts.extend(desert::set_down(
        desert::prickly_pear(1.05, desert::BLOOM),
        [2.02, 0.0, 1.52],
    ));
    parts
}
