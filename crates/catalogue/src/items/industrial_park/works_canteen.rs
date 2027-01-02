//! Works Canteen - an Industrial-Park secondary building one walks into
//! (#2174). A hall of buff brick under one barrel of zinc, which bowed
//! trusses carry from wall to wall. Its door goes up: three leaves that run
//! past one another and stand, open, in a steel case over the doorway. In the
//! gable a clock as high as a person, without a figure on it, is read from
//! the street and from the tables alike, and its red hand goes round once a
//! minute.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::items::indoors::{
    Joinery, OVER, Opening, Wall, burning, keeper, massed, pane, row, stoop,
};
use crate::items::util::{
    boss, carried, cut_round, drum, finish, firm, footing, id_quat, nest, plus, quat_x, quat_y,
    quat_z, slab, steady, tipped, turning, window_card,
};
use crate::making::Emitter;
use crate::making::bind_tight;
use crate::making::light::Lamp;
use crate::making::wrought::{P, Wrought, arc};
use crate::pds::{
    EmitterShape, Fp, Fp3, Generator, ParticleBlendMode, Slide, SlideTerm,
    SovereignMaterialSettings, SovereignPuffConfig, SovereignTextureConfig,
};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, STEEL, diaper};
use super::fittings::{bracket, case, chimney, hazard, pipe, shade, valve};
use super::fx;

type Draw = Wrought<Coat>;

pub struct WorksCanteen;

impl CatalogueEntry for WorksCanteen {
    fn slug(&self) -> &'static str {
        "works_canteen"
    }
    fn name(&self) -> &'static str {
        "Works Canteen"
    }
    fn description(&self) -> &'static str {
        "The works' own kitchen under a barrel roof: a great clock, long tables, pans that steam, helmets on their hooks."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::INDUSTRIAL_BAND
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
/// Half the house over its walls, how thick they are, where the barrel springs
/// from them and how far it rises.
const HALF: [f32; 2] = [3.90, 3.30];
const THICK: f32 = 0.24;
const SPRING: f32 = 3.20;
const RISE: f32 = 1.75;
/// The barrel's own round: its radius, and its middle over the floor.
const ROUND: f32 = (HALF[0] * HALF[0] + RISE * RISE) / (2.0 * RISE);
const AXIS: f32 = SPRING + RISE - ROUND;

const DOOR: Opening = Opening::door(-1.95, 1.50, 2.25);
const FRONT: Opening = Opening::window(1.10, 3.30, [0.90, 2.55]);
/// The right wall's two, and the left one's: beyond the hooks.
const RIGHT: [Opening; 2] = [
    Opening::window(-1.35, 1.50, [1.40, 2.65]),
    Opening::window(0.95, 1.50, [1.40, 2.65]),
];
const LEFT: [Opening; 1] = [Opening::window(-2.05, 1.40, [1.40, 2.65])];
const BACK: Opening = Opening::window(2.72, 1.40, [1.10, 2.55]);

/// The clock in the gable: how high its middle is, and its radius.
const CLOCK: [f32; 2] = [4.02, 0.74];
/// The panes beside it, stepped under the barrel: from where to where on
/// either side, and how high each goes.
const STEPS: [[f32; 3]; 3] = [[0.80, 1.60, 4.42], [1.60, 2.40, 4.08], [2.40, 3.10, 3.66]];

/// How high the barrel is over the floor at `x`.
fn barrel(x: f32) -> f32 {
    AXIS + (ROUND * ROUND - x * x).max(0.0).sqrt()
}

/// The barrel's round `inset` within it, out to `half`, in `n` stretches from
/// the right over the top.
fn bow(inset: f32, half: f32, n: usize) -> Vec<P> {
    let r = ROUND - inset;
    let end = (half / r).asin();
    (0..=n)
        .map(|i| {
            let turn = end - 2.0 * end * i as f32 / n as f32;
            [r * turn.sin(), AXIS + r * turn.cos()]
        })
        .collect()
}

/// The pane of a steel window, `across` by `up`.
fn steel_window(at: [f32; 3], size: [f32; 2], across: u32, up: u32) -> Generator {
    pane(at, size, window_card(STEEL, across, up, 0.10, 0.016))
}

/// A window in a wall: its pane, a sill of stone, a steel frame.
fn window(hole: &Opening, across: u32, up: u32) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let [x, y, _] = hole.middle();
    let mut w = Draw::new();
    w.block(
        Coat::Stone,
        [wide + 0.22, 0.11, THICK + 0.14],
        [x, hole.sill - 0.02, THICK / 2.0 - 0.02],
    );
    w.block(
        Coat::Steel,
        [wide + 0.16, 0.12, THICK + 0.05],
        [x, hole.head + 0.03, THICK / 2.0],
    );
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Steel,
            [0.07, tall, 0.14],
            [x + e * (wide / 2.0 - 0.02), y, THICK / 2.0],
        );
    }
    vec![
        w.here(),
        steel_window([x, y, THICK / 2.0], [wide - 0.04, tall], across, up),
    ]
}

/// The gable over a wall whose face looks to the front, `glazed` with stepped
/// panes and the clock's bay, or of brick alone.
fn gable(glazed: bool) -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut w = Draw::new();
    let foot = SPRING + 0.02;
    // What stands between `a` and `b` over `low`, up to the barrel.
    let mut stone = |a: f32, b: f32, low: f32| {
        for e in [-1.0, 1.0] {
            let n = 3;
            let mut line: Vec<P> = vec![[e * a, low], [e * b, low]];
            line.extend((0..=n).map(|i| {
                let x = b + (a - b) * i as f32 / n as f32;
                [e * x, barrel(x) - 0.03]
            }));
            if e < 0.0 {
                line.reverse();
            }
            w.sheet(Coat::Buff, &line, 0.004);
            w.sheet(Coat::Mint, &line, THICK - 0.004);
            let high = barrel(b) - 0.05;
            if high > low + 0.03 {
                parts.push(firm(slab(
                    [b - a, high - low, THICK - 0.02],
                    [e * (a + b) / 2.0, (high + low) / 2.0, THICK / 2.0],
                    Coat::Mint,
                )));
            }
        }
    };
    if glazed {
        for [a, b, top] in STEPS {
            stone(a, b, top);
        }
        stone(3.10, 3.84, foot);
        stone(0.0, 0.80, CLOCK[0] + CLOCK[1] + 0.02);
    } else {
        for k in 0..4 {
            stone(0.96 * k as f32, 0.96 * (k + 1) as f32, foot);
        }
    }
    // The barrel's end: a band of oxblood bricks and a lip of steel over it.
    w.strap(Coat::Oxblood, &bow(0.13, 3.86, 12), [0.24; 2], 0.07, -0.01);
    parts.push(w.here());
    if !glazed {
        return parts;
    }
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        for [a, b, top] in STEPS {
            let (mid, tall) = (e * (a + b) / 2.0, top - foot);
            parts.push(steel_window(
                [mid, foot + tall / 2.0, THICK / 2.0],
                [b - a, tall],
                2,
                if tall > 1.0 { 3 } else { 2 },
            ));
            for x in [a, b] {
                w.block(
                    Coat::Steel,
                    // Where two meet, one stands within the other.
                    if x == a {
                        [0.07, tall + 0.05, 0.15]
                    } else {
                        [0.05, tall + 0.03, 0.13]
                    },
                    [e * x, foot + tall / 2.0, THICK / 2.0],
                );
            }
            w.block(
                Coat::Steel,
                [b - a + 0.06, 0.07, 0.16],
                [mid, top, THICK / 2.0],
            );
        }
    }
    w.block(
        Coat::Steel,
        [6.30, 0.10, THICK + 0.08],
        [0.0, foot, THICK / 2.0],
    );
    parts.push(w.here());
    parts.extend(clock());
    parts
}

/// The clock: a white drum through the gable, twelve strokes and three hands
/// on either face.
fn clock() -> Vec<Generator> {
    let [y, r] = CLOCK;
    let at = [0.0, y, THICK / 2.0];
    let milk = SovereignMaterialSettings {
        emission_color: Fp3([1.0, 0.80, 0.50]),
        emission_strength: Fp(0.32),
        ..finish([0.86, 0.82, 0.70], 0.7, 0.0)
    };
    let mut parts = vec![
        firm(slab(
            [1.62, 1.54, 0.10],
            [0.0, y - 0.03, THICK / 2.0],
            Coat::Steel,
        )),
        tipped(
            drum(r - 0.03, THICK + 0.10, 40, at, milk),
            quat_x(FRAC_PI_2),
        ),
    ];
    let out = THICK / 2.0 + 0.05;
    // One face, seen from before it.
    let mut face = Draw::new();
    face.annulus(Coat::Blue, [r, 0.10, 0.18], 32, 0.02);
    let mut stroke = Draw::new();
    stroke.block(Coat::Steel, [0.030, 0.10, 0.012], [0.0, r - 0.14, -0.006]);
    face.dialled(&stroke, 12);
    let mut quarter = Draw::new();
    quarter.block(Coat::Steel, [0.062, 0.17, 0.016], [0.0, r - 0.17, -0.006]);
    face.dialled(&quarter, 4);
    for (long, wide, turn, z) in [(0.34, 0.062, 1.05, -0.018), (0.50, 0.044, -1.05, -0.030)] {
        let mut hand = Draw::new();
        hand.block(
            Coat::Steel,
            [wide, long + 0.12, 0.010],
            [0.0, long / 2.0 - 0.06, z],
        );
        face.set(&hand, [0.0; 3], quat_z(turn));
    }
    let mut w = Draw::new();
    w.set(&face, plus(at, [0.0, 0.0, -out]), id_quat());
    w.set(&face, plus(at, [0.0, 0.0, out]), quat_y(PI));
    parts.push(w.here());
    // The red hands, clockwise for whoever looks at them.
    for e in [-1.0, 1.0] {
        let mut hand = Draw::new();
        let z = e * (out + 0.045);
        hand.block(Coat::Red, [0.020, 0.74, 0.008], plus(at, [0.0, 0.20, z]));
        parts.push(turning(
            boss(
                [0.055, 0.055, 0.035],
                [6, 12],
                plus(at, [0.0, 0.0, e * (out + 0.030)]),
                Coat::Red,
            ),
            [0.0, 0.0, 1.0],
            steady(6.0 * e),
            vec![hand.here()],
        ));
    }
    parts
}

/// The walls with what is laid on them outside and within.
fn walls() -> Vec<Generator> {
    let [x, z] = HALF;
    let foot = FLOOR - 0.03;
    let wall = |wide: f32, openings: &[Opening]| {
        Wall {
            wide,
            tall: SPRING + 0.05,
            thick: THICK,
            openings,
        }
        .of(Coat::Buff, Coat::Mint)
    };
    // The plinth, the stripe at the height of the eye, the line under it,
    // between two points of a wall.
    let courses = |w: &mut Draw, [a, b]: [f32; 2], [plinth, stripe]: [bool; 2]| {
        let (mid, wide) = ((a + b) / 2.0, b - a);
        if plinth {
            w.block(Coat::Plum, [wide, 0.52, 0.07], [mid, 0.24, -0.005]);
        }
        if stripe {
            w.block(Coat::Blue, [wide, 0.20, 0.040], [mid, 1.52, 0.0]);
            w.block(Coat::White, [wide, 0.05, 0.046], [mid, 1.38, 0.0]);
        }
    };
    let mut front = wall(2.0 * x - 0.012, &[DOOR, FRONT]);
    front.extend(window(&FRONT, 6, 3));
    front.extend(gable(true));
    let mut w = Draw::new();
    courses(&mut w, [-x + 0.15, DOOR.x - 0.90], [true, true]);
    courses(&mut w, [DOOR.x + 0.90, -0.62], [true, true]);
    courses(&mut w, [-0.61, x - 0.15], [true, false]);
    courses(&mut w, [2.84, x - 0.15], [false, true]);
    front.push(w.here());
    front.extend(doorway());
    let mut parts = carried(front, [0.0, foot, -z], id_quat(), 1.0);

    let mut back = wall(2.0 * x - 0.012, &[BACK]);
    back.extend(window(&BACK, 3, 3));
    back.extend(gable(false));
    let mut w = Draw::new();
    courses(&mut w, [-x + 0.15, x - 0.15], [true, false]);
    courses(&mut w, [-x + 0.15, BACK.x - 0.80], [false, true]);
    back.push(w.here());
    parts.extend(carried(back, [0.0, foot, z], quat_y(PI), 1.0));

    let deep = 2.0 * (z - THICK) + 0.05;
    for e in [-1.0, 1.0] {
        let holes: &[Opening] = if e > 0.0 { &RIGHT } else { &LEFT };
        let mut side = wall(deep, holes);
        for hole in holes {
            side.extend(window(hole, 3, 3));
        }
        let mut w = Draw::new();
        courses(
            &mut w,
            [-deep / 2.0 - 0.06, deep / 2.0 + 0.06],
            [true, false],
        );
        side.push(w.here());
        parts.extend(carried(
            side,
            [e * x, foot, 0.0],
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    // Piers of oxblood brick at the corners, capped in stone.
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            let at = |y: f32| [e * (x - 0.10), FLOOR + y, f * (z - 0.10)];
            parts.push(firm(slab([0.44, 3.58, 0.44], at(1.75), Coat::Oxblood)));
            parts.push(slab([0.54, 0.12, 0.54], at(3.59), Coat::Stone));
        }
    }
    parts
}

/// What frames the door outside: steel jambs, a white canopy with two blue
/// lines, and over it the sign, a bowl that steams on a plate of enamel.
fn doorway() -> Vec<Generator> {
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Steel,
            [0.12, DOOR.head + 0.05, THICK + 0.10],
            [
                DOOR.x + e * (DOOR.wide / 2.0 + 0.055),
                DOOR.head / 2.0 + 0.02,
                THICK / 2.0,
            ],
        );
    }
    w.block(
        Coat::Steel,
        [DOOR.wide + 0.35, 0.14, THICK + 0.12],
        [DOOR.x, DOOR.head + 0.065, THICK / 2.0],
    );
    w.block(
        Coat::White,
        [DOOR.wide + 0.50, 0.10, 0.62],
        [DOOR.x, DOOR.head + 0.20, -0.30],
    );
    for dy in [-0.022, 0.022] {
        w.block(
            Coat::Blue,
            [DOOR.wide + 0.52, 0.018, 0.64],
            [DOOR.x, DOOR.head + 0.20 + dy, -0.30],
        );
    }
    let mut sign = Draw::new();
    let round = |r: f32, n: usize| arc([0.0; 2], r, [0.0, TAU * (1.0 - 1.0 / n as f32)], n);
    sign.sheet(Coat::White, &round(0.37, 26), -0.02);
    sign.annulus(Coat::Steel, [0.37, 0.05, 0.08], 24, 0.0);
    sign.sheet(
        Coat::Blue,
        &[
            [-0.22, 0.0],
            [-0.17, -0.12],
            [-0.09, -0.18],
            [0.09, -0.18],
            [0.17, -0.12],
            [0.22, 0.0],
        ],
        -0.026,
    );
    sign.block(Coat::Blue, [0.18, 0.035, 0.008], [0.0, -0.20, -0.026]);
    for (x, high) in [(-0.10, 0.17), (0.0, 0.22), (0.10, 0.17)] {
        sign.strap(
            Coat::Red,
            &[
                [x, 0.045],
                [x + 0.025, 0.045 + high * 0.35],
                [x - 0.015, 0.045 + high * 0.7],
                [x + 0.015, 0.045 + high],
            ],
            [0.030, 0.018],
            0.008,
            -0.027,
        );
    }
    w.set(&sign, [DOOR.x, 2.90, -0.05], id_quat());
    vec![w.here()]
}

/// How high a leaf of the door is, and how far each of the three goes up.
const LEAF: f32 = 0.775;

/// The door: three leaves of yellow slats, one behind the other, that go up
/// at once and each at its own pace, until they stand side by side in the
/// case over the doorway. The highest has three panes.
fn door() -> Vec<Generator> {
    let wide = DOOR.wide + 0.10;
    let inner = -HALF[1] + THICK;
    let mut parts = Vec::new();
    for k in 0..3 {
        let low = (LEAF - 0.025) * k as f32;
        let z = inner + 0.055 + 0.055 * k as f32;
        let at = |x: f32, y: f32, dz: f32| [DOOR.x + x, FLOOR + 0.018 + low + y, z + dz];
        let mut w = Draw::new();
        // The lowest slat carries the rest.
        let slats: &[usize] = if k == 2 { &[4] } else { &[1, 2, 3, 4] };
        for &i in slats {
            w.block(
                Coat::Yellow,
                [wide - 0.030, 0.145, 0.030],
                at(0.0, LEAF * (i as f32 + 0.5) / 5.0, 0.0),
            );
        }
        for e in [-1.0, 1.0] {
            w.block(
                Coat::Steel,
                [0.06, LEAF - 0.032, 0.046],
                at(e * (wide / 2.0 - 0.03), LEAF / 2.0, 0.0),
            );
        }
        let mut leaf = vec![];
        if k == 2 {
            for x in [-0.27, 0.27] {
                w.block(Coat::Yellow, [0.07, 0.50, 0.016], at(x, LEAF / 2.0, 0.0));
            }
            leaf.push(pane(
                at(0.0, LEAF / 2.0, 0.0),
                [wide - 0.06, 0.48],
                window_card(STEEL, 3, 1, 0.08, 0.004),
            ));
        }
        if k == 0 {
            // A strip of rubber, and a handle on either side.
            w.block(
                Coat::Rubber,
                [wide - 0.13, 0.03, 0.052],
                at(0.0, 0.012, 0.0),
            );
            for dz in [-0.03, 0.03] {
                w.block(Coat::Steel, [0.26, 0.035, 0.03], at(0.0, 0.50, dz));
            }
        }
        leaf.push(w.here());
        let mut first = nest(
            slab(
                [wide - 0.044, 0.145, 0.034],
                at(0.0, LEAF / 10.0, 0.0),
                Coat::Yellow,
            ),
            leaf,
        );
        first.slide = Some(Slide::along(
            [0.0, 1.0, 0.0],
            SlideTerm::Opens {
                by: Fp(DOOR.head + 0.03 - (LEAF - 0.025) * k as f32),
                near: Fp(2.3),
            },
        ));
        parts.push(first);
    }
    // The rails they run in, and the case they stand in when it is open: a
    // sheet before them, two cheeks and a lid, striped as what moves is.
    let mut w = Draw::new();
    let head = FLOOR + DOOR.head;
    for e in [-1.0, 1.0] {
        let x = DOOR.x + e * (wide / 2.0 + 0.035);
        w.block(
            Coat::Steel,
            [0.07, DOOR.head + 0.10, 0.25],
            [x, FLOOR + DOOR.head / 2.0 + 0.05, inner + 0.11],
        );
        w.block(
            Coat::Steel,
            [0.06, 0.90, 0.30],
            [x, head + 0.47, inner + 0.13],
        );
    }
    w.block(
        Coat::Steel,
        [wide + 0.115, 0.86, 0.03],
        [DOOR.x, head + 0.49, inner + 0.275],
    );
    w.block(
        Coat::Steel,
        [wide + 0.16, 0.05, 0.31],
        [DOOR.x, head + 0.93, inner + 0.14],
    );
    w.drum(
        Coat::Blue,
        [0.13, 0.30],
        [DOOR.x + wide / 2.0 + 0.20, head + 0.62, inner + 0.16],
        quat_z(FRAC_PI_2),
        0.0,
    );
    parts.push(w.here());
    parts.push(hazard(
        [wide + 0.12, 0.20],
        [DOOR.x, head + 0.18, inner + 0.305],
        PI,
    ));
    parts
}

/// The barrel: planks of zinc on a lining of white, and the three bowed
/// trusses that carry them.
fn roof() -> Vec<Generator> {
    const PLANKS: usize = 9;
    let z = HALF[1];
    let mut parts = Vec::new();
    for (inset, thick, long, coat, half) in [
        (-0.06, 0.10, 2.0 * z + 0.56, Coat::Zinc, 4.16),
        (0.035, 0.06, 2.0 * z - 0.10, Coat::White, 3.86),
    ] {
        for (i, pair) in bow(inset, half, PLANKS).windows(2).enumerate() {
            let [a, b] = [pair[0], pair[1]];
            let run = (b[0] - a[0]).hypot(b[1] - a[1]);
            let off = 0.006 * (i % 2) as f32;
            parts.push(firm(tipped(
                slab(
                    [run + 0.05, thick + off, long - 2.0 * off],
                    [(a[0] + b[0]) / 2.0, FLOOR + (a[1] + b[1]) / 2.0, 0.0],
                    coat,
                ),
                quat_z((a[1] - b[1]).atan2(a[0] - b[0])),
            )));
        }
    }
    let mut truss = Draw::new();
    let chord = SPRING - 0.06;
    truss.strap(Coat::Green, &bow(0.15, 3.64, 10), [0.11; 2], 0.11, 0.0);
    truss.block(Coat::Green, [7.36, 0.11, 0.10], [0.0, chord, 0.0]);
    let knots = [-2.7_f32, -1.8, -0.9, 0.0, 0.9, 1.8, 2.7];
    let top = |x: f32| barrel(x) - 0.17;
    for (i, &x) in knots.iter().enumerate() {
        truss.block(
            Coat::Green,
            [0.055, top(x) - chord, 0.055],
            [x, (top(x) + chord) / 2.0, 0.0],
        );
        truss.block(Coat::Green, [0.24, 0.18, 0.124], [x, chord + 0.03, 0.0]);
        // The slanting ones lean to the middle.
        if let Some(&next) = knots.get(i + 1) {
            let [a, b] = if next <= 0.0 { [x, next] } else { [next, x] };
            truss.bar(
                Coat::Green,
                [a, chord + 0.03, 0.0],
                [b, top(b) - 0.03, 0.0],
                0.042,
            );
        }
    }
    let mut w = Draw::new();
    for at in TRUSSES {
        w.set(&truss, [0.0, FLOOR, at], id_quat());
    }
    // A lip of steel on either end of the barrel.
    for e in [-1.0, 1.0] {
        let mut lip = Draw::new();
        lip.strap(Coat::White, &bow(-0.03, 4.18, 12), [0.17; 2], 0.07, 0.0);
        w.set(&lip, [0.0, FLOOR, e * (z + 0.285)], id_quat());
    }
    parts.push(w.here());
    parts
}
const TRUSSES: [f32; 3] = [-1.70, -0.20, 1.25];

/// Steam over the pans, `wide` to either side of `at`.
fn steam(at: [f32; 3], wide: f32, seed: u64) -> Generator {
    Emitter {
        shape: EmitterShape::Box {
            half_extents: Fp3([wide, 0.03, 0.08]),
        },
        rate: 6.0,
        burst: 0,
        max: 24,
        life: (1.4, 2.6),
        speed: (0.10, 0.25),
        gravity: -0.03,
        accel: [0.0, 0.10, 0.0],
        drag: 0.5,
        size: (0.14, 0.50),
        start_color: [0.92, 0.90, 0.88, 0.20],
        end_color: [0.95, 0.93, 0.92, 0.0],
        blend: ParticleBlendMode::Alpha,
        sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
            seed: seed as u32,
            color_base: Fp3([0.92, 0.91, 0.90]),
            color_shadow: Fp3([0.66, 0.64, 0.62]),
            ..Default::default()
        }),
    }
    .at(at, seed)
}

/// A plate with a dinner on it, or `None` for one that was eaten.
fn dinner(what: Option<[Coat; 3]>) -> Draw {
    let mut w = Draw::new();
    w.drum(
        Coat::White,
        [0.125, 0.016],
        [0.0, 0.008, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Blue,
        [0.112, 0.006],
        [0.0, 0.016, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::White,
        [0.104, 0.006],
        [0.0, 0.018, 0.0],
        id_quat(),
        0.0,
    );
    if let Some([a, b, c]) = what {
        w.drum(a, [0.055, 0.04], [-0.03, 0.038, 0.02], id_quat(), 0.35);
        w.block(b, [0.07, 0.03, 0.05], [0.05, 0.034, 0.03]);
        w.drum(c, [0.040, 0.03], [0.02, 0.034, -0.055], id_quat(), 0.3);
    }
    w.block(Coat::Bright, [0.012, 0.004, 0.15], [0.165, 0.003, 0.0]);
    w.block(Coat::Bright, [0.012, 0.004, 0.15], [-0.165, 0.003, 0.0]);
    w
}

/// A mug of enamel.
fn mug(coat: Coat) -> Draw {
    let mut w = Draw::new();
    w.drum(coat, [0.043, 0.085], [0.0, 0.0425, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::Steel,
        [0.045, 0.008],
        [0.0, 0.086, 0.0],
        id_quat(),
        0.0,
    );
    w.block(coat, [0.030, 0.050, 0.012], [0.054, 0.045, 0.0]);
    w
}

/// Two long tables that run in from the window, laid and half eaten.
fn tables(joinery: &Joinery) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (n, x) in TABLES.into_iter().enumerate() {
        let at = [x, 0.0, -1.72];
        let mut set = joinery.table([2.50, 0.75, 0.68]);
        for (dz, turn) in [(-0.57, PI), (0.57, 0.0)] {
            set.extend(carried(
                joinery.bench(2.30, 3),
                [0.0, 0.0, dz],
                quat_y(turn),
                1.0,
            ));
        }
        let mut w = Draw::new();
        for (i, dx) in row(4, 0.58).enumerate() {
            for e in [-1.0, 1.0] {
                let k = (i * 2 + (e > 0.0) as usize + 3 * n) % 5;
                if k == 3 {
                    continue;
                }
                let full = [
                    Some([Coat::Amber, Coat::Fresh, Coat::Copper]),
                    Some([Coat::Red, Coat::Gold, Coat::Grass]),
                    None,
                    None,
                    Some([Coat::Gold, Coat::Copper, Coat::Fresh]),
                ][k];
                let turn = quat_y(if e > 0.0 { 0.0 } else { PI });
                w.set(&dinner(full), [dx, 0.752, e * 0.19], turn);
                w.set(
                    &mug([Coat::White, Coat::Blue, Coat::Red][(i + n) % 3]),
                    [dx + 0.20, 0.752, e * 0.06],
                    quat_y(1.3 * i as f32),
                );
            }
        }
        // Sauce, salt, and a pot with a birch twig.
        w.drum(
            Coat::Red,
            [0.030, 0.17],
            [-0.28, 0.835, 0.0],
            id_quat(),
            0.35,
        );
        w.drum(
            Coat::Yellow,
            [0.030, 0.17],
            [-0.20, 0.835, 0.03],
            id_quat(),
            0.35,
        );
        w.drum(
            Coat::Green,
            [0.055, 0.10],
            [0.86, 0.80, 0.0],
            id_quat(),
            0.0,
        );
        let mut twig = Draw::new();
        twig.petal(
            Coat::Fresh,
            &[[0.0, 0.0, 0.012], [0.05, 0.14, 0.035], [0.12, 0.20, 0.0]],
        );
        let mut tuft = Draw::new();
        tuft.round(&twig, 6, 0.3 * n as f32);
        w.set(&tuft, [0.86, 0.84, 0.0], id_quat());
        set.push(w.here());
        parts.extend(carried(set, at, quat_y(FRAC_PI_2), 1.0));
    }
    parts
}
const TABLES: [f32; 2] = [-0.42, 1.88];

/// The counter along the back: milk-white tiles with a band of oxblood, the
/// pans let into it, rails to push a tray along, and a guard of glass.
fn counter() -> Vec<Generator> {
    let [cx, long, z] = COUNTER;
    let mut parts = vec![
        firm(slab(
            [long, 0.88, 0.50],
            [cx, 0.44, z + 0.03],
            diaper([0.80, 0.78, 0.68], [0.70, 0.69, 0.60], 0.30),
        )),
        firm(slab(
            [long + 0.10, 0.05, 0.60],
            [cx, 0.905, z],
            Coat::Bright,
        )),
    ];
    let mut w = Draw::new();
    w.block(Coat::Plum, [long + 0.01, 0.12, 0.49], [cx, 0.06, z + 0.03]);
    w.block(
        Coat::Oxblood,
        [long + 0.012, 0.12, 0.514],
        [cx, 0.66, z + 0.03],
    );
    // The rails for the trays.
    for k in 0..3 {
        let at = z - 0.36 - 0.07 * k as f32;
        w.rod(
            Coat::Bright,
            [cx - long / 2.0, 0.84, at],
            [cx + long / 2.0, 0.84, at],
            0.014,
            0.0,
        );
    }
    for x in row(4, 1.08) {
        w.block(Coat::Steel, [0.035, 0.035, 0.28], [cx + x, 0.81, z - 0.36]);
    }
    // Five pans, a lid on the last, a ladle in the first.
    for (i, (x, coat)) in row(5, 0.47)
        .zip([
            Coat::Hot,
            Coat::Fresh,
            Coat::Gold,
            Coat::Copper,
            Coat::Bright,
        ])
        .enumerate()
    {
        let at = [cx - 0.35 + x, 0.93, z + 0.02];
        w.block(
            Coat::Bright,
            [0.43, 0.024, 0.38],
            plus(at, [0.0, 0.008, 0.0]),
        );
        w.block(
            Coat::Steel,
            [0.385, 0.006, 0.335],
            plus(at, [0.0, 0.020, 0.0]),
        );
        match i {
            0 => {
                w.block(Coat::Red, [0.36, 0.006, 0.31], plus(at, [0.0, 0.025, 0.0]));
                w.rod(
                    Coat::Bright,
                    plus(at, [0.06, 0.02, 0.0]),
                    plus(at, [0.16, 0.26, 0.10]),
                    0.008,
                    0.0,
                );
            }
            4 => {
                w.stump(
                    Coat::Bright,
                    [0.40, 0.06, 0.35],
                    plus(at, [0.0, 0.05, 0.0]),
                    id_quat(),
                    0.15,
                );
                w.block(Coat::Steel, [0.10, 0.03, 0.03], plus(at, [0.0, 0.092, 0.0]));
            }
            _ => {
                // Heaped up, each a little differently.
                for (k, (dx, dz)) in [(-0.09, -0.07), (0.09, -0.05), (-0.07, 0.08), (0.10, 0.07)]
                    .into_iter()
                    .enumerate()
                {
                    w.drum(
                        coat,
                        [0.10, 0.055],
                        plus(at, [dx, 0.040 + 0.004 * k as f32, dz]),
                        quat_y(i as f32 + k as f32),
                        0.55,
                    );
                }
            }
        }
    }
    // Plates, and trays in a pile, and bread under the lamp.
    for k in 0..6 {
        w.drum(
            [Coat::White, Coat::Blue][k % 2],
            [0.125, 0.018],
            [cx - 1.68, 0.94 + 0.020 * k as f32, z + 0.04],
            id_quat(),
            0.0,
        );
    }
    for k in 0..5 {
        w.block_turned(
            [Coat::Red, Coat::Green][k % 2],
            [0.42, 0.018, 0.32],
            [cx + 1.40, 0.94 + 0.022 * k as f32, z],
            quat_y(0.05 * (k % 3) as f32),
        );
    }
    // The guard: a sheet of glass on four posts, and a bar over it.
    for x in [-1.62, 0.94] {
        w.rod(
            Coat::Bright,
            [cx + x, 0.92, z - 0.22],
            [cx + x, 1.34, z - 0.22],
            0.014,
            0.0,
        );
    }
    w.block(
        Coat::Bright,
        [2.60, 0.02, 0.30],
        [cx - 0.34, 1.34, z - 0.12],
    );
    parts.push(w.here());
    parts.push(steam([cx - 0.5, 1.00, z + 0.06], 0.9, 0xCA1));
    parts
}
/// Its middle on X, how long it is, its middle on Z.
const COUNTER: [f32; 3] = [1.30, 3.60, 1.25];

/// The range along the back wall, its hood of copper, the pots, and the
/// board that says what there is today in pictures.
fn range() -> Vec<Generator> {
    let wall = HALF[1] - THICK;
    let z = wall - 0.25;
    let cx = 1.75;
    let mut parts = vec![firm(slab([3.40, 0.88, 0.50], [cx, 0.44, z], Coat::Steel))];
    let mut w = Draw::new();
    w.block(Coat::Bright, [3.44, 0.04, 0.53], [cx, 0.90, z - 0.006]);
    for (i, x) in row(4, 0.82).enumerate() {
        let at = [cx + x, 0.46, wall - 0.505];
        w.block(
            if i == 1 { Coat::Hot } else { Coat::Bright },
            [0.40, 0.16, 0.012],
            plus(at, [0.0, 0.06, -0.008]),
        );
        w.block(Coat::White, [0.72, 0.62, 0.02], at);
        w.block(
            Coat::Bright,
            [0.54, 0.03, 0.04],
            plus(at, [0.0, 0.24, -0.02]),
        );
    }
    // White tiles over it, the shelf with its jars.
    w.block(Coat::Milk, [3.60, 1.10, 0.03], [cx, 1.46, wall - 0.008]);
    parts.push(w.here());
    // The hood: copper, and a pipe of its own to the chimney.
    let hood = cx + 0.45;
    let mut w = Draw::new();
    w.stump(
        Coat::Copper,
        [1.70, 0.55, 0.62],
        [hood, 2.30, wall - 0.30],
        id_quat(),
        0.62,
    );
    w.block(Coat::Bright, [1.74, 0.07, 0.66], [hood, 2.01, wall - 0.325]);
    w.drum(
        Coat::Copper,
        [0.15, 1.10],
        [hood, 3.05, wall - 0.24],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Copper,
        [0.15, 0.50],
        [hood, 3.52, wall - 0.05],
        quat_x(FRAC_PI_2),
        0.0,
    );
    // Ladles on a rail before the tiles, and a shelf of tins at the other end.
    w.rod(
        Coat::Bright,
        [cx - 1.60, 1.62, wall - 0.06],
        [cx - 0.45, 1.62, wall - 0.06],
        0.010,
        0.0,
    );
    for (k, x) in row(5, 0.22).enumerate() {
        let at = [cx - 1.02 + x, 1.62, wall - 0.07];
        let long = 0.26 + 0.04 * (k % 2) as f32;
        w.rod(Coat::Bright, at, plus(at, [0.0, -long, 0.0]), 0.007, 0.0);
        w.drum(
            [Coat::Bright, Coat::Copper][k % 2],
            [0.050, 0.05],
            plus(at, [0.0, -long, 0.0]),
            quat_x(PI),
            0.3,
        );
    }
    w.block(
        Coat::Wood,
        [1.20, 0.035, 0.20],
        [cx - 1.02, 1.86, wall - 0.10],
    );
    for (k, x) in row(6, 0.18).enumerate() {
        w.drum(
            [
                Coat::Red,
                Coat::Yellow,
                Coat::Blue,
                Coat::Green,
                Coat::White,
            ][k % 5],
            [0.066, 0.17 - 0.03 * (k % 2) as f32],
            [
                cx - 1.02 + x,
                1.875 + (0.17 - 0.03 * (k % 2) as f32) / 2.0,
                wall - 0.11,
            ],
            id_quat(),
            0.0,
        );
    }
    // Two lower pots and a pan.
    w.drum(
        Coat::Bright,
        [0.21, 0.30],
        [cx + 0.12, 1.07, z - 0.02],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Steel,
        [0.215, 0.02],
        [cx + 0.12, 1.225, z - 0.02],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Copper,
        [0.18, 0.10],
        [cx + 1.22, 0.97, z - 0.02],
        id_quat(),
        0.0,
    );
    w.block(Coat::Steel, [0.05, 0.03, 0.30], [cx + 1.22, 1.0, z - 0.30]);
    parts.push(w.here());
    // The great pot of soup.
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.27, 0.0),
            (0.28, 0.03),
            (0.28, 0.40),
            (0.30, 0.42),
            (0.25, 0.42),
            (0.25, 0.37),
            (0.0, 0.37),
        ],
        22,
        [cx + 0.70, 0.92, z - 0.01],
        Coat::Copper,
    ));
    parts.push(steam([cx + 0.70, 1.36, z - 0.02], 0.12, 0xCA2));
    parts
}

/// Helmets and jackets on their hooks along the left wall, a shelf of lunch
/// tins over them and boots under.
fn hooks() -> Vec<Generator> {
    let wall = -HALF[0] + THICK;
    // Drawn against a wall that looks to the front, and turned to the left.
    let mut w = Draw::new();
    w.block(Coat::Wood, [3.50, 0.12, 0.035], [0.0, 1.74, -0.018]);
    w.block(Coat::Wood, [3.50, 0.035, 0.28], [0.0, 2.02, -0.14]);
    for e in [-1.0, 1.0] {
        w.block(Coat::Steel, [0.03, 0.18, 0.20], [e * 1.5, 1.92, -0.10]);
    }
    let paints = [
        Coat::Yellow,
        Coat::White,
        Coat::Red,
        Coat::Yellow,
        Coat::Blue,
        Coat::White,
        Coat::Yellow,
    ];
    for (k, x) in row(7, 0.49).enumerate() {
        w.rod(
            Coat::Bright,
            [x, 1.72, -0.03],
            [x, 1.755, -0.14],
            0.011,
            0.0,
        );
        // A jacket under every other helmet.
        if k % 2 == 0 {
            let mut jacket = Draw::new();
            let coat = [Coat::Blue, Coat::Amber, Coat::Green, Coat::Blue][k / 2];
            for (z, half) in [(0.0, 0.20), (-0.05, 0.19)] {
                jacket.sheet(
                    coat,
                    &[
                        [-0.06, 0.0],
                        [0.06, 0.0],
                        [half, -0.10],
                        [half + 0.03, -0.60],
                        [half - 0.05, -0.61],
                        [half - 0.06, -0.72],
                        [-half + 0.06, -0.72],
                        [-half + 0.05, -0.61],
                        [-half - 0.03, -0.60],
                        [-half, -0.10],
                    ],
                    z,
                );
            }
            jacket.block(Coat::Bright, [0.30, 0.04, 0.056], [0.0, -0.46, -0.025]);
            w.set(&jacket, [x, 1.66, -0.05], id_quat());
        }
        let mut tin = Draw::new();
        tin.block(
            [Coat::Bright, Coat::Green, Coat::Red][k % 3],
            [0.26, 0.13, 0.17],
            [0.0, 0.065, 0.0],
        );
        tin.block(Coat::Steel, [0.10, 0.02, 0.025], [0.0, 0.15, 0.0]);
        for e in [-1.0, 1.0] {
            tin.block(Coat::Steel, [0.015, 0.03, 0.025], [e * 0.045, 0.14, 0.0]);
        }
        if k != 4 {
            w.set(&tin, [x + 0.03, 2.037, -0.14], quat_y(0.2 * (k % 3) as f32));
        }
    }
    let mut parts = vec![w.here()];
    for (k, x) in row(7, 0.49).enumerate() {
        let coat = paints[k];
        // It hangs by its band, its crown to the room.
        let at = [x, 1.70, -0.13];
        parts.push(tipped(
            cut_round(
                &[
                    (0.155, 0.0),
                    (0.160, 0.015),
                    (0.130, 0.025),
                    (0.122, 0.08),
                    (0.085, 0.135),
                    (0.0, 0.155),
                ],
                16,
                at,
                coat,
            ),
            quat_x(-1.15),
        ));
    }
    carried(parts, [wall, 0.0, -0.62], quat_y(-FRAC_PI_2), 1.0)
}

/// Pipes along the right wall by what they carry, with a wheel on two.
fn pipes() -> Vec<Generator> {
    let wall = HALF[0] - THICK;
    let z = HALF[1] - THICK;
    let mut parts = Vec::new();
    for (k, coat) in [Coat::Yellow, Coat::Blue, Coat::Red]
        .into_iter()
        .enumerate()
    {
        let y = 2.84 + 0.105 * k as f32;
        parts.extend(pipe(
            &[
                [wall - 0.10, y, -z + 0.02],
                [wall - 0.10, y, z - 0.20 - 0.12 * k as f32],
                [wall - 0.10, 0.95, z - 0.20 - 0.12 * k as f32],
            ],
            0.10,
            0.036,
            coat,
        ));
    }
    parts.extend(valve([wall - 0.10, 1.55, z - 0.44], [-1.0, 0.0, 0.0], 0.08));
    parts
}

fn furniture(joinery: &Joinery) -> Vec<Generator> {
    let [x, z] = HALF.map(|half| half - THICK);
    let mut parts = tables(joinery);
    parts.extend(counter());
    parts.extend(range());
    parts.extend(hooks());
    parts.extend(pipes());
    // White tiles to the height of a hand, a line of green over them.
    let tiles =
        || -> SovereignMaterialSettings { diaper([0.80, 0.78, 0.68], [0.72, 0.71, 0.62], 0.30) };
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.03, 1.10, 2.0 * z],
            [e * x, 0.55, 0.0],
            tiles(),
        )));
        w.block(
            Coat::Green,
            [0.044, 0.09, 2.0 * z + 0.01],
            [e * x, 1.14, 0.0],
        );
    }
    for (mid, wide) in [
        ((DOOR.x - 0.90 - x) / 2.0, x + DOOR.x - 0.90),
        ((x + DOOR.x + 0.92) / 2.0, x - DOOR.x - 0.92),
    ] {
        parts.push(firm(slab([wide, 0.86, 0.03], [mid, 0.43, -z], tiles())));
    }
    // A board by the back window with what there is today, in pictures.
    let today = [-1.40, 1.85, z - 0.03];
    w.block(Coat::Wood, [0.60, 0.92, 0.04], today);
    w.block(Coat::Dark, [0.52, 0.84, 0.05], today);
    let before = |x: f32, y: f32| plus(today, [x, y, -0.030]);
    let mut fish = Draw::new();
    fish.sheet(
        Coat::White,
        &[
            [-0.17, 0.0],
            [-0.08, 0.055],
            [0.04, 0.05],
            [0.10, 0.01],
            [0.17, 0.06],
            [0.17, -0.06],
            [0.10, -0.01],
            [0.04, -0.05],
            [-0.08, -0.055],
        ],
        0.0,
    );
    w.set(&fish, before(0.0, 0.26), id_quat());
    w.sheet_turned(
        Coat::Yellow,
        &[[-0.15, 0.03], [-0.11, -0.07], [0.11, -0.07], [0.15, 0.03]],
        before(0.0, 0.0),
        id_quat(),
    );
    for dx in [-0.07, 0.0, 0.07] {
        w.block(Coat::White, [0.014, 0.08, 0.004], before(dx, 0.09));
    }
    w.sheet_turned(
        Coat::Red,
        &arc([0.0; 2], 0.07, [0.0, TAU * 0.93], 14),
        before(0.0, -0.25),
        id_quat(),
    );
    w.block(Coat::Fresh, [0.014, 0.05, 0.004], before(0.01, -0.16));
    // The enamel lamps, each from a chord of the trusses.
    for (at, lamp) in [
        (
            [TABLES[0], 2.12, TRUSSES[0]],
            Some(Lamp::Bulb { over: 2.0 }),
        ),
        (
            [TABLES[1], 2.12, TRUSSES[0]],
            Some(Lamp::Bulb { over: 2.0 }),
        ),
        ([0.35, 2.14, TRUSSES[2]], None),
        ([1.95, 2.14, TRUSSES[2]], Some(Lamp::Bulb { over: 2.0 })),
    ] {
        parts.extend(shade(at, 0.27, lamp));
        let (low, high) = (at[1] + 0.24, SPRING - 0.10);
        parts.push(drum(
            0.012,
            high - low,
            6,
            [at[0], (low + high) / 2.0, at[2]],
            Coat::Steel,
        ));
    }
    parts.push(w.here());
    burning(parts)
}

/// What stands about the house: the lamp, a bench under the window, and
/// behind it the chimney, the gas, and what waits to be taken away.
fn yard(joinery: &Joinery) -> Vec<Generator> {
    let [_, z] = HALF;
    let mut parts = bracket(
        [DOOR.x + 1.08, FLOOR + 2.20, -z - 0.02],
        0.0,
        0.45,
        Some(Lamp::Bulb { over: 2.2 }),
    );
    parts.extend(carried(
        joinery.bench(2.3, 3),
        [1.10, FLOOR, -z - 0.42],
        id_quat(),
        1.0,
    ));
    let mut w = Draw::new();
    w.set(
        &mug(Coat::White),
        [1.95, FLOOR + 0.46, -z - 0.40],
        quat_y(0.6),
    );
    parts.push(w.here());
    // Two drums cut down and planted.
    for (x, turn) in [(-3.30, 0.3), (3.30, 1.2)] {
        let at = [x, FLOOR, -z - 0.48];
        parts.push(firm(cut_round(
            &[
                (0.0, 0.0),
                (0.29, 0.0),
                (0.29, 0.20),
                (0.31, 0.22),
                (0.29, 0.24),
                (0.29, 0.50),
                (0.26, 0.50),
                (0.26, 0.45),
                (0.0, 0.45),
            ],
            18,
            at,
            if x < 0.0 { Coat::Blue } else { Coat::Red },
        )));
        let mut blade = Draw::new();
        blade.petal(
            Coat::Grass,
            &[[0.02, 0.0, 0.03], [0.10, 0.34, 0.04], [0.26, 0.56, 0.0]],
        );
        let mut inner = Draw::new();
        inner.petal(
            Coat::Fresh,
            &[[0.0, 0.0, 0.03], [0.04, 0.44, 0.03], [0.12, 0.72, 0.0]],
        );
        let mut tuft = Draw::new();
        tuft.round(&blade, 9, turn);
        tuft.round(&inner, 6, turn + 0.4);
        parts.push(tuft.part(plus(at, [0.0, 0.43, 0.0]), id_quat()));
    }
    parts.extend(chimney([2.20, 0.0, z + 0.42], 0.34, 7.4, Coat::Buff));
    parts.push(fx::stack_vent([2.20, 7.5, z + 0.42], 0xCA3));
    parts.extend(case([0.8, 0.62, 0.55], [-0.2, FLOOR, z + 0.42], 0.06));
    parts.extend(case(
        [0.5, 0.42, 0.45],
        [-0.25, FLOOR + 0.62, z + 0.42],
        -0.15,
    ));
    for (x, coat) in [(-1.62, Coat::Yellow), (-1.17, Coat::White)] {
        let at = [x, FLOOR, z + 0.26];
        parts.push(firm(cut_round(
            &[
                (0.0, 0.0),
                (0.17, 0.0),
                (0.19, 0.03),
                (0.19, 1.10),
                (0.13, 1.24),
                (0.05, 1.28),
                (0.05, 1.38),
                (0.0, 1.38),
            ],
            16,
            at,
            coat,
        )));
    }
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let size = [2.0 * x + 0.50, 2.0 * z + 1.95];
    let mid = -0.15;
    let sole = firm(slab(
        [size[0], FLOOR + 0.05, size[1]],
        [0.0, (FLOOR - 0.05) / 2.0, mid],
        Coat::Setts,
    ));
    let joinery = Joinery {
        board: Coat::Deal(0.17).into(),
        leg: Coat::Steel.into(),
        pad: None,
    };
    let mut parts = vec![
        footing(size[0], size[1], [0.0, mid], CLEARANCE),
        firm(slab(
            [2.0 * (x - THICK) + 0.04, 0.02, 2.0 * (z - THICK) + 0.04],
            [0.0, FLOOR + 0.002, 0.0],
            diaper([0.52, 0.42, 0.29], [0.30, 0.115, 0.075], 0.34),
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 1.9, Coat::Concrete),
        [DOOR.x, 0.0, mid - size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(door());
    parts.extend(roof());
    parts.extend(yard(&joinery));
    parts.extend(carried(
        furniture(&joinery),
        [0.0, FLOOR + 0.012, 0.0],
        id_quat(),
        1.0,
    ));
    parts.push(keeper(
        [1.1, FLOOR, 2.05],
        1.0,
        ThemeArchetype::IndustrialPark,
        0xCA4,
    ));
    nest(sole, bind_tight(massed(parts)))
}
