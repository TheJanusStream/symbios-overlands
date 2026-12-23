//! Rover - a Space-Outpost prop. The car everybody borrows: a flat white
//! chassis on four wheels woven like baskets, two orange seats under a
//! striped awning, a golden umbrella of an aerial at its bow, and behind
//! the seats the spade, the rake and the pot of whoever had it last. It
//! drives toward `-X`, so that one sees it whole from the front.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    bind, boss, cushion, cut_round, drum, firm, hoop, id_quat, limb, nest, plus, quat_mul, quat_x,
    quat_y, quat_z, slab, tipped, turned, upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{bars, rod, strap};

/// The wheels' radius, half their width, and where they stand.
const WHEEL: f32 = 0.47;
const HALF: f32 = 0.15;
const AXLE: [f32; 2] = [1.18, 0.86];
/// The top of the deck.
const DECK: f32 = 0.80;

pub struct Rover;

impl CatalogueEntry for Rover {
    fn slug(&self) -> &'static str {
        "rover"
    }
    fn name(&self) -> &'static str {
        "Rover"
    }
    fn description(&self) -> &'static str {
        "An open car on four woven wheels: two orange seats under a striped awning, garden tools, a golden dish."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A wheel woven of straps between two hoops, its axle along Z.
fn wheel(x: f32, z: f32) -> Vec<Generator> {
    const STRAPS: usize = 15;
    let middle = [x, WHEEL, z];
    let at = |a: f32, r: f32, side: f32| plus(middle, [r * a.cos(), r * a.sin(), side * HALF]);
    let mut parts = vec![
        // The hub: a dish in orange with a white cap on its outer side.
        tipped(drum(0.20, 0.20, 24, middle, Coat::Orange), upright()),
        tipped(drum(0.085, 0.36, 24, middle, Coat::White), upright()),
        // The wheel one feels: solid within its weave.
        firm(tipped(
            drum(WHEEL - 0.10, 0.10, 20, middle, Coat::Navy),
            upright(),
        )),
    ];
    for side in [-1.0, 1.0] {
        parts.push(tipped(
            hoop(
                [WHEEL - 0.016, 0.018],
                [6, 32],
                [x, WHEEL, z + side * HALF],
                Coat::Silver,
            ),
            upright(),
        ));
        for i in 0..STRAPS {
            let a = TAU * i as f32 / STRAPS as f32;
            let b = a + 0.42 * side;
            let mid = (a + b) / 2.0;
            let r = WHEEL - 0.012 + 0.006 * side;
            parts.push(strap(
                at(a, r, -1.0),
                at(b, r, 1.0),
                [mid.cos(), mid.sin(), 0.0],
                [0.036, 0.010],
                Coat::Silver,
            ));
        }
    }
    for i in 0..10 {
        let a = TAU * (i as f32 + 0.5) / 10.0;
        parts.push(rod(
            at(a, 0.17, 0.0),
            at(a, WHEEL - 0.02, 0.0),
            0.012,
            Coat::Silver,
        ));
    }
    // Its mudguard.
    let guard: Vec<[f32; 3]> = (0..6)
        .map(|i| {
            let a = 0.62 + (std::f32::consts::PI - 1.24) * i as f32 / 5.0;
            at(a, WHEEL + 0.085, 0.0)
        })
        .collect();
    for (i, ends) in guard.windows(2).enumerate() {
        let a = 0.62 + (std::f32::consts::PI - 1.24) * (i as f32 + 0.5) / 5.0;
        parts.push(strap(
            ends[0],
            ends[1],
            [a.cos(), a.sin(), 0.0],
            [2.0 * HALF + 0.09 + 0.003 * (i % 2) as f32, 0.026],
            Coat::Orange,
        ));
    }
    let inner = -z.signum();
    parts.push(rod(
        at(1.57, WHEEL + 0.08, 0.6 * inner),
        [x, DECK - 0.06, z + inner * 0.34],
        0.018,
        Coat::Silver,
    ));
    parts.push(rod(
        middle,
        [0.72 * x, DECK - 0.12, 0.30 * z],
        0.032,
        Coat::Gold,
    ));
    parts.push(rod(
        middle,
        [1.02 * x, DECK - 0.12, 0.30 * z],
        0.032,
        Coat::Gold,
    ));
    parts
}

/// A seat that looks toward `-X`.
fn seat(z: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [0.44, 0.20, 0.40],
            [0.12, DECK + 0.10, z],
            Coat::White,
        )),
        cushion(
            [0.25, 0.075, 0.225],
            [0.5; 2],
            [8, 16],
            [0.10, DECK + 0.25, z],
            Coat::Orange,
        ),
        tipped(
            cushion(
                [0.070, 0.34, 0.215],
                [0.5; 2],
                [8, 16],
                [0.38, DECK + 0.55, z],
                Coat::Orange,
            ),
            quat_z(-0.17),
        ),
        tipped(
            cushion(
                [0.060, 0.085, 0.125],
                [0.5; 2],
                [8, 12],
                [0.45, DECK + 0.96, z],
                Coat::White,
            ),
            quat_z(-0.17),
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            slab(
                [0.030, 0.62, 0.032],
                [0.312 + 0.002 * e, DECK + 0.55, z + e * 0.09],
                Coat::White,
            ),
            quat_z(-0.17),
        ));
    }
    parts
}

/// The awning: five strips of cloth over four bent rods.
fn awning() -> Vec<Generator> {
    const TOP: f32 = 2.16;
    const LONG: f32 = 1.75;
    let mut parts = Vec::new();
    // How high the cloth stands over a point across the car.
    let arch = |z: f32| TOP - 0.30 * (z / 0.80) * (z / 0.80);
    for i in 0..5 {
        let [a, b] = [i, i + 1].map(|k| -0.85 + 0.34 * k as f32);
        let lean = (arch(b) - arch(a)).atan2(b - a);
        let wide = ((b - a).powi(2) + (arch(b) - arch(a)).powi(2)).sqrt();
        let mid = (a + b) / 2.0;
        let coat = [Coat::Orange, Coat::White][i % 2];
        parts.push(tipped(
            slab(
                [LONG + 0.006 * (i % 2) as f32, 0.028, wide + 0.012],
                [0.10, (arch(a) + arch(b)) / 2.0, mid],
                coat,
            ),
            quat_x(-lean),
        ));
        // Its scalloped hem, fore and aft.
        for e in [-1.0, 1.0] {
            parts.push(tipped(
                slab(
                    [0.022, 0.12, wide - 0.05],
                    [
                        0.10 + e * (LONG / 2.0 - 0.02),
                        (arch(a) + arch(b)) / 2.0 - 0.07,
                        mid,
                    ],
                    coat,
                ),
                quat_x(-lean),
            ));
        }
    }
    for x in [-0.70, 0.88] {
        let bow: Vec<[f32; 4]> = [
            [-0.60, DECK - 0.04],
            [-0.64, 1.45],
            [-0.70, 1.86],
            [-0.36, arch(0.36) - 0.035],
            [0.0, arch(0.0) - 0.030],
            [0.36, arch(0.36) - 0.035],
            [0.70, 1.86],
            [0.64, 1.45],
            [0.60, DECK - 0.04],
        ]
        .map(|[z, y]| [x, y, z, 0.020])
        .to_vec();
        parts.push(limb(&bow, [7, 2], Coat::Silver));
    }
    parts
}

/// The golden umbrella on its mast at the bow, open to the sky.
fn dish() -> Vec<Generator> {
    let at = [-1.32, 1.92, 0.52];
    let turn = quat_mul(quat_y(0.5), quat_x(-0.55));
    let mut parts = vec![
        rod([-0.98, DECK - 0.04, 0.50], at, 0.026, Coat::Silver),
        tipped(
            cut_round(
                &[
                    (0.03, 0.0),
                    (0.20, 0.035),
                    (0.36, 0.115),
                    (0.47, 0.215),
                    (0.462, 0.222),
                    (0.35, 0.130),
                    (0.20, 0.052),
                    (0.0, 0.020),
                ],
                12,
                at,
                Coat::Gold,
            ),
            turn,
        ),
        tipped(
            boss(
                [0.045, 0.055, 0.045],
                [8, 12],
                plus(at, turned(turn, [0.0, 0.33, 0.0])),
                Coat::Red,
            ),
            turn,
        ),
        rod(
            at,
            plus(at, turned(turn, [0.0, 0.31, 0.0])),
            0.012,
            Coat::Silver,
        ),
    ];
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0;
        let from = plus(at, turned(turn, [0.40 * a.cos(), 0.16, 0.40 * a.sin()]));
        let to = plus(at, turned(turn, [0.0, 0.30, 0.0]));
        parts.push(rod(from, to, 0.010, Coat::Silver));
    }
    parts
}

/// Its bow: the console with its T-bar, two lamps, a bumper.
fn bow() -> Vec<Generator> {
    let mut parts = vec![
        firm(tipped(
            worn(
                [0.20, 0.52, 0.56],
                0.05,
                [-0.62, DECK + 0.22, 0.0],
                Coat::White,
            ),
            quat_z(0.22),
        )),
        tipped(
            slab([0.03, 0.17, 0.42], [-0.545, DECK + 0.36, 0.0], Coat::Navy),
            quat_z(0.22),
        ),
        rod(
            [-0.40, DECK + 0.20, 0.0],
            [-0.36, DECK + 0.46, 0.0],
            0.020,
            Coat::Silver,
        ),
        rod(
            [-0.36, DECK + 0.46, -0.10],
            [-0.36, DECK + 0.46, 0.10],
            0.028,
            Coat::Rubber,
        ),
        rod(
            [-0.52, DECK + 0.16, 0.0],
            [-0.40, DECK + 0.20, 0.0],
            0.030,
            Coat::Silver,
        ),
        // The battery, wrapped in foil, between the wheels.
        firm(cushion(
            [0.30, 0.20, 0.44],
            [0.3; 2],
            [8, 20],
            [-1.18, DECK - 0.02, 0.0],
            Coat::Foil,
        )),
        firm(cushion(
            [0.30, 0.18, 0.44],
            [0.3; 2],
            [8, 20],
            [1.18, DECK - 0.04, 0.0],
            Coat::Foil,
        )),
    ];
    for (i, coat) in [Coat::Amber, Coat::Fresh, Coat::Red]
        .into_iter()
        .enumerate()
    {
        parts.push(tipped(
            slab(
                [0.02, 0.045, 0.045],
                [-0.524, DECK + 0.36, -0.12 + 0.12 * i as f32],
                coat,
            ),
            quat_z(0.22),
        ));
    }
    for e in [-1.0, 1.0] {
        let at = [-1.52, DECK + 0.06, e * 0.29];
        let ahead = quat_z(std::f32::consts::FRAC_PI_2);
        parts.push(tipped(drum(0.105, 0.14, 24, at, Coat::White), ahead));
        parts.push(tipped(
            drum(
                0.082,
                0.03,
                16,
                plus(at, [-0.070, 0.0, 0.0]),
                Coat::NightLamp,
            ),
            ahead,
        ));
    }
    parts
}

/// What stands on the back deck: tools in their rack, a pot, a rolled
/// blanket, a box.
fn load() -> Vec<Generator> {
    let rack = 1.50;
    let mut parts = vec![
        rod(
            [rack, DECK - 0.10, -0.42],
            [rack, 1.62, -0.42],
            0.022,
            Coat::Silver,
        ),
        rod(
            [rack, DECK - 0.10, 0.42],
            [rack, 1.62, 0.42],
            0.022,
            Coat::Silver,
        ),
        // The arms that hold it off the deck.
        rod(
            [1.0, DECK - 0.06, -0.42],
            [rack + 0.01, DECK - 0.06, -0.42],
            0.024,
            Coat::Silver,
        ),
        rod(
            [1.0, DECK - 0.06, 0.42],
            [rack + 0.01, DECK - 0.06, 0.42],
            0.024,
            Coat::Silver,
        ),
        rod([rack, 1.60, -0.44], [rack, 1.60, 0.44], 0.022, Coat::Silver),
        rod([rack, 1.12, -0.44], [rack, 1.12, 0.44], 0.022, Coat::Silver),
        // Spade and rake.
        rod(
            [rack + 0.05, 0.96, -0.24],
            [rack + 0.05, 2.02, -0.24],
            0.018,
            Coat::Amber,
        ),
        slab(
            [0.022, 0.30, 0.20],
            [rack + 0.05, 0.90, -0.24],
            Coat::Silver,
        ),
        rod(
            [rack + 0.05, 2.02, -0.31],
            [rack + 0.05, 2.02, -0.17],
            0.018,
            Coat::Red,
        ),
        rod(
            [rack + 0.05, 0.70, 0.02],
            [rack + 0.05, 1.96, 0.02],
            0.018,
            Coat::Amber,
        ),
        slab([0.03, 0.035, 0.36], [rack + 0.05, 1.95, 0.02], Coat::Red),
        // A blanket, rolled.
        tipped(
            cushion(
                [0.115, 0.36, 0.115],
                [0.35, 1.0],
                [8, 16],
                [1.16, DECK + 0.27, 0.0],
                Coat::Cloth,
            ),
            quat_x(std::f32::consts::FRAC_PI_2),
        ),
    ];
    for i in 0..6 {
        let z = 0.02 - 0.15 + 0.06 * i as f32;
        parts.push(slab(
            [0.016, 0.10, 0.016],
            [rack + 0.05, 1.99, z],
            Coat::Red,
        ));
    }
    for z in [-0.17, 0.17] {
        parts.push(tipped(
            hoop([0.112, 0.016], [6, 16], [1.16, DECK + 0.27, z], Coat::Red),
            upright(),
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let deck = firm(worn(
        [2.10, 0.15, 1.16],
        0.05,
        [0.0, DECK - 0.075, 0.0],
        Coat::White,
    ));
    let mut parts = Vec::new();
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            parts.extend(wheel(x * AXLE[0], z * AXLE[1]));
        }
    }
    // The stripe along both its sides.
    for (z, turn) in [(-0.60, 0.0), (0.60, std::f32::consts::PI)] {
        parts.extend(bars([0.0, DECK - 0.29, z], [1.10, 0.22], quat_y(turn)));
        parts.push(firm(slab(
            [1.16, 0.26, 0.10],
            [0.0, DECK - 0.17, z * 0.93],
            Coat::White,
        )));
    }
    parts.push(firm(slab(
        [1.20, 0.07, 1.02],
        [0.0, DECK - 0.27, 0.0],
        Coat::Navy,
    )));
    parts.extend(seat(-0.29));
    parts.extend(seat(0.29));
    parts.extend(bow());
    parts.extend(awning());
    parts.extend(dish());
    parts.extend(load());
    parts.extend(Picture::Leaf.plate([0.62, DECK + 0.02, -0.582], id_quat(), 0.34, Coat::White));
    // A plant that rides along.
    let mut pot = Garden::new(8);
    pot.staked([0.78, DECK + 0.20, -0.36], 0.62, Coat::Red);
    parts.extend(pot.grown());
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.10, 0.0),
            (0.145, 0.22),
            (0.115, 0.22),
            (0.11, 0.18),
            (0.0, 0.18),
        ],
        14,
        [0.78, DECK - 0.01, -0.36],
        Coat::Clay,
    ));
    nest(deck, bind(parts))
}
