//! Desalination plant - a Space-Outpost secondary that leads a settlement on
//! its shore (#1796). The colony drinks the sea: three painted pipes bend
//! their necks over the edge of the deck down into the water, a long puffed
//! hall makes it sweet, and three balls on golden legs keep it, blue and
//! white. A saucer of glass on a slender stem looks out over the coast from
//! 20 m, and at the end of the deck somebody fishes.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    bind, block, boss, cut_round, drum, firm, footing, hoop, id_quat, limb, nest, plus, quat_mul,
    quat_x, quat_y, round, slab, thrown, tipped, turned, turns, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{
    bellows, facing, girdle, globe_lamp, leg, porthole, puffed, ramp, rod, round_door,
};

/// The spacing circle the settlement keeps round the plant: the deck's
/// half diagonal.
const CLEARANCE: f32 = 14.5;
/// The deck: its width along the shore, its depth inland and the height of
/// its top.
const DECK_W: f32 = 24.0;
const DECK_D: f32 = 16.0;
const DECK: f32 = 0.4;
/// How much higher all of it stands than it is drawn, on a plinth of printed
/// soil: a placement sinks into the ground, and so broad a deck lies in the
/// sand of any slope else.
const UP: f32 = 0.35;
/// The deck's water-side (-Z) edge.
const FRONT: f32 = -DECK_D * 0.5;
/// The hall's axle, its radius and its two ends.
const HALL: [f32; 2] = [2.52, -2.5];
const HALL_R: f32 = 2.35;
const HALL_X: [f32; 2] = [-5.3, 6.1];
/// Where the tower stands.
const TOWER: [f32; 2] = [-8.9, -2.7];

pub struct DesalinationPlant;

impl CatalogueEntry for DesalinationPlant {
    fn slug(&self) -> &'static str {
        "desalination_plant"
    }
    fn name(&self) -> &'static str {
        "Desalination Plant"
    }
    fn description(&self) -> &'static str {
        "Three great balls of fresh water on golden legs, pipes that drink from the sea, a saucer on a tall white stem."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_BAND
    }
    /// It draws the sea, so it stands where the land meets it.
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

/// The deck: printed soil, paved, a stripe along the water.
fn deck() -> Vec<Generator> {
    vec![
        firm(slab(
            [DECK_W, 0.30, DECK_D],
            [0.0, DECK - 0.15, 0.0],
            Coat::Printed,
        )),
        slab(
            [DECK_W - 0.7, 0.03, DECK_D - 0.7],
            [0.0, DECK + 0.004, 0.0],
            Coat::Hexes,
        ),
        slab(
            [DECK_W - 1.0, 0.03, 0.16],
            [0.0, DECK + 0.022, FRONT + 0.98],
            Coat::Amber,
        ),
        slab(
            [DECK_W - 1.0, 0.03, 0.34],
            [0.0, DECK + 0.024, FRONT + 0.67],
            Coat::Orange,
        ),
        slab(
            [DECK_W - 1.0, 0.03, 0.16],
            [0.0, DECK + 0.022, FRONT + 0.36],
            Coat::Red,
        ),
    ]
}

/// The rail where no pipe goes over the edge.
fn rail() -> Vec<Generator> {
    let mut parts = Vec::new();
    for [from, to] in [[-11.6, -5.0], [5.9, 11.6]] {
        let n = ((to - from) / 1.1_f32).round() as usize;
        for i in 0..=n {
            let x = from + (to - from) * i as f32 / n as f32;
            parts.push(drum(
                0.045,
                1.06,
                10,
                [x, DECK + 0.50, FRONT + 0.20],
                Coat::White,
            ));
        }
        parts.push(rod(
            [from, DECK + 1.03, FRONT + 0.20],
            [to, DECK + 1.03, FRONT + 0.20],
            0.055,
            Coat::Orange,
        ));
        parts.push(rod(
            [from, DECK + 0.55, FRONT + 0.20],
            [to, DECK + 0.55, FRONT + 0.20],
            0.028,
            Coat::White,
        ));
    }
    parts
}

/// The hall, puffed up between its straps, with its door toward the water.
fn hall() -> Vec<Generator> {
    let [y, z] = HALL;
    let [from, to] = HALL_X;
    let mut parts = puffed(
        [from, y, z],
        [1.0, 0.0, 0.0],
        [to - from, HALL_R],
        7,
        [Coat::Cloth, Coat::Orange],
    );
    parts[0].audio = fx::hydro_pump();
    for x in [-4.0, -1.2, 2.3, 4.9] {
        parts.push(firm(block(
            [0.60, 1.30, 3.2],
            [x, DECK + 0.30, z],
            Coat::Clay,
        )));
    }
    parts.push(bellows(
        [TOWER[0] + 1.0, y, z],
        [from + 0.45, y, z],
        1.30,
        6,
    ));
    let skin = |up: f32| z - (HALL_R * HALL_R - up * up).sqrt();
    for x in [-4.15, -2.62, 2.62, 3.95] {
        parts.extend(porthole(
            [x, y + 0.55, skin(0.55) + 0.02],
            quat_x(0.23),
            0.40,
            Coat::Orange,
        ));
    }
    parts.push(Picture::Pot.at([-2.62, y + 0.51, skin(0.55) - 0.05], quat_x(0.23), 0.58));
    parts.extend(Picture::Drop.plate(
        [-1.05, y + 0.40, skin(0.40) + 0.03],
        quat_x(0.17),
        1.35,
        Coat::Sky,
    ));
    parts.extend(round_door(
        [0.78, DECK + 1.18, z - 1.95],
        id_quat(),
        0.96,
        0.52,
    ));
    parts.push(firm(slab(
        [2.0, 0.17, 0.90],
        [0.78, DECK + 0.07, z - 2.95],
        Coat::Clay,
    )));
    for x in [-3.4, -0.2, 3.3] {
        parts.extend(porthole(
            [x, y + 0.55, 2.0 * z - skin(0.55) - 0.02],
            quat_mul(quat_y(PI), quat_x(0.23)),
            0.40,
            Coat::Orange,
        ));
    }
    for x in [-3.05, 1.55, 4.75] {
        parts.push(drum(0.26, 0.70, 16, [x, y + HALL_R + 0.18, z], Coat::White));
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.40, 0.0),
                (0.36, 0.16),
                (0.14, 0.30),
                (0.0, 0.30),
            ],
            16,
            [x, y + HALL_R + 0.52, z],
            Coat::Orange,
        ));
    }
    parts
}

/// A pipe that drinks: out of the hall, over the edge with a bent neck, and
/// down under the water.
fn intake(x: f32, coat: Coat, rim: Coat) -> Vec<Generator> {
    let start = HALL[1] - 1.7;
    let sea = FRONT - 0.86;
    let run = [
        [1.25, start],
        [1.25, -5.6],
        [1.42, -6.4],
        [2.05, -6.95],
        [2.62, -7.45],
        [2.72, -8.10],
        [2.35, -8.62],
        [1.55, sea],
        [0.0, sea],
        [-1.6, sea],
    ];
    let stations = run.map(|[y, z]| [x, y, z, 0.30]);
    let mut parts = vec![
        limb(&stations, [14, 3], coat),
        firm(block(
            [0.86, 0.80, 0.52],
            [x, DECK + 0.26, -5.62],
            Coat::Clay,
        )),
        firm(drum(0.10, 1.05, 12, [x, DECK + 0.50, -6.72], Coat::Silver)),
        tipped(
            hoop([0.33, 0.075], [8, 22], [x, 1.25, -5.05], rim),
            upright(),
        ),
        hoop([0.33, 0.075], [8, 22], [x, 0.62, sea], rim),
        hoop([0.33, 0.075], [8, 22], [x, 0.10, sea], rim),
        cut_round(
            &[
                (0.0, -1.95),
                (0.44, -1.95),
                (0.48, -1.50),
                (0.30, -1.38),
                (0.0, -1.38),
            ],
            16,
            [x, 0.0, sea],
            Coat::Silver,
        ),
        // The wheel that shuts it.
        rod([x, 1.42, -5.35], [x, 1.86, -5.35], 0.032, Coat::Silver),
        hoop([0.20, 0.026], [6, 20], [x, 1.86, -5.35], Coat::Red),
        slab([0.38, 0.03, 0.045], [x, 1.86, -5.35], Coat::Red),
        slab([0.045, 0.034, 0.38], [x, 1.86, -5.35], Coat::Red),
    ];
    parts.push(firm(slab(
        [0.70, 0.26, 0.30],
        [x, DECK + 0.92, -6.72],
        Coat::Silver,
    )));
    parts
}

/// A ball of water: its middle, its radius, its two colours.
fn ball([x, y, z]: [f32; 3], r: f32, blue: bool) -> Vec<Generator> {
    let [skin, band] = if blue {
        [Coat::Sky, Coat::White]
    } else {
        [Coat::White, Coat::Sky]
    };
    let mut parts = vec![
        firm(boss([r; 3], [18, 32], [x, y, z], skin)),
        cut_round(
            &[
                (0.0, 0.92 * r),
                (0.52 * r, 0.875 * r),
                (0.52 * r, 0.96 * r),
                (0.30 * r, 1.02 * r),
                (0.0, 1.03 * r),
            ],
            20,
            [x, y, z],
            band,
        ),
        firm(drum(
            0.34,
            y - r - DECK + 0.4,
            16,
            [x, (y - r + DECK) / 2.0 + 0.1, z],
            Coat::White,
        )),
        // The walk round its waist.
        hoop([r + 0.02, 0.10], [8, 40], [x, y - 0.02 * r, z], Coat::Gold),
    ];
    let outline: Vec<(f32, f32)> = (0..=24)
        .map(|i| {
            let a = PI * (i as f32 / 24.0 - 0.5);
            (r * a.cos(), r * a.sin())
        })
        .collect();
    let foot = [x, y, z];
    if blue {
        parts.push(girdle(
            &outline,
            [0.34 * r, 0.46 * r],
            0.03,
            foot,
            Coat::White,
        ));
    } else {
        for (from, to, coat) in [
            (-0.50, -0.42, Coat::Amber),
            (-0.38, -0.20, Coat::Orange),
            (-0.16, -0.08, Coat::Red),
        ] {
            parts.push(girdle(&outline, [from * r, to * r], 0.03, foot, coat));
        }
    }
    for (_, turn) in turns(5) {
        let turn = turn + 0.1 * PI;
        let at = |out: f32, y: f32| plus([x, 0.0, z], round(turn, out, y));
        parts.extend(leg(
            at(0.90 * r, y - 0.30 * r),
            at(0.98 * r, DECK),
            at(0.62 * r, y - 0.74 * r),
            0.125,
        ));
    }
    parts
}

/// The three balls, and the pipes from one to the next.
fn water() -> Vec<Generator> {
    let mut parts = Vec::new();
    let balls = [
        ([-6.2, 4.25, 4.0], 2.35, true),
        ([0.3, 4.85, 4.3], 2.90, false),
        ([6.9, 4.15, 3.9], 2.25, true),
    ];
    for (at, r, blue) in balls {
        parts.extend(ball(at, r, blue));
        let field = if blue { Coat::White } else { Coat::Sky };
        parts.extend(Picture::Drop.plate(
            plus(at, [0.0, 0.18 * r, -r + 0.05]),
            quat_x(0.18),
            0.52 * r,
            field,
        ));
        parts.extend(Picture::Drop.plate(
            plus(at, [0.0, 0.18 * r, r - 0.05]),
            quat_mul(quat_y(PI), quat_x(0.18)),
            0.52 * r,
            field,
        ));
    }
    for pair in balls.windows(2) {
        let [(a, r, _), (b, s, _)] = [pair[0], pair[1]];
        let [a, b] = [plus(a, [0.0, r, 0.0]), plus(b, [0.0, s, 0.0])];
        let high = a[1].max(b[1]) + 0.75;
        parts.push(limb(
            &[
                [a[0], a[1], a[2], 0.10],
                [a[0] + 0.05, high - 0.2, a[2], 0.10],
                [a[0] + 0.55, high, a[2], 0.10],
                [b[0] - 0.55, high, b[2], 0.10],
                [b[0] - 0.05, high - 0.2, b[2], 0.10],
                [b[0], b[1], b[2], 0.10],
            ],
            [10, 4],
            Coat::Orange,
        ));
    }
    parts
}

/// The stem and the saucer on it.
fn tower() -> Vec<Generator> {
    let foot = [TOWER[0], DECK - 0.02, TOWER[1]];
    let stem = [
        (0.0, 0.0),
        (1.95, 0.0),
        (1.82, 0.50),
        (1.30, 2.60),
        (0.92, 6.0),
        (0.80, 11.0),
        (0.92, 14.8),
        (1.55, 16.4),
        (0.0, 16.4),
    ];
    let mut parts = vec![
        firm(thrown(&stem, 24, foot, Coat::White)),
        girdle(&stem, [8.30, 8.70], 0.035, foot, Coat::Amber),
        girdle(&stem, [8.90, 9.80], 0.037, foot, Coat::Orange),
        girdle(&stem, [10.0, 10.5], 0.035, foot, Coat::Red),
        // The saucer's belly, its glass, its lid.
        firm(thrown(
            &[
                (0.0, 16.0),
                (1.50, 16.15),
                (2.70, 16.95),
                (3.45, 17.70),
                (3.50, 17.86),
                (3.35, 17.98),
                (0.0, 17.98),
            ],
            32,
            foot,
            Coat::White,
        )),
        hoop(
            [3.46, 0.11],
            [8, 40],
            plus(foot, [0.0, 17.82, 0.0]),
            Coat::Orange,
        ),
        drum(2.55, 1.40, 32, plus(foot, [0.0, 18.62, 0.0]), Coat::Room),
        firm(thrown(
            &[
                (0.0, 19.26),
                (2.95, 19.30),
                (3.10, 19.44),
                (2.95, 19.60),
                (2.05, 20.20),
                (0.95, 20.66),
                (0.0, 20.75),
            ],
            32,
            foot,
            Coat::White,
        )),
        hoop(
            [3.06, 0.08],
            [8, 40],
            plus(foot, [0.0, 19.45, 0.0]),
            Coat::Red,
        ),
        drum(0.62, 0.26, 20, plus(foot, [0.0, 20.72, 0.0]), Coat::Orange),
        firm(drum(
            0.085,
            3.08,
            12,
            plus(foot, [0.0, 22.24, 0.0]),
            Coat::White,
        )),
        drum(0.105, 0.50, 12, plus(foot, [0.0, 22.9, 0.0]), Coat::Red),
        boss(
            [0.24; 3],
            [10, 16],
            plus(foot, [0.0, 23.88, 0.0]),
            Coat::Signal,
        ),
    ];
    for (i, turn) in turns(14) {
        let at = |out: f32, y: f32| plus(foot, round(turn, out, y));
        parts.push(rod(at(2.62, 17.90), at(2.80, 19.36), 0.055, Coat::White));
        if i % 2 == 0 {
            parts.push(rod(at(3.34, 17.85), at(3.34, 18.62), 0.026, Coat::Gold));
        }
    }
    parts.push(hoop(
        [3.34, 0.032],
        [6, 40],
        plus(foot, [0.0, 18.62, 0.0]),
        Coat::Gold,
    ));
    for (turn, high) in [(0.6, 2.4), (2.4, 1.9)] {
        let low = plus(foot, round(turn, 1.5, 20.3));
        parts.push(rod(low, plus(low, [0.1, high, 0.0]), 0.022, Coat::Silver));
    }
    // A dish that listens to the ships.
    let mount = plus(foot, [1.15, 21.25, -0.75]);
    let lean = quat_x(-0.9);
    parts.push(rod(
        plus(mount, [0.0, -1.0, 0.25]),
        mount,
        0.05,
        Coat::Silver,
    ));
    parts.push(tipped(
        cut_round(
            &[
                (0.0, 0.0),
                (0.45, 0.07),
                (0.85, 0.27),
                (0.83, 0.29),
                (0.44, 0.10),
                (0.0, 0.03),
            ],
            20,
            mount,
            Coat::White,
        ),
        lean,
    ));
    parts.push(rod(
        mount,
        plus(mount, turned(lean, [0.0, 0.62, 0.0])),
        0.022,
        Coat::Red,
    ));
    parts.extend(round_door(
        [foot[0], DECK + 1.02, foot[2] - 1.50],
        id_quat(),
        0.78,
        0.36,
    ));
    for (turn, y) in [
        (-0.72 * PI, 4.6),
        (-0.28 * PI, 6.4),
        (0.5 * PI, 5.4),
        (-0.5 * PI, 12.6),
        (PI, 4.2),
    ] {
        let r = if y > 10.0 {
            0.80
        } else {
            1.30 - 0.38 * (y - 2.6) / 3.4
        };
        parts.extend(porthole(
            plus(foot, round(turn, r - 0.02, y)),
            facing(turn),
            0.24,
            Coat::Orange,
        ));
    }
    parts
}

/// The free end of the deck: a basin to drink from, an orange tree in its
/// tub, and somebody's stool, rod and pail at the edge.
fn shore_end() -> Vec<Generator> {
    let basin = [9.35, DECK, -2.2];
    let mut parts = vec![
        firm(thrown(
            &[
                (0.0, 0.0),
                (1.35, 0.0),
                (1.50, 0.12),
                (1.50, 0.50),
                (1.44, 0.56),
                (0.0, 0.56),
            ],
            28,
            basin,
            Coat::Printed,
        )),
        drum(1.30, 0.03, 28, plus(basin, [0.0, 0.566, 0.0]), Coat::Sky),
        hoop(
            [1.40, 0.075],
            [8, 36],
            plus(basin, [0.0, 0.56, 0.0]),
            Coat::White,
        ),
        limb(
            &[
                [basin[0] + 0.9, basin[1] + 0.40, basin[2], 0.065],
                [basin[0] + 0.9, basin[1] + 1.35, basin[2], 0.060],
                [basin[0] + 0.62, basin[1] + 1.72, basin[2], 0.055],
                [basin[0] + 0.25, basin[1] + 1.70, basin[2], 0.050],
                [basin[0] + 0.05, basin[1] + 1.45, basin[2], 0.050],
            ],
            [10, 4],
            Coat::Gold,
        ),
        rod(
            plus(basin, [0.05, 1.45, 0.0]),
            plus(basin, [0.03, 0.56, 0.0]),
            0.030,
            Coat::Glint,
        ),
    ];
    let tub = [10.6, DECK, -5.6];
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (0.55, 0.0),
            (0.72, 0.62),
            (0.68, 0.68),
            (0.0, 0.60),
        ],
        22,
        tub,
        Coat::White,
    )));
    parts.push(drum(
        0.60,
        0.04,
        20,
        plus(tub, [0.0, 0.625, 0.0]),
        Coat::Earth,
    ));
    parts.push(drum(
        0.665,
        0.12,
        24,
        plus(tub, [0.0, 0.32, 0.0]),
        Coat::Orange,
    ));
    let mut green = Garden::new(171);
    parts.push(green.tree(plus(tub, [0.0, 0.62, 0.0]), 2.9, 16));
    parts.extend(green.grown());
    // Whoever fishes has gone for a coffee.
    let seat = [7.3, DECK, FRONT + 1.05];
    parts.push(firm(drum(
        0.21,
        0.42,
        18,
        plus(seat, [0.0, 0.21, 0.0]),
        Coat::White,
    )));
    parts.push(drum(
        0.225,
        0.05,
        18,
        plus(seat, [0.0, 0.43, 0.0]),
        Coat::Red,
    ));
    parts.push(limb(
        &[
            [seat[0] + 0.40, DECK + 0.10, seat[2] - 0.20, 0.022],
            [seat[0] + 0.42, DECK + 1.10, seat[2] - 0.92, 0.016],
            [seat[0] + 0.45, DECK + 2.15, seat[2] - 1.95, 0.011],
            [seat[0] + 0.46, DECK + 2.55, seat[2] - 2.75, 0.010],
        ],
        [6, 4],
        Coat::Amber,
    ));
    parts.push(rod(
        [seat[0] + 0.46, DECK + 2.55, seat[2] - 2.75],
        [seat[0] + 0.46, -0.6, seat[2] - 2.95],
        0.010,
        Coat::White,
    ));
    let pail = plus(seat, [-0.52, 0.0, 0.0]);
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.13, 0.0),
            (0.17, 0.30),
            (0.155, 0.30),
            (0.15, 0.24),
            (0.0, 0.24),
        ],
        16,
        pail,
        Coat::Sky,
    )));
    parts
}

fn build_tree() -> Generator {
    let root = firm(slab(
        [DECK_W - 0.06, UP + DECK - 0.12, DECK_D - 0.06],
        [0.0, (UP + DECK) / 2.0 - 0.06, 0.0],
        Coat::Printed,
    ));
    let raised = |mut parts: Vec<Generator>| {
        for part in &mut parts {
            part.transform.translation.0[1] += UP;
        }
        parts
    };
    let mut parts = rail();
    parts.extend(hall());
    for (x, coat, rim) in [
        (-3.55, Coat::Orange, Coat::White),
        (3.25, Coat::White, Coat::Orange),
        (4.70, Coat::Orange, Coat::White),
    ] {
        parts.extend(intake(x, coat, rim));
    }
    parts.extend(water());
    parts.extend(tower());
    parts.extend(shore_end());
    parts.extend(globe_lamp([-1.35, DECK, -6.3], 2.3, true));
    parts.extend(globe_lamp([7.5, DECK, -4.4], 2.3, true));
    let mut parts = raised(parts);
    parts.extend([
        // The deck one sees belongs to the footing: in a town in trouble all
        // that is not dug in is knocked askew, each part by itself.
        nest(
            footing(DECK_W - 0.4, DECK_D - 0.4, [0.0, 0.0], CLEARANCE),
            raised(deck()),
        ),
        ramp(
            9.2,
            [11.3, DECK_D / 2.0 - 0.10],
            UP + DECK,
            2.6,
            Coat::Printed,
        ),
    ]);
    nest(root, bind(parts))
}
