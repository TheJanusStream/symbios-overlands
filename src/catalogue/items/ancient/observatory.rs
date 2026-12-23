//! Observatory - the AncientClassical tower of the winds. Eight sides, and
//! on each the wind that blows from there, flying in a blue frieze; under
//! the winds the sundials; and on the tiled roof the rings of the heavens,
//! turning slowly round a golden earth. By the door stands a globe of the
//! night sky.

use std::f32::consts::{FRAC_PI_4, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, boss, drum, firm, footing_disc, hoop, id_quat, jitter, limb, nest, plus, quat_mul,
    quat_x, quat_y, quat_z, slab, steady, strut, tipped, turning, turns, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::Coat;
use super::garden::{cypress, dove, poppies};
use super::house::{cap, door, octagon, side, window};
use super::order::{Entablature, Gable, Head, Order};
use super::relief::{Band, Relief};
use crate::catalogue::items::util::bind;

pub struct Observatory;

impl CatalogueEntry for Observatory {
    fn slug(&self) -> &'static str {
        "observatory"
    }
    fn name(&self) -> &'static str {
        "Observatory"
    }
    fn description(&self) -> &'static str {
        "Eight-sided tower of the winds: a winged wind on each side, sundials below, a gilded sphere turning on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich)
    }

    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.5,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// From the tower's axis to a side, its floor, and the foot of its frieze.
const SIDE: f32 = 2.05;
const FLOOR: f32 = 0.66;
const FRIEZE: f32 = 4.55;
const HIGH: f32 = 1.12;
/// How wide a side is.
const WIDE: f32 = 2.0 * SIDE * 0.414_213_6;

/// One of the eight winds, flying to the left of whoever looks up at it:
/// wings, a gown that streams, and what it brings in its arms.
fn wind(gown: Coat, brings: Coat) -> Relief {
    let mut wind = Relief::new(1.0)
        // The gown and the legs behind it.
        .oval(gown, [0.10, -0.06, 0.0], [0.16, 0.34], 0.13, 1.18)
        .oval(gown, [0.40, -0.17, 0.0], [0.10, 0.26], 0.10, 1.34)
        .oval(gown, [0.36, -0.03, 0.0], [0.07, 0.24], 0.08, 1.75)
        .tube(
            Coat::Skin,
            [0.50, -0.20, -0.02],
            [0.66, -0.25, -0.02],
            [0.040, 0.026],
        )
        // The breast, the head, and the hair flying.
        .oval(gown, [-0.17, 0.05, -0.01], [0.13, 0.17], 0.15, 0.7)
        .oval(Coat::Skin, [-0.34, 0.18, -0.02], [0.082, 0.098], 0.14, 0.2)
        .oval(
            Coat::Hair,
            [-0.30, 0.225, -0.015],
            [0.105, 0.072],
            0.155,
            0.4,
        )
        .oval(Coat::Hair, [-0.19, 0.24, 0.0], [0.045, 0.10], 0.10, 1.35)
        // The arms, and what they carry.
        .tube(
            Coat::Skin,
            [-0.24, 0.06, -0.06],
            [-0.40, -0.06, -0.09],
            [0.042, 0.034],
        )
        .tube(
            Coat::Skin,
            [-0.40, -0.06, -0.09],
            [-0.53, 0.00, -0.09],
            [0.034, 0.028],
        )
        .oval(brings, [-0.58, 0.00, -0.05], [0.115, 0.095], 0.13, 0.5)
        .oval(Coat::Cream, [-0.60, 0.02, -0.06], [0.050, 0.045], 0.14, 0.0);
    for i in 0..5 {
        let t = i as f32 / 4.0;
        let lean = 0.55 + 0.85 * t;
        let long = 0.30 - 0.06 * t;
        wind = wind.oval(
            [Coat::Gold, Coat::Cream][i % 2],
            [
                -0.08 + long * lean.sin() * 0.95,
                0.12 + long * lean.cos() * 0.95,
                0.01,
            ],
            [0.062, long],
            0.10 + 0.007 * i as f32,
            lean,
        );
    }
    wind
}

/// The tower, from its steps to its cornice.
fn tower() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 1..3 {
        parts.extend(octagon(
            3.05 - 0.36 * i as f32,
            0.32,
            [0.0, 0.22 * i as f32 - 0.10, 0.0],
            Coat::Marble,
        ));
    }
    parts.extend(octagon(SIDE, 5.3, [0.0, FLOOR - 0.1, 0.0], Coat::Marble));
    // A plinth, a red line, the mouldings under and over the winds.
    for (out, high, y, coat) in [
        (0.10, 0.34, FLOOR - 0.06, Coat::Marble),
        (0.045, 0.10, FLOOR + 0.26, Coat::Red),
        (0.13, 0.13, FRIEZE - 0.13, Coat::Marble),
        (0.07, 0.09, FRIEZE - 0.21, Coat::Gold),
        (0.12, 0.10, FRIEZE + HIGH, Coat::Red),
        (0.40, 0.19, FRIEZE + HIGH + 0.09, Coat::Marble),
        (0.24, 0.14, FRIEZE + HIGH + 0.27, Coat::Marble),
    ] {
        parts.extend(octagon(SIDE + out, high, [0.0, y, 0.0], coat));
    }
    let gowns = [Coat::Red, Coat::Ochre, Coat::Cream, Coat::Purple];
    let gifts = [Coat::Ochre, Coat::Laurel, Coat::Red, Coat::Bronze];
    for i in 0..8 {
        let (turn, at) = side(i, 8, SIDE + 0.02, FRIEZE + HIGH / 2.0);
        let facing = quat_y(turn);
        // A blue ground for each, and the wind on it.
        parts.push(tipped(
            crate::catalogue::items::util::slab([WIDE - 0.03, HIGH, 0.10], at, Coat::Blue),
            facing,
        ));
        let (_, at) = side(i, 8, SIDE + 0.09, FRIEZE + HIGH / 2.0);
        parts.push(wind(gowns[i % 4], gifts[(i + i / 4) % 4]).at(at, facing));
        // A sundial on every side but the two with a porch.
        if i % 4 != 0 {
            let (_, at) = side(i, 8, SIDE + 0.01, FRIEZE - 0.62);
            parts.push(sundial(i).at(at, facing));
        }
        if i % 2 == 1 {
            let (_, at) = side(i, 8, SIDE + 0.01, FLOOR + 1.55);
            parts.push(window([0.42, 0.86], at, turn, [Coat::Cream, Coat::Bronze]));
        }
        let (_, at) = side(i, 8, SIDE + 0.24, FRIEZE + HIGH + 0.04);
        parts.push(Band::Dentils(Coat::Cream).run([WIDE + 0.10, 0.10, 0.16], at, facing));
        let (_, at) = side(i, 8, SIDE + 0.27, FRIEZE + HIGH + 0.53);
        parts.push(Band::Antefixes.run([WIDE + 0.12, 0.30, 0.08], at, facing));
    }
    parts.extend(cap(
        SIDE + 0.36,
        1.30,
        24,
        [0.0, FRIEZE + HIGH + 0.40, 0.0],
        [Coat::Tiles, Coat::Tile],
    ));
    parts
}

/// A sundial: hour lines fanning out under a bronze pin, a curve of gold
/// across them. No two sides read the same hours.
fn sundial(i: usize) -> Relief {
    let slant = 0.16 * (i as f32 - 4.0) / 4.0;
    let mut dial = Relief::new(1.0).bar(Coat::Cream, [0.0, -0.12, 0.0], [1.22, 0.84, 0.05], 0.0);
    for k in 0..9 {
        let lean = PI + (k as f32 - 4.0) * 0.30 + slant;
        let (sin, cos) = lean.sin_cos();
        let long = 0.27 + 0.045 * (k as f32 - 4.0).abs();
        dial = dial
            .bar(
                [Coat::Red, Coat::Black][k % 2],
                [(0.10 + long) * sin, 0.22 + (0.10 + long) * cos, -0.012],
                [0.018, 2.0 * long, 0.05],
                lean,
            )
            .oval(
                Coat::Gold,
                [0.42 * sin, 0.22 + 0.42 * cos, -0.022],
                [0.028, 0.028],
                0.05,
                0.0,
            );
    }
    dial.tube(
        Coat::Bronze,
        [0.0, 0.22, 0.0],
        [0.0, 0.10, -0.42],
        [0.026, 0.010],
    )
    .oval(Coat::Bronze, [0.0, 0.22, -0.02], [0.075, 0.075], 0.05, 0.0)
}

/// A porch: two columns under a painted gable, a door behind them. `turn`
/// is its side.
fn porch(turn: f32) -> Vec<Generator> {
    let order = Order {
        radius: 0.145,
        height: 2.35,
        head: Head::Corinthian,
        dressed: false,
    };
    let row = SIDE + 0.62;
    let mut parts = Vec::new();
    // Drawn to the front; the porch behind is its mirror image.
    let e = turn.cos();
    let spots = [[-0.68, -e * row], [0.68, -e * row]];
    parts.extend(order.stand(FLOOR, &spots, turn));
    let beam = Entablature {
        plan: [1.68, 0.92],
        at: [0.0, FLOOR + 2.34, -e * (SIDE + 0.30)],
        height: 0.36,
        frieze: Band::Eggs(Coat::Cream, Coat::Blue),
        reach: 0.10,
    };
    parts.extend(beam.build());
    parts.extend(
        Gable {
            size: [1.94, 0.46, 1.08],
            at: [0.0, beam.top() - 0.02, -e * (SIDE + 0.30)],
            turn,
            field: Coat::Red,
            courses: 2,
            crown: 0.20,
        }
        .build(),
    );
    parts.extend(door(
        [0.92, 1.86],
        [0.0, FLOOR, -e * (SIDE + 0.03)],
        turn,
        [Coat::Blue, Coat::Cream],
    ));
    parts
}

/// The heavens over the roof: a pedestal, and rings within rings round the
/// earth, the path of the sun aslant across them.
fn heavens() -> Vec<Generator> {
    let foot = FRIEZE + HIGH + 0.40 + 1.12;
    let hub = [0.0, foot + 1.42, 0.0];
    let r = 0.92;
    let mut parts = vec![
        drum(0.26, 0.24, 20, [0.0, foot + 0.08, 0.0], Coat::Marble),
        limb(
            &[
                [0.0, foot + 0.15, 0.0, 0.13],
                [0.0, foot + 0.30, 0.0, 0.07],
                [0.0, foot + 0.42, 0.0, 0.10],
                [0.0, foot + 0.50, 0.0, 0.05],
            ],
            [12, 4],
            Coat::Bronze,
        ),
        // The fork that holds the outer ring.
        limb(
            &[
                [-0.74, foot + 0.70, 0.0, 0.026],
                [-0.42, foot + 0.50, 0.0, 0.036],
                [0.0, foot + 0.46, 0.0, 0.046],
                [0.42, foot + 0.50, 0.0, 0.036],
                [0.74, foot + 0.70, 0.0, 0.026],
            ],
            [8, 4],
            Coat::Bronze,
        ),
        tipped(
            hoop([r + 0.05, 0.038], [8, 44], hub, Coat::Bronze),
            upright(),
        ),
    ];
    // What turns: the axle, three rings and the sun's path, a sun on it.
    let tilt = quat_z(0.41);
    let mut turning_parts = vec![
        strut(
            plus(hub, [0.0, -r - 0.03, 0.0]),
            plus(hub, [0.0, r + 0.16, 0.0]),
            0.018,
            8,
            Coat::Gold.into(),
        ),
        hoop([r - 0.03, 0.026], [7, 44], hub, Coat::Gold),
        tipped(hoop([r - 0.05, 0.022], [7, 44], hub, Coat::Gold), upright()),
        tipped(
            hoop([r - 0.05, 0.022], [7, 44], hub, Coat::Gold),
            quat_mul(quat_y(PI / 2.0), upright()),
        ),
        tipped(hoop([r - 0.10, 0.052], [6, 44], hub, Coat::Blue), tilt),
        tipped(
            hoop([r - 0.10, 0.020], [6, 44], hub, Coat::Gold),
            quat_z(0.44),
        ),
    ];
    let sun = crate::catalogue::items::util::turned(tilt, [r - 0.10, 0.0, 0.0]);
    turning_parts.push(boss([0.12; 3], [10, 16], plus(hub, sun), Coat::Gold));
    let moon = crate::catalogue::items::util::turned(tilt, [-0.55, 0.0, 0.40]);
    turning_parts.push(boss([0.065; 3], [8, 12], plus(hub, moon), Coat::Cream));
    turning_parts.push(boss(
        [0.045, 0.10, 0.045],
        [6, 10],
        plus(hub, [0.0, r + 0.22, 0.0]),
        Coat::Red,
    ));
    parts.push(turning(
        boss([0.20; 3], [12, 20], hub, Coat::Verdigris),
        [0.0, 1.0, 0.0],
        steady(9.0),
        turning_parts,
    ));
    parts
}

/// The globe of the night sky on its stand, the stars gold on blue.
fn globe(foot: [f32; 3]) -> Vec<Generator> {
    let r = 0.40;
    let hub = plus(foot, [0.0, 1.14, 0.0]);
    let mut stars = Relief::new(r);
    for i in 0..34 {
        // Spread evenly, then nudged.
        let up = 1.0 - 2.0 * (i as f32 + 0.5) / 34.0;
        let turn = i as f32 * 2.4 + 0.3 * jitter(i, 70);
        let out = (1.0 - up * up).sqrt();
        let to = [out * turn.sin(), up, -out * turn.cos()];
        let size = 0.045 + 0.022 * jitter(i, 71);
        stars = stars.leaf(
            Coat::Gold,
            to.map(|along| along * 0.995),
            [size, 0.03, size],
            quat_mul(quat_y(-turn), quat_x(up.asin())),
        );
    }
    let mut parts = vec![
        firm(drum(
            0.34,
            0.20,
            24,
            plus(foot, [0.0, 0.08, 0.0]),
            Coat::Marble,
        )),
        firm(boss([r; 3], [16, 28], hub, Coat::Blue)),
        stars.at(hub, id_quat()),
        hoop([r + 0.03, 0.022], [7, 32], hub, Coat::Bronze),
        tipped(
            hoop([r + 0.05, 0.022], [7, 32], hub, Coat::Gold),
            quat_mul(quat_y(0.5), upright()),
        ),
    ];
    for (_, turn) in turns(3) {
        let [sin, cos] = [turn.sin(), turn.cos()];
        let at = |out: f32, up: f32, thick: f32| {
            let [x, y, z] = plus(foot, [out * cos, up, out * sin]);
            [x, y, z, thick]
        };
        parts.push(limb(
            &[
                at(0.22, 0.16, 0.034),
                at(0.10, 0.40, 0.026),
                at(0.24, 0.72, 0.024),
                at(0.41, 1.10, 0.022),
            ],
            [8, 3],
            Coat::Bronze,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut sole = octagon(3.05, 0.55, [0.0, 0.22 - 0.55, 0.0], Coat::Marble);
    let mut root = sole.remove(0);
    root.transform.rotation = id_quat();
    let mut parts = sole;
    parts.extend(tower());
    parts.extend(porch(0.0));
    parts.extend(porch(PI));
    // Solid floors under the porches' columns.
    for e in [-1.0, 1.0] {
        parts.push(firm(crate::catalogue::items::util::worn(
            [1.86, 0.56, 1.10],
            0.03,
            [0.0, FLOOR - 0.29, e * (SIDE + 0.42)],
            Coat::Marble,
        )));
    }
    parts.extend(heavens());
    parts.extend(globe([1.72, 0.20, -2.62]));
    // The lamp under the porch's beam.
    let lamp = [0.0, FLOOR + 2.02, -SIDE - 0.52];
    parts.push(limb(
        &[plus4(lamp, 0.36, 0.010), plus4(lamp, 0.02, 0.010)],
        [6, 2],
        Coat::Bronze,
    ));
    parts.push(boss(
        [0.12, 0.045, 0.12],
        [7, 16],
        plus(lamp, [0.0, -0.05, 0.0]),
        Coat::Bronze,
    ));
    parts.push(lit(
        boss(
            [0.042, 0.075, 0.042],
            [7, 10],
            plus(lamp, [0.0, 0.04, 0.0]),
            Coat::Flame,
        ),
        Lamp::Flame { over: 2.0 },
    ));
    // Two cypresses in stone boxes built on to the sole behind.
    for (e, high, salt) in [(-1.0, 4.4, 5), (1.0, 3.8, 9)] {
        let at = [e * 2.45, 0.0, 2.45];
        let turn = quat_y(FRAC_PI_4);
        let stone = crate::catalogue::items::util::worn(
            [0.86, 0.94, 0.86],
            0.03,
            plus(at, [0.0, 0.11, 0.0]),
            Coat::Marble,
        );
        parts.push(firm(tipped(stone, turn)));
        parts.push(tipped(
            slab([0.89, 0.07, 0.89], plus(at, [0.0, 0.42, 0.0]), Coat::Red),
            turn,
        ));
        parts.push(tipped(
            slab([0.66, 0.05, 0.66], plus(at, [0.0, 0.58, 0.0]), Coat::Bark),
            turn,
        ));
        parts.extend(cypress(plus(at, [0.0, 0.58, 0.0]), high, salt));
    }
    parts.push(poppies([-2.04, 0.21, -2.04], 6, 0.42, 3));
    parts.extend(dove([-1.10, 0.44, -2.42], 0.7, Coat::Cream));
    let mut tower = nest(root, bind(parts));
    attach(&mut tower, footing_disc(2.95, 4.5));
    tower
}

/// A limb's station `up` over a point.
fn plus4([x, y, z]: [f32; 3], up: f32, thick: f32) -> [f32; 4] {
    [x, y + up, z, thick]
}
