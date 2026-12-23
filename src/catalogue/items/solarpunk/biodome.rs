//! Biodome - the landmark of the Solarpunk set, and its lamp at night. Twelve
//! ribs of ash rise out of a ring of broken tiles, close over a forest like
//! the bud of a lily and open again at the top in twelve petals of solar
//! glass. Between the ribs hangs a net of fine glazing bars: one looks
//! through it by day and by night, at tree ferns, lemon trees and a pool,
//! and through the leaf-shaped door one walks in under them.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, bind, blade, carried, cut_round, drum, firm, footing_disc, glow, hoop, id_quat,
    jitter, limb, quat_y, round, strut, thrown, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CORAL, Coat, Glass, LAMPLIGHT, TURQUOISE};
use super::fx;
use super::joinery::{flat, net, rib, whorl};
use super::plants::{Garden, Plant, outward};

pub struct Biodome;

const CLEARANCE: f32 = 9.0;

impl CatalogueEntry for Biodome {
    fn slug(&self) -> &'static str {
        "biodome"
    }
    fn name(&self) -> &'static str {
        "Biodome"
    }
    fn description(&self) -> &'static str {
        "Bud of ash ribs and fine glazing over a lamplit forest, open at the top in glass petals."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const BAYS: usize = 12;
const FLOOR: f32 = 0.34;
/// How far a glazing bar goes round for each metre it goes up.
const SLANT: f32 = 0.80;
/// The bud's outline from the ring to its throat: radius and height.
const BUD: [[f32; 2]; 8] = [
    [6.12, 0.30],
    [6.44, 1.60],
    [6.42, 3.05],
    [5.98, 4.60],
    [5.02, 6.20],
    [3.62, 7.65],
    [2.38, 8.62],
    [1.74, 9.25],
];

fn build_tree() -> Generator {
    let mut parts = vec![footing_disc(6.35, CLEARANCE)];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (6.55, 0.0),
            (6.62, 0.18),
            (6.50, FLOOR),
            (0.0, FLOOR),
        ],
        48,
        [0.0; 3],
        Coat::Mosaic(TURQUOISE),
    )));
    parts.push(cut_round(
        &[(0.0, 0.2), (5.70, 0.2), (5.70, 0.40), (0.0, 0.42)],
        40,
        [0.0; 3],
        Coat::Sod,
    ));
    parts.push(firm(drum(
        1.55,
        0.19,
        24,
        [0.0, 0.085, -6.55],
        Coat::Mosaic(CORAL),
    )));
    ribs(&mut parts);
    glazing(&mut parts);
    door(&mut parts);
    inside(&mut parts);
    parts.push(forest());
    parts.push(undergrowth());
    parts.push(fx::pollen_drift([0.0, 2.2, 0.0], 0x9A71_0003));
    let mut root = assemble(parts);
    root.audio = fx::breeze_calm();
    root
}

/// The ribs and the low wall between them, all but in the door's bay.
fn ribs(parts: &mut Vec<Generator>) {
    for (i, a) in turns(BAYS) {
        let a = a + PI / BAYS as f32;
        let mut run: Vec<[f32; 4]> = BUD
            .iter()
            .enumerate()
            .map(|(k, &[out, y])| {
                let [x, y, z] = round(a, out, y);
                [x, y, z, 0.150 - 0.010 * k as f32]
            })
            .collect();
        for (out, y, thick) in [
            (1.70, 9.80, 0.070),
            (2.05, 10.45, 0.060),
            (2.75, 11.10, 0.046),
            (3.42, 11.40, 0.028),
        ] {
            let [x, y, z] = round(a, out, y);
            run.push([x, y, z, thick]);
        }
        run[0][1] = 0.1;
        parts.push(limb(&run, [7, 2], Coat::Ash));
        // The wall of the bay after this rib; the door's is the ninth.
        let bay = a + PI / BAYS as f32;
        if i != 8 {
            let [x, _, z] = round(bay, 5.98, 0.0);
            let wall = worn(
                [3.10, 0.62, 0.26],
                0.05,
                [x, FLOOR + 0.29, z],
                Coat::Mosaic(TURQUOISE),
            );
            parts.push(firm(tipped(wall, quat_y(-FRAC_PI_2 - bay))));
            let cap = worn(
                [3.22, 0.07, 0.38],
                0.03,
                [x, FLOOR + 0.63 + 0.004 * (i % 2) as f32, z],
                Coat::Honey,
            );
            parts.push(tipped(cap, quat_y(-FRAC_PI_2 - bay)));
        }
    }
    for (r, y, thick) in [
        (6.43, 3.05, 0.055),
        (5.04, 6.20, 0.050),
        (1.74, 9.32, 0.110),
    ] {
        parts.push(hoop([r, thick], [6, 48], [0.0, y, 0.0], Coat::Honey));
    }
}

/// The net of glazing bars, and the petals of coloured glass: twelve laid
/// between the ribs high in the bud, twelve that open over it.
fn glazing(parts: &mut Vec<Generator>) {
    parts.push(bars());

    let four = [Glass::Amber, Glass::Leaf, Glass::Amber, Glass::Sky];
    let coats = four.map(Coat::Cells);
    let laid = whorl(
        BAYS,
        FRAC_PI_2,
        &[
            [5.55, 5.25, 0.010],
            [4.98, 6.20, 0.045],
            [4.32, 6.98, 0.056],
            [3.60, 7.62, 0.046],
            [2.70, 8.36, 0.004],
        ],
        11.0,
        &coats,
    );
    parts.extend(laid);
    let open = whorl(
        BAYS,
        FRAC_PI_2,
        &[
            [1.62, 9.20, 0.020],
            [1.74, 9.85, 0.034],
            [2.12, 10.55, 0.042],
            [2.90, 11.22, 0.034],
            [3.75, 11.55, 0.003],
        ],
        12.0,
        &[coats[2], coats[3], coats[0], Coat::Cells(Glass::Rose)],
    );
    parts.extend(open);
    // The throat of the lily: a lantern.
    parts.push(thrown(
        &[
            (0.0, 9.0),
            (0.55, 9.1),
            (0.95, 9.6),
            (0.72, 10.2),
            (0.30, 10.75),
            (0.0, 11.0),
        ],
        18,
        [0.0; 3],
        glow(LAMPLIGHT, 1.35),
    ));
    // It stands on three spokes from the ring that holds the ribs.
    let spokes = turns(3).map(|(_, a)| {
        let (from, to) = (round(a, 0.75, 9.45), round(a, 1.72, 9.32));
        strut(from, to, 0.045, 6, Coat::Honey.into())
    });
    parts.extend(bind(spokes.collect()));
    for (_, a) in turns(6) {
        parts.push(limb(
            &[
                level(round(a, 0.55, 10.1), 0.045),
                level(round(a, 0.72, 11.0), 0.036),
                level(round(a, 1.15, 11.75), 0.028),
                level(round(a, 1.50, 11.95), 0.075),
            ],
            [6, 3],
            Coat::Coral,
        ));
    }
}

/// The glazing bars: 24 run up to the left and 24 to the right, each always
/// at the same slant, so the panes between them get smaller toward the
/// throat as the seeds of a sunflower do. The door's bay stays open.
fn bars() -> Generator {
    const EACH: usize = 24;
    // The bud's outline, a station to every half metre.
    let mut run = vec![[0.0_f32, BUD[0][0], BUD[0][1]]];
    for w in BUD.windows(2) {
        let long = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let n = (long / 0.8).round().max(1.0) as usize;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let r = w[0][0] + (w[1][0] - w[0][0]) * t;
            let turn = run[run.len() - 1][0] + SLANT * long / n as f32 / r;
            run.push([turn, r, w[0][1] + (w[1][1] - w[0][1]) * t]);
        }
    }
    let split = run.iter().position(|&[_, _, y]| y > 3.0).unwrap_or(0);
    let at = |way: f32, [turn, r, y]: [f32; 3]| round(way * turn, r - 0.03, y);
    let every: Vec<f32> = turns(EACH).map(|(_, a)| a).collect();
    let mut runs: Vec<(Vec<[f32; 3]>, Vec<f32>)> = Vec::new();
    for way in [-1.0_f32, 1.0] {
        let high = run[split..].iter().map(|&s| at(way, s)).collect();
        runs.push((high, every.clone()));
        // Below, each bar stops where it comes to the door's bay.
        let low = &run[..=split];
        let half = PI / BAYS as f32;
        let off = |turn: f32| (turn - 1.5 * PI + 5.0 * PI).rem_euclid(TAU) - PI;
        let mut whole = Vec::new();
        for start in &every {
            let clear: Vec<bool> = low
                .iter()
                .map(|s| off(start + way * s[0]).abs() > half)
                .collect();
            if clear.iter().all(|c| *c) {
                whole.push(*start);
                continue;
            }
            let kept: Vec<[f32; 3]> = low
                .iter()
                .zip(&clear)
                .filter(|(_, c)| **c)
                .map(|(s, _)| at(way, *s))
                .collect();
            if kept.len() > 1 {
                runs.push((kept, vec![*start]));
            }
        }
        runs.push((low.iter().map(|&s| at(way, s)).collect(), whole));
    }
    net(&runs, 0.05, Coat::Ash)
}

fn level([x, y, z]: [f32; 3], thick: f32) -> [f32; 4] {
    [x, y, z, thick]
}

/// The way in: a porch of two bent ribs like the edges of a leaf, three
/// petals of glass over it.
fn door(parts: &mut Vec<Generator>) {
    for s in [-1.0_f32, 1.0] {
        parts.push(rib(
            [
                [s * 1.52, 0.10, -6.35],
                [s * 1.95, 1.9, -6.75],
                [s * 1.05, 3.0, -7.05],
                [0.0, 3.62, -7.20],
            ],
            [0.120, 0.060],
            Coat::Honey,
        ));
        parts.push(firm(drum(
            0.13,
            1.6,
            8,
            [s * 1.62, 0.85, -6.42],
            Coat::Honey,
        )));
        parts.push(rib(
            [
                [s * 1.60, 1.60, -6.44],
                [s * 1.42, 2.7, -6.55],
                [s * 0.80, 3.3, -6.55],
                [s * 0.0, 3.55, -6.35],
            ],
            [0.055, 0.045],
            Coat::Ash,
        ));
    }
    for (side, glass) in [
        (-1.0_f32, Glass::Sky),
        (0.0, Glass::Amber),
        (1.0, Glass::Rose),
    ] {
        let petal = blade(
            -FRAC_PI_2 + 0.72 * side,
            &[
                [0.0, 0.0, 0.016],
                [0.45, 0.26, 0.036],
                [0.95, 0.32, 0.034],
                [1.45, 0.12, 0.003],
            ],
            12.0,
            [10, 4],
            Coat::Cells(glass).into(),
        );
        // Their feet lie on the inner rib.
        let drop = if side == 0.0 { 0.0 } else { -0.05 };
        parts.extend(carried(
            vec![petal],
            [0.30 * side, 3.50 + drop, -6.36],
            id_quat(),
            1.0,
        ));
    }
}

/// The path, the pool, a bench, and the lamps that hang among the trees.
fn inside(parts: &mut Vec<Generator>) {
    let path = [
        [-0.95, -6.3],
        [-0.80, -4.2],
        [-1.35, -2.6],
        [-1.25, -1.2],
        [-0.40, -0.35],
        [0.75, -0.30],
        [1.25, -0.95],
        [0.55, -1.45],
        [0.05, -2.40],
        [0.65, -4.1],
        [0.95, -6.3],
    ];
    parts.push(flat(
        &path,
        FLOOR + 0.095,
        Coat::Plaster(super::coats::CREAM),
    ));
    parts.push(firm(cut_round(
        &[
            (0.0, 0.3),
            (1.55, 0.3),
            (1.58, 0.55),
            (1.46, 0.64),
            (1.34, 0.60),
            (1.30, 0.45),
            (0.0, 0.42),
        ],
        28,
        [0.55, 0.0, 1.35],
        Coat::Mosaic(CORAL),
    )));
    parts.push(drum(1.33, 0.05, 26, [0.55, 0.535, 1.35], Coat::Water));
    let seat: Vec<[f32; 4]> = (0..=5)
        .map(|i| {
            let a = -2.1 + 0.2 * i as f32;
            let [x, _, z] = round(a, 4.7, 0.0);
            [x, FLOOR + 0.30, z, 0.20]
        })
        .collect();
    parts.push(firm(limb(&seat, [8, 3], Coat::Honey)));

    let mut cords = Vec::new();
    // Four hang from a rib each, one from the lantern in the throat.
    for (i, (rib, out, y)) in [
        (7, 3.08, 3.75),
        (10, 3.02, 3.45),
        (2, 0.30, 4.65),
        (4, 3.00, 4.35),
        (1, 3.55, 4.10_f32),
    ]
    .into_iter()
    .enumerate()
    {
        let [x, _, z] = round((rib as f32 + 0.5) * TAU / BAYS as f32, out, 0.0);
        let top = BUD
            .windows(2)
            .find(|w| w[1][0] <= out && w[1][1] > 5.0)
            .map_or(9.2, |w| {
                w[0][1] + (w[1][1] - w[0][1]) * (w[0][0] - out) / (w[0][0] - w[1][0])
            });
        cords.push(strut(
            [x, y + 0.2, z],
            [x, top, z],
            0.014,
            4,
            Coat::Bog.into(),
        ));
        let bell = cut_round(
            &[
                (0.0, 0.34),
                (0.07, 0.32),
                (0.27, 0.12),
                (0.24, -0.10),
                (0.31, -0.22),
                (0.0, -0.12),
            ],
            12,
            [x, y, z],
            glow(LAMPLIGHT, 1.7),
        );
        parts.push(if i % 2 == 0 {
            lit(bell, Lamp::Bulb { over: 4.2 })
        } else {
            bell
        });
    }
    parts.extend(bind(cords));
}

/// The trees under the glass.
fn forest() -> Generator {
    let y = FLOOR + 0.05;
    Garden::new(61)
        .all([
            (Plant::TreeFern(3.0, 2.7), [-2.75, y, 0.55], 0.0),
            (Plant::TreeFern(2.0, 2.2), [-1.55, y, 2.95], 60.0),
            (Plant::TreeFern(4.1, 2.9), [0.85, y, 3.45], 140.0),
            (Plant::TreeFern(1.8, 2.2), [3.95, y, 0.95], 200.0),
            (Plant::TreeFern(2.6, 2.4), [3.25, y, -2.55], 100.0),
            (Plant::Lemon(3.7), [2.75, y, -0.75], 20.0),
            (Plant::Lemon(3.4), [-3.25, y, -1.85], 150.0),
            (Plant::Lemon(3.3), [3.05, y, 3.05], 260.0),
            (Plant::Lemon(2.6), [-4.15, y, 1.85], 40.0),
        ])
        .sides(6)
        .grown()
}

/// Under the trees, and the border round the ring.
fn undergrowth() -> Generator {
    let y = FLOOR + 0.05;
    let mut bed = Garden::new(67).sides(3).all([
        (Plant::Fern(1.6), [-1.95, y, -1.15], 0.0),
        (Plant::Fern(1.5), [-4.45, y, -0.35], 90.0),
        (Plant::Fern(1.6), [-3.35, y, 2.75], 90.0),
        (Plant::Fern(1.5), [1.95, y, -2.95], 90.0),
        (Plant::Fern(1.7), [4.45, y, -0.70], 90.0),
        (Plant::Fern(1.4), [2.35, y, 0.45], 90.0),
        (Plant::Fern(1.6), [-0.75, y, 4.60], 90.0),
        (Plant::Fern(1.5), [2.00, y, 4.50], 90.0),
        (Plant::Fern(1.3), [-2.20, y, 1.75], 30.0),
        (Plant::Fern(1.2), [-3.30, y, -0.75], 70.0),
        (Plant::Pumpkin(5.0), [-2.45, y, -3.05], 200.0),
        (Plant::Bean(2.4), [4.75, y, -1.75], 0.0),
        (Plant::Bean(2.2), [-4.85, y, 0.85], 0.0),
        (Plant::Rose(2.2), [1.65, y, -4.75], 0.0),
        (Plant::Rose(2.0), [-1.85, y, -4.85], 0.0),
        (Plant::Sunflower(2.3), [2.55, y, -4.35], 8.0),
        (Plant::Sunflower(2.0), [3.25, y, -3.95], -10.0),
        (Plant::Sunflower(2.5), [-2.65, y, -4.40], -8.0),
        (Plant::Hollyhock(2.2), [-3.35, y, -3.75], 0.0),
        (Plant::Hollyhock(1.9), [-3.85, y, -3.25], 60.0),
        (Plant::Hollyhock(2.0), [4.15, y, -2.95], 0.0),
        (Plant::Reed(1.7), [1.35, 0.50, 2.05], 20.0),
        (Plant::Reed(1.4), [0.05, 0.50, 2.20], 80.0),
        (Plant::Lily(1.3), [0.40, 0.565, 1.05], 0.0),
        (Plant::Lily(1.0), [1.05, 0.572, 1.60], 100.0),
        (Plant::Lavender(1.3), [-1.35, y, -3.60], 0.0),
        (Plant::Lavender(1.4), [1.25, y, -3.55], 0.0),
        (Plant::Lavender(1.2), [-1.70, y, -2.75], 0.0),
        (Plant::Butterfly(1.3), [-0.35, 1.75, -3.30], 30.0),
        (Plant::Butterfly(1.2), [0.95, 2.20, -2.30], -50.0),
        (Plant::Butterfly(1.2), [-1.20, 2.60, -0.60], 100.0),
    ]);
    bed = bed.meadow(70, [[-5.3, 5.3], [-5.3, 5.3]], [1.2, 2.1], |x, z| {
        let clear = |cx: f32, cz: f32, r: f32| (x - cx).hypot(z - cz) > r;
        let grows = x.hypot(z) < 5.3 && clear(0.55, 1.35, 1.7) && clear(0.0, -0.8, 1.7);
        (grows && (x.abs() > 1.2 || z > 0.0)).then_some(y)
    });
    // Outside, all but before the door.
    for (i, a) in turns(26) {
        let a = a + 0.05 * jitter(i, 77);
        if (a - 1.5 * PI).abs() < 0.42 {
            continue;
        }
        let at = round(a, 6.95 + 0.15 * jitter(i, 78), 0.0);
        let turn = outward(a);
        bed = match i % 5 {
            0 => bed.with(Plant::Fern(1.15), at, turn),
            1 => bed.with(Plant::Lavender(1.5), at, turn),
            2 => bed.with(Plant::Tuft(1.8), at, turn),
            3 => bed.with(Plant::Hollyhock(1.7), at, turn),
            _ => bed.with(Plant::Fern(0.9), at, turn),
        };
    }
    bed.grown()
}
