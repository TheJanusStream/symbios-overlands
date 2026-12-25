//! Temple Gateway - the Mesoamerican bespoke social gateway (#761). Two
//! painted pylons, a feathered serpent standing on its head before each and
//! curling its tail over the lintel, a torch on either side of the opening,
//! and over it the sun in a fan of quetzal feathers. The single functional
//! element is the [`GeneratorKind::Gateway`] zone the player walks into to
//! open the destination picker; everything else is set-dressing.

use crate::catalogue::items::fx::fire::{Blaze, Fire};
use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, boss, firm, footing, hoop, id_quat, limb, nest, plus, prim, slab, strut, thrown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Crest, SERPENT, sun};

/// The middle of a pylon on X, and of both on Z.
const PYLON_X: f32 = 2.05;
const PYLON_Z: f32 = 0.10;

pub struct MesoamericanGateway;

impl CatalogueEntry for MesoamericanGateway {
    fn slug(&self) -> &'static str {
        "mesoamerican_gateway"
    }
    fn name(&self) -> &'static str {
        "Temple Gateway"
    }
    fn description(&self) -> &'static str {
        "Walk-through temple gate: two feathered serpents hold up a painted lintel with the sun on it, torches at the opening."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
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

/// The pylon on the side `e`: lime on a red foot, a carved panel between two
/// blue bands.
fn pylon(e: f32) -> Vec<Generator> {
    let x = e * PYLON_X;
    let mut parts = vec![
        firm(worn(
            [1.42, 3.45, 1.30],
            0.06,
            [x, 2.225, PYLON_Z],
            Coat::Lime,
        )),
        firm(worn(
            [1.45, 0.34, 1.44],
            0.05,
            [x + e * 0.025, 0.66, PYLON_Z],
            Coat::Red,
        )),
        slab([1.02, 1.55, 0.10], [x, 2.10, -0.56], Coat::CarvedRed),
    ];
    for y in [1.25, 2.95] {
        parts.push(worn(
            [1.36, 0.16, 1.46],
            0.03,
            [x + e * 0.02, y, PYLON_Z],
            Coat::BluePaint,
        ));
    }
    parts
}

/// The serpent before a pylon, three bands round it.
fn guardian(e: f32) -> Vec<Generator> {
    let x = e * 2.40;
    let body = [
        [0.0, 0.92, -1.20, 0.24],
        [0.0, 1.0, -0.90, 0.29],
        [0.0, 1.45, -0.72, 0.28],
        [0.0, 2.2, -0.70, 0.26],
        [0.0, 3.0, -0.70, 0.24],
        [0.0, 3.75, -0.72, 0.21],
        [0.0, 4.35, -0.80, 0.17],
        [0.18, 4.78, -0.82, 0.13],
        [0.50, 4.95, -0.80, 0.09],
        [0.68, 4.74, -0.78, 0.05],
        [0.55, 4.58, -0.78, 0.02],
    ]
    .map(|[out, y, z, thick]| [x + e * out, y, z, thick]);
    let mut parts = vec![limb(&body, [13, 4], Coat::Green)];
    for (radius, y, coat) in [
        (0.275, 1.75, Coat::OchrePaint),
        (0.257, 2.55, Coat::RedPaint),
        (0.239, 3.35, Coat::OchrePaint),
    ] {
        parts.push(hoop([radius, 0.04], [6, 18], [x, y, -0.71], coat));
    }
    parts.extend(SERPENT.at([x, 0.80, -1.26], id_quat(), 1.0));
    parts
}

/// The torch at the opening's edge: a gold cup on an arm, and its flame.
fn torch(e: f32) -> [Generator; 3] {
    let at = [e * 1.36, 2.30, -0.86];
    let cup = [
        (0.0, -0.26),
        (0.05, -0.24),
        (0.07, -0.05),
        (0.15, 0.03),
        (0.16, 0.10),
        (0.0, 0.08),
    ];
    let arm = plus(at, [0.0, -0.15, 0.0]);
    [
        thrown(&cup, 12, at, Coat::Gold),
        Fire::of(Blaze::Torch, 0.70)
            .lit(Lamp::Flame { over: 2.4 })
            .at(
                plus(at, [0.0, 0.09, 0.0]),
                if e < 0.0 { 0x70FC } else { 0x70FD },
            ),
        strut(
            arm,
            [arm[0] + e * 0.05, arm[1], -0.50],
            0.03,
            6,
            Coat::Gold.into(),
        ),
    ]
}

/// The lintel, a carved frieze between lime and red, and on it the sun
/// before its two crests.
fn lintel() -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [5.7, 0.30, 1.55],
            0.05,
            [0.0, 4.02, PYLON_Z],
            Coat::Lime,
        )),
        firm(slab(
            [5.35, 0.62, 1.32],
            [0.0, 4.44, PYLON_Z],
            Coat::CarvedBlue,
        )),
        firm(worn(
            [5.9, 0.26, 1.62],
            0.05,
            [0.0, 4.86, PYLON_Z],
            Coat::Red,
        )),
        firm(worn(
            [3.3, 0.34, 1.05],
            0.05,
            [0.0, 5.14, PYLON_Z],
            Coat::Lime,
        )),
    ];
    for (i, x) in [-1.95, -1.2, 1.2, 1.95].into_iter().enumerate() {
        parts.push(boss(
            [0.18, 0.18, 0.07],
            [6, 12],
            [x, 4.44, -0.57],
            [Coat::OchrePaint, Coat::LimePaint][i % 2],
        ));
    }
    parts.extend(sun([0.0, 5.05, -0.62], 0.62));
    let tall = Crest {
        at: [0.0, 5.25, 0.02],
        hub: 0.45,
        feathers: 11,
        long: 1.25,
        half: 0.15,
        spread: 1.30,
        bend: 0.05,
    };
    parts.extend(tall.of(&[Coat::Green, Coat::Green, Coat::Teal]));
    let short = Crest {
        at: [0.0, 5.25, -0.08],
        hub: 0.12,
        feathers: 8,
        long: 0.98,
        half: 0.12,
        spread: 1.12,
        bend: 0.03,
    };
    parts.extend(short.of(&[Coat::Scarlet, Coat::OchrePaint]));
    parts
}

fn build_tree() -> Generator {
    let forecourt = firm(worn([6.4, 0.50, 3.6], 0.08, [0.0, 0.25, 0.0], Coat::Stone));
    // The forecourt is half a metre high, more than anybody steps up: a step
    // before it, buried where a world sinks its gate (#2074).
    let mut parts = vec![firm(worn(
        [3.4, 0.65, 0.60],
        0.06,
        [0.0, -0.075, -2.05],
        Coat::Stone,
    ))];
    for e in [-1.0, 1.0] {
        parts.extend(pylon(e));
        parts.extend(guardian(e));
        parts.extend(torch(e));
    }
    parts.extend(lintel());
    // The single functional element, fitted to the opening (#1006): from the
    // forecourt to the lintel's underside, its sides buried in the pylons'
    // feet, the narrowest part of the opening.
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([3.02, 3.43, 1.10]),
        },
        [0.0, 2.175, PYLON_Z],
        id_quat(),
    ));
    let mut gate = nest(forecourt, parts);
    attach(&mut gate, footing(6.3, 3.5, [0.0, 0.0], 3.5));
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
        assert_eq!(count_zones(&MesoamericanGateway.build("")), 1);
    }
}
