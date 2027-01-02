//! Dumpling house - a Feudal-Japan town house one walks into (#2174): red
//! earth walls and dark cedar under two storeys of tile. Its paper doors
//! slide apart behind a dyed cloth; within, an earthen floor with a clay
//! stove and a counter, then a step up onto straw mats and a sunken hearth
//! to sit round. The screens at the back open onto a small garden.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::fx::fire::{Blaze, Fire};
use crate::items::indoors::{
    Joinery, OVER, Opening, Wall, burning, joists, keeper, pane, row, stoop,
};
use crate::items::util::{
    attach, bind, boss, carried, cut_round, cylinder_tapered, drum, firm, footing, id_quat, jitter,
    nest, plus, prim, quat_x, quat_y, quat_z, seat, slab, tipped, turning, turns, windblown,
    window_card,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::fx;
use super::garden::{Bough, Tree, lantern_of, paper_lantern, rock};
use super::joinery::{Mon, lattice, screen, set, sliding_leaf, split_cloth};
use super::roofs::{Crest, Ends, Roof, Skin, bar};

/// Half the house's width, where its front and its back stand, how thick its
/// walls are.
const SIDE: f32 = 4.10;
const FRONT: f32 = -3.90;
const BACK: f32 = 1.90;
const THICK: f32 = 0.16;
/// The earthen floor, the mats, the underside of the ceiling, the plate of
/// the loft.
const FLOOR: f32 = 0.18;
const MATS: f32 = 0.60;
const CEILING: f32 = 3.00;
const PLATE: f32 = 4.78;
/// The raised floor: from here to the +X wall, and from here to the back.
const RAISED: [f32; 2] = [-0.75, -1.90];
/// The pit in it that the hearth stands in: its middle and its half sides.
const PIT: [f32; 2] = [1.55, -0.10];
const PIT_HALF: [f32; 2] = [0.98, 0.86];

/// What is cut out of the walls.
const DOOR: Opening = Opening::door(-0.35, 1.76, 2.14);
const KITCHEN: Opening = Opening::window(-2.95, 1.60, [0.72, 2.14]);
const SHOP: Opening = Opening::window(2.60, 2.30, [0.72, 2.14]);
const GARDEN: Opening = Opening::window(-1.60, 3.32, [MATS - FLOOR - 0.01, 2.44]);

pub struct DumplingHouse;

impl CatalogueEntry for DumplingHouse {
    fn slug(&self) -> &'static str {
        "dumpling_house"
    }
    fn name(&self) -> &'static str {
        "Dumpling House"
    }
    fn description(&self) -> &'static str {
        "Walk in: paper doors slide apart, a hearth to sit round on straw mats, and a little garden behind."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::FEUDAL_BAND
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.8,
            min_spawn_dist: 24.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The middle of the house from front to back, and half of that.
const MIDDLE: f32 = (FRONT + BACK) / 2.0;
const DEEP: f32 = (BACK - FRONT) / 2.0;

/// The four walls of red earth, ochre within, and the posts and beams that
/// stand out of them.
fn walls() -> Vec<Generator> {
    let wood = Coat::CedarPlain;
    let tall = CEILING - FLOOR + 0.10;
    let foot = FLOOR - 0.03;
    let wall = |wide: f32, openings: &[Opening]| {
        let inside = if openings.is_empty() {
            Coat::Earth
        } else {
            Coat::EarthPlain
        };
        Wall {
            wide,
            tall,
            thick: THICK,
            openings,
        }
        .of(Coat::RedEarth, inside)
    };
    let mut plain = Vec::new();

    let mut front = wall(2.0 * SIDE, &[KITCHEN, DOOR, SHOP]);
    for (hole, pitch) in [(&KITCHEN, 0.16), (&SHOP, 0.21)] {
        let [wide, high] = hole.size();
        plain.extend(set(
            lattice([wide + 0.06, high], pitch, wood),
            [hole.x, foot + hole.sill, FRONT - 0.02],
            0.0,
        ));
        // Glass behind the bars.
        front.push(pane(
            [hole.x, hole.sill + high / 2.0, THICK / 2.0],
            [wide - 0.02, high - 0.02],
            window_card([0.30, 0.22, 0.15], 1, 1, 0.03, 0.0),
        ));
        front.push(slab(
            [wide + 0.20, hole.sill - 0.06, 0.06],
            [hole.x, hole.sill / 2.0 - 0.01, -0.025],
            Coat::Namako,
        ));
        plain.push(slab(
            [wide + 0.20, 0.08, 0.30],
            [hole.x, foot + hole.sill - 0.03, FRONT - 0.01],
            wood,
        ));
    }
    let mut parts = carried(front, [0.0, foot, FRONT], id_quat(), 1.0);
    let back = wall(2.0 * SIDE, &[GARDEN]);
    parts.extend(carried(back, [0.0, foot, BACK], quat_y(PI), 1.0));
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            wall(2.0 * (DEEP - THICK) + 0.02, &[]),
            [e * SIDE, foot, MIDDLE],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }

    // Posts from the kerb to the loft's plate, and a beam over the openings.
    for (x, top) in [
        (-SIDE + 0.06, PLATE),
        (-1.36, CEILING),
        (0.66, CEILING),
        (SIDE - 0.06, PLATE),
    ] {
        for (z, out) in [(FRONT, -1.0), (BACK, 1.0)] {
            if out > 0.0 && top < PLATE {
                continue;
            }
            plain.push(slab(
                [0.19, top - 0.10, 0.19],
                [x, top / 2.0 + 0.05, z + out * 0.03],
                wood,
            ));
        }
    }
    let over = foot + DOOR.head + 0.09;
    plain.push(slab(
        [2.0 * SIDE - 0.02, 0.18, THICK + 0.16],
        [0.0, over, FRONT + THICK / 2.0 - 0.005],
        wood,
    ));
    plain.push(slab(
        [2.0 * SIDE - 0.02, 0.18, THICK + 0.14],
        [0.0, foot + GARDEN.head + 0.085, BACK - THICK / 2.0 + 0.005],
        wood,
    ));
    // The door's sill and its two tracks.
    plain.push(slab(
        [DOOR.wide + 0.2, 0.045, 0.30],
        [DOOR.x, FLOOR + 0.005, FRONT + THICK / 2.0 + 0.04],
        wood,
    ));
    parts.extend(bind(plain));
    parts
}

/// The paper doors: two at the street that part along the wall, and the four
/// screens to the garden, of which the middle ones slide before the others.
fn doors() -> Vec<Generator> {
    let wide = DOOR.wide / 2.0 + 0.02;
    let high = DOOR.head - 0.07;
    let track = FRONT + THICK + 0.055;
    let mut parts: Vec<Generator> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|e| {
            sliding_leaf(
                [wide, high],
                [DOOR.x + e * wide / 2.0, FLOOR + 0.03, track],
                [3, 5],
                e * (wide - 0.07),
            )
        })
        .collect();
    let wide = GARDEN.wide / 4.0;
    let high = GARDEN.head - GARDEN.sill - 0.05;
    for (x, track, by) in [
        (-1.5, 0.065, 0.0),
        (1.5, 0.065, 0.0),
        (-0.5, 0.125, -1.0),
        (0.5, 0.125, 1.0),
    ] {
        parts.extend(sliding_leaf(
            [wide + 0.02, high],
            [-GARDEN.x + x * wide, MATS + 0.005, BACK - track],
            [3, 5],
            by * (wide - 0.06),
        ));
    }
    parts
}

/// The raised floor round its pit, laid with mats, and the stone that is the
/// step to it.
fn raised() -> Vec<Generator> {
    let [x0, z0] = RAISED;
    let [x1, z1] = [SIDE - THICK, BACK - THICK];
    let [px, pz] = PIT;
    let [hx, hz] = PIT_HALF;
    let mut parts = Vec::new();
    let mut plain = Vec::new();
    for [a0, a1, b0, b1] in [
        [x0, x1, z0, pz - hz],
        [x0, x1, pz + hz, z1],
        [x0, px - hx, pz - hz, pz + hz],
        [px + hx, x1, pz - hz, pz + hz],
    ] {
        let [wide, deep] = [a1 - a0, b1 - b0];
        let at = [(a0 + a1) / 2.0, 0.0, (b0 + b1) / 2.0];
        parts.push(firm(slab(
            [wide, MATS - 0.03 - FLOOR + 0.05, deep],
            plus(at, [0.0, (MATS - 0.03 + FLOOR - 0.05) / 2.0, 0.0]),
            Coat::HinokiPlain,
        )));
        // Mats, two to a strip where it is long, their cloth edges along them.
        let across = deep > wide;
        let long = wide.max(deep);
        let count = (long / 1.9).round().max(1.0) as usize;
        for i in 0..count {
            let each = long / count as f32;
            let mid = each * (i as f32 + 0.5) - long / 2.0;
            let (size, off) = if across {
                ([wide, 0.035, each], [0.0, 0.0, mid])
            } else {
                ([each, 0.035, deep], [mid, 0.0, 0.0])
            };
            let on = plus(plus(at, [0.0, MATS - 0.0175, 0.0]), off);
            parts.push(slab(
                [size[0] - 0.012, size[1], size[2] - 0.012],
                on,
                if across { Coat::MatAcross } else { Coat::Mat },
            ));
            for e in [-1.0, 1.0] {
                let (edge, off) = if across {
                    (
                        [0.035, 0.037, each - 0.014],
                        [e * (wide / 2.0 - 0.026), 0.0, 0.0],
                    )
                } else {
                    (
                        [each - 0.014, 0.037, 0.035],
                        [0.0, 0.0, e * (deep / 2.0 - 0.026)],
                    )
                };
                plain.push(slab(edge, plus(on, off), Coat::Tile));
            }
        }
    }
    // A sill of cedar along the front edge, and the step.
    plain.push(slab(
        [x1 - x0, 0.14, 0.09],
        [(x0 + x1) / 2.0, MATS - 0.066, z0 - 0.02],
        Coat::CedarPlain,
    ));
    parts.push(firm(slab(
        [1.30, 0.24, 0.48],
        [-0.02, FLOOR + 0.09, z0 - 0.30],
        Coat::Granite,
    )));
    parts.extend(bind(plain));
    parts
}

/// The hearth in the pit: a table of cedar round a bed of sand, charcoal
/// burning on it, a kettle on its hook, cushions on the edge.
fn hearth() -> Vec<Generator> {
    let [x, z] = PIT;
    let top = MATS + 0.24;
    let [hx, hz] = PIT_HALF;
    let mut parts = vec![
        // No deeper than one can step out of.
        firm(slab(
            [2.0 * hx + 0.1, 0.12, 2.0 * hz + 0.1],
            [x, MATS - 0.36 - 0.06, z],
            Coat::HinokiPlain,
        )),
        firm(slab(
            [1.02, top - FLOOR - 0.04, 0.78],
            [x, (top - 0.04 + FLOOR) / 2.0, z],
            Coat::Earth,
        )),
        slab([0.78, 0.05, 0.54], [x, top - 0.035, z], Coat::Gravel),
    ];
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [1.44, 0.055, 0.34],
            [x, top - 0.01, z + e * 0.43],
            Coat::HinokiPlain,
        ));
        plain.push(slab(
            [0.34, 0.055, 0.53],
            [x + e * 0.55, top - 0.01, z],
            Coat::HinokiPlain,
        ));
    }
    let bed = [x, top - 0.01, z];
    for i in 0..5 {
        let turn = i as f32 * 1.26 + 0.3;
        plain.push(bar(
            plus(bed, [0.05 * turn.cos(), 0.03, 0.05 * turn.sin()]),
            plus(bed, [0.19 * turn.cos(), 0.02, 0.19 * turn.sin()]),
            [0.055, 0.05],
            Coat::Dark,
        ));
    }
    parts.extend(burning(vec![
        Fire::of(Blaze::Campfire, 0.24)
            .smokeless()
            .on(0.10)
            .lit(Lamp::Fire { over: 1.3 })
            .at(plus(bed, [0.0, 0.05, 0.0]), 0xDA60),
    ]));
    // The hook: a cane from the ceiling, a rod in it, a carved fish across.
    plain.extend([
        bar(
            [x, CEILING, z],
            [x, top + 1.02, z],
            [0.065, 0.065],
            Coat::OldBamboo,
        ),
        bar(
            [x, top + 1.05, z],
            [x, top + 0.60, z],
            [0.022, 0.022],
            Coat::Iron,
        ),
    ]);
    // The fish, whose tail stands up.
    for (long, high, dx, dy) in [(0.34, 0.085, 0.04, 0.0), (0.06, 0.17, -0.16, 0.02)] {
        plain.push(slab(
            [long, high, 0.045],
            [x + dx, top + 1.02 + dy, z],
            Coat::CedarPlain,
        ));
    }
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.11, 0.005),
            (0.155, 0.07),
            (0.145, 0.13),
            (0.075, 0.185),
            (0.065, 0.20),
            (0.018, 0.215),
            (0.022, 0.245),
            (0.0, 0.25),
        ],
        16,
        [x, top + 0.33, z],
        Coat::Iron,
    ));
    for e in [-1.0, 1.0] {
        plain.push(bar(
            [x + e * 0.135, top + 0.47, z],
            [x, top + 0.62, z],
            [0.014, 0.014],
            Coat::Iron,
        ));
    }
    plain.push(bar(
        [x + 0.13, top + 0.42, z],
        [x + 0.235, top + 0.52, z],
        [0.032, 0.032],
        Coat::Iron,
    ));
    // Cushions on the edge: two to each long side, one to each short one.
    for (dx, dz, turn, coat) in [
        (-0.46, -hz - 0.24, PI, Coat::Vermilion),
        (0.46, -hz - 0.24, PI, Coat::Rib),
        (-0.46, hz + 0.24, 0.0, Coat::Rib),
        (0.46, hz + 0.24, 0.0, Coat::Vermilion),
        (-hx - 0.24, 0.0, -FRAC_PI_2, Coat::Rib),
        (hx + 0.24, 0.0, FRAC_PI_2, Coat::Vermilion),
    ] {
        let on = [x + dx, MATS, z + dz];
        plain.push(slab([0.50, 0.06, 0.48], plus(on, [0.0, 0.03, 0.0]), coat));
        parts.extend(carried(
            vec![seat([0.0, 0.06, -0.10], 1)],
            on,
            quat_y(turn),
            1.0,
        ));
    }
    // What is eaten there.
    parts.extend(plate([x - 0.46, top + 0.018, z - 0.44], 0.3));
    parts.extend(plate([x + 0.50, top + 0.018, z + 0.44], 2.6));
    for (dx, dz) in [(0.34, -0.45), (-0.38, 0.45), (-0.60, 0.05), (0.61, -0.06)] {
        plain.push(bowl([x + dx, top + 0.018, z + dz]));
    }
    parts.extend(bind(plain));
    parts
}

/// A tea bowl.
fn bowl(foot: [f32; 3]) -> Generator {
    drum(0.042, 0.062, 8, plus(foot, [0.0, 0.031, 0.0]), Coat::Tile)
}

/// The colours of the three dumplings on a stick.
const THREE: [Coat; 3] = [Coat::Blush, Coat::White, Coat::Tea];

/// A plate with two sticks of dumplings on it, turned by `turn`.
fn plate(foot: [f32; 3], turn: f32) -> Vec<Generator> {
    let mut parts = vec![slab([0.30, 0.018, 0.16], [0.0, 0.009, 0.0], Coat::Black)];
    for z in [-0.038, 0.038] {
        parts.push(bar(
            [-0.13, 0.042, z],
            [0.15, 0.042, z],
            [0.008, 0.008],
            Coat::OldBamboo,
        ));
        for (i, coat) in THREE.into_iter().enumerate() {
            parts.push(tipped(
                drum(0.030, 0.050, 8, [-0.09 + 0.062 * i as f32, 0.044, z], coat),
                quat_z(FRAC_PI_2),
            ));
        }
    }
    carried(bind(parts), foot, quat_y(turn), 1.0)
}

/// The kitchen on the earthen floor: the counter, the clay stove with its
/// pots, shelves against the back.
fn kitchen() -> Vec<Generator> {
    let joinery = Joinery {
        board: Coat::CedarStaves(0.16).into(),
        leg: Coat::HinokiPlain.into(),
        pad: None,
    };
    let bar_at = [-2.76, FLOOR, -1.42];
    let mut parts = carried(joinery.counter([2.10, 0.98, 0.58]), bar_at, id_quat(), 1.0);
    let on = plus(bar_at, [0.0, 0.98, 0.0]);
    parts.extend(plate(plus(on, [-0.66, 0.0, -0.06]), 0.2));
    parts.extend(plate(plus(on, [-0.24, 0.0, -0.06]), -0.15));
    let mut plain = vec![
        // Lacquered boxes, one on the other.
        slab(
            [0.30, 0.10, 0.30],
            plus(on, [0.72, 0.05, 0.02]),
            Coat::Vermilion,
        ),
        slab(
            [0.30, 0.10, 0.30],
            plus(on, [0.72, 0.155, 0.02]),
            Coat::Vermilion,
        ),
        slab(
            [0.32, 0.03, 0.32],
            plus(on, [0.72, 0.22, 0.02]),
            Coat::Black,
        ),
        slab(
            [0.306, 0.012, 0.306],
            plus(on, [0.72, 0.104, 0.02]),
            Coat::Gold,
        ),
    ];
    for x in row(3, 0.13) {
        plain.push(bowl(plus(on, [0.26 + x, 0.0, 0.08])));
    }
    // The stove: two fires side by side in one body of clay.
    let wall = -SIDE + THICK;
    let [sx, sz] = [wall + 0.42, 0.62];
    parts.push(firm(slab(
        [0.84, 0.70, 1.76],
        [sx, FLOOR + 0.33, sz],
        Coat::White,
    )));
    plain.push(slab(
        [0.90, 0.07, 1.82],
        [sx, FLOOR + 0.705, sz],
        Coat::DarkStone,
    ));
    for (i, z) in row(2, 0.84).enumerate() {
        let pot = [sx + 0.02, FLOOR + 0.70, sz + z];
        plain.push(drum(
            0.245,
            0.27,
            14,
            plus(pot, [0.0, 0.135, 0.0]),
            Coat::Iron,
        ));
        plain.push(drum(
            0.31,
            0.03,
            14,
            plus(pot, [0.0, 0.075, 0.0]),
            Coat::Iron,
        ));
        parts.push(drum(
            0.265,
            0.05,
            16,
            plus(pot, [0.0, 0.295, 0.0]),
            Coat::HinokiPlain,
        ));
        plain.push(slab(
            [0.06, 0.06, 0.34],
            plus(pot, [0.0, 0.35, 0.0]),
            Coat::HinokiPlain,
        ));
        let mouth = [sx + 0.42, FLOOR + 0.28, sz + z];
        plain.push(slab([0.03, 0.34, 0.38], mouth, Coat::Dark));
        plain.push(slab(
            [0.02, 0.10, 0.28],
            plus(mouth, [0.012, -0.10, 0.0]),
            if i == 0 {
                Coat::Embers
            } else {
                Coat::CypressEdge
            },
        ));
    }
    // Shelves of bowls, jars and a basket against the back wall.
    let deep = 0.34;
    let plainer = Joinery {
        board: Coat::SilverPlain.into(),
        leg: Coat::SilverPlain.into(),
        pad: None,
    };
    let (shelves, tops) = plainer.shelves([1.70, 1.98, deep], 4);
    let foot = [-1.92, FLOOR, BACK - THICK - deep / 2.0];
    parts.extend(carried(shelves, foot, id_quat(), 1.0));
    for (k, y) in tops.into_iter().enumerate() {
        for (i, x) in row(5, 0.30).enumerate() {
            let at = plus(foot, [x, y, 0.03 * jitter(i + 5 * k, 2)]);
            let coat = [Coat::Tile, Coat::Mortar, Coat::DeepRed, Coat::Lattice][(i + k) % 4];
            let [r, high] = if (i + k) % 3 == 0 {
                [0.080, 0.24]
            } else {
                [0.088, 0.11]
            };
            plain.push(drum(r, high, 10, plus(at, [0.0, high / 2.0, 0.0]), coat));
        }
    }
    parts.extend(bind(plain));
    parts
}

/// What else stands in the room: sake casks, the alcove with its scroll and
/// its flowers, a folding screen of gold, and the lanterns.
fn furnishings() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut plain = Vec::new();
    for (z, y) in [(-3.30, 0.0), (-2.72, 0.0), (-3.01, 0.50)] {
        let foot = [SIDE - THICK - 0.34, FLOOR + y, z];
        parts.push(firm(drum(
            0.265,
            0.50,
            14,
            plus(foot, [0.0, 0.25, 0.0]),
            Coat::StrawPlain,
        )));
        parts.push(drum(
            0.272,
            0.20,
            14,
            plus(foot, [0.0, 0.25, 0.0]),
            Coat::White,
        ));
        plain.extend(carried(
            Mon::Wave.drawn([0.0; 3], 0.09, Coat::Tile, Coat::White),
            plus(foot, [-0.275, 0.25, 0.0]),
            quat_y(FRAC_PI_2),
            1.0,
        ));
    }
    // The alcove on the blind wall.
    let wall = SIDE - THICK;
    let z = 0.95;
    plain.extend([
        slab(
            [0.46, 0.10, 1.30],
            [wall - 0.22, MATS + 0.05, z],
            Coat::Black,
        ),
        slab(
            [0.012, 1.46, 0.62],
            [wall - 0.012, MATS + 1.24, z],
            Coat::Tile,
        ),
        slab(
            [0.018, 1.12, 0.48],
            [wall - 0.014, MATS + 1.24, z],
            Coat::Mortar,
        ),
        bar(
            [wall - 0.03, MATS + 0.50, z - 0.37],
            [wall - 0.03, MATS + 0.50, z + 0.37],
            [0.036, 0.036],
            Coat::Black,
        ),
        bar(
            [wall - 0.03, MATS + 1.98, z - 0.35],
            [wall - 0.03, MATS + 1.98, z + 0.35],
            [0.026, 0.026],
            Coat::Black,
        ),
    ]);
    for dz in [-0.68, 0.68] {
        plain.push(slab(
            [0.11, CEILING - MATS, 0.11],
            [wall - 0.42, (CEILING + MATS) / 2.0, z + dz],
            Coat::SilverPlain,
        ));
    }
    plain.extend(carried(
        Mon::Crane.drawn([0.0; 3], 0.17, Coat::Tile, Coat::Mortar),
        [wall - 0.026, MATS + 1.34, z],
        quat_y(FRAC_PI_2),
        1.0,
    ));
    let vase = [wall - 0.24, MATS + 0.10, z + 0.34];
    plain.push(drum(
        0.055,
        0.24,
        8,
        plus(vase, [0.0, 0.12, 0.0]),
        Coat::Lattice,
    ));
    for (i, [dx, dy, dz]) in [[-0.02, 0.56, -0.16], [-0.08, 0.44, 0.10], [0.0, 0.68, 0.03]]
        .into_iter()
        .enumerate()
    {
        plain.push(bar(
            plus(vase, [0.0, 0.22, 0.0]),
            plus(vase, [dx, dy, dz]),
            [0.010, 0.010],
            Coat::Bark,
        ));
        plain.push(drum(
            0.052,
            0.07,
            7,
            plus(vase, [dx, dy, dz]),
            if i == 1 { Coat::White } else { Coat::Blush },
        ));
    }
    // The folding screen that keeps the kitchen from the guests.
    for i in 0..4 {
        let lean = if i % 2 == 0 { 0.34 } else { -0.34 };
        let at = [RAISED[0] + 0.24, MATS, -0.62 + 0.53 * i as f32];
        let mut panel = vec![
            slab([0.56, 1.36, 0.022], [0.0, 0.70, 0.0], Coat::Black),
            slab([0.50, 1.28, 0.028], [0.0, 0.70, 0.0], Coat::GoldLeaf),
        ];
        panel.extend(match i {
            0 => vec![tipped(
                drum(0.15, 0.006, 20, [0.0, 1.04, -0.016], Coat::Vermilion),
                quat_x(FRAC_PI_2),
            )],
            2 => Mon::Crane.drawn([0.0, 0.92, -0.015], 0.18, Coat::White, Coat::GoldLeaf),
            _ => Mon::Wave.drawn([0.0, 0.34, -0.015], 0.20, Coat::Indigo, Coat::GoldLeaf),
        });
        plain.extend(carried(panel, at, quat_y(-FRAC_PI_2 + lean), 1.0));
    }
    // Paper lanterns, which burn by day as well.
    for (at, over) in [
        ([-2.50, 2.22, -2.66], 2.0),
        ([2.35, 2.30, -2.78], 2.1),
        ([3.05, 2.34, 0.15], 1.7),
    ] {
        parts.extend(burning(lantern_of(
            Coat::RoomLantern,
            at,
            [0.19, 0.46],
            CEILING - at[1],
            Some(over),
        )));
    }
    parts.extend(bind(plain));
    parts
}

/// The loft over the room, its barred windows, and the roofs: one over it
/// all, and a long eave before and behind.
fn above() -> Vec<Generator> {
    let wood = Coat::CedarPlain;
    let mut parts = vec![
        firm(slab(
            [2.0 * SIDE, PLATE - CEILING - 0.07, 2.0 * DEEP],
            [0.0, (PLATE + CEILING + 0.07) / 2.0, MIDDLE],
            Coat::RedEarth,
        )),
        slab(
            [2.0 * (SIDE - 0.03), 0.07, 2.0 * (DEEP - 0.03)],
            [0.0, CEILING + 0.035, MIDDLE],
            Coat::CedarBoards(0.24),
        ),
    ];
    parts.extend(joists(
        row(7, 1.14),
        CEILING + 0.005,
        [FRONT + THICK, BACK - THICK],
        [0.11, 0.17],
        wood,
    ));
    let mut plain = Vec::new();
    let foot = CEILING + 1.02;
    let high = PLATE - 0.30 - foot;
    plain.extend(set(
        screen([2.5, high], 2, [4, 2], wood),
        [0.0, foot, FRONT - 0.03],
        0.0,
    ));
    for e in [-1.0, 1.0] {
        let x = e * 2.60;
        plain.push(slab(
            [1.72, high, 0.05],
            [x, foot + high / 2.0, FRONT - 0.01],
            Coat::Dark,
        ));
        for dx in row(8, 0.235) {
            plain.push(slab(
                [0.12, high + 0.08, 0.12],
                [x + dx, foot + high / 2.0, FRONT - 0.02],
                Coat::White,
            ));
        }
    }
    parts.extend(bind(plain));

    let eave = Roof {
        straight: 0.60,
        lift: 0.26,
        reach: 1.9,
        frame: Coat::CedarPlain,
        crest: Crest::None,
        skin: Skin::Tiles(0.40),
        ..Roof::tiled([SIDE + 0.42, 1.40], 0.92, Ends::Lean, 1.15)
    }
    .at([0.0; 3]);
    for (z, turn) in [(FRONT, 0.0), (BACK, PI)] {
        // Loose, so that both are bound as one roof.
        let mut beam = eave.clone();
        let at = beam.transform.translation.0;
        let mut both = carried(std::mem::take(&mut beam.children), at, id_quat(), 1.0);
        both.push(beam);
        parts.extend(carried(both, [0.0, CEILING - 0.12, z], quat_y(turn), 1.0));
    }
    let mut core = Roof {
        straight: 0.54,
        lift: 0.42,
        reach: 2.2,
        frame: Coat::CedarPlain,
        crest: Crest::Tile,
        skin: Skin::Tiles(0.40),
        ..Roof::tiled(
            [SIDE + 0.72, DEEP + 0.78],
            2.10,
            Ends::Gablet(1.45, 0.36),
            0.78,
        )
    }
    .on([0.0, PLATE, MIDDLE]);
    let at = core.transform.translation.0;
    parts.extend(carried(
        std::mem::take(&mut core.children),
        at,
        id_quat(),
        1.0,
    ));
    parts.push(core);
    parts
}

/// What calls from the street: the cloth over the door, three great
/// dumplings on a stick under the eave, two lanterns, a bench in red.
fn street() -> Vec<Generator> {
    let mut parts = vec![split_cloth(
        [1.86, 0.80],
        3,
        Coat::Indigo,
        Some(Mon::Wave),
        [DOOR.x, FLOOR + DOOR.head + 0.05, FRONT - 0.22],
    )];
    let hung = [-2.62, CEILING - 0.14, FRONT - 0.62];
    let mut stick = vec![bar(
        plus(hung, [0.0, -0.06, 0.0]),
        plus(hung, [0.0, -1.42, 0.0]),
        [0.036, 0.036],
        Coat::OldBamboo,
    )];
    for (i, coat) in THREE.into_iter().enumerate() {
        stick.push(boss(
            [0.185, 0.172, 0.185],
            [9, 16],
            plus(hung, [0.0, -0.38 - 0.345 * i as f32, 0.0]),
            coat,
        ));
    }
    parts.push(turning(
        slab([0.30, 0.05, 0.05], hung, Coat::CedarPlain),
        [1.0, 0.0, 0.0],
        windblown(6.0),
        stick,
    ));
    for (x, over) in [(-1.36, Some(1.9)), (0.72, None)] {
        parts.extend(paper_lantern(
            [x + 0.02, 2.02, FRONT - 0.52],
            [0.18, 0.48],
            0.80,
            over,
        ));
    }
    // The bench before the shop's window.
    let bench = [2.55, 0.0, FRONT - 0.66];
    let mut plain = Vec::new();
    for e in [-1.0, 1.0] {
        plain.push(slab(
            [0.07, 0.34, 0.50],
            plus(bench, [e * 0.86, FLOOR + 0.16, 0.0]),
            Coat::CedarPlain,
        ));
    }
    parts.push(firm(slab(
        [2.10, 0.06, 0.60],
        plus(bench, [0.0, FLOOR + 0.36, 0.0]),
        Coat::HinokiPlain,
    )));
    parts.push(slab(
        [1.84, 0.10, 0.635],
        plus(bench, [0.0, FLOOR + 0.365, 0.0]),
        Coat::Madder,
    ));
    parts.push(seat(plus(bench, [-0.15, FLOOR + 0.415, 0.06]), 2));
    parts.extend(plate(plus(bench, [0.72, FLOOR + 0.415, 0.0]), 1.2));
    plain.push(bowl(plus(bench, [0.72, FLOOR + 0.415, 0.20])));
    parts.extend(bind(plain));
    parts
}

/// A low lantern of stone under a broad hat, as gardens have them for the
/// snow to lie on: cut plainer than its kit's tall one. What does not shine
/// of it goes to `plain`.
fn snow_lantern(foot: [f32; 3], plain: &mut Vec<Generator>) -> Vec<Generator> {
    for (r, tall, taper, y, coat) in [
        (0.25, 0.10, 0.15, 0.05, Coat::Stone),
        (0.13, 0.46, 0.12, 0.33, Coat::Stone),
        (0.30, 0.12, -0.10, 0.62, Coat::Stone),
        (0.43, 0.09, 0.08, 1.02, Coat::Stone),
        (0.40, 0.19, 0.72, 1.16, Coat::Stone),
        (0.07, 0.15, 0.55, 1.33, Coat::Stone),
    ] {
        plain.push(prim(
            cylinder_tapered(r, tall, 6, taper, coat.into()),
            plus(foot, [0.0, y, 0.0]),
            id_quat(),
        ));
    }
    for (_, turn) in turns(6) {
        plain.push(tipped(
            slab(
                [0.05, 0.30, 0.05],
                plus(foot, [0.205 * turn.cos(), 0.83, 0.205 * turn.sin()]),
                Coat::Stone,
            ),
            quat_y(-turn),
        ));
    }
    vec![lit(
        drum(0.16, 0.29, 6, plus(foot, [0.0, 0.825, 0.0]), Coat::Lantern),
        Lamp::Flame { over: 0.9 },
    )]
}

/// The garden behind: a walk of boards along the house, gravel and moss, a
/// small maple over a lantern, an earth wall under tiles round it.
fn garden() -> Vec<Generator> {
    const END: f32 = 5.05;
    let mut parts = vec![
        firm(slab(
            [2.0 * SIDE - 0.02, 0.07, 0.92],
            [0.0, MATS - 0.05, BACK + 0.50],
            Coat::Silver(0.15),
        )),
        slab(
            [2.0 * SIDE - 0.2, 0.06, END - BACK - 0.1],
            [0.0, FLOOR + 0.01, (END + BACK) / 2.0],
            Coat::Gravel,
        ),
        firm(slab(
            [0.95, 0.20, 0.46],
            [1.6, FLOOR + 0.12, BACK + 1.22],
            Coat::Granite,
        )),
    ];
    let mut plain = Vec::new();
    for x in [-SIDE + 0.25, -1.3, 1.3, SIDE - 0.25] {
        plain.push(slab(
            [0.11, MATS - FLOOR - 0.06, 0.11],
            [x, (MATS + FLOOR) / 2.0 - 0.05, BACK + 0.86],
            Coat::SilverPlain,
        ));
    }
    let deep = END - BACK;
    for (at, size) in [
        ([SIDE - 0.10, BACK + deep / 2.0 + 0.02], [0.20, deep]),
        ([-SIDE + 0.10, BACK + deep / 2.0 + 0.02], [0.20, deep]),
        ([0.0, END], [2.0 * SIDE, 0.20]),
    ] {
        let hair = if size[0] > 1.0 { 0.004 } else { 0.0 };
        let more = |v: f32, by: f32| if v < 1.0 { v + by } else { v + 0.01 + 0.1 * by };
        parts.push(firm(slab(
            [size[0], 1.62, size[1]],
            [at[0], 0.90, at[1]],
            // The long one is what the room looks out on.
            if size[0] > 1.0 {
                Coat::Earth
            } else {
                Coat::EarthPlain
            },
        )));
        for (y, by, coat) in [
            (1.755, 0.36, Coat::Tile),
            (1.845, 0.17, Coat::Mortar),
            (1.925, 0.03, Coat::Rib),
        ] {
            plain.push(slab(
                [more(size[0], by), 0.09, more(size[1], by)],
                [at[0], y + hair, at[1]],
                coat,
            ));
        }
    }
    let bough = |on, to, wide| Bough { on, to, wide };
    parts.extend(set(
        Tree::Maple.grown(
            &[
                [0.0, -0.10, 0.0, 0.12],
                [-0.10, 0.70, 0.02, 0.09],
                [0.08, 1.50, 0.0, 0.07],
                [0.02, 2.25, 0.03, 0.035],
            ],
            &[
                bough(1, [-0.95, 1.55, 0.10], 1.30),
                bough(3, [0.25, 2.25, 0.0], 1.70),
            ],
            12,
        ),
        [2.75, FLOOR, 4.05],
        0.4,
    ));
    parts.push(rock(
        [0.35, FLOOR + 0.05, 4.45],
        [0.42, 0.34, 0.30],
        1.3,
        Coat::DarkStone,
    ));
    parts.extend(snow_lantern([0.95, FLOOR, 4.25], &mut plain));
    for (i, at) in [[1.22, 3.66], [0.42, 3.46], [-0.42, 3.54]]
        .into_iter()
        .enumerate()
    {
        plain.push(tipped(
            drum(0.28, 0.07, 9, [at[0], FLOOR + 0.05, at[1]], Coat::Stone),
            quat_y(0.7 * i as f32),
        ));
    }
    parts.extend(bind(plain));
    parts
}

fn build_tree() -> Generator {
    let root = firm(slab(
        [2.0 * SIDE + 0.5, 0.40, 10.3],
        [0.0, FLOOR - 0.20, 0.05],
        Coat::Granite,
    ));
    let mut parts = vec![
        footing(2.0 * SIDE + 0.3, 10.1, [0.0, 0.05], 7.5),
        // Beaten earth within.
        slab(
            [2.0 * (SIDE - 0.1), 0.03, 2.0 * (DEEP - 0.1)],
            [0.0, FLOOR, MIDDLE],
            Coat::Beaten,
        ),
    ];
    parts.extend(carried(
        stoop(FLOOR, 2.0, Coat::Granite),
        [DOOR.x, 0.0, 0.05 - 10.3 / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(doors());
    parts.extend(raised());
    parts.extend(hearth());
    parts.extend(kitchen());
    parts.extend(furnishings());
    parts.extend(above());
    parts.extend(street());
    parts.extend(garden());
    parts.push(keeper(
        [-2.70, FLOOR, -0.55],
        1.0,
        ThemeArchetype::FeudalJapan,
        0xDA_460,
    ));
    parts.push(tipped(seat([2.55, MATS, RAISED[1] + 0.16], 3), quat_x(0.0)));
    let mut root = nest(root, bind_tight(parts));
    attach(&mut root, fx::hearth_smoke([-2.9, 7.2, 0.4], 0xDA60_00A7));
    root
}
