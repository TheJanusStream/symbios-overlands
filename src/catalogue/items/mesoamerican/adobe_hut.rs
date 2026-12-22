//! Adobe hut - the poor Mesoamerican landmark. A Maya family's oval house:
//! mud walls on a course of field stone, one door with its leaf of poles
//! ajar, and a palm roof as high again as the walls. In its yard a
//! grindstone, two jars, maize hung over the door, an agave and a nopal.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    attach, blade, cylinder_tapered, finish, firm, footing, id_quat, jitter, lathe, nest, planted,
    plus, prim_scaled, quat_mul, quat_x, quat_y, quat_z, strut, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::generator::UvMapping;
use crate::pds::{Fp2, Generator, GeneratorKind, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, maize, render, straw};
use super::figures::{JAR, Jar, hung_cob};
use super::fx;
use super::masonry::{cushion, drum, hoop, limb, round_x, slab, tipped, tooth, worn};

/// Half the house's depth, how much longer than deep it is, and how high
/// its walls stand on their course of stone.
const DEEP: f32 = 2.35;
const OVAL: f32 = 1.85;
const WALL: f32 = 2.1;
const WALL_FOOT: f32 = 0.42;

pub struct AdobeHut;

impl CatalogueEntry for AdobeHut {
    fn slug(&self) -> &'static str {
        "adobe_hut"
    }
    fn name(&self) -> &'static str {
        "Adobe Hut"
    }
    fn description(&self) -> &'static str {
        "Oval mud-walled house under a high palm roof, maize drying over its door, a grindstone and jars in the yard."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 38.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How far the wall's front lies from the middle at `x` along the house.
fn front(x: f32) -> f32 {
    -DEEP * (1.0 - (x / (OVAL * DEEP)).powi(2)).max(0.0).sqrt()
}

/// `kind`, stretched into the house's oval, its texture laid round it.
fn oval(mut kind: GeneratorKind, y: f32, [long, deep]: [f32; 2]) -> Generator {
    if let Some(common) = kind.common_mut() {
        common.uv_mapping = Some(UvMapping::Cylindrical);
    }
    prim_scaled(kind, [0.0, y, 0.0], id_quat(), [long, 1.0, deep])
}

/// The course of stone, the mud wall, and a lime line painted round it.
fn walls() -> Vec<Generator> {
    let course = cylinder_tapered(DEEP + 0.25, 0.75, 32, 0.0, Coat::FieldStone.into());
    let mud = [
        (DEEP, 0.0),
        (DEEP - 0.02, 0.9),
        (DEEP - 0.07, WALL),
        (0.0, WALL),
    ];
    let line = [
        (DEEP - 0.10, -0.09),
        (DEEP + 0.012, -0.09),
        (DEEP + 0.008, 0.09),
        (DEEP - 0.10, 0.09),
    ];
    let mud = lathe(&mud, 32, false, Coat::Adobe.into());
    let line = lathe(&line, 32, false, Coat::LimePaint.into());
    vec![
        firm(oval(course, 0.075, [1.80, 1.0])),
        firm(oval(mud, WALL_FOOT, [OVAL, 1.0])),
        oval(line, 0.95, [OVAL, 1.0]),
    ]
}

/// The door between its two posts, its leaf of poles ajar, and a barred
/// window.
fn openings() -> Vec<Generator> {
    const F: f32 = -DEEP;
    const AJAR: f32 = 1.05;
    let mut parts = vec![
        cushion(
            [0.60, 1.02, 0.14],
            [0.2; 2],
            [8, 14],
            [-0.35, 1.42, F + 0.03],
            Coat::Dark,
        ),
        strut(
            [-1.25, 2.42, F - 0.05],
            [0.55, 2.44, F - 0.05],
            0.095,
            8,
            Coat::Timber(0.10).into(),
        ),
        cushion(
            [0.27, 0.27, 0.12],
            [0.25; 2],
            [8, 14],
            [1.95, 1.66, front(1.95) + 0.05],
            Coat::Dark,
        ),
    ];
    for x in [-1.02, 0.32] {
        parts.push(drum(
            0.085,
            2.05,
            8,
            [x, 1.42, F - 0.03],
            Coat::Timber(0.10),
        ));
    }
    let leaf = |along: f32, y: f32, out: f32| {
        [
            0.40 + along * AJAR.cos(),
            y,
            F - 0.10 - out - along * AJAR.sin(),
        ]
    };
    for i in 0..6 {
        let at = leaf(0.105 * i as f32, 1.36, 0.0);
        parts.push(drum(0.052, 1.85, 7, at, Coat::Timber(0.07)));
    }
    for y in [0.85, 1.85] {
        parts.push(strut(
            plus(leaf(0.0, y, 0.03), [-0.04, 0.0, 0.0]),
            plus(leaf(0.60, y, 0.03), [-0.04, 0.0, 0.0]),
            0.03,
            6,
            Coat::Timber(0.07).into(),
        ));
    }
    for i in 0..3 {
        let x = 1.80 + 0.15 * i as f32;
        let at = [x, 1.66, front(x) - 0.07];
        parts.push(drum(0.022, 0.56, 6, at, Coat::Timber(0.05)));
    }
    parts
}

/// The roof: five shaggy courses of palm, round at the ends as the house is,
/// a bound ridge, and the hearth's smoke out of one end.
fn roof() -> Vec<Generator> {
    const COURSES: usize = 5;
    const EAVES: f32 = 2.36;
    const RISE: f32 = 3.44;
    // How long and how deep it is at the share `t` of its height.
    let girth = |t: f32| [5.15 - 2.95 * t.powf(0.92), 3.05 - 2.93 * t.powf(0.90)];
    let mut parts = Vec::new();
    for i in 0..COURSES {
        let [from, to] = [i, i + 1].map(|n| n as f32 / COURSES as f32);
        // Each course hangs over the one below it.
        let (hang, over) = if i > 0 { (0.10, 0.17) } else { (0.0, 0.0) };
        let foot = girth(from).map(|side| side + over);
        let head = girth(to);
        let low = EAVES + RISE * from - hang;
        let tall = EAVES + RISE * to - low + 0.01;
        let palm = straw([0.52, 0.37, 0.16], 0.55);
        let mut course = cylinder_tapered(1.0, tall, 32, 0.0, palm);
        if let Some(common) = course.common_mut() {
            common.torture.taper = Fp2([0, 1].map(|side| 1.0 - head[side] / foot[side]));
        }
        parts.push(firm(oval(course, low + tall / 2.0, foot)));
    }
    let ridge = [
        [-2.62, 5.92, 0.0, 0.12],
        [-2.25, 5.84, 0.0, 0.20],
        [0.0, 5.80, 0.0, 0.21],
        [2.25, 5.84, 0.0, 0.20],
        [2.62, 5.92, 0.0, 0.12],
    ];
    parts.push(limb(&ridge, [10, 3], Coat::Rope));
    for i in 0..6 {
        let at = [-1.8 + 0.72 * i as f32, 5.81, 0.0];
        let band = hoop([0.225, 0.030], [6, 14], at, Coat::Timber(0.05));
        parts.push(tipped(band, round_x()));
    }
    parts.push(fx::hearth_smoke([1.3, 5.95, 0.0], 0x70F0_5E11));
    parts
}

/// The grindstone on its three feet with its roller, the two jars, and the
/// string of maize over the door.
fn yard() -> Vec<Generator> {
    const F: f32 = -DEEP;
    const GROUND: f32 = -0.02;
    let lava = || {
        render(
            [0.40, 0.37, 0.34],
            [0.24, 0.22, 0.20],
            [0.95, 2.0, 8.0, 1.5],
        )
    };
    let mut parts = vec![
        tipped(
            worn([0.40, 0.09, 0.70], 0.03, [-1.75, 0.24, F - 0.45], lava()),
            quat_x(-0.16),
        ),
        tipped(
            drum(
                0.045,
                0.44,
                8,
                [-1.75, 0.33, F - 0.50],
                finish([0.28, 0.26, 0.24], 0.9, 0.0),
            ),
            quat_z(FRAC_PI_2),
        ),
    ];
    for [x, z] in [[-1.62, -0.66], [-1.88, -0.66], [-1.75, -0.22]] {
        parts.push(tooth(0.06, 0.26, 7, [x, 0.11, F + z], lava()));
    }
    let great = Jar {
        foot: [1.35, GROUND, F - 0.48],
        radius: 0.30,
        height: 0.52,
        ..JAR
    };
    let red: SovereignMaterialSettings = finish([0.40, 0.07, 0.035], 0.8, 0.0);
    let brown = finish([0.13, 0.055, 0.035], 0.7, 0.0);
    parts.extend(great.of(
        Coat::Clay,
        &[(0.30, 0.36, Coat::LimePaint.into()), (0.40, 0.52, red)],
    ));
    let small = Jar {
        foot: [1.95, GROUND, F - 0.38],
        radius: 0.20,
        height: 0.33,
        ..JAR
    };
    parts.extend(small.of(Coat::PaleClay, &[(0.40, 0.48, brown)]));
    for i in 0..7 {
        let along = i as f32;
        parts.push(hung_cob(
            [
                1.35 + 0.17 * along,
                2.15 - 0.035 * (3.0 - (along - 3.0).abs()),
                F - 0.11,
            ],
            maize(i),
        ));
    }
    let string = [
        [1.10, 2.36, F - 0.10, 0.012],
        [1.86, 2.20, F - 0.10, 0.012],
        [2.62, 2.36, F - 0.10, 0.012],
    ];
    parts.push(limb(&string, [5, 3], finish([0.55, 0.40, 0.18], 0.95, 0.0)));
    parts
}

/// An agave: `n` thick leaves out of one heart, the inner ones upright.
fn agave(at: [f32; 3], r: f32, n: usize) -> Vec<Generator> {
    (0..n)
        .map(|i| {
            let u = i as f32 / (n - 1) as f32;
            let leaf = [
                [0.02, 0.0, r * 0.05],
                [r * (0.45 - 0.25 * u), r * (0.22 + 0.35 * u), r * 0.075],
                [r * (0.95 - 0.55 * u), r * (0.42 + 0.75 * u), r * 0.04],
                [r * (1.10 - 0.55 * u), r * (0.44 + 0.95 * u), r * 0.004],
            ];
            let green = finish([0.20, 0.36, 0.24], 0.7, 0.0);
            let leaf = blade(i as f32 * 2.399, &leaf, 2.6, [6, 3], green);
            planted(leaf, at, id_quat())
        })
        .collect()
}

/// A nopal: six pads, one out of another, and its red fruit.
fn nopal(at: [f32; 3], turn: f32) -> Vec<Generator> {
    const SIZE: f32 = 1.05;
    const PADS: [[f32; 5]; 6] = [
        [0.0, 0.30, 0.0, 0.24, 0.34],
        [-0.22, 0.78, 0.45, 0.20, 0.28],
        [0.20, 0.84, -0.35, 0.21, 0.29],
        [-0.38, 1.20, 0.55, 0.15, 0.21],
        [0.02, 1.27, 0.10, 0.17, 0.24],
        [0.37, 1.20, -0.55, 0.15, 0.21],
    ];
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z].map(|side| side * SIZE));
    let mut parts = Vec::new();
    for (i, [x, y, lean, wide, tall]) in PADS.into_iter().enumerate() {
        let pad = cushion(
            [wide, tall, 0.055].map(|side| side * SIZE),
            [1.0; 2],
            [10, 14],
            on(x, y, 0.03 * (i % 2) as f32),
            finish([0.17, 0.36, 0.12], 0.7, 0.0),
        );
        let turn = quat_mul(quat_y(turn + 0.25 * jitter(i, 4)), quat_z(lean));
        let middle = pad.transform.translation.0;
        parts.push(tipped(pad, turn));
        // Two on the rim of each of the last three.
        for round in [-0.42_f32, 0.30].into_iter().filter(|_| i >= 3) {
            let rim = [wide * round.sin(), tall * round.cos(), 0.0].map(|side| side * SIZE);
            parts.push(cushion(
                [0.035, 0.055, 0.035].map(|side| side * SIZE),
                [1.0; 2],
                [6, 8],
                plus(middle, turned(turn, rim)),
                finish([0.52, 0.03, 0.06], 0.5, 0.0),
            ));
        }
    }
    parts
}

fn build_tree() -> Generator {
    // Its own shape stays unscaled, for what hangs from it would be
    // stretched as the walls are.
    let heart = firm(slab([3.0, 0.6, 2.4], [0.0; 3], Coat::FieldStone));
    let mut parts = walls();
    parts.extend(openings());
    parts.extend(roof());
    parts.extend(yard());
    parts.extend(agave([-3.7, 0.02, -2.9], 1.0, 13));
    parts.extend(agave([-2.9, 0.0, -3.75], 0.62, 10));
    parts.extend(nopal([3.95, -0.05, -2.55], 0.3));
    let mut hut = nest(heart, parts);
    // Buried footing under the stone course, so the downhill side of a hut
    // on a slope shows plinth and not daylight.
    attach(&mut hut, footing(6.4, 3.6, [0.0, 0.0], 9.0));
    hut
}
