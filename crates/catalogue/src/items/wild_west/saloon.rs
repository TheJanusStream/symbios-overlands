//! Saloon - the boomtown's landmark and the kit's lit hero, for this is a
//! town that is all front. A turquoise false front two storeys high wears a
//! sunburst with a golden bull before it; a roofed gallery on turned posts
//! runs over the boardwalk, hung with bunting; a bull swings on an iron arm
//! from the gallery's corner post, clear of its rail.
//!
//! The doors swing open for who comes, and one walks in (#2174): a bar with
//! a brass rail, somebody behind it and a gilt back-bar, card tables to sit
//! down at, a piano, a wagon wheel of lamps that burns by day as well.
//! Behind the front it is honest raw boards, a stair to the upper door,
//! barrels and empties.
//!
//! The house is one grammar (`saloon.cga`) over the street's shared rules;
//! what is lit, what moves and what stands about is built here.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::indoors::{OVER, burning, joists, keeper, low_stoop};
use crate::items::util::{
    attach, bind, boss, carried, cushion, drum, firm, footing, id_quat, plus, quat_mul, quat_x,
    quat_y, quat_z, seat, slab, tipped, turning, turns, windblown, wobbling,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit};
use crate::pds::{Fp, Generator, SpinTerm};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::desert::{prickly_pear, tuft};
use super::fx;
use super::joinery::{Wheel, arm, cask, crate_box, lantern, rod, rods};
use super::signs::{Picture, arc, cutout, golden_bull, mirrored, star};
use super::street_boomtown::{boomtown_rules, raised};

/// The house, wall to wall; where its front stands, and its back.
const LOT: [f32; 2] = [9.2, 6.4];
const FRONT: f32 = -2.4;
const BACK: f32 = FRONT + LOT[1];
/// The boardwalk's top and the barroom's floor, the gallery's floor.
const FLOOR: f32 = 0.5;
/// How far the boardwalk reaches out from the front, as the street's grammar
/// lays it.
const WALK: f32 = 1.89;
const UPPER: f32 = 3.8;
/// The line of the porch posts.
const POSTS: f32 = FRONT - 1.66;

/// The under edge of the board that closes the gallery's eave.
const EAVE: f32 = 6.1;

/// The glass of the lanterns and of the windows' stars.
const RUBY: [f32; 3] = [0.620, 0.050, 0.040];
const AMBER: [f32; 3] = [0.950, 0.520, 0.120];
const SEA: [f32; 3] = [0.040, 0.360, 0.420];

/// The underside of the barroom's ceiling, and where its side walls stand.
const CEILING: f32 = UPPER - 0.12;
const SIDE: f32 = LOT[0] / 2.0 - 0.30;

/// How far a leaf of the doors turns into the room (degrees), and from how
/// near somebody opens it (m): they stand on a boardwalk people pass along.
const PUSHED: f32 = 84.0;
const NEAR_M: f32 = 1.9;

/// The middles of the barroom's windows.
const WINDOWS: [f32; 4] = [-3.4875, -1.8625, 1.8625, 3.4875];

const RULES: &str = boomtown_rules!("street_front.cga", "saloon.cga");

pub struct Saloon;

impl CatalogueEntry for Saloon {
    fn slug(&self) -> &'static str {
        "saloon"
    }
    fn name(&self) -> &'static str {
        "Saloon"
    }
    fn description(&self) -> &'static str {
        "Saloon behind a sunburst front with a golden bull: a gallery, batwing doors, and a barroom one may walk into."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 11.0,
            min_spawn_dist: 52.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One leaf of the swinging doors, hinged at `side` of the way in: five
/// slats in a frame that sweeps up to its hinge. It goes into the room for
/// who comes, and never hangs quite still.
fn batwing(side: f32) -> Generator {
    let hinge = [side * 0.70, 1.62, FRONT + 0.14];
    let on = |x: f32, y: f32| plus(hinge, [-side * x, y, 0.0]);
    let coat = Coat::Oxblood;
    let mut parts = vec![
        slab([0.075, 1.16, 0.045], on(0.045, 0.02), coat),
        slab([0.075, 0.96, 0.045], on(0.625, -0.08), coat),
        slab([0.52, 0.11, 0.040], on(0.335, -0.505), coat),
        slab([0.52, 0.08, 0.040], on(0.335, 0.03), coat),
        slab([0.50, 0.40, 0.020], on(0.335, -0.23), Coat::Cream),
    ];
    for i in 0..4 {
        parts.push(tipped(
            slab(
                [0.51, 0.075, 0.016],
                on(0.335, 0.11 + 0.075 * i as f32),
                coat,
            ),
            quat_x(0.6),
        ));
    }
    // The sweep over the slats, as a sheet on either face.
    let sweep = [
        [0.0, 0.70],
        [0.10, 0.66],
        [0.24, 0.52],
        [0.40, 0.44],
        [0.55, 0.46],
        [0.665, 0.42],
        [0.665, 0.35],
        [0.0, 0.35],
    ];
    let mut sweep = sweep.map(|[x, y]| [side * x, y]).to_vec();
    if side < 0.0 {
        sweep.reverse();
    }
    for z in [-0.024, 0.024] {
        parts.push(cutout(&sweep, plus(hinge, [0.0, 0.0, z]), coat));
    }
    parts.push(cutout(
        &star(0.13),
        plus(on(0.335, -0.23), [0.0, 0.0, -0.022]),
        Coat::Gilt,
    ));
    let pin = drum(0.022, 1.15, 8, plus(hinge, [0.0, 0.025, 0.0]), Coat::Brass);
    let pushed = SpinTerm::Opens {
        turn: Fp(side * PUSHED),
        near: Fp(NEAR_M),
    };
    let mut leaf = turning(pin, [0.0, 1.0, 0.0], pushed, bind_tight(parts));
    if let Some(spin) = &mut leaf.spin {
        spin.terms.push(wobbling(4.0, 2.6));
    }
    leaf
}

/// Bottles in a row on X from `from`, each `step` on.
pub(super) fn bottles(from: [f32; 3], count: usize, step: f32) -> Vec<Generator> {
    const GLASS: [Coat; 5] = [
        Coat::Bottle([0.050, 0.200, 0.080]),
        Coat::Bottle([0.420, 0.160, 0.030]),
        Coat::Bottle([0.040, 0.120, 0.260]),
        Coat::Bottle([0.300, 0.030, 0.030]),
        Coat::Bottle([0.550, 0.480, 0.330]),
    ];
    (0..count)
        .flat_map(|i| {
            let at = plus(from, [step * i as f32, 0.0, 0.0]);
            let tall = if i % 3 == 1 { 0.20 } else { 0.16 };
            let coat = GLASS[(i * 3 + count) % 5];
            [
                rod(at, plus(at, [0.0, tall, 0.0]), [0.048, 0.044], coat),
                rod(
                    plus(at, [0.0, tall, 0.0]),
                    plus(at, [0.0, tall + 0.13, 0.0]),
                    [0.034, 0.015],
                    coat,
                ),
            ]
        })
        .collect()
}

/// The bar and what stands behind it.
fn bar() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [4.80, 1.04, 0.56],
            [-0.9, FLOOR + 0.52, 1.95],
            Coat::Walnut,
        )),
        firm(slab(
            [5.00, 0.07, 0.76],
            [-0.9, FLOOR + 1.07, 1.92],
            Coat::Saddle,
        )),
        firm(slab(
            [4.90, 0.95, 0.42],
            [-0.9, FLOOR + 0.475, 3.46],
            Coat::Walnut,
        )),
    ];
    let mut small = Vec::new();
    for i in 0..6 {
        let x = -2.90 + 0.80 * i as f32;
        small.push(slab(
            [0.66, 0.70, 0.04],
            [x, FLOOR + 0.54, 1.66],
            Coat::Oxblood,
        ));
        small.push(slab(
            [0.48, 0.52, 0.04],
            [x, FLOOR + 0.54, 1.645],
            Coat::Turquoise,
        ));
    }
    // The foot rail, its feet, and two spittoons.
    small.push(rod(
        [-3.30, FLOOR + 0.20, 1.46],
        [1.50, FLOOR + 0.20, 1.46],
        [0.026; 2],
        Coat::Brass,
    ));
    for x in [-3.2, -1.65, -0.15, 1.4] {
        small.push(rod(
            [x, FLOOR + 0.20, 1.46],
            [x, FLOOR + 0.20, 1.70],
            [0.018; 2],
            Coat::Brass,
        ));
    }
    for x in [-2.4, 0.7] {
        let on = |y: f32| [x, FLOOR + y, 1.28];
        small.push(rod(on(0.0), on(0.12), [0.10, 0.075], Coat::Brass));
        small.push(rod(on(0.12), on(0.19), [0.06, 0.13], Coat::Brass));
    }
    // Glasses on the bar, a tap.
    for (i, x) in [-2.6, -1.2, -1.05, 0.3, 1.1].into_iter().enumerate() {
        let on = |y: f32| [x, FLOOR + 1.105 + y, 1.78 + 0.05 * (i % 3) as f32];
        small.push(rod(on(0.0), on(0.13), [0.040, 0.045], Coat::Yellow));
        small.push(rod(on(0.13), on(0.165), [0.047; 2], Coat::Cream));
    }
    // The back-bar: a mirror in gilt between columns, shelves either side.
    let z = 3.62;
    small.push(slab(
        [4.88, 2.12, 0.10],
        [-0.9, FLOOR + 1.95, z - 0.005],
        Coat::Walnut,
    ));
    small.push(slab(
        [5.10, 0.20, 0.34],
        [-0.9, FLOOR + 2.95, z - 0.08],
        Coat::Oxblood,
    ));
    small.push(slab(
        [2.02, 1.42, 0.05],
        [-0.9, FLOOR + 1.85, z - 0.06],
        Coat::Gilt,
    ));
    small.push(slab(
        [1.84, 1.24, 0.05],
        [-0.9, FLOOR + 1.85, z - 0.075],
        Coat::Steel,
    ));
    small.push(cutout(
        &arc([0.0, 0.50], [0.0, PI], 14),
        [-0.9, FLOOR + 2.56, z - 0.115],
        Coat::Gilt,
    ));
    for x in [-3.24, -2.04, 0.24, 1.44] {
        small.push(rod(
            [x, FLOOR + 0.95, z - 0.14],
            [x, FLOOR + 2.85, z - 0.14],
            [0.060, 0.050],
            Coat::Mustard,
        ));
    }
    // Behind the bottles the wall is of amber glass with a lamp at its back:
    // at night they stand dark before the light, and it fills the windows.
    for x in [-2.64, 0.84] {
        small.push(slab(
            [1.10, 1.44, 0.05],
            [x, FLOOR + 1.90, z - 0.045],
            Coat::Candlelit,
        ));
        for (k, y) in [1.25, 1.72, 2.19].into_iter().enumerate() {
            small.push(slab(
                [1.10, 0.04, 0.24],
                [x, FLOOR + y, z - 0.15],
                Coat::Mustard,
            ));
            small.extend(bottles(
                [x - 0.42, FLOOR + y + 0.02, z - 0.16],
                6 - k % 2,
                0.165,
            ));
        }
    }
    small.extend(bottles([-1.6, FLOOR + 0.95, 3.38], 8, 0.19));
    // Three stools to sit up at it.
    for x in [-1.75, -0.85, 0.05] {
        small.extend(carried(stool(), [x, FLOOR, 1.02], quat_y(PI), 1.0));
    }
    parts.extend(small);
    parts
}

/// A bar stool with a brass ring for the feet, looking to the front.
fn stool() -> Vec<Generator> {
    let post =
        |from: f32, to: f32, r: [f32; 2], coat| rod([0.0, from, 0.0], [0.0, to, 0.0], r, coat);
    vec![
        firm(drum(0.18, 0.07, 14, [0.0, 0.705, 0.0], Coat::Leather)),
        post(0.05, 0.67, [0.040, 0.035], Coat::Walnut),
        post(0.0, 0.06, [0.20, 0.07], Coat::Walnut),
        drum(0.155, 0.025, 14, [0.0, 0.27, 0.0], Coat::Brass),
        seat([0.0, 0.74, 0.0], 1),
    ]
}

/// A card table with its chairs, a hand half played.
fn table(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(drum(0.56, 0.05, 20, [0.0, 0.76, 0.0], Coat::Walnut)),
        drum(0.49, 0.01, 20, [0.0, 0.79, 0.0], Coat::Sage),
        rod(
            [0.0, 0.05, 0.0],
            [0.0, 0.74, 0.0],
            [0.060, 0.050],
            Coat::Walnut,
        ),
        rod(
            [0.0, 0.0, 0.0],
            [0.0, 0.07, 0.0],
            [0.28, 0.10],
            Coat::Walnut,
        ),
        rod(
            [0.10, 0.79, 0.14],
            [0.10, 0.95, 0.14],
            [0.040; 2],
            Coat::Bottle([0.420, 0.160, 0.030]),
        ),
        rod(
            [0.10, 0.95, 0.14],
            [0.10, 1.06, 0.14],
            [0.030, 0.014],
            Coat::Bottle([0.420, 0.160, 0.030]),
        ),
    ];
    for (i, turn) in turns(9) {
        let out = if i % 3 == 0 { 0.12 } else { 0.34 };
        let spot = [out * turn.cos(), 0.80, out * turn.sin()];
        parts.push(tipped(
            slab([0.065, 0.008, 0.10], spot, Coat::White),
            quat_y(turn),
        ));
    }
    for (x, z, coat) in [
        (-0.20, 0.10, Coat::Red),
        (-0.26, -0.02, Coat::BlueCloth),
        (0.24, -0.10, Coat::Red),
    ] {
        parts.push(drum(0.028, 0.05, 8, [x, 0.815, z], coat));
    }
    let board = slab([0.42, 0.045, 0.40], [0.0, 0.45, 0.0], Coat::Saddle);
    let mut chair = vec![firm(board), seat([0.0, 0.4725, 0.0], 1)];
    for e in [-1.0, 1.0] {
        chair.push(rod(
            [e * 0.17, 0.0, -0.17],
            [e * 0.16, 0.44, -0.15],
            [0.020; 2],
            Coat::Walnut,
        ));
        chair.push(rod(
            [e * 0.18, 0.0, 0.20],
            [e * 0.17, 0.96, 0.21],
            [0.022; 2],
            Coat::Walnut,
        ));
    }
    for y in [0.66, 0.90] {
        chair.push(slab([0.36, 0.10, 0.025], [0.0, y, 0.205], Coat::Walnut));
    }
    let chair = bind(chair);
    for (_, turn) in turns(3) {
        let spot = [0.80 * turn.sin(), 0.0, 0.80 * turn.cos()];
        parts.extend(carried(chair.clone(), spot, quat_y(turn), 1.0));
    }
    carried(bind(parts), at, quat_y(turn), 1.0)
}

/// The piano at the wall, its lid up, and the stool of who plays it.
fn piano(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([1.42, 1.22, 0.38], [0.0, 0.61, 0.16], Coat::Walnut)),
        slab([1.50, 0.06, 0.46], [0.0, 1.25, 0.14], Coat::Saddle),
        slab([1.40, 0.08, 0.34], [0.0, 0.66, -0.18], Coat::Walnut),
        slab([1.22, 0.02, 0.17], [0.0, 0.71, -0.22], Coat::Bone),
        slab([1.18, 0.025, 0.09], [0.0, 0.72, -0.16], Coat::Dark),
        slab([0.90, 0.40, 0.03], [0.0, 0.98, -0.04], Coat::Oxblood),
        slab([0.42, 0.30, 0.02], [0.05, 0.98, -0.065], Coat::White),
        drum(0.17, 0.07, 14, [0.0, 0.48, -0.66], Coat::Oxblood),
        rod(
            [0.0, 0.0, -0.66],
            [0.0, 0.46, -0.66],
            [0.10, 0.035],
            Coat::Walnut,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(rod(
            [e * 0.66, 0.0, -0.30],
            [e * 0.66, 0.64, -0.30],
            [0.035, 0.045],
            Coat::Walnut,
        ));
        parts.push(rod(
            [e * 0.58, 1.28, 0.05],
            [e * 0.58, 1.46, 0.05],
            [0.022; 2],
            Coat::Cream,
        ));
    }
    parts.extend(carried(
        vec![seat([0.0; 3], 1)],
        [0.0, 0.515, -0.66],
        quat_y(PI),
        1.0,
    ));
    carried(bind(parts), at, quat_y(turn), 1.0)
}

/// The wagon wheel that hangs over the tables, a lamp on every other spoke;
/// one of them gives the room its light.
fn wheel_of_lamps() -> Vec<Generator> {
    let at = [0.2, 3.02, 0.35];
    let wheel = Wheel {
        radius: 0.78,
        spokes: 8,
        dish: 0.0,
        wood: Coat::Walnut,
        hub: Coat::Mustard,
    };
    let mut parts = carried(wheel.of(), at, quat_x(FRAC_PI_2), 1.0);
    let mut small = Vec::new();
    for (i, turn) in turns(4) {
        let spot = [0.70 * turn.cos(), 0.0, 0.70 * turn.sin()];
        let on = |y: f32| plus(plus(at, spot), [0.0, y, 0.0]);
        small.push(rod(on(0.03), on(0.13), [0.050, 0.065], Coat::Brass));
        let glass = boss([0.062, 0.105, 0.062], [8, 12], on(0.22), Coat::Lamp);
        parts.push(if i == 0 {
            lit(glass, Lamp::Flame { over: 2.7 })
        } else {
            glass
        });
        small.push(rod(
            on(0.0),
            [at[0], CEILING, at[2]],
            [0.010; 2],
            Coat::Iron,
        ));
    }
    parts.extend(small);
    burning(parts)
}

/// What the side walls wear: a panelling as high as a chair's back, paper
/// over it, and a picture on either.
fn papered() -> Vec<Generator> {
    let middle = (FRONT + BACK) / 2.0;
    // Their ends lie in the front's and the back's boards.
    let long = LOT[1] - 0.56;
    let mut parts = Vec::new();
    for (e, picture, size) in [
        (-1.0, Picture::Bull, [0.86, 0.72]),
        (1.0, Picture::Horseshoe, [0.44, 0.50]),
    ] {
        let x = e * SIDE;
        let on = |off: f32, y: f32| [x - e * off, FLOOR + y, middle];
        parts.push(slab([0.06, 1.0, long], on(0.03, 0.5), Coat::Oxblood));
        parts.push(slab([0.10, 0.07, long], on(0.04, 1.03), Coat::Mustard));
        let paper = CEILING - FLOOR - 1.0;
        parts.push(slab(
            [0.04, paper, long],
            on(0.02, 1.0 + paper / 2.0),
            Coat::Sage,
        ));
        parts.push(slab(
            [0.09, 0.14, long],
            on(0.04, CEILING - FLOOR - 0.07),
            Coat::Walnut,
        ));
        // Hung on the origin, looking to the front, then turned to the room.
        let mut framed = vec![
            slab([1.24, 0.98, 0.04], [0.0, 0.0, 0.0], Coat::Gilt),
            slab([1.10, 0.84, 0.04], [0.0, 0.0, -0.012], Coat::Cream),
        ];
        framed.extend(picture.of(size, [0.0, -size[1] / 2.0, -0.036], Coat::Oxblood));
        let z = if e < 0.0 { -0.2 } else { 1.45 };
        parts.extend(carried(
            framed,
            [x - e * 0.06, FLOOR + 2.10, z],
            quat_y(e * FRAC_PI_2),
            1.0,
        ));
    }
    parts
}

/// The barroom: its floor and ceiling, all that stands in it, and who keeps
/// it and who drinks there.
fn barroom() -> Vec<Generator> {
    let middle = (FRONT + BACK) / 2.0;
    let mut parts = vec![
        firm(slab(
            [LOT[0] - 0.62, 0.30, LOT[1] - 0.60],
            [0.0, FLOOR - 0.15, middle],
            Coat::Boards(0.18),
        )),
        slab(
            [LOT[0] - 0.62, 0.10, LOT[1] - 0.62],
            [0.0, CEILING + 0.05, middle],
            Coat::Cream,
        ),
    ];
    let mut small = bar();
    small.extend(papered());
    // The back door from within: panels between the posts one sees of it.
    let door = [3.05, FLOOR, BACK - 0.315];
    for (size, [x, y], coat) in [
        ([1.16, 2.22, 0.05], [0.0, 1.11], Coat::Oxblood),
        ([1.40, 0.14, 0.09], [0.0, 2.29], Coat::Cream),
        ([0.42, 0.70, 0.065], [-0.27, 1.62], Coat::Mustard),
        ([0.42, 0.70, 0.065], [0.27, 1.62], Coat::Mustard),
        ([0.96, 0.72, 0.065], [0.0, 0.62], Coat::Mustard),
    ] {
        small.push(slab(size, plus(door, [x, y, 0.0]), coat));
    }
    small.push(boss(
        [0.035; 3],
        [6, 10],
        plus(door, [-0.50, 1.10, -0.05]),
        Coat::Brass,
    ));
    small.extend(joists(
        [-3.0, -1.2, 1.2, 3.0],
        CEILING,
        [FRONT + 0.30, BACK - 0.30],
        [0.14, 0.15],
        Coat::Walnut,
    ));
    small.extend(table([-2.75, FLOOR, -0.45], 0.4));
    small.extend(table([1.55, FLOOR, 0.10], 1.3));
    small.extend(piano([3.86, FLOOR, 1.45], FRAC_PI_2));
    small.extend(wheel_of_lamps());
    small.extend(burning(lantern([-0.9, CEILING, 2.66], 0.50, Some(1.6))));
    for (at, seed) in [([-0.9, FLOOR, 2.78], 0x5A_10), ([0.2, FLOOR, 0.5], 0x5A_11)] {
        small.push(keeper(at, 1.0, ThemeArchetype::WildWest, seed));
    }
    parts.extend(small);
    parts
}

/// The bull that swings from the gallery's corner post on an iron arm: its
/// board hangs before the gallery, along the arm, and shows both ways down
/// the street.
fn swinging_bull() -> Vec<Generator> {
    let x = LOT[0] / 2.0 - 0.14;
    let y = UPPER + 2.02;
    let root = [x, y, POSTS - 0.06];
    let mut parts = arm(root, [x, y, POSTS - 1.46]);
    parts.push(boss([0.045; 3], [6, 10], [x, y, POSTS - 1.48], Coat::Gilt));
    let middle = [x, y - 0.02, POSTS - 0.80];
    let board = mirrored(&[
        [0.0, 0.52],
        [0.14, 0.45],
        [0.34, 0.43],
        [0.40, 0.33],
        [0.52, 0.30],
        [0.52, -0.22],
        [0.40, -0.30],
        [0.30, -0.42],
        [0.12, -0.44],
        [0.0, -0.53],
    ]);
    let inner: Vec<[f32; 2]> = board.iter().map(|&[x, y]| [x * 0.88, y * 0.88]).collect();
    let mut face = vec![
        cutout(&board, [0.0, -0.68, -0.022], Coat::Oxblood),
        cutout(&inner, [0.0, -0.68, -0.036], Coat::Cream),
    ];
    face.extend(Picture::Bull.of([0.74, 0.62], [0.0, -0.97, -0.052], Coat::Gilt));
    let mut hung = vec![slab([0.030, 0.66, 0.94], [0.0, -0.68, 0.0], Coat::Oxblood)];
    for e in [-1.0, 1.0] {
        hung.extend(carried(face.clone(), [0.0; 3], quat_y(e * FRAC_PI_2), 1.0));
        hung.push(rod(
            [0.0, 0.02, e * 0.36],
            [0.0, -0.37, e * 0.36],
            [0.013; 2],
            Coat::Iron,
        ));
    }
    let pin = slab([0.05, 0.03, 0.86], middle, Coat::Iron);
    parts.push(turning(
        pin,
        [0.0, 0.0, 1.0],
        windblown(9.0),
        bind(carried(hung, middle, id_quat(), 1.0)),
    ));
    parts
}

/// What hangs on the front: the golden bull before the sunburst, bunting on
/// the gallery's rail, the sign over the way in, lanterns under the gallery.
fn front() -> Vec<Generator> {
    let mut parts = golden_bull([0.0, 9.55, FRONT - 0.16], 2.5);
    let mut small = Vec::new();
    // Swags of three cloths, one to a bay.
    let swag = |x: f32, y: f32| {
        [
            (0.86, Coat::RedCloth, 0.0),
            (0.62, Coat::White, -0.014),
            (0.36, Coat::BlueCloth, -0.028),
        ]
        .map(|(r, coat, z)| {
            let half = arc([0.0, r], [PI, 2.0 * PI], 12).into_iter();
            let half: Vec<[f32; 2]> = half.map(|[a, b]| [a, b * 0.72]).collect();
            cutout(&half, [x, y, POSTS - 0.075 + z], coat)
        })
    };
    let bay = (LOT[0] - 0.28) / 3.0;
    for i in [-1.0, 0.0, 1.0] {
        small.extend(swag(i * bay, UPPER + 0.93));
        small.push(cutout(
            &star(0.13),
            [i * bay, UPPER + 0.73, POSTS - 0.118],
            Coat::Gilt,
        ));
    }
    // Under the gallery's edge, over the way in: a board with two stars and
    // a horseshoe between them.
    let hang = |x: f32, y: f32, z: f32| [x, UPPER - 0.52 + y, POSTS + 0.36 + z];
    small.push(slab([1.80, 0.50, 0.05], hang(0.0, 0.0, 0.0), Coat::Oxblood));
    small.push(slab(
        [1.66, 0.38, 0.05],
        hang(0.0, 0.0, -0.012),
        Coat::Cream,
    ));
    small.extend(Picture::Horseshoe.of([0.34, 0.32], hang(0.0, -0.16, -0.055), Coat::Gilt));
    for e in [-1.0, 1.0] {
        small.push(cutout(
            &star(0.15),
            hang(e * 0.52, -0.01, -0.055),
            Coat::Oxblood,
        ));
        small.push(rod(
            hang(e * 0.70, 0.24, 0.0),
            hang(e * 0.70, 0.34, 0.0),
            [0.014; 2],
            Coat::Iron,
        ));
    }
    // What is etched into the four windows: a star in a wreath.
    for x in WINDOWS {
        let at = [x, FLOOR + 1.78, FRONT + 0.105];
        small.push(cutout(
            &arc([0.200, 0.240], [0.0, 2.0 * PI], 20),
            at,
            Coat::Pane(AMBER),
        ));
        small.push(cutout(&star(0.16), at, Coat::Pane(AMBER)));
    }
    small.extend(festoon());
    parts.extend(small);
    parts.extend(lantern([0.0, UPPER - 0.21, FRONT - 0.62], 0.22, Some(2.6)));
    for e in [-1.0, 1.0] {
        parts.extend(lantern([e * 3.05, UPPER - 0.21, FRONT - 0.95], 0.30, None));
    }
    parts
}

/// The row of coloured lanterns under the eave, three to a bay: by night
/// they are what the street sees of the saloon first.
fn festoon() -> Vec<Generator> {
    let bay = (LOT[0] - 0.28) / 3.0;
    let mut parts = Vec::new();
    for i in 0..9 {
        let x = (i as f32 - 4.0) * bay / 3.0 * 0.94;
        let drop = [0.20, 0.13, 0.20][i % 3];
        let on = |y: f32| [x, EAVE - drop + y, POSTS];
        let tint = [RUBY, AMBER, SEA][(i + i / 3) % 3];
        parts.push(rod(on(drop + 0.02), on(0.0), [0.011; 2], Coat::Iron));
        parts.push(rod(on(0.02), on(-0.05), [0.035, 0.075], Coat::Gilt));
        parts.push(boss(
            [0.105, 0.125, 0.105],
            [8, 10],
            on(-0.15),
            Coat::Pane(tint),
        ));
        parts.push(rod(on(-0.255), on(-0.30), [0.055, 0.020], Coat::Gilt));
    }
    parts
}

/// What stands on the boardwalk: a bench, a cask with a cat on it, a cactus
/// in half a barrel.
fn walk() -> Vec<Generator> {
    let mut parts = Vec::new();
    let bench = [2.55, FLOOR, FRONT - 0.42];
    let on = |x: f32, y: f32, z: f32| plus(bench, [x, y, z]);
    for (y, z, tall, deep) in [
        (0.44, -0.10, 0.05, 0.15),
        (0.44, 0.08, 0.05, 0.15),
        (0.70, 0.22, 0.13, 0.04),
        (0.88, 0.25, 0.13, 0.04),
    ] {
        let board = slab([1.70, tall, deep], on(0.0, y, z), Coat::Mustard);
        parts.push(if y < 0.5 { firm(board) } else { board });
    }
    parts.push(seat(on(0.0, 0.465, -0.01), 3));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.06, 0.42, 0.34],
            on(e * 0.72, 0.21, 0.0),
            Coat::Oxblood,
        ));
        parts.push(tipped(
            slab([0.06, 0.60, 0.06], on(e * 0.72, 0.68, 0.24), Coat::Oxblood),
            quat_x(0.15),
        ));
    }
    let wood = Coat::Raw;
    parts.extend(carried(
        cask(0.30, 0.82, wood, Coat::Walnut),
        [-3.95, FLOOR, FRONT - 0.50],
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        cask(0.27, 0.72, Coat::Silver, Coat::Walnut),
        [-3.35, FLOOR, FRONT - 0.42],
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        cask(0.27, 0.42, wood, Coat::Dust),
        [3.95, FLOOR, FRONT - 1.20],
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        prickly_pear(0.62, Coat::Yellow),
        [3.95, FLOOR + 0.40, FRONT - 1.20],
        quat_y(0.5),
        1.0,
    ));
    parts.extend(cat([-3.95, FLOOR + 0.83, FRONT - 0.50], 0.5));
    parts
}

/// The house cat, asleep in a ring with its tail round it.
pub(super) fn cat(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let coat = Coat::Saddle;
    let mut parts = vec![
        cushion(
            [0.19, 0.085, 0.15],
            [0.9; 2],
            [8, 14],
            [0.0, 0.08, 0.0],
            coat,
        ),
        cushion(
            [0.075, 0.065, 0.07],
            [0.9; 2],
            [8, 12],
            [0.14, 0.12, -0.11],
            coat,
        ),
    ];
    for x in [0.105, 0.175] {
        parts.push(rod(
            [x, 0.165, -0.11],
            [x, 0.215, -0.105],
            [0.026, 0.010],
            coat,
        ));
    }
    parts.extend(rods(
        &[
            [-0.17, 0.05, 0.04, 0.028],
            [-0.18, 0.045, -0.10, 0.026],
            [-0.06, 0.040, -0.19, 0.024],
            [0.08, 0.040, -0.20, 0.018],
        ],
        Coat::Cream,
    ));
    carried(parts, at, quat_y(turn), 1.0)
}

/// The back: a stair to the upper door, and what a bar throws out.
fn back() -> Vec<Generator> {
    let mut parts = Vec::new();
    let z = BACK + 0.62;
    let deck = [-2.45, UPPER, z];
    parts.push(firm(slab(
        [1.80, 0.10, 1.16],
        plus(deck, [0.0, -0.05, 0.0]),
        Coat::OldBoards(0.18),
    )));
    const STEPS: usize = 9;
    let [rise, run] = [UPPER / (STEPS + 1) as f32, 0.40];
    let from = deck[0] + 0.90;
    let mut small = Vec::new();
    for i in 0..STEPS {
        let y = UPPER - rise * (i + 1) as f32;
        let x = from + run * (i as f32 + 0.5);
        parts.push(firm(slab(
            [run + 0.06, 0.07, 1.04],
            [x, y - 0.035, z],
            Coat::Silver,
        )));
    }
    let end = [from + run * (STEPS as f32 + 0.6), 0.02];
    let slope = (UPPER - 0.1 - end[1]).atan2(end[0] - from);
    let long = (UPPER - 0.1 - end[1]).hypot(end[0] - from);
    for e in [-1.0, 1.0] {
        small.push(tipped(
            slab(
                [long, 0.26, 0.07],
                [
                    (from + end[0]) / 2.0,
                    (UPPER - 0.1 + end[1]) / 2.0 - 0.02,
                    z + e * 0.55,
                ],
                Coat::Raw,
            ),
            quat_z(-slope),
        ));
        for x in [deck[0] - 0.80, deck[0] + 0.80] {
            let foot = [x, 0.0, z + e * 0.50];
            let top = if e > 0.0 { UPPER + 0.98 } else { UPPER - 0.05 };
            small.push(rod(
                foot,
                plus(foot, [0.0, top, 0.0]),
                [0.065, 0.055],
                Coat::Raw,
            ));
        }
    }
    // The hand rail, round the landing and down.
    let out = z + 0.50;
    let low = [end[0] - 0.25, 1.05, out];
    small.push(rod([low[0], 0.0, out], low, [0.050; 2], Coat::Raw));
    small.push(rod(
        [deck[0] + 0.80, UPPER + 0.95, out],
        low,
        [0.032; 2],
        Coat::Raw,
    ));
    for y in [0.52, 0.95] {
        small.push(rod(
            [deck[0] - 0.80, UPPER + y, out],
            [deck[0] + 0.80, UPPER + y, out],
            [0.030; 2],
            Coat::Raw,
        ));
        small.push(rod(
            [deck[0] - 0.80, UPPER + y, out],
            [deck[0] - 0.80, UPPER + y, BACK - 0.05],
            [0.030; 2],
            Coat::Raw,
        ));
    }
    // A quilt airs on the rail.
    let quilt = [deck[0] - 0.05, UPPER + 0.58, out];
    small.push(slab([1.12, 0.80, 0.085], quilt, Coat::Mustard));
    for k in 0..6 {
        let at = plus(
            quilt,
            [
                0.34 * ((k % 3) as f32 - 1.0),
                0.18 - 0.36 * (k / 3) as f32,
                0.0,
            ],
        );
        let coat = [Coat::Oxblood, Coat::Turquoise, Coat::Cream][(k + k / 3) % 3];
        small.push(slab([0.28, 0.30, 0.105], at, coat));
    }
    // A hood over the lower door, on two struts.
    let hood = [3.05, 3.22, BACK + 0.44];
    parts.push(tipped(
        slab([1.80, 0.07, 1.02], hood, Coat::Shakes),
        quat_x(0.36),
    ));
    for e in [-1.0, 1.0] {
        small.push(rod(
            [3.05 + e * 0.74, 2.62, BACK - 0.04],
            [3.05 + e * 0.74, 3.04, BACK + 0.80],
            [0.042; 2],
            Coat::Raw,
        ));
    }
    // Barrels lying and standing, crates of empties, a tub.
    let wood = Coat::Raw;
    for (x, tall, coat) in [(-3.9, 0.80, wood), (-3.25, 0.86, Coat::Silver)] {
        small.extend(carried(
            cask(0.30, tall, coat, Coat::Walnut),
            [x, 0.0, BACK + 0.45],
            id_quat(),
            1.0,
        ));
    }
    small.extend(carried(
        cask(0.30, 0.82, wood, Coat::Walnut),
        [-1.75, 0.30, BACK + 1.0],
        quat_mul(quat_y(0.3), quat_x(-FRAC_PI_2)),
        1.0,
    ));
    for (x, y, turn) in [(-0.75, 0.0, 0.1), (-0.70, 0.44, -0.2)] {
        let mut full = crate_box([0.72, 0.44, 0.50]);
        full.extend(bottles([-0.24, 0.40, 0.0], 4, 0.16));
        small.extend(carried(full, [x, y, BACK + 0.42], quat_y(turn), 1.0));
    }
    parts.extend(small);
    parts
}

fn build_tree() -> Generator {
    let mut root = footing(9.7, 8.4, [0.0, -0.10], 11.0);
    attach(&mut root, footing(6.0, 1.30, [-0.4, BACK + 0.72], 11.0));
    let mut house = raised(RULES, LOT, 5);
    house.transform.translation.0[2] += (FRONT + BACK) / 2.0;
    attach(&mut root, house);
    let mut small = barroom();
    small.extend(front());
    small.extend(walk());
    small.extend(back());
    small.extend(carried(tuft(0.34, 4), [4.85, 0.0, -1.2], id_quat(), 1.0));
    small.extend(carried(tuft(0.28, 7), [-4.85, 0.0, 2.6], id_quat(), 1.0));
    // The steps before the way in, over the one the walk has for the street's
    // other houses.
    small.extend(carried(
        low_stoop(FLOOR, 2.3, Coat::Silver),
        [0.0, 0.0, FRONT - WALK],
        id_quat(),
        1.0,
    ));
    for part in bind_tight(small) {
        attach(&mut root, part);
    }
    for part in swinging_bull() {
        attach(&mut root, part);
    }
    for side in [-1.0, 1.0] {
        attach(&mut root, batwing(side));
    }
    attach(
        &mut root,
        fx::dust_drift([0.0, 0.5, FRONT - 3.0], 0x5A_1001),
    );
    root.audio = fx::prairie_wind();
    root
}
