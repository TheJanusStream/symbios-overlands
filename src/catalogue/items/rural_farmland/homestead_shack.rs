//! Homestead shack - the Rural/Farmland *poor* landmark (#972). Whoever lives
//! here has mended the walls as they mend their quilts: each hole got a board
//! from another barn, in that barn's paint. The stovepipe is crooked and it
//! draws. There is a rocker on the porch, a line of quilts for sale, beans up
//! the wall and pumpkins to the door: poor, and nothing about it is sad.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    attach, bind, bind_walls, carried, cushion, cut_round, drum, firm, footing, jitter, limb, nest,
    quarter_turn, quat_x, quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::{cat, hen};
use super::carpentry::{Bracing, Roof, Window, lantern, leaf, punched, rod, stood};
use super::coats::{Coat, GREY, INDIGO, MILK, RED};
use super::fx;
use super::quilts::{Block, Figure, Hex};
use super::yard::{basket, churn, heaped, hewn_post, hung_quilt, line, pie};

pub struct HomesteadShack;

impl CatalogueEntry for HomesteadShack {
    fn slug(&self) -> &'static str {
        "homestead_shack"
    }
    fn name(&self) -> &'static str {
        "Homestead Shack"
    }
    fn description(&self) -> &'static str {
        "Shack patched like a quilt with boards from every barn round about, quilts on the line, smoke from the pipe."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_POOR
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::ValleyFloor
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The cabin: half its width, its front and its back, the floor, the walls.
const W: f32 = 2.75;
const Z0: f32 = -1.25;
const Z1: f32 = 3.05;
const FLOOR: f32 = 0.44;
const WALL: f32 = 2.45;
/// The porch's front edge.
const PORCH: f32 = -3.05;
/// The paints of other people's barns, after thirty summers.
const OLD_RED: [f32; 3] = [0.330, 0.085, 0.055];
const OLD_BLUE: [f32; 3] = [0.115, 0.165, 0.245];
const OLD_MILK: [f32; 3] = [0.620, 0.550, 0.420];
const OLD_GOLD: [f32; 3] = [0.520, 0.330, 0.105];

/// A patch: its middle on the wall, its size, its paint, and whether its
/// boards stand.
type Patch = ([f32; 2], [f32; 2], [f32; 3], bool);

/// Patches on a wall that faces the front.
fn patches(on: &[Patch]) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, &([x, y], [w, h], paint, stand)) in on.iter().enumerate() {
        let coat = if stand {
            Coat::Upright(paint)
        } else {
            Coat::Lap(paint)
        };
        let proud = 0.028 + 0.005 * (i % 4) as f32;
        parts.push(firm(tipped(
            slab([w, h, 0.05], [x, y, 0.025 - proud], coat),
            quat_z(0.022 * jitter(i, 11)),
        )));
        // Nails where you would put them.
        for (e, f) in [(-1.0, 1.0), (1.0, -1.0)] {
            parts.push(slab(
                [0.035, 0.035, 0.02],
                [
                    x + e * (w / 2.0 - 0.08),
                    y + f * (h / 2.0 - 0.08),
                    -proud - 0.005,
                ],
                Coat::Rust,
            ));
        }
    }
    parts
}

/// The four walls, the front one with its door and window, all patched.
fn cabin() -> Vec<Generator> {
    let mut parts = Vec::new();
    let wide = 2.0 * W;
    let deep = Z1 - Z0;
    let mid = (Z0 + Z1) / 2.0;
    let boards = Coat::OnEnd(GREY, 0.19);
    let front = [[-1.35, 1.10, 0.85, 1.85], [0.95, 0.98, 0.0, 1.98]];
    parts.extend(stood(
        punched([wide, WALL, 0.14], &front, boards),
        [0.0, FLOOR, Z0],
        0.0,
    ));
    parts.extend(stood(
        punched([wide, WALL, 0.14], &[[0.4, 0.90, 0.95, 1.80]], boards),
        [0.0, FLOOR, Z1],
        180.0,
    ));
    let side = [[-0.75, 0.90, 0.95, 1.80]];
    parts.extend(stood(
        punched([deep - 0.28, WALL - 0.01, 0.14], &side, boards),
        [-W, FLOOR, mid],
        90.0,
    ));
    parts.extend(stood(
        punched([deep - 0.28, WALL - 0.01, 0.14], &[], boards),
        [W, FLOOR, mid],
        -90.0,
    ));
    // Corner boards.
    for e in [-1.0f32, 1.0] {
        for z in [Z0, Z1] {
            parts.push(slab(
                [0.17, WALL + 0.02, 0.17],
                [
                    e * (W - 0.05),
                    FLOOR + WALL / 2.0,
                    z + if z == Z0 { 0.05 } else { -0.05 },
                ],
                Coat::Grey,
            ));
        }
    }
    let f = FLOOR;
    parts.extend(stood(
        patches(&[
            ([-2.36, f + 0.42], [0.62, 0.78], OLD_RED, true),
            ([-1.32, f + 0.36], [1.20, 0.60], OLD_BLUE, false),
            ([-0.25, f + 1.60], [0.80, 0.98], OLD_MILK, true),
            ([-0.22, f + 0.50], [0.68, 0.70], OLD_GOLD, false),
            ([2.12, f + 1.72], [0.92, 0.86], OLD_RED, false),
            ([2.18, f + 0.52], [0.86, 0.92], OLD_MILK, true),
            ([-2.40, f + 1.90], [0.56, 0.72], OLD_MILK, false),
        ]),
        [0.0, 0.0, Z0],
        0.0,
    ));
    // Seen from outside, the front is on the left of this one.
    parts.extend(stood(
        patches(&[
            ([-1.72, f + 0.62], [0.72, 1.10], OLD_BLUE, true),
            ([-0.70, f + 0.44], [1.10, 0.72], OLD_MILK, false),
            ([0.42, f + 1.50], [0.96, 1.20], OLD_RED, true),
            ([1.46, f + 0.70], [0.92, 0.92], OLD_GOLD, true),
            ([1.52, f + 1.82], [0.86, 0.80], OLD_BLUE, false),
            ([0.36, f + 0.40], [0.80, 0.58], [0.300, 0.255, 0.205], false),
            ([-1.75, f + 1.92], [0.66, 0.66], OLD_MILK, false),
        ]),
        [-W, 0.0, mid],
        90.0,
    ));
    parts.extend(stood(
        patches(&[
            ([-1.85, f + 1.40], [1.05, 1.10], OLD_MILK, true),
            ([-0.75, f + 0.60], [0.92, 0.92], OLD_RED, false),
            ([1.75, f + 0.75], [1.20, 1.15], OLD_BLUE, true),
            ([1.70, f + 1.95], [0.95, 0.70], OLD_GOLD, false),
        ]),
        [0.0, 0.0, Z1],
        180.0,
    ));
    let mut parts = bind_walls(parts);
    let mut small = Vec::new();
    let window = Window {
        size: [1.10, 1.00],
        panes: [2, 2],
        trim: Coat::Milk,
        shutters: Some(Coat::Red),
        curtains: Some(Coat::GoldCloth),
    };
    small.extend(window.of([-1.35, FLOOR + 1.35, Z0 - 0.035], 0.10));
    let window = Window {
        size: [0.90, 0.85],
        shutters: Some(Coat::Indigo),
        curtains: Some(Coat::RedCloth),
        ..window
    };
    small.extend(stood(
        window.of([0.0; 3], 0.10),
        [-W - 0.035, FLOOR + 1.375, mid - 0.75],
        90.0,
    ));
    small.extend(stood(
        Window {
            shutters: None,
            ..window
        }
        .of([0.0; 3], 0.10),
        [-0.4, FLOOR + 1.375, Z1 + 0.035],
        180.0,
    ));
    small.extend(leaf(
        [0.90, 1.90],
        [0.95, FLOOR + 0.02, Z0 + 0.03],
        Bracing::Zed,
        Coat::Indigo,
        Coat::Gold,
    ));
    small.push(Figure::Heart.cut([0.20, 0.20], [0.95, FLOOR + 1.45, Z0 - 0.03], Coat::Milk));
    for e in [-1.0f32, 1.0] {
        small.push(slab(
            [0.11, 2.06, 0.20],
            [0.95 + e * 0.53, FLOOR + 1.02, Z0 + 0.0],
            Coat::Milk,
        ));
    }
    small.push(slab(
        [1.30, 0.13, 0.22],
        [0.95, FLOOR + 2.06, Z0],
        Coat::Milk,
    ));
    parts.extend(bind(small));
    parts
}

/// The cabin's roof, patched too, and the pipe through it.
fn roof() -> Vec<Generator> {
    let top = FLOOR + WALL;
    let line = [[0.0, 2.30], [W, 0.02], [W + 0.45, -0.34]];
    let main = Roof {
        line: &line,
        long: Z1 - Z0,
        out: 0.42,
        tiles: Coat::Shakes(super::coats::CEDAR),
        trim: Coat::Grey,
    };
    let mid = (Z0 + Z1) / 2.0;
    let mut parts = Vec::new();
    let [front, back] = main.gables([0.0, top, mid], W - 0.01, 0.12, Coat::Upright(OLD_RED));
    parts.extend(front);
    parts.extend(back);
    parts.push(main.of([0.0, top, mid]));
    // Mends on the slope the road sees: tin, a door, a feed crate's lid.
    let slope = (2.28f32 / W).atan();
    let mut mends = Vec::new();
    for (i, (e, out, z, w, l, coat)) in [
        (-1.0f32, 1.55, -0.55, 1.05, 0.95, Coat::Tin),
        (-1.0, 0.95, 1.30, 0.90, 1.10, Coat::Lap(OLD_BLUE)),
        (-1.0, 2.15, 1.95, 0.80, 0.85, Coat::Lap(OLD_MILK)),
        (1.0, 1.30, 0.30, 1.10, 1.20, Coat::Tin),
        (1.0, 2.05, 2.10, 0.85, 0.80, Coat::Lap(OLD_RED)),
    ]
    .into_iter()
    .enumerate()
    {
        let y = top + 2.30 - out * 2.28 / W;
        let lift = 0.125 + 0.006 * i as f32;
        let at = [e * (out + lift * slope.sin()), y + lift * slope.cos(), z];
        mends.push(firm(tipped(
            // Its ribs and boards run down this slope, which falls along X.
            slab([w, 0.045, l], at, quarter_turn(coat.into())),
            quat_z(-e * slope),
        )));
    }
    parts.extend(bind_walls(mends));
    // The star on the gable, that has seen some weather; the loft's window.
    parts.extend(bind(Hex::Compass.sign(
        0.52,
        [0.0, top + 1.28, Z0 - 0.03],
        [Coat::Linen, Coat::BlueCloth],
        [Coat::GoldCloth, Coat::Linen, Coat::RedCloth],
    )));
    let loft = Window {
        size: [0.70, 0.62],
        panes: [2, 2],
        trim: Coat::Milk,
        shutters: None,
        curtains: Some(Coat::RedCloth),
    };
    parts.extend(bind(stood(
        loft.of([0.0; 3], -0.005),
        [0.0, top + 0.98, Z1 + 0.03],
        180.0,
    )));
    parts
}

/// Where the pipe ends.
const PIPE: [f32; 3] = [-1.36, 5.95, 1.10];

/// The stovepipe: a knee here, a sleeve there, its hat askew.
fn pipe() -> Vec<Generator> {
    let c = Coat::Rust;
    let z = PIPE[2];
    let mut parts = vec![
        firm(rod([-1.55, 3.9, z], [-1.52, 4.62, z], [0.130; 2], c)),
        firm(rod(
            [-1.53, 4.58, z],
            [-1.28, 5.02, z + 0.03],
            [0.125; 2],
            c,
        )),
        firm(rod(
            [-1.29, 4.97, z + 0.03],
            [-1.36, 5.62, z],
            [0.128; 2],
            c,
        )),
    ];
    let mut small = vec![
        rod([-1.522, 4.52, z], [-1.519, 4.64, z], [0.150; 2], Coat::Zinc),
        rod(
            [-1.285, 4.94, z + 0.03],
            [-1.298, 5.06, z + 0.03],
            [0.150; 2],
            Coat::Zinc,
        ),
        rod([-1.355, 5.60, z], [-1.365, 5.66, z], [0.150; 2], Coat::Zinc),
        // The hat on its three legs.
        rod([-1.375, 5.80, z], [-1.34, 5.97, z], [0.27, 0.03], c),
        // Wires that keep it up.
        rod(
            [-1.35, 5.45, z],
            [-0.35, 5.02, z - 0.7],
            [0.010; 2],
            Coat::Iron,
        ),
        rod(
            [-1.35, 5.45, z],
            [-2.40, 3.42, z - 0.4],
            [0.010; 2],
            Coat::Iron,
        ),
        slab([0.62, 0.05, 0.62], [-1.55, 4.10, z], Coat::Zinc),
    ];
    for i in 0..3 {
        let turn = 2.1 * i as f32;
        let [x, zz] = [0.12 * turn.cos(), 0.12 * turn.sin()];
        small.push(rod(
            [-1.36 + x, 5.58, z + zz],
            [-1.36 + x, 5.84, z + zz],
            [0.012; 2],
            Coat::Iron,
        ));
    }
    parts.extend(bind(small));
    parts
}

/// The porch: a deck, crooked posts, a roof of odd sheets.
fn porch() -> Vec<Generator> {
    let deep = Z0 - PORCH;
    let mid = (Z0 + PORCH) / 2.0;
    let mut parts = vec![
        firm(slab(
            [2.0 * W + 0.30, 0.12, deep + 0.10],
            [0.0, FLOOR - 0.06, mid],
            Coat::Boards(GREY, 0.18),
        )),
        firm(slab(
            [1.35, 0.17, 0.42],
            [0.95, 0.085, PORCH - 0.42],
            Coat::PaleStone,
        )),
        firm(slab(
            [1.25, 0.31, 0.40],
            [0.95, 0.150, PORCH - 0.10],
            Coat::PaleStone,
        )),
    ];
    let mut small = Vec::new();
    let head = 2.62;
    let xs = [-W - 0.02, -0.10, 1.95, W + 0.05];
    for (i, x) in xs.into_iter().enumerate() {
        let on = |t: f32, r: f32| {
            let bend = 0.06 * (t * 4.0 + 1.7 * i as f32).sin();
            [
                x + bend * (1.0 - t),
                FLOOR - 0.04 + (head - FLOOR + 0.04) * t,
                PORCH + 0.14,
                r,
            ]
        };
        parts.push(firm(limb(
            &[
                on(0.0, 0.085),
                on(0.35, 0.075),
                on(0.7, 0.070),
                on(1.0, 0.075),
            ],
            [8, 2],
            Coat::Grey,
        )));
        // A stone under each.
        parts.push(cushion(
            [0.22, 0.20, 0.20],
            [0.6; 2],
            [6, 10],
            [x, 0.10, PORCH + 0.16],
            Coat::Stone,
        ));
    }
    small.push(rod(
        [-W - 0.30, head + 0.04, PORCH + 0.14],
        [0.10, head + 0.01, PORCH + 0.13],
        [0.070, 0.060],
        Coat::Grey,
    ));
    small.push(rod(
        [-0.10, head + 0.02, PORCH + 0.16],
        [W + 0.30, head + 0.05, PORCH + 0.14],
        [0.062, 0.072],
        Coat::Grey,
    ));
    // Rails between the posts but for the steps.
    for [a, b] in [[xs[0], xs[1]], [xs[2], xs[3]]] {
        for y in [0.42, 0.78] {
            small.push(rod(
                [a, FLOOR + y, PORCH + 0.13],
                [b, FLOOR + y + 0.02, PORCH + 0.13],
                [0.034, 0.030],
                Coat::Grey,
            ));
        }
    }
    parts.extend(bind(small));
    let run = Z0 - PORCH + 0.45;
    let lean = -(0.62f32 / run).atan();
    let mut sheets = Vec::new();
    let mut x = -W - 0.42;
    for (i, (wide, coat)) in [
        (1.10, Coat::Tin),
        (0.95, Coat::Upright(OLD_MILK)),
        (1.22, Coat::Tin),
        (0.86, Coat::Upright(OLD_BLUE)),
        (1.12, Coat::OnEnd(GREY, 0.17)),
        (1.12, Coat::Tin),
    ]
    .into_iter()
    .enumerate()
    {
        sheets.push(firm(tipped(
            slab(
                [wide + 0.05, 0.05, run + 0.14],
                [
                    x + wide / 2.0,
                    2.92 + 0.010 * (i % 2) as f32,
                    mid - 0.20 + 0.05 * jitter(i, 4),
                ],
                coat,
            ),
            quat_x(lean + 0.012 * jitter(i, 5)),
        )));
        x += wide;
    }
    parts.extend(bind_walls(sheets));
    parts
}

/// A rocking chair on the origin, its seat to the front, a quilt over it.
fn rocker() -> Vec<Generator> {
    let c = Coat::Oak;
    let mut parts = Vec::new();
    for e in [-1.0f32, 1.0] {
        let x = e * 0.24;
        parts.push(limb(
            &[
                [x, 0.10, -0.42, 0.020],
                [x, 0.03, -0.16, 0.022],
                [x, 0.03, 0.14, 0.022],
                [x, 0.14, 0.46, 0.018],
            ],
            [6, 2],
            c,
        ));
        parts.push(rod([x, 0.04, -0.20], [x, 0.62, -0.22], [0.020; 2], c));
        parts.push(rod(
            [x, 0.04, 0.18],
            [x * 0.96, 1.16, 0.32],
            [0.022, 0.018],
            c,
        ));
        parts.push(rod([x, 0.62, -0.26], [x, 0.66, 0.24], [0.024; 2], c));
    }
    for i in 0..4 {
        let y = 0.62 + 0.15 * i as f32;
        parts.push(slab(
            [0.46, 0.07, 0.025],
            [0.0, y, 0.235 + 0.128 * (y - 0.40)],
            c,
        ));
    }
    parts.push(slab([0.50, 0.05, 0.46], [0.0, 0.40, 0.0], c));
    // The quilt, over its back.
    parts.push(tipped(
        slab([0.42, 0.62, 0.03], [0.0, 0.86, 0.262], Coat::RedCloth),
        quat_x(0.125),
    ));
    parts.push(slab([0.44, 0.05, 0.13], [0.0, 1.18, 0.33], Coat::RedCloth));
    parts.extend(carried(
        Block::EightStar.sewn(0.18, [Coat::Milk, Coat::Gold, Coat::Milk]),
        [0.0, 0.90, 0.245],
        quat_x(0.125),
        1.0,
    ));
    let mut whole = bind(parts);
    whole.push(cushion(
        [0.20, 0.05, 0.19],
        [0.8; 2],
        [6, 14],
        [0.0, 0.43, -0.01],
        Coat::BlueCloth,
    ));
    whole
}

fn build_tree() -> Generator {
    let mid = (Z0 + Z1) / 2.0;
    let root = firm(slab(
        [2.0 * W - 0.10, FLOOR + 0.12, Z1 - Z0 - 0.10],
        [0.0, (FLOOR - 0.12) / 2.0, mid],
        Coat::Fieldstone,
    ));
    let mut parts = vec![footing(
        2.0 * W,
        Z1 - PORCH - 0.30,
        [0.0, (Z1 + PORCH) / 2.0 + 0.15],
        9.0,
    )];
    parts.extend(cabin());
    parts.extend(roof());
    parts.extend(pipe());
    parts.extend(porch());
    let deck = FLOOR;
    parts.extend(stood(rocker(), [-1.95, deck, -2.20], 12.0));
    parts.extend(stood(cat(Coat::Ginger), [-0.75, deck, -2.55], -20.0));
    parts.extend(stood(
        churn(Coat::Red, Coat::Milk),
        [2.40, deck, -1.62],
        0.0,
    ));
    parts.extend(carried(
        basket(0.19, 0.18, true),
        [2.36, deck, -2.32],
        quat_y(0.4),
        1.0,
    ));
    parts.extend(pie([-1.10, FLOOR + 0.82, Z0 - 0.15]));
    parts.extend(lantern([0.02, 2.82, PORCH + 0.40], 0.30, Some(2.2)));
    // The shed's worth of firewood under the eaves on the far side.
    let mut wood = Vec::new();
    for row in 0..5 {
        for k in 0..7 - row % 2 {
            let z = 0.10 + 0.27 * k as f32 + 0.135 * (row % 2) as f32;
            let y = 0.13 + 0.225 * row as f32;
            let r = 0.125 + 0.010 * jitter(row * 9 + k, 3);
            wood.push(rod(
                [W + 0.16, y, z],
                [W + 0.72 + 0.03 * jitter(row + k, 4), y, z],
                [r; 2],
                if (row + k) % 4 == 0 {
                    Coat::Oak
                } else {
                    Coat::Grey
                },
            ));
        }
    }
    parts.extend(bind(wood));
    // The line: three quilts between the porch's corner and a post.
    let [a, b] = [
        [W + 0.05, 2.30, PORCH + 0.10],
        [W + 3.05, 2.32, PORCH - 0.55],
    ];
    let along = ((b[2] - a[2]) / (b[0] - a[0])).atan();
    let mut yard = hewn_post([b[0], 0.0, b[2]], 2.42, 5);
    yard.extend(line(a, b, 0.16));
    parts.extend(bind(yard));
    for (t, block, size, coats, sewn) in [
        (
            0.22,
            Block::LoneStar,
            [0.86, 1.10],
            [Coat::Red, Coat::Milk],
            [Coat::Red, Coat::Gold, Coat::Indigo],
        ),
        (
            0.52,
            Block::LogCabin,
            [0.80, 1.00],
            [Coat::Indigo, Coat::Milk],
            [Coat::Gold, Coat::Indigo, Coat::Red],
        ),
        (
            0.80,
            Block::Pinwheel,
            [0.74, 0.95],
            [Coat::Gold, Coat::Milk],
            [Coat::Indigo, Coat::Red, Coat::Gold],
        ),
    ] {
        let down = 0.16 * 4.0 * t * (1.0 - t);
        let at = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t - if i == 1 { down } else { 0.0 });
        parts.push(hung_quilt(block, size, (at, quat_y(-along)), coats, sewn));
    }
    // The butt under the porch's eave.
    let butt = [-W - 0.62, 0.0, -1.75];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.29, 0.0),
            (0.36, 0.24),
            (0.37, 0.50),
            (0.32, 0.86),
            (0.29, 0.86),
            (0.29, 0.80),
            (0.0, 0.80),
        ],
        18,
        butt,
        Coat::OnEnd(GREY, 0.10),
    )));
    parts.push(drum(0.285, 0.02, 16, [butt[0], 0.81, butt[2]], Coat::Water));
    parts.extend(stood(hen(true), [1.35, 0.0, -4.15], 30.0));
    parts.extend(stood(hen(false), [0.35, 0.0, -4.35], -60.0));
    parts.extend(stood(hen(true), [-1.3, 0.0, -3.95], 120.0));
    let bed = heaped(
        Garden::new(0x5AC4).sides(4),
        [2.36, deck + 0.16, -2.32],
        0.18,
        5,
    )
    .all([
        (Plant::Bean(2.3), [-W - 0.36, 0.0, 0.35], 90.0),
        (Plant::Bean(2.1), [-W - 0.38, 0.0, 1.95], 90.0),
        (Plant::Sunflower(2.1), [-W - 0.52, 0.0, 2.75], 90.0),
        (Plant::Sunflower(1.8), [-W - 0.55, 0.0, 1.15], 80.0),
        (Plant::Pumpkin(6.0), [-W - 0.85, 0.0, -0.45], 120.0),
        (Plant::Gourd(0.46), [-1.55, 0.0, PORCH - 0.42], 0.0),
        (Plant::Gourd(0.34), [-1.12, 0.0, PORCH - 0.48], 60.0),
        (Plant::Gourd(0.28), [-1.98, 0.0, PORCH - 0.40], 20.0),
        (Plant::Gourd(0.30), [1.86, 0.17, PORCH - 0.24], 20.0),
        (Plant::Hollyhock(1.6), [-2.55, 0.0, PORCH - 0.28], 0.0),
        (Plant::Hollyhock(1.4), [2.50, 0.0, PORCH - 0.26], 0.0),
        (Plant::Lavender(0.9), [-0.55, 0.0, PORCH - 0.34], 0.0),
        (Plant::Lavender(0.8), [-0.10, 0.0, PORCH - 0.36], 40.0),
        (
            Plant::Nasturtium(5.0),
            [-2.30, deck + 0.02, PORCH + 0.02],
            0.0,
        ),
        (Plant::Tuft(0.6), [5.55, 0.0, -3.45], 0.0),
        (Plant::Tuft(0.6), [3.30, 0.0, -2.70], 0.0),
        (Plant::Wheat(0.8), [4.60, 0.0, -2.90], 0.0),
        (Plant::Chard(0.9), [-W - 1.25, 0.0, 0.65], 90.0),
        (Plant::Lettuce(0.9), [-W - 1.22, 0.0, 1.15], 90.0),
        (Plant::Lettuce(0.8), [-W - 1.28, 0.0, 1.65], 60.0),
        (Plant::Chard(0.8), [-W - 1.18, 0.0, 2.15], 90.0),
        (Plant::Sunflower(1.9), [0.95, 0.0, Z1 + 0.50], 180.0),
        (Plant::Hollyhock(1.7), [1.75, 0.0, Z1 + 0.46], 180.0),
        (Plant::Wheat(0.9), [-1.60, 0.0, Z1 + 0.50], 180.0),
        (Plant::Tuft(0.6), [-0.50, 0.0, Z1 + 0.42], 180.0),
    ]);
    parts.push(bed.grown());
    let mut root = nest(root, bind(parts));
    attach(
        &mut root,
        fx::chimney_smoke([PIPE[0], PIPE[1] + 0.05, PIPE[2]], 0x70F0_5E22),
    );
    let _ = (INDIGO, MILK, RED);
    root
}
