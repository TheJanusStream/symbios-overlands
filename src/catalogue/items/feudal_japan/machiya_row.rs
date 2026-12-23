//! Machiya row - the Feudal-Japan street of merchants (#972). Three town
//! houses shoulder to shoulder under roofs of three heights, one tiled eave
//! running on over all their shop fronts, white fire walls between them; a
//! dyed cloth and a crest at every door. Behind lie what a town house hides:
//! a garden with a maple and a lantern, and a white storehouse on a skirt of
//! diagonal tile.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, bind, boss, cut_round, drum, firm, footing, jitter, nest, slab, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{Bough, Tree, paper_lantern, rock, stepping_stone, stone_lantern};
use super::joinery::{Mon, blind, lattice, pane, screen, set, split_cloth};
use super::roofs::{Crest, Ends, Roof, Skin, bar};

pub struct MachiyaRow;

impl CatalogueEntry for MachiyaRow {
    fn slug(&self) -> &'static str {
        "machiya_row"
    }
    fn name(&self) -> &'static str {
        "Machiya Row"
    }
    fn description(&self) -> &'static str {
        "Three merchant houses under one long eave, dyed cloths at their doors, a garden and storehouse behind."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// The merchant town, not the farmstead - the destitute end of the theme
    /// stays the [`minka`](super::minka) kit.
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 10.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half a house's front, and the middles of the three.
const HALF: f32 = 3.40;
const PITCH: f32 = 6.8;
/// Where the houses' fronts and backs stand.
const FRONT: f32 = -6.1;
const BACK: f32 = -0.4;
/// The kerb's top, the floor of the shops, and the line of the long eave.
const KERB: f32 = 0.16;
const EAVE: f32 = 3.10;

/// One house: its plaster, how high its walls stand, its cloth, its crest.
struct House {
    wall: Coat,
    head: f32,
    cloth: Coat,
    crest: Mon,
}

const HOUSES: [House; 3] = [
    House {
        wall: Coat::White,
        head: 5.30,
        cloth: Coat::Indigo,
        crest: Mon::Wave,
    },
    House {
        wall: Coat::RedEarth,
        head: 6.15,
        cloth: Coat::Undyed,
        crest: Mon::Leaves,
    },
    House {
        wall: Coat::Earth,
        head: 5.62,
        cloth: Coat::Madder,
        crest: Mon::Crane,
    },
];

/// The house `k`, its middle at the origin's x: walls, shop front, upper
/// windows, roof.
fn house(k: usize) -> Vec<Generator> {
    let House {
        wall,
        head,
        cloth,
        crest,
    } = HOUSES[k];
    let wood = Coat::CedarPlain;
    let deep = BACK - FRONT;
    let middle = (BACK + FRONT) / 2.0;
    let mut parts = vec![firm(slab(
        [2.0 * HALF, head - 0.1, deep],
        [0.0, (head + 0.1) / 2.0, middle],
        wall,
    ))];
    let mut plain = Vec::new();
    // Posts from the kerb to the eaves, a sill, a beam over the shop, and one
    // over the loft.
    for (i, x) in [-HALF + 0.12, -0.72, 0.72, HALF - 0.12]
        .into_iter()
        .enumerate()
    {
        let top = if i == 1 || i == 2 { 2.75 } else { head - 0.06 };
        plain.push(slab(
            [0.20, top, 0.20],
            [x, top / 2.0 + 0.05, FRONT - 0.03],
            wood,
        ));
    }
    for (y, tall, out) in [
        (2.62, 0.24, 0.17),
        (EAVE + 0.55, 0.14, 0.126),
        (head - 0.28, 0.16, 0.134),
    ] {
        plain.push(slab(
            [2.0 * HALF - 0.01, tall, 2.0 * out],
            [0.0, y, FRONT - 0.01],
            wood,
        ));
    }
    // The door in the middle, up a step, paper over boards.
    parts.push(firm(slab(
        [1.7, 0.24, 0.7],
        [0.0, KERB + 0.09, FRONT - 0.40],
        Coat::Granite,
    )));
    plain.extend(set(
        screen([1.24, 1.98], 2, [2, 5], wood),
        [0.0, KERB + 0.22, FRONT - 0.045],
        0.0,
    ));
    plain.push(slab(
        [1.22, 0.62, 0.06],
        [0.0, KERB + 0.55, FRONT - 0.055],
        Coat::CedarPlain,
    ));
    // To either side a shop's window: paper behind, bars before it, and a
    // bench with the goods.
    for e in [-1.0, 1.0] {
        let x = e * 2.05;
        parts.push(firm(slab(
            [2.38, 0.46, 0.30],
            [x, KERB + 0.21, FRONT - 0.10],
            Coat::Stone,
        )));
        plain.push(pane([2.36, 1.75], [x, 1.58, FRONT - 0.035]));
        plain.extend(set(
            lattice([2.36, 1.78], if k == 1 { 0.20 } else { 0.27 }, wood),
            [x, 0.70, FRONT - 0.10],
            0.0,
        ));
    }
    parts.push(split_cloth(
        [1.36, 0.92],
        3,
        cloth,
        Some(crest),
        [0.0, 2.40, FRONT - 0.23],
    ));
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.05, 0.20, 0.09],
            [e * 0.77, 2.46, FRONT - 0.20],
            Coat::Black,
        ));
    }
    // The loft: a wide window of paper in the middle, a barred one to each
    // side; where the wall is high enough, a blind over it.
    let foot = EAVE + 0.72;
    let high = head - 0.42 - foot;
    plain.extend(set(
        screen([2.7, high], 2, [4, 3], wood),
        [0.0, foot, FRONT - 0.03],
        0.0,
    ));
    for e in [-1.0, 1.0] {
        let x = e * 2.36;
        plain.push(slab(
            [1.12, high - 0.16, 0.05],
            [x, foot + high / 2.0, FRONT - 0.01],
            Coat::Dark,
        ));
        for i in 0..5 {
            plain.push(slab(
                [0.12, high - 0.1, 0.12],
                [x - 0.44 + 0.22 * i as f32, foot + high / 2.0, FRONT - 0.02],
                Coat::White,
            ));
        }
    }
    if k == 1 {
        for x in [-0.68, 0.68] {
            plain.extend(set(
                blind([1.22, 0.95]),
                [x, head - 0.38, FRONT - 0.16],
                0.0,
            ));
        }
    }
    // Behind: posts, a band, two windows and a door to the garden.
    for x in [-HALF + 0.1, 0.0, HALF - 0.1] {
        plain.push(slab(
            [0.17, head - 0.1, 0.17],
            [x, head / 2.0, BACK + 0.02],
            wood,
        ));
    }
    plain.push(slab(
        [2.0 * HALF - 0.01, 0.17, 0.16],
        [0.0, EAVE + 0.10, BACK + 0.02],
        wood,
    ));
    for (x, y, wide, tall) in [
        (-1.72, EAVE + 0.62, 1.9, 1.05),
        (1.72, EAVE + 0.62, 1.9, 1.05),
        (1.72, KERB + 0.14, 2.2, 1.95),
    ] {
        plain.extend(set(
            screen([wide, tall], 2, [2, 3], wood),
            [x, y, BACK + 0.03],
            PI,
        ));
    }
    parts.extend(bind(plain));
    parts
}

/// The three houses' roofs: a core on each, and all that lies on them in one
/// part, which says it once.
fn roofs() -> Vec<Generator> {
    let deep = (BACK - FRONT) / 2.0;
    let roof = Roof {
        straight: 0.54,
        lift: 0.30,
        reach: 1.9,
        frame: Coat::CedarPlain,
        crest: Crest::Tile,
        skin: Skin::Tiles(0.38),
        ..Roof::tiled([HALF + 0.04, deep + 0.85], 2.05, Ends::Gable, 0.85)
    };
    let mut cores = Vec::new();
    let mut skins = Vec::new();
    for (k, house) in HOUSES.iter().enumerate() {
        let x = PITCH * (k as f32 - 1.0);
        let mut core = roof.on([x, house.head, (BACK + FRONT) / 2.0]);
        let on = core.transform.translation.0;
        skins.extend(set(std::mem::take(&mut core.children), on, 0.0));
        cores.push(core);
    }
    cores.extend(bind(skins));
    cores
}

/// The storehouse, its middle at `x`, `z`: white walls, a skirt of diagonal
/// tile, a black door bound in gold to the garden.
fn storehouse([x, z]: [f32; 2]) -> Vec<Generator> {
    let [w, d] = [3.1, 1.55];
    let head = 3.75;
    let mut parts = vec![
        firm(slab(
            [2.0 * w, head, 2.0 * d],
            [x, head / 2.0, z],
            Coat::White,
        )),
        slab(
            [2.0 * w + 0.10, 1.25, 2.0 * d + 0.10],
            [x, 0.62, z],
            Coat::Namako,
        ),
    ];
    let mut plain = vec![
        slab(
            [2.0 * w + 0.14, 0.09, 2.0 * d + 0.14],
            [x, 1.27, z],
            Coat::Mortar,
        ),
        slab(
            [2.0 * w + 0.16, 0.13, 2.0 * d + 0.16],
            [x, 3.05, z],
            Coat::White,
        ),
    ];
    let front = z - d;
    for (f, turn) in [(-1.0, 0.0), (1.0, PI)] {
        // Windows with their black leaves open, before and behind.
        for e in [-1.0, 1.0] {
            let at = [x + e * 1.95, 2.18, z + f * d];
            plain.extend(set(
                vec![
                    slab([0.86, 0.90, 0.16], [0.0; 3], Coat::White),
                    slab([0.60, 0.64, 0.18], [0.0; 3], Coat::Dark),
                    slab([0.05, 0.64, 0.22], [-0.10, 0.0, 0.0], Coat::Iron),
                    slab([0.05, 0.64, 0.22], [0.10, 0.0, 0.0], Coat::Iron),
                    slab([0.34, 0.74, 0.08], [-0.60, 0.0, -0.12], Coat::Black),
                    slab([0.34, 0.74, 0.08], [0.60, 0.0, -0.12], Coat::Black),
                ],
                at,
                turn,
            ));
        }
    }
    plain.push(slab([1.7, 2.5, 0.26], [x, 1.30, front], Coat::White));
    plain.push(slab([1.36, 2.2, 0.32], [x, 1.22, front], Coat::Black));
    plain.push(slab([0.05, 2.2, 0.34], [x, 1.22, front], Coat::Gold));
    for y in [0.45, 1.15, 1.95] {
        plain.push(slab([1.30, 0.08, 0.35], [x, y, front], Coat::Gold));
    }
    parts.extend(bind(plain));
    parts.push(firm(slab(
        [1.9, 0.30, 0.6],
        [x, 0.13, front - 0.36],
        Coat::Granite,
    )));
    parts.push(
        Roof {
            straight: 0.56,
            lift: 0.24,
            reach: 1.6,
            frame: Coat::White,
            tips: Coat::White,
            crest: Crest::Tile,
            skin: Skin::Tiles(0.40),
            ..Roof::tiled([w + 0.42, d + 0.50], 1.30, Ends::Gable, 0.50)
        }
        .on([x, head, z]),
    );
    parts
}

fn build_tree() -> Generator {
    let root = firm(slab(
        [20.5, 0.34, 14.4],
        [0.0, KERB - 0.17, 0.0],
        Coat::Granite,
    ));
    let mut parts = vec![footing(20.3, 14.2, [0.0, 0.0], 10.0)];
    for (k, x) in [-PITCH, 0.0, PITCH].into_iter().enumerate() {
        parts.extend(set(house(k), [x, 0.0, 0.0], 0.0));
    }
    parts.extend(roofs());
    // One long eave over the three shops, its back half lost in their walls.
    parts.push(
        Roof {
            straight: 0.60,
            lift: 0.34,
            reach: 1.9,
            frame: Coat::CedarPlain,
            crest: Crest::None,
            skin: Skin::Tiles(0.40),
            ..Roof::tiled([10.24, 1.42], 0.92, Ends::Gable, 1.10)
        }
        .on([0.0, EAVE, FRONT + 0.10]),
    );
    let mut plain = Vec::new();
    // White fire walls between the houses, capped with tile.
    for x in [
        -1.5 * PITCH + 0.12,
        -0.5 * PITCH,
        0.5 * PITCH,
        1.5 * PITCH - 0.12,
    ] {
        let top = 6.30;
        plain.push(slab(
            [0.274, top - 3.2, 1.15],
            [x, (top + 3.2) / 2.0, FRONT - 0.42],
            Coat::White,
        ));
        for (y, wide, coat) in [
            (0.03, 0.44, Coat::Tile),
            (0.12, 0.30, Coat::Mortar),
            (0.20, 0.205, Coat::Rib),
        ] {
            plain.push(slab(
                [wide, 0.10, 1.30 - 0.05 * wide],
                [x, top + y, FRONT - 0.45],
                coat,
            ));
        }
    }
    // Lanterns under the long eave.
    for (i, x) in [-PITCH - 1.35, -PITCH + 1.35, PITCH + 1.35]
        .into_iter()
        .enumerate()
    {
        let over = if i % 2 == 0 { Some(2.0) } else { None };
        parts.extend(paper_lantern(
            [x, 2.02, FRONT - 0.92],
            [0.20, 0.52],
            0.78,
            over,
        ));
    }
    // A signboard on the middle house, a water butt with its pails, tubs with
    // young bamboo, a rolled mat.
    plain.push(slab(
        [0.09, 1.25, 0.62],
        [-1.28, 4.25, FRONT - 0.62],
        Coat::Black,
    ));
    plain.push(slab(
        [0.11, 1.10, 0.47],
        [-1.28, 4.25, FRONT - 0.62],
        Coat::Gold,
    ));
    plain.push(bar(
        [-1.28, 4.95, FRONT],
        [-1.28, 4.95, FRONT - 1.0],
        [0.08, 0.10],
        Coat::CedarPlain,
    ));
    let butt = [3.5, 0.0, FRONT - 0.62];
    parts.push(firm(thrown(
        &[
            (0.0, 0.1),
            (0.34, 0.1),
            (0.39, 0.45),
            (0.36, 0.95),
            (0.32, 0.95),
            (0.30, 0.80),
            (0.0, 0.80),
        ],
        16,
        butt,
        Coat::SilverPlain,
    )));
    for y in [0.32, 0.72] {
        parts.push(drum(0.396, 0.06, 16, [butt[0], y, butt[2]], Coat::Cord));
    }
    parts.push(drum(0.31, 0.03, 14, [butt[0], 0.84, butt[2]], Coat::Water));
    for (x, z) in [(-9.7, -6.95), (6.0, -6.95)] {
        parts.push(cut_round(
            &[
                (0.0, 0.1),
                (0.24, 0.1),
                (0.30, 0.52),
                (0.25, 0.52),
                (0.0, 0.46),
            ],
            12,
            [x, 0.0, z],
            Coat::Tile,
        ));
        for i in 0..2 {
            let at = [
                x + 0.10 * jitter(i, 3),
                0.68 + 0.24 * i as f32,
                z + 0.10 * jitter(i, 5),
            ];
            parts.push(boss(
                [0.34 - 0.10 * i as f32, 0.22, 0.32 - 0.09 * i as f32],
                [6, 10],
                at,
                if i == 1 { Coat::PineLight } else { Coat::Pine },
            ));
        }
    }
    parts.extend(bind(plain));
    parts.extend(storehouse([-6.5, 5.2]));
    parts.extend(garden());
    let mut root = nest(root, bind(parts));
    attach(
        &mut root,
        fx::hearth_smoke([PITCH, 8.0, (FRONT + BACK) / 2.0], 0x3AC1_00A7),
    );
    root
}

/// The garden behind the houses: gravel, a maple over a stone lantern, moss,
/// stepping stones to the storehouse, and an earth wall under tiles round it.
fn garden() -> Vec<Generator> {
    let mut parts = vec![slab(
        [13.2, 0.10, 6.7],
        [3.6, KERB + 0.01, 3.55],
        Coat::Gravel,
    )];
    let mut plain = Vec::new();
    for (hair, at, size) in [
        (0.0, [10.12, 3.45], [0.24, 7.2]),
        (0.003, [3.35, 7.0], [13.7, 0.24]),
        (0.0, [-10.12, 1.2], [0.24, 3.0]),
    ] {
        let [x, z] = at;
        let [wide, deep] = size;
        parts.push(firm(slab([wide, 1.55, deep], [x, 0.85, z], Coat::Earth)));
        for (y, more, coat) in [
            (1.66, 0.40, Coat::Tile),
            (1.75, 0.20, Coat::Mortar),
            (1.83, 0.04, Coat::Rib),
        ] {
            let trim = |v: f32| {
                if v < 1.0 {
                    v + more
                } else {
                    v + 0.008 + 0.05 * more
                }
            };
            plain.push(slab([trim(wide), 0.10, trim(deep)], [x, y + hair, z], coat));
        }
    }
    parts.extend(bind(plain));
    let bough = |on, to, wide| Bough { on, to, wide };
    let maple = Tree::Maple.grown(
        &[
            [0.0, -0.15, 0.0, 0.21],
            [-0.12, 0.75, 0.02, 0.155],
            [0.10, 1.60, 0.0, 0.125],
            [0.10, 2.60, 0.05, 0.09],
            [0.26, 3.50, 0.0, 0.045],
        ],
        &[
            bough(1, [-1.55, 1.75, 0.30], 1.88),
            bough(2, [1.60, 2.20, 0.10], 2.05),
            bough(3, [-0.95, 2.95, -0.35], 1.95),
            bough(4, [0.45, 3.75, 0.10], 2.00),
        ],
        33,
    );
    parts.extend(set(maple, [7.2, KERB, 3.9], 0.6));
    parts.extend(stone_lantern([4.2, KERB, 4.3], 1.0, Some(1.4)));
    parts.push(rock(
        [6.4, KERB + 0.05, 4.9],
        [1.5, 0.24, 0.95],
        0.4,
        Coat::Moss,
    ));
    parts.push(rock(
        [8.4, KERB + 0.10, 3.0],
        [0.60, 0.55, 0.46],
        1.2,
        Coat::DarkStone,
    ));
    parts.push(rock(
        [5.2, KERB + 0.06, 5.5],
        [0.45, 0.34, 0.38],
        2.0,
        Coat::Granite,
    ));
    for (i, at) in [
        [1.5, 0.7],
        [0.7, 1.4],
        [-0.4, 1.9],
        [-1.5, 2.2],
        [-2.6, 2.5],
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(stepping_stone(at, 0.42, KERB + 0.10, i));
    }
    parts
}
