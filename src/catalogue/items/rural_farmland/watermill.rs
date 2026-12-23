//! Watermill - a Rural/Farmland secondary that leads on the shore (#972). A
//! gambrel mill of red boards on a storey of fieldstone; the overshot wheel
//! before its gable is painted like a hex sign and turns under a flume on
//! trestles, and a pinwheel quilt over it turns the same way without
//! moving. Beside it stands the grain store in buttermilk, a sack on its
//! hoist. Reeds and geese have taken the tailrace.
//!
//! The wheel turns: its hub is the pivot (`util::turning`), and the rims,
//! arms, sole and buckets hang off it. The water comes in along the flume
//! from -X and leaves by the walled race under the wheel, along the front.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::coastal_resort::water;
use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    attach, bind, bind_walls, carried, cushion, cut_round, firm, footing, hoop, id_quat, nest,
    prim, quat_x, quat_z, slab, steady, tipped, tube, turning,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::{Goose, cat, goose};
use super::carpentry::{Bracing, Cupola, Roof, Window, hood, lantern, leaf, punched, rod, stood};
use super::coats::{CEDAR, Coat, GREY, MILK, RED, SLATE};
use super::fx;
use super::quilts::{Block, Figure, Hex};
use super::yard::{cartwheel, churn};

pub struct Watermill;

/// Spacing circle: the footing's half diagonal.
const CLEARANCE: f32 = 12.6;
/// The mill house: its middle, half its width, its front and back, where the
/// stone ends and the roof begins.
const MILL: f32 = 2.0;
const W: f32 = 4.4;
const Z0: f32 = -3.0;
const Z1: f32 = 5.0;
const STONE: f32 = 3.35;
const EAVE: f32 = 6.35;
/// Half the roof's line over the eave.
const LINE: [[f32; 2]; 4] = [[0.0, 4.05], [2.35, 3.00], [4.42, 0.22], [5.05, -0.20]];
/// The wheel: its radius, its width, its middle.
const WHEEL_R: f32 = 2.6;
const WHEEL_W: f32 = 1.2;
const WHEEL: [f32; 3] = [MILL, 2.9, Z0 - 0.92];
/// The flume's floor, over the wheel's crown, and its far end.
const FLUME: f32 = WHEEL[1] + WHEEL_R + 0.12;
const FAR: f32 = -10.1;
/// The mill race's water.
const RACE: [f32; 3] = [0.16, 0.38, 0.40];

impl CatalogueEntry for Watermill {
    fn slug(&self) -> &'static str {
        "watermill"
    }
    fn name(&self) -> &'static str {
        "Watermill"
    }
    fn description(&self) -> &'static str {
        "Red mill on fieldstone, a painted overshot wheel turning under its flume, grain going up on the hoist."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1796).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 35.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The mill house: stone below, boards above, the gable to the water.
fn house() -> Vec<Generator> {
    let red = Coat::Upright(RED);
    let deep = Z1 - Z0;
    let mid = (Z0 + Z1) / 2.0;
    let stone = Coat::Fieldstone;
    let mut walls = Vec::new();
    // Openings of the stone storey: a window under the flume, the door.
    let holes = [[-3.35, 0.90, 1.20, 2.40], [3.42, 1.12, 0.0, 2.20]];
    walls.extend(stood(
        punched([2.0 * W + 0.16, STONE, 0.34], &holes, stone),
        [MILL, 0.0, Z0 - 0.06],
        0.0,
    ));
    walls.push(firm(slab(
        [2.0 * W + 0.16, STONE, 0.34],
        [MILL, STONE / 2.0, Z1 - 0.11],
        stone,
    )));
    for e in [-1.0f32, 1.0] {
        walls.push(firm(slab(
            [0.34, STONE - 0.01, deep - 0.5],
            [MILL + e * (W - 0.095), STONE / 2.0, mid],
            stone,
        )));
    }
    // The storey over it.
    let tall = EAVE - STONE + 0.12;
    let y = STONE + tall / 2.0 - 0.04;
    walls.push(firm(slab([2.0 * W, tall, deep], [MILL, y, mid], red)));
    for e in [-1.0f32, 1.0] {
        for (z, f) in [(Z0, 1.0f32), (Z1, -1.0)] {
            walls.push(slab(
                [0.24, tall - 0.06, 0.24],
                [MILL + e * (W - 0.07), y + 0.02, z + f * 0.07],
                Coat::Milk,
            ));
        }
        walls.push(slab(
            [0.16, 0.18, deep + 0.25],
            [MILL + e * (W + 0.05), STONE + 0.02, mid],
            Coat::Milk,
        ));
    }
    for (z, f) in [(Z0, -1.0f32), (Z1, 1.0)] {
        walls.push(slab(
            [2.0 * W + 0.27, 0.185, 0.16],
            [MILL, STONE + 0.02, z + f * 0.05],
            Coat::Milk,
        ));
    }
    for (z, f) in [(Z0, -1.0f32), (Z1, 1.0)] {
        walls.push(slab(
            [2.0 * W + 0.06, 0.18, 0.10],
            [MILL, EAVE + 0.02, z + f * 0.022],
            Coat::Milk,
        ));
    }
    let mut parts = bind_walls(walls);
    let roof = Roof {
        line: &LINE,
        long: deep,
        out: 0.512,
        tiles: Coat::Shakes(CEDAR),
        trim: Coat::Milk,
    };
    let [front, back] = roof.gables([MILL, EAVE, mid], W - 0.01, 0.14, red);
    parts.extend(front);
    parts.extend(back);
    parts.push(roof.of([MILL, EAVE, mid]));
    let turret = Cupola {
        wide: 1.25,
        walls: Coat::Red,
        trim: Coat::Milk,
        tiles: Coat::Scales(SLATE),
    };
    let foot = [MILL, EAVE + LINE[0][1] - 0.02, 0.2];
    parts.push(turret.of(foot));
    parts.extend(Figure::Whale.vane([MILL, foot[1] + turret.top() - 0.05, foot[2]], 1.15, 1.45));
    parts
}

/// The miller's chimney.
const STACK: [f32; 3] = [MILL + 1.35, EAVE + 5.35, 3.70];

fn chimney() -> Vec<Generator> {
    let [x, top, z] = STACK;
    vec![
        firm(slab(
            [0.86, 2.9, 0.70],
            [x, top - 1.45, z],
            Coat::Fieldstone,
        )),
        slab([1.02, 0.14, 0.86], [x, top - 0.02, z], Coat::PaleStone),
        rod(
            [x, top + 0.04, z],
            [x, top + 0.36, z],
            [0.13, 0.11],
            Coat::Rust,
        ),
    ]
}

/// Windows, the door, the pinwheel in the gable.
fn openings() -> Vec<Generator> {
    let mut small = Vec::new();
    let window = Window {
        size: [0.88, 1.18],
        panes: [2, 3],
        trim: Coat::Milk,
        shutters: Some(Coat::Indigo),
        curtains: None,
    };
    let face = Z0 - 0.06;
    small.extend(
        Window {
            shutters: None,
            ..window
        }
        .of([MILL - 3.35, 1.806, face], 0.12),
    );
    for e in [-1.0f32, 1.0] {
        small.extend(window.of([MILL + e * 1.75, EAVE + 0.92, Z0 - 0.015], -0.005));
    }
    let door = MILL + 3.42;
    small.extend(leaf(
        [1.06, 2.14],
        [door, 0.02, face + 0.08],
        Bracing::Zed,
        Coat::Indigo,
        Coat::Gold,
    ));
    small.push(slab(
        [1.62, 0.26, 0.24],
        [door, 2.32, face - 0.02],
        Coat::PaleStone,
    ));
    small.push(firm(slab(
        [1.6, 0.16, 0.7],
        [door, 0.09, face - 0.36],
        Coat::PaleStone,
    )));
    for (z, y) in [
        (-1.35f32, 1.80),
        (1.0, 1.80),
        (3.35, 1.80),
        (-1.35, 4.85),
        (1.0, 4.85),
        (3.35, 4.85),
    ] {
        for (x, yaw) in [(MILL - W, 90.0f32), (MILL + W, -90.0)] {
            // The grain store leans on the far side's front half.
            if yaw < 0.0 && z < 3.0 && y < 4.0 {
                continue;
            }
            let out = if y < STONE { 0.08 } else { 0.0 };
            small.extend(stood(
                window.of([0.0; 3], -0.005),
                [x - out * yaw.signum(), y, z],
                yaw,
            ));
        }
    }
    for (x, y) in [
        (-2.6f32, 1.80),
        (2.6, 1.80),
        (-2.6, 4.85),
        (0.0, 4.85),
        (2.6, 4.85),
    ] {
        let out = if y < STONE { 0.06 } else { 0.0 };
        small.extend(stood(
            window.of([0.0; 3], -0.005),
            [MILL + x, y, Z1 + out],
            180.0,
        ));
    }
    let mut back = leaf(
        [1.10, 2.2],
        [0.0; 3],
        Bracing::Crosses,
        Coat::Red,
        Coat::Milk,
    );
    back.push(slab([1.6, 0.24, 0.20], [0.0, 2.34, 0.0], Coat::PaleStone));
    small.extend(stood(back, [MILL, 0.02, Z1 + 0.10], 180.0));
    let mut parts = bind(small);
    parts.extend(bind(Block::Pinwheel.board(
        0.92,
        [MILL, EAVE + 2.42, Z0 - 0.02],
        [Coat::Milk, Coat::Indigo],
        [Coat::Gold, Coat::Milk, Coat::Red],
    )));
    parts.extend(bind(stood(
        Hex::Compass.sign(
            0.80,
            [0.0; 3],
            [Coat::Milk, Coat::Indigo],
            [Coat::Gold, Coat::Milk, Coat::Red],
        ),
        [MILL, EAVE + 2.1, Z1 + 0.03],
        180.0,
    )));
    parts
}

/// The wheel: hung on its hub, which turns.
fn wheel() -> Generator {
    let [x, y, z] = WHEEL;
    let sole = WHEEL_R - 0.5;
    let half = WHEEL_W / 2.0;
    let mut parts = Vec::new();
    for e in [-1.0f32, 1.0] {
        let rim = z + e * (half - 0.05);
        parts.push(hoop(
            [WHEEL_R - 0.03, 0.085],
            [6, 40],
            [x, y, rim],
            Coat::Red,
        ));
        parts.push(hoop([sole + 0.02, 0.055], [6, 36], [x, y, rim], Coat::Gold));
        let last = parts.len() - 2;
        for ring in &mut parts[last..] {
            ring.transform.rotation = quat_x(FRAC_PI_2);
        }
    }
    let mut boards = Vec::new();
    for e in [-1.0f32, 1.0] {
        let rim = z + e * (half - 0.05);
        for k in 0..4 {
            boards.push(tipped(
                slab(
                    [WHEEL_R * 2.0 - 0.1, 0.15, 0.076 + 0.004 * k as f32],
                    [x, y, rim],
                    Coat::Oak,
                ),
                quat_z(k as f32 * PI / 4.0 + PI / 8.0),
            ));
        }
        // Painted petals between the arms, as on the signs.
        for k in 0..8 {
            let a = k as f32 * PI / 4.0;
            let petal = [[0.28, 0.0], [0.95, 0.27], [1.72, 0.0], [0.95, -0.27]]
                .map(|[u, v]: [f32; 2]| [u * a.cos() - v * a.sin(), u * a.sin() + v * a.cos()]);
            let coat = if k % 2 == 0 { Coat::Milk } else { Coat::Indigo };
            let mut outline = petal.to_vec();
            outline.reverse();
            boards.push(super::quilts::cutout(
                &outline,
                [x, y, rim + e * 0.02],
                coat,
            ));
        }
    }
    for k in 0..16 {
        let a = k as f32 * PI / 8.0;
        let out = (sole + WHEEL_R) / 2.0;
        // Each bucket board a little off radial, cupped to hold the water.
        boards.push(tipped(
            slab(
                [0.06, WHEEL_R - sole + 0.04, WHEEL_W - 0.12],
                [x + a.cos() * out, y + a.sin() * out, z],
                Coat::Oak,
            ),
            quat_z(a - FRAC_PI_2 + 0.35),
        ));
    }
    parts.extend(bind(boards));
    parts.push(prim(
        tube(
            sole,
            sole - 0.12,
            WHEEL_W - 0.12,
            32,
            Coat::Boards(super::coats::OAK, 0.2).into(),
        ),
        [x, y, z],
        quat_x(FRAC_PI_2),
    ));
    turning(
        slab([0.62, 0.62, WHEEL_W + 0.10], [x, y, z], Coat::Red),
        [0.0, 0.0, 1.0],
        steady(-12.0),
        parts,
    )
}

/// The axle's bearing in the wall and on the race's far side.
fn axle() -> Vec<Generator> {
    let [x, y, z] = WHEEL;
    let near = z - WHEEL_W / 2.0 - 0.42;
    let mut parts = vec![
        slab([0.9, 0.9, 0.30], [x, y, Z0 - 0.10], Coat::PaleStone),
        rod([x, y, Z0], [x, y, near - 0.10], [0.13; 2], Coat::Iron),
        slab([0.56, 0.34, 0.34], [x, y - 0.22, near], Coat::Oak),
    ];
    for e in [-1.0f32, 1.0] {
        parts.push(rod(
            [x + e * 0.95, 0.62, near],
            [x + e * 0.14, y - 0.30, near],
            [0.13, 0.11],
            Coat::Oak,
        ));
    }
    parts.push(rod(
        [x - 0.62, 1.42, near],
        [x + 0.62, 1.42, near],
        [0.07; 2],
        Coat::Oak,
    ));
    parts
}

/// The flume: boards on trestles, the sluice, the water over its lip.
fn flume() -> Vec<Generator> {
    let z = WHEEL[2];
    let end = MILL + 0.35;
    let [long, mid] = [end - FAR, (end + FAR) / 2.0];
    let inner = 0.84;
    let old = Coat::Boards(GREY, 0.20);
    let mut walls = vec![firm(slab(
        [long, 0.10, inner + 0.12],
        [mid, FLUME + 0.05, z],
        old,
    ))];
    for e in [-1.0f32, 1.0] {
        walls.push(firm(slab(
            [long + 0.04, 0.60, 0.08],
            [mid, FLUME + 0.27, z + e * (inner / 2.0 + 0.04)],
            old,
        )));
        walls.push(slab(
            [long + 0.08, 0.07, 0.13],
            [mid, FLUME + 0.59, z + e * (inner / 2.0 + 0.04)],
            Coat::Oak,
        ));
    }
    walls.push(slab(
        [0.08, 0.50, inner],
        [FAR + 0.06, FLUME + 0.35, z],
        Coat::Oak,
    ));
    // Ribs that hold the sides.
    for i in 0..9 {
        let x = FAR + 0.5 + 1.38 * i as f32;
        for e in [-1.0f32, 1.0] {
            walls.push(slab(
                [0.10, 0.72, 0.07],
                [x, FLUME + 0.24, z + e * (inner / 2.0 + 0.11)],
                Coat::Oak,
            ));
        }
        walls.push(slab(
            [0.12, 0.10, inner + 0.42],
            [x, FLUME - 0.06, z],
            Coat::Oak,
        ));
    }
    // The sluice: two posts, a head, the board and its bar, in red.
    let gate = end - 2.3;
    for e in [-1.0f32, 1.0] {
        walls.push(slab(
            [0.15, 1.55, 0.15],
            [gate, FLUME + 0.78, z + e * (inner / 2.0 + 0.17)],
            Coat::Red,
        ));
    }
    walls.push(slab(
        [0.20, 0.17, inner + 0.66],
        [gate, FLUME + 1.62, z],
        Coat::Red,
    ));
    walls.push(slab(
        [0.08, 0.62, inner - 0.02],
        [gate, FLUME + 0.72, z],
        Coat::Oak,
    ));
    walls.push(rod(
        [gate, FLUME + 0.95, z],
        [gate, FLUME + 1.98, z],
        [0.030; 2],
        Coat::Iron,
    ));
    walls.push(rod(
        [gate, FLUME + 1.96, z - 0.26],
        [gate, FLUME + 1.96, z + 0.26],
        [0.026; 2],
        Coat::Iron,
    ));
    let mut parts = bind_walls(walls);
    let [from, to] = [FAR + 0.1, end - 0.03];
    parts.push(prim(
        crate::catalogue::items::util::cuboid_tapered([to - from, 0.32, inner], 0.0, water(RACE)),
        [(from + to) / 2.0, FLUME + 0.21, z],
        id_quat(),
    ));
    // It spills onto the buckets past the crown.
    let crown = WHEEL[1] + WHEEL_R;
    parts.push(prim(
        crate::catalogue::items::util::cuboid_tapered(
            [0.28, FLUME + 0.40 - crown, inner - 0.1],
            0.0,
            water(RACE),
        ),
        [end + 0.11, (FLUME + 0.30 + crown - 0.10) / 2.0, z],
        id_quat(),
    ));
    for x in [-9.1f32, -6.3, -3.5] {
        let cap = FLUME - 0.16;
        let mut legs = vec![slab([0.24, 0.20, 1.45], [x, cap, z], Coat::Oak)];
        let at = |y: f32| 1.05 - 0.62 * y / cap;
        for e in [-1.0f32, 1.0] {
            legs.push(rod(
                [x, 1.4, z + e * at(1.4)],
                [x, 3.9, z - e * at(3.9)],
                [0.055; 2],
                Coat::Oak,
            ));
            legs.push(slab(
                [0.52, 0.40, 0.52],
                [x, 0.18, z + e * 1.05],
                Coat::Stone,
            ));
        }
        for y in [1.4, 3.9] {
            legs.push(rod(
                [x, y, z - at(y) - 0.12],
                [x, y, z + at(y) + 0.12],
                [0.060; 2],
                Coat::Oak,
            ));
        }
        parts.extend(bind(legs));
        for e in [-1.0f32, 1.0] {
            parts.push(firm(rod(
                [x, 0.1, z + e * 1.05],
                [x, cap, z + e * 0.43],
                [0.125, 0.105],
                Coat::Oak,
            )));
        }
    }
    parts
}

/// The race under the wheel, walled along the front.
fn race() -> Vec<Generator> {
    let wall = WHEEL[2] - WHEEL_W / 2.0 - 0.42;
    let [from, to] = [FAR + 0.9, MILL + WHEEL_R + 0.25];
    let [long, mid] = [to - from, (from + to) / 2.0];
    let mut parts = bind_walls(vec![
        firm(slab(
            [long, 0.62, 0.34],
            [mid, 0.29, wall],
            Coat::Fieldstone,
        )),
        firm(slab(
            [long + 0.06, 0.09, 0.42],
            [mid, 0.62, wall],
            Coat::PaleStone,
        )),
        firm(slab(
            [0.32, 0.66, Z0 - wall],
            [to, 0.30, (Z0 + wall) / 2.0],
            Coat::Fieldstone,
        )),
    ]);
    parts.push(prim(
        crate::catalogue::items::util::cuboid_tapered(
            [long - 0.1, 0.22, Z0 - wall],
            0.0,
            water(RACE),
        ),
        [mid - 0.1, 0.24, (wall + Z0) / 2.0],
        id_quat(),
    ));
    parts
}

/// The grain store, its gable to the water, a sack on its way up.
fn store() -> Vec<Generator> {
    let milk = Coat::Upright(MILK);
    let [x0, x1] = [MILL + W - 0.05, 11.9];
    let [z0, z1] = [-2.35, 3.60];
    let [wide, deep] = [x1 - x0, z1 - z0];
    let [xm, zm] = [(x0 + x1) / 2.0, (z0 + z1) / 2.0];
    let eave = 3.55;
    let mut walls = vec![
        firm(slab(
            [wide, eave - 0.40, deep],
            [xm, (eave + 0.40) / 2.0, zm],
            milk,
        )),
        firm(slab(
            [wide + 0.16, 0.56, deep + 0.16],
            [xm, 0.26, zm],
            Coat::Fieldstone,
        )),
    ];
    for (z, f) in [(z0, 1.0f32), (z1, -1.0)] {
        walls.push(slab(
            [0.20, eave - 0.56, 0.20],
            [x1 - 0.065, (eave + 0.55) / 2.0, z + f * 0.065],
            Coat::Red,
        ));
    }
    let mut parts = bind_walls(walls);
    let half = wide / 2.0;
    let line = [[0.0, 2.35], [half, 0.10], [half + 0.40, -0.22]];
    let roof = Roof {
        line: &line,
        long: deep,
        out: 0.45,
        tiles: Coat::Shakes(CEDAR),
        trim: Coat::Red,
    };
    let [front, back] = roof.gables([xm, eave, zm], half - 0.01, 0.12, milk);
    parts.extend(front);
    parts.extend(back);
    parts.push(roof.of([xm, eave, zm]));
    let mut small = Vec::new();
    for e in [-1.0f32, 1.0] {
        small.extend(leaf(
            [1.08, 2.36],
            [xm + e * 0.55, 0.12, z0 - 0.12],
            Bracing::Crosses,
            Coat::Indigo,
            Coat::Milk,
        ));
        small.push(slab(
            [0.14, 2.50, 0.18],
            [xm + e * 1.17, 1.32, z0 - 0.08],
            Coat::Red,
        ));
    }
    small.push(slab([2.70, 0.18, 0.22], [xm, 2.62, z0 - 0.08], Coat::Red));
    small.push(firm(slab(
        [2.8, 0.18, 0.9],
        [xm, 0.07, z0 - 0.52],
        Coat::PaleStone,
    )));
    // The loft's door, open; a beam, a rope, a sack.
    let loft = eave + 0.36;
    small.push(slab(
        [0.92, 1.05, 0.05],
        [xm, loft + 0.52, z0 - 0.02],
        Coat::Dark,
    ));
    for e in [-1.0f32, 1.0] {
        small.push(slab(
            [0.11, 1.14, 0.12],
            [xm + e * 0.50, loft + 0.53, z0 - 0.05],
            Coat::Red,
        ));
    }
    small.push(slab(
        [1.28, 0.09, 0.22],
        [xm, loft - 0.04, z0 - 0.07],
        Coat::Red,
    ));
    small.push(slab(
        [1.20, 0.11, 0.14],
        [xm, loft + 1.10, z0 - 0.05],
        Coat::Red,
    ));
    small.extend(stood(
        leaf(
            [0.88, 1.02],
            [0.44, 0.0, 0.0],
            Bracing::Zed,
            Coat::Indigo,
            Coat::Milk,
        ),
        [xm + 0.48, loft + 0.02, z0 - 0.10],
        -38.0,
    ));
    let beam = eave + 1.74;
    small.push(rod(
        [xm, beam, z0],
        [xm, beam, z0 - 1.40],
        [0.080, 0.065],
        Coat::Oak,
    ));
    small.push(rod(
        [xm, beam, z0 - 1.22],
        [xm, 2.86, z0 - 1.22],
        [0.014; 2],
        Coat::Twine,
    ));
    small.push(rod(
        [xm - 0.04, beam - 0.08, z0 - 1.22],
        [xm + 0.04, beam - 0.08, z0 - 1.22],
        [0.095; 2],
        Coat::Iron,
    ));
    parts.extend(bind(small));
    parts.push(hood(
        [1.9, 1.55, 0.86],
        [xm, eave + 1.62, z0 - 0.66],
        [Coat::Shakes(CEDAR), Coat::Red],
    ));
    let sack = |at: [f32; 3], yaw: f32| {
        stood(
            vec![
                cushion(
                    [0.24, 0.31, 0.19],
                    [0.6, 0.85],
                    [8, 14],
                    [0.0, 0.30, 0.0],
                    Coat::Burlap,
                ),
                rod(
                    [0.0, 0.54, 0.0],
                    [0.0, 0.70, 0.0],
                    [0.11, 0.05],
                    Coat::Burlap,
                ),
                rod(
                    [0.0, 0.68, 0.0],
                    [0.0, 0.80, 0.0],
                    [0.045, 0.11],
                    Coat::Burlap,
                ),
            ],
            at,
            yaw,
        )
    };
    parts.extend(sack([xm, 2.16, z0 - 1.22], 20.0));
    parts.extend(sack([xm + 1.55, 0.0, z0 - 0.62], 10.0));
    parts.extend(sack([xm + 2.02, 0.0, z0 - 0.52], -25.0));
    parts.extend(sack([xm + 1.78, 0.50, z0 - 0.56], 80.0));
    parts.extend(stood(cat(Coat::Crow), [xm + 1.36, 0.0, z0 - 1.25], 25.0));
    parts.extend(lantern([xm - 1.28, 2.62, z0 - 0.42], 0.10, Some(2.2)));
    parts.extend(bind(vec![rod(
        [xm - 1.28, 2.64, z0],
        [xm - 1.28, 2.62, z0 - 0.48],
        [0.022, 0.016],
        Coat::Iron,
    )]));
    parts
}

/// Millstones, a cart, the geese and the reeds.
fn yard() -> Vec<Generator> {
    let mut parts = Vec::new();
    let stone = || {
        cut_round(
            &[
                (0.12, -0.12),
                (0.66, -0.12),
                (0.71, -0.07),
                (0.71, 0.07),
                (0.66, 0.12),
                (0.12, 0.12),
            ],
            24,
            [0.0; 3],
            Coat::PaleStone,
        )
    };
    let mut flat = stone();
    flat.transform.translation.0 = [6.55, 0.24, -4.55];
    parts.push(firm(flat));
    let mut lean = stone();
    lean.transform.rotation = quat_x(FRAC_PI_2 - 0.20);
    parts.extend(stood(vec![firm(lean)], [6.55, 0.84, -3.92], 6.0));
    parts.extend(carried(
        cartwheel(0.62, 10, [Coat::Red, Coat::Gold]),
        [11.55, 0.60, -2.72],
        quat_x(0.16),
        1.0,
    ));
    parts.extend(stood(
        churn(Coat::Indigo, Coat::Milk),
        [4.75, 0.0, Z0 - 0.52],
        0.0,
    ));
    parts.extend(stood(
        goose(Goose::Watching),
        [-4.6, 0.32, WHEEL[2] - 0.35],
        25.0,
    ));
    parts.extend(stood(
        goose(Goose::Watching),
        [-5.7, 0.32, WHEEL[2] + 0.12],
        60.0,
    ));
    parts.extend(stood(goose(Goose::Walking), [4.9, 0.0, -5.6], 30.0));
    parts.extend(stood(goose(Goose::Grazing), [7.9, 0.0, -5.1], -40.0));
    let wall = WHEEL[2] - WHEEL_W / 2.0 - 0.42;
    let mut bed = Garden::new(0x3A7E).sides(4);
    for (i, x) in [-9.0f32, -8.2, -7.3, -2.6, -1.9].into_iter().enumerate() {
        bed = bed.with(
            Plant::Reed(1.25 + 0.12 * (i % 3) as f32),
            [x, 0.30, wall + 0.45],
            40.0 * i as f32,
        );
    }
    bed = bed.all([
        (Plant::Lily(1.0), [-6.7, 0.36, wall + 0.75], 0.0),
        (Plant::Lily(0.8), [-3.4, 0.36, wall + 0.62], 80.0),
        (Plant::Sunflower(2.0), [-2.75, 0.0, -2.2], 90.0),
        (Plant::Hollyhock(1.8), [-2.78, 0.0, 0.0], 90.0),
        (Plant::Sunflower(2.2), [-2.76, 0.0, 2.3], 90.0),
        (Plant::Hollyhock(1.6), [-2.76, 0.0, 4.4], 90.0),
        (Plant::Tuft(0.7), [-2.80, 0.0, 1.2], 90.0),
        (Plant::Wheat(0.9), [-2.85, 0.0, 3.4], 90.0),
        (Plant::Gourd(0.44), [10.05, 0.0, -3.55], 0.0),
        (Plant::Gourd(0.32), [10.45, 0.0, -3.75], 60.0),
        (Plant::Tuft(0.7), [12.0, 0.0, -1.4], -90.0),
        (Plant::Sunflower(1.9), [12.2, 0.0, 1.4], -90.0),
        (Plant::Hollyhock(1.6), [12.2, 0.0, 2.4], -90.0),
        (Plant::Tuft(0.7), [-8.6, 0.0, wall - 0.35], 0.0),
        (Plant::Tuft(0.7), [-0.8, 0.0, wall - 0.35], 40.0),
        (Plant::Lavender(1.0), [1.6, 0.0, wall - 0.40], 0.0),
        (Plant::Tuft(0.7), [3.4, 0.0, wall - 0.36], 20.0),
        (Plant::Wheat(0.9), [-1.2, 0.0, Z1 + 0.40], 180.0),
        (Plant::Sunflower(2.0), [5.4, 0.0, Z1 + 0.42], 180.0),
    ]);
    parts.push(bed.grown());
    parts
}

fn build_tree() -> Generator {
    let mut root = footing(22.8, 11.6, [1.2, -0.4], CLEARANCE);
    let mut parts = house();
    parts.extend(chimney());
    parts.extend(openings());
    parts.push(wheel());
    parts.extend(axle());
    parts.extend(flume());
    parts.extend(race());
    parts.extend(store());
    parts.extend(yard());
    root = nest(root, bind(parts));
    attach(
        &mut root,
        fx::chimney_smoke([STACK[0], STACK[1] + 0.35, STACK[2]], 0x3A11),
    );
    root.audio = crate::catalogue::items::fx::water_trickle();
    root
}
