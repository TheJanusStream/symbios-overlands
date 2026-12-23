//! Owner Ema Board - the Feudal-Japan monument (#972). A rack for votive
//! tablets under a tiled roof: the greatest tablet, cut like a house's
//! gable, carries the owner's picture; small ones hang in rows below it on
//! red cords, and a cherry blooms over its shoulder.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use crate::catalogue::items::util::{
    attach, bind, drum, firm, footing, jitter, nest, pfp_panel, quat_z, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{Bough, Tree, paper_lantern, rock};
use super::joinery::{Mon, column, laid, set};
use super::roofs::{Crest, Ends, Roof, bar, sheet};

/// The picture's side and its middle's height.
const PANEL: f32 = 1.7;
const PANEL_Y: f32 = 2.95;
/// Half the posts' distance and the top of the step.
const POST: f32 = 1.55;
const STEP: f32 = 0.36;
/// The posts' heads.
const HEAD: f32 = 4.36;

pub struct FeudalJapanMonument;

impl CatalogueEntry for FeudalJapanMonument {
    fn slug(&self) -> &'static str {
        "feudal_japan_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Ema Board"
    }
    fn description(&self) -> &'static str {
        "Votive rack under an indigo roof: the owner's picture on the great tablet, small ones on red cords."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// A small tablet on its cord, hanging from the origin; `kind` its picture.
fn tablet(kind: usize) -> Vec<Generator> {
    let house = [
        [-0.155, -0.30],
        [0.155, -0.30],
        [0.155, -0.12],
        [0.0, -0.05],
        [-0.155, -0.12],
    ];
    let place = |mut part: Generator, z: f32| {
        part.transform.translation.0[2] = z;
        part
    };
    let inner = house.map(|[x, y]: [f32; 2]| [x * 0.86, (y + 0.18) * 0.86 - 0.18]);
    let mut parts = vec![
        slab([0.30, 0.17, 0.018], [0.0, -0.213, 0.0], Coat::HinokiPlain),
        place(sheet(&house, Coat::CedarPlain), -0.010),
        place(sheet(&inner, Coat::HinokiPlain), -0.013),
        bar(
            [0.0, -0.07, 0.0],
            [0.0, 0.03, 0.0],
            [0.012, 0.012],
            Coat::Vermilion,
        ),
        // The peg in the rail that it hangs from.
        slab([0.022, 0.022, 0.10], [0.0, 0.015, 0.035], Coat::Black),
    ];
    let crest = [Mon::Crane, Mon::Moon, Mon::Leaves][kind % 3];
    let ink = [Coat::Tile, Coat::Vermilion, Coat::Leaf][kind % 3];
    parts.extend(crest.drawn([0.0, -0.195, -0.017], 0.062, ink, Coat::White));
    parts
}

fn build_tree(did: &str) -> Generator {
    let root = firm(slab(
        [4.5, 0.42, 2.0],
        [0.0, STEP - 0.21, 0.0],
        Coat::Blocks,
    ));
    let mut parts = vec![
        footing(4.4, 1.9, [0.0, 0.0], 2.6),
        firm(slab(
            [4.7, 0.09, 2.2],
            [0.0, STEP - 0.03, 0.0],
            Coat::Granite,
        )),
    ];
    let red = Coat::Vermilion;
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * POST;
        parts.push(column([x, 0.0], [STEP, HEAD], 0.135, red));
        parts.push(drum(0.165, 0.46, 14, [x, STEP + 0.24, 0.0], Coat::Black));
        parts.push(drum(0.155, 0.06, 14, [x, STEP + 0.52, 0.0], Coat::Gold));
        // A stay behind each post.
        plain.push(bar(
            [x, STEP + 0.03, 0.72],
            [x, 2.6, 0.06],
            [0.11, 0.11],
            red,
        ));
        plain.push(slab([0.17, 0.05, 0.13], [x, 4.05, -0.14], Coat::Gold));
        plain.push(slab([0.16, 0.20, 1.32], [x, HEAD - 0.12, 0.0], red));
        for f in [-1.0, 1.0] {
            plain.push(slab(
                [0.12, 0.15, 0.03],
                [x, HEAD - 0.12, f * 0.67],
                Coat::White,
            ));
        }
    }
    for (y, tall) in [(4.05, 0.17), (1.72, 0.12), (1.22, 0.10), (0.80, 0.12)] {
        plain.push(slab([2.0 * POST + 0.60, tall, 0.12], [0.0, y, 0.0], red));
        for e in [-1.0, 1.0] {
            plain.push(slab(
                [0.03, tall * 0.8, 0.095],
                [e * (POST + 0.305), y, 0.0],
                Coat::White,
            ));
        }
    }
    // The great tablet: a gable of hinoki edged in black and gold, a dark
    // field behind the picture.
    let half = PANEL / 2.0;
    let great = |more: f32| {
        let w = half + more;
        [
            [-w, PANEL_Y - half - more],
            [w, PANEL_Y - half - more],
            [w, PANEL_Y + half + more * 0.4],
            [0.0, PANEL_Y + half + more * 0.4 + w * 0.24],
            [-w, PANEL_Y + half + more * 0.4],
        ]
    };
    for (more, z, coat) in [
        (0.27, -0.100, Coat::Black),
        (0.235, -0.106, Coat::HinokiPlain),
        (0.075, -0.112, Coat::Gold),
    ] {
        let mut cut = sheet(&great(more), coat);
        cut.transform.translation.0[2] = z;
        plain.push(cut);
        let mut back = sheet(&great(more), coat);
        back.transform.translation.0[2] = 0.053 + 0.25 * (0.27 - more);
        if coat != Coat::Gold {
            plain.push(back);
        }
    }
    plain.push(slab(
        [PANEL + 0.30, PANEL + 0.40, 0.14],
        [0.0, PANEL_Y, -0.02],
        Coat::CedarPlain,
    ));
    plain.extend(Mon::Crane.drawn(
        [0.0, PANEL_Y + half + 0.145, -0.118],
        0.10,
        Coat::Black,
        Coat::Gold,
    ));
    // The picture on a dark slab of its own.
    parts.push(slab(
        [PANEL + 0.06, PANEL + 0.06, 0.05],
        [0.0, PANEL_Y, -0.110],
        Coat::Black,
    ));
    parts.push(pfp_panel(did, PANEL, [0.0, PANEL_Y, -0.175]));
    // Small tablets in two rows, no two hanging alike.
    let motifs: Vec<Vec<Generator>> = (0..3).map(|k| bind(tablet(k))).collect();
    for i in 0..15 {
        let (row, k) = (i / 8, i % 8);
        let x = -1.24 + 0.355 * k as f32 + 0.17 * row as f32 + 0.02 * jitter(i, 3);
        let y = if row == 0 { 1.66 } else { 1.17 };
        let z = -0.085 - 0.012 * (k % 2) as f32;
        let turn = quat_z(0.10 * jitter(i, 4));
        plain.extend(laid(motifs[(i * 2 + row) % 3].clone(), [x, y, z], turn));
    }
    parts.extend(bind(plain));
    parts.push(
        Roof {
            straight: 0.56,
            lift: 0.26,
            reach: 1.5,
            frame: red,
            crest: Crest::Tile,
            skin: super::roofs::Skin::Tiles(0.27),
            ..Roof::tiled([2.35, 1.12], 0.98, Ends::Gable, 0.70)
        }
        .on([0.0, HEAD, 0.0]),
    );
    // One lantern lights the picture from the side.
    let lamp = [2.02, 2.62, -0.24];
    parts.extend(paper_lantern(lamp, [0.19, 0.48], 0.66, Some(2.6)));
    parts.extend(bind(vec![
        bar(
            [POST, 3.26, -0.02],
            [2.08, 3.26, -0.25],
            [0.075, 0.075],
            red,
        ),
        slab([0.085, 0.085, 0.03], [2.085, 3.26, -0.255], Coat::Gold),
    ]));
    // Spring over its shoulder.
    let bough = |on, to, wide| Bough { on, to, wide };
    let cherry = Tree::Cherry.grown(
        &[
            [0.0, -0.15, 0.0, 0.24],
            [-0.10, 0.70, 0.04, 0.18],
            [0.06, 1.50, 0.08, 0.15],
            [-0.12, 2.30, 0.12, 0.11],
            [0.10, 3.30, 0.20, 0.05],
        ],
        &[
            bough(2, [-1.30, 2.45, 0.25], 1.75),
            bough(3, [-0.55, 3.05, -0.80], 1.45),
            bough(3, [0.95, 3.00, 0.95], 1.60),
            bough(4, [0.45, 3.95, 0.45], 2.00),
        ],
        21,
    );
    parts.extend(set(cherry, [-2.15, 0.0, 1.45], 0.0));
    parts.push(rock(
        [-1.70, 0.12, 1.18],
        [0.40, 0.26, 0.30],
        0.4,
        Coat::Granite,
    ));
    parts.push(rock(
        [-2.55, 0.02, 0.92],
        [0.44, 0.16, 0.34],
        1.3,
        Coat::Moss,
    ));
    let mut root = nest(root, parts);
    attach(&mut root, fx::falling_petals([-1.4, 3.9, 0.4], 0x3AA0_0E3A));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&FeudalJapanMonument, "did:plc:test");
    }
}
