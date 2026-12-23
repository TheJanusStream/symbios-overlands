//! Pirate gateway - the harbour gate into this world. Two painted longboats
//! stand on their sterns for gateposts, a lantern on the thwart of each;
//! between their bows sits the crown of a galleon's stern with the sun in
//! it, and behind them two white coral piers hold the way open.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, carried, firm, footing, id_quat, nest, prim, quat_mul, quat_y, quat_z, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::cargo::bottle;
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, TEAL};
use super::figures::{Mark, parrot, scallop, starfish};
use super::fx;
use super::hull::Hull;
use super::port::{bollard, compass, quay};
use super::rig::{bound, coil, rope, ship_lantern};
use super::stern::{PROUD, crown};

pub struct PirateGateway;

impl CatalogueEntry for PirateGateway {
    fn slug(&self) -> &'static str {
        "pirate_gateway"
    }
    fn name(&self) -> &'static str {
        "Harbour Gate"
    }
    fn description(&self) -> &'static str {
        "Two painted longboats on end for gateposts, a gilded stern's crown between them, lanterns lit."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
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

/// The quay's top, half the way's width, and the underside of its beam.
const SILL: f32 = 0.36;
const HALF: f32 = 1.42;
const BEAM: f32 = 3.62;
/// The middle of a pier, and its size but for its height.
const PIER: [f32; 2] = [0.56, 0.86];

/// A gatepost's boat.
const BOAT: Hull = Hull {
    fore: 2.75,
    aft: 2.30,
    beam: 0.72,
    depth: 0.60,
    sheer: [0.42, 0.10],
    rocker: [0.26, 0.04],
    rake: 0.12,
    transom: 0.66,
    bilge: 1.44,
    strakes: 6,
    over: false,
};
/// Where her keel's middle stands: beside the way, behind, off the ground.
const STANDS: [f32; 3] = [2.20, SILL + BOAT.aft + 0.04, -0.36];

/// The boat at the side `e`, on her stern, open to the front, and what is on
/// her thwarts.
fn boat(e: f32, topsides: [Coat; 2]) -> Vec<Generator> {
    let white = [CREAM, Coat::Plain(Hue::Bone)];
    let mut parts = BOAT.laid(
        7,
        [-1.0, 1.0],
        &[white, white, white, topsides, topsides, topsides, topsides],
    );
    parts.extend(BOAT.wale(0.52, 0.026, [-1.0, 0.985], Coat::Gold));
    parts.extend(BOAT.wale(1.0, 0.048, [-1.01, 0.99], RED));
    parts.extend(BOAT.quarters(0.046, RED));
    parts.push(BOAT.keelson(0.060, 0.26, OAK));
    parts.extend(BOAT.board(0.08, &[CREAM, CREAM, topsides[0], topsides[0], RED]));
    let turn = quat_mul(quat_y(-FRAC_PI_2), quat_z(FRAC_PI_2));
    let [x, y, z] = STANDS;
    let mut parts = carried(parts, [e * x, y, z], turn, 1.0);
    // Her thwarts are shelves now.
    let mut shelf = |up: f32, slim: f32| -> [f32; 3] {
        let at = [e * x, SILL + up, z - 0.30];
        parts.push(slab([1.36 * slim, 0.055, 0.44], at, Coat::Plain(Hue::Sun)));
        [at[0], at[1] + 0.026, at[2]]
    };
    let low = shelf(1.22, 0.96);
    let high = shelf(2.72, 0.92);
    let [lx, ly, lz] = low;
    parts.extend(ship_lantern([lx, ly, lz - 0.02], 0.80, Some(1.5)));
    let [hx, hy, hz] = high;
    if e > 0.0 {
        parts.extend(carried(
            scallop([0.0; 3], 0.36, 9),
            [hx, hy + 0.02, hz],
            id_quat(),
            1.0,
        ));
    } else {
        for (i, dx) in [-0.32, -0.08, 0.20].into_iter().enumerate() {
            parts.extend(bottle(
                [hx + dx, hy - 0.004, hz + 0.03 * i as f32],
                0.36 + 0.05 * i as f32,
                [Coat::Leaf, RED, TEAL][i],
            ));
        }
    }
    parts
}

fn build_tree() -> Generator {
    let (root, paving) = quay([5.8, 3.2], SILL);
    let mut parts = vec![paving];
    for e in [-1.0, 1.0] {
        let x = e * (HALF + PIER[0] / 2.0);
        let tall = BEAM - SILL + 0.10;
        parts.push(firm(slab(
            [PIER[0], tall, PIER[1]],
            [x, SILL - 0.03 + tall / 2.0, 0.05],
            Coat::White,
        )));
        for (y, high) in [(SILL + 0.17, 0.36), (2.05, 0.16)] {
            parts.push(slab(
                [PIER[0] + 0.02, high, PIER[1] + 0.08],
                [x + e * 0.03, y, 0.05],
                Coat::Plain(Hue::Pink),
            ));
        }
        let topsides = if e > 0.0 {
            [BLUE, Coat::Plain(Hue::Sky)]
        } else {
            [TEAL; 2]
        };
        parts.extend(boat(e, topsides));
    }
    // The beam: a wale of blue planks, a band of scrolls on both its faces.
    parts.push(firm(slab(
        [2.0 * (HALF + PIER[0]) + 0.10, 0.62, 0.80],
        [0.0, BEAM + 0.31, 0.05],
        Coat::Lying(Hue::Blue, 0.20),
    )));
    for f in [-1.0, 1.0] {
        parts.push(slab(
            [2.0 * HALF - 0.10, 0.40, 0.05],
            [0.0, BEAM + 0.32, 0.05 + f * 0.405],
            Coat::RedScrolls,
        ));
        for y in [0.055, 0.585] {
            parts.push(slab(
                [2.0 * HALF + 0.06, 0.10, 0.12],
                [0.0, BEAM + y, 0.05 + f * 0.41],
                Coat::Gold,
            ));
        }
    }
    let top = BEAM + 0.62;
    parts.push(slab(
        [2.0 * (HALF + PIER[0]) + 0.24, 0.11, 1.0],
        [0.0, top + 0.03, 0.05],
        Coat::Gold,
    ));
    parts.extend(crown([0.0, top + 0.08, -0.16], [1.36, 1.02], &PROUD));
    parts.extend(carried(
        compass([0.0; 3], 0.40),
        [0.0, top + 0.56, 0.16],
        quat_y(PI),
        1.0,
    ));
    parts.extend(ship_lantern([0.0, top + 1.06, 0.02], 0.90, Some(4.6)));
    // Ropes from the boats' stems to the crown's foot.
    for e in [-1.0, 1.0] {
        parts.push(rope(
            [e * STANDS[0], SILL + 4.75, STANDS[2] - 0.45],
            [e * 1.1, top + 0.10, 0.0],
            0.020,
        ));
        parts.push(bollard([e * 2.55, SILL - 0.02, -1.28], 0.46));
    }
    parts.extend(coil([-2.05, SILL, 1.12], 0.30, 3));
    parts.extend(starfish([1.62, SILL + 0.01, -1.30], 0.14, 0.4));
    parts.push(firm(worn(
        [0.62, 0.46, 0.50],
        0.04,
        [2.20, SILL + 0.22, 1.05],
        Coat::Lying(Hue::Oak, 0.11),
    )));
    parts.extend(parrot(
        Mark::yawed([-1.55, top + 0.12, -0.28], 0.4, 0.85),
        false,
    ));
    // The veil: its edges lie bedded in the piers, the beam and the quay.
    let high = BEAM - SILL + 0.09;
    let mut parts = bound(parts);
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.10, high, 0.50]),
        },
        [0.0, SILL - 0.045 + high / 2.0, 0.05],
        id_quat(),
    ));
    let mut gate = nest(root, parts);
    attach(&mut gate, footing(5.5, 2.9, [0.0, 0.0], 3.5));
    gate.audio = fx::harbour_swell();
    gate
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is furniture, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&PirateGateway.build("")), 1);
    }
}
