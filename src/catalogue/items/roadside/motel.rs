//! Motel - a Roadside secondary that leads a strip. Five doors in five
//! colours under one folded roof that zigzags along the whole row; at its
//! end the office, glass round a corner, under a wing that takes off toward
//! the road. Before them a pool, and over the pool a girl in neon who dives
//! into it all night, in three bends of tube that light in turn.
//!
//! The road is on its front (-Z); the lot's step is low enough to walk over.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, bind_walls, carried, firm, footing, id_quat, limb, nest, planted, quat_y, quat_z, slab,
    tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{self, Coat};
use super::signs::{self, Pen, back, blinking, front};
use super::streamline::{self, Body};
use super::{cars, desert, fx};

pub struct Motel;

impl CatalogueEntry for Motel {
    fn slug(&self) -> &'static str {
        "motel"
    }
    fn name(&self) -> &'static str {
        "Motel"
    }
    fn description(&self) -> &'static str {
        "Five bright doors under a zigzag roof, a pool, and over it a neon girl who dives in all night."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 10.0,
            min_spawn_dist: 44.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The row: where its first valley stands, how wide a room is, the height of
/// the walk, of the roof's valleys and of its ridges.
const ROW: f32 = -4.75;
const ROOM: f32 = 2.7;
const ROOMS: usize = 5;
const WALK: f32 = 0.34;
const VALLEY: f32 = 3.05;
const RIDGE: f32 = 4.20;
/// The planes of the rooms' front and back walls.
const FRONT: f32 = 1.05;
const BACK: f32 = 6.0;
/// The lot's own top.
const LOT: f32 = 0.16;

const OFFICE: Body = Body {
    size: [3.9, 5.2],
    corner: 1.1,
    at: [-7.25, 1.2],
    gap: 1.06,
};

const WALL: [f32; 3] = [0.84, 0.46, 0.33];

fn build_tree() -> Generator {
    let mut root = footing(18.6, 13.6, [0.0, -0.4], 10.0);
    let lot = firm(worn(
        [19.0, 0.18, 14.0],
        0.4,
        [0.0, LOT - 0.09, -0.4],
        Coat::Asphalt,
    ));
    let mut parts = row();
    parts.extend(office());
    parts.extend(pool());
    parts.extend(planting());
    parts.extend(carried(
        cars::convertible(Coat::Mint, Coat::Cream),
        [-6.9, LOT, -4.7],
        quat_y(PI / 2.0 + 0.16),
        1.0,
    ));
    let mut lot = nest(lot, bind_walls(parts));
    for part in sign() {
        attach(&mut lot, part);
    }
    attach(&mut root, lot);
    root
}

/// The rooms, the walk before them and the folded roof over both.
fn row() -> Vec<Generator> {
    let long = ROOM * ROOMS as f32;
    let middle = ROW + long / 2.0;
    let mut parts = vec![
        firm(slab(
            [long + 0.36, WALK - 0.02, BACK - FRONT + 2.1],
            [middle, WALK / 2.0 + 0.01, (BACK + FRONT) / 2.0 - 1.0],
            Coat::Concrete,
        )),
        firm(slab(
            [long - 0.02, VALLEY - 0.12, BACK - FRONT],
            [middle, (VALLEY + 0.12) / 2.0, (BACK + FRONT) / 2.0],
            Coat::Faded(WALL),
        )),
    ];
    // Each fold is one slab that leans to the next.
    let rise = (RIDGE - VALLEY).atan2(ROOM / 2.0);
    let slope = (RIDGE - VALLEY).hypot(ROOM / 2.0);
    let (near, far) = (FRONT - 2.15, BACK + 0.35);
    for i in 0..2 * ROOMS {
        let up = i % 2 == 0;
        let x = ROW + ROOM / 4.0 + ROOM / 2.0 * i as f32;
        let turn = quat_z(if up { rise } else { -rise });
        let fold = slab(
            [
                slope + 0.03,
                0.12 - 0.004 * (i % 2) as f32,
                far - near - 0.006 * (i % 2) as f32,
            ],
            [x, (VALLEY + RIDGE) / 2.0 + 0.06, (near + far) / 2.0],
            [Coat::Mint, Coat::Paint([0.27, 0.60, 0.48])][i % 2],
        );
        parts.push(firm(tipped(fold, turn)));
    }
    let mut pen = Pen::new();
    let folds: Vec<[f32; 2]> = (0..=2 * ROOMS)
        .map(|i| [ROW + ROOM / 2.0 * i as f32, [VALLEY, RIDGE][i % 2] + 0.06])
        .collect();
    pen.strap(Coat::Cream, &folds, [0.24; 2], 0.07, near - 0.01);
    pen.strap(Coat::Cream, &folds, [0.20; 2], 0.07, far + 0.01);
    let line: Vec<[f32; 4]> = folds
        .iter()
        .map(|&[x, y]| [x, y - 0.03, near - 0.055, 0.024])
        .collect();
    pen.cane(Coat::Pink, &line);
    // Glass in the gables, a post in every valley with its two arms up to
    // the folds.
    for i in 0..ROOMS {
        let x = ROW + ROOM * (i as f32 + 0.5);
        let half = ROOM / 2.0 - 0.10;
        let top = RIDGE - VALLEY - 0.10;
        let gable = [[-half, 0.0], [half, 0.0], [0.0, top]];
        pen.sheet_turned(
            Coat::Pane,
            &gable,
            [x, VALLEY - 0.02, FRONT + 0.10],
            id_quat(),
        );
        pen.sheet_turned(
            Coat::Faded(WALL),
            &gable,
            [x, VALLEY - 0.02, BACK - 0.05],
            id_quat(),
        );
        for t in [-0.55, 0.0, 0.55_f32] {
            let high = top * (1.0 - t.abs()) + 0.04;
            pen.block(
                Coat::Cream,
                [0.05, high, 0.05],
                [x + t * half, VALLEY + high / 2.0 - 0.03, FRONT + 0.07],
            );
        }
    }
    pen.block(
        Coat::Cream,
        [long + 0.02, 0.10, 0.09],
        [middle, VALLEY - 0.03, FRONT + 0.02],
    );
    for i in 0..=ROOMS {
        let x = ROW + ROOM * i as f32;
        let foot = [x, WALK - 0.02, near + 0.42];
        for (k, side) in [1.0_f32, -1.0].into_iter().enumerate() {
            if (i == 0 && side < 0.0) || (i == ROOMS && side > 0.0) {
                continue;
            }
            let reach = 0.66;
            let y = VALLEY + reach * rise.tan() + 0.02;
            let z = foot[2] + 0.004 * k as f32;
            pen.rod(
                Coat::Cherry,
                [x, foot[1], z],
                [x + side * reach, y, z],
                0.045,
                0.0,
            );
        }
        pen.rod(Coat::Cream, foot, [x, WALK + 0.10, foot[2]], 0.11, 0.3);
    }
    let doors = [
        Coat::Cherry,
        Coat::Amber,
        Coat::Mint,
        Coat::Sunset,
        Coat::Paint([0.05, 0.30, 0.34]),
    ];
    for (i, door) in doors.into_iter().enumerate() {
        let x = ROW + ROOM * (i as f32 + 0.5);
        pen.set(&room(door, i), [x, WALK, FRONT], front());
    }
    // The back: a small high window to every bathroom, the sunset's three
    // stripes along the wall, a cooler in every other one.
    let mut lines = Pen::new();
    streamline::stripes(&mut lines, long - 0.02, 0.09, [0.0; 3]);
    pen.set(&lines, [middle, 1.02, BACK + 0.002], id_quat());
    for i in 0..ROOMS {
        let x = ROW + ROOM * (i as f32 + 0.5);
        pen.block(Coat::Cream, [0.92, 0.62, 0.07], [x - 0.4, 2.28, BACK]);
        pen.block(Coat::Pane, [0.76, 0.46, 0.09], [x - 0.4, 2.28, BACK]);
        if i % 2 == 0 {
            pen.block(
                Coat::Steel,
                [0.70, 0.46, 0.42],
                [x + 0.62, 2.05, BACK + 0.12],
            );
            for k in 0..4 {
                pen.block(
                    Coat::Iron,
                    [0.60, 0.035, 0.43],
                    [x + 0.62, 1.92 + 0.09 * k as f32, BACK + 0.13],
                );
            }
        }
    }
    parts.push(pen.here());
    parts
}

/// The front of one room, as one stands before it: its door, its window with
/// the curtains drawn a little further than next door's, a lamp, a chair.
fn room(door: Coat, i: usize) -> Pen {
    let mut pen = Pen::new();
    let wall = Coat::Faded(WALL);
    // The front layer of the wall round the two openings.
    for (x, wide) in [(-1.255, 0.19), (0.0, 0.30), (1.225, 0.25)] {
        pen.block(
            wall,
            [wide, VALLEY - WALK, 0.16],
            [x, (VALLEY - WALK) / 2.0 - 0.02, 0.05],
        );
    }
    pen.block(wall, [2.68, 0.50, 0.156], [0.0, 2.42, 0.05]);
    pen.block(wall, [0.96, 0.66, 0.156], [0.625, 0.31, 0.05]);
    // The door: a leaf with three small panes on the slant.
    pen.block(door, [1.02, 2.20, 0.05], [-0.655, 1.09, 0.0]);
    for k in 0..3 {
        let at = [-0.86 + 0.20 * k as f32, 1.22 + 0.27 * k as f32, 0.026];
        pen.block(Coat::Pane, [0.17, 0.17, 0.012], at);
    }
    pen.rod(
        Coat::Chrome,
        [-0.27, 1.02, 0.02],
        [-0.27, 1.02, 0.075],
        0.032,
        0.0,
    );
    // The window, lit from dusk behind its curtains.
    pen.block(Coat::Pane, [0.99, 1.56, 0.03], [0.62, 1.40, 0.0]);
    let drawn = [0.24, 0.34, 0.20, 0.46, 0.28][i];
    for side in [1.0_f32, -1.0] {
        let wide = if side > 0.0 { drawn } else { 0.22 };
        let x = 0.62 + side * (0.48 - wide / 2.0);
        pen.block(
            Coat::Faded(coats::CREAM),
            [wide, 1.50, 0.02],
            [x, 1.40, 0.022],
        );
        for k in 0..2 {
            let fold = x + (k as f32 - 0.5) * wide * 0.5;
            pen.block(door, [0.035, 1.50, 0.026], [fold, 1.40, 0.022]);
        }
    }
    pen.block(Coat::Chrome, [1.02, 0.045, 0.21], [0.62, 0.645, 0.06]);
    pen.block(Coat::Chrome, [0.035, 1.54, 0.04], [0.62, 1.41, 0.045]);
    // An opal lamp in a cup beside the door.
    pen.rod(
        Coat::Chrome,
        [0.0, 1.72, 0.12],
        [0.0, 1.78, 0.21],
        0.05,
        0.0,
    );
    pen.rod(
        Coat::Opal,
        [0.0, 1.77, 0.21],
        [0.0, 1.99, 0.21],
        0.060,
        0.25,
    );
    pen.block(Coat::Rust, [0.90, 0.016, 0.52], [-0.655, 0.004, 0.52]);
    if i != 1 {
        pen.set(
            &shell_chair(door),
            [0.72, -0.004, 0.62],
            quat_y([0.3, 0.0, -0.25, 0.15, 0.4][i]),
        );
    }
    pen
}

/// A steel chair pressed like a shell, looking to +Z.
fn shell_chair(coat: Coat) -> Pen {
    let mut pen = Pen::new();
    let lean = |y: f32| -0.20 - 0.22 * (y - 0.42);
    let fan: Vec<[f32; 2]> = signs::flowing(
        &[
            [-0.22, 0.0],
            [-0.30, 0.26],
            [-0.17, 0.46],
            [0.0, 0.51],
            [0.17, 0.46],
            [0.30, 0.26],
            [0.22, 0.0],
        ],
        2,
    );
    let turn = crate::catalogue::items::util::quat_x(-0.22);
    pen.sheet_turned(coat, &fan, [0.0, 0.43, lean(0.42)], turn);
    pen.block(coat, [0.50, 0.03, 0.46], [0.0, 0.42, 0.02]);
    for side in [1.0, -1.0] {
        let x = side * 0.25;
        pen.rod(Coat::Cream, [x, 0.012, 0.28], [x, 0.60, 0.24], 0.014, 0.0);
        pen.rod(Coat::Cream, [x, 0.60, 0.24], [x, 0.60, -0.24], 0.014, 0.0);
        pen.rod(Coat::Cream, [x, 0.012, 0.28], [x, 0.012, -0.28], 0.013, 0.0);
    }
    pen.rod(
        Coat::Cream,
        [-0.25, 0.40, -0.10],
        [0.25, 0.40, -0.10],
        0.012,
        0.0,
    );
    pen
}

/// The office: cherry below, glass round its corners, and the wing.
fn office() -> Vec<Generator> {
    const SILL: f32 = 1.02;
    const HEAD: f32 = 2.72;
    const TILT: f32 = 0.16;
    let whole = OFFICE.whole();
    let [x, z] = OFFICE.at;
    let mut parts = vec![
        firm(whole.plate([LOT - 0.04, WALK], 0.22, Coat::Concrete)),
        OFFICE.band([WALK - 0.02, SILL], 0.0, coats::panels(coats::CHERRY)),
        OFFICE.band([SILL - 0.02, SILL + 0.05], 0.05, Coat::Chrome),
        whole.band([HEAD, HEAD + 0.34], 0.0, Coat::Cream),
        whole.band([HEAD + 0.09, HEAD + 0.15], 0.02, Coat::Cherry),
        whole.band([HEAD + 0.20, HEAD + 0.25], 0.02, Coat::Amber),
        firm(whole.plate([HEAD + 0.30, HEAD + 0.40], 0.05, Coat::Cream)),
        // What one sees through the glass: a warm wall, a desk, a lamp.
        firm(slab(
            [3.3, HEAD - WALK, 0.12],
            [x, (HEAD + WALK) / 2.0, z + 1.35],
            Coat::Room,
        )),
        firm(worn(
            [2.1, 0.98, 0.52],
            0.10,
            [x - 0.1, WALK + 0.48, z - 0.15],
            coats::checker(coats::MINT),
        )),
        firm(slab(
            [2.25, 0.06, 0.66],
            [x - 0.1, WALK + 1.0, z - 0.15],
            Coat::Cream,
        )),
    ];
    parts.extend(OFFICE.core([WALK - 0.02, SILL - 0.01], 0.09, Coat::Cherry));
    let mut pen = Pen::new();
    // Porcelain closes the back third of the ribbon.
    for side in [1.0, -1.0] {
        pen.block(
            Coat::Mint,
            [0.10, HEAD - SILL, 1.10],
            [x + side * 1.88, (HEAD + SILL) / 2.0, z + 1.0],
        );
    }
    pen.block(
        Coat::Mint,
        [1.8, HEAD - SILL, 0.10],
        [x, (HEAD + SILL) / 2.0, z + 2.53],
    );
    let mut spots = vec![
        [x + 0.56, OFFICE.front() + 0.05],
        [x - 0.56, OFFICE.front() + 0.05],
    ];
    for side in [1.0, -1.0] {
        spots.extend(OFFICE.corner_points(side, -1.0, -0.05, 3));
        spots.push([x + side * 1.90, z - 0.45]);
        spots.push([x + side * 1.90, z + 0.50]);
        spots.extend(OFFICE.corner_points(side, 1.0, -0.05, 3));
    }
    for [px, pz] in spots {
        pen.rod(
            Coat::Steel,
            [px, SILL, pz],
            [px, HEAD + 0.02, pz],
            0.034,
            0.0,
        );
    }
    // The door, its leaf a frame round glass, stands shut.
    let face = OFFICE.front() + 0.06;
    for side in [1.0, -1.0] {
        pen.block(
            Coat::Chrome,
            [0.07, HEAD - WALK, 0.09],
            [x + side * 0.50, (HEAD + WALK) / 2.0, face],
        );
    }
    for (y, high) in [
        (WALK + 0.16, 0.34),
        (HEAD - 0.10, 0.22),
        (WALK + 1.05, 0.05),
    ] {
        pen.block(Coat::Mint, [0.96, high, 0.06], [x, y, face]);
    }
    // Keys on their hooks, each with its tag, one gone; a bell, a lamp.
    let wall = z + 1.28;
    pen.block(Coat::Wood, [1.5, 0.72, 0.04], [x - 0.1, 1.95, wall]);
    for i in 0..5 {
        for k in 0..2 {
            if (i, k) != (3, 0) {
                let at = [
                    x - 0.66 + 0.28 * i as f32,
                    2.08 - 0.32 * k as f32,
                    wall - 0.03,
                ];
                let tag = [
                    Coat::Cherry,
                    Coat::Amber,
                    Coat::Mint,
                    Coat::Sunset,
                    Coat::Cream,
                ][i];
                pen.block(tag, [0.09, 0.17, 0.02], at);
            }
        }
    }
    pen.rod(
        Coat::Chrome,
        [x + 0.42, WALK + 1.02, z - 0.28],
        [x + 0.42, WALK + 1.09, z - 0.28],
        0.06,
        0.6,
    );
    // Two lamps on rods from the ceiling, for the head band is hollow.
    for (dx, cord) in [(-0.5, 0.22), (0.6, 0.36)] {
        let hook = [x + dx, HEAD + 0.02, z - 0.45];
        streamline::pendant(&mut pen, Coat::Sunset, hook, cord);
        pen.rod(
            Coat::Iron,
            hook,
            [hook[0], HEAD + 0.34, hook[2]],
            0.012,
            0.0,
        );
    }
    parts.push(pen.here());
    // The wing over it: low behind, high over the road, with a star on a
    // mast that goes up through it.
    let plan: Vec<[f32; 2]> = signs::smooth(
        &[
            [-2.25, -2.9],
            [-2.3, 0.0],
            [-2.4, 3.4],
            [-1.0, 2.75],
            [1.2, 3.3],
            [2.75, 4.35],
            [2.55, 0.5],
            [2.35, -2.9],
        ],
        3,
    );
    parts.extend(signs::wing(
        &plan,
        0.26,
        [Coat::Soffit, Coat::Cream, Coat::Cherry],
        [x, HEAD + 0.96, z - 0.1],
        TILT,
        [4.4, 5.4],
    ));
    let mut mast = Pen::new();
    // It stands clear of the office on slanting legs.
    for side in [1.0, -1.0] {
        for (from, to) in [(z - 1.6, z - 2.2), (z - 1.6, z - 1.0), (z + 1.9, z + 2.4)] {
            let y = HEAD + 0.96 + (z - 0.1 - to) * TILT.tan();
            let (near, far) = (x + side * 1.35, x + side * 1.55);
            mast.rod(
                Coat::Cherry,
                [near, HEAD + 0.38, from],
                [far, y + 0.02, to],
                0.045,
                0.0,
            );
        }
    }
    let at = [x + 1.05, 6.35, z - 1.2];
    mast.rod(Coat::Chrome, [at[0], HEAD + 0.38, at[2]], at, 0.055, 0.35);
    signs::sputnik(
        &mut mast,
        at,
        0.95,
        15,
        [Coat::Chrome, Coat::Gold, Coat::Cherry],
    );
    parts.push(mast.here());
    parts
}

/// The pool in its raised deck, and who has just got out of it.
fn pool() -> Vec<Generator> {
    const AT: [f32; 2] = [2.35, -4.35];
    const DECK: f32 = 0.36;
    let deck = Body {
        size: [8.6, 5.3],
        corner: 1.5,
        at: AT,
        gap: 0.0,
    };
    let shore: Vec<[f32; 2]> = signs::smooth(
        &[
            [-3.1, 0.2],
            [-2.0, 1.55],
            [0.1, 1.05],
            [2.0, 1.60],
            [3.15, 0.35],
            [2.3, -1.25],
            [0.2, -1.55],
            [-2.2, -1.30],
        ],
        2,
    );
    let mut rim: Vec<[f32; 4]> = shore[..15]
        .iter()
        .map(|&[x, y]| [AT[0] + x, DECK + 0.01, AT[1] + y, 0.11])
        .collect();
    let [x, y, z, r] = rim[0];
    rim.push([x, y, z, r]);
    let last = shore[15];
    rim[14] = [
        AT[0] + (shore[14][0] + last[0]) / 2.0,
        DECK + 0.01,
        AT[1] + (shore[14][1] + last[1]) / 2.0,
        0.11,
    ];
    let mut parts = vec![
        firm(deck.plate([LOT - 0.05, DECK], 0.0, Coat::Concrete)),
        deck.band([DECK - 0.13, DECK - 0.05], 0.015, Coat::Mint),
        limb(&rim, [8, 3], Coat::Cream),
    ];
    let mut pen = Pen::new();
    // Drawn from above: the sheet's y runs to +Z.
    let lie = crate::catalogue::items::util::quat_x(PI / 2.0);
    pen.sheet_turned(Coat::Water, &shore, [AT[0], DECK + 0.012, AT[1]], lie);
    // Lines of light the wind draws on the water.
    for (i, [x, z, long]) in [
        [-1.6, 0.35, 0.9],
        [-0.4, -0.55, 1.2],
        [1.2, 0.35, 1.0],
        [2.0, -0.45, 0.7],
        [-2.1, -0.45, 0.6],
    ]
    .into_iter()
    .enumerate()
    {
        let wave = signs::flowing(&[[-0.5, 0.0], [-0.2, 0.09], [0.15, -0.07], [0.5, 0.03]], 2);
        let wave = signs::ribbon(&signs::sized(&wave, long, [x, z]), [0.03, 0.045], None);
        let at = [AT[0], DECK + 0.017 + 0.001 * i as f32, AT[1]];
        pen.sheet_turned(Coat::Paint([0.45, 0.80, 0.76]), &wave, at, lie);
    }
    // The springboard on its stand at the far end from the office.
    let end = AT[0] + 4.05;
    pen.block(
        Coat::Cherry,
        [2.1, 0.055, 0.46],
        [end - 0.62, DECK + 0.74, AT[1] + 0.35],
    );
    pen.block(
        Coat::Cream,
        [2.12, 0.04, 0.30],
        [end - 0.62, DECK + 0.755, AT[1] + 0.35],
    );
    for (x, high) in [(end + 0.20, 0.72), (end - 0.45, 0.72)] {
        for z in [0.14, 0.56] {
            pen.rod(
                Coat::Chrome,
                [x, DECK - 0.01, AT[1] + z],
                [x, DECK + high, AT[1] + z],
                0.03,
                0.0,
            );
        }
    }
    // The ladder.
    for z in [-0.24, 0.24] {
        let x = AT[0] - 3.0;
        let path = [
            [x - 0.25, DECK - 0.01],
            [x - 0.25, DECK + 0.62],
            [x - 0.02, DECK + 0.78],
            [x + 0.22, DECK + 0.60],
            [x + 0.24, DECK],
        ];
        let path: Vec<[f32; 4]> = path.map(|[x, y]| [x, y, AT[1] + 0.1 + z, 0.02]).to_vec();
        pen.cane(Coat::Chrome, &path);
    }
    // Two loungers, a towel, a ball, a parasol in the sunset's colours.
    for (x, turn, coat) in [(-0.2, 0.12, Coat::Amber), (1.35, -0.15, Coat::Rose)] {
        pen.set(
            &lounger(coat),
            [AT[0] + x, DECK, AT[1] + 2.08],
            quat_y(turn),
        );
    }
    parts.push(pen.here());
    parts.extend(parasol([AT[0] + 0.6, DECK, AT[1] + 2.25]));
    parts
}

/// A lounger along X, its head to +X.
fn lounger(coat: Coat) -> Pen {
    let mut pen = Pen::new();
    for (i, x) in [-0.72, -0.48, -0.24, 0.0, 0.24].into_iter().enumerate() {
        pen.block(
            [coat, Coat::Cream][i % 2],
            [0.215, 0.03, 0.56],
            [x, 0.30, 0.0],
        );
    }
    for (i, t) in [0.12, 0.35, 0.58].into_iter().enumerate() {
        let at = [0.33 + t * 0.80, 0.30 + t * 0.62, 0.0];
        pen.block_turned(
            [Coat::Cream, coat][i % 2],
            [0.225, 0.03, 0.56],
            at,
            quat_z(0.66),
        );
    }
    for z in [-0.29, 0.29] {
        pen.rod(Coat::Chrome, [-0.84, 0.30, z], [0.36, 0.30, z], 0.016, 0.0);
        pen.rod(Coat::Chrome, [0.36, 0.30, z], [0.90, 0.73, z], 0.016, 0.0);
        for x in [-0.70, 0.40] {
            pen.rod(Coat::Chrome, [x, -0.004, z], [x, 0.30, z], 0.016, 0.0);
        }
    }
    pen
}

/// A parasol of eight gores, every other one cream.
fn parasol(at: [f32; 3]) -> Vec<Generator> {
    let mut pen = Pen::new();
    pen.rod(Coat::Cream, [0.0, -0.01, 0.0], [0.0, 2.42, 0.0], 0.030, 0.0);
    pen.rod(Coat::Cherry, [0.0, 2.38, 0.0], [0.0, 2.58, 0.0], 0.045, 0.6);
    let mut two = Pen::new();
    for (i, coat) in [Coat::Sunset, Coat::Cream].into_iter().enumerate() {
        let half = 0.4142 * 1.28;
        let gore = [
            [-half, 0.0],
            [half, 0.0],
            [half * 0.985, -0.20],
            [-half * 0.985, -0.20],
        ];
        let lean = crate::catalogue::items::util::quat_mul(quat_y(PI / 4.0 * i as f32), id_quat());
        // The slope from the rim up to the tip, and the valance under it.
        let up = [[-half, 0.0], [half, 0.0], [0.0, 1.355]];
        let tilt = crate::catalogue::items::util::quat_mul(
            lean,
            crate::catalogue::items::util::quat_x(-(PI / 2.0 - 0.33)),
        );
        let out = |r: f32, y: f32| crate::catalogue::items::util::turned(lean, [0.0, y, r]);
        two.sheet_turned(coat, &up, out(1.28, 1.98), tilt);
        two.sheet_turned(coat, &gore, out(1.282, 1.985), lean);
    }
    pen.round(&two, 4, 0.0);
    vec![pen.part(at, id_quat())]
}

/// What grows in the lot's corners.
fn planting() -> Vec<Generator> {
    let mut parts = Vec::new();
    let bed = |x: f32, z: f32, wide: f32| {
        firm(worn([wide, 0.34, 0.62], 0.12, [x, 0.26, z], Coat::Cherry))
    };
    parts.push(bed(-4.55, -1.25, 1.1));
    parts.push(slab(
        [0.94, 0.05, 0.46],
        [-4.55, 0.42, -1.25],
        Coat::DustFlat,
    ));
    parts.push(planted(
        desert::agave(0.44),
        [-4.78, 0.42, -1.25],
        id_quat(),
    ));
    parts.push(planted(
        desert::agave(0.44),
        [-4.25, 0.42, -1.22],
        quat_y(1.0),
    ));
    parts.push(desert::drift([1.5, 0.22, 0.85], [8.45, 0.08, -2.5], 1.2));
    parts.extend(desert::set_down(
        desert::saguaro(2.5, &[(0.4, 0.32, 0.72), (3.6, 0.45, 0.90)]),
        [8.55, 0.16, -2.35],
    ));
    parts.push(planted(
        desert::agave(0.44),
        [8.35, 0.24, -3.25],
        quat_y(0.6),
    ));
    parts.push(desert::drift([1.7, 0.18, 0.6], [-8.3, 0.08, 5.6], 0.2));
    parts
}

/// The girl over the pool: a board as tall as the row, with the springboard,
/// the water and a line of bulbs that stay, and the dive in three parts on
/// each of its faces.
fn sign() -> Vec<Generator> {
    const AT: [f32; 3] = [7.7, 5.55, -5.7];
    const DEEP: f32 = 0.20;
    const SIZE: f32 = 2.75;
    let outline = signs::smooth(
        &[
            [-1.75, 1.0],
            [-1.45, 2.35],
            [0.1, 2.72],
            [1.55, 2.2],
            [1.78, 0.4],
            [1.62, -1.55],
            [1.0, -2.45],
            [-0.6, -2.35],
            [-1.55, -1.45],
            [-1.82, -0.2],
        ],
        3,
    );
    let mut pen = Pen::new();
    signs::board(
        &mut pen,
        &outline,
        DEEP,
        [Coat::Dusk, Coat::Dusk, Coat::Mint],
    );
    let mut stays = Pen::new();
    let s = |path: &[[f32; 2]]| signs::sized(path, SIZE, [0.0, 0.12]);
    // The water: an enamel pool with two waves of tube, and her springboard.
    let water = signs::smooth(
        &[
            [-0.30, -0.70],
            [0.16, -0.63],
            [0.54, -0.70],
            [0.42, -0.83],
            [0.08, -0.87],
            [-0.22, -0.81],
        ],
        3,
    );
    stays.sheet(Coat::Paint([0.03, 0.40, 0.42]), &s(&water), 0.006);
    for (y, x) in [(-0.735, -0.02), (-0.79, 0.10)] {
        let wave = signs::flowing(
            &[
                [-0.20, 0.0],
                [-0.10, 0.022],
                [0.0, -0.012],
                [0.10, 0.022],
                [0.20, 0.0],
            ],
            2,
        );
        signs::tube(
            &mut stays,
            Coat::Green,
            &s(&signs::sized(&wave, 1.0, [x, y])),
            0.024,
        );
    }
    stays.sheet(
        Coat::Cherry,
        &s(&[
            [-0.60, -0.180],
            [-0.24, -0.180],
            [-0.24, -0.215],
            [-0.60, -0.215],
        ]),
        0.006,
    );
    signs::tube(
        &mut stays,
        Coat::Pink,
        &s(&[[-0.58, -0.185], [-0.24, -0.185]]),
        0.022,
    );
    signs::tube(
        &mut stays,
        Coat::Pink,
        &s(&[[-0.52, -0.19], [-0.52, -0.42]]),
        0.022,
    );
    // A new moon over her.
    signs::moon().draw(&mut stays, 0.72, [0.95, 1.75], 0.018);
    let rim = signs::spaced(
        &signs::closed(&signs::sized(&outline, 0.93, [0.0, 0.0])),
        37,
    );
    signs::bulbs(&mut stays, Coat::Bulb, &rim[1..], 0.045, 0.05);
    pen.set(&stays, [0.0; 3], id_quat());
    pen.set(&stays, [0.0, 0.0, -DEEP], front());
    let mut frame = pen.part(AT, front());
    frame.audio = fx::neon_buzz();
    let mut parts = vec![frame];
    for turn in 0..3 {
        let mut girl = Pen::new();
        signs::diver(turn).light(&mut girl, SIZE, [0.0, 0.12], 0.026);
        for (far, look) in [(0.0, front()), (DEEP, back())] {
            let part = girl.part([AT[0], AT[1], AT[2] + far], look);
            parts.push(blinking(part, turn, 3, 3.6));
        }
    }
    // Two slim masts carry it.
    for side in [1.0, -1.0] {
        let x = AT[0] + side * 0.85;
        let y = AT[1] - 1.6;
        parts.push(firm(crate::catalogue::items::util::drum(
            0.085,
            y,
            12,
            [x, y / 2.0, AT[2] + 0.10],
            Coat::Cream,
        )));
    }
    let mut feet = Pen::new();
    for (y, r) in [(1.9, 0.30), (2.35, 0.24), (2.75, 0.18)] {
        feet.block(Coat::Mint, [1.7 + r, 0.07, 0.10], [AT[0], y, AT[2] + 0.10]);
    }
    parts.push(feet.here());
    parts.push(firm(worn(
        [2.4, 0.40, 0.75],
        0.12,
        [AT[0], 0.30, AT[2] + 0.10],
        Coat::Concrete,
    )));
    parts
}
