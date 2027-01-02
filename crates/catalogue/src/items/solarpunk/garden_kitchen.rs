//! Sunflower Kitchen - a Solarpunk secondary building one walks into (#2174).
//! A kitchen for everybody: one long room under ribs of bent ash, half its
//! roof a greenhouse with a band of coloured glass along the ridge, the other
//! half shingles like scales. Straight ahead burns a clay oven as tall as who
//! stands before it, and the table under the vines has room for eight.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::fx::fire::{Blaze, Fire};
use crate::items::fx::{FireCrackle, chimney_smoke};
use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, hung, keeper, massed, pane, row, stoop,
};
use crate::items::util::{
    boss, carried, cushion, cut_round, drum, finish, firm, footing, glow, hoop, id_quat, limb,
    nest, plane, plus, prim, quat_mul, quat_x, quat_y, quat_z, slab, thrown, tipped,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit};
use crate::making::wrought::{P, Wrought, arc};
use crate::pds::{Fp, Fp3, Generator, SovereignMaterialSettings};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{ASH, CLAY, CORAL, CREAM, Coat, Glass, LAMPLIGHT, TURQUOISE, lattice};
use super::fx;
use super::joinery::{curl, rib, swept, whorl};
use super::plants::{Garden, Plant};

type Draw = Wrought<Coat>;

pub struct GardenKitchen;

impl CatalogueEntry for GardenKitchen {
    fn slug(&self) -> &'static str {
        "garden_kitchen"
    }
    fn name(&self) -> &'static str {
        "Sunflower Kitchen"
    }
    fn description(&self) -> &'static str {
        "A kitchen for everybody: a clay oven, one long table, vines on the rafters, and light through coloured glass."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::SOLAR_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 24.0,
        }
    }
    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 6.5;
/// The floor over the ground. Heights are over the floor from here on.
const FLOOR: f32 = 0.34;
/// Half the house over its walls, how thick they are, how high they stand.
const HALF: [f32; 2] = [4.0, 3.25];
const THICK: f32 = 0.26;
const EAVES: f32 = 2.36;

const DOOR: Opening = Opening::door(-2.30, 1.24, 2.18);
const GREEN: Opening = Opening::window(1.20, 4.70, [0.80, 2.12]);
/// The windows over the settle and beside the counter, each on its own
/// wall's X.
const LEFT: Opening = Opening::window(0.45, 1.30, [1.46, 2.14]);
const RIGHT: Opening = Opening::window(-0.35, 1.60, [1.05, 2.14]);

/// The line of a rib from the front eaves over the ridge to the back ones,
/// by Z and height: glass lies on its first three stretches, shingles on the
/// others.
const RIB: [P; 7] = [
    [-3.62, 2.28],
    [-2.55, 3.12],
    [-1.20, 3.80],
    [0.15, 4.18],
    [1.35, 3.86],
    [2.60, 3.16],
    [3.72, 2.22],
];
const RIBS: [f32; 6] = [-3.86, -2.31, -0.77, 0.77, 2.31, 3.86];

const OVEN: [f32; 2] = [-1.95, 1.74];

/// How high a rib's line is over `z`.
fn rise(z: f32) -> f32 {
    let at = RIB
        .windows(2)
        .find(|ends| z <= ends[1][0])
        .unwrap_or(&RIB[5..]);
    let [[a, y], [b, h]] = [at[0], at[1]];
    y + (h - y) * (z - a) / (b - a)
}

/// Coloured glass with the day behind it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Day(Glass);

impl From<Day> for SovereignMaterialSettings {
    fn from(Day(glass): Day) -> Self {
        SovereignMaterialSettings {
            emission_color: Fp3(glass.color()),
            emission_strength: Fp(0.55),
            ..finish(glass.color(), 0.2, 0.0)
        }
    }
}

/// The turn that takes a drawing's X along the house's Z.
fn lengthwise() -> crate::pds::Fp4 {
    quat_y(-FRAC_PI_2)
}

/// The walls, and in the two ends a sun of coloured glass over each.
fn walls() -> Vec<Generator> {
    let [x, z] = HALF;
    let foot = FLOOR - 0.03;
    let wall = |wide: f32, openings: &[Opening]| {
        Wall {
            wide,
            tall: EAVES + 0.03,
            thick: THICK,
            openings,
        }
        .of(Coat::Plaster(CREAM), Coat::Plaster([0.84, 0.72, 0.52]))
    };
    let mut front = wall(2.0 * x - 0.012, &[DOOR, GREEN]);
    front.extend(glazing());
    let mut parts = carried(front, [0.0, foot, -z], id_quat(), 1.0);
    parts.extend(carried(
        wall(2.0 * x - 0.012, &[]),
        [0.0, foot, z],
        quat_y(PI),
        1.0,
    ));
    let deep = 2.0 * (z - THICK) + 0.05;
    for (e, hole) in [(-1.0, &LEFT), (1.0, &RIGHT)] {
        let mut side = wall(deep, std::slice::from_ref(hole));
        side.extend(casement(hole));
        side.extend(sun(e));
        parts.extend(carried(
            side,
            [e * x, foot, 0.0],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    // A foot of broken tiles all round, posts at the corners, and the beams
    // that carry the ribs.
    let mut trim = Draw::new();
    for e in [-1.0, 1.0] {
        trim.block(
            Coat::Mosaic(TURQUOISE),
            [0.08, 0.50, 2.0 * z - 0.1],
            [e * (x + 0.005), 0.22, 0.0],
        );
        trim.block(
            Coat::Honey,
            [THICK + 0.10, 0.16, 2.0 * z + 0.12],
            [e * (x - THICK / 2.0), EAVES + 0.03, 0.0],
        );
        for f in [-1.0, 1.0] {
            trim.block(
                Coat::Honey,
                [0.22, EAVES + 0.10, 0.22],
                [e * (x - 0.06), EAVES / 2.0, f * (z - 0.06)],
            );
        }
        trim.block(
            Coat::Honey,
            [2.0 * x + 0.20, 0.36, 0.20],
            [0.0, EAVES + 0.16, e * (z - 0.12)],
        );
    }
    trim.block(
        Coat::Mosaic(TURQUOISE),
        [2.0 * x - 0.1, 0.50, 0.08],
        [0.0, 0.22, z + 0.005],
    );
    for [from, to] in [[-x + 0.05, DOOR.x - 0.74], [DOOR.x + 0.74, x - 0.05]] {
        trim.block(
            Coat::Mosaic(TURQUOISE),
            [to - from, 0.50, 0.08],
            [(from + to) / 2.0, 0.22, -z - 0.005],
        );
    }
    parts.push(trim.part([0.0, FLOOR, 0.0], id_quat()));
    parts
}

/// The long window of the greenhouse, and the frame of the door.
fn glazing() -> Vec<Generator> {
    let [wide, tall] = GREEN.size();
    let [gx, gy, _] = GREEN.middle();
    let mut w = Draw::new();
    for bx in row(5, (wide - 0.06) / 4.0) {
        w.block(
            Coat::Honey,
            [0.10, tall + 0.05, THICK + 0.06],
            [gx + bx, gy, THICK / 2.0],
        );
    }
    w.block(
        Coat::Honey,
        [wide + 0.24, 0.09, THICK + 0.20],
        [gx, GREEN.sill - 0.01, THICK / 2.0 - 0.04],
    );
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Honey,
            [0.14, DOOR.head + 0.10, THICK + 0.12],
            [
                DOOR.x + e * (DOOR.wide / 2.0 + 0.04),
                DOOR.head / 2.0,
                THICK / 2.0,
            ],
        );
    }
    w.block(
        Coat::Honey,
        [DOOR.wide + 0.50, 0.17, THICK + 0.18],
        [DOOR.x, DOOR.head + 0.079, THICK / 2.0],
    );
    let mut parts = vec![w.here()];
    let each = (wide - 0.06) / 4.0;
    for bx in row(4, each) {
        parts.push(pane(
            [gx + bx, gy, 0.13],
            [each - 0.07, tall - 0.04],
            lattice(ASH, [2, 2], [0.030, 0.014, 0.0]),
        ));
    }
    parts
}

/// A small window in a frame of ash with a deep board.
fn casement(hole: &Opening) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let [hx, hy, _] = hole.middle();
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Ash,
            [0.08, tall + 0.06, THICK + 0.07],
            [hx + e * (wide / 2.0 - 0.02), hy, THICK / 2.0],
        );
    }
    w.block(
        Coat::Ash,
        [wide + 0.20, 0.08, THICK + 0.09],
        [hx, hole.head, THICK / 2.0],
    );
    w.block(
        Coat::Ash,
        [wide + 0.24, 0.07, THICK + 0.24],
        [hx, hole.sill, THICK / 2.0],
    );
    vec![
        w.here(),
        pane(
            [hx, hy, 0.13],
            [wide - 0.06, tall - 0.04],
            lattice(ASH, [3, 1], [0.035, 0.018, 0.0]),
        ),
    ]
}

/// The head of an end wall: a sun whose rays are panes of coloured glass
/// between spokes of ash. The wall's X runs toward -Z on the left, `e` -1.
fn sun(e: f32) -> Vec<Generator> {
    const RAYS: usize = 9;
    let base = EAVES + 0.10;
    let middle = [e * 0.10, base];
    // How far the glass reaches along a ray: to just under the rib.
    let reach = |turn: f32| {
        let mut r = 0.5;
        while r < 4.0 {
            let [u, y] = [middle[0] + r * turn.cos(), base + r * turn.sin()];
            let z = e * u;
            if z.abs() > 3.0 || y > rise(z) - 0.10 {
                break;
            }
            r += 0.02;
        }
        r
    };
    let at = |turn: f32, r: f32| [middle[0] + r * turn.cos(), base + r * turn.sin()];
    let mut glass = Wrought::<Day>::new();
    let mut w = Draw::new();
    for i in 0..RAYS {
        let [a, b] = [i, i + 1].map(|k| PI * k as f32 / RAYS as f32);
        let mut line: Vec<P> = vec![at(a, 0.46), at(b, 0.46)];
        for k in 0..=4 {
            let turn = b + (a - b) * k as f32 / 4.0;
            line.push(at(turn, reach(turn)));
        }
        let hue = [
            Glass::Amber,
            Glass::Rose,
            Glass::Amber,
            Glass::Leaf,
            Glass::Sky,
        ][if i < 5 { i } else { 8 - i }];
        for z in [0.05, THICK - 0.05] {
            glass.sheet(Day(hue), &line, z);
        }
        if i > 0 {
            let [p, q] = [at(a, 0.40), at(a, reach(a) + 0.03)];
            w.strap(Coat::Ash, &[p, q], [0.07; 2], THICK - 0.02, THICK / 2.0);
        }
    }
    let heart: Vec<P> = arc(middle, 0.44, [0.0, PI], 12);
    for z in [0.03, THICK - 0.03] {
        w.sheet(Coat::Saffron, &heart, z);
        w.strap(
            Coat::Ash,
            &arc(middle, 0.44, [0.0, PI], 12),
            [0.07; 2],
            0.05,
            z,
        );
    }
    let mut parts = vec![w.here(), glass.here()];
    // What keeps the weather and the walker out stands between the panes.
    for k in 0..5 {
        let [low, high] = [0, 1].map(|i| base - 0.02 + 0.30 * (k + i) as f32);
        let ends = |from: f32, step: f32| {
            let mut z = from;
            while rise(z) < high + 0.04 && z.abs() <= 3.2 {
                z += step;
            }
            z
        };
        let [near, far] = [ends(-3.0, 0.02), ends(3.0, -0.02)];
        parts.push(firm(slab(
            [far - near, high - low, 0.10],
            [e * (near + far) / 2.0, (low + high) / 2.0, THICK / 2.0],
            Coat::Ash,
        )));
    }
    parts
}

/// The roof: six ribs whose ends curl up, glass over the front, shingles over
/// the back, and a ridge like a boat's keel.
fn roof() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut ribs = Draw::new();
    let mut line: Vec<P> = vec![[-4.10, 2.24], [-3.90, 2.14]];
    line.extend(RIB);
    line.extend([[4.00, 2.05], [4.20, 2.14]]);
    let mut one = Draw::new();
    one.strap(Coat::Honey, &line, [0.17; 2], 0.11, 0.0);
    for x in RIBS {
        ribs.set(&one, [x, FLOOR, 0.0], lengthwise());
    }
    // Laths across under the shingles, and the bars between the panes.
    for z in [-2.55, -1.20] {
        ribs.block(
            Coat::Ash,
            [2.0 * 3.86, 0.10, 0.09],
            [0.0, FLOOR + rise(z) + 0.07, z],
        );
    }
    for z in [0.75, 1.95, 3.0] {
        ribs.block(
            Coat::Ash,
            [2.0 * 3.86, 0.06, 0.08],
            [0.0, FLOOR + rise(z) + 0.05, z],
        );
    }
    parts.push(ribs.here());
    // Two stretches of clear glass, and the coloured band over them.
    let wide = 2.0 * 3.86;
    for k in 0..6 {
        let [[a, y], [b, h]] = [RIB[k], RIB[k + 1]];
        let long = (b - a).hypot(h - y);
        let turn = quat_x((y - h).atan2(b - a));
        let on = |up: f32| {
            [
                0.0,
                FLOOR + (y + h) / 2.0 + up * (b - a) / long,
                (a + b) / 2.0 - up * (h - y) / long,
            ]
        };
        match k {
            0 | 1 => parts.push(prim(
                plane([wide, long], lattice(ASH, [10, 2], [0.004, 0.0035, 0.0])),
                on(0.10),
                turn,
            )),
            2 => {
                let mut glass = Wrought::<Day>::new();
                let bay = wide / 10.0;
                for (i, x) in row(10, bay).enumerate() {
                    let hue = [
                        Glass::Amber,
                        Glass::Rose,
                        Glass::Sky,
                        Glass::Leaf,
                        Glass::Amber,
                    ][if i < 5 { i } else { 9 - i }];
                    glass.block(Day(hue), [bay - 0.06, 0.03, long - 0.04], [x, 0.0, 0.0]);
                }
                parts.push(glass.part(on(0.11), turn));
                let mut bars = Draw::new();
                for x in row(11, bay) {
                    bars.block(Coat::Ash, [0.07, 0.07, long], [x, 0.0, 0.0]);
                }
                parts.push(bars.part(on(0.115), turn));
                parts.push(firm(tipped(
                    slab([wide, 0.02, long - 0.02], on(0.112), Coat::Ash),
                    turn,
                )));
            }
            _ => {
                let off = 0.006 * (k % 2) as f32;
                parts.push(firm(tipped(
                    slab([8.30 - off, 0.05, long + 0.05], on(0.115), Coat::Boards),
                    turn,
                )));
                let last = if k == 5 { 0.50 } else { 0.03 };
                let mut out = on(0.18 + off);
                out[2] += last / 2.0 * (b - a) / long;
                out[1] += last / 2.0 * (h - y) / long;
                parts.push(firm(tipped(
                    slab(
                        [8.55 - 2.0 * off, 0.08, long + last],
                        out,
                        Coat::Scales([0.52, 0.17, 0.085]),
                    ),
                    turn,
                )));
            }
        }
    }
    // The ridge, and the curl at either end of it.
    let top = FLOOR + RIB[3][1] + 0.20;
    for e in [-1.0, 1.0] {
        let mut keel = vec![[0.0, top, 0.15, 0.13], [e * 2.4, top + 0.02, 0.15, 0.13]];
        keel.extend(curl(
            [e * 4.15, top + 0.42, 0.15],
            if e > 0.0 {
                [-FRAC_PI_2, 4.6]
            } else {
                [-FRAC_PI_2, -4.6]
            },
            [0.40, 0.10],
            [0.12, 0.035],
            11,
        ));
        parts.push(limb(&keel, [8, 2], Coat::Ash));
    }
    parts
}

/// The door: boards of ash with a round pane, and a stem that curls for a
/// handle.
fn door() -> Generator {
    let wide = DOOR.wide - 0.07;
    let high = DOOR.head - 0.03;
    let hinge = [
        DOOR.x - wide / 2.0,
        FLOOR + 0.016,
        -HALF[1] + THICK / 2.0 + 0.05,
    ];
    let at = |x: f32, y: f32, z: f32| plus(hinge, [x, y, z]);
    let eye = [wide / 2.0, 1.50];
    let half = 0.33;
    let mut w = Draw::new();
    w.block(
        Coat::Turquoise,
        [wide, eye[1] - half, 0.055],
        at(wide / 2.0, (eye[1] - half) / 2.0, 0.0),
    );
    w.block(
        Coat::Turquoise,
        [wide, high - eye[1] - half, 0.055],
        at(wide / 2.0, (high + eye[1] + half) / 2.0, 0.0),
    );
    let side = wide / 2.0 - half;
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Turquoise,
            [side, 2.0 * half + 0.01, 0.044],
            at(eye[0] + e * (half + side / 2.0), eye[1], 0.0),
        );
    }
    let mut line: Vec<P> = vec![[half, 0.0], [half, half], [0.0, half]];
    let mut round = arc([0.0; 2], half - 0.05, [0.0, FRAC_PI_2], 6);
    round.reverse();
    line.extend(round);
    let mut port = Draw::new();
    for z in [-0.018, 0.018] {
        let mut one = Draw::new();
        one.sheet(Coat::Turquoise, &line, z);
        port.dialled(&one, 4);
    }
    port.annulus(Coat::Ash, [half - 0.04, 0.07, 0.085], 16, 0.0);
    for k in 0..3 {
        let mut bar = Draw::new();
        let deep = 0.028 + 0.010 * k as f32;
        bar.block(Coat::Ash, [0.022, 2.0 * half - 0.10, deep], [0.0; 3]);
        port.set(&bar, [0.0; 3], quat_z(PI * k as f32 / 3.0));
    }
    w.set(&port, at(eye[0], eye[1], 0.0), id_quat());
    for y in [0.22, 0.96] {
        w.block(
            Coat::Ash,
            [wide - 0.06, 0.09, 0.075],
            at(wide / 2.0, y, 0.0),
        );
    }
    for x in row(3, 0.26) {
        w.block(
            Coat::Ash,
            [0.05, 0.66, 0.068],
            at(wide / 2.0 + x, 0.59, 0.0),
        );
    }
    for z in [-0.055, 0.055] {
        w.block(Coat::Copper, [0.03, 0.34, 0.03], at(wide - 0.08, 1.12, z));
    }
    hung(
        hinge,
        high,
        1.0,
        Swing::Inward,
        Coat::Copper,
        vec![w.here()],
    )
}

/// The sign over the door: a sunflower with a spoon and a fork across it.
fn sign() -> Vec<Generator> {
    let mut w = Draw::new();
    for (n, from, out, half, coat, z) in [
        (12, 0.0, 0.66, 0.095, Coat::Saffron, 0.012),
        (12, PI / 12.0, 0.60, 0.085, Coat::Coral, 0.024),
    ] {
        let mut petal = Draw::new();
        petal.sheet(
            coat,
            &[
                [0.0, 0.24],
                [half * 0.8, 0.34],
                [half, 0.46],
                [0.0, out],
                [-half, 0.46],
                [-half * 0.8, 0.34],
            ],
            z,
        );
        let mut ring = Draw::new();
        ring.dialled(&petal, n);
        w.set(&ring, [0.0; 3], quat_z(from));
    }
    let disc = arc([0.0; 2], 0.33, [0.0, TAU * 23.0 / 24.0], 24);
    w.sheet(Coat::Bog, &disc, -0.004);
    w.sheet(Coat::Bog, &disc, 0.036);
    w.annulus(Coat::Copper, [0.33, 0.045, 0.06], 18, 0.015);
    // The spoon and the fork.
    let mut spoon = Draw::new();
    spoon.block(Coat::Ash, [0.035, 0.34, 0.014], [0.0, -0.07, -0.016]);
    spoon.sheet(
        Coat::Ash,
        &arc([0.0, 0.16], 0.070, [0.0, TAU * 11.0 / 12.0], 12),
        -0.018,
    );
    let mut fork = Draw::new();
    fork.block(Coat::Ash, [0.035, 0.30, 0.012], [0.0, -0.09, -0.022]);
    fork.block(Coat::Ash, [0.13, 0.03, 0.020], [0.0, 0.065, -0.022]);
    for x in row(3, 0.05) {
        fork.block(Coat::Ash, [0.024, 0.15, 0.028], [x, 0.145, -0.022]);
    }
    w.set(&spoon, [0.0; 3], quat_z(0.62));
    w.set(&fork, [0.0; 3], quat_z(-0.62));
    let at = [DOOR.x, FLOOR + 3.30, -HALF[1] - 0.28];
    let mut parts = vec![w.part(at, id_quat())];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [
                    at[0] + e * 0.26,
                    FLOOR + EAVES + 0.10,
                    -HALF[1] + 0.02,
                    0.040,
                ],
                [at[0] + e * 0.24, FLOOR + 2.78, at[2] + 0.06, 0.036],
                [at[0] + e * 0.14, at[1] - 0.05, at[2] + 0.055, 0.030],
            ],
            [6, 3],
            Coat::Honey,
        ));
    }
    parts
}

/// The way in: a bench, baskets of what there was to pick, the lamp, the
/// flower of solar glass that keeps the lamps alight, and the beds.
fn terrace(joinery: &Joinery) -> Vec<Generator> {
    let z = -HALF[1];
    let mut parts = carried(
        joinery.bench(2.1, 3),
        [0.55, FLOOR, z - 0.42],
        id_quat(),
        1.0,
    );
    // The lamp: a bell flower on a stem out of the wall.
    let lamp = [-1.12, FLOOR + 1.98, z - 0.34];
    parts.push(limb(
        &swept(
            [
                [-1.22, FLOOR + 1.50, z + 0.02],
                [-1.30, FLOOR + 1.80, z - 0.20],
                [-1.24, FLOOR + 2.34, z - 0.26],
                plus(lamp, [0.0, 0.13, 0.0]),
            ],
            [0.035, 0.022],
            8,
        ),
        [6, 2],
        Coat::Copper,
    ));
    parts.push(cut_round(
        &[
            (0.15, 0.0),
            (0.155, 0.01),
            (0.11, 0.09),
            (0.05, 0.155),
            (0.0, 0.16),
        ],
        14,
        plus(lamp, [0.0, -0.02, 0.0]),
        Coat::Coral,
    ));
    parts.push(lit(
        boss(
            [0.075, 0.095, 0.075],
            [8, 12],
            plus(lamp, [0.0, 0.0, 0.0]),
            glow(LAMPLIGHT, 1.7),
        ),
        Lamp::Bulb { over: 2.0 },
    ));
    // Baskets.
    for (bx, bz, r, high) in [(2.45, 0.44, 0.27, 0.34), (3.02, 0.40, 0.24, 0.46)] {
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (0.80 * r, 0.0),
                (r, high),
                (1.05 * r, high + 0.02),
                (0.92 * r, high),
                (0.88 * r, high - 0.07),
                (0.0, high - 0.07),
            ],
            16,
            [bx, FLOOR, z - bz],
            Coat::Straw,
        ));
    }
    let mut w = Draw::new();
    for (i, (dx, dz)) in [
        (0.0, 0.0),
        (0.12, 0.05),
        (-0.11, 0.07),
        (0.02, -0.13),
        (-0.10, -0.06),
        (0.09, 0.14),
    ]
    .into_iter()
    .enumerate()
    {
        let up = if i == 0 { 0.05 } else { 0.0 };
        w.drum(
            [Coat::Coral, Coat::Saffron][i % 2],
            [0.065, 0.11],
            [3.02 + dx, 0.44 + up, z - 0.40 + dz],
            quat_x(0.3 * i as f32),
            0.35,
        );
    }
    // Carrots with their green on.
    for (i, x) in row(5, 0.085).enumerate() {
        let lean = quat_x(0.9 - 0.15 * (i % 2) as f32);
        w.drum(
            Coat::Saffron,
            [0.030, 0.26],
            [2.45 + x, 0.35, z - 0.47 + 0.03 * (i % 3) as f32],
            lean,
            0.55,
        );
    }
    parts.push(w.part([0.0, FLOOR, 0.0], id_quat()));
    // Two beds with their kerbs of tile.
    for (bx, wide) in [(-3.55, 0.80), (3.78, 0.50)] {
        parts.push(firm(slab(
            [wide, 0.30, 0.66],
            [bx, FLOOR + 0.15, z - 0.42],
            Coat::Mosaic(CORAL),
        )));
        parts.push(slab(
            [wide - 0.12, 0.05, 0.54],
            [bx, FLOOR + 0.285, z - 0.42],
            Coat::Soil,
        ));
    }
    // The flower that drinks the sun.
    let foot = [3.72, FLOOR, z - 1.18];
    let head = plus(foot, [-0.10, 3.05, 0.18]);
    parts.push(rib(
        [
            foot,
            plus(foot, [0.10, 1.2, -0.05]),
            plus(foot, [0.06, 2.3, -0.12]),
            head,
        ],
        [0.075, 0.045],
        Coat::Honey,
    ));
    let petals = whorl(
        7,
        0.3,
        &[
            [0.06, 0.0, 0.012],
            [0.24, 0.05, 0.026],
            [0.46, 0.13, 0.028],
            [0.66, 0.26, 0.003],
        ],
        8.0,
        &[Coat::Cells(Glass::Amber), Coat::Cells(Glass::Sky)],
    );
    parts.extend(carried(petals, head, quat_x(-0.62), 1.0));
    parts.push(boss([0.10, 0.07, 0.10], [8, 12], head, Coat::Copper));
    parts
}

/// The oven: a dome of clay on a drum of broken tiles, a fire in its mouth, a
/// flue of copper through the shingles, bread on a board and wood beside it.
fn oven() -> Vec<Generator> {
    let [x, z] = OVEN;
    let mut parts = vec![
        firm(thrown(
            &[
                (0.0, 0.0),
                (0.98, 0.0),
                (0.98, 0.70),
                (1.06, 0.73),
                (1.06, 0.81),
                (0.0, 0.81),
            ],
            28,
            [x, 0.0, z],
            Coat::Mosaic(TURQUOISE),
        )),
        firm(thrown(
            &[
                (0.0, 0.0),
                (0.94, 0.0),
                (0.96, 0.22),
                (0.90, 0.50),
                (0.74, 0.80),
                (0.50, 1.04),
                (0.28, 1.20),
                (0.19, 1.36),
                (0.17, 1.52),
                (0.0, 1.52),
            ],
            28,
            [x, 0.80, z],
            Coat::Plaster(CLAY),
        )),
        drum(0.125, 2.7, 14, [x, 3.55, z], Coat::Copper),
        drum(0.20, 0.06, 16, [x, 2.34, z], Coat::Copper),
        hoop([0.945, 0.035], [6, 28], [x, 1.09, z], Coat::Coral),
        hoop([0.775, 0.032], [6, 28], [x, 1.55, z], Coat::Saffron),
    ];
    // Above the roof: a cowl like an acorn's cup.
    let up = 4.80;
    parts.push(cut_round(
        &[
            (0.13, 0.0),
            (0.30, 0.03),
            (0.24, 0.13),
            (0.08, 0.24),
            (0.02, 0.36),
            (0.0, 0.36),
        ],
        16,
        [x, up + 0.05, z],
        Coat::Copper,
    ));
    parts.push(chimney_smoke([x, up + 0.45, z], 0x6C4));
    // The mouth, an arch that stands out of the dome.
    let front = z - 1.16;
    let low = 0.83;
    let mut w = Draw::new();
    let mut arch: Vec<P> = vec![[0.40, low]];
    arch.extend(arc([0.0, low + 0.20], 0.40, [0.0, PI], 11));
    arch.push([-0.40, low]);
    w.strap(Coat::Mosaic(CORAL), &arch, [0.17; 2], 0.52, 0.26);
    let mut dark: Vec<P> = vec![[0.38, low]];
    dark.extend(arc([0.0, low + 0.20], 0.38, [0.0, PI], 11));
    dark.push([-0.38, low]);
    w.sheet(Coat::Shade, &dark, 0.30);
    w.block(Coat::Clay, [1.06, 0.07, 0.62], [0.0, low - 0.03, 0.25]);
    for (dx, lean) in [(-0.10, 0.25), (0.10, -0.3), (0.0, 1.45)] {
        w.drum(
            Coat::Bog,
            [0.045, 0.34],
            [dx, low + 0.05, 0.15],
            quat_mul(quat_y(lean), quat_x(FRAC_PI_2)),
            0.0,
        );
    }
    // The niche for wood under it.
    w.sheet(
        Coat::Shade,
        &[[-0.34, 0.08], [0.34, 0.08], [0.34, 0.50], [-0.34, 0.50]],
        0.155,
    );
    for (k, (dx, y)) in [
        (-0.20, 0.16),
        (0.0, 0.16),
        (0.20, 0.16),
        (-0.10, 0.31),
        (0.10, 0.31),
    ]
    .into_iter()
    .enumerate()
    {
        w.drum(
            [Coat::Honey, Coat::Bog][k % 2],
            [0.085, 0.30],
            [dx, y, 0.22],
            quat_x(FRAC_PI_2),
            0.0,
        );
    }
    parts.push(w.part([x, 0.0, front], id_quat()));
    parts.push(
        Fire::of(Blaze::Campfire, 0.34)
            .smokeless()
            .on(0.15)
            .lit(Lamp::Fire { over: 1.6 })
            .crackling(
                FireCrackle {
                    noise: 0.5,
                    pulse_hz: 9.0,
                    pulse: 0.5,
                    pitch_hz: 1500.0,
                    rumble_hz: 75.0,
                    rumble: 0.14,
                }
                .patch(),
            )
            .at([x, low + 0.08, front + 0.13], 0x6C1),
    );
    // The peel that leans on it, and the wood along the wall.
    let mut w = Draw::new();
    let wall = -HALF[0] + THICK;
    for k in 0..3 {
        for i in 0..(7 - k) {
            let at = [
                wall + 0.21,
                0.10 + 0.155 * k as f32,
                1.50 + 0.19 * (i as f32 + 0.5 * k as f32),
            ];
            w.drum(
                [Coat::Honey, Coat::Bog, Coat::Ash][(i + 2 * k) % 3],
                [0.088, 0.36 - 0.02 * ((i + k) % 2) as f32],
                at,
                quat_z(FRAC_PI_2),
                0.0,
            );
        }
    }
    parts.push(w.here());
    parts
}

/// A loaf on the origin.
fn loaf() -> Draw {
    let mut w = Draw::new();
    w.drum(
        Coat::Honey,
        [0.11, 0.075],
        [0.0, 0.0375, 0.0],
        id_quat(),
        0.35,
    );
    for e in row(3, 0.05) {
        w.block_turned(Coat::Ash, [0.012, 0.01, 0.11], [e, 0.077, 0.0], quat_y(0.4));
    }
    w
}

/// A bowl `r` wide on the origin with something good in it.
fn bowl(coat: Coat, r: f32, full: Coat) -> Draw {
    let mut w = Draw::new();
    w.drum(coat, [r, 0.55 * r], [0.0, 0.275 * r, 0.0], quat_x(PI), 0.45);
    w.drum(
        full,
        [0.86 * r, 0.02],
        [0.0, 0.55 * r - 0.002, 0.0],
        id_quat(),
        0.15,
    );
    w
}

/// The long table with its two benches, laid for whoever comes.
fn table(joinery: &Joinery) -> Vec<Generator> {
    let at = [1.20, 0.0, -0.99];
    let mut parts = carried(joinery.table([3.30, 0.75, 0.86]), at, id_quat(), 1.0);
    for (dz, turn) in [(-0.72, PI), (0.72, 0.0)] {
        parts.extend(carried(
            joinery.bench(2.90, 4),
            plus(at, [0.0, 0.0, dz]),
            quat_y(turn),
            1.0,
        ));
    }
    let mut w = Draw::new();
    // A runner along it.
    w.block(Coat::Coral, [2.5, 0.006, 0.26], [0.0, 0.002, 0.0]);
    for (i, x) in row(4, 0.72).enumerate() {
        for (e, turn) in [(-1.0, PI), (1.0, 0.0)] {
            let mut place = Draw::new();
            let full = [Coat::Saffron, Coat::Coral, Coat::Lime][(i + (e > 0.0) as usize) % 3];
            place.set(&bowl(Coat::Turquoise, 0.095, full), [0.0; 3], id_quat());
            place.block(Coat::Ash, [0.018, 0.008, 0.16], [0.14, 0.004, 0.0]);
            place.drum(
                [Coat::Lime, Coat::Copper][i % 2],
                [0.032, 0.085],
                [0.17, 0.0425, -0.15],
                id_quat(),
                0.0,
            );
            w.set(&place, [x, 0.0, e * 0.28], quat_y(turn));
        }
    }
    w.block(Coat::Honey, [0.52, 0.025, 0.24], [-0.62, 0.016, 0.0]);
    w.set(&loaf(), [-0.72, 0.029, 0.0], id_quat());
    w.set(&loaf(), [-0.48, 0.029, 0.02], quat_y(0.9));
    w.set(
        &bowl(Coat::Lime, 0.19, Coat::Saffron),
        [0.25, 0.004, 0.0],
        id_quat(),
    );
    for (k, coat) in [Coat::Coral, Coat::Saffron, Coat::Coral, Coat::Turquoise]
        .into_iter()
        .enumerate()
    {
        let turn = TAU * k as f32 / 4.0;
        w.drum(
            coat,
            [0.055, 0.09],
            [0.25 + 0.08 * turn.cos(), 0.14, 0.08 * turn.sin()],
            quat_x(0.5 * k as f32),
            0.35,
        );
    }
    w.drum(
        Coat::Copper,
        [0.065, 0.19],
        [0.95, 0.095, 0.0],
        id_quat(),
        0.25,
    );
    w.block(Coat::Copper, [0.02, 0.11, 0.03], [1.03, 0.10, 0.0]);
    parts.push(w.part(plus(at, [0.0, 0.751, 0.0]), id_quat()));
    parts
}

/// The counter, the bench behind it with the sink, the shelves of jars, and
/// the pans over them.
fn kitchen() -> Vec<Generator> {
    let back = HALF[1] - THICK;
    let (cx, long, z) = (1.62, 3.00, 0.98);
    let mut parts = vec![
        firm(slab(
            [long, 0.94, 0.54],
            [cx, 0.47, z + 0.03],
            Coat::Mosaic(CORAL),
        )),
        firm(slab([long + 0.14, 0.07, 0.70], [cx, 0.97, z], Coat::Ash)),
        firm(slab(
            [3.90, 0.86, 0.54],
            [1.77, 0.43, back - 0.27],
            Coat::Boards,
        )),
        firm(slab(
            [3.95, 0.06, 0.60],
            [1.76, 0.89, back - 0.29],
            Coat::Ash,
        )),
        firm(slab(
            [4.00, 0.78, 0.03],
            [1.74, 1.30, back],
            Coat::Mosaic(TURQUOISE),
        )),
    ];
    let mut w = Draw::new();
    w.block(Coat::Bog, [long + 0.02, 0.10, 0.52], [cx, 0.05, z + 0.03]);
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Honey,
            [0.11, 0.88, 0.60],
            [cx + e * (long / 2.0 - 0.02), 0.50, z + 0.02],
        );
    }
    // On the counter: a board with what is being cut, bread, a pan of soup.
    let on = |x: f32, dz: f32| [cx + x, 1.006, z + dz];
    w.block(
        Coat::Bog,
        [0.50, 0.03, 0.30],
        plus(on(0.20, 0.0), [0.0, 0.014, 0.0]),
    );
    for (k, dx) in row(5, 0.055).enumerate() {
        w.drum(
            Coat::Saffron,
            [0.024, 0.012],
            plus(on(0.10 + dx, 0.03 * (k % 2) as f32), [0.0, 0.036, 0.0]),
            id_quat(),
            0.0,
        );
    }
    w.drum(
        Coat::Coral,
        [0.05, 0.08],
        plus(on(0.36, -0.03), [0.0, 0.065, 0.0]),
        id_quat(),
        0.35,
    );
    for (k, dx) in [-1.25, -1.0, -0.76].into_iter().enumerate() {
        w.set(&loaf(), on(dx, 0.06 * (k % 2) as f32), quat_y(k as f32));
    }
    for k in 0..4 {
        w.set(
            &bowl(Coat::Turquoise, 0.10, Coat::Turquoise),
            plus(on(-0.38, 0.02), [0.0, 0.035 * k as f32, 0.0]),
            id_quat(),
        );
    }
    w.drum(
        Coat::Copper,
        [0.19, 0.24],
        plus(on(1.05, 0.0), [0.0, 0.12, 0.0]),
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Saffron,
        [0.17, 0.02],
        plus(on(1.05, 0.0), [0.0, 0.235, 0.0]),
        id_quat(),
        0.0,
    );
    w.block_turned(
        Coat::Ash,
        [0.02, 0.34, 0.02],
        plus(on(1.13, 0.02), [0.0, 0.34, 0.0]),
        quat_z(-0.35),
    );
    // Doors of the bench behind, with leaves cut in them.
    for (k, x) in row(5, 0.76).enumerate() {
        let at = [1.77 + x, 0.46, back - 0.545];
        w.block([Coat::Turquoise, Coat::Ash][k % 2], [0.68, 0.66, 0.03], at);
        w.sheet_turned(
            [Coat::Saffron, Coat::Turquoise][k % 2],
            &[
                [0.0, -0.20],
                [0.10, -0.06],
                [0.10, 0.06],
                [0.0, 0.20],
                [-0.10, 0.06],
                [-0.10, -0.06],
            ],
            plus(at, [0.0, 0.0, -0.020]),
            quat_z(if k % 2 == 0 { 0.5 } else { -0.5 }),
        );
    }
    // The sink and its tap.
    w.block(Coat::Copper, [0.62, 0.05, 0.42], [0.55, 0.905, back - 0.31]);
    w.block(Coat::Water, [0.52, 0.05, 0.32], [0.55, 0.912, back - 0.31]);
    w.rod(
        Coat::Copper,
        [0.55, 0.92, back - 0.06],
        [0.55, 1.20, back - 0.06],
        0.018,
        0.0,
    );
    w.rod(
        Coat::Copper,
        [0.55, 1.19, back - 0.05],
        [0.55, 1.17, back - 0.26],
        0.016,
        0.0,
    );
    // Two shelves of jars.
    for (y, n) in [(1.72, 13), (2.10, 12)] {
        w.block(Coat::Honey, [3.70, 0.045, 0.24], [1.74, y, back - 0.11]);
        for x in row(3, 1.60) {
            w.block(
                Coat::Honey,
                [0.045, 0.15, 0.18],
                [1.74 + x, y - 0.09, back - 0.08],
            );
        }
        for (i, x) in row(n, 0.275).enumerate() {
            let k = i * 7 + n;
            let at = [1.74 + x, y + 0.022, back - 0.12];
            if k % 5 == 0 {
                w.set(&bowl(Coat::Lime, 0.11, Coat::Lime), at, id_quat());
                continue;
            }
            let high = 0.15 + 0.03 * (k % 3) as f32;
            let coat = [
                Coat::Saffron,
                Coat::Coral,
                Coat::Lime,
                Coat::Turquoise,
                Coat::Straw,
                Coat::Honey,
            ][k % 6];
            w.drum(
                coat,
                [0.070, high],
                plus(at, [0.0, high / 2.0, 0.0]),
                id_quat(),
                0.0,
            );
            w.drum(
                Coat::Ash,
                [0.060, 0.035],
                plus(at, [0.0, high + 0.016, 0.0]),
                id_quat(),
                0.0,
            );
        }
    }
    parts.push(w.here());
    // The kettle.
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.13, 0.0),
            (0.155, 0.05),
            (0.13, 0.15),
            (0.06, 0.20),
            (0.02, 0.21),
            (0.025, 0.245),
            (0.0, 0.25),
        ],
        16,
        [2.45, 0.92, back - 0.30],
        Coat::Copper,
    ));
    parts
}

/// A shade plaited of straw under a cord, its bulb a real light if `real`.
fn pendant([x, y, z]: [f32; 3], real: bool) -> Vec<Generator> {
    let high = rise(z) + 0.06;
    let bulb = boss([0.08; 3], [8, 12], [x, y + 0.02, z], glow(LAMPLIGHT, 1.8));
    vec![
        drum(0.010, high - y, 6, [x, (high + y) / 2.0, z], Coat::Bog),
        cut_round(
            &[
                (0.27, 0.0),
                (0.28, 0.012),
                (0.25, 0.10),
                (0.16, 0.20),
                (0.05, 0.27),
                (0.0, 0.27),
            ],
            18,
            [x, y, z],
            Coat::Straw,
        ),
        if real {
            lit(bulb, Lamp::Bulb { over: 2.0 })
        } else {
            bulb
        },
    ]
}

/// What hangs from the poles under the ribs: pans, garlic, peppers, herbs.
fn larder() -> Vec<Generator> {
    let mut w = Draw::new();
    let y = 2.62;
    for x in [-0.77, 0.77, 2.31] {
        w.rod(
            Coat::Ash,
            [x, y, -HALF[1] + 0.15],
            [x, y, HALF[1] - 0.15],
            0.045,
            0.0,
        );
    }
    // Over the counter along X: a rail of copper, pans on it.
    w.rod(
        Coat::Copper,
        [-0.77, 2.55, 1.30],
        [2.50, 2.55, 1.30],
        0.016,
        0.0,
    );
    for (i, (x, r)) in [(1.10, 0.15), (1.48, 0.12), (1.82, 0.10), (2.12, 0.085)]
        .into_iter()
        .enumerate()
    {
        let drop = 0.20;
        w.block(
            Coat::Copper,
            [0.022, drop, 0.012],
            [x, 2.55 - drop / 2.0, 1.30],
        );
        w.drum(
            Coat::Copper,
            [r, 0.06],
            [x, 2.55 - drop - r + 0.02, 1.30 - 0.004 * i as f32],
            quat_x(FRAC_PI_2),
            0.12,
        );
    }
    for (x, z, kind) in [
        (-0.77, 0.45, 0),
        (-0.77, 0.85, 1),
        (-0.77, 2.10, 2),
        (0.77, 0.30, 2),
        (-0.77, -0.35, 2),
        (2.31, 0.35, 1),
        (2.31, 0.02, 0),
        (0.77, 1.95, 0),
    ] {
        let mut one = Draw::new();
        one.block(Coat::Straw, [0.014, 0.56, 0.014], [0.0, -0.28, 0.0]);
        match kind {
            0 => {
                for k in 0..7 {
                    let turn = 2.4 * k as f32;
                    one.drum(
                        Coat::Lime,
                        [0.040, 0.065],
                        [
                            0.035 * turn.cos(),
                            -0.20 - 0.052 * k as f32,
                            0.035 * turn.sin(),
                        ],
                        id_quat(),
                        0.5,
                    );
                }
            }
            1 => {
                for k in 0..9 {
                    let turn = 2.4 * k as f32;
                    one.drum(
                        Coat::Coral,
                        [0.017, 0.11],
                        [
                            0.035 * turn.cos(),
                            -0.18 - 0.042 * k as f32,
                            0.035 * turn.sin(),
                        ],
                        quat_mul(quat_y(turn), quat_z(0.5)),
                        0.6,
                    );
                }
            }
            _ => {
                let mut leaf = Draw::new();
                leaf.petal(
                    Coat::Sod,
                    &[[0.0, 0.0, 0.02], [0.06, 0.15, 0.045], [0.10, 0.33, 0.0]],
                );
                let mut bunch = Draw::new();
                bunch.round(&leaf, 8, 0.0);
                one.set(&bunch, [0.0, -0.22, 0.0], quat_x(PI));
                one.drum(
                    Coat::Coral,
                    [0.035, 0.03],
                    [0.0, -0.24, 0.0],
                    id_quat(),
                    0.0,
                );
            }
        }
        w.set(&one, [x, y, z], quat_y(2.0 * z));
    }
    vec![w.here()]
}

/// The bed under the long window, the settle by the oven, tiles, the hearth.
fn furniture(joinery: &Joinery) -> Vec<Generator> {
    let [x, z] = HALF.map(|half| half - THICK);
    let mut parts = table(joinery);
    parts.extend(oven());
    parts.extend(kitchen());
    parts.extend(larder());
    parts.push(firm(slab(
        [4.60, 0.56, 0.46],
        [1.30, 0.28, -z + 0.23],
        Coat::Boards,
    )));
    parts.push(slab(
        [4.46, 0.05, 0.34],
        [1.30, 0.545, -z + 0.23],
        Coat::Soil,
    ));
    parts.extend(carried(
        joinery.settle(1.90, 3),
        [-x + 0.30, 0.0, -0.45],
        quat_y(-FRAC_PI_2),
        1.0,
    ));
    for (dz, turn, coat) in [(-1.20, 0.35, Coat::Saffron), (0.28, -0.25, Coat::Turquoise)] {
        parts.push(tipped(
            cushion(
                [0.10, 0.19, 0.20],
                [0.5, 0.35],
                [10, 16],
                [-x + 0.24, 0.66, dz],
                coat,
            ),
            quat_mul(quat_y(turn), quat_z(-0.22)),
        ));
    }
    // The hearth's tiles before the oven.
    let mut w = Draw::new();
    let mut ring = Draw::new();
    for (i, (r, coat)) in [
        (1.36, Coat::Mosaic(CORAL)),
        (1.16, Coat::Lime),
        (1.08, Coat::Mosaic(CORAL)),
    ]
    .into_iter()
    .enumerate()
    {
        ring.sheet(
            coat,
            &arc([0.0; 2], r, [0.0, TAU * 31.0 / 32.0], 32),
            0.013 + 0.004 * i as f32,
        );
    }
    w.set(&ring, [OVEN[0], 0.0, OVEN[1] - 0.25], quat_x(-FRAC_PI_2));
    // A band of tiles round the room at the settle's height.
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Turquoise,
            [0.030, 0.09, 2.0 * z - 0.02],
            [e * x, 0.98, 0.0],
        );
        w.block(
            Coat::Clay,
            [0.024, 0.94, 2.0 * z - 0.03],
            [e * x, 0.47, 0.0],
        );
    }
    parts.push(w.here());
    // They hang from the laths, for over the rest is glass.
    for (at, real) in [
        ([0.30, 2.02, -1.20], false),
        ([2.10, 2.02, -1.20], true),
        ([1.62, 2.20, 0.75], true),
    ] {
        parts.extend(burning(pendant(at, real)));
    }
    burning(parts)
}

/// All that grows in and about the house, in one bed: a plant's rules are
/// written once, however many there are of it.
fn garden() -> Generator {
    let inside = -HALF[1] + THICK + 0.23;
    let outside = -HALF[1] - 0.42;
    let bed = FLOOR + 0.565;
    let mut garden = Garden::new(0x6A)
        .all([
            (Plant::Tomato(1.15), [-0.55, bed, inside], 170.0),
            (Plant::Chard(0.9), [0.05, bed, inside + 0.02], 200.0),
            (Plant::Lettuce(0.85), [0.50, bed, inside + 0.05], 20.0),
            (Plant::Lettuce(0.75), [0.92, bed, inside - 0.05], 80.0),
            (Plant::Tomato(1.25), [1.42, bed, inside], 210.0),
            (Plant::Chard(1.0), [1.95, bed, inside], 150.0),
            (Plant::Lettuce(0.9), [2.42, bed, inside + 0.04], 130.0),
            (Plant::Tomato(1.1), [2.92, bed, inside], 190.0),
            (Plant::Lettuce(0.8), [3.35, bed, inside + 0.03], 240.0),
        ])
        .all([
            (
                Plant::Sunflower(1.75),
                [-3.78, FLOOR + 0.30, outside + 0.05],
                -12.0,
            ),
            (
                Plant::Sunflower(1.45),
                [-3.48, FLOOR + 0.30, outside - 0.08],
                8.0,
            ),
            (
                Plant::Sunflower(1.95),
                [-3.25, FLOOR + 0.30, outside + 0.10],
                20.0,
            ),
            (
                Plant::Sunflower(1.70),
                [3.80, FLOOR + 0.30, outside + 0.06],
                15.0,
            ),
            (
                Plant::Lettuce(0.6),
                [3.70, FLOOR + 0.30, outside - 0.14],
                15.0,
            ),
        ]);
    // The vines on the rafters, thick over the glass and thin at the back.
    let clusters = RIBS[1..5]
        .iter()
        .flat_map(|&x| [-2.75, -2.15, -1.55, -0.95, -0.35, 0.35, 1.0].map(move |z| (x, z)));
    for (i, (x, z)) in clusters.enumerate() {
        // The oven's flue goes up where the last ones would hang.
        if (x < -2.0 && z > 0.6) || i % 9 == 7 {
            continue;
        }
        let z = z + 0.16 * ((i * 5 % 7) as f32 / 7.0 - 0.5);
        garden = garden.with(
            Plant::Wisteria,
            [x, FLOOR + rise(z) - 0.07, z],
            (i * 77 % 360) as f32,
        );
    }
    for (x, z, long, turn) in [
        (-0.77, -2.05, 3.0, 90.0),
        (-0.77, -0.75, 2.0, -90.0),
        (0.77, -1.75, 2.0, 90.0),
        (2.31, -1.95, 3.0, -90.0),
        (2.31, -0.70, 2.0, 90.0),
    ] {
        garden = garden.with(Plant::Ivy(long), [x, FLOOR + 2.66, z], turn);
    }
    // Hollyhocks along the back.
    for (i, (x, high)) in [(-3.55, 1.9), (-3.15, 2.2), (-2.70, 1.7), (-2.25, 2.0)]
        .into_iter()
        .enumerate()
    {
        garden = garden.with(
            Plant::Hollyhock(high),
            [x, FLOOR + 0.25, HALF[1] + 0.20],
            170.0 + 10.0 * i as f32,
        );
    }
    garden.grown()
}

/// The back: a barrel for the rain, a heap of pots, beans up their poles.
fn yard() -> Vec<Generator> {
    let z = HALF[1];
    let mut parts = vec![firm(thrown(
        &[
            (0.0, 0.0),
            (0.29, 0.0),
            (0.36, 0.45),
            (0.30, 0.95),
            (0.26, 0.95),
            (0.27, 0.88),
            (0.0, 0.88),
        ],
        18,
        [3.3, FLOOR, z + 0.40],
        Coat::Boards,
    ))];
    for y in [0.18, 0.72] {
        parts.push(hoop(
            [0.335, 0.018],
            [6, 20],
            [3.3, FLOOR + y, z + 0.40],
            Coat::Copper,
        ));
    }
    let mut w = Draw::new();
    w.drum(
        Coat::Water,
        [0.27, 0.02],
        [3.3, 0.90, z + 0.40],
        id_quat(),
        0.0,
    );
    w.rod(
        Coat::Copper,
        [3.3, 0.92, z + 0.40],
        [3.3, 2.05, z + 0.42],
        0.035,
        0.0,
    );
    // A door for who works here, a board of tools.
    w.block(Coat::Turquoise, [0.96, 2.04, 0.08], [1.2, 1.02, z + 0.02]);
    w.block(Coat::Honey, [1.24, 0.10, 0.16], [1.2, 2.08, z + 0.02]);
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Honey,
            [0.10, 2.06, 0.13],
            [1.2 + e * 0.53, 1.03, z + 0.02],
        );
    }
    w.block(Coat::Copper, [0.05, 0.16, 0.06], [0.84, 1.0, z + 0.08]);
    for (i, x) in [-1.0, -0.62, -0.28].into_iter().enumerate() {
        let high = 1.5 - 0.1 * i as f32;
        w.block(
            Coat::Ash,
            [0.035, high, 0.035],
            [x, 0.25 + high / 2.0, z + 0.06],
        );
        w.block(
            Coat::Copper,
            [0.20 - 0.05 * i as f32, 0.22, 0.03],
            [x, 0.20, z + 0.06],
        );
    }
    w.block(Coat::Honey, [1.3, 0.08, 0.07], [-0.63, 1.45, z + 0.02]);
    w.block(
        Coat::Mosaic(CORAL),
        [1.75, 0.26, 0.36],
        [-2.90, 0.13, z + 0.19],
    );
    w.block(Coat::Soil, [1.65, 0.05, 0.27], [-2.90, 0.24, z + 0.19]);
    parts.push(w.part([0.0, FLOOR, 0.0], id_quat()));
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let size = [2.0 * x + 0.50, 2.0 * z + 2.10];
    let mid = -0.68;
    let sole = firm(slab(
        [size[0], FLOOR + 0.05, size[1]],
        [0.0, (FLOOR - 0.05) / 2.0, mid],
        Coat::Mosaic([0.62, 0.44, 0.27]),
    ));
    let joinery = Joinery {
        board: Coat::Ash.into(),
        leg: Coat::Honey.into(),
        pad: Some(Coat::Coral.into()),
    };
    let mut parts = vec![
        footing(size[0], size[1], [0.0, mid], CLEARANCE),
        firm(slab(
            [2.0 * (x - THICK) + 0.04, 0.02, 2.0 * (z - THICK) + 0.04],
            [0.0, FLOOR + 0.002, 0.0],
            Coat::Deck,
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 1.9, Coat::Clay),
        [DOOR.x, 0.0, mid - size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.push(door());
    parts.extend(roof());
    parts.extend(sign());
    parts.extend(terrace(&joinery));
    parts.extend(yard());
    parts.extend(carried(
        furniture(&joinery),
        [0.0, FLOOR + 0.012, 0.0],
        id_quat(),
        1.0,
    ));
    parts.push(garden());
    parts.push(fx::pollen_drift([1.2, FLOOR + 2.2, -1.2], 0x6C2));
    // The daylight that the coloured band lets in, which its glass keeps to
    // itself.
    parts.push(keeper(
        [1.5, FLOOR, 1.85],
        1.0,
        ThemeArchetype::Solarpunk,
        0x6C3,
    ));
    nest(sole, bind_tight(massed(parts)))
}
