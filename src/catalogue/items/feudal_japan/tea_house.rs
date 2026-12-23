//! Tea house - a Feudal-Japan lead (#972). Small and lopsided on purpose: an
//! earth-walled room with a round window under a deep straw roof, a lower
//! porch of bark leaning on it, and stepping stones past a water basin to
//! the crawl door.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    attach, bind, cut_round, disc, firm, footing, hoop, limb, nest, prim, quat_x, slab, tipped,
    upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::{Tree, cane, iris, rock, stepping_stone, stone_lantern};
use super::joinery::{screen, set, timber_frame};
use super::roofs::{Crest, Ends, Roof, Skin, bar};

pub struct TeaHouse;

impl CatalogueEntry for TeaHouse {
    fn slug(&self) -> &'static str {
        "tea_house"
    }
    fn name(&self) -> &'static str {
        "Tea House"
    }
    fn description(&self) -> &'static str {
        "Lopsided earth-walled tea room: round window, deep straw roof, stepping stones past a basin."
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
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The room: its middle on X and Z, its half sides, its floor and its wall's
/// top.
const ROOM: [f32; 2] = [-0.75, 0.35];
const HALF: [f32; 2] = [2.05, 1.75];
const FLOOR: f32 = 0.52;
const HEAD: f32 = 2.98;
/// The round window: its middle on the front wall and its radius.
const MOON: [f32; 3] = [-1.62, 1.66, 0.74];

fn build_tree() -> Generator {
    let front = ROOM[1] - HALF[1];
    let root = firm(slab([5.5, 0.26, 4.3], [0.0, 0.10, 0.35], Coat::Granite));
    let mut parts = vec![footing(5.5, 4.2, [0.0, 0.35], 6.0)];
    let mut plain = Vec::new();
    // The room, solid, of straw-flecked ochre earth on a course of stones.
    let high = HEAD + 0.2 - FLOOR;
    parts.push(firm(slab(
        [2.0 * HALF[0], high, 2.0 * HALF[1]],
        [ROOM[0], FLOOR + high / 2.0, ROOM[1]],
        Coat::Earth,
    )));
    plain.push(slab(
        [2.0 * HALF[0] - 0.13, FLOOR - 0.15, 2.0 * HALF[1] - 0.12],
        [ROOM[0], 0.35, ROOM[1]],
        Coat::DarkStone,
    ));
    let frame = timber_frame(
        HALF,
        [0.22, HEAD + 0.1],
        [2, 3],
        &[FLOOR + 0.04, HEAD],
        0.115,
        Coat::SilverPlain,
    );
    plain.extend(set(frame, [ROOM[0], 0.0, ROOM[1]], 0.0));
    // The round window: paper in a ring of bent wood, thin bars and one
    // crooked branch across it.
    let [mx, my, r] = MOON;
    parts.push(disc(
        r - 0.02,
        0.05,
        28,
        [mx, my, front - 0.015],
        Coat::Paper,
    ));
    parts.push(tipped(
        hoop(
            [r, 0.052],
            [6, 30],
            [mx, my, front - 0.02],
            Coat::CedarPlain,
        ),
        upright(),
    ));
    for k in 0..7 {
        let x = r * (k as f32 / 3.0 - 1.0) * 0.82;
        let up = (r * r - x * x).sqrt() - 0.02;
        plain.push(bar(
            [mx + x, my - up, front - 0.048],
            [mx + x, my + up, front - 0.048],
            [0.020, 0.020],
            Coat::CedarPlain,
        ));
    }
    for y in [-0.30, 0.22] {
        let out = (r * r - y * y).sqrt() - 0.02;
        plain.push(bar(
            [mx - out, my + y, front - 0.053],
            [mx + out, my + y, front - 0.053],
            [0.022, 0.022],
            Coat::CedarPlain,
        ));
    }
    // The crawl door: a low board that slides, on its rails.
    let door = 0.42;
    plain.push(slab(
        [0.74, 0.80, 0.05],
        [door, FLOOR + 0.46, front - 0.045],
        Coat::HinokiPlain,
    ));
    for x in [-0.24, 0.0, 0.24] {
        plain.push(slab(
            [0.035, 0.78, 0.03],
            [door + x, FLOOR + 0.46, front - 0.075],
            Coat::CedarPlain,
        ));
    }
    for y in [0.02, 0.90] {
        plain.push(slab(
            [1.30, 0.06, 0.11],
            [door - 0.12, FLOOR + y, front - 0.05],
            Coat::CedarPlain,
        ));
    }
    // Windows in the back and the left side.
    let pane = screen([1.5, 0.95], 2, [3, 4], Coat::CedarPlain);
    parts.extend(set(
        pane.clone(),
        [-0.75, 1.35, ROOM[1] + HALF[1] + 0.02],
        PI,
    ));
    parts.extend(set(pane, [ROOM[0] - HALF[0] - 0.02, 1.35, 0.35], FRAC_PI_2));
    // The porch on the right: a board floor, one crooked post, paper behind.
    let porch = 2.02;
    parts.push(firm(slab(
        [1.44, 0.10, 3.1],
        [porch, FLOOR - 0.07, 0.42],
        Coat::Silver(0.18),
    )));
    for (x, z) in [(1.42, -1.0), (2.66, -1.0), (2.66, 1.85), (2.66, 0.45)] {
        plain.push(slab(
            [0.12, FLOOR - 0.12, 0.12],
            [x, (FLOOR - 0.12) / 2.0 + 0.12, z],
            Coat::SilverPlain,
        ));
    }
    parts.extend(set(
        screen([1.35, 1.72], 2, [3, 6], Coat::CedarPlain),
        [porch - 0.06, FLOOR - 0.03, 1.05],
        0.0,
    ));
    parts.push(firm(slab(
        [1.38, 1.9, 0.86],
        [porch - 0.06, FLOOR + 0.85, 1.52],
        Coat::Earth,
    )));
    parts.push(limb(
        &[
            [2.62, FLOOR - 0.05, -1.02, 0.078],
            [2.55, 1.02, -1.06, 0.068],
            [2.66, 1.55, -0.99, 0.074],
            [2.60, 2.22, -1.02, 0.062],
        ],
        [8, 3],
        Coat::SilverPlain,
    ));
    plain.push(bar(
        [1.25, 2.20, -1.02],
        [2.95, 2.13, -1.02],
        [0.10, 0.11],
        Coat::SilverPlain,
    ));
    plain.push(bar(
        [2.62, 2.13, -1.25],
        [2.62, 2.13, 2.15],
        [0.10, 0.105],
        Coat::SilverPlain,
    ));
    // Its roof of bark, sloping away from the room, held down by canes.
    let (inner, outer) = ([1.20_f32, 2.62], [3.15_f32, 2.06]);
    for (z0, z1) in [(-1.42, 0.46), (0.47, 2.28)] {
        let long = z1 - z0;
        let run = (outer[0] - inner[0]).hypot(outer[1] - inner[1]);
        let lean = (inner[1] - outer[1]).atan2(outer[0] - inner[0]);
        let at = [
            (inner[0] + outer[0]) / 2.0,
            (inner[1] + outer[1]) / 2.0 + 0.08,
            (z0 + z1) / 2.0,
        ];
        parts.push(prim(
            crate::catalogue::items::util::cuboid_tapered(
                [run, 0.09, long],
                0.0,
                Coat::Cypress.into(),
            ),
            at,
            crate::catalogue::items::util::quat_z(-lean),
        ));
    }
    for k in 0..4 {
        let t = 0.10 + 0.27 * k as f32;
        let x = inner[0] + (outer[0] - inner[0]) * t;
        let y = inner[1] + (outer[1] - inner[1]) * t + 0.15;
        plain.push(bar(
            [x, y, -1.50],
            [x, y, 2.36],
            [0.05, 0.05],
            Coat::OldBamboo,
        ));
    }
    for z in [-1.36, 0.0, 1.2, 2.22] {
        plain.push(bar(
            [inner[0], inner[1] + 0.185, z],
            [outer[0] + 0.05, outer[1] + 0.17, z],
            [0.05, 0.05],
            Coat::OldBamboo,
        ));
        plain.push(bar(
            [inner[0], inner[1] - 0.03, z],
            [outer[0] - 0.04, outer[1] - 0.02, z],
            [0.07, 0.08],
            Coat::SilverPlain,
        ));
    }
    parts.extend(bind(plain));
    // The straw roof, deep over the walls.
    parts.push(
        Roof {
            half: [2.85, 2.55],
            run: 2.55,
            rise: 2.15,
            straight: 0.80,
            ends: Ends::Gablet(1.35, 0.36),
            lift: 0.30,
            reach: 1.9,
            over: 0.75,
            skin: Skin::Straw,
            frame: Coat::SilverPlain,
            tips: Coat::Earth,
            crest: Crest::None,
        }
        .on([ROOM[0], HEAD, ROOM[1]]),
    );
    // Stones to step on, from the garden to the door.
    let path = [
        ([1.70, -3.05], 0.36),
        ([1.02, -2.88], 0.32),
        ([0.42, -2.52], 0.35),
        ([0.78, -2.05], 0.30),
    ];
    for (i, (at, r)) in path.into_iter().enumerate() {
        parts.push(stepping_stone(at, r, 0.14 + 0.03 * i as f32, i));
    }
    parts.push(firm(tipped(
        cut_round(
            &[
                (0.0, 0.0),
                (0.42, 0.0),
                (0.44, 0.30),
                (0.40, 0.36),
                (0.0, 0.36),
            ],
            9,
            [door, 0.0, front - 0.36],
            Coat::Granite,
        ),
        quat_x(0.0),
    )));
    // The basin, its spout and its ladle.
    let basin = [1.95, -1.98];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.32, 0.0),
            (0.40, 0.22),
            (0.37, 0.50),
            (0.27, 0.52),
            (0.24, 0.40),
            (0.0, 0.38),
        ],
        11,
        [basin[0], 0.0, basin[1]],
        Coat::Granite,
    )));
    let mut water = cut_round(
        &[(0.0, 0.40), (0.25, 0.40), (0.25, 0.468), (0.0, 0.468)],
        14,
        [basin[0], 0.0, basin[1]],
        Coat::Water,
    );
    water.audio = fx::water_basin();
    parts.push(water);
    parts.push(cane(
        [2.66, 0.0, -1.74],
        0.96,
        0.05,
        [0.0, 0.0],
        Coat::Bamboo,
    ));
    parts.push(cane(
        [2.80, 0.80, -1.69],
        0.82,
        0.042,
        [1.72, TAU / 2.0 + 0.36],
        Coat::Bamboo,
    ));
    parts.push(limb(
        &[
            [2.02, 0.70, -1.96, 0.014],
            [1.98, 0.60, -1.97, 0.016],
            [1.97, 0.46, -1.97, 0.020],
        ],
        [6, 2],
        Coat::Ripple,
    ));
    parts.extend(bind(vec![
        bar(
            [1.62, 0.545, -2.20],
            [2.18, 0.550, -2.02],
            [0.022, 0.022],
            Coat::HinokiPlain,
        ),
        slab([0.10, 0.085, 0.10], [1.60, 0.545, -2.21], Coat::HinokiPlain),
    ]));
    // A small lantern lights the stones.
    parts.extend(stone_lantern([-0.55, 0.0, -2.35], 0.72, Some(1.0)));
    parts.push(rock(
        [-0.98, 0.05, -2.10],
        [0.34, 0.24, 0.26],
        0.5,
        Coat::DarkStone,
    ));
    parts.push(rock(
        [-0.16, 0.0, -2.02],
        [0.36, 0.14, 0.24],
        1.1,
        Coat::Moss,
    ));
    parts.push(rock(
        [2.42, 0.02, -2.32],
        [0.30, 0.22, 0.24],
        2.0,
        Coat::Moss,
    ));
    parts.extend(iris([2.72, 0.05, -2.08], 0.74, 2, 3));
    // An autumn maple over the roof's left shoulder.
    parts.extend(Tree::Maple.planted([-3.12, 0.0, 2.35], 2.2, 1.25, 6));
    let mut root = nest(root, parts);
    attach(
        &mut root,
        fx::incense_wisp([porch, FLOOR + 0.25, 0.30], 0x7EA0_CE11),
    );
    root
}
