//! The Transit Portal (#972), the great city's gate to other worlds: two
//! stepped piers of limestone with fluted bronze let into their fronts, a
//! beam in steps between them, and over it a sunburst that is seen from the
//! end of the avenue. Globes burn on the piers at every hour, a gilt line
//! runs round it all, and two steel eagles keep the way in.
//!
//! The functional part is the single [`GeneratorKind::Gateway`] zone in the
//! opening: its edges are bedded in piers, beam and floor
//! (`catalogue::items::gateway_fit`).

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    assemble, carried, firm, footing, id_quat, prim, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::ornament::{eagle, globe, sunburst};

/// The floor, the opening's half width and its height over the ground.
const FLOOR: f32 = 0.30;
const HALF: f32 = 1.50;
const HEAD: f32 = 4.50;

pub struct ModernCityGateway;

impl CatalogueEntry for ModernCityGateway {
    fn slug(&self) -> &'static str {
        "modern_city_gateway"
    }
    fn name(&self) -> &'static str {
        "Transit Portal"
    }
    fn description(&self) -> &'static str {
        "Stepped limestone piers and fluted bronze under a gilded sunburst, eagles and globes at the way in."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        let mut parts = vec![
            firm(slab(
                [5.8, FLOOR, 3.0],
                [0.0, FLOOR / 2.0, 0.0],
                Coat::Flags,
            )),
            firm(slab([6.4, 0.18, 3.6], [0.0, 0.09, 0.0], Coat::Stone)),
        ];
        for side in [-1.0, 1.0] {
            parts.extend(pier(side));
        }
        parts.extend(beam());
        // Its own face to the front, and one to whoever comes back.
        parts.extend(sunburst(1.55, 13, [0.0, 5.42, -0.36], Coat::Bronze));
        parts.extend(carried(
            sunburst(1.55, 13, [0.0, 0.0, 0.0], Coat::Bronze),
            [0.0, 5.42, 0.36],
            quat_y(PI),
            1.0,
        ));
        parts.push(prim(
            GeneratorKind::Gateway {
                size: Fp3([3.08, 4.28, 0.80]),
            },
            [0.0, 2.4, 0.0],
            id_quat(),
        ));
        parts.push(footing(6.4, 3.6, [0.0, 0.0], 3.5));
        assemble(parts)
    }
}

/// A pier in three steps: the one at the opening is the highest but one,
/// the middle one carries a globe, the outer one an eagle.
fn pier(side: f32) -> Vec<Generator> {
    let foot = |high: f32| FLOOR - 0.05 + high / 2.0;
    let step =
        |x: f32, size: [f32; 3], coat: Coat| firm(slab(size, [side * x, foot(size[1]), 0.0], coat));
    let mut parts = vec![
        // The jamb the opening's edge is bedded in.
        step(HALF + 0.21, [0.42, 4.60, 1.00], Coat::Stone),
        step(HALF + 0.68, [0.62, 5.30, 1.24], Coat::Limestone),
        step(HALF + 1.12, [0.34, 3.20, 1.08], Coat::Stone),
        // The foot all three stand on.
        firm(slab(
            [1.40, 0.46, 1.44],
            [side * (HALF + 0.72), FLOOR + 0.18, 0.0],
            Coat::Stone,
        )),
        slab(
            [0.72, 0.16, 1.34],
            [side * (HALF + 0.68), FLOOR + 5.27, 0.0],
            Coat::Bronze,
        ),
        slab(
            [0.40, 0.10, 1.16],
            [side * (HALF + 1.13), FLOOR + 3.18, 0.0],
            Coat::Bronze,
        ),
        slab(
            [0.68, 0.05, 1.30],
            [side * (HALF + 0.68), FLOOR + 4.62, 0.0],
            Coat::Gilt,
        ),
    ];
    for z in [-0.62, 0.62] {
        // Fluted bronze let into the front and the back, a gilt line at its
        // foot and its head.
        parts.push(slab(
            [0.36, 3.50, 0.07],
            [side * (HALF + 0.68), FLOOR + 2.55, z],
            Coat::Fluted,
        ));
        for y in [0.78, 4.32] {
            parts.push(slab(
                [0.42, 0.06, 0.12],
                [side * (HALF + 0.68), FLOOR + y, z],
                Coat::Gilt,
            ));
        }
    }
    let lamp = (side < 0.0).then_some(Lamp::Bulb { over: 5.6 });
    parts.extend(globe(0.30, [side * (HALF + 0.68), FLOOR + 5.33, 0.0], lamp));
    parts.extend(eagle(
        [side * (HALF + 1.12), FLOOR + 3.62, -0.12],
        -side * 0.45,
        0.58,
    ));
    parts
}

/// The beam: three steps that reach out over the way in, the lowest bedding
/// the opening's head.
fn beam() -> Vec<Generator> {
    let long = 2.0 * HALF + 0.9;
    vec![
        firm(slab(
            [long, 0.42, 0.96],
            [0.0, HEAD + 0.21, 0.0],
            Coat::Stone,
        )),
        firm(slab(
            [long, 0.34, 1.16],
            [0.0, HEAD + 0.56, 0.0],
            Coat::Limestone,
        )),
        firm(slab(
            [long, 0.26, 0.98],
            [0.0, HEAD + 0.82, 0.0],
            Coat::Bronze,
        )),
        slab([long, 0.05, 1.22], [0.0, HEAD + 0.41, 0.0], Coat::Gilt),
        firm(slab([2.2, 1.0, 0.62], [0.0, HEAD + 1.35, 0.0], Coat::Stone)),
        firm(slab(
            [1.3, 0.62, 0.56],
            [0.0, HEAD + 2.05, 0.0],
            Coat::Stone,
        )),
    ]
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
        assert_eq!(count_zones(&ModernCityGateway.build("")), 1);
    }
}
