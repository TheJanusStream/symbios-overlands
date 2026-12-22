//! Withered hive - the Alien-Organic *poor* landmark: what the
//! [`chitinous_hive`](super::chitinous_hive) leaves. Its ribs stand bare
//! round the comb it kept its young in, dry now and dropped out of true;
//! grey plates still hang from hoops of gristle at its back, the rest lie
//! where they fell, and the ring of its mouth has broken forward (`-Z`).
//! Nothing in it is lit.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    attach, cone, cylinder_tapered, footing_disc, lathe, nest, prim, quat_mul, quat_x, quat_y,
    quat_z, solid, torus, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::generator::UvMapping;
use crate::pds::{
    Fp3, Generator, GeneratorKind, SovereignCrackedEarthConfig, SovereignMaterialSettings,
    SovereignTextureConfig,
};
use crate::seeded_defaults::ThemeArchetype;

use super::growth::{
    blade, bone, finish, firm, gristle, husk, lump, mound, planted, plus, root, round, textured,
    turned, turns, up_along, vine,
};

/// Spacing circle the settlement keeps round the hive.
const CLEARANCE: f32 = 8.0;

/// Where the body's wall used to stand: how far out, and at what height.
const BODY: [(f32, f32); 6] = [
    (2.9, 0.0),
    (3.15, 1.2),
    (3.05, 2.4),
    (2.65, 3.8),
    (2.05, 5.2),
    (1.5, 6.2),
];

/// The hoops that still tie the ribs: height, from which turn to which, and
/// how thick.
const HOOPS: [(f32, [f32; 2], f32); 3] = [
    (1.9, [-0.10, 0.66], 0.10),
    (3.4, [-0.02, 0.56], 0.09),
    (4.75, [0.05, 0.47], 0.075),
];

/// The plates that still hang at its back, in rows: the heights each hangs
/// from and down to, how far its tips lift, and the turns they hang at.
const PLATES: [([f32; 2], f32, &[f32]); 3] = [
    ([2.05, 0.45], 0.45, &[0.02, 0.13, 0.24, 0.35, 0.46, 0.60]),
    ([3.55, 1.75], 0.42, &[0.075, 0.185, 0.295, 0.42]),
    ([4.90, 3.25], 0.36, &[0.13, 0.25, 0.36]),
];

/// The comb's floors: height, radius, how far each has dropped (about X and
/// about Z) and slid.
const FLOORS: [(f32, f32, [f32; 2], f32); 4] = [
    (1.25, 1.95, [0.24, -0.07], 0.0),
    (2.45, 1.70, [0.30, 0.12], 0.08),
    (3.60, 1.25, [0.36, 0.10], -0.02),
    (4.45, 0.80, [0.30, -0.16], 0.08),
];

/// The ribs, as shares of a whole one's height; the shortest have snapped.
const RIBS: [f32; 8] = [0.98, 1.05, 1.0, 0.92, 0.70, 0.88, 0.62, 0.95];
const SNAPPED: f32 = 0.8;

/// The plates that fell: where each lies, which way, its size and its tilt.
const FALLEN: [([f32; 2], f32, f32, f32); 4] = [
    ([-1.4, -4.3], 0.6, 1.0, 0.10),
    ([1.9, -3.9], 2.2, 0.85, -0.12),
    ([3.9, -3.1], 1.2, 0.7, 0.2),
    ([-4.6, -2.4], 2.9, 0.75, 0.05),
];

/// Its last brood, dried where it stood: which way, how far out, its size.
const YOUNG: [(f32, f32, f32); 3] = [(-0.2, 4.9, 0.5), (2.6, 5.0, 0.55), (3.35, 4.7, 0.42)];

/// How far out the wall stood at height `y`.
fn body_at(y: f32) -> f32 {
    BODY.windows(2)
        .find(|pair| y <= pair[1].1)
        .map_or(BODY[BODY.len() - 1].0, |pair| {
            let [(r0, y0), (r1, y1)] = [pair[0], pair[1]];
            r0 + (r1 - r0) * ((y - y0) / (y1 - y0)).max(0.0)
        })
}

pub struct WitheredHive;

impl CatalogueEntry for WitheredHive {
    fn slug(&self) -> &'static str {
        "withered_hive"
    }
    fn name(&self) -> &'static str {
        "Withered Hive"
    }
    fn description(&self) -> &'static str {
        "Bare ribs round a dry, dropped comb, the last grey plates hanging at the back, all light gone."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A wing case long dead: violet, teal or brown gone grey.
fn dead_case(i: usize) -> SovereignMaterialSettings {
    match i % 3 {
        0 => finish([0.200, 0.180, 0.215], 0.66, 0.05),
        1 => finish([0.150, 0.185, 0.185], 0.64, 0.05),
        _ => finish([0.260, 0.225, 0.185], 0.72, 0.0),
    }
}

/// The empty cells of the comb.
fn cells() -> SovereignMaterialSettings {
    textured(
        0.9,
        0.0,
        0.62,
        SovereignTextureConfig::CrackedEarth(SovereignCrackedEarthConfig {
            color_plate: Fp3([0.045, 0.033, 0.022]),
            color_crack: Fp3([0.36, 0.27, 0.16]),
            ..Default::default()
        }),
    )
}

/// What is left of its walls: the hoops and the plates on them.
fn walls() -> Vec<Generator> {
    const STEPS: usize = 12;
    let mut parts = Vec::new();
    for (y, [from, to], thick) in HOOPS {
        let hoop: Vec<[f32; 4]> = (0..=STEPS)
            .map(|i| {
                let t = i as f32 / STEPS as f32;
                let turn = TAU * (from + (to - from) * t);
                let sag = 0.12 * (i as f32 * 1.3).sin();
                let [x, y, z] = round(turn, body_at(y) + 0.18, y - sag);
                [x, y, z, thick * (1.0 - 0.5 * (t - 0.5).abs())]
            })
            .collect();
        parts.push(vine(&hoop, [7, 3], gristle()));
    }
    let hung = PLATES
        .iter()
        .flat_map(|(heights, lift, turns)| turns.iter().map(move |t| (*heights, *lift, *t)));
    for (n, ([high, low], lift, t)) in hung.enumerate() {
        let n = n + 1;
        let tall = high - low;
        let wide = TAU * body_at(low + tall * 0.5) * 0.125;
        let plate = [
            [body_at(high) + 0.10, high + 0.12, 0.045],
            [body_at(high - 0.3 * tall) + 0.20, high - 0.3 * tall, 0.095],
            [body_at(high - 0.6 * tall) + 0.32, high - 0.6 * tall, 0.10],
            [
                body_at(low + 0.2 * tall) + lift * 0.85,
                low + 0.2 * tall,
                0.065,
            ],
            [body_at(low) + lift * 1.4, low - 0.1 * (n % 3) as f32, 0.0],
        ];
        parts.push(blade(TAU * t, &plate, wide * 5.6, [10, 4], dead_case(n)));
    }
    parts
}

/// The comb: a leaning stem and its floors, the cells open on their
/// undersides.
fn comb() -> Vec<Generator> {
    const Z: f32 = 0.28;
    let stem = [
        [0.0, 0.3, 0.2, 0.42],
        [0.08, 1.6, 0.25, 0.30],
        [-0.05, 3.0, 0.35, 0.24],
        [0.12, 4.3, 0.40, 0.17],
        [0.05, 5.1, 0.42, 0.05],
    ];
    let mut parts = vec![firm(vine(&stem, [9, 4], husk()))];
    for (y, r, [about_x, about_z], x) in FLOORS {
        let tilt = quat_mul(quat_x(about_x), quat_z(about_z));
        let floor = [
            (r * 0.80, -0.20),
            (r * 0.98, -0.10),
            (r, 0.06),
            (r * 0.86, 0.18),
            (r * 0.35, 0.26),
            (0.0, 0.27),
        ];
        parts.push(prim(
            solid(lathe(&floor, 22, true, husk())),
            [x, y, Z],
            tilt,
        ));
        let mut face = cylinder_tapered(r * 0.80, 0.05, 22, 0.0, cells());
        if let Some(common) = face.common_mut() {
            common.uv_mapping = Some(UvMapping::PlanarY);
        }
        let under = plus([x, y, Z], turned(tilt, [0.0, -0.215, 0.0]));
        parts.push(prim(face, under, tilt));
    }
    parts
}

/// The ribs, each in its knuckle.
fn ribs() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, turn) in turns(RIBS.len()) {
        let (turn, g) = (turn + TAU / 16.0, RIBS[i]);
        let mut rib = vec![
            (4.15, -0.3, 0.32),
            (4.30, 1.2, 0.29),
            (3.95, 2.8 * g, 0.25),
            (3.25, 4.4 * g, 0.205),
            (2.35, 5.8 * g, 0.16),
        ];
        if g >= SNAPPED {
            rib.extend([
                (1.45, 6.75 * g, 0.105),
                (0.75, 7.15 * g, 0.055),
                (0.35, 7.15 * g, 0.0),
            ]);
        }
        let rib: Vec<[f32; 4]> = rib
            .into_iter()
            .map(|(out, y, thick)| {
                let [x, y, z] = round(turn, out, y);
                [x, y, z, thick]
            })
            .collect();
        parts.push(firm(vine(&rib, [9, 4], bone())));
        parts.push(lump(
            round(turn, 4.15, 0.10),
            [0.52, 0.42, 0.52],
            [8, 14],
            gristle(),
        ));
    }
    parts
}

/// What lies round its foot: plates, a rib, the broken mouth and the dried
/// brood.
fn fallen() -> Vec<Generator> {
    let mut parts = Vec::new();
    for ([x, z], turn, s, tilt) in FALLEN {
        let plate = [
            [-0.9 * s, 0.02, 0.03 * s],
            [-0.5 * s, 0.20 * s + 0.05, 0.095 * s],
            [0.1 * s, 0.30 * s + 0.05, 0.10 * s],
            [0.6 * s, 0.22 * s, 0.06 * s],
            [1.0 * s, 0.02, 0.0],
        ];
        let plate = blade(turn, &plate, 7.0, [10, 4], dead_case(1));
        parts.push(planted(plate, [x, 0.0, z], quat_z(tilt)));
    }
    let rib = [
        [-2.6, 0.12, -3.3, 0.12],
        [-1.6, 0.30, -3.7, 0.15],
        [-0.4, 0.22, -3.55, 0.13],
        [0.5, 0.10, -3.2, 0.07],
    ];
    parts.push(vine(&rib, [8, 4], bone()));
    let mut mouth = torus(0.26, 1.05, gristle());
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut mouth
    {
        (*minor_resolution, *major_resolution) = (8, 28);
    }
    const LIPS: [f32; 3] = [0.2, 0.34, -2.55];
    parts.push(prim(
        with_cut(mouth, [0.08, 0.80], [0.0, 1.0], 0.0),
        LIPS,
        quat_mul(quat_x(0.30), quat_y(0.9)),
    ));
    for i in 0..5 {
        let (s, c) = (TAU * (0.14 + 0.13 * i as f32) + 0.9).sin_cos();
        parts.push(prim(
            cone(0.075, 0.42, 6, bone()),
            plus(LIPS, [0.86 * c, 0.10 + 0.05 * i as f32, -0.86 * s]),
            up_along([-c, 0.35, s]),
        ));
    }
    for (turn, out, size) in YOUNG {
        let shell = [
            (0.30, -0.05),
            (0.80, 0.35),
            (0.98, 0.95),
            (0.80, 1.55),
            (0.58, 1.85),
            (0.50, 1.80),
            (0.72, 1.48),
            (0.86, 0.95),
            (0.60, 0.40),
            (0.0, 0.25),
        ]
        .map(|(r, h)| (r * size, h * size));
        parts.push(prim(
            lathe(&shell, 16, true, husk()),
            round(turn, out, 0.05),
            quat_mul(quat_y(turn), quat_z(0.18)),
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    for (i, turn) in turns(13) {
        let far = 4.7 + 0.5 * (i % 2) as f32;
        let skin = if i % 3 == 0 { husk() } else { gristle() };
        let shape = [0.30, 0.18, 0.32];
        parts.push(root(turn + 0.2, [2.2, far], shape, i + 500, 7, skin));
    }
    parts.extend(walls());
    parts.extend(comb());
    parts.extend(ribs());
    parts.extend(fallen());
    let mut hive = nest(mound([3.5, 0.75], 0.62, 13, 61, 38, gristle()), parts);
    // Buried footing under the mound, so a hive on a slope shows plinth, not
    // daylight, under its downhill edge.
    attach(&mut hive, footing_disc(1.85, CLEARANCE));
    hive
}
