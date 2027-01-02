//! Dojo - a Feudal-Japan lead (#972). A hall one walks into: white plaster
//! between dark posts under a long indigo roof with tails at its ridge, a
//! porch with an undulating gable over the steps, a drum on the veranda,
//! banners in the wind. Its paper doors slide apart for who comes (#2174);
//! within, daylight through paper on straw mats, benches along the walls
//! for who looks on, and the one who teaches there.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::indoors::{Joinery, OVER, burning, joists, keeper};
use crate::items::util::{
    bind, carried, cut_round, drum, firm, footing, hoop, limb, nest, quat_y, slab, tipped, upright,
};
use crate::making::bind_tight;
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::garden::{lantern_of, paper_lantern, rock};
use super::joinery::{
    Mon, SIDES, around, banner, bracket, screen, set, sliding_leaf, timber_frame,
};
use super::roofs::{Crest, Ends, Roof, bar, cusped_gable};

pub struct Dojo;

impl CatalogueEntry for Dojo {
    fn slug(&self) -> &'static str {
        "dojo"
    }
    fn name(&self) -> &'static str {
        "Dojo"
    }
    fn description(&self) -> &'static str {
        "Open training hall under a long indigo roof, an undulating gable over its steps, banners beside."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 32.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the walls' sides, the floor, the walls' heads.
const HALF: [f32; 2] = [5.1, 3.2];
const FLOOR: f32 = 0.72;
const HEAD: f32 = 3.42;
/// The underside of the ceiling's boards, and the lintel of the way in.
const CEILING: f32 = 3.30;
const LINTEL: f32 = 2.86;
/// The veranda's half sides, and half the way in between two posts.
const PORCH: [f32; 2] = [6.0, 4.05];
const DOOR: f32 = 1.02;

/// The walls, solid, open at the front's middle.
fn walls() -> Vec<Generator> {
    let [w, d] = HALF;
    let high = HEAD + 0.1 - FLOOR;
    let y = FLOOR + high / 2.0;
    let mut parts = vec![
        firm(slab([2.0 * w, high, 0.16], [0.0, y, d], Coat::Plaster)),
        slab(
            [2.0 * w + 0.03, 0.95, 0.20],
            [0.0, FLOOR + 0.475, d],
            Coat::CedarStaves(0.2),
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.16, high, 2.0 * d],
            [e * w, y, 0.0],
            Coat::Plaster,
        )));
        parts.push(slab(
            [0.20, 0.95, 2.0 * d + 0.03],
            [e * w, FLOOR + 0.475, 0.0],
            Coat::CedarStaves(0.2),
        ));
        let wide = w - DOOR;
        parts.push(firm(slab(
            [wide, high, 0.12],
            [e * (DOOR + wide / 2.0), y, -d + 0.02],
            Coat::Plaster,
        )));
    }
    parts.push(slab(
        [2.0 * DOOR, HEAD - LINTEL, 0.10],
        [0.0, (HEAD + LINTEL) / 2.0, -d + 0.02],
        Coat::Plaster,
    ));
    parts
}

/// The paper on the inside of the front: a screen in every bay beside the
/// way in, and two leaves before them that slide apart.
fn paper_front() -> Vec<Generator> {
    let wall = -HALF[1] + 0.08;
    let high = LINTEL - FLOOR - 0.05;
    let mut parts = Vec::new();
    for x in [-4.08, -2.04, 2.04, 4.08] {
        // These do not run: their feet stand in the floor.
        parts.extend(sliding_leaf(
            [1.84, high + 0.04],
            [x, FLOOR - 0.01, wall + 0.027],
            [6, 5],
            0.0,
        ));
    }
    for e in [-1.0, 1.0] {
        // These run in the sill, a hair deep.
        parts.extend(sliding_leaf(
            [DOOR + 0.02, high + 0.01],
            [e * (DOOR + 0.02) / 2.0, FLOOR + 0.02, wall + 0.085],
            [3, 5],
            e * (DOOR - 0.06),
        ));
    }
    // The sill they run on, and the rail over them.
    for y in [FLOOR + 0.008, LINTEL + 0.045] {
        parts.push(slab(
            [4.0 * DOOR + 0.1, if y > 1.0 { 0.12 } else { 0.04 }, 0.10],
            [0.0, y, wall + 0.07],
            Coat::CedarPlain,
        ));
    }
    parts
}

/// What the hall has beside its mats: a ceiling of pale boards on beams, two
/// lanterns that burn by day, benches to look on from, a low chest with a
/// branch in a jar under the scroll, a post wound in straw to strike, and
/// who teaches.
fn hall() -> Vec<Generator> {
    let [w, d] = HALF;
    let mut parts = vec![slab(
        [2.0 * w - 0.16, 0.05, 2.0 * d - 0.16],
        [0.0, CEILING + 0.025, 0.0],
        Coat::Hinoki(0.24),
    )];
    parts.extend(joists(
        [-3.06, -1.02, 1.02, 3.06],
        CEILING,
        [-d + 0.1, d - 0.1],
        [0.15, 0.17],
        Coat::CedarPlain,
    ));
    for x in [-2.04, 2.04] {
        parts.extend(burning(lantern_of(
            Coat::RoomLantern,
            [x, 2.58, 0.15],
            [0.24, 0.56],
            CEILING - 2.58,
            Some(1.9),
        )));
    }
    let joinery = Joinery {
        board: Coat::HinokiPlain.into(),
        leg: Coat::CedarPlain.into(),
        pad: None,
    };
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            joinery.bench(2.20, 3),
            [e * (w - 0.36), FLOOR, 0.45],
            quat_y(e * FRAC_PI_2),
            1.0,
        ));
    }
    let chest = [0.0, FLOOR, d - 0.30];
    let on = |x: f32, y: f32, z: f32| [chest[0] + x, chest[1] + y, chest[2] + z];
    parts.push(firm(slab(
        [1.30, 0.34, 0.34],
        on(0.0, 0.17, 0.0),
        Coat::Black,
    )));
    for y in [0.05, 0.31] {
        parts.push(slab([1.31, 0.025, 0.35], on(0.0, y, 0.0), Coat::Gold));
    }
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.06, 0.0),
            (0.095, 0.08),
            (0.05, 0.18),
            (0.06, 0.21),
            (0.0, 0.21),
        ],
        14,
        on(0.40, 0.34, 0.0),
        Coat::Tile,
    ));
    parts.push(limb(
        &[
            on3(on(0.40, 0.50, 0.0), 0.014),
            on3(on(0.46, 0.78, -0.02), 0.012),
            on3(on(0.34, 1.00, -0.03), 0.010),
            on3(on(0.44, 1.18, -0.02), 0.010),
        ],
        [5, 3],
        Coat::CedarPlain,
    ));
    for [x, y, z] in [
        [0.47, 0.80, -0.05],
        [0.36, 0.96, -0.06],
        [0.43, 1.17, -0.04],
        [0.38, 1.08, 0.0],
    ] {
        parts.push(tipped(
            slab([0.07, 0.07, 0.07], on(x, y, z), Coat::Cherry),
            quat_y(7.0 * x),
        ));
    }
    // Who strikes it stands before it: a post on a foot, straw round its head.
    let post = [-3.60, FLOOR, d - 0.95];
    let at = |y: f32| [post[0], post[1] + y, post[2]];
    parts.push(firm(slab([0.60, 0.07, 0.60], at(0.035), Coat::CedarPlain)));
    parts.push(firm(slab([0.13, 1.36, 0.10], at(0.72), Coat::HinokiPlain)));
    parts.push(drum(0.115, 0.42, 12, at(1.20), Coat::StrawPlain));
    for y in [1.02, 1.20, 1.38] {
        parts.push(drum(0.122, 0.03, 12, at(y), Coat::Cord));
    }
    parts.push(keeper(
        [0.0, FLOOR, 1.30],
        1.6,
        ThemeArchetype::FeudalJapan,
        0xD0_10,
    ));
    parts
}

/// A point with a thickness.
fn on3([x, y, z]: [f32; 3], thick: f32) -> [f32; 4] {
    [x, y, z, thick]
}

/// A drum on its stand, its skin to the front, its foot at the origin.
fn great_drum() -> Vec<Generator> {
    let y = 0.86;
    let mut parts = vec![tipped(
        cut_round(
            &[
                (0.0, -0.36),
                (0.37, -0.36),
                (0.40, -0.30),
                (0.45, -0.12),
                (0.46, 0.0),
                (0.45, 0.12),
                (0.40, 0.30),
                (0.37, 0.36),
                (0.0, 0.36),
            ],
            18,
            [0.0, y, 0.0],
            Coat::Vermilion,
        ),
        upright(),
    )];
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            drum(0.378, 0.02, 18, [0.0, y, e * 0.362], Coat::White),
            upright(),
        ));
        parts.push(tipped(
            hoop([0.375, 0.022], [5, 20], [0.0, y, e * 0.335], Coat::Black),
            upright(),
        ));
    }
    let mut plain = Mon::Leaves.drawn([0.0, y, -0.378], 0.20, Coat::Tile, Coat::White);
    for e in [-1.0, 1.0] {
        plain.push(bar(
            [e * 0.44, 0.0, -0.22],
            [e * 0.36, 1.02, -0.22],
            [0.07, 0.08],
            Coat::Black,
        ));
        plain.push(bar(
            [e * 0.44, 0.0, 0.22],
            [e * 0.36, 1.02, 0.22],
            [0.07, 0.08],
            Coat::Black,
        ));
        plain.push(slab(
            [0.09, 0.09, 0.62],
            [e * 0.44, 0.045, 0.0],
            Coat::Black,
        ));
        plain.push(slab(
            [0.12, 0.06, 0.12],
            [e * 0.355, 1.04, -0.22],
            Coat::Gold,
        ));
    }
    for z in [-0.22, 0.22] {
        plain.push(slab([0.86, 0.07, 0.065], [0.0, 0.34, z], Coat::Black));
    }
    parts.extend(bind(plain));
    parts
}

fn build_tree() -> Generator {
    let [w, d] = HALF;
    let root = firm(slab([11.3, 0.34, 7.5], [0.0, 0.05, 0.0], Coat::Granite));
    let mut parts = vec![footing(11.2, 7.4, [0.0, 0.0], 8.0)];
    let mut plain = Vec::new();
    // The floor inside and the veranda round it.
    parts.push(firm(slab(
        [2.0 * PORCH[0], 0.12, 2.0 * PORCH[1]],
        [0.0, FLOOR - 0.06, 0.0],
        Coat::Hinoki(0.19),
    )));
    for (turn, across) in SIDES {
        let [pw, pd] = if across { [PORCH[1], PORCH[0]] } else { PORCH };
        let count = if across { 5 } else { 7 };
        for i in 0..count - 1 {
            let x = (pw - 0.12) * (2.0 * i as f32 / (count - 1) as f32 - 1.0);
            let high = FLOOR - 0.12;
            let at = around(turn, [x * 0.998, high / 2.0, -pd + 0.14]);
            plain.push(slab([0.14, high, 0.14], at, Coat::CedarPlain));
        }
        let hair = if across { 0.004 } else { 0.0 };
        plain.push(bar(
            around(turn, [-pw - 0.03, FLOOR - 0.11 + hair, -pd]),
            around(turn, [pw + 0.03, FLOOR - 0.11 + hair, -pd]),
            [0.07, 0.17],
            Coat::CedarPlain,
        ));
    }
    parts.extend(walls());
    parts.extend(paper_front());
    parts.extend(hall());
    plain.extend(timber_frame(
        HALF,
        [FLOOR, HEAD + 0.05],
        [6, 5],
        &[2.80, HEAD - 0.06],
        0.17,
        Coat::CedarPlain,
    ));
    // Paper screens in the front's four bays, and in the sides.
    for x in [-4.08, -2.04, 2.04, 4.08] {
        parts.extend(set(
            screen([1.86, 1.98], 2, [3, 6], Coat::CedarPlain),
            [x, FLOOR, -d - 0.055],
            0.0,
        ));
    }
    for (e, turn) in [(-1.0, FRAC_PI_2), (1.0, -FRAC_PI_2)] {
        for z in [-0.8, 0.8] {
            parts.extend(set(
                screen([1.42, 0.98], 2, [3, 3], Coat::CedarPlain),
                [e * (w + 0.10), 1.76, z],
                turn,
            ));
        }
    }
    for x in [-3.06, 0.0, 3.06] {
        parts.extend(set(
            screen([1.66, 0.98], 2, [3, 3], Coat::CedarPlain),
            [x * 0.667, 1.76, d + 0.10],
            PI,
        ));
    }
    // Brackets under the eaves, on the posts of the front and the back.
    let one = bind(bracket(0.62, Coat::CedarPlain, Coat::White));
    for i in 0..6 {
        let x = w * (2.0 * i as f32 / 5.0 - 1.0);
        plain.extend(set(one.clone(), [x, HEAD - 0.50, -d - 0.066], 0.0));
        plain.extend(set(one.clone(), [x, HEAD - 0.50, d + 0.066], PI));
    }
    // Inside: mats, a scroll with the moon on it, a rack of wooden swords.
    for i in 0..6 {
        let x = -3.4 + 2.72 * (i % 3) as f32 * 1.25;
        let z = -1.35 + 2.4 * (i / 3) as f32;
        plain.push(slab(
            [3.2, 0.045, 2.2],
            [x, FLOOR + 0.012, z],
            Coat::OldBamboo,
        ));
        for f in [-1.0, 1.0] {
            plain.push(slab(
                [3.21, 0.05, 0.09],
                [x, FLOOR + 0.0125, z + f * 1.06],
                Coat::Tile,
            ));
        }
    }
    let back = d - 0.09;
    plain.push(slab(
        [1.10, 1.75, 0.03],
        [0.0, 2.10, back - 0.02],
        Coat::Tile,
    ));
    plain.push(slab(
        [0.86, 1.45, 0.03],
        [0.0, 2.10, back - 0.036],
        Coat::White,
    ));
    plain.extend(Mon::Moon.drawn(
        [0.0, 2.30, back - 0.056],
        0.33,
        Coat::Vermilion,
        Coat::White,
    ));
    for y in [1.22, 2.98] {
        plain.push(slab([1.24, 0.06, 0.06], [0.0, y, back - 0.03], Coat::Black));
    }
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.08, 1.35, 0.10],
            [2.7 + e * 0.62, FLOOR + 0.68, back - 0.08],
            Coat::CedarPlain,
        ));
    }
    for k in 0..4 {
        let y = FLOOR + 0.35 + 0.27 * k as f32;
        plain.push(bar(
            [1.86, y, back - 0.17],
            [3.54, y + 0.035, back - 0.17],
            [0.03, 0.05],
            Coat::HinokiPlain,
        ));
        plain.push(slab(
            [0.03, 0.08, 0.075],
            [2.30, y + 0.01, back - 0.17],
            Coat::Black,
        ));
    }
    // The steps and the porch over them.
    for (k, z) in [-4.98_f32, -4.55].into_iter().enumerate() {
        let top = 0.25 + 0.24 * k as f32;
        parts.push(firm(slab(
            [3.2 - 0.14 * k as f32, top + 0.2, 0.50],
            [0.0, top / 2.0 - 0.1, z],
            Coat::Granite,
        )));
    }
    for e in [-1.0, 1.0] {
        let x = e * 1.88;
        parts.push(firm(drum(
            0.15,
            2.72,
            14,
            [x, 0.12 + 1.36, -5.42],
            Coat::CedarPlain,
        )));
        parts.push(drum(0.24, 0.26, 12, [x, 0.09, -5.42], Coat::Stone));
        parts.push(drum(0.165, 0.10, 14, [x, 2.42, -5.42], Coat::Gold));
        plain.push(bar(
            [x, 2.62, -5.42],
            [x, 2.62, -3.2],
            [0.17, 0.22],
            Coat::CedarPlain,
        ));
        plain.push(slab([0.12, 0.17, 0.10], [x, 2.62, -5.60], Coat::White));
    }
    plain.push(slab(
        [4.5, 0.26, 0.20],
        [0.0, 2.72, -5.42],
        Coat::CedarPlain,
    ));
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.04, 0.17, 0.13],
            [e * 2.26, 2.72, -5.42],
            Coat::White,
        ));
    }
    // Two lanterns from the porch's beam; one lights the way for both.
    for (x, over) in [(-1.15, Some(1.9)), (1.15, None)] {
        parts.extend(paper_lantern([x, 2.16, -5.42], [0.18, 0.44], 0.46, over));
    }
    let porch = bind(cusped_gable(
        [0.0, 2.98, -5.88],
        [2.62, 2.75, 0.92],
        Coat::Vermilion,
    ));
    // The porch's roof falls as one.
    let mut porch = porch.into_iter();
    if let Some(first) = porch.next() {
        parts.push(nest(first, porch.collect()));
    }
    parts.extend(bind(plain));
    parts.extend(set(great_drum(), [4.3, FLOOR, -3.62], 0.18));
    parts.push(
        Roof {
            straight: 0.50,
            lift: 0.78,
            reach: 3.6,
            frame: Coat::CedarPlain,
            crest: Crest::Tail(Coat::Tile),
            ..Roof::tiled([6.95, 4.95], 3.72, Ends::Gablet(2.35, 0.62), 1.70)
        }
        .on([0.0, HEAD, 0.0]),
    );
    // Banners by the way in, each in a stone.
    for (x, cloth, crest) in [
        (-3.35, Coat::Indigo, Mon::Wave),
        (3.0, Coat::Undyed, Mon::Leaves),
    ] {
        parts.extend(banner([x, 0.0, -6.25], 4.9, [0.78, 3.0], cloth, crest));
        parts.push(rock([x, 0.08, -6.25], [0.30, 0.22, 0.28], x, Coat::Granite));
    }
    // Shoes left at the step.
    let mut shoes = Vec::new();
    for (i, x) in [-0.95, -0.80, 0.72, 0.87].into_iter().enumerate() {
        shoes.push(slab(
            [0.085, 0.03 + 0.001 * i as f32, 0.24],
            [x, 0.505, -4.60],
            Coat::StrawPlain,
        ));
    }
    parts.extend(bind(shoes));
    parts.push(limb(
        &[
            [-5.35, FLOOR - 0.02, -3.75, 0.025],
            [-5.22, 2.15, -3.32, 0.022],
        ],
        [6, 2],
        Coat::HinokiPlain,
    ));
    nest(root, bind_tight(parts))
}
