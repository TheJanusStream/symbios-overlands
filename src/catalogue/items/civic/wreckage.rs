//! Wreckage - the corner of a house that did not fall, and the first new
//! courses beside it (#972). An escalation-Conflict scatter prop.
//!
//! It is on its way up again. The bricks have been knocked clean and
//! stacked, a line is stretched for the next course, the trowel stands in
//! the mortar. On the wall one still sees the room's own paint. The window
//! kept its frame, and somebody has put a jar of flowers on the sill.
//!
//! The wall runs along X; its street side is the -Z render front.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, bind_walls, boss, carried, cushion, cut_round, firm, jitter, limb, plus, quat_mul,
    quat_x, quat_y, quat_z, slab, strut, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{EscalationBand, EscalationTier, ThemeArchetype};

use super::coats::{Coat, Dye, Wood};
use super::craft::{held, hung};

/// The wall's line and its thickness.
const WALL_Z: f32 = 0.10;
const THICK: f32 = 0.24;
/// The window: from, to, and its sill and head.
const OPEN: [f32; 2] = [-0.52, 0.16];
const SILL: f32 = 0.78;
const LINTEL: f32 = 1.56;
/// A brick with its joint, and a course.
const BRICK: [f32; 3] = [0.215, 0.066, 0.102];
const COURSE: f32 = 0.078;

pub struct Wreckage;

impl CatalogueEntry for Wreckage {
    fn slug(&self) -> &'static str {
        "wreckage"
    }
    fn name(&self) -> &'static str {
        "Wreckage"
    }
    fn description(&self) -> &'static str {
        "A house wall that did not fall, its bricks stacked for the next course."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::only(EscalationTier::Conflict)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// What still stands: each piece from, to; bottom, top. The broken edges
/// step by whole courses.
fn standing() -> Vec<Generator> {
    let pieces = [
        ([-1.16, -1.05], [-0.28, 1.10]),
        ([-1.05, -0.86], [-0.28, 1.72]),
        ([-0.86, OPEN[0]], [-0.28, 2.03]),
        ([OPEN[0], OPEN[1]], [-0.28, SILL - 0.05]),
        ([OPEN[0], -0.14], [LINTEL + 0.10, 1.96]),
        ([-0.14, 0.04], [LINTEL + 0.10, 1.80]),
        ([OPEN[1], 0.42], [-0.28, 1.49]),
        ([0.42, 0.60], [-0.28, 1.18]),
        ([0.60, 0.74], [-0.28, 0.86]),
        ([0.74, 0.90], [-0.28, 0.63]),
    ];
    pieces
        .into_iter()
        .enumerate()
        .map(|(i, ([x0, x1], [y0, y1]))| {
            firm(slab(
                [x1 - x0, y1 - y0, THICK - 0.004 * (i % 2) as f32],
                [(x0 + x1) / 2.0, (y0 + y1) / 2.0, WALL_Z],
                Coat::Brick,
            ))
        })
        .collect()
}

/// Single bricks: teeth on the broken edge, the new courses, the stack and
/// the few not yet picked up.
fn bricks() -> Vec<Generator> {
    let old = Coat::Paint([0.44, 0.165, 0.088]);
    let pale = Coat::Paint([0.53, 0.235, 0.135]);
    let fresh = Coat::Paint([0.60, 0.255, 0.130]);
    let brick = |at: [f32; 3], turn: f32, coat: Coat| tipped(slab(BRICK, at, coat), quat_y(turn));
    let mut all = Vec::new();
    // Teeth: half a brick out of the edge, on every other course.
    for (x, y) in [
        (0.44, 1.225),
        (0.44, 1.381),
        (0.62, 0.905),
        (0.62, 1.061),
        (0.76, 0.673),
        (0.76, 0.785),
        (-0.90, 1.765),
        (-0.90, 1.920),
        (-1.08, 1.150),
        (-1.08, 1.460),
        (0.02, 1.840),
    ] {
        all.push(brick([x, y, WALL_Z + 0.055], 0.0, old));
        all.push(brick([x + 0.012, y, WALL_Z - 0.056], 0.0, pale));
    }
    // The new courses, two bricks deep, one brick shorter each.
    for row in 0..5 {
        let end = 1.40 - 0.110 * row as f32;
        let mut x = 0.94 + if row % 2 == 0 { 0.0 } else { 0.055 };
        let mut n = 0;
        while x + BRICK[0] / 2.0 < end {
            let y = 0.040 + COURSE * row as f32;
            for z in [-0.057, 0.057] {
                all.push(brick(
                    [x + 0.05, y, WALL_Z + z],
                    0.0,
                    if (n + row) % 3 == 0 { pale } else { fresh },
                ));
            }
            x += 0.226;
            n += 1;
        }
    }
    // The stack: courses laid crosswise.
    for row in 0..4 {
        for k in 0..4 {
            if row == 3 && k > 1 {
                continue;
            }
            let out = (k as f32 - 1.5) * 0.113;
            let y = 0.033 + 0.067 * row as f32;
            let (at, turn) = if row % 2 == 0 {
                ([-0.86 + out, y, -0.48], std::f32::consts::FRAC_PI_2)
            } else {
                ([-0.86, y, -0.48 + out], 0.0)
            };
            let n = row * 4 + k;
            all.push(brick(at, turn + 0.05 * jitter(n, 2), [old, pale][n % 2]));
        }
    }
    for (x, z, turn) in [
        (-0.38, -0.36, 0.7),
        (-0.18, -0.52, 2.0),
        (0.50, 0.42, 1.1),
        (-0.60, 0.48, 0.3),
    ] {
        all.push(brick([x, 0.030, z], turn, old));
    }
    all
}

/// The window's stone and its frame, and one curtain of the pair.
fn window() -> Vec<Generator> {
    let [x0, x1] = OPEN;
    let x = (x0 + x1) / 2.0;
    let paint = Coat::Paint([0.70, 0.66, 0.56]);
    let mut parts = vec![
        worn(
            [x1 - x0 + 0.17, 0.085, THICK + 0.11],
            0.012,
            [x, SILL - 0.030, WALL_Z - 0.030],
            Coat::PlainStone,
        ),
        worn(
            [x1 - x0 + 0.22, 0.130, THICK + 0.022],
            0.010,
            [x, LINTEL + 0.055, WALL_Z],
            Coat::PlainStone,
        ),
    ];
    let mut wood = Vec::new();
    let high = LINTEL - SILL;
    for side in [-1.0_f32, 1.0] {
        wood.push(slab(
            [0.050, high, 0.060],
            [
                x + side * ((x1 - x0) / 2.0 - 0.022),
                SILL + high / 2.0,
                WALL_Z,
            ],
            paint,
        ));
    }
    wood.push(slab(
        [x1 - x0, 0.045, 0.056],
        [x, SILL + 0.034, WALL_Z],
        paint,
    ));
    wood.push(slab(
        [x1 - x0, 0.045, 0.056],
        [x, LINTEL - 0.028, WALL_Z],
        paint,
    ));
    wood.push(slab(
        [0.030, high, 0.036],
        [x, SILL + high / 2.0, WALL_Z],
        paint,
    ));
    wood.push(slab(
        [x1 - x0, 0.028, 0.032],
        [x, SILL + high * 0.64, WALL_Z],
        paint,
    ));
    parts.extend(bind(wood));
    parts.push(hung(
        [0.30, high - 0.06, 0.010],
        &[0.010, -0.016, 0.014, -0.018, 0.012, -0.012, 0.010],
        [0.15, 0.4],
        [x0 + 0.185, LINTEL - 0.035, WALL_Z + 0.060],
        Coat::Washed(Dye::Linen),
    ));
    parts
}

/// The jar on the sill, with what grew in the rubble.
fn jar(at: [f32; 3]) -> Vec<Generator> {
    vec![
        thrown(
            &[
                (0.0, 0.0),
                (0.044, 0.0),
                (0.050, 0.020),
                (0.050, 0.085),
                (0.036, 0.110),
                (0.041, 0.126),
                (0.034, 0.126),
                (0.032, 0.100),
                (0.0, 0.095),
            ],
            12,
            at,
            Coat::Glaze([0.155, 0.290, 0.300]),
        ),
        Garden::new(17)
            .with(Plant::Tuft(0.27), plus(at, [0.0, 0.085, 0.0]), 0.0)
            .with(Plant::Tuft(0.23), plus(at, [0.008, 0.085, -0.006]), 120.0)
            .with(Plant::Tuft(0.25), plus(at, [-0.008, 0.085, 0.004]), 240.0)
            .grown(),
    ]
}

/// The mason's things: a pail of mortar with the trowel in it, and the line.
fn tools() -> Vec<Generator> {
    let pail = [0.62, 0.0, -0.36];
    let mut parts = vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.105, 0.0),
                (0.140, 0.225),
                (0.147, 0.232),
                (0.130, 0.232),
                (0.122, 0.170),
                (0.0, 0.170),
            ],
            16,
            pail,
            Coat::Tin,
        ),
        boss(
            [0.123, 0.030, 0.123],
            [5, 12],
            plus(pail, [0.0, 0.172, 0.0]),
            Coat::PlainStone,
        ),
    ];
    parts.extend(carried(
        vec![
            cushion(
                [0.052, 0.080, 0.010],
                [1.4, 0.6],
                [6, 8],
                [0.0, 0.0, 0.0],
                Coat::Tin,
            ),
            limb(
                &[
                    [0.0, 0.065, 0.0, 0.011],
                    [0.0, 0.105, 0.022, 0.011],
                    [0.0, 0.135, 0.022, 0.011],
                ],
                [5, 2],
                Coat::Iron,
            ),
            limb(
                &[
                    [0.0, 0.130, 0.022, 0.015],
                    [0.0, 0.185, 0.022, 0.019],
                    [0.0, 0.240, 0.022, 0.014],
                ],
                [7, 2],
                Coat::Plain(Wood::Oak),
            ),
        ],
        plus(pail, [0.030, 0.215, 0.010]),
        quat_mul(quat_y(0.5), quat_z(-0.30)),
        1.0,
    ));
    // The line for the next course, from a nail in the old wall to a stake.
    let y = 0.040 + COURSE * 4.0 + 0.055;
    let line_z = WALL_Z - THICK / 2.0 - 0.012;
    parts.push(firm(slab(
        [0.045, 0.98, 0.045],
        [1.48, 0.27, line_z],
        Coat::Plain(Wood::New),
    )));
    parts.push(strut(
        [0.70, y + 0.002, line_z],
        [1.48, y, line_z - 0.018],
        0.010,
        4,
        Coat::Paint([0.80, 0.74, 0.60]).into(),
    ));
    parts
}

fn build_tree() -> Generator {
    // The old floor by the wall, flags let into the ground: the root.
    let floor = firm(worn(
        [2.10, 0.30, 0.86],
        0.02,
        [-0.10, -0.125, 0.50],
        Coat::DarkStone,
    ));
    let mut parts = vec![floor];
    parts.extend(bind_walls(standing()));
    parts.extend(bind(bricks()));
    parts.extend(window());
    // What is left of the plaster, on the street side and in the room: two
    // coats of paint, the older one showing at the torn edge.
    let face = WALL_Z - THICK / 2.0;
    let mut skins = Vec::new();
    for (i, (x, y, wide, tall)) in [
        (-0.79, 0.35, 0.50, 0.66),
        (-0.735, 0.86, 0.36, 0.40),
        (-0.14, 0.27, 0.70, 0.52),
        (0.28, 0.30, 0.22, 0.58),
        (0.30, 0.78, 0.18, 0.40),
    ]
    .into_iter()
    .enumerate()
    {
        let grow = 0.006 * (i % 3) as f32;
        skins.push(slab(
            [wide + 0.05, tall + 0.05, 0.020 + grow],
            [x, y, face],
            Coat::Paint([0.66, 0.60, 0.48]),
        ));
        skins.push(slab(
            [wide, tall, 0.044 + grow],
            [x - 0.008, y - 0.012, face],
            Coat::Paint([0.400, 0.590, 0.490]),
        ));
        skins.push(slab(
            [wide * 0.9, tall * 1.05, 0.026 + grow],
            [x + 0.02, y + 0.05, WALL_Z + THICK / 2.0],
            Coat::Paint([0.66, 0.55, 0.385]),
        ));
    }
    parts.extend(bind(skins));
    parts.extend(jar([-0.02, SILL + 0.012, WALL_Z - 0.095]));
    parts.extend(tools());
    // A beam too good to burn, laid by.
    parts.push(firm(tipped(
        slab(
            [1.30, 0.120, 0.105],
            [0.32, 0.066, 0.72],
            Coat::Boards(Wood::Oak, 0.12),
        ),
        quat_y(0.10),
    )));
    // Rubble along the foot, and a young birch nobody has pulled out.
    for (i, (x, z, size)) in [
        (-1.20, -0.10, 0.120),
        (-1.34, 0.10, 0.085),
        (-1.08, -0.22, 0.070),
        (0.30, -0.12, 0.060),
        (-1.18, 0.38, 0.100),
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(tipped(
            cushion(
                [size, size * 0.62, size * 0.80],
                [0.7, 0.7],
                [6, 9],
                [x, size * 0.40, z],
                [Coat::Rock, Coat::Moss][usize::from(i == 4)],
            ),
            quat_mul(quat_y(i as f32 * 1.3), quat_x(0.12)),
        ));
    }
    parts.push(
        Garden::new(29)
            .with(Plant::Fern(0.42), [-1.18, 0.02, 0.22], 200.0)
            .with(Plant::Tuft(0.34), [-1.26, 0.0, -0.16], 40.0)
            .with(Plant::Tuft(0.26), [0.44, 0.0, -0.12], 150.0)
            .with(Plant::Hollyhock(0.95), [-1.36, 0.0, 0.02], 80.0)
            .grown(),
    );
    let root = parts.remove(0);
    // Under the wall itself.
    held(root, [1.70, 0.21], [-0.14, WALL_Z], parts)
}
