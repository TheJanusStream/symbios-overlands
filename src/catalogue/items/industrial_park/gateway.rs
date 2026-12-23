//! Works Gate - the Industrial-Park bespoke social gateway (#759): the gate
//! through which a shift walks in. Two round pylons of buff brick, banded in
//! white and blue, a drum of glass bricks on the head of each; between them a
//! white canopy with a round nose and blue lines, and over it, in a steel
//! ring, the gear of the works. The barrier stands open.
//!
//! The functional element is the single [`GeneratorKind::Gateway`] zone hung
//! in the opening - walking into it opens the destination picker of the room
//! owner's mutual follows.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, cut_round, firm, footing, id_quat, nest, prim, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{Picture, collar, hazard, plate, rod};

pub struct IndustrialParkGateway;

impl CatalogueEntry for IndustrialParkGateway {
    fn slug(&self) -> &'static str {
        "industrial_park_gateway"
    }
    fn name(&self) -> &'static str {
        "Works Gate"
    }
    fn description(&self) -> &'static str {
        "Two round brick pylons with glass lanterns, a white canopy between them and a gear in a ring over it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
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

/// The apron's top.
const TOP: f32 = 0.3;
/// The opening the gate's veil hangs in: half its width, its lintel, and the
/// plane it hangs in. Its edges lie 4 cm in what stands round them.
const HALF: f32 = 1.61;
const LINTEL: f32 = 4.70;
const VEIL: f32 = -0.275;
/// The pylons: how far out, their radius and height over the apron.
const PYLON: [f32; 3] = [2.30, 0.62, 5.35];

fn pylon(side: f32) -> Vec<Generator> {
    let [out, r, high] = PYLON;
    let at = |y: f32| [side * out, TOP + y, VEIL];
    let ring = |y: f32, proud: f32, thick: f32, coat: Coat| {
        collar(at(y), [0.0, 1.0, 0.0], [r + proud, thick], coat)
    };
    let mut parts = vec![
        firm(cut_round(
            &[(0.0, 0.0), (r, 0.0), (r, high), (0.0, high)],
            24,
            at(0.0),
            Coat::Buff,
        )),
        // The stripe at the height of the eye, and the bands at its head.
        ring(0.70, 0.04, 1.40, Coat::Blue),
        ring(1.46, 0.05, 0.12, Coat::White),
        ring(high - 1.10, 0.03, 0.22, Coat::Blue),
        ring(high - 0.70, 0.03, 0.22, Coat::Blue),
        ring(high + 0.04, 0.10, 0.20, Coat::White),
        // The lantern.
        cut_round(
            &[(0.42, 0.0), (0.42, 0.78), (0.0, 0.78)],
            20,
            at(high + 0.13),
            Coat::GlassBrick,
        ),
        cut_round(
            &[
                (0.52, -0.02),
                (0.54, 0.05),
                (0.50, 0.12),
                (0.10, 0.22),
                (0.0, 0.42),
            ],
            20,
            at(high + 0.91),
            Coat::Steel,
        ),
        // A painted steel jamb between the brick and the way through.
        firm(slab(
            [0.20, LINTEL - TOP + 0.1, 0.56],
            [side * (HALF + 0.10), (TOP + LINTEL) / 2.0 + 0.04, VEIL],
            Coat::Red,
        )),
    ];
    for i in 0..4 {
        let a = PI / 4.0 + PI / 2.0 * i as f32;
        let foot = [
            side * out + 0.43 * a.cos(),
            TOP + high + 0.12,
            VEIL + 0.43 * a.sin(),
        ];
        let head = [foot[0], foot[1] + 0.80, foot[2]];
        parts.push(rod(foot, head, 0.03, Coat::Steel));
    }
    // The picture a gatekeeper would otherwise have to say.
    let wears = if side < 0.0 {
        Picture::Hand
    } else {
        Picture::Flame
    };
    for (toward, yaw) in [(-1.0, 0.0), (1.0, PI)] {
        let face = |far: f32| [side * out, TOP + 2.55, VEIL + toward * far];
        parts.push(collar(
            face(r - 0.06),
            [0.0, 0.0, 1.0],
            [0.40, 0.22],
            Coat::Steel,
        ));
        parts.extend(plate(wears, 0.36, face(r + 0.04), quat_y(yaw)));
    }
    parts
}

fn build_tree() -> Generator {
    let apron = firm(slab([6.0, TOP, 2.4], [0.0, TOP / 2.0, 0.0], Coat::Setts));
    let mut parts = vec![footing(5.9, 2.3, [0.0, 0.0], 3.5)];
    for side in [-1.0, 1.0] {
        parts.extend(pylon(side));
    }

    // The canopy: a white slab with a round nose before and behind, painted
    // lines along it.
    let span = 2.0 * PYLON[0];
    let y = LINTEL + 0.23;
    parts.push(firm(slab([span, 0.46, 1.50], [0.0, y, VEIL], Coat::White)));
    for side in [-1.0, 1.0] {
        let z = VEIL + side * 0.75;
        parts.push(rod(
            [-span / 2.0 - 0.012, y, z],
            [span / 2.0 + 0.012, y, z],
            0.23,
            Coat::White,
        ));
        for (up, high) in [(-0.09, 0.05), (0.03, 0.05)] {
            parts.push(slab(
                [span - 1.2, high, 0.06],
                [0.0, y + up, z + side * 0.21],
                Coat::Blue,
            ));
        }
    }
    // The light under it, along the way in.
    parts.push(lit(
        slab(
            [2.6, 0.07, 0.16],
            [0.0, LINTEL - 0.02, VEIL - 0.55],
            Coat::Lamp,
        ),
        Lamp::Street {
            over: LINTEL - TOP - 0.05,
        },
    ));
    parts.push(slab(
        [2.6, 0.07, 0.16],
        [0.0, LINTEL - 0.02, VEIL + 0.55],
        Coat::Lamp,
    ));

    // The gear in its ring, to both sides, on two short posts.
    let crown = [0.0, y + 1.33, VEIL];
    parts.push(collar(crown, [0.0, 0.0, 1.0], [1.10, 0.30], Coat::Red));
    for (yaw, out) in [(0.0, -0.13), (PI, 0.13)] {
        parts.extend(plate(
            Picture::Gear,
            0.95,
            [0.0, crown[1], VEIL + out],
            quat_y(yaw),
        ));
    }
    for x in [-0.75, 0.75] {
        parts.push(rod(
            [x, y + 0.2, VEIL],
            [x * 0.8, y + 0.75, VEIL],
            0.06,
            Coat::Steel,
        ));
        parts.push(rod(
            [x * 2.2, y + 0.2, VEIL],
            [x * 1.15, y + 1.6, VEIL],
            0.035,
            Coat::Steel,
        ));
    }

    // The barrier, up; and the striped board along the apron's edge.
    let foot = [-2.62, TOP, -0.98];
    parts.push(firm(slab(
        [0.26, 1.15, 0.26],
        [foot[0], TOP + 0.57, foot[2]],
        Coat::Yellow,
    )));
    let pole = |t: f32| [foot[0] + 0.18 * t, TOP + 0.75 + 3.5 * t, foot[2] - 0.19];
    for i in 0..7 {
        let coat = if i % 2 == 0 { Coat::Red } else { Coat::White };
        parts.push(rod(
            pole(i as f32 / 7.0),
            pole((i + 1) as f32 / 7.0),
            0.05,
            coat,
        ));
    }
    parts.push(slab(
        [0.30, 0.34, 0.20],
        [foot[0] - 0.01, TOP + 0.66, foot[2] - 0.19],
        Coat::Steel,
    ));
    parts.push(collar(
        [foot[0], TOP + 0.98, foot[2] - 0.16],
        [0.0, 0.0, 1.0],
        [0.09, 0.14],
        Coat::Bright,
    ));
    for side in [-1.0, 1.0] {
        parts.push(hazard([2.2, 0.17], [side * 1.85, TOP - 0.12, -1.212], 0.0));
    }

    // What a visitor sees through the veil from either side, so that it reads
    // as light and not as a wall: a crossing painted under it, and lit studs
    // at the four corners of the way in.
    for i in 0..5 {
        let x = -1.24 + 0.62 * i as f32;
        parts.push(slab([0.32, 0.02, 2.24], [x, TOP + 0.007, 0.0], Coat::White));
    }
    for x in [-1.49, 1.49] {
        for z in [-1.02, 0.92] {
            let stud = [(0.0, 0.0), (0.105, 0.0), (0.105, 0.62), (0.0, 0.62)];
            parts.push(firm(cut_round(&stud, 14, [x, TOP, z], Coat::Yellow)));
            parts.push(collar(
                [x, TOP + 0.34, z],
                [0.0, 1.0, 0.0],
                [0.125, 0.13],
                Coat::Steel,
            ));
            let cap = [(0.0, 0.60), (0.085, 0.60), (0.085, 0.76), (0.0, 0.80)];
            parts.push(cut_round(&cap, 14, [x, TOP, z], Coat::NightLamp));
        }
    }

    let mut parts = bind(parts);
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.08, LINTEL - TOP + 0.08, 0.25]),
        },
        [0.0, (LINTEL + TOP) / 2.0, VEIL],
        id_quat(),
    ));
    nest(apron, parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is set-dressing, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        let g = IndustrialParkGateway.build("");
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&g), 1);
    }
}
