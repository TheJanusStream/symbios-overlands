//! Beach house - a resort secondary (#972): a villa somebody built with a
//! first novel's money. Lemon boards and white fretwork, a round turret with
//! a turquoise dome at one corner, a veranda under scalloped arches at the
//! other and a balcony on the veranda. A sunburst fills the gable. Round the
//! back are the kitchen's awning, a trellis in flower and a bicycle.
//!
//! It looks to the water.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::steampunk::wrought::arc;
use crate::catalogue::items::util::{
    boss, cut_round, firm, footing, footing_disc, id_quat, nest, plus, quat_mul, quat_x, quat_y,
    slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::{lemonade, oleander, palm, tub};
use super::coats::{CORAL, Coat, Hue, TURQUOISE, WHITE};
use super::domes::{Swell, dome, fringe, ring};
use super::icing::{
    Arch, Awning, Head, Icing, balustrade, bound, column, door, knob, lattice, rail, row, scallops,
    shell, slope, steps, verge, window,
};

pub struct BeachHouse;

impl CatalogueEntry for BeachHouse {
    fn slug(&self) -> &'static str {
        "beach_house"
    }
    fn name(&self) -> &'static str {
        "Beach House"
    }
    fn description(&self) -> &'static str {
        "A lemon villa with a domed turret, a veranda of scalloped arches and a sunburst gable."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 6.0;
const FLOOR: f32 = 0.66;
/// The house: its middle on X, half its width, its front and back, the
/// height of its eaves and of its ridge.
const MID: f32 = 0.7;
const HALF: f32 = 3.0;
const WALL: [f32; 2] = [-1.0, 3.9];
const EAVES: f32 = 3.72;
const RIDGE: f32 = 6.30;
/// The turret's middle and radius, and its cornice.
const TURRET: [f32; 2] = [-2.62, -1.30];
const ROUND: f32 = 1.40;
const TOWER: f32 = 5.45;
/// The veranda: its left end, its right end, its front, and the balcony on
/// it.
const PORCH: [f32; 3] = [-1.20, 3.70, -3.15];
const BALCONY: f32 = 3.62;

const LEMON_BOARDS: Coat = Coat::Lying(Hue::Lemon, 0.15);

fn walls() -> Vec<Generator> {
    let depth = WALL[1] - WALL[0];
    let mid = (WALL[0] + WALL[1]) / 2.0;
    let mut parts = vec![firm(slab(
        [2.0 * HALF, EAVES - FLOOR + 0.12, depth],
        [MID, (EAVES + FLOOR - 0.12) / 2.0, mid],
        LEMON_BOARDS,
    ))];
    parts.push(firm(slab(
        [2.0 * HALF + 0.12, FLOOR, depth + 0.12],
        [MID, FLOOR / 2.0 - 0.03, mid],
        Coat::Stucco(Hue::White),
    )));
    parts.push(footing(
        2.0 * HALF,
        depth + 1.8,
        [MID, mid - 0.9],
        CLEARANCE,
    ));
    let mut trim = Icing::new();
    // Gables, white corner boards, a band under the eaves.
    for z in [WALL[0] - 0.002, WALL[1] + 0.002] {
        trim.sheet(
            LEMON_BOARDS,
            &[
                [MID - HALF, EAVES - 0.05],
                [MID + HALF, EAVES - 0.05],
                [MID, RIDGE - 0.05],
            ],
            z,
        );
    }
    for x in [MID - HALF, MID + HALF] {
        for z in WALL {
            trim.block(
                WHITE,
                [0.17, EAVES - FLOOR - 0.02, 0.17],
                [x, (EAVES + FLOOR - 0.02) / 2.0, z],
            );
        }
        trim.block(WHITE, [0.09, 0.20, depth], [x, EAVES - 0.28, mid]);
    }
    trim.block(
        WHITE,
        [2.0 * HALF, 0.17, 0.09],
        [MID, EAVES - 0.12, WALL[1] + 0.01],
    );
    parts.push(trim.here());
    // The roof of coral scales, its verge in fretwork.
    let [front, back] = [WALL[0] - 0.55, WALL[1] + 0.42];
    let rise = (RIDGE - EAVES) / HALF;
    let out = HALF + 0.46;
    for e in [-1.0, 1.0] {
        parts.push(firm(slope(
            [
                MID + e * out,
                RIDGE - rise * out + 0.13,
                (front + back) / 2.0,
            ],
            [MID, RIDGE + 0.13, (front + back) / 2.0],
            [back - front, 0.12],
            Coat::Scales(Hue::Coral),
        )));
    }
    let fret = verge(out, rise * out, 0.17, [WHITE; 2]);
    parts.push(fret.part([MID, RIDGE + 0.02, front - 0.02], id_quat()));
    parts.push(fret.part([MID, RIDGE + 0.02, back + 0.02], quat_y(PI)));
    let mut crest = Icing::new();
    crest.block(WHITE, [0.20, 0.09, back - front + 0.10], [0.0, 0.0, 0.0]);
    let mut pearl = Icing::new();
    pearl.set(&knob(WHITE, 0.085), [0.0, 0.12, 0.0], id_quat());
    crest.set(&row(&pearl, 13, 0.44), [0.0; 3], quat_y(FRAC_PI_2));
    parts.push(crest.part([MID, RIDGE + 0.13, (front + back) / 2.0], id_quat()));
    for z in [front, back] {
        parts.push(super::domes::finial([MID, RIDGE + 0.15, z], 0.62));
    }
    parts
}

fn turret() -> Vec<Generator> {
    let [x, z] = TURRET;
    let at = |y: f32| [x, y, z];
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (ROUND, 0.0),
                (ROUND, TOWER - 0.4),
                (0.0, TOWER - 0.4),
            ],
            28,
            at(0.4),
            LEMON_BOARDS,
        )),
        firm(cut_round(
            &[
                (0.0, 0.0),
                (ROUND + 0.09, 0.0),
                (ROUND + 0.09, FLOOR - 0.06),
                (ROUND + 0.02, FLOOR + 0.03),
                (0.0, FLOOR + 0.03),
            ],
            28,
            at(0.0),
            Coat::Stucco(Hue::White),
        )),
        footing_disc(1.2, 3.0),
    ];
    parts[2].transform.translation = {
        let Fp3([_, y, _]) = parts[2].transform.translation;
        Fp3([x, y, z])
    };
    parts.push(ring(at(3.30), ROUND, [0.10, 0.17], 28));
    let mut round = Icing::new();
    let low = window([0.66, 1.28], Head::Round, 3, None);
    let high = window([0.66, 0.92], Head::Round, 2, None);
    let badge = shell(0.26, 7, [Coat::Paint(Hue::Shell), WHITE], WHITE);
    for (i, yaw) in [0.0, FRAC_PI_4, 2.0 * FRAC_PI_4, 3.0 * FRAC_PI_4]
        .into_iter()
        .enumerate()
    {
        let mut one = Icing::new();
        let near = -ROUND - 0.012;
        if i < 3 {
            one.set(&low, [0.0, FLOOR + 0.42, near], id_quat());
        }
        one.set(&high, [0.0, 3.78, near], id_quat());
        one.set(&badge, [0.0, 2.92, near - 0.02], id_quat());
        round.set(&one, [0.0; 3], quat_y(yaw));
    }
    parts.push(round.part(at(0.0), id_quat()));
    parts.push(ring(at(TOWER - 0.06), ROUND, [0.24, 0.28], 28));
    parts.push(fringe(at(TOWER + 0.07), ROUND + 0.20, 0.20, 28, [WHITE; 2]));
    parts.extend(dome(
        at(TOWER + 0.20),
        [ROUND * 0.98, 1.95],
        Swell::Onion,
        28,
        8,
        Hue::Turquoise,
    ));
    parts
}

/// The veranda, its arches, the balcony on it.
fn porch() -> Vec<Generator> {
    let [x0, x1, z] = PORCH;
    let [wide, mid] = [x1 - x0, (x0 + x1) / 2.0];
    let deep = WALL[0] - z;
    let zm = (z + WALL[0]) / 2.0;
    let mut parts = vec![firm(slab(
        [wide + 0.24, 0.13, deep + 0.10],
        [mid, FLOOR - 0.065, zm - 0.06],
        Coat::Lying(Hue::Deck, 0.13),
    ))];
    let bays = 3;
    let bay = wide / bays as f32;
    let front = z + 0.06;
    let arch = |long: f32| {
        Arch {
            long,
            wide: long - 0.34,
            spring: 1.74,
            top: 2.80,
            thick: 0.13,
            head: Head::Foils(5),
        }
        .draw(WHITE, TURQUOISE)
    };
    let mut screen = Icing::new();
    screen.set(&row(&arch(bay), bays, bay), [mid, FLOOR, front], id_quat());
    screen.set(
        &arch(deep - 0.10),
        [x1 - 0.02, FLOOR, zm + 0.02],
        quat_y(-FRAC_PI_2),
    );
    let mut post = Icing::new();
    post.set(&column(WHITE, 0.068, 1.80), [0.0; 3], id_quat());
    post.block(WHITE, [0.19, 1.02, 0.19], [0.0, 2.30, 0.0]);
    let posts: Vec<[f32; 3]> = (0..=bays)
        .map(|i| [x0 + bay * i as f32, FLOOR, front])
        .collect();
    for at in &posts {
        screen.set(&post, *at, id_quat());
        parts.push(firm(slab(
            [0.12, 1.70, 0.12],
            plus(*at, [0.0, 0.86, 0.0]),
            WHITE,
        )));
    }
    // The foot in lattice, tongues and a cornice under the balcony.
    for i in 0..bays {
        if i == 1 {
            continue;
        }
        let x = x0 + bay * (i as f32 + 0.5);
        screen.set(
            &lattice(WHITE, bay - 0.16, FLOOR - 0.12),
            [x, 0.0, front],
            id_quat(),
        );
    }
    screen.set(
        &lattice(WHITE, deep - 0.2, FLOOR - 0.12),
        [x1 + 0.02, 0.0, zm],
        quat_y(-FRAC_PI_2),
    );
    for i in [0, bays - 1] {
        let x = x0 + bay * (i as f32 + 0.5);
        let mut fence = Icing::new();
        fence.set(
            &balustrade(WHITE, bay - 0.24, 0.84, false),
            [0.0; 3],
            id_quat(),
        );
        screen.set(&fence, [x, FLOOR, front], id_quat());
        parts.push(rail(bay, 0.84, [x, FLOOR, front], 0.0));
    }
    parts.push(screen.here());
    let top = BALCONY;
    parts.push(firm(slab(
        [wide + 0.34, 0.14, deep + 0.16],
        [mid, top - 0.07, zm - 0.08],
        WHITE,
    )));
    let mut edge = Icing::new();
    edge.set(
        &scallops(wide + 0.30, 0.15, 24, [WHITE, TURQUOISE]),
        [mid, top - 0.12, z - 0.105],
        id_quat(),
    );
    edge.set(
        &scallops(deep + 0.1, 0.15, 10, [WHITE, TURQUOISE]),
        [x1 + 0.155, top - 0.12, zm - 0.05],
        quat_y(-FRAC_PI_2),
    );
    edge.set(
        &balustrade(WHITE, wide, 0.92, true),
        [mid, top, z + 0.05],
        id_quat(),
    );
    for x in [x0 + 0.02, x1 - 0.02] {
        edge.set(
            &balustrade(WHITE, deep - 0.35, 0.92, false),
            [x, top, zm + 0.10],
            quat_y(FRAC_PI_2),
        );
        parts.push(rail(deep - 0.1, 0.92, [x, top, zm], FRAC_PI_2));
    }
    parts.push(rail(wide, 0.92, [mid, top, z + 0.05], 0.0));
    parts.push(edge.here());
    // Doors and windows of both floors.
    let face = WALL[0];
    let mut openings = Icing::new();
    openings.set(
        &door([1.10, 1.92], Head::Round, TURQUOISE),
        [mid, FLOOR, face],
        id_quat(),
    );
    let glazed = window([0.72, 1.34], Head::Round, 3, None);
    openings.set(&glazed, [mid + bay, FLOOR + 0.62, face], id_quat());
    openings.set(
        &door([0.92, 1.42], Head::Round, TURQUOISE),
        [MID, top, face],
        id_quat(),
    );
    parts.push(openings.here());
    parts.extend(steps(
        [mid, FLOOR, z - 0.03],
        0.0,
        1.72,
        1,
        0.38,
        [Coat::Stucco(Hue::White), Coat::Paint(Hue::Deck)],
    ));
    for e in [-1.0, 1.0] {
        parts.extend(tub(
            [mid + e * 1.22, 0.0, z - 0.42],
            0.27,
            Coat::Bloom,
            [0.42, 0.86],
        ));
    }
    // A globe hangs in the veranda's middle.
    let lamp = [mid, FLOOR + 2.30, zm];
    let mut chain = Icing::new();
    chain.bar(
        Coat::Brass,
        plus(lamp, [0.0, 0.10, 0.0]),
        plus(lamp, [0.0, 0.52, 0.0]),
        0.022,
    );
    chain.stump(
        TURQUOISE,
        [0.20, 0.07, 0.20],
        plus(lamp, [0.0, 0.13, 0.0]),
        id_quat(),
        0.5,
    );
    parts.push(chain.here());
    parts.push(lit(
        boss([0.13; 3], [8, 12], lamp, Coat::Globe),
        Lamp::Bulb { over: 2.3 },
    ));
    // A wicker chair and a table with a glass.
    let seat = [x1 - 0.80, FLOOR, zm + 0.10];
    parts.push(wicker().part(seat, quat_y(0.35)));
    let table = [x1 - 1.55, FLOOR, zm - 0.12];
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.17, 0.0),
            (0.03, 0.05),
            (0.03, 0.48),
            (0.26, 0.50),
            (0.26, 0.54),
            (0.0, 0.54),
        ],
        18,
        table,
        WHITE,
    ));
    parts.extend(lemonade(plus(table, [0.05, 0.54, -0.04])));
    parts
}

/// A wicker armchair with a cushion, on the origin, facing the front.
fn wicker() -> Icing {
    let mut w = Icing::new();
    let straw = Coat::Straw;
    w.stump(
        straw,
        [0.62, 0.38, 0.58],
        [0.0, 0.19, 0.0],
        quat_x(PI),
        0.10,
    );
    for i in 0..7 {
        let a = PI * (i as f32 / 6.0);
        let (s, c) = a.sin_cos();
        // No two feet at one height in the seat.
        let foot = 0.372 - 0.005 * (i % 2) as f32;
        let high = 0.72 + 0.38 * s - foot;
        w.block_turned(
            straw,
            [0.185, high, 0.045],
            [0.30 * c, foot + high / 2.0, 0.05 + 0.24 * s],
            quat_y(FRAC_PI_2 - a),
        );
        w.block_turned(
            WHITE,
            [0.195, 0.045, 0.070],
            [0.30 * c, foot + high, 0.05 + 0.24 * s],
            quat_y(FRAC_PI_2 - a),
        );
    }
    w.block(
        Coat::Cloth(Hue::Rose),
        [0.48, 0.10, 0.44],
        [0.0, 0.42, -0.03],
    );
    w
}

/// A bicycle on its stand, along X about the origin.
fn bicycle() -> Icing {
    let mut wheel = Icing::new();
    wheel.strap(
        Coat::Iron,
        &arc([0.0; 2], 0.31, [0.0, TAU], 15),
        [0.030; 2],
        0.030,
        0.0,
    );
    for i in 0..4 {
        let a = PI * i as f32 / 4.0;
        let (s, c) = a.sin_cos();
        wheel.bar(
            WHITE,
            [0.30 * c, 0.30 * s, 0.0],
            [-0.30 * c, -0.30 * s, 0.0],
            0.007,
        );
    }
    let paint = CORAL;
    let [rear, fore] = [[-0.50, 0.325, 0.0], [0.52, 0.325, 0.0]];
    let [crank, saddle, head] = [[-0.06, 0.30, 0.0], [-0.22, 0.80, 0.0], [0.34, 0.84, 0.0]];
    let mut w = Icing::new();
    w.set(&wheel, rear, id_quat());
    w.set(&wheel, fore, id_quat());
    // No two of a thickness where they meet, nor any of the tyres'.
    for (i, (a, b)) in [
        (rear, crank),
        (rear, saddle),
        (crank, saddle),
        (crank, head),
        ([-0.19, 0.70, 0.0], head),
        (head, fore),
    ]
    .into_iter()
    .enumerate()
    {
        w.bar(paint, a, b, 0.040 - 0.0028 * i as f32);
    }
    w.bar(Coat::Iron, [0.35, 0.79, 0.0], [0.46, 0.80, 0.0], 0.020);
    w.bar(Coat::Iron, saddle, [-0.25, 0.92, 0.0], 0.022);
    w.stump(
        Coat::Paint(Hue::Teak),
        [0.24, 0.06, 0.16],
        [-0.24, 0.94, 0.0],
        id_quat(),
        0.3,
    );
    w.bar(Coat::Iron, head, [0.30, 1.00, 0.0], 0.022);
    w.bar(Coat::Iron, [0.30, 1.00, -0.24], [0.30, 1.00, 0.24], 0.022);
    for e in [-1.0, 1.0] {
        w.bar(
            Coat::Paint(Hue::Teak),
            [0.30, 1.00, e * 0.24],
            [0.18, 0.98, e * 0.26],
            0.028,
        );
    }
    w.block(Coat::Straw, [0.22, 0.17, 0.32], [0.54, 0.86, 0.0]);
    w.block(
        Coat::Cloth(Hue::Lemon),
        [0.18, 0.05, 0.28],
        [0.54, 0.95, 0.0],
    );
    w
}

/// Sides and back.
fn sides() -> Vec<Generator> {
    let mut parts = Vec::new();
    let right = MID + HALF;
    let glazed = window([0.82, 1.20], Head::Round, 2, Some(TURQUOISE));
    let mut w = Icing::new();
    for z in [0.45, 2.65] {
        w.set(&glazed, [right, FLOOR + 0.80, z], quat_y(-FRAC_PI_2));
    }
    w.set(&glazed, [MID - HALF, FLOOR + 0.80, 2.30], quat_y(FRAC_PI_2));
    // The kitchen: a door under an awning, a window beside it, one above.
    let back = WALL[1];
    w.set(
        &door([0.92, 1.95], Head::Flat, TURQUOISE),
        [MID + 1.35, FLOOR, back],
        quat_y(PI),
    );
    w.set(
        &Awning {
            wide: 1.75,
            out: 0.95,
            fall: 0.42,
            skirt: 0.17,
            stripes: 7,
            coats: [Coat::Cloth(Hue::Aqua), Coat::Cloth(Hue::White)],
        }
        .draw(),
        [MID + 1.35, FLOOR + 2.62, back + 0.03],
        quat_y(PI),
    );
    w.set(&glazed, [MID - 1.25, FLOOR + 0.80, back], quat_y(PI));
    w.set(
        &window([0.80, 0.62], Head::Round, 2, None),
        [MID, EAVES + 0.42, back],
        quat_y(PI),
    );
    parts.push(w.here());
    parts.extend(steps(
        [MID + 1.35, FLOOR, back + 0.07],
        PI,
        1.30,
        1,
        0.36,
        [Coat::Stucco(Hue::White), Coat::Paint(Hue::Deck)],
    ));
    // A trellis in flower at the back's far corner, up to the eaves.
    let mut climb = Icing::new();
    climb.set(&lattice(WHITE, 0.96, 2.70), [0.0, 0.30, 0.0], id_quat());
    let tuft = oleander(0.30, 0.34, Coat::Paint(Hue::Rose), 6);
    for (i, [x, y]) in [
        [-0.22, 0.50],
        [0.20, 0.95],
        [-0.16, 1.45],
        [0.24, 1.90],
        [-0.05, 2.45],
    ]
    .into_iter()
    .enumerate()
    {
        climb.set(
            &tuft,
            [x, y, -0.16],
            quat_mul(quat_y(1.3 * i as f32), quat_x(-0.3)),
        );
    }
    parts.push(climb.part([MID - HALF + 0.44, 0.0, back + 0.06], quat_y(PI)));
    parts.push(bicycle().part(
        [right + 0.30, 0.0, 1.55],
        quat_mul(quat_y(FRAC_PI_2), quat_x(0.10)),
    ));
    // The chimney, white with a turquoise pot.
    let stack = [MID + 1.55, WALL[1] - 1.10];
    let top = 6.45;
    parts.push(firm(slab(
        [0.56, top - 4.4, 0.56],
        [stack[0], (top + 4.4) / 2.0, stack[1]],
        Coat::Stucco(Hue::White),
    )));
    let mut cap = Icing::new();
    cap.block(WHITE, [0.72, 0.10, 0.72], [0.0, 0.0, 0.0]);
    cap.set(
        &scallops(0.66, 0.12, 5, [WHITE; 2]),
        [0.0, -0.04, -0.295],
        id_quat(),
    );
    cap.set(
        &scallops(0.66, 0.12, 5, [WHITE; 2]),
        [0.0, -0.04, 0.295],
        quat_y(PI),
    );
    cap.stump(
        TURQUOISE,
        [0.30, 0.40, 0.30],
        [0.0, 0.24, 0.0],
        id_quat(),
        0.25,
    );
    cap.block(TURQUOISE, [0.30, 0.05, 0.30], [0.0, 0.46, 0.0]);
    cap.block(Coat::Dark, [0.16, 0.05, 0.16], [0.0, 0.47, 0.0]);
    parts.push(cap.part([stack[0], top, stack[1]], id_quat()));
    parts.extend(palm([-3.55, -0.1, 2.35], 7.2, 1.75, [-0.10, 0.25]));
    parts.push(oleander(0.55, 1.05, Coat::Bloom, 15).part([-3.0, 0.0, 1.1], id_quat()));
    parts.push(
        oleander(0.48, 0.85, Coat::Paint(Hue::White), 13).part([4.25, 0.0, -0.55], id_quat()),
    );
    parts.push(window_box());
    parts
}

/// A window box in the turret's sunny side is all the garden there is.
fn window_box() -> Generator {
    let mut w = Icing::new();
    w.block(TURQUOISE, [0.86, 0.17, 0.22], [0.0, 0.0, 0.0]);
    w.set(
        &scallops(0.86, 0.07, 6, [WHITE; 2]),
        [0.0, -0.06, -0.115],
        id_quat(),
    );
    w.set(
        &oleander(0.24, 0.30, Coat::Bloom, 7),
        [-0.18, 0.06, 0.0],
        id_quat(),
    );
    w.set(
        &oleander(0.24, 0.30, Coat::Bloom, 7),
        [0.20, 0.06, 0.0],
        quat_y(1.0),
    );
    let [x, z] = TURRET;
    w.part([x, FLOOR + 0.26, z - ROUND - 0.18], id_quat())
}

fn build_tree() -> Generator {
    let mut parts = walls();
    parts.extend(turret());
    parts.extend(porch());
    parts.extend(sides());
    let root = parts.remove(0);
    nest(root, bound(parts))
}
