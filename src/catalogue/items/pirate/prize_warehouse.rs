//! Prize warehouse - a pirate secondary that can lead a settlement. Washed
//! coral arches below, bleached planks above, and for a roof the whole hull
//! of a prize turned over: her copper bottom is the ridge, her blue sides
//! the eaves, her bow the hood over the hoist. A bale hangs from it, and the
//! sun looks out under the stem.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, battered, carried, firm, footing, nest, quat_x, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::{bale, cask, chest, crate_box, palm, sack};
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, TEAL};
use super::figures::{Mark, parrot, scroll, sun};
use super::hull::Hull;
use super::port::{arch, door, pot, quay, room_light, window};
use super::rig::{bound, coil, hanging_lantern, pennant, pulley, rod, rope, spar};
use super::{PORT_BAND, fx};

pub struct PrizeWarehouse;

impl CatalogueEntry for PrizeWarehouse {
    fn slug(&self) -> &'static str {
        "prize_warehouse"
    }
    fn name(&self) -> &'static str {
        "Prize Warehouse"
    }
    fn description(&self) -> &'static str {
        "Coral arches under a ship's upturned hull, a bale on the hoist beneath her bow, goods in the door."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const QUAY: f32 = 0.36;
/// The house: half its width, its front and back, the head of its stone
/// storey and of its planks.
const HALF: f32 = 3.85;
const FRONT: f32 = -3.2;
const BACK: f32 = 3.9;
const STONE: f32 = 3.45;
const EAVES: f32 = 5.75;
/// The cart door: its middle, half its width, where its arch springs.
const CART: [f32; 3] = [1.55, 1.15, 1.75];

/// The roof: a prize's hull, her stem to the front.
const HULL: Hull = Hull {
    fore: 5.7,
    aft: 4.9,
    beam: 4.50,
    depth: 2.75,
    sheer: [0.30, 0.25],
    rocker: [0.75, 0.25],
    rake: 0.30,
    transom: 0.86,
    bilge: 1.36,
    strakes: 9,
    over: true,
};

/// Her parts, her stem to the front, on the house.
fn aloft(parts: Vec<Generator>) -> Vec<Generator> {
    carried(parts, [0.0, EAVES, 0.0], quat_y(FRAC_PI_2), 1.0)
}

fn roof() -> Vec<Generator> {
    let copper = [Coat::Plain(Hue::Copper), Coat::Plain(Hue::Patina)];
    let blue = [BLUE, Coat::Plain(Hue::Sky)];
    let coats = [
        copper, copper, copper, copper, copper, copper, [CREAM; 2], blue, blue, blue, blue,
    ];
    let mut parts = HULL.laid(coats.len(), [-1.0, 1.0], &coats);
    parts.push(HULL.core(OAK));
    parts.extend(HULL.wale(0.60, 0.105, [-1.0, 0.985], Coat::Gold));
    parts.extend(HULL.wale(1.0, 0.115, [-1.01, 0.99], RED));
    parts.extend(HULL.quarters(0.11, RED));
    parts.push(HULL.keelson(0.15, 0.10, OAK));
    parts.extend(HULL.board(0.20, &[copper[0], copper[1], CREAM, BLUE, blue[1]]));
    // The gable under the bow, and the sun on her stem.
    parts.extend(HULL.bulkhead(0.52, 0.16, 6, &[RED, Coat::Plain(Hue::Yellow)]));
    let mut parts = aloft(parts);
    let [x, y, _] = HULL.skin(1.0, 0.62, 1.0);
    parts.extend(carried(
        sun([0.0; 3], 0.62, 14),
        [0.0, EAVES + y, -x - 0.30],
        quat_x(0.30),
        1.0,
    ));
    parts
}

/// The stone storey: an arched cart door that stands open, an office door,
/// arched blind bays along the sides.
fn stone_storey() -> Vec<Generator> {
    let [cx, half, spring] = CART;
    let deep = BACK - FRONT;
    let mid = (STONE + QUAY) / 2.0;
    let tall = STONE - QUAY + 0.08;
    let mut parts = Vec::new();
    let left = cx - half;
    let right = cx + half;
    for (from, to) in [(-HALF, left), (right, HALF)] {
        parts.push(firm(slab(
            [to - from, tall, 0.44],
            [(from + to) / 2.0, mid, FRONT + 0.22],
            Coat::White,
        )));
    }
    let over = QUAY + spring + half;
    parts.push(firm(slab(
        [2.0 * half + 0.02, STONE - over + 0.12, 0.42],
        [cx, (STONE + over) / 2.0 - 0.02, FRONT + 0.225],
        Coat::White,
    )));
    // The haunches of the arch, stepped behind its stones.
    for e in [-1.0, 1.0] {
        for (up, wide) in [(0.86, 0.50), (0.62, 0.26), (0.34, 0.10)] {
            parts.push(slab(
                [wide * half + 0.10, 0.30 * half + 0.02, 0.40],
                [
                    cx + e * (half - wide * half / 2.0 + 0.04),
                    QUAY + spring + up * half,
                    FRONT + 0.23,
                ],
                Coat::Plain(Hue::Cream),
            ));
        }
        parts.push(slab(
            [0.30, spring, 0.56],
            [cx + e * (half + 0.10), QUAY + spring / 2.0, FRONT + 0.20],
            Coat::Plain(Hue::Pink),
        ));
        parts.push(firm(slab(
            [0.42, tall - 0.01, deep - 0.42],
            [e * (HALF - 0.22), mid, (FRONT + BACK) / 2.0 + 0.2],
            Coat::White,
        )));
        // A door leaf thrown back against the wall.
        parts.push(firm(slab(
            [0.09, 2.45, 1.05],
            [cx + e * (half + 0.17), QUAY + 1.22, FRONT - 0.56],
            TEAL,
        )));
        for y in [0.55, 1.25, 1.95] {
            parts.push(slab(
                [0.13, 0.08, 0.98],
                [cx + e * (half + 0.17), QUAY + y, FRONT - 0.56],
                Coat::Iron,
            ));
        }
        // Buttresses down the sides, a shuttered window between them.
        for z in [-2.6, 0.35, 3.3] {
            parts.push(firm(battered(
                [0.66, 2.75, 0.62],
                [e * (HALF + 0.14), QUAY - 0.02, z],
                [0.35, 0.20],
                0.05,
                Coat::Coral,
            )));
        }
        let out = if e > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        for z in [-1.12, 1.82] {
            parts.extend(window(
                [e * (HALF - 0.01), QUAY + 1.75, z],
                out,
                [0.90, 1.05],
                Some(TEAL),
            ));
        }
    }
    parts.extend(arch(
        [cx, QUAY + spring, FRONT + 0.16],
        half,
        [0.36, 0.60],
        [Coat::Plain(Hue::Pink), CREAM],
    ));
    parts.push(firm(slab(
        [2.0 * HALF - 0.5, tall - 0.02, 0.42],
        [0.0, mid, BACK - 0.23],
        Coat::White,
    )));
    // The office: a door, a lamp, a small window over it.
    parts.extend(door([-2.05, QUAY, FRONT - 0.01], 0.0, [1.0, 2.05], TEAL));
    parts.extend(door([1.4, QUAY, BACK - 0.03], PI, [1.5, 2.25], TEAL));
    parts.extend(window(
        [-1.7, QUAY + 1.75, BACK - 0.03],
        PI,
        [1.0, 1.05],
        Some(TEAL),
    ));
    // The store itself, lit from within: goods to the back wall.
    parts.push(slab(
        [6.6, 2.8, 0.06],
        [0.0, QUAY + 1.45, BACK - 0.46],
        room_light(),
    ));
    parts
}

/// The planked storey, jettied out over the stone on a row of beam ends.
fn planked_storey() -> Vec<Generator> {
    let wide = 2.0 * HALF + 0.36;
    let deep = BACK - FRONT + 0.36;
    let mid = (FRONT + BACK) / 2.0;
    let mut parts = vec![firm(slab(
        [wide, EAVES - STONE + 0.06, deep],
        [0.0, (EAVES + STONE) / 2.0 + 0.01, mid],
        Coat::Upright(Hue::Sun, 0.19),
    ))];
    for (y, high, over) in [(STONE + 0.05, 0.20, 0.10), (EAVES - 0.09, 0.16, 0.08)] {
        for e in [-1.0, 1.0] {
            parts.push(slab(
                [wide + over - 0.02, high, 0.14],
                [0.0, y, mid + e * (deep / 2.0 - 0.02)],
                BLUE,
            ));
            parts.push(slab(
                [0.14, high - 0.01, deep + over - 0.02],
                [e * (wide / 2.0 - 0.02), y, mid],
                BLUE,
            ));
        }
    }
    for i in 0..9 {
        let x = -HALF + 0.12 + (2.0 * HALF - 0.24) * i as f32 / 8.0;
        for z in [FRONT - 0.18, BACK + 0.18] {
            parts.push(slab([0.17, 0.19, 0.24], [x, STONE - 0.13, z], OAK));
        }
    }
    for e in [-1.0, 1.0] {
        for z in [FRONT - 0.18, BACK + 0.18] {
            parts.push(slab(
                [0.27, EAVES - STONE - 0.2, 0.27],
                [
                    e * (wide / 2.0 - 0.07),
                    (EAVES + STONE) / 2.0,
                    z - 0.06 * z.signum(),
                ],
                CREAM,
            ));
        }
        let out = if e > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        for z in [-1.7, 0.35, 2.4] {
            parts.extend(window(
                [e * (wide / 2.0), 4.65, z],
                out,
                [0.80, 1.05],
                Some(TEAL),
            ));
        }
        parts.extend(window(
            [e * 2.55, 4.65, FRONT - 0.18],
            0.0,
            [0.84, 1.05],
            Some(TEAL),
        ));
        parts.extend(window(
            [e * 2.1, 4.65, BACK + 0.18],
            PI,
            [0.90, 1.05],
            Some(TEAL),
        ));
    }
    // The loading door, open on lamplight, a sill to land a bale on.
    parts.push(slab(
        [1.50, 1.80, 0.06],
        [0.0, 4.72, FRONT - 0.185],
        room_light(),
    ));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.16, 1.92, 0.18],
            [e * 0.80, 4.72, FRONT - 0.20],
            CREAM,
        ));
        parts.push(slab(
            [0.07, 1.76, 0.74],
            [e * 0.93, 4.70, FRONT - 0.52],
            TEAL,
        ));
    }
    parts.push(slab([1.9, 0.20, 0.22], [0.0, 5.66, FRONT - 0.22], CREAM));
    parts.push(slab([1.9, 0.14, 0.60], [0.0, 3.78, FRONT - 0.40], OAK));
    parts
}

/// The hoist under the bow and the bale it carries.
fn hoist() -> Vec<Generator> {
    let y = EAVES + 0.30;
    let end = [0.0, y + 0.18, FRONT - 2.35];
    let mut parts = vec![spar([0.0, y, FRONT + 0.4], end, [0.13, 0.10], OAK)];
    let hang = [0.0, y - 0.18, FRONT - 1.75];
    parts.push(rod(
        [0.0, y + 0.02, hang[2]],
        [0.0, hang[1], hang[2]],
        0.05,
        Coat::Iron,
    ));
    parts.extend(pulley([0.0, hang[1] - 0.18, hang[2]], 0.42));
    let load = [0.0, 2.55, hang[2]];
    for x in [-0.05, 0.05] {
        parts.push(rope(
            [x, hang[1] - 0.2, hang[2]],
            [x, load[1] + 1.38, hang[2]],
            0.020,
        ));
    }
    for x in [-0.44, 0.44] {
        parts.push(rope(
            [0.0, load[1] + 1.40, load[2]],
            [x, load[1] + 0.72, load[2]],
            0.022,
        ));
    }
    parts.extend(bale(load, [1.15, 0.78, 0.80], Coat::Dyed(Hue::Red)));
    parts.push(rope(
        [0.05, hang[1] - 0.2, hang[2]],
        [-0.95, QUAY + 0.95, FRONT - 0.02],
        0.018,
    ));
    parts
}

fn build_tree() -> Generator {
    let (root, paving) = quay([9.8, 10.4], QUAY);
    let mut parts = vec![paving];
    parts.extend(stone_storey());
    parts.extend(planked_storey());
    parts.extend(roof());
    parts.extend(hoist());
    for e in [-1.0, 1.0] {
        parts.push(scroll(
            [e * 1.62, 5.28, FRONT - 0.21],
            [0.26, 0.060],
            if e > 0.0 { PI } else { 0.0 },
            e * 1.3,
            Coat::Gold,
        ));
    }
    // A pennant on her keel, over the door.
    let keel = HULL.skin(3.4 / (HULL.fore * (1.0 - HULL.rake)), 0.0, 1.0);
    parts.push(pennant([0.0, EAVES + keel[1] + 0.27, -3.4], 1.9, RED));
    // Goods: seen through the arch, and out on the quay.
    parts.extend(crate_box(
        [1.0, QUAY, 1.2],
        [1.2, 1.0, 1.0],
        0.12,
        Hue::Blue,
    ));
    parts.extend(crate_box(
        [2.4, QUAY, 0.9],
        [1.0, 0.8, 0.9],
        -0.15,
        Hue::Sun,
    ));
    parts.extend(cask([1.9, QUAY, -0.7], [0.36, 0.90], Hue::Sun, Coat::Brass));
    parts.extend(crate_box(
        [-3.55, QUAY, -4.15],
        [1.05, 0.82, 0.86],
        0.18,
        Hue::Sun,
    ));
    parts.extend(crate_box(
        [-3.62, QUAY + 0.81, -4.12],
        [0.78, 0.60, 0.66],
        -0.12,
        Hue::Blue,
    ));
    parts.extend(cask(
        [-2.45, QUAY, -4.35],
        [0.35, 0.88],
        Hue::Red,
        Coat::Brass,
    ));
    parts.extend(sack([3.55, QUAY - 0.01, -3.75], 1.1, Coat::Canvas));
    parts.extend(sack([4.10, QUAY - 0.01, -3.95], 1.0, Coat::Canvas));
    parts.extend(chest([4.05, QUAY - 0.005, -4.57], 0.35, 0.85));
    parts.extend(coil([-0.95, QUAY, -4.55], 0.34, 4));
    parts.extend(pot([-1.05, QUAY - 0.01, FRONT - 0.35], 0.24));
    parts.extend(parrot(
        Mark::yawed([-3.5, QUAY + 1.44, -4.12], 0.4, 0.9),
        false,
    ));
    parts.extend(cask(
        [-2.9, QUAY, BACK + 0.62],
        [0.36, 0.90],
        Hue::Sun,
        Coat::Brass,
    ));
    parts.extend(crate_box(
        [-3.75, QUAY, BACK + 0.62],
        [0.90, 0.72, 0.80],
        0.1,
        Hue::Red,
    ));
    parts.extend(palm([4.35, QUAY - 0.1, BACK + 0.50], 5.2, [0.75, 0.55]));
    let (iron, end) = super::rig::bracket([-3.05, QUAY + 2.62, FRONT], 0.55);
    parts.extend(iron);
    parts.extend(hanging_lantern(end, 0.50, 0.05, Some(2.0)));
    let mut root = nest(root, bound(parts));
    attach(&mut root, footing(9.4, 10.0, [0.0, 0.0], 8.0));
    root.audio = fx::rigging_creak();
    root
}
