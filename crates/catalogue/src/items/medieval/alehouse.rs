//! Alehouse - a Medieval secondary building one walks into (#2174). A
//! taproom of field stone under a jettied chamber of rose daub and oak, a
//! great sagging roof of straw, and the chimney up its end. Its green door
//! opens for who comes: a fire in the hearth, a long table with its benches,
//! casks behind the bar and somebody to draw from them.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::fx::chimney_smoke;
use crate::items::fx::fire::{Blaze, Fire};
use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, hung, joists, keeper, pane, row, stoop,
};
use crate::items::util::{
    battered, carried, cushion, cylinder_tapered, drum, firm, footing, glow, hoop, id_quat, jitter,
    nest, plus, prim, quat_x, quat_y, quat_z, slab, tipped, turning, turns, windblown, worn,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit_at};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::carpentry::{
    Framing, Roof, along, beam, bracket, casement, corners, finial, framed, lantern, noses, ring,
    shutters,
};
use super::coats::{Coat, FLAME};
use super::fx;
use super::heraldry::{Charge, shield};
use super::stores::{cask, cheese, jug, loaf, round_log};

/// The floor; the taproom's half width and depth over its walls, how thick
/// they are, and the underside of its ceiling.
const FLOOR: f32 = 0.28;
const HALF: [f32; 2] = [4.40, 3.10];
const THICK: f32 = 0.27;
const CEILING: f32 = 3.06;
/// The chamber over it: its half width and depth, its floor and its plate.
const UPPER: [f32; 2] = [4.72, 3.46];
const JETTY: f32 = 3.22;
const PLATE: f32 = 5.40;

/// What is cut out of the front: the door between a small window and a wide
/// one. The sides and the back have a window each.
const DOOR: Opening = Opening::door(-1.15, 1.16, 2.12);
const SMALL: Opening = Opening::window(-3.05, 0.92, [0.95, 2.05]);
const WIDE: Opening = Opening::window(1.85, 2.30, [0.95, 2.05]);
const SIDE: Opening = Opening::window(0.55, 1.10, [0.95, 2.05]);
const BACK: Opening = Opening::window(-1.55, 1.10, [1.05, 2.05]);

pub struct Alehouse;

impl CatalogueEntry for Alehouse {
    fn slug(&self) -> &'static str {
        "alehouse"
    }
    fn name(&self) -> &'static str {
        "Alehouse"
    }
    fn description(&self) -> &'static str {
        "Walk in: a fire in the hearth, benches round a long table and casks behind the bar, under a roof of straw."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.4,
            min_spawn_dist: 24.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A window of small panes one sees through, in its [`Opening`]: an oak frame
/// the depth of the wall, the panes in it, a sill before it.
fn open_casement(hole: &Opening, panes: [u32; 2]) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let at = plus(hole.middle(), [0.0, 0.0, 0.10]);
    vec![
        ring(
            [wide - 0.10, tall - 0.10],
            0.085,
            THICK + 0.10,
            plus(at, [0.0, 0.0, 0.02]),
            Coat::Oak,
        ),
        pane(
            at,
            [wide - 0.09, tall - 0.09],
            Coat::Leaded(panes[0], panes[1]),
        ),
        slab(
            [wide + 0.22, 0.08, 0.20],
            plus(hole.middle(), [0.0, -tall / 2.0 - 0.055, -0.07]),
            Coat::Oak,
        ),
    ]
}

/// The taproom's four walls of field stone, daubed white inside.
fn taproom() -> Vec<Generator> {
    let [x, z] = HALF;
    let tall = CEILING - FLOOR + 0.10;
    let length = |wide: f32, openings: &[Opening]| {
        Wall {
            wide,
            tall,
            thick: THICK,
            openings,
        }
        .of(Coat::FieldStone, Coat::Limed)
    };
    let foot = FLOOR - 0.03;
    let mut front = length(2.0 * x, &[SMALL, DOOR, WIDE]);
    front.extend(open_casement(&SMALL, [3, 4]));
    front.extend(open_casement(&WIDE, [8, 4]));
    for e in [-1.0, 1.0] {
        let post = DOOR.x + e * (DOOR.wide / 2.0 - 0.055);
        front.push(slab(
            [0.15, DOOR.head, THICK + 0.10],
            [post, DOOR.head / 2.0, THICK / 2.0],
            Coat::Oak,
        ));
    }
    front.push(slab(
        [DOOR.wide + 0.42, 0.20, THICK + 0.13],
        [DOOR.x, DOOR.head + 0.03, THICK / 2.0 - 0.005],
        Coat::Oak,
    ));
    let mut parts = carried(front, [0.0, foot, -z], id_quat(), 1.0);

    let mut back = length(2.0 * x, &[BACK]);
    back.extend(open_casement(&BACK, [4, 4]));
    parts.extend(carried(back, [0.0, foot, z], quat_y(PI), 1.0));

    for e in [-1.0, 1.0] {
        let wide = 2.0 * (z - THICK) + 0.02;
        // The hearth's end has no window.
        let side = if e < 0.0 {
            let mut side = length(wide, &[SIDE]);
            side.extend(open_casement(&SIDE, [4, 4]));
            side
        } else {
            length(wide, &[])
        };
        parts.extend(carried(
            side,
            [e * x, foot, 0.0],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    // Dressed stones up the corners.
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            for i in 0..5 {
                // Long and short by turns, and never as deep as the wall.
                let [long, short] = [0.50, 0.21];
                let size = if i % 2 == 0 {
                    [long, 0.42, short]
                } else {
                    [short, 0.42, long]
                };
                parts.push(slab(
                    size,
                    [
                        e * (x + 0.035 - size[0] / 2.0),
                        FLOOR + 0.24 + 0.53 * i as f32,
                        f * (z + 0.035 - size[2] / 2.0),
                    ],
                    Coat::Dressing,
                ));
            }
        }
    }
    parts
}

/// The door: green boards on two long straps, a ring to pull.
fn door() -> Generator {
    let wide = DOOR.wide - 0.26;
    let tall = DOOR.head - 0.10;
    let hinge = [DOOR.x - wide / 2.0, FLOOR + 0.015, -HALF[1] + THICK - 0.05];
    let at = |x: f32, y: f32, z: f32| plus(hinge, [x, y, z]);
    let mut leaf = vec![slab(
        [wide, tall, 0.060],
        at(wide / 2.0, tall / 2.0, 0.0),
        Coat::Green,
    )];
    for y in [0.34, 1.62] {
        leaf.push(slab(
            [wide * 0.86, 0.065, 0.082],
            at(wide * 0.44, y, 0.0),
            Coat::Iron,
        ));
    }
    for z in [-0.05, 0.05] {
        leaf.push(tipped(
            hoop(
                [0.062, 0.012],
                [6, 14],
                at(wide * 0.84, 1.02, z),
                Coat::Iron,
            ),
            quat_x(FRAC_PI_2),
        ));
    }
    hung(hinge, tall, 1.0, Swing::Inward, Coat::Iron, leaf)
}

/// The hearth at the +X end: two piers of stone, an oak beam, a daub breast
/// up to the ceiling, logs burning on the hearthstone, and the stack outside.
fn hearth() -> Vec<Generator> {
    let wall = HALF[0] - THICK;
    let deep = 0.78;
    let x = wall - deep / 2.0;
    let mut parts = vec![
        slab(
            [deep + 0.55, 0.09, 2.36],
            [x - 0.24, FLOOR + 0.03, 0.0],
            Coat::Dressing,
        ),
        slab(
            [0.05, 1.50, 1.50],
            [wall - 0.02, FLOOR + 0.78, 0.0],
            Coat::Dark,
        ),
        firm(slab(
            [deep + 0.10, 0.26, 2.30],
            [x - 0.03, FLOOR + 1.52, 0.0],
            Coat::Oak,
        )),
        firm(battered(
            [deep - 0.06, CEILING - FLOOR - 1.60, 2.04],
            [x + 0.02, FLOOR + 1.62, 0.0],
            [0.0, 0.34],
            0.03,
            Coat::Limed,
        )),
    ];
    for f in [-1.0, 1.0] {
        parts.push(firm(slab(
            [deep, 1.42, 0.36],
            [x, FLOOR + 0.70, f * 0.88],
            Coat::FieldStone,
        )));
    }
    // Logs on the stone, and their fire.
    let bed = [x + 0.08, FLOOR + 0.10, 0.0];
    for (dx, dy, dz, turn) in [
        (-0.10, 0.06, 0.02, 0.10),
        (0.10, 0.06, -0.03, -0.14),
        (0.0, 0.17, 0.0, 0.30),
    ] {
        parts.extend(carried(
            round_log([0.0; 3], [0.62, 0.068], Coat::Bark),
            plus(bed, [dx, dy, dz]),
            quat_y(FRAC_PI_2 + turn),
            1.0,
        ));
    }
    parts.push(
        Fire::of(Blaze::Campfire, 0.62)
            .smokeless()
            .on(0.20)
            .lit(Lamp::Fire { over: 1.6 })
            .crackling(fx::fire_crackle())
            .at(plus(bed, [0.0, 0.20, 0.0]), 0xA1E0),
    );
    for (i, pot) in [-0.58, 0.62].into_iter().enumerate() {
        let on = [x - 0.18, FLOOR + 1.65, pot];
        if i == 1 {
            parts.extend(jug(on, 0.24, Coat::Green));
        } else {
            parts.push(drum(
                0.035,
                0.16,
                8,
                plus(on, [0.0, 0.08, 0.0]),
                Coat::White,
            ));
        }
    }

    // The stack outside, in two stages, up past the ridge.
    let out = HALF[0] + 0.28;
    parts.push(firm(worn(
        [0.98, 3.6, 1.90],
        0.05,
        [out, 1.62, 0.0],
        Coat::FieldStone,
    )));
    parts.push(firm(battered(
        [0.98, 0.70, 1.90],
        [out, 3.38, 0.0],
        [0.10, 0.46],
        0.04,
        Coat::Dressing,
    )));
    parts.push(firm(worn(
        [0.84, 5.9, 0.98],
        0.05,
        [out - 0.02, 6.75, 0.0],
        Coat::FieldStone,
    )));
    parts.push(firm(slab(
        [1.04, 0.15, 1.18],
        [out - 0.02, 9.62, 0.0],
        Coat::Dressing,
    )));
    for dz in [-0.24, 0.24] {
        parts.push(drum(0.15, 0.48, 10, [out - 0.02, 9.92, dz], Coat::Tile));
    }
    parts
}

/// The bar, what is kept behind it, and the shelf of jugs over the casks.
fn bar(joinery: &Joinery) -> Vec<Generator> {
    let mut parts = carried(
        joinery.counter([2.60, 1.06, 0.62]),
        [-2.78, FLOOR, 0.72],
        id_quat(),
        1.0,
    );
    let top = FLOOR + 1.06;
    for (i, x) in row(3, 0.42).enumerate() {
        parts.push(tankard([-2.62 + x, top, 0.66 + 0.05 * jitter(i, 4)]));
    }
    parts.extend(jug([-3.62, top, 0.70], 0.30, Coat::Lapis));
    // Two great casks lying on their stillage against the wall.
    let back = HALF[1] - THICK;
    for z in [back - 0.24, back - 0.72] {
        parts.push(slab(
            [2.70, 0.16, 0.13],
            [-2.72, FLOOR + 0.40, z],
            Coat::Oak,
        ));
    }
    for x in row(3, 1.20) {
        parts.push(slab(
            [0.12, 0.34, 0.66],
            [-2.72 + x, FLOOR + 0.16, back - 0.48],
            Coat::Oak,
        ));
    }
    for x in row(2, 1.20) {
        let lie = quat_x(-FRAC_PI_2);
        parts.extend(carried(
            cask(0.44, 0.92),
            [-2.72 + x, FLOOR + 0.92, back - 0.02],
            lie,
            1.0,
        ));
        parts.push(tipped(
            drum(
                0.028,
                0.16,
                8,
                [-2.72 + x, FLOOR + 0.64, back - 1.00],
                Coat::Bronze,
            ),
            quat_x(FRAC_PI_2),
        ));
    }
    let shelf = FLOOR + 1.74;
    parts.push(slab(
        [2.50, 0.05, 0.26],
        [-2.72, shelf, back - 0.13],
        Coat::Boards(0.18),
    ));
    for (i, x) in row(5, 0.46).enumerate() {
        let on = [-2.72 + x, shelf + 0.025, back - 0.14];
        if i % 2 == 0 {
            parts.extend(jug(
                on,
                0.25,
                [Coat::Ochre, Coat::Green, Coat::Vermilion][i / 2],
            ));
        } else {
            parts.push(tankard(on));
        }
    }
    parts
}

/// A pewter tankard standing on `foot`.
fn tankard(foot: [f32; 3]) -> Generator {
    let at = plus(foot, [0.0, 0.065, 0.0]);
    nest(
        drum(0.045, 0.13, 10, at, Coat::Steel),
        vec![tipped(
            hoop(
                [0.034, 0.010],
                [4, 8],
                plus(at, [0.05, 0.0, 0.0]),
                Coat::Steel,
            ),
            quat_x(FRAC_PI_2),
        )],
    )
}

/// The long table with its benches under the wide window, a small one by the
/// other, the settle that looks into the fire.
fn furniture(joinery: &Joinery) -> Vec<Generator> {
    // With room to go along the wall behind it.
    let long = [1.72, FLOOR, -1.24];
    let mut parts = carried(joinery.table([2.60, 0.77, 0.80]), long, id_quat(), 1.0);
    for (dz, turn) in [(-0.68, PI), (0.68, 0.0)] {
        parts.extend(carried(
            joinery.bench(2.30, 3),
            plus(long, [0.0, 0.0, dz]),
            quat_y(turn),
            1.0,
        ));
    }
    let on = plus(long, [0.0, 0.77, 0.0]);
    parts.extend(loaf(plus(on, [-0.52, 0.07, 0.05]), 0.14));
    parts.push(cheese(plus(on, [0.02, 0.0, -0.10]), 0.17, 0.11));
    parts.extend(jug(plus(on, [0.50, 0.0, 0.08]), 0.28, Coat::Ochre));
    for (dx, dz) in [(-0.92, 0.20), (-0.30, -0.24), (0.30, 0.24), (0.96, -0.18)] {
        parts.push(tankard(plus(on, [dx, 0.0, dz])));
    }

    let small = [-3.05, FLOOR, -1.72];
    parts.push(firm(drum(
        0.44,
        0.06,
        16,
        plus(small, [0.0, 0.73, 0.0]),
        Coat::Boards(0.18),
    )));
    parts.extend(carried(cask(0.27, 0.71), small, quat_y(0.5), 1.0));
    parts.push(tankard(plus(small, [0.12, 0.76, 0.10])));
    for (dx, dz, turn) in [(-0.62, 0.25, 1.95), (0.68, 0.18, -1.83)] {
        parts.extend(carried(
            stool(joinery),
            plus(small, [dx, 0.0, dz]),
            quat_y(turn + PI),
            1.0,
        ));
    }

    // Before the fire, its back to the back wall.
    parts.extend(carried(
        joinery.settle(1.60, 2),
        [1.72, FLOOR, 1.50],
        quat_y(-0.98),
        1.0,
    ));
    parts
}

/// A three-legged stool.
fn stool(joinery: &Joinery) -> Vec<Generator> {
    let mut parts = vec![firm(drum(
        0.19,
        0.05,
        14,
        [0.0, 0.435, 0.0],
        joinery.board.clone(),
    ))];
    for (_, turn) in turns(3) {
        let [c, s] = [turn.cos(), turn.sin()];
        parts.push(beam(
            [0.17 * c, 0.0, 0.17 * s],
            [0.09 * c, 0.42, 0.09 * s],
            [0.045, 0.045],
            Coat::Oak,
        ));
    }
    parts.push(crate::items::util::seat([0.0, 0.46, 0.0], 1));
    parts
}

/// A cartwheel on a chain with four candles on its rim.
fn wheel(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        hoop([0.56, 0.045], [6, 24], at, Coat::Oak),
        drum(0.10, 0.12, 10, at, Coat::Oak),
    ];
    for i in 0..3 {
        let turn = quat_y(PI * i as f32 / 3.0);
        parts.push(tipped(slab([1.10, 0.045, 0.06], at, Coat::Oak), turn));
    }
    parts.push(drum(
        0.014,
        CEILING - at[1],
        5,
        [at[0], (CEILING + at[1]) / 2.0, at[2]],
        Coat::Iron,
    ));
    for (i, turn) in turns(4) {
        let on = plus(at, [0.56 * turn.cos(), 0.04, 0.56 * turn.sin()]);
        parts.push(drum(
            0.024,
            0.11,
            6,
            plus(on, [0.0, 0.055, 0.0]),
            Coat::White,
        ));
        let flame = cushion(
            [0.014, 0.034, 0.014],
            [1.0; 2],
            [5, 6],
            plus(on, [0.0, 0.145, 0.0]),
            glow(FLAME, 5.0),
        );
        // One light stands for all four.
        parts.push(if i == 0 {
            lit_at(
                flame,
                Lamp::Flame { over: 2.0 },
                plus(at, [0.0, -0.10, 0.0]),
            )
        } else {
            flame
        });
    }
    parts
}

/// The chamber upstairs: oak and rose daub, casements lit from dusk.
fn chamber() -> Vec<Generator> {
    let [x, z] = UPPER;
    let tall = PLATE - JETTY;
    let long = Framing {
        wide: 2.0 * x,
        tall,
        member: 0.17,
        posts: &[-3.05, -1.45, 0.0, 1.45, 3.05],
        rails: &[0.74],
        knees: &[
            ([-x + 0.12, tall - 0.12], [1.0, -1.0], 1.30),
            ([x - 0.12, tall - 0.12], [-1.0, -1.0], 1.30),
            ([-0.08, 0.10], [-1.0, 1.0], 0.56),
            ([0.08, 0.10], [1.0, 1.0], 0.56),
        ],
    };
    let mut parts = Vec::new();
    for turn in [0.0, PI] {
        let mut wall = framed(&long, Coat::Rose, Coat::Oak);
        for cx in [-2.25, 2.25] {
            let at = [cx, 1.38, 0.0];
            wall.extend(casement(at, [0.72, 0.94], [3, 4]));
            if turn == 0.0 {
                wall.extend(shutters(at, [0.58, 0.94], Coat::Green));
            }
        }
        let out = if turn == 0.0 { -z } else { z };
        parts.extend(carried(wall, [0.0, JETTY, out], quat_y(turn), 1.0));
    }
    let end = Framing {
        wide: 2.0 * z,
        tall,
        member: 0.17,
        posts: &[-1.15, 1.15],
        rails: &[0.74],
        knees: &[
            ([-z + 0.12, 0.10], [1.0, 1.0], 1.05),
            ([z - 0.12, 0.10], [-1.0, 1.0], 1.05),
        ],
    };
    for e in [-1.0, 1.0] {
        let mut side = framed(&end, Coat::Rose, Coat::Oak);
        if e < 0.0 {
            side.extend(casement([0.0, 1.38, 0.0], [1.0, 0.94], [4, 4]));
        }
        parts.extend(carried(
            side,
            [e * x, JETTY, 0.0],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts.extend(corners(
        [0.0, JETTY - 0.08, 0.0],
        [x, z],
        tall + 0.08,
        0.25,
        Coat::Oak,
    ));
    parts
}

/// The roof of straw over it, with its gables.
fn roof() -> Vec<Generator> {
    let [x, z] = UPPER;
    let roof = Roof {
        at: [0.0; 3],
        long: 2.0 * x + 1.10,
        run: 4.20,
        rise: 4.10,
        sag: 0.24,
        thick: 0.30,
    }
    .on_walls(z, PLATE);
    let mut parts = roof.slopes(Coat::Thatch, true);
    parts.push(roof.ridge(0.24, Coat::Thatch));
    parts.extend(roof.barges(Coat::Oak));
    for e in [-1.0, 1.0] {
        parts.extend(roof.gable_end(e, 0.50, [z, PLATE - 0.02], Coat::Rose, Coat::Oak));
        let tip = e * (roof.long / 2.0 + 0.03);
        if e < 0.0 {
            parts.push(finial(
                [tip, roof.ridge_at(tip) + 0.20, 0.0],
                0.72,
                Coat::Gold,
            ));
        }
    }
    parts
}

/// A gilded tankard with its foam, the sign of the house, swinging on its
/// iron.
fn sign() -> Vec<Generator> {
    let root = [0.30, JETTY + 0.72, -UPPER[1] - 0.05];
    let tip = plus(root, [0.0, 0.0, -1.15]);
    let mut parts = bracket(root, tip);
    let hang = plus(root, [0.0, -0.02, -0.72]);
    let at = |x: f32, y: f32, z: f32| plus(hang, [x, y, z]);
    parts.push(turning(
        drum(0.030, 0.05, 8, hang, Coat::Iron),
        [0.0, 0.0, 1.0],
        windblown(9.0),
        vec![
            drum(0.014, 0.18, 5, at(0.0, -0.10, 0.0), Coat::Iron),
            prim(
                cylinder_tapered(0.25, 0.56, 14, 0.16, Coat::Gold.into()),
                at(0.0, -0.58, 0.0),
                id_quat(),
            ),
            drum(0.262, 0.07, 14, at(0.0, -0.84, 0.0), Coat::Oak),
            cushion(
                [0.24, 0.13, 0.24],
                [1.0; 2],
                [7, 14],
                at(0.0, -0.29, 0.0),
                Coat::White,
            ),
            tipped(
                hoop([0.17, 0.035], [6, 16], at(0.0, -0.58, 0.26), Coat::Gold),
                quat_z(FRAC_PI_2),
            ),
        ],
    ));
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let size = [10.2, 8.2];
    let floor = firm(worn(
        [size[0], FLOOR + 0.05, size[1]],
        0.06,
        [0.0, (FLOOR - 0.05) / 2.0, 0.0],
        Coat::Paving,
    ));
    let joinery = Joinery {
        board: Coat::Boards(0.18).into(),
        leg: Coat::Oak.into(),
        pad: Some(Coat::RedCloth.into()),
    };
    let mut parts = vec![
        footing(size[0], size[1], [0.0, 0.0], 7.5),
        // The boards of the chamber are the taproom's ceiling.
        firm(slab(
            [
                2.0 * UPPER[0] - 0.12,
                JETTY - CEILING,
                2.0 * UPPER[1] - 0.12,
            ],
            [0.0, (JETTY + CEILING) / 2.0, 0.0],
            Coat::Boards(0.22),
        )),
        // Rushes on the floor.
        slab(
            [2.0 * (x - THICK), 0.02, 2.0 * (z - THICK)],
            [0.0, FLOOR + 0.004, 0.0],
            Coat::Hay,
        ),
    ];
    parts.extend(carried(
        stoop(FLOOR, 2.2, Coat::Dressing),
        [DOOR.x, 0.0, -size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(taproom());
    parts.push(door());
    parts.extend(burning(hearth()));
    parts.extend(bar(&joinery));
    parts.extend(furniture(&joinery));
    parts.extend(joists(
        along(5, 7.0),
        CEILING,
        [-z + THICK - 0.02, z - THICK + 0.02],
        [0.17, 0.19],
        Coat::Oak,
    ));
    parts.extend(noses(
        &along(7, 2.0 * UPPER[0] - 0.7),
        CEILING + 0.02,
        -UPPER[1] + 0.02,
        0.19,
    ));
    parts.extend(burning(wheel([0.95, FLOOR + 2.22, -0.30])));
    parts.extend(burning(lantern([-3.45, CEILING, 0.95], 0.16, 1.9)));
    parts.push(keeper(
        [-2.60, FLOOR, 1.35],
        1.0,
        ThemeArchetype::Medieval,
        0xA1E,
    ));
    parts.extend(shield(
        [-0.35, FLOOR + 1.72, z - THICK - 0.02],
        0.86,
        Coat::Lapis,
        (Charge::Lily, Coat::Gold),
    ));
    parts.extend(chamber());
    parts.extend(roof());
    parts.extend(sign());
    parts.push(chimney_smoke([HALF[0] + 0.26, 10.2, 0.0], 0xA1E5));

    // By the door: a bench in the sun, a cask with a jug, a lantern.
    parts.extend(carried(
        joinery.bench(1.70, 2),
        [1.85, FLOOR, -z - 0.34],
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        cask(0.34, 0.90),
        [-2.22, FLOOR, -z - 0.46],
        quat_y(0.8),
        1.0,
    ));
    parts.extend(bracket(
        [-0.28, FLOOR + 2.42, -z - 0.02],
        [-0.28, FLOOR + 2.46, -z - 0.30],
    ));
    parts.extend(lantern([-0.28, FLOOR + 2.44, -z - 0.28], 0.05, 2.0));
    nest(floor, bind_tight(parts))
}
