//! The small stand of a side pitch (#972): five steps of seats in mixed
//! colours, an aisle up the middle, and over them a striped awning that
//! swoops from mast to mast. The way it is seen from behind counts as much:
//! there the Wave runs along a white wall and three figures play over it.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    bind, bind_walls, boss, firm, footing, nest, plus, quat_y, slab, strut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bands::Wave;
use super::cloth::{Canopy, cable, cusp, mast};
use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::kit::{MIXES, SEAT, SEAT_COATS, ball, grammar, rooted};

pub struct Bleachers;

impl CatalogueEntry for Bleachers {
    fn slug(&self) -> &'static str {
        "bleachers"
    }
    fn name(&self) -> &'static str {
        "Bleachers"
    }
    fn description(&self) -> &'static str {
        "Small stand with seats like confetti under a swooping striped awning hung from four white masts."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.50;
const ROWS: usize = 5;
/// A step's height and depth, where the first one starts, and half a row.
const RISE: f32 = 0.42;
const TREAD: f32 = 0.78;
const START: f32 = -1.62;
const HALF: f32 = 4.6;
const AISLE: f32 = 0.62;

fn build_tree() -> Generator {
    let sole = firm(worn(
        [10.2, 0.50, 5.5],
        0.08,
        [0.0, FLOOR - 0.25, 0.25],
        Coat::Paving,
    ));
    let back = START + TREAD * ROWS as f32;
    let mut walls = Vec::new();
    for i in 0..ROWS {
        let top = FLOOR + RISE * (i + 1) as f32;
        let at = START + TREAD * i as f32;
        // Each step runs in under the next, a little narrower than it.
        let half = HALF + 0.004 * i as f32;
        let deep = back - at - 0.004 * i as f32;
        for side in [-1.0, 1.0] {
            let wide = half - AISLE;
            walls.push(firm(slab(
                [wide, RISE + 0.06, deep],
                [
                    side * (AISLE + wide / 2.0),
                    top - RISE / 2.0 - 0.03,
                    at + deep / 2.0,
                ],
                Coat::White,
            )));
        }
        // The aisle's steps lie lower than the seats' and are painted.
        for half_step in 0..2 {
            let up = top - RISE / 2.0 + RISE / 2.0 * half_step as f32 - 0.012;
            let from = at + TREAD / 2.0 * half_step as f32 - 0.01;
            let deep = back - from - 0.01;
            walls.push(firm(slab(
                [2.0 * AISLE + 0.02, RISE / 2.0 + 0.05, deep],
                [0.0, up - RISE / 4.0 - 0.025, from + deep / 2.0],
                if half_step == 0 { Coat::Sky } else { Coat::Ice },
            )));
        }
    }
    // One white face behind them all.
    walls.push(firm(slab(
        [2.0 * HALF + 0.08, RISE * ROWS as f32 + 0.04, 0.10],
        [0.0, FLOOR + RISE * ROWS as f32 / 2.0 + 0.012, back + 0.03],
        Coat::White,
    )));
    let mut parts = bind_walls(walls);

    // Seats: the mix drifts from blue over green to yellow.
    let mut calls = Vec::new();
    for row in 0..ROWS {
        for (k, x) in [-HALF + 0.05, -2.62, AISLE + 0.04, 2.60]
            .into_iter()
            .enumerate()
        {
            let y = FLOOR + RISE * (row + 1) as f32 - 0.01;
            let z = START + TREAD * row as f32 + 0.30;
            let mix = if (row + k) % 2 == 0 { k } else { (k + 3) % 4 };
            calls.push(format!("~1: Run{mix}({x:.2},{y:.2},{z:.2})"));
        }
    }
    let mut rules = format!(
        "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}\n{SEAT}",
        calls.join(" | ")
    );
    for (i, mix) in MIXES.iter().enumerate() {
        rules.push_str(&format!(
            "\nRun{i}(x,y,z) --> Translate(x,y,z) Size(1.95,0.62,0.44) Repeat(X,0.48) {{ Pick{i} }}\nPick{i} --> {mix}"
        ));
    }
    let seats = grammar(rules, &SEAT_COATS, &[]);

    // The awning, swooping between four masts behind the last row.
    const MASTS: usize = 4;
    let front = |u: f32| {
        let up = cusp(u, MASTS - 1);
        [4.85 - 9.7 * u, FLOOR + 3.44 + 0.62 * up, -1.35 - 0.45 * up]
    };
    let rear = |u: f32| {
        let up = cusp(u, MASTS - 1);
        [4.75 - 9.5 * u, FLOOR + 3.20 + 0.26 * up, 2.62]
    };
    let awning = Canopy {
        strips: 9,
        gap: 0.03,
        sag: 0.30,
        thick: 0.03,
    };
    let stripes = |i: usize| {
        if i.is_multiple_of(2) {
            Coat::Acrylic
        } else {
            BANDS[i / 2 % 4].cloth()
        }
    };
    parts.extend(awning.cloth(rear, front, stripes));
    let mut trim = Vec::new();
    trim.extend(awning.edge(front, MASTS - 1, 0.035));
    trim.extend(awning.edge(rear, MASTS - 1, 0.03));
    for i in 0..MASTS {
        let u = i as f32 / (MASTS - 1) as f32;
        let [x, y, z] = rear(u);
        let foot = [x, 0.0, z + 0.12];
        let tip = [x, FLOOR + 4.85, z + 0.36];
        trim.push(mast(foot, tip, 0.085, Coat::White));
        trim.push(boss([0.075; 3], [8, 12], tip, Coat::Yellow));
        trim.push(cable(plus(tip, [0.0, -0.15, -0.02]), front(u), 0.014));
        trim.push(cable(
            plus(tip, [0.0, -0.15, 0.0]),
            [x, FLOOR - 0.02, z + 0.32],
            0.012,
        ));
        trim.push(strut(
            [x, y, z],
            [x, y - 0.02, z + 0.24],
            0.03,
            8,
            Coat::White.into(),
        ));
        // Two poles hold the front corners against the wind.
        if i == 0 || i == MASTS - 1 {
            let [fx, fy, fz] = front(u);
            trim.push(strut(
                [fx, 0.1, fz + 0.1],
                [fx, fy, fz],
                0.035,
                10,
                Coat::White.into(),
            ));
        }
    }

    // The back: the Wave on the wall, and three figures over it.
    let wall = back + 0.08;
    trim.extend(
        Wave {
            at: [0.0, FLOOR + 0.66, wall],
            long: 2.0 * HALF - 0.1,
            band: 0.19,
            rise: 0.20,
            yaw: PI,
        }
        .boards(0.06, BANDS),
    );
    for (x, figure, coats) in [
        (-2.55_f32, Figure::Runner, [Coat::Deep, Coat::Yellow]),
        (0.1, Figure::Jumper, [Coat::Deep, Coat::Orange]),
        (2.6, Figure::Kicker, [Coat::Deep, Coat::Yellow]),
    ] {
        // They keep to the swell under them, high to the left of one behind.
        let up = if x.abs() < 1.0 {
            FLOOR + 1.06
        } else {
            FLOOR + 1.08 - 0.16 * x.signum()
        };
        trim.push(figure.drawn([x, up, wall + 0.004], quat_y(PI), 0.92, coats));
    }
    // And a small one along the first step, on both sides of the aisle.
    for side in [-1.0, 1.0] {
        trim.extend(
            Wave {
                at: [side * (AISLE + HALF) / 2.0, FLOOR + 0.20, START - 0.015],
                long: HALF - AISLE - 0.08,
                band: 0.07,
                rise: 0.05,
                yaw: 0.0,
            }
            .boards(0.06, BANDS),
        );
    }
    // A handrail up either side.
    for x in [-HALF - 0.10, HALF + 0.10] {
        let low = [x, FLOOR + RISE + 0.92, START + 0.2];
        let high = [x, FLOOR + RISE * 5.0 + 0.92, back - 0.3];
        trim.push(strut(low, high, 0.028, 8, Coat::White.into()));
        for t in [0.0, 0.5, 1.0] {
            let [_, y, z] = [0, 1, 2].map(|k| low[k] + (high[k] - low[k]) * t);
            trim.push(strut([x, 0.1, z], [x, y, z], 0.024, 8, Coat::White.into()));
        }
    }
    trim.extend(ball(
        [3.9, FLOOR + 0.17, -2.1],
        0.17,
        &[Coat::White, Coat::Orange, Coat::White, Coat::Sky],
    ));
    parts.push(rooted(seats));
    // One step up from the lawn.
    parts.push(firm(worn(
        [3.0, 0.5, 0.62],
        0.06,
        [0.0, 0.0, -2.62],
        Coat::Paving,
    )));
    parts.extend(bind(trim));
    let mut root = nest(sole, parts);
    crate::catalogue::items::util::attach(&mut root, footing(9.9, 5.2, [0.0, 0.25], 6.0));
    root
}
