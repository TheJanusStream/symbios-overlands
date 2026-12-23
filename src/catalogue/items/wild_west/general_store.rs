//! General store - everything a claim needs, behind a mustard front with a
//! scalloped crown. A boot as tall as a man, gilt all over, stands on the
//! ledge over the porch, so nobody has to read. Two show windows look into
//! the shelves: hats and bolts of cloth in one, jars and tins in the other,
//! a lamp between them.
//!
//! On the boardwalk stands what keeps outdoors - apples, sacks, washtubs,
//! brooms - and a game of checkers on a barrel that two kegs sit round. The
//! back is raw boards with a lean-to and the next delivery.
//!
//! The house is one grammar (`general_store.cga`) over the street's shared
//! rules.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, bind, carried, cut_round, drum, firm, footing, id_quat, jitter, plus, quat_mul, quat_x,
    quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::desert::{barrel_cactus, tuft};
use super::joinery::{Wheel, cask, crate_box, lantern, lasso, pail, rod, sack};
use super::signs::{Picture, golden_boot};
use super::street_boomtown::{boomtown_rules, raised};

/// The house, wall to wall; where its front stands, and its back.
const LOT: [f32; 2] = [7.4, 6.0];
const FRONT: f32 = -2.3;
const BACK: f32 = FRONT + LOT[1];
/// The boardwalk's top.
const FLOOR: f32 = 0.5;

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
        "Store behind a scalloped front under a great gilt boot: full show windows, and checkers on a barrel."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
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
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// What one shelf carries: its coats by turns, how wide and how tall each
/// thing is, and whether it is round.
type Ware = (&'static [Coat], f32, f32, bool);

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

/// A show window's inside, its middle at `x`: a floor, a back of dark
/// boards with two shelves, and the wares on all three.
fn show(x: f32, wares: [Ware; 3], salt: usize) -> Vec<Generator> {
    let back = FRONT + 1.35;
    let mut parts = vec![
        slab([2.30, 0.10, 1.10], [x, 1.02, FRONT + 0.84], Coat::Walnut),
        slab([2.28, 2.40, 0.06], [x, 2.15, back + 0.03], Coat::Walnut),
    ];
    for (k, (coats, wide, tall, turned)) in wares.into_iter().enumerate() {
        let y = [1.07, 1.76, 2.38][k];
        let z = back - [0.42, 0.17, 0.15][k];
        if k > 0 {
            parts.push(slab(
                [2.24, 0.05, 0.34],
                [x, y - 0.025, back - 0.16],
                Coat::Raw,
            ));
        }
        let count = (2.05 / (wide * 1.22)) as usize;
        for i in 0..count {
            let on = 2.05 * ((i as f32 + 0.5) / count as f32 - 0.5);
            let high = tall * (1.0 + 0.16 * jitter(i, salt + k));
            let coat = coats[(i * 2 + salt) % coats.len()];
            let foot = [x + on, y, z];
            if turned {
                let half = wide / 2.0;
                parts.push(rod(
                    foot,
                    plus(foot, [0.0, high * 0.80, 0.0]),
                    [half; 2],
                    coat,
                ));
                parts.push(rod(
                    plus(foot, [0.0, high * 0.78, 0.0]),
                    plus(foot, [0.0, high, 0.0]),
                    [half * 0.80, half * 0.60],
                    Coat::Brass,
                ));
            } else {
                parts.push(slab(
                    [wide, high, 0.20],
                    plus(foot, [0.0, high / 2.0, 0.0]),
                    coat,
                ));
                parts.push(slab(
                    [wide * 0.66, high * 0.40, 0.21],
                    plus(foot, [0.0, high * 0.52, -0.01]),
                    Coat::White,
                ));
            }
        }
    }
    parts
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
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            cask(0.19, 0.46, Coat::Silver, Coat::Raw),
            [e * 0.66, 0.0, 0.05 * e],
            id_quat(),
            1.0,
        ));
    }
    carried(bind(parts), at, quat_y(0.25), 1.0)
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
    small.extend(show(
        2.14,
        [
            (&CLOTH, 0.19, 0.46, true),
            (&TINS, 0.30, 0.30, false),
            (&TINS, 0.22, 0.26, false),
        ],
        1,
    ));
    small.extend(show(
        -2.14,
        [
            (&TINS, 0.34, 0.40, false),
            (&SWEETS, 0.20, 0.34, true),
            (&SWEETS, 0.17, 0.30, true),
        ],
        2,
    ));
    for (x, coat) in [
        (1.45, Coat::Walnut),
        (2.10, Coat::Cream),
        (2.75, Coat::Oxblood),
    ] {
        small.extend(hat([x, 1.07, FRONT + 0.52], coat));
    }
    // A coffee mill and a tea pot before the tins.
    for (x, coat) in [
        (-1.5, Coat::Oxblood),
        (-2.1, Coat::Turquoise),
        (-2.7, Coat::Brass),
    ] {
        let on = |y: f32| [x, 1.07 + y, FRONT + 0.52];
        small.push(rod(on(0.0), on(0.16), [0.12, 0.10], coat));
        small.push(rod(on(0.16), on(0.25), [0.10, 0.03], coat));
        small.push(rod(
            on(0.08),
            plus(on(0.20), [-0.20, 0.0, 0.0]),
            [0.028, 0.018],
            coat,
        ));
    }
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
    let sign = [0.0, 2.72, FRONT - 1.30];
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
            [x, 3.02, sign[2]],
            [x, 3.30, sign[2]],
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
    small.push(firm(slab(
        [2.24, 0.22, 0.40],
        [0.0, 0.11, FRONT - 2.07],
        Coat::Silver,
    )));
    for part in bind(small) {
        attach(&mut root, part);
    }
    root
}
