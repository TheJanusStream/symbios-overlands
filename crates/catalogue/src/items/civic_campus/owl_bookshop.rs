//! Owl Bookshop - a Civic Campus secondary building one walks into (#2174).
//! A narrow house of red brick whose stepped gable carries an owl, a blue
//! shop front under a rose of coloured glass. Within, the room goes up into
//! the roof and the books go with it: two walls of them and a ladder on a
//! rail, a long table with green lamps, and coffee at the back.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::items::fx::chimney_smoke;
use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, hung, keeper, massed, pane, row, stoop,
};
use crate::items::util::{
    boss, carried, cushion, cut_round, drum, firm, footing, glow, hoop, id_quat, limb, nest, plus,
    quat_mul, quat_x, quat_y, quat_z, seat, slab, thrown, tipped, turning, windblown, worn,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit};
use crate::making::wrought::{P, Wrought, arc};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{CREAM, Coat, RED, brickwork, plaster};
use super::emblems::{fallen, lantern, open_book, owl};
use super::halls::{bench, pumpkins, tub};

type Draw = Wrought<Coat>;

pub struct OwlBookshop;

impl CatalogueEntry for OwlBookshop {
    fn slug(&self) -> &'static str {
        "owl_bookshop"
    }
    fn name(&self) -> &'static str {
        "Owl Bookshop"
    }
    fn description(&self) -> &'static str {
        "Walk in under the owl: books up into the roof, a ladder on a rail, green lamps on a long table, and coffee."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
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

const CLEARANCE: f32 = 6.5;
/// The floor over the ground: more than 0.3, or whoever lives here is stood on the land
/// under it.
const FLOOR: f32 = 0.34;
/// Half the house over its walls, and how thick they are. Heights are over
/// the floor from here on.
const HALF: [f32; 2] = [4.35, 3.55];
const THICK: f32 = 0.30;
/// Where the roof's underside leaves the walls, its ridge, and the flat
/// ceiling that cuts off its peak.
const EAVES: f32 = 3.10;
const RIDGE: f32 = 6.90;
const COLLAR: f32 = 5.16;
/// The courses of the stepped gables: the height of one, and half the width
/// of each.
const STEP: f32 = 0.66;
const STEPS: [f32; 7] = [4.52, 4.02, 3.28, 2.52, 1.77, 1.02, 0.46];

const SHOP: Opening = Opening::window(-1.25, 3.70, [0.62, 2.50]);
const DOOR: Opening = Opening::door(2.35, 1.26, 2.50);
/// How high the leaf is: over it is a light.
const LEAF: f32 = 2.14;
/// The windows of the right wall, along it from its middle.
const TALL: [Opening; 2] = [
    Opening::window(-0.75, 1.20, [0.95, 2.75]),
    Opening::window(1.45, 1.20, [0.95, 2.75]),
];
/// The rose: half across, and its middle.
const ROSE: f32 = 0.66;

/// One bay of shelves, how high the cases are, their boards, and how deep.
const BAY: f32 = 1.24;
const PITCH: f32 = 0.355;
const DEEP: f32 = 0.30;

/// Half the room's width under the roof at `y`.
fn under(y: f32) -> f32 {
    (RIDGE - y) / (RIDGE - EAVES) * HALF[0]
}

/// A stepped gable before the origin, over its wall: brick, a cap of stone on
/// every step; with the rose's square cut out of it, if it has one.
fn gable(rose: bool) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, half) in STEPS.into_iter().enumerate() {
        let foot = EAVES + STEP * i as f32;
        let holes = [Opening::door(0.0, 2.0 * ROSE, STEP)];
        let open = rose && (i == 1 || i == 2);
        let course = Wall {
            wide: 2.0 * half,
            tall: STEP,
            thick: THICK,
            openings: if open { &holes } else { &[] },
        }
        .of(brickwork(RED), plaster(CREAM));
        parts.extend(carried(course, [0.0, foot, 0.0], id_quat(), 1.0));
        let next = STEPS.get(i + 1).copied().unwrap_or(0.0);
        let wide = half - next + 0.10;
        for e in [-1.0, 1.0] {
            if i + 1 == STEPS.len() && e < 0.0 {
                continue;
            }
            let (x, wide) = if i + 1 == STEPS.len() {
                (0.0, 2.0 * half + 0.14)
            } else {
                (e * (half + 0.07 - wide / 2.0), wide)
            };
            parts.push(slab(
                [wide, 0.10, THICK + 0.14],
                [x, foot + STEP + 0.035, THICK / 2.0],
                Coat::Stone,
            ));
        }
    }
    parts
}

/// The rose: a wheel of eight petals of coloured glass in a ring of stone.
fn rose() -> Vec<Generator> {
    let mut w = Draw::new();
    // What is left of the square round the ring.
    let corner: Vec<P> = {
        let mut line = vec![
            [ROSE + 0.01, 0.0],
            [ROSE + 0.01, ROSE + 0.01],
            [0.0, ROSE + 0.01],
        ];
        let mut round = arc([0.0; 2], ROSE - 0.05, [0.0, FRAC_PI_2], 8);
        round.reverse();
        line.extend(round);
        line
    };
    for z in [0.06, THICK - 0.06] {
        let mut one = Draw::new();
        one.sheet(Coat::Stone, &corner, z);
        w.dialled(&one, 4);
    }
    w.annulus(
        Coat::Stone,
        [ROSE - 0.05, 0.11, THICK + 0.06],
        24,
        THICK / 2.0,
    );
    let mut glass = Draw::new();
    for (i, coat) in [Coat::Ruby, Coat::Cobalt].into_iter().enumerate() {
        let mut petal = Draw::new();
        let line: Vec<P> = [
            [0.0, 0.15],
            [0.085, 0.27],
            [0.145, 0.42],
            [0.11, 0.54],
            [0.0, 0.585],
            [-0.11, 0.54],
            [-0.145, 0.42],
            [-0.085, 0.27],
        ]
        .to_vec();
        petal.sheet(coat, &line, 0.13);
        petal.bar(Coat::Stone, [0.24, 0.57, 0.13], [0.055, 0.14, 0.13], 0.045);
        glass.set(&petal, [0.0; 3], quat_z(FRAC_PI_4 * i as f32));
    }
    w.dialled(&glass, 4);
    w.annulus(Coat::Stone, [0.15, 0.05, 0.09], 12, 0.13);
    w.coin(Coat::Amber, [0.14, 0.03], [0.0, 0.0, 0.13]);
    // The daylight it lets into the room, which its glass keeps to itself:
    // between the petals it is open.
    vec![w.part([0.0, EAVES + 2.0 * STEP, 0.0], id_quat())]
}

/// A window of white sashes in its opening, a stone sill and head.
fn sashes(hole: &Opening, panes: [u32; 2]) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let at = plus(hole.middle(), [0.0, 0.0, 0.12]);
    let mut frame = Draw::new();
    for e in [-1.0, 1.0] {
        frame.block(
            Coat::White,
            [0.07, tall, 0.16],
            [at[0] + e * (wide / 2.0 - 0.03), at[1], 0.14],
        );
        frame.block(
            Coat::White,
            [wide - 0.10, 0.07, 0.15],
            [at[0], at[1] + e * (tall / 2.0 - 0.03), 0.14],
        );
    }
    frame.block(
        Coat::Stone,
        [wide + 0.26, 0.11, 0.24],
        [at[0], hole.sill - 0.045, 0.05],
    );
    frame.block(
        Coat::Stone,
        [wide + 0.40, 0.26, 0.12],
        [at[0], hole.head + 0.12, 0.03],
    );
    frame.stump(
        Coat::Stone,
        [0.24, 0.34, 0.16],
        [at[0], hole.head + 0.15, 0.03],
        quat_x(PI),
        0.25,
    );
    // The board on its inside.
    frame.block(
        Coat::White,
        [wide + 0.12, 0.05, 0.16],
        [at[0], hole.sill + 0.01, THICK + 0.02],
    );
    vec![
        pane(
            at,
            [wide - 0.10, tall - 0.10],
            Coat::Sash(panes[0], panes[1]),
        ),
        frame.here(),
    ]
}

/// The walls up to the eaves, the gables over the two ends.
fn walls() -> Vec<Generator> {
    let [x, z] = HALF;
    let foot = FLOOR - 0.03;
    let wall = |wide: f32, openings: &[Opening]| {
        Wall {
            wide,
            tall: EAVES + 0.03,
            thick: THICK,
            openings,
        }
        .of(brickwork(RED), plaster(CREAM))
    };
    let mut front = wall(2.0 * x - 0.012, &[SHOP, DOOR]);
    front.extend(shop_front());
    let mut parts = carried(front, [0.0, foot, -z], id_quat(), 1.0);
    let mut over = gable(true);
    over.extend(rose());
    parts.extend(carried(over, [0.0, FLOOR, -z], id_quat(), 1.0));

    let mut back = wall(2.0 * x - 0.012, &[]);
    back.extend(carried(gable(false), [0.0, 0.03, 0.0], id_quat(), 1.0));
    parts.extend(carried(back, [0.0, foot, z], quat_y(PI), 1.0));

    // The ends stand a little within the sides, whose brick closes the corner.
    let deep = 2.0 * (z - THICK) + 0.05;
    let mut right = wall(deep, &TALL);
    for hole in &TALL {
        right.extend(sashes(hole, [3, 5]));
    }
    parts.extend(carried(right, [x, foot, 0.0], quat_y(-FRAC_PI_2), 1.0));
    parts.extend(carried(
        wall(deep, &[]),
        [-x, foot, 0.0],
        quat_y(FRAC_PI_2),
        1.0,
    ));
    // Stone up the corners, long and short, and a plinth.
    let mut quoins = Draw::new();
    for i in 0..5 {
        let [long, short] = if i % 2 == 0 {
            [0.46, 0.24]
        } else {
            [0.24, 0.46]
        };
        quoins.block(
            Coat::Stone,
            [long, 0.34, short],
            [
                0.04 - long / 2.0,
                0.34 + 0.60 * i as f32,
                0.04 - short / 2.0,
            ],
        );
    }
    for (e, f, turn) in [
        (1.0, 1.0, 0.0),
        (1.0, -1.0, FRAC_PI_2),
        (-1.0, -1.0, PI),
        (-1.0, 1.0, -FRAC_PI_2),
    ] {
        parts.push(quoins.part([e * x, FLOOR, f * z], quat_y(turn)));
    }
    parts
}

/// The shop's front in college blue: the great pane, the piers, the board
/// over them with a gilt book on it, and the door.
fn shop_front() -> Vec<Generator> {
    let blue = Coat::Blue;
    let mid = THICK / 2.0;
    let mut w = Draw::new();
    let [from, to] = [SHOP.x - SHOP.wide / 2.0, DOOR.x + DOOR.wide / 2.0];
    let between = (SHOP.x + SHOP.wide / 2.0 + DOOR.x - DOOR.wide / 2.0) / 2.0;
    for x in [from - 0.13, between, to + 0.13] {
        w.block(blue, [0.30, 2.66, 0.14], [x, 1.33, -0.05]);
        w.block(blue, [0.36, 0.16, 0.20], [x, 0.10, -0.06]);
        w.block(Coat::Gilt, [0.32, 0.05, 0.19], [x, 2.52, -0.06]);
        w.block(Coat::Wine, [0.16, 1.50, 0.16], [x, 1.55, -0.05]);
    }
    let long = to - from + 0.66;
    let middle = (from + to) / 2.0;
    w.block(blue, [long, 0.42, 0.18], [middle, 2.80, -0.07]);
    w.block(Coat::Gilt, [long - 0.2, 0.025, 0.20], [middle, 2.66, -0.07]);
    w.block(Coat::Gilt, [long - 0.2, 0.025, 0.20], [middle, 2.93, -0.07]);
    w.block(blue, [long + 0.20, 0.09, 0.34], [middle, 3.05, -0.12]);
    // Under the window.
    w.block(blue, [SHOP.wide, 0.52, 0.10], [SHOP.x, 0.33, -0.02]);
    for x in row(4, 0.88) {
        w.block(Coat::Wine, [0.72, 0.34, 0.10], [SHOP.x + x, 0.33, -0.03]);
    }
    w.block(
        Coat::White,
        [SHOP.wide + 0.02, 0.07, THICK + 0.22],
        [SHOP.x, SHOP.sill - 0.012, mid - 0.06],
    );
    for x in row(3, SHOP.wide / 2.0 - 0.02) {
        w.block(
            blue,
            [0.075, SHOP.head - SHOP.sill, 0.13],
            [SHOP.x + x, SHOP.middle()[1], 0.10],
        );
    }
    w.block(
        blue,
        [SHOP.wide, 0.08, 0.12],
        [SHOP.x, SHOP.head - 0.03, 0.10],
    );
    for e in [-1.0, 1.0] {
        w.block(
            blue,
            [0.09, DOOR.head, THICK + 0.04],
            [DOOR.x + e * (DOOR.wide / 2.0 - 0.035), DOOR.head / 2.0, mid],
        );
    }
    w.block(blue, [DOOR.wide, 0.09, THICK], [DOOR.x, LEAF + 0.085, mid]);
    let mut parts = vec![w.here()];
    for e in [-1.0, 1.0] {
        parts.push(pane(
            [SHOP.x + e * SHOP.wide / 4.0, SHOP.middle()[1], 0.10],
            [SHOP.wide / 2.0 - 0.06, SHOP.head - SHOP.sill - 0.04],
            super::coats::sash(super::coats::COLLEGE, [3, 2], 0.03, 0.014),
        ));
    }
    parts.push(pane(
        [DOOR.x, (LEAF + 0.12 + DOOR.head) / 2.0, mid],
        [DOOR.wide - 0.12, DOOR.head - LEAF - 0.12],
        super::coats::sash(super::coats::COLLEGE, [4, 1], 0.05, 0.03),
    ));
    // The book on the board, and a small owl at either end of it.
    parts.extend(carried(
        open_book(Coat::Gilt, false),
        [middle, 2.80, -0.19],
        quat_x(-FRAC_PI_2),
        0.50,
    ));

    // The leaf: glass over a panel, hung on the side of the wall.
    let wide = DOOR.wide - 0.17;
    let hinge = [DOOR.x + wide / 2.0, 0.045, mid + 0.06];
    let at = |x: f32, y: f32, z: f32| plus(hinge, [-x, y, z]);
    let mut leaf = Draw::new();
    for x in [0.055, wide - 0.055] {
        leaf.block(Coat::Wine, [0.11, LEAF, 0.05], at(x, LEAF / 2.0, 0.0));
    }
    for (y, high) in [(0.10, 0.20), (0.82, 0.12), (LEAF - 0.06, 0.12)] {
        leaf.block(
            Coat::Wine,
            [wide - 0.20, high, 0.046],
            at(wide / 2.0, y, 0.0),
        );
    }
    leaf.block(blue, [wide - 0.20, 0.60, 0.022], at(wide / 2.0, 0.49, 0.0));
    for z in [-0.045, 0.045] {
        leaf.block(Coat::Brass, [0.028, 0.34, 0.03], at(wide - 0.055, 1.10, z));
    }
    parts.push(hung(
        hinge,
        LEAF,
        -1.0,
        Swing::Inward,
        Coat::Brass,
        vec![
            leaf.here(),
            pane(
                at(wide / 2.0, 1.48, 0.0),
                [wide - 0.20, 1.20],
                super::coats::sash([0.25, 0.02, 0.022], [2, 3], 0.02, 0.03),
            ),
        ],
    ));
    parts
}

/// The roof: slates without, lime within, oak between, and the flat ceiling
/// that closes its peak.
fn roof() -> Vec<Generator> {
    let [x, z] = HALF;
    let fall = (RIDGE - EAVES) / x;
    let lean = fall.atan();
    let deep = 2.0 * (z - THICK) + 0.06;
    let mut parts = Vec::new();
    // Along the slope from the ridge to `out` past the wall.
    let plate = |e: f32, out: f32, [over, thick]: [f32; 2], deep: f32, coat: Coat| {
        let run = x + out;
        let long = run.hypot(run * fall);
        let mid = [e * run / 2.0, RIDGE - run * fall / 2.0];
        let up = over + thick / 2.0;
        // The courses of a slate lie along Z: turned a quarter.
        let part = slab(
            [deep, thick, long],
            [
                mid[0] + e * lean.sin() * up,
                FLOOR + mid[1] + lean.cos() * up,
                0.0,
            ],
            coat,
        );
        firm(tipped(part, quat_mul(quat_z(-e * lean), quat_y(FRAC_PI_2))))
    };
    for (i, e) in [-1.0, 1.0].into_iter().enumerate() {
        parts.push(plate(e, 0.0, [0.0, 0.06], deep, Coat::Canvas));
        parts.push(plate(
            e,
            0.38,
            [0.064 + 0.004 * i as f32, 0.14],
            deep - 0.05,
            Coat::Slate,
        ));
        // A gutter at its foot.
        let run = x + 0.40;
        parts.push(slab(
            [0.14, 0.11, deep],
            [e * run, FLOOR + RIDGE - run * fall + 0.09, 0.0],
            Coat::White,
        ));
    }
    parts.push(slab(
        [0.34, 0.14, deep],
        [0.0, FLOOR + RIDGE + 0.19, 0.0],
        Coat::Stone,
    ));
    parts.push(firm(slab(
        [2.0 * under(COLLAR) + 0.10, 0.08, deep],
        [0.0, FLOOR + COLLAR + 0.04, 0.0],
        Coat::Boards(0.20),
    )));
    // The frames that carry it: a pair of blades, a collar, and a brace to
    // either wall.
    let mut frame = Draw::new();
    for e in [-1.0, 1.0] {
        let on = |y: f32, drop: f32| [e * (under(y) - 0.02), y - drop, 0.0];
        frame.bar(Coat::Oak, on(EAVES + 0.02, 0.06), on(COLLAR, 0.05), 0.17);
        frame.bar(
            Coat::Oak,
            [e * (x - THICK + 0.02), EAVES - 0.75, 0.0],
            [e * (under(EAVES + 0.55) - 0.10), EAVES + 0.42, 0.0],
            0.12,
        );
    }
    frame.block(
        Coat::Oak,
        [2.0 * under(COLLAR) + 0.1, 0.20, 0.155],
        [0.0, COLLAR - 0.07, 0.0],
    );
    for z in row(3, 2.12) {
        parts.push(frame.part([0.0, FLOOR, z], id_quat()));
    }
    // The stack rides the back gable, on a stone under its foot, and its smoke.
    let stack = [2.15, FLOOR, z - 0.02];
    parts.push(firm(slab(
        [0.66, 4.3, 0.50],
        plus(stack, [0.0, 5.95, 0.0]),
        brickwork(RED),
    )));
    parts.push(slab(
        [0.80, 0.20, 0.56],
        plus(stack, [0.0, 3.76, 0.04]),
        Coat::Stone,
    ));
    parts.push(slab(
        [0.80, 0.13, 0.62],
        plus(stack, [0.0, 8.15, 0.0]),
        Coat::Stone,
    ));
    for dx in [-0.16, 0.16] {
        parts.push(drum(
            0.12,
            0.40,
            10,
            plus(stack, [dx, 8.38, 0.0]),
            Coat::Tile,
        ));
    }
    parts.push(chimney_smoke(plus(stack, [0.0, 8.6, 0.0]), 0x0B1));
    parts
}

/// Books on a board from the left end of a bay to its right, no two runs of
/// them alike: some lie, some lean.
fn books(salt: usize) -> Draw {
    const COVERS: [Coat; 9] = [
        Coat::Wine,
        Coat::Patina,
        Coat::Leather,
        Coat::Paper,
        Coat::Blue,
        Coat::Gold,
        Coat::Moss,
        Coat::Scarlet,
        Coat::Russet,
    ];
    let mut w = Draw::new();
    let end = BAY / 2.0 - 0.05;
    let mut x = -end;
    let mut i = 0;
    while x < end - 0.09 {
        let k = i * 7 + salt * 5;
        let thick = 0.050 + 0.012 * (k % 4) as f32;
        let high = 0.215 + 0.014 * ((k * 3) % 6) as f32;
        let deep = 0.19 + 0.012 * (k % 3) as f32;
        let coat = COVERS[(i * 4 + i * i / 5 + salt * 3) % 9];
        if (i + salt) % 11 == 6 {
            // A few that lie on one another, and a gap over them.
            for j in 0..3 {
                w.block(
                    COVERS[(k + j * 4) % 9],
                    [0.24 - 0.02 * j as f32, 0.045, 0.18],
                    [x + 0.13, 0.024 + 0.046 * j as f32, 0.01],
                );
            }
            x += 0.27;
        } else {
            w.block(
                coat,
                [thick, high, deep],
                [x + thick / 2.0, high / 2.0, 0.0],
            );
            x += thick + 0.002;
        }
        i += 1;
    }
    w
}

/// A bookcase against a wall behind the origin, looking to the front: rows
/// of bays from the floor up, each row as many as `bays` says.
fn bookcase(bays: &[usize], salt: usize) -> Vec<Generator> {
    let most = bays[0];
    let wide = BAY * most as f32;
    let foot = 0.50;
    let mut parts = vec![
        firm(slab(
            [wide + 0.06, foot, DEEP + 0.10],
            [0.0, foot / 2.0, -DEEP / 2.0 - 0.03],
            Coat::Oak,
        )),
        slab(
            [wide + 0.10, 0.045, DEEP + 0.16],
            [0.0, foot + 0.02, -DEEP / 2.0 - 0.03],
            Coat::Oak,
        ),
    ];
    let mut w = Draw::new();
    for x in row(most, BAY) {
        for e in [-1.0, 1.0] {
            w.block(
                Coat::Leather,
                [BAY / 2.0 - 0.10, 0.34, 0.03],
                [x + e * BAY / 4.0, 0.25, -DEEP - 0.08],
            );
            w.coin(
                Coat::Brass,
                [0.018, 0.04],
                [x + e * 0.07, 0.27, -DEEP - 0.10],
            );
        }
    }
    let runs: Vec<Draw> = (0..4).map(|i| books(i + salt)).collect();
    let y = |k: usize| foot + 0.04 + PITCH * k as f32;
    for (k, &n) in bays.iter().enumerate() {
        let long = BAY * n as f32;
        for (j, x) in row(n, BAY).enumerate() {
            w.set(
                &runs[(k * 3 + j * 5 + salt) % 4],
                [x, y(k), -DEEP / 2.0 - 0.01],
                // Turned about, a run is another one.
                if (k + j) % 2 == 0 {
                    id_quat()
                } else {
                    quat_y(PI)
                },
            );
        }
        w.block(
            Coat::Oak,
            [long + 0.03, 0.035, DEEP],
            [0.0, y(k + 1) - 0.019, -DEEP / 2.0],
        );
    }
    // The uprights, each as high as the rows it stands beside.
    for j in 0..=most {
        let x = BAY * (j as f32 - most as f32 / 2.0);
        let rows = bays
            .iter()
            .filter(|&&n| x.abs() <= BAY * n as f32 / 2.0 + 0.01)
            .count();
        let high = PITCH * rows as f32;
        parts.push(firm(slab(
            [0.05, high, DEEP + 0.02],
            [x, foot + 0.03 + high / 2.0, -DEEP / 2.0 - 0.004],
            Coat::Oak,
        )));
    }
    w.block(
        Coat::Leather,
        [wide, PITCH * 7.0, 0.02],
        [0.0, y(0) + PITCH * 3.5, -0.012],
    );
    parts.push(w.here());
    parts
}

/// The brass rail before the long case, and the ladder that runs on it.
fn ladder(long: f32) -> Vec<Generator> {
    let high = 2.78;
    let out = -DEEP - 0.07;
    let mut w = Draw::new();
    w.rod(
        Coat::Brass,
        [-long / 2.0, high, out],
        [long / 2.0, high, out],
        0.018,
        0.0,
    );
    for x in row(5, (long - 0.3) / 4.0) {
        w.rod(Coat::Brass, [x, high, out], [x, high, -0.05], 0.014, 0.0);
    }
    let x = -0.55;
    let foot = out - 0.72;
    for e in [-1.0, 1.0] {
        w.bar(
            Coat::OldStone,
            [x + e * 0.24, 0.05, foot],
            [x + e * 0.20, high + 0.10, out - 0.03],
            0.055,
        );
        w.coin(Coat::Brass, [0.055, 0.03], [x + e * 0.24, 0.055, foot]);
    }
    for i in 0..8 {
        let t = (i as f32 + 0.8) / 8.6;
        w.block(
            Coat::OldStone,
            [0.44, 0.030, 0.10],
            [x, high * t, foot + (out - foot) * t],
        );
    }
    vec![w.here()]
}

/// A lamp with a green shade on a brass foot, on the origin. The one that is
/// `real` lights the table.
fn green_lamp(real: bool) -> Vec<Generator> {
    let bulb = cushion(
        [0.105, 0.028, 0.045],
        [0.8; 2],
        [6, 12],
        [0.0, 0.345, 0.0],
        glow([1.0, 0.74, 0.42], 1.7),
    );
    vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.09, 0.0),
                (0.085, 0.02),
                (0.02, 0.035),
                (0.012, 0.33),
                (0.0, 0.33),
            ],
            14,
            [0.0; 3],
            Coat::Brass,
        ),
        cushion(
            [0.165, 0.060, 0.085],
            [0.8, 0.7],
            [8, 16],
            [0.0, 0.405, 0.0],
            glow([0.030, 0.24, 0.085], 0.35),
        ),
        if real {
            lit(bulb, Lamp::Bulb { over: 1.6 })
        } else {
            bulb
        },
        boss([0.018; 3], [5, 8], [0.0, 0.475, 0.0], Coat::Brass),
    ]
}

/// The long table with its chairs, its lamps, and what somebody was reading.
fn reading_table(joinery: &Joinery) -> Vec<Generator> {
    let [wide, high, deep] = [2.50, 0.76, 0.95];
    let mut parts = joinery.table([wide, high, deep]);
    parts.push(slab(
        [wide - 0.30, 0.012, deep - 0.28],
        [0.0, high + 0.004, 0.0],
        Coat::Moss,
    ));
    let top = high + 0.010;
    for (x, real) in [(-0.62, true), (0.62, false)] {
        parts.extend(carried(green_lamp(real), [x, top, 0.0], id_quat(), 1.0));
    }
    let chair = joinery.chair();
    for (x, z, turn) in [
        (-0.66, -0.72, PI + 0.10),
        (0.60, -0.72, PI - 0.06),
        (-0.60, 0.72, 0.05),
        (0.66, 0.76, -0.12),
    ] {
        parts.extend(carried(chair.clone(), [x, 0.0, z], quat_y(turn), 1.0));
    }
    for (x, z, turn, cover) in [
        (-0.58, -0.26, PI + 0.1, Coat::Wine),
        (0.72, 0.27, -0.15, Coat::Blue),
    ] {
        parts.extend(carried(
            open_book(cover, true),
            [x, top, z],
            quat_y(turn),
            0.36,
        ));
    }
    let mut w = Draw::new();
    for (i, coat) in [Coat::Leather, Coat::Moss, Coat::Scarlet, Coat::Paper]
        .into_iter()
        .enumerate()
    {
        w.block_turned(
            coat,
            [0.25 - 0.015 * i as f32, 0.042, 0.18],
            [0.02, top + 0.022 + 0.043 * i as f32, 0.10],
            quat_y([0.1, -0.15, 0.3, 0.0][i]),
        );
    }
    parts.push(w.here());
    parts.extend(cup([0.30, top, -0.28]));
    parts
}

/// A cup on its saucer, on `foot`.
fn cup(foot: [f32; 3]) -> Vec<Generator> {
    let mut w = Draw::new();
    w.drum(
        Coat::White,
        [0.065, 0.010],
        [0.0, 0.006, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::White,
        [0.042, 0.055],
        [0.0, 0.038, 0.0],
        quat_x(PI),
        0.3,
    );
    w.drum(
        Coat::Leather,
        [0.036, 0.006],
        [0.0, 0.065, 0.0],
        id_quat(),
        0.0,
    );
    vec![w.part(foot, id_quat())]
}

/// An armchair of old leather, its wings round who sits in it.
fn armchair() -> Vec<Generator> {
    let hide = Coat::Leather;
    let mut parts = vec![
        firm(slab([0.62, 0.24, 0.62], [0.0, 0.22, 0.0], hide)),
        cushion(
            [0.28, 0.085, 0.29],
            [0.4, 0.3],
            [6, 14],
            [0.0, 0.39, -0.03],
            Coat::Wine,
        ),
        firm(tipped(
            cushion(
                [0.33, 0.44, 0.10],
                [0.35, 0.3],
                [8, 16],
                [0.0, 0.74, 0.31],
                hide,
            ),
            quat_x(0.14),
        )),
        seat([0.0, 0.475, -0.04], 1),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(cushion(
            [0.095, 0.17, 0.33],
            [0.5, 0.3],
            [8, 12],
            [e * 0.37, 0.47, 0.0],
            hide,
        )));
        parts.push(tipped(
            cushion(
                [0.055, 0.25, 0.15],
                [0.6; 2],
                [6, 10],
                [e * 0.34, 0.92, 0.22],
                hide,
            ),
            quat_x(0.14),
        ));
        for z in [-0.24, 0.26] {
            parts.push(drum(0.025, 0.12, 6, [e * 0.27, 0.06, z], Coat::Oak));
        }
    }
    parts
}

/// The world on its stand, as high as a child.
fn globe() -> Vec<Generator> {
    let at = [0.0, 0.84, 0.0];
    let lean = quat_z(0.41);
    let mut w = Draw::new();
    for turn in [0.3, 0.3 + TAU / 3.0, 0.3 + 2.0 * TAU / 3.0] {
        let (s, c) = f32::sin_cos(turn);
        w.cane(
            Coat::Oak,
            &[
                [0.24 * c, 0.0, 0.24 * s, 0.020],
                [0.10 * c, 0.22, 0.10 * s, 0.026],
                [0.33 * c, 0.80, 0.33 * s, 0.022],
            ],
        );
    }
    w.drum(Coat::Oak, [0.10, 0.04], [0.0, 0.23, 0.0], id_quat(), 0.0);
    vec![
        w.here(),
        firm(boss([0.29; 3], [12, 20], at, Coat::Patina)),
        // Its lands, as far as one knows them: caps that stand a little out of
        // the sea.
        boss(
            [0.23, 0.25, 0.235],
            [10, 18],
            plus(at, [0.03, 0.02, -0.062]),
            Coat::Gold,
        ),
        boss(
            [0.235, 0.20, 0.23],
            [10, 18],
            plus(at, [0.055, -0.07, 0.045]),
            Coat::Gold,
        ),
        boss(
            [0.235, 0.22, 0.20],
            [10, 18],
            plus(at, [-0.060, 0.045, 0.035]),
            Coat::Gold,
        ),
        hoop(
            [0.345, 0.024],
            [6, 24],
            plus(at, [0.0, 0.0, 0.0]),
            Coat::Oak,
        ),
        tipped(
            hoop([0.315, 0.013], [5, 24], at, Coat::Brass),
            quat_mul(quat_y(0.6), quat_mul(lean, quat_x(FRAC_PI_2))),
        ),
    ]
}

/// The coffee counter at the back, whoever serves behind it: a marble top,
/// the brass machine, a dome with a cake, cups.
fn counter() -> Vec<Generator> {
    let [wide, high, deep] = [2.20, 1.06, 0.58];
    let mut parts = vec![
        firm(slab(
            [wide, high - 0.05, deep - 0.14],
            [0.0, (high - 0.05) / 2.0, 0.04],
            Coat::Patina,
        )),
        firm(slab(
            [wide + 0.12, 0.055, deep],
            [0.0, high - 0.027, 0.0],
            Coat::Paper,
        )),
        slab(
            [wide + 0.02, 0.11, deep - 0.11],
            [0.0, 0.055, 0.04],
            Coat::Oak,
        ),
    ];
    let mut w = Draw::new();
    for x in row(4, 0.53) {
        w.block(Coat::Gilt, [0.44, 0.70, 0.01], [x, 0.56, -0.182]);
        w.block(Coat::Patina, [0.41, 0.67, 0.02], [x, 0.56, -0.184]);
    }
    // The machine: a drum on its side between two cheeks, its taps, a rail
    // of cups on it.
    let m = [0.55, high, 0.03];
    w.block(Coat::Steel, [0.62, 0.06, 0.40], plus(m, [0.0, 0.03, 0.0]));
    let across = |r: f32, long: f32, x: f32, coat: Coat| {
        let half = long / 2.0;
        tipped(
            cut_round(
                &[(0.0, -half), (r, -half), (r, half), (0.0, half)],
                20,
                plus(m, [x, 0.34, 0.0]),
                coat,
            ),
            quat_z(FRAC_PI_2),
        )
    };
    parts.push(across(0.15, 0.54, 0.0, Coat::Brass));
    for e in [-1.0, 1.0] {
        parts.push(across(0.175, 0.035, e * 0.275, Coat::Wine));
        w.block(
            Coat::Steel,
            [0.05, 0.16, 0.05],
            plus(m, [e * 0.20, 0.12, -0.02]),
        );
        w.block(
            Coat::Steel,
            [0.045, 0.05, 0.14],
            plus(m, [e * 0.12, 0.26, 0.18]),
        );
        w.drum(
            Coat::Oak,
            [0.018, 0.12],
            plus(m, [e * 0.12, 0.23, 0.28]),
            quat_x(FRAC_PI_2),
            0.0,
        );
    }
    w.block(Coat::Brass, [0.56, 0.015, 0.22], plus(m, [0.0, 0.50, 0.0]));
    for i in 0..5 {
        w.drum(
            Coat::White,
            [0.040, 0.06],
            plus(m, [-0.20 + 0.10 * i as f32, 0.54, 0.02 * (i % 2) as f32]),
            quat_x(PI),
            0.25,
        );
    }
    // A cake with a slice gone, biscuits in a jar.
    let cake = [-0.62, high, -0.02];
    w.drum(
        Coat::Brass,
        [0.06, 0.09],
        plus(cake, [0.0, 0.045, 0.0]),
        id_quat(),
        0.5,
    );
    w.drum(
        Coat::White,
        [0.17, 0.014],
        plus(cake, [0.0, 0.095, 0.0]),
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Leather,
        [0.13, 0.09],
        plus(cake, [0.0, 0.145, 0.0]),
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Paper,
        [0.133, 0.016],
        plus(cake, [0.0, 0.195, 0.0]),
        id_quat(),
        0.0,
    );
    parts.push(w.here());
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.075, 0.0),
            (0.08, 0.17),
            (0.06, 0.20),
            (0.07, 0.22),
            (0.02, 0.25),
            (0.0, 0.25),
        ],
        14,
        [-0.22, high, 0.06],
        Coat::Amber,
    ));
    parts.extend(cup([0.04, high, -0.12]));
    parts
}

/// The shelf of cups and tins behind whoever serves, against the back wall.
fn cups() -> Vec<Generator> {
    let wide = 2.0;
    let mut parts = vec![firm(slab(
        [wide, 0.90, 0.36],
        [0.0, 0.45, -0.18],
        Coat::Patina,
    ))];
    let mut w = Draw::new();
    w.block(Coat::Oak, [wide + 0.06, 0.05, 0.42], [0.0, 0.925, -0.19]);
    for y in [1.42, 1.86] {
        w.block(Coat::Oak, [wide, 0.04, 0.24], [0.0, y, -0.12]);
        for x in row(3, 0.9) {
            w.block(Coat::Brass, [0.03, 0.16, 0.18], [x, y - 0.09, -0.09]);
        }
    }
    let mut small = Draw::new();
    small.drum(
        Coat::White,
        [0.042, 0.075],
        [0.0, 0.038, 0.0],
        quat_x(PI),
        0.28,
    );
    for x in row(9, 0.21) {
        w.set(&small, [x, 1.44, -0.13], id_quat());
    }
    for (i, x) in row(6, 0.31).enumerate() {
        let coat = [
            Coat::Wine,
            Coat::Gold,
            Coat::Moss,
            Coat::Blue,
            Coat::Russet,
            Coat::Patina,
        ][i];
        w.drum(coat, [0.085, 0.20], [x, 1.98, -0.12], id_quat(), 0.0);
        w.drum(Coat::Brass, [0.088, 0.03], [x, 2.09, -0.12], id_quat(), 0.0);
    }
    for (i, x) in row(3, 0.6).enumerate() {
        w.block(
            [Coat::Canvas, Coat::Wine, Coat::Canvas][i],
            [0.26, 0.34, 0.20],
            [x, 1.12, -0.18],
        );
    }
    parts.push(w.here());
    parts
}

/// A ring of brass on three chains, six candles of glass on it, and one
/// light for all of them.
fn chandelier(hook: [f32; 3], drop: f32) -> Vec<Generator> {
    let at = plus(hook, [0.0, -drop, 0.0]);
    let r = 0.58;
    let mut w = Draw::new();
    let mut arm = Draw::new();
    arm.cane(
        Coat::Brass,
        &[
            [0.0, -0.10, 0.0, 0.016],
            [0.30, -0.16, 0.0, 0.014],
            [r, 0.0, 0.0, 0.012],
        ],
    );
    arm.drum(Coat::Brass, [0.055, 0.03], [r, 0.02, 0.0], id_quat(), 0.0);
    arm.drum(Coat::Paper, [0.020, 0.10], [r, 0.08, 0.0], id_quat(), 0.0);
    w.round(&arm, 6, 0.2);
    w.rod(Coat::Brass, [0.0, -0.20, 0.0], [0.0, drop, 0.0], 0.014, 0.0);
    let mut parts = vec![
        w.part(at, id_quat()),
        thrown(
            &[
                (0.0, -0.30),
                (0.03, -0.26),
                (0.10, -0.14),
                (0.05, 0.0),
                (0.03, 0.12),
                (0.0, 0.14),
            ],
            14,
            at,
            Coat::Brass,
        ),
    ];
    for i in 0..6 {
        let turn = 0.2 + TAU * i as f32 / 6.0;
        let flame = boss(
            [0.030, 0.055, 0.030],
            [6, 8],
            plus(at, [r * turn.cos(), 0.18, -r * turn.sin()]),
            glow([1.0, 0.70, 0.38], 2.2),
        );
        parts.push(if i == 0 {
            crate::making::light::lit_at(
                flame,
                Lamp::Bulb { over: 2.9 },
                plus(at, [0.0, -0.35, 0.0]),
            )
        } else {
            flame
        });
    }
    parts
}

/// Everything in the room.
fn furniture(joinery: &Joinery) -> Vec<Generator> {
    let [x, z] = HALF.map(|half| half - THICK);
    let on = |x: f32, z: f32| [x, FLOOR + 0.012, z];
    let mut parts = Vec::new();
    // Books up the left wall, and up the back one into the roof.
    let mut left = bookcase(&[5; 7], 0);
    left.extend(ladder(5.0 * BAY));
    parts.extend(carried(left, on(-x, 0.10), quat_y(-FRAC_PI_2), 1.0));
    parts.extend(carried(
        bookcase(&[4, 4, 4, 4, 4, 4, 4, 2, 2, 2, 2], 2),
        on(-x + DEEP + 0.08 + 2.0 * BAY, z),
        id_quat(),
        1.0,
    ));

    parts.push(slab(
        [3.5, 0.016, 2.5],
        plus(on(-1.05, -0.15), [0.0, 0.004, 0.0]),
        Coat::RedCloth,
    ));
    parts.push(slab(
        [3.1, 0.022, 2.1],
        plus(on(-1.05, -0.15), [0.0, 0.004, 0.0]),
        Coat::BlueCloth,
    ));
    parts.extend(burning(carried(
        reading_table(joinery),
        plus(on(-1.05, -0.15), [0.0, 0.01, 0.0]),
        id_quat(),
        1.0,
    )));

    // Two chairs under the tall windows, a little table between them.
    for (cz, turn) in [(-1.62, FRAC_PI_2 + 0.30), (-0.15, FRAC_PI_2 - 0.30)] {
        parts.extend(carried(armchair(), on(x - 0.55, cz), quat_y(turn), 1.0));
    }
    let table = on(x - 0.42, -0.89);
    parts.push(firm(drum(
        0.23,
        0.035,
        16,
        plus(table, [0.0, 0.54, 0.0]),
        Coat::Oak,
    )));
    parts.push(drum(
        0.028,
        0.54,
        8,
        plus(table, [0.0, 0.27, 0.0]),
        Coat::Oak,
    ));
    parts.push(drum(
        0.15,
        0.03,
        12,
        plus(table, [0.0, 0.016, 0.0]),
        Coat::Oak,
    ));
    parts.extend(cup(plus(table, [-0.06, 0.558, 0.05])));
    parts.push(
        {
            let mut w = Draw::new();
            w.block(Coat::Blue, [0.17, 0.035, 0.12], [0.07, 0.018, -0.07]);
            w
        }
        .part(plus(table, [0.0, 0.558, 0.0]), quat_y(0.4)),
    );

    parts.extend(carried(counter(), on(2.85, 1.05), id_quat(), 1.0));
    parts.extend(carried(cups(), on(2.92, z), id_quat(), 1.0));
    let hang = [2.75, FLOOR + 3.02, 1.05];
    parts.push(drum(
        0.008,
        2.14,
        5,
        plus(hang, [0.0, 0.47, 0.0]),
        Coat::Iron,
    ));
    parts.push(cut_round(
        &[
            (0.24, 0.0),
            (0.245, 0.01),
            (0.09, 0.15),
            (0.04, 0.22),
            (0.0, 0.22),
        ],
        20,
        plus(hang, [0.0, -0.80, 0.0]),
        Coat::Moss,
    ));
    parts.extend(burning(vec![lit(
        boss(
            [0.085; 3],
            [8, 12],
            plus(hang, [0.0, -0.80, 0.0]),
            glow([1.0, 0.74, 0.42], 1.7),
        ),
        Lamp::Bulb { over: 2.1 },
    )]));
    parts.extend(burning(chandelier(
        [-1.05, FLOOR + COLLAR - 0.15, 0.0],
        1.75,
    )));

    // The window: what is new lies open on the board, and the cat with it.
    let board = [SHOP.x, FLOOR + 0.60, -z + 0.20];
    parts.push(firm(slab([3.6, 0.05, 0.46], board, Coat::White)));
    parts.push(firm(slab(
        [3.5, 0.56, 0.40],
        plus(board, [0.0, -0.31, 0.0]),
        Coat::Patina,
    )));
    for (dx, cover, turn) in [
        (-1.35, Coat::Scarlet, 0.2),
        (-0.55, Coat::Blue, -0.1),
        (1.05, Coat::Moss, 0.15),
    ] {
        parts.extend(carried(
            open_book(cover, true),
            plus(board, [dx, 0.05, 0.06]),
            quat_mul(quat_y(turn), quat_x(-0.35)),
            0.44,
        ));
    }
    parts.extend(carried(
        cat(),
        plus(board, [0.28, 0.025, 0.02]),
        quat_y(0.5),
        1.0,
    ));
    parts.extend(panelling());
    parts.extend(map_and_clock());
    parts.extend(carried(globe(), on(0.95, -2.60), quat_y(0.4), 1.0));
    parts
}

/// Green boards under a white rail, where no case hides the wall.
fn panelling() -> Vec<Generator> {
    let [x, z] = HALF.map(|half| half - THICK);
    let run = |long: f32, boards: usize| {
        let mut w = Draw::new();
        w.block(
            Coat::Patina,
            [long - 0.02, 0.86, 0.030],
            [0.0, 0.43, -0.012],
        );
        for bx in row(boards, long / boards as f32) {
            w.block(
                Coat::Patina,
                [long / boards as f32 - 0.11, 0.56, 0.018],
                [bx, 0.46, -0.032],
            );
        }
        w.block(Coat::White, [long, 0.05, 0.065], [0.0, 0.875, -0.026]);
        w.block(Coat::White, [long, 0.11, 0.050], [0.0, 0.062, -0.022]);
        w
    };
    vec![
        run(2.0 * z, 11).part([x, FLOOR, 0.0], quat_y(FRAC_PI_2)),
        run(0.98, 2).part([1.15, FLOOR, -z], quat_y(PI)),
        run(0.93, 2).part([3.505, FLOOR, -z], quat_y(PI)),
    ]
}

/// The map of some coast over the shelf of cups, and the clock over the
/// shop's window.
fn map_and_clock() -> Vec<Generator> {
    let z = HALF[1] - THICK;
    let mut map = Draw::new();
    map.block(Coat::Gilt, [1.26, 0.86, 0.040], [0.0, 0.0, -0.015]);
    map.block(Coat::Patina, [1.14, 0.74, 0.030], [0.0, 0.0, -0.026]);
    let coast = |middle: P, [wide, high]: [f32; 2], salt: f32| -> Vec<P> {
        (0..14)
            .map(|i| {
                let turn = TAU * i as f32 / 14.0;
                let far = 1.0 + 0.16 * (turn * 3.0 + salt).sin() + 0.10 * (turn * 5.0).cos();
                [
                    middle[0] + wide * far * turn.cos(),
                    middle[1] + high * far * turn.sin(),
                ]
            })
            .collect()
    };
    map.sheet(
        Coat::Paper,
        &coast([-0.24, 0.03], [0.20, 0.23], 0.4),
        -0.047,
    );
    map.sheet(Coat::Gold, &coast([0.26, 0.12], [0.17, 0.11], 2.0), -0.048);
    map.sheet(
        Coat::Russet,
        &coast([0.22, -0.20], [0.10, 0.07], 4.0),
        -0.049,
    );
    let mut clock = Draw::new();
    clock.coin(Coat::Gilt, [0.33, 0.05], [0.0, 0.0, -0.020]);
    clock.coin(Coat::Blue, [0.295, 0.03], [0.0, 0.0, -0.040]);
    for i in 0..12 {
        let turn = TAU * i as f32 / 12.0;
        let (s, c) = turn.sin_cos();
        clock.block_turned(
            Coat::Gilt,
            [0.018, if i % 3 == 0 { 0.065 } else { 0.035 }, 0.008],
            [0.245 * s, 0.245 * c, -0.058],
            quat_z(-turn),
        );
    }
    clock.block_turned(
        Coat::Gilt,
        [0.026, 0.16, 0.008],
        [-0.055, 0.045, -0.060],
        quat_z(0.9),
    );
    clock.block_turned(
        Coat::Gilt,
        [0.018, 0.22, 0.008],
        [0.062, 0.085, -0.066],
        quat_z(-0.63),
    );
    vec![
        map.part([2.72, FLOOR + 2.72, z], id_quat()),
        clock.part([SHOP.x, FLOOR + 3.08, -z], quat_y(PI)),
    ]
}

/// The shop's cat, asleep in the window: a ring of itself, its tail round it.
fn cat() -> Vec<Generator> {
    let fur = Coat::Gold;
    let mut parts = vec![
        boss([0.175, 0.088, 0.125], [10, 16], [0.03, 0.080, 0.0], fur),
        boss([0.090, 0.082, 0.085], [8, 14], [0.13, 0.078, 0.050], fur),
        boss([0.064, 0.054, 0.056], [8, 14], [-0.155, 0.078, 0.065], fur),
        boss(
            [0.030, 0.022, 0.024],
            [6, 10],
            [-0.172, 0.062, 0.108],
            Coat::White,
        ),
        limb(
            &[
                [0.19, 0.034, 0.05, 0.030],
                [0.16, 0.028, 0.14, 0.026],
                [0.04, 0.026, 0.175, 0.024],
                [-0.08, 0.024, 0.150, 0.016],
            ],
            [7, 3],
            fur,
        ),
    ];
    for x in [-0.190, -0.118] {
        parts.push(cut_round(
            &[(0.0, 0.0), (0.021, 0.0), (0.002, 0.048), (0.0, 0.048)],
            5,
            [x, 0.113, 0.058],
            fur,
        ));
    }
    parts
}

/// A book of gilt and blue on an iron arm, the sign of the house.
fn sign() -> Vec<Generator> {
    let root = [3.75, FLOOR + 3.62, -HALF[1]];
    let tip = plus(root, [0.0, 0.0, -1.05]);
    let mut arm = Draw::new();
    arm.bar(Coat::Iron, plus(root, [0.0, 0.0, 0.05]), tip, 0.045);
    arm.bar(
        Coat::Iron,
        plus(root, [0.0, -0.42, 0.05]),
        plus(root, [0.0, -0.02, -0.55]),
        0.030,
    );
    arm.block(Coat::Gilt, [0.09; 3], tip);
    let hang = plus(root, [0.0, -0.02, -0.62]);
    let mut book = Draw::new();
    for z in [-0.20, 0.20] {
        book.rod(
            Coat::Iron,
            plus(hang, [0.0, 0.0, z]),
            plus(hang, [0.0, -0.14, z]),
            0.010,
            0.0,
        );
    }
    let mut parts = vec![book.here()];
    // It stands open, its back to the street: covers, leaves and a ribbon.
    for e in [-1.0, 1.0] {
        let turn = quat_y(e * 0.42);
        parts.push(tipped(
            slab(
                [0.045, 0.60 + 0.006 * e, 0.46],
                plus(hang, [e * 0.085, -0.44, 0.0]),
                Coat::Gilt,
            ),
            turn,
        ));
        parts.push(tipped(
            slab(
                [0.055, 0.52 + 0.006 * e, 0.39],
                plus(hang, [e * 0.065, -0.44, 0.0]),
                Coat::Paper,
            ),
            turn,
        ));
    }
    vec![
        arm.here(),
        turning(
            drum(0.022, 0.05, 8, hang, Coat::Iron),
            [0.0, 0.0, 1.0],
            windblown(7.0),
            parts,
        ),
    ]
}

/// A creeper gone red up a wall at the origin, `rows` from the ground up, each
/// so many cards of leaves wide; it climbs toward `lean`.
fn vine(rows: &[usize], lean: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (k, &n) in rows.iter().enumerate() {
        for (j, x) in row(n, 0.86).enumerate() {
            let i = k * 3 + j * 2;
            parts.push(tipped(
                pane(
                    [
                        x + lean * 0.16 * k as f32,
                        0.52 + 0.80 * k as f32 + 0.07 * (i % 3) as f32,
                        -0.045 - 0.009 * (i % 5) as f32 - 0.004 * (k % 2) as f32,
                    ],
                    [1.36; 2],
                    Coat::Creeper,
                ),
                quat_mul(quat_z(0.22 * (i % 4) as f32 - 0.33), quat_x(-FRAC_PI_2)),
            ));
        }
    }
    parts
}

/// What stands before the door and behind the house.
fn outside() -> Vec<Generator> {
    let [x, z] = HALF;
    let ground = |x: f32, z: f32| [x, FLOOR, z];
    let mut parts = Vec::new();
    // A barrow of books nobody has to come in for.
    let mut cart = Draw::new();
    for e in [-1.0, 1.0] {
        cart.coin(Coat::Iron, [0.235, 0.035], [e * 0.52, 0.235, -0.24]);
        cart.coin(Coat::Wine, [0.20, 0.045], [e * 0.52, 0.235, -0.24]);
        cart.block(Coat::Oak, [0.06, 0.62, 0.06], [e * 0.66, 0.31, 0.20]);
    }
    cart.block(Coat::Wine, [1.46, 0.07, 0.56], [0.0, 0.60, 0.0]);
    cart.block(Coat::Wine, [1.44, 0.24, 0.04], [0.0, 0.72, -0.27]);
    cart.block_turned(
        Coat::Wine,
        [1.42, 0.05, 0.34],
        [0.0, 0.84, 0.12],
        quat_x(-0.35),
    );
    cart.set(&books(1), [-0.05, 0.64, -0.10], id_quat());
    cart.set(&books(3), [0.05, 0.89, 0.10], quat_x(-0.35));
    let barrow = ground(-2.15, -z - 0.52);
    parts.push(cart.part(barrow, id_quat()));
    parts.push(firm(slab(
        [1.40, 0.05, 0.50],
        plus(barrow, [0.0, 0.545, 0.0]),
        Coat::Oak,
    )));
    let sits = ground(0.35, -z - 0.48);
    parts.extend(bench(sits, 0.0));
    parts.push(seat(plus(sits, [0.0, 0.485, -0.02]), 2));
    // The lantern by the door.
    let hook = [1.42, FLOOR + 2.15, -z - 0.12];
    let mut arm = Draw::new();
    arm.bar(
        Coat::Iron,
        plus(hook, [0.0, 0.52, 0.14]),
        plus(hook, [0.0, 0.50, -0.10]),
        0.035,
    );
    parts.push(arm.here());
    parts.extend(carried(
        lantern(Coat::Iron, Some(2.1)),
        plus(hook, [0.0, -0.12, -0.09]),
        id_quat(),
        1.0,
    ));
    parts.extend(tub(ground(3.55, -z - 0.45), Coat::Gold));
    parts.extend(pumpkins(&[
        (ground(3.05, -z - 0.85), 0.17),
        (ground(3.32, -z - 1.00), 0.11),
    ]));
    // Ivy up the left side and over the back.
    parts.extend(carried(
        vine(&[3, 3, 2], 1.0),
        [-x, FLOOR, 1.9],
        quat_y(FRAC_PI_2),
        1.0,
    ));
    parts.extend(carried(
        vine(&[3, 3, 3, 2, 2, 1], -1.0),
        [2.9, FLOOR, z],
        quat_y(PI),
        1.0,
    ));
    // A blind window in the back, with a lamp of learning over it.
    let mut blind = Draw::new();
    for bx in [-2.45, -0.45] {
        let mut line = arc([bx, 1.95], 0.55, [0.0, PI], 11);
        line.push([bx - 0.55, 0.9]);
        line.push([bx + 0.55, 0.9]);
        blind.sheet(Coat::Slate, &line, 0.0);
        let mut edge = vec![[bx + 0.60, 0.88]];
        edge.extend(arc([bx, 1.95], 0.60, [0.0, PI], 11));
        edge.push([bx - 0.60, 0.88]);
        blind.strap(Coat::Stone, &edge, [0.13; 2], 0.14, 0.0);
        blind.block(Coat::Stone, [1.50, 0.11, 0.20], [bx, 0.86, 0.0]);
    }
    parts.push(blind.part([0.0, FLOOR, z + 0.012], quat_y(PI)));
    parts.extend(carried(
        owl(Coat::Gilt, Coat::Stone),
        [0.0, FLOOR + EAVES + STEP * 7.0 + 0.07, -z + THICK / 2.0],
        id_quat(),
        1.05,
    ));
    parts.extend(fallen(
        &[
            ground(-0.9, -z - 0.9),
            ground(1.1, -z - 1.15),
            ground(-3.4, -z - 0.7),
            ground(2.2, -z - 1.1),
        ],
        5,
    ));
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let size = [2.0 * x + 0.5, 2.0 * z + 1.55];
    let mid = -0.62;
    let floor = firm(worn(
        [size[0], FLOOR + 0.05, size[1]],
        0.03,
        [0.0, (FLOOR - 0.05) / 2.0, mid],
        Coat::Flags,
    ));
    let joinery = Joinery {
        board: Coat::Oak.into(),
        leg: Coat::Oak.into(),
        pad: Some(Coat::Wine.into()),
    };
    let mut parts = vec![
        footing(size[0], size[1], [0.0, mid], CLEARANCE),
        slab(
            [2.0 * (x - THICK), 0.02, 2.0 * (z - THICK)],
            [0.0, FLOOR + 0.002, 0.0],
            Coat::Boards(0.16),
        ),
    ];
    parts.extend(carried(
        stoop(FLOOR, 1.9, Coat::OldStone),
        [DOOR.x, 0.0, mid - size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(roof());
    parts.extend(furniture(&joinery));
    parts.extend(sign());
    parts.extend(outside());
    parts.push(keeper(
        [2.85, FLOOR, 2.0],
        1.0,
        ThemeArchetype::CivicCampus,
        0x0B00,
    ));
    nest(floor, bind_tight(massed(parts)))
}
