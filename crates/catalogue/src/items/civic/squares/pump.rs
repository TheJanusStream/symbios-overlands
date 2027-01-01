//! The street pump (#2162) - the green cast-iron pump that stands at Berlin's
//! corners by the thousand, over a well of its own: a fluted column with a
//! crown, a dolphin's head that spouts to the front, a long handle at its
//! side, and a stone basin to catch what the dogs and the children leave.
//!
//! The column is one turned body with its mouldings in the outline. Its
//! flutes are the gaps between twelve staves set against the shaft: one
//! drawing, where a fluted surface would be a mesh of its own.
//!
//! Somebody has folded a boat of paper, and it is at sea.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::util::{
    assemble, blade, boss, cushion, cut_round, drum, firm, hoop, limb, planted, quat_mul, quat_x,
    quat_y, quat_z, round, tipped, turning, up_along, wobbling, worn,
};
use crate::making::wrought::Wrought;
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::Coat;
use super::super::craft::bud;
use super::coats::Finish;

/// Where the column and the basin stand, front to back.
const COLUMN_Z: f32 = 0.24;
const BASIN_Z: f32 = -0.30;
/// The plate's top, the basin's rim and its water.
const PLATE: f32 = 0.055;
const RIM: f32 = 0.400;
const POOL: f32 = 0.345;
/// The spout's height.
const MOUTH: f32 = 1.045;

pub struct Pump;

impl CatalogueEntry for Pump {
    fn slug(&self) -> &'static str {
        "square_pump"
    }
    fn name(&self) -> &'static str {
        "Street Pump"
    }
    fn description(&self) -> &'static str {
        "Green cast iron with a dolphin for a spout, and a paper boat in the basin."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.9,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The column: eight-sided foot, shaft, collar, head and its dome.
fn column() -> Vec<Generator> {
    let at = |y: f32| [0.0, y, COLUMN_Z];
    let foot = firm(cut_round(
        &[
            (0.0, 0.0),
            (0.215, 0.0),
            (0.215, 0.085),
            (0.190, 0.115),
            (0.165, 0.125),
            (0.165, 0.375),
            (0.185, 0.395),
            (0.185, 0.425),
            (0.150, 0.455),
            (0.0, 0.455),
        ],
        8,
        at(PLATE - 0.01),
        Finish::CastGreen,
    ));
    let shaft = firm(cut_round(
        &[
            // Sixteen stations, which is all a turned body may have.
            (0.0, 0.440),
            (0.150, 0.440),
            (0.138, 0.495),
            (0.100, 0.520),
            (0.092, 0.900),
            (0.126, 0.935),
            (0.118, 0.955),
            (0.122, 1.180),
            (0.158, 1.215),
            (0.118, 1.262),
            (0.118, 1.440),
            (0.160, 1.480),
            (0.120, 1.560),
            (0.080, 1.645),
            (0.030, 1.680),
            (0.0, 1.700),
        ],
        20,
        at(PLATE),
        Finish::CastGreen,
    ));
    let mut staves = Wrought::new();
    let mut stave = Wrought::new();
    stave.block(
        Finish::CastGreen,
        [0.016, 0.330, 0.024],
        [0.099, 0.720 + PLATE, 0.0],
    );
    staves.round(&stave, 12, 0.0);
    let mut panel = Wrought::new();
    // A raised panel on each side of the foot, and its boss.
    panel.block(
        Finish::CastGreen,
        [0.018, 0.180, 0.082],
        [0.153, 0.250 + PLATE, 0.0],
    );
    staves.round(&panel, 8, PI / 8.0);
    // The pin the handle turns on.
    let pin = PLATE + 1.352;
    staves.rod(
        Coat::Iron.into(),
        [0.060, pin, 0.0],
        [0.190, pin, 0.0],
        0.030,
        0.0,
    );
    vec![
        foot,
        shaft,
        staves.part(at(0.0), quat_y(0.0)),
        bud(at(1.690 + PLATE), 0.175, Coat::Gilt),
        hoop(
            [0.125, 0.010],
            [5, 20],
            at(1.352 + PLATE),
            Finish::Of(Coat::Gilt),
        ),
    ]
}

/// The dolphin that looks out of the column: its brow, its rolled lips,
/// the fins behind its cheeks and its crest.
fn dolphin() -> Vec<Generator> {
    let front = |ahead: f32| COLUMN_Z - ahead;
    let green = Finish::CastGreen;
    let mut parts = vec![
        limb(
            &[
                [0.0, MOUTH - 0.020, front(0.07), 0.064],
                [0.0, MOUTH + 0.020, front(0.15), 0.078],
                [0.0, MOUTH + 0.040, front(0.225), 0.082],
                [0.0, MOUTH + 0.026, front(0.285), 0.064],
                [0.0, MOUTH - 0.002, front(0.335), 0.046],
                [0.0, MOUTH - 0.020, front(0.368), 0.034],
            ],
            [10, 3],
            green,
        ),
        // The lips, rolled out round the water.
        tipped(
            hoop(
                [0.036, 0.0125],
                [6, 14],
                [0.0, MOUTH - 0.021, front(0.370)],
                green,
            ),
            up_along([0.0, -0.42, -0.9]),
        ),
        // Both eyes on one rod.
        limb(
            &[
                [-0.072, MOUTH + 0.046, front(0.262), 0.016],
                [0.072, MOUTH + 0.046, front(0.262), 0.016],
            ],
            [8, 2],
            Coat::Gilt,
        ),
        // The crest, from the brow up the column.
        planted(
            blade(
                -FRAC_PI_2,
                &[
                    [-0.010, 0.140, 0.010],
                    [0.060, 0.110, 0.030],
                    [0.120, 0.070, 0.030],
                    [0.180, 0.030, 0.012],
                ],
                0.5,
                [6, 2],
                green.into(),
            ),
            [0.0, MOUTH + 0.030, front(0.100)],
            quat_y(0.0),
        ),
    ];
    for side in [-1.0_f32, 1.0] {
        let fin = cushion(
            [0.075, 0.050, 0.011],
            [1.0, 1.5],
            [5, 12],
            [side * 0.098, MOUTH + 0.030, front(0.165)],
            green,
        );
        parts.push(tipped(
            fin,
            quat_mul(quat_y(side * 0.55), quat_z(side * 0.60)),
        ));
    }
    parts
}

/// The handle on its pin through the head, and the ball a hand polishes.
fn handle() -> Vec<Generator> {
    let y = 1.352 + PLATE;
    vec![
        limb(
            &[
                [0.155, y + 0.050, COLUMN_Z + 0.120, 0.014],
                [0.165, y - 0.010, COLUMN_Z - 0.050, 0.021],
                [0.200, y - 0.120, COLUMN_Z - 0.140, 0.018],
                [0.235, y - 0.330, COLUMN_Z - 0.165, 0.016],
                [0.245, y - 0.680, COLUMN_Z - 0.165, 0.016],
            ],
            [7, 3],
            Coat::Iron,
        ),
        boss(
            [0.030, 0.034, 0.030],
            [7, 10],
            [0.245, y - 0.695, COLUMN_Z - 0.168],
            Coat::Gilt,
        ),
    ]
}

/// The basin on the plate, and its water.
fn basin() -> Vec<Generator> {
    vec![
        firm(cut_round(
            &[
                (0.0, 0.040),
                (0.265, 0.040),
                (0.265, 0.095),
                (0.225, 0.125),
                (0.215, 0.165),
                (0.300, 0.300),
                (0.325, 0.345),
                (0.325, 0.385),
                (0.310, RIM),
                (0.262, RIM),
                (0.245, 0.382),
                (0.215, 0.250),
                (0.0, 0.230),
            ],
            24,
            [0.0, 0.0, BASIN_Z],
            Coat::Stone,
        )),
        drum(0.236, 0.02, 20, [0.0, POOL - 0.01, BASIN_Z], Coat::Water),
    ]
}

/// What runs from the dolphin's mouth, and the ring it draws.
fn thread() -> Vec<Generator> {
    let z = COLUMN_Z - 0.345;
    let foot = z - 0.085;
    vec![
        limb(
            &[
                [0.0, MOUTH - 0.018, z - 0.005, 0.020],
                [0.0, MOUTH - 0.034, z - 0.042, 0.018],
                [0.0, MOUTH - 0.120, z - 0.062, 0.012],
                [0.0, MOUTH - 0.340, z - 0.078, 0.010],
                [0.0, POOL - 0.010, foot, 0.013],
            ],
            [6, 3],
            Coat::Spray,
        ),
        hoop(
            [0.045, 0.010],
            [3, 14],
            [0.0, POOL + 0.002, foot],
            Coat::Spray,
        ),
    ]
}

/// The boat, folded from one sheet: a hull of two sides and the peak between
/// them. It turns about the basin as the water does, and rocks.
fn boat() -> Generator {
    let paper = Finish::Of(Coat::Paper);
    let mut folded = Wrought::new();
    // The hull's two sides lean out from the keel, each a long trapeze.
    for side in [-1.0_f32, 1.0] {
        folded.sheet_turned(
            paper,
            &[[-0.040, 0.0], [0.040, 0.0], [0.078, 0.042], [-0.078, 0.042]],
            [0.0, 0.0, side * 0.002],
            quat_x(side * 0.55),
        );
    }
    folded.sheet(paper, &[[-0.036, 0.004], [0.036, 0.004], [0.0, 0.088]], 0.0);
    let from = round(2.35, 0.135, POOL + 0.004);
    let at = [from[0], from[1], from[2] + BASIN_Z];
    let hub = boss([0.016, 0.010, 0.012], [4, 6], at, Coat::Paper);
    turning(
        hub,
        [0.0, 1.0, 0.0],
        wobbling(38.0, 9.0),
        vec![folded.part(at, quat_y(0.0))],
    )
}

fn build_tree() -> Generator {
    let mut parts = vec![firm(worn(
        [0.84, 0.355, 1.22],
        0.018,
        [0.0, PLATE - 0.1775, -0.08],
        Coat::Stone,
    ))];
    parts.extend(basin());
    parts.extend(column());
    parts.extend(dolphin());
    parts.extend(handle());
    parts.extend(thread());
    parts.push(boat());
    assemble(parts)
}
