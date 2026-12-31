//! Habitat dome - the Space-Outpost landmark, and the reason anybody came.
//! Under a dome of glass stands an orange tree in a round bed, with a
//! swing, a bench, a cat, and strings of lanterns before and behind it:
//! at night it is the tree one sees. One walks in by a round passage.
//! What is needed to live is tied on round it: a puffed module on golden
//! legs, a tower of two rooms with a turning dish, a tank of water in foil.
//!
//! There is no material one sees through, so the glass is what a painter
//! would draw: the white bars between the panes, and light on some of them.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::util::{
    bind_walls, block, boss, cut_round, drum, firm, footing, footing_disc, hoop, id_quat, jitter,
    limb, nest, plus, quat_x, quat_y, round, slab, steady, tipped, turned, turning, turns,
    up_along,
};
use crate::making::light::{Lamp, lit};
use crate::pds::{Fp3, Generator};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::fx;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{
    Can, bars, bellows, cat, facing, geodesic, gleams, globe_lamp, leg, lying_x, passage, porthole,
    puffed, ramp, rod, stripes,
};

/// The top of the garden's floor, and of the wall the glass stands on.
const FLOOR: f32 = 0.34;
const WALL: f32 = 1.30;
/// The dome's middle, at the wall's top, and its radius.
const MIDDLE: [f32; 3] = [0.0, WALL, 0.9];
const R: f32 = 4.6;
/// The passage: its mouth, where it enters, half its width.
const MOUTH: f32 = -7.0;
const HALF: f32 = 0.92;

pub struct HabitatDome;

impl CatalogueEntry for HabitatDome {
    fn slug(&self) -> &'static str {
        "habitat_dome"
    }
    fn name(&self) -> &'static str {
        "Habitat Dome"
    }
    fn description(&self) -> &'static str {
        "An orange tree under a dome of glass, strings of lanterns and a bench beneath it, and white modules with warm windows all round."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::OUTPOST_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The point `turn` round the garden, `out` from its middle, `y` high.
fn about(turn: f32, out: f32, y: f32) -> [f32; 3] {
    let [x, y, z] = round(turn, out, y);
    [MIDDLE[0] + x, y, MIDDLE[2] + z]
}

/// The turn of corner `i` of the ten-sided wall; a side looks to the front.
fn corner(i: usize) -> f32 {
    -FRAC_PI_2 + TAU * (i as f32 + 0.5) / 10.0
}

/// The glass: bars, their knots, and light on some panes.
fn glass() -> Vec<Generator> {
    let dome = geodesic(MIDDLE, R);
    let mut parts = Vec::new();
    for [a, b] in dome.struts {
        let [a, b] = [dome.knots[a], dome.knots[b]];
        let low = a[1] < WALL + 0.05 && b[1] < WALL + 0.05;
        // The bar over the way in stays out.
        if low && a[2].max(b[2]) < MIDDLE[2] - 0.9 * R {
            continue;
        }
        parts.push(rod(a, b, if low { 0.085 } else { 0.052 }, Coat::White));
    }
    for &knot in &dome.knots {
        let out = [0, 1, 2].map(|k| knot[k] - MIDDLE[k]);
        parts.push(tipped(
            drum(0.135, 0.13, 12, knot, Coat::Orange),
            up_along(out),
        ));
    }
    for (i, pane) in dome.panes.into_iter().enumerate() {
        let pane = pane.map(|k| dome.knots[k]);
        let low = pane.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let front = pane.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
        if i % 3 == 1 && !(low < WALL + 0.05 && front < -3.0) {
            parts.extend(gleams(pane, MIDDLE));
        }
    }
    parts
}

/// The white wall under it, ten sides with a stripe, open to the passage.
fn wall() -> Vec<Generator> {
    let mut parts = Vec::new();
    let out = R + 0.06;
    for i in 0..10 {
        let [a, b] = [corner(i), corner(i + 1)].map(|turn| about(turn, out, 0.0));
        parts.push(firm(drum(
            0.21,
            WALL + 0.06,
            16,
            about(corner(i), out, WALL / 2.0 + 0.01),
            Coat::White,
        )));
        let long = (b[0] - a[0]).hypot(b[2] - a[2]);
        let mid = [0, 1, 2].map(|k| (a[k] + b[k]) / 2.0);
        let look = corner(i) + TAU / 20.0;
        let way = facing(look);
        // Its last side is the front one: only its two ends are wall.
        let runs = if i == 9 {
            let short = long / 2.0 - HALF;
            vec![(-HALF - short / 2.0, short), (HALF + short / 2.0, short)]
        } else {
            vec![(0.0, long - 0.10)]
        };
        for (off, long) in runs {
            let at = plus(mid, [-off * look.sin(), 0.0, off * look.cos()]);
            let put = |size: [f32; 3], y: f32, coat: Coat| {
                tipped(slab(size, plus(at, [0.0, y, 0.0]), coat), way)
            };
            parts.push(firm(put(
                [long, WALL + 0.02, 0.26],
                WALL / 2.0 - 0.01,
                Coat::White,
            )));
            parts.push(put(
                [long + 0.02, 0.09, 0.42],
                WALL - 0.015 + 0.002 * (i % 2) as f32,
                Coat::White,
            ));
            if i != 9 {
                let foot = plus(at, [0.115 * look.cos(), 0.50, 0.115 * look.sin()]);
                parts.extend(bars(foot, [long - 0.24, 0.52], way));
            }
        }
    }
    parts
}

/// The tree in its bed, and what is under it.
fn garden() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut green = Garden::new(101);
    let bed = 0.80;
    parts.push(firm(drum(
        1.42,
        bed - FLOOR + 0.06,
        24,
        about(0.0, 0.0, (bed + FLOOR) / 2.0 - 0.03),
        Coat::Printed,
    )));
    parts.push(drum(
        1.47,
        0.07,
        24,
        about(0.0, 0.0, bed - 0.02),
        Coat::White,
    ));
    parts.push(drum(1.30, 0.05, 24, about(0.0, 0.0, bed), Coat::Earth));
    parts.push(firm(green.tree(about(0.0, 0.0, bed), 4.15, 26)));
    for (i, turn) in turns(11) {
        let foot = about(
            turn + 0.2 * jitter(i, 7),
            1.02 + 0.10 * jitter(i, 8),
            bed + 0.02,
        );
        match i % 3 {
            0 => green.grass(foot, 0.40),
            1 => green.flower(
                foot,
                0.44,
                [Coat::Orange, Coat::Blossom, Coat::Amber][(i / 3) % 3],
            ),
            _ => green.rosette(foot, 0.30, [Coat::Leaf, Coat::Fresh]),
        }
    }
    // Long beds against the wall, in the back half.
    for i in 1..6 {
        let turn = corner(i + 1) + TAU / 20.0;
        let way = facing(turn);
        let at = about(turn, 3.92, 0.0);
        parts.push(firm(tipped(
            slab(
                [2.32, 0.46, 0.74],
                plus(at, [0.0, FLOOR + 0.20, 0.0]),
                Coat::Clay,
            ),
            way,
        )));
        parts.push(tipped(
            slab(
                [2.20, 0.03, 0.62],
                plus(at, [0.0, FLOOR + 0.435 + 0.002 * (i % 2) as f32, 0.0]),
                Coat::Bark,
            ),
            way,
        ));
        for k in 0..3 {
            let off = 0.72 * (k as f32 - 1.0);
            let foot = plus(at, [-off * turn.sin(), FLOOR + 0.45, off * turn.cos()]);
            match (i + 2 * k) % 4 {
                0 => green.bush(foot, 0.42),
                1 => green.staked(foot, 1.05, Coat::Red),
                2 => {
                    green.flower(foot, 0.62, Coat::Amber);
                    green.flower(plus(foot, [0.16, 0.0, 0.08]), 0.48, Coat::Orange);
                }
                _ => green.grass(foot, 0.75),
            }
        }
    }
    parts.extend(green.grown());
    // A bench that looks at the tree, a cat on the bed's rim.
    let turn = -0.27 * PI;
    let way = facing(turn + PI);
    let at = about(turn, 2.95, FLOOR);
    let on = |v: [f32; 3]| plus(at, turned(way, v));
    for e in [-1.0, 1.0] {
        parts.push(firm(tipped(
            slab([0.10, 0.42, 0.40], on([e * 0.56, 0.20, 0.0]), Coat::Clay),
            way,
        )));
    }
    parts.push(firm(tipped(
        slab([1.44, 0.07, 0.46], on([0.0, 0.435, 0.0]), Coat::Amber),
        way,
    )));
    parts.push(tipped(
        crate::items::util::seat(on([0.0, 0.47, -0.02]), 2),
        way,
    ));
    parts.push(tipped(
        slab([1.44, 0.24, 0.06], on([0.0, 0.80, 0.23]), Coat::Amber),
        way,
    ));
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            slab([0.06, 0.52, 0.05], on([e * 0.50, 0.68, 0.262]), Coat::Clay),
            way,
        ));
    }
    let seat = about(-0.62 * PI, 1.36, bed + 0.01);
    parts.extend(cat(seat, facing(-0.62 * PI), Coat::Amber));
    // The swing on its bough.
    let [x, y, z] = about(PI, 1.72, FLOOR + 0.52);
    for e in [-1.0, 1.0] {
        parts.push(rod(
            [x, y, z + e * 0.21],
            [x + 0.62, 3.75, z + e * 0.10],
            0.011,
            Coat::Faded,
        ));
    }
    parts.push(slab([0.24, 0.045, 0.52], [x, y, z], Coat::Orange));
    parts
}

/// What the garden is lit by when the sun is down: two strings of lanterns
/// before and behind the tree, a ring round its bed, and a line along the
/// wall behind the plants. The large lantern of each string is a lamp: it
/// hangs level with the crown, for it is the tree one is to see from outside.
fn evening() -> Vec<Generator> {
    let knots = geodesic(MIDDLE, R).knots;
    // A string hangs from the bars' own knots.
    let near = |at: [f32; 3]| {
        let far = |k: &[f32; 3]| (0..3).map(|i| (k[i] - at[i]).powi(2)).sum::<f32>();
        knots
            .iter()
            .copied()
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .unwrap_or(at)
    };
    let mut parts = Vec::new();
    for (z, high) in [(-1.15, 3.9), (2.95, 3.9)] {
        let [a, b] = [-3.3, 3.3].map(|x| near([x, high, z]));
        let on = |t: f32| {
            let mut at = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
            at[1] -= 3.0 * t * (1.0 - t);
            at[2] += 4.0 * t * (1.0 - t) * (z - (a[2] + b[2]) / 2.0);
            at
        };
        let wire: Vec<[f32; 4]> = (0..=12)
            .map(|k| {
                let [x, y, z] = on(k as f32 / 12.0);
                [x, y, z, 0.012]
            })
            .collect();
        parts.push(limb(&wire, [5, 2], Coat::Clay));
        // The small ones, five to a part.
        let beads: Vec<[f32; 4]> = [0.14, 0.30, 0.50, 0.70, 0.86]
            .into_iter()
            .flat_map(|t| [(-0.013, 0.014), (0.0, 0.085), (0.013, 0.014)].map(|(d, r)| (t + d, r)))
            .map(|(t, r)| {
                let [x, y, z] = on(t);
                [x, y - 0.4 * r, z, r]
            })
            .collect();
        parts.push(limb(&beads, [10, 3], Coat::NightLamp));
        // The large one, before the tree and behind it: so its crown is lit
        // from whichever side one comes.
        let at = plus(on(if z < 0.0 { 0.42 } else { 0.58 }), [0.0, -0.17, 0.0]);
        parts.push(lit(
            boss([0.15, 0.17, 0.15], [10, 16], at, Coat::Lamp),
            Lamp::Bulb {
                over: at[1] - FLOOR,
            },
        ));
        parts.push(drum(
            0.07,
            0.05,
            12,
            plus(at, [0.0, 0.165, 0.0]),
            Coat::Orange,
        ));
    }
    parts.push(hoop(
        [1.435, 0.028],
        [6, 40],
        about(0.0, 0.0, FLOOR + 0.30),
        Coat::NightLamp,
    ));
    let line: Vec<[f32; 4]> = (0..15)
        .map(|k| {
            let turn = -FRAC_PI_2 + TAU * (0.085 + 0.83 * k as f32 / 14.0);
            let [x, y, z] = about(turn, 4.285, WALL - 0.12);
            [x, y, z, 0.026]
        })
        .collect();
    parts.push(limb(&line, [6, 3], Coat::NightLamp));
    parts
}

/// The way in: a slope and a round passage.
fn way_in() -> Vec<Generator> {
    let back = MIDDLE[2] - R + 0.22;
    let mid = (MOUTH + back) / 2.0;
    let mut parts = vec![
        ramp(0.0, [-9.15, MOUTH + 0.04], FLOOR, 1.76, Coat::Printed),
        firm(slab(
            [2.05, FLOOR + 0.02, back - MOUTH + 0.10],
            [0.0, FLOOR / 2.0 - 0.012, mid],
            Coat::Printed,
        )),
        // Where the glass closes round it.
        limb(
            &(0..=10)
                .map(|k| {
                    let a = PI * k as f32 / 10.0;
                    let r = HALF + 0.09;
                    [
                        -r * a.cos(),
                        1.50 + r * a.sin(),
                        -3.12 - 0.40 * (1.0 - a.sin()),
                        0.10,
                    ]
                })
                .collect::<Vec<_>>(),
            [8, 2],
            Coat::White,
        ),
    ];
    parts.extend(passage(0.0, [MOUTH, back], [FLOOR, 1.50], HALF));
    for z in [-6.0, -4.75] {
        parts.extend(porthole(
            [-HALF - 0.045, 1.52, z],
            facing(PI),
            0.19,
            Coat::Orange,
        ));
        parts.extend(porthole(
            [HALF + 0.045, 1.52, z],
            facing(0.0),
            0.19,
            Coat::Orange,
        ));
    }
    parts.push(rod(
        [0.0, 2.38, MOUTH],
        [0.0, 2.75, MOUTH + 0.02],
        0.03,
        Coat::Silver,
    ));
    parts.extend(Picture::Planet.plate([0.0, 2.80, MOUTH - 0.02], id_quat(), 0.86, Coat::Navy));
    parts
}

/// The puffed module on golden legs, to the left of who comes.
fn bedroom() -> Vec<Generator> {
    let [y, z] = [2.02, 0.9];
    let mut parts = puffed(
        [5.15, y, z],
        [1.0, 0.0, 0.0],
        [3.85, 1.45],
        3,
        [Coat::Cloth, Coat::Orange],
    );
    parts.push(bellows([4.30, y - 0.12, z], [5.45, y, z], 1.02, 5));
    parts.push(tipped(
        drum(1.16, 0.12, 24, [4.52, y - 0.12, z], Coat::White),
        lying_x(),
    ));
    for (x, picture) in [(6.42, Picture::Cat), (7.62, Picture::Pot)] {
        let at = [x, y + 0.24, z - 1.415];
        parts.extend(porthole(at, id_quat(), 0.31, Coat::Orange));
        parts.push(picture.at(plus(at, [0.0, -0.03, -0.045]), id_quat(), 0.44));
        parts.extend(porthole(
            [x + 0.1, y + 0.24, z + 1.415],
            quat_y(PI),
            0.31,
            Coat::Orange,
        ));
    }
    parts.extend(Picture::Moon.plate([8.985, y, z], facing(0.0), 0.90, Coat::Navy));
    for x in [6.10, 8.05] {
        for e in [-1.0, 1.0] {
            parts.extend(leg(
                [x, y - 0.80, z + e * 1.12],
                [x + 0.28 * (x - 7.0), 0.0, z + e * 1.62],
                [x, y - 1.30, z + e * 0.45],
                0.075,
            ));
        }
    }
    parts
}

/// The two rooms over one another, with the dish that turns on their roof.
fn tower() -> Vec<Generator> {
    let [x, z] = [-6.75, 1.0];
    let can = Can {
        r: 1.92,
        h: 5.75,
        foot: 0.14,
        shoulder: 0.62,
    };
    let base = 0.52;
    let mut body = can.at([x, base - 0.02, z], Coat::Shell);
    body.audio = fx::reactor_hum();
    let mut parts = vec![
        body,
        firm(drum(
            2.12,
            base + 0.03,
            28,
            [x, base / 2.0 - 0.015, z],
            Coat::Printed,
        )),
        drum(2.16, 0.07, 24, [x, base - 0.05, z], Coat::Clay),
        bellows([-4.30, 1.86, 0.95], [-5.10, 1.86, 1.0], 1.02, 4),
        tipped(
            drum(1.16, 0.12, 24, [-4.50, 1.86, 0.95], Coat::White),
            lying_x(),
        ),
        drum(1.965, 0.09, 24, [x, base + 5.05, z], Coat::Orange),
    ];
    parts.extend(stripes([x, 2.98, z], 1.92, 0.78));
    let at = |turn: f32, y: f32| plus([x, 0.0, z], round(turn, 1.905, y));
    for turn in [-0.74 * PI, -0.42 * PI, 0.36 * PI, 0.78 * PI] {
        for y in [2.10, 4.70] {
            parts.extend(porthole(at(turn, y), facing(turn), 0.32, Coat::Orange));
        }
    }
    parts.push(Picture::Pot.at(
        plus([x, 0.0, z], round(-0.42 * PI, 1.945, 2.06)),
        facing(-0.42 * PI),
        0.48,
    ));
    parts.push(Picture::Pot.at(
        plus([x, 0.0, z], round(-0.74 * PI, 1.945, 4.66)),
        facing(-0.74 * PI),
        0.44,
    ));
    parts.extend(Picture::Leaf.plate(at(-0.58 * PI, 4.70), facing(-0.58 * PI), 0.86, Coat::White));
    // The roof: a rail of rungs up the side, a mast, a small dish.
    let top = base + 5.72;
    parts.push(drum(0.62, 0.16, 20, [x, top + 0.05, z], Coat::White));
    // The mast brings the whole to 10.8 m: how tall a landmark stands weighs
    // in the seeded choice of a settlement's plan.
    let mast = |y: f32| [x + 0.42, top + y, z + 0.55];
    parts.push(rod(mast(0.0), mast(2.50), 0.046, Coat::Silver));
    parts.push(rod(mast(2.45), mast(4.42), 0.028, Coat::Silver));
    parts.push(drum(0.075, 0.26, 12, mast(2.48), Coat::Orange));
    parts.push(drum(0.074, 0.08, 12, mast(2.70), Coat::Red));
    for (y, long) in [(3.30, 0.46), (3.62, 0.34), (3.94, 0.22)] {
        parts.push(rod(
            plus(mast(y), [-long, 0.0, 0.0]),
            plus(mast(y), [long, 0.0, 0.0]),
            0.016,
            Coat::Silver,
        ));
    }
    parts.push(boss([0.10; 3], [8, 12], mast(4.46), Coat::Signal));
    let hub = drum(0.16, 0.44, 16, [x - 0.15, top + 0.30, z], Coat::Orange);
    let lean = quat_x(-0.95);
    let mount = [x - 0.15, top + 0.62, z - 0.12];
    let on = |v: [f32; 3]| plus(mount, turned(lean, v));
    let dish = vec![
        boss(
            [0.13; 3],
            [8, 12],
            [x - 0.15, top + 0.57, z - 0.08],
            Coat::Silver,
        ),
        tipped(
            cut_round(
                &[
                    (0.0, 0.0),
                    (0.42, 0.06),
                    (0.82, 0.25),
                    (0.80, 0.27),
                    (0.41, 0.09),
                    (0.0, 0.03),
                ],
                20,
                mount,
                Coat::White,
            ),
            lean,
        ),
        tipped(
            hoop([0.81, 0.035], [6, 28], on([0.0, 0.26, 0.0]), Coat::Orange),
            lean,
        ),
        rod(
            on([0.0, 0.0, 0.0]),
            on([0.0, 0.62, 0.0]),
            0.018,
            Coat::Silver,
        ),
        boss([0.07; 3], [6, 10], on([0.0, 0.63, 0.0]), Coat::Red),
    ];
    parts.push(turning(hub, [0.0, 1.0, 0.0], steady(10.0), dish));
    parts
}

/// The water behind, a ball in foil on its own legs.
fn water() -> Vec<Generator> {
    let [x, y, z] = [1.9, 2.30, 7.15];
    let r = 1.25;
    let mut parts = vec![
        firm(boss([r; 3], [14, 26], [x, y, z], Coat::Foil)),
        hoop([r + 0.01, 0.06], [6, 32], [x, y, z], Coat::White),
        drum(0.30, 0.16, 16, [x, y + r + 0.02, z], Coat::White),
        limb(
            &[
                [x - 0.2, y - 0.9, z - 0.5, 0.09],
                [x - 0.5, 1.05, z - 1.0, 0.09],
                [x - 0.7, 0.85, z - 1.5, 0.09],
                [x - 0.7, 0.85, 5.35, 0.09],
            ],
            [8, 3],
            Coat::Sky,
        ),
    ];
    for (_, turn) in turns(4) {
        let turn = turn + PI / 4.0;
        let at = |out: f32, y: f32| plus([x, 0.0, z], round(turn, out, y));
        parts.extend(leg(
            at(1.12, y - 0.30),
            at(1.22, 0.0),
            at(0.70, y - 1.0),
            0.075,
        ));
    }
    parts.extend(Picture::Drop.plate([x, y, z + r - 0.02], quat_y(PI), 0.92, Coat::Sky));
    // A smaller one beside it, for what is left of the breath of the tree.
    let low = [-1.45, 0.0, 6.85];
    let tank = Can {
        r: 0.72,
        h: 2.35,
        foot: 0.40,
        shoulder: 0.52,
    };
    parts.push(tank.at(plus(low, [0.0, 0.30, 0.0]), Coat::White));
    parts.push(firm(drum(
        0.86,
        0.42,
        20,
        plus(low, [0.0, 0.20, 0.0]),
        Coat::Printed,
    )));
    parts.extend(stripes(plus(low, [0.0, 1.05, 0.0]), 0.72, 0.52));
    parts.push(limb(
        &[
            [low[0], 2.55, low[2], 0.06],
            [low[0], 2.95, low[2] - 0.15, 0.06],
            [low[0], 2.90, low[2] - 0.75, 0.06],
            [low[0], 1.75, 5.62, 0.06],
            [low[0], 1.20, 5.36, 0.06],
        ],
        [8, 3],
        Coat::Orange,
    ));
    parts
}

/// What stands before the house: stones to walk on, lamps, a bush each side.
fn front() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.extend(globe_lamp([e * 1.62, 0.0, -7.75], 1.55, false));
        parts.push(firm(tipped(
            block([1.9, 0.62, 1.0], [e * 2.55, 0.20, -4.55], Coat::Clay),
            quat_y(e * 0.30),
        )));
    }
    let mut green = Garden::new(131);
    for e in [-1.0, 1.0] {
        green.bush([e * 2.10, 0.50, -4.45], 0.55);
        green.flower([e * 2.75, 0.49, -4.82], 0.48, Coat::Orange);
        green.flower([e * 3.0, 0.49, -4.62], 0.38, Coat::Amber);
        green.grass([e * 3.15, 0.45, -4.35], 0.55);
    }
    parts.extend(green.grown());
    parts
}

fn build_tree() -> Generator {
    let floor = firm(drum(
        R + 0.20,
        FLOOR,
        30,
        about(0.0, 0.0, FLOOR / 2.0),
        Coat::Hexes,
    ));
    let shifted = |mut part: Generator, by: [f32; 3]| {
        part.transform.translation = Fp3(plus(part.transform.translation.0, by));
        part
    };
    let mut parts = wall();
    parts.extend(glass());
    parts.extend(garden());
    parts.extend(evening());
    parts.extend(way_in());
    parts.extend(bedroom());
    parts.extend(tower());
    parts.extend(water());
    parts.extend(front());
    let mut parts = bind_walls(parts);
    // What holds it on a slope stays apart from what is bound: that is
    // where one looks for how deep a building stands.
    let passage = (MOUTH + MIDDLE[2] - R) / 2.0;
    parts.extend([
        shifted(footing_disc(R + 0.05, 9.0), about(0.0, 0.0, 0.0)),
        shifted(footing_disc(1.98, 9.0), [-6.75, 0.0, 1.0]),
        footing(1.9, 3.2, [0.0, passage - 0.1], 9.0),
    ]);
    nest(floor, parts)
}
