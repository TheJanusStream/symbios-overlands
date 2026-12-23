//! Water tower - what the railroad left on the high ground. A tank of
//! painted staves under iron hoops on battered timbers, a shingled hat with
//! a running horse for a weathervane, a ladder, a gauge, and the great spout
//! that a counterweight holds up. A vulture has taken the roof.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};

use crate::catalogue::items::util::{
    attach, bind, carried, cut_round, drum, firm, footing, id_quat, limb, nest, plus, quat_x,
    quat_y, slab, tipped, turning, turns, vane,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CREAM, Coat, TURQUOISE};
use super::desert::{agave, sandstone, tuft, vulture};
use super::fx;
use super::joinery::{lantern, rod, rods};
use super::signs::{cutout, star};

pub struct WaterTower;

impl CatalogueEntry for WaterTower {
    fn slug(&self) -> &'static str {
        "water_tower"
    }
    fn name(&self) -> &'static str {
        "Water Tower"
    }
    fn description(&self) -> &'static str {
        "Railroad tank of painted staves under a shingled hat, with a horse for a vane and a great spout."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground, as its kind is built on (#1783).
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The deck's height, and how far the legs stand out below and above.
const DECK: f32 = 6.30;
const FOOT: f32 = 2.02;
const TOP: f32 = 1.55;
/// The tank: half its width, its height, and its floor.
const ROUND: f32 = 2.22;
const TANK: f32 = 3.0;
const FLOOR: f32 = DECK + 0.34;

fn half(y: f32) -> f32 {
    FOOT + (TOP - FOOT) * y / DECK
}

/// A leg's middle at `y`, legs counted round from the front's right.
fn corner(i: usize, y: f32) -> [f32; 3] {
    let turn = FRAC_PI_4 + FRAC_PI_2 * i as f32;
    let out = half(y) * SQRT_2;
    [out * turn.cos(), y, out * turn.sin()]
}

/// The frame: four battered legs on stone pads, girts, crossed braces with
/// iron plates where they meet, and the boxed pipe in the middle.
fn frame() -> Vec<Generator> {
    let mut parts = Vec::new();
    let levels = [0.75, 3.35, 5.75];
    for i in 0..4 {
        let j = (i + 1) % 4;
        for (k, &y) in levels.iter().enumerate() {
            parts.push(rod(corner(i, y), corner(j, y), [0.085; 2], Coat::Raw));
            if k + 1 < levels.len() {
                let up = levels[k + 1];
                parts.push(rod(corner(i, y), corner(j, up), [0.060; 2], Coat::Silver));
                parts.push(rod(corner(j, y), corner(i, up), [0.056; 2], Coat::Silver));
                // The plate over the crossing.
                let [a, b] = [corner(i, y), corner(j, up)];
                let [c, d] = [corner(j, y), corner(i, up)];
                let middle = [0, 1, 2].map(|k| (a[k] + b[k] + c[k] + d[k]) / 4.0);
                let out = [middle[0] * 0.10, 0.0, middle[2] * 0.10];
                let len = out[0].hypot(out[2]) / 0.10;
                let out = out.map(|v| v / len);
                parts.push(rod(middle, plus(middle, out), [0.17; 2], Coat::Iron));
            }
        }
        let [x, _, z] = corner(i, 0.0);
        parts.push(slab([0.72, 0.36, 0.72], [x, 0.16, z], Coat::PaleRock));
        // A knee under the deck on either side of each leg.
        for (a, b) in [(i, j), (j, i)] {
            let [p, q] = [corner(a, 5.15), corner(b, DECK)];
            let r = corner(a, DECK);
            let foot = p;
            let tip = [0, 1, 2].map(|k| r[k] + (q[k] - r[k]) * 0.27);
            parts.push(rod(foot, tip, [0.060; 2], Coat::Oxblood));
        }
    }
    parts.push(firm(slab(
        [0.62, 6.2, 0.62],
        [0.0, 3.1, 0.0],
        Coat::OldUpright(0.16),
    )));
    for y in [0.4, 2.0, 3.6, 5.2] {
        parts.push(slab([0.68, 0.12, 0.68], [0.0, y, 0.0], Coat::Iron));
    }
    parts
}

/// The deck: two great sills, joists over them, a round of boards.
fn deck() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [4.5, 0.26, 0.28],
            [0.0, DECK - 0.11, e * TOP],
            Coat::Raw,
        ));
    }
    for i in 0..9 {
        let x = -2.08 + 0.52 * i as f32;
        let long = 2.0 * (2.46f32.powi(2) - x * x).sqrt() + 0.10;
        parts.push(slab(
            [0.15, 0.22, long],
            [x, DECK + 0.13, 0.0],
            Coat::Walnut,
        ));
    }
    parts.push(drum(2.44, 0.09, 28, [0.0, FLOOR - 0.045, 0.0], Coat::Raw));
    parts
}

/// The tank: staves in the first paint, a pale belt with gilt stars, hoops
/// that lie closer together the deeper the water.
fn tank() -> Vec<Generator> {
    let on = |y: f32| [0.0, FLOOR + y, 0.0];
    let mut parts = vec![
        firm(drum(
            ROUND,
            TANK,
            36,
            on(TANK / 2.0),
            Coat::Staves(TURQUOISE),
        )),
        drum(ROUND + 0.025, 0.86, 36, on(1.86), Coat::Staves(CREAM)),
    ];
    for y in [0.10, 0.34, 0.60, 0.90, 1.24, 2.44, 2.88] {
        parts.push(drum(ROUND + 0.035, 0.060, 36, on(y), Coat::Iron));
    }
    for y in [1.42, 2.30] {
        parts.push(drum(ROUND + 0.045, 0.075, 36, on(y), Coat::Oxblood));
    }
    for (i, turn) in turns(12) {
        // The lug that draws each hoop tight.
        let out = [
            (ROUND + 0.05) * turn.cos(),
            0.0,
            (ROUND + 0.05) * turn.sin(),
        ];
        if i % 4 == 1 {
            for y in [0.34, 0.90, 2.44] {
                parts.push(slab([0.10, 0.13, 0.10], plus(on(y), out), Coat::Iron));
            }
        }
        let mark = vec![cutout(&star(0.27), [0.0, 1.86, -ROUND - 0.045], Coat::Gilt)];
        parts.extend(carried(
            mark,
            [0.0, FLOOR, 0.0],
            quat_y(turn + PI / 12.0),
            1.0,
        ));
    }
    parts
}

/// The hat: a cone of shingles that flares at its eaves, scallops under
/// them, a hatch, and the vane on its tip. One part, so that it falls as
/// one.
fn hat() -> Generator {
    let foot = FLOOR + TANK;
    let on = |x: f32, y: f32, z: f32| [x, foot + y, z];
    let plate = firm(drum(
        ROUND + 0.10,
        0.12,
        32,
        on(0.0, 0.05, 0.0),
        Coat::Cream,
    ));
    let skin = firm(cut_round(
        &[
            (0.0, 0.0),
            (2.72, -0.10),
            (2.74, -0.04),
            (2.22, 0.24),
            (0.10, 1.62),
            (0.0, 1.62),
        ],
        32,
        on(0.0, 0.10, 0.0),
        Coat::Scales([0.300, 0.050, 0.032]),
    ));
    let mut small = Vec::new();
    let tooth = [
        [-0.175, 0.0],
        [0.175, 0.0],
        [0.175, -0.10],
        [0.12, -0.20],
        [0.0, -0.25],
        [-0.12, -0.20],
        [-0.175, -0.10],
    ];
    let one = cutout(&tooth, [0.0, 0.05, -2.66], Coat::Cream);
    for (_, turn) in turns(46) {
        small.extend(carried(
            vec![one.clone()],
            on(0.0, 0.0, 0.0),
            quat_y(turn),
            1.0,
        ));
    }
    small.push(rod(
        on(0.0, 1.62, 0.0),
        on(0.0, 2.10, 0.0),
        [0.10, 0.03],
        Coat::Gilt,
    ));
    small.push(rod(
        on(0.0, 2.0, 0.0),
        on(0.0, 2.72, 0.0),
        [0.022; 2],
        Coat::Iron,
    ));
    small.push(drum(0.11, 0.05, 14, on(0.0, 2.06, 0.0), Coat::Gilt));
    // The hatch, held open a hand's breadth.
    small.push(tipped(
        slab([0.70, 0.06, 0.72], on(0.0, 1.13, 1.22), Coat::Raw),
        quat_x(0.40),
    ));
    small.push(tipped(
        slab([0.62, 0.20, 0.62], on(0.0, 0.98, 1.22), Coat::Dark),
        quat_x(0.55),
    ));
    let mut parts = vec![skin];
    parts.extend(bind(small));
    parts.push(vane_horse(on(0.0, 2.72, 0.0)));
    parts.extend(vulture(on(-1.10, 0.95, -0.48), 0.6));
    nest(plate, parts)
}

/// A running horse cut from sheet iron and gilt: it runs into the wind.
fn vane_horse(at: [f32; 3]) -> Generator {
    const HORSE: [[f32; 2]; 30] = [
        [0.62, 0.38],
        [0.50, 0.52],
        [0.42, 0.56],
        [0.40, 0.50],
        [0.26, 0.36],
        [0.02, 0.30],
        [-0.26, 0.34],
        [-0.40, 0.30],
        [-0.56, 0.40],
        [-0.72, 0.36],
        [-0.56, 0.31],
        [-0.42, 0.18],
        [-0.48, 0.02],
        [-0.66, -0.08],
        [-0.78, -0.02],
        [-0.76, -0.10],
        [-0.64, -0.16],
        [-0.40, -0.06],
        [-0.24, 0.08],
        [0.02, 0.06],
        [0.20, 0.08],
        [0.30, -0.06],
        [0.50, -0.02],
        [0.64, -0.12],
        [0.66, -0.06],
        [0.50, 0.08],
        [0.36, 0.08],
        [0.38, 0.22],
        [0.46, 0.34],
        [0.58, 0.30],
    ];
    let hub = drum(0.045, 0.16, 10, at, Coat::Iron);
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let sheet = HORSE.map(|[x, y]| [e * x, y + 0.30]);
        // Its nose to -Z: drawn to the front, then turned to either side.
        parts.extend(carried(
            vec![cutout(&sheet, [0.0, 0.0, -0.006], Coat::Gilt)],
            at,
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts.push(rod(
        plus(at, [0.0, 0.10, -0.60]),
        plus(at, [0.0, 0.10, 0.66]),
        [0.016; 2],
        Coat::Iron,
    ));
    turning(hub, [0.0, 1.0, 0.0], vane([0.0, 0.0, 1.0]), bind(parts))
}

/// The spout: an iron elbow under the tank, the long pipe held up before it,
/// and the weight that balances it.
fn spout() -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [0.0, DECK + 0.55, -ROUND + 0.05, 0.16],
                [0.0, DECK + 0.55, -ROUND - 0.20, 0.17],
                [0.0, DECK + 0.38, -ROUND - 0.42, 0.18],
                [0.0, DECK + 0.10, -ROUND - 0.46, 0.19],
            ],
            [14, 4],
            Coat::Iron,
        ),
        limb(
            &[
                [0.0, DECK + 0.02, -ROUND - 0.46, 0.21],
                [0.0, DECK - 0.55, -ROUND - 0.72, 0.17],
                [0.0, DECK - 1.75, -ROUND - 1.30, 0.155],
                [0.0, DECK - 2.05, -ROUND - 1.44, 0.21],
            ],
            [16, 4],
            Coat::Zinc,
        ),
    ];
    let mut small = Vec::new();
    // Two arms over it, wheels at their tips, chains and the weights.
    for e in [-1.0, 1.0] {
        let x = e * 0.62;
        let arm = [x, FLOOR + 1.36, -ROUND + 0.18];
        let tip = [x, FLOOR + 1.60, -ROUND - 1.12];
        small.push(rod(arm, tip, [0.055, 0.045], Coat::Raw));
        small.push(rod(
            [x, FLOOR + 0.40, -ROUND + 0.22],
            [x, FLOOR + 1.52, -ROUND - 0.70],
            [0.04; 2],
            Coat::Raw,
        ));
        small.push(rod(
            plus(tip, [-0.05, -0.05, 0.0]),
            plus(tip, [0.05, -0.05, 0.0]),
            [0.10; 2],
            Coat::Iron,
        ));
        small.push(rod(
            plus(tip, [0.0, -0.05, -0.10]),
            [e * 0.18, DECK - 1.70, -ROUND - 1.30],
            [0.012; 2],
            Coat::Iron,
        ));
        small.push(rod(
            plus(tip, [0.0, -0.05, 0.10]),
            [x, DECK - 0.35, -ROUND - 0.98],
            [0.012; 2],
            Coat::Iron,
        ));
        small.push(rod(
            [x, DECK - 0.30, -ROUND - 0.98],
            [x, DECK - 0.86, -ROUND - 0.98],
            [0.13, 0.15],
            Coat::Iron,
        ));
    }
    small.push(slab(
        [1.30, 0.08, 0.08],
        [0.0, FLOOR + 1.56, -ROUND - 0.94],
        Coat::Raw,
    ));
    // The cord that pulls it down, a ring at its end.
    small.extend(rods(
        &[
            [0.0, DECK - 1.95, -ROUND - 1.52, 0.014],
            [0.05, 2.9, -ROUND - 1.62, 0.014],
            [0.0, 1.75, -ROUND - 1.60, 0.014],
        ],
        Coat::Rope,
    ));
    small.push(drum(0.09, 0.03, 12, [0.0, 1.72, -ROUND - 1.60], Coat::Iron));
    parts.extend(small);
    parts
}

/// The ladder up the side to the roof, and the gauge: a pale board with a
/// red ball that sinks with the water.
fn climb() -> Vec<Generator> {
    let mut parts = Vec::new();
    let x = ROUND + 0.30;
    for e in [-1.0, 1.0] {
        parts.push(rod(
            [x + 0.24, 0.0, e * 0.22],
            [x, FLOOR + TANK + 0.16, e * 0.22],
            [0.034; 2],
            Coat::Raw,
        ));
    }
    for i in 0..23 {
        let y = 0.40 + 0.40 * i as f32;
        let out = x + 0.24 * (1.0 - y / (FLOOR + TANK));
        parts.push(rod([out, y, -0.22], [out, y, 0.22], [0.020; 2], Coat::Raw));
    }
    let turn = quat_y(0.62);
    let mut gauge = vec![
        slab([0.24, 2.5, 0.05], [0.0, 1.45, -ROUND - 0.10], Coat::Cream),
        rod(
            [0.0, 1.95, -ROUND - 0.13],
            [0.0, 1.95, -ROUND - 0.21],
            [0.10; 2],
            Coat::Red,
        ),
        rod(
            [0.0, 1.95, -ROUND - 0.15],
            [0.0, 2.95, -ROUND - 0.15],
            [0.010; 2],
            Coat::Iron,
        ),
    ];
    for i in 0..9 {
        let wide = if i % 2 == 0 { 0.20 } else { 0.12 };
        gauge.push(slab(
            [wide, 0.022, 0.02],
            [0.0, 0.40 + 0.27 * i as f32, -ROUND - 0.125],
            Coat::Dark,
        ));
    }
    parts.extend(carried(gauge, [0.0, FLOOR, 0.0], turn, 1.0));
    parts
}

fn build_tree() -> Generator {
    let leg = |i: usize| {
        let [a, b] = [corner(i, 0.0), corner(i, DECK + 0.02)];
        firm(limb(
            &[[a[0], a[1], a[2], 0.20], [b[0], b[1], b[2], 0.155]],
            [10, 2],
            Coat::Silver,
        ))
    };
    // The curb round the foot of the pipe, which the whole stands on.
    let mut root = firm(drum(1.02, 0.34, 20, [0.0, 0.15, 0.0], Coat::FieldStone));
    let mut parts = frame();
    parts.extend(deck());
    parts.extend(tank());
    parts.extend(spout());
    parts.extend(climb());
    parts.push(drum(0.92, 0.03, 20, [0.0, 0.325, 0.0], Coat::Dust));
    // What the drip grows.
    parts.push({
        let mut plant = agave(0.62);
        plant.transform.translation =
            crate::pds::Fp3(plus(plant.transform.translation.0, [1.05, 0.0, -2.75]));
        plant
    });
    parts.extend(sandstone(
        [0.95, 0.46, 0.7],
        [-1.25, -0.03, -2.65],
        0.4,
        false,
    ));
    for (x, z, salt) in [
        (0.3, -2.6, 2),
        (-0.6, -3.0, 5),
        (2.6, 0.7, 6),
        (-2.5, 2.4, 8),
    ] {
        parts.extend(carried(tuft(0.42, salt), [x, 0.0, z], id_quat(), 1.0));
    }
    let mut whole = bind(parts);
    whole.extend((0..4).map(leg));
    whole.push(hat());

    whole.extend(lantern([-0.62, DECK - 0.24, -TOP - 0.02], 0.22, Some(5.4)));
    attach(
        &mut root,
        footing(2.0 * FOOT + 0.3, 2.0 * FOOT + 0.3, [0.0, 0.0], 6.0),
    );
    root.audio = fx::windmill_creak();
    nest(root, whole)
}
