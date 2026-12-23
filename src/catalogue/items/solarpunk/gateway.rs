//! Living Gateway - the gate of the Solarpunk set (#767): two stems of
//! honey-coloured larch in beds of broken tiles, bent ribs of ash that open
//! from them like the bracts of a lily, wisteria under the beam - and on the
//! beam a butterfly as wide as the gate, its wings of coloured solar glass
//! between veins of ash. The wings stir as if it had just sat down. Its body
//! is the gate's lamp.
//!
//! The only functional element is the single [`GeneratorKind::Gateway`] zone
//! in the opening: walking into it opens the destination picker of the room
//! owner's mutual follows.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, attach, bind, boss, cushion, drum, firm, footing, glow, id_quat, limb, prim, slab,
    strut, thrown, turning, turns, wobbling, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CORAL, Coat, Glass, LAMPLIGHT, TURQUOISE};
use super::fx;
use super::joinery::{curl, cutout, rib};
use super::plants::{Garden, Plant, outward};

pub struct SolarpunkGateway;

impl CatalogueEntry for SolarpunkGateway {
    fn slug(&self) -> &'static str {
        "solarpunk_gateway"
    }
    fn name(&self) -> &'static str {
        "Living Gateway"
    }
    fn description(&self) -> &'static str {
        "Two stems in flower and a beam between them, where a butterfly of solar glass has sat down."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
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

/// The path's top, the beam's underside, and half the opening's width.
const PATH: f32 = 0.30;
const HEAD: f32 = 3.88;
const HALF: f32 = 1.42;
/// The middle of a stem, and where the wings are hinged.
const STEM_X: f32 = 1.60;
const HINGE: [f32; 3] = [0.0, 4.82, -0.10];

fn build_tree() -> Generator {
    let mut parts = vec![firm(slab(
        [5.2, PATH, 2.6],
        [0.0, PATH / 2.0, 0.0],
        Coat::Mosaic(TURQUOISE),
    ))];
    parts.push(footing(5.1, 2.5, [0.0, 0.0], 3.5));
    // The path itself, a little proud of the tiles.
    parts.push(firm(slab(
        [2.30, 0.20, 2.68],
        [0.0, PATH - 0.085, 0.0],
        Coat::Deck,
    )));

    for s in [-1.0_f32, 1.0] {
        stem(&mut parts, s);
    }
    // The beam, its ends drawn out into fiddleheads.
    parts.push(firm(worn(
        [2.0 * STEM_X + 0.55, 0.42, 0.62],
        0.06,
        [0.0, HEAD + 0.21, 0.0],
        Coat::Boards,
    )));
    parts.push(worn(
        [2.0 * STEM_X + 0.75, 0.12, 0.76],
        0.05,
        [0.0, HEAD + 0.46, 0.0],
        Coat::Ash,
    ));
    for s in [-1.0_f32, 1.0] {
        let mut horn = vec![
            [s * 1.70, HEAD + 0.20, 0.0, 0.15],
            [s * 2.05, HEAD + 0.24, 0.0, 0.13],
        ];
        let turn = if s > 0.0 {
            [-FRAC_PI_2, 4.6]
        } else {
            [-FRAC_PI_2, -4.6]
        };
        horn.extend(curl(
            [s * 2.30, HEAD + 0.62, 0.0],
            turn,
            [0.36, 0.13],
            [0.105, 0.050],
            10,
        ));
        parts.push(limb(&horn, [8, 3], Coat::Honey));
    }
    // A band of tiles along the beam, coral on turquoise.
    let mut studs = Vec::new();
    for i in 0..9 {
        let x = -1.44 + 0.36 * i as f32;
        let coat = [Coat::Turquoise, Coat::Coral][i % 2];
        for z in [-1.0_f32, 1.0] {
            studs.push(strut(
                [x, HEAD + 0.21, z * 0.27],
                [x, HEAD + 0.21, z * 0.335],
                0.105,
                10,
                coat.into(),
            ));
        }
    }
    parts.extend(bind(studs));

    butterfly(&mut parts);
    parts.push(planting());

    // The walk-in zone: its edges are bedded in the stems, the beam and the
    // path (#1006), measured by `catalogue::items::gateway_fit`.
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.14, HEAD - PATH + 0.14, 0.26]),
        },
        [0.0, (HEAD + PATH) / 2.0, 0.0],
        id_quat(),
    ));
    let mut root = assemble(parts);
    root.audio = fx::birdsong();
    attach(&mut root, fx::pollen_drift([0.0, 2.0, 0.0], 0x5011_6A7E));
    root
}

/// A stem on side `s` in its bed, and the bracts that open from it.
fn stem(parts: &mut Vec<Generator>, s: f32) {
    let x = s * STEM_X;
    parts.push(firm(slab(
        [0.36, HEAD - PATH + 0.10, 0.44],
        [x, (HEAD + PATH) / 2.0, 0.0],
        Coat::Boards,
    )));
    // The bed lies outside of it.
    parts.push(firm(cushion(
        [0.42, 0.36, 0.92],
        [0.3, 0.8],
        [6, 20],
        [s * 2.10, PATH + 0.18, 0.0],
        Coat::Mosaic(CORAL),
    )));
    parts.push(cushion(
        [0.33, 0.10, 0.80],
        [0.3, 0.8],
        [4, 18],
        [s * 2.10, PATH + 0.49, 0.0],
        Coat::Soil,
    ));
    for (z, out, thick) in [
        (-0.34_f32, 1.0, 0.085),
        (0.34, 1.0, 0.085),
        (0.0, 1.35, 0.070),
    ] {
        parts.push(rib(
            [
                [s * 1.74, PATH + 0.30, 0.5 * z],
                [s * (1.80 + 0.25 * out), 1.6, 0.9 * z],
                [s * 1.72, 2.9, 0.8 * z],
                [s * (1.72 + 0.42 * out), HEAD + 0.18, 1.7 * z],
            ],
            [thick, 0.045],
            Coat::Ash,
        ));
    }
    for (y, coat) in [(1.05, Coat::Turquoise), (2.35, Coat::Coral)] {
        parts.push(worn([0.42, 0.10, 0.52], 0.03, [x, y, 0.0], coat));
    }
}

/// The butterfly on the beam: its lit body, its feelers, and two wings that
/// stir, each about its own hinge.
fn butterfly(parts: &mut Vec<Generator>) {
    let [_, y, z] = HINGE;
    // The body sits on a twig of copper on the beam.
    parts.push(lit(
        thrown(
            &[
                (0.0, -0.40),
                (0.07, -0.36),
                (0.125, -0.10),
                (0.12, 0.10),
                (0.075, 0.20),
                (0.0, 0.22),
            ],
            14,
            HINGE,
            glow(LAMPLIGHT, 1.6),
        ),
        Lamp::Bulb { over: 4.2 },
    ));
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.11, 0.02),
            (0.155, 0.16),
            (0.135, 0.32),
            (0.10, 0.36),
            (0.135, 0.44),
            (0.09, 0.56),
            (0.0, 0.58),
        ],
        14,
        [0.0, y + 0.16, z],
        Coat::Honey,
    ));
    parts.push(drum(0.05, 0.36, 8, [0.0, HEAD + 0.62, z], Coat::Copper));
    for s in [-1.0_f32, 1.0] {
        let mut feeler = vec![
            [s * 0.05, y + 0.66, z - 0.02, 0.022],
            [s * 0.16, y + 1.05, z - 0.06, 0.019],
            [s * 0.38, y + 1.40, z - 0.10, 0.016],
        ];
        let turn = if s > 0.0 {
            [2.2, -3.9]
        } else {
            [PI - 2.2, 3.9]
        };
        feeler.extend(curl(
            [s * 0.60, y + 1.42, z - 0.10],
            turn,
            [0.13, 0.05],
            [0.016, 0.020],
            7,
        ));
        parts.push(limb(&feeler, [5, 3], Coat::Bog));
        let axle = boss(
            [0.045, 0.20, 0.045],
            [6, 8],
            [s * 0.13, y + 0.16, z],
            Coat::Copper,
        );
        parts.push(turning(
            axle,
            [0.0, 1.0, 0.0],
            wobbling(9.0, 6.0 + s),
            wing(s),
        ));
    }
}

/// A wing's panes between its veins: from which angle to which, where they
/// start, where they end along the first vein, in their middle and along the
/// second, and their glass.
const PANES: [([f32; 2], f32, [f32; 3], Glass); 10] = [
    ([0.02, 0.30], 0.34, [0.98, 1.04, 1.06], Glass::Amber),
    ([0.30, 0.58], 0.34, [1.06, 1.10, 1.12], Glass::Rose),
    ([0.58, 0.88], 0.34, [1.12, 1.14, 1.08], Glass::Amber),
    ([0.02, 0.30], 1.10, [1.92, 2.22, 2.24], Glass::Sky),
    ([0.30, 0.58], 1.18, [2.24, 2.48, 2.46], Glass::Sky),
    ([0.58, 0.88], 1.20, [2.46, 2.44, 1.98], Glass::Leaf),
    ([-0.30, -0.02], 0.30, [0.86, 0.90, 0.84], Glass::Rose),
    ([-0.56, -0.30], 0.30, [0.74, 0.84, 0.86], Glass::Amber),
    ([-0.30, -0.02], 0.98, [1.62, 1.84, 1.58], Glass::Leaf),
    ([-0.56, -0.30], 0.94, [1.10, 1.44, 1.62], Glass::Amber),
];

fn wing(s: f32) -> Vec<Generator> {
    let [_, y, z] = HINGE;
    let hinge = [s * 0.13, y + 0.16, z];
    let on = |a: f32, out: f32, off: f32| {
        [
            hinge[0] + s * out * a.cos(),
            hinge[1] + out * a.sin(),
            hinge[2] + off,
        ]
    };
    let mut small = Vec::new();
    for ([a, b], from, to, glass) in PANES {
        // Four centimetres stay free between two panes, for the vein.
        let inset = |out: f32| 0.028 / out;
        let mid = (a + b) / 2.0;
        let corners: Vec<[f32; 2]> = [
            (a + inset(from), from),
            (a + inset(to[0]), to[0]),
            (0.72 * a + 0.28 * b, 0.35 * to[0] + 0.65 * to[1] + 0.02),
            (mid, to[1]),
            (0.28 * a + 0.72 * b, 0.35 * to[2] + 0.65 * to[1] + 0.02),
            (b - inset(to[2]), to[2]),
            (b - inset(from), from),
            (mid, from - 0.03),
        ]
        .into_iter()
        .map(|(turn, out)| {
            let [x, y, _] = on(turn, out, 0.0);
            [x, y]
        })
        .collect();
        small.push(cutout(
            &corners,
            [0.0, 0.0, z],
            id_quat(),
            Coat::Cells(glass),
        ));
    }
    let mut veins = Vec::new();
    for (a, out) in [
        (-0.56_f32, 1.10),
        (-0.30, 1.62),
        (-0.02, 1.60),
        (0.02, 1.92),
        (0.30, 2.24),
        (0.58, 2.46),
        (0.88, 1.98),
    ] {
        veins.push(strut(
            on(a, 0.02, 0.0),
            on(a, out, 0.0),
            0.040,
            6,
            Coat::Ash.into(),
        ));
    }
    small.extend(veins);
    let mut parts = bind(small);
    // The rims, scalloped as the panes are.
    let rim = |run: &[(f32, f32)], thick: [f32; 2]| {
        let last = (run.len() - 1) as f32;
        let run: Vec<[f32; 4]> = run
            .iter()
            .enumerate()
            .map(|(i, &(a, out))| {
                let [x, y, z] = on(a, out, 0.0);
                let t = i as f32 / last;
                [x, y, z, thick[0] + (thick[1] - thick[0]) * t]
            })
            .collect();
        limb(&run, [7, 3], Coat::Ash)
    };
    parts.push(rim(
        &[
            (0.88, 0.05),
            (0.89, 0.70),
            (0.90, 1.35),
            (0.88, 2.00),
            (0.73, 2.47),
            (0.58, 2.49),
            (0.44, 2.51),
            (0.30, 2.27),
            (0.16, 2.25),
            (0.02, 1.95),
            (0.01, 1.70),
        ],
        [0.075, 0.032],
    ));
    parts.push(rim(
        &[
            (-0.02, 1.0),
            (-0.02, 1.60),
            (-0.16, 1.87),
            (-0.30, 1.65),
            (-0.43, 1.47),
            (-0.56, 1.13),
            (-0.60, 0.65),
            (-0.56, 0.10),
        ],
        [0.034, 0.055],
    ));
    // Eyes on the forewings.
    let eye = on(0.44, 1.92, 0.0);
    parts.extend(bind(vec![
        strut(
            [eye[0], eye[1], z - 0.022],
            [eye[0], eye[1], z + 0.022],
            0.20,
            14,
            Coat::Saffron.into(),
        ),
        strut(
            [eye[0], eye[1], z - 0.032],
            [eye[0], eye[1], z + 0.032],
            0.11,
            12,
            Coat::Bog.into(),
        ),
    ]));
    parts
}

fn planting() -> Generator {
    let mut bed = Garden::new(97);
    for s in [-1.0_f32, 1.0] {
        let y = PATH + 0.56;
        let side = if s > 0.0 { 0.0 } else { PI };
        bed = bed
            .with(Plant::Hollyhock(1.8), [s * 2.10, y, 0.45], 90.0 * s)
            .with(Plant::Hollyhock(1.5), [s * 2.22, y, -0.42], 90.0 * s)
            .with(Plant::Fern(0.75), [s * 2.12, y, -0.62], 0.0)
            .with(Plant::Lavender(1.2), [s * 2.02, y, -0.12], 40.0)
            .with(Plant::Lavender(1.1), [s * 2.20, y, 0.15], 130.0)
            .with(Plant::Fern(0.70), [s * 2.10, y, 0.68], 180.0);
        for (k, (dx, z)) in [(0.30_f32, -0.55), (0.34, 0.05), (0.28, 0.60)]
            .into_iter()
            .enumerate()
        {
            let at = [s * (2.10 + dx), y - 0.03, z];
            bed = bed.with(Plant::Nasturtium(6.0 + k as f32), at, 90.0 * s);
        }
        bed = bed.with(Plant::Nasturtium(6.0), [s * 2.10, y - 0.03, -0.82], 0.0);
        // Roses go up the stem on its outer side and its faces.
        for k in 0..13 {
            let t = k as f32 / 12.0;
            let a = side + 1.15 * (k as f32 * 2.1).sin();
            let turn = outward(a);
            let at = [
                s * (STEM_X + 0.16) + 0.06 * a.cos(),
                1.05 + 2.65 * t,
                0.24 * a.sin(),
            ];
            bed = bed.leaning(Plant::Rose(1.35 - 0.35 * t), at, turn, 62.0);
        }
        // Wisteria hangs outside the stems, from the bracts and the beam.
        for (x, z) in [(1.98_f32, -0.30_f32), (1.98, 0.30), (2.20, 0.0)] {
            bed = bed.with(Plant::Wisteria, [s * x, HEAD + 0.02, z], 90.0 * s);
        }
    }
    // Turf in flower lies along the beam behind the butterfly.
    for (i, _) in turns(11) {
        let x = -1.75 + 0.35 * i as f32;
        bed = bed.with(
            Plant::Tuft(1.0 + 0.25 * (i % 3) as f32),
            [x, HEAD + 0.50, 0.18],
            63.0 * i as f32,
        );
    }
    bed.with(Plant::Bee(1.6), [1.9, 2.9, -0.85], 30.0)
        .with(Plant::Bee(1.6), [-2.0, 2.4, -0.75], -50.0)
        .with(Plant::Butterfly(1.1), [-1.75, 1.75, -0.95], 20.0)
        .grown()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The functional zone must survive assembly - a gateway without its
    /// `GeneratorKind::Gateway` child is set-dressing, not a gate.
    #[test]
    fn build_carries_exactly_one_gateway_zone() {
        let g = SolarpunkGateway.build("");
        fn count_zones(node: &Generator) -> usize {
            let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
            own + node.children.iter().map(count_zones).sum::<usize>()
        }
        assert_eq!(count_zones(&g), 1);
    }
}
