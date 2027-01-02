//! General store - everything a claim needs, behind a mustard front with a
//! scalloped crown. A boot as tall as a man, gilt all over, stands on the
//! ledge over the porch, so nobody has to read. Two show windows with hats
//! in one and sweets in the other look into the shop.
//!
//! The door opens and one walks in (#2174): a wall of wares to the ceiling
//! with a ladder before it and forty drawers under it, a long counter with
//! its coffee mill and somebody behind it, and a stove with chairs round it,
//! where the town is talked over. Pails and hams hang from the beams.
//!
//! On the boardwalk stands what keeps outdoors - apples, sacks, washtubs,
//! brooms - and a game of checkers on a barrel that two kegs sit round. The
//! back is raw boards with a lean-to and the next delivery.
//!
//! The house is one grammar (`general_store.cga`) over the street's shared
//! rules; what is in it and about it is built here.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::indoors::{
    Joinery, OVER, Swing, burning, hung, joists, keeper, massed, pane, row, stoop,
};
use crate::items::util::{
    attach, bind, boss, carried, cut_round, drum, firm, footing, id_quat, jitter, plus, quat_mul,
    quat_x, quat_y, quat_z, seat, slab, tipped, window_card,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{CREAM, Coat};
use super::desert::{barrel_cactus, tuft};
use super::joinery::{Wheel, cask, crate_box, lantern, lasso, pail, rod, sack};
use super::saloon::{bottles, cat};
use super::signs::{Picture, golden_boot};
use super::street_boomtown::{boomtown_rules, raised};

/// The house, wall to wall; where its front stands, and its back.
const LOT: [f32; 2] = [7.4, 6.0];
const FRONT: f32 = -2.3;
const BACK: f32 = FRONT + LOT[1];
/// The boardwalk's top and the shop's floor, and how far the boardwalk
/// reaches out from the front, as the street's grammar lays it.
const FLOOR: f32 = 0.5;
const WALK: f32 = 1.89;
/// The underside of the shop's ceiling, and where its side walls and its two
/// long walls stand.
const CEILING: f32 = 3.72;
const SIDE: f32 = LOT[0] / 2.0 - 0.30;
const NEAR: f32 = FRONT + 0.30;
const FAR: f32 = BACK - 0.30;
/// Where the stove is, under the pipe the grammar sets on the roof.
const STOVE: [f32; 3] = [-1.1, FLOOR, 1.6];

const RULES: &str = boomtown_rules!("street_front.cga", "general_store.cga");

pub struct GeneralStore;

impl CatalogueEntry for GeneralStore {
    fn slug(&self) -> &'static str {
        "general_store"
    }
    fn name(&self) -> &'static str {
        "General Store"
    }
    fn description(&self) -> &'static str {
        "Store under a great gilt boot, with checkers on a barrel: walk in to wares up to the ceiling and a warm stove."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 36.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

// ---------------------------------------------------------------------------
// Wares
// ---------------------------------------------------------------------------

const TINS: [Coat; 5] = [
    Coat::Oxblood,
    Coat::Cream,
    Coat::Turquoise,
    Coat::Mustard,
    Coat::Sage,
];
const SWEETS: [Coat; 5] = [
    Coat::Pink,
    Coat::Yellow,
    Coat::Bottle([0.120, 0.320, 0.120]),
    Coat::Cream,
    Coat::Red,
];
const CLOTH: [Coat; 5] = [
    Coat::RedCloth,
    Coat::Cream,
    Coat::BlueCloth,
    Coat::Sage,
    Coat::Pink,
];
const ENAMEL: [Coat; 3] = [Coat::BlueCloth, Coat::White, Coat::Turquoise];

/// What one shelf carries, in which coats by turns.
#[derive(Clone, Copy)]
enum Ware {
    /// Boxes and tins with a label, this wide and tall.
    Tin([f32; 2]),
    /// Jars of sweets with a brass lid, this wide and tall.
    Jar([f32; 2]),
    /// Cloth in rolls, their ends to the room, in two layers.
    Roll,
    /// Enamelled kettles.
    Kettle,
    /// Hats on their stands.
    Hat,
    Bottle,
}

impl Ware {
    /// A row of them `long` on a shelf that runs along X, their feet's middle
    /// at `at`, looking to the front.
    fn row(self, at: [f32; 3], long: f32, salt: usize) -> Vec<Generator> {
        let apart = match self {
            Self::Tin([wide, _]) | Self::Jar([wide, _]) => wide * 1.18,
            Self::Roll => 0.136,
            Self::Kettle => 0.36,
            Self::Hat => 0.50,
            Self::Bottle => 0.15,
        };
        let count = (long / apart) as usize;
        let on =
            |i: usize, n: usize| plus(at, [long * ((i as f32 + 0.5) / n as f32 - 0.5), 0.0, 0.0]);
        let mut parts = Vec::new();
        match self {
            Self::Bottle => {
                return bottles(on(0, count), count, long / count as f32);
            }
            Self::Tin([wide, tall]) => {
                for i in 0..count {
                    let high = tall * (1.0 + 0.14 * jitter(i, salt));
                    let foot = on(i, count);
                    parts.push(slab(
                        [wide, high, 0.20],
                        plus(foot, [0.0, high / 2.0, 0.0]),
                        TINS[(i * 2 + salt) % 5],
                    ));
                    parts.push(slab(
                        [wide * 0.66, high * 0.40, 0.21],
                        plus(foot, [0.0, high * 0.52, -0.01]),
                        Coat::White,
                    ));
                }
            }
            Self::Jar([wide, tall]) => {
                let half = wide / 2.0;
                for i in 0..count {
                    let foot = on(i, count);
                    let up = |y: f32| plus(foot, [0.0, tall * y, 0.0]);
                    parts.push(rod(
                        up(0.0),
                        up(0.80),
                        [half; 2],
                        SWEETS[(i * 2 + salt) % 5],
                    ));
                    parts.push(rod(
                        up(0.78),
                        up(1.0),
                        [half * 0.80, half * 0.60],
                        Coat::Brass,
                    ));
                }
            }
            Self::Roll => {
                for layer in 0..2 {
                    for i in 0..count - layer {
                        let middle = plus(
                            on(i, count),
                            [0.068 * layer as f32, 0.064 + 0.112 * layer as f32, 0.0],
                        );
                        let coat = CLOTH[(i * 2 + layer + salt) % 5];
                        let out = 0.15 + 0.012 * jitter(i, salt + layer);
                        let end = |z: f32| plus(middle, [0.0, 0.0, z]);
                        parts.push(rod(end(-out), end(0.14), [0.066; 2], coat));
                        parts.push(rod(end(-out - 0.012), end(0.0), [0.020; 2], Coat::Raw));
                    }
                }
            }
            Self::Kettle => {
                for i in 0..count {
                    parts.extend(carried(
                        kettle(ENAMEL[(i + salt) % 3]),
                        on(i, count),
                        quat_y(0.4 * jitter(i, salt)),
                        0.85,
                    ));
                }
            }
            Self::Hat => {
                for i in 0..count {
                    let coat = [Coat::Walnut, Coat::Cream, Coat::Saddle, Coat::Dark];
                    parts.extend(hat(on(i, count), coat[(i + salt) % 4]));
                }
            }
        }
        parts
    }
}

/// A coffee pot of enamelled tin, its spout to the left.
fn kettle(coat: Coat) -> Vec<Generator> {
    let on = |x: f32, y: f32| [x, y, 0.0];
    vec![
        rod(on(0.0, 0.0), on(0.0, 0.22), [0.125, 0.080], coat),
        rod(on(0.0, 0.22), on(0.0, 0.27), [0.085, 0.020], Coat::Iron),
        rod(on(0.07, 0.08), on(0.17, 0.21), [0.030, 0.016], coat),
        rod(on(-0.09, 0.19), on(-0.17, 0.17), [0.012; 2], Coat::Iron),
        rod(on(-0.17, 0.17), on(-0.11, 0.05), [0.012; 2], Coat::Iron),
    ]
}

/// A hat on a stand.
fn hat(at: [f32; 3], coat: Coat) -> Vec<Generator> {
    let on = |y: f32| plus(at, [0.0, y, 0.0]);
    vec![
        rod(on(0.0), on(0.26), [0.045, 0.030], Coat::Raw),
        drum(0.23, 0.022, 18, on(0.27), coat),
        rod(on(0.27), on(0.43), [0.125, 0.095], coat),
        drum(0.128, 0.035, 16, on(0.30), Coat::Cream),
    ]
}

/// The checkers: a cask with a board on it, eight squares a side cut to
/// bands, some men, and two kegs to sit on.
fn checkers(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = cask(0.29, 0.72, Coat::Raw, Coat::Walnut);
    parts.push(slab([0.56, 0.03, 0.56], [0.0, 0.745, 0.0], Coat::Cream));
    for i in 0..18 {
        let (row, col) = (i / 3, i % 3);
        let x = -0.20 + 0.16 * col as f32 + if row % 2 == 0 { 0.0 } else { 0.08 };
        let z = -0.20 + 0.08 * row as f32;
        parts.push(slab([0.078, 0.008, 0.078], [x, 0.762, z], Coat::Oxblood));
    }
    for (x, z, coat) in [
        (-0.20, -0.20, Coat::Dark),
        (-0.04, -0.20, Coat::Dark),
        (0.04, -0.12, Coat::Dark),
        (-0.12, 0.12, Coat::Red),
        (0.12, 0.04, Coat::Red),
        (0.04, 0.20, Coat::Red),
    ] {
        parts.push(drum(0.030, 0.022, 10, [x, 0.777, z], coat));
    }
    let mut sitters = Vec::new();
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            cask(0.19, 0.46, Coat::Silver, Coat::Raw),
            [e * 0.66, 0.0, 0.05 * e],
            id_quat(),
            1.0,
        ));
        sitters.extend(carried(
            vec![seat([0.0; 3], 1)],
            [e * 0.66, 0.48, 0.05 * e],
            quat_y(e * FRAC_PI_2),
            1.0,
        ));
    }
    parts = bind(parts);
    parts.extend(sitters);
    carried(parts, at, quat_y(0.25), 1.0)
}

/// What stands along the porch.
fn goods() -> Vec<Generator> {
    let mut parts = checkers([2.15, FLOOR, FRONT - 0.85]);
    // Apples by the barrel.
    let mut apples = cask(0.30, 0.66, Coat::Raw, Coat::Red);
    for i in 0..11 {
        let turn = 2.4 * i as f32;
        let out = 0.066 * (i as f32).sqrt();
        let y = 0.70 + 0.05 * (1.0 - out / 0.22);
        let coat = if i % 4 == 2 { Coat::Yellow } else { Coat::Red };
        let at = [out * turn.cos(), y, out * turn.sin()];
        parts.push(
            carried(
                vec![rod(
                    [0.0, -0.045, 0.0],
                    [0.0, 0.045, 0.0],
                    [0.060, 0.050],
                    coat,
                )],
                plus([-1.35, FLOOR, FRONT - 0.42], at),
                quat_x(0.2),
                1.0,
            )
            .remove(0),
        );
    }
    apples = carried(apples, [-1.35, FLOOR, FRONT - 0.42], id_quat(), 1.0);
    parts.extend(apples);
    // Sacks that lean on one another, a crate of greens.
    for (x, z, turn, tall) in [
        (-2.05, -0.42, 0.2, 0.72),
        (-2.52, -0.38, -0.3, 0.66),
        (-2.26, -0.86, 0.5, 0.58),
    ] {
        parts.extend(carried(
            sack(0.24, tall),
            [x, FLOOR, FRONT + z],
            quat_y(turn),
            1.0,
        ));
    }
    parts.extend(carried(
        crate_box([0.74, 0.42, 0.50]),
        [-3.05, FLOOR, FRONT - 0.95],
        quat_y(0.1),
        1.0,
    ));
    for i in 0..5 {
        let x = -3.32 + 0.135 * i as f32;
        let z = FRONT - 0.95 + 0.07 * jitter(i, 3);
        parts.push(rod(
            [x, FLOOR + 0.40, z],
            [x, FLOOR + 0.52, z],
            [0.075, 0.050],
            Coat::Sage,
        ));
    }
    // Brooms in a tub, a pail.
    let tub = [3.20, FLOOR, FRONT - 0.40];
    parts.extend(carried(
        pail(0.21, Coat::Zinc, Coat::Dark),
        tub,
        id_quat(),
        1.0,
    ));
    for (dx, dz, lean, coat) in [
        (-0.08, 0.03, 0.10, Coat::Oxblood),
        (0.07, 0.04, -0.14, Coat::Raw),
        (0.0, -0.07, 0.03, Coat::Turquoise),
    ] {
        let foot = plus(tub, [dx, 0.05, dz]);
        let top = plus(foot, [-lean, 1.12, 0.05]);
        parts.push(rod(foot, top, [0.016; 2], coat));
        parts.push(rod(
            top,
            plus(top, [-lean * 0.3, 0.30, 0.01]),
            [0.035, 0.10],
            Coat::Straw,
        ));
    }
    parts
}

/// The lean-to's side of things: the next delivery, a spare wheel.
fn back() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (x, y, z, turn, size) in [
        (-2.9, 0.0, 0.50, 0.1, [0.80, 0.62, 0.60]),
        (-2.1, 0.0, 0.46, -0.15, [0.66, 0.50, 0.52]),
        (-2.75, 0.62, 0.48, -0.1, [0.62, 0.46, 0.50]),
    ] {
        parts.extend(carried(
            crate_box(size),
            [x, y, BACK + z],
            quat_y(turn),
            1.0,
        ));
    }
    parts.extend(carried(
        cask(0.30, 0.84, Coat::Raw, Coat::Walnut),
        [-1.35, 0.0, BACK + 0.42],
        id_quat(),
        1.0,
    ));
    let wheel = Wheel {
        radius: 0.56,
        spokes: 10,
        dish: 0.05,
        wood: Coat::Oxblood,
        hub: Coat::Mustard,
    };
    // It leans on the end wall, its outer side away from it.
    parts.extend(carried(
        wheel.of(),
        [LOT[0] / 2.0 + 0.25, 0.56, 1.7],
        quat_mul(quat_z(0.20), quat_y(-FRAC_PI_2)),
        1.0,
    ));
    // Logs cut for the stove, against the other end.
    for i in 0..15 {
        let row = [0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 4][i];
        let first = [0, 5, 9, 12, 14][row];
        let z = -0.4 + 0.20 * (i - first) as f32 + 0.10 * row as f32;
        let y = 0.10 + 0.172 * row as f32;
        let x = -LOT[0] / 2.0 - 0.05;
        let r = 0.095 + 0.010 * jitter(i, 4);
        parts.push(rod([x, y, z], [x - 0.46, y, z], [r; 2], Coat::Bark));
        parts.push(rod(
            [x - 0.45, y, z],
            [x - 0.475, y, z],
            [r * 0.82; 2],
            Coat::Straw,
        ));
    }
    parts
}

// ---------------------------------------------------------------------------
// The shop
// ---------------------------------------------------------------------------

/// The long wall's wares: how wide it is, how high its shelves lie over the
/// floor, and how deep the drawers and the shelves are.
const WIDE: f32 = 4.05;
const SHELVES: [f32; 5] = [1.05, 1.50, 1.93, 2.34, 2.72];
const DEEP: [f32; 2] = [0.50, 0.34];

/// Shelves to the ceiling over a bank of drawers, standing on the origin with
/// its back on the wall, and the ladder that runs along it on a rail.
fn wall_of_wares() -> Vec<Generator> {
    let [low, high] = DEEP;
    let mut parts = vec![
        firm(slab(
            [WIDE, SHELVES[0] - 0.05, low],
            [0.0, (SHELVES[0] - 0.05) / 2.0, -low / 2.0],
            Coat::Walnut,
        )),
        slab(
            [WIDE + 0.08, 0.05, low + 0.05],
            [0.0, SHELVES[0] - 0.025, -low / 2.0 - 0.02],
            Coat::Saddle,
        ),
        slab([WIDE - 0.02, 2.10, 0.04], [0.0, 2.10, -0.02], Coat::Sage),
        slab(
            [WIDE + 0.14, 0.17, high + 0.10],
            [0.0, 3.15, -high / 2.0 - 0.02],
            Coat::Oxblood,
        ),
        slab(
            [WIDE + 0.06, 0.05, high + 0.05],
            [0.0, 3.035, -high / 2.0],
            Coat::Mustard,
        ),
    ];
    // Ten drawers to a row, a label and a knob on each.
    for i in 0..40 {
        let (k, x) = (i / 10, (i % 10) as f32 - 4.5);
        let at = [0.395 * x, 0.17 + 0.225 * k as f32, -low - 0.005];
        let coat = [Coat::Turquoise, Coat::Sage][(i + k) % 2];
        parts.push(slab([0.355, 0.195, 0.03], at, coat));
        parts.push(slab(
            [0.13, 0.055, 0.03],
            plus(at, [0.0, 0.035, -0.006]),
            Coat::Cream,
        ));
        parts.push(rod(
            plus(at, [0.0, -0.040, 0.0]),
            plus(at, [0.0, -0.040, -0.045]),
            [0.014, 0.022],
            Coat::Brass,
        ));
    }
    let bay = WIDE / 3.0;
    for x in row(4, bay - 0.016) {
        parts.push(slab(
            [0.05, 2.04, high],
            [x, 2.05, -high / 2.0 - 0.01],
            Coat::Saddle,
        ));
    }
    for y in &SHELVES[1..] {
        parts.push(slab(
            [WIDE - 0.02, 0.035, high - 0.03],
            [0.0, y - 0.0175, -high / 2.0 - 0.01],
            Coat::Raw,
        ));
    }
    let wares = [
        [
            Ware::Jar([0.20, 0.31]),
            Ware::Jar([0.17, 0.27]),
            Ware::Jar([0.20, 0.31]),
        ],
        [Ware::Roll, Ware::Tin([0.21, 0.30]), Ware::Bottle],
        [Ware::Tin([0.16, 0.27]), Ware::Roll, Ware::Tin([0.25, 0.25])],
        [Ware::Bottle, Ware::Tin([0.15, 0.24]), Ware::Roll],
        [
            Ware::Tin([0.30, 0.22]),
            Ware::Kettle,
            Ware::Tin([0.24, 0.20]),
        ],
    ];
    for (k, line) in wares.into_iter().enumerate() {
        for (i, ware) in line.into_iter().enumerate() {
            let at = [bay * (i as f32 - 1.0), SHELVES[k], -0.19];
            parts.extend(ware.row(at, bay - 0.12, 2 * k + 3 * i));
        }
    }
    // The rail before the fourth shelf, and the ladder on it.
    let rail = [-high - 0.08, 2.60];
    parts.push(rod(
        [-WIDE / 2.0, rail[1], rail[0]],
        [WIDE / 2.0, rail[1], rail[0]],
        [0.017; 2],
        Coat::Brass,
    ));
    for x in row(4, bay) {
        parts.push(rod(
            [x * 0.98, rail[1], rail[0]],
            [x * 0.98, rail[1], -high + 0.03],
            [0.013; 2],
            Coat::Brass,
        ));
    }
    let side = |x: f32, up: f32| [x, up * 2.72, -1.06 + up * 0.62];
    for x in [0.42, 0.82] {
        parts.push(rod(side(x, 0.0), side(x, 1.0), [0.026; 2], Coat::Mustard));
    }
    for i in 1..9 {
        let up = i as f32 / 9.0;
        parts.push(rod(side(0.42, up), side(0.82, up), [0.018; 2], Coat::Raw));
    }
    parts
}

/// The coffee mill with a wheel on either side, a brass scale, jars and the
/// till: what stands on the counter, along X, its front to the shop.
fn on_the_counter() -> Vec<Generator> {
    let mut parts = Vec::new();
    // The mill.
    let on = |y: f32| [-0.95, y, 0.0];
    parts.push(slab([0.30, 0.13, 0.26], on(0.065), Coat::Walnut));
    parts.push(rod(on(0.13), on(0.36), [0.10, 0.075], Coat::Oxblood));
    parts.push(rod(on(0.36), on(0.50), [0.05, 0.135], Coat::Brass));
    let wheel = Wheel {
        radius: 0.20,
        spokes: 6,
        dish: 0.0,
        wood: Coat::Oxblood,
        hub: Coat::Gilt,
    };
    for z in [-0.15, 0.15] {
        parts.extend(carried(
            wheel.of(),
            plus(on(0.27), [0.0, 0.0, z]),
            id_quat(),
            1.0,
        ));
    }
    // The scale.
    let on = |x: f32, y: f32| [-0.30 + x, y, 0.02];
    parts.push(drum(0.12, 0.03, 14, on(0.0, 0.015), Coat::Brass));
    parts.push(rod(
        on(0.0, 0.03),
        on(0.0, 0.40),
        [0.022, 0.014],
        Coat::Brass,
    ));
    parts.push(rod(
        on(-0.22, 0.40),
        on(0.22, 0.36),
        [0.012; 2],
        Coat::Brass,
    ));
    for (x, y, full) in [(-0.22, 0.40, false), (0.22, 0.36, true)] {
        parts.push(drum(0.10, 0.014, 14, on(x, y - 0.25), Coat::Brass));
        for e in [-1.0, 1.0] {
            parts.push(rod(
                on(x, y),
                on(x + e * 0.085, y - 0.245),
                [0.005; 2],
                Coat::Brass,
            ));
        }
        if full {
            parts.push(rod(
                on(x, y - 0.24),
                on(x, y - 0.17),
                [0.060, 0.030],
                Coat::Burlap,
            ));
        }
    }
    // Three jars for the children.
    parts.extend(Ware::Jar([0.17, 0.27]).row([0.32, 0.0, -0.04], 0.62, 4));
    // The till.
    let on = |y: f32, z: f32| [1.12, y, z];
    parts.push(slab([0.44, 0.13, 0.40], on(0.065, 0.02), Coat::Walnut));
    parts.push(slab([0.38, 0.24, 0.26], on(0.25, 0.02), Coat::Gilt));
    parts.push(slab([0.44, 0.13, 0.20], on(0.43, 0.02), Coat::Brass));
    parts.push(slab([0.30, 0.07, 0.22], on(0.43, 0.02), Coat::White));
    parts.push(slab([0.28, 0.12, 0.28], on(0.25, 0.02), Coat::Oxblood));
    for (i, x) in row(5, 0.065).enumerate() {
        let y = 0.145 + 0.02 * (i % 2) as f32;
        parts.push(rod(
            plus(on(y, 0.15), [x, 0.0, 0.0]),
            plus(on(y + 0.05, 0.24), [x, 0.0, 0.0]),
            [0.014; 2],
            Coat::Cream,
        ));
    }
    parts
}

/// A lamp of brass under a wide tin shade, `drop` under `hook`; it lights
/// what stands `over` metres below.
fn shop_lamp(hook: [f32; 3], drop: f32, over: f32, shade: Coat) -> Vec<Generator> {
    let on = |x: f32, y: f32| plus(hook, [x, y - drop, 0.0]);
    let mut parts = vec![
        lit(
            boss([0.070, 0.115, 0.070], [8, 12], on(0.0, 0.0), Coat::Lamp),
            Lamp::Flame { over },
        ),
        rod(on(0.0, 0.07), on(0.0, 0.22), [0.34, 0.07], shade),
        rod(on(0.0, 0.205), on(0.0, 0.27), [0.095, 0.03], Coat::Brass),
        rod(on(0.0, 0.25), on(0.0, drop), [0.011; 2], Coat::Iron),
        rod(on(0.0, -0.10), on(0.0, -0.20), [0.050, 0.095], Coat::Brass),
        rod(on(0.0, -0.20), on(0.0, -0.27), [0.095, 0.030], Coat::Brass),
    ];
    for e in [-1.0, 1.0] {
        parts.push(rod(
            on(e * 0.25, 0.12),
            on(e * 0.20, -0.18),
            [0.009; 2],
            Coat::Brass,
        ));
        parts.push(rod(
            on(e * 0.20, -0.18),
            on(0.0, -0.18),
            [0.009; 2],
            Coat::Brass,
        ));
    }
    parts
}

/// The stove on its sheet of zinc, its door to the front and a pot on it, and
/// the pipe up to the ceiling.
fn stove() -> Vec<Generator> {
    let on = |y: f32| [0.0, y, 0.0];
    let mut parts = vec![
        slab([0.98, 0.03, 1.10], [0.0, 0.015, -0.06], Coat::Zinc),
        firm(drum(0.26, 0.62, 14, on(0.50), Coat::Iron)),
        drum(0.33, 0.05, 16, on(0.17), Coat::Iron),
        drum(0.34, 0.04, 16, on(0.50), Coat::Brass),
        drum(0.30, 0.05, 16, on(0.86), Coat::Iron),
        rod(on(0.19), on(0.49), [0.22, 0.325], Coat::Iron),
        rod(on(0.51), on(0.84), [0.325, 0.19], Coat::Iron),
        rod(on(0.86), on(CEILING - FLOOR + 0.04), [0.080; 2], Coat::Iron),
        drum(0.13, 0.04, 14, on(CEILING - FLOOR - 0.02), Coat::Brass),
        drum(0.095, 0.05, 14, on(1.50), Coat::Brass),
        // The fire behind its bars.
        lit(
            slab([0.24, 0.16, 0.04], [0.0, 0.40, -0.315], Coat::Lamp),
            Lamp::Fire { over: 1.9 },
        ),
        slab([0.32, 0.24, 0.05], [0.0, 0.40, -0.290], Coat::Steel),
    ];
    for x in row(4, 0.065) {
        parts.push(slab([0.016, 0.17, 0.05], [x, 0.40, -0.325], Coat::Iron));
    }
    for i in 0..3 {
        let turn = 0.5 + PI * i as f32 * 2.0 / 3.0;
        let [x, z] = [turn.cos(), turn.sin()];
        parts.push(rod(
            [0.30 * x, 0.02, 0.30 * z],
            [0.24 * x, 0.18, 0.24 * z],
            [0.030, 0.045],
            Coat::Iron,
        ));
    }
    parts.extend(carried(
        kettle(Coat::BlueCloth),
        [0.14, 0.885, -0.14],
        quat_y(0.7),
        0.72,
    ));
    parts
}

/// A quilt of sixteen squares on the wall, `half` its half width, its middle
/// at the origin and its face to the front.
fn quilt(half: f32) -> Vec<Generator> {
    let mut parts = vec![
        slab(
            [2.0 * half + 0.12, 2.0 * half + 0.12, 0.02],
            [0.0; 3],
            Coat::Oxblood,
        ),
        slab(
            [2.0 * half, 2.0 * half, 0.02],
            [0.0, 0.0, -0.008],
            Coat::Cream,
        ),
        rod(
            [-half - 0.14, half + 0.07, -0.01],
            [half + 0.14, half + 0.07, -0.01],
            [0.018; 2],
            Coat::Walnut,
        ),
    ];
    let side = half / 2.0;
    for i in 0..16 {
        let at = [
            side * ((i % 4) as f32 - 1.5),
            side * ((i / 4) as f32 - 1.5),
            -0.014,
        ];
        // Stars of four points by turns with plain squares.
        let coat = [Coat::Mustard, Coat::Turquoise, Coat::RedCloth][(i % 4 + i / 4) % 3];
        if (i + i / 4) % 2 == 0 {
            parts.push(tipped(
                slab([side * 0.66, side * 0.66, 0.02], at, coat),
                quat_z(FRAC_PI_2 / 2.0),
            ));
        } else {
            parts.push(slab([side * 0.60, side * 0.60, 0.02], at, coat));
        }
    }
    parts
}

/// The walls' boards and paper, the floor and the ceiling with its beams.
fn lining() -> Vec<Generator> {
    let middle = (FRONT + BACK) / 2.0;
    let long = LOT[1] - 0.56;
    let wide = LOT[0] - 0.62;
    let mut parts = vec![
        firm(slab(
            [wide, 0.30, LOT[1] - 0.60],
            [0.0, FLOOR - 0.15, middle],
            Coat::Boards(0.18),
        )),
        slab(
            [wide, 0.10, LOT[1] - 0.62],
            [0.0, CEILING + 0.05, middle],
            Coat::Cream,
        ),
    ];
    let paper = CEILING - FLOOR - 1.0;
    for e in [-1.0, 1.0] {
        let on = |off: f32, y: f32| [e * (SIDE - off), FLOOR + y, middle];
        parts.push(slab([0.06, 1.0, long], on(0.03, 0.5), Coat::Turquoise));
        parts.push(slab([0.10, 0.07, long], on(0.04, 1.03), Coat::Oxblood));
        parts.push(slab(
            [0.04, paper, long],
            on(0.02, 1.0 + paper / 2.0),
            Coat::Cream,
        ));
        parts.push(slab(
            [0.09, 0.14, long],
            on(0.04, CEILING - FLOOR - 0.07),
            Coat::Oxblood,
        ));
    }
    // The far wall round its window, which looks out past the lean-to.
    let ends = SIDE + 0.02;
    let [left, right] = [-2.5, -1.5];
    for ([x0, x1], [y0, y1]) in [
        ([-ends, left], [0.0, CEILING - FLOOR + 0.02]),
        ([right, ends], [0.0, CEILING - FLOOR + 0.02]),
        ([left, right], [0.0, 0.50]),
        ([left, right], [2.0, CEILING - FLOOR + 0.02]),
    ] {
        parts.push(slab(
            [x1 - x0, y1 - y0, 0.04],
            [(x0 + x1) / 2.0, FLOOR + (y0 + y1) / 2.0, FAR - 0.02],
            Coat::Cream,
        ));
    }
    for (size, [x, y]) in [
        ([0.10, 1.66, 0.07], [left - 0.03, 1.25]),
        ([0.10, 1.66, 0.07], [right + 0.03, 1.25]),
        ([1.30, 0.07, 0.16], [-2.0, 0.475]),
        ([1.26, 0.13, 0.09], [-2.0, 2.09]),
    ] {
        parts.push(slab(size, [x, FLOOR + y, FAR - 0.035], Coat::Oxblood));
    }
    parts.extend(joists(
        [-2.25, -0.68, 0.80, 2.30],
        CEILING,
        [NEAR - 0.02, FAR + 0.02],
        [0.13, 0.15],
        Coat::Walnut,
    ));
    parts
}

/// What hangs from a beam: pails, hams, a basket of onions, a coil.
fn hanging() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, z) in [-1.15, -0.55, 0.05, 0.70, 1.30].into_iter().enumerate() {
        let hook = [0.80, CEILING - 0.14, z];
        let on = |y: f32| plus(hook, [0.0, -y, 0.0]);
        parts.push(rod(on(0.0), on(0.22), [0.008; 2], Coat::Iron));
        if i % 2 == 0 {
            let coat = [Coat::Zinc, Coat::BlueCloth, Coat::Oxblood][i / 2];
            parts.extend(carried(
                pail(0.15, coat, Coat::Dark),
                on(0.63),
                quat_y(0.5 + i as f32),
                1.0,
            ));
        } else {
            // A ham in its net.
            parts.push(rod(on(0.20), on(0.36), [0.025, 0.085], Coat::Burlap));
            parts.push(rod(on(0.36), on(0.52), [0.085, 0.120], Coat::Saddle));
            parts.push(rod(on(0.52), on(0.62), [0.120, 0.055], Coat::Saddle));
            parts.push(drum(0.093, 0.016, 12, on(0.38), Coat::Rope));
        }
    }
    parts
}

/// The long table at the side wall with cloth by the yard, along X.
fn cloth_table(joinery: &Joinery) -> Vec<Generator> {
    const HIGH: f32 = 0.78;
    let mut parts = joinery.table([1.90, HIGH, 0.62]);
    parts.extend(Ware::Roll.row([-0.42, HIGH, 0.02], 0.90, 1));
    // Folded lengths in two piles.
    for (x, salt) in [(0.26, 0), (0.66, 2)] {
        for i in 0..5 {
            parts.push(slab(
                [0.34 - 0.02 * (i % 2) as f32, 0.052, 0.42],
                [x, HIGH + 0.026 + 0.052 * i as f32, 0.01 * (i % 3) as f32],
                CLOTH[(i * 2 + salt) % 5],
            ));
        }
    }
    parts
}

/// A board on two brackets at the side wall with hats on it, along X.
fn hat_shelf() -> Vec<Generator> {
    let mut parts = vec![slab([1.90, 0.04, 0.34], [0.0, -0.02, -0.17], Coat::Saddle)];
    for x in [-0.75, 0.75] {
        parts.push(rod(
            [x, -0.30, -0.02],
            [x, -0.03, -0.28],
            [0.016; 2],
            Coat::Iron,
        ));
    }
    parts.extend(Ware::Hat.row([0.0, 0.0, -0.20], 1.90, 1));
    parts
}

/// A show window from within: a closed bench under the glass, and `wares` on
/// it.
fn show(x: f32, wares: [(f32, f32, Ware); 2]) -> Vec<Generator> {
    const HIGH: f32 = 0.56;
    let deep = 0.60;
    let z = NEAR - 0.02 + deep / 2.0;
    let mut parts = vec![
        firm(slab(
            [2.34, HIGH - 0.04, deep],
            [x, FLOOR + (HIGH - 0.04) / 2.0, z],
            Coat::Sage,
        )),
        slab(
            [2.42, 0.04, deep + 0.06],
            [x, FLOOR + HIGH - 0.02, z + 0.02],
            Coat::Saddle,
        ),
    ];
    for k in row(3, 0.76) {
        parts.push(slab(
            [0.62, 0.36, 0.03],
            [x + k, FLOOR + 0.27, z + deep / 2.0 + 0.005],
            Coat::Cream,
        ));
    }
    for (i, (dz, long, ware)) in wares.into_iter().enumerate() {
        parts.extend(ware.row([x, FLOOR + HIGH, z + dz], long, 2 + i));
    }
    parts
}

/// The leaf of the shop's door with its glass and its bell, shut.
fn door() -> Generator {
    const WIDE: f32 = 1.20;
    const TALL: f32 = 2.33;
    let z = FRONT + 0.16;
    let on = |x: f32, y: f32, off: f32| [x, FLOOR + 0.01 + y, z + off];
    let mut leaf = vec![
        slab([WIDE, 0.92, 0.045], on(0.0, 0.46, 0.0), Coat::Oxblood),
        slab(
            [WIDE, 0.13, 0.045],
            on(0.0, TALL - 0.065, 0.0),
            Coat::Oxblood,
        ),
        pane(
            on(0.0, 1.56, 0.0),
            [WIDE - 0.24, 1.30],
            window_card(CREAM, 2, 3, 0.08, 0.05),
        ),
        slab([WIDE - 0.10, 0.14, 0.055], on(0.0, 0.10, 0.0), Coat::Brass),
    ];
    for e in [-1.0, 1.0] {
        leaf.push(slab(
            [0.13, TALL - 0.92 - 0.12, 0.032],
            on(e * (WIDE / 2.0 - 0.065), 1.565, 0.0),
            Coat::Oxblood,
        ));
        leaf.push(slab(
            [0.44, 0.58, 0.06],
            on(e * 0.27, 0.53, 0.0),
            Coat::Mustard,
        ));
        leaf.push(boss(
            [0.032; 3],
            [6, 10],
            on(0.53, 1.06, e * 0.055),
            Coat::Brass,
        ));
    }
    hung(
        [-WIDE / 2.0, FLOOR + 0.01, z],
        TALL,
        1.0,
        Swing::Inward,
        Coat::Brass,
        leaf,
    )
}

/// All that is in the shop, and who keeps it.
fn shop() -> Vec<Generator> {
    let joinery = Joinery {
        board: Coat::Saddle.into(),
        leg: Coat::Walnut.into(),
        pad: None,
    };
    let mut parts = lining();
    parts.extend(carried(
        wall_of_wares(),
        [1.06, FLOOR, FAR - 0.03],
        id_quat(),
        1.0,
    ));
    // The counter along the side wall, its front to the shop.
    let to_shop = quat_y(FRAC_PI_2);
    const TOP: f32 = 1.02;
    let mut counter = Joinery {
        board: Coat::Oxblood.into(),
        leg: Coat::Saddle.into(),
        pad: None,
    }
    .counter([2.90, TOP, 0.62]);
    for x in row(5, 0.56) {
        counter.push(slab([0.46, 0.62, 0.03], [x, 0.55, -0.215], Coat::Mustard));
        counter.push(slab([0.34, 0.50, 0.03], [x, 0.55, -0.222], Coat::Cream));
    }
    counter.extend(carried(on_the_counter(), [0.0, TOP, 0.0], id_quat(), 1.0));
    parts.extend(carried(counter, [1.78, FLOOR, 0.35], to_shop, 1.0));
    // Behind it: a cupboard and three boards of large things.
    let mut behind = vec![firm(slab(
        [3.50, 0.92, 0.30],
        [0.0, 0.46, -0.15],
        Coat::Walnut,
    ))];
    for x in row(6, 0.57) {
        behind.push(slab([0.50, 0.70, 0.03], [x, 0.48, -0.30], Coat::Sage));
    }
    for (y, ware, salt) in [
        (0.92, Ware::Kettle, 1),
        (1.42, Ware::Tin([0.34, 0.30]), 3),
        (1.90, Ware::Jar([0.24, 0.32]), 2),
        (2.38, Ware::Hat, 2),
    ] {
        if y > 1.0 {
            behind.push(slab(
                [3.50, 0.04, 0.28],
                [0.0, y - 0.02, -0.14],
                Coat::Saddle,
            ));
        }
        behind.extend(ware.row([0.0, y, -0.15], 3.3, salt));
    }
    for x in row(3, 1.72) {
        behind.push(slab([0.05, 1.96, 0.25], [x, 1.90, -0.135], Coat::Saddle));
    }
    parts.extend(carried(behind, [SIDE - 0.05, FLOOR, 0.05], to_shop, 1.0));
    parts.push(keeper(
        [2.58, FLOOR, 0.45],
        1.0,
        ThemeArchetype::WildWest,
        0x6E_2174,
    ));

    // The stove and who sits round it.
    parts.extend(carried(stove(), STOVE, id_quat(), 1.0));
    for turn in [-1.85f32, 1.75, 2.95] {
        let spot = [1.02 * turn.sin(), 0.0, 1.02 * turn.cos()];
        parts.extend(carried(
            joinery.chair(),
            plus(STOVE, spot),
            quat_y(turn),
            1.0,
        ));
    }
    parts.extend(carried(
        joinery.bench(1.25, 2),
        [-2.05, FLOOR, FAR - 0.30],
        id_quat(),
        1.0,
    ));
    // The other side wall: cloth, hats over it, a quilt by the stove.
    let to_counter = quat_y(-FRAC_PI_2);
    parts.extend(carried(
        cloth_table(&joinery),
        [-SIDE + 0.40, FLOOR, -0.35],
        to_counter,
        1.0,
    ));
    parts.extend(carried(
        hat_shelf(),
        [-SIDE + 0.03, FLOOR + 1.78, -0.35],
        to_counter,
        1.0,
    ));
    parts.extend(carried(
        quilt(0.62),
        [-SIDE + 0.06, FLOOR + 1.98, 1.72],
        to_counter,
        1.0,
    ));
    // Before the counter: crackers, and the cat on their lid, where whoever
    // comes in sees it first; a sack of flour.
    parts.extend(cat([1.55, FLOOR + 0.755, -1.13], 0.9));
    parts.extend(carried(
        cask(0.28, 0.74, Coat::Raw, Coat::Straw),
        [1.55, FLOOR, -1.15 + 0.02],
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        sack(0.20, 0.56),
        [1.16, FLOOR, 2.45],
        quat_y(0.6),
        1.0,
    ));
    parts.extend(show(
        2.15,
        [
            (0.10, 2.0, Ware::Hat),
            (-0.16, 2.0, Ware::Jar([0.14, 0.20])),
        ],
    ));
    parts.extend(show(
        -2.15,
        [
            (0.10, 2.0, Ware::Jar([0.21, 0.36])),
            (-0.16, 1.9, Ware::Kettle),
        ],
    ));
    parts.extend(hanging());
    parts.extend(shop_lamp(
        [-0.45, CEILING, 0.05],
        0.82,
        2.5,
        Coat::Turquoise,
    ));
    parts.extend(shop_lamp([1.82, CEILING, 0.95], 0.80, 2.2, Coat::Sage));
    burning(parts)
}

fn build_tree() -> Generator {
    let mut root = footing(7.9, 7.9, [0.0, -0.20], 6.0);
    attach(&mut root, footing(4.2, 1.70, [1.0, BACK + 0.80], 6.0));
    let mut house = raised(RULES, LOT, 5);
    house.transform.translation.0[2] += (FRONT + BACK) / 2.0;
    attach(&mut root, house);
    let mut small = golden_boot([0.10, 5.18, FRONT - 0.20], 1.75);
    small.push(slab(
        [1.70, 0.12, 0.62],
        [0.0, 5.10, FRONT - 0.14],
        Coat::Oxblood,
    ));
    small.extend(shop());
    small.extend(goods());
    small.extend(back());
    // The washtub and the rope on the wall between door and windows.
    small.extend(lasso([-0.96, FLOOR + 1.95, FRONT - 0.05], 0.16));
    small.push(tipped(
        cut_round(
            &[
                (0.0, 0.0),
                (0.15, 0.0),
                (0.17, 0.10),
                (0.15, 0.10),
                (0.13, 0.02),
                (0.0, 0.02),
            ],
            16,
            [0.96, FLOOR + 1.75, FRONT - 0.02],
            Coat::Zinc,
        ),
        quat_x(-FRAC_PI_2),
    ));
    // A steaming cup on a board under the porch, and the lamp by it.
    let sign = [0.0, 2.98, FRONT - 1.30];
    small.push(slab([0.86, 0.60, 0.05], sign, Coat::Cream));
    small.push(slab(
        [0.96, 0.70, 0.03],
        plus(sign, [0.0, 0.0, 0.02]),
        Coat::Oxblood,
    ));
    small.extend(Picture::Cup.of(
        [0.48, 0.46],
        plus(sign, [0.0, -0.23, -0.045]),
        Coat::Oxblood,
    ));
    for e in [-1.0, 1.0] {
        let x = e * 0.34;
        small.push(rod(
            [x, 3.28, sign[2]],
            [x, 3.44, sign[2]],
            [0.012; 2],
            Coat::Iron,
        ));
    }
    small.extend(lantern([1.15, 3.44, FRONT - 1.0], 0.50, Some(2.5)));
    small.extend(carried(
        barrel_cactus(0.24),
        [3.95, 0.0, -1.0],
        id_quat(),
        1.0,
    ));
    small.extend(carried(
        tuft(0.30, 5),
        [-4.05, 0.0, 1.9],
        quat_y(PI / 3.0),
        1.0,
    ));
    // The steps before the way in, over the one the walk has for the street's
    // other houses.
    small.extend(carried(
        stoop(FLOOR, 2.3, Coat::Silver),
        [0.0, 0.0, FRONT - WALK],
        id_quat(),
        1.0,
    ));
    attach(&mut root, door());
    for part in bind_tight(massed(small)) {
        attach(&mut root, part);
    }
    root
}
