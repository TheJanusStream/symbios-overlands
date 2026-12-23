//! Scrap pile - old iron sorted by somebody who sees more in it, and what
//! they have made of it so far: a heron (#972). A prosperity-Poor scatter
//! prop.
//!
//! The bird stands on one leg on a dead boiler. Its body is a kettle beaten
//! out, its wings are sheets cut from whatever was flat, its neck a bent
//! pipe, its feet two garden rakes, its crest a pair of wires. Round it lies
//! the stock, each kind to itself: a cart wheel, corrugated sheet, rods tied
//! in a bundle, a crate of short ends, a pail.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    assemble, bind, boss, carried, cushion, cut_round, drum, firm, hoop, limb, quat_mul, quat_x,
    quat_y, quat_z, round_x, slab, strut, tipped, turns, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::{Coat, Wood};
use super::craft::lashing;

pub struct ScrapPile;

impl CatalogueEntry for ScrapPile {
    fn slug(&self) -> &'static str {
        "scrap_pile"
    }
    fn name(&self) -> &'static str {
        "Scrap Pile"
    }
    fn description(&self) -> &'static str {
        "Old iron sorted by kind, and the heron somebody has made of the best of it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Poor)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.3,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The heron, 1.5 m tall, drawn round the foot it stands on, looking to the
/// front.
fn heron() -> Vec<Generator> {
    let rod = |path: &[[f32; 4]]| limb(path, [6, 2], Coat::RustPlain);
    let nut = |at: [f32; 3], r: f32| boss([r, r * 0.8, r], [5, 6], at, Coat::Iron);
    let mut parts = vec![
        // The leg it stands on, and the one it has drawn up.
        rod(&[
            [0.0, 0.0, 0.0, 0.014],
            [0.0, 0.20, 0.018, 0.013],
            [0.0, 0.385, 0.045, 0.014],
            [0.0, 0.57, 0.018, 0.015],
            [0.0, 0.76, 0.010, 0.024],
        ]),
        rod(&[
            [-0.075, 0.76, 0.0, 0.024],
            [-0.080, 0.63, -0.055, 0.015],
            [-0.080, 0.535, -0.085, 0.014],
            [-0.080, 0.545, 0.030, 0.012],
            [-0.080, 0.500, 0.095, 0.012],
        ]),
        nut([0.0, 0.385, 0.045], 0.027),
        nut([-0.080, 0.535, -0.085], 0.027),
        // The kettle.
        tipped(
            boss(
                [0.118, 0.140, 0.255],
                [9, 14],
                [-0.036, 0.885, 0.020],
                Coat::Tin,
            ),
            quat_x(0.48),
        ),
        // The neck, a bent pipe with a coupling at either end.
        limb(
            &[
                [-0.036, 0.960, -0.165, 0.050],
                [-0.036, 1.010, -0.275, 0.034],
                [-0.036, 1.110, -0.310, 0.028],
                [-0.036, 1.215, -0.255, 0.026],
                [-0.036, 1.320, -0.195, 0.025],
                [-0.036, 1.420, -0.200, 0.025],
                [-0.036, 1.475, -0.260, 0.026],
            ],
            [8, 3],
            Coat::Glaze([0.62, 0.64, 0.62]),
        ),
        tipped(
            hoop(
                [0.041, 0.012],
                [5, 10],
                [-0.036, 1.010, -0.275],
                Coat::Bronze,
            ),
            quat_x(-0.75),
        ),
        hoop(
            [0.027, 0.010],
            [5, 10],
            [-0.036, 1.390, -0.196],
            Coat::Bronze,
        ),
        boss(
            [0.038, 0.040, 0.078],
            [7, 10],
            [-0.036, 1.492, -0.300],
            Coat::Glaze([0.62, 0.64, 0.62]),
        ),
        limb(
            &[
                [-0.036, 1.488, -0.360, 0.022],
                [-0.036, 1.478, -0.470, 0.014],
                [-0.036, 1.462, -0.620, 0.010],
            ],
            [5, 2],
            Coat::Bronze,
        ),
    ];
    // Rakes for feet.
    for a in [-0.45_f32, 0.0, 0.45, PI] {
        let long = if a > 3.0 { 0.075 } else { 0.130 };
        let (s, c) = a.sin_cos();
        parts.push(limb(
            &[
                [0.0, 0.022, 0.0, 0.011],
                [s * long, 0.004, -c * long, 0.010],
            ],
            [4, 2],
            Coat::RustPlain,
        ));
        parts.push(limb(
            &[
                [-0.080, 0.500, 0.095, 0.010],
                [
                    -0.080 + s * long * 0.8,
                    0.430 + 0.02 * c,
                    0.110 - c * 0.03,
                    0.010,
                ],
            ],
            [4, 2],
            Coat::RustPlain,
        ));
    }
    for (out, rise) in [(-0.012, 0.012), (0.014, -0.008)] {
        parts.push(limb(
            &[
                [-0.036 + out, 1.520, -0.270, 0.012],
                [-0.036 + out * 2.0, 1.530 + rise, -0.150, 0.010],
                [-0.036 + out * 3.0, 1.470 + rise * 2.0, -0.035, 0.010],
            ],
            [4, 2],
            Coat::Dark,
        ));
    }
    // Wings: three sheets to a side, each lapped over the next, and an eye.
    let sheets = [
        (
            [0.105, 0.200],
            [0.108, 0.935, -0.020],
            0.62,
            Coat::Glaze([0.20, 0.30, 0.38]),
        ),
        ([0.080, 0.225], [0.116, 0.865, 0.095], 0.50, Coat::Tin),
        (
            [0.055, 0.235],
            [0.112, 0.785, 0.185],
            0.42,
            Coat::Glaze([0.13, 0.20, 0.28]),
        ),
    ];
    for side in [-1.0_f32, 1.0] {
        for ([tall, long], [out, y, z], pitch, coat) in sheets {
            parts.push(tipped(
                cushion(
                    [0.012, tall * 0.8, long],
                    [0.9, 0.9],
                    [5, 10],
                    [-0.036 + side * out, y, z],
                    coat,
                ),
                quat_mul(quat_y(side * 0.10), quat_x(pitch)),
            ));
        }
        parts.push(boss(
            [0.012, 0.014, 0.014],
            [4, 6],
            [-0.036 + side * 0.034, 1.505, -0.325],
            Coat::Dark,
        ));
    }
    parts.push(tipped(
        cushion(
            [0.050, 0.010, 0.150],
            [0.4; 2],
            [4, 8],
            [-0.036, 0.735, 0.300],
            Coat::RustPlain,
        ),
        quat_x(0.62),
    ));
    parts
}

/// A cart's iron wheel, flat round the origin, facing the front.
fn wheel() -> Vec<Generator> {
    let r = 0.40;
    let mut parts = vec![
        tipped(hoop([r, 0.021], [6, 26], [0.0; 3], Coat::Rust), upright()),
        tipped(
            drum(0.058, 0.12, 12, [0.0; 3], Coat::RustPlain),
            quat_x(FRAC_PI_2),
        ),
    ];
    let spokes = turns(8)
        .filter(|(i, _)| *i != 5)
        .map(|(_, a)| {
            let (s, c) = (a + 0.2).sin_cos();
            strut(
                [0.05 * c, 0.05 * s, 0.0],
                [(r - 0.01) * c, (r - 0.01) * s, 0.0],
                0.012,
                5,
                Coat::RustPlain.into(),
            )
        })
        .collect();
    parts.extend(bind(spokes));
    parts
}

fn build_tree() -> Generator {
    // The crate of short ends.
    let mut parts = vec![firm(slab(
        [0.52, 0.54, 0.36],
        [-0.72, 0.02, -0.42],
        Coat::Boards(Wood::Grey, 0.09),
    ))];
    let mut ends = Vec::new();
    for (i, (x, z)) in [
        (-0.16, 0.06),
        (-0.07, -0.05),
        (0.02, 0.07),
        (0.09, -0.06),
        (0.17, 0.04),
        (0.18, -0.08),
    ]
    .into_iter()
    .enumerate()
    {
        let up = 0.11 + 0.05 * ((i * 3) % 4) as f32;
        let at = [-0.72 + x, 0.27, -0.42 + z];
        ends.push(strut(
            at,
            [at[0] + 0.05 * x.signum(), 0.29 + up, at[2] + z * 0.4],
            0.016 + 0.004 * (i % 3) as f32,
            6,
            [Coat::RustPlain, Coat::Tin, Coat::Bronze][i % 3].into(),
        ));
    }
    // The bundle of rods, tied twice.
    for (i, [x, y]) in [
        [-0.060, 0.030],
        [0.002, 0.031],
        [0.062, 0.030],
        [-0.030, 0.083],
        [0.032, 0.084],
        [0.0, 0.135],
    ]
    .into_iter()
    .enumerate()
    {
        let long = 0.52 + 0.05 * (i % 3) as f32;
        ends.push(strut(
            [0.93 + x, y, -long + 0.10],
            [0.93 + x, y, long + 0.10],
            0.030,
            7,
            [Coat::RustPlain, Coat::Tin][i % 2].into(),
        ));
    }
    parts.extend(bind(ends));
    for z in [-0.18, 0.36] {
        parts.push(lashing(
            [0.93, 0.066, z],
            [0.0, 0.0, 1.0],
            [0.112, 0.05],
            2.0,
        ));
    }
    // The boiler.
    let boiler = [-0.16, 0.205, 0.20];
    parts.push(firm(tipped(
        cut_round(
            &[
                (0.0, -0.52),
                (0.130, -0.505),
                (0.215, -0.460),
                (0.235, -0.420),
                (0.235, 0.420),
                (0.215, 0.460),
                (0.130, 0.505),
                (0.0, 0.52),
            ],
            18,
            boiler,
            Coat::Rust,
        ),
        round_x(),
    )));
    for x in [-0.33, 0.33] {
        parts.push(tipped(
            hoop(
                [0.234, 0.014],
                [5, 20],
                [boiler[0] + x, boiler[1], boiler[2]],
                Coat::Iron,
            ),
            round_x(),
        ));
    }
    parts.push(drum(0.05, 0.07, 10, [0.10, 0.455, 0.20], Coat::Iron));
    parts.extend(carried(heron(), [-0.20, 0.436, 0.20], quat_y(0.95), 1.0));
    // Sheets leaning on its back.
    for (x, z, turn, lean) in [(0.12, 0.56, 0.05, -0.50), (0.42, 0.62, -0.10, -0.62)] {
        parts.push(tipped(
            slab([0.70, 0.86, 0.016], [x, 0.36, z], Coat::Sheet),
            quat_mul(quat_y(turn), quat_mul(quat_x(lean), quat_z(turn * 0.6))),
        ));
    }
    // The wheel leans on its end.
    parts.extend(carried(
        wheel(),
        [0.42, 0.398, -0.150],
        quat_mul(quat_y(-0.30), quat_x(0.30)),
        1.0,
    ));
    // The pail.
    parts.extend(carried(
        vec![
            cut_round(
                &[
                    (0.0, 0.0),
                    (0.092, 0.0),
                    (0.130, 0.215),
                    (0.138, 0.222),
                    (0.122, 0.222),
                    (0.100, 0.090),
                    (0.0, 0.090),
                ],
                16,
                [0.0; 3],
                Coat::Tin,
            ),
            limb(
                &[
                    [-0.128, 0.200, 0.0, 0.010],
                    [-0.105, 0.110, -0.110, 0.010],
                    [0.0, 0.075, -0.160, 0.010],
                    [0.105, 0.110, -0.110, 0.010],
                    [0.128, 0.200, 0.0, 0.010],
                ],
                [4, 2],
                Coat::Iron,
            ),
            boss(
                [0.100, 0.045, 0.100],
                [5, 9],
                [0.0, 0.100, 0.0],
                Coat::RustPlain,
            ),
        ],
        [-0.17, 0.0, -0.44],
        quat_y(0.6),
        1.0,
    ));
    assemble(parts)
}
