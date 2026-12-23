//! Overlook Tower - a Roadside secondary that leads a highway strip from its
//! scenic hill. A mint steel tower with a broad stair winding up its column
//! to a round deck under a saucer of a roof, and beside it the reason to
//! climb: a sauropod as tall as the tower, painted like a sunset, who puts
//! its head over the rail to see who has come up. Bulbs run up an arrow on
//! the front (-Z), where the stair begins; a kiosk sells ices at the foot.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, cut_round, drum, firm, footing, id_quat, limb, nest, plus,
    quat_mul, quat_y, quat_z, round, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{self, Coat};
use super::signs::{self, Pen, front};
use super::streamline::{self, Body};
use super::{desert, fx};

pub struct OverlookTower;

impl CatalogueEntry for OverlookTower {
    fn slug(&self) -> &'static str {
        "overlook_tower"
    }
    fn name(&self) -> &'static str {
        "Overlook Tower"
    }
    fn description(&self) -> &'static str {
        "Mint lookout tower with a winding stair, and a giant sunset-coloured sauropod looking over its rail."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn leads(&self) -> bool {
        true
    }
    fn site(&self) -> SitePreference {
        SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Ground the tower stands on, and the deck's top.
const GRADE: f32 = 0.18;
const DECK: f32 = 15.3;
/// Steps to a turn, and in all: the last rise is the deck itself.
const TURN: usize = 14;
const RISES: usize = 42;
const RISE: f32 = (DECK - GRADE) / RISES as f32;
/// The column's radius, the stair's outer edge, and the deck's.
const COLUMN: f32 = 0.50;
const STAIR: f32 = 1.98;
const RIM: f32 = 3.15;
/// The deck's steps that are left open over the stair's last turn.
const WELL: std::ops::Range<usize> = 7..13;
/// Half the tower's width at its foot and under the deck.
const FOOT_HALF: f32 = 2.45;
const TOP_HALF: f32 = 2.10;

fn build_tree() -> Generator {
    let mut root = footing(6.2, 6.2, [0.0, 0.0], 8.0);
    attach(&mut root, tower());
    attach(&mut root, footing(3.6, 7.4, [5.35, 1.4], 8.0));
    attach(&mut root, sauropod());
    attach(&mut root, footing(3.2, 3.2, [-5.6, -1.4], 8.0));
    attach(&mut root, kiosk());
    root
}

/// The direction of step `i`, the first one to the front.
fn way(i: usize) -> f32 {
    -PI / 2.0 + TAU * i as f32 / TURN as f32
}

fn half_at(y: f32) -> f32 {
    FOOT_HALF + (TOP_HALF - FOOT_HALF) * (y - GRADE) / (DECK - GRADE)
}

fn corners(y: f32) -> [[f32; 3]; 4] {
    let h = half_at(y);
    [[-h, y, -h], [h, y, -h], [h, y, h], [-h, y, h]]
}

fn tower() -> Generator {
    let pad = firm(worn(
        [6.5, 0.24, 6.5],
        0.5,
        [0.0, GRADE - 0.12, 0.0],
        Coat::Concrete,
    ));
    let mut parts = vec![firm(drum(
        COLUMN,
        DECK - GRADE + 2.9,
        20,
        [0.0, (DECK + GRADE + 2.9) / 2.0, 0.0],
        Coat::Cream,
    ))];
    // The stripes that climb the column with the stair.
    let mut pen = Pen::new();
    for (i, y) in [1.9_f32, 5.2, 8.5, 11.83].into_iter().enumerate() {
        for (k, coat) in [Coat::Cherry, Coat::Sunset, Coat::Amber]
            .into_iter()
            .enumerate()
        {
            let y = y + 0.62 * k as f32;
            let r = COLUMN + 0.012 + 0.002 * (i % 2) as f32;
            pen.rod(coat, [0.0, y, 0.0], [0.0, y + 0.36, 0.0], r, 0.0);
        }
    }
    // Four legs and what ties them.
    for (foot, head) in corners(GRADE).into_iter().zip(corners(DECK - 0.25)) {
        parts.push(limb(
            &[
                [foot[0], GRADE - 0.05, foot[2], 0.17],
                [head[0], head[1], head[2], 0.13],
            ],
            [10, 2],
            Coat::Mint,
        ));
        parts.push(firm(slab(
            [0.62, 0.42, 0.62],
            [foot[0], GRADE + 0.18, foot[2]],
            Coat::Cherry,
        )));
    }
    let lines = [GRADE + 0.42, 4.1, 7.8, 11.5, DECK - 0.35];
    for &y in &lines[1..] {
        let c = corners(y);
        for k in 0..4 {
            pen.rod(Coat::Mint, c[k], c[(k + 1) % 4], 0.07, 0.0);
        }
    }
    for (n, pair) in lines.windows(2).enumerate() {
        let (low, high) = (corners(pair[0]), corners(pair[1]));
        for k in 0..4 {
            let j = (k + 1) % 4;
            // The stair begins through the front of the lowest panel.
            if n == 0 && k == 0 {
                continue;
            }
            let out = [
                [0.0, 0.0, -0.06],
                [0.06, 0.0, 0.0],
                [0.0, 0.0, 0.06],
                [-0.06, 0.0, 0.0],
            ][k];
            pen.rod(Coat::Chrome, low[k], high[j], 0.034, 0.0);
            pen.rod(
                Coat::Chrome,
                plus(low[j], out),
                plus(high[k], out),
                0.034,
                0.0,
            );
        }
    }
    parts.extend(stair(&mut pen));
    parts.extend(deck(&mut pen));
    parts.push(pen.here());
    // A record holds 16 KiB of rules a drawing, so the roof has its own.
    let mut pen = Pen::new();
    parts.extend(roof(&mut pen));
    parts.push(pen.here());
    let mut tower = nest(pad, bind_walls(parts));
    for part in arrow() {
        attach(&mut tower, part);
    }
    tower
}

/// The treads, each a solid slab, and the rail that climbs outside them.
fn stair(pen: &mut Pen) -> Vec<Generator> {
    let mut parts = Vec::new();
    let middle = (COLUMN + STAIR) / 2.0 - 0.02;
    let mut hand = Vec::new();
    for i in 0..RISES - 1 {
        let y = GRADE + RISE * (i + 1) as f32;
        let at = round(way(i), middle, y - 0.045);
        let coat = [Coat::Cream, Coat::Rose][i % 2];
        parts.push(firm(tipped(
            slab([STAIR - COLUMN + 0.06, 0.09, 0.74], at, coat),
            quat_y(-way(i)),
        )));
        let foot = round(way(i), STAIR - 0.03, y - 0.03);
        let head = plus(foot, [0.0, 0.98, 0.0]);
        pen.rod(Coat::Chrome, foot, head, 0.018, 0.0);
        let [x, y, z] = head;
        hand.push([x, y, z, 0.026]);
    }
    pen.cane(Coat::Cherry, &hand);
    parts
}

/// The deck in wedges round the column, open over the stair, its parapet and
/// rails, two pairs of coin binoculars and a bench.
fn deck(pen: &mut Pen) -> Vec<Generator> {
    let mut parts = Vec::new();
    let step = TAU / TURN as f32;
    let floor = Coat::Faded([0.62, 0.50, 0.38]);
    for k in 0..TURN {
        let a = way(k);
        let ring = |from: f32, to: f32, down: f32| {
            let top = DECK - down;
            let wide = 2.0 * to * (step / 2.0).tan() + 0.02;
            let at = round(a, (from + to) / 2.0, top - 0.11);
            firm(tipped(slab([to - from, 0.22, wide], at, floor), quat_y(-a)))
        };
        // The wedges lap, so no two that touch lie equally high.
        parts.push(ring(STAIR + 0.08, RIM, 0.003 * (k % 2) as f32));
        if !WELL.contains(&k) {
            let down = 0.006 + 0.003 * (k % 5) as f32;
            parts.push(ring(COLUMN - 0.05, STAIR + 0.10, down));
        }
        // The parapet leans out, cream and cherry by turns.
        let wide = 2.0 * (RIM + 0.05) * (step / 2.0).tan();
        let at = round(a, RIM + 0.06, DECK + 0.20);
        let turn = quat_mul(quat_y(-a), quat_z(-0.20));
        let coat = [Coat::Cream, Coat::Cherry][k % 2];
        parts.push(firm(tipped(slab([0.07, 0.86, wide], at, coat), turn)));
        let post = round(a + step / 2.0, RIM + 0.16, DECK + 0.48);
        let head = round(a + step / 2.0, RIM + 0.21, DECK + 1.05);
        let next = round(a + step * 1.5, RIM + 0.21, DECK + 1.05);
        pen.rod(Coat::Chrome, post, head, 0.024, 0.0);
        pen.rod(Coat::Chrome, head, next, 0.032, 0.0);
        // One bulb under every joint of the parapet.
        let under = round(a + step / 2.0, RIM + 0.05, DECK - 0.20);
        signs::gem(pen, Coat::Bulb, 0.075, under);
        if WELL.contains(&k) {
            let [from, to] = [a - step / 2.0, a + step / 2.0].map(|a| round(a, STAIR + 0.10, DECK));
            pen.rod(
                Coat::Chrome,
                plus(from, [0.0, -0.05, 0.0]),
                plus(from, [0.0, 0.98, 0.0]),
                0.022,
                0.0,
            );
            for y in [0.55, 0.98] {
                pen.rod(
                    Coat::Cherry,
                    plus(from, [0.0, y, 0.0]),
                    plus(to, [0.0, y, 0.0]),
                    0.024,
                    0.0,
                );
            }
        }
    }
    // Where the floor ends over the stair.
    let end = way(WELL.start) - step / 2.0;
    for y in [0.55, 0.98] {
        let [a, b] = [COLUMN - 0.02, STAIR + 0.10].map(|r| round(end, r, DECK + y));
        pen.rod(Coat::Cherry, a, b, 0.024, 0.0);
    }
    // A neon line round the deck's edge.
    let edge: Vec<[f32; 4]> = (0..=TURN)
        .map(|k| {
            let [x, y, z] = round(way(k) + step / 2.0, RIM + 0.03, DECK - 0.29);
            [x, y, z, 0.026]
        })
        .collect();
    pen.cane(Coat::Pink, &edge);
    for turn in [-PI / 2.0 - 0.42, -PI / 2.0 + 0.42] {
        let foot = round(turn, RIM - 0.38, DECK - 0.01);
        pen.set(&binoculars(), foot, quat_y(-turn - PI / 2.0));
    }
    parts
}

/// Coin binoculars on their post, looking to -Z.
fn binoculars() -> Pen {
    let mut pen = Pen::new();
    pen.rod(Coat::Cherry, [0.0, 0.0, 0.0], [0.0, 1.08, 0.0], 0.075, 0.35);
    pen.block(Coat::Chrome, [0.34, 0.24, 0.32], [0.0, 1.20, 0.02]);
    pen.rod(
        Coat::Chrome,
        [0.0, 1.31, 0.02],
        [0.0, 1.40, 0.02],
        0.16,
        0.5,
    );
    for x in [-0.085, 0.085] {
        pen.rod(Coat::Cream, [x, 1.22, 0.10], [x, 1.22, -0.24], 0.070, 0.0);
        pen.rod(Coat::Dark, [x, 1.22, -0.21], [x, 1.22, -0.248], 0.056, 0.0);
        pen.rod(Coat::Dark, [x, 1.24, 0.10], [x, 1.24, 0.24], 0.042, 0.0);
    }
    pen
}

/// A saucer on the column's head, its underside ribbed in sunset colours, a
/// star over it.
fn roof(pen: &mut Pen) -> Vec<Generator> {
    let y = DECK + 2.55;
    let parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (0.62, 0.0),
                (2.75, 0.50),
                (2.98, 0.60),
                (2.98, 0.70),
                (2.60, 0.80),
                (1.20, 1.02),
                (0.55, 1.08),
                (0.40, 1.32),
                (0.0, 1.38),
            ],
            28,
            [0.0, y, 0.0],
            Coat::Cream,
        )),
        cut_round(
            &[(0.0, 0.61), (3.02, 0.61), (3.02, 0.69), (0.0, 0.69)],
            28,
            [0.0, y, 0.0],
            Coat::Cherry,
        ),
        // The lamp on the column's head, seen from below through the ribs.
        drum(0.60, 0.24, 20, [0.0, y - 0.10, 0.0], Coat::Opal),
    ];
    let mut ribs = Pen::new();
    for (i, coat) in [Coat::Sunset, Coat::Amber].into_iter().enumerate() {
        let a = TAU / 14.0 * i as f32;
        let (from, to) = (round(a, 0.55, -0.01), round(a, 2.76, 0.485));
        ribs.rod(coat, from, to, 0.06, 0.0);
    }
    pen.set(&round_set(&ribs, 7), [0.0, y, 0.0], id_quat());
    pen.rod(
        Coat::Chrome,
        [0.0, y + 1.30, 0.0],
        [0.0, y + 2.35, 0.0],
        0.055,
        0.4,
    );
    signs::sputnik(
        pen,
        [0.0, y + 2.45, 0.0],
        0.85,
        17,
        [Coat::Chrome, Coat::Gold, Coat::Cherry],
    );
    parts
}

fn round_set(what: &Pen, n: usize) -> Pen {
    let mut pen = Pen::new();
    pen.round(what, n, 0.0);
    pen
}

/// Up here: an arrow on the front legs, its bulbs running upward.
fn arrow() -> Vec<Generator> {
    let spine = signs::flowing(
        &[
            [-0.55, -2.1],
            [0.10, -1.35],
            [0.22, -0.3],
            [-0.02, 0.9],
            [0.0, 1.55],
        ],
        3,
    );
    let cut = signs::ribbon(&spine, [0.62, 0.95], Some([1.05, 0.95]));
    let at = [0.0, 8.9, -half_at(8.9) - 0.30];
    let mut pen = Pen::new();
    signs::board(
        &mut pen,
        &cut,
        0.20,
        [Coat::Cherry, Coat::Dusk, Coat::Cream],
    );
    let rim = signs::sized(&cut, 0.90, [0.0, 0.02]);
    signs::tube(&mut pen, Coat::Pink, &signs::closed(&rim), 0.022);
    let mut parts = signs::chasing(&mut pen, &signs::spaced(&spine, 15), 0.080, at, front());
    // It hangs on two bars between the legs.
    let mut bars = Pen::new();
    for y in [7.8, 10.3] {
        let h = half_at(y);
        for x in [-0.25, 0.25] {
            bars.rod(Coat::Iron, [x, y, -h - 0.18], [x, y, -h + 0.02], 0.035, 0.0);
        }
        bars.rod(Coat::Mint, [-h, y, -h], [h, y, -h], 0.055, 0.0);
    }
    let mut frame = pen.part(at, front());
    frame.audio = fx::neon_buzz();
    parts.push(frame);
    parts.push(bars.here());
    parts
}

/// The beast: one long sweep from the tip of its tail behind the tower,
/// through its body on the visitor's left, up its neck to the rail.
fn sauropod() -> Generator {
    const RUN: [[f32; 4]; 16] = [
        [-3.70, 0.36, 5.60, 0.12],
        [-1.60, 0.62, 6.30, 0.30],
        [0.80, 1.15, 6.55, 0.52],
        [2.90, 2.05, 5.75, 0.88],
        [4.45, 3.05, 4.05, 1.38],
        [5.25, 3.70, 2.10, 1.72],
        [5.45, 4.05, 0.10, 1.60],
        [5.45, 5.05, -1.60, 1.12],
        [5.40, 6.90, -2.45, 0.80],
        [5.30, 9.30, -2.55, 0.63],
        [5.15, 11.7, -2.15, 0.54],
        [4.95, 14.0, -1.55, 0.49],
        [4.62, 15.9, -1.00, 0.47],
        [4.10, 16.85, -0.70, 0.50],
        [3.45, 16.95, -0.50, 0.42],
        [2.98, 16.80, -0.38, 0.27],
    ];
    let hide = Coat::Paint([0.86, 0.25, 0.055]);
    let chest = firm(boss([1.62, 1.50, 2.35], [14, 22], [5.40, 3.62, 1.05], hide));
    let mut parts = vec![limb(&RUN, [20, 3], hide)];
    // The pale throat and belly: the same sweep, moved to its underside.
    let under: Vec<[f32; 4]> = (1..16)
        .map(|i| {
            let [x, y, z, r] = RUN[i];
            // Below while it runs along the ground, toward the road where it
            // stands up.
            let up = [
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.25, 0.7, 1.0, 1.0, 1.0, 0.95, 0.75, 0.25, 0.0, 0.0,
            ][i];
            let drop = 0.20 * r;
            [x, y - drop * (1.0 - up), z - drop * up, r * 0.885]
        })
        .collect();
    parts.push(limb(&under, [16, 3], Coat::Cream));
    // Four legs like pillars, toenails on them.
    let mut pen = Pen::new();
    for (i, [x, z]) in [[4.45, -1.05], [6.45, -0.80], [4.40, 3.05], [6.30, 3.20]]
        .into_iter()
        .enumerate()
    {
        let lean = [-0.12, 0.12, -0.10, 0.14][i];
        parts.push(firm(limb(
            &[
                [x - lean * 2.0, 3.35, z, 0.92],
                [x, 1.90, z, 0.66],
                [x + lean, 0.80, z, 0.55],
                [x + lean, 0.12, z - 0.04, 0.64],
            ],
            [14, 3],
            hide,
        )));
        for k in 0..3 {
            let a = -PI / 2.0 + 0.62 * (k as f32 - 1.0);
            let toe = plus([x + lean, 0.20, z - 0.04], round(a, 0.60, 0.0));
            pen.rod(
                Coat::Cream,
                plus(toe, [0.0, -0.10, 0.0]),
                plus(toe, [0.0, 0.22, 0.0]),
                0.13,
                0.7,
            );
        }
    }
    parts.extend(crest(&RUN, &mut pen));
    // Its face: it smiles, and it has seen you.
    for side in [1.0_f32, -1.0] {
        let out = |x: f32, y: f32, far: f32| [x + 0.06 * side, y, -0.60 - side * far];
        parts.push(boss(
            [0.13, 0.15, 0.09],
            [8, 12],
            out(3.80, 17.20, 0.36),
            Coat::Cream,
        ));
        parts.push(boss(
            [0.070, 0.085, 0.05],
            [6, 10],
            out(3.74, 17.20, 0.425),
            Coat::Dark,
        ));
        let lid = [
            out(3.95, 17.33, 0.40),
            out(3.78, 17.38, 0.42),
            out(3.63, 17.31, 0.40),
        ];
        pen.cane(Coat::Cherry, &lid.map(|[x, y, z]| [x, y, z, 0.035]));
        let smile = [
            out(3.72, 16.70, 0.385),
            out(3.45, 16.76, 0.335),
            out(3.16, 16.86, 0.215),
        ];
        pen.cane(Coat::Cherry, &smile.map(|[x, y, z]| [x, y, z, 0.026]));
        pen.coin(Coat::Dark, [0.030, 0.03], out(2.93, 16.98, 0.10));
    }
    parts.push(pen.here());
    nest(chest, bind(parts))
}

/// Cherry plates down its back and amber spots on its flanks.
fn crest(run: &[[f32; 4]], pen: &mut Pen) -> Vec<Generator> {
    for (i, pair) in run.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        for k in 0..2 {
            let t = 0.25 + 0.5 * k as f32;
            let at = [0, 1, 2, 3].map(|n| a[n] + (b[n] - a[n]) * t);
            let along = [0, 1, 2].map(|n| b[n] - a[n]);
            let long = along.iter().map(|v| v * v).sum::<f32>().sqrt();
            let along = along.map(|v| v / long);
            // Its back is away from the ground, and up the neck away from
            // the road.
            let up = if along[1] > 0.55 {
                [0.35, 0.25, 0.9]
            } else {
                [0.0, 1.0, 0.0]
            };
            let dot: f32 = (0..3).map(|n| up[n] * along[n]).sum();
            let out = [0, 1, 2].map(|n| up[n] - along[n] * dot);
            let far = out.iter().map(|v| v * v).sum::<f32>().sqrt();
            let out = out.map(|v| v / far);
            let foot = [0, 1, 2].map(|n| at[n] + out[n] * at[3] * 0.93);
            let tall = (0.10 + at[3] * 0.34).min(0.55);
            if i == 14 && k == 1 {
                continue;
            }
            let tip = [0, 1, 2].map(|n| foot[n] + out[n] * tall - along[n] * tall * 0.35);
            pen.rod(Coat::Cherry, foot, tip, tall * 0.42, 0.92);
        }
    }
    // Spots: flat bosses sunk in the hide.
    let mut parts = Vec::new();
    for (at, r) in [
        ([6.98, 4.10, 1.10], 0.36),
        ([6.93, 3.30, 2.10], 0.26),
        ([6.98, 3.25, 0.15], 0.22),
        ([6.55, 4.75, 2.05], 0.24),
        ([3.92, 4.00, 1.30], 0.32),
        ([4.05, 3.35, 0.30], 0.22),
        ([4.10, 4.55, 2.20], 0.22),
    ] {
        parts.push(boss([0.10, r, r], [6, 14], at, Coat::Amber));
    }
    parts
}

/// The kiosk: a drum in cherry and cream with an open hatch, ices painted on
/// its board, a striped roof like a cap.
fn kiosk() -> Generator {
    const BOX: Body = Body {
        size: [2.9, 2.5],
        corner: 1.05,
        at: [-5.6, -1.4],
        gap: 1.9,
    };
    let whole = BOX.whole();
    let [x, z] = BOX.at;
    let floor = firm(whole.plate([0.0, 0.26], 0.24, Coat::Concrete));
    let mut parts = vec![
        firm(whole.plate([0.22, 1.16], 0.0, coats::checker(coats::CHERRY))),
        whole.band([1.10, 1.20], 0.10, Coat::Chrome),
        firm(whole.plate([1.14, 1.19], 0.09, Coat::Cream)),
        BOX.band([1.18, 2.42], 0.0, Coat::Cream),
        whole.band([2.40, 2.72], 0.02, Coat::Mint),
        firm(whole.plate([2.68, 2.80], 0.30, Coat::Cream)),
        whole.band([2.70, 2.78], 0.33, Coat::Cherry),
        firm(slab([2.2, 1.24, 0.10], [x, 1.80, z + 0.50], Coat::Room)),
    ];
    parts.extend(BOX.core([1.16, 2.42], 0.08, Coat::Cream));
    let mut pen = Pen::new();
    streamline::pendant(&mut pen, Coat::Sunset, [x - 0.35, 2.70, z - 0.25], 0.10);
    // Jars and cones on the counter.
    for (i, coat) in [Coat::Rose, Coat::Mint, Coat::Amber, Coat::Cherry]
        .into_iter()
        .enumerate()
    {
        let at = [x + 0.72 - 0.27 * i as f32, 1.18, z - 0.75];
        pen.rod(coat, at, plus(at, [0.0, 0.17, 0.0]), 0.085, 0.0);
        pen.rod(
            Coat::Chrome,
            plus(at, [0.0, 0.17, 0.0]),
            plus(at, [0.0, 0.21, 0.0]),
            0.075,
            0.4,
        );
    }
    // The cone on the roof is as tall as a child.
    pen.rod(Coat::Amber, [x, 3.75, z], [x, 2.78, z], 0.36, 0.86);
    for (y, r, coat) in [
        (3.72, 0.42, Coat::Rose),
        (4.02, 0.34, Coat::Cream),
        (4.28, 0.25, Coat::Mint),
    ] {
        pen.rod(coat, [x, y, z], [x, y + 0.20, z], r, 0.25);
        pen.rod(coat, [x, y + 0.02, z], [x, y - 0.12, z], r, 0.35);
    }
    signs::gem(&mut pen, Coat::Cherry, 0.11, [x, 4.56, z]);
    parts.push(pen.here());
    parts.push(desert::drift(
        [1.0, 0.16, 0.45],
        [x - 1.1, 0.10, z + 1.55],
        0.4,
    ));
    nest(floor, bind_walls(parts))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A landmark's record stays well inside the 100 KiB budget.
    #[test]
    fn stays_well_inside_the_record_budget() {
        let bytes = serde_json::to_vec(&OverlookTower.build(""))
            .expect("a built entry serialises")
            .len();
        assert!(bytes < 60_000, "overlook_tower serialises to {bytes} B");
    }

    /// Every rise of the stair can be climbed, and nobody meets the deck with
    /// their head on the way up.
    #[test]
    fn the_stair_can_be_climbed() {
        const { assert!(RISE <= 0.45, "a rise of more than 45 cm") };
        let last_under = GRADE + RISE * (2 * TURN + WELL.start) as f32;
        assert!(DECK - 0.22 - last_under >= 2.0, "{last_under}");
        assert_eq!((RISES - 1) % TURN, WELL.end % TURN);
    }
}
