//! Barn - the Rural/Farmland landmark (#972). A gambrel barn in barn red on
//! fieldstone, its eaves flared like a skirt, a lone star as big as a wagon
//! in its gable, a hex sign over either window, a louvred turret with a
//! turning cock. One door stands open on the hay floor, the other runs back
//! for who comes (#2174); the lamps are lit by day as well, a table is laid
//! between two bales, and whoever farms here is about. Along one side the cows look out of their half doors, on the other a dry
//! wall keeps the geese in, or out. The back has its own star, for the
//! fields.

use std::f32::consts::PI;

use crate::items::indoors::{Joinery, OVER, burning, keeper, slid};
use crate::items::solarpunk::plants::{Garden, Plant};
use crate::items::util::{
    attach, bind_walls, boss, carried, cushion, firm, footing, id_quat, nest, plus, quat_x, quat_y,
    seat, slab, tipped,
};
use crate::making::bind_tight;
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::beasts::{Goose, cat, cow_looking_out, goose, hen};
use super::carpentry::{
    Bracing, Cupola, Roof, Window, brace, hood, ladder, lantern, leaf, pent, punched, rod, stood,
};
use super::coats::{CEDAR, Coat, GREY, MILK, RED};
use super::fx;
use super::quilts::{Block, Figure, Hex};
use super::yard::{bale, churn, dry_wall, pitchfork, shock, shock_cord};

pub struct Barn;

impl CatalogueEntry for Barn {
    fn slug(&self) -> &'static str {
        "barn"
    }
    fn name(&self) -> &'static str {
        "Barn"
    }
    fn description(&self) -> &'static str {
        "Great red barn with a quilt star in its gable and hex signs, one door open on lamplit hay, cows looking out."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::FARM_BAND
    }
    fn site(&self) -> crate::SitePreference {
        crate::SitePreference::ValleyFloor
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 14.0,
            min_spawn_dist: 45.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half its width, its gables, the floor, the eaves over the ground.
const W: f32 = 4.60;
const Z0: f32 = -6.40;
const Z1: f32 = 7.80;
const FLOOR: f32 = 0.34;
const EAVE: f32 = 5.10;
/// Half the roof's line over the eave: two pitches and a flare.
const LINE: [[f32; 2]; 4] = [[0.0, 5.05], [2.55, 3.75], [4.62, 0.28], [5.40, -0.22]];
const RIDGE: f32 = EAVE + LINE[0][1];
/// Half the width of the door's opening, and its head.
const DOOR: f32 = 1.70;
const HEAD: f32 = 3.86;
/// The cows' lean-to: how far out, where it starts and ends, its eave.
const STALL: f32 = -7.45;
const S0: f32 = -4.60;
const S1: f32 = 7.30;
const LOW: f32 = 2.62;

/// The walls: boards on a base of fieldstone, white boards up the corners.
fn walls() -> Vec<Generator> {
    let red = Coat::Upright(RED);
    let tall = EAVE - FLOOR + 0.10;
    let long = Z1 - Z0;
    let mid = (Z0 + Z1) / 2.0;
    let mut parts = Vec::new();
    let door = [0.0, 2.0 * DOOR, 0.0, HEAD - FLOOR];
    parts.extend(stood(
        punched([2.0 * W, tall, 0.16], &[door], red),
        [0.0, FLOOR, Z0],
        0.0,
    ));
    parts.extend(stood(
        punched([2.0 * W, tall, 0.16], &[], red),
        [0.0, FLOOR, Z1],
        180.0,
    ));
    for e in [-1.0f32, 1.0] {
        let yaw = if e < 0.0 { 90.0 } else { -90.0 };
        parts.extend(stood(
            punched([long - 0.32, tall - 0.01, 0.16], &[], red),
            [e * W, FLOOR, mid],
            yaw,
        ));
    }
    // The base, with a gap for the door.
    for (x, wide) in [(-1.0f32, 1.0f32), (1.0, 1.0)] {
        let from = DOOR + 0.10;
        parts.push(firm(slab(
            [(W + 0.09 - from) * wide, 0.86, 0.30],
            [x * (W + 0.09 + from) / 2.0, 0.43, Z0 + 0.055],
            Coat::Fieldstone,
        )));
    }
    parts.push(firm(slab(
        [2.0 * W + 0.18, 0.86, 0.30],
        [0.0, 0.43, Z1 - 0.055],
        Coat::Fieldstone,
    )));
    for e in [-1.0f32, 1.0] {
        parts.push(firm(slab(
            [0.30, 0.895, long - 0.30],
            [e * (W - 0.055), 0.4075, mid],
            Coat::Fieldstone,
        )));
        for z in [Z0, Z1] {
            parts.push(slab(
                [0.26, EAVE - 0.84, 0.26],
                [
                    e * (W - 0.06),
                    (EAVE + 0.86) / 2.0,
                    z + if z < 0.0 { 0.07 } else { -0.07 },
                ],
                Coat::Milk,
            ));
        }
    }
    for (z, e) in [(Z0, -1.0f32), (Z1, 1.0)] {
        parts.push(slab(
            [2.0 * W + 0.06, 0.20, 0.10],
            [0.0, EAVE + 0.02, z + e * 0.022],
            Coat::Milk,
        ));
    }
    let mut parts = bind_walls(parts);
    let roof = the_roof();
    let [front, back] = roof.gables([0.0, EAVE, mid], W - 0.01, 0.16, red);
    parts.extend(front);
    parts.extend(back);
    parts
}

fn the_roof() -> Roof<'static> {
    Roof {
        line: &LINE,
        long: Z1 - Z0,
        out: 0.55,
        tiles: Coat::Shakes(CEDAR),
        trim: Coat::Milk,
    }
}

/// The front's paint: the star, the hex signs, the windows, the doors.
fn front() -> Vec<Generator> {
    let mut small = Vec::new();
    // A pent roof over the doors keeps the weather off the hay floor.
    let mut parts = vec![pent(
        [2.0 * W + 0.50, 1.10, 0.62],
        [0.0, EAVE - 0.06, Z0],
        [Coat::Shakes(CEDAR), Coat::Milk],
    )];
    for x in [-4.35f32, -2.15, 2.15, 4.35] {
        small.push(rod(
            [x, EAVE - 1.10, Z0 + 0.02],
            [x, EAVE - 0.66, Z0 - 0.92],
            [0.055, 0.050],
            Coat::Milk,
        ));
    }
    let window = Window {
        size: [0.92, 1.16],
        panes: [2, 3],
        trim: Coat::Milk,
        shutters: None,
        curtains: None,
    };
    for e in [-1.0f32, 1.0] {
        small.extend(window.of([e * 3.20, 2.20, Z0], -0.005));
        // Above the pent: a sign over each window.
        let turn = if e < 0.0 { Hex::Rosette } else { Hex::Compass };
        parts.extend(turn.sign(
            0.66,
            [e * 3.05, EAVE + 1.02, Z0 - 0.02],
            [Coat::Milk, Coat::Indigo],
            [Coat::Gold, Coat::Milk, Coat::Red],
        ));
    }
    // The star.
    parts.extend(Block::LoneStar.board(
        1.28,
        [0.0, EAVE + 1.92, Z0 - 0.02],
        [Coat::Milk, Coat::Indigo],
        [Coat::Red, Coat::Gold, Coat::Milk],
    ));
    // The hay door in the peak, its hood and its beam.
    let sill = EAVE + 3.40;
    small.push(slab(
        [0.96, 0.94, 0.06],
        [0.0, sill + 0.47, Z0 - 0.015],
        Coat::Dark,
    ));
    for e in [-1.0f32, 1.0] {
        small.push(slab(
            [0.10, 1.02, 0.12],
            [e * 0.52, sill + 0.48, Z0 - 0.05],
            Coat::Milk,
        ));
        let wing = leaf(
            [0.46, 0.92],
            [e * 0.23, 0.0, 0.0],
            Bracing::Zed,
            Coat::Red,
            Coat::Milk,
        );
        small.extend(stood(wing, [e * 0.50, sill + 0.02, Z0 - 0.10], e * 128.0));
    }
    small.push(slab(
        [1.34, 0.09, 0.22],
        [0.0, sill - 0.03, Z0 - 0.08],
        Coat::Milk,
    ));
    small.push(rod(
        [0.0, RIDGE - 0.42, Z0],
        [0.0, RIDGE - 0.42, Z0 - 1.42],
        [0.075, 0.060],
        Coat::Oak,
    ));
    small.push(rod(
        [0.0, RIDGE - 0.46, Z0 - 1.26],
        [0.0, RIDGE - 0.72, Z0 - 1.26],
        [0.014; 2],
        Coat::Iron,
    ));
    small.push(rod(
        [-0.03, RIDGE - 0.78, Z0 - 1.26],
        [0.03, RIDGE - 0.78, Z0 - 1.26],
        [0.085; 2],
        Coat::Iron,
    ));
    parts.push(hood(
        [2.5, 1.72, 0.66],
        [0.0, RIDGE - 0.60, Z0 - 0.80],
        [Coat::Shakes(CEDAR), Coat::Milk],
    ));
    parts.extend(small);
    parts.push(cushion(
        [0.44, 0.26, 0.20],
        [1.0, 0.7],
        [7, 14],
        [0.0, sill + 0.02, Z0 - 0.02],
        Coat::Hay,
    ));
    parts
}

/// The doors on their rail, one run wide open and one that runs back for who
/// comes, and the ramp up to them.
fn doors() -> Vec<Generator> {
    let mut parts = Vec::new();
    let z = Z0 - 0.09;
    let one = |x: f32| {
        leaf(
            [DOOR + 0.10, HEAD - FLOOR + 0.02],
            [x, FLOOR + 0.02, z],
            Bracing::Crosses,
            Coat::Upright(RED),
            Coat::Milk,
        )
    };
    // Seen from the road: the left one has run back, the right one is shut.
    parts.extend(one(DOOR + 0.98));
    let wheels = |xs: [f32; 2]| {
        xs.into_iter().flat_map(move |x| {
            [
                rod(
                    [x, HEAD + 0.13, z - 0.055],
                    [x, HEAD + 0.13, z - 0.10],
                    [0.075; 2],
                    Coat::Iron,
                ),
                slab([0.06, 0.30, 0.02], [x, HEAD - 0.02, z - 0.085], Coat::Iron),
            ]
        })
    };
    parts.extend(wheels([2.1, 3.2]));
    let mut shut = one(-DOOR / 2.0);
    let boards = shut.remove(0);
    shut.extend(wheels([-0.2, -1.5]));
    let shut = slid(boards, -DOOR - 0.13, bind_tight(shut));
    parts.push(slab(
        [4.0 * DOOR + 2.0, 0.09, 0.06],
        [0.0, HEAD + 0.08, z - 0.01],
        Coat::Iron,
    ));
    for e in [-1.0f32, 1.0] {
        parts.push(slab(
            [0.16, HEAD - FLOOR + 0.02, 0.20],
            [e * (DOOR + 0.02), (HEAD + FLOOR) / 2.0 - 0.01, Z0 + 0.09],
            Coat::Milk,
        ));
    }
    let mut parts = bind_walls(parts);
    parts.push(shut);
    // The bank up to the hay floor: a wagon drives in.
    parts.push(firm(tipped(
        slab([3.7, 0.30, 2.06], [0.0, 0.035, Z0 - 0.92], Coat::Fieldstone),
        quat_x(-0.145),
    )));
    parts
}

/// What is on the hay floor for who comes in: a plank table between two
/// bales with the mid-day bread on it, the lamp over it, and the farmer.
fn table() -> Vec<Generator> {
    let joinery = Joinery {
        board: Coat::Oak.into(),
        leg: Coat::Grey.into(),
        pad: None,
    };
    let at = [-2.75, FLOOR + 0.02, -4.55];
    let mut parts = carried(joinery.table([1.70, 0.76, 0.72]), at, id_quat(), 1.0);
    for e in [-1.0f32, 1.0] {
        let z = at[2] + e * 0.74;
        parts.extend(bale([1.50, 0.46, 0.48], [at[0], at[1] + 0.23, z], 0.0));
        let turn = if e < 0.0 { PI } else { 0.0 };
        parts.extend(carried(
            vec![seat([0.0; 3], 2)],
            [at[0], at[1] + 0.46, z],
            quat_y(turn),
            1.0,
        ));
    }
    let on = |x: f32, y: f32, z: f32| plus(at, [x, 0.76 + y, z]);
    parts.push(rod(
        on(0.10, 0.0, 0.0),
        on(0.10, 0.10, 0.0),
        [0.15; 2],
        Coat::Gold,
    ));
    parts.push(boss(
        [0.15, 0.075, 0.095],
        [6, 12],
        on(-0.42, 0.055, 0.05),
        Coat::Crust,
    ));
    parts.push(slab([0.44, 0.02, 0.26], on(-0.42, 0.01, 0.05), Coat::Grey));
    parts.push(rod(
        on(0.52, 0.0, 0.1),
        on(0.52, 0.24, 0.1),
        [0.085, 0.065],
        Coat::Indigo,
    ));
    for [x, z] in [[0.34, -0.18], [-0.16, 0.22]] {
        parts.push(rod(
            on(x, 0.0, z),
            on(x, 0.10, z),
            [0.035, 0.042],
            Coat::Milk,
        ));
    }
    parts.push(keeper(
        [0.6, FLOOR, -3.0],
        1.2,
        ThemeArchetype::RuralFarmland,
        0xBA_17,
    ));
    parts
}

/// The hay floor: the lamp, the mow, a ladder up to it.
fn inside() -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [2.0 * W - 0.30, 0.14, Z1 - Z0 - 0.30],
        [0.0, FLOOR - 0.05, (Z0 + Z1) / 2.0],
        Coat::Boards(GREY, 0.24),
    ))];
    let mut small = Vec::new();
    for x in [-2.35f32, 2.35] {
        for z in [-3.4f32, 0.4] {
            small.push(slab(
                [0.22, EAVE - FLOOR, 0.22],
                [x, (EAVE + FLOOR) / 2.0, z],
                Coat::Oak,
            ));
        }
        small.push(slab([0.18, 0.20, 6.6], [x, 3.10, -2.9], Coat::Oak));
    }
    small.push(slab(
        [2.0 * W - 0.3, 0.22, 0.20],
        [0.0, 3.32, -3.4],
        Coat::Oak,
    ));
    small.push(brace(
        [-2.3, 2.45, -3.4],
        [-1.35, 3.24, -3.4],
        [0.12, 0.12],
        Coat::Oak,
    ));
    small.push(brace(
        [2.3, 2.45, -3.4],
        [1.35, 3.24, -3.4],
        [0.12, 0.12],
        Coat::Oak,
    ));
    small.extend(ladder(
        [1.1, FLOOR, -2.7],
        [1.1, 3.7, -1.5],
        0.46,
        Coat::Oak,
    ));
    parts.extend(small);
    // The mow: loose hay to the beams, squares before it.
    parts.push(firm(slab(
        [2.0 * W - 0.36, 3.3, 3.2],
        [0.0, FLOOR + 1.6, 1.0],
        Coat::Hay,
    )));
    parts.push(cushion(
        [3.9, 1.35, 1.9],
        [1.0, 0.7],
        [10, 22],
        [0.0, FLOOR + 2.9, 0.6],
        Coat::Hay,
    ));
    for (x, layer, yaw) in [
        (0.1, 0, 2.0f32),
        (1.15, 0, -3.0),
        (2.2, 0, 4.0),
        (1.2, 1, 3.0),
        (-0.95, 0, 0.0),
    ] {
        parts.extend(bale(
            [1.0, 0.46, 0.54],
            [x, FLOOR + 0.02 + 0.46 * (layer as f32 + 0.5), -1.15],
            yaw,
        ));
    }
    parts.push(cushion(
        [0.95, 0.60, 0.80],
        [1.0, 0.95],
        [8, 18],
        [2.55, FLOOR, -4.6],
        Coat::Hay,
    ));
    parts.extend(pitchfork(
        [2.0, FLOOR + 0.3, -5.1],
        [1.62, FLOOR + 1.62, -5.6],
    ));
    // Two may sit down on the squares that have none on them.
    for x in [-0.95f32, 2.35] {
        parts.push(seat([x, FLOOR + 0.48, -1.15], 1));
    }
    // One hangs from the cross beam, over whoever stacks, one over the table.
    parts.extend(burning(lantern([1.55, 3.22, -3.4], 0.08, Some(2.3))));
    parts.extend(burning(lantern([-2.35, 3.0, -4.55], 0.10, Some(1.6))));
    parts.extend(table());
    parts
}

/// The cows' house along the side: buttermilk boards on stone, half doors.
fn stalls() -> Vec<Generator> {
    let long = S1 - S0;
    let mid = (S0 + S1) / 2.0;
    let milk = Coat::Upright(MILK);
    // Openings seen from outside: the front is on the left.
    let holes = [
        [-4.35, 1.10, 0.0, 2.05],
        [-2.15, 0.90, 1.00, 1.90],
        [0.05, 1.10, 0.0, 2.05],
        [2.25, 0.90, 1.00, 1.90],
        [4.40, 1.10, 0.0, 2.05],
    ];
    let mut walls = stood(
        punched([long, LOW - 0.30, 0.14], &holes, milk),
        [STALL, 0.30, mid],
        90.0,
    );
    let half = -W - STALL;
    for (z, yaw) in [(S0, 0.0f32), (S1, 180.0)] {
        walls.extend(stood(
            punched([half - 0.02, LOW - 0.30, 0.14], &[], milk),
            [STALL + half / 2.0, 0.30, z],
            yaw,
        ));
    }
    walls.push(firm(slab(
        [half + 0.16, 0.62, long + 0.16],
        [STALL + half / 2.0, 0.0, mid],
        Coat::Fieldstone,
    )));
    for z in [S0, S1] {
        let e = if z == S0 { 1.0 } else { -1.0 };
        walls.push(slab(
            [0.18, LOW - 0.28, 0.18],
            [STALL + 0.05, (LOW + 0.30) / 2.0, z + e * 0.05],
            Coat::Milk,
        ));
    }
    let mut parts = bind_walls(walls);
    // Its gable ends: a wall's worth under the slope.
    for (z, e) in [(S0, 1.0f32), (S1, -1.0)] {
        let rise = 1.30;
        let outline = [[0.0, 0.0], [half, 0.0], [half, rise], [0.0, 0.06]];
        // A sheet is drawn as the street sees it, X to the right.
        let end = outline.map(|[x, y]| [-STALL - x, y]);
        let sheet = super::quilts::cutout(&end, [0.0, LOW - 0.02, z + e * 0.045], Coat::Milk);
        parts.push(sheet);
    }
    parts.extend(stood(
        vec![pent(
            [long + 0.60, half + 0.55, 1.62],
            [0.0; 3],
            [Coat::Shakes(CEDAR), Coat::Red],
        )],
        [-W + 0.02, LOW + 1.44, mid],
        90.0,
    ));
    let mut small = Vec::new();
    for (i, [x, w, foot, head]) in holes.into_iter().enumerate() {
        let z = mid - x;
        if foot > 0.5 {
            let window = Window {
                size: [w, head - foot],
                panes: [3, 2],
                trim: Coat::Red,
                shutters: None,
                curtains: None,
            };
            small.extend(stood(
                window.of([0.0; 3], 0.06),
                [STALL, 0.30 + (foot + head) / 2.0, z],
                90.0,
            ));
            continue;
        }
        // The lower half is shut, the upper one hooked back.
        let mut door = leaf(
            [w - 0.04, 1.02],
            [0.0, 0.0, 0.0],
            Bracing::Zed,
            Coat::Red,
            Coat::Milk,
        );
        door.extend(leaf(
            [w - 0.06, 0.92],
            [w + 0.05, 1.08, -0.05],
            Bracing::Zed,
            Coat::Red,
            Coat::Milk,
        ));
        for e in [-1.0f32, 1.0] {
            door.push(slab(
                [0.11, head + 0.04, 0.10],
                [e * (w / 2.0 + 0.04), head / 2.0, -0.01],
                Coat::Red,
            ));
        }
        door.push(slab(
            [w + 0.34, 0.13, 0.12],
            [0.0, head + 0.05, -0.02],
            Coat::Red,
        ));
        door.push(slab([w, head, 0.03], [0.0, head / 2.0, 0.46], Coat::Dark));
        small.extend(stood(door, [STALL + 0.02, 0.32, z], 90.0));
        if i != 2 {
            parts.extend(cow_looking_out([STALL - 0.06 + 0.42, 1.52, z], 90.0));
        }
    }
    parts.extend(small);
    parts
}

/// The far sides: windows, the back's doors and star.
fn sides() -> Vec<Generator> {
    let mut small = Vec::new();
    let window = Window {
        size: [0.86, 1.06],
        panes: [2, 3],
        trim: Coat::Milk,
        shutters: None,
        curtains: None,
    };
    for z in [-4.6f32, -1.9, 0.8, 3.5, 6.2] {
        small.extend(stood(window.of([0.0; 3], -0.005), [W, 2.30, z], -90.0));
    }
    let back = |parts: Vec<Generator>, at: [f32; 3]| stood(parts, at, 180.0);
    for e in [-1.0f32, 1.0] {
        let door = leaf(
            [1.50, 3.0],
            [0.0; 3],
            Bracing::Crosses,
            Coat::Red,
            Coat::Milk,
        );
        small.extend(back(door, [e * 0.765, FLOOR + 0.02, Z1 + 0.05]));
        small.push(slab(
            [0.16, 3.1, 0.14],
            [e * 1.60, FLOOR + 1.55, Z1 + 0.03],
            Coat::Milk,
        ));
        small.extend(back(window.of([0.0; 3], -0.005), [e * 3.10, 2.30, Z1]));
        small.extend(back(
            window.of([0.0; 3], -0.005),
            [e * 1.35, EAVE + 0.95, Z1 + 0.015],
        ));
    }
    small.push(slab(
        [3.50, 0.18, 0.18],
        [0.0, FLOOR + 3.18, Z1 + 0.05],
        Coat::Milk,
    ));
    let mut parts = small;
    parts.extend(back(
        Block::Sawtooth.board(
            0.88,
            [0.0; 3],
            [Coat::Milk, Coat::Gold],
            [Coat::Red, Coat::Indigo, Coat::Milk],
        ),
        [0.0, EAVE + 2.75, Z1 + 0.02],
    ));
    parts.push(firm(slab(
        [3.4, 0.22, 0.9],
        [0.0, 0.07, Z1 + 0.42],
        Coat::PaleStone,
    )));
    parts
}

/// What stands about in the yard.
fn yard() -> Vec<Generator> {
    let mut parts = Vec::new();
    // The churns wait on their bench for the milk cart, right of the door.
    let mut small = vec![firm(slab(
        [1.72, 0.08, 0.56],
        [-3.25, 0.50, Z0 - 0.72],
        Coat::Grey,
    ))];
    for x in [-3.95f32, -2.55] {
        small.push(firm(slab(
            [0.09, 0.48, 0.50],
            [x, 0.23, Z0 - 0.72],
            Coat::Grey,
        )));
    }
    parts.extend(small);
    for (i, (x, band, flower)) in [
        (-3.80, Coat::Red, Coat::Milk),
        (-3.26, Coat::Indigo, Coat::Gold),
        (-2.72, Coat::Milk, Coat::Red),
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(stood(
            churn(band, flower),
            [x, 0.535, Z0 - 0.72],
            12.0 * i as f32 - 8.0,
        ));
    }
    // Squares and a cat left of it.
    for (x, y, z, yaw) in [
        (4.05, 0.0, -1.95, 8.0f32),
        (3.02, 0.0, -1.90, -4.0),
        (3.55, 0.45, -1.94, 2.0),
    ] {
        parts.extend(bale([0.98, 0.46, 0.54], [x, y + 0.23, Z0 + z + 1.05], yaw));
    }
    parts.extend(stood(cat(Coat::Ginger), [3.42, 0.91, Z0 - 0.88], -12.0));
    // The dry wall round the geese's green.
    let c = [W + 2.65, Z0 - 0.55];
    parts.extend(dry_wall([W + 0.45, Z0 - 0.95], c, [0.72, 0.42], 3));
    parts.extend(dry_wall(
        [c[0] + 0.10, c[1] + 0.30],
        [W + 2.85, -3.2],
        [0.70, 0.42],
        5,
    ));
    parts.extend(stood(goose(Goose::Walking), [W + 1.35, 0.0, -4.9], 20.0));
    parts.extend(stood(goose(Goose::Grazing), [W + 1.85, 0.0, -2.8], 75.0));
    parts.extend(stood(hen(true), [STALL - 0.85, 0.0, -2.0], 80.0));
    let corn = [[W + 1.25, 0.0, 1.6], [-5.55, 0.0, Z0 + 0.55]];
    let mut bed = Garden::new(0xBA44).sides(4);
    for at in corn {
        parts.extend(shock_cord(at, 2.0));
        bed = shock(bed, at, 2.0, 7);
    }
    for i in 0..6 {
        let z = -5.6 + 2.2 * i as f32;
        let tall = if i % 2 == 0 {
            Plant::Sunflower(2.2)
        } else {
            Plant::Hollyhock(1.9)
        };
        bed = bed.with(tall, [W + 0.45, 0.0, z + 0.35], -90.0).with(
            Plant::Tuft(0.7),
            [W + 0.55, 0.0, z + 1.0],
            -80.0,
        );
    }
    bed = bed.all([
        (Plant::Gourd(0.62), [2.05, 0.0, Z0 - 1.55], 0.0),
        (Plant::Gourd(0.46), [2.55, 0.0, Z0 - 1.85], 50.0),
        (Plant::Gourd(0.34), [2.02, 0.0, Z0 - 2.12], 100.0),
        (Plant::Gourd(0.50), [-4.95, 0.0, Z0 - 0.45], 20.0),
        (Plant::Gourd(0.36), [-5.45, 0.0, Z0 - 0.62], 80.0),
        (Plant::Sunflower(2.1), [-4.55, 0.0, Z0 - 0.35], 0.0),
        (Plant::Sunflower(2.3), [4.95, 0.0, Z0 - 0.35], 0.0),
        (Plant::Hollyhock(1.7), [-7.55, 0.0, S0 - 0.35], 40.0),
        (Plant::Wheat(0.9), [-6.60, 0.0, S0 - 0.40], 0.0),
        (Plant::Tuft(0.7), [STALL - 0.35, 0.0, -0.2], 90.0),
        (Plant::Hollyhock(1.6), [STALL - 0.35, 0.0, 2.9], 90.0),
        (Plant::Sunflower(1.9), [STALL - 0.38, 0.0, 6.5], 90.0),
        (Plant::Tuft(0.7), [STALL - 0.36, 0.0, 4.6], 90.0),
        (Plant::Sunflower(2.0), [2.5, 0.0, Z1 + 0.45], 180.0),
        (Plant::Hollyhock(1.8), [-2.4, 0.0, Z1 + 0.45], 180.0),
        (Plant::Wheat(0.9), [-3.9, 0.0, Z1 + 0.48], 180.0),
        (Plant::Wheat(0.9), [3.9, 0.0, Z1 + 0.50], 180.0),
    ]);
    parts.push(bed.grown());
    parts
}

fn build_tree() -> Generator {
    let mid = (Z0 + Z1) / 2.0;
    let root = firm(slab(
        [2.0 * W - 0.40, FLOOR + 0.02, Z1 - Z0 - 0.40],
        [0.0, FLOOR / 2.0 - 0.14, mid],
        Coat::Fieldstone,
    ));
    let mut parts = vec![footing(2.0 * W, Z1 - Z0, [0.0, mid], 14.0)];
    parts.push(footing(
        -W - STALL,
        S1 - S0 - 0.1,
        [(STALL - W) / 2.0 + 0.1, (S0 + S1) / 2.0],
        14.0,
    ));
    parts.extend(walls());
    parts.push(the_roof().of([0.0, EAVE, mid]));
    let turret = Cupola {
        wide: 1.55,
        walls: Coat::Red,
        trim: Coat::Milk,
        tiles: Coat::Shakes(CEDAR),
    };
    let foot = [0.0, RIDGE - 0.02, 0.6];
    parts.push(turret.of(foot));
    parts.extend(Figure::Cock.vane([0.0, foot[1] + turret.top() - 0.05, foot[2]], 1.30, 1.25));
    parts.extend(front());
    parts.extend(doors());
    parts.extend(inside());
    parts.extend(stalls());
    parts.extend(sides());
    parts.extend(yard());
    // The lamp under the pent roof, over the way in.
    parts.extend(lantern([0.95, EAVE - 0.50, Z0 - 0.80], 0.22, Some(3.6)));
    let mut root = nest(root, bind_tight(parts));
    // Chaff on the evening air before the hay door.
    attach(
        &mut root,
        fx::chaff_drift([0.0, EAVE + 3.6, Z0 - 1.3], 0xC4AF_DA11),
    );
    root
}
