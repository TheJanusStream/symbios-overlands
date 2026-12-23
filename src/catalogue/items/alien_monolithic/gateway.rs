//! Monolith Gateway - the Alien-Monolithic bespoke social gateway (#749).
//! Three steps of black glass lie on the ground and the same three hang
//! upside down overhead, a mirror image to the centimetre, and between the
//! two stands the door. Light lies in every joint. At each corner a claw
//! rises from the steps and its image comes down to meet it, and in the hand
//! of air between the two tips hangs a small star. Writing runs down both
//! faces of the jambs.
//!
//! The one functional element is the [`GeneratorKind::Gateway`] zone child
//! centred in the opening - walking into it opens the destination picker.
//! Its edges are buried in jambs, step and image (#1006). Every light on the
//! gate is trim escalation's ruin pass can snuff.

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    attach, bind, cuboid_tapered, footing, glow, id_quat, limb, nest, prim,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::cuts::{Ink, cut_block, inks, mirror, satin, seam, star};
use super::relic::polished;
use super::{GLYPH_CYAN, fx};

pub struct AlienMonolithicGateway;

impl CatalogueEntry for AlienMonolithicGateway {
    fn slug(&self) -> &'static str {
        "alien_monolithic_gateway"
    }
    fn name(&self) -> &'static str {
        "Monolith Gateway"
    }
    fn description(&self) -> &'static str {
        "Three steps of black glass and their exact mirror image overhead, the door standing between the two."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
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

/// The steps from the ground up: half their width and half their depth. Each
/// is `STEP` high and hangs `GAP` over the one below.
const STEPS: [[f32; 2]; 3] = [[3.25, 1.72], [2.76, 1.32], [2.30, 0.95]];
const STEP: f32 = 0.28;
const GAP: f32 = 0.04;
/// The height everything is mirrored in.
const MIRROR: f32 = 2.52;
/// The jambs: their inner and outer faces and half their depth.
const JAMB: [f32; 2] = [1.35, 2.05];
const DEEP: f32 = 0.62;

/// The top of the steps, where the door stands.
const FLOOR: f32 = 3.0 * STEP + 2.0 * GAP;

fn build_tree() -> Generator {
    let image = |y: f32| 2.0 * MIRROR - y;
    let mut steps = Vec::new();
    let mut parts = Vec::new();
    for (k, [wide, deep]) in STEPS.into_iter().enumerate() {
        let foot = k as f32 * (STEP + GAP);
        for hangs in [false, true] {
            let ends = if hangs {
                [image(foot + STEP), image(foot)]
            } else {
                [foot, foot + STEP]
            };
            steps.push(cut_block(
                [-wide, ends[0], -deep],
                [wide, ends[1], deep],
                0.09,
                satin(),
            ));
            if k > 0 {
                let y = foot - GAP * 0.5;
                let y = if hangs { image(y) } else { y };
                parts.push(prim(
                    cuboid_tapered(
                        [wide * 2.0 - 0.07, GAP + 0.004, deep * 2.0 - 0.07],
                        0.0,
                        seam(),
                    ),
                    [0.0, y, 0.0],
                    id_quat(),
                ));
            }
        }
    }
    let root = steps.remove(0);
    parts.extend(steps);
    let ends = [FLOOR - 0.02, image(FLOOR) + 0.02];
    let mut writing = Ink::default();
    for side in [-1.0, 1.0] {
        let [near, far] = JAMB.map(|x| x * side);
        let low = [near.min(far), ends[0], -DEEP];
        let high = [near.max(far), ends[1], DEEP];
        // Whole blocks: the pane's edges are bedded in them. The light in
        // their joint stands a hair proud on either side.
        parts.push(cut_block(low, high, 0.05, mirror()));
        let middle = (near + far) * 0.5;
        parts.push(prim(
            cuboid_tapered(
                [JAMB[1] - JAMB[0] + 0.012, ends[1] - ends[0] - 0.02, GAP],
                0.0,
                seam(),
            ),
            [middle, MIRROR, 0.0],
            id_quat(),
        ));
        for out in [-1.0, 1.0] {
            writing.lines([middle, 3.80, out * DEEP], [out, 0.0], 15, 2.05, |_| 0.31);
        }
        // The claws and their images.
        for z in [-1.0, 1.0] {
            let claw = [
                [2.95, 0.20, 1.45, 0.15],
                [3.16, 0.80, 1.60, 0.135],
                [3.20, 1.40, 1.62, 0.100],
                [3.08, 1.95, 1.54, 0.058],
                [2.90, 2.34, 1.42, 0.012],
            ];
            let vein = [claw[1], claw[2], claw[3]];
            for hangs in [false, true] {
                let set = |[x, y, deep, thick]: [f32; 4]| {
                    [side * x, if hangs { image(y) } else { y }, z * deep, thick]
                };
                parts.push(limb(&claw.map(set), [8, 5], polished()));
                let lit = vein.map(|[x, y, deep, thick]| {
                    let near = thick * 0.66;
                    set([x - near, y, deep - near, 0.016])
                });
                parts.push(limb(&lit, [6, 5], glow(GLYPH_CYAN, 2.4)));
            }
        }
    }
    parts.push(writing.dry(inks()));
    // The walk-in zone between the jambs, a pane of light that fills the
    // door: floor, jambs and image each cover its edge.
    let [low, high] = [FLOOR - 0.06, image(FLOOR) + 0.06];
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * JAMB[0] + 0.10, high - low, 0.90]),
        },
        [0.0, MIRROR, 0.0],
        id_quat(),
    ));
    let mut root = nest(root, bind(parts));
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let at = [x * 2.86, MIRROR, z * 1.39];
            let star = star(0.075, at);
            attach(
                &mut root,
                if z < 0.0 {
                    lit_at(star, Lamp::Bulb { over: 2.2 }, at)
                } else {
                    star
                },
            );
        }
    }
    attach(&mut root, footing(6.5, 3.4, [0.0, 0.0], 3.5));
    // Signature life: the gate hums with the monolith array's voice, energy
    // motes rising through the charged threshold.
    root.audio = fx::monolith_hum();
    attach(&mut root, fx::energy_motes([0.0, 0.9, 0.0], 0x0A30_9A71));
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is furniture, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        let g = AlienMonolithicGateway.build("");
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&g), 1);
    }
}
