//! Hive Maw Gateway - the Alien-Organic bespoke social gateway (#750). A
//! flower with teeth: one ring of lips stands round the way through, lights
//! running along it, a hood of shell petals spread behind and two ivory
//! tusks crossing overhead. A living maw that swallows travellers through
//! to distant rooms.
//!
//! The one functional element is the [`GeneratorKind::Gateway`] zone child -
//! walking into it opens the destination picker. Everything else frames that
//! zone: its veil ends inside the lips on every side ([`VEIL`]).

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{attach, cone, footing, id_quat, nest, prim, quat_x, solid};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::fx;
use super::growth::{
    bead, blade, creep, firm, flesh, ivory, lamp, lump, pad, petal, planted, round, shell, turns,
    vine,
};

/// The veil: its size, and the height of its middle. Fitted to the opening
/// (#1006): it spans the mouth and ends inside the lips and the threshold.
const VEIL: [f32; 3] = [2.60, 2.60, 0.88];
const VEIL_Y: f32 = 1.56;

/// One side of the lips, foot to crown: how far out, and how high.
const LIP: [[f32; 2]; 6] = [
    [1.60, -0.25],
    [1.64, 0.6],
    [1.66, 1.5],
    [1.62, 2.35],
    [1.40, 2.98],
    [0.75, 3.26],
];
const CROWN: [f32; 2] = [0.0, 3.32];

/// The lips' whole way round, from one foot over the crown to the other.
fn lips() -> Vec<[f32; 2]> {
    let left = LIP.iter().map(|&[x, y]| [-x, y]);
    let right = LIP.iter().rev().copied();
    left.chain([CROWN]).chain(right).collect()
}

pub struct AlienOrganicGateway;

impl CatalogueEntry for AlienOrganicGateway {
    fn slug(&self) -> &'static str {
        "alien_organic_gateway"
    }
    fn name(&self) -> &'static str {
        "Hive Maw Gateway"
    }
    fn description(&self) -> &'static str {
        "Toothed flower of flesh and shell whose lit throat swallows travellers through to distant rooms."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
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

/// The ring of lips, with a brighter one inside it to front and back, the
/// threshold, and the lights that run round.
fn mouth() -> Vec<Generator> {
    let way = lips();
    let thick = |x: f32| if x.abs() > 1.5 { 0.40 } else { 0.47 };
    let ring: Vec<[f32; 4]> = way.iter().map(|&[x, y]| [x, y, 0.0, thick(x)]).collect();
    // Not solid: the hull of a ring would close the way through it.
    let mut parts = vec![vine(&ring, [14, 5], flesh())];
    // The inner lips and the lights lie a little inside the ring.
    let inside = |[x, y]: [f32; 2], draw: f32| [x * draw, if y > 2.0 { y - 0.05 } else { y }];
    for z in [-0.33, 0.33] {
        let lip: Vec<[f32; 4]> = way
            .iter()
            .map(|&at| {
                let [x, y] = inside(at, 0.93);
                [x, y, z, 0.17]
            })
            .collect();
        parts.push(vine(&lip, [9, 4], petal()));
    }
    parts.push(prim(
        solid(pad([1.7, 0.20, 0.62], [0.6, 0.6], [8, 26], petal())),
        [0.0, 0.12, 0.0],
        id_quat(),
    ));
    for z in [-0.49, 0.49] {
        for (i, &at) in way.iter().enumerate().take(way.len() - 1).skip(1) {
            let [x, y] = inside(at, 0.955);
            let size = if i % 2 == 1 { 0.075 } else { 0.055 };
            parts.push(bead([x, y, z], size, lamp()));
        }
    }
    for i in 0..7 {
        let x = -1.0 + i as f32 / 3.0;
        let (long, down) = if i % 2 == 1 {
            (0.40, 0.05)
        } else {
            (0.28, 0.0)
        };
        parts.push(prim(
            cone(0.075, long, 7, ivory()),
            [x, 2.80 - down, -0.30],
            quat_x(PI + 0.18),
        ));
    }
    parts
}

/// The hood: eleven petals of shell fanned round the lips, each lined with
/// flesh, their faces to the front.
fn hood() -> Vec<Generator> {
    // A petal's own up is the way it opens: laid to the front.
    let forward = quat_x(-FRAC_PI_2);
    let mut parts = Vec::new();
    for i in 0..11 {
        let turn = PI * (1.12 * (1.0 - i as f32 / 10.0) - 0.06);
        let (s, c) = turn.sin_cos();
        let foot = [1.62 * c, 1.75 + 1.35 * s, 0.0];
        let g = 1.0 + 0.35 * s + 0.07 * (i % 2) as f32;
        for (skin, back, size, wide) in [(shell(), 0.10, 1.0, 5.4), (petal(), -0.06, 0.82, 5.6)] {
            let out = g * size;
            let run = [
                [0.15, -back, 0.05],
                [0.50 * out, 0.02 - back, 0.095 * size],
                [0.95 * out, 0.18 - back, 0.090 * size],
                [1.30 * out, 0.40 - back, 0.050 * size],
                [1.52 * out, 0.62 - back, 0.0],
            ];
            parts.push(planted(
                blade(turn, &run, wide, [10, 4], skin),
                foot,
                forward,
            ));
        }
    }
    parts
}

/// The two tusks, each in its knuckle.
fn tusks() -> Vec<Generator> {
    let mut parts = Vec::new();
    for side in [-1.0, 1.0] {
        let tusk = [
            [2.55, -0.25, -0.35, 0.30],
            [3.02, 0.8, -0.50, 0.27],
            [3.18, 2.0, -0.66, 0.235],
            [2.85, 3.2, -0.82, 0.19],
            [2.15, 4.15, -0.95, 0.135],
            [1.48, 4.70, -1.02, 0.075],
            // No further in: the fit report reads a tusk's whole box as a
            // jamb, and the veil may not run past it.
            [1.02, 4.86, -1.02, 0.0],
        ]
        .map(|[x, y, z, thick]| [side * x, y, z, thick]);
        parts.push(firm(vine(&tusk, [10, 5], ivory())));
        let knuckle = [side * 2.55, 0.08, -0.35];
        parts.push(lump(knuckle, [0.50, 0.42, 0.50], [8, 14], flesh()));
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    for (i, turn) in turns(11) {
        let a = turn + 0.15;
        let root = [
            (a, [1.9, 0.85], 0.16, 0.17),
            (a + 0.1, [2.5, 1.35], 0.16, 0.12),
            (a, [2.95, 1.75], 0.05, 0.07),
            (a + 0.12, [3.3, 2.1], -0.04, 0.02),
        ]
        .map(|(a, [wide, deep], y, thick)| {
            let [x, y, z] = round(a, 1.0, y);
            [wide * x, y, deep * z, thick]
        });
        let skin = if i % 3 == 0 { flesh() } else { creep() };
        parts.push(vine(&root, [7, 4], skin));
    }
    parts.extend(mouth());
    parts.extend(hood());
    parts.extend(tusks());
    parts.push(prim(
        GeneratorKind::Gateway { size: Fp3(VEIL) },
        [0.0, VEIL_Y, 0.0],
        id_quat(),
    ));
    let sill = prim(
        solid(pad([2.75, 0.32, 1.30], [0.8, 0.7], [10, 30], creep())),
        [0.0, 0.02, 0.0],
        id_quat(),
    );
    let mut maw = nest(sill, parts);
    // The maw breathes spores through its threshold.
    attach(&mut maw, fx::spore_drift([0.0, 1.6, 0.0], 0x0A11_6A6E));
    // Buried footing under the sill, so a maw on a slope shows plinth, not
    // daylight, under its downhill edge.
    attach(&mut maw, footing(4.6, 1.9, [0.0, 0.0], 3.5));
    maw.audio = fx::bio_pulse();
    maw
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
        assert_eq!(count_zones(&build_tree()), 1);
    }
}
