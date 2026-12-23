//! Cob roundhouse - the poor landmark of the Solarpunk set. Two round rooms
//! of clay and straw, shaped by hand and lit through bottles set in the wall,
//! under roofs of turf that have come into flower; a wall that winds out of
//! the house like a snail's shell shelters the garden it lives on.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    assemble, bind, cut_round, drum, firm, footing_disc, hoop, jitter, limb, plus, quat_y, round,
    strut, thrown, tipped, turned, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CLAY, CORAL, CREAM, Coat, Glass, TURQUOISE};
use super::joinery::cutout;
use super::plants::{Garden, Plant, outward};

pub struct CobRoundhouse;

const CLEARANCE: f32 = 6.0;

impl CatalogueEntry for CobRoundhouse {
    fn slug(&self) -> &'static str {
        "cob_roundhouse"
    }
    fn name(&self) -> &'static str {
        "Cob Roundhouse"
    }
    fn description(&self) -> &'static str {
        "Two round rooms of clay with bottles set in the walls, under turf roofs in flower."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The yard's level.
const YARD: f32 = 0.24;

/// One round room: where its middle stands, its wall's radius and height.
struct Room {
    at: [f32; 2],
    radius: f32,
    tall: f32,
    /// Its roof, radius and height over the wall's foot, from the eave up.
    roof: &'static [(f32, f32)],
}

const HALL: Room = Room {
    at: [0.75, 0.75],
    radius: 2.75,
    tall: 2.72,
    roof: &[
        (3.44, 2.44),
        (3.53, 2.56),
        (3.43, 2.73),
        (2.90, 3.10),
        (2.25, 3.50),
        (1.55, 3.98),
        (0.95, 4.44),
        (0.48, 4.84),
        (0.22, 5.00),
        (0.0, 5.04),
    ],
};
const PANTRY: Room = Room {
    at: [-2.45, -0.35],
    radius: 1.45,
    tall: 1.85,
    roof: &[
        (2.12, 1.52),
        (2.20, 1.63),
        (2.10, 1.78),
        (1.62, 2.10),
        (1.05, 2.52),
        (0.55, 3.02),
        (0.28, 3.42),
        (0.0, 3.50),
    ],
};

impl Room {
    /// The point `out` from its middle along `turn`, `y` over the yard.
    fn round(&self, turn: f32, out: f32, y: f32) -> [f32; 3] {
        plus(round(turn, out, YARD + y), [self.at[0], 0.0, self.at[1]])
    }

    fn foot(&self) -> [f32; 3] {
        [self.at[0], YARD, self.at[1]]
    }

    /// How high its turf lies over the yard at x and z, if it covers them.
    fn turf(&self, x: f32, z: f32) -> Option<f32> {
        let out = (x - self.at[0]).hypot(z - self.at[1]);
        self.roof[2..].windows(2).find_map(|w| {
            let ([r0, y0], [r1, y1]) = ([w[0].0, w[0].1], [w[1].0, w[1].1]);
            (out <= r0 && out > r1).then_some(y0 + (y1 - y0) * (r0 - out) / (r0 - r1))
        })
    }

    /// The wall, the roof, and the rafters that carry it over the wall.
    fn build(&self) -> Vec<Generator> {
        let (r, h) = (self.radius, self.tall);
        let wall = [
            (0.0, -0.02),
            (r + 0.26, -0.02),
            (r + 0.14, 0.30),
            (r + 0.02, 0.85),
            (r - 0.02, 1.4),
            (r + 0.05, h),
            (0.0, h),
        ];
        let mut parts = vec![firm(thrown(&wall, 30, self.foot(), Coat::Plaster(CREAM)))];
        let eave = self.roof[0];
        let mut turf = vec![(0.0, h + 0.10), (r + 0.1, h + 0.06)];
        turf.extend(self.roof);
        parts.push(firm(thrown(&turf, 30, self.foot(), Coat::Sod)));
        let n = (eave.0 * 5.5) as usize;
        let rafters = turns(n).map(|(_, a)| {
            let inner = self.round(a, r - 0.1, h + 0.01);
            strut(
                inner,
                self.round(a, eave.0 + 0.16, eave.1 - 0.035),
                0.045,
                6,
                Coat::Ash.into(),
            )
        });
        parts.extend(bind(rafters.collect()));
        parts
    }

    /// A round window at `turn`, `y` over the yard.
    fn window(&self, turn: f32, y: f32, size: f32) -> Vec<Generator> {
        let at = self.round(turn, self.radius + 0.0, y);
        let face = quat_y(-FRAC_PI_2 - turn);
        let on = |x: f32, y: f32, z: f32| plus(at, turned(face, [x, y, z]));
        let circle: Vec<[f32; 2]> = turns(16)
            .map(|(_, a)| [size * a.cos(), size * a.sin()])
            .collect();
        let mut parts = vec![cutout(&circle, on(0.0, 0.0, -0.075), face, Coat::Room)];
        let ring: Vec<[f32; 4]> = (0..=12)
            .map(|i| {
                let a = TAU * i as f32 / 12.0;
                let [x, y, z] = on(size * a.cos(), size * a.sin(), -0.07);
                [x, y, z, 0.055]
            })
            .collect();
        parts.push(limb(&ring, [6, 2], Coat::Honey));
        for (a, b) in [([0.0, -size], [0.0, size]), ([-size, 0.0], [size, 0.0])] {
            let bar = strut(
                on(a[0], a[1], -0.095),
                on(b[0], b[1], -0.095),
                0.022,
                5,
                Coat::Honey.into(),
            );
            parts.push(bar);
        }
        parts
    }
}

/// The point at the share `t` of the coil on the hall's turf, `in_by` metres
/// nearer to the top than the coil itself.
fn on_coil(t: f32, in_by: f32) -> [f32; 3] {
    let out = 3.24 + (0.30 - 3.24) * t - in_by;
    let [x, _, z] = HALL.round(-1.0 + 2.3 * TAU * t, out, 0.0);
    [x, YARD + HALL.turf(x, z).unwrap_or(5.0), z]
}

fn build_tree() -> Generator {
    let mut parts = vec![footing_disc(4.75, CLEARANCE)];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (4.85, 0.0),
            (4.92, 0.14),
            (4.80, YARD),
            (0.0, YARD),
        ],
        36,
        [0.0; 3],
        Coat::Plaster(CLAY),
    )));
    parts.extend(HALL.build());
    parts.extend(PANTRY.build());
    // A herb spiral: a coil of cob winds up the turf, and between its turns
    // grows another herb on every side.
    for half in 0..2 {
        let coil: Vec<[f32; 4]> = (0..=13)
            .map(|i| {
                let t = (half as f32 + i as f32 / 13.0) / 2.0;
                let [x, y, z] = on_coil(t, 0.0);
                [x, y + 0.02, z, 0.125 - 0.045 * t]
            })
            .collect();
        parts.push(limb(&coil, [7, 3], Coat::Mosaic(CORAL)));
    }
    door(&mut parts);
    for (room, turn, y, size) in [
        (&HALL, -0.55, 1.35, 0.36),
        (&HALL, 0.55, 1.30, 0.42),
        (&HALL, 1.75, 1.35, 0.42),
        (&PANTRY, -1.95, 1.10, 0.27),
        (&PANTRY, 2.75, 1.12, 0.27),
    ] {
        parts.extend(room.window(turn, y, size));
    }
    parts.extend(bind(bottles()));
    // The stove's pipe leans out of the turf, under a clay hat.
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.19, 0.5),
            (0.20, 1.35),
            (0.25, 1.42),
            (0.0, 1.42),
        ],
        12,
        HALL.round(1.1, 1.75, 3.35),
        Coat::Plaster(CLAY),
    )));
    let [x, y, z] = HALL.round(1.1, 1.75, 4.93);
    parts.push(cut_round(
        &[(0.0, 0.0), (0.30, 0.0), (0.06, 0.18), (0.0, 0.20)],
        12,
        [x, y, z],
        Coat::Turquoise,
    ));
    let legs = turns(4).map(|(_, a)| {
        let [dx, _, dz] = round(a, 0.18, 0.0);
        strut(
            [x + dx, y - 0.2, z + dz],
            [x + dx, y + 0.03, z + dz],
            0.02,
            5,
            Coat::Bog.into(),
        )
    });
    parts.extend(bind(legs.collect()));
    yard(&mut parts);
    parts.push(garden());
    assemble(parts)
}

/// The door: a leaf's outline cut in the clay, a frame of bent ash round it
/// and a sun of bottles over it.
fn door(parts: &mut Vec<Generator>) {
    let front = HALL.at[1] - HALL.radius - 0.02;
    let x0 = HALL.at[0];
    let arch = |w: f32, h: f32| -> Vec<[f32; 2]> {
        let mut out = vec![[w, 0.0], [w, 0.55 * h]];
        for i in 1..8 {
            let a = FRAC_PI_2 * i as f32 / 8.0;
            out.push([w * a.cos(), h * (0.55 + 0.45 * a.sin().powf(1.15))]);
        }
        out.push([0.0, h]);
        let back: Vec<[f32; 2]> = out.iter().rev().skip(1).map(|&[x, y]| [-x, y]).collect();
        out.extend(back);
        out
    };
    let level = plus([x0, YARD, front], [0.0, 0.0, 0.0]);
    let flat_turn = quat_y(0.0);
    parts.push(cutout(
        &arch(0.62, 1.92),
        plus(level, [0.0, 0.0, -0.16]),
        flat_turn,
        Coat::Shade,
    ));
    parts.push(cutout(
        &arch(0.54, 1.84),
        plus(level, [0.0, 0.01, -0.19]),
        flat_turn,
        Coat::Turquoise,
    ));
    let frame: Vec<[f32; 4]> = arch(0.64, 1.97)
        .iter()
        .step_by(1)
        .map(|&[x, y]| [x0 + x, YARD + y, front - 0.13, 0.085])
        .collect();
    // Seventeen corners; a rib takes sixteen, so the two feet are joined on.
    parts.push(limb(&frame[..16], [7, 2], Coat::Ash));
    parts.push(strut(
        [x0 - 0.64, YARD - 0.02, front - 0.13],
        [x0 - 0.64, YARD + 1.09, front - 0.13],
        0.085,
        7,
        Coat::Ash.into(),
    ));
    let mut trim = Vec::new();
    for x in [-0.27, 0.0, 0.27_f32] {
        let top = if x == 0.0 { 1.78 } else { 1.62 };
        trim.push(strut(
            [x0 + x, YARD + 0.03, front - 0.195],
            [x0 + x, YARD + top, front - 0.195],
            0.012,
            4,
            Coat::Shade.into(),
        ));
    }
    parts.extend(bind(trim));
    parts.push(hoop(
        [0.055, 0.014],
        [5, 12],
        [x0 + 0.36, YARD + 0.95, front - 0.215],
        Coat::Copper,
    ));
    let last = parts.len() - 1;
    parts[last].transform.rotation = crate::catalogue::items::util::upright();
    let eye = crate::catalogue::items::util::disc(
        0.13,
        0.05,
        14,
        [x0, YARD + 1.42, front - 0.20],
        Coat::Pane(Glass::Amber),
    );
    parts.push(eye);
    // The threshold: one flat stone before it.
    parts.push(firm(tipped(
        drum(0.62, 0.10, 14, [x0, YARD + 0.03, front - 0.55], Coat::Lime),
        quat_y(0.2),
    )));
}

/// Bottles, foot outward, in curls on the walls of the hall and the pantry.
fn bottles() -> Vec<Generator> {
    let glass = [
        Glass::Leaf,
        Glass::Amber,
        Glass::Sky,
        Glass::Leaf,
        Glass::Rose,
    ];
    let mut out = Vec::new();
    let mut set = |room: &Room, turn: f32, y: f32, i: usize| {
        // The wall leans out a little toward its foot.
        let wall = room.radius + 0.10 * (1.3 - y).max(0.0) - 0.02 * (y > 1.0) as u8 as f32;
        out.push(strut(
            room.round(turn, wall - 0.10, y),
            room.round(turn, wall + 0.035, y),
            0.052,
            8,
            Coat::Pane(glass[i % glass.len()]).into(),
        ));
    };
    for (room, turn, y, way) in [
        (&HALL, -1.02, 1.30, 1.0),
        (&HALL, 0.05, 1.25, -1.0),
        (&HALL, 1.15, 1.30, 1.0),
        (&HALL, 2.35, 1.35, -1.0),
        (&PANTRY, -2.65, 1.05, 1.0),
    ] {
        for i in 0..15 {
            // A curl that opens as it goes.
            let a = 1.1 + 0.62 * i as f32;
            let out = 0.09 + 0.032 * i as f32;
            let (dx, dy) = (way * out * a.cos(), out * a.sin());
            set(room, turn + dx / room.radius, y + dy, i);
        }
    }
    out
}

/// The wall that winds out of the pantry round the garden, its cap of broken
/// tiles, and a bench of clay under the window.
fn yard(parts: &mut Vec<Generator>) {
    let run = |i: usize, n: usize| {
        let t = i as f32 / n as f32;
        let a = PI + 0.10 - 1.62 * t;
        round(
            a,
            3.75 + 0.75 * (t * PI).sin().max(0.0).powf(0.8) + 0.25 * t,
            0.0,
        )
    };
    // Round in section, then drawn up to twice its height.
    const UP: f32 = 2.6;
    let wall: Vec<[f32; 4]> = (0..=12)
        .map(|i| {
            let [x, _, z] = run(i, 12);
            let t = i as f32 / 12.0;
            let tall = 0.80 - 0.38 * t + 0.05 * jitter(i, 9);
            [x, (YARD + tall - 0.16 * UP) / UP, -z, 0.16]
        })
        .collect();
    let mut body = limb(&wall, [8, 3], Coat::Plaster(CREAM));
    body.transform.scale = Fp3([1.0, UP, 1.0]);
    parts.push(body);
    let cap: Vec<[f32; 4]> = wall
        .iter()
        .map(|&[x, y, z, _]| [x, y * UP + 0.16 * UP - 0.02, z, 0.095])
        .collect();
    parts.push(limb(&cap, [7, 3], Coat::Mosaic(CORAL)));
    parts.push(firm(crate::catalogue::items::util::boss(
        [0.26, 0.42, 0.26],
        [8, 14],
        [cap[12][0], YARD + 0.22, cap[12][2]],
        Coat::Mosaic(TURQUOISE),
    )));
    // The bench, along the wall right of the door.
    let seat: Vec<[f32; 4]> = (0..=6)
        .map(|i| {
            let a = -1.02 + 0.16 * i as f32;
            let [x, _, z] = HALL.round(a, HALL.radius + 0.30, 0.0);
            [x, YARD + 0.24, z, 0.23]
        })
        .collect();
    parts.push(firm(limb(&seat, [8, 3], Coat::Plaster(CREAM))));
    let top: Vec<[f32; 4]> = (0..=6)
        .map(|i| {
            // A little shorter than the bench, whose ends are round.
            let a = -1.00 + 0.153 * i as f32;
            let [x, _, z] = HALL.round(a, HALL.radius + 0.30, 0.0);
            [x, YARD + 0.37, z, 0.135]
        })
        .collect();
    parts.push(limb(&top, [8, 3], Coat::Mosaic(TURQUOISE)));
}

fn garden() -> Generator {
    let y = YARD - 0.01;
    let mut bed = Garden::new(41).sides(3);
    // The herbs between the coil's turns, a few steps of each, in two rows.
    for i in 0..74 {
        let t = 0.012 + 0.80 * (i as f32 / 74.0).powf(1.18);
        let [x, y, z] = on_coil(t, if i % 2 == 0 { 0.36 } else { 0.80 });
        let at = [x, y - 0.03, z];
        let turn = 97.0 * i as f32;
        let size = 1.0 + 0.15 * jitter(i, 33);
        bed = match (i / 8) % 5 {
            0 => bed.with(Plant::Lavender(1.05 * size), at, turn),
            1 => bed.with(Plant::Tuft(1.5 * size), at, turn),
            2 if i % 2 == 0 => bed.with(Plant::Nasturtium(4.0), at, turn),
            3 => bed.with(Plant::Lavender(0.95 * size), at, turn),
            4 if i % 2 == 1 => bed.with(Plant::Chard(0.85 * size), at, turn),
            _ => bed.with(Plant::Tuft(1.3 * size), at, turn),
        };
    }
    bed = bed.with(Plant::Sunflower(1.0), HALL.round(0.3, 0.12, 4.95), 20.0);
    let [x, z] = PANTRY.at;
    let r = PANTRY.roof[2].0;
    bed = bed.meadow(60, [[x - r, x + r], [z - r, z + r]], [1.2, 2.0], |x, z| {
        let turf = PANTRY.turf(x, z).filter(|_| HALL.turf(x, z).is_none());
        turf.map(|y| y + YARD - 0.03)
    });
    // Outside of the coil the turf is a meadow down to the eave.
    for i in 0..34 {
        let turn = TAU * i as f32 / 34.0 + 0.06 * jitter(i, 35);
        let [x, _, z] = HALL.round(turn, 3.32 - 0.16 * (i % 3) as f32, 0.0);
        let Some(y) = HALL.turf(x, z) else { continue };
        let at = [x, YARD + y - 0.03, z];
        bed = match i % 5 {
            0 | 3 => bed.with(Plant::Tuft(1.7), at, 83.0 * i as f32),
            1 => bed.with(Plant::Nasturtium(5.0), at, outward(turn)),
            2 => bed.with(Plant::Tuft(1.4), at, 83.0 * i as f32),
            _ => bed.with(Plant::Rose(1.7), at, outward(turn)),
        };
    }
    // What hangs from the eaves.
    for (i, turn) in [-2.30_f32, -2.05, -0.62, -0.30, 0.25, 0.9, 1.6, 2.2]
        .into_iter()
        .enumerate()
    {
        let at = HALL.round(turn, HALL.roof[1].0 - 0.06, HALL.roof[1].1 + 0.03);
        bed = bed.with(Plant::Ivy(1.0 + (i % 3) as f32), at, outward(turn));
    }
    for turn in [-1.9_f32, -1.3, 2.6, 3.3] {
        let at = PANTRY.round(turn, PANTRY.roof[1].0 - 0.05, PANTRY.roof[1].1 + 0.02);
        bed = bed.with(Plant::Nasturtium(5.0), at, outward(turn));
    }
    let front = HALL.at[1] - HALL.radius;
    bed.all([
        (Plant::Hollyhock(1.75), [-0.50, y, front - 0.12], 0.0),
        (Plant::Hollyhock(1.95), [-0.82, y, front - 0.02], 40.0),
        (Plant::Hollyhock(1.55), [-1.05, y, front - 0.30], 80.0),
        (Plant::Lavender(1.2), [1.62, y, front - 0.42], 0.0),
        (Plant::Lavender(1.0), [-0.12, y, front - 0.52], 50.0),
        // The kitchen garden inside the wall.
        (Plant::Bean(1.9), [-3.05, y, -2.55], 20.0),
        (Plant::Bean(2.0), [-2.62, y, -2.95], 140.0),
        (Plant::Bean(1.8), [-3.35, y, -2.05], 260.0),
        (Plant::Sunflower(2.2), [-3.75, y, -1.55], -20.0),
        (Plant::Sunflower(1.9), [-3.95, y, -1.15], 15.0),
        (Plant::Sunflower(2.4), [3.75, y, -1.55], 25.0),
        (Plant::Sunflower(2.0), [4.02, y, -1.1], 5.0),
        (Plant::Pumpkin(5.0), [-1.25, y, -3.45], -140.0),
        (Plant::Chard(1.2), [-2.05, y, -2.45], 0.0),
        (Plant::Chard(1.1), [-1.62, y, -2.60], 70.0),
        (Plant::Lettuce(1.0), [-2.35, y, -3.35], 0.0),
        (Plant::Lettuce(1.1), [-1.92, y, -3.15], 40.0),
        (Plant::Lettuce(0.9), [-1.72, y, -3.70], 20.0),
        (Plant::Tomato(1.2), [2.85, y, -2.45], 0.0),
        (Plant::Tomato(1.1), [3.25, y, -2.05], 90.0),
        (Plant::Fern(0.9), [3.85, y, 0.6], 90.0),
        (Plant::Fern(1.0), [-1.75, y, 2.75], 200.0),
        (Plant::Fern(0.8), [3.0, y, 3.1], 140.0),
        (Plant::Tuft(1.4), [2.3, y, -3.6], 0.0),
        (Plant::Tuft(1.3), [-3.6, y, 1.9], 0.0),
        (Plant::Tuft(1.5), [-0.4, y, -4.35], 0.0),
        (Plant::Butterfly(1.1), [2.45, 1.05, -3.1], 30.0),
    ])
    .grown()
}
