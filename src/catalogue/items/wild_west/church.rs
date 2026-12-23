//! Church - the boomtown's best foot forward, and the plains' and the old
//! suburbs' too. White lap siding on a stone foot, coloured lancets, a
//! slender tower whose bell hangs free behind sawn arches, and over it a
//! spire of fish-scale shingles.
//!
//! The tower stands before the gable with its door to the front (-Z). The
//! door is open, and one walks through the tower into the nave: the walls
//! are solid round real openings. It keeps to white, stone and one quiet
//! green, for it stands in three themes.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, carried, cut_round, drum, firm, footing, id_quat, limb, nest,
    plus, prim, quat_x, quat_y, quat_z, slab, thrown, tipped, turning, turns, wobbling,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::joinery::{Roof, balustrade, door, lantern, punched, rod, turned_post};
use super::signs::{arc, cutout};

pub struct Church;

impl CatalogueEntry for Church {
    fn slug(&self) -> &'static str {
        "church"
    }
    fn name(&self) -> &'static str {
        "Church"
    }
    fn description(&self) -> &'static str {
        "White church with coloured lancets, a bell in its open belfry and a spire of fish-scale shingles."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// A white clapboard chapel reads as a frontier town's, a farm
    /// country's and a suburb's church alike: it leads all three (#1796).
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[
            ThemeArchetype::WildWest,
            ThemeArchetype::RuralFarmland,
            ThemeArchetype::Suburban,
        ]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The church's one colour beside its white.
const PINE: [f32; 3] = [0.060, 0.130, 0.118];
const WHITE: [f32; 3] = [0.870, 0.855, 0.800];
const WALL: Coat = Coat::Siding(WHITE);
const TRIM: Coat = Coat::White;
const GREEN: Coat = Coat::Pine;
const RUBY: Coat = Coat::Pane([0.520, 0.045, 0.035]);
const SEA: Coat = Coat::Pane([0.030, 0.230, 0.300]);
const AMBER: Coat = Coat::Pane([0.900, 0.470, 0.100]);

/// The top of the stone foot, and the nave: its width, its length, the
/// height of its walls and the rise of its roof.
const FOOT: f32 = 0.44;
const NAVE: [f32; 2] = [5.4, 7.6];
const WALLS: f32 = 3.84;
const RISE: f32 = 3.0;
/// The middle of the nave on Z, and the tower's; half the tower's width.
const NAVE_Z: f32 = 0.55;
const TOWER_Z: f32 = -4.05;
const HALF: f32 = 1.18;
/// The heights of the tower's parts over the foot.
const SHAFT: f32 = 6.40;
const BELFRY: f32 = 2.05;
const SPIRE: f32 = 4.2;

/// What fills an opening's square head so that it ends in a point: a white
/// board, `wide` and `tall`, with the arch sawn out of it; its foot's middle
/// at `at`.
fn arch_head([wide, tall]: [f32; 2], at: [f32; 3], coat: Coat) -> Generator {
    let mut outline = vec![[-wide / 2.0, tall], [-wide / 2.0, 0.0]];
    for i in 1..8 {
        let t = i as f32 / 8.0;
        let up = tall * 0.92 * (FRAC_PI_2 * (t * 2.0).min(1.0)).sin();
        let down = tall * 0.92 * (FRAC_PI_2 * (2.0 - t * 2.0).min(1.0)).sin();
        outline.push([wide * (t - 0.5), if t <= 0.5 { up } else { down }]);
    }
    outline.extend([[wide / 2.0, 0.0], [wide / 2.0, tall]]);
    cutout(&outline, at, coat)
}

/// The panes of a round window, ruby and blue by turns: `count` slices from
/// `inner` to `outer`, the first after turn `from`, a leading's breadth
/// between two.
fn petals(at: [f32; 3], ring: [f32; 2], count: usize, from: f32) -> Vec<Generator> {
    let step = 2.0 * PI / count as f32;
    (0..count)
        .map(|i| {
            let turn = from + step * i as f32;
            let slice = arc(ring, [turn + 0.11, turn + step - 0.11], 5);
            cutout(&slice, at, [RUBY, SEA][i % 2])
        })
        .collect()
}

/// A lancet of coloured glass in an opening `wide`, its sill at the height
/// of `at` on a wall's face: glass set back, a pointed board, a frame.
fn lancet(at: [f32; 3], [wide, tall]: [f32; 2]) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let cross = tall * 0.42;
    let mut parts = vec![
        slab(
            [wide + 0.02, tall + 0.02, 0.03],
            on(0.0, tall / 2.0, 0.09),
            Coat::Stained,
        ),
        // A roundel where the bars cross.
        cutout(
            &arc([0.0, wide * 0.17], [0.0, 2.0 * PI], 14),
            on(0.0, cross, 0.032),
            AMBER,
        ),
        arch_head([wide, 0.48], on(0.0, tall - 0.48, 0.03), TRIM),
        slab([wide + 0.34, 0.08, 0.20], on(0.0, -0.028, -0.06), TRIM),
        slab([0.035, tall, 0.04], on(0.0, tall / 2.0, 0.056), GREEN),
        slab([wide, 0.035, 0.03], on(0.0, cross, 0.062), GREEN),
    ];
    for e in [-1.0, 1.0] {
        // Ruby and blue, crosswise.
        let tints = if e < 0.0 { [RUBY, SEA] } else { [SEA, RUBY] };
        for ([low, high], tint) in [[0.07, cross - 0.07], [cross + 0.07, tall - 0.08]]
            .into_iter()
            .zip(tints)
        {
            parts.push(slab(
                [wide * 0.36, high - low, 0.012],
                on(e * wide * 0.25, (low + high) / 2.0, 0.069),
                tint,
            ));
        }
        parts.push(slab(
            [0.112, tall + 0.04, 0.08],
            on(e * (wide / 2.0 + 0.044), tall / 2.0, -0.02),
            TRIM,
        ));
    }
    // A peaked hood over it.
    let hood = [
        [-wide / 2.0 - 0.18, 0.0],
        [0.0, 0.34],
        [wide / 2.0 + 0.18, 0.0],
        [wide / 2.0 + 0.18, -0.10],
        [0.0, 0.22],
        [-wide / 2.0 - 0.18, -0.10],
    ];
    parts.push(cutout(&hood, on(0.0, tall + 0.10, -0.045), GREEN));
    parts.push(slab(
        [wide + 0.22, 0.10, 0.06],
        on(0.0, tall + 0.038, -0.02),
        TRIM,
    ));
    parts
}

fn nave() -> Vec<Generator> {
    let [wide, long] = NAVE;
    let mut walls = Vec::new();
    let windows = [-2.55, -0.85, 0.85, 2.55];
    let holes = windows.map(|x| [x, 0.80, 0.96, 3.04]);
    for e in [-1.0, 1.0] {
        let turn = quat_y(e * FRAC_PI_2);
        let to = [-e * wide / 2.0, FOOT, NAVE_Z];
        walls.extend(carried(
            punched([long, WALLS, 0.18], &holes, WALL),
            to,
            turn,
            1.0,
        ));
        for x in windows {
            walls.extend(carried(lancet([x, 0.96, 0.0], [0.80, 2.08]), to, turn, 1.0));
        }
    }
    let front = NAVE_Z - long / 2.0;
    let back = NAVE_Z + long / 2.0;
    walls.extend(carried(
        punched([wide - 0.02, WALLS, 0.18], &[[0.0, 1.30, 0.0, 2.56]], WALL),
        [0.0, FOOT, front],
        id_quat(),
        1.0,
    ));
    walls.extend(carried(
        punched([wide - 0.02, WALLS, 0.18], &[], WALL),
        [0.0, FOOT, back],
        quat_y(PI),
        1.0,
    ));
    // Corner boards, a water table and a frieze.
    for e in [-1.0, 1.0] {
        for z in [front, back] {
            walls.push(slab(
                [0.22, WALLS, 0.22],
                [
                    e * (wide / 2.0 - 0.07),
                    FOOT + WALLS / 2.0,
                    z + if z < 0.0 { 0.07 } else { -0.07 },
                ],
                TRIM,
            ));
        }
        walls.push(slab(
            [0.10, 0.20, long + 0.10],
            [e * (wide / 2.0 + 0.02), FOOT + 0.10, NAVE_Z],
            GREEN,
        ));
        walls.push(slab(
            [0.08, 0.24, long + 0.06],
            [e * (wide / 2.0 + 0.01), FOOT + WALLS - 0.14, NAVE_Z],
            TRIM,
        ));
    }
    walls.push(slab(
        [wide + 0.10, 0.19, 0.10],
        [0.0, FOOT + 0.10, back + 0.02],
        GREEN,
    ));
    walls
}

/// What the nave holds: benches either side of a red carpet, an altar with
/// two candles, a gilt cross.
fn inside() -> Vec<Generator> {
    let floor = FOOT + 0.03;
    let mut parts = vec![
        slab(
            [1.0, 0.02, 6.9],
            [0.0, floor + 0.01, NAVE_Z],
            Coat::RedCloth,
        ),
        slab([1.5, 0.92, 0.66], [0.0, floor + 0.46, 3.55], TRIM),
        slab([1.62, 0.06, 0.78], [0.0, floor + 0.95, 3.55], Coat::Walnut),
        slab(
            [0.56, 0.02, 0.80],
            [0.0, floor + 0.985, 3.55],
            Coat::RedCloth,
        ),
        slab([0.12, 1.50, 0.08], [0.0, floor + 2.25, 4.10], Coat::Gilt),
        slab([0.80, 0.12, 0.09], [0.0, floor + 2.55, 4.10], Coat::Gilt),
    ];
    for row in 0..5 {
        let z = -1.95 + 1.0 * row as f32;
        for e in [-1.0, 1.0] {
            let x = e * 1.52;
            parts.push(slab([1.70, 0.06, 0.38], [x, floor + 0.44, z], Coat::Walnut));
            parts.push(slab(
                [1.70, 0.46, 0.05],
                [x, floor + 0.72, z + 0.20],
                Coat::Walnut,
            ));
            for f in [-1.0, 1.0] {
                parts.push(slab(
                    [0.05, 0.62, 0.44],
                    [x + f * 0.80, floor + 0.31, z + 0.02],
                    TRIM,
                ));
            }
        }
    }
    for e in [-1.0, 1.0] {
        let foot = [e * 0.55, floor + 0.98, 3.55];
        parts.push(rod(
            foot,
            plus(foot, [0.0, 0.20, 0.0]),
            [0.05, 0.02],
            Coat::Brass,
        ));
        parts.push(rod(
            plus(foot, [0.0, 0.18, 0.0]),
            plus(foot, [0.0, 0.40, 0.0]),
            [0.024; 2],
            Coat::Bone,
        ));
        // Candlelight on the wall behind the altar.
        parts.push(boss(
            [0.04, 0.07, 0.04],
            [6, 8],
            plus(foot, [0.0, 0.46, 0.0]),
            Coat::Candlelit,
        ));
    }
    parts.push(slab(
        [2.6, 2.5, 0.03],
        [0.0, floor + 1.9, 4.155],
        Coat::Candlelit,
    ));
    parts
}

/// The tower up to the belfry's floor: an open door, a round window, a clock
/// of boards on each side.
fn tower() -> Vec<Generator> {
    let wide = 2.0 * HALF;
    let mut parts = Vec::new();
    let front = TOWER_Z - HALF;
    let to = [0.0, FOOT, front];
    parts.extend(carried(
        punched([wide, SHAFT, 0.16], &[[0.0, 1.36, 0.0, 2.72]], WALL),
        to,
        id_quat(),
        1.0,
    ));
    for e in [-1.0, 1.0] {
        let turn = quat_y(e * FRAC_PI_2);
        let to = [-e * HALF, FOOT, TOWER_Z];
        let hole = [[0.0, 0.62, 3.52, 5.28]];
        parts.extend(carried(
            punched([wide - 0.03, SHAFT, 0.16], &hole, WALL),
            to,
            turn,
            1.0,
        ));
        parts.extend(carried(
            lancet([0.0, 3.52, 0.0], [0.62, 1.76]),
            to,
            turn,
            1.0,
        ));
    }
    // Over the nave's roof the tower has a back; below it one walks through.
    let back = FOOT + 2.72;
    parts.push(firm(slab(
        [wide - 0.03, SHAFT - 2.72, 0.16],
        [0.0, back + (SHAFT - 2.72) / 2.0, TOWER_Z + HALF - 0.08],
        WALL,
    )));
    for x in [-HALF, HALF] {
        for z in [-HALF, HALF] {
            parts.push(slab(
                [0.24, SHAFT, 0.24],
                [x * 0.95, FOOT + SHAFT / 2.0, TOWER_Z + z * 0.95],
                TRIM,
            ));
        }
    }
    // Two belts, a cornice, and its small blocks.
    for (y, tall, out) in [
        (3.10, 0.16, 0.14),
        (SHAFT - 0.16, 0.32, 0.14),
        (SHAFT + 0.04, 0.10, 0.36),
    ] {
        parts.push(firm(slab(
            [wide + out, tall, wide + out],
            [0.0, FOOT + y, TOWER_Z],
            if y > 3.2 && tall > 0.2 { GREEN } else { TRIM },
        )));
    }
    for i in 0..4 {
        let turn = quat_y(FRAC_PI_2 * i as f32);
        let blocks = (0..7)
            .map(|k| {
                let x = (k as f32 - 3.0) * 0.36;
                slab(
                    [0.10, 0.16, 0.12],
                    [x, FOOT + SHAFT - 0.09, -HALF - 0.11],
                    TRIM,
                )
            })
            .collect();
        parts.extend(carried(blocks, [0.0, 0.0, TOWER_Z], turn, 1.0));
    }
    // The door's frame, its hood, and the round window over it.
    let on = |x: f32, y: f32, z: f32| [x, FOOT + y, front + z];
    for e in [-1.0, 1.0] {
        parts.push(slab([0.20, 2.80, 0.14], on(e * 0.76, 1.40, -0.03), TRIM));
        parts.push(cutout(
            &[[0.0, 0.0], [0.0, -0.5], [0.16, -0.32], [0.34, 0.0]].map(|[x, y]| [-e * x, y]),
            on(e * 0.86, 2.80, -0.12),
            GREEN,
        ));
        // The leaves stand open against the tower's sides.
        parts.extend(carried(
            door([0.0; 3], [0.66, 2.58], [GREEN, TRIM]),
            on(e * 0.72, 0.03, 0.46),
            quat_y(e * 1.42),
            1.0,
        ));
    }
    parts.push(slab([1.90, 0.12, 0.30], on(0.0, 2.84, -0.10), TRIM));
    // The beam the porch's lantern hangs from.
    parts.push(slab([2.12, 0.14, 0.12], on(0.0, 2.76, 0.42), Coat::Walnut));
    let hood = [[-1.02, 0.0], [0.0, 0.62], [1.02, 0.0]];
    parts.push(cutout(&hood, on(0.0, 2.90, -0.16), TRIM));
    let hood = [[-0.72, 0.08], [0.0, 0.50], [0.72, 0.08]];
    parts.push(cutout(&hood, on(0.0, 2.90, -0.18), GREEN));
    let rose = on(0.0, 4.48, 0.0);
    parts.push(tipped(
        drum(0.56, 0.05, 24, rose, Coat::Stained),
        quat_x(FRAC_PI_2),
    ));
    parts.push(cutout(
        &arc([0.54, 0.70], [0.0, 2.0 * PI], 24),
        plus(rose, [0.0, 0.0, -0.06]),
        TRIM,
    ));
    parts.push(cutout(
        &arc([0.0, 0.13], [0.0, 2.0 * PI], 12),
        plus(rose, [0.0, 0.0, -0.06]),
        GREEN,
    ));
    parts.extend(petals(plus(rose, [0.0, 0.0, -0.030]), [0.17, 0.51], 8, 0.0));
    for i in 0..8 {
        let turn = FRAC_PI_4 * i as f32;
        let out = |r: f32| plus(rose, [r * turn.cos(), r * turn.sin(), -0.04]);
        parts.push(rod(out(0.10), out(0.56), [0.022; 2], TRIM));
    }
    parts
}

/// The belfry: four posts, sawn arches between them, a balustrade, and the
/// bell on its yoke, which stirs.
fn belfry() -> Vec<Generator> {
    let foot = FOOT + SHAFT + 0.09;
    let half = HALF - 0.12;
    let mut parts = Vec::new();
    let post = turned_post(BELFRY, 0.17, [TRIM, GREEN]);
    for x in [-half, half] {
        for z in [-half, half] {
            parts.extend(carried(
                post.clone(),
                [x, foot, TOWER_Z + z],
                id_quat(),
                1.0,
            ));
        }
    }
    let mut side = balustrade(
        [0.0, 0.0, -half],
        0,
        [-half + 0.09, half - 0.09],
        0.62,
        [TRIM, GREEN],
    );
    side.push(arch_head(
        [2.0 * half - 0.16, 0.80],
        [0.0, BELFRY - 0.80, -half],
        TRIM,
    ));
    for i in 0..4 {
        let to = [0.0, foot, TOWER_Z];
        parts.extend(carried(side.clone(), to, quat_y(FRAC_PI_2 * i as f32), 1.0));
    }
    parts.push(slab(
        [2.13, 0.10, 0.12],
        [0.0, foot + BELFRY - 0.06, TOWER_Z],
        Coat::Walnut,
    ));
    parts
}

fn bell() -> Generator {
    let at = [0.0, FOOT + SHAFT + BELFRY - 0.06, TOWER_Z];
    let bronze = Coat::Brass;
    let outline = [
        (0.0, 0.0),
        (0.10, 0.0),
        (0.19, -0.06),
        (0.235, -0.22),
        (0.29, -0.46),
        (0.40, -0.62),
        (0.41, -0.67),
        (0.34, -0.65),
        (0.0, -0.40),
    ]
    .map(|(r, y): (f32, f32)| (r, y + 0.67));
    let yoke = tipped(
        rod([-0.42, 0.0, 0.0], [0.42, 0.0, 0.0], [0.045; 2], Coat::Iron),
        id_quat(),
    );
    let mut yoke = yoke;
    yoke.transform.translation = crate::pds::Fp3(at);
    turning(
        yoke,
        [1.0, 0.0, 0.0],
        wobbling(9.0, 3.6),
        vec![
            thrown(&outline, 24, plus(at, [0.0, -0.74, 0.0]), bronze),
            rod(
                plus(at, [0.0, -0.10, 0.0]),
                plus(at, [0.0, 0.02, 0.0]),
                [0.05; 2],
                Coat::Iron,
            ),
            limb(
                &[
                    [at[0], at[1] - 0.35, at[2], 0.018],
                    [at[0], at[1] - 0.74, at[2], 0.022],
                    [at[0], at[1] - 0.82, at[2], 0.050],
                ],
                [8, 3],
                Coat::Iron,
            ),
        ],
    )
}

/// The spire: eight sides that flare at the eaves, a gilt ball and a cross.
/// It is one part, so that it falls as one.
fn spire() -> Generator {
    let foot = FOOT + SHAFT + 0.09 + BELFRY;
    let z = TOWER_Z;
    let on = |y: f32| [0.0, foot + y, z];
    let mut plate = firm(slab(
        [2.0 * HALF + 0.22, 0.16, 2.0 * HALF + 0.22],
        on(0.08),
        TRIM,
    ));
    let skin = firm(tipped(
        cut_round(
            &[
                (0.0, 0.0),
                (1.62, 0.0),
                (1.62, 0.05),
                (1.18, 0.42),
                (0.92, 0.95),
                (0.045, SPIRE),
                (0.0, SPIRE),
            ],
            8,
            on(0.16),
            Coat::Scales(PINE),
        ),
        quat_y(FRAC_PI_4 / 2.0),
    ));
    let top = 0.16 + SPIRE;
    let mut small = vec![
        rod(on(top - 0.10), on(top + 1.05), [0.034, 0.026], Coat::Gilt),
        slab([0.52, 0.075, 0.06], on(top + 0.72), Coat::Gilt),
    ];
    // Four small gables look out from its foot.
    for i in 0..4 {
        let peak = [[-0.34, 0.0], [0.0, 0.72], [0.34, 0.0]];
        let inner = [[-0.20, 0.06], [0.0, 0.50], [0.20, 0.06]];
        small.extend(carried(
            vec![
                cutout(&peak, [0.0, 0.30, -1.36], TRIM),
                cutout(&inner, [0.0, 0.30, -1.375], GREEN),
                prim(
                    crate::catalogue::items::util::cuboid_tapered_xz(
                        [0.66, 0.70, 0.62],
                        [0.98, 0.0],
                        Coat::Pine.into(),
                    ),
                    [0.0, 0.64, -1.04],
                    id_quat(),
                ),
            ],
            on(0.0),
            quat_y(FRAC_PI_2 * i as f32),
            1.0,
        ));
    }
    let mut parts = vec![skin, boss([0.13; 3], [10, 16], on(top + 0.06), Coat::Gilt)];
    parts.extend(bind(small));
    plate = nest(plate, parts);
    plate
}

fn build_tree() -> Generator {
    let [wide, long] = NAVE;
    let mut root = firm(slab(
        [wide + 0.34, FOOT, long + 0.34],
        [0.0, FOOT / 2.0, NAVE_Z],
        Coat::FieldStone,
    ));
    let porch = 2.0 * HALF + 0.46;
    let mut parts = vec![
        // The tower stands in it, not on it, and no two feet are level.
        firm(slab(
            [porch, FOOT + 0.014, 2.9],
            [0.0, FOOT / 2.0 - 0.003, TOWER_Z + 0.10],
            Coat::FieldStone,
        )),
        // The steps to the door.
        firm(slab(
            [1.9, 0.285, 0.44],
            [0.0, 0.1475, TOWER_Z - 1.56],
            Coat::PaleRock,
        )),
        firm(slab(
            [2.2, 0.155, 0.80],
            [0.0, 0.0725, TOWER_Z - 1.72],
            Coat::PaleRock,
        )),
        firm(slab(
            [wide - 0.34, 0.05, long - 0.34],
            [0.0, FOOT + 0.005, NAVE_Z],
            Coat::Boards(0.16),
        )),
        firm(slab(
            [1.9, 0.05, 2.2],
            [0.0, FOOT + 0.003, TOWER_Z + 0.08],
            Coat::Boards(0.16),
        )),
    ];
    parts.extend(nave());
    parts.extend(inside());
    parts.extend(tower());
    parts.extend(belfry());
    let roof = Roof {
        over: [long, wide],
        rise: RISE,
        out: [0.32, 0.34],
        along_x: false,
        tiles: Coat::Shakes,
        trim: TRIM,
    };
    let eaves = [0.0, FOOT + WALLS, NAVE_Z];
    parts.extend(roof.gables(eaves, 0.18, WALL));
    // The back: three lancets behind the altar, a rose in the gable, and
    // sawn work in both peaks.
    let back = NAVE_Z + long / 2.0;
    let rose = [0.0, 0.95, 0.0];
    let mut rear = vec![
        tipped(drum(0.72, 0.05, 24, rose, Coat::Stained), quat_x(FRAC_PI_2)),
        cutout(
            &arc([0.70, 0.88], [0.0, 2.0 * PI], 24),
            plus(rose, [0.0, 0.0, -0.05]),
            GREEN,
        ),
        cutout(
            &arc([0.22, 0.29], [0.0, 2.0 * PI], 16),
            plus(rose, [0.0, 0.0, -0.048]),
            TRIM,
        ),
    ];
    let glass = plus(rose, [0.0, 0.0, -0.028]);
    rear.extend(petals(glass, [0.32, 0.67], 6, FRAC_PI_2));
    rear.push(cutout(&arc([0.0, 0.20], [0.0, 2.0 * PI], 16), glass, AMBER));
    for (_, turn) in turns(6) {
        let bar = slab([0.05, 0.46, 0.03], [0.0, 0.49, -0.045], TRIM);
        rear.extend(carried(vec![bar], rose, quat_z(turn), 1.0));
    }
    for (x, sill, tall) in [(-1.18, 1.0, 1.70), (0.0, 1.0, 2.05), (1.18, 1.0, 1.70)] {
        rear.extend(carried(
            lancet([0.0; 3], [0.72, tall]),
            [x, sill - WALLS, -0.12],
            id_quat(),
            1.0,
        ));
    }
    let peak = |out: f32| {
        [
            [0.0, 0.42],
            [0.95, -0.66],
            [0.72, -0.62],
            [0.52, -0.38],
            [0.30, -0.40],
            [0.16, -0.18],
            [0.0, -0.30],
            [-0.16, -0.18],
            [-0.30, -0.40],
            [-0.52, -0.38],
            [-0.72, -0.62],
            [-0.95, -0.66],
        ]
        .map(|[x, y]| [x, y + out])
    };
    rear.push(cutout(&peak(RISE - 0.42), [0.0, 0.0, -0.27], GREEN));
    parts.extend(carried(rear, [0.0, FOOT + WALLS, back], quat_y(PI), 1.0));

    let mut whole = bind_walls(parts);
    whole.push(roof.of(eaves));
    whole.push(spire());
    whole.push(bell());
    whole.extend(lantern(
        [0.0, FOOT + 2.70, TOWER_Z - HALF + 0.42],
        0.10,
        Some(2.3),
    ));
    attach(&mut root, footing(5.5, 7.6, [0.0, NAVE_Z], 7.0));
    attach(&mut root, footing(2.6, 2.8, [0.0, TOWER_Z + 0.1], 7.0));
    nest(root, whole)
}
