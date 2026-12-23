//! Farmhouse - a Rural/Farmland secondary that leads (#972). The house the
//! farm belongs to: buttermilk boards on fieldstone, indigo shutters with a
//! heart sawn in each, a red door. The porch goes round two sides and has a
//! turret at its corner with a running horse on top. A pie cools on the
//! kitchen sill and the cat knows it. The lamp on the porch is lit, the bees
//! live by the apple tree and the wash hangs behind the house.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, carried, cut_round, firm, footing, hoop, nest, quat_y, round,
    slab, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::{Goose, cat, goose};
use super::carpentry::{
    Roof, Window, brackets, front_door, ladder, lantern, pent, post, rod, stood,
};
use super::coats::{Coat, GREY, INDIGO, MILK, SLATE};
use super::fx;
use super::quilts::{Block, Figure, Hex};
use super::yard::{basket, bee_bench, churn, heaped, hewn_post, hung_quilt, line, pie};

pub struct Farmhouse;

impl CatalogueEntry for Farmhouse {
    fn slug(&self) -> &'static str {
        "farmhouse"
    }
    fn name(&self) -> &'static str {
        "Farmhouse"
    }
    fn description(&self) -> &'static str {
        "Buttermilk farmhouse, a hex star in its gable, a porch all round with a turret, pie cooling on the sill."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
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
        crate::catalogue::SitePreference::ValleyFloor
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The house: its two ends, its front and back, the floor, the eaves.
const X0: f32 = -3.55;
const X1: f32 = 4.75;
const Z0: f32 = -0.70;
const Z1: f32 = 4.60;
const FLOOR: f32 = 0.56;
const EAVE: f32 = 5.75;
/// The wing whose gable looks at the road.
const WING: [f32; 2] = [0.95, X1];
const WING_Z: f32 = -2.75;
/// How steep every roof is.
const PITCH: f32 = 0.96;
/// The porch's outer edges and the turret's middle.
const PORCH_X: f32 = -5.75;
const PORCH_Z: f32 = -2.95;
const PORCH_BACK: f32 = 3.60;
const HEAD: f32 = 3.10;

const TILES: Coat = Coat::Scales(SLATE);
const SIDING: Coat = Coat::Lap(MILK);

/// A gable roof over a building `wide` and `long`, its ridge along Z.
fn gable_line(wide: f32) -> [[f32; 2]; 2] {
    let half = wide / 2.0;
    [[0.0, half * PITCH], [half + 0.42, -0.42 * PITCH]]
}

/// The walls and the roofs.
fn house() -> Vec<Generator> {
    let mut parts = Vec::new();
    let tall = EAVE - FLOOR + 0.12;
    let y = FLOOR - 0.10 + tall / 2.0;
    let [xm, zm] = [(X0 + X1) / 2.0, (Z0 + Z1) / 2.0];
    let wing = (WING[0] + WING[1]) / 2.0;
    let wing_deep = Z0 - WING_Z + 0.4;
    parts.push(firm(slab([X1 - X0, tall, Z1 - Z0], [xm, y, zm], SIDING)));
    parts.push(firm(slab(
        [WING[1] - WING[0] - 0.006, tall - 0.01, wing_deep],
        [wing, y, WING_Z + wing_deep / 2.0],
        SIDING,
    )));
    // The base: fieldstone all round.
    parts.push(firm(slab(
        [X1 - X0 + 0.16, FLOOR + 0.16, Z1 - Z0 + 0.16],
        [xm, (FLOOR + 0.10) / 2.0 - 0.03, zm],
        Coat::Fieldstone,
    )));
    parts.push(firm(slab(
        [WING[1] - WING[0] + 0.15, FLOOR + 0.15, 1.0],
        [wing, (FLOOR + 0.10) / 2.0 - 0.035, WING_Z + 0.42],
        Coat::Fieldstone,
    )));
    let mut trim = Vec::new();
    // Corner boards, a frieze under the eaves, a water table over the stone.
    for (x, z, e, f) in [
        (X0, Z0, 1.0f32, 1.0f32),
        (X0, Z1, 1.0, -1.0),
        (X1, Z1, -1.0, -1.0),
        (WING[0], WING_Z, 1.0, 1.0),
        (WING[1], WING_Z, -1.0, 1.0),
    ] {
        trim.push(slab(
            [0.20, tall - 0.08, 0.20],
            [x + e * 0.065, y + 0.05, z + f * 0.065],
            Coat::Milk,
        ));
    }
    for z in [Z0, Z1] {
        trim.push(slab(
            [X1 - X0 + 0.05, 0.22, 0.10],
            [xm, EAVE - 0.10, z],
            Coat::Milk,
        ));
        trim.push(slab(
            [X1 - X0 + 0.24, 0.09, 0.14],
            [xm, FLOOR + 0.12, z + if z == Z0 { -0.03 } else { 0.03 }],
            Coat::Milk,
        ));
    }
    trim.push(slab(
        [WING[1] - WING[0] + 0.24, 0.092, 0.14],
        [wing, FLOOR + 0.12, WING_Z - 0.03],
        Coat::Milk,
    ));
    trim.push(slab(
        [WING[1] - WING[0] + 0.05, 0.20, 0.10],
        [wing, EAVE - 0.05, WING_Z - 0.012],
        Coat::Milk,
    ));
    for (x, e) in [(X0, -1.0f32), (X1, 1.0)] {
        let from = if e > 0.0 { WING_Z } else { Z0 };
        trim.push(slab(
            [0.14, 0.088, Z1 - from + 0.17],
            [x + e * 0.03, FLOOR + 0.12, (Z1 + from) / 2.0],
            Coat::Milk,
        ));
        trim.push(slab(
            [0.10, 0.21, Z1 - from],
            [x + e * 0.002, EAVE - 0.10, (Z1 + from) / 2.0],
            Coat::Milk,
        ));
    }
    let mut parts = bind_walls(parts);
    parts.extend(bind(trim));
    // The main roof's ridge runs along X.
    let line = gable_line(Z1 - Z0);
    let main = Roof {
        line: &line,
        long: X1 - X0,
        out: 0.45,
        tiles: TILES,
        trim: Coat::Milk,
    };
    let mut top = Vec::new();
    let [front, back] = main.gables([0.0; 3], (Z1 - Z0) / 2.0 - 0.01, 0.10, Coat::Scales(INDIGO));
    top.extend(front);
    top.extend(back);
    top.push(main.of([0.0; 3]));
    parts.extend(stood(top, [xm, EAVE, zm], 90.0));
    // The wing's runs out of it to the road.
    // Its eave stops short of the main roof's end.
    let mut line = gable_line(WING[1] - WING[0]);
    line[1] = [line[1][0] - 0.02, line[1][1] + 0.02 * PITCH];
    let long = 4.2;
    let over = Roof {
        line: &line,
        long,
        out: 0.45,
        tiles: TILES,
        trim: Coat::Milk,
    };
    let at = [wing, EAVE, WING_Z + long / 2.0];
    let [front, _] = over.gables(
        at,
        (WING[1] - WING[0]) / 2.0 - 0.01,
        0.10,
        Coat::Scales(INDIGO),
    );
    parts.extend(front);
    parts.push(over.of(at));
    // The sign in its gable, and one in the porch's.
    parts.extend(bind(Hex::Rosette.sign(
        0.56,
        [wing, EAVE + 0.68, WING_Z - 0.03],
        [Coat::Milk, Coat::Red],
        [Coat::Gold, Coat::Milk, Coat::Indigo],
    )));
    parts
}

/// The fieldstone chimney, and the smoke of the kitchen fire.
const STACK: [f32; 3] = [-1.75, 9.70, 2.55];

fn chimney() -> Vec<Generator> {
    let [x, top, z] = STACK;
    let mut parts = vec![firm(slab(
        [0.92, 3.1, 0.74],
        [x, top - 1.55, z],
        Coat::Fieldstone,
    ))];
    parts.extend(bind(vec![
        slab([1.10, 0.13, 0.92], [x, top - 0.28, z], Coat::PaleStone),
        slab([1.02, 0.14, 0.84], [x, top + 0.02, z], Coat::PaleStone),
        rod(
            [x - 0.20, top + 0.05, z],
            [x - 0.20, top + 0.42, z],
            [0.12, 0.10],
            Coat::Rust,
        ),
        rod(
            [x + 0.22, top + 0.05, z],
            [x + 0.22, top + 0.34, z],
            [0.12, 0.10],
            Coat::Rust,
        ),
    ]));
    parts
}

/// Every window and both doors.
fn openings() -> Vec<Generator> {
    let mut small = Vec::new();
    let up = Window {
        size: [0.86, 1.36],
        panes: [2, 4],
        trim: Coat::Milk,
        shutters: Some(Coat::Indigo),
        curtains: Some(Coat::Linen),
    };
    let plain = Window {
        shutters: None,
        ..up
    };
    let wing = (WING[0] + WING[1]) / 2.0;
    let mid = -0.005;
    let [low, high] = [FLOOR + 1.62, FLOOR + 4.10];
    // The road's side: two over the porch, one in the wing over the kitchen's.
    small.extend(up.of([-2.55, high, Z0], mid));
    small.extend(up.of([-0.35, high, Z0], mid));
    small.extend(
        Window {
            size: [1.10, 1.42],
            panes: [2, 4],
            ..up
        }
        .of([wing, high, WING_Z], mid),
    );
    let kitchen = Window {
        size: [2.05, 1.30],
        panes: [4, 3],
        trim: Coat::Milk,
        shutters: Some(Coat::Indigo),
        curtains: Some(Coat::RedCloth),
    };
    small.extend(
        Window {
            shutters: None,
            ..kitchen
        }
        .of([wing, low - 0.04, WING_Z], mid),
    );
    for e in [-1.0f32, 1.0] {
        // Shutters as wide as the wall leaves room for.
        let x = wing + e * 1.42;
        small.push(slab(
            [0.48, 1.32, 0.05],
            [x, low - 0.04, WING_Z - 0.015],
            Coat::Indigo,
        ));
        for y in [-0.52, 0.52] {
            small.push(slab(
                [0.46, 0.08, 0.03],
                [x, low - 0.04 + y, WING_Z - 0.045],
                Coat::Indigo,
            ));
        }
        small.push(Figure::Heart.cut([0.24, 0.24], [x, low + 0.14, WING_Z - 0.052], Coat::Milk));
    }
    small.extend(front_door(
        [1.02, 2.12],
        [-0.85, FLOOR + 0.04, Z0 - 0.02],
        [Coat::Red, Coat::Milk],
    ));
    small.extend(plain.of([-2.65, low, Z0], mid));
    // The ends.
    for (z, y) in [(0.55, high), (2.95, high), (0.55, low), (2.95, low)] {
        let shown = if y == high { up } else { plain };
        small.extend(stood(shown.of([0.0; 3], mid), [X0, y, z], 90.0));
    }
    for (z, y) in [
        (-1.35, high),
        (1.05, high),
        (3.25, high),
        (-1.35, low),
        (1.05, low),
        (3.25, low),
    ] {
        small.extend(stood(up.of([0.0; 3], mid), [X1, y, z], -90.0));
    }
    // The back.
    for (x, y) in [
        (-2.3, high),
        (0.5, high),
        (3.4, high),
        (-2.3, low),
        (3.4, low),
    ] {
        small.extend(stood(up.of([0.0; 3], mid), [x, y, Z1], 180.0));
    }
    small.extend(stood(
        front_door([0.95, 2.05], [0.0; 3], [Coat::Indigo, Coat::Milk]),
        [0.75, FLOOR + 0.04, Z1 + 0.02],
        180.0,
    ));
    bind(small)
}

/// The porch along the front and the end, its turret at the corner.
fn porch() -> Vec<Generator> {
    let mut parts = Vec::new();
    let deck = Coat::Boards(GREY, 0.14);
    let front = WING[0] - 0.08;
    let mut floor = vec![
        firm(slab(
            [front - PORCH_X, 0.12, Z0 - PORCH_Z],
            [(front + PORCH_X) / 2.0, FLOOR - 0.06, (Z0 + PORCH_Z) / 2.0],
            deck,
        )),
        firm(slab(
            [X0 - PORCH_X, 0.118, PORCH_BACK - Z0],
            [(X0 + PORCH_X) / 2.0, FLOOR - 0.061, (PORCH_BACK + Z0) / 2.0],
            Coat::Boards(GREY, 0.14),
        )),
        // Its skirt of fieldstone.
        firm(slab(
            [front - PORCH_X - 0.12, FLOOR - 0.10, 0.22],
            [(front + PORCH_X) / 2.0, FLOOR / 2.0 - 0.07, PORCH_Z + 0.20],
            Coat::Fieldstone,
        )),
        firm(slab(
            [0.22, FLOOR - 0.08, PORCH_BACK - PORCH_Z - 0.3],
            [
                PORCH_X + 0.20,
                FLOOR / 2.0 - 0.08,
                (PORCH_BACK + PORCH_Z) / 2.0 + 0.1,
            ],
            Coat::Fieldstone,
        )),
    ];
    // Two wide steps before the door.
    for i in 0..2 {
        let deep = 0.36;
        let high = FLOOR - 0.187 * (i as f32 + 1.0);
        floor.push(firm(slab(
            [
                2.1 + 0.01 * i as f32,
                high + 0.04 + 0.02 * i as f32,
                deep + 0.04,
            ],
            [
                -0.85,
                (high - 0.04) / 2.0 - 0.01 * i as f32,
                PORCH_Z - deep * (i as f32 + 0.5) + 0.02,
            ],
            Coat::PaleStone,
        )));
    }
    parts.extend(bind_walls(floor));
    // Posts, their brackets, the rail between them.
    let zf = PORCH_Z + 0.16;
    let xl = PORCH_X + 0.16;
    let tall = HEAD - FLOOR;
    let mut wood = Vec::new();
    let fronts = [front - 0.10, -1.98, -3.75];
    for x in fronts {
        wood.extend(post([x, FLOOR, zf], tall, 0.14, Coat::Milk));
        wood.extend(brackets([x, HEAD - 0.12, zf], 0.44, Coat::Milk));
    }
    let sides = [-0.55f32, 1.55, PORCH_BACK - 0.16];
    for z in sides {
        wood.extend(post([xl, FLOOR, z], tall, 0.14, Coat::Milk));
        wood.extend(stood(
            brackets([0.0; 3], 0.44, Coat::Milk),
            [xl, HEAD - 0.12, z],
            90.0,
        ));
    }
    let mut rail = |a: [f32; 2], b: [f32; 2]| {
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let yaw = -(b[1] - a[1]).atan2(b[0] - a[0]);
        let mut run = vec![
            slab([long, 0.07, 0.09], [0.0, 0.88, 0.0], Coat::Milk),
            slab([long, 0.05, 0.06], [0.0, 0.14, 0.0], Coat::Milk),
        ];
        let n = (long / 0.155) as usize;
        for i in 1..n {
            let x = long * (i as f32 / n as f32 - 0.5);
            run.push(slab([0.040, 0.72, 0.030], [x, 0.50, 0.0], Coat::Milk));
        }
        wood.extend(carried(
            run,
            [(a[0] + b[0]) / 2.0, FLOOR, (a[1] + b[1]) / 2.0],
            quat_y(yaw),
            1.0,
        ));
    };
    rail([fronts[2], zf], [fronts[1], zf]);
    rail([xl, sides[0]], [xl, sides[1]]);
    rail([xl, sides[1]], [xl, sides[2]]);
    parts.extend(bind(wood));
    // The beam and the roof over it, in two runs that meet in the turret.
    let deep = Z0 - PORCH_Z + 0.34;
    let wide = front + 0.10 - (PORCH_X + 0.9);
    parts.extend(bind(vec![
        slab(
            [front - PORCH_X - 0.3, 0.20, 0.16],
            [(front + PORCH_X) / 2.0 + 0.1, HEAD + 0.05, zf],
            Coat::Milk,
        ),
        slab(
            [0.16, 0.192, PORCH_BACK - PORCH_Z - 0.2],
            [xl, HEAD + 0.05, (PORCH_BACK + PORCH_Z) / 2.0],
            Coat::Milk,
        ),
    ]));
    let paint = [TILES, Coat::Milk];
    parts.push(pent(
        [wide, deep, 0.56],
        [front + 0.10 - wide / 2.0, HEAD + 0.78, Z0],
        paint,
    ));
    let deep = X0 - PORCH_X + 0.34;
    let long = PORCH_BACK + 0.30 - (PORCH_Z + 0.9);
    parts.extend(stood(
        vec![pent([long, deep, 0.56], [0.0; 3], paint)],
        [X0, HEAD + 0.775, PORCH_BACK + 0.30 - long / 2.0],
        90.0,
    ));
    parts.extend(turret());
    parts
}

/// The turret at the porch's corner: eight posts, a bell of slates, the
/// running horse.
fn turret() -> Vec<Generator> {
    let c = [PORCH_X + 0.62, PORCH_Z + 0.62];
    let r = 1.28;
    let on = |turn: f32, out: f32, y: f32| {
        let [x, y, z] = round(turn, out, y);
        [c[0] + x, y, c[1] + z]
    };
    let at = [c[0], 0.0, c[1]];
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (r + 0.10, 0.0),
                (r + 0.06, FLOOR - 0.10),
                (0.0, FLOOR - 0.10),
            ],
            16,
            at,
            Coat::Fieldstone,
        )),
        firm(cut_round(
            &[
                (0.0, FLOOR - 0.105),
                (r + 0.18, FLOOR - 0.105),
                (r + 0.18, FLOOR + 0.012),
                (0.0, FLOOR + 0.012),
            ],
            16,
            at,
            Coat::Boards(GREY, 0.14),
        )),
    ];
    let mut wood = Vec::new();
    // Open where the porch comes in from either side.
    let count = 8;
    for (i, turn) in turns(count) {
        let spot = on(turn, r, FLOOR);
        let inside = spot[0] > c[0] + 0.5 && spot[2] > c[1] + 0.5;
        if !inside {
            wood.extend(post(spot, HEAD - FLOOR, 0.12, Coat::Milk));
        }
        let next = turn + std::f32::consts::TAU / count as f32;
        let to = on(next, r, FLOOR);
        let mid = [(spot[0] + to[0]) / 2.0, (spot[2] + to[2]) / 2.0];
        let _ = i;
        // Rails only on the sides that look out.
        if mid[0] < c[0] - 0.3 && mid[1] < c[1] + 0.95
            || mid[1] < c[1] - 0.3 && mid[0] < c[0] + 0.95
        {
            for y in [0.88, 0.14] {
                wood.push(rod(
                    [spot[0], FLOOR + y, spot[2]],
                    [to[0], FLOOR + y, to[2]],
                    [0.038; 2],
                    Coat::Milk,
                ));
            }
            for k in 1..6 {
                let t = k as f32 / 6.0;
                let [x, z] = [
                    spot[0] + (to[0] - spot[0]) * t,
                    spot[2] + (to[2] - spot[2]) * t,
                ];
                wood.push(rod(
                    [x, FLOOR + 0.14, z],
                    [x, FLOOR + 0.86, z],
                    [0.020; 2],
                    Coat::Milk,
                ));
            }
        }
    }
    parts.extend(bind(wood));
    parts.push(cut_round(
        &[
            (r - 0.10, HEAD - 0.06),
            (r + 0.09, HEAD - 0.06),
            (r + 0.09, HEAD + 0.22),
            (r - 0.10, HEAD + 0.22),
        ],
        8,
        at,
        Coat::Milk,
    ));
    parts.push(firm(cut_round(
        &[
            (0.0, HEAD + 0.12),
            (r + 0.38, HEAD + 0.12),
            (r + 0.40, HEAD + 0.22),
            (r - 0.10, HEAD + 0.62),
            (r - 0.55, HEAD + 1.22),
            (0.34, HEAD + 2.05),
            (0.0, HEAD + 2.45),
        ],
        8,
        at,
        TILES,
    )));
    parts.push(hoop(
        [r + 0.385, 0.045],
        [6, 24],
        [c[0], HEAD + 0.16, c[1]],
        Coat::Milk,
    ));
    parts.push(boss(
        [0.11; 3],
        [8, 12],
        [c[0], HEAD + 2.44, c[1]],
        Coat::Copper,
    ));
    parts.extend(Figure::Horse.vane([c[0], HEAD + 2.44, c[1]], 1.05, 1.15));
    parts
}

/// What is on the porch, on the sill, and round the house.
fn life() -> Vec<Generator> {
    let mut parts = Vec::new();
    let wing = (WING[0] + WING[1]) / 2.0;
    // The sill of the kitchen, where things cool.
    let sill = FLOOR + 1.58 - 0.65 - 0.01;
    parts.extend(pie([wing - 0.52, sill, WING_Z - 0.135]));
    parts.extend(pie([wing + 0.02, sill, WING_Z - 0.135]));
    parts.extend(stood(
        cat(Coat::Ginger),
        [wing + 0.72, sill, WING_Z - 0.09],
        24.0,
    ));
    // The porch: a churn with flowers, a bench, apples, the quilt over the rail.
    parts.extend(stood(
        churn(Coat::Red, Coat::Gold),
        [-2.12, FLOOR, Z0 - 0.36],
        0.0,
    ));
    let mut bench = vec![firm(slab(
        [1.35, 0.06, 0.42],
        [-2.95, FLOOR + 0.46, Z0 - 0.42],
        Coat::Red,
    ))];
    for e in [-1.0f32, 1.0] {
        bench.push(slab(
            [0.07, 0.46, 0.40],
            [-2.95 + e * 0.58, FLOOR + 0.22, Z0 - 0.42],
            Coat::Red,
        ));
        bench.push(slab(
            [0.06, 0.52, 0.06],
            [-2.95 + e * 0.60, FLOOR + 0.72, Z0 - 0.236],
            Coat::Red,
        ));
    }
    for y in [0.74, 0.92] {
        bench.push(slab(
            [1.30, 0.11, 0.04],
            [-2.95, FLOOR + y, Z0 - 0.235],
            Coat::Red,
        ));
    }
    let zf = PORCH_Z + 0.16;
    let mid = [-2.90, FLOOR + 0.925, zf];
    bench.push(slab([0.92, 0.030, 0.13], mid, Coat::Red));
    bench.push(slab(
        [0.92, 0.80, 0.026],
        [mid[0], mid[1] - 0.39, zf - 0.066],
        Coat::Red,
    ));
    bench.push(slab(
        [0.80, 0.68, 0.026],
        [mid[0], mid[1] - 0.39, zf - 0.072],
        Coat::Milk,
    ));
    bench.extend(carried(
        Block::LoneStar.sewn(0.32, [Coat::Indigo, Coat::Gold, Coat::Red]),
        [mid[0], mid[1] - 0.39, zf - 0.088],
        crate::catalogue::items::util::id_quat(),
        1.0,
    ));
    parts.extend(bind(bench));
    parts.extend(carried(
        basket(0.19, 0.17, true),
        [-3.30, FLOOR + 0.49, Z0 - 0.42],
        quat_y(0.3),
        1.0,
    ));
    parts.extend(lantern([-1.98, HEAD + 0.53, Z0 - 1.15], 0.73, Some(2.6)));
    // The apple tree, its ladder and baskets; the bees beside it.
    let tree = [7.05, 0.0, -2.75];
    parts.extend(bind(ladder(
        [6.15, 0.0, -3.55],
        [6.75, 2.25, -2.95],
        0.44,
        Coat::Grey,
    )));
    parts.extend(carried(
        basket(0.25, 0.24, false),
        [6.35, 0.0, -4.05],
        quat_y(0.8),
        1.0,
    ));
    parts.extend(carried(
        basket(0.23, 0.22, false),
        [5.75, 0.0, -4.10],
        quat_y(0.2),
        1.0,
    ));
    parts.extend(stood(bee_bench(3, 1.9), [6.55, 0.0, 0.55], -8.0));
    // The wash, behind the house.
    let [a, b] = [[-2.9, 2.25, 6.95], [2.6, 2.25, 7.25]];
    let mut yard = hewn_post([a[0], 0.0, a[2]], 2.36, 2);
    yard.extend(hewn_post([b[0], 0.0, b[2]], 2.36, 4));
    yard.extend(line(a, b, 0.20));
    parts.extend(bind(yard));
    let turn = quat_y(-((b[2] - a[2]) / (b[0] - a[0])).atan());
    for (t, block, size, coats, sewn) in [
        (
            0.22,
            Block::EightStar,
            [1.05, 1.30],
            [Coat::Red, Coat::Milk],
            [Coat::Red, Coat::Indigo, Coat::Gold],
        ),
        (
            0.50,
            Block::Pinwheel,
            [1.00, 1.20],
            [Coat::Indigo, Coat::Milk],
            [Coat::Red, Coat::Gold, Coat::Indigo],
        ),
        (
            0.77,
            Block::Geese,
            [0.95, 1.25],
            [Coat::Gold, Coat::Milk],
            [Coat::Indigo, Coat::Red, Coat::Gold],
        ),
    ] {
        let down = 0.20 * 4.0 * t * (1.0 - t);
        let at = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t - if i == 1 { down } else { 0.0 });
        parts.push(hung_quilt(block, size, (at, turn), coats, sewn));
    }
    parts.extend(stood(goose(Goose::Walking), [0.6, 0.0, -4.95], 35.0));
    parts.extend(stood(goose(Goose::Watching), [1.55, 0.0, -5.25], 10.0));
    let mut bed = heaped(
        Garden::new(0xFA84).sides(4),
        [-3.30, FLOOR + 0.64, Z0 - 0.42],
        0.18,
        2,
    );
    bed = heaped(bed, [6.35, 0.21, -4.05], 0.24, 6);
    bed = heaped(bed, [5.75, 0.19, -4.10], 0.22, 9);
    bed = bed.with(Plant::AppleTree(4.1), tree, 0.0);
    // Flowers under the kitchen window, along the porch, on the far side.
    for i in 0..5 {
        let x = WING[0] + 0.45 + 0.72 * i as f32;
        let plant = [
            Plant::Hollyhock(1.25),
            Plant::Lavender(1.0),
            Plant::Rose(1.2),
            Plant::Lavender(1.0),
            Plant::Hollyhock(1.35),
        ][i];
        bed = bed.with(plant, [x, 0.0, WING_Z - 0.42], 12.0 * i as f32);
    }
    for i in 0..4 {
        let z = -0.9 + 1.35 * i as f32;
        let plant = if i % 2 == 0 {
            Plant::Lavender(1.0)
        } else {
            Plant::Hollyhock(1.7)
        };
        bed = bed.with(plant, [PORCH_X - 0.38, 0.0, z], 90.0).with(
            Plant::Tuft(0.6),
            [PORCH_X - 0.42, 0.0, z + 0.65],
            90.0,
        );
    }
    bed = bed.all([
        (Plant::Sunflower(2.1), [X1 + 0.45, 0.0, 2.15], -90.0),
        (Plant::Sunflower(2.3), [X1 + 0.48, 0.0, 4.10], -90.0),
        (Plant::Bean(2.2), [X1 + 0.45, 0.0, 2.75], -90.0),
        (Plant::Gourd(0.42), [-2.25, 0.0, PORCH_Z - 0.42], 0.0),
        (Plant::Gourd(0.32), [-2.62, 0.0, PORCH_Z - 0.36], 60.0),
        (Plant::Gourd(0.36), [0.52, 0.0, PORCH_Z - 0.42], 20.0),
        (Plant::Gourd(0.24), [0.38, 0.19, PORCH_Z - 0.20], 20.0),
        (Plant::Lavender(1.0), [-3.35, 0.0, PORCH_Z - 0.30], 0.0),
        (Plant::Hollyhock(1.5), [-3.95, 0.0, PORCH_Z - 0.32], 0.0),
        (Plant::Tuft(0.7), [7.75, 0.0, -2.2], 0.0),
        (Plant::Tuft(0.6), [6.6, 0.0, -2.1], 0.0),
        (Plant::Tuft(0.6), [5.85, 0.0, 1.2], 0.0),
        (Plant::Chard(1.0), [-1.6, 0.0, Z1 + 0.55], 180.0),
        (Plant::Lettuce(1.0), [-2.2, 0.0, Z1 + 0.60], 180.0),
        (Plant::Lettuce(0.9), [-2.9, 0.0, Z1 + 0.55], 180.0),
        (Plant::Tomato(1.4), [1.9, 0.0, Z1 + 0.50], 180.0),
        (Plant::Tomato(1.5), [2.7, 0.0, Z1 + 0.52], 180.0),
        (Plant::Sunflower(2.0), [4.3, 0.0, Z1 + 0.50], 180.0),
        (Plant::Tuft(0.6), [-2.9, 0.0, 6.7], 180.0),
        (Plant::Tuft(0.6), [2.6, 0.0, 7.0], 180.0),
    ]);
    parts.push(bed.grown());
    parts
}

fn build_tree() -> Generator {
    let root = firm(slab(
        [X1 - X0 - 0.3, FLOOR - 0.06, Z1 - Z0 - 0.3],
        [(X0 + X1) / 2.0, FLOOR / 2.0 - 0.05, (Z0 + Z1) / 2.0],
        Coat::Stone,
    ));
    let mut parts = vec![
        footing(
            X1 - X0,
            Z1 - WING_Z,
            [(X0 + X1) / 2.0, (Z1 + WING_Z) / 2.0],
            9.0,
        ),
        footing(
            X0 - PORCH_X - 0.04,
            PORCH_BACK - PORCH_Z,
            [(X0 + PORCH_X) / 2.0 + 0.12, (PORCH_BACK + PORCH_Z) / 2.0],
            9.0,
        ),
    ];
    parts.push(firm(slab(
        [1.5, 0.30, 0.55],
        [0.75, 0.10, Z1 + 0.30],
        Coat::PaleStone,
    )));
    parts.extend(house());
    parts.extend(chimney());
    parts.extend(openings());
    parts.extend(porch());
    parts.extend(life());
    let mut root = nest(root, bind(parts));
    attach(
        &mut root,
        fx::chimney_smoke([STACK[0], STACK[1] + 0.35, STACK[2]], 0xFA12_0001),
    );
    root
}
