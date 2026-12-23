//! Solar array - a Space-Outpost structure. It flew once: a body in gold
//! foil on four golden legs, with six blue panels spread like a
//! dragonfly's wings and one round eye. Now it makes the colony's power,
//! and its wings give the best shade there is: somebody has hung a hammock
//! under one and keeps tomatoes under the other.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::catalogue::items::util::{
    bind, boss, cushion, cut_round, drum, firm, footing, footing_disc, hoop, id_quat, limb, nest,
    quat_mul, quat_x, quat_z, round, slab, tipped, turns, upright, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{facing, leg, lying_x, panel, porthole, rod, strap};

/// The wings' axle, how far they lean to the front, and a panel's size.
const AXLE: f32 = 3.05;
const LEAN: f32 = 0.60;
const PANEL: [f32; 2] = [1.42, 2.90];
/// Where a wing's post stands.
const POST: f32 = 5.62;

pub struct SolarArray;

impl CatalogueEntry for SolarArray {
    fn slug(&self) -> &'static str {
        "solar_array"
    }
    fn name(&self) -> &'static str {
        "Solar Array"
    }
    fn description(&self) -> &'static str {
        "A satellite come to rest on golden legs, blue wings spread to the sun; a hammock hangs in its shade."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The body: foil between a white foot and a white crown.
fn body() -> Vec<Generator> {
    let foot = [0.0, 2.02, 0.0];
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (0.82, 0.0),
                (1.02, 0.18),
                (1.02, 1.42),
                (0.86, 1.60),
                (0.0, 1.60),
            ],
            8,
            foot,
            Coat::Foil,
        )),
        cut_round(
            &[
                (0.0, 1.55),
                (0.92, 1.55),
                (0.92, 1.70),
                (0.70, 2.02),
                (0.34, 2.20),
                (0.0, 2.20),
            ],
            24,
            foot,
            Coat::White,
        ),
        drum(0.945, 0.10, 24, [0.0, 3.67, 0.0], Coat::Orange),
        cut_round(
            &[(0.30, -0.34), (0.44, -0.30), (0.58, 0.05), (0.0, 0.05)],
            16,
            foot,
            Coat::White,
        ),
        // Its eye.
        tipped(
            drum(0.50, 0.40, 28, [0.0, 2.86, -0.92], Coat::White),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            hoop([0.44, 0.07], [8, 32], [0.0, 2.86, -1.13], Coat::Orange),
            upright(),
        ),
        tipped(
            drum(0.40, 0.05, 28, [0.0, 2.86, -1.115], Coat::Navy),
            quat_x(FRAC_PI_2),
        ),
        boss([0.20, 0.20, 0.06], [8, 16], [0.0, 2.86, -1.14], Coat::Sky),
        boss(
            [0.05, 0.05, 0.02],
            [6, 10],
            [-0.08, 2.94, -1.195],
            Coat::White,
        ),
        // The small dish on its crown.
        rod([0.0, 4.18, 0.0], [0.0, 4.62, 0.0], 0.035, Coat::Silver),
        tipped(
            cut_round(
                &[
                    (0.0, 0.0),
                    (0.26, 0.05),
                    (0.47, 0.19),
                    (0.46, 0.20),
                    (0.25, 0.07),
                    (0.0, 0.02),
                ],
                20,
                [0.0, 4.60, 0.0],
                Coat::White,
            ),
            quat_x(-0.5),
        ),
        rod([0.0, 4.62, 0.0], [0.0, 4.98, -0.20], 0.014, Coat::Silver),
        boss([0.05; 3], [6, 10], [0.0, 4.99, -0.205], Coat::Red),
    ];
    for (_, turn) in turns(4) {
        let turn = turn + FRAC_PI_4;
        parts.extend(leg(
            round(turn, 0.88, 2.35),
            round(turn, 1.62, 0.40),
            round(turn, 0.66, 1.98),
            0.075,
        ));
    }
    // Straps over the foil, and a badge at its back.
    for (_, turn) in turns(8) {
        let turn = turn + PI / 8.0;
        parts.push(strap(
            round(turn, 0.958, 2.20),
            round(turn, 0.958, 3.44),
            round(turn, 1.0, 0.0),
            [0.10, 0.03],
            Coat::White,
        ));
    }
    parts.extend(Picture::Bolt.plate([0.0, 2.86, 0.93], facing(FRAC_PI_2), 0.78, Coat::Navy));
    parts.extend(porthole(
        [0.0, 3.92, -0.735],
        quat_mul(id_quat(), quat_x(0.62)),
        0.10,
        Coat::Orange,
    ));
    parts
}

/// One wing: `e` is its side.
fn wing(e: f32) -> Vec<Generator> {
    let way = quat_x(-LEAN);
    let mut parts = vec![
        tipped(
            drum(0.085, 4.75, 20, [e * 3.35, AXLE - 0.10, 0.03], Coat::White),
            lying_x(),
        ),
        tipped(
            drum(0.20, 0.24, 20, [e * 1.02, AXLE - 0.10, 0.03], Coat::Orange),
            lying_x(),
        ),
        // Its post, on a foot of printed soil.
        firm(drum(
            0.095,
            AXLE - 0.34,
            16,
            [e * POST, 0.24 + AXLE / 2.0, 0.03],
            Coat::White,
        )),
        firm(worn(
            [0.72, 0.46, 0.72],
            0.08,
            [e * POST, 0.20, 0.03],
            Coat::Printed,
        )),
        drum(0.112, 0.22, 16, [e * POST, 1.02, 0.03], Coat::Orange),
        drum(0.110, 0.09, 16, [e * POST, 1.22, 0.03], Coat::Red),
        drum(0.110, 0.08, 16, [e * POST, 0.83, 0.03], Coat::Amber),
        boss(
            [0.15; 3],
            [8, 14],
            [e * POST, AXLE - 0.10, 0.03],
            Coat::Orange,
        ),
        footing(0.6, 0.6, [e * POST, 0.03], 6.0),
    ];
    for i in 0..3 {
        let x = e * (1.98 + 1.50 * i as f32);
        parts.extend(panel([x, AXLE + 0.04, 0.0], way, PANEL, true));
    }
    parts
}

/// The hammock under one wing, slung from its post to a stake.
fn hammock() -> Vec<Generator> {
    let [a, b] = [-POST + 0.05, -2.55];
    let sag = |t: f32| 1.42 - 1.10 * (1.0 - (2.0 * t - 1.0).powi(2)) * 0.75;
    let mut parts = vec![
        firm(drum(0.060, 1.60, 12, [b, 0.80, 0.03], Coat::White)),
        boss([0.085; 3], [6, 12], [b, 1.62, 0.03], Coat::Orange),
        firm(slab([0.36, 0.20, 0.36], [b, 0.06, 0.03], Coat::Clay)),
    ];
    let at = |t: f32| [a + (b - a) * t, sag(t), 0.03];
    const STRIPS: usize = 9;
    for i in 0..STRIPS {
        let [p, q] = [i, i + 1].map(|k| at(0.20 + 0.60 * k as f32 / STRIPS as f32));
        let wide =
            0.82 + 0.12 * ((i as f32 + 0.5) / STRIPS as f32 * PI).sin() + 0.003 * (i % 2) as f32;
        let up = [-(q[1] - p[1]), q[0] - p[0], 0.0];
        parts.push(strap(
            p,
            q,
            up,
            [wide, 0.026],
            [Coat::Orange, Coat::White, Coat::Amber][i % 3],
        ));
    }
    for (end, near) in [(at(0.0), 0.20), (at(1.0), 0.80)] {
        for z in [-0.38, -0.13, 0.13, 0.38] {
            let mut to = at(near);
            to[2] += z;
            parts.push(rod(end, to, 0.010, Coat::Faded));
        }
    }
    // A cushion, and a book left open on the ground.
    parts.push(tipped(
        cushion(
            [0.16, 0.055, 0.26],
            [0.6; 2],
            [8, 14],
            [-4.55, sag(0.35) + 0.11, 0.03],
            Coat::Sky,
        ),
        quat_z(-0.32),
    ));
    parts
}

/// The bed under the other.
fn bed() -> Vec<Generator> {
    let [x, z] = [3.55, 0.35];
    let mut parts = vec![
        firm(worn([2.75, 0.46, 1.05], 0.07, [x, 0.17, z], Coat::Printed)),
        slab([2.55, 0.03, 0.85], [x, 0.398, z], Coat::Earth),
    ];
    let mut green = Garden::new(81);
    for i in 0..4 {
        green.staked(
            [x - 1.02 + 0.68 * i as f32, 0.40, z + 0.16],
            0.95,
            Coat::Red,
        );
    }
    for i in 0..6 {
        let coats = if i % 2 == 0 {
            [Coat::Fresh; 2]
        } else {
            [Coat::Leaf, Coat::Fresh]
        };
        green.rosette([x - 1.08 + 0.43 * i as f32, 0.40, z - 0.24], 0.25, coats);
    }
    parts.extend(green.grown());
    // The watering can.
    let can = [2.35, 0.0, -0.62];
    parts.push(firm(drum(
        0.15,
        0.30,
        16,
        [can[0], 0.16, can[2]],
        Coat::Sky,
    )));
    parts.push(rod(
        [can[0] - 0.10, 0.10, can[2]],
        [can[0] - 0.40, 0.38, can[2]],
        0.022,
        Coat::Sky,
    ));
    parts.push(rod(
        [can[0] - 0.38, 0.36, can[2]],
        [can[0] - 0.45, 0.42, can[2]],
        0.050,
        Coat::Amber,
    ));
    parts.push(limb(
        &[
            [can[0] + 0.13, 0.12, can[2], 0.016],
            [can[0] + 0.27, 0.24, can[2], 0.016],
            [can[0] + 0.16, 0.42, can[2], 0.016],
            [can[0], 0.42, can[2], 0.016],
            [can[0] - 0.10, 0.30, can[2], 0.016],
        ],
        [6, 3],
        Coat::Sky,
    ));
    parts
}

fn build_tree() -> Generator {
    let table = firm(drum(1.95, 0.40, 32, [0.0, 0.20, 0.0], Coat::Printed));
    let mut parts = vec![
        footing_disc(1.8, 6.0),
        drum(1.99, 0.07, 32, [0.0, 0.35, 0.0], Coat::Clay),
        // What it sends down to the colony.
        firm(drum(0.24, 1.40, 16, [0.0, 1.05, 0.0], Coat::White)),
        drum(0.29, 0.14, 16, [0.0, 0.92, 0.0], Coat::Orange),
        drum(0.29, 0.06, 16, [0.0, 1.05, 0.0], Coat::Red),
    ];
    parts.extend(body());
    for e in [-1.0, 1.0] {
        parts.extend(wing(e));
    }
    parts.extend(hammock());
    parts.extend(bed());
    nest(table, bind(parts))
}
