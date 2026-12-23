//! Torii gateway - the Feudal-Japan theme's own gate (#972). A vermilion
//! gate on four side posts, black at the jambs, its lintel swept up under a
//! ridge of indigo tiles; an old wisteria climbs one pillar and lets its
//! blossom hang from the beams' ends; two paper lanterns light the way.
//!
//! The veil's edges lie in the jambs, the tie beam and the sill.

use crate::catalogue::items::util::{
    bind, boss, drum, firm, footing, id_quat, limb, nest, prim, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{head, iris, paper_lantern, racemes, rock};
use super::joinery::{Mon, column, straw_rope};
use super::roofs::{bar, course};

pub struct FeudalJapanGateway;

impl CatalogueEntry for FeudalJapanGateway {
    fn slug(&self) -> &'static str {
        "feudal_japan_gateway"
    }
    fn name(&self) -> &'static str {
        "Torii Gateway"
    }
    fn description(&self) -> &'static str {
        "Vermilion torii with a tiled, upswept lintel, wisteria on its beams, paper lanterns beside the way."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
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

/// Half the way between the pillars' middles, and the top of the sill.
const PILLAR: f32 = 1.80;
const SILL: f32 = 0.34;
/// Half the opening between the jambs, and the underside of the tie beam.
const OPEN: f32 = 1.38;
const BEAM: f32 = 3.50;
/// The height of the lintel's line in the middle, and half the length of its
/// red beam.
const TOP: f32 = 4.95;
const LINTEL: f32 = 2.72;

fn build_tree() -> Generator {
    let root = firm(slab(
        [5.1, 0.40, 2.7],
        [0.0, SILL - 0.20, 0.0],
        Coat::Blocks,
    ));
    let mut parts = vec![footing(5.0, 2.6, [0.0, 0.0], 3.5)];
    let mut plain = Vec::new();
    let red = Coat::Vermilion;
    // Where the curved beam's underside lies over a pillar, and how steeply:
    // the pillars reach up to it and carry it.
    let t = PILLAR / LINTEL;
    let seat = TOP + 0.50 * t.powf(2.4) + 0.13 - 0.15;
    let slope = (0.50 * 2.4 * t.powf(1.4) / LINTEL).atan();
    for e in [-1.0, 1.0] {
        let x = e * PILLAR;
        parts.push(firm(boss(
            [0.50, 0.22, 0.50],
            [7, 16],
            [x, SILL, 0.0],
            Coat::White,
        )));
        parts.push(column([x, 0.0], [SILL, seat - 0.04], 0.27, red));
        parts.push(drum(0.30, 0.66, 16, [x, SILL + 0.45, 0.0], Coat::Black));
        parts.push(tipped(
            drum(0.32, 0.13, 16, [x, seat - 0.045, 0.0], Coat::Black),
            quat_z(e * slope),
        ));
        parts.push(drum(0.292, 0.07, 16, [x, SILL + 0.85, 0.0], Coat::Gold));
        // The jamb the veil's edge lies in.
        parts.push(firm(slab(
            [0.28, BEAM - SILL + 0.1, 0.50],
            [e * (OPEN + 0.14), (BEAM + SILL) / 2.0, 0.0],
            Coat::Black,
        )));
        for y in [SILL + 0.35, BEAM - 0.35] {
            plain.push(slab(
                [0.30, 0.10, 0.52],
                [e * (OPEN + 0.14), y, 0.0],
                Coat::Gold,
            ));
        }
        // Two short posts before and behind steady each pillar.
        for f in [-1.0, 1.0] {
            let z = f * 0.98;
            parts.push(column([x, z], [SILL - 0.1, 2.55], 0.13, red));
            parts.push(drum(0.155, 0.40, 12, [x, SILL + 0.18, z], Coat::Black));
            plain.push(slab([0.44, 0.10, 0.44], [x, 2.57, z], Coat::Tile));
            plain.push(slab([0.28, 0.08, 0.28], [x, 2.65, z], Coat::Rib));
        }
        for y in [1.12, 2.16] {
            plain.push(slab([0.13, 0.19, 2.42], [x, y, 0.0], red));
            for f in [-1.0, 1.0] {
                plain.push(slab([0.10, 0.15, 0.03], [x, y, f * 1.215], Coat::White));
            }
        }
        plain.push(slab(
            [0.03, 0.27, 0.20],
            [e * 2.475, BEAM + 0.17, 0.0],
            Coat::Gold,
        ));
    }
    // The tie beam over the opening.
    parts.push(firm(slab([4.92, 0.34, 0.48], [0.0, BEAM + 0.17, 0.0], red)));
    // The lintel: red beam, red board, a small roof of tiles along it.
    let line = |half: f32| -> Vec<[f32; 3]> {
        (0..=12)
            .map(|k| k as f32 / 6.0 - 1.0)
            .map(|t| [half * t, TOP + 0.50 * t.abs().powf(2.4), 0.0])
            .collect()
    };
    plain.extend(course(&line(LINTEL), [0.46, 0.30], 0.13, red));
    plain.extend(course(&line(2.92), [0.62, 0.20], 0.37, red));
    plain.extend(course(&line(3.00), [0.98, 0.09], 0.51, Coat::Tile));
    plain.extend(course(&line(3.00), [0.66, 0.09], 0.60, Coat::Tile));
    plain.extend(course(&line(3.02), [0.36, 0.05], 0.67, Coat::Mortar));
    plain.extend(course(&line(3.04), [0.28, 0.12], 0.74, Coat::Rib));
    for i in 0..19 {
        let t = (i as f32 - 9.0) / 9.4;
        let y = TOP + 0.50 * t.abs().powf(2.4);
        for f in [-1.0, 1.0] {
            plain.push(bar(
                [3.0 * t, y + 0.565, f * 0.52],
                [3.0 * t, y + 0.685, f * 0.16],
                [0.085, 0.06],
                Coat::Rib,
            ));
        }
    }
    for e in [-1.0, 1.0] {
        let y = TOP + 0.50 * (2.92_f32 / 3.0).powf(2.4);
        plain.push(bar(
            [e * 2.86, y + 0.35, 0.0],
            [e * 2.98, y + 0.38, 0.0],
            [0.50, 0.14],
            Coat::Gold,
        ));
    }
    // The tablet: the moon on indigo, framed in gold.
    plain.push(slab([0.30, 1.1, 0.22], [0.0, 4.38, 0.0], red));
    for f in [-1.0_f32, 1.0] {
        plain.push(slab([0.72, 0.84, 0.07], [0.0, 4.42, f * 0.16], Coat::Gold));
        plain.push(slab([0.60, 0.72, 0.08], [0.0, 4.42, f * 0.167], Coat::Tile));
    }
    plain.extend(Mon::Moon.drawn([0.0, 4.42, -0.213], 0.23, Coat::Gold, Coat::Tile));
    parts.extend(bind(plain));
    parts.extend(straw_rope(
        [-1.56, 4.22, -0.27],
        [1.56, 4.22, -0.27],
        [0.24, 0.115],
        4,
    ));
    // The wisteria: up the right pillar, along the beams, and down at both
    // ends, clear of the way.
    parts.push(limb(
        &[
            [2.32, 0.10, 0.62, 0.105],
            [2.02, 0.85, 0.30, 0.082],
            [2.14, 1.65, -0.12, 0.070],
            [1.78, 2.45, -0.34, 0.062],
            [2.10, 3.20, -0.22, 0.056],
            [2.02, 4.05, 0.24, 0.050],
            [2.40, 4.95, 0.34, 0.040],
            [2.05, 5.62, 0.10, 0.026],
        ],
        [8, 3],
        Coat::Bark,
    ));
    for (k, (x, y, z, wide)) in [
        (2.55, 5.42, 0.10, 1.25),
        (1.75, 5.72, 0.12, 0.95),
        (2.42, 3.86, 0.05, 0.85),
        (-2.62, 5.62, 0.05, 0.95),
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [Coat::LeafLight, Coat::Leaf][k % 2];
        parts.push(head([x, y, z], [wide, 0.15], 60 + k, coat));
    }
    let mut spots = Vec::new();
    for i in 0..15 {
        let j = crate::catalogue::items::util::jitter;
        let turn = 2.4 * i as f32;
        let out = 0.50 * ((i as f32 + 0.5) / 15.0).sqrt();
        spots.push([
            2.55 + out * turn.cos(),
            5.36,
            0.05 + out * turn.sin(),
            0.80 + 0.22 * j(i, 5),
        ]);
        if i < 7 {
            spots.push([
                2.45 + 0.7 * out * turn.cos(),
                3.80,
                0.7 * out * turn.sin(),
                0.62 + 0.16 * j(i, 6),
            ]);
        }
        if i < 9 {
            spots.push([
                -2.64 + 0.75 * out * turn.cos(),
                5.55,
                0.75 * out * turn.sin(),
                0.70 + 0.2 * j(i, 7),
            ]);
        }
    }
    parts.extend(racemes(&spots));
    // A lantern on an arm outside each pillar.
    for e in [-1.0, 1.0] {
        let x = e * 2.36;
        parts.extend(paper_lantern(
            [x, 2.74, -0.36],
            [0.20, 0.50],
            0.70,
            Some(2.4),
        ));
        parts.extend(bind(vec![
            bar(
                [e * 1.9, 3.42, -0.18],
                [x + e * 0.04, 3.42, -0.38],
                [0.07, 0.07],
                red,
            ),
            slab([0.05, 0.06, 0.05], [x, 3.42, -0.36], Coat::Gold),
        ]));
    }
    parts.push(rock(
        [-2.42, SILL, 0.86],
        [0.30, 0.20, 0.24],
        0.5,
        Coat::Granite,
    ));
    parts.push(rock(
        [2.42, SILL, 0.96],
        [0.34, 0.12, 0.28],
        1.2,
        Coat::Moss,
    ));
    parts.extend(iris([-2.36, SILL, 0.48], 0.72, 3, 4));
    // The veil.
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * OPEN + 0.08, BEAM - SILL + 0.08, 0.36]),
        },
        [0.0, (BEAM + SILL) / 2.0, 0.0],
        id_quat(),
    ));
    nest(root, parts)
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
        assert_eq!(count_zones(&FeudalJapanGateway.build("")), 1);
    }
}
