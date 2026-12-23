//! Yakuimon Gateway - a family gate for feudal Japan (#1796), stood beside
//! the theme's own torii. The gate of a great house: two heavy posts and two
//! lighter ones behind them under a tiled gable roof that lifts at its ends;
//! studded leaves stand folded back along the way, and paper lanterns hang
//! from the front eaves.
//!
//! `themes()` stays empty, as `civic_gateway`'s does: the gate reaches the
//! feudal Japan pool through `kindred_gates`.

use crate::catalogue::items::feudal_japan::coats::Coat;
use crate::catalogue::items::feudal_japan::garden::paper_lantern;
use crate::catalogue::items::feudal_japan::joinery::Mon;
use crate::catalogue::items::feudal_japan::roofs::{Crest, Ends, Roof, Skin, bar};
use crate::catalogue::items::util::{bind, firm, footing, id_quat, nest, prim, slab};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};

pub struct YakuimonGateway;

impl CatalogueEntry for YakuimonGateway {
    fn slug(&self) -> &'static str {
        "yakuimon_gateway"
    }
    fn name(&self) -> &'static str {
        "Yakuimon Gateway"
    }
    fn description(&self) -> &'static str {
        "Gate of a great house: dark posts under a lifted tile roof, studded leaves open, paper lanterns lit."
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

/// Half the opening between the main posts' inner faces (m).
const HALF_OPENING: f32 = 1.4;
/// Top of the stone sill.
const SILL_TOP: f32 = 0.3;
/// Underside of the front lintel, the head of the opening.
const LINTEL_UNDER: f32 = 3.64;
/// Where the main posts stand, and the rear posts behind them.
const MAIN_Z: f32 = -0.5;
const REAR_Z: f32 = 0.9;
/// Underside of the side beams the roof rests on.
const BEAM_UNDER: f32 = 4.06;

fn build_tree() -> Generator {
    let main = 0.44;
    let post_x = HALF_OPENING + main / 2.0;
    let mid_z = (MAIN_Z + REAR_Z) / 2.0;
    let wood = Coat::CedarPlain;
    let root = firm(slab(
        [5.4, 0.36, 3.0],
        [0.0, SILL_TOP - 0.18, mid_z],
        Coat::Blocks,
    ));
    let mut parts = vec![footing(5.3, 2.9, [0.0, mid_z], 3.5)];
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * post_x;
        for (z, w, top) in [(MAIN_Z, main, 4.12_f32), (REAR_Z, 0.30, 4.10)] {
            parts.push(firm(slab(
                [w, top - SILL_TOP, w],
                [x, (top + SILL_TOP) / 2.0, z],
                wood,
            )));
            plain.push(slab(
                [w + 0.24, 0.16, w + 0.24],
                [x, SILL_TOP + 0.05, z],
                Coat::Stone,
            ));
            plain.push(slab(
                [w + 0.035, 0.30, w + 0.035],
                [x, SILL_TOP + 0.30, z],
                Coat::Gold,
            ));
        }
        // Beams through the posts, pale at their ends.
        for y in [1.02, 3.30] {
            plain.push(slab([0.15, 0.24, 2.06], [x, y, mid_z], wood));
            for f in [-1.0, 1.0] {
                plain.push(slab(
                    [0.11, 0.18, 0.03],
                    [x, y, mid_z + f * 1.035],
                    Coat::White,
                ));
            }
        }
        plain.push(slab(
            [0.32, 0.28, 2.75],
            [x, BEAM_UNDER + 0.14, mid_z],
            wood,
        ));
        for f in [-1.0, 1.0] {
            plain.push(slab(
                [0.25, 0.21, 0.03],
                [x, BEAM_UNDER + 0.14, mid_z + f * 1.38],
                Coat::White,
            ));
        }
        // A wing of white wall with its own little coping.
        let wing = e * 2.27;
        parts.push(firm(slab(
            [0.86, 2.26, 0.22],
            [wing - e * 0.008, SILL_TOP + 1.11, MAIN_Z],
            Coat::White,
        )));
        plain.push(slab(
            [0.88, 0.56, 0.25],
            [wing, SILL_TOP + 0.28, MAIN_Z],
            wood,
        ));
        for (y, long, deep, coat) in [
            (2.70, 0.96, 0.56, Coat::Tile),
            (2.79, 0.95, 0.36, Coat::Tile),
            (2.86, 0.94, 0.22, Coat::Mortar),
            (2.92, 0.93, 0.16, Coat::Rib),
        ] {
            plain.push(slab([long, 0.09, deep], [e * 2.24, y, MAIN_Z], coat));
        }
        leaf(e, &mut parts, &mut plain);
        parts.extend(paper_lantern(
            [e * 1.02, 3.28, -1.45],
            [0.19, 0.46],
            0.82,
            Some(3.0),
        ));
    }
    parts.push(firm(slab(
        [2.0 * post_x + 0.95, BEAM_UNDER - LINTEL_UNDER, 0.50],
        [0.0, (BEAM_UNDER + LINTEL_UNDER) / 2.0, MAIN_Z],
        wood,
    )));
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.03, 0.34, 0.41],
            [e * (post_x + 0.48), 3.85, MAIN_Z],
            Coat::White,
        ));
    }
    plain.push(slab(
        [2.0 * post_x + 0.7, 0.28, 0.31],
        [0.0, BEAM_UNDER - 0.15, REAR_Z],
        wood,
    ));
    plain.push(slab(
        [4.9, 0.17, 0.15],
        [0.0, BEAM_UNDER - 0.02, -1.45],
        wood,
    ));
    // Crests on the lintel, gold on black.
    for (x, mon) in [(-0.82, Mon::Crane), (0.0, Mon::Moon), (0.82, Mon::Crane)] {
        plain.extend(mon.drawn([x, 3.85, MAIN_Z - 0.262], 0.145, Coat::Gold, Coat::Black));
    }
    // Struts between the lintel and the roof.
    for x in [-0.95, 0.0, 0.95] {
        plain.push(slab(
            [0.26, 0.34, 0.20],
            [x, BEAM_UNDER + 0.15, MAIN_Z],
            wood,
        ));
        plain.push(bar(
            [x - 0.26, 4.10, MAIN_Z - 0.03],
            [x, 4.36, MAIN_Z - 0.03],
            [0.10, 0.10],
            Coat::Gold,
        ));
        plain.push(bar(
            [x + 0.26, 4.10, MAIN_Z - 0.03],
            [x, 4.36, MAIN_Z - 0.03],
            [0.10, 0.10],
            Coat::Gold,
        ));
    }
    parts.extend(bind(plain));
    parts.push(
        Roof {
            straight: 0.54,
            lift: 0.36,
            reach: 2.0,
            frame: wood,
            crest: Crest::Tile,
            skin: Skin::Tiles(0.32),
            ..Roof::tiled([3.05, 2.10], 1.62, Ends::Gable, 0.95)
        }
        .on([0.0, BEAM_UNDER + 0.24, mid_z]),
    );
    // The walk-in zone in the plane of the main posts, its edges bedded 4 cm
    // in the posts, the lintel and the sill (#1006).
    let high = LINTEL_UNDER - SILL_TOP + 0.08;
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF_OPENING + 0.08, high, 0.36]),
        },
        [0.0, SILL_TOP - 0.04 + high / 2.0, MAIN_Z],
        id_quat(),
    ));
    nest(root, parts)
}

/// One gate leaf on the side `e`, standing open: folded back from its main
/// post along the side of the way, its studded face toward the opening,
/// straps bridging it to the post.
fn leaf(e: f32, parts: &mut Vec<Generator>, plain: &mut Vec<Generator>) {
    let thick = 0.1;
    let x = e * (HALF_OPENING - thick / 2.0 - 0.027);
    let z0 = MAIN_Z + 0.24;
    let long = 1.25;
    let (y0, y1) = (SILL_TOP + 0.08, SILL_TOP + 3.0);
    let face = x - e * thick / 2.0;
    parts.push(firm(slab(
        [thick, y1 - y0, long],
        [x, (y0 + y1) / 2.0, z0 + long / 2.0],
        Coat::DeepRed,
    )));
    for y in [y0 + 0.4, y1 - 0.4] {
        plain.push(slab([0.12, 0.08, 0.34], [x, y, z0 - 0.09], Coat::Iron));
    }
    for y in [y0 + 0.09, (y0 + y1) / 2.0, y1 - 0.09] {
        plain.push(slab(
            [0.03, 0.13, long - 0.04],
            [face, y, z0 + long / 2.0],
            Coat::Iron,
        ));
    }
    for row in 0..6 {
        let y = y0 + 0.34 + 0.22 * row as f32 * 2.03;
        for col in 0..3 {
            let z = z0 + long / 2.0 + 0.36 * (col as f32 - 1.0);
            plain.push(slab([0.05, 0.075, 0.075], [face, y, z], Coat::Gold));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_family_gate() {
        super::super::assert_family_gate(&YakuimonGateway);
    }
}
