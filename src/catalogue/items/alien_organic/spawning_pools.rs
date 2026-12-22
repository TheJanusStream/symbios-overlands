//! Spawning pools - an Alien-Organic secondary that leads a shore colony.
//! Four bowls of flesh step down toward the water (`-Z`), each stood in a
//! ring of shell plates like a limpet and brimming with veined light, one
//! spilling into the next. Behind them a wound stalk holds up a great bell,
//! a jellyfish 12 m over the pools, its feelers hanging round the brood
//! heart inside it.
//!
//! The bell swells and draws in as it swims, and lights the whole shore.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, cylinder_tapered, footing_disc, id_quat, lathe, nest, prim, solid, torus,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::generator::UvMapping;
use crate::pds::{Fp3, Generator, GeneratorKind, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::fx;
use super::growth::{
    Veins, bead, blade, breathing, brood, creep, egg, either_shell, faint_lamp, firm, flesh, lamp,
    lump, pad, petal, planted, round, seams, shining, step, turns, up_along, veined, vine,
};

/// Spacing circle the settlement keeps round the pools.
const CLEARANCE: f32 = 12.0;

/// A basin: its centre in plan, its radius and the height of its lip.
struct Basin {
    at: [f32; 2],
    r: f32,
    rim: f32,
}

/// The basins, from the highest at the back down to the shallowest at the
/// water's edge.
const BASINS: [Basin; 4] = [
    Basin {
        at: [0.6, 4.8],
        r: 4.6,
        rim: 2.6,
    },
    Basin {
        at: [-6.0, -1.0],
        r: 3.6,
        rim: 1.7,
    },
    Basin {
        at: [4.6, -4.2],
        r: 3.3,
        rim: 1.1,
    },
    Basin {
        at: [-2.0, -8.0],
        r: 2.6,
        rim: 0.6,
    },
];

/// The spills: from which basin to which, and how wide.
const SPILLS: [(usize, usize, f32); 3] = [(0, 1, 1.15), (0, 2, 1.05), (1, 3, 0.95)];

/// Clutches on the ground between the pools: where, and how many eggs.
const CLUTCHES: [([f32; 2], usize); 4] = [
    ([-1.6, -3.4], 3),
    ([9.0, 1.0], 3),
    ([-8.4, 4.4], 3),
    ([2.2, -9.2], 2),
];

/// Where the stalk stands, how high it climbs and how often it winds.
const STALK_AT: [f32; 2] = [6.8, 8.6];
const STALK_H: f32 = 12.4;
const WINDS: f32 = 1.9;
/// The bell's radius.
const BELL_R: f32 = 3.7;

/// The light the pools brim with, and the skin of the bell.
const FLUID: Veins = Veins {
    glow: [0.10, 0.95, 0.85],
    skin: [0.008, 0.10, 0.11],
    scale: 0.42,
    cells: 4.0,
    width: 0.10,
    falloff: 1.4,
    power: 0.9,
    roughness: 0.08,
};
const JELLY: Veins = Veins {
    glow: [0.16, 0.75, 0.85],
    skin: [0.03, 0.10, 0.17],
    scale: 0.20,
    cells: 5.0,
    width: 0.07,
    falloff: 1.0,
    power: 1.0,
    roughness: 0.2,
};

pub struct SpawningPools;

impl CatalogueEntry for SpawningPools {
    fn slug(&self) -> &'static str {
        "spawning_pools"
    }
    fn name(&self) -> &'static str {
        "Spawning Pools"
    }
    fn description(&self) -> &'static str {
        "Pools of veined light stepping down to the shore under a great swimming bell on a wound stalk."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// The brood is laid where the pools can drink the sea.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// `part` moved in plan to where `at` lies.
fn at_basin(part: Generator, [x, z]: [f32; 2]) -> Generator {
    planted(part, [x, 0.0, z], id_quat())
}

/// A ring lying flat.
fn hoop(at: [f32; 3], minor: f32, major: f32, material: SovereignMaterialSettings) -> Generator {
    let mut kind = torus(minor, major, material);
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut kind
    {
        (*minor_resolution, *major_resolution) = (6, 40);
    }
    prim(kind, at, id_quat())
}

/// One basin: the bowl with its rolled lip, the light in it, the shell
/// plates it stands in, its roots and the brood in its shallows.
fn basin(b: &Basin, k: usize) -> Vec<Generator> {
    let (r, top) = (b.r, b.rim);
    let [x, z] = b.at;
    let bowl = [
        (r * 0.98, -0.6),
        (r, top * 0.30),
        (r * 0.93, top * 0.80),
        (r * 0.90, top),
        (r * 0.84, top * 1.04),
        (r * 0.79, top * 0.97),
        (r * 0.76, top * 0.80),
        (r * 0.60, top * 0.62),
        (0.0, top * 0.55),
    ];
    let mut parts = vec![
        at_basin(
            prim(solid(lathe(&bowl, 30, true, petal())), [0.0; 3], id_quat()),
            b.at,
        ),
        prim(
            cylinder_tapered(r * 0.79, 0.05, 36, 0.0, FLUID.material()),
            [x, top * 0.86, z],
            id_quat(),
        ),
        hoop([x, top * 0.875, z], 0.055, r * 0.775, faint_lamp()),
    ];
    let plates = 10 - k;
    for (i, turn) in turns(plates) {
        let g = 1.0 + 0.12 * step(i, 5, 3, 1.0);
        let plate = [
            [r * 1.20, -0.25, r * 0.030],
            [r * 1.17, top * 0.22, r * 0.036],
            [r * 1.05, top * 0.62 * g, r * 0.032],
            [r * 0.97, top * 0.92 * g, r * 0.018],
            [r * 1.02, top * 1.10 * g + 0.10, 0.0],
        ];
        let wide = 6.6 * 13.0 / plates as f32;
        let plate = blade(turn + k as f32, &plate, wide, [8, 3], either_shell(i));
        parts.push(at_basin(plate, b.at));
    }
    for (_, turn) in turns(5) {
        let a = turn + 0.3 + k as f32;
        let root = [
            (0.0, 1.02, 0.25, 0.24),
            (0.05, 1.22, 0.20, 0.17),
            (0.02, 1.42, 0.05, 0.09),
            (0.08, 1.55, -0.05, 0.03),
        ]
        .map(|(bend, out, y, thick)| {
            let [dx, y, dz] = round(a + bend, r * out, y);
            [x + dx, y, z + dz, thick]
        });
        parts.push(vine(&root, [7, 4], creep()));
    }
    for (i, turn) in turns(4 + k % 2) {
        let size = 0.30 + 0.06 * (i % 3) as f32;
        let skin = if i % 3 == 0 { brood() } else { veined() };
        let [dx, y, dz] = round(
            turn + 0.7 * k as f32,
            r * (0.34 + 0.16 * (i % 2) as f32),
            top * 0.80,
        );
        parts.push(planted(
            egg(size, size * 2.2, 16, skin),
            [x + dx, y, z + dz],
            id_quat(),
        ));
    }
    parts
}

/// The spill from one basin's lip down into the next: a tongue of flesh with
/// light running over it.
fn spill(from: &Basin, to: &Basin, wide: f32) -> Vec<Generator> {
    let (dx, dz) = (to.at[0] - from.at[0], to.at[1] - from.at[1]);
    let over = from.r * 1.06;
    let end = dx.hypot(dz) - to.r * 0.60;
    let path = [
        (from.r * 0.72, from.rim * 0.93),
        (from.r * 0.90, from.rim * 1.07),
        (over, from.rim * 0.96),
        (over + (end - over) * 0.45, (from.rim + to.rim) * 0.5 + 0.10),
        (end - 0.15, to.rim * 1.02),
        (end + 0.35, to.rim * 0.88),
    ];
    [
        (-0.09, 0.115, 12, petal()),
        (0.02, 0.075, 10, FLUID.material()),
    ]
    .into_iter()
    .map(|(lift, thick, sides, skin)| {
        let run = path.map(|(out, y)| [out, y + lift, thick]);
        let tongue = blade(dz.atan2(dx), &run, wide * 4.6, [sides, 6], skin);
        at_basin(tongue, from.at)
    })
    .collect()
}

/// Where the stalk's axis runs, `t` of the way up: it sways toward the
/// pools.
fn axis(t: f32) -> [f32; 3] {
    [
        STALK_AT[0] - 0.9 * (t * 3.0).sin() - 1.6 * t * t,
        0.2 + STALK_H * t,
        STALK_AT[1] - 1.2 * t * t,
    ]
}

/// The stalk: a mound with its roots, three strands wound round a core of
/// light.
fn stalk() -> Vec<Generator> {
    let [x, z] = STALK_AT;
    let girth = |t: f32| 0.80 * (1.0 - t).powf(1.2) + 0.30;
    let mut parts = vec![firm(lump([x, 0.0, z], [2.5, 0.75, 2.5], [10, 26], creep()))];
    for (i, turn) in turns(7) {
        let root = [
            (0.0, 1.2, 0.75, 0.34),
            (0.1, 2.2, 0.42, 0.26),
            (0.0, 3.1, 0.12, 0.15),
            (0.1, 3.8, -0.1, 0.04),
        ]
        .map(|(bend, out, y, thick)| {
            let [dx, y, dz] = round(turn + bend, out, y);
            [x + dx, y, z + dz, thick]
        });
        let skin = if i % 3 == 0 { flesh() } else { creep() };
        parts.push(vine(&root, [8, 4], skin));
    }
    for (_, turn) in turns(3) {
        let mut strand = Vec::new();
        for i in 0..15 {
            let t = i as f32 / 14.0;
            let [ax, y, az] = axis(t);
            let [dx, _, dz] = round(turn + TAU * WINDS * t, girth(t), 0.0);
            strand.push([ax + dx, y, az + dz, 0.62 * (1.0 - t).powf(0.8) + 0.20]);
        }
        parts.push(firm(vine(&strand, [12, 4], flesh())));
    }
    let core: Vec<[f32; 4]> = (0..10)
        .map(|i| {
            let t = i as f32 / 9.0;
            let [x, y, z] = axis(t);
            [x, y, z, girth(t) * 0.80]
        })
        .collect();
    parts.push(vine(&core, [12, 4], seams()));
    parts
}

/// The bell at the stalk's head: its dome, the heart and limbs inside it,
/// the feelers round its rim and the light along it.
fn swimming_bell() -> Vec<Generator> {
    let [x, y, z] = axis(1.0);
    let y = y - 0.1;
    let mut dome = [
        (0.0, 1.95),
        (0.30, 1.86),
        (0.58, 1.50),
        (0.80, 0.90),
        (0.94, 0.20),
        (1.0, -0.42),
        (0.97, -0.46),
        (0.88, 0.10),
        (0.72, 0.72),
        (0.50, 1.18),
        (0.25, 1.42),
        (0.0, 1.48),
    ]
    .map(|(out, up)| (BELL_R * out, up));
    dome.reverse();
    let mut kind = lathe(&dome, 40, true, JELLY.material());
    if let Some(common) = kind.common_mut() {
        common.uv_mapping = Some(UvMapping::PlanarY);
    }
    let mut dome = breathing(prim(kind, [x, y, z], id_quat()), 0.035, 6.0, 0.0);
    // It swims: its rim draws in and spreads, its height stays.
    if let Some(swell) = &mut dome.swell {
        swell.weights = Fp3([1.0, 0.0, 1.0]);
    }
    let mut parts = vec![
        shining(dome, Lamp::Bulb { over: y }, -0.6),
        lump([x, y + 0.55, z], [1.05, 0.95, 1.05], [14, 22], veined()),
    ];
    let rim = BELL_R * 0.985;
    for (i, turn) in turns(9) {
        let g = 1.0 + 0.175 * ((i * 5) % 3) as f32;
        let [fx, _, fz] = round(turn, rim, 0.0);
        let [wx, _, wz] = round(turn + 1.0, 1.0, 0.0);
        let hang = |wave: f32, down: f32, thick: f32| {
            [x + fx + wave * wx, y - down, z + fz + wave * wz, thick]
        };
        let mut feeler = [
            hang(0.0, 0.45, 0.055),
            hang(0.16, 1.5 * g, 0.045),
            hang(-0.18, 2.7 * g, 0.032),
            hang(0.0, 3.7 * g, 0.014),
        ];
        feeler[3][0] += 0.05;
        let [ex, ey, ez, _] = feeler[3];
        parts.push(vine(&feeler, [6, 4], petal()));
        parts.push(bead([ex, ey - 0.05, ez], 0.10, lamp()));
    }
    for (i, turn) in turns(5) {
        let a = turn + 0.4;
        let mut limb = Vec::new();
        for j in 0..5 {
            let j_ = j as f32;
            let (out, up, thick) = if j == 0 {
                (0.7, 0.2, 0.20)
            } else {
                (
                    0.9 + 0.35 * (j_ * 1.7 + i as f32).sin(),
                    -j_,
                    0.19 - 0.035 * j_,
                )
            };
            let [dx, dy, dz] = round(a + 0.25 * j_, out, up);
            limb.push([x + dx, y + dy, z + dz, thick]);
        }
        parts.push(vine(&limb, [8, 5], flesh()));
    }
    parts.push(hoop([x, y - 0.44, z], 0.10, rim, lamp()));
    parts
}

fn build_tree() -> Generator {
    let [x, z] = BASINS[0].at;
    let mut parts: Vec<Generator> = BASINS
        .iter()
        .enumerate()
        .flat_map(|(k, b)| basin(b, k))
        .collect();
    for (from, to, wide) in SPILLS {
        parts.extend(spill(&BASINS[from], &BASINS[to], wide));
    }
    parts.extend(stalk());
    parts.extend(swimming_bell());
    for ([cx, cz], n) in CLUTCHES {
        for (i, turn) in turns(n) {
            let a = turn + cx;
            let size = 0.40 + 0.09 * i as f32;
            let skin = if i % 2 == 1 { veined() } else { petal() };
            let [dx, y, dz] = round(a, 0.85, -0.05);
            parts.push(planted(
                egg(size, size * 2.5, 16, skin),
                [cx + dx, y, cz + dz],
                up_along(round(a, 0.25, 1.0)),
            ));
        }
    }
    let swell = prim(
        pad([4.8, 0.7, 4.8], [1.0, 1.0], [10, 30], creep()),
        [x, 0.0, z],
        id_quat(),
    );
    let mut pools = nest(swell, parts);
    // The footing lies inside the top basin's bowl.
    let footing = footing_disc(BASINS[0].r - 0.8, CLEARANCE);
    let y = footing.transform.translation.0[1];
    attach(&mut pools, planted(footing, [x, y, z], id_quat()));
    attach(&mut pools, fx::spore_drift([0.0, 1.5, -2.0], 0x0B1C_5B0A));
    pools.audio = fx::bio_pulse();
    pools
}
