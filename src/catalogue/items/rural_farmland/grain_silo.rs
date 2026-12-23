//! Grain silo - a Rural/Farmland secondary (#972). A tall round silo of
//! staves in barn red, hooped with iron on a drum of fieldstone, under a
//! bell-cast roof of slates. Two flights of painted geese go round it, up
//! where everybody in the valley sees them: the quilt's oldest pattern. A
//! boarded ladder shaft climbs its side. At its foot the grain runs into a
//! cart, and the hens have found what was spilled.

use std::f32::consts::PI;

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, bind_walls, boss, carried, cuboid_tapered_xz, cushion, cut_round, firm, footing_disc,
    hoop, id_quat, limb, nest, prim, quat_y, slab, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::{cat, hen};
use super::carpentry::{Window, ladder, lantern, rod, stood};
use super::coats::{Coat, RED, SLATE};
use super::quilts::{Hex, cutout};
use super::yard::{cartwheel, pail};

pub struct GrainSilo;

impl CatalogueEntry for GrainSilo {
    fn slug(&self) -> &'static str {
        "grain_silo"
    }
    fn name(&self) -> &'static str {
        "Grain Silo"
    }
    fn description(&self) -> &'static str {
        "Tall red stave silo on fieldstone, geese flying round its painted band, grain running into a waiting cart."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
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
            clearance: 5.0,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The plinth's height, the walls' top, and the staves' radius.
const FOOT: f32 = 1.10;
const EAVE: f32 = 13.3;
const R: f32 = 2.42;
/// How many flat sides it has, a painted goose to each.
const SIDES: u32 = 28;
/// From the axis to the middle of a flat side, as a share of the radius.
const FLAT: f32 = 0.9937;

/// A painted band round the staves from `low` to `high`: a ground with a row
/// of triangles on it, one a side, that fly round it.
fn band(low: f32, high: f32, ground: Coat, geese: [Coat; 2]) -> Vec<Generator> {
    let r = R + 0.022;
    let ring = [(r - 0.10, low), (r, low), (r, high), (r - 0.10, high)];
    let mut parts = vec![cut_round(&ring, SIDES, [0.0; 3], ground)];
    let wide = 2.0 * r * (PI / SIDES as f32).sin();
    let tall = high - low;
    let goose = [
        [-wide * 0.47, tall * 0.12],
        [wide * 0.47, tall * 0.12],
        [wide * 0.47, tall * 0.88],
    ];
    let mut sheets = Vec::new();
    for i in 0..SIDES as usize {
        let yaw = 360.0 * (i as f32 + 0.5) / SIDES as f32;
        let one = cutout(&goose, [0.0, low, -r * FLAT - 0.008], geese[i % 2]);
        sheets.extend(stood(vec![one], [0.0; 3], yaw));
    }
    parts.extend(bind(sheets));
    parts
}

fn body() -> Vec<Generator> {
    let staves = [
        (0.0, FOOT),
        (R, FOOT),
        (R, EAVE),
        (R - 0.10, EAVE + 0.02),
        (0.0, EAVE + 0.02),
    ];
    let mut parts = vec![firm(cut_round(
        &staves,
        SIDES,
        [0.0; 3],
        Coat::Upright(RED),
    ))];
    for y in [1.35, 2.75, 4.30, 6.20, 9.30] {
        parts.push(hoop(
            [R + 0.012, 0.038],
            [6, SIDES],
            [0.0, y, 0.0],
            Coat::Iron,
        ));
    }
    parts.extend(band(10.10, 10.95, Coat::Milk, [Coat::Indigo, Coat::Red]));
    parts.extend(band(11.85, 12.70, Coat::Milk, [Coat::Gold, Coat::Indigo]));
    // The sign the farm goes by, on a drum of its own that sits on the staves.
    let sign = {
        let mut on = vec![firm(slab([1.10, 1.10, 0.34], [0.0, 0.0, 0.17], Coat::Red))];
        on.extend(bind(Hex::Compass.sign(
            0.92,
            [0.0; 3],
            [Coat::Milk, Coat::Indigo],
            [Coat::Gold, Coat::Milk, Coat::Red],
        )));
        on
    };
    parts.extend(stood(
        carried(sign, [0.0, 0.0, -R - 0.16], id_quat(), 1.0),
        [0.0, 7.72, 0.0],
        -14.0,
    ));
    // The roof: slates on a bell's line, a turret for the air.
    let roof = [
        (2.30, EAVE - 0.02),
        (R + 0.42, EAVE - 0.06),
        (R + 0.44, EAVE + 0.04),
        (2.28, EAVE + 0.44),
        (1.72, EAVE + 1.10),
        (1.10, EAVE + 1.98),
        (0.52, EAVE + 2.72),
        (0.0, EAVE + 2.80),
    ];
    parts.push(firm(thrown(&roof, SIDES, [0.0; 3], Coat::Scales(SLATE))));
    let top = EAVE + 2.66;
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.44, 0.0),
            (0.40, 0.62),
            (0.50, 0.64),
            (0.50, 0.72),
            (0.0, 0.72),
        ],
        12,
        [0.0, top, 0.0],
        Coat::Milk,
    ));
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.66, 0.0),
            (0.42, 0.18),
            (0.16, 0.62),
            (0.0, 0.70),
        ],
        12,
        [0.0, top + 0.70, 0.0],
        Coat::Scales(SLATE),
    ));
    parts.push(boss(
        [0.10; 3],
        [8, 12],
        [0.0, top + 1.44, 0.0],
        Coat::Copper,
    ));
    parts.push(rod(
        [0.0, top + 1.4, 0.0],
        [0.0, top + 1.95, 0.0],
        [0.030, 0.010],
        Coat::Copper,
    ));
    parts
}

/// The boarded shaft up its side, its ladder inside, small lights over one
/// another, a gable of its own over the eaves.
fn shaft() -> Vec<Generator> {
    const WIDE: f32 = 1.05;
    const DEEP: f32 = 0.95;
    let mut walls = Vec::new();
    let z = -R - DEEP / 2.0 + 0.16;
    let top = EAVE + 0.55;
    for e in [-1.0f32, 1.0] {
        walls.push(firm(slab(
            [0.10, top - 2.60, DEEP],
            [e * (WIDE / 2.0 - 0.05), (top + 2.60) / 2.0, z],
            Coat::Upright(RED),
        )));
        walls.push(slab(
            [0.14, top - 2.58, 0.14],
            [
                e * (WIDE / 2.0 - 0.025),
                (top + 2.60) / 2.0,
                z - DEEP / 2.0 + 0.01,
            ],
            Coat::Milk,
        ));
    }
    walls.push(firm(slab(
        [WIDE - 0.12, top - 2.62, 0.08],
        [0.0, (top + 2.60) / 2.0, z - DEEP / 2.0 + 0.08],
        Coat::Upright(RED),
    )));
    walls.push(slab(
        [WIDE + 0.10, 0.14, DEEP + 0.09],
        [0.0, 2.60, z - 0.02],
        Coat::Milk,
    ));
    let light = Window {
        size: [0.42, 0.50],
        panes: [2, 2],
        trim: Coat::Milk,
        shutters: None,
        curtains: None,
    };
    for i in 0..4 {
        walls.extend(light.of([0.0, 4.2 + 2.6 * i as f32, z - DEEP / 2.0 + 0.04], -0.005));
    }
    walls.extend(ladder(
        [0.0, FOOT - 0.9, z - 0.30],
        [0.0, 3.0, z + 0.10],
        0.44,
        Coat::Grey,
    ));
    let mut parts = bind_walls(walls);
    parts.push(
        super::carpentry::Roof {
            line: &[[0.0, 0.62], [WIDE / 2.0 + 0.16, -0.06]],
            long: DEEP + 1.0,
            out: 0.10,
            tiles: Coat::Scales(SLATE),
            trim: Coat::Milk,
        }
        .of([0.0, top, z + 0.42]),
    );
    parts.push(firm(prim(
        cuboid_tapered_xz([WIDE - 0.01, 0.58, 0.10], [0.99, 0.0], Coat::Red.into()),
        [0.0, top + 0.27, z - DEEP / 2.0 + 0.094],
        id_quat(),
    )));
    parts
}

/// The cart under the spout, heaped with grain, and who has come to it.
fn cart() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut boards = vec![firm(slab([1.90, 0.08, 1.10], [0.0, 0.72, 0.0], Coat::Oak))];
    for e in [-1.0f32, 1.0] {
        boards.push(firm(slab(
            [1.96, 0.42, 0.06],
            [0.0, 0.94, e * 0.55],
            Coat::Indigo,
        )));
        boards.push(slab([2.02, 0.06, 0.09], [0.0, 1.16, e * 0.55], Coat::Gold));
        boards.push(firm(slab(
            [0.06, 0.40, 1.04],
            [e * 0.95, 0.93, 0.0],
            Coat::Indigo,
        )));
        boards.push(slab([0.09, 0.06, 1.06], [e * 0.95, 1.150, 0.0], Coat::Gold));
        boards.push(rod(
            [e * 0.42, 0.68, -0.05],
            [e * 0.36, 0.60, 1.0],
            [0.040; 2],
            Coat::Oak,
        ));
        boards.push(rod(
            [0.90, 0.70, e * 0.42],
            [2.55, 0.30, e * 0.30],
            [0.050, 0.034],
            Coat::Oak,
        ));
    }
    boards.push(rod(
        [0.0, 0.62, -0.72],
        [0.0, 0.62, 0.72],
        [0.055; 2],
        Coat::Iron,
    ));
    parts.extend(bind_walls(boards));
    for e in [-1.0f32, 1.0] {
        parts.extend(carried(
            cartwheel(0.62, 10, [Coat::Red, Coat::Gold]),
            [0.0, 0.62, e * 0.70],
            quat_y(if e < 0.0 { 0.0 } else { PI }),
            1.0,
        ));
    }
    parts.push(cushion(
        [0.90, 0.40, 0.50],
        [1.0, 0.7],
        [8, 18],
        [-0.02, 1.02, 0.0],
        Coat::Hay,
    ));
    parts
}

fn build_tree() -> Generator {
    let root = firm(cut_round(
        &[
            (0.0, 0.0),
            (R + 0.46, 0.0),
            (R + 0.34, FOOT - 0.10),
            (0.0, FOOT - 0.10),
        ],
        SIDES,
        [0.0; 3],
        Coat::Fieldstone,
    ));
    let mut parts = vec![footing_disc(R + 0.50, 5.0)];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (R + 0.44, 0.0),
            (R + 0.44, 0.12),
            (R + 0.16, 0.18),
            (0.0, 0.18),
        ],
        SIDES,
        [0.0, FOOT - 0.13, 0.0],
        Coat::PaleStone,
    )));
    parts.extend(body());
    // The shaft stands off the front, so that the front keeps its door.
    parts.extend(stood(shaft(), [0.0; 3], (-0.95f32).to_degrees()));
    // The spout: out of the staves, down over the cart.
    let to = quat_y(0.42);
    let mut spout = vec![
        limb(
            &[
                [0.0, 3.05, -2.20, 0.26],
                [0.0, 2.85, -2.75, 0.24],
                [0.0, 2.42, -3.20, 0.20],
                [0.0, 2.05, -3.34, 0.17],
            ],
            [12, 2],
            Coat::Zinc,
        ),
        hoop([0.175, 0.030], [6, 14], [0.0, 2.05, -3.34], Coat::Iron),
        // What runs out of it.
        limb(
            &[
                [0.0, 2.10, -3.34, 0.115],
                [0.0, 1.70, -3.37, 0.075],
                [0.0, 1.32, -3.37, 0.14],
            ],
            [10, 2],
            Coat::Straw,
        ),
    ];
    spout.extend(bind(vec![
        rod(
            [-0.15, 3.75, -2.40],
            [-0.13, 2.62, -3.02],
            [0.020; 2],
            Coat::Iron,
        ),
        rod(
            [0.15, 3.75, -2.40],
            [0.13, 2.62, -3.02],
            [0.020; 2],
            Coat::Iron,
        ),
    ]));
    parts.extend(carried(spout, [0.0; 3], to, 1.0));
    let under = crate::catalogue::items::util::turned(to, [0.0, 0.0, -3.42]);
    parts.extend(carried(cart(), under, quat_y(0.42), 1.0));
    // A door in the plinth, a lantern over it.
    let door = -R - 0.36;
    let mut small = vec![
        slab([1.02, 0.94, 0.12], [0.0, 0.46, door + 0.03], Coat::Milk),
        slab([0.80, 0.84, 0.10], [0.0, 0.43, door - 0.015], Coat::Indigo),
        super::quilts::Figure::Heart.cut([0.26, 0.26], [0.0, 0.32, door - 0.072], Coat::Milk),
        rod(
            [-0.32, 0.45, door - 0.05],
            [-0.32, 0.45, door - 0.10],
            [0.022; 2],
            Coat::Iron,
        ),
    ];
    small.push(rod(
        [0.62, 2.45, -R + 0.05],
        [0.62, 2.48, -R - 0.42],
        [0.022; 2],
        Coat::Iron,
    ));
    parts.extend(carried(bind(small), [0.0; 3], quat_y(0.0), 1.0));
    parts.extend(lantern([0.62, 2.47, -R - 0.36], 0.05, Some(2.0)));
    // Sacks, a scoop, a pail; what fell beside the cart.
    let sack = |at: [f32; 3], yaw: f32, tall: f32| {
        let bag = vec![
            cushion(
                [0.21, 0.27 * tall, 0.17],
                [0.6, 0.85],
                [8, 14],
                [0.0, 0.26 * tall, 0.0],
                Coat::Burlap,
            ),
            rod(
                [0.0, 0.46 * tall, 0.0],
                [0.0, 0.62 * tall, 0.0],
                [0.10, 0.05],
                Coat::Burlap,
            ),
            rod(
                [0.0, 0.60 * tall, 0.0],
                [0.0, 0.70 * tall, 0.0],
                [0.045, 0.10],
                Coat::Burlap,
            ),
        ];
        stood(bag, at, yaw)
    };
    parts.extend(sack([1.12, 0.0, -3.12], 20.0, 1.0));
    parts.extend(sack([1.55, 0.0, -2.95], -30.0, 0.92));
    parts.extend(sack([1.34, 0.44, -3.02], 80.0, 0.88));
    parts.extend(carried(
        pail(0.15, Coat::Zinc, Coat::Straw),
        [0.78, 0.0, -3.42],
        quat_y(0.5),
        1.0,
    ));
    parts.push(cushion(
        [0.42, 0.045, 0.34],
        [1.0; 2],
        [6, 14],
        [-0.62, 0.0, -3.70],
        Coat::Straw,
    ));
    parts.extend(stood(hen(true), [-0.52, 0.02, -4.05], 190.0));
    parts.extend(stood(hen(false), [-0.05, 0.0, -3.75], 60.0));
    parts.extend(stood(cat(Coat::Crow), [1.42, 0.86, -3.0], 15.0));
    let mut bed = Garden::new(0x5110);
    for (i, yaw) in [110.0f32, 128.0, 141.0, 165.0, 198.0, 214.0, 236.0]
        .into_iter()
        .enumerate()
    {
        let turn = yaw.to_radians();
        let at = [-(R + 0.72) * turn.sin(), 0.0, -(R + 0.72) * turn.cos()];
        let plant = match i % 3 {
            0 => Plant::Hollyhock(1.5),
            1 => Plant::Sunflower(1.8),
            _ => Plant::Wheat(0.8),
        };
        bed = bed.with(plant, at, -yaw);
        let by = [at[0] * 1.06 + 0.2, 0.0, at[2] * 1.05];
        bed = bed.with(Plant::Tuft(0.6), by, yaw);
    }
    parts.push(bed.grown());
    nest(root, bind(parts))
}
