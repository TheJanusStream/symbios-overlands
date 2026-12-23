//! Airlock Gateway - the Space-Outpost social gate (#768). Two round towers
//! with rocket noses and lit portholes, and a round bridge from one to the
//! other on which a ringed planet stands, its small moon going slowly
//! round it. The one part that does something is the
//! [`GeneratorKind::Gateway`] zone in the opening: walking into it opens
//! the choice of where to go.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, boss, carried, cut_round, drum, firm, footing, hoop, id_quat, nest, plus, prim,
    quat_mul, quat_y, round, slab, steady, thrown, tipped, turned, turning, turns, up_along, wedge,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{Can, facing, flat_ring, lying_x, porthole, ramp, rod, stripes};

/// The top of the step, the inner faces of the jambs, the soffit.
const STEP: f32 = 0.28;
const JAMB: f32 = 1.50;
const SOFFIT: f32 = 3.90;
/// Where the towers stand, their radius and their shoulder.
const TOWER: f32 = 2.42;
const R: f32 = 0.86;
const SHOULDER: f32 = 4.75;
/// How deep the veil's edges lie in the frame.
const BED: f32 = 0.05;

pub struct SpaceOutpostGateway;

impl CatalogueEntry for SpaceOutpostGateway {
    fn slug(&self) -> &'static str {
        "space_outpost_gateway"
    }
    fn name(&self) -> &'static str {
        "Airlock Gateway"
    }
    fn description(&self) -> &'static str {
        "Two round towers with rocket noses and warm portholes carry a bridge, and on it a ringed planet with its moon."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One tower; `e` is its side.
fn tower(e: f32) -> Vec<Generator> {
    let x = e * TOWER;
    let can = Can {
        r: R,
        h: SHOULDER - STEP + 0.06,
        foot: 0.10,
        shoulder: 0.10,
    };
    let mut parts = vec![
        can.at([x, STEP - 0.03, 0.0], Coat::Shell),
        // Its nose, and the collar it sits on.
        drum(R + 0.05, 0.16, 28, [x, SHOULDER, 0.0], Coat::White),
        thrown(
            &[
                (0.0, 0.0),
                (0.84, 0.0),
                (0.78, 0.42),
                (0.57, 0.98),
                (0.27, 1.48),
                (0.07, 1.74),
                (0.0, 1.76),
            ],
            24,
            [x, SHOULDER + 0.06, 0.0],
            Coat::Orange,
        ),
        rod(
            [x, SHOULDER + 1.75, 0.0],
            [x, SHOULDER + 2.15, 0.0],
            0.020,
            Coat::Gold,
        ),
        boss([0.065; 3], [8, 12], [x, SHOULDER + 2.17, 0.0], Coat::Gold),
        // The jamb: the flat face the veil runs into.
        firm(slab(
            [0.56, SOFFIT - STEP + 0.12, 0.66],
            [e * (JAMB + 0.28), (STEP + SOFFIT) / 2.0 + 0.03, 0.0],
            Coat::White,
        )),
    ];
    parts.extend(stripes([x, 0.72, 0.0], R, 0.62));
    for z in [-1.0, 1.0] {
        let way = if z < 0.0 { id_quat() } else { quat_y(PI) };
        let wall = 0.985 * R * z;
        parts.extend(porthole([x, 3.98, wall], way, 0.25, Coat::Orange));
        parts.extend(porthole([x, 3.15, wall], way, 0.25, Coat::Orange));
        let sign = if e > 0.0 {
            Picture::Rocket
        } else {
            Picture::Leaf
        };
        parts.extend(sign.plate(
            [x, 2.06, wall],
            way,
            0.82,
            if e > 0.0 { Coat::Navy } else { Coat::White },
        ));
        // The stripe of the jamb.
        parts.push(slab(
            [0.09, SOFFIT - STEP - 0.20, 0.05],
            [e * (JAMB + 0.10), (STEP + SOFFIT) / 2.0 - 0.02, z * 0.335],
            Coat::Orange,
        ));
    }
    let [near, far] = if e > 0.0 {
        [Picture::Cat, Picture::Pot]
    } else {
        [Picture::Pot, Picture::Cat]
    };
    parts.push(near.at([x, 3.10, -0.985 * R - 0.045], id_quat(), 0.36));
    parts.push(far.at([x, 3.94, 0.985 * R + 0.045], quat_y(PI), 0.36));
    // Fins on its three free sides.
    for turn in [0.0, 0.30 * PI, -0.30 * PI] {
        let turn = if e > 0.0 { turn } else { PI - turn };
        let way = quat_mul(facing(turn), quat_y(PI));
        parts.push(prim(
            wedge([0.09, 1.30, 0.44], Coat::Orange.into()),
            plus([x, 0.0, 0.0], round(turn, R + 0.19, STEP + 0.62)),
            way,
        ));
    }
    // Its lamp on a bracket, warm at every hour.
    let hang = [e * (JAMB + 0.24), 3.02, -0.62];
    parts.push(rod(
        [hang[0], hang[1] + 0.26, -0.30],
        [hang[0], hang[1] + 0.26, hang[2]],
        0.024,
        Coat::Gold,
    ));
    parts.push(rod(
        [hang[0], hang[1] + 0.27, hang[2]],
        [hang[0], hang[1] + 0.10, hang[2]],
        0.018,
        Coat::Gold,
    ));
    parts.push(cut_round(
        &[
            (0.0, 0.17),
            (0.05, 0.17),
            (0.15, 0.06),
            (0.14, 0.05),
            (0.0, 0.08),
        ],
        14,
        hang,
        Coat::Orange,
    ));
    parts.push(lit(
        boss([0.115, 0.13, 0.115], [8, 14], hang, Coat::Lamp),
        Lamp::Bulb { over: 2.7 },
    ));
    parts
}

/// The bridge, and the planet on it with the moon that goes round.
fn bridge() -> Vec<Generator> {
    let y = SOFFIT + 0.66;
    let mut parts = vec![
        firm(slab(
            [3.84, 0.36, 0.70],
            [0.0, SOFFIT + 0.18, 0.0],
            Coat::White,
        )),
        tipped(drum(0.50, 3.60, 28, [0.0, y, 0.0], Coat::White), lying_x()),
    ];
    for (x, wide, coat) in [
        (1.18, 0.10, Coat::Amber),
        (1.02, 0.16, Coat::Orange),
        (0.86, 0.10, Coat::Red),
    ] {
        for e in [-1.0, 1.0] {
            parts.push(tipped(
                drum(0.525, wide, 28, [e * x, y, 0.0], coat),
                lying_x(),
            ));
        }
    }
    for x in [-0.46, 0.0, 0.46] {
        for (z, way) in [(-0.495, id_quat()), (0.495, quat_y(PI))] {
            parts.extend(porthole([x, y + 0.02, z], way, 0.155, Coat::Orange));
        }
    }
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.42, 0.0),
            (0.30, 0.12),
            (0.12, 0.34),
            (0.10, 0.62),
            (0.0, 0.62),
        ],
        18,
        [0.0, y + 0.42, 0.0],
        Coat::Gold,
    ));
    let middle = [0.0, y + 1.62, 0.0];
    let axis = [0.32, 0.93, -0.18];
    let lean = up_along(axis);
    let about = |v: [f32; 3]| plus(middle, turned(lean, v));
    let ring = [
        flat_ring([0.0; 3], [(0.93, 0.0), (1.05, 0.0)], 28, 0.026, Coat::Amber),
        flat_ring([0.0; 3], [(1.09, 0.0), (1.34, 0.0)], 28, 0.034, Coat::White),
    ]
    .concat();
    let mut parts_round = carried(ring, middle, lean, 1.0);
    for (up, r) in [(0.30, 0.655), (-0.12, 0.712)] {
        parts_round.push(tipped(
            hoop(
                [r - 0.012, 0.035],
                [6, 36],
                about([0.0, up, 0.0]),
                Coat::Amber,
            ),
            lean,
        ));
    }
    parts_round.push(tipped(
        hoop(
            [0.690 - 0.012, 0.055],
            [6, 36],
            about([0.0, 0.16, 0.0]),
            Coat::Red,
        ),
        lean,
    ));
    // What the rings are held by.
    for (_, turn) in turns(5) {
        parts_round.push(rod(
            about(round(turn, 0.66, 0.0)),
            about(round(turn, 1.12, 0.0)),
            0.013,
            Coat::Gold,
        ));
    }
    parts_round.push(rod(
        about([1.32, 0.0, 0.0]),
        about([1.62, 0.0, 0.0]),
        0.014,
        Coat::Gold,
    ));
    parts_round.push(boss(
        [0.135; 3],
        [10, 16],
        about([1.70, 0.0, 0.0]),
        Coat::Sky,
    ));
    parts.push(turning(
        boss([0.72; 3], [16, 28], middle, Coat::Orange),
        axis,
        steady(8.0),
        bind(parts_round),
    ));
    parts
}

fn build_tree() -> Generator {
    let step = firm(worn(
        [6.9, STEP, 2.7],
        0.10,
        [0.0, STEP / 2.0, 0.0],
        Coat::Printed,
    ));
    let mut parts = vec![
        nest(
            footing(6.7, 2.5, [0.0, 0.0], 3.5),
            vec![slab(
                [2.96, 0.02, 2.4],
                [0.0, STEP + 0.002, 0.0],
                Coat::Hexes,
            )],
        ),
        ramp(0.0, [-3.0, -1.28], STEP - 0.01, 2.7, Coat::Printed),
        ramp(0.0, [3.0, 1.28], STEP - 0.01, 2.7, Coat::Printed),
    ];
    for e in [-1.0, 1.0] {
        parts.extend(tower(e));
    }
    parts.extend(bridge());
    // Round beds at the towers' feet.
    let mut green = Garden::new(181);
    for e in [-1.0, 1.0] {
        let bed = [e * 2.0, -0.012, -1.62];
        parts.push(firm(cut_round(
            &[
                (0.0, 0.0),
                (0.34, 0.0),
                (0.42, 0.44),
                (0.38, 0.46),
                (0.36, 0.38),
                (0.0, 0.38),
            ],
            18,
            bed,
            Coat::White,
        )));
        parts.push(drum(
            0.40,
            0.08,
            20,
            plus(bed, [0.0, 0.24, 0.0]),
            Coat::Orange,
        ));
        green.bush(plus(bed, [0.0, 0.34, 0.0]), 0.40);
        green.flower(plus(bed, [0.16, 0.38, -0.14]), 0.48, Coat::Orange);
        green.flower(plus(bed, [-0.17, 0.38, -0.12]), 0.42, Coat::Blossom);
        green.flower(plus(bed, [0.02, 0.38, -0.22]), 0.36, Coat::Amber);
    }
    parts.extend(green.grown());
    let mut root = nest(step, bind(parts));
    // The veil: its edges bedded in the step, the jambs and the soffit.
    let [low, high] = [STEP - BED, SOFFIT + BED];
    attach(
        &mut root,
        prim(
            GeneratorKind::Gateway {
                size: Fp3([2.0 * (JAMB + BED), high - low, 0.50]),
            },
            [0.0, (low + high) / 2.0, 0.0],
            id_quat(),
        ),
    );
    root
}
