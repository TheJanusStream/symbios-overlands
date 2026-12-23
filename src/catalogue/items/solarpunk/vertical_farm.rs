//! Vertical farm - a Solarpunk secondary. A stalk as high as a house of four
//! storeys carries five round terraces, each a dish of soil dripping with
//! something else to eat; eight ribs of ash stand round them like the wires
//! of a birdcage and open at the top into a flower of solar glass, whose cup
//! gathers the rain. Lamps under the dishes warm what grows below them.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    assemble, bind, boss, carried, cut_round, disc, drum, firm, footing_disc, glow, hoop, id_quat,
    jitter, limb, plus, round, slab, strut, thrown, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CORAL, CREAM, Coat, Glass, LAMPLIGHT, TURQUOISE};
use super::fx;
use super::joinery::{cutout, whorl};
use super::plants::{Garden, Plant, outward};

pub struct VerticalFarm;

const CLEARANCE: f32 = 7.0;

impl CatalogueEntry for VerticalFarm {
    fn slug(&self) -> &'static str {
        "vertical_farm"
    }
    fn name(&self) -> &'static str {
        "Vertical Farm"
    }
    fn description(&self) -> &'static str {
        "Five round terraces of vegetables on one stalk, in a cage of ribs that opens as a flower."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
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
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The terraces: the height of the rim and its radius.
const DISHES: [[f32; 2]; 5] = [
    [2.55, 2.75],
    [4.25, 2.62],
    [5.85, 2.36],
    [7.30, 2.02],
    [8.60, 1.60],
];
const PLINTH: f32 = 0.34;
const RIBS: usize = 8;

/// The stalk's radius at `y`.
fn stalk(y: f32) -> f32 {
    0.62 + 0.62 * (1.0 - y / 3.0).max(0.0).powi(2) - 0.022 * y
}

fn build_tree() -> Generator {
    let mut parts = vec![footing_disc(3.15, CLEARANCE)];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (3.22, 0.0),
            (3.28, 0.16),
            (3.16, PLINTH),
            (0.0, PLINTH),
        ],
        36,
        [0.0; 3],
        Coat::Mosaic(TURQUOISE),
    )));
    parts.push(firm(cut_round(
        &[
            (0.0, 0.2),
            (2.72, 0.2),
            (2.72, PLINTH + 0.025),
            (0.0, PLINTH + 0.025),
        ],
        32,
        [0.0; 3],
        Coat::Deck,
    )));
    parts.push(firm(drum(
        0.95,
        0.19,
        20,
        [0.0, 0.085, -3.35],
        Coat::Mosaic(CORAL),
    )));

    let wall: Vec<(f32, f32)> = std::iter::once((0.0, PLINTH - 0.02))
        .chain((0..=7).map(|i| {
            let y = PLINTH - 0.02 + 9.4 * i as f32 / 7.0;
            (stalk(y), y)
        }))
        .chain([(0.0, 9.72)])
        .collect();
    parts.push(firm(thrown(&wall, 24, [0.0; 3], Coat::Plaster(CREAM))));
    // A band of broken tiles winds up it.
    for half in 0..2 {
        let band: Vec<[f32; 4]> = (0..=14)
            .map(|i| {
                let t = (half as f32 + i as f32 / 14.0) / 2.0;
                let y = 0.5 + 9.0 * t;
                let [x, y, z] = round(0.9 + t * 3.0 * TAU, stalk(y) - 0.02, y);
                [x, y, z, 0.105]
            })
            .collect();
        parts.push(limb(
            &band,
            [6, 3],
            Coat::Mosaic(if half == 0 { CORAL } else { TURQUOISE }),
        ));
    }

    for (k, [y, r]) in DISHES.into_iter().enumerate() {
        let inner = stalk(y) - 0.04;
        let dish = [
            (inner, y - 0.78),
            (inner + 0.16, y - 0.62),
            (0.55 * r + 0.3, y - 0.40),
            (r - 0.10, y - 0.16),
            (r, y),
            (r - 0.03, y + 0.06),
            (r - 0.13, y + 0.04),
            (r - 0.17, y - 0.08),
            (inner, y - 0.08),
        ];
        let coat = if k % 2 == 0 { Coat::Honey } else { Coat::Ash };
        parts.push(firm(cut_round(&dish, 28, [0.0; 3], coat)));
        parts.push(cut_round(
            &[
                (inner, y - 0.10),
                (r - 0.155, y - 0.10),
                (r - 0.155, y - 0.03),
                (inner, y + 0.02),
            ],
            26,
            [0.0; 3],
            if k % 2 == 0 { Coat::Soil } else { Coat::Sod },
        ));
        parts.push(hoop(
            [r + 0.005, 0.045],
            [6, 34],
            [0.0, y - 0.005, 0.0],
            [Coat::Turquoise, Coat::Coral, Coat::Saffron][k % 3],
        ));
        // The lamp under the dish.
        let ring = 0.50 * r + 0.32;
        parts.push(hoop(
            [ring, 0.040],
            [5, 26],
            [0.0, y - 0.47, 0.0],
            glow(LAMPLIGHT, 1.5),
        ));
    }
    cage(&mut parts);
    door(&mut parts);
    hoist(&mut parts);
    parts.push(terraces());
    parts.push(fx::pollen_drift([0.0, 3.0, 0.0], 0x9A71_0002));
    assemble(parts)
}

/// The ribs, and the flower they open into.
fn cage(parts: &mut Vec<Generator>) {
    let turn = PI / RIBS as f32;
    for (_, a) in turns(RIBS) {
        let rib: Vec<[f32; 4]> = [
            [3.00, 0.10, 0.120],
            [3.10, 1.30, 0.105],
            [3.08, 2.90, 0.095],
            [2.94, 4.60, 0.088],
            [2.66, 6.20, 0.080],
            [2.28, 7.60, 0.074],
            [1.80, 8.90, 0.068],
            [1.36, 9.85, 0.064],
            [1.24, 10.45, 0.058],
            [1.55, 11.10, 0.050],
            [2.20, 11.75, 0.040],
            [2.72, 12.05, 0.026],
        ]
        .into_iter()
        .map(|[out, y, thick]| {
            let [x, y, z] = round(a + turn, out, y);
            [x, y, z, thick]
        })
        .collect();
        parts.push(limb(&rib, [7, 3], Coat::Ash));
    }
    for (r, y, thick) in [
        (3.115, 1.30, 0.035),
        (2.30, 7.58, 0.032),
        (1.30, 10.08, 0.060),
    ] {
        parts.push(hoop([r, thick], [6, 32], [0.0, y, 0.0], Coat::Honey));
    }
    let petals = whorl(
        RIBS,
        0.0,
        &[
            [1.10, 0.0, 0.022],
            [1.28, 0.55, 0.040],
            [1.72, 1.25, 0.048],
            [2.45, 1.90, 0.034],
            [3.05, 2.15, 0.003],
        ],
        13.0,
        &[
            Coat::Cells(Glass::Amber),
            Coat::Cells(Glass::Leaf),
            Coat::Cells(Glass::Amber),
            Coat::Cells(Glass::Sky),
        ],
    );
    parts.extend(carried(petals, [0.0, 9.95, 0.0], id_quat(), 1.0));
    // The cup that gathers the rain, and the pistil in it.
    parts.push(thrown(
        &[
            (0.0, 9.55),
            (0.45, 9.65),
            (0.98, 10.25),
            (1.12, 10.70),
            (1.04, 10.70),
            (0.90, 10.45),
            (0.0, 10.40),
        ],
        24,
        [0.0; 3],
        Coat::Copper,
    ));
    parts.push(drum(0.93, 0.03, 20, [0.0, 10.50, 0.0], Coat::Water));
    parts.push(thrown(
        &[
            (0.0, 10.4),
            (0.12, 10.4),
            (0.07, 10.9),
            (0.05, 11.6),
            (0.15, 11.72),
            (0.10, 11.92),
            (0.0, 11.96),
        ],
        12,
        [0.0; 3],
        glow(LAMPLIGHT, 1.4),
    ));
    for (i, a) in turns(6) {
        let [x, _, z] = round(a, 0.52, 0.0);
        parts.push(limb(
            &[
                [0.3 * x, 10.4, 0.3 * z, 0.026],
                [0.6 * x, 11.0, 0.6 * z, 0.020],
                [x, 11.30 + 0.06 * jitter(i, 2), z, 0.018],
                [1.2 * x, 11.26, 1.2 * z, 0.050],
            ],
            [5, 3],
            Coat::Saffron,
        ));
    }
}

/// The door in the stalk's foot, and the round windows of the stair in it.
fn door(parts: &mut Vec<Generator>) {
    let leaf = [
        [0.42, 0.0],
        [0.46, 0.95],
        [0.36, 1.45],
        [0.0, 1.88],
        [-0.36, 1.45],
        [-0.46, 0.95],
        [-0.42, 0.0],
    ];
    let z = -stalk(PLINTH) - 0.045;
    parts.push(firm(slab(
        [0.9, 1.3, 0.5],
        [0.0, PLINTH + 0.64, z + 0.32],
        Coat::Lime,
    )));
    parts.push(cutout(
        &leaf,
        [0.0, PLINTH + 0.03, z],
        id_quat(),
        Coat::Turquoise,
    ));
    let frame: Vec<[f32; 4]> = leaf
        .iter()
        .map(|&[x, y]| [1.10 * x, PLINTH + 0.02 + 1.03 * y, z - 0.01, 0.065])
        .collect();
    parts.push(limb(&frame, [7, 4], Coat::Ash));
    parts.push(boss(
        [0.04; 3],
        [6, 8],
        [0.26, PLINTH + 0.95, z - 0.04],
        Coat::Copper,
    ));
    parts.push(disc(
        0.15,
        0.05,
        14,
        [0.0, PLINTH + 1.38, z - 0.015],
        Coat::Pane(Glass::Amber),
    ));
    let mut eyes = Vec::new();
    for (i, y) in [3.15, 4.85, 6.40, 7.85, 9.15_f32].into_iter().enumerate() {
        for side in [0.0, PI] {
            let a = -FRAC_PI_2 + 0.5 - 0.35 * i as f32 + side;
            let r = stalk(y);
            let glass = [
                Glass::Amber,
                Glass::Sky,
                Glass::Rose,
                Glass::Leaf,
                Glass::Amber,
            ][i];
            eyes.push(strut(
                round(a, r - 0.2, y),
                round(a, r + 0.035, y),
                0.20,
                14,
                Coat::Honey.into(),
            ));
            eyes.push(strut(
                round(a, r - 0.2, y),
                round(a, r + 0.055, y),
                0.15,
                14,
                Coat::Pane(glass).into(),
            ));
        }
    }
    parts.extend(bind(eyes));
}

/// The arm that lets the harvest down in a basket, and what came before it.
fn hoist(parts: &mut Vec<Generator>) {
    let a = -0.62_f32;
    let on = |out: f32, y: f32| round(a, out, y);
    let arm: Vec<[f32; 4]> = [
        (0.5, 7.9, 0.07),
        (1.6, 8.30, 0.065),
        (2.8, 8.42, 0.055),
        (3.55, 8.20, 0.045),
    ]
    .into_iter()
    .map(|(out, y, thick)| {
        let [x, y, z] = on(out, y);
        [x, y, z, thick]
    })
    .collect();
    parts.push(limb(&arm, [7, 4], Coat::Honey));
    let end = on(3.55, 8.20);
    let hangs = on(3.55, 1.55);
    let rim = plus(hangs, [0.0, 0.62, 0.0]);
    let mut ropes = vec![strut(
        end,
        plus(rim, [0.0, 0.42, 0.0]),
        0.012,
        4,
        Coat::Straw.into(),
    )];
    for (_, b) in turns(3) {
        ropes.push(strut(
            plus(rim, [0.0, 0.42, 0.0]),
            plus(rim, round(b, 0.27, -0.02)),
            0.009,
            4,
            Coat::Lime.into(),
        ));
    }
    parts.extend(bind(ropes));
    let basket = [
        (0.0, 0.24),
        (0.20, 0.24),
        (0.29, 0.60),
        (0.26, 0.61),
        (0.20, 0.52),
        (0.0, 0.52),
    ];
    parts.push(thrown(&basket, 16, hangs, Coat::Straw));
    let crate_at = [-1.75, PLINTH + 0.03, -2.02];
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.27, 0.0),
            (0.34, 0.34),
            (0.31, 0.35),
            (0.27, 0.28),
            (0.0, 0.28),
        ],
        16,
        crate_at,
        Coat::Straw,
    )));
    for (i, b) in turns(7) {
        let coat = [Coat::Coral, Coat::Saffron, Coat::Pane(Glass::Leaf)][i % 3];
        let out = if i == 6 { 0.0 } else { 0.15 };
        parts.push(boss(
            [0.075, 0.068, 0.07],
            [5, 8],
            plus(hangs, round(b, 0.8 * out, 0.55)),
            coat,
        ));
        parts.push(boss(
            [0.085, 0.075, 0.08],
            [5, 8],
            plus(crate_at, round(b, 1.2 * out, 0.31)),
            coat,
        ));
    }
}

/// What grows on each dish, and round the foot.
fn terraces() -> Generator {
    let mut bed = Garden::new(53).sides(3);
    for (k, [y, r]) in DISHES.into_iter().enumerate() {
        // Over every rim something hangs, close by close.
        let n = [17, 16, 14, 12, 9][k];
        for (i, a) in turns(n) {
            let a = a + 0.4 * k as f32 + 0.05 * jitter(i, k + 40);
            let (rim, turn) = (round(a, r - 0.20, y + 0.03), outward(a));
            bed = match (i + k) % 8 {
                1 | 5 => bed.with(Plant::Nasturtium(6.0), rim, turn),
                3 if k % 2 == 0 => bed.with(Plant::Fern(0.8), rim, turn),
                3 | 7 => bed.with(Plant::Rose(1.5), rim, turn),
                _ => bed.with(Plant::Ivy(2.0 + ((i + k) % 3) as f32), rim, turn),
            };
        }
        // Behind it the crops, each dish its own.
        let n = [14, 13, 11, 9, 7][k];
        for (i, a) in turns(n) {
            let a = a + 0.9 * k as f32 + 0.08 * jitter(i, k + 50);
            let (at, turn) = (round(a, r - 0.56, y - 0.05), outward(a));
            bed = match (k, i % 2) {
                (0, 0) => bed.with(Plant::Chard(1.9), at, turn),
                (0, _) => bed.with(Plant::Lettuce(1.9), at, turn),
                (1, 0) => bed.with(Plant::Tomato(1.15), at, turn),
                (1, _) => bed.with(Plant::Chard(1.7), at, turn),
                (2, 0) => bed.with(Plant::Sunflower(1.05), at, turn),
                (2, _) => bed.with(Plant::Lettuce(1.9), at, turn),
                (3, 0) => bed.with(Plant::Tomato(0.95), at, turn),
                (3, _) => bed.with(Plant::Lavender(1.2), at, turn),
                (_, 0) => bed.with(Plant::Lavender(1.3), at, turn),
                _ => bed.with(Plant::Rose(1.6), at, turn),
            };
        }
        // Meadow between them.
        for (i, a) in turns([13, 12, 9, 6, 4][k]) {
            let a = a + 0.3 * k as f32 + 0.2;
            let out = 0.5 * (r - 0.56 + stalk(y) + 0.32) + 0.10 * jitter(i, k + 60);
            let at = round(a, out, y - 0.03);
            bed = bed.with(
                Plant::Tuft(1.3 + 0.3 * jitter(i, k + 61)),
                at,
                71.0 * i as f32,
            );
        }
        // Next to the stalk grows what bears the shade.
        if k < 4 {
            for (i, a) in turns(5 - k) {
                let a = a + 1.7 * k as f32;
                let at = round(a, stalk(y) + 0.32, y - 0.02);
                bed = if (i + k) % 3 == 1 {
                    bed.with(Plant::Bean(1.25), at, outward(a))
                } else {
                    bed.with(Plant::Fern(1.25), at, outward(a))
                };
            }
        }
    }
    // Beans go up four of the ribs.
    for (i, k) in [2, 3, 6, 7].into_iter().enumerate() {
        let a = TAU * k as f32 / RIBS as f32 + PI / RIBS as f32;
        bed = bed.with(
            Plant::Bean(2.0),
            round(a, 2.93, PLINTH - 0.05),
            70.0 * i as f32,
        );
    }
    for (i, a) in [0.15_f32, 0.62, 1.25, 1.75, 2.4, 2.95, 3.6, 4.05, 5.4, 5.85]
        .into_iter()
        .enumerate()
    {
        let at = round(a, 3.52, 0.0);
        bed = match i % 3 {
            0 => bed.with(Plant::Fern(1.1), at, outward(a)),
            1 => bed.with(Plant::Lavender(1.4), at, outward(a)),
            _ => bed.with(Plant::Tuft(1.5), at, outward(a)),
        };
    }
    bed.with(Plant::Butterfly(1.2), [0.95, 1.5, -3.2], 20.0)
        .grown()
}
