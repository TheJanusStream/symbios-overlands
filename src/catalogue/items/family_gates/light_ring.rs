//! Light Ring Gateway - a family gate for the far future (#1796), stood by
//! space outpost, monolith and neon-city worlds beside their own. A black
//! disc stands before a light, as a planet stands before its sun: a ring of
//! dark blocks with the light in their seams, golden rays, a star map in
//! gold on its face, and through its middle a door.
//!
//! `themes()` stays empty, as `civic_gateway`'s does: the gate reaches the
//! space outpost, alien monolithic and cyberpunk pools through
//! `kindred_gates`.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::space_outpost::eclipse::{corona, gold, lamp, light, star_map, stone};
use crate::catalogue::items::util::{
    attach, battered, bind_walls, boss, drum, firm, footing, id_quat, nest, prim, quat_y, slab,
    wedge, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};

pub struct LightRingGateway;

impl CatalogueEntry for LightRingGateway {
    fn slug(&self) -> &'static str {
        "light_ring_gateway"
    }
    fn name(&self) -> &'static str {
        "Light Ring Gateway"
    }
    fn description(&self) -> &'static str {
        "A black disc before a ring of light, a star map in gold on its face, and through its middle a door."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn footprint(&self) -> Footprint {
        super::gate_footprint()
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The top of the step, half the door's width, and the door's head.
const STEP: f32 = 0.32;
const HALF: f32 = 1.32;
const HEAD: f32 = 3.86;
/// The disc's middle, the radius its blocks stand on, and half its depth.
const MIDDLE: [f32; 3] = [0.0, 2.95, 0.0];
const R: f32 = 2.80;
const DEEP: f32 = 0.22;
/// How deep the veil's edges lie in the frame.
const BED: f32 = 0.045;

/// The disc, cut round its door: the two jambs and the head stay parts of
/// their own, for the veil's fit is measured on them.
fn disc() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        for (i, [from, to, half]) in [[HALF, 1.82, 2.28], [1.82, 2.26, 1.86], [2.26, 2.62, 1.28]]
            .into_iter()
            .enumerate()
        {
            let low = (MIDDLE[1] - half).max(STEP - 0.06 - 0.01 * i as f32);
            let high = MIDDLE[1] + half;
            // Each a hair thinner than the last, and bedded in it.
            let deep = 2.0 * DEEP - 0.012 * i as f32;
            let lap = if i == 0 { 0.0 } else { 0.03 };
            parts.push(firm(slab(
                [to - from + lap, high - low, deep],
                [e * (from + to - lap) / 2.0, (low + high) / 2.0, 0.0],
                stone(0),
            )));
        }
    }
    let top = MIDDLE[1] + 2.56;
    parts.push(firm(slab(
        [2.0 * HALF + 0.06, top - HEAD, 2.0 * DEEP - 0.006],
        [0.0, (HEAD + top) / 2.0, 0.0],
        stone(0),
    )));
    parts
}

/// A golden line round the door, and light along its inner edge.
fn trim() -> Vec<Generator> {
    let mut parts = Vec::new();
    for z in [-1.0, 1.0] {
        let face = z * (DEEP + 0.004);
        for e in [-1.0, 1.0] {
            parts.push(slab(
                [0.045, HEAD - STEP + 0.12, 0.05],
                [e * (HALF + 0.10), (HEAD + STEP) / 2.0 + 0.06, face],
                gold(),
            ));
            parts.push(slab(
                [0.030, HEAD - STEP - 0.10, 0.036],
                [e * (HALF - 0.004), (HEAD + STEP) / 2.0, z * (DEEP - 0.05)],
                light(),
            ));
        }
        parts.push(slab(
            [2.0 * HALF + 0.245, 0.045, 0.054],
            [0.0, HEAD + 0.12, face],
            gold(),
        ));
    }
    parts
}

/// The gold on the disc: a map of stars nobody has named yet.
fn map() -> Vec<Generator> {
    const STARS: [[f32; 3]; 19] = [
        [-2.30, 0.95, 0.050],
        [-1.98, 0.30, 0.036],
        [-2.38, -0.22, 0.062],
        [-1.72, -0.70, 0.040],
        [-2.12, -1.32, 0.034],
        [-1.66, 1.42, 0.034],
        [-1.05, 1.78, 0.058],
        [-0.42, 1.52, 0.036],
        [0.10, 2.06, 0.072],
        [0.74, 1.62, 0.040],
        [1.28, 1.92, 0.034],
        [1.70, 1.26, 0.060],
        [2.36, 0.62, 0.036],
        [1.92, 0.06, 0.050],
        [2.40, -0.62, 0.040],
        [1.74, -0.98, 0.064],
        [2.02, -1.55, 0.034],
        [-0.80, 2.26, 0.030],
        [0.62, 2.30, 0.030],
    ];
    const JOINED: [[usize; 2]; 15] = [
        [0, 1],
        [1, 2],
        [2, 3],
        [3, 4],
        [0, 5],
        [5, 6],
        [6, 7],
        [7, 8],
        [8, 9],
        [9, 10],
        [11, 12],
        [12, 13],
        [13, 14],
        [14, 15],
        [15, 16],
    ];
    star_map(MIDDLE, DEEP, &STARS, &JOINED)
}

/// A dark post at the step's front corner with a warm lamp on its head.
fn post(e: f32) -> Vec<Generator> {
    let [x, z] = [e * 2.55, -1.02];
    let high = 1.45;
    vec![
        firm(battered(
            [0.36, high, 0.36],
            [x, STEP - 0.02, z],
            [0.35, 0.35],
            0.03,
            stone(1),
        )),
        slab([0.27, 0.045, 0.27], [x, STEP + high - 0.01, z], gold()),
        slab([0.040, 0.80, 0.05], [x, STEP + 0.62, z - 0.140], light()),
        lit(
            boss(
                [0.13, 0.15, 0.13],
                [10, 14],
                [x, STEP + high + 0.13, z],
                lamp(),
            ),
            Lamp::Beacon { over: 1.8 },
        ),
    ]
}

/// The slope up to the step, on the side `z`.
fn slope(z: f32) -> Generator {
    let turn = if z < 0.0 {
        quat_y(std::f32::consts::PI)
    } else {
        id_quat()
    };
    firm(prim(
        wedge([2.5, STEP, 1.55], stone(2)),
        [0.0, STEP / 2.0 - 0.012, z * (1.40 + 0.755)],
        turn,
    ))
}

fn build_tree() -> Generator {
    let step = firm(worn(
        [4.6, STEP, 2.84],
        0.04,
        [0.0, STEP / 2.0, 0.0],
        stone(1),
    ));
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(firm(drum(
            1.40,
            STEP - 0.008,
            32,
            [e * 2.02, STEP / 2.0 - 0.002, 0.0],
            stone(1),
        )));
        parts.push(drum(1.43, 0.05, 32, [e * 2.02, 0.12, 0.0], light()));
        parts.extend(post(e));
    }
    for z in [-1.0, 1.0] {
        parts.push(slope(z));
    }
    parts.extend(corona(MIDDLE, R, [0.50, 0.62], 26, STEP));
    parts.extend(trim());
    parts.extend(map());
    let mut root = nest(step, bind_walls(parts));
    attach(&mut root, footing(4.5, 2.6, [0.0, 0.0], 3.5));
    for part in disc() {
        attach(&mut root, part);
    }
    // The walk-in field, its edges bedded in the jambs, the head and the
    // step (#1006).
    let [low, high] = [STEP - BED, HEAD + BED];
    attach(
        &mut root,
        prim(
            GeneratorKind::Gateway {
                size: Fp3([2.0 * (HALF + BED), high - low, 0.34]),
            },
            [0.0, (low + high) / 2.0, 0.0],
            id_quat(),
        ),
    );
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_family_gate() {
        super::super::assert_family_gate(&LightRingGateway);
    }
}
