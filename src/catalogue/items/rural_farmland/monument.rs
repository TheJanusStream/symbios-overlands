//! Owner barn quilt - the Rural/Farmland monument (#975, #972). A quilt that
//! will never be washed: sixteen painted squares round the block in the
//! middle, which is the owner's portrait, on two turned posts under a little
//! roof of slates. The back carries one great star for whoever comes across
//! the fields. Sunflowers have found it, and the harvest is stood down here.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, carried, firm, footing, id_quat, nest, pfp_panel, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::cat;
use super::carpentry::{Roof, brackets, lantern, stood};
use super::coats::{Coat, SLATE};
use super::quilts::{Block, Figure};
use super::yard::{bale, basket, churn, heaped};

/// The portrait's side and its middle.
const PANEL: f32 = 1.90;
const PANEL_Y: f32 = 3.10;
/// The border of squares round it.
const SQUARE: f32 = 0.56;
const BASE: f32 = 0.34;
const POST: f32 = 1.78;

pub struct RuralFarmlandMonument;

impl CatalogueEntry for RuralFarmlandMonument {
    fn slug(&self) -> &'static str {
        "rural_farmland_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Barn Quilt"
    }
    fn description(&self) -> &'static str {
        "A quilt frame out of doors: sixteen painted squares and stars sewn round the owner's own portrait."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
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

/// The border: a star at every corner, wheels and geese between them.
fn border(z: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    let out = (PANEL + SQUARE) / 2.0 + 0.055;
    let step = out / 2.0;
    let star = (
        Block::EightStar,
        Coat::Indigo,
        [Coat::Gold, Coat::Milk, Coat::Red],
    );
    let wheel = (
        Block::Pinwheel,
        Coat::Milk,
        [Coat::Red, Coat::Gold, Coat::Indigo],
    );
    let geese = (
        Block::Geese,
        Coat::Red,
        [Coat::Gold, Coat::Milk, Coat::Gold],
    );
    // The cloth they are sewn to.
    let wide = SQUARE + 0.10;
    for e in [-1.0f32, 1.0] {
        parts.push(slab(
            [2.0 * out + wide, wide, 0.03],
            [0.0, PANEL_Y + e * out, z + 0.005],
            Coat::Gold,
        ));
        parts.push(slab(
            [wide, 2.0 * out - wide, 0.028],
            [e * out, PANEL_Y, z + 0.005],
            Coat::Gold,
        ));
    }
    let mut squares = Vec::new();
    for e in [-1.0f32, 1.0] {
        for f in [-1.0f32, 1.0] {
            squares.push(([e * out, f * out], star));
        }
        for i in 0..3 {
            let along = step * (i as f32 - 1.0);
            let what = if i == 1 { wheel } else { geese };
            squares.push(([along, e * out], what));
            squares.push(([e * out, along], what));
        }
    }
    for ([x, y], (block, ground, coats)) in squares {
        let at = [x, PANEL_Y + y, z];
        parts.push(slab([SQUARE, SQUARE, 0.05], at, ground));
        parts.extend(carried(
            block.sewn(SQUARE * 0.45, coats),
            [at[0], at[1], z - 0.026],
            id_quat(),
            1.0,
        ));
    }
    bind(parts)
}

/// The frame: posts, the roof, the board with its two sides.
fn frame(did: &str) -> Vec<Generator> {
    let mut parts = Vec::new();
    let board = PANEL + 2.0 * SQUARE + 0.26;
    let top = PANEL_Y + board / 2.0;
    let mut wood = Vec::new();
    for e in [-1.0f32, 1.0] {
        let x = e * POST;
        wood.push(firm(slab(
            // Up to the ridge it carries.
            [0.24, top + 0.80 - BASE, 0.24],
            [x, (top + 0.80 + BASE) / 2.0, 0.02],
            Coat::Red,
        )));
        wood.push(slab([0.34, 0.42, 0.34], [x, BASE + 0.19, 0.02], Coat::Milk));
        wood.push(slab([0.32, 0.07, 0.32], [x, BASE + 0.44, 0.02], Coat::Gold));
        wood.push(slab([0.30, 0.09, 0.30], [x, 1.32, 0.02], Coat::Milk));
        wood.push(slab([0.31, 0.12, 0.31], [x, top + 0.20, 0.02], Coat::Milk));
        wood.push(Figure::Tulip.cut([0.17, 0.44], [x, 0.98, -0.112], Coat::Gold));
        // The bracket under the roof's end.
        let mut pair = brackets([x + e * 0.12, top + 0.26, 0.02], 0.40, Coat::Milk);
        wood.push(pair.remove(if e > 0.0 { 0 } else { 1 }));
    }
    wood.push(slab(
        [2.0 * POST, 0.16, 0.18],
        [0.0, PANEL_Y - board / 2.0 - 0.10, 0.02],
        Coat::Red,
    ));
    wood.push(slab(
        [2.0 * POST + 0.5, 0.18, 0.20],
        [0.0, top + 0.27, 0.02],
        Coat::Red,
    ));
    parts.extend(bind(wood));
    // The board: dark right behind the portrait, a white frame, the border.
    parts.push(firm(slab(
        [board, board, 0.10],
        [0.0, PANEL_Y, 0.02],
        Coat::Dark,
    )));
    let mut rim = Vec::new();
    for e in [-1.0f32, 1.0] {
        for (at, deep) in [(PANEL / 2.0 + 0.030, 0.055), (board / 2.0 - 0.040, 0.080)] {
            let long = 2.0 * at + 0.07;
            rim.push(slab(
                [0.07, long, deep],
                [e * at, PANEL_Y, -0.055],
                Coat::Milk,
            ));
            rim.push(slab(
                [long - 0.14, 0.07, deep - 0.004],
                [0.0, PANEL_Y + e * at, -0.055],
                Coat::Milk,
            ));
        }
    }
    parts.extend(bind(rim));
    parts.extend(border(-0.050));
    parts.push(pfp_panel(did, PANEL, [0.0, PANEL_Y, -0.040]));
    // The back's star.
    parts.extend(bind(stood(
        Block::LoneStar.board(
            board / 2.0 - 0.06,
            [0.0; 3],
            [Coat::Milk, Coat::Indigo],
            [Coat::Red, Coat::Gold, Coat::Milk],
        ),
        [0.0, PANEL_Y, 0.07],
        180.0,
    )));
    let roof = Roof {
        line: &[[0.0, 0.46], [0.66, -0.04]],
        long: 2.0 * POST + 0.40,
        out: 0.12,
        tiles: Coat::Scales(SLATE),
        trim: Coat::Milk,
    };
    parts.extend(stood(
        vec![roof.of([0.0; 3])],
        [0.0, top + 0.42, 0.02],
        90.0,
    ));
    parts
}

fn build_tree(did: &str) -> Generator {
    let root = firm(slab(
        [4.3, BASE - 0.04, 1.9],
        [0.0, (BASE - 0.04) / 2.0, 0.0],
        Coat::Fieldstone,
    ));
    let mut parts = vec![
        footing(4.2, 1.8, [0.0; 2], 2.6),
        firm(slab(
            [4.36, 0.08, 1.96],
            [0.0, BASE - 0.04, 0.0],
            Coat::PaleStone,
        )),
    ];
    parts.extend(frame(did));
    // What the harvest left at its foot, all of it under the portrait.
    parts.extend(bale([0.98, 0.46, 0.54], [-1.02, BASE + 0.22, -0.56], 6.0));
    parts.extend(stood(cat(Coat::Ginger), [-1.20, BASE + 0.44, -0.56], 16.0));
    parts.extend(carried(
        basket(0.19, 0.17, true),
        [-0.76, BASE + 0.44, -0.58],
        quat_y(0.4),
        1.0,
    ));
    parts.extend(stood(
        churn(Coat::Red, Coat::Gold),
        [1.42, BASE, -0.62],
        -10.0,
    ));
    let top = PANEL_Y + PANEL / 2.0 + SQUARE + 0.13;
    for e in [-1.0f32, 1.0] {
        parts.extend(lantern(
            [e * (POST + 0.30), top + 0.22, -0.10],
            0.22,
            Some(3.6),
        ));
    }
    let bed = heaped(
        Garden::new(0x3031).sides(5),
        [-0.76, BASE + 0.59, -0.58],
        0.18,
        4,
    )
    .all([
        (Plant::Gourd(0.50), [0.62, BASE - 0.01, -0.58], 0.0),
        (Plant::Gourd(0.36), [1.02, BASE - 0.01, -0.76], 60.0),
        (Plant::Gourd(0.28), [0.28, BASE - 0.01, -0.76], 110.0),
        (Plant::Sunflower(1.85), [2.42, 0.0, -0.10], -12.0),
        (Plant::Sunflower(1.55), [2.36, 0.0, 0.42], -40.0),
        (Plant::Sunflower(1.95), [-2.42, 0.0, 0.10], 14.0),
        (Plant::Sunflower(1.60), [-2.36, 0.0, -0.44], 30.0),
        (Plant::Lavender(0.95), [-2.20, 0.0, -0.98], 0.0),
        (Plant::Lavender(0.85), [2.18, 0.0, -0.96], 0.0),
        (Plant::Tuft(0.60), [1.10, 0.0, -1.12], 0.0),
        (Plant::Tuft(0.55), [-0.60, 0.0, -1.12], 60.0),
        (Plant::Hollyhock(1.5), [-1.30, 0.0, 1.16], 180.0),
        (Plant::Hollyhock(1.35), [1.20, 0.0, 1.16], 180.0),
        (Plant::Tuft(0.60), [0.10, 0.0, 1.14], 180.0),
    ]);
    parts.push(bed.grown());
    nest(root, bind(parts))
}
