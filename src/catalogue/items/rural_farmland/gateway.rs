//! Farm gate - the Rural/Farmland gateway (#972). One bay of a barn, open at
//! both ends: red posts on fieldstone, a beam, and over it a gambrel gable
//! with its star and two quilt squares, on both sides alike, so that it says
//! goodbye as it said hello. The harvest stands against it: sheaves tied to
//! the posts, pumpkins, sunflowers in a painted churn.

use std::f32::consts::PI;

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, carried, firm, footing, id_quat, nest, prim, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::{Goose, goose};
use super::carpentry::{Roof, arm, brackets, lantern, stood};
use super::coats::{Coat, GREY, RED, SLATE};
use super::fx;
use super::quilts::{Block, Figure, Hex};
use super::yard::{churn, eared, hewn_post, sheaf, split_rail};

pub struct RuralFarmlandGateway;

impl CatalogueEntry for RuralFarmlandGateway {
    fn slug(&self) -> &'static str {
        "rural_farmland_gateway"
    }
    fn name(&self) -> &'static str {
        "Farm Gate"
    }
    fn description(&self) -> &'static str {
        "A slice of red barn on fieldstone piers to walk through: quilt squares, sheaves, lanterns and a gilt cock."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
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

/// The posts' middle on X, the threshold's top, the beam's underside.
const POST: f32 = 1.80;
const SOLE: f32 = 0.30;
const BEAM: f32 = 3.85;
/// The gable's foot, and half its roof's line.
const PLATE: f32 = BEAM + 0.42;
const LINE: [[f32; 2]; 4] = [[0.0, 1.92], [1.22, 1.38], [2.36, 0.06], [2.78, -0.20]];

/// The paint of one side, drawn on the front.
fn face() -> Vec<Generator> {
    let z = -0.42;
    let mut parts = Hex::Compass.sign(
        0.60,
        [0.0, PLATE + 0.78, z],
        [Coat::Milk, Coat::Indigo],
        [Coat::Gold, Coat::Milk, Coat::Red],
    );
    for (e, block) in [(-1.0f32, Block::Pinwheel), (1.0, Block::Pinwheel)] {
        parts.extend(block.board(
            0.29,
            [e * 1.17, PLATE + 0.43, z],
            [Coat::Milk, Coat::Gold],
            [Coat::Red, Coat::Indigo, Coat::Milk],
        ));
        // A tulip on either post.
        parts.push(Figure::Tulip.cut([0.30, 0.58], [e * POST, 1.62, -0.232], Coat::Milk));
        parts.push(Figure::Heart.cut([0.20, 0.20], [e * POST, 1.32, -0.232], Coat::Gold));
    }
    // Geese fly along the beam from both ends to the middle.
    for i in 0..8 {
        let e = if i < 4 { -1.0f32 } else { 1.0 };
        let x = e * (0.36 + 0.46 * (i % 4) as f32);
        let goose = vec![
            [x + e * 0.19, -0.14 * e],
            [x + e * 0.19, 0.14 * e],
            [x - e * 0.19, 0.0],
        ];
        let coat = if i % 2 == 0 { Coat::Gold } else { Coat::Milk };
        parts.push(super::quilts::cutout(
            &goose,
            [0.0, BEAM + 0.21, -0.317],
            coat,
        ));
    }
    bind(parts)
}

/// One post on its pier, with what is fixed to it, on the origin.
fn post(e: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [0.72, 0.70, 0.86],
            [0.0, SOLE + 0.33, 0.0],
            Coat::Fieldstone,
        )),
        firm(slab(
            [0.80, 0.09, 0.94],
            [0.0, SOLE + 0.71, 0.0],
            Coat::PaleStone,
        )),
        firm(slab(
            [0.42, BEAM - SOLE + 0.10, 0.44],
            [0.0, (BEAM + SOLE) / 2.0, 0.0],
            Coat::Red,
        )),
        slab([0.50, 0.24, 0.52], [0.0, SOLE + 0.86, 0.0], Coat::Milk),
        slab([0.50, 0.08, 0.52], [0.0, 3.20, 0.0], Coat::Milk),
        slab([0.52, 0.16, 0.54], [0.0, BEAM - 0.07, 0.0], Coat::Milk),
    ];
    // A sawn bracket outward, under the beam's end.
    let sawn = if e > 0.0 { 0 } else { 1 };
    for z in [-0.14f32, 0.14] {
        let mut pair = brackets([e * 0.20, BEAM - 0.02, z], 0.62, Coat::Milk);
        parts.push(pair.remove(sawn));
    }
    let tip = [0.0, 3.42, -0.74];
    parts.extend(arm([0.0, 3.42, -0.20], tip));
    parts.extend(lantern(tip, 0.06, Some(2.6)));
    // The fence that starts here.
    let end = e * 0.92;
    parts.extend(hewn_post(
        [end, SOLE, 0.0],
        1.30,
        if e > 0.0 { 3 } else { 6 },
    ));
    for (i, y) in [0.86, 1.28].into_iter().enumerate() {
        parts.push(split_rail(
            [e * 0.16, y, 0.02],
            [e * 1.06, y - 0.03, -0.02],
            i + 2,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let root = firm(slab(
        [5.6, SOLE, 3.0],
        [0.0, SOLE / 2.0, 0.0],
        Coat::Fieldstone,
    ));
    let mut parts = vec![
        footing(5.5, 2.9, [0.0; 2], 3.5),
        // The threshold of old boards between the piers.
        firm(slab(
            [2.9, 0.05, 2.7],
            [0.0, SOLE - 0.005, 0.0],
            Coat::Boards(GREY, 0.24),
        )),
    ];
    let mut timber = vec![firm(slab(
        [4.86, 0.44, 0.62],
        [0.0, BEAM + 0.22, 0.0],
        Coat::Red,
    ))];
    timber.push(slab(
        [4.96, 0.07, 0.72],
        [0.0, BEAM + 0.44, 0.0],
        Coat::Milk,
    ));
    for e in [-1.0f32, 1.0] {
        timber.extend(carried(post(e), [e * POST, 0.0, 0.0], id_quat(), 1.0));
    }
    // The posts and the beam stay parts of their own: `gateway_fit` finds the
    // frame round the zone by them.
    parts.extend(bind(timber));
    let roof = Roof {
        line: &LINE,
        long: 0.78,
        out: 0.46,
        tiles: Coat::Scales(SLATE),
        trim: Coat::Milk,
    };
    let [front, back] = roof.gables([0.0, PLATE, 0.0], 2.30, 0.16, Coat::Upright(RED));
    parts.extend(front);
    parts.extend(back);
    parts.push(roof.of([0.0, PLATE, 0.0]));
    let face = face();
    for turn in [0.0, PI] {
        parts.extend(carried(face.clone(), [0.0; 3], quat_y(turn), 1.0));
    }
    parts.extend(Figure::Cock.vane([0.0, PLATE + LINE[0][1] + 0.14, 0.0], 0.92, 1.05));
    // The harvest: a sheaf on a side, a churn of sunflowers, pumpkins.
    let mut bed = Garden::new(0x6A7E).sides(4);
    for (x, z, tall) in [(-2.42, -0.60, 1.25), (2.42, 0.62, 1.20)] {
        parts.extend(carried(
            sheaf(tall, Coat::RedCloth),
            [x, SOLE - 0.01, z],
            id_quat(),
            1.0,
        ));
        bed = eared(bed, [x, SOLE - 0.01, z], tall);
    }
    parts.extend(stood(
        churn(Coat::Indigo, Coat::Gold),
        [2.36, SOLE, -0.82],
        10.0,
    ));
    parts.extend(stood(goose(Goose::Watching), [-1.72, SOLE, -1.05], 22.0));
    bed = bed.all([
        (Plant::Sunflower(1.05), [2.33, SOLE + 0.42, -0.84], 14.0),
        (Plant::Sunflower(0.85), [2.42, SOLE + 0.42, -0.78], -34.0),
        (Plant::Gourd(0.46), [1.82, SOLE - 0.01, -0.98], 0.0),
        (Plant::Gourd(0.32), [2.18, SOLE - 0.01, -1.24], 60.0),
        (Plant::Gourd(0.24), [1.62, SOLE - 0.01, -1.26], 110.0),
        (Plant::Gourd(0.42), [-2.30, SOLE - 0.01, 0.78], 40.0),
        (Plant::Gourd(0.28), [-1.98, SOLE - 0.01, 1.06], 90.0),
        (Plant::Tuft(0.55), [-2.60, SOLE - 0.02, -1.22], 0.0),
        (Plant::Tuft(0.50), [2.66, SOLE - 0.02, 0.10], 0.0),
        (Plant::Lavender(0.85), [-2.52, SOLE - 0.02, 0.36], 90.0),
        (Plant::Tuft(0.50), [2.30, SOLE - 0.02, 1.20], 180.0),
    ]);
    parts.push(bed.grown());
    // The walk-in zone between the posts, its edges bedded in jamb, beam and
    // threshold so that none of them shows (#1006); `gateway_fit` measures it.
    let zone = GeneratorKind::Gateway {
        size: Fp3([3.26, 3.64, 0.42]),
    };
    parts.push(prim(zone, [0.0, 2.07, 0.0], id_quat()));
    let mut root = nest(root, bind(parts));
    root.audio = fx::crickets();
    root
}
