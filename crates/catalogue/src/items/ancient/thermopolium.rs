//! Thermopolium - an AncientClassical secondary building one walks into
//! (#2174): the cook shop on the corner. Under a striped sail a masonry
//! counter stands out into the street, jars sunk in its top with the day's
//! lentils, olives and hot wine; beside it a door of four boards folds away
//! for who comes. Within, walls of red fields over a black dado, and the
//! whole back wall a painted garden: fruit trees, doves and a fountain
//! behind a yellow fence. One lies down to it on broad couches or sits at a
//! round table under a bronze ring of oil lamps.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::fx::fire::{Blaze, Fire, as_smoke};
use crate::items::indoors::{OVER, Opening, Wall, burning, housed, keeper, ringed, row, stoop};
use crate::items::solarpunk::plants::{Garden, Plant};
use crate::items::util::{
    boss, carried, cushion, drum, finish, firm, footing, hoop, id_quat, jitter, limb, plus, quat_x,
    quat_y, quat_z, seat, slab, thrown, tipped, turning, turns, windblown, worn,
};
use crate::making::light::{Lamp, lit_at};
use crate::making::{Emitter, bind_tight};
use crate::pds::{
    EmitterShape, Fp, Fp4, Generator, ParticleBlendMode, SovereignPuffConfig,
    SovereignTextureConfig, SpinTerm,
};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::fx;
use super::garden::{dove, garland, laurel};
use super::order::{Gable, Head, Order, palmette};
use super::relief::{Band, Relief};

/// The pavement and the floor; the shop's half width, the faces of its front
/// and its back, how thick its walls are, and the underside of its ceiling.
const FLOOR: f32 = 0.24;
const SIDE: f32 = 4.30;
const FRONT: f32 = -2.55;
const BACK: f32 = 3.85;
const THICK: f32 = 0.34;
const CEILING: f32 = 3.34;
/// The top of the walls, where the roof's own foot lies.
const WALLS: f32 = 3.62;
/// The counter's top.
const COUNTER: f32 = FLOOR + 1.04;

/// What is cut out of the front: the hatch over the counter, and the door;
/// and the window in either side, each seen from outside.
const HATCH: Opening = Opening::window(-1.55, 4.10, [0.90, 2.46]);
const DOOR: Opening = Opening::door(2.15, 1.66, 2.34);
const EAST: Opening = Opening::window(0.10, 1.30, [1.20, 2.16]);
const WEST: Opening = Opening::window(-1.10, 1.30, [1.20, 2.16]);

pub struct Thermopolium;

impl CatalogueEntry for Thermopolium {
    fn slug(&self) -> &'static str {
        "thermopolium"
    }
    fn name(&self) -> &'static str {
        "Thermopolium"
    }
    fn description(&self) -> &'static str {
        "Walk in: a cook shop with jars sunk in its counter, couches and round tables before a painted garden."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::ANCIENT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.7,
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

/// What is drawn on the front of the origin, `along` the wall from the
/// house's own middle, carried to one of its four walls: the front, the
/// back, the one at +X, the one at -X.
#[derive(Clone, Copy, PartialEq)]
enum Face {
    Front,
    Back,
    East,
    West,
}

impl Face {
    /// Its turn, and the middle of its outer face on the ground.
    fn stands(self) -> (f32, [f32; 3]) {
        let mid = (FRONT + BACK) / 2.0;
        match self {
            Self::Front => (0.0, [0.0, 0.0, FRONT]),
            Self::Back => (PI, [0.0, 0.0, BACK]),
            Self::East => (-FRAC_PI_2, [SIDE, 0.0, mid]),
            Self::West => (FRAC_PI_2, [-SIDE, 0.0, mid]),
        }
    }

    fn outside(self, y: f32, parts: Vec<Generator>) -> Vec<Generator> {
        let (turn, at) = self.stands();
        carried(parts, plus(at, [0.0, y, 0.0]), quat_y(turn), 1.0)
    }

    /// The same on its inner face, looking into the room.
    fn inside(self, y: f32, parts: Vec<Generator>) -> Vec<Generator> {
        let (turn, [x, _, z]) = self.stands();
        let mid = (FRONT + BACK) / 2.0;
        let at = match self {
            Self::Front => [x, y, z + THICK],
            Self::Back => [x, y, z - THICK],
            Self::East => [x - THICK, y, mid],
            Self::West => [x + THICK, y, mid],
        };
        carried(parts, at, quat_y(turn + PI), 1.0)
    }
}

/// The four walls: cream over a red foot to the street, red within.
fn walls() -> Vec<Generator> {
    let tall = WALLS - FLOOR + 0.05;
    let long = BACK - FRONT;
    let mut parts = Vec::new();
    for (face, wide, openings) in [
        (Face::Front, 2.0 * SIDE, &[HATCH, DOOR][..]),
        (Face::Back, 2.0 * SIDE, &[][..]),
        (Face::East, long - 2.0 * THICK + 0.04, &[EAST][..]),
        (Face::West, long - 2.0 * THICK + 0.04, &[WEST][..]),
    ] {
        let mut wall = Wall {
            wide,
            tall,
            thick: THICK,
            openings,
        }
        .lined(Coat::CreamWall, Coat::RedWall);
        for hole in openings.iter().filter(|hole| hole.wide < 1.5) {
            wall.push(lattice(hole));
        }
        parts.extend(face.outside(FLOOR - 0.03, wall));
        // The red foot and the line over it, where no counter and no door is.
        let runs: &[[f32; 2]] = match face {
            Face::Front => &[[-SIDE - 0.03, -3.64], [3.12, SIDE + 0.03]],
            Face::Back => &[[-SIDE - 0.03, SIDE + 0.03]],
            _ => &[[-long / 2.0 + 0.01, long / 2.0 - 0.01]],
        };
        let mut foot = Vec::new();
        for &[x0, x1] in runs {
            let (mid, wide) = ((x0 + x1) / 2.0, x1 - x0);
            foot.push(slab([wide, 1.00, 0.10], [mid, 0.49, 0.015], Coat::RedWall));
            foot.push(slab(
                [wide + 0.02, 0.06, 0.13],
                [mid, 1.02, 0.012],
                Coat::Ochre,
            ));
        }
        parts.extend(face.outside(FLOOR, foot));
    }
    // Under the eaves a running key, and the blocks the roof sits on.
    let plan = [2.0 * SIDE, long];
    let mid = (FRONT + BACK) / 2.0;
    parts.push(Band::Meander(Coat::Cream, Coat::Blue).round_box(
        plan,
        [0.26, 0.09],
        0.0,
        [0.0, WALLS - 0.36, mid],
    ));
    parts.push(firm(worn(
        [plan[0] + 0.34, 0.17, plan[1] + 0.34],
        0.03,
        [0.0, WALLS - 0.06, mid],
        Coat::Marble,
    )));
    parts.push(Band::Dentils(Coat::Cream).round_box(
        plan,
        [0.09, 0.14],
        0.01,
        [0.0, WALLS - 0.185, mid],
    ));
    parts
}

/// A window on a street: a cream frame through the wall and a bronze lattice
/// one sees through.
fn lattice(hole: &Opening) -> Generator {
    let [wide, tall] = hole.size();
    let mut work = Relief::new(1.0);
    for e in [-1.0, 1.0] {
        work = work
            .bar(
                Coat::Cream,
                [e * wide / 2.0, 0.0, 0.0],
                [0.12, tall + 0.14, THICK + 0.10],
                0.0,
            )
            .bar(
                Coat::Cream,
                [0.0, e * tall / 2.0, 0.0],
                [wide + 0.30, 0.12, THICK + 0.14],
                0.0,
            );
    }
    for i in 0..4 {
        let x = wide * ((i as f32 + 1.0) / 5.0 - 0.5);
        work = work.bar(Coat::Bronze, [x, 0.0, -0.02], [0.030, tall, 0.030], 0.0);
    }
    for i in 0..3 {
        let y = tall * ((i as f32 + 1.0) / 4.0 - 0.5);
        work = work.bar(Coat::Bronze, [0.0, y, 0.008], [wide, 0.030, 0.030], 0.0);
    }
    work.at(plus(hole.middle(), [0.0, 0.0, THICK / 2.0]), id_quat())
}

/// The door: four boards, two hinged on each jamb, that fold flat against
/// each other and out of the way.
fn door() -> Vec<Generator> {
    let high = DOOR.head - 0.10;
    let z = FRONT + 0.20;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let jamb = DOOR.x + e * (DOOR.wide / 2.0);
        parts.push(firm(slab(
            [0.16, DOOR.head + 0.02, THICK + 0.14],
            [
                jamb + e * 0.01,
                FLOOR + DOOR.head / 2.0,
                FRONT + THICK / 2.0,
            ],
            Coat::Cream,
        )));
        let wide = (DOOR.wide - 0.14) / 4.0;
        let board = |from: f32, z: f32| {
            let mid = from - e * wide / 2.0;
            let mut boards = vec![slab(
                [wide - 0.012, high, 0.042],
                [mid, FLOOR + 0.02 + high / 2.0, z],
                Coat::Timber(0.19),
            )];
            for (up, tall) in [(0.52, 0.70), (1.50, 0.92)] {
                boards.push(slab(
                    [wide - 0.13, tall, 0.062],
                    [mid, FLOOR + up, z],
                    Coat::Ochre,
                ));
                boards.push(slab(
                    [wide - 0.18, tall - 0.06, 0.072],
                    [mid, FLOOR + up, z],
                    Coat::Bark,
                ));
            }
            boards
        };
        let pin = |x: f32, z: f32| {
            drum(
                0.020,
                high,
                6,
                [x, FLOOR + 0.02 + high / 2.0, z],
                Coat::Bronze,
            )
        };
        // The outer board turns in by a quarter, the inner one back on it,
        // on the side of the way through: on the other the jamb is in its way.
        let hinge = jamb - e * 0.07;
        let fold = hinge - e * wide;
        let opens = |turn: f32| SpinTerm::Opens {
            turn: Fp(turn),
            near: Fp(2.3),
        };
        let inner = turning(
            pin(fold, z - 0.030),
            [0.0, 1.0, 0.0],
            opens(-e * 172.0),
            bind_tight(board(fold, z)),
        );
        let mut outer = bind_tight(board(hinge, z));
        outer.push(inner);
        parts.push(turning(
            pin(hinge, z),
            [0.0, 1.0, 0.0],
            opens(e * 88.0),
            outer,
        ));
    }
    // A lintel with a blue roundel: a golden jar and grapes, the sign.
    let head = FLOOR + DOOR.head;
    parts.push(firm(slab(
        [DOOR.wide + 0.46, 0.18, THICK + 0.18],
        [DOOR.x, head + 0.07, FRONT + THICK / 2.0],
        Coat::Cream,
    )));
    parts.push(slab(
        [DOOR.wide + 0.02, 0.05, 0.46],
        [DOOR.x, FLOOR + 0.008, FRONT + 0.17],
        Coat::Marble,
    ));
    parts
}

/// A golden jar between two bunches of grapes on a blue round, `r` its
/// radius, facing the front.
fn jar_sign(r: f32) -> Relief {
    let mut sign = Relief::new(r)
        .oval(Coat::Gold, [0.0, 0.0, 0.0], [1.0, 1.0], 0.16, 0.0)
        .oval(Coat::Blue, [0.0, 0.0, -0.03], [0.88, 0.88], 0.16, 0.0)
        .tube(
            Coat::Gold,
            [0.0, 0.02, -0.12],
            [0.0, 0.34, -0.12],
            [0.28, 0.12],
        )
        .tube(
            Coat::Gold,
            [0.0, 0.03, -0.12],
            [0.0, -0.50, -0.12],
            [0.28, 0.07],
        )
        .tube(
            Coat::Gold,
            [0.0, 0.32, -0.12],
            [0.0, 0.52, -0.12],
            [0.10, 0.12],
        )
        .oval(Coat::Gold, [0.0, 0.54, -0.12], [0.18, 0.045], 0.30, 0.0)
        .oval(Coat::Gold, [0.0, -0.52, -0.12], [0.16, 0.045], 0.26, 0.0);
    for e in [-1.0, 1.0] {
        sign = sign
            .bar(
                Coat::Gold,
                [e * 0.235, 0.36, -0.12],
                [0.055, 0.30, 0.06],
                e * 0.55,
            )
            .oval(Coat::Leaf, [e * 0.56, 0.34, -0.12], [0.17, 0.12], 0.08, 0.4);
        for (x, y) in [
            (0.46, 0.14),
            (0.62, 0.14),
            (0.54, 0.02),
            (0.69, 0.02),
            (0.60, -0.11),
            (0.56, -0.24),
        ] {
            sign = sign.oval(Coat::Purple, [e * x, y, -0.14], [0.085, 0.085], 0.14, 0.0);
        }
    }
    sign
}

/// The counter, out into the street and back into the shop, with what is
/// kept hot in it.
fn counter() -> Vec<Generator> {
    let z = FRONT - 0.02;
    let [x0, x1] = [-3.78, 0.84];
    let run = [0.54, -1.52];
    let tall = COUNTER - FLOOR - 0.05;
    let mid = FLOOR + tall / 2.0 - 0.01;
    let mut parts = vec![
        firm(slab(
            [x1 - x0, tall, 0.62],
            [(x0 + x1) / 2.0, mid, z],
            Coat::RedWall,
        )),
        firm(slab(
            [0.58, tall - 0.01, 1.64],
            [run[0], mid, run[1]],
            Coat::RedWall,
        )),
        firm(slab(
            [x1 - x0 + 0.12, 0.07, 0.74],
            [(x0 + x1) / 2.0, COUNTER - 0.035, z],
            Coat::Marble,
        )),
        firm(slab(
            [0.72, 0.065, 1.46],
            [run[0], COUNTER - 0.036, run[1] + 0.13],
            Coat::Marble,
        )),
    ];
    // Broken marble of every colour let into the top.
    let mut chips = Relief::new(1.0);
    for i in 0..22 {
        let x = x0 + 0.10 + (x1 - x0 - 0.20) * (i as f32 + 0.5) / 22.0;
        for (k, dz) in [-0.28, 0.29].into_iter().enumerate() {
            let j = 2 * i + k;
            // The hatch's own sill is free of them.
            let size = [
                0.15 + 0.03 * jitter(j, 1),
                0.012,
                0.09 + 0.02 * jitter(j, 2),
            ];
            chips = chips.bar(
                [Coat::Red, Coat::Ochre, Coat::Blue, Coat::Leaf, Coat::Black][(j * 7 + i) % 5],
                [x, 0.0, dz + 0.02 * jitter(j, 3)],
                size,
                0.0,
            );
        }
    }
    parts.push(chips.at([0.0, COUNTER, z], id_quat()));
    // The jars' mouths, and what is in each.
    let mut mouths = Relief::new(1.0);
    let pots = [
        ([-3.15, z], Coat::Ochre),
        ([-2.40, z], Coat::Purple),
        ([-1.55, z], Coat::Red),
        ([-0.70, z], Coat::Olive),
        ([0.10, z], Coat::Leaf),
        ([run[0], -1.72], Coat::Ochre),
        ([run[0], -1.08], Coat::Purple),
    ];
    for (i, ([x, z], coat)) in pots.into_iter().enumerate() {
        let at = |y: f32| [x, COUNTER + y, z];
        parts.push(hoop([0.185, 0.032], [6, 20], at(0.006), Coat::Tile));
        mouths = mouths.tube(Coat::Black, at(-0.03), at(0.006), [0.18, 0.18]);
        let coat = if coat == Coat::Olive {
            Coat::DarkLeaf
        } else {
            coat
        };
        // None is quite as full as the next.
        let full = 0.012 + 0.003 * (i % 3) as f32;
        mouths = mouths.tube(coat, at(-0.02), at(full), [0.155, 0.155]);
        if i == 3 || i == 6 {
            // A wooden lid pushed half aside.
            mouths = mouths.tube(
                Coat::Bark,
                plus(at(0.040), [0.08, 0.0, 0.03]),
                plus(at(0.062), [0.08, 0.0, 0.03]),
                [0.20, 0.20],
            );
        }
        if i == 0 || i == 2 {
            mouths = mouths.tube(
                Coat::Bronze,
                at(0.01),
                plus(at(0.34), [0.15, 0.0, -0.06]),
                [0.012, 0.010],
            );
        }
    }
    parts.push(mouths.at([0.0; 3], id_quat()));
    for (i, x) in [-3.15, -1.55].into_iter().enumerate() {
        parts.push(steam([x, COUNTER + 0.05, z], 0x7E20 + i as u64));
    }
    // Pictures on its face: a fish, a cock, a jar.
    let face = z - 0.31;
    let low = FLOOR + 0.50;
    for (x, wide) in [(-3.02, 1.20), (-1.47, 1.50), (0.08, 1.20)] {
        parts.push(slab([wide, 0.72, 0.03], [x, low, face], Coat::Ochre));
        parts.push(slab(
            [wide - 0.08, 0.64, 0.03],
            [x, low, face - 0.008],
            Coat::Cream,
        ));
    }
    let skin = face - 0.026;
    parts.push(painted_fish().at([-3.02, low, skin], id_quat()));
    parts.push(painted_cock().at([-1.47, low, skin], id_quat()));
    parts.push(painted_jars().at([0.08, low, skin], id_quat()));
    // A stack of bowls, a jug, loaves on the return.
    let on = |x: f32, z: f32| [x, COUNTER, z];
    for i in 0..4 {
        parts.push(drum(
            0.10 - 0.004 * i as f32,
            0.035,
            14,
            plus(on(-2.78, z + 0.16), [0.0, 0.03 + 0.034 * i as f32, 0.0]),
            Coat::Tile,
        ));
    }
    parts.push(jug(on(-0.32, z + 0.18), 0.26, Coat::Blue));
    parts.extend(loaf(on(run[0] + 0.10, -2.02)));
    parts.extend(loaf(on(run[0] - 0.12, -1.42)));
    parts
}

fn painted_fish() -> Relief {
    let mut fish = Relief::new(1.0)
        .oval(Coat::Blue, [0.03, 0.02, 0.0], [0.33, 0.13], 0.014, 0.0)
        .oval(Coat::Ochre, [0.05, -0.03, -0.004], [0.24, 0.06], 0.014, 0.0)
        .oval(
            Coat::Cream,
            [-0.20, 0.05, -0.008],
            [0.032, 0.032],
            0.014,
            0.0,
        )
        .oval(
            Coat::Black,
            [-0.20, 0.05, -0.012],
            [0.015, 0.015],
            0.014,
            0.0,
        )
        .bar(Coat::Red, [0.05, 0.155, 0.004], [0.24, 0.05, 0.012], 0.0);
    for e in [-1.0, 1.0] {
        fish = fish.bar(
            Coat::Blue,
            [0.40, 0.02 + e * 0.07, -0.00075 - 0.00325 * e],
            [0.07, 0.19, 0.012],
            e * 0.7,
        );
    }
    for i in 0..3 {
        let x = -0.02 + 0.09 * i as f32;
        fish = fish.bar(Coat::Cream, [x, 0.02, -0.007], [0.012, 0.16, 0.012], 0.15);
    }
    fish
}

fn painted_cock() -> Relief {
    let mut cock = Relief::new(1.0)
        .oval(Coat::Red, [0.02, 0.0, 0.0], [0.22, 0.14], 0.016, 0.2)
        .oval(
            Coat::Ochre,
            [-0.17, 0.12, -0.003],
            [0.085, 0.15],
            0.016,
            -0.3,
        )
        .oval(
            Coat::Ochre,
            [-0.22, 0.235, -0.005],
            [0.058, 0.058],
            0.016,
            0.0,
        )
        .oval(Coat::Red, [-0.215, 0.292, 0.0], [0.045, 0.030], 0.016, 0.0)
        .oval(
            Coat::Red,
            [-0.255, 0.165, -0.008],
            [0.020, 0.036],
            0.016,
            0.0,
        )
        .bar(
            Coat::Black,
            [-0.295, 0.235, -0.002],
            [0.055, 0.022, 0.012],
            0.0,
        )
        .oval(
            Coat::Black,
            [-0.235, 0.245, -0.009],
            [0.010, 0.010],
            0.016,
            0.0,
        )
        .oval(Coat::Blue, [0.05, 0.0, -0.006], [0.13, 0.075], 0.016, 0.3);
    for (i, (lean, coat)) in [
        (0.25, Coat::Black),
        (0.55, Coat::Blue),
        (0.90, Coat::Leaf),
        (1.25, Coat::Black),
    ]
    .into_iter()
    .enumerate()
    {
        let (s, c) = f32::sin_cos(lean);
        cock = cock.oval(
            coat,
            [0.20 + 0.15 * s, 0.05 + 0.15 * c, 0.0025 * i as f32 - 0.001],
            [0.040, 0.17],
            0.012,
            lean,
        );
    }
    for x in [-0.03, 0.08] {
        cock = cock
            .bar(Coat::Ochre, [x, -0.18, 0.002], [0.018, 0.14, 0.012], 0.0)
            .bar(
                Coat::Ochre,
                [x - 0.03, -0.25, 0.0],
                [0.10, 0.018, 0.012],
                0.0,
            );
    }
    cock.bar(Coat::Leaf, [0.0, -0.285, 0.003], [1.1, 0.045, 0.012], 0.0)
}

fn painted_jars() -> Relief {
    let mut jars = Relief::new(1.0);
    for (i, x) in [-0.27, 0.0, 0.27].into_iter().enumerate() {
        let z = -0.001 * i as f32;
        let coat = [Coat::Tile, Coat::Red, Coat::Tile][i];
        jars = jars
            .oval(coat, [x, 0.02, z], [0.085, 0.20], 0.014, 0.0)
            .bar(coat, [x, 0.20, z + 0.003], [0.055, 0.14, 0.012], 0.0)
            .oval(coat, [x, 0.27, z - 0.002], [0.055, 0.018], 0.014, 0.0)
            .bar(Coat::Black, [x, 0.05, z - 0.004], [0.14, 0.016, 0.014], 0.0);
        for e in [-1.0, 1.0] {
            jars = jars.bar(
                coat,
                [x + e * 0.065, 0.185, z + 0.003],
                [0.018, 0.14, 0.012],
                e * 0.35,
            );
        }
    }
    jars.bar(Coat::Bark, [0.0, -0.20, 0.003], [0.90, 0.05, 0.016], 0.0)
}

/// A jug with a round belly, `tall`, standing on `foot`.
fn jug(foot: [f32; 3], tall: f32, coat: Coat) -> Generator {
    let t = tall;
    thrown(
        &[
            (0.0, 0.0),
            (0.20 * t, 0.0),
            (0.34 * t, 0.34 * t),
            (0.26 * t, 0.60 * t),
            (0.13 * t, 0.78 * t),
            (0.15 * t, 0.92 * t),
            (0.21 * t, t),
            (0.0, 0.94 * t),
        ],
        16,
        foot,
        coat,
    )
}

/// A round loaf scored in eight, as they bake it here.
fn loaf(foot: [f32; 3]) -> Vec<Generator> {
    let mut cuts = Relief::new(1.0);
    for i in 0..4 {
        let turn = PI * i as f32 / 4.0;
        cuts = cuts.blade(
            Coat::Bark,
            [0.0, 0.088 - 0.001 * i as f32, 0.0],
            [0.010, 0.010, 0.19],
            quat_y(turn),
        );
    }
    vec![
        boss(
            [0.125, 0.060, 0.125],
            [6, 14],
            plus(foot, [0.0, 0.035, 0.0]),
            Coat::Ochre,
        ),
        cuts.at(foot, id_quat()),
    ]
}

/// The cook's place: a stove with a fire in it, a rack of jars, and what
/// hangs over the hatch.
fn kitchen() -> Vec<Generator> {
    let x = -(SIDE - THICK);
    let stove = [x + 0.36, FLOOR, -1.46];
    let top = FLOOR + 0.86;
    let mut parts = vec![
        firm(slab(
            [0.76, 0.86, 1.16],
            plus(stove, [0.0, 0.42, 0.0]),
            Coat::Brick,
        )),
        firm(slab(
            [0.84, 0.07, 1.24],
            [stove[0], top, stove[2]],
            Coat::PaleClay,
        )),
        slab(
            [0.05, 0.40, 0.48],
            [stove[0] + 0.365, FLOOR + 0.34, stove[2]],
            Coat::Black,
        ),
        slab(
            [0.44, 0.04, 0.44],
            [stove[0] + 0.02, top + 0.030, stove[2] - 0.28],
            Coat::Coals,
        ),
    ];
    parts.push(
        Fire::of(Blaze::Campfire, 0.34)
            .smokeless()
            .on(0.10)
            .lit(Lamp::Fire { over: 1.1 })
            .crackling(fx::fire_crackle())
            .at([stove[0] + 0.02, top + 0.06, stove[2] - 0.28], 0x7E2A),
    );
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.12, 0.0),
            (0.20, 0.10),
            (0.19, 0.22),
            (0.15, 0.27),
            (0.18, 0.30),
            (0.0, 0.27),
        ],
        16,
        [stove[0], top + 0.035, stove[2] + 0.26],
        Coat::Bronze,
    ));
    // Three wine jars leaned in a rack against the side wall.
    for z in [-0.52, -0.16, 0.20] {
        parts.extend(wine_jar(
            [x + 0.30, FLOOR + 0.02, z],
            0.98,
            quat_z(0.13),
            true,
        ));
    }
    parts.push(
        Relief::new(1.0)
            .bar(Coat::Bark, [0.0, 0.0, 0.0], [0.05, 0.07, 1.12], 0.0)
            .bar(Coat::Bark, [-0.20, 0.0, -0.53], [0.42, 0.06, 0.05], 0.0)
            .bar(Coat::Bark, [-0.20, 0.0, 0.53], [0.42, 0.06, 0.05], 0.0)
            .bar(Coat::Bark, [0.0, -0.21, -0.53], [0.044, 0.42, 0.054], 0.0)
            .bar(Coat::Bark, [0.0, -0.21, 0.53], [0.044, 0.42, 0.054], 0.0)
            .at([x + 0.44, FLOOR + 0.42, -0.16], id_quat()),
    );
    // A rail under the hatch's head, and the larder on it.
    let rail = FLOOR + HATCH.head - 0.18;
    let z = FRONT + THICK + 0.16;
    let mut larder = Relief::new(1.0).tube(
        Coat::Bronze,
        [HATCH.x - 2.02, rail, z],
        [HATCH.x + 2.02, rail, z],
        [0.016, 0.016],
    );
    // Its two hooks reach over the hole's head, into the wall.
    for e in [-1.0, 1.0] {
        let x = HATCH.x + e * 1.96;
        larder = larder.tube(
            Coat::Bronze,
            [x, rail, z],
            [x, rail + 0.25, FRONT + THICK - 0.05],
            [0.016, 0.016],
        );
    }
    for (i, x) in row(8, 0.44).enumerate() {
        let hang = [HATCH.x + x, rail, z];
        match i % 4 {
            // A plait of garlic.
            0 => {
                larder = larder.tube(
                    Coat::Straw,
                    hang,
                    plus(hang, [0.0, -0.36, 0.0]),
                    [0.014, 0.014],
                );
                for k in 0..5 {
                    larder = larder.oval(
                        Coat::Cream,
                        plus(
                            hang,
                            [
                                0.030 * if k % 2 == 0 { 1.0 } else { -1.0 },
                                -0.10 - 0.062 * k as f32,
                                0.0,
                            ],
                        ),
                        [0.040, 0.036],
                        0.07,
                        0.0,
                    );
                }
            }
            // Sausages.
            1 => {
                for k in 0..3 {
                    let dx = 0.05 * (k as f32 - 1.0);
                    larder = larder.tube(
                        Coat::RedField,
                        plus(hang, [dx, -0.02, 0.0]),
                        plus(hang, [dx * 1.4, -0.26 - 0.03 * (k % 2) as f32, 0.0]),
                        [0.022, 0.024],
                    );
                }
            }
            // A bunch of grapes.
            2 => {
                larder = larder.tube(
                    Coat::Bark,
                    hang,
                    plus(hang, [0.0, -0.10, 0.0]),
                    [0.010, 0.010],
                );
                for k in 0..7 {
                    let (dx, dy) = [
                        (-0.05, 0.0),
                        (0.0, 0.01),
                        (0.05, 0.0),
                        (-0.025, -0.05),
                        (0.03, -0.05),
                        (0.0, -0.10),
                        (0.005, -0.15),
                    ][k];
                    larder = larder.oval(
                        Coat::Purple,
                        plus(hang, [dx, -0.11 + dy, 0.002 * k as f32]),
                        [0.031, 0.031],
                        0.06,
                        0.0,
                    );
                }
            }
            // A bronze pan.
            _ => {
                larder = larder
                    .tube(
                        Coat::Bronze,
                        hang,
                        plus(hang, [0.0, -0.22, 0.0]),
                        [0.012, 0.012],
                    )
                    .oval(
                        Coat::Bronze,
                        plus(hang, [0.0, -0.31, 0.0]),
                        [0.11, 0.11],
                        0.035,
                        0.0,
                    );
            }
        }
    }
    parts.push(larder.at([0.0; 3], id_quat()));
    parts
}

/// The garden painted on the back wall: a red-columned pergola opens on fruit
/// trees and a fountain, doves over them and a yellow fence before.
fn garden_wall() -> Vec<Generator> {
    let wide = 2.0 * (SIDE - THICK);
    let [low, high] = [0.92, 2.86];
    let mid = (low + high) / 2.0;
    let mut parts = vec![
        slab(
            [wide, high - low, 0.030],
            [0.0, mid, 0.0],
            finish([0.215, 0.440, 0.600], 0.95, 0.0),
        ),
        slab([wide, 0.42, 0.040], [0.0, low + 0.20, 0.0], Coat::Laurel),
    ];
    let y = |up: f32| low + up;
    // The trees: trunk, crown, fruit.
    let mut trees = Relief::new(1.0);
    for (i, (x, size, fruit)) in [
        (-3.35, 1.00, Coat::Ochre),
        (-2.35, 0.86, Coat::Red),
        (-0.98, 1.06, Coat::Red),
        (0.98, 1.02, Coat::Ochre),
        (2.30, 0.84, Coat::Red),
        (3.30, 1.04, Coat::Ochre),
    ]
    .into_iter()
    .enumerate()
    {
        let s = size;
        trees = trees.bar(
            Coat::Bark,
            [x, y(0.55), -0.016],
            [0.055, 0.72 * s, 0.02],
            0.05 * jitter(i, 2),
        );
        for (k, (dx, up, r)) in [
            (-0.20, 0.98, 0.25),
            (0.20, 0.96, 0.25),
            (0.0, 1.20, 0.30),
            (0.02, 0.92, 0.22),
        ]
        .into_iter()
        .enumerate()
        {
            trees = trees.oval(
                [Coat::PaintedLeaf, Coat::PaintedShade][(k + i) % 2],
                [x + dx * s, y(up * s + 0.02), -0.016 - 0.003 * k as f32],
                [r * s, r * s * 0.86],
                0.02,
                0.0,
            );
        }
        for k in 0..6 {
            let a = 1.05 * k as f32 + i as f32;
            let out = 0.23 * s * (0.6 + 0.4 * (k % 2) as f32);
            trees = trees.oval(
                fruit,
                [x + out * a.cos(), y(1.05 * s + 0.9 * out * a.sin()), -0.034],
                [0.034, 0.034],
                0.02,
                0.0,
            );
        }
    }
    parts.push(trees.at([0.0; 3], id_quat()));
    // The fountain between them, and its water.
    let mut pool = Relief::new(1.0)
        .bar(
            Coat::Cream,
            [0.0, y(0.38), -0.0230],
            [0.13, 0.36, 0.03],
            0.0,
        )
        .oval(
            Coat::Cream,
            [0.0, y(0.60), -0.034],
            [0.34, 0.085],
            0.03,
            0.0,
        )
        .oval(
            Coat::Blue,
            [0.0, y(0.645), -0.040],
            [0.29, 0.040],
            0.03,
            0.0,
        )
        .bar(Coat::Cream, [0.0, y(0.19), -0.034], [0.42, 0.07, 0.03], 0.0);
    for e in [-1.0, 1.0] {
        for (x, up, tall, lean) in [
            (0.045, 0.82, 0.34, 0.10),
            (0.125, 0.93, 0.13, 0.9),
            (0.205, 0.80, 0.26, 2.75),
        ] {
            pool = pool.bar(
                Coat::Cream,
                [e * x, y(up), -0.030 - 0.001 * e],
                [0.020, tall, 0.02],
                e * lean,
            );
        }
        // A dove drinks, another comes.
        pool = pool
            .oval(
                Coat::Cream,
                [e * 0.42, y(0.72 + 0.02 * e), -0.044],
                [0.10, 0.045],
                0.02,
                e * 0.35,
            )
            .oval(
                Coat::Cream,
                [e * 0.335, y(0.755 + 0.02 * e), -0.0475],
                [0.032, 0.032],
                0.02,
                0.0,
            );
    }
    for (x, up, e) in [(-1.72, 1.52, 1.0), (1.62, 1.44, -1.0), (2.86, 1.62, 1.0)] {
        pool = pool
            .oval(Coat::Cream, [x, y(up), -0.030], [0.12, 0.045], 0.02, 0.0)
            .oval(
                Coat::Cream,
                [x - e * 0.03, y(up + 0.08), -0.033],
                [0.045, 0.11],
                0.02,
                e * 0.5,
            )
            .oval(
                Coat::Cream,
                [x + e * 0.12, y(up + 0.02), -0.033],
                [0.032, 0.032],
                0.02,
                0.0,
            );
    }
    parts.push(pool.at([0.0; 3], id_quat()));
    // The fence, crossed laths between two rails, and poppies over it.
    let mut fence = Relief::new(1.0);
    for up in [0.06, 0.40] {
        fence = fence.bar(Coat::Ochre, [0.0, y(up), -0.042], [wide, 0.045, 0.02], 0.0);
    }
    let n = 26;
    for i in 0..n {
        let x = wide * ((i as f32 + 0.5) / n as f32 - 0.5);
        let lean = if i % 2 == 0 { 0.72 } else { -0.72 };
        fence = fence.bar(
            Coat::Ochre,
            [x, y(0.23), -0.034 - 0.003 * (i % 2) as f32],
            [0.026, 0.44, 0.014],
            lean,
        );
        if i % 3 == 1 {
            fence = fence.oval(
                Coat::Red,
                [x + 0.1, y(0.50 + 0.04 * jitter(i, 8)), -0.044],
                [0.045, 0.040],
                0.02,
                0.0,
            );
        }
    }
    parts.push(fence.at([0.0; 3], id_quat()));
    // The painted columns and the beam they carry, a garland from each to
    // the next.
    let mut pergola = Relief::new(1.0);
    for x in [-3.84, -1.66, 1.66, 3.84] {
        pergola = pergola
            .bar(
                Coat::Cream,
                [x, mid, -0.038],
                [0.15, high - low, 0.043],
                0.0,
            )
            .bar(Coat::Red, [x, y(0.42), -0.050], [0.16, 0.80, 0.03], 0.0)
            .bar(Coat::Ochre, [x, y(0.84), -0.054], [0.19, 0.05, 0.03], 0.0)
            .bar(
                Coat::Ochre,
                [x, high - 0.10, -0.054],
                [0.26, 0.09, 0.03],
                0.0,
            );
    }
    for (a, b) in [
        (-3.84_f32, -1.66_f32),
        (-1.66, 0.0),
        (0.0, 1.66),
        (1.66, 3.84),
    ] {
        for i in 0..8 {
            let t = (i as f32 + 0.5) / 8.0;
            let sag = 0.30 * 4.0 * t * (1.0 - t);
            let slope = 0.30 * 4.0 * (1.0 - 2.0 * t) / (b - a);
            pergola = pergola.oval(
                [Coat::Leaf, Coat::DarkLeaf][i % 2],
                [
                    a + (b - a) * t,
                    high - 0.12 - sag,
                    -0.058 - 0.003 * (i % 2) as f32,
                ],
                [(b - a) / 14.0, 0.055],
                0.03,
                slope.atan(),
            );
        }
    }
    parts.push(pergola.at([0.0; 3], id_quat()));
    parts.push(slab(
        [wide, 0.10, 0.10],
        [0.0, high + 0.03, 0.0],
        Coat::Cream,
    ));
    parts.push(slab(
        [wide, 0.08, 0.10],
        [0.0, low - 0.03, 0.0],
        Coat::Cream,
    ));
    parts.push(slab(
        [wide, low - 0.04, 0.05],
        [0.0, low / 2.0 - 0.03, 0.0],
        Coat::Black,
    ));
    Face::Back.inside(FLOOR, parts)
}

/// The side walls' painting: a black dado, red fields in thin yellow lines
/// with a wreath or a bird in the middle of each, and a cream frieze.
fn painted_sides() -> Vec<Generator> {
    let mut parts = Vec::new();
    let long = BACK - FRONT - 2.0 * THICK;
    for (face, hole) in [(Face::East, EAST), (Face::West, WEST)] {
        // Seen from within, left and right change places.
        let at = -hole.x;
        let mut wall = vec![
            slab([long, 0.84, 0.05], [0.0, 0.40, 0.0], Coat::Black),
            slab([long, 0.06, 0.09], [0.0, 0.85, 0.0], Coat::Ochre),
            slab([long, 0.24, 0.05], [0.0, 2.94, 0.0], Coat::CreamWall),
            slab([long, 0.06, 0.08], [0.0, 2.80, 0.0], Coat::Blue),
        ];
        let mut lines = Relief::new(1.0);
        let edge = long / 2.0;
        let [left, right] = [at - hole.wide / 2.0 - 0.16, at + hole.wide / 2.0 + 0.16];
        for (i, [x0, x1]) in [[-edge, left], [right, edge]].into_iter().enumerate() {
            let (mid, wide) = ((x0 + x1) / 2.0, x1 - x0 - 0.24);
            let [low, high] = [1.02, 2.64];
            for e in [-1.0, 1.0] {
                lines = lines
                    .bar(
                        Coat::Ochre,
                        [mid + e * wide / 2.0, (low + high) / 2.0, 0.0],
                        [0.030, high - low, 0.02],
                        0.0,
                    )
                    .bar(
                        Coat::Ochre,
                        [mid, if e < 0.0 { low } else { high }, 0.002],
                        [wide, 0.030, 0.02],
                        0.0,
                    );
            }
            // A round with a dove in it.
            let up = 1.92;
            lines = lines
                .oval(Coat::Ochre, [mid, up, 0.0], [0.25, 0.25], 0.02, 0.0)
                .oval(
                    [Coat::Blue, Coat::Black][i],
                    [mid, up, -0.004],
                    [0.215, 0.215],
                    0.02,
                    0.0,
                )
                .oval(
                    Coat::Cream,
                    [mid, up - 0.02, -0.008],
                    [0.11, 0.05],
                    0.02,
                    0.25,
                )
                .oval(
                    Coat::Cream,
                    [mid - 0.10, up + 0.06, -0.008],
                    [0.035, 0.035],
                    0.02,
                    0.0,
                )
                .oval(
                    Coat::Cream,
                    [mid + 0.05, up + 0.045, -0.011],
                    [0.035, 0.10],
                    0.02,
                    0.7,
                );
        }
        // Reeds on the black.
        for i in 0..11 {
            let x = long * ((i as f32 + 0.5) / 11.0 - 0.5);
            for e in [-1.0, 0.0, 1.0] {
                lines = lines.bar(
                    Coat::Leaf,
                    [x + e * 0.07, 0.36, -0.026 - 0.0025 * e],
                    [0.022, 0.40 - 0.08 * f32::abs(e), 0.012],
                    e * 0.32,
                );
            }
        }
        wall.push(lines.at([0.0; 3], id_quat()));
        parts.extend(face.inside(FLOOR, wall));
    }
    // The back of the front wall, where the counter is not.
    parts
}

/// A masonry couch `long` with room for `places`, looking at -Z: a painted
/// front, a mattress, a bolster along its back.
fn couch(long: f32, places: u32, cloth: Coat, bolster: Coat) -> Vec<Generator> {
    let high = 0.40;
    vec![
        firm(slab(
            [long, high, 0.92],
            [0.0, high / 2.0 - 0.01, 0.0],
            Coat::CreamWall,
        )),
        slab(
            [long - 0.30, high - 0.16, 0.03],
            [0.0, high / 2.0, -0.46],
            Coat::RedField,
        ),
        slab(
            [long - 0.44, 0.045, 0.03],
            [0.0, high / 2.0, -0.472],
            Coat::Ochre,
        ),
        firm(worn(
            [long - 0.03, 0.11, 0.93],
            0.045,
            [0.0, high + 0.035, -0.01],
            cloth,
        )),
        worn(
            [long - 0.14, 0.24, 0.24],
            0.10,
            [0.0, high + 0.19, 0.31],
            bolster,
        ),
        seat([0.0, high + 0.09, -0.22], places),
    ]
}

/// A round table of marble on a turned foot.
fn table(at: [f32; 3], r: f32, high: f32) -> Vec<Generator> {
    vec![
        firm(drum(
            r,
            0.05,
            22,
            plus(at, [0.0, high - 0.025, 0.0]),
            Coat::Marble,
        )),
        drum(
            r + 0.012,
            0.022,
            22,
            plus(at, [0.0, high - 0.030, 0.0]),
            Coat::Bronze,
        ),
        drum(
            0.06,
            high - 0.10,
            10,
            plus(at, [0.0, high / 2.0, 0.0]),
            Coat::Cream,
        ),
        drum(0.20, 0.06, 14, plus(at, [0.0, 0.025, 0.0]), Coat::Cream),
        drum(
            0.11,
            0.05,
            12,
            plus(at, [0.0, high - 0.07, 0.0]),
            Coat::Cream,
        ),
    ]
}

/// A stool on two pairs of crossed bronze legs, a cushion on it.
fn stool(cloth: Coat) -> Vec<Generator> {
    let mut legs = Relief::new(1.0);
    for z in [-0.15, 0.15] {
        for e in [-1.0, 1.0] {
            let z = z + 0.014 * e;
            legs = legs.tube(
                Coat::Bronze,
                [e * 0.19, 0.0, z],
                [-e * 0.19, 0.40, z],
                [0.016, 0.016],
            );
        }
    }
    vec![
        legs.at([0.0; 3], id_quat()),
        firm(slab([0.44, 0.04, 0.38], [0.0, 0.41, 0.0], Coat::Bark)),
        slab([0.40, 0.055, 0.35], [0.0, 0.445, 0.0], cloth),
        seat([0.0, 0.472, 0.0], 1),
    ]
}

/// The couches round their low table, two tables with stools, and what is on
/// them all.
fn guests() -> Vec<Generator> {
    let wall = SIDE - THICK;
    let back = BACK - THICK;
    let mut parts = carried(
        couch(3.10, 4, Coat::Purple, Coat::Ochre),
        [-1.42, FLOOR, back - 0.52],
        id_quat(),
        1.0,
    );
    parts.extend(carried(
        couch(1.90, 2, Coat::Blue, Coat::Red),
        [-(wall - 0.50), FLOOR, 1.55],
        quat_y(-FRAC_PI_2),
        1.0,
    ));
    let low = [-1.62, FLOOR, 1.52];
    parts.extend(table(low, 0.48, 0.56));
    let on = |x: f32, z: f32| plus(low, [x, 0.56, z]);
    parts.extend(loaf(on(-0.16, -0.10)));
    parts.push(jug(on(0.16, 0.14), 0.27, Coat::Black));
    parts.extend(fruit(on(0.20, -0.20)));
    for (x, z) in [(-0.34, 0.14), (-0.02, 0.32), (0.34, 0.02)] {
        parts.push(cup(on(x, z)));
    }
    for (at, lean) in [([2.55, FLOOR, 0.55], 0.5_f32), ([1.85, FLOOR, 2.35], 2.0)] {
        parts.extend(table(at, 0.40, 0.74));
        for (i, turn) in turns(3) {
            let turn = turn + lean;
            let to = plus(at, [0.70 * turn.sin(), 0.0, 0.70 * turn.cos()]);
            parts.extend(carried(
                stool([Coat::Red, Coat::Blue, Coat::Purple][i]),
                to,
                quat_y(turn),
                1.0,
            ));
        }
        let on = |x: f32, z: f32| plus(at, [x, 0.74, z]);
        parts.push(jug(on(-0.05, 0.10), 0.24, Coat::Tile));
        parts.extend(fruit(on(0.14, -0.10)));
        parts.push(cup(on(-0.20, -0.12)));
        parts.push(cup(on(0.20, 0.16)));
    }
    parts
}

/// A red cup on `foot`.
fn cup(foot: [f32; 3]) -> Generator {
    drum(0.042, 0.075, 10, plus(foot, [0.0, 0.036, 0.0]), Coat::Tile)
}

/// A flat dish of figs, olives and an egg or two.
fn fruit(foot: [f32; 3]) -> Vec<Generator> {
    let mut dish = Relief::new(1.0).tube(Coat::Blue, [0.0; 3], [0.0, 0.026, 0.0], [0.085, 0.125]);
    for i in 0..7 {
        let a = 0.9 * i as f32;
        let out = if i == 0 { 0.0 } else { 0.068 };
        dish = dish.leaf(
            [Coat::Purple, Coat::Leaf, Coat::Cream][i % 3],
            [out * a.cos(), 0.042, out * a.sin()],
            [0.030, 0.026, 0.030],
            id_quat(),
        );
    }
    vec![dish.at(foot, id_quat())]
}

/// A bronze ring on three chains with six oil lamps on it, over the low
/// table; one light stands for all.
fn lamp_ring(at: [f32; 3], radius: f32, lamps: usize) -> Vec<Generator> {
    let mut parts = vec![hoop([radius, 0.020], [6, 28], at, Coat::Bronze)];
    let mut chains = Relief::new(1.0);
    let knot = [0.0, 0.52, 0.0];
    for (_, turn) in turns(3) {
        let foot = [radius * turn.cos(), 0.0, radius * turn.sin()];
        chains = chains.tube(Coat::Bronze, foot, knot, [0.010, 0.010]);
    }
    chains = chains.tube(
        Coat::Bronze,
        knot,
        [0.0, CEILING - at[1] + 0.02, 0.0],
        [0.012, 0.012],
    );
    for (_, turn) in turns(lamps) {
        // Each a flat clay lamp whose nose points out.
        let [c, s] = [turn.cos(), turn.sin()];
        chains = chains
            .tube(
                Coat::Tile,
                [radius * c, 0.014, radius * s],
                [radius * c, 0.056, radius * s],
                [0.066, 0.046],
            )
            .tube(
                Coat::Tile,
                [radius * c, 0.030, radius * s],
                [(radius + 0.11) * c, 0.040, (radius + 0.11) * s],
                [0.026, 0.020],
            );
    }
    parts.push(chains.at(at, id_quat()));
    for (i, turn) in turns(lamps) {
        let out = radius + 0.105;
        let flame = cushion(
            [0.016, 0.038, 0.016],
            [1.0; 2],
            [5, 6],
            plus(at, [out * turn.cos(), 0.088, out * turn.sin()]),
            Coat::Flame,
        );
        parts.push(if i == 0 {
            lit_at(
                flame,
                Lamp::Flame { over: 1.9 },
                plus(at, [0.0, -0.08, 0.0]),
            )
        } else {
            flame
        });
    }
    parts
}

/// The shrine of the house in the corner by the door: two columns and a
/// gable, a lamp burning before a painted snake.
fn shrine() -> Vec<Generator> {
    let mut work = Relief::new(1.0)
        .bar(Coat::Cream, [0.0, 0.50, -0.02], [0.78, 0.98, 0.06], 0.0)
        .bar(Coat::Blue, [0.0, 0.46, -0.04], [0.56, 0.80, 0.05], 0.0)
        .bar(Coat::Cream, [0.0, 0.0, -0.14], [0.92, 0.09, 0.32], 0.0)
        .bar(Coat::Cream, [0.0, 0.97, -0.12], [0.90, 0.09, 0.28], 0.0)
        .bar(Coat::Red, [0.0, 1.03, -0.11], [0.84, 0.04, 0.25], 0.0);
    for e in [-1.0, 1.0] {
        work = work
            .tube(
                Coat::Red,
                [e * 0.34, 0.04, -0.20],
                [e * 0.34, 0.40, -0.20],
                [0.045, 0.045],
            )
            .tube(
                Coat::Cream,
                [e * 0.34, 0.39, -0.20],
                [e * 0.34, 0.93, -0.20],
                [0.042, 0.036],
            )
            .bar(
                Coat::Cream,
                [e * 0.225, 1.17, -0.105 + 0.002 * e],
                [0.53, 0.06, 0.25],
                e * 0.48,
            )
            .bar(
                Coat::Cream,
                [e * 0.10, 1.10 + 0.003 * e, -0.06 + 0.002 * e],
                [0.24, 0.12, 0.12],
                0.0,
            );
    }
    // The snake that keeps the larder.
    for i in 0..9 {
        let t = i as f32 / 8.0;
        work = work.oval(
            Coat::Ochre,
            [
                -0.20 + 0.40 * t,
                0.26 + 0.07 * (t * 9.0).sin() + 0.18 * t,
                -0.070,
            ],
            [0.040, 0.026],
            0.02,
            0.9 * (t * 9.0).cos(),
        );
    }
    work = work.oval(Coat::Red, [0.235, 0.47, -0.074], [0.032, 0.020], 0.02, 0.0);
    let mut parts = vec![work.at([0.0; 3], id_quat())];
    parts.push(drum(0.055, 0.04, 10, [0.0, 0.065, -0.17], Coat::Tile));
    parts.push(cushion(
        [0.014, 0.034, 0.014],
        [1.0; 2],
        [5, 6],
        [0.0, 0.115, -0.17],
        Coat::Flame,
    ));
    Face::East.inside(
        FLOOR + 1.06,
        carried(parts, [2.15, 0.0, 0.0], id_quat(), 1.0),
    )
}

/// The ceiling and its beams, and the tiled roof over it.
fn over() -> Vec<Generator> {
    let mid = (FRONT + BACK) / 2.0;
    let deep = BACK - FRONT;
    let mut parts = vec![firm(slab(
        [2.0 * SIDE - 0.10, WALLS - CEILING, deep - 0.10],
        [0.0, (WALLS + CEILING) / 2.0 - 0.03, mid],
        Coat::CreamWall,
    ))];
    for x in row(5, 1.62) {
        parts.push(slab(
            [0.20, 0.20, deep - 2.0 * THICK + 0.04],
            [x, CEILING - 0.11, mid],
            Coat::Timber(0.20),
        ));
        for e in [-1.0, 1.0] {
            parts.push(slab(
                [0.025, 0.05, deep - 2.0 * THICK + 0.02],
                [x + e * 0.10, CEILING - 0.10, mid],
                Coat::Ochre,
            ));
        }
    }
    parts.extend(
        Gable {
            size: [deep + 0.96, 1.42, 2.0 * SIDE + 0.62],
            at: [0.0, WALLS + 0.015, mid],
            turn: FRAC_PI_2,
            field: Coat::Blue,
            courses: 6,
            crown: 0.34,
        }
        .build(),
    );
    // A gold round with a palmette in either gable.
    for e in [-1.0, 1.0] {
        let turn = quat_y(-e * FRAC_PI_2);
        let x = e * (SIDE + 0.31 - 0.24);
        parts.push(palmette(0.72).at([x, WALLS + 0.26, mid], turn));
    }
    // The smoke of the stove leaves by a clay pipe behind the ridge.
    parts.push(firm(slab(
        [0.56, 1.5, 0.56],
        [-3.1, WALLS + 0.95, mid + 1.35],
        Coat::CreamWall,
    )));
    parts.push(slab(
        [0.68, 0.10, 0.68],
        [-3.1, WALLS + 1.70, mid + 1.35],
        Coat::Cream,
    ));
    parts.push(drum(
        0.17,
        0.42,
        12,
        [-3.1, WALLS + 1.92, mid + 1.35],
        Coat::Tile,
    ));
    parts
}

/// The striped sail over the counter, on two painted columns.
fn sail() -> Vec<Generator> {
    let order = Order {
        radius: 0.12,
        height: 2.20,
        head: Head::Doric,
        dressed: true,
    };
    let z = FRONT - 1.75;
    let mut parts = order.stand(FLOOR, &[[-3.86, z], [0.98, z]], 0.0);
    parts.push(firm(slab(
        [5.20, 0.13, 0.14],
        [-1.44, FLOOR + 2.26, z],
        Coat::Cream,
    )));
    // Each breadth hangs in a shallow curve from the wall to the beam.
    let (from, to) = ([FLOOR + 2.84, FRONT + 0.02], [FLOOR + 2.35, z - 0.16]);
    let n = 9;
    let wide = 5.10 / n as f32;
    for i in 0..n {
        let x = -1.44 + wide * (i as f32 - (n - 1) as f32 / 2.0);
        let coat = [Coat::RedField, Coat::Cream][i % 2];
        let run: Vec<[f32; 2]> = (0..=4)
            .map(|k| {
                let t = k as f32 / 4.0;
                let sag = 0.16 * 4.0 * t * (1.0 - t);
                [
                    from[0] + (to[0] - from[0]) * t - sag,
                    from[1] + (to[1] - from[1]) * t,
                ]
            })
            .collect();
        for leg in run.windows(2) {
            let ([y0, z0], [y1, z1]) = (leg[0], leg[1]);
            let (dy, dz) = (y1 - y0, z1 - z0);
            parts.push(tipped(
                slab(
                    [wide, 0.016, dy.hypot(dz) + 0.012],
                    [x, (y0 + y1) / 2.0, (z0 + z1) / 2.0],
                    coat,
                ),
                quat_x(-(dy / dz).atan()),
            ));
        }
        parts.push(slab(
            [wide, 0.22, 0.018],
            [x, to[0] - 0.10, to[1] - 0.008],
            coat,
        ));
    }
    parts
}

/// The pavement's own things: the sign and a lamp by the door, a bench, a
/// cypress, and on the back a vine and the empties.
fn outside() -> Vec<Generator> {
    let mut parts = Vec::new();
    let sign = [3.72, FLOOR + 2.36, FRONT - 0.06];
    parts.push(jar_sign(0.40).at(sign, id_quat()));
    parts.extend(garland(
        [1.16, FLOOR + 2.90, FRONT - 0.05],
        [3.15, FLOOR + 2.90, FRONT - 0.05],
        0.20,
        0.085,
    ));
    // A bronze lamp on an arm, swaying a little.
    let hook = [1.10, FLOOR + 2.56, FRONT - 0.42];
    parts.push(
        Relief::new(1.0)
            .tube(
                Coat::Bronze,
                [0.0, 0.03, 0.44],
                [0.0, 0.03, -0.02],
                [0.018, 0.014],
            )
            .tube(
                Coat::Bronze,
                [0.0, -0.22, 0.40],
                [0.0, 0.02, 0.10],
                [0.014, 0.012],
            )
            .at(hook, id_quat()),
    );
    let bowl = plus(hook, [0.0, -0.34, 0.0]);
    parts.push(turning(
        drum(0.018, 0.05, 6, hook, Coat::Bronze),
        [1.0, 0.0, 0.0],
        windblown(6.0),
        vec![
            drum(0.010, 0.30, 5, plus(hook, [0.0, -0.17, 0.0]), Coat::Bronze),
            boss([0.11, 0.045, 0.11], [6, 14], bowl, Coat::Bronze),
            Fire::of(Blaze::Candle, 0.16)
                .lit(Lamp::Flame { over: 2.1 })
                .at(plus(bowl, [0.0, 0.05, 0.0]), 0x7E2F),
        ],
    ));
    // Somewhere to wait.
    let bench = [3.72, FLOOR, FRONT - 0.30];
    parts.push(firm(slab(
        [1.16, 0.40, 0.40],
        plus(bench, [0.0, 0.20, 0.0]),
        Coat::CreamWall,
    )));
    parts.push(firm(worn(
        [1.24, 0.07, 0.46],
        0.02,
        plus(bench, [0.0, 0.43, 0.0]),
        Coat::Marble,
    )));
    parts.push(seat(plus(bench, [0.0, 0.465, 0.0]), 2));
    // A clipped laurel in a pot, low enough to leave the sign to be seen.
    let pot = [3.90, FLOOR, FRONT - 1.62];
    parts.extend(ringed(
        &[(0.19, 0.0), (0.27, 0.32), (0.31, 0.34), (0.31, 0.42)],
        16,
        pot,
        finish([0.510, 0.185, 0.075], 0.9, 0.0),
    ));
    parts.extend(laurel(plus(pot, [0.0, 0.40, 0.0]), 1.05, 0.36, 5));
    parts.extend(dove([-2.2, WALLS + 1.58, 0.72], 0.5, Coat::Cream));

    // Behind: a vine on a trellis, jars that go back to the vineyard.
    let wall = BACK + 0.02;
    let mut vine = Relief::new(1.0);
    for i in 0..6 {
        let x = -1.9 + 0.76 * i as f32;
        vine = vine.bar(Coat::Bark, [x, 1.30, 0.0], [0.045, 2.60, 0.045], 0.0);
    }
    for up in [0.7, 1.35, 2.0, 2.52] {
        vine = vine.bar(Coat::Bark, [0.0, up, 0.022], [4.1, 0.045, 0.045], 0.0);
    }
    for (x, up) in [(-1.48, 1.31), (-0.42, 1.96), (0.64, 1.31), (1.55, 1.96)] {
        for k in 0..5 {
            let (dx, dy) = [
                (-0.05, 0.0),
                (0.05, 0.0),
                (0.0, -0.06),
                (0.03, -0.12),
                (0.0, -0.17),
            ][k];
            vine = vine.oval(
                Coat::Purple,
                [x + dx, up + dy, 0.060 + 0.0052 * k as f32],
                [0.045, 0.045],
                0.09,
                0.0,
            );
        }
    }
    parts.push(vine.at([-1.6, FLOOR, wall + 0.05], id_quat()));
    let mut leaves = Garden::new(0x71AE).sides(5);
    for (i, (x, up, long)) in [
        (-1.85, 2.53, 6.0),
        (-1.20, 2.53, 9.0),
        (-0.55, 2.53, 5.0),
        (0.05, 2.53, 8.0),
        (0.70, 2.53, 6.0),
        (1.25, 2.53, 10.0),
        (1.85, 2.53, 7.0),
        (-1.70, 1.36, 6.0),
        (-0.75, 2.01, 7.0),
        (0.40, 1.36, 6.0),
    ]
    .into_iter()
    .enumerate()
    {
        let at = [-1.6 + x, FLOOR + up, wall + 0.08];
        leaves = leaves.with(Plant::Nasturtium(long), at, 180.0 + 50.0 * jitter(i, 4));
    }
    parts.push(leaves.grown());
    for (i, (x, lean)) in [(1.55, 0.16), (1.95, 0.20), (2.35, 0.15)]
        .into_iter()
        .enumerate()
    {
        parts.extend(wine_jar(
            [x, FLOOR - 0.02, wall + 0.30],
            0.96 + 0.05 * (i % 2) as f32,
            quat_x(-lean),
            i % 2 == 1,
        ));
    }
    parts
}

/// What rises from a hot jar: many thin puffs, that run together into a
/// breath where a few thick ones stand in a room like balls of wool.
fn steam(pos: [f32; 3], seed: u64) -> Generator {
    as_smoke(
        Emitter {
            burst: 0,
            shape: EmitterShape::Cone {
                half_angle: Fp(0.16),
                height: Fp(0.05),
            },
            rate: 11.0,
            max: 30,
            life: (1.4, 2.4),
            speed: (0.16, 0.30),
            gravity: -0.02,
            accel: [0.03, 0.06, 0.02],
            drag: 0.5,
            size: (0.14, 0.44),
            start_color: [0.92, 0.94, 0.95, 0.10],
            end_color: [0.92, 0.94, 0.95, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: seed as u32,
                ..Default::default()
            }),
        }
        .at(pos, seed),
    )
}

/// A plain wine jar with a pointed foot that leans by `lean`, `pale` or red.
fn wine_jar(foot: [f32; 3], height: f32, lean: Fp4, pale: bool) -> Vec<Generator> {
    let r = height * 0.21;
    let clay = if pale {
        finish([0.620, 0.370, 0.190], 0.9, 0.0)
    } else {
        finish([0.510, 0.185, 0.075], 0.9, 0.0)
    };
    let outline = [
        (0.16, 0.0),
        (0.32, 0.11),
        (0.86, 0.36),
        (1.00, 0.52),
        (0.98, 0.64),
        (0.74, 0.76),
        (0.36, 0.83),
        (0.32, 0.94),
    ]
    .map(|(w, y)| (w * r, y * height));
    let mut parts = ringed(&outline, 16, [0.0; 3], clay.clone());
    parts.extend(ringed(
        &[(0.42 * r, 0.94 * height), (0.42 * r, height)],
        16,
        [0.0; 3],
        clay.clone(),
    ));
    for e in [-1.0, 1.0] {
        let bend = [[0.34, 0.91], [0.74, 0.90], [0.72, 0.74]]
            .map(|[out, up]| [e * out * r, up * height, 0.0, 0.11 * r]);
        for run in bend.windows(2) {
            parts.push(limb(run, [6, 2], clay.clone()));
        }
    }
    carried(parts, foot, lean, 1.0)
}

fn build_tree() -> Generator {
    let size = [2.0 * SIDE + 0.80, 9.5];
    let mid = -0.28;
    let pavement = firm(worn(
        [size[0], FLOOR + 0.05, size[1]],
        0.05,
        [0.0, (FLOOR - 0.05) / 2.0, mid],
        Coat::Paving,
    ));
    let mut parts = vec![slab(
        [
            2.0 * (SIDE - THICK) + 0.02,
            0.024,
            BACK - FRONT - 2.0 * THICK + 0.02,
        ],
        [0.0, FLOOR + 0.004, (FRONT + BACK) / 2.0],
        Coat::Lozenge(0.34),
    )];
    parts.extend(carried(
        stoop(FLOOR, 2.4, Coat::Stone),
        [DOOR.x, 0.0, mid - size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(door());
    parts.extend(counter());
    parts.extend(burning(kitchen()));
    parts.extend(garden_wall());
    parts.extend(painted_sides());
    parts.extend(guests());
    parts.extend(burning(lamp_ring([-1.62, FLOOR + 2.02, 1.40], 0.44, 6)));
    parts.extend(burning(lamp_ring([2.25, FLOOR + 2.08, 1.30], 0.26, 4)));
    parts.extend(shrine());
    parts.extend(over());
    parts.extend(sail());
    parts.extend(outside());
    parts.push(keeper(
        [-1.75, FLOOR, -1.45],
        1.0,
        ThemeArchetype::AncientClassical,
        0x7E20,
    ));
    housed(pavement, footing(size[0], size[1], [0.0, mid], 6.0), parts)
}
