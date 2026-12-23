//! Neon dock - a harbour's night market (#1796, redrawn in #972): five
//! freight containers opened into stalls, two storeys of them, with awnings,
//! gardens on their lids and a picture in neon over each. A pontoon on the
//! water side (-Z) has tables under paper umbrellas and a sampan hauled up
//! as a soup kitchen; a yellow harbour crane holds a neon koi out over the
//! water and the strings of lanterns that light it all.
//!
//! The market is one mass, packed coat by coat ([`super::pack`]); the crane
//! is a subtree of its own, so the ruin pass leans it whole.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    carried, drum, firm, footing, hoop, jitter, limb, nest, plus, quat_x, quat_y, quat_z, slab,
    thrown, tipped, turns, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::market::{
    awning, bar, cable, cooler, flowers, lantern, plant, rail, stool, string, tank, washing, window,
};
use super::pack::packed;
use super::tubes::{BOWL, CAT, FAN, KOI, LOTUS, MASK, Picture, Sketch};

/// The spacing circle the settlement keeps round the dock: the pier's half
/// diagonal.
const CLEARANCE: f32 = 13.0;
/// The pier: its width along the shore and its depth inland, the main deck's
/// top, and where the main deck gives way to the pontoon.
const PIER_W: f32 = 22.0;
const PIER_D: f32 = 14.0;
const DECK_TOP: f32 = 0.5;
const PONTOON_TOP: f32 = 0.3;
const DECK_FRONT: f32 = -4.0;
/// A shipping container's length, height and depth.
const BOX: [f32; 3] = [6.1, 2.6, 2.44];
/// The front face of the stall row.
const STALL_FRONT: f32 = 0.8;

const CLAY: Coat = Coat::Ribbed([0.54, 0.17, 0.085], 0.35);
const SEA: Coat = Coat::Ribbed([0.050, 0.27, 0.26], 0.30);
const MILK: Coat = Coat::Ribbed([0.46, 0.62, 0.52], 0.30);
const BERRY: Coat = Coat::Ribbed([0.32, 0.075, 0.20], 0.30);
const SUN: Coat = Coat::Ribbed([0.74, 0.43, 0.045], 0.35);

pub struct NeonDock;

impl CatalogueEntry for NeonDock {
    fn slug(&self) -> &'static str {
        "neon_dock"
    }
    fn name(&self) -> &'static str {
        "Neon Dock"
    }
    fn description(&self) -> &'static str {
        "A harbour night market in stacked containers; a yellow crane holds a neon koi over the water."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CYBER_BAND
    }
    /// A pier: it stands where the land meets the water.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// What a stall sells: its steel, the cloth of its awning, its picture.
struct Trade {
    wall: Coat,
    cloth: [Coat; 2],
    sign: &'static Picture,
    gas: [Coat; 3],
    wide: f32,
}

fn build_tree() -> Generator {
    let row = STALL_FRONT + BOX[2] * 0.5;
    let up = DECK_TOP + BOX[1] - 0.02;
    let mut parts = deck();
    parts.extend(pontoon());

    let soup = Trade {
        wall: CLAY,
        cloth: [Coat::Red, Coat::Cream],
        sign: &BOWL,
        gas: [Coat::Magenta, Coat::Cyan, Coat::Acid],
        wide: 2.3,
    };
    let fruit = Trade {
        wall: MILK,
        cloth: [Coat::Yellow, Coat::Cream],
        sign: &FAN,
        gas: [Coat::Lantern, Coat::Acid, Coat::Magenta],
        wide: 2.3,
    };
    let tea = Trade {
        wall: SEA,
        cloth: [Coat::Enamel, Coat::Cream],
        sign: &LOTUS,
        gas: [Coat::Magenta, Coat::Cyan, Coat::Acid],
        wide: 2.6,
    };
    let toys = Trade {
        wall: BERRY,
        cloth: [Coat::Pink, Coat::Cream],
        sign: &MASK,
        gas: [Coat::Magenta, Coat::Acid, Coat::Cyan],
        wide: 2.2,
    };
    let radios = Trade {
        wall: SUN,
        cloth: [Coat::Plum, Coat::Yellow],
        sign: &CAT,
        gas: [Coat::Cyan, Coat::Magenta, Coat::Acid],
        wide: 2.3,
    };

    // The left stack is one high, with a garden and a tank on its lid.
    let mut left = stall([-7.0, DECK_TOP, row], &soup, 0);
    left.extend(over([-7.9, up, STALL_FRONT + 0.3], &soup));
    left.extend(garden([-6.4, up, row + 0.25], 3));
    left.extend(tank([-9.05, up, row + 0.30], 0.72, 1.25, 0.55, Coat::Cream));
    parts.extend(left);
    // The other two are two high: two stalls below, two above, offset.
    for (x, below, top_x, above, salt) in
        [(0.0, &fruit, -3.5, &toys, 1), (7.0, &tea, 3.5, &radios, 2)]
    {
        parts.extend(stall([x, DECK_TOP, row], below, salt));
        let mut upper = stall([top_x, up, row + 0.05], above, salt + 3);
        upper.extend(over([top_x, up + BOX[1], STALL_FRONT + 0.35], above));
        upper.extend(over([top_x + 3.5, up, STALL_FRONT + 0.9], below));
        if salt == 2 {
            upper.extend(garden([top_x + 1.2, up + BOX[1], row + 0.4], 5));
        } else {
            let line = [top_x - 2.6, up + BOX[1] + 1.5, row + 0.5];
            upper.extend(washing(line, plus(line, [4.6, 0.0, 0.2]), 6, 2));
            upper.push(bar(line, plus(line, [0.0, -1.55, 0.0]), 0.03, Coat::Iron));
            let far = plus(line, [4.6, 0.0, 0.2]);
            upper.push(bar(far, plus(far, [0.0, -1.55, 0.0]), 0.03, Coat::Iron));
        }
        parts.extend(upper);
    }
    for (x, wall, salt) in [(-6.4, SEA, 0), (1.2, CLAY, 1)] {
        parts.extend(store([x, DECK_TOP, 5.4], wall, salt));
    }
    parts.extend(gallery());
    parts.push(lanterns());
    let mut parts = packed(parts, &PAINT);
    parts.push(crane());
    let mut root = nest(footing(PIER_W, PIER_D, [0.0, 0.0], CLEARANCE), parts);
    // Signature life: the neon's buzz over the market.
    root.audio = fx::neon_buzz();
    root
}

/// What a small thing of the market is painted instead: every coat is a draw.
const PAINT: [(Coat, Coat); 6] = [
    (Coat::Dark, Coat::Iron),
    (Coat::Black, Coat::Iron),
    (Coat::Rubber, Coat::Iron),
    (Coat::Blue, Coat::Enamel),
    (Coat::Blossom, Coat::Pink),
    (Coat::Zinc, Coat::Chrome),
];

/// The pier's main deck and the boards of the market floor.
fn deck() -> Vec<Generator> {
    let d = PIER_D * 0.5 - DECK_FRONT;
    let slab_ = firm(slab(
        [PIER_W, DECK_TOP, d],
        [0.0, DECK_TOP * 0.5, DECK_FRONT + d * 0.5],
        Coat::Rose,
    ));
    let mut parts = vec![
        slab_,
        firm(slab(
            [21.6, 0.10, 4.35],
            [0.0, DECK_TOP - 0.02, -1.70],
            Coat::Deck,
        )),
        slab(
            [PIER_W + 0.06, 0.14, 0.12],
            [0.0, DECK_TOP - 0.10, DECK_FRONT - 0.01],
            Coat::Iron,
        ),
    ];
    let mut lit = Sketch::default();
    lit.rod(
        Coat::Cyan,
        [10.7, DECK_TOP - 0.10, DECK_FRONT - 0.09],
        [-10.7, DECK_TOP - 0.10, DECK_FRONT - 0.09],
        0.028,
    );
    parts.push(lit.at([0.0; 3]));
    parts
}

/// The floating platform along the water side, and what goes on upon it:
/// tables, umbrellas, a boat that sells soup.
fn pontoon() -> Vec<Generator> {
    let front = -PIER_D * 0.5;
    let d = DECK_FRONT - front + 0.1;
    let raft = firm(slab(
        [PIER_W - 0.1, PONTOON_TOP, d],
        [0.0, PONTOON_TOP * 0.5, front + d * 0.5],
        Coat::Deck,
    ));
    let kerb = slab(
        [PIER_W, 0.16, 0.14],
        [0.0, PONTOON_TOP - 0.10, front - 0.01],
        Coat::Iron,
    );
    let mut parts = vec![raft, kerb];
    let mut lit = Sketch::default();
    lit.rod(
        Coat::Magenta,
        [10.8, PONTOON_TOP - 0.06, front - 0.10],
        [-10.8, PONTOON_TOP - 0.06, front - 0.10],
        0.028,
    );
    for (k, x) in [-9.4, -3.1, 3.1, 9.4].into_iter().enumerate() {
        parts.push(tipped(
            hoop(
                [0.26, 0.11],
                [8, 18],
                [x, 0.16 + 0.01 * k as f32, front - 0.12],
                Coat::Rubber,
            ),
            upright(),
        ));
        let at = [x + 1.1, PONTOON_TOP, front + 0.35];
        parts.push(drum(0.15, 0.46, 12, plus(at, [0.0, 0.22, 0.0]), Coat::Iron));
        parts.push(drum(
            0.21,
            0.09,
            12,
            plus(at, [0.0, 0.46, 0.0]),
            Coat::Yellow,
        ));
    }
    for (k, x) in [-1.9, 2.0, 5.6].into_iter().enumerate() {
        parts.extend(table(
            [x, PONTOON_TOP, -5.55 + 0.25 * (k % 2) as f32],
            k,
            &mut lit,
        ));
    }
    parts.extend(sampan([-7.2, PONTOON_TOP, -5.55], &mut lit));
    parts.push(lit.at([0.0; 3]));
    parts
}

/// A table for four round an umbrella of waxed paper.
fn table(at: [f32; 3], salt: usize, lit: &mut Sketch) -> Vec<Generator> {
    let paper = [Coat::Red, Coat::Yellow, Coat::Pink][salt % 3];
    let mut parts = vec![
        drum(0.50, 0.05, 18, plus(at, [0.0, 0.74, 0.0]), Coat::Wood),
        drum(0.30, 0.05, 14, plus(at, [0.0, 0.03, 0.0]), Coat::Iron),
        bar(at, plus(at, [0.0, 2.62, 0.0]), 0.032, Coat::Wood),
        thrown(
            &[
                (0.05, 0.50),
                (0.55, 0.36),
                (1.22, 0.06),
                (1.20, 0.03),
                (0.53, 0.32),
                (0.0, 0.44),
            ],
            20,
            plus(at, [0.0, 2.18, 0.0]),
            paper,
        ),
    ];
    for (i, turn) in turns(10) {
        let (s, c) = turn.sin_cos();
        parts.push(bar(
            plus(at, [0.06 * c, 2.60, 0.06 * s]),
            plus(at, [1.23 * c, 2.215, 1.23 * s]),
            0.011,
            Coat::Wood,
        ));
        if i % 5 == 2 {
            let spot = plus(at, [1.05 * c, 2.24, 1.05 * s]);
            lantern(lit, spot, 0.12, Coat::Lantern);
        }
    }
    for (i, turn) in turns(4) {
        let (s, c) = (turn + 0.5 + 0.2 * jitter(i, salt)).sin_cos();
        parts.extend(stool(plus(at, [0.86 * c, 0.0, 0.86 * s]), 0.46, Coat::Red));
        if i % 2 == salt % 2 {
            let bowl = plus(at, [0.30 * c, 0.765, 0.30 * s]);
            parts.push(limb(
                &[
                    [bowl[0], bowl[1], bowl[2], 0.055],
                    [bowl[0], bowl[1] + 0.07, bowl[2], 0.095],
                ],
                [10, 2],
                Coat::Cream,
            ));
        }
    }
    parts
}

/// A sampan on two blocks, its middle a kitchen under a woven hood.
fn sampan(at: [f32; 3], lit: &mut Sketch) -> Vec<Generator> {
    let p = |v: [f32; 3]| plus(at, v);
    let mut parts = Vec::new();
    for x in [-1.3, 1.3] {
        parts.push(slab([0.30, 0.35, 1.0], p([x, 0.175, 0.0]), Coat::Wood));
    }
    // Its hull in strakes: a floor and three planks a side, up at the ends.
    const RUN: [[f32; 3]; 7] = [
        [-2.55, 0.86, 0.20],
        [-1.95, 0.46, 0.44],
        [-1.0, 0.28, 0.60],
        [0.0, 0.24, 0.64],
        [1.0, 0.28, 0.60],
        [1.95, 0.44, 0.44],
        [2.55, 0.78, 0.24],
    ];
    for pair in RUN.windows(2) {
        let [[xa, ya, wa], [xb, yb, wb]] = [pair[0], pair[1]];
        let (x, y, w) = ((xa + xb) / 2.0, (ya + yb) / 2.0, (wa + wb) / 2.0);
        let long = (xb - xa).hypot(yb - ya) + 0.03;
        let tilt = quat_z((yb - ya).atan2(xb - xa));
        parts.push(tipped(
            slab([long, 0.07, w * 1.7], p([x, y + 0.03, 0.0]), Coat::Red),
            tilt,
        ));
        for side in [-1.0, 1.0] {
            for (k, coat) in [Coat::Red, Coat::Enamel, Coat::Wood]
                .into_iter()
                .enumerate()
            {
                let k = k as f32;
                let a = p([xa, ya + 0.10 + 0.17 * k, side * (wa * (0.86 + 0.10 * k))]);
                let b = p([xb, yb + 0.10 + 0.17 * k, side * (wb * (0.86 + 0.10 * k))]);
                parts.push(bar(a, b, 0.095 - 0.008 * k, coat));
            }
        }
    }
    // The hood: hoops of a barrel in slats.
    for k in 0..9 {
        let turn = PI * (k as f32 + 0.5) / 9.0;
        let (s, c) = turn.sin_cos();
        let coat = if k % 2 == 0 {
            Coat::Cream
        } else {
            Coat::Yellow
        };
        let spot = p([0.35, 0.95 + 0.92 * s, 0.68 * c]);
        parts.push(tipped(
            slab([2.1 + 0.05 * (k % 2) as f32, 0.035, 0.31], spot, coat),
            quat_x((0.92 * c).atan2(0.68 * s)),
        ));
    }
    // What it stands on: four posts from the gunwales.
    for x in [-0.58, 1.28] {
        for z in [-0.665, 0.665] {
            parts.push(bar(p([x, 0.52, z]), p([x, 1.12, z]), 0.028, Coat::Wood));
        }
    }
    parts.push(slab([1.7, 0.06, 0.34], p([0.35, 1.08, -0.74]), Coat::Wood));
    parts.push(drum(0.16, 0.22, 14, p([0.72, 1.22, -0.70]), Coat::Chrome));
    parts.push(drum(0.11, 0.16, 12, p([0.28, 1.19, -0.72]), Coat::Iron));
    for k in 0..3 {
        parts.push(limb(
            &[
                [
                    at[0] - 0.12 - 0.2 * k as f32,
                    at[1] + 1.11,
                    at[2] - 0.74,
                    0.05,
                ],
                [
                    at[0] - 0.12 - 0.2 * k as f32,
                    at[1] + 1.18,
                    at[2] - 0.74,
                    0.085,
                ],
            ],
            [10, 2],
            [Coat::Cream, Coat::Red][k % 2],
        ));
    }
    lit.bar(Coat::Bulb, p([0.35, 1.79, -0.20]), [1.5, 0.04, 0.05]);
    for x in [-0.64, 1.34] {
        lit.rod(Coat::Iron, p([x, 1.54, -0.47]), p([x, 1.76, -0.78]), 0.012);
        lantern(lit, p([x, 1.75, -0.76]), 0.14, Coat::Lantern);
    }
    // Eyes at the bow, as a boat should have.
    for side in [-1.0, 1.0] {
        lit.plate(Coat::Cream, p([1.98, 0.74, side * 0.545]), 0.085, 0.05);
        lit.plate(Coat::Iron, p([1.99, 0.74, side * 0.560]), 0.038, 0.06);
    }
    parts
}

/// A container on its floor's middle `base`, open to the front: a lit room
/// with shelves behind a counter, an awning out. Its floor comes first.
fn stall(base: [f32; 3], trade: &Trade, salt: usize) -> Vec<Generator> {
    let [w, h, d] = BOX;
    let p = |v: [f32; 3]| plus(base, v);
    let (front, back) = (-d / 2.0, d / 2.0);
    let wall = trade.wall;
    let mut parts = vec![
        firm(slab([w, 0.14, d], p([0.0, 0.07, 0.0]), Coat::Iron)),
        firm(slab(
            [w - 0.02, 0.10, d - 0.02],
            p([0.0, h - 0.05, 0.0]),
            wall,
        )),
        firm(slab(
            [w - 0.04, h - 0.2, 0.08],
            p([0.0, h / 2.0, back - 0.05]),
            wall,
        )),
        firm(slab(
            [0.08, h - 0.2, d - 0.04],
            p([-w / 2.0 + 0.05, h / 2.0, 0.0]),
            wall,
        )),
        firm(slab(
            [0.08, h - 0.2, d - 0.04],
            p([w / 2.0 - 0.05, h / 2.0, 0.0]),
            wall,
        )),
    ];
    for x in [-w / 2.0 + 0.05, w / 2.0 - 0.05] {
        for z in [front + 0.05, back - 0.05] {
            parts.push(slab([0.17, h - 0.03, 0.17], p([x, h / 2.0, z]), Coat::Iron));
        }
    }
    for y in [0.10, h - 0.09] {
        parts.push(slab(
            [w - 0.1, 0.16, 0.14],
            p([0.0, y, front + 0.03]),
            Coat::Iron,
        ));
        parts.push(slab(
            [w - 0.1, 0.16, 0.10],
            p([0.0, y, back - 0.03]),
            Coat::Iron,
        ));
    }
    // The counter, its goods, the shelves behind.
    parts.push(firm(slab(
        [w - 0.7, 0.86, 0.46],
        p([0.0, 0.55, front - 0.12]),
        Coat::Enamel,
    )));
    parts.push(slab(
        [w - 0.5, 0.06, 0.62],
        p([0.0, 1.00, front - 0.14]),
        Coat::Wood,
    ));
    parts.push(slab(
        [w - 0.9, 0.10, 0.03],
        p([0.0, 0.40, front - 0.355]),
        trade.cloth[0],
    ));
    const GOODS: [Coat; 6] = [
        Coat::Yellow,
        Coat::Red,
        Coat::Mint,
        Coat::Blossom,
        Coat::Cream,
        Coat::Frond,
    ];
    for k in 0..7 {
        let x = -2.35 + 0.78 * k as f32;
        let coat = GOODS[(k + salt) % 6];
        if (k + salt).is_multiple_of(3) {
            parts.push(drum(
                0.13,
                0.26,
                12,
                p([x, 1.15, front - 0.20]),
                Coat::Chrome,
            ));
            continue;
        }
        parts.push(slab(
            [0.52, 0.11, 0.40],
            p([x, 1.075, front - 0.16]),
            Coat::Wood,
        ));
        for i in 0..4 {
            let by = [
                -0.17 + 0.115 * i as f32,
                1.17 + 0.012 * (i % 2) as f32,
                front - 0.20,
            ];
            parts.push(slab([0.10, 0.10, 0.28], p([x + by[0], by[1], by[2]]), coat));
        }
    }
    for y in [1.25, 1.75] {
        parts.push(slab(
            [w - 0.16, 0.04, 0.26],
            p([0.0, y, back - 0.30]),
            Coat::Wood,
        ));
        for k in 0..10 {
            let x = -2.45 + 0.544 * k as f32;
            let tall = 0.20 + 0.07 * jitter(k, salt + 2);
            let coat = GOODS[(k * 5 + salt) % 6];
            parts.push(slab(
                [0.24, tall, 0.16],
                p([x, y + 0.02 + tall / 2.0, back - 0.30]),
                coat,
            ));
        }
    }
    let mut lit = Sketch::default();
    lit.bar(
        Coat::Room,
        p([0.0, 1.35, back - 0.10]),
        [w - 0.3, 2.1, 0.03],
    );
    lit.bar(
        Coat::Bulb,
        p([0.0, h - 0.12, front + 0.55]),
        [w - 1.2, 0.05, 0.07],
    );
    for (k, x) in [-2.75, 2.75].into_iter().enumerate() {
        lit.rod(
            Coat::Iron,
            p([x, h - 0.12, front]),
            p([x, 2.32, front - 0.36]),
            0.014,
        );
        lantern(
            &mut lit,
            p([x, 2.31, front - 0.34]),
            0.17,
            [Coat::Lantern, Coat::Bulb][(k + salt) % 2],
        );
    }
    parts.push(lit.at([0.0; 3]));
    let stripes: Vec<Coat> = (0..11).map(|i| trade.cloth[i % 2]).collect();
    parts.extend(awning(
        p([0.0, 2.44, front - 0.02]),
        p([0.0, 2.02, front - 1.08]),
        5.0,
        &stripes,
    ));
    // Its back is somebody's window.
    if salt >= 3 {
        parts.extend(carried(
            window([0.9, 1.45, 0.0], [1.0, 0.8], Coat::Room, Coat::Cream),
            p([0.0, 0.0, back]),
            quat_y(PI),
            1.0,
        ));
        let vent = carried(
            cooler([0.0; 3], Coat::Zinc),
            p([1.3, 1.6, back + 0.18]),
            quat_y(PI),
            1.0,
        );
        parts.extend(vent);
    }
    parts
}

/// A trade's picture in neon, standing on a lid at `foot` on two irons.
fn over(foot: [f32; 3], trade: &Trade) -> Vec<Generator> {
    let [x, y, z] = foot;
    let w = trade.wide;
    let mut lit = Sketch::default();
    for s in [-1.0, 1.0] {
        lit.rod(
            Coat::Iron,
            [x + s * w * 0.34, y - 0.02, z + 0.06],
            [x + s * w * 0.34, y + w * 0.62, z + 0.06],
            0.035,
        );
        lit.rod(
            Coat::Iron,
            [x + s * w * 0.34, y + w * 0.5, z + 0.06],
            [x + s * w * 0.34, y - 0.02, z + 0.75],
            0.022,
        );
    }
    for up in [0.24, 0.46, 0.60, 0.76] {
        lit.rod(
            Coat::Iron,
            [x - w * 0.46, y + w * up, z + 0.045],
            [x + w * 0.46, y + w * up, z + 0.045],
            0.022,
        );
    }
    lit.picture(trade.sign, [x, y + w * 0.56, z], w, 0.036, trade.gas);
    vec![lit.at([0.0; 3])]
}

/// Beds and pots on a lid, a chair among them.
fn garden(at: [f32; 3], salt: usize) -> Vec<Generator> {
    let mut parts = Vec::new();
    for k in 0..3 {
        let x = -0.9 + 0.95 * k as f32;
        parts.push(slab(
            [0.80, 0.30, 0.50],
            plus(at, [x, 0.14, 0.42]),
            Coat::Wood,
        ));
        parts.extend(plant(
            plus(at, [x, 0.12, 0.42]),
            0.95 + 0.16 * jitter(k, salt),
            Coat::Wood,
            salt * 7 + k,
        ));
    }
    parts.extend(flowers(plus(at, [0.2, -0.01, -0.40]), 1.3, salt));
    parts.push(slab(
        [0.46, 0.05, 0.46],
        plus(at, [1.5, 0.32, -0.2]),
        Coat::Red,
    ));
    parts.push(slab(
        [0.44, 0.50, 0.05],
        plus(at, [1.5, 0.55, 0.02]),
        Coat::Red,
    ));
    for [x, z] in [[-0.2, -0.2], [0.2, -0.2], [0.2, 0.2], [-0.2, 0.2]] {
        parts.push(slab(
            [0.04, 0.32, 0.04],
            plus(at, [1.5 + x, 0.15, -0.2 + z]),
            Coat::Iron,
        ));
    }
    parts
}

/// A closed container behind the row, its doors to the land side's yard.
fn store(base: [f32; 3], wall: Coat, salt: usize) -> Vec<Generator> {
    let [w, h, d] = BOX;
    let p = |v: [f32; 3]| plus(base, v);
    let mut parts = vec![firm(slab([w, h, d], p([0.0, h / 2.0, 0.0]), wall))];
    for y in [0.08, h - 0.06] {
        for z in [-d / 2.0, d / 2.0] {
            parts.push(slab([w + 0.10, 0.15, 0.12], p([0.0, y, z]), Coat::Iron));
        }
    }
    for x in [-w / 2.0, w / 2.0] {
        for z in [-d / 2.0, d / 2.0] {
            parts.push(slab([0.15, h - 0.02, 0.15], p([x, h / 2.0, z]), Coat::Iron));
        }
    }
    let round = |v: Vec<Generator>| carried(v, p([0.0, 0.0, d / 2.0]), quat_y(PI), 1.0);
    parts.extend(round(window(
        [1.6, 1.45, 0.0],
        [1.1, 0.8],
        Coat::Room,
        Coat::Cream,
    )));
    parts.extend(round(flowers([1.6, 0.95, -0.14], 1.2, salt + 9)));
    parts.extend(round(vec![
        slab([1.0, 2.0, 0.06], [-0.2, 1.08, -0.02], Coat::Red),
        slab([1.2, 0.10, 0.12], [-0.2, 2.13, -0.04], Coat::Iron),
        slab([0.05, 0.20, 0.05], [0.2, 1.05, -0.07], Coat::Chrome),
    ]));
    parts.extend(round(cooler([-1.9, 1.75, -0.18], Coat::Cream)));
    parts.extend(plant(
        p([0.95, 0.0, d / 2.0 + 0.2]),
        0.8,
        Coat::Red,
        salt + 2,
    ));
    if salt == 0 {
        let line = p([-2.8, h + 1.4, 0.0]);
        parts.extend(washing(line, plus(line, [5.4, 0.0, 0.0]), 7, 1));
        for x in [0.0, 5.4] {
            parts.push(bar(
                plus(line, [x, 0.0, 0.0]),
                plus(line, [x, -1.45, 0.0]),
                0.03,
                Coat::Iron,
            ));
        }
    } else {
        parts.extend(garden(p([-0.3, h, -0.1]), 8));
    }
    parts
}

/// The gallery along the upper stalls: a boarded walk on posts, railed, with
/// a stair up from the market floor at its left end.
fn gallery() -> Vec<Generator> {
    let level = DECK_TOP + BOX[1] - 0.02;
    let (x0, x1) = (-8.8_f32, 6.6_f32);
    let (z0, z1) = (-0.7_f32, STALL_FRONT + 0.06);
    let post_h = level - DECK_TOP - 0.04;
    let first = firm(slab(
        [0.2, post_h, 0.2],
        [x0 + 0.2, DECK_TOP + post_h * 0.5, z0 + 0.12],
        Coat::Iron,
    ));
    let walk = firm(slab(
        [x1 - x0, 0.16, z1 - z0],
        [(x0 + x1) * 0.5, level - 0.08, (z0 + z1) * 0.5],
        Coat::Deck,
    ));
    let mut parts = vec![first, walk];
    for px in [-4.0, 0.0, 3.6, x1 - 0.2] {
        parts.push(firm(slab(
            [0.2, post_h, 0.2],
            [px, DECK_TOP + post_h * 0.5, z0 + 0.12],
            Coat::Iron,
        )));
        for s in [-1.0, 1.0] {
            parts.push(bar(
                [px, level - 0.75, z0 + 0.12],
                [px + s * 0.65, level - 0.14, z0 + 0.12],
                0.035,
                Coat::Iron,
            ));
        }
    }
    let y = level - 0.01;
    parts.extend(rail(
        [x0 + 1.75, y, z0 + 0.05],
        [x1 - 0.05, y, z0 + 0.05],
        1.0,
        Coat::Red,
    ));
    parts.extend(rail(
        [x1 - 0.05, y, z0 + 0.05],
        [x1 - 0.05, y, z1 - 0.1],
        1.0,
        Coat::Red,
    ));
    // The stair: nine treads of 0.29 m, climbing toward the walk.
    const STEPS: usize = 8;
    let rise = (level - DECK_TOP) / (STEPS + 1) as f32;
    for k in 0..STEPS {
        let top = DECK_TOP + rise * (k + 1) as f32;
        let z = z0 - 0.36 * (STEPS - k) as f32 + 0.20;
        parts.push(firm(slab(
            [1.45, 0.09, 0.40],
            [x0 + 0.92, top - 0.045, z],
            Coat::Deck,
        )));
    }
    for x in [x0 + 0.16, x0 + 1.68] {
        let foot = [x, DECK_TOP + 0.06, z0 - 0.36 * STEPS as f32];
        let head = [x, level - 0.10, z0 + 0.12];
        parts.push(bar(foot, head, 0.06, Coat::Iron));
        parts.push(bar(
            plus(foot, [0.0, 0.92, 0.0]),
            plus(head, [0.0, 0.98, 0.0]),
            0.028,
            Coat::Red,
        ));
        parts.push(bar(foot, plus(foot, [0.0, 0.94, 0.0]), 0.028, Coat::Red));
        parts.push(bar(head, plus(head, [0.0, 1.0, 0.0]), 0.028, Coat::Red));
    }
    let mut lit = Sketch::default();
    lit.rod(
        Coat::Acid,
        [x1 - 0.2, level - 0.10, z0 - 0.035],
        [x0 + 1.9, level - 0.10, z0 - 0.035],
        0.024,
    );
    for k in 0..6 {
        let x = -5.4 + 2.3 * k as f32;
        lit.rod(
            Coat::Iron,
            [x, level - 0.14, z0 + 0.1],
            [x, level - 0.30, z0 + 0.1],
            0.010,
        );
        lantern(
            &mut lit,
            [x, level - 0.28, z0 + 0.1],
            0.16,
            [Coat::Lantern, Coat::Bulb][k % 2],
        );
    }
    parts.push(lit.at([0.0; 3]));
    parts
}

/// Where the crane stands, how high its mast is, and how far out over the
/// water its jib runs.
const CRANE: [f32; 2] = [9.0, -2.4];
const MAST: f32 = 20.0;
const JIB_OUT: f32 = -9.6;

/// The harbour crane at the pier's water corner, painted yellow: a lattice
/// mast, a cab, a jib with its ties, and the koi on two wires.
fn crane() -> Generator {
    let [x, z] = CRANE;
    let half = 0.65_f32;
    let plate = firm(slab([2.1, 0.34, 2.1], [x, DECK_TOP + 0.15, z], Coat::Stone));
    let mut parts = Vec::new();
    let legs = [[-half, -half], [half, -half], [half, half], [-half, half]];
    for [a, b] in legs {
        parts.push(firm(slab(
            [0.17, MAST - DECK_TOP, 0.17],
            [x + a, (MAST + DECK_TOP) * 0.5, z + b],
            Coat::Yellow,
        )));
    }
    const BAYS: usize = 9;
    let rise = (MAST - 1.2) / BAYS as f32;
    for k in 0..=BAYS {
        let y = 0.95 + rise * k as f32;
        for i in 0..4 {
            let ([a, b], [c, d]) = (legs[i], legs[(i + 1) % 4]);
            let lift = 0.05 * (i % 2) as f32;
            parts.push(bar(
                [x + a, y + lift, z + b],
                [x + c, y + lift, z + d],
                0.045,
                Coat::Yellow,
            ));
            if k < BAYS {
                let (from, to) = if (k + i) % 2 == 0 {
                    ([a, b], [c, d])
                } else {
                    ([c, d], [a, b])
                };
                parts.push(bar(
                    [x + from[0], y, z + from[1]],
                    [x + to[0], y + rise, z + to[1]],
                    0.034,
                    Coat::Yellow,
                ));
            }
        }
    }
    // The cab under the jib, looking at the water.
    parts.push(firm(slab(
        [1.5, 1.7, 1.7],
        [x - 1.38, 18.3, z - 0.1],
        Coat::Red,
    )));
    parts.push(slab(
        [1.62, 0.12, 1.85],
        [x - 1.38, 19.2, z - 0.1],
        Coat::Iron,
    ));
    parts.push(slab(
        [1.30, 0.85, 0.06],
        [x - 1.38, 18.55, z - 0.97],
        Coat::Black,
    ));
    parts.push(slab(
        [0.06, 0.85, 1.20],
        [x - 2.14, 18.55, z - 0.1],
        Coat::Black,
    ));
    // The jib: three chords laced together, over the mast and out.
    let jib = MAST + 0.25;
    let (out, tail) = (JIB_OUT, 1.9);
    parts.push(firm(slab(
        [0.9, 0.22, tail - out],
        [x, jib, (out + tail) / 2.0],
        Coat::Yellow,
    )));
    parts.push(bar(
        [x, jib + 0.95, z + 0.4],
        [x, jib + 0.42, out + 0.3],
        0.055,
        Coat::Yellow,
    ));
    const LACES: usize = 9;
    for k in 0..LACES {
        let t = |k: f32| z + 0.4 + (out - z) * k / LACES as f32;
        let up = |k: f32| jib + 0.95 - 0.53 * k / LACES as f32;
        let (a, b) = (k as f32, k as f32 + 0.5);
        for s in [-0.38, 0.38] {
            parts.push(bar(
                [x + s, jib + 0.08, t(a)],
                [x, up(b), t(b)],
                0.026,
                Coat::Yellow,
            ));
            parts.push(bar(
                [x, up(b), t(b)],
                [x + s, jib + 0.08, t(a + 1.0)],
                0.026,
                Coat::Yellow,
            ));
        }
    }
    // Two beams over the legs carry it.
    for side in [-half, half] {
        parts.push(firm(slab(
            [1.50, 0.21, 0.21],
            [x, MAST + 0.05, z + side],
            Coat::Yellow,
        )));
    }
    let peak = [x, jib + 3.3, z + 0.1];
    parts.push(bar([x - 0.35, jib, z], peak, 0.08, Coat::Yellow));
    parts.push(bar([x + 0.35, jib, z], peak, 0.08, Coat::Yellow));
    parts.push(bar(peak, [x, jib + 0.5, out + 1.0], 0.030, Coat::Iron));
    parts.push(bar(peak, [x, jib + 0.7, out + 4.2], 0.030, Coat::Iron));
    parts.push(bar(peak, [x, jib + 0.1, tail - 0.3], 0.030, Coat::Iron));
    parts.push(firm(slab(
        [1.2, 1.25, 1.3],
        [x, jib - 0.70, tail - 0.75],
        Coat::Rose,
    )));

    let mut lit = Sketch::default();
    let size = 5.0;
    let spot = [x, 14.9, -8.1];
    for s in [-1.0, 1.0] {
        lit.rod(
            Coat::Iron,
            [x + s * 0.40, jib, spot[2]],
            [x + s * 0.40, spot[1] + 2.05, spot[2]],
            0.022,
        );
    }
    // A frame of thin iron carries the tubes.
    lit.rod(
        Coat::Iron,
        plus(spot, [-1.2, 2.05, 0.06]),
        plus(spot, [1.2, 2.05, 0.06]),
        0.035,
    );
    lit.rod(
        Coat::Iron,
        plus(spot, [-1.5, 0.35, 0.06]),
        plus(spot, [1.9, 0.35, 0.06]),
        0.030,
    );
    lit.rod(
        Coat::Iron,
        plus(spot, [-0.6, -1.3, 0.06]),
        plus(spot, [2.2, -1.3, 0.06]),
        0.030,
    );
    lit.rod(
        Coat::Iron,
        plus(spot, [0.1, 2.05, 0.06]),
        plus(spot, [0.1, -1.6, 0.06]),
        0.030,
    );
    lit.picture(
        &KOI,
        spot,
        size,
        0.075,
        [Coat::Magenta, Coat::Cyan, Coat::Acid],
    );
    lit.drum(
        Coat::Lantern,
        plus(peak, [0.0, -0.05, 0.0]),
        0.16,
        0.30,
        0.2,
    );
    // Great lanterns down the mast.
    for (k, y) in [16.6, 13.9, 11.2].into_iter().enumerate() {
        let r = 0.62 - 0.05 * k as f32;
        lit.rod(
            Coat::Iron,
            [x + half, y + 0.02, z - 0.6],
            [x + half + 0.95, y + 0.02, z - 0.6],
            0.035,
        );
        lantern(&mut lit, [x + half + 0.85, y, z - 0.6], r, Coat::Lantern);
    }
    parts.push(lit.at([0.0; 3]));
    nest(plate, packed(parts, &PAINT))
}

/// The strings from the mast to the market's lids, and one along the raft.
fn lanterns() -> Generator {
    let [x, z] = CRANE;
    let level = DECK_TOP + BOX[1];
    let mut lit = Sketch::default();
    let papers = [Coat::Lantern, Coat::Bulb, Coat::Lantern];
    string(
        &mut lit,
        [x - 0.7, 9.4, z],
        [-2.76, level + BOX[1] + 1.32, 1.21],
        1.5,
        10,
        0.21,
        &papers,
    );
    string(
        &mut lit,
        [x - 0.7, 8.6, z + 0.6],
        [-6.1, level + BOX[1] + 1.46, 2.52],
        1.5,
        11,
        0.21,
        &papers,
    );
    let post = [-10.4, PONTOON_TOP, -6.3];
    let top = plus(post, [0.0, 4.3, 0.0]);
    lit.rod(Coat::Iron, plus(post, [0.0, -0.1, 0.0]), top, 0.055);
    string(
        &mut lit,
        [x - 0.7, 6.8, z - 0.6],
        top,
        1.7,
        11,
        0.20,
        &papers,
    );
    cable(
        &mut lit,
        Coat::Rubber,
        [x, 7.6, z + 0.6],
        [3.5, level + BOX[1] - 0.1, 3.0],
        0.8,
        6,
        0.03,
    );
    lit.at([0.0; 3])
}
