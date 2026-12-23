//! Owner Toro - a family monument for Feudal-Japan worlds (#1796). A stone
//! lantern twice a visitor's height, its flame lit at every hour, beside a
//! small tiled board on red posts that carries the owner's picture; a
//! cloud-pruned pine leans over both.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use crate::catalogue::items::feudal_japan::coats::Coat;
use crate::catalogue::items::feudal_japan::garden::{Tree, rock, stone_lantern};
use crate::catalogue::items::feudal_japan::joinery::{column, straw_rope};
use crate::catalogue::items::feudal_japan::roofs::{Crest, Ends, Roof, Skin};
use crate::catalogue::items::util::{bind, drum, firm, footing, nest, pfp_panel, slab};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

const PANEL: f32 = 1.5;
const PANEL_Y: f32 = 2.35;
/// The board's middle, left of the slab's; the lantern stands to its right.
const BOARD_X: f32 = -0.85;
const LANTERN_X: f32 = 1.45;
const CLEARANCE: f32 = 2.7;
/// The slab's top and the posts' heads.
const STEP: f32 = 0.30;
const HEAD: f32 = 3.52;
/// How much larger than a garden's own the lantern is.
const SIZE: f32 = 2.05;

pub struct StoneLanternMonument;

impl CatalogueEntry for StoneLanternMonument {
    fn slug(&self) -> &'static str {
        "stone_lantern_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Toro"
    }
    fn description(&self) -> &'static str {
        "Stone lantern twice a visitor's height, lit, beside a tiled board with the owner's picture."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    // themes() stays empty: a family monument joins its themes' pools
    // through the kindred tables, never as a theme's own.
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

fn build_tree(did: &str) -> Generator {
    let root = firm(slab(
        [4.9, 0.36, 2.1],
        [0.0, STEP - 0.18, 0.0],
        Coat::Blocks,
    ));
    let mut parts = vec![footing(4.8, 2.0, [0.0, 0.0], CLEARANCE)];
    let red = Coat::Vermilion;
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        let x = BOARD_X + e * 1.02;
        parts.push(column([x, 0.0], [STEP - 0.05, HEAD], 0.095, red));
        parts.push(drum(0.12, 0.34, 12, [x, STEP + 0.17, 0.0], Coat::Black));
        plain.push(slab([0.13, 0.14, 0.95], [x, HEAD - 0.08, 0.0], red));
        for f in [-1.0, 1.0] {
            plain.push(slab(
                [0.10, 0.10, 0.03],
                [x, HEAD - 0.08, f * 0.485],
                Coat::White,
            ));
        }
    }
    for (y, tall) in [(3.30, 0.14), (1.38, 0.13), (0.92, 0.10)] {
        plain.push(slab([2.46, tall, 0.10], [BOARD_X, y, 0.0], red));
    }
    // The picture's frame: black, then gold, then the dark behind it.
    plain.push(slab(
        [PANEL + 0.34, PANEL + 0.34, 0.09],
        [BOARD_X, PANEL_Y, -0.02],
        Coat::Black,
    ));
    plain.push(slab(
        [PANEL + 0.17, PANEL + 0.17, 0.10],
        [BOARD_X, PANEL_Y, -0.03],
        Coat::Gold,
    ));
    parts.push(slab(
        [PANEL + 0.05, PANEL + 0.05, 0.05],
        [BOARD_X, PANEL_Y, -0.070],
        Coat::Black,
    ));
    parts.push(pfp_panel(did, PANEL, [BOARD_X, PANEL_Y, -0.130]));
    parts.extend(bind(plain));
    parts.push(
        Roof {
            straight: 0.56,
            lift: 0.20,
            reach: 1.0,
            frame: red,
            crest: Crest::Tile,
            skin: Skin::Tiles(0.24),
            ..Roof::tiled([1.62, 0.86], 0.72, Ends::Gable, 0.52)
        }
        .on([BOARD_X, HEAD, 0.0]),
    );
    parts.extend(stone_lantern(
        [LANTERN_X, STEP - 0.02, -0.10],
        SIZE,
        Some(3.1),
    ));
    // A rope with streamers round the shaft: the stone is honoured.
    parts.extend(straw_rope(
        [LANTERN_X - 0.30, STEP + 1.62, -0.392],
        [LANTERN_X + 0.30, STEP + 1.62, -0.392],
        [0.06, 0.055],
        2,
    ));
    parts.extend(Tree::Pine.planted([2.0, 0.0, 1.25], 2.7, 1.12, 31));
    parts.push(rock(
        [1.55, 0.15, 0.90],
        [0.46, 0.32, 0.36],
        0.4,
        Coat::Granite,
    ));
    parts.push(rock(
        [2.30, 0.10, 0.62],
        [0.40, 0.24, 0.40],
        1.2,
        Coat::Moss,
    ));
    parts.push(rock(
        [0.62, STEP - 0.02, 0.66],
        [0.40, 0.13, 0.26],
        0.2,
        Coat::Moss,
    ));
    nest(root, parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&StoneLanternMonument, "did:plc:test");
    }
}
