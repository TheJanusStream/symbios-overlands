//! Cacao house - a Mesoamerican secondary one walks into (#2174). Plain
//! lime walls under a heavy painted frieze, as the hill towns of the west
//! built them, a pierced comb on the roof, and a doorway that narrows upward
//! in steps, its woven curtain drawn aside for who comes. Two braziers burn
//! before it and a cacao tree stands by, its pods on the bare stem.
//!
//! Within, the walls lean together in steps to a painted sky. One sits on
//! stone benches with mats, at low round tables, and looks at the far wall:
//! the tree of the world with a quetzal on it and a jaguar on either side,
//! who drink too. Before them a tall jar hangs tipped from a pole and pours
//! the chocolate from high up into a broad bowl, for that is what makes it
//! foam.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::items::fx::fire::as_smoke;
use crate::items::indoors::{
    OVER, Opening, Wall, burning, keeper, massed, pane, ringed, row, slid, stoop,
};
use crate::items::solarpunk::plants::{Garden, Plant};
use crate::items::util::{
    attach, boss, carried, drum, finish, firm, footing, glow, id_quat, jitter, limb, plus, prim,
    quat_y, quat_z, seat, slab, tipped, turns, window_card,
};
use crate::making::light::{Lamp, lit};
use crate::making::{Emitter, bind_tight};
use crate::pds::{
    EmitterShape, Fp, Fp3, Generator, GeneratorKind, ParticleBlendMode, SovereignMaterialSettings,
    SovereignPuffConfig, SovereignTextureConfig,
};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::figures::standard;
use super::fx;
use super::masonry::{blaze, brazier};

/// The terrace and the floor over the ground, and half the terrace.
const FLOOR: f32 = 0.42;
const DECK: [f32; 2] = [4.90, 3.60];
/// The room: its half width, its front and its far wall; and how thick the
/// walls are.
const SIDE: f32 = 3.95;
const NEAR: f32 = -1.75;
const FAR: f32 = 2.90;
const THICK: f32 = 0.45;
const FRONT: f32 = NEAR - THICK;
const BACK: f32 = FAR + THICK;
/// Over the floor: where the vault springs, where the frieze lies, and the
/// top of the walls.
const SPRING: f32 = 2.75;
const FRIEZE: [f32; 2] = [3.06, 4.10];
const TOP: f32 = 4.25;

/// The doorway, half as wide and as high as each of its steps leaves it.
const STEPS: [[f32; 2]; 3] = [[0.75, 2.12], [0.50, 2.42], [0.25, 2.72]];
/// A window: a square head on a narrower stem.
const WINDOW: [f32; 4] = [0.96, 1.06, 2.14, 0.24];

pub struct CacaoHouse;

impl CatalogueEntry for CacaoHouse {
    fn slug(&self) -> &'static str {
        "cacao_house"
    }
    fn name(&self) -> &'static str {
        "Cacao House"
    }
    fn description(&self) -> &'static str {
        "Chocolate house one walks into by a stepped doorway with a woven curtain: benches with mats under a painted sky, and a tall jar that pours from high before the tree of the world."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::MESO_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.3,
            min_spawn_dist: 30.0,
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
// What it is put together from
// ---------------------------------------------------------------------------

/// Flat paints the kit does not have: what is drunk, its foam, a leaf, the
/// brown of a stem and a jaguar's gold.
fn chocolate() -> SovereignMaterialSettings {
    finish([0.130, 0.042, 0.018], 0.22, 0.0)
}
fn foam() -> SovereignMaterialSettings {
    finish([0.600, 0.350, 0.190], 0.8, 0.0)
}
fn leaf() -> SovereignMaterialSettings {
    finish([0.130, 0.420, 0.100], 0.85, 0.0)
}
fn stem() -> SovereignMaterialSettings {
    finish([0.230, 0.090, 0.040], 0.9, 0.0)
}
fn fur() -> SovereignMaterialSettings {
    finish([0.840, 0.450, 0.090], 0.8, 0.0)
}

/// A point of the house: along X, over the floor, and along Z.
fn on(x: f32, up: f32, z: f32) -> [f32; 3] {
    [x, FLOOR + up, z]
}

/// A straight round bar from `a` to `b`, `ra` and `rb` thick.
fn rod(
    a: [f32; 3],
    b: [f32; 3],
    [ra, rb]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    limb(
        &[[a[0], a[1], a[2], ra], [b[0], b[1], b[2], rb]],
        [10, 2],
        coat,
    )
}

/// A bent bar as a chain of straight ones, which are bound.
fn rods(stations: &[[f32; 4]], coat: &SovereignMaterialSettings) -> Vec<Generator> {
    stations
        .windows(2)
        .map(|run| limb(run, [10, 2], coat.clone()))
        .collect()
}

/// A flat oval that faces the front, `half` its half width and height and
/// `thick` from face to back, leaned by `lean`: what a painter draws an
/// animal from. It is a drawing of its own, so that it can be bound.
fn oval(
    at: [f32; 3],
    half: [f32; 2],
    thick: f32,
    lean: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let [rx, ry] = half;
    let rules = format!(
        "Lot --> Mat(\"A\") Flat\n\
         Flat --> Translate({:.3},{ry:.3},{:.3}) Rotate(1,1,0,0) Size({:.3},{thick:.3},{:.3}) I(\"Disc\")",
        -rx,
        -thick / 2.0,
        2.0 * rx,
        2.0 * ry,
    );
    let kind = GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3([1.0, 0.0, 1.0]),
        seed: 1,
        materials: HashMap::from([("A".to_string(), coat.into())]),
        round_meshes: vec!["Disc".to_string()],
        // Never drawn: nothing of a painting is solid.
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, at, quat_z(lean))
}

/// A cacao pod, its stem at `at`, `long`, hanging along `down`.
fn pod(at: [f32; 3], down: [f32; 3], long: f32, coat: Coat) -> Vec<Generator> {
    let on = |t: f32| [0, 1, 2].map(|i| at[i] + down[i] * long * t);
    let r = long * 0.23;
    vec![
        rod(on(0.0), on(0.30), [r * 0.45, r], coat),
        rod(on(0.30), on(0.62), [r, r * 0.86], coat),
        rod(on(0.62), on(1.0), [r * 0.86, r * 0.16], coat),
    ]
}

/// A tall painted cup of the kind lords were buried with: `r` and `h` its
/// size, two bands round it and foam in its mouth.
fn cup(at: [f32; 3], [r, h]: [f32; 2], coat: Coat, band: Coat) -> Vec<Generator> {
    let up = |y: f32| plus(at, [0.0, y, 0.0]);
    vec![
        rod(up(0.0), up(h), [r * 0.90, r], coat),
        drum(r * 1.05, h * 0.16, 12, up(h * 0.86), band),
        drum(r * 1.0, h * 0.10, 12, up(h * 0.14), band),
        drum(r * 0.84, 0.014, 12, up(h + 0.002), foam()),
    ]
}

/// The step and the hook: a stair of three steps that runs out into a square
/// spiral, `size` high, its middle at `at`, climbing toward the side `e`.
fn step_fret(at: [f32; 3], size: f32, e: f32, [step, hook]: [Coat; 2]) -> Vec<Generator> {
    let s = size / 5.0;
    let bar = |x: f32, y: f32, [w, h]: [f32; 2], coat: Coat| {
        slab(
            [w * s, h * s, 0.07],
            plus(at, [e * x * s, y * s, 0.0]),
            coat,
        )
    };
    let mut parts: Vec<Generator> = (0..3)
        .map(|i| {
            let i = i as f32;
            bar(-2.9 + 0.5 * i, -2.0 + i, [3.0 - i, 0.98], step)
        })
        .collect();
    // From the stair's top over, down, back and up.
    parts.extend([
        bar(0.35, 2.05, [5.5, 0.9], hook),
        bar(2.65, 0.15, [0.9, 2.9], hook),
        bar(1.55, -0.85, [1.3, 0.9], hook),
        bar(1.35, 0.20, [0.9, 1.2], hook),
    ]);
    parts
}

// ---------------------------------------------------------------------------
// The house
// ---------------------------------------------------------------------------

/// The window of a wall, its middle at `x`.
const fn window(x: f32) -> Opening {
    Opening::window(x, WINDOW[0], [WINDOW[1], WINDOW[2]])
}

/// What makes a window out of a hole in a wall whose face is z = 0: the two
/// blocks beside its stem, a painted edge and a lattice of canes.
fn window_work(x: f32) -> Vec<Generator> {
    let [wide, sill, head, block] = WINDOW;
    let stem = (head - sill) * 0.48;
    let mut parts = vec![
        pane(
            [x, (sill + head) / 2.0, THICK * 0.55],
            [wide, head - sill],
            window_card([0.33, 0.17, 0.07], 5, 5, 0.06, 0.03),
        ),
        slab(
            [wide + 0.34, 0.13, 0.09],
            [x, head + 0.055, -0.02],
            Coat::RedPaint,
        ),
        slab(
            [wide - 2.0 * block + 0.30, 0.12, 0.10],
            [x, sill - 0.050, -0.02],
            Coat::BluePaint,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [block, stem, THICK - 0.01],
            [
                x + e * (wide - block) / 2.0,
                sill + stem / 2.0,
                THICK / 2.0 - 0.002,
            ],
            Coat::Lime,
        )));
        parts.push(slab(
            [0.13, head - sill - stem, 0.08],
            [
                x + e * (wide / 2.0 + 0.055),
                head - (head - sill - stem) / 2.0,
                -0.02,
            ],
            Coat::RedPaint,
        ));
    }
    parts
}

/// The doorway's two steps on either side and the frames round it, red in
/// blue, for the front wall's face at z = 0.
fn doorway() -> Vec<Generator> {
    let [[a, low], [b, middle], [c, high]] = STEPS;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let mut piece =
            |[x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [front, back]: [f32; 2], coat, solid| {
                let part = slab(
                    [x1 - x0, y1 - y0, back - front],
                    [e * (x0 + x1) / 2.0, (y0 + y1) / 2.0, (front + back) / 2.0],
                    coat,
                );
                parts.push(if solid { firm(part) } else { part });
            };
        let through = [0.004, THICK - 0.004];
        piece([b, a + 0.01], [low, high + 0.01], through, Coat::Lime, true);
        piece([c, b], [middle, high + 0.01], through, Coat::Lime, true);
        let proud = [-0.09, 0.02];
        for (x, y) in [
            ([a - 0.01, a + 0.20], [0.0, low + 0.20]),
            ([b - 0.01, a - 0.01], [low - 0.01, middle + 0.20]),
            ([c - 0.01, b - 0.01], [middle - 0.01, high + 0.20]),
            ([0.0, c - 0.01], [high - 0.01, high + 0.20]),
        ] {
            piece(x, y, proud, Coat::RedPaint, false);
        }
        let less = [-0.05, 0.01];
        for (x, y) in [
            ([a + 0.20, a + 0.33], [0.0, low + 0.33]),
            ([a - 0.01, a + 0.20], [low + 0.20, low + 0.33]),
            ([a - 0.01, a + 0.12], [low + 0.33, middle + 0.33]),
            ([b - 0.01, a - 0.01], [middle + 0.20, middle + 0.33]),
            ([b - 0.01, b + 0.12], [middle + 0.33, high + 0.33]),
            ([0.0, b - 0.01], [high + 0.20, high + 0.33]),
        ] {
            piece(x, y, less, Coat::BluePaint, false);
        }
    }
    parts
}

/// The four walls with their holes, a red foot all round them.
fn walls() -> Vec<Generator> {
    let wide = 2.0 * (SIDE + THICK);
    let door = Opening::door(0.0, 2.0 * STEPS[0][0], STEPS[2][1]);
    let mut front = Wall {
        wide,
        tall: TOP,
        thick: THICK,
        openings: &[window(-2.70), door, window(2.70)],
    }
    .of(Coat::Lime, Coat::Lime);
    front.extend(window_work(-2.70));
    front.extend(window_work(2.70));
    front.extend(doorway());
    let end = STEPS[0][0] + 0.34;
    for e in [-1.0, 1.0] {
        let long = wide / 2.0 + 0.05 - end;
        let x = e * (end + long / 2.0);
        front.push(firm(slab([long, 0.62, 0.10], [x, 0.31, -0.01], Coat::Red)));
        front.push(slab(
            [long, 0.07, 0.12],
            [x, 0.655, -0.01],
            Coat::OchrePaint,
        ));
    }
    let mut parts = carried(front, on(0.0, 0.0, FRONT), id_quat(), 1.0);
    // The far wall, from behind.
    let mut back = Wall {
        wide,
        tall: TOP,
        thick: THICK,
        openings: &[],
    }
    .of(Coat::Lime, Coat::Lime);
    back.push(firm(slab(
        [wide + 0.10, 0.62, 0.10],
        [0.0, 0.31, -0.01],
        Coat::Red,
    )));
    parts.extend(carried(back, on(0.0, 0.0, BACK), quat_y(PI), 1.0));
    for e in [-1.0, 1.0] {
        let mut side = Wall {
            wide: FAR - NEAR,
            tall: TOP,
            thick: THICK,
            openings: &[window(0.0)],
        }
        .of(Coat::Lime, Coat::Lime);
        side.extend(window_work(0.0));
        side.push(firm(slab(
            [BACK - FRONT - 0.05, 0.60, 0.10],
            [0.0, 0.31, -0.01],
            Coat::Red,
        )));
        parts.extend(carried(
            side,
            on(e * (SIDE + THICK), 0.0, (NEAR + FAR) / 2.0),
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts
}

/// The frieze round the house between its two cornices, and the roof's edge.
fn frieze() -> Vec<Generator> {
    let [low, high] = FRIEZE;
    let wide = 2.0 * (SIDE + THICK);
    let deep = BACK - FRONT;
    let middle = (FRONT + BACK) / 2.0;
    let mid = (low + high) / 2.0;
    let tall = high - low;
    let mut parts = vec![firm(slab(
        [wide + 0.36, 0.20, deep + 0.36],
        on(0.0, TOP + 0.10, middle),
        Coat::Lime,
    ))];
    // A face of it `long`, for a wall whose face is z = 0.
    let face = |long: f32, frets: &[(f32, f32)], n: usize| {
        let mut parts = vec![
            firm(slab(
                [long + 0.02, tall, 0.10],
                [0.0, mid, -0.01],
                Coat::CarvedBlue,
            )),
            firm(slab(
                [long + 0.10, 0.17, 0.22],
                [0.0, low - 0.02, -0.03],
                Coat::Lime,
            )),
            slab(
                [long + 0.06, 0.16, 0.20],
                [0.0, high + 0.05, -0.03],
                Coat::RedPaint,
            ),
        ];
        // A cord of round stones on the upper cornice.
        for (i, x) in row(n, long / n as f32).enumerate() {
            let coat = [Coat::OchrePaint, Coat::LimePaint][i % 2];
            parts.push(rod(
                [x, high + 0.05, -0.10],
                [x, high + 0.05, -0.155],
                [0.055, 0.050],
                coat,
            ));
        }
        for &(x, e) in frets {
            parts.extend(step_fret(
                [x, mid + 0.01, -0.075],
                0.74,
                e,
                [Coat::OchrePaint, Coat::LimePaint],
            ));
        }
        parts
    };
    let front = [
        (-3.75, 1.0),
        (-2.68, 1.0),
        (-1.61, 1.0),
        (1.61, -1.0),
        (2.68, -1.0),
        (3.75, -1.0),
    ];
    parts.extend(carried(
        face(wide, &front, 24),
        on(0.0, 0.0, FRONT),
        id_quat(),
        1.0,
    ));
    parts.extend(carried(
        face(wide, &[(-2.3, 1.0), (0.0, 1.0), (2.3, 1.0)], 12),
        on(0.0, 0.0, BACK),
        quat_y(PI),
        1.0,
    ));
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            face(deep - 0.24, &[(-1.35, e), (0.0, e), (1.35, e)], 14),
            on(e * (SIDE + THICK), 0.0, middle),
            quat_y(-e * FRAC_PI_2),
            1.0,
        ));
    }
    parts
}

/// The house's sign over its door: a cup as tall as a child, foam over its
/// brim and steam in scrolls, two pods crossed under it on either hand.
fn sign() -> Vec<Generator> {
    let at = |x: f32, y: f32, z: f32| on(x, FRIEZE[0] + 0.06 + y, FRONT - 0.20 + z);
    let mut parts = vec![
        rod(
            at(0.0, 0.10, 0.0),
            at(0.0, 0.92, 0.0),
            [0.25, 0.30],
            Coat::LimePaint,
        ),
        drum(0.315, 0.13, 16, at(0.0, 0.84, 0.0), Coat::RedPaint),
        drum(0.275, 0.09, 16, at(0.0, 0.20, 0.0), Coat::RedPaint),
        drum(0.34, 0.06, 16, at(0.0, 0.08, 0.0), Coat::OchrePaint),
    ];
    // What is painted on the cup: a stepped eye.
    for (size, z, coat) in [
        ([0.26, 0.26], -0.270, Coat::BluePaint),
        ([0.13, 0.13], -0.285, Coat::OchrePaint),
    ] {
        parts.push(tipped(
            slab([size[0], size[1], 0.04], at(0.0, 0.52, z), coat),
            quat_z(FRAC_PI_4),
        ));
    }
    for (x, y, r) in [(-0.17, 0.95, 0.13), (0.02, 0.99, 0.16), (0.19, 0.95, 0.12)] {
        parts.push(boss([r, r * 0.8, r], [6, 12], at(x, y, -0.05), foam()));
    }
    for e in [-1.0, 1.0] {
        for (x, lean, coat) in [(0.46, 0.55, Coat::OchrePaint), (0.68, 0.15, Coat::Scarlet)] {
            let down = [e * lean * 0.5, -0.9, -0.05];
            parts.extend(pod(at(e * x, 0.84, 0.02), down, 0.66, coat));
        }
        parts.push(tipped(
            slab([0.44, 0.13, 0.05], at(e * 0.60, 0.90, -0.03), Coat::Green),
            quat_z(-e * 0.35),
        ));
    }
    parts
}

/// The comb on the roof: two storeys of pierced wall that step in, and a
/// painted sun where they end.
fn comb() -> Vec<Generator> {
    let z = -0.55;
    let foot = TOP + 0.52;
    // Its plinth: the roof's edge hides what stands lower from the street.
    let mut parts = vec![firm(slab(
        [6.10, 0.40, 0.90],
        on(0.0, TOP + 0.36, z),
        Coat::Red,
    ))];
    let storeys = [(2.75, 0.0, 7, 0.38), (1.70, 0.68, 5, 0.34)];
    for (half, up, n, thick) in storeys {
        for (y, tall, coat) in [(0.08, 0.18, Coat::Lime), (0.66, 0.15, Coat::Lime)] {
            parts.push(firm(slab(
                [2.0 * half, tall, thick],
                on(0.0, foot + up + y, z),
                coat,
            )));
        }
        for (i, x) in row(n, (2.0 * half - 0.30) / (n - 1) as f32).enumerate() {
            parts.push(slab(
                [0.26, 0.46, 0.28],
                on(x, foot + up + 0.37, z),
                [Coat::RedPaint, Coat::BluePaint][i % 2],
            ));
        }
    }
    parts.push(firm(slab(
        [1.30, 0.66, 0.28],
        on(0.0, foot + 1.70, z),
        Coat::Lime,
    )));
    for e in [-1.0, 1.0] {
        for (x, up) in [(2.58, 0.735), (1.55, 1.41)] {
            parts.push(slab(
                [0.26, 0.24, 0.30],
                on(e * x, foot + up + 0.10, z),
                Coat::OchrePaint,
            ));
        }
    }
    for (r, thick, coat) in [
        (0.30, 0.44, Coat::RedPaint),
        (0.21, 0.50, Coat::OchrePaint),
        (0.10, 0.56, Coat::BluePaint),
    ] {
        parts.push(rod(
            on(0.0, foot + 1.70, z - thick / 2.0),
            on(0.0, foot + 1.70, z + thick / 2.0),
            [r; 2],
            coat,
        ));
    }
    parts
}

/// The curtain in the doorway: two halves of folds that run on a pole behind
/// the wall, woven in bands.
fn curtain() -> Vec<Generator> {
    const TALL: f32 = 2.10;
    let z = NEAR + 0.085;
    let mut parts = vec![rod(
        on(-1.72, TALL + 0.02, z),
        on(1.72, TALL + 0.02, z),
        [0.030; 2],
        stem(),
    )];
    for x in [-1.72, 1.72] {
        parts.push(drum(
            0.055,
            0.11,
            10,
            on(x, TALL + 0.02, z),
            Coat::OchrePaint,
        ));
        parts.push(slab(
            [0.06, 0.06, 0.12],
            on(x * 0.965, TALL + 0.02, z - 0.05),
            stem(),
        ));
    }
    let bands = [
        (0.0, 0.10, Coat::OchrePaint),
        (0.10, 0.34, Coat::Scarlet),
        (0.34, 0.50, Coat::Teal),
        (0.50, 0.58, Coat::LimePaint),
        (0.58, 1.02, Coat::Scarlet),
        (1.02, 1.10, Coat::LimePaint),
        (1.10, 1.26, Coat::Teal),
        (1.26, 1.34, Coat::LimePaint),
        (1.34, 1.94, Coat::Scarlet),
        (1.94, TALL - 0.05, Coat::OchrePaint),
    ];
    for e in [-1.0, 1.0] {
        let mut leaf = Vec::new();
        for (i, x) in row(7, 0.108).enumerate() {
            let (r, back) = [(0.050, 0.0), (0.042, 0.022)][i % 2];
            let at = |up: f32| on(e * 0.395 + x, 0.035 + up, z + back);
            for (from, to, coat) in bands {
                leaf.push(rod(at(from), at(to), [r; 2], coat));
            }
        }
        let panel = slab(
            [0.74, TALL - 0.06, 0.016],
            on(e * 0.395, TALL / 2.0, z + 0.012),
            Coat::Scarlet,
        );
        parts.push(slid(panel, e * 0.76, bind_tight(leaf)));
    }
    parts
}

// ---------------------------------------------------------------------------
// The room
// ---------------------------------------------------------------------------

/// The vault: four steps of stone on either side that lean together, a red
/// line on the edge of each, and a night sky between them.
fn vault() -> Vec<Generator> {
    const RISE: f32 = 0.28;
    const IN: f32 = 0.42;
    const LONG: f32 = 2.0 * SIDE + 0.10;
    let mut parts = Vec::new();
    for k in 0..4 {
        let k = k as f32;
        let out = IN * (k + 1.0);
        let y = SPRING + RISE * k;
        for (wall, e) in [(NEAR, 1.0), (FAR, -1.0)] {
            // Each stone's back ends in the wall at a depth of its own.
            let back = 0.10 + 0.02 * k;
            parts.push(firm(slab(
                [LONG, RISE + 0.02, out + back],
                on(0.0, y + RISE / 2.0 + 0.01, wall + e * (out - back) / 2.0),
                Coat::Lime,
            )));
            parts.push(slab(
                [LONG - 0.12, 0.08, 0.03],
                on(0.0, y + 0.065, wall + e * (out + 0.004)),
                [Coat::RedPaint, Coat::BluePaint][k as usize % 2],
            ));
        }
    }
    let sky = SPRING + 4.0 * RISE;
    parts.push(firm(slab(
        [LONG, 0.14, FAR - NEAR - 6.0 * IN],
        on(0.0, sky + 0.07, (NEAR + FAR) / 2.0),
        Coat::Blue,
    )));
    for (i, x) in row(15, 0.52).enumerate() {
        let z = (NEAR + FAR) / 2.0 + 0.42 * jitter(i, 5);
        let r = 0.035 + 0.020 * jitter(i, 9).abs();
        parts.push(drum(r, 0.02, 8, on(x, sky - 0.002, z), Coat::OchrePaint));
    }
    // Two beams across, as the masons left them, to hang things from.
    for x in [-2.0, -0.95, 0.95, 2.0] {
        parts.push(rod(
            on(x, SPRING + 0.16, NEAR + 0.30),
            on(x, SPRING + 0.16, FAR - 0.30),
            [0.055; 2],
            stem(),
        ));
    }
    parts
}

/// A band of glyphs `long`, its middle at the origin of a wall that faces
/// the front: painted frames with a sign in each.
fn glyphs(long: f32, n: usize) -> Vec<Generator> {
    let mut parts = vec![slab([long, 0.34, 0.03], [0.0; 3], Coat::RedPaint)];
    for (i, x) in row(n, long / n as f32).enumerate() {
        let coat = [Coat::LimePaint, Coat::OchrePaint, Coat::BluePaint][i % 3];
        parts.push(slab([0.25, 0.24, 0.03], [x, 0.0, -0.012], coat));
        let ink = if i % 3 == 2 {
            Coat::LimePaint
        } else {
            Coat::RedPaint
        };
        match i % 4 {
            0 => {
                for (w, y) in [(0.16, -0.06), (0.10, 0.0), (0.045, 0.06)] {
                    parts.push(slab([w, 0.055, 0.03], [x, y, -0.020], ink));
                }
            }
            1 => parts.push(oval([x, 0.0, -0.020], [0.075, 0.075], 0.03, 0.0, ink)),
            2 => {
                for dx in [-0.065, 0.0, 0.065] {
                    parts.push(oval([x + dx, 0.05, -0.020], [0.024; 2], 0.03, 0.0, ink));
                }
                parts.push(slab([0.18, 0.045, 0.03], [x, -0.045, -0.020], ink));
            }
            _ => parts.push(tipped(
                slab([0.11, 0.11, 0.03], [x, 0.0, -0.020], ink),
                quat_z(FRAC_PI_4),
            )),
        }
    }
    parts
}

/// The far wall: the tree of the world on a blue ground, a quetzal on it, a
/// jaguar on either side with a cup. The wall's face is z = 0.
fn painting() -> Vec<Generator> {
    let wide = 2.0 * SIDE;
    // How far before the wall what is painted `k`-th lies: a line over what
    // it is painted on.
    let out = |k: usize| -0.046 - 0.004 * k as f32;
    let mut parts = vec![
        firm(slab([wide, 0.62, 0.07], [0.0, 0.31, -0.03], Coat::Red)),
        firm(slab([wide, 1.80, 0.05], [0.0, 1.51, -0.02], Coat::Blue)),
        slab([wide, 0.07, 0.09], [0.0, 0.645, -0.03], Coat::OchrePaint),
    ];
    parts.extend(carried(
        glyphs(wide, 21),
        [0.0, 2.58, -0.03],
        id_quat(),
        1.0,
    ));
    // The tree: a stem that swells at its foot, arms in right angles that
    // curl up, as the books draw it.
    let bark = finish([0.420, 0.150, 0.060], 0.9, 0.0);
    let bar = |k: usize, [x, y]: [f32; 2], [w, h]: [f32; 2]| {
        slab([w, h, 0.03], [x, y, out(k)], bark.clone())
    };
    parts.push(bar(1, [0.0, 1.36], [0.20, 1.40]));
    parts.push(bar(2, [0.0, 0.80], [0.46, 0.22]));
    for e in [-1.0, 1.0] {
        let arms = [(1.16, 0.86, 0.34), (1.60, 1.16, 0.36), (1.98, 0.62, 0.22)];
        for (arm, (y, long, up)) in arms.into_iter().enumerate() {
            parts.push(bar(1, [e * (0.10 + long / 2.0), y], [long, 0.085]));
            parts.push(bar(
                2,
                [e * (0.10 + long - 0.045), y + up / 2.0 + 0.04],
                [0.09, up],
            ));
            parts.push(bar(
                3,
                [e * (0.10 + long - 0.19), y + up + 0.04],
                [0.38, 0.075],
            ));
            // Leaves in pairs, and a pod that hangs from the arm.
            let n = (long / 0.27) as usize;
            for i in 0..n {
                let x = e * (0.30 + 0.27 * i as f32);
                for (dy, lean) in [(0.12, 0.5), (-0.11, -0.5)] {
                    let coat = if (i + usize::from(dy > 0.0)) % 2 == 0 {
                        leaf()
                    } else {
                        finish([0.030, 0.420, 0.330], 0.85, 0.0)
                    };
                    parts.push(oval(
                        [x, y + dy, out(4 + i % 2 + 2 * arm)],
                        [0.050, 0.115],
                        0.03,
                        -e * lean,
                        coat,
                    ));
                }
            }
            let hang = [e * (long - 0.10), y - 0.03, -0.045];
            let coat = if y > 1.5 {
                Coat::OchrePaint
            } else {
                Coat::Scarlet
            };
            parts.extend(pod(hang, [0.0, -1.0, 0.0], 0.27, coat));
        }
        for (y, coat) in [(0.98, Coat::OchrePaint), (1.44, Coat::Scarlet)] {
            parts.extend(pod(
                [e * 0.10, y + 0.12, -0.05],
                [e * 0.35, -0.94, 0.0],
                0.24,
                coat,
            ));
        }
        parts.extend(carried(jaguar(e), [e * 2.55, 0.68, -0.048], id_quat(), 1.0));
    }
    parts.extend(carried(quetzal(), [0.02, 2.06, -0.060], id_quat(), 1.0));
    parts
}

/// The bird on the tree, its foot on the origin and its tail down one side.
fn quetzal() -> Vec<Generator> {
    let at = |x: f32, y: f32, k: usize| [x, y, -0.006 * k as f32];
    let mut parts = vec![
        oval(at(0.0, 0.16, 2), [0.11, 0.18], 0.03, 0.35, Coat::Green),
        oval(at(-0.055, 0.12, 3), [0.06, 0.11], 0.03, 0.35, Coat::Scarlet),
        oval(at(0.07, 0.15, 4), [0.06, 0.16], 0.03, 0.25, Coat::Teal),
        oval(at(-0.10, 0.34, 3), [0.085; 2], 0.03, 0.0, Coat::Green),
        oval(at(-0.115, 0.35, 4), [0.020; 2], 0.03, 0.0, Coat::Obsidian),
        tipped(
            slab([0.11, 0.045, 0.03], at(-0.20, 0.33, 2), Coat::OchrePaint),
            quat_z(0.2),
        ),
    ];
    for (x, lean) in [(-0.13, 0.3), (-0.08, 0.0), (-0.03, -0.35)] {
        parts.push(oval(at(x, 0.43, 2), [0.022, 0.065], 0.03, lean, Coat::Teal));
    }
    // Two feathers as long as the tree.
    for (k, (dx, long, coat)) in [(0.0, 0.92, Coat::Green), (0.07, 0.74, Coat::Teal)]
        .into_iter()
        .enumerate()
    {
        parts.push(oval(
            at(0.15 + dx, 0.05 - long * 0.42, 5 + k),
            [0.040, long / 2.0],
            0.03,
            0.10,
            coat,
        ));
    }
    parts
}

/// A jaguar that sits and drinks, its foot on the origin; on the side `e` of
/// the tree, and looks at it.
fn jaguar(e: f32) -> Vec<Generator> {
    // Drawn as it looks toward +X; the one on the right is turned over.
    let m = -e;
    let at = |x: f32, y: f32, k: usize| [m * x, y, -0.006 * k as f32];
    let part =
        |x: f32, y: f32, k: usize, half: [f32; 2], lean: f32, coat: SovereignMaterialSettings| {
            oval(at(x, y, k), half, 0.03, m * lean, coat)
        };
    let mut parts = vec![
        // Body, haunch, chest and neck.
        part(-0.12, 0.52, 0, [0.27, 0.46], -0.38, fur()),
        part(-0.16, 0.27, 1, [0.31, 0.26], 0.0, fur()),
        part(0.10, 0.10, 3, [0.27, 0.085], 0.0, fur()),
        part(0.14, 0.62, 2, [0.14, 0.25], -0.15, Coat::LimePaint.into()),
        // The head, its muzzle and its ears.
        part(0.14, 1.06, 3, [0.23, 0.20], 0.0, fur()),
        part(0.31, 0.99, 4, [0.14, 0.095], 0.0, Coat::LimePaint.into()),
        part(0.42, 1.03, 5, [0.045, 0.035], 0.0, Coat::Obsidian.into()),
        part(0.20, 1.11, 5, [0.045, 0.040], 0.0, Coat::LimePaint.into()),
        part(0.215, 1.11, 6, [0.020, 0.030], 0.0, Coat::Obsidian.into()),
        part(-0.03, 1.24, 2, [0.085; 2], 0.0, fur()),
        part(-0.03, 1.24, 4, [0.045; 2], 0.0, Coat::Scarlet.into()),
        part(0.15, 1.27, 2, [0.075; 2], 0.0, fur()),
        // A collar of jade.
        part(0.08, 0.85, 4, [0.20, 0.055], -0.15, Coat::Teal.into()),
        // The arm that holds the cup.
        part(0.24, 0.58, 4, [0.25, 0.070], 0.20, fur()),
    ];
    for (x, y, r) in [
        (-0.30, 0.34, 0.050),
        (-0.15, 0.40, 0.045),
        (-0.22, 0.20, 0.050),
        (-0.04, 0.27, 0.045),
        (-0.30, 0.62, 0.045),
        (-0.18, 0.72, 0.045),
        (-0.10, 0.56, 0.040),
        (0.02, 1.10, 0.030),
        (0.05, 1.00, 0.028),
    ] {
        parts.push(part(x, y, 6, [r, r * 0.8], 0.3, Coat::Obsidian.into()));
    }
    // The tail, the cup it holds and the steam over that.
    let run = [
        [-0.42, 0.14, 0.055],
        [-0.64, 0.16, 0.050],
        [-0.74, 0.36, 0.045],
        [-0.64, 0.54, 0.040],
        [-0.54, 0.48, 0.030],
    ]
    .map(|[x, y, r]| [m * x, y, 0.0, r]);
    parts.extend(rods(&run, &fur()));
    parts.extend([
        slab([0.15, 0.24, 0.04], at(0.49, 0.68, 6), Coat::LimePaint),
        slab([0.17, 0.05, 0.05], at(0.49, 0.77, 7), Coat::RedPaint),
        part(0.49, 0.82, 4, [0.085, 0.045], 0.0, foam()),
    ]);
    // Three feathers on its head.
    for (i, lean) in [0.9, 0.5, 0.1].into_iter().enumerate() {
        let turn: f32 = lean;
        let far = 0.28;
        parts.push(part(
            0.04 - far * turn.sin(),
            1.20 + far * turn.cos(),
            i % 2,
            [0.045, 0.20],
            turn,
            [Coat::Green, Coat::Teal, Coat::Green][i].into(),
        ));
    }
    parts
}

/// The counter's altar: a stone table with a painted panel in its face.
fn counter() -> Vec<Generator> {
    const HALF: f32 = 1.75;
    let z = 1.55;
    let mut parts = vec![
        firm(slab([2.0 * HALF, 0.86, 0.46], on(0.0, 0.43, z), Coat::Lime)),
        firm(slab(
            [2.0 * HALF + 0.18, 0.11, 0.64],
            on(0.0, 0.905, z),
            Coat::Stone,
        )),
        slab(
            [2.0 * HALF + 0.06, 0.12, 0.52],
            on(0.0, 0.06, z),
            Coat::RedPaint,
        ),
        slab(
            [2.0 * HALF - 0.14, 0.56, 0.03],
            on(0.0, 0.49, z - 0.235),
            Coat::RedPaint,
        ),
    ];
    for x in row(5, 0.66) {
        let front = z - 0.255;
        parts.push(slab(
            [0.54, 0.44, 0.03],
            on(x, 0.49, front),
            Coat::LimePaint,
        ));
        parts.push(oval(
            on(x, 0.49, front - 0.010),
            [0.17, 0.17],
            0.03,
            0.0,
            Coat::BluePaint,
        ));
        parts.extend(pod(
            on(x - 0.02, 0.62, front - 0.030),
            [0.12, -0.99, 0.0],
            0.26,
            Coat::OchrePaint,
        ));
    }
    // What stands on it: the cups, tall and painted, a basket of pods, the
    // stone for grinding with its roller.
    let top = 0.96;
    for (i, x) in [-1.55, -1.32, -1.09, -0.86].into_iter().enumerate() {
        let coat = [Coat::LimePaint, Coat::OchrePaint][i % 2];
        let band = [Coat::RedPaint, Coat::BluePaint][i / 2];
        let size = [0.075, 0.24 + 0.05 * (i % 3) as f32];
        parts.extend(cup(on(x, top, z + 0.08), size, coat, band));
    }
    for (i, x) in [-1.42, -1.16].into_iter().enumerate() {
        let coat = [Coat::BluePaint, Coat::Scarlet][i];
        parts.extend(cup(
            on(x, top, z - 0.15),
            [0.060, 0.14],
            coat,
            Coat::OchrePaint,
        ));
    }
    let basket = on(1.42, top, z);
    parts.extend(ringed(
        &[(0.15, 0.0), (0.22, 0.10), (0.21, 0.16)],
        14,
        basket,
        finish([0.47, 0.31, 0.12], 0.95, 0.0),
    ));
    parts.push(drum(
        0.225,
        0.025,
        14,
        plus(basket, [0.0, 0.10, 0.0]),
        Coat::RedPaint,
    ));
    for i in 0..6 {
        let turn = 1.05 * i as f32;
        let down = [turn.cos() * 0.93, -0.25, turn.sin() * 0.93];
        let coat = [Coat::OchrePaint, Coat::Scarlet, Coat::OchrePaint][i % 3];
        let at = plus(
            basket,
            [
                -down[0] * 0.10,
                0.20 + 0.02 * (i % 2) as f32,
                -down[2] * 0.10,
            ],
        );
        parts.extend(pod(at, down, 0.25, coat));
    }
    let stone = finish([0.30, 0.27, 0.25], 0.95, 0.0);
    parts.push(tipped(
        slab([0.46, 0.06, 0.26], on(0.84, top + 0.13, z), stone.clone()),
        quat_z(0.14),
    ));
    for (x, tall) in [(0.68, 0.12), (1.00, 0.17)] {
        parts.push(slab(
            [0.05, tall, 0.20],
            on(x, top + tall / 2.0 - 0.01, z),
            stone.clone(),
        ));
    }
    parts.push(slab(
        [0.16, 0.02, 0.20],
        on(0.74, top + 0.156, z),
        chocolate(),
    ));
    parts.push(rod(
        on(0.86, top + 0.205, z - 0.20),
        on(0.86, top + 0.205, z + 0.20),
        [0.038; 2],
        stone,
    ));
    parts
}

/// The jar that pours: slung tipped from a pole between two beams, a thread
/// of chocolate as long as an arm, and the bowl it foams up in.
fn pouring() -> Vec<Generator> {
    let z = 1.50;
    let pole = SPRING + 0.27;
    let mut parts = vec![rod(
        on(-1.12, pole, z),
        on(1.12, pole, z),
        [0.050; 2],
        stem(),
    )];
    // The jar's axis, from its foot to its lip.
    let foot = [0.66, 2.50];
    let lip = [-0.14, 2.10];
    let along = |t: f32| {
        on(
            foot[0] + (lip[0] - foot[0]) * t,
            foot[1] + (lip[1] - foot[1]) * t,
            z,
        )
    };
    let outline = [
        (0.0, 0.10),
        (0.16, 0.155),
        (0.34, 0.185),
        (0.56, 0.185),
        (0.72, 0.150),
        (0.82, 0.095),
        (0.92, 0.090),
        (1.0, 0.130),
    ];
    for (i, ring) in outline.windows(2).enumerate() {
        let coat = [
            Coat::Scarlet,
            Coat::LimePaint,
            Coat::BluePaint,
            Coat::LimePaint,
            Coat::Scarlet,
            Coat::OchrePaint,
            Coat::OchrePaint,
        ][i];
        parts.push(rod(
            along(ring[0].0),
            along(ring[1].0),
            [ring[0].1, ring[1].1],
            coat,
        ));
    }
    for (t, r) in [(0.34, 0.192), (0.56, 0.192), (0.82, 0.104)] {
        parts.push(rod(
            along(t - 0.014),
            along(t + 0.014),
            [r; 2],
            Coat::OchrePaint,
        ));
    }
    parts.push(rod(along(0.97), along(1.004), [0.108; 2], chocolate()));
    // Its slings.
    for (t, r) in [(0.25, 0.18), (0.80, 0.11)] {
        let [x, y, z] = along(t);
        for f in [-1.0, 1.0] {
            parts.push(rod(
                [x, y, z + f * r],
                [x, FLOOR + pole, z + f * 0.03],
                [0.014; 2],
                Coat::OchrePaint,
            ));
        }
        parts.push(rod(
            [x, y - r * 0.9, z - r * 0.8],
            [x, y - r * 0.9, z + r * 0.8],
            [0.020; 2],
            Coat::OchrePaint,
        ));
    }
    // The thread: it leaves the lip along the jar and falls.
    let fall = [
        on(lip[0] + 0.02, lip[1] - 0.075, z),
        on(lip[0] - 0.07, lip[1] - 0.15, z),
        on(lip[0] - 0.12, lip[1] - 0.34, z),
        on(lip[0] - 0.135, lip[1] - 0.70, z),
        on(lip[0] - 0.14, 1.19, z),
    ];
    for (i, run) in fall.windows(2).enumerate() {
        let r = [0.040, 0.032, 0.024, 0.020, 0.022];
        parts.push(rod(run[0], run[1], [r[i], r[i + 1]], chocolate()));
    }
    let bowl = on(lip[0] - 0.14, 0.96, z);
    parts.extend(ringed(
        &[(0.13, 0.0), (0.12, 0.03), (0.26, 0.11), (0.33, 0.22)],
        18,
        bowl,
        Coat::LimePaint,
    ));
    for (r, y, coat) in [
        (0.285, 0.13, Coat::Scarlet),
        (0.338, 0.215, Coat::BluePaint),
    ] {
        parts.push(drum(r, 0.03, 18, plus(bowl, [0.0, y, 0.0]), coat));
    }
    parts.push(drum(0.30, 0.02, 18, plus(bowl, [0.0, 0.226, 0.0]), foam()));
    for i in 0..9 {
        let turn = 0.70 * i as f32;
        let r = 0.075 + 0.018 * jitter(i, 2);
        let out = 0.19 + 0.02 * jitter(i, 6);
        let at = plus(bowl, [out * turn.cos(), 0.225, out * turn.sin()]);
        parts.push(rod(at, plus(at, [0.0, 0.05, 0.0]), [r, r * 0.6], foam()));
    }
    parts
}

/// A stone bench along X on the origin, its back against the wall behind it:
/// `wide`, with a mat and a roll for everybody, for `places`.
fn bench(wide: f32, places: u32) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab([wide, 0.41, 0.52], [0.0, 0.205, 0.0], Coat::Lime)),
        slab(
            [wide - 0.02, 0.13, 0.02],
            [0.0, 0.325, -0.263],
            Coat::RedPaint,
        ),
    ];
    let each = wide / places as f32;
    for (i, x) in row(places as usize, each).enumerate() {
        let coat = [Coat::Scarlet, Coat::Teal, Coat::OchrePaint][i % 3];
        parts.push(slab([each - 0.10, 0.03, 0.50], [x, 0.425, -0.015], coat));
        for (k, dx) in row(3, each * 0.27).enumerate() {
            let line = [Coat::LimePaint, Coat::OchrePaint, Coat::LimePaint][k];
            let line = if i % 3 == 2 && k == 1 {
                Coat::Scarlet
            } else {
                line
            };
            parts.push(slab([0.05, 0.03, 0.51], [x + dx, 0.429, -0.014], line));
        }
        parts.push(rod(
            [x - each * 0.34, 0.515, 0.17],
            [x + each * 0.34, 0.515, 0.17],
            [0.080; 2],
            [Coat::LimePaint, Coat::Scarlet][i % 2],
        ));
    }
    parts.push(seat([0.0, 0.445, -0.04], places));
    parts
}

/// A low round table of stone with a painted foot, and what is on it.
fn table(salt: usize) -> Vec<Generator> {
    const HIGH: f32 = 0.56;
    let mut parts = vec![
        firm(drum(
            0.24,
            HIGH - 0.06,
            14,
            [0.0, (HIGH - 0.06) / 2.0, 0.0],
            Coat::Lime,
        )),
        drum(0.25, 0.14, 14, [0.0, 0.25, 0.0], Coat::BluePaint),
        drum(0.256, 0.03, 14, [0.0, 0.34, 0.0], Coat::RedPaint),
        drum(0.256, 0.03, 14, [0.0, 0.16, 0.0], Coat::RedPaint),
        firm(drum(0.42, 0.08, 18, [0.0, HIGH - 0.04, 0.0], Coat::Stone)),
    ];
    for i in 0..3 {
        let turn = 0.9 + 2.1 * i as f32 + salt as f32;
        let at = [0.25 * turn.cos(), HIGH, 0.25 * turn.sin()];
        let coat = [Coat::LimePaint, Coat::OchrePaint, Coat::BluePaint][(i + salt) % 3];
        let band = [Coat::RedPaint, Coat::BluePaint, Coat::OchrePaint][(i + salt) % 3];
        parts.extend(cup(at, [0.050, 0.15], coat, band));
    }
    // A dish in the middle: flat cakes, or fruit.
    parts.extend(ringed(
        &[(0.07, 0.0), (0.145, 0.055)],
        14,
        [0.0, HIGH, 0.0],
        Coat::Scarlet,
    ));
    for i in 0..4 {
        let up = HIGH + 0.050 + 0.018 * i as f32;
        if salt.is_multiple_of(2) {
            let x = 0.012 * jitter(i, salt);
            parts.push(drum(
                0.11,
                0.016,
                12,
                [x, up, -x],
                finish([0.80, 0.56, 0.25], 0.9, 0.0),
            ));
        } else {
            let turn = 1.57 * i as f32;
            let at = [0.055 * turn.cos(), HIGH + 0.05, 0.055 * turn.sin()];
            let coat = [Coat::Scarlet, Coat::OchrePaint][i % 2];
            parts.push(rod(at, plus(at, [0.0, 0.07, 0.0]), [0.046, 0.030], coat));
        }
    }
    parts
}

/// A carved stool, its seat hollowed: for who sits across the table.
fn stool() -> Vec<Generator> {
    vec![
        firm(slab([0.44, 0.07, 0.34], [0.0, 0.405, 0.0], stem())),
        slab([0.46, 0.03, 0.14], [0.0, 0.446, 0.0], Coat::Scarlet),
        slab([0.08, 0.37, 0.30], [-0.14, 0.185, 0.0], Coat::OchrePaint),
        slab([0.08, 0.37, 0.30], [0.14, 0.185, 0.0], Coat::OchrePaint),
        seat([0.0, 0.46, 0.0], 1),
    ]
}

/// A shelf of cups on a wall that faces the front, its top at the origin.
fn shelf(long: f32, salt: usize) -> Vec<Generator> {
    let mut parts = vec![slab([long, 0.05, 0.26], [0.0, -0.025, -0.13], stem())];
    for x in [-0.36, 0.36] {
        parts.push(slab([0.06, 0.13, 0.18], [x * long, -0.11, -0.09], stem()));
    }
    for (i, x) in row(4, long / 4.1).enumerate() {
        let k = i + salt;
        let coat = [Coat::LimePaint, Coat::OchrePaint, Coat::Scarlet][k % 3];
        let band = [Coat::RedPaint, Coat::BluePaint, Coat::LimePaint][k % 3];
        let size = [0.085 + 0.012 * (k % 2) as f32, 0.26 + 0.07 * (k % 3) as f32];
        parts.extend(cup([x, 0.0, -0.13], size, coat, band));
    }
    parts
}

/// A hanging woven in steps, its upper edge at the origin of a wall that
/// faces the front.
fn hanging() -> Vec<Generator> {
    let mut parts = vec![
        rod([-0.48, 0.0, -0.04], [0.48, 0.0, -0.04], [0.022; 2], stem()),
        slab([0.84, 1.10, 0.02], [0.0, -0.56, -0.030], Coat::Scarlet),
        slab([0.70, 0.96, 0.02], [0.0, -0.56, -0.036], Coat::LimePaint),
    ];
    for (k, y) in [-0.34, -0.78].into_iter().enumerate() {
        for (i, half) in [0.07, 0.17, 0.27, 0.17, 0.07].into_iter().enumerate() {
            let up = y + 0.075 * (i as f32 - 2.0);
            let coat = [Coat::Teal, Coat::Scarlet][(i + k) % 2];
            parts.push(slab([2.0 * half, 0.073, 0.02], [0.0, up, -0.042], coat));
        }
    }
    for x in row(9, 0.095) {
        parts.push(rod(
            [x, -1.10, -0.030],
            [x, -1.24, -0.030],
            [0.018, 0.010],
            Coat::OchrePaint,
        ));
    }
    parts
}

/// What hangs from the beams over the tables: pods and peppers on strings,
/// by turns with gourds.
fn garlands() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, [x, z]) in [[-2.0, 0.55], [2.0, 0.55], [-2.0, -0.55], [2.0, -0.55]]
        .into_iter()
        .enumerate()
    {
        let long = [0.62, 0.62, 0.40, 0.40][i];
        let hook = on(x, SPRING + 0.13, z);
        let at = |y: f32| plus(hook, [0.0, -y, 0.0]);
        parts.push(rod(at(0.0), at(long), [0.009; 2], Coat::OchrePaint));
        for k in 0..(long / 0.10) as usize {
            let turn = 2.3 * k as f32 + i as f32;
            let down = [0.55 * turn.cos(), -0.80, 0.55 * turn.sin()];
            let y = 0.06 + 0.10 * k as f32;
            if i < 2 {
                let coat = [Coat::Scarlet, Coat::OchrePaint][k % 2];
                parts.extend(pod(at(y), down, 0.20, coat));
            } else {
                parts.push(rod(
                    at(y),
                    [0, 1, 2].map(|n| at(y)[n] + 0.16 * down[n]),
                    [0.026, 0.010],
                    Coat::Scarlet,
                ));
            }
        }
    }
    parts
}

/// A bowl of oil with a flame in it, hung by three cords over the mat: the
/// light in the middle of the room.
fn lamp() -> Vec<Generator> {
    let hook = on(0.0, SPRING + 1.05, -0.35);
    let bowl = on(0.0, 2.45, -0.35);
    let mut parts = ringed(
        &[(0.05, -0.02), (0.16, 0.05), (0.21, 0.15)],
        14,
        bowl,
        Coat::Scarlet,
    );
    parts.push(drum(
        0.217,
        0.035,
        14,
        plus(bowl, [0.0, 0.14, 0.0]),
        Coat::OchrePaint,
    ));
    parts.push(drum(
        0.19,
        0.01,
        14,
        plus(bowl, [0.0, 0.159, 0.0]),
        chocolate(),
    ));
    for (_, turn) in turns(3) {
        let rim = plus(bowl, [0.20 * turn.cos(), 0.14, 0.20 * turn.sin()]);
        parts.push(rod(rim, hook, [0.010; 2], Coat::OchrePaint));
    }
    parts.push(lit(
        boss(
            [0.055, 0.115, 0.055],
            [8, 10],
            plus(bowl, [0.0, 0.25, 0.0]),
            glow([1.0, 0.50, 0.12], 3.0),
        ),
        Lamp::Flame { over: 2.4 },
    ));
    parts
}

/// A mat on the floor in stripes, `long` on Z.
fn mat([wide, long]: [f32; 2], at: [f32; 3]) -> Vec<Generator> {
    let straw = finish([0.56, 0.36, 0.13], 0.95, 0.0);
    let mut parts = vec![slab(
        [wide, 0.016, long],
        plus(at, [0.0, 0.008, 0.0]),
        straw,
    )];
    let n = (long / 0.40) as usize;
    for (i, z) in row(n, long / n as f32).enumerate() {
        let coat = [Coat::Scarlet, Coat::Teal][i % 2];
        parts.push(slab(
            [wide - 0.16, 0.016, 0.13],
            plus(at, [0.0, 0.012, z]),
            coat,
        ));
        for (k, x) in row(4, wide * 0.21).enumerate() {
            let z = z + 0.022 * (k % 2) as f32 - 0.011;
            parts.push(tipped(
                slab(
                    [0.10, 0.016, 0.10],
                    plus(at, [x, 0.015, z]),
                    Coat::OchrePaint,
                ),
                quat_y(FRAC_PI_4),
            ));
        }
    }
    parts
}

/// The steam over the bowl.
fn steam(at: [f32; 3], seed: u64) -> Generator {
    as_smoke(
        Emitter {
            burst: 0,
            shape: EmitterShape::Cone {
                half_angle: Fp(0.20),
                height: Fp(0.05),
            },
            rate: 5.0,
            max: 14,
            life: (1.3, 2.3),
            speed: (0.14, 0.28),
            gravity: -0.02,
            accel: [0.02, 0.06, 0.0],
            drag: 0.5,
            size: (0.10, 0.34),
            start_color: [0.95, 0.90, 0.84, 0.028],
            end_color: [0.95, 0.92, 0.88, 0.0],
            blend: ParticleBlendMode::Alpha,
            sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
                seed: seed as u32,
                ..Default::default()
            }),
        }
        .at(at, seed),
    )
}

/// All that is in the room, and who pours.
fn room() -> Vec<Generator> {
    let mut parts = vault();
    parts.extend(carried(painting(), on(0.0, 0.0, FAR), id_quat(), 1.0));
    parts.extend(counter());
    parts.extend(pouring());
    parts.push(keeper(
        on(0.1, 0.0, 2.38),
        1.0,
        ThemeArchetype::Mesoamerican,
        0xC_ACA0,
    ));
    for e in [-1.0, 1.0] {
        let to_room = quat_y(e * FRAC_PI_2);
        // Along the end wall, and under the window beside the door.
        parts.extend(carried(
            bench(2.90, 3),
            on(e * (SIDE - 0.26), 0.0, -0.28),
            to_room,
            1.0,
        ));
        parts.extend(carried(
            bench(1.60, 2),
            on(e * 2.60, 0.0, NEAR + 0.26),
            quat_y(PI),
            1.0,
        ));
        for (k, [x, z]) in [[2.72, -0.44], [2.78, 1.00]].into_iter().enumerate() {
            let salt = k + usize::from(e > 0.0);
            parts.extend(carried(table(salt), on(e * x, 0.0, z), id_quat(), 1.0));
            parts.extend(carried(
                stool(),
                on(e * (x - 0.78), 0.0, z + 0.04),
                quat_y(-e * FRAC_PI_2),
                1.0,
            ));
        }
        // The end wall: cups over the bench, glyphs under the vault.
        let wall = |up: f32, z: f32| on(e * SIDE, up, z);
        parts.extend(carried(shelf(0.95, 0), wall(1.50, -0.70), to_room, 1.0));
        parts.extend(carried(hanging(), wall(2.20, 1.78), to_room, 1.0));
        parts.extend(carried(
            glyphs(FAR - NEAR - 0.06, 12),
            on(e * (SIDE - 0.012), 2.58, (NEAR + FAR) / 2.0),
            to_room,
            1.0,
        ));
        // A fire on a pedestal by the painting.
        let foot = on(e * 3.42, 0.0, 2.32);
        parts.push(firm(slab(
            [0.56, 0.40, 0.56],
            plus(foot, [0.0, 0.20, 0.0]),
            Coat::Red,
        )));
        let bowl = plus(foot, [0.0, 0.40, 0.0]);
        parts.extend(brazier(bowl, 0.66, Some(Lamp::Fire { over: 2.0 })));
        parts.push(blaze(bowl, 0.62, 0xCAC1 + e as u64));
    }
    parts.extend(garlands());
    parts.extend(lamp());
    parts.extend(mat([1.45, 2.60], on(0.0, 0.0, -0.20)));
    parts.push(steam(on(-0.28, 1.28, 1.45), 0xCAC5));
    burning(parts)
}

// ---------------------------------------------------------------------------
// Before the house and behind it
// ---------------------------------------------------------------------------

/// The cacao tree in its ring of stone, pods on its stem; a mat with beans
/// to dry; and two fires by the door.
fn before() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (x, lamp) in [(-1.72, Some(Lamp::Fire { over: 1.1 })), (1.72, None)] {
        let foot = on(x, 0.0, -2.95);
        parts.extend(brazier(foot, 0.95, lamp));
        parts.push(blaze(foot, 0.90, 0xCAC8 + u64::from(x > 0.0)));
    }
    for (e, badge) in [(-1.0, Coat::BluePaint), (1.0, Coat::RedPaint)] {
        parts.extend(standard(on(e * 2.62, 0.0, -3.30), 2.9, badge));
    }
    let tree = on(-3.98, 0.0, -2.92);
    parts.push(firm(slab(
        [1.10, 0.30, 1.00],
        plus(tree, [0.0, 0.15, 0.0]),
        Coat::Stone,
    )));
    parts.push(slab(
        [0.90, 0.03, 0.80],
        plus(tree, [0.0, 0.305, 0.0]),
        finish([0.10, 0.055, 0.030], 1.0, 0.0),
    ));
    parts.push(
        Garden::new(0xCACA)
            .with(Plant::Lemon(2.5), plus(tree, [0.0, 0.31, 0.0]), 20.0)
            .grown(),
    );
    // A straight stem within the tree's own: the pods grow out of it.
    parts.push(rod(
        plus(tree, [0.0, 0.29, 0.0]),
        plus(tree, [0.0, 1.46, 0.0]),
        [0.060, 0.038],
        stem(),
    ));
    for i in 0..7 {
        let turn = 2.2 * i as f32;
        let down = [0.38 * turn.cos(), -0.92, 0.38 * turn.sin()];
        let at = plus(
            tree,
            [0.03 * turn.cos(), 0.66 + 0.12 * i as f32, 0.03 * turn.sin()],
        );
        let coat = [Coat::Scarlet, Coat::OchrePaint][i % 2];
        parts.extend(pod(at, down, 0.24, coat));
    }
    // The beans, and the jars that wait for them.
    let yard = on(3.50, 0.0, -2.98);
    parts.extend(mat([1.50, 0.80], yard));
    for i in 0..26 {
        let x = 0.62 * jitter(i, 1);
        let z = 0.30 * jitter(i, 2);
        parts.push(drum(
            0.034,
            0.030,
            7,
            plus(yard, [x, 0.034 + 0.0035 * (i % 11) as f32, z]),
            [chocolate(), stem()][i % 2].clone(),
        ));
    }
    for (x, r, coat, band) in [
        (4.42, 0.25, Coat::Scarlet, Coat::LimePaint),
        (2.50, 0.20, Coat::OchrePaint, Coat::RedPaint),
    ] {
        parts.extend(jar(on(x, 0.0, -2.62), r, coat, band));
    }
    parts
}

/// A round-bellied jar of rings, `r` at its belly.
fn jar(foot: [f32; 3], r: f32, coat: Coat, band: Coat) -> Vec<Generator> {
    let outline = [
        (0.45, 0.0),
        (0.90, 0.55),
        (1.00, 0.95),
        (0.86, 1.40),
        (0.50, 1.72),
        (0.44, 1.90),
        (0.62, 2.10),
    ]
    .map(|(w, y)| (w * r, y * r));
    let mut parts = ringed(&outline, 14, foot, coat);
    parts.push(drum(
        1.02 * r,
        0.20 * r,
        14,
        plus(foot, [0.0, 0.96 * r, 0.0]),
        band,
    ));
    parts.push(drum(
        0.54 * r,
        0.02,
        14,
        plus(foot, [0.0, 2.10 * r - 0.005, 0.0]),
        Coat::Dark,
    ));
    parts
}

/// Behind the house: a pole along the wall with pods and peppers on strings,
/// out of the sun, and a mat rolled up under it.
fn behind() -> Vec<Generator> {
    let z = BACK + 0.19;
    let mut parts = vec![rod(on(-3.3, 2.30, z), on(3.3, 2.30, z), [0.030; 2], stem())];
    for x in row(4, 2.0) {
        parts.push(rod(
            on(x, 2.29, z + 0.05),
            on(x, 2.29, BACK - 0.05),
            [0.028; 2],
            stem(),
        ));
    }
    for (i, x) in row(13, 0.47).enumerate() {
        let long = [1.05, 0.70, 0.90][i % 3];
        let at = |y: f32| on(x, 2.30 - y, z);
        parts.push(rod(at(0.0), at(long), [0.009; 2], Coat::OchrePaint));
        let coat = [Coat::Scarlet, Coat::OchrePaint, Coat::LimePaint][i % 3];
        for k in 0..(long / 0.15) as usize {
            let turn = 2.3 * k as f32 + i as f32;
            let down = [0.45 * turn.cos(), -0.88, 0.25 * turn.sin()];
            let foot = at(0.08 + 0.15 * k as f32);
            let tip = [0, 1, 2].map(|n| foot[n] + 0.25 * down[n]);
            parts.push(rod(foot, tip, [0.060, 0.018], coat));
        }
    }
    parts
}

fn build_tree() -> Generator {
    let [half, deep] = DECK;
    let mut root = footing(2.0 * half - 0.30, 2.0 * deep - 0.30, [0.0, 0.0], 6.3);
    let mut parts = vec![
        firm(slab(
            [2.0 * half - 0.06, 0.74, 2.0 * deep - 0.06],
            [0.0, -0.08, 0.0],
            Coat::Stone,
        )),
        firm(slab(
            [2.0 * half + 0.02, 0.14, 2.0 * deep + 0.02],
            [0.0, FLOOR - 0.07, 0.0],
            Coat::Paving,
        )),
    ];
    for (size, at) in [
        (
            [2.0 * half + 0.05, 0.05, 0.04],
            [0.0, FLOOR - 0.10, -deep - 0.01],
        ),
        (
            [2.0 * half + 0.05, 0.05, 0.04],
            [0.0, FLOOR - 0.10, deep + 0.01],
        ),
        ([0.04, 0.05, 2.0 * deep], [-half - 0.01, FLOOR - 0.10, 0.0]),
        ([0.04, 0.05, 2.0 * deep], [half + 0.01, FLOOR - 0.10, 0.0]),
    ] {
        parts.push(slab(size, at, Coat::RedPaint));
    }
    parts.extend(carried(
        stoop(FLOOR, 2.0, Coat::Stone),
        [0.0, 0.0, -deep],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(frieze());
    parts.extend(sign());
    parts.extend(comb());
    parts.extend(curtain());
    parts.extend(room());
    parts.extend(before());
    parts.extend(behind());
    // The kitchen's smoke, out of a vent in the roof.
    let vent = on(-2.9, TOP + 0.20, 2.2);
    parts.push(slab(
        [0.60, 0.34, 0.60],
        plus(vent, [0.0, 0.17, 0.0]),
        Coat::RedPaint,
    ));
    parts.push(slab(
        [0.70, 0.08, 0.70],
        plus(vent, [0.0, 0.36, 0.0]),
        Coat::LimePaint,
    ));
    parts.push(slab(
        [0.40, 0.03, 0.40],
        plus(vent, [0.0, 0.40, 0.0]),
        Coat::Dark,
    ));
    parts.push(fx::hearth_smoke(plus(vent, [0.0, 0.50, 0.0]), 0xCAC7));
    for part in bind_tight(massed(parts)) {
        attach(&mut root, part);
    }
    root
}
