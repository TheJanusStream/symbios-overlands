//! Chitinous hive - the Alien-Organic landmark. A tower of living light
//! clad in rows of beetles' wing cases that lie over one another like
//! shingles and lift at their tips, with a line of light under every row;
//! six ivory ribs spring from the ground to lean on it, four chimneys
//! breathe at its crown, and at its foot (`-Z`) a mouth stands open round a
//! lit throat, teeth in its lips and its tongue out for a step.
//!
//! The rows hang on the body's own outline ([`BODY`], [`body_at`]): a case
//! is given heights and asks the outline how far out the wall is there.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, cone, footing_disc, id_quat, lathe, nest, prim, prim_scaled, quat_x, solid, torus,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, GeneratorKind, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::fx;
use super::growth::{
    Veins, blade, breathing, brood, creep, egg, faint_lamp, firm, flesh, ivory, lamp, lump, mound,
    petal, planted, plus, round, sepals, shining, skirt, step, swaying, turns, up_along, veined,
    vine, wing_case,
};

/// Spacing circle the settlement keeps round the hive.
const CLEARANCE: f32 = 9.0;

/// The body's outline: how far out its wall stands, and at what height.
const BODY: [(f32, f32); 10] = [
    (2.95, 0.0),
    (3.40, 1.0),
    (3.45, 2.0),
    (3.05, 3.3),
    (2.45, 4.6),
    (2.05, 5.8),
    (1.75, 7.0),
    (1.42, 8.1),
    (1.12, 9.0),
    (0.95, 9.5),
];

/// The rows of wing cases: the heights each hangs from and down to, how
/// many go round, and how far their tips lift off the wall.
const ROWS: [([f32; 2], usize, f32); 7] = [
    ([2.35, 0.55], 9, 0.62),
    ([3.75, 2.10], 9, 0.66),
    ([5.10, 3.55], 8, 0.60),
    ([6.35, 4.95], 7, 0.54),
    ([7.50, 6.20], 7, 0.46),
    ([8.55, 7.40], 6, 0.40),
    ([9.45, 8.50], 5, 0.34),
];

/// The chimneys: where each stands on the crown, its height and radius.
const CHIMNEYS: [([f32; 2], f32, f32); 4] = [
    ([0.0, 0.0], 3.0, 0.62),
    ([0.72, 0.50], 1.75, 0.44),
    ([-0.78, 0.28], 2.1, 0.47),
    ([0.05, -0.82], 1.25, 0.42),
];
const CROWN: f32 = 9.2;

/// The middle of the mouth.
const MOUTH: [f32; 3] = [0.0, 1.90, -3.42];

/// The brood at its foot: which way, how far out, and its size.
const YOUNG: [(f32, f32, f32); 6] = [
    (-0.60, 5.0, 0.62),
    (-2.50, 5.0, 0.70),
    (-2.15, 5.65, 0.45),
    (0.52, 4.7, 0.55),
    (2.62, 4.8, 0.60),
    (1.57, 4.75, 0.50),
];

/// How far out the body's wall stands at height `y`.
fn body_at(y: f32) -> f32 {
    BODY.windows(2)
        .find(|pair| y <= pair[1].1)
        .map_or(BODY[BODY.len() - 1].0, |pair| {
            let [(r0, y0), (r1, y1)] = [pair[0], pair[1]];
            r0 + (r1 - r0) * ((y - y0) / (y1 - y0)).max(0.0)
        })
}

pub struct ChitinousHive;

impl CatalogueEntry for ChitinousHive {
    fn slug(&self) -> &'static str {
        "chitinous_hive"
    }
    fn name(&self) -> &'static str {
        "Chitinous Hive"
    }
    fn description(&self) -> &'static str {
        "Tower of living light clad in beetles' wing cases, ivory ribs round it and a mouth at its foot."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A ring round the Y axis of its own mesh.
fn ring(
    minor: f32,
    major: f32,
    [sides, segments]: [u32; 2],
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    let mut kind = torus(minor, major, material);
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut kind
    {
        (*minor_resolution, *major_resolution) = (sides, segments);
    }
    kind
}

/// The body, and the rows of wing cases that clad it.
fn body() -> Vec<Generator> {
    let light = Veins {
        skin: [0.045, 0.010, 0.035],
        scale: 0.38,
        width: 0.12,
        power: 1.5,
        ..Veins::SEAMS
    };
    let mut outline = BODY.to_vec();
    outline.extend([(0.7, 9.7), (0.0, 9.75)]);
    let mut parts = vec![prim(
        solid(lathe(&outline, 32, true, light.material())),
        [0.0; 3],
        id_quat(),
    )];
    for (j, ([high, low], n, lift)) in ROWS.into_iter().enumerate() {
        let y = low - 0.12;
        let line = ring(0.075, body_at(y) + 0.05, [6, 36], faint_lamp());
        parts.push(prim(line, [0.0, y, 0.0], id_quat()));
        let tall = high - low;
        let wide = TAU * body_at((low + high) * 0.5) / n as f32;
        let reach = lift * 1.42 * (1.0 + 0.10 * step(j, 1, 3, 1.0));
        for i in 0..n {
            let turn = TAU * (i as f32 + 0.5) / n as f32 + FRAC_PI_2;
            // The mouth takes the front of the two lowest rows.
            let from_front = ((turn + FRAC_PI_2 + PI).rem_euclid(TAU) - PI).abs();
            if j < 2 && from_front < 0.50 {
                continue;
            }
            let case = [
                [body_at(high) - 0.12, high + 0.12, 0.05],
                [body_at(high - 0.3 * tall) + 0.12, high - 0.28 * tall, 0.10],
                [body_at(high - 0.6 * tall) + 0.30, high - 0.60 * tall, 0.105],
                [
                    body_at(low + 0.15 * tall) + lift * 0.80,
                    low + 0.20 * tall,
                    0.070,
                ],
                [body_at(low) + reach, low - 0.08, 0.0],
            ];
            let hue = wing_case(i * 2 + j * 3);
            let case = blade(turn, &case, wide * 0.56 / 0.105, [10, 4], hue);
            parts.push(if j < 3 { firm(case) } else { case });
        }
    }
    parts
}

/// The six ribs, each rooted in a knuckle and tied to the body by a strand;
/// every other one carries a hanging lantern.
fn ribs() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, turn) in turns(6) {
        let g = if i % 2 == 1 { 1.0 } else { 0.90 };
        let at = |out: f32, y: f32, thick: f32| {
            let [x, y, z] = round(turn, out, y);
            [x, y, z, thick]
        };
        let rib = [
            at(5.15, -0.3, 0.36),
            at(5.35, 1.3, 0.33),
            at(5.05, 3.2 * g, 0.285),
            at(4.20, 5.0 * g, 0.235),
            at(3.25, 6.7 * g, 0.19),
            at(2.85, 8.3 * g, 0.14),
            at(3.15, 9.8 * g, 0.085),
            at(3.85, 11.0 * g, 0.0),
        ];
        parts.push(firm(vine(&rib, [10, 4], ivory())));
        parts.push(lump(
            round(turn, 5.15, 0.12),
            [0.64, 0.50, 0.64],
            [8, 16],
            flesh(),
        ));
        let strand = [
            at(3.35 * g, 7.25 * g, 0.11),
            at(2.5, 6.9 * g, 0.075),
            at(1.5, 7.15 * g, 0.12),
        ];
        parts.push(vine(&strand, [7, 4], flesh()));
        let y = 5.0 * g;
        parts.push(lump(
            round(turn, 4.20, y),
            [0.33, 0.13, 0.33],
            [6, 14],
            flesh(),
        ));
        if i % 2 == 0 {
            let hook = [
                at(4.20, y, 0.06),
                at(4.70, y + 0.05, 0.045),
                at(4.86, y - 0.50, 0.03),
            ];
            parts.push(vine(&hook, [6, 3], flesh()));
            parts.push(lantern(round(turn, 4.86, y - 0.45), 60.0 * i as f32));
        }
    }
    parts
}

/// An egg of light hanging from `at` by a stub of its own, which it sways
/// about.
fn lantern(at: [f32; 3], phase: f32) -> Generator {
    let light = Veins {
        skin: [0.02, 0.26, 0.26],
        power: 1.7,
        ..Veins::STAR
    };
    let hung = planted(
        egg(0.34, 1.08, 14, light.material()),
        plus(at, [0.0, -1.05, 0.0]),
        id_quat(),
    );
    let stub = lump(at, [0.09, 0.07, 0.09], [6, 10], flesh());
    swaying(nest(stub, vec![hung]), 5.0, phase)
}

/// The chimneys, a breath of light in each and four cases round its lip.
fn chimneys() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (k, ([x, z], h, r)) in CHIMNEYS.into_iter().enumerate() {
        let foot = [x, CROWN, z];
        let flue = [
            (r * 1.30, -0.7),
            (r * 1.02, h * 0.35),
            (r * 0.76, h * 0.74),
            (r * 0.96, h * 0.95),
            (r * 1.12, h),
            (r * 0.95, h * 0.99),
            (r * 0.62, h * 0.90),
            (0.0, h * 0.94),
        ];
        parts.push(prim(lathe(&flue, 16, true, flesh()), foot, id_quat()));
        let breath = lump(
            [x, CROWN + h * 0.985, z],
            [r * 0.80, 0.22, r * 0.80],
            [8, 14],
            lamp(),
        );
        let breath = breathing(breath, 0.12, 4.0, 90.0 * k as f32);
        parts.push(if k == 0 {
            shining(breath, Lamp::Beacon { over: 6.0 }, 1.0)
        } else {
            breath
        });
        let case = [
            [r * 0.92, h * 0.40, 0.06 * r],
            [r * 1.02, h * 0.74, 0.12 * r],
            [r * 1.42, h, 0.11 * r],
            [r * 1.95, h * 1.10, 0.0],
        ];
        for (i, turn) in turns(4) {
            let case = blade(turn + k as f32, &case, 5.8, [8, 4], wing_case(i + k));
            parts.push(planted(case, foot, id_quat()));
        }
    }
    parts
}

/// The mouth: two rings of lip, the lit throat, twelve teeth and the tongue.
fn mouth() -> Vec<Generator> {
    let upright = quat_x(FRAC_PI_2 - 0.05);
    let [x, y, z] = MOUTH;
    let throat = Veins {
        glow: [1.0, 0.16, 0.40],
        skin: [0.10, 0.01, 0.04],
        scale: 0.6,
        width: 0.16,
        power: 1.6,
        roughness: 0.25,
        ..Veins::BROOD
    };
    let throat = lump(
        [x, y, z + 0.14],
        [0.84, 1.20, 0.42],
        [14, 22],
        throat.material(),
    );
    let throat = breathing(throat, 0.05, 4.5, 0.0);
    let mut parts = vec![
        prim_scaled(
            ring(0.38, 1.02, [10, 28], petal()),
            MOUTH,
            upright,
            [1.0, 1.0, 1.42],
        ),
        prim_scaled(
            ring(0.24, 0.74, [8, 24], flesh()),
            [x, y, z - 0.16],
            upright,
            [1.0, 1.0, 1.46],
        ),
        shining(throat, Lamp::Beacon { over: 2.0 }, -0.2),
    ];
    for (_, turn) in turns(12) {
        let (s, c) = (turn + TAU / 24.0).sin_cos();
        let long = if s.abs() > 0.55 { 0.46 } else { 0.28 };
        parts.push(prim(
            cone(0.08, long, 7, ivory()),
            [
                x + 0.90 * c * (1.0 - long * 0.30),
                y + 1.30 * s * (1.0 - long * 0.26),
                z - 0.38,
            ],
            up_along([-c, -s * 1.1, -0.35]),
        ));
    }
    let tongue = [
        [3.2, 0.75, 0.10],
        [3.8, 0.74, 0.16],
        [4.5, 0.45, 0.17],
        [5.2, 0.10, 0.12],
        [5.9, -0.10, 0.02],
    ];
    parts.push(firm(blade(-FRAC_PI_2, &tongue, 5.0, [12, 6], petal())));
    parts
}

fn build_tree() -> Generator {
    let mut parts = skirt([3.9, 0.9], 11, 1.42, 0.36, 400);
    parts.extend(body());
    parts.extend(ribs());
    parts.extend(chimneys());
    parts.extend(mouth());
    for (i, (turn, out, size)) in YOUNG.into_iter().enumerate() {
        let foot = round(turn, out, 0.05);
        let lean = up_along(round(turn, 0.22, 1.0));
        let skin = if i % 3 == 2 { brood() } else { veined() };
        let young = planted(egg(size, size * 2.5, 18, skin), foot, lean);
        parts.push(breathing(young, 0.025, 4.8, 60.0 * i as f32));
        let shape = [size, size * 2.5];
        parts.extend(sepals(foot, lean, shape, 3, 3.8, turn, wing_case(i)));
    }
    let mut hive = nest(mound([3.9, 0.95], 0.62, 14, 51, 40, creep()), parts);
    // Buried footing under the body, so a hive on a slope shows plinth, not
    // daylight, under its downhill edge.
    attach(&mut hive, footing_disc(2.45, CLEARANCE));
    attach(&mut hive, fx::spore_drift([0.0, 2.0, 4.0], 0x0A11_8112));
    hive.audio = fx::bio_pulse();
    hive
}
