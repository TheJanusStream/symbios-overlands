//! Cider house - the small house of the farm one walks into (#2174). Walls of
//! fieldstone under a roof that comes down low behind, a boarded gable over
//! the door with a flower of the folk's on it, a wooden apple for a sign. In
//! it stands the oak press with the juice running out of it, rings of apple
//! dry on lines between the beams, the casks lie in a heap behind the
//! counter, and two settles keep the draught off a small fire.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::fx::fire::{Blaze, Fire};
use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, housed, hung, keeper, pane, ringed, row, stoop,
};
use crate::items::solarpunk::plants::{Garden, Plant};
use crate::items::util::{
    boss, carried, cuboid_tapered, cuboid_tapered_xz, drum, finish, firm, footing, id_quat, jitter,
    limb, plus, prim, quat_x, quat_y, quat_z, slab, tipped, turning, turns, windblown, window_card,
    worn,
};
use crate::making::light::Lamp;
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::beasts::{Goose, cat, goose, hen};
use super::carpentry::{Roof, arm, lantern, rod, rods, stood};
use super::coats::{CEDAR, Coat, GREY, INDIGO, RED};
use super::fx;
use super::quilts::{Block, Figure, Hex, cutout};
use super::yard::{barrow, basket, cartwheel, heaped, pail};

/// The floor over the ground, half the house's width, its two long walls and
/// how thick they are.
const FLOOR: f32 = 0.30;
const SIDE: f32 = 3.65;
const FRONT: f32 = -2.75;
const BACK: f32 = 2.95;
const THICK: f32 = 0.30;
const INNER: f32 = SIDE - THICK;
/// The ridge lies over the front of the room: its place on Z, its height, and
/// how steep the roof falls before it and behind it, and how far.
const RIDGE: [f32; 2] = [-0.55, 5.25];
const FALL: [f32; 2] = [0.944, 0.747];
const EAVE: [f32; 2] = [-3.25, 3.38];
/// How far the roof stands out past the end walls.
const VERGE: f32 = 0.28;
/// The ceiling's boards, and the underside of the beams.
const CEILING: f32 = FLOOR + 2.75;
const BEAM: f32 = CEILING - 0.20;
const BEAMS: [f32; 3] = [-1.12, 0.20, 1.52];
/// The foot of the boarded gable over the door.
const DORMER: f32 = 3.21;

const DOOR: Opening = Opening::door(0.0, 1.34, 2.24);
const LIGHTS: [Opening; 2] = [
    Opening::window(-2.12, 0.96, [0.95, 1.86]),
    Opening::window(2.12, 0.96, [0.95, 1.86]),
];
/// Each as one sees it who stands before its own wall.
const BEHIND: Opening = Opening::window(1.15, 0.92, [1.12, 1.86]);
const EAST: Opening = Opening::window(-1.45, 0.92, [0.98, 1.86]);

/// Where the press, the fire and the table are.
const PRESS: [f32; 3] = [0.35, FLOOR, 1.92];
const HEARTH: f32 = 0.12;
const TABLE: [f32; 3] = [2.08, FLOOR, -0.98];

pub struct CiderHouse;

impl CatalogueEntry for CiderHouse {
    fn slug(&self) -> &'static str {
        "cider_house"
    }
    fn name(&self) -> &'static str {
        "Cider House"
    }
    fn description(&self) -> &'static str {
        "Walk in: an oak press running with juice, apple rings drying from the beams, casks, and settles by a small fire."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::FARM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 22.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// What only this house is finished in: pressed juice, the staves of a cask
/// and their heads, pine scrubbed white, lime on the walls, dried apple.
fn juice() -> SovereignMaterialSettings {
    finish([0.760, 0.380, 0.020], 0.95, 0.0)
}
fn stave() -> SovereignMaterialSettings {
    finish([0.370, 0.205, 0.095], 0.75, 0.0)
}
fn head() -> SovereignMaterialSettings {
    finish([0.560, 0.370, 0.190], 0.8, 0.0)
}
/// The press's oak, paler than the house's where hands and water go over it.
fn oak() -> SovereignMaterialSettings {
    finish([0.430, 0.250, 0.115], 0.7, 0.0)
}
fn pine() -> SovereignMaterialSettings {
    finish([0.540, 0.375, 0.215], 0.85, 0.0)
}
fn lime() -> SovereignMaterialSettings {
    finish([0.760, 0.680, 0.530], 0.95, 0.0)
}
fn dried() -> SovereignMaterialSettings {
    finish([0.800, 0.600, 0.330], 0.9, 0.0)
}

/// How high the roof's underside is over `z`.
fn under(z: f32) -> f32 {
    RIDGE[1] - (z - RIDGE[0]).abs() * FALL[usize::from(z > RIDGE[0])]
}

// ---------------------------------------------------------------------------
// The shell
// ---------------------------------------------------------------------------

/// A board on the roof's front (`e` -1) or back (1): from where to where down
/// the slope and along X, and how far its two faces lie over the roof's
/// underside.
fn sloped(
    e: f32,
    down: [f32; 2],
    [x0, x1]: [f32; 2],
    off: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let pitch = FALL[usize::from(e > 0.0)].atan();
    let (s, c) = pitch.sin_cos();
    let (run, out) = ((down[0] + down[1]) / 2.0, (off[0] + off[1]) / 2.0);
    let at = [
        (x0 + x1) / 2.0,
        RIDGE[1] - run * s + out * c,
        RIDGE[0] + e * (run * c + out * s),
    ];
    let size = [x1 - x0, off[1] - off[0], down[1] - down[0]];
    tipped(slab(size, at, coat), quat_x(e * pitch))
}

/// The roof: shakes on boards, white boards up its ends, the small gable over
/// the door with its flower.
fn roof() -> Vec<Generator> {
    let out = SIDE + VERGE;
    let mut parts = Vec::new();
    for (i, e) in [-1.0f32, 1.0].into_iter().enumerate() {
        let long = (EAVE[i] - RIDGE[0]).abs() / FALL[i].atan().cos();
        let wide = out - 0.004 * i as f32;
        parts.push(firm(sloped(
            e,
            [0.0, long - 0.05],
            [-wide + 0.07, wide - 0.07],
            [0.0, 0.07],
            Coat::Boards(GREY, 0.22),
        )));
        parts.push(firm(sloped(
            e,
            [-0.08, long],
            [-wide, wide],
            [0.055, 0.17],
            Coat::Shakes(CEDAR),
        )));
        for f in [-1.0, 1.0] {
            let x = f * (wide - 0.045);
            parts.push(sloped(
                e,
                [0.03, long + 0.01],
                [x - 0.03, x + 0.03],
                [-0.13, 0.10],
                Coat::Milk,
            ));
        }
        parts.push(slab(
            [2.0 * wide - 0.16, 0.15, 0.05],
            [0.0, under(EAVE[i]) - 0.01, EAVE[i] - e * 0.03],
            Coat::Milk,
        ));
    }
    parts.push(firm(slab(
        [2.0 * out + 0.05, 0.12, 0.34],
        [0.0, RIDGE[1] + 0.185, RIDGE[0]],
        Coat::Milk,
    )));
    // The gable over the door; the rest of it is under the great roof.
    let small = Roof {
        line: &[[0.0, 1.56], [1.04, 0.26], [1.36, 0.07]],
        long: 1.60,
        out: 0.30,
        tiles: Coat::Shakes(CEDAR),
        trim: Coat::Milk,
    };
    let at = [0.0, DORMER, FRONT + 0.80];
    parts.push(small.of(at));
    let [face, _] = small.gables(at, 1.06, 0.14, Coat::Upright(INDIGO));
    parts.extend(face);
    parts.push(slab(
        [2.24, 0.13, 0.09],
        [0.0, DORMER + 0.02, FRONT - 0.03],
        Coat::Milk,
    ));
    parts.extend(Hex::Rosette.sign(
        0.46,
        [0.0, DORMER + 0.66, FRONT - 0.035],
        [Coat::Milk, Coat::Red],
        [Coat::Gold, Coat::Milk, Coat::Gold],
    ));
    parts
}

/// A window in its [`Opening`]: a white frame as deep as the wall, panes one
/// sees through, and red shutters folded back with a heart in each.
fn open_window(hole: &Opening, shutters: bool) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let at = plus(hole.middle(), [0.0, 0.0, THICK / 2.0 - 0.01]);
    let mut parts = vec![pane(
        plus(at, [0.0, 0.0, -0.04]),
        [wide - 0.06, tall - 0.06],
        window_card([0.80, 0.70, 0.50], 2, 2, 0.10, 0.05),
    )];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.11, tall + 0.10, THICK + 0.10],
            plus(at, [e * (wide / 2.0 + 0.010), 0.0, 0.0]),
            Coat::Milk,
        ));
        parts.push(slab(
            [wide + 0.26, 0.11, THICK + if e < 0.0 { 0.22 } else { 0.14 }],
            plus(at, [0.0, e * (tall / 2.0 + 0.010), 0.0]),
            Coat::Milk,
        ));
        if shutters {
            let x = e * (wide / 2.0 + 0.07 + 0.205);
            let out = plus(hole.middle(), [x, 0.0, -0.03]);
            parts.push(slab([0.40, tall + 0.04, 0.05], out, Coat::Red));
            for y in [-0.33, 0.33] {
                parts.push(slab(
                    [0.385, 0.07, 0.03],
                    plus(out, [0.0, y, -0.03]),
                    Coat::Red,
                ));
            }
            parts.push(Figure::Heart.cut([0.19, 0.19], plus(out, [0.0, 0.03, -0.032]), Coat::Milk));
        }
    }
    parts
}

/// Fieldstone outside and lime within; boards over the end walls to the
/// ridge, and behind the press.
fn walls() -> Vec<Generator> {
    let foot = FLOOR - 0.03;
    let long = BACK - FRONT;
    let mid = (FRONT + BACK) / 2.0;
    let mut parts = Vec::new();
    // The front's head lies in the roof's boards.
    let front = [LIGHTS[0], DOOR, LIGHTS[1]];
    let mut wall = Wall {
        wide: 2.0 * SIDE,
        tall: 2.92,
        thick: THICK,
        openings: &front,
    }
    .lined(Coat::Fieldstone, lime());
    for hole in &LIGHTS {
        wall.extend(open_window(hole, true));
    }
    parts.extend(carried(wall, [0.0, foot, FRONT], id_quat(), 1.0));
    let mut wall = Wall {
        wide: 2.0 * SIDE,
        tall: 2.38,
        thick: THICK - 0.02,
        openings: &[BEHIND],
    }
    .lined(Coat::Fieldstone, Coat::OnEnd([0.420, 0.270, 0.150], 0.19));
    wall.extend(open_window(&BEHIND, true));
    parts.extend(carried(wall, [0.0, foot, BACK], quat_y(PI), 1.0));
    for e in [-1.0f32, 1.0] {
        let holes: &[Opening] = if e > 0.0 { &[EAST] } else { &[] };
        let mut wall = Wall {
            wide: long - 2.0 * THICK + 0.01,
            tall: 2.35,
            thick: THICK,
            openings: holes,
        }
        .lined(Coat::Fieldstone, lime());
        for hole in holes {
            wall.extend(open_window(hole, true));
        }
        parts.extend(carried(
            wall,
            [e * SIDE, foot, mid],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
        // Over it: lime up to the ceiling within, boards without.
        let x = e * (SIDE - 0.155);
        for (z0, z1, top) in [(FRONT + 0.05, 2.32, 3.12), (2.32, BACK - 0.05, 2.98)] {
            parts.push(firm(slab(
                [0.27, top - 2.60, z1 - z0],
                [x, (top + 2.60) / 2.0, (z0 + z1) / 2.0],
                lime(),
            )));
        }
        // A sheet's X runs to the right of who reads it.
        let outline: Vec<[f32; 2]> = [
            [FRONT + 0.01, 2.56],
            [BACK - 0.01, 2.56],
            [BACK - 0.01, under(BACK) + 0.05],
            [RIDGE[0], RIDGE[1] + 0.04],
            [FRONT + 0.01, under(FRONT) + 0.05],
        ]
        .map(|[z, y]| [-e * z, y])
        .to_vec();
        parts.extend(stood(
            vec![cutout(&outline, [0.0; 3], Coat::Upright(INDIGO))],
            [e * (SIDE + 0.015), 0.0, 0.0],
            -e * 90.0,
        ));
        parts.push(slab(
            [0.10, 0.14, long + 0.06],
            [e * (SIDE + 0.005), 2.62, mid],
            Coat::Milk,
        ));
    }
    // A star in the end that has no chimney.
    parts.extend(stood(
        Block::EightStar.board(
            0.52,
            [0.0; 3],
            [Coat::Milk, Coat::Gold],
            [Coat::Red, Coat::Milk, Coat::Indigo],
        ),
        [SIDE + 0.01, 3.62, RIDGE[0] + 0.15],
        -90.0,
    ));
    parts
}

/// The chimney up the end wall.
fn chimney() -> Vec<Generator> {
    let x = -SIDE - 0.24;
    let stone = || SovereignMaterialSettings::from(Coat::Fieldstone);
    let mut parts = vec![
        firm(slab([0.62, 2.42, 1.56], [x, 1.19, HEARTH], stone())),
        firm(prim(
            cuboid_tapered_xz([0.62, 0.62, 1.56], [0.10, 0.44], stone()),
            [x, 2.70, HEARTH],
            id_quat(),
        )),
        firm(slab([0.55, 3.05, 0.86], [x, 4.45, HEARTH], stone())),
        slab([0.70, 0.11, 1.02], [x, 5.97, HEARTH], Coat::PaleStone),
    ];
    for e in [-1.0, 1.0] {
        parts.push(rod(
            [x, 5.98, HEARTH + e * 0.21],
            [x, 6.34, HEARTH + e * 0.21],
            [0.13, 0.105],
            Coat::Orange,
        ));
    }
    parts.push(fx::chimney_smoke([x, 6.42, HEARTH], 0xC1DE));
    parts
}

/// The door: crossed boards in red and white with a heart, in a white frame,
/// the lamp on one side of it and the apple on the other.
fn entrance() -> Vec<Generator> {
    let head = FLOOR + DOOR.head;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.15, DOOR.head + 0.02, THICK + 0.14],
            [
                e * (DOOR.wide / 2.0 + 0.005),
                FLOOR + DOOR.head / 2.0,
                FRONT + THICK / 2.0,
            ],
            Coat::Milk,
        )));
    }
    parts.push(slab(
        [DOOR.wide + 0.34, 0.20, THICK + 0.18],
        [0.0, head + 0.06, FRONT + THICK / 2.0],
        Coat::Milk,
    ));
    parts.push(slab(
        [DOOR.wide + 0.10, 0.045, THICK + 0.24],
        [0.0, FLOOR + 0.012, FRONT + 0.10],
        Coat::PaleStone,
    ));
    let [wide, tall] = [1.16, DOOR.head - 0.07];
    let z = FRONT + 0.14;
    let on = |x: f32, y: f32, z_out: f32| [x, FLOOR + 0.04 + y, z + z_out];
    let mut leaf = vec![slab(
        [wide, tall, 0.05],
        on(0.0, tall / 2.0, 0.0),
        Coat::Upright(RED),
    )];
    for side in [-1.0f32, 1.0] {
        for e in [-1.0, 1.0] {
            leaf.push(slab(
                [0.11, tall - 0.01, 0.03],
                on(e * (wide / 2.0 - 0.06), tall / 2.0, side * 0.034),
                Coat::Milk,
            ));
        }
        for y in [0.064, 0.98, tall - 0.064] {
            leaf.push(slab(
                [wide - 0.018, 0.11, 0.034],
                on(0.0, y, side * 0.036),
                Coat::Milk,
            ));
        }
        for (e, thick) in [(-1.0f32, 0.020), (1.0, 0.026)] {
            let lean = (0.80f32).atan2(0.92);
            leaf.push(tipped(
                slab(
                    [1.18, 0.085, thick],
                    on(0.0, 0.52, side * 0.032),
                    Coat::Milk,
                ),
                quat_z(e * lean),
            ));
        }
        leaf.push(boss(
            [0.035; 3],
            [6, 10],
            on(wide / 2.0 - 0.07, 1.10, side * 0.075),
            Coat::Copper,
        ));
    }
    leaf.push(Figure::Heart.cut([0.30, 0.30], on(0.0, 1.42, -0.033), Coat::Gold));
    parts.push(hung(
        [-wide / 2.0 - 0.012, FLOOR + 0.04, z],
        tall,
        1.0,
        Swing::Inward,
        Coat::Iron,
        leaf,
    ));
    // The lamp.
    let hook = [0.94, 2.48, FRONT - 0.40];
    parts.extend(arm(
        [0.94, 2.48, FRONT + 0.02],
        plus(hook, [0.0, 0.0, -0.03]),
    ));
    parts.extend(lantern(hook, 0.03, Some(1.9)));
    // The apple.
    // Out from under the eave, where the sun finds it.
    let hook = [-0.94, 2.52, FRONT - 0.80];
    parts.extend(arm(
        [-0.94, 2.52, FRONT + 0.02],
        plus(hook, [0.0, 0.0, -0.04]),
    ));
    parts.push(apple_sign(hook));
    parts
}

/// A wooden apple as big as a pumpkin that swings from `hook`.
fn apple_sign(hook: [f32; 3]) -> Generator {
    let on = |x: f32, y: f32| plus(hook, [x, y, 0.0]);
    let paint = finish([0.640, 0.045, 0.020], 0.45, 0.0);
    let mut apple = vec![
        rod(on(0.0, 0.0), on(0.0, -0.16), [0.010; 2], Coat::Iron),
        rod(on(0.0, -0.13), on(0.03, -0.26), [0.022, 0.016], Coat::Oak),
        boss(
            [0.165, 0.185, 0.17],
            [10, 16],
            on(-0.055, -0.41),
            paint.clone(),
        ),
        boss(
            [0.165, 0.185, 0.17],
            [10, 16],
            on(0.055, -0.41),
            paint.clone(),
        ),
    ];
    for e in [-1.0f32, 1.0] {
        apple.push(tipped(
            boss(
                [0.115, 0.014, 0.05],
                [5, 10],
                on(e * 0.12, -0.185),
                Coat::Leaf,
            ),
            quat_z(e * 0.42),
        ));
    }
    turning(
        drum(0.014, 0.05, 6, hook, Coat::Iron),
        [1.0, 0.0, 0.0],
        windblown(8.0),
        apple,
    )
}

// ---------------------------------------------------------------------------
// The room
// ---------------------------------------------------------------------------

/// The floor, the ceiling on its beams, indigo boards along the walls, and
/// the apple rings on their lines.
fn room() -> Vec<Generator> {
    let front = FRONT + THICK;
    let back = BACK - THICK + 0.02;
    let mut parts = vec![
        slab(
            [2.0 * INNER + 0.02, 0.04, back - front + 0.02],
            [0.0, FLOOR, (front + back) / 2.0],
            Coat::Boards([0.390, 0.270, 0.165], 0.24),
        ),
        firm(slab(
            [2.0 * INNER + 0.04, 0.05, 2.45 - front],
            [0.0, CEILING + 0.025, (front + 2.43) / 2.0],
            Coat::Boards([0.520, 0.380, 0.230], 0.20),
        )),
    ];
    for z in BEAMS {
        parts.push(slab(
            [2.0 * INNER + 0.06, 0.22, 0.18],
            [0.0, BEAM + 0.11, z],
            oak(),
        ));
    }
    // Boards as high as the sills, and the rail on them.
    let [a, b] = [DOOR.wide / 2.0 + 0.09, INNER];
    for e in [-1.0f32, 1.0] {
        let x = e * (a + b) / 2.0;
        parts.push(slab(
            [b - a, 0.80, 0.03],
            [x, FLOOR + 0.40, front + 0.010],
            Coat::Upright(INDIGO),
        ));
        parts.push(slab(
            [b - a, 0.06, 0.06],
            [x, FLOOR + 0.82, front + 0.012],
            Coat::Milk,
        ));
    }
    for (e, z0, z1) in [
        (1.0f32, front, back),
        (-1.0, front, HEARTH - 0.80),
        (-1.0, HEARTH + 0.80, back),
    ] {
        let (long, z) = (z1 - z0, (z0 + z1) / 2.0);
        parts.push(slab(
            [0.03, 0.80, long],
            [e * (INNER - 0.010), FLOOR + 0.40, z],
            Coat::Upright(INDIGO),
        ));
        parts.push(slab(
            [0.06, 0.066, long],
            [e * (INNER - 0.012), FLOOR + 0.82, z],
            Coat::Milk,
        ));
    }
    parts.extend(drying());
    parts
}

/// Rings of apple on lines from beam to beam, a little slack.
fn drying() -> Vec<Generator> {
    const RINGS: usize = 9;
    let mut parts = Vec::new();
    let bays = [
        (0, [-2.55, -1.55, -0.50, 0.50, 1.35, 2.85]),
        (1, [-2.75, -1.75, -0.95, -0.15, 1.75, 2.75]),
    ];
    for (bay, lines) in bays {
        let [z0, z1] = [BEAMS[bay] + 0.09, BEAMS[bay + 1] - 0.09];
        for (k, x) in lines.into_iter().enumerate() {
            let deep = 0.13 + 0.03 * jitter(k + 10 * bay, 5);
            let on = |t: f32| {
                [
                    x,
                    BEAM + 0.09 - deep * 4.0 * t * (1.0 - t),
                    z0 + (z1 - z0) * t,
                ]
            };
            for i in 0..4 {
                parts.push(rod(
                    on(i as f32 / 4.0),
                    on((i + 1) as f32 / 4.0),
                    [0.0105; 2],
                    Coat::Linen,
                ));
            }
            for i in 0..RINGS {
                let t = (i as f32 + 1.0) / (RINGS as f32 + 1.0);
                let [x, y, z] = plus(on(t), [0.0, -0.030, 0.03 * jitter(i, k)]);
                let r = 0.056 + 0.008 * jitter(i + 7 * k, 3);
                parts.push(limb(
                    &[[x, y, z - 0.013, r], [x, y, z + 0.013, r]],
                    [10, 2],
                    dried(),
                ));
                // The skin left on.
                parts.push(rod(
                    [x, y, z - 0.0085],
                    [x, y, z + 0.0085],
                    [r + 0.006; 2],
                    Coat::Red,
                ));
            }
        }
    }
    parts
}

/// The press: two oak cheeks and a head, the screw with its bar, the slatted
/// cheese of apples, and the juice that runs from the tray to the tub.
fn press() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([1.72, 0.26, 0.50], [0.0, 0.43, 0.0], oak())),
        firm(limb(
            &[[0.0, 0.555, 0.0, 0.52], [0.0, 0.66, 0.0, 0.55]],
            [20, 2],
            stave(),
        )),
        limb(
            &[[0.0, 0.62, 0.0, 0.50], [0.0, 0.664, 0.0, 0.50]],
            [20, 2],
            juice(),
        ),
        // The head, painted.
        firm(slab([1.84, 0.34, 0.34], [0.0, 2.20, 0.0], Coat::Indigo)),
        slab([1.90, 0.05, 0.40], [0.0, 2.38, 0.0], Coat::Gold),
        slab([1.90, 0.05, 0.40], [0.0, 2.02, 0.0], Coat::Gold),
        // Apples, chopped and squeezed, and the block that bears on them.
        limb(
            &[[0.0, 0.66, 0.0, 0.335], [0.0, 1.20, 0.0, 0.335]],
            [14, 2],
            finish([0.420, 0.205, 0.060], 0.9, 0.0),
        ),
        limb(
            &[[0.0, 1.20, 0.0, 0.325], [0.0, 1.27, 0.0, 0.325]],
            [14, 2],
            pine(),
        ),
        slab([0.56, 0.11, 0.20], [0.0, 1.325, 0.0], oak()),
        slab([0.24, 0.11, 0.30], [0.0, 1.43, 0.0], oak()),
        // The screw.
        limb(
            &[[0.0, 1.45, 0.0, 0.062], [0.0, 2.60, 0.0, 0.062]],
            [10, 2],
            pine(),
        ),
        limb(
            &[[0.0, 1.48, 0.0, 0.115], [0.0, 1.68, 0.0, 0.115]],
            [10, 2],
            oak(),
        ),
        limb(
            &[[-0.66, 1.58, -0.36, 0.030], [0.66, 1.58, 0.36, 0.030]],
            [8, 2],
            oak(),
        ),
    ];
    for i in 0..14 {
        let y = 1.72 + 0.062 * i as f32;
        if !(1.98..2.42).contains(&y) {
            parts.push(limb(
                &[[0.0, y, 0.0, 0.082], [0.0, y + 0.026, 0.0, 0.082]],
                [10, 2],
                pine(),
            ));
        }
    }
    for e in [-1.0f32, 1.0] {
        parts.push(firm(slab(
            [0.34, 0.31, 0.72],
            [e * 0.66, 0.155, 0.0],
            oak(),
        )));
        parts.push(firm(slab([0.20, 1.56, 0.28], [e * 0.72, 1.30, 0.0], oak())));
        parts.push(Figure::Tulip.cut([0.19, 0.25], [e * 0.58, 2.075, -0.176], Coat::Gold));
        parts.push(tipped(
            slab([0.42, 0.10, 0.16], [e * 0.53, 1.87, 0.0], oak()),
            quat_z(-e * 0.80),
        ));
    }
    parts.push(Figure::Heart.cut([0.24, 0.24], [0.0, 2.08, -0.176], Coat::Red));
    // Slats with the light between them, and two hoops.
    for (_, turn) in turns(20) {
        let (s, c) = turn.sin_cos();
        parts.push(tipped(
            slab([0.082, 0.60, 0.024], [0.375 * s, 0.965, 0.375 * c], pine()),
            quat_y(turn),
        ));
    }
    for y in [0.78, 1.15] {
        for (_, turn) in turns(20) {
            let (s, c) = turn.sin_cos();
            parts.push(tipped(
                slab([0.128, 0.035, 0.012], [0.393 * s, y, 0.393 * c], Coat::Iron),
                quat_y(turn),
            ));
        }
    }
    // The lip, the juice, the tub.
    parts.push(slab([0.16, 0.045, 0.26], [0.0, 0.60, -0.62], Coat::Oak));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.03, 0.09, 0.262],
            [e * 0.08, 0.625, -0.62],
            Coat::Oak,
        ));
    }
    parts.push(slab([0.12, 0.02, 0.27], [0.0, 0.630, -0.622], juice()));
    parts.push(limb(
        &[
            [0.0, 0.630, -0.735, 0.030],
            [0.0, 0.600, -0.785, 0.026],
            [0.0, 0.480, -0.810, 0.018],
            [0.0, 0.260, -0.820, 0.015],
        ],
        [8, 6],
        juice(),
    ));
    parts.push(limb(
        &[[0.0, 0.0, -0.84, 0.25], [0.0, 0.30, -0.84, 0.29]],
        [16, 2],
        stave(),
    ));
    parts.push(limb(
        &[[0.0, 0.25, -0.84, 0.262], [0.0, 0.306, -0.84, 0.266]],
        [16, 2],
        juice(),
    ));
    for y in [0.06, 0.20] {
        let r = 0.258 + 0.04 * y / 0.30;
        parts.push(rod(
            [0.0, y, -0.84],
            [0.0, y + 0.03, -0.84],
            [r + 0.006, r + 0.010],
            Coat::Iron,
        ));
    }
    carried(parts, PRESS, id_quat(), 1.0)
}

/// Where the mill stands, the hopper the apples go in by.
const MILL: [f32; 3] = [-1.22, FLOOR, 1.98];

/// The mill beside the press: a hopper on legs, and the wheel that turns it.
fn mill() -> Vec<Generator> {
    let mut parts = vec![
        tipped(
            firm(prim(
                cuboid_tapered([0.70, 0.36, 0.70], 0.42, pine()),
                [0.0, 1.06, 0.0],
                id_quat(),
            )),
            quat_x(PI),
        ),
        firm(slab([0.46, 0.34, 0.46], [0.0, 0.74, 0.0], Coat::Red)),
        slab([0.50, 0.05, 0.50], [0.0, 0.90, 0.0], Coat::Gold),
        rod(
            [-0.20, 0.74, 0.0],
            [-0.42, 0.74, 0.0],
            [0.024; 2],
            Coat::Iron,
        ),
        rod(
            [-0.37, 0.95, -0.02],
            [-0.50, 0.95, -0.02],
            [0.020; 2],
            Coat::Oak,
        ),
    ];
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            parts.push(slab(
                [0.07, 0.62, 0.07],
                [e * 0.20, 0.31, f * 0.20],
                Coat::Oak,
            ));
        }
    }
    parts.extend(carried(
        cartwheel(0.30, 6, [Coat::Gold, Coat::Iron]),
        [-0.36, 0.74, 0.0],
        quat_y(FRAC_PI_2),
        1.0,
    ));
    carried(parts, MILL, id_quat(), 1.0)
}

/// A cask lying with its head to the front, its middle at `at`.
fn cask(at: [f32; 3], r: f32, long: f32, tap: bool) -> Vec<Generator> {
    let half = long / 2.0;
    let on = |z: f32, r: f32| [at[0], at[1], at[2] + z, r];
    let mut parts = vec![
        limb(&[on(-half, 0.84 * r), on(0.0, r)], [16, 2], stave()),
        limb(&[on(0.0, r), on(half, 0.84 * r)], [16, 2], stave()),
        firm(slab([1.3 * r, 1.3 * r, long - 0.04], at, stave())),
        limb(
            &[on(-half - 0.006, 0.74 * r), on(-half + 0.03, 0.74 * r)],
            [16, 2],
            head(),
        ),
    ];
    for t in [-0.86f32, -0.40, 0.40] {
        let girth = r * (1.0 - 0.16 * t.abs()) + 0.007;
        parts.push(limb(
            &[on(t * half - 0.018, girth), on(t * half + 0.018, girth)],
            [16, 2],
            Coat::Iron,
        ));
    }
    if tap {
        let low = [at[0], at[1] - 0.48 * r, at[2] - half];
        parts.push(rod(
            low,
            plus(low, [0.0, 0.0, -0.13]),
            [0.018; 2],
            Coat::Copper,
        ));
        parts.push(rod(
            plus(low, [0.0, 0.05, -0.09]),
            plus(low, [0.0, -0.05, -0.09]),
            [0.013; 2],
            Coat::Copper,
        ));
    }
    parts
}

/// A cask that stands on its end at `foot`, `high`: how wide it is there, and
/// at its belly.
fn upended(foot: [f32; 3], [end, belly]: [f32; 2], high: f32) -> Vec<Generator> {
    let outline = [(end, 0.0), (belly, high / 2.0), (end, high)];
    let mut parts = ringed(&outline, 16, foot, stave());
    parts.push(firm(slab(
        [1.4 * end, high - 0.04, 1.4 * end],
        plus(foot, [0.0, high / 2.0, 0.0]),
        stave(),
    )));
    let lid = [(0.86 * end, high - 0.02), (0.86 * end, high + 0.006)];
    parts.extend(ringed(&lid, 16, foot, head()));
    for t in [0.18, 0.80] {
        let girth = end + (belly - end) * (1.0 - (2.0 * t - 1.0f32).abs()) + 0.007;
        let hoop = [(girth, t * high - 0.017), (girth, t * high + 0.017)];
        parts.extend(ringed(&hoop, 16, foot, Coat::Iron));
    }
    parts
}

/// A jug with its handle to the right, `high`, standing on `foot`.
fn jug(foot: [f32; 3], high: f32, coat: Coat) -> Vec<Generator> {
    let r = 0.36 * high;
    let on = |x: f32, y: f32, r: f32| [foot[0] + x, foot[1] + y * high, foot[2], r];
    let mut parts = vec![
        limb(&[on(0.0, 0.0, 0.72 * r), on(0.0, 0.42, r)], [12, 2], coat),
        limb(&[on(0.0, 0.42, r), on(0.0, 0.78, 0.55 * r)], [12, 2], coat),
        limb(
            &[on(0.0, 0.78, 0.55 * r), on(0.0, 1.0, 0.68 * r)],
            [12, 2],
            coat,
        ),
    ];
    parts.extend(rods(
        &[
            on(0.55 * r, 0.92, 0.010),
            on(1.35 * r, 0.80, 0.010),
            on(0.95 * r, 0.42, 0.010),
        ],
        coat,
    ));
    parts
}

/// A mug of cider.
fn mug(foot: [f32; 3], coat: Coat) -> Vec<Generator> {
    vec![
        rod(foot, plus(foot, [0.0, 0.105, 0.0]), [0.040, 0.044], coat),
        limb(
            &[
                [foot[0], foot[1] + 0.09, foot[2], 0.036],
                [foot[0], foot[1] + 0.108, foot[2], 0.036],
            ],
            [10, 2],
            juice(),
        ),
        slab([0.045, 0.06, 0.014], plus(foot, [0.055, 0.052, 0.0]), coat),
    ]
}

/// The counter and the heap of casks behind it.
fn counter(joinery: &Joinery) -> Vec<Generator> {
    let at = [2.44, FLOOR, 0.86];
    let mut parts = carried(joinery.counter([1.68, 1.04, 0.52]), at, id_quat(), 1.0);
    let face = at[2] - 0.166;
    for (i, x) in row(3, 0.52).enumerate() {
        let paint = [Coat::Milk, Coat::Gold, Coat::Milk][i];
        parts.push(Figure::Tulip.cut([0.30, 0.46], [at[0] + x, FLOOR + 0.30, face], paint));
    }
    let top = FLOOR + 1.04;
    parts.extend(jug([1.86, top, 0.92], 0.27, Coat::Indigo));
    parts.extend(jug([3.06, top, 0.94], 0.23, Coat::Milk));
    for (i, x) in [2.14, 2.28, 2.42].into_iter().enumerate() {
        parts.extend(mug(
            [x, top, 0.80 + 0.04 * (i % 2) as f32],
            [Coat::Milk, Coat::Gold, Coat::Milk][i],
        ));
    }
    parts.extend(carried(
        basket(0.15, 0.13, false),
        [2.74, top, 0.84],
        id_quat(),
        1.0,
    ));
    let [r, long] = [0.275, 0.68];
    let z = BACK - THICK + 0.02 - long / 2.0 - 0.03;
    for (i, x) in [1.83, 2.41, 2.99].into_iter().enumerate() {
        parts.extend(cask([x, FLOOR + 0.13 + r, z], r, long, i != 1));
    }
    for (i, x) in [2.12, 2.70].into_iter().enumerate() {
        parts.extend(cask([x, FLOOR + 0.13 + r + 0.478, z], r, long, i == 0));
    }
    for dz in [-0.2, 0.2] {
        parts.push(slab(
            [1.78, 0.16, 0.10],
            [2.41, FLOOR + 0.08, z + dz],
            Coat::Oak,
        ));
    }
    // What was put by, on a board over them.
    let high = FLOOR + 1.62;
    parts.push(slab([1.50, 0.04, 0.24], [2.44, high, z + 0.24], Coat::Oak));
    for (i, x) in row(5, 0.28).enumerate() {
        let foot = [2.44 + x, high + 0.02, z + 0.24];
        let coat = [Coat::Red, Coat::Gold, Coat::Leaf, Coat::Orange, Coat::Red][i];
        parts.push(rod(foot, plus(foot, [0.0, 0.17, 0.0]), [0.062; 2], coat));
        parts.push(rod(
            plus(foot, [0.0, 0.165, 0.0]),
            plus(foot, [0.0, 0.20, 0.0]),
            [0.066, 0.058],
            Coat::Linen,
        ));
    }
    parts
}

/// The trestle table under the window and its two benches.
fn table(joinery: &Joinery) -> Vec<Generator> {
    const HIGH: f32 = 0.76;
    let mut parts = vec![firm(slab(
        [1.90, 0.055, 0.72],
        [0.0, HIGH - 0.0275, 0.0],
        pine(),
    ))];
    for x in [-0.66, 0.66] {
        for (e, thick) in [(-1.0f32, 0.060), (1.0, 0.072)] {
            parts.push(tipped(
                slab([thick, 0.90, 0.09], [x, 0.355, 0.0], Coat::Oak),
                quat_x(e * 0.62),
            ));
        }
    }
    parts.push(slab([1.40, 0.07, 0.05], [0.0, 0.36, 0.0], Coat::Oak));
    // A cloth down the middle, and what is on it.
    parts.push(slab(
        [1.94, 0.012, 0.30],
        [0.0, HIGH + 0.002, 0.0],
        Coat::RedCloth,
    ));
    parts.extend(jug([-0.10, HIGH + 0.006, 0.0], 0.25, Coat::Gold));
    for (i, [x, z]) in [[-0.55, -0.20], [0.30, 0.22], [0.62, -0.18], [-0.42, 0.23]]
        .into_iter()
        .enumerate()
    {
        parts.extend(mug([x, HIGH, z], [Coat::Milk, Coat::Indigo][i % 2]));
    }
    parts.push(slab(
        [0.40, 0.025, 0.24],
        [0.42, HIGH + 0.018, 0.0],
        Coat::Oak,
    ));
    parts.push(boss(
        [0.13, 0.07, 0.085],
        [6, 12],
        [0.36, HIGH + 0.08, 0.0],
        Coat::Crust,
    ));
    parts.push(rod(
        [0.545, HIGH + 0.03, 0.0],
        [0.545, HIGH + 0.09, 0.0],
        [0.062; 2],
        Coat::Gold,
    ));
    for e in [-1.0f32, 1.0] {
        parts.extend(carried(
            joinery.bench(1.66, 3),
            [0.0, 0.0, e * 0.68],
            quat_y(if e < 0.0 { PI } else { 0.0 }),
            1.0,
        ));
    }
    carried(parts, TABLE, id_quat(), 1.0)
}

/// The fire in the end wall under its mantel, and the two settles that shut
/// the draught out from it.
fn hearth(joinery: &Joinery) -> Vec<Generator> {
    // Drawn against a wall that looks to the front.
    let mut parts = Vec::new();
    for e in [-1.0f32, 1.0] {
        parts.push(firm(slab(
            [0.34, 1.24, 0.46],
            [e * 0.62, 0.62, -0.22],
            Coat::Fieldstone,
        )));
        parts.push(rod(
            [e * 0.24, 0.08, -0.40],
            [e * 0.24, 0.30, -0.42],
            [0.022, 0.028],
            Coat::Iron,
        ));
    }
    parts.extend([
        firm(slab([1.66, 0.21, 0.50], [0.0, 1.335, -0.235], Coat::Oak)),
        slab([1.86, 0.05, 0.60], [0.0, 1.46, -0.28], Coat::Oak),
        firm(slab(
            [1.34, 1.29, 0.36],
            [0.0, 2.12, -0.17],
            Coat::Fieldstone,
        )),
        slab([0.92, 1.25, 0.05], [0.0, 0.625, -0.012], Coat::Dark),
        slab([1.66, 0.07, 0.84], [0.0, 0.035, -0.40], Coat::PaleStone),
    ]);
    for (i, [x, lift]) in [[-0.10, 0.0], [0.10, 0.004], [0.0, 0.10]]
        .into_iter()
        .enumerate()
    {
        let skew = 0.05 * (i as f32 - 1.0);
        parts.push(limb(
            &[
                [x * 0.2 - 0.30, 0.13 + lift, -0.22 + x - skew, 0.055],
                [x * 0.2 + 0.30, 0.13 + lift, -0.22 + x + skew, 0.050],
            ],
            [8, 2],
            [Coat::Cow, Coat::Oak, Coat::Cow][i],
        ));
    }
    // A kettle with the spiced kind, over the fire.
    parts.push(rod(
        [0.20, 1.24, -0.24],
        [0.20, 0.86, -0.24],
        [0.010; 2],
        Coat::Iron,
    ));
    parts.push(boss(
        [0.135, 0.11, 0.135],
        [8, 14],
        [0.20, 0.72, -0.24],
        Coat::Copper,
    ));
    parts.push(rod(
        [0.20, 0.81, -0.24],
        [0.20, 0.85, -0.24],
        [0.06, 0.03],
        Coat::Iron,
    ));
    // On the mantel and over it.
    parts.extend(jug([-0.66, 1.485, -0.36], 0.24, Coat::Indigo));
    parts.extend(jug([0.72, 1.485, -0.36], 0.20, Coat::Red));
    for (i, x) in [-0.30, 0.0, 0.30].into_iter().enumerate() {
        let coat = [Coat::Milk, Coat::Gold, Coat::Milk][i];
        parts.push(tipped(
            limb(
                &[[x, 1.60, -0.385, 0.115], [x, 1.60, -0.370, 0.115]],
                [14, 2],
                coat,
            ),
            id_quat(),
        ));
    }
    parts.extend(Hex::Rosette.sign(
        0.36,
        [0.0, 2.20, -0.36],
        [Coat::Milk, Coat::Indigo],
        [Coat::Gold, Coat::Milk, Coat::Red],
    ));
    let mut parts = stood(parts, [-INNER, FLOOR, HEARTH], -90.0);
    parts.push(
        Fire::of(Blaze::Campfire, 0.46)
            .smokeless()
            .on(0.16)
            .lit(Lamp::Fire { over: 2.2 })
            .at([-INNER + 0.24, FLOOR + 0.24, HEARTH], 0xC1DE + 1),
    );
    for (z, turn) in [(HEARTH - 1.52, PI), (HEARTH + 1.34, 0.0)] {
        parts.extend(carried(
            joinery.settle(1.24, 2),
            [-2.42, FLOOR, z],
            quat_y(turn),
            1.0,
        ));
    }
    // A keg for a table between them.
    let keg = [-1.62, FLOOR, HEARTH];
    parts.extend(upended(keg, [0.17, 0.205], 0.52));
    parts.extend(mug(plus(keg, [0.06, 0.52, -0.05]), Coat::Red));
    parts.extend(mug(plus(keg, [-0.06, 0.52, 0.06]), Coat::Milk));
    parts
}

/// Slats on four corners, `wide`, `high` and `deep`: a picker's crate on the
/// origin.
fn crate_of([wide, high, deep]: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [wide - 0.03, high - 0.07, deep - 0.03],
        [0.0, (high - 0.07) / 2.0 + 0.005, 0.0],
        Coat::Cow,
    ))];
    for e in [-1.0, 1.0] {
        for y in [0.26, 0.76] {
            parts.push(slab(
                [wide, high * 0.40, 0.022],
                [0.0, y * high, e * deep / 2.0],
                pine(),
            ));
            parts.push(slab(
                [0.022, high * 0.40, deep - 0.03],
                [e * wide / 2.0, y * high, 0.0],
                pine(),
            ));
        }
    }
    parts
}

/// A crate's fill: apples in rows that are not quite rows, the crate's middle
/// at `at` and turned by `yaw`.
fn crated(mut bed: Garden, at: [f32; 3], [wide, high, deep]: [f32; 3], yaw: f32) -> Garden {
    let (s, c) = yaw.sin_cos();
    let [n, m] = [wide, deep].map(|side| ((side - 0.04) / 0.105) as usize);
    for i in 0..n {
        for j in 0..m {
            let k = i * m + j;
            let x = (i as f32 + 0.5 - n as f32 / 2.0) * 0.107 + 0.010 * jitter(k, 2);
            let z = (j as f32 + 0.5 - m as f32 / 2.0) * 0.107 + 0.010 * jitter(k, 4);
            let up = high - 0.075 + 0.020 * jitter(k, 6);
            bed = bed.with(
                Plant::Apple(0.108),
                plus(at, [x * c + z * s, up, z * c - x * s]),
                97.0 * k as f32,
            );
        }
    }
    bed
}

/// What stands about the room: the harvest as it came in, a cat on the sill
/// of the press, shelves.
fn stores() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut apples = Garden::new(0xC1DE).sides(7);
    apples = heaped(apples, plus(MILL, [0.0, 1.25, 0.0]), 0.28, 3);
    apples = heaped(apples, [2.74, FLOOR + 1.04 + 0.135, 0.84], 0.14, 5);
    let size = [0.56, 0.27, 0.38];
    for (at, yaw) in [
        ([-0.72, FLOOR + 0.02, 1.02], 0.25f32),
        ([-2.50, FLOOR + 0.02, -2.18], 0.04),
        ([-1.90, FLOOR + 0.02, -2.16], -0.06),
    ] {
        parts.extend(carried(crate_of(size), at, quat_y(yaw), 1.0));
        apples = crated(apples, at, size, yaw);
    }
    let round = [-2.05, FLOOR + 0.02, 2.28];
    parts.extend(carried(basket(0.27, 0.32, true), round, quat_y(0.5), 1.0));
    apples = heaped(apples, plus(round, [0.0, 0.33, 0.0]), 0.25, 8);
    parts.push(apples.grown());
    // Two boards on the wall with what goes with cider.
    for (i, y) in [1.36f32, 1.74].into_iter().enumerate() {
        let back = BACK - THICK + 0.02;
        parts.push(slab(
            [1.02, 0.035, 0.22],
            [-2.66, FLOOR + y, back - 0.10],
            Coat::Milk,
        ));
        for (k, x) in row(4, 0.24).enumerate() {
            let foot = [-2.66 + x, FLOOR + y + 0.018, back - 0.11];
            let coat = [Coat::Indigo, Coat::Milk, Coat::Red, Coat::Gold][(k + 2 * i) % 4];
            if (k + i) % 2 == 0 {
                parts.extend(jug(foot, 0.20, coat));
            } else {
                parts.push(rod(foot, plus(foot, [0.0, 0.09, 0.0]), [0.05, 0.08], coat));
            }
        }
    }
    // The cat has the cask in the corner.
    let keg = [-2.98, FLOOR, 2.24];
    parts.extend(upended(keg, [0.24, 0.285], 0.68));
    parts.extend(stood(cat(Coat::Ginger), plus(keg, [0.0, 0.68, 0.0]), -35.0));
    // A quilt on the wall over the table's end.
    parts.extend(stood(
        Block::Pinwheel.board(
            0.44,
            [0.0; 3],
            [Coat::Oak, Coat::Milk],
            [Coat::Indigo, Coat::Gold, Coat::Red],
        ),
        [INNER - 0.005, FLOOR + 1.62, -0.28],
        90.0,
    ));
    parts
}

// ---------------------------------------------------------------------------
// The yard
// ---------------------------------------------------------------------------

/// Before the door and behind the house: the tree, the barrow that came from
/// it, geese after what falls, and empty casks.
fn yard() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut green = Garden::new(0xA991E).sides(6);
    green = green.with(Plant::AppleTree(3.1), [3.72, 0.0, -3.30], 30.0);
    let size = [0.60, 0.28, 0.42];
    let top = FLOOR - 0.005;
    for (at, yaw) in [
        ([-1.98, top, -3.06], 0.05f32),
        ([-2.66, top, -3.05], -0.04),
        ([-2.34, top + 0.285, -3.05], 0.10),
    ] {
        parts.extend(carried(crate_of(size), at, quat_y(yaw), 1.0));
        green = crated(green, at, size, yaw);
    }
    let cart = [1.75, 0.0, -4.12];
    parts.extend(carried(barrow(Coat::Indigo), cart, quat_y(-1.15), 1.0));
    let load = [0.58, 0.60, 0.74];
    green = crated(green, plus(cart, [0.0, 0.04, 0.0]), load, -1.15);
    for (i, [x, z]) in [[2.9, -3.9], [3.3, -2.7], [2.55, -3.62], [3.95, -2.9]]
        .into_iter()
        .enumerate()
    {
        green = green.with(Plant::Apple(0.10), [x, 0.0, z], 80.0 * i as f32);
    }
    for (i, hole) in LIGHTS.iter().enumerate() {
        let at = [hole.x, FLOOR + hole.sill - 0.19, FRONT - 0.14];
        parts.push(slab([1.00, 0.17, 0.20], at, Coat::Indigo));
        for (k, x) in row(4, 0.24).enumerate() {
            let turn = 12.0 * jitter(k, 3 + i);
            let spot = plus(at, [x, 0.07, -0.02]);
            green = green.with(Plant::Nasturtium(3.0 + (k % 2) as f32), spot, turn);
            if k % 2 == i {
                green = green.with(Plant::Rose(0.85), plus(spot, [0.10, 0.06, -0.05]), turn);
            }
        }
    }
    parts.push(green.grown());
    parts.extend(carried(
        goose(Goose::Walking),
        [-1.35, 0.0, -4.25],
        quat_y(-0.9),
        1.0,
    ));
    parts.extend(carried(
        goose(Goose::Grazing),
        [-2.35, 0.0, -4.05],
        quat_y(-1.5),
        0.95,
    ));
    // A cask on end by the door, with a jug for who waits.
    let keg = [1.72, FLOOR, -3.08];
    parts.extend(upended(keg, [0.22, 0.262], 0.66));
    parts.extend(jug(plus(keg, [0.0, 0.66, 0.0]), 0.25, Coat::Gold));
    parts.extend(carried(
        pail(0.15, Coat::Zinc, Coat::Water),
        [2.22, FLOOR - 0.002, -3.08],
        quat_y(0.7),
        1.0,
    ));
    // Behind: what has been emptied, and who looks after the pulp.
    let mut heap = Vec::new();
    for (x, y) in [(-0.60, 0.29), (0.0, 0.29), (-0.30, 0.79)] {
        heap.extend(cask([x, y, 0.0], 0.285, 0.70, false));
    }
    parts.extend(carried(heap, [1.55, 0.02, BACK + 0.50], quat_y(PI), 1.0));
    parts.extend(carried(
        hen(true),
        [-0.35, 0.0, BACK + 0.95],
        quat_y(2.6),
        1.0,
    ));
    parts.extend(carried(
        hen(false),
        [0.25, 0.0, BACK + 1.15],
        quat_y(-2.4),
        1.0,
    ));
    parts
}

fn build_tree() -> Generator {
    let size = [7.70, 6.50];
    let mid = -0.14;
    let ground = firm(worn(
        [size[0], FLOOR + 0.05, size[1]],
        0.06,
        [0.0, (FLOOR - 0.05) / 2.0, mid],
        Coat::Fieldstone,
    ));
    let painted = Joinery {
        board: Coat::Indigo.into(),
        leg: Coat::Oak.into(),
        pad: None,
    };
    let scrubbed = Joinery {
        board: pine(),
        leg: Coat::Oak.into(),
        pad: None,
    };
    let settles = Joinery {
        board: Coat::OnEnd([0.400, 0.245, 0.125], 0.14).into(),
        leg: Coat::Oak.into(),
        pad: Some(Coat::RedCloth.into()),
    };
    let mut parts = Vec::new();
    parts.extend(carried(
        stoop(FLOOR, 1.9, Coat::PaleStone),
        [0.0, 0.0, mid - size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(roof());
    parts.extend(chimney());
    parts.extend(entrance());
    parts.extend(room());
    parts.extend(press());
    parts.extend(mill());
    parts.extend(counter(&painted));
    parts.extend(table(&scrubbed));
    parts.extend(burning(hearth(&settles)));
    parts.extend(stores());
    // One lamp over the table, one between the press and the counter.
    let mut lamps = lantern([TABLE[0], BEAM + 0.02, BEAMS[0]], 0.16, Some(1.7));
    lamps.extend(lantern([1.28, BEAM + 0.02, BEAMS[2]], 0.08, Some(1.8)));
    parts.extend(burning(lamps));
    parts.push(keeper(
        [2.45, FLOOR, 1.50],
        1.0,
        ThemeArchetype::RuralFarmland,
        0xC1DE,
    ));
    parts.extend(yard());
    housed(ground, footing(size[0], size[1], [0.0, mid], 5.0), parts)
}
