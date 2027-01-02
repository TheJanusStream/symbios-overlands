//! Stardust Galley - a Space-Outpost secondary building one walks into
//! (#2174). The crew's mess: one round-shouldered white hull under a rainbow
//! of red, orange and amber, with a great round window beside its airlock.
//! Within, a garden grows round the inside of a wheel that turns under violet
//! light, and somebody cooks before it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::indoors::{
    Joinery, OVER, Opening, Wall, burning, keeper, massed, pane, row, slid, stoop,
};
use crate::items::util::{
    boss, carried, cushion, cut_round, drum, firm, footing, glow, hoop, id_quat, limb, nest, plane,
    plus, prim, quat_mul, quat_x, quat_y, quat_z, seat, slab, steady, thrown, tipped, turning,
    upright, window_card, with_face,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit, lit_at};
use crate::making::wrought::{P, Wrought, arc};
use crate::pds::Generator;
use crate::pds::generator::FaceKey;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, WARM, cloth};
use super::fx;
use super::garden::Garden;
use super::shells::{bellows, bottle, globe_lamp, panel, rod, round_door, stripes};

type Draw = Wrought<Coat>;

pub struct GalleyModule;

impl CatalogueEntry for GalleyModule {
    fn slug(&self) -> &'static str {
        "galley_module"
    }
    fn name(&self) -> &'static str {
        "Stardust Galley"
    }
    fn description(&self) -> &'static str {
        "The crew's mess, open to all: a round window to the stars, bunks, and a garden that turns under violet light."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::OUTPOST_BAND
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
/// The floor over the ground. Heights are over the floor from here on.
const FLOOR: f32 = 0.34;
/// Half the hull over its walls, how thick they are, where the vault springs
/// from them, how far it rises, and how round its shoulders are.
const HALF: [f32; 2] = [3.95, 3.30];
const THICK: f32 = 0.22;
const SPRING: f32 = 2.40;
const RISE: f32 = 1.45;
const ROUND: f32 = 2.3;
/// The vault's planks; the middle one is open over the room from the first
/// of `SKY` to the second.
const PLANKS: usize = 11;
const SKY: [f32; 2] = [-1.45, 0.25];

const STARS: Opening = Opening::window(-1.50, 1.80, [0.54, 2.34]);
const DOOR: Opening = Opening::door(2.10, 1.26, 2.25);
/// The port over the plants, and the one in the upper bunk, each on its own
/// wall's X.
const PORT: Opening = Opening::window(0.20, 0.76, [1.27, 2.03]);
const BERTH: Opening = Opening::window(1.40, 0.60, [1.80, 2.40]);

/// The garden's wheel: its axle, and how far out its trough lies.
const WHEEL: [f32; 3] = [-1.45, 2.10, 2.78];
const TROUGH: f32 = 0.84;
const VIOLET: [f32; 3] = [0.64, 0.30, 1.0];

/// The hull's round outline, `inset` within its skin, from the right over the
/// top to the left in `n` stretches.
fn bow(inset: f32, n: usize) -> Vec<P> {
    let (a, b) = (HALF[0] - inset, RISE - inset);
    let out = |v: f32| v.signum() * v.abs().powf(2.0 / ROUND);
    (0..=n)
        .map(|i| {
            let turn = PI * i as f32 / n as f32;
            [a * out(turn.cos()), SPRING + b * out(turn.sin().max(0.0))]
        })
        .collect()
}

/// The same down to the floor on both sides.
fn bow_down(inset: f32, n: usize, foot: f32) -> Vec<P> {
    let x = HALF[0] - inset;
    let mut path = vec![[x, foot]];
    path.extend(bow(inset, n));
    path.push([-x, foot]);
    path
}

/// A round window in the square `hole`: its corners closed, a rim of `rim`
/// that stands out on both sides, one pane.
fn round_window(hole: &Opening, rim: Coat, cord: f32, sides: usize) -> Vec<Generator> {
    let r = hole.wide / 2.0;
    let mut line: Vec<P> = vec![[r + 0.01, 0.0], [r + 0.01, r + 0.01], [0.0, r + 0.01]];
    let mut round = arc([0.0; 2], r - 0.6 * cord, [0.0, FRAC_PI_2], 7);
    round.reverse();
    line.extend(round);
    let mut w = Draw::new();
    for (z, coat) in [(0.003, Coat::White), (THICK - 0.003, Coat::Cloth)] {
        let mut one = Draw::new();
        one.sheet(coat, &line, z);
        w.dialled(&one, 4);
    }
    w.annulus(
        rim,
        [r - 0.5 * cord, cord, THICK + 0.16],
        sides,
        THICK / 2.0,
    );
    w.annulus(
        Coat::White,
        [r + 0.5 * cord, 0.6 * cord, THICK + 0.09],
        sides,
        THICK / 2.0,
    );
    vec![
        w.part(hole.middle(), id_quat()),
        pane(
            plus(hole.middle(), [0.0, 0.0, -0.02]),
            [2.0 * r - cord; 2],
            window_card([0.66, 0.68, 0.70], 1, 1, 0.08, 0.004),
        ),
    ]
}

/// A doorway's outline `out` of its hole, its upper corners round.
fn mouth(out: f32) -> Vec<P> {
    let [half, head] = [DOOR.wide / 2.0 + out, DOOR.head + out];
    let r = 0.30 + out;
    let mut path = vec![[DOOR.x + half, 0.0]];
    path.extend(arc([DOOR.x + half - r, head - r], r, [0.0, FRAC_PI_2], 5));
    path.extend(arc([DOOR.x - half + r, head - r], r, [FRAC_PI_2, PI], 5));
    path.push([DOOR.x - half, 0.0]);
    path
}

/// The walls up to where the vault springs, and the round heads of the two
/// that close it.
fn walls() -> Vec<Generator> {
    let [x, z] = HALF;
    let foot = FLOOR - 0.03;
    let wall = |wide: f32, openings: &[Opening]| {
        Wall {
            wide,
            tall: SPRING + 0.03,
            thick: THICK,
            openings,
        }
        .of(Coat::Shell, Coat::Cloth)
    };
    let end = || {
        let mut w = Draw::new();
        let mut head = bow(0.06, 14);
        head[0][1] = SPRING + 0.03;
        head[14][1] = SPRING + 0.03;
        w.sheet(Coat::Shell, &head, 0.004);
        w.sheet(Coat::Cloth, &head, THICK - 0.004);
        w.strap(Coat::White, &bow_down(0.07, 12, 0.0), [0.22; 2], 0.30, 0.03);
        let mut parts = vec![w.here()];
        for k in 0..5 {
            let [low, high] = [0, 1].map(|i| 0.035 + 0.25 * (k + i) as f32);
            let share = 1.0 - (high / (RISE - 0.1)).powf(ROUND);
            let half = (HALF[0] - 0.1) * share.powf(1.0 / ROUND);
            parts.push(firm(slab(
                [2.0 * half, high - low, THICK - 0.03],
                [0.0, SPRING + (low + high) / 2.0, THICK / 2.0],
                Coat::White,
            )));
        }
        parts
    };
    let mut front = wall(2.0 * x - 0.012, &[STARS, DOOR]);
    front.extend(end());
    front.extend(round_window(&STARS, Coat::Orange, 0.15, 24));
    // The great window's plate, its corners as round as all corners here.
    let mut plate = Draw::new();
    let out = STARS.wide / 2.0 + 0.01;
    let round = 0.30;
    let ring: Vec<P> = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0_f32]]
        .into_iter()
        .enumerate()
        .flat_map(|(k, [e, f])| {
            let from = FRAC_PI_2 * k as f32;
            arc(
                [e * (out - round), f * (out - round)],
                round,
                [from, from + FRAC_PI_2],
                4,
            )
        })
        .collect();
    plate.ring(Coat::White, &ring, 0.11, 0.06, 0.0);
    front.push(plate.part(
        {
            let [cx, cy, _] = STARS.middle();
            [cx, cy, 0.0]
        },
        id_quat(),
    ));
    front.extend(face());
    let mut parts = carried(front, [0.0, foot, -z], id_quat(), 1.0);
    let mut back = wall(2.0 * x - 0.012, &[]);
    back.extend(end());
    parts.extend(carried(back, [0.0, foot, z], quat_y(PI), 1.0));
    let deep = 2.0 * (z - THICK) + 0.05;
    let mut right = wall(deep, &[BERTH]);
    right.extend(round_window(&BERTH, Coat::Amber, 0.07, 16));
    parts.extend(carried(right, [x, foot, 0.0], quat_y(-FRAC_PI_2), 1.0));
    let mut left = wall(deep, &[PORT]);
    left.extend(round_window(&PORT, Coat::Red, 0.08, 16));
    parts.extend(carried(left, [-x, foot, 0.0], quat_y(FRAC_PI_2), 1.0));
    parts
}

/// What the front wears: the rainbow, the collar of the airlock, a cup that
/// steams on a round plate.
fn face() -> Vec<Generator> {
    let mut w = Draw::new();
    // At the shoulders they lap, so each stands a hair before the last.
    for (inset, wide, deep, coat) in [
        (0.27, 0.11, 0.040, Coat::Red),
        (0.425, 0.18, 0.056, Coat::Orange),
        (0.58, 0.11, 0.072, Coat::Amber),
    ] {
        w.strap(coat, &bow_down(inset, 12, 0.05), [wide; 2], deep, -0.006);
    }
    // The corners of the doorway, and two collars round it.
    let r = 0.31;
    for e in [-1.0, 1.0] {
        let [cx, cy] = [DOOR.x + e * (DOOR.wide / 2.0 + 0.01), DOOR.head + 0.01];
        let mut line: Vec<P> = vec![[cx, cy - r], [cx, cy], [cx - e * r, cy]];
        line.extend((1..6).map(|i| {
            let turn = FRAC_PI_2 * (1.0 - i as f32 / 6.0);
            [cx - e * r + e * r * turn.cos(), cy - r + r * turn.sin()]
        }));
        for z in [0.014, THICK - 0.014] {
            w.sheet(Coat::White, &line, z);
        }
    }
    w.strap(Coat::Orange, &mouth(0.03), [0.10; 2], THICK + 0.20, 0.09);
    w.strap(Coat::White, &mouth(0.14), [0.15; 2], 0.42, -0.06);
    // The sign.
    let at = [0.28, 2.80];
    let disc = |r: f32, n: usize| arc(at, r, [0.0, TAU * (1.0 - 1.0 / n as f32)], n);
    w.sheet(Coat::Sky, &disc(0.35, 28), -0.044);
    let mut rim = Draw::new();
    rim.annulus(Coat::White, [0.345, 0.055, 0.07], 24, 0.0);
    w.set(&rim, [at[0], at[1], -0.020], id_quat());
    let on = |v: [f32; 2]| [at[0] + v[0], at[1] + v[1]];
    w.sheet(
        Coat::White,
        &[
            [-0.15, 0.03],
            [-0.12, -0.12],
            [-0.06, -0.17],
            [0.06, -0.17],
            [0.12, -0.12],
            [0.15, 0.03],
        ]
        .map(on),
        -0.049,
    );
    w.strap(
        Coat::White,
        &[[0.13, 0.01], [0.21, 0.0], [0.21, -0.08], [0.11, -0.11]].map(on),
        [0.030; 2],
        0.008,
        -0.051,
    );
    w.strap(
        Coat::Amber,
        &[
            [-0.24, -0.13],
            [-0.10, -0.205],
            [0.10, -0.205],
            [0.24, -0.13],
        ]
        .map(on),
        [0.035; 2],
        0.008,
        -0.055,
    );
    for (x, coat) in [(-0.07, Coat::Orange), (0.05, Coat::Amber)] {
        w.strap(
            coat,
            &[
                [x, 0.07],
                [x + 0.03, 0.12],
                [x - 0.01, 0.17],
                [x + 0.02, 0.23],
            ]
            .map(on),
            [0.032, 0.018],
            0.008,
            -0.051,
        );
    }
    vec![w.here()]
}

/// The leaf of the airlock: white, the stripe across it, a round glass.
fn door() -> Vec<Generator> {
    let [wide, high] = [DOOR.wide + 0.08, DOOR.head + 0.05];
    let at =
        |x: f32, y: f32, dz: f32| [DOOR.x + x, FLOOR + 0.016 + y, -HALF[1] + THICK + 0.085 + dz];
    let eye = 1.56;
    let half = 0.34;
    let mut w = Draw::new();
    let low = eye - half;
    w.block(
        Coat::White,
        [wide, high - eye - half, 0.06],
        at(0.0, (high + eye + half) / 2.0, 0.0),
    );
    for e in [-1.0, 1.0] {
        let side = wide / 2.0 - half;
        w.block(
            Coat::White,
            [side, 2.0 * half + 0.01, 0.046],
            at(e * (half + side / 2.0), eye, 0.0),
        );
    }
    let mut line: Vec<P> = vec![[half, 0.0], [half, half], [0.0, half]];
    let mut round = arc([0.0; 2], half - 0.05, [0.0, FRAC_PI_2], 6);
    round.reverse();
    line.extend(round);
    let mut port = Draw::new();
    for z in [-0.020, 0.020] {
        let mut one = Draw::new();
        one.sheet(Coat::White, &line, z);
        port.dialled(&one, 4);
    }
    port.annulus(Coat::Orange, [half - 0.045, 0.06, 0.10], 18, 0.0);
    w.set(&port, at(0.0, eye, 0.0), id_quat());
    for (y, tall, coat) in [
        (0.66, 0.06, Coat::Amber),
        (0.78, 0.12, Coat::Orange),
        (0.90, 0.06, Coat::Red),
    ] {
        w.block(coat, [wide + 0.006, tall, 0.072], at(0.0, y, 0.0));
    }
    for dz in [-0.055, 0.055] {
        w.block(Coat::Silver, [0.035, 0.34, 0.03], at(0.50, 1.10, dz));
    }
    let leaf = slid(
        slab([wide, low, 0.062], at(0.0, low / 2.0, 0.0), Coat::White),
        -1.28,
        vec![
            w.here(),
            pane(
                at(0.0, eye, 0.0),
                [2.0 * half - 0.06; 2],
                window_card([0.66, 0.68, 0.70], 1, 1, 0.05, 0.006),
            ),
        ],
    );
    vec![
        leaf,
        // Its rail, and the light that says it is open to all.
        slab(
            [2.0 * wide + 0.12, 0.13, 0.15],
            [
                DOOR.x - wide / 2.0 + 0.03,
                FLOOR + high + 0.09,
                -HALF[1] + THICK + 0.085,
            ],
            Coat::Silver,
        ),
    ]
}

/// The vault: planks from wall to wall, a pane in the middle one, ribs under
/// it, and the stripe over the outside and down to the ground.
fn vault() -> Vec<Generator> {
    let [x, z] = HALF;
    let path = bow(0.08, PLANKS);
    let mut parts = Vec::new();
    for (i, pair) in path.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        let turn = quat_z((a[1] - b[1]).atan2(a[0] - b[0]));
        let off = 0.006 * (i % 2) as f32;
        let mut plank = |[from, to]: [f32; 2]| {
            parts.push(firm(tipped(
                slab(
                    [long + 0.07, 0.16 + off, to - from - 2.0 * off],
                    [
                        (a[0] + b[0]) / 2.0,
                        FLOOR + (a[1] + b[1]) / 2.0,
                        (from + to) / 2.0,
                    ],
                    Coat::Shell,
                ),
                turn,
            )));
        };
        if i == PLANKS / 2 {
            plank([-z - 0.07, SKY[0]]);
            plank([SKY[1], z + 0.07]);
        } else {
            plank([-z - 0.07, z + 0.07]);
        }
    }
    // The pane and its frame.
    let half = (path[PLANKS / 2][0] - path[PLANKS / 2 + 1][0]) / 2.0;
    let top = FLOOR + SPRING + RISE - 0.08;
    let [mid, deep] = [(SKY[0] + SKY[1]) / 2.0, SKY[1] - SKY[0]];
    parts.push(prim(
        plane(
            [2.0 * half + 0.04, deep],
            window_card([0.66, 0.68, 0.70], 1, 2, 0.05, 0.02),
        ),
        [0.0, top + 0.03, mid],
        id_quat(),
    ));
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Orange,
            [0.08, 0.26, deep + 0.10],
            [e * half, top, mid],
        );
        w.block(
            Coat::Orange,
            [2.0 * half + 0.06, 0.25, 0.08],
            [0.0, top, mid + e * deep / 2.0],
        );
    }
    for rib in [-1.72, 0.52, 2.0] {
        let mut one = Draw::new();
        one.strap(Coat::Orange, &bow(0.20, 12), [0.09; 2], 0.12, 0.0);
        w.set(&one, [0.0, FLOOR, rib], id_quat());
    }
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Orange,
            [0.07, 0.09, 2.0 * (z - THICK) + 0.06],
            [e * (x - THICK), FLOOR + SPRING + 0.02, 0.0],
        );
    }
    // The stripe.
    for (at, wide, coat) in [
        (-2.10, 0.12, Coat::Red),
        (-1.92, 0.19, Coat::Orange),
        (-1.74, 0.12, Coat::Amber),
    ] {
        let mut one = Draw::new();
        one.strap(coat, &bow_down(-0.012, 12, -0.02), [0.045; 2], wide, 0.0);
        w.set(&one, [0.0, FLOOR, at], id_quat());
    }
    parts.push(w.here());
    parts
}

/// What stands on the roof: a dish, two panels, the galley's pipe.
fn roof() -> Vec<Generator> {
    let top = FLOOR + SPRING + RISE;
    let stem = [-1.95, top + 0.62, 0.95];
    let eye = plus(stem, [0.55, 0.62, -0.95]);
    let mut parts = vec![
        rod(plus(stem, [0.0, -0.86, 0.09]), stem, 0.055, Coat::Silver),
        tipped(
            cut_round(
                &[
                    (0.0, 0.0),
                    (0.38, 0.06),
                    (0.74, 0.25),
                    (0.90, 0.43),
                    (0.85, 0.43),
                    (0.38, 0.12),
                    (0.0, 0.06),
                ],
                26,
                plus(stem, [0.0, 0.0, 0.04]),
                Coat::White,
            ),
            quat_mul(quat_y(-0.52), quat_x(-0.95)),
        ),
        rod(stem, eye, 0.020, Coat::Orange),
        boss([0.06; 3], [8, 12], eye, Coat::Signal),
        drum(0.17, 0.90, 16, [0.15, top + 0.36, 2.45], Coat::Silver),
        drum(0.23, 0.10, 16, [0.15, top + 0.82, 2.45], Coat::Orange),
        fx::stove_smoke([0.15, top + 0.92, 2.45], 0x6A1),
    ];
    for z in [0.35, 1.75] {
        let at = [2.35, top + 0.08, z];
        parts.extend(panel(at, quat_z(-0.62), [1.45, 1.25], true));
        for e in [-1.0, 1.0] {
            parts.push(rod(
                plus(at, [0.45, -0.25, e * 0.4]),
                plus(at, [0.45, -0.48, e * 0.4]),
                0.022,
                Coat::Gold,
            ));
            parts.push(rod(
                plus(at, [-0.5, 0.25, e * 0.4]),
                plus(at, [-0.5, -0.19, e * 0.4]),
                0.022,
                Coat::Gold,
            ));
        }
    }
    parts
}

/// A white foot like a tulip's with a round cushion on it, `high` to its top;
/// who sits on it looks along `turn`.
fn stool(foot: [f32; 3], high: f32, turn: f32) -> Vec<Generator> {
    vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.19, 0.0),
                (0.17, 0.025),
                (0.035, 0.11),
                (0.032, high - 0.16),
                (0.12, high - 0.08),
                (0.19, high - 0.055),
                (0.0, high - 0.055),
            ],
            14,
            foot,
            Coat::White,
        ),
        drum(
            0.185,
            0.06,
            14,
            plus(foot, [0.0, high - 0.03, 0.0]),
            Coat::Orange,
        ),
        tipped(seat(plus(foot, [0.0, high, 0.0]), 1), quat_y(turn)),
    ]
}

/// The terrace: a round table with two places, the lamp, an orange tree.
fn terrace() -> Vec<Generator> {
    let z = -HALF[1];
    let at = [-2.55, FLOOR, z - 0.84];
    let mut parts = vec![firm(thrown(
        &[
            (0.0, 0.0),
            (0.27, 0.0),
            (0.24, 0.03),
            (0.05, 0.14),
            (0.045, 0.60),
            (0.16, 0.69),
            (0.42, 0.705),
            (0.43, 0.735),
            (0.0, 0.735),
        ],
        20,
        at,
        Coat::White,
    ))];
    for e in [-1.0, 1.0] {
        parts.extend(stool(plus(at, [e * 0.72, 0.0, 0.0]), 0.46, e * FRAC_PI_2));
    }
    let mut w = Draw::new();
    w.set(&mug(Coat::Red), [-0.18, 0.735, 0.08], quat_y(0.5));
    w.set(&mug(Coat::Sky), [0.20, 0.735, -0.06], quat_y(2.5));
    parts.push(w.part(at, id_quat()));
    parts.extend(globe_lamp([0.95, FLOOR, z - 0.62], 2.1, true));
    let tub = [3.42, FLOOR, z - 0.72];
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.26, 0.0),
            (0.38, 0.14),
            (0.40, 0.44),
            (0.34, 0.44),
            (0.33, 0.38),
            (0.0, 0.38),
        ],
        18,
        tub,
        Coat::White,
    )));
    parts.push(drum(
        0.335,
        0.03,
        16,
        plus(tub, [0.0, 0.385, 0.0]),
        Coat::Earth,
    ));
    let mut garden = Garden::new(5);
    let trunk = garden.tree(plus(tub, [0.0, 0.38, 0.0]), 1.5, 6);
    parts.push(trunk);
    parts.extend(garden.grown());
    parts
}

/// A mug on the origin.
fn mug(coat: Coat) -> Draw {
    let mut w = Draw::new();
    w.drum(coat, [0.040, 0.085], [0.0, 0.0425, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::Bark,
        [0.034, 0.004],
        [0.0, 0.086, 0.0],
        id_quat(),
        0.0,
    );
    w.block(coat, [0.030, 0.050, 0.012], [0.050, 0.045, 0.0]);
    w
}

/// A tray with the crew's dinner: a mound, greens, something orange.
fn tray() -> Draw {
    let mut w = Draw::new();
    w.block(Coat::White, [0.36, 0.018, 0.26], [0.0, 0.009, 0.0]);
    w.block(Coat::Sky, [0.33, 0.010, 0.23], [0.0, 0.015, 0.0]);
    w.drum(
        Coat::White,
        [0.085, 0.022],
        [-0.06, 0.030, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Amber,
        [0.055, 0.035],
        [-0.07, 0.055, 0.01],
        id_quat(),
        0.5,
    );
    w.block(Coat::Fresh, [0.06, 0.02, 0.04], [-0.02, 0.05, -0.03]);
    w.drum(
        Coat::Fruit,
        [0.032, 0.05],
        [0.10, 0.045, 0.05],
        id_quat(),
        0.3,
    );
    w.block(Coat::Silver, [0.014, 0.006, 0.15], [0.055, 0.023, 0.0]);
    w
}

/// The table before the great window, its outer leaf folded down, and the
/// settles on both sides.
fn mess(joinery: &Joinery) -> Vec<Generator> {
    let cx = STARS.x;
    let z = -HALF[1] + THICK;
    let mut parts = vec![firm(slab(
        [0.82, 0.05, 1.42],
        [cx, 0.735, z + 0.73],
        Coat::White,
    ))];
    for (e, turn) in [(-1.0, -FRAC_PI_2), (1.0, FRAC_PI_2)] {
        parts.extend(carried(
            joinery.settle(1.62, 3),
            [cx + e * 0.92, 0.0, z + 0.90],
            quat_y(turn),
            1.0,
        ));
    }
    let mut w = Draw::new();
    w.block(Coat::Orange, [0.84, 0.028, 1.44], [cx, 0.728, z + 0.73]);
    // The leaf that hangs, its hinge, the legs that fold.
    w.block(Coat::White, [0.80, 0.40, 0.035], [cx, 0.53, z + 1.475]);
    w.rod(
        Coat::Silver,
        [cx - 0.38, 0.735, z + 1.465],
        [cx + 0.38, 0.735, z + 1.465],
        0.016,
        0.0,
    );
    for e in [-1.0, 1.0] {
        for (a, b) in [(0.35, 1.15), (1.15, 0.35)] {
            w.rod(
                Coat::Silver,
                [cx + e * 0.30, 0.02, z + a],
                [cx + e * 0.30, 0.71, z + b],
                0.018,
                0.0,
            );
        }
    }
    for (x, at, turn) in [
        (-0.20, 0.38, FRAC_PI_2),
        (0.20, 0.52, -FRAC_PI_2),
        (-0.20, 1.08, 1.45),
    ] {
        w.set(&tray(), [cx + x, 0.760, z + at], quat_y(turn));
    }
    for (x, at, coat) in [
        (0.04, 0.24, Coat::Red),
        (-0.03, 0.72, Coat::Orange),
        (0.16, 1.02, Coat::Sky),
        (0.23, 1.16, Coat::Amber),
    ] {
        w.set(&mug(coat), [cx + x, 0.760, z + at], quat_y(9.0 * at));
    }
    parts.push(w.here());
    parts
}

/// A dome of orange on a cord over `at`, its globe a real light if `real`.
fn pendant([x, y, z]: [f32; 3], high: f32, real: bool) -> Vec<Generator> {
    let globe = boss([0.09; 3], [10, 14], [x, y + 0.02, z], glow(WARM, 1.8));
    vec![
        drum(0.010, high - y, 6, [x, (high + y) / 2.0, z], Coat::Silver),
        cut_round(
            &[
                (0.235, 0.0),
                (0.24, 0.012),
                (0.21, 0.11),
                (0.13, 0.19),
                (0.03, 0.225),
                (0.0, 0.225),
            ],
            18,
            [x, y, z],
            Coat::Orange,
        ),
        if real {
            lit(globe, Lamp::Bulb { over: 2.0 })
        } else {
            globe
        },
    ]
}

/// A head of lettuce, a stake of tomatoes, a tuft that flowers: each grows up
/// from the origin.
fn crop(kind: usize) -> Draw {
    let mut w = Draw::new();
    let mut leaf = Draw::new();
    match kind {
        0 => {
            leaf.petal(
                Coat::Fresh,
                &[[0.0, 0.0, 0.02], [0.07, 0.06, 0.055], [0.11, 0.15, 0.0]],
            );
            w.round(&leaf, 6, 0.0);
            let mut inner = Draw::new();
            inner.petal(Coat::Leaf, &[[0.0, 0.03, 0.03], [0.035, 0.13, 0.0]]);
            w.round(&inner, 4, 0.4);
        }
        1 => {
            w.rod(Coat::Bark, [0.0; 3], [0.0, 0.38, 0.0], 0.008, 0.0);
            leaf.petal(Coat::Leaf, &[[0.0, 0.0, 0.015], [0.08, 0.02, 0.0]]);
            leaf.petal(Coat::Shade, &[[0.0, 0.0, 0.03], [0.10, 0.05, 0.0]]);
            for k in 0..5 {
                let turn = quat_y(2.4 * k as f32);
                w.set(&leaf, [0.0, 0.08 + 0.065 * k as f32, 0.0], turn);
            }
            for (x, y, z) in [
                (0.034, 0.14, 0.014),
                (-0.030, 0.22, 0.020),
                (0.014, 0.31, -0.030),
            ] {
                w.drum(Coat::Red, [0.030, 0.05], [x, y, z], id_quat(), 0.35);
            }
        }
        _ => {
            leaf.petal(
                Coat::Shade,
                &[[0.0, 0.0, 0.012], [0.04, 0.14, 0.03], [0.10, 0.24, 0.0]],
            );
            w.round(&leaf, 5, 0.2);
            for (x, z) in [(0.03, 0.02), (-0.04, 0.0), (0.01, -0.05)] {
                w.rod(Coat::Shade, [0.0; 3], [x, 0.25, z], 0.005, 0.0);
                w.drum(Coat::Blossom, [0.022, 0.03], [x, 0.25, z], id_quat(), 0.4);
            }
        }
    }
    w
}

/// The garden's wheel. It turns once in two minutes, and what grows in it
/// grows toward the light at its axle.
fn wheel() -> Vec<Generator> {
    let [x, y, z] = WHEEL;
    let wall = HALF[1] - THICK;
    let mut w = Draw::new();
    w.annulus(Coat::White, [TROUGH, 0.15, 0.25], 24, 0.0);
    w.annulus(Coat::Earth, [TROUGH - 0.07, 0.03, 0.19], 24, 0.0);
    for e in [-1.0, 1.0] {
        w.annulus(Coat::Orange, [TROUGH + 0.07, 0.045, 0.05], 24, e * 0.12);
    }
    let mut spoke = Draw::new();
    spoke.rod(
        Coat::Silver,
        [0.0, 0.05, 0.10],
        [0.0, TROUGH - 0.02, 0.10],
        0.014,
        0.0,
    );
    w.dialled(&spoke, 3);
    let crops = [(0, 1.9), (1, 1.35), (2, 1.5)].map(|(kind, by)| crop(kind).scaled(by));
    for i in 0..20 {
        let turn = TAU * i as f32 / 20.0;
        let r = TROUGH - 0.06;
        let lift = [-0.045, 0.04, 0.0][i % 3];
        w.set(
            &crops[[0, 1, 0, 2, 1][i % 5]],
            [r * turn.cos(), r * turn.sin(), lift],
            quat_mul(quat_z(turn + FRAC_PI_2), quat_y(1.1 * i as f32)),
        );
    }
    let hub = boss([0.07, 0.07, 0.10], [8, 14], WHEEL, Coat::White);
    // Behind it the night is painted on the wall, and the axle comes out of
    // it.
    let mut sky = Draw::new();
    let disc = arc([0.0; 2], 1.04, [0.0, TAU * 31.0 / 32.0], 32);
    sky.sheet(Coat::Navy, &disc, -0.022);
    for i in 0..22 {
        let [out, turn] = [
            0.15 + 0.80 * ((i * 7 % 22) as f32 / 22.0).sqrt(),
            2.4 * i as f32,
        ];
        let s = 0.010 + 0.006 * (i % 3) as f32;
        let mut star = Draw::new();
        star.sheet(
            Coat::Glint,
            &[[0.0, -s], [s, 0.0], [0.0, s], [-s, 0.0]],
            0.0,
        );
        sky.set(
            &star,
            [out * turn.cos(), out * turn.sin(), -0.026],
            id_quat(),
        );
    }
    let ring = quat_mul(id_quat(), upright());
    vec![
        turning(
            hub,
            [0.0, 0.0, 1.0],
            steady(3.0),
            vec![w.part(WHEEL, id_quat())],
        ),
        sky.part([x, y, wall], id_quat()),
        tipped(
            drum(
                0.045,
                wall - z + 0.06,
                10,
                [x, y, (wall + z) / 2.0],
                Coat::Silver,
            ),
            quat_x(FRAC_PI_2),
        ),
        // Its light stands off it, or half of it would fall behind the wall,
        // and over who cooks there.
        lit_at(
            tipped(
                hoop([0.20, 0.022], [8, 28], [x, y, z - 0.13], glow(VIOLET, 2.6)),
                ring,
            ),
            Lamp::Bulb { over: 2.1 },
            [x, y + 0.75, z - 0.65],
        ),
        tipped(
            drum(0.16, 0.03, 20, [x, y, z - 0.10], Coat::White),
            quat_x(FRAC_PI_2),
        ),
        limb(
            &[[x, y, z - 0.11, 0.02], [x, y, z + 0.10, 0.02]],
            [8, 2],
            Coat::Silver,
        ),
    ]
}

/// The counter with its stools, and the bench along the back wall with the
/// cupboards on either side of the wheel.
fn galley() -> Vec<Generator> {
    let [cx, long, z] = [-1.45, 3.90, 0.86];
    let wall = HALF[1] - THICK;
    let mut parts = vec![
        firm(slab(
            [long - 0.1, 0.96, 0.52],
            [cx, 0.48, z + 0.04],
            Coat::White,
        )),
        firm(slab([long, 0.06, 0.70], [cx, 1.0, z], Coat::White)),
        firm(slab(
            [4.45, 0.88, 0.58],
            [-1.48, 0.44, wall - 0.29],
            Coat::White,
        )),
        firm(slab(
            [4.50, 0.05, 0.64],
            [-1.48, 0.905, wall - 0.31],
            Coat::Silver,
        )),
    ];
    for x in row(4, 0.95) {
        parts.extend(stool([cx + x, 0.0, 0.14], 0.70, PI));
    }
    let mut w = Draw::new();
    // The stripe along the counter and round its edge.
    for (y, tall, coat) in [
        (0.30, 0.09, Coat::Amber),
        (0.46, 0.17, Coat::Orange),
        (0.62, 0.09, Coat::Red),
    ] {
        w.block(coat, [long - 0.07, tall, 0.54], [cx, y, z + 0.035]);
    }
    w.block(Coat::Orange, [long + 0.02, 0.028, 0.72], [cx, 0.996, z]);
    w.rod(
        Coat::Silver,
        [cx - 1.9, 0.20, z - 0.30],
        [cx + 1.9, 0.20, z - 0.30],
        0.022,
        0.0,
    );
    for x in [-1.9, 0.0, 1.9] {
        w.block(Coat::Silver, [0.03, 0.03, 0.10], [cx + x, 0.20, z - 0.26]);
    }
    for (x, dz, turn) in [(-1.35, -0.10, 0.1), (0.52, -0.12, -0.15)] {
        w.set(&tray(), [cx + x, 1.03, z + dz], quat_y(turn));
    }
    for (x, dz, coat) in [
        (-1.02, -0.14, Coat::Sky),
        (-0.42, -0.08, Coat::Red),
        (0.86, -0.15, Coat::Amber),
        (1.40, -0.05, Coat::Red),
        (1.50, 0.06, Coat::Orange),
        (1.62, -0.04, Coat::Sky),
    ] {
        w.set(&mug(coat), [cx + x, 1.03, z + dz], quat_y(7.0 * x));
    }
    // The doors under the bench, rounded as everything is here.
    let front = wall - 0.58;
    for (i, x) in row(6, 0.72).enumerate() {
        let at = [-1.48 + x, 0.46, front - 0.008];
        let coat = [
            Coat::Sky,
            Coat::Amber,
            Coat::Sky,
            Coat::Orange,
            Coat::Sky,
            Coat::Red,
        ][i];
        w.block(coat, [0.64, 0.62, 0.03], at);
        if i == 3 {
            w.block(
                Coat::Room,
                [0.42, 0.28, 0.02],
                plus(at, [0.0, -0.02, -0.012]),
            );
            w.block(
                Coat::Navy,
                [0.50, 0.36, 0.02],
                plus(at, [0.0, -0.02, -0.008]),
            );
        }
        w.block(
            Coat::Silver,
            [0.30, 0.025, 0.04],
            plus(at, [0.0, 0.25, -0.03]),
        );
    }
    // Overhead, a locker on either side: two round hatches each.
    for (x, coats) in [
        (-3.19, [Coat::Orange, Coat::Sky]),
        (0.24, [Coat::Amber, Coat::Red]),
    ] {
        parts.push(firm(slab(
            [1.02, 0.66, 0.36],
            [x, 1.98, wall - 0.18],
            Coat::White,
        )));
        for (e, coat) in [-0.25, 0.25].into_iter().zip(coats) {
            let mut one = Draw::new();
            one.sheet(
                Coat::Silver,
                &arc([0.0; 2], 0.225, [0.0, TAU * 0.95], 20),
                0.0,
            );
            one.sheet(coat, &arc([0.0; 2], 0.195, [0.0, TAU * 0.95], 20), -0.006);
            one.block(Coat::White, [0.035, 0.13, 0.03], [0.10, 0.0, -0.012]);
            w.set(&one, [x + e, 1.98, wall - 0.368], id_quat());
        }
        w.block(Coat::Lamp, [0.80, 0.018, 0.05], [x, 1.645, wall - 0.26]);
    }
    // On the bench: the machine for the coffee, pots, jars.
    let on = |x: f32, dz: f32| [x, 0.93, wall - 0.30 + dz];
    w.block(
        Coat::Orange,
        [0.46, 0.44, 0.36],
        plus(on(-3.28, 0.0), [0.0, 0.22, 0.0]),
    );
    w.block(
        Coat::Silver,
        [0.40, 0.20, 0.30],
        plus(on(-3.28, -0.05), [0.0, 0.20, -0.02]),
    );
    for e in [-1.0, 1.0] {
        w.rod(
            Coat::Navy,
            plus(on(-3.28 + 0.10 * e, -0.21), [0.0, 0.30, 0.0]),
            plus(on(-3.28 + 0.10 * e, -0.21), [0.0, 0.20, 0.0]),
            0.020,
            0.0,
        );
        w.set(&mug(Coat::White), on(-3.28 + 0.10 * e, -0.22), quat_y(-1.0));
    }
    for (i, x) in [-0.18, 0.02, 0.22, 0.42].into_iter().enumerate() {
        let coat = [Coat::Fruit, Coat::Fresh, Coat::Amber, Coat::Red][i];
        w.drum(
            coat,
            [0.065, 0.17],
            plus(on(x, 0.10), [0.0, 0.085, 0.0]),
            id_quat(),
            0.0,
        );
        w.drum(
            Coat::Silver,
            [0.070, 0.03],
            plus(on(x, 0.10), [0.0, 0.185, 0.0]),
            id_quat(),
            0.0,
        );
    }
    for x in [-1.05, -0.60] {
        w.drum(
            Coat::Navy,
            [0.17, 0.014],
            plus(on(x, -0.03), [0.0, 0.007, 0.0]),
            id_quat(),
            0.0,
        );
    }
    parts.push(w.here());
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.15, 0.0),
            (0.165, 0.03),
            (0.165, 0.19),
            (0.175, 0.20),
            (0.06, 0.24),
            (0.025, 0.25),
            (0.03, 0.285),
            (0.0, 0.29),
        ],
        18,
        plus(on(-1.05, -0.03), [0.0, 0.014, 0.0]),
        Coat::Red,
    ));
    parts
}

/// Two bunks in one white shell on the right wall, a ladder, a curtain.
fn bunks() -> Vec<Generator> {
    let wall = HALF[0] - THICK;
    let front = wall - 0.98;
    let [z0, z1] = [0.42, 2.52];
    let mid = (z0 + z1) / 2.0;
    let mut parts = Vec::new();
    for z in [z0, z1] {
        parts.push(firm(slab(
            [0.98, 2.66, 0.07],
            [wall - 0.49, 1.33, z],
            Coat::White,
        )));
    }
    for (k, y) in [0.20, 1.52].into_iter().enumerate() {
        parts.push(firm(slab(
            [0.95, 0.40 - 0.24 * k as f32, z1 - z0 - 0.06],
            [wall - 0.485, y, mid],
            Coat::White,
        )));
        let top = y + 0.20 - 0.12 * k as f32;
        parts.push(cushion(
            [0.42, 0.07, (z1 - z0) / 2.0 - 0.08],
            [0.25, 0.25],
            [8, 20],
            [wall - 0.47, top + 0.05, mid],
            Coat::Cloth,
        ));
        parts.push(cushion(
            [0.435, 0.075, 0.62],
            [0.25, 0.25],
            [8, 20],
            [wall - 0.47, top + 0.06, mid - 0.36],
            [Coat::Sky, Coat::Red][k],
        ));
        parts.push(cushion(
            [0.28, 0.07, 0.17],
            [0.5, 0.5],
            [8, 16],
            [wall - 0.47, top + 0.16, z1 - 0.29],
            Coat::White,
        ));
    }
    parts.push(firm(slab(
        [0.95, 0.06, z1 - z0 - 0.06],
        [wall - 0.485, 2.60, mid],
        Coat::White,
    )));
    // One sits on the edge of the lower one, between the ladder and the curtain.
    let mut edge = seat([front + 0.17, 0.52, 1.50], 2);
    edge.transform.rotation = quat_y(FRAC_PI_2);
    parts.push(edge);
    let mut w = Draw::new();
    // Round corners to both mouths, and the lip one climbs over.
    for (low, high) in [(0.40, 1.44), (1.60, 2.57)] {
        let r = 0.26;
        for (e, z) in [(1.0, z0 + 0.03), (-1.0, z1 - 0.03)] {
            for (f, y) in [(1.0, low), (-1.0, high)] {
                let mut line: Vec<P> = vec![[0.0, 0.0]];
                line.extend((0..=5).map(|i| {
                    let turn = FRAC_PI_2 * i as f32 / 5.0;
                    [e * r * (1.0 - turn.sin()), f * r * (1.0 - turn.cos())]
                }));
                // Seen from the room +Z lies to the right.
                w.sheet_turned(
                    Coat::White,
                    &line.iter().map(|p| [p[0], p[1]]).collect::<Vec<P>>(),
                    [front + 0.012, y, z],
                    quat_y(-FRAC_PI_2),
                );
            }
        }
    }
    w.block(
        Coat::Orange,
        [0.05, 0.10, z1 - z0 + 0.08],
        [front - 0.005, 1.54, mid],
    );
    w.block(
        Coat::Orange,
        [0.05, 0.09, z1 - z0 + 0.09],
        [front - 0.005, 2.62, mid],
    );
    w.block(
        Coat::Orange,
        [0.05, 0.10, z1 - z0 + 0.085],
        [front - 0.006, 0.36, mid],
    );
    // The ladder.
    for z in [0.62, 0.98] {
        w.rod(
            Coat::Silver,
            [front - 0.20, 0.0, z],
            [front - 0.05, 1.95, z],
            0.020,
            0.0,
        );
    }
    for k in 0..5 {
        let y = 0.28 + 0.30 * k as f32;
        let x = front - 0.20 + 0.15 * y / 1.95;
        w.rod(Coat::Silver, [x, y, 0.62], [x, y, 0.98], 0.015, 0.0);
    }
    // A curtain half drawn before the lower one.
    for k in 0..5 {
        w.block(
            [Coat::Amber, Coat::Orange][k % 2],
            [0.030, 1.02, 0.095],
            [
                front + 0.05 + 0.022 * (k % 2) as f32,
                0.93,
                z1 - 0.10 - 0.085 * k as f32,
            ],
        );
    }
    parts.push(w.here());
    parts
}

/// A suit that hangs by the airlock: its back to the wall, its helmet over
/// it.
fn suit(z: f32, trim: Coat) -> Vec<Generator> {
    let x = HALF[0] - THICK - 0.22;
    let mut parts = vec![
        cushion(
            [0.15, 0.34, 0.24],
            [0.6, 0.7],
            [10, 16],
            [x, 1.22, z],
            Coat::White,
        ),
        boss([0.19, 0.20, 0.19], [12, 18], [x, 1.72, z], Coat::White),
        boss(
            [0.10, 0.125, 0.145],
            [10, 16],
            [x - 0.105, 1.73, z],
            Coat::Navy,
        ),
        drum(0.165, 0.05, 16, [x, 1.54, z], trim),
    ];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [x, 0.98, z + e * 0.11, 0.115],
                [x - 0.02, 0.60, z + e * 0.13, 0.095],
                [x, 0.28, z + e * 0.13, 0.085],
            ],
            [10, 3],
            Coat::White,
        ));
        parts.push(limb(
            &[
                [x, 1.42, z + e * 0.22, 0.085],
                [x - 0.02, 1.10, z + e * 0.31, 0.075],
                [x - 0.05, 0.84, z + e * 0.30, 0.065],
            ],
            [10, 3],
            Coat::White,
        ));
        parts.push(boss(
            [0.13, 0.09, 0.085],
            [8, 12],
            [x - 0.04, 0.22, z + e * 0.13],
            trim,
        ));
    }
    let mut w = Draw::new();
    w.block(trim, [0.32, 0.07, 0.49], [x, 1.02, z]);
    w.block(Coat::Silver, [0.07, 0.17, 0.22], [x - 0.15, 1.28, z]);
    w.block(Coat::Red, [0.03, 0.04, 0.05], [x - 0.185, 1.31, z - 0.05]);
    w.block(Coat::Sky, [0.03, 0.04, 0.05], [x - 0.185, 1.31, z + 0.05]);
    w.block(Coat::Orange, [0.28, 0.06, 0.62], [x + 0.10, 1.97, z]);
    parts.push(w.here());
    parts
}

/// The walls' lower half, the plants under the port, a rug, the hatch to the
/// next module.
fn furniture(joinery: &Joinery) -> Vec<Generator> {
    let [x, z] = HALF.map(|half| half - THICK);
    let mut parts = mess(joinery);
    parts.extend(galley());
    parts.extend(wheel());
    parts.extend(bunks());
    parts.extend(suit(-2.25, Coat::Orange));
    parts.extend(suit(-1.25, Coat::Sky));
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.05, 0.92, 2.0 * z],
            [e * x, 0.46, 0.0],
            Coat::Sky,
        )));
        for (y, tall, coat) in [
            (0.95, 0.05, Coat::Amber),
            (1.03, 0.09, Coat::Orange),
            (1.11, 0.05, Coat::Red),
        ] {
            w.block(coat, [0.065, tall, 2.0 * z + 0.02], [e * x, y, 0.0]);
        }
    }
    // A trough of salads in the light of the port.
    w.block(Coat::White, [0.30, 0.20, 1.50], [-x + 0.16, 1.02, -0.20]);
    w.block(Coat::Earth, [0.24, 0.03, 1.44], [-x + 0.16, 1.118, -0.20]);
    for (k, at) in [-0.82, -0.52, -0.20, 0.10, 0.40].into_iter().enumerate() {
        w.set(
            &crop([0, 2, 0, 1, 0][k]),
            [-x + 0.16, 1.125, at],
            quat_y(1.7 * k as f32),
        );
    }
    // The rug under the pane in the vault.
    let mut rug = Draw::new();
    for (i, coat) in [Coat::White, Coat::Sky, Coat::White, Coat::Amber]
        .into_iter()
        .enumerate()
    {
        let r = 0.98 - 0.22 * i as f32;
        rug.sheet(
            coat,
            &arc([0.0; 2], r, [0.0, TAU * 27.0 / 28.0], 28),
            0.014 + 0.004 * i as f32,
        );
    }
    w.set(&rug, [1.35, 0.0, -0.85], quat_x(-FRAC_PI_2));
    parts.push(w.here());
    parts.extend(round_door([1.70, 1.14, z], id_quat(), 0.66, 0.04));

    let high = |x: f32| {
        let share = 1.0 - (x.abs() / HALF[0]).powf(ROUND);
        SPRING + (RISE - 0.10) * share.powf(1.0 / ROUND)
    };
    for (at, real) in [
        ([STARS.x, 1.92, -2.05], true),
        ([-3.05, 2.10, 0.86], false),
        ([0.45, 2.10, 0.86], true),
    ] {
        parts.extend(burning(pendant(at, high(at[0]), real)));
    }
    burning(parts)
}

/// Round the hull: foil at its foot, and at its back the ring where the next
/// module docks, the water, the air.
fn outside() -> Vec<Generator> {
    let [x, z] = HALF;
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Foil,
            [0.10, 0.26, 2.0 * z + 0.10],
            [e * (x + 0.02), FLOOR + 0.13, 0.0],
        );
    }
    w.block(
        Coat::Foil,
        [2.0 * x + 0.09, 0.25, 0.10],
        [0.0, FLOOR + 0.13, z + 0.02],
    );
    for [from, to] in [[-x, DOOR.x - 0.86], [DOOR.x + 0.86, x]] {
        w.block(
            Coat::Foil,
            [to - from, 0.25, 0.10],
            [(from + to) / 2.0, FLOOR + 0.13, -z - 0.02],
        );
    }
    let mut parts = vec![w.here()];
    let at = [1.70, FLOOR + 1.20, z + 0.02];
    parts.push(bellows(at, plus(at, [0.0, 0.0, 0.34]), 0.80, 2));
    parts.push(tipped(
        drum(0.78, 0.08, 26, plus(at, [0.0, 0.0, 0.37]), Coat::White),
        quat_x(FRAC_PI_2),
    ));
    parts.push(tipped(
        hoop(
            [0.74, 0.06],
            [8, 28],
            plus(at, [0.0, 0.0, 0.41]),
            Coat::Orange,
        ),
        upright(),
    ));
    for (px, coat) in [(-2.9, Coat::Sky), (-2.0, Coat::White)] {
        let foot = [px, FLOOR, z + 0.20];
        parts.push(firm(bottle(foot, [0.36, 1.75], coat)));
        parts.extend(stripes(plus(foot, [0.0, 0.98, 0.0]), 0.352, 0.20));
    }
    parts.push(rod(
        [-2.9, FLOOR + 1.70, z + 0.20],
        [-2.9, FLOOR + 2.15, z - 0.05],
        0.035,
        Coat::Silver,
    ));
    parts.push(rod(
        [-2.0, FLOOR + 1.70, z + 0.20],
        [-2.0, FLOOR + 2.15, z - 0.05],
        0.035,
        Coat::Silver,
    ));
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let size = [2.0 * x + 0.50, 2.0 * z + 1.95];
    let mid = -0.68;
    let mut sole = firm(slab(
        [size[0], FLOOR + 0.05, size[1]],
        [0.0, (FLOOR - 0.05) / 2.0, mid],
        Coat::Printed,
    ));
    sole.kind = with_face(sole.kind, FaceKey::Top, Coat::Hexes.into());
    let joinery = Joinery {
        board: Coat::White.into(),
        leg: Coat::Orange.into(),
        pad: Some(Coat::Red.into()),
    };
    let mut parts = vec![
        footing(size[0], size[1], [0.0, mid], CLEARANCE),
        firm(slab(
            [2.0 * (x - THICK) + 0.04, 0.02, 2.0 * (z - THICK) + 0.04],
            [0.0, FLOOR + 0.002, 0.0],
            cloth([0.46, 0.150, 0.045]),
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 1.9, Coat::Clay),
        [DOOR.x, 0.0, mid - size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(door());
    parts.extend(vault());
    parts.extend(roof());
    parts.extend(terrace());
    parts.extend(outside());
    parts.extend(carried(
        furniture(&joinery),
        [0.0, FLOOR + 0.012, 0.0],
        id_quat(),
        1.0,
    ));
    parts.push(keeper(
        [-1.45, FLOOR, 1.85],
        1.0,
        ThemeArchetype::SpaceOutpost,
        0x6A11,
    ));
    nest(sole, bind_tight(massed(parts)))
}
