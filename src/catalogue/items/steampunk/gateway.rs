//! Aether Gate - the Steampunk kit's walk-in gateway (#972): the mouth of the
//! fair's own Métro. Two iron stems grow out of tiled piers and bow outward,
//! each with an amber lily; a girder joins them, and over it opens the
//! peacock's fan. At the fan's hub goes a clock, and its works are on show:
//! the dial's wheel, a pinion to each side, and the two drums the weights
//! hang from.
//!
//! The one functional element is the [`GeneratorKind::Gateway`] zone, bedded
//! in the piers, the girder and the floor.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    bind, block, firm, footing, id_quat, limb, nest, plus, prim, quat_y, slab, thrown, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::making::light::Lamp;
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::fittings::movement;
use super::flora::{curl, fan, leaves, lily};
use super::fx;
use crate::catalogue::items::steampunk::coats::Wrought;

pub struct SteampunkGateway;

impl CatalogueEntry for SteampunkGateway {
    fn slug(&self) -> &'static str {
        "steampunk_gateway"
    }
    fn name(&self) -> &'static str {
        "Aether Gate"
    }
    fn description(&self) -> &'static str {
        "Iron stems with amber lilies under a peacock's fan of glass, a running clock at its hub."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    // No prosperity_band(): a gateway is placed near spawn in every seeded
    // room of the theme, so it must be available across all prosperity tiers.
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

/// The floor's top, half the opening, and the girder over it.
const FLOOR: f32 = 0.22;
const HALF: f32 = 1.45;
const GIRDER: [f32; 2] = [3.62, 4.02];
/// The top of the tiled piers.
const PIER: f32 = 1.72;
/// The clock's height, and the plane of its works before the girder.
const CLOCK: [f32; 2] = [4.16, -0.46];

fn build_tree() -> Generator {
    let floor = firm(slab(
        [6.6, FLOOR, 2.5],
        [0.0, FLOOR / 2.0, 0.0],
        Coat::Stone,
    ));
    let mut parts = vec![
        footing(6.5, 2.4, [0.0; 2], 3.5),
        slab([2.86, 0.05, 2.1], [0.0, FLOOR, 0.0], Coat::Floor),
        firm(block(
            [2.0 * HALF + 1.30, GIRDER[1] - GIRDER[0], 0.46],
            [0.0, (GIRDER[0] + GIRDER[1]) / 2.0, 0.0],
            Coat::Iron,
        )),
    ];
    let mut iron = Wrought::new();
    for y in [GIRDER[0] + 0.04, GIRDER[1] - 0.02] {
        iron.block(Coat::Brass, [2.0 * HALF + 1.34, 0.07, 0.54], [0.0, y, 0.0]);
    }
    for i in 0..13 {
        let x = -1.8 + 0.3 * i as f32;
        iron.coin(
            Coat::Brass,
            [0.035, 0.50],
            [x, (GIRDER[0] + GIRDER[1]) / 2.0, 0.0],
        );
    }
    for side in [-1.0, 1.0] {
        parts.extend(pier(side));
    }
    // The fan stands behind the works, seen from both sides.
    iron.set(
        &fan(2.15, 11, FRAC_PI_2, 0.0),
        [0.0, GIRDER[1] + 0.02, 0.02],
        id_quat(),
    );
    let tendril = curl(Coat::Iron, 0.95, 0.055);
    iron.pair(&tendril, [HALF + 0.72, GIRDER[1], 0.048]);
    let [y, z] = CLOCK;
    let (works, far) = movement([0.0, y, z], 0.032, None);
    parts.extend(works);
    // The plate the works run in, and the weights before the piers.
    iron.block(
        Coat::Walnut,
        [2.0 * far + 0.5, 0.20, 0.09],
        [0.0, y, z + 0.20],
    );
    for side in [-1.0, 1.0] {
        let x = side * (far + 0.16);
        iron.rod(
            Coat::Rope,
            [x, y, z + 0.10],
            [x, 2.75 - 0.35 * side, z + 0.10],
            0.013,
            0.0,
        );
        let foot = [x, 2.10 - 0.35 * side, z + 0.10];
        let up = |h: f32| plus(foot, [0.0, h, 0.0]);
        iron.drum(Coat::Brass, [0.105, 0.56], up(0.32), id_quat(), 0.0);
        iron.drum(Coat::Garnet, [0.112, 0.06], up(0.12), id_quat(), 0.0);
        iron.drum(Coat::Garnet, [0.112, 0.06], up(0.52), id_quat(), 0.0);
        iron.drum(Coat::Brass, [0.07, 0.12], up(0.64), id_quat(), 0.7);
    }
    // The dial's back, for whoever comes the other way.
    iron.coin(Coat::Brass, [0.50, 0.20], [0.0, GIRDER[1] + 0.02, 0.16]);
    iron.coin(Coat::Garnet, [0.36, 0.26], [0.0, GIRDER[1] + 0.02, 0.16]);
    parts.push(iron.here());

    let high = GIRDER[0] - FLOOR + 0.08;
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.08, high, 0.40]),
        },
        [0.0, FLOOR - 0.04 + high / 2.0, 0.0],
        id_quat(),
    ));
    parts.push(fx::steam_vent([2.35, 1.95, 0.55], 0x4E17_0001));
    parts.push(fx::steam_vent([-2.35, 1.95, 0.55], 0x4E17_0002));
    let mut root = nest(floor, bind(parts));
    root.audio = fx::engine_chug();
    root
}

/// One side: a tiled pier, the post on it, and the stem that bows out with
/// its lily.
fn pier(side: f32) -> Vec<Generator> {
    let middle = |half: f32| side * (HALF + half);
    let out = quat_y(if side > 0.0 {
        0.0
    } else {
        std::f32::consts::PI
    });
    let foot = [middle(0.58), PIER, 0.0];
    let at = |x: f32, y: f32, thick: f32| {
        let [x, y, z] = plus(foot, turned(out, [x, y, 0.0]));
        [x, y, z, thick]
    };
    let mut parts = vec![
        firm(block(
            [1.16, PIER - FLOOR, 1.16],
            [middle(0.58), (PIER + FLOOR) / 2.0, 0.0],
            Coat::Cream,
        )),
        firm(block(
            [0.52, GIRDER[1] - PIER, 0.52],
            [middle(0.26), (PIER + GIRDER[1]) / 2.0, 0.0],
            Coat::Iron,
        )),
        limb(
            &[
                at(0.10, -0.05, 0.17),
                at(0.20, 0.60, 0.125),
                at(0.18, 1.50, 0.100),
                at(0.26, 2.50, 0.088),
                at(0.56, 3.20, 0.074),
                at(1.02, 3.42, 0.060),
                at(1.34, 3.16, 0.048),
                at(1.38, 2.88, 0.040),
            ],
            [9, 3],
            Coat::Iron,
        ),
    ];
    // Clear of the opening's edge: nothing of the trim reaches into it.
    for (y, high, coat, more) in [
        (FLOOR + 0.17, 0.34, Coat::Oxblood, 0.07),
        (FLOOR + 0.376, 0.07, Coat::Ivory, 0.10),
        (PIER - 0.30, 0.22, Coat::Diaper(0.11), 0.025),
        (PIER - 0.12, 0.08, Coat::Garnet, 0.07),
        (PIER - 0.03, 0.10, Coat::Ivory, 0.12),
    ] {
        parts.push(slab(
            [1.16 + more, high, 1.16 + 2.0 * more],
            [middle(0.58 + more / 2.0), y, 0.0],
            coat,
        ));
    }
    let mut iron = Wrought::new();
    let shoot = curl(Coat::Iron, 0.75, 0.045);
    iron.set(&shoot, [0.24, 1.95, 0.0], id_quat());
    iron.set(
        &leaves(Coat::Brass, 0.17, 0.62, 6, 0.3),
        [0.12, 0.0, 0.0],
        id_quat(),
    );
    iron.drum(
        Coat::Brass,
        [0.145, 0.09],
        [0.18, 1.48, 0.0],
        id_quat(),
        0.0,
    );
    iron.drum(
        Coat::Brass,
        [0.125, 0.09],
        [0.26, 2.48, 0.0],
        id_quat(),
        0.0,
    );
    parts.push(iron.part(foot, out));
    let mut fern = Wrought::new();
    fern.set(&curl(Coat::Iron, 0.95, 0.040), [0.0; 3], id_quat());
    for front in [-1.0, 1.0] {
        // On the post's faces, front and back.
        parts.push(fern.part(
            [middle(0.10), PIER + 0.12, front * 0.275],
            quat_y(if side > 0.0 {
                0.0
            } else {
                std::f32::consts::PI
            }),
        ));
    }
    let [x, y, z, _] = at(1.38, 2.92, 0.0);
    parts.extend(lily(
        [x, y, z],
        0.72,
        Coat::Amber,
        Some(Lamp::Bulb { over: 3.6 }),
    ));
    parts.push(thrown(
        &[
            (0.17, 0.0),
            (0.12, 0.10),
            (0.10, 0.30),
            (0.13, 0.34),
            (0.0, 0.34),
        ],
        10,
        [side * 2.35, PIER - 0.02, 0.55],
        Coat::Copper,
    ));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is set-dressing, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&SteampunkGateway.build("")), 1);
    }
}
