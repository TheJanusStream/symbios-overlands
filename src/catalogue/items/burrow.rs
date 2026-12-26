//! A burrow (#2103): a mound of turf with a round mouth among roots, a way
//! that bends out of sight, and at its end a round opening, 3.6 m across
//! and closed by earth close behind it, where a portal can stand.
//!
//! It is the starting piece for a natural way from one region to another, of
//! no theme, for everybody. It brings its own mound because a piece cannot
//! dig: ground shapes and paths belong to a region's ground, so a way that
//! leads down is made in the region itself.
//!
//! # How it is built
//!
//! The visitor comes from -Z, walks in along +Z, turns toward -X and stands
//! before the opening. [`WAY`] is the middle line, and all else is measured
//! from it ([`Way`]). The mound is two metaball groups with the way carved
//! out of them; both draw their outer skin only, so what one sees from
//! inside is a lining of its own: four lengths of a hollow limb, darker
//! toward the bend. A collider is a convex hull, which would stop up a
//! hollow part, so nothing one sees of the mound is solid: walls, flanks
//! and domes stand unseen in the thickness between lining and turf.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::{Vec2, Vec3};

use super::fx::light::{Lamp, lit_at};
use super::util::{
    assemble, blob_capsule, blob_ellipsoid, blob_group, boss, carved, cuboid_tapered, cushion,
    cut_round, finish, firm, glow, id_quat, jitter, limb, prim, quat_mul, quat_x, quat_y, quat_z,
    textured, tipped, turns, up_along, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint};
use crate::pds::generator::BlobElement;
use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignGrassTuftConfig, SovereignMaterialSettings, SovereignMossConfig, SovereignRockConfig,
    SovereignStuccoConfig, SovereignTextureConfig,
};

pub struct Burrow;

impl CatalogueEntry for Burrow {
    fn slug(&self) -> &'static str {
        "burrow"
    }
    fn name(&self) -> &'static str {
        "Burrow"
    }
    fn description(&self) -> &'static str {
        "A grassy mound with a round mouth among old roots. Walk in, round the bend, past \
         glowing mushrooms: at the end is room for a portal to somewhere else."
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.5,
            min_spawn_dist: 20.0,
        }
    }
    fn build(&self, _local_did: &str) -> Generator {
        let way = Way::new();
        // The first is the root: a patch of floor, level and unscaled.
        let mut parts = floors();
        parts.extend(mound(&way));
        parts.extend(roots());
        parts.extend(lining(&way));
        parts.push(closing());
        parts.extend(ribs(&way));
        parts.extend(stones(&way));
        parts.extend(mushrooms(&way));
        parts.extend(bearing());
        parts.push(rootlets(&way));
        parts.push(pebbles(&way));
        parts.push(grass());
        // Drawn from the sill, set down by its middle: a piece that turns
        // on its spot and stands on uneven ground does both best there.
        for part in &mut parts {
            for (at, middle) in part.transform.translation.0.iter_mut().zip(MIDDLE) {
                *at -= middle;
            }
        }
        assemble(parts)
    }
}

/// The middle of the mound, seen from the sill (m).
const MIDDLE: [f32; 3] = [-2.6, 0.0, 3.6];

/// The floor of the way over the ground it stands on (m): earth heaped up
/// inside, so that ground which rises a little under the mound does not
/// come up through it.
const FLOOR: f32 = 0.38;

/// The second leg, behind the bend, runs along this Z.
const BACK: f32 = 5.2;

/// Where the opening stands (X).
const SEAM: f32 = -6.0;

/// The middle line from the sill to the opening: x, z, the height of the
/// bore's middle over the floor, and its radius.
const WAY: [[f32; 4]; 8] = [
    [0.0, 0.0, 1.42, 2.35],
    [0.0, 1.6, 1.25, 2.02],
    [0.0, 3.1, 1.13, 1.88],
    [-0.55, 4.5, 1.1, 1.86],
    [-1.9, 5.15, 1.1, 1.86],
    [-3.2, BACK, 1.1, 1.85],
    [-4.6, BACK, 1.1, 1.83],
    [SEAM, BACK, 1.1, 1.82],
];

/// Stations of the finer line between two of [`WAY`].
const FINER: usize = 4;

/// The way, cut finer. Everything in it is set by its station.
struct Way(Vec<[f32; 4]>);

impl Way {
    fn new() -> Self {
        let last = WAY.len() - 1;
        let mut line = Vec::with_capacity(last * FINER + 1);
        for i in 0..last {
            // The line runs straight on past both of its ends.
            let before = if i == 0 {
                [0, 1, 2, 3].map(|c| 2.0 * WAY[0][c] - WAY[1][c])
            } else {
                WAY[i - 1]
            };
            let after = if i + 1 == last {
                [0, 1, 2, 3].map(|c| 2.0 * WAY[last][c] - WAY[last - 1][c])
            } else {
                WAY[i + 2]
            };
            for step in 0..FINER {
                let t = step as f32 / FINER as f32;
                line.push([0, 1, 2, 3].map(|c| {
                    let (a, b, p, q) = (WAY[i][c], WAY[i + 1][c], before[c], after[c]);
                    // Catmull-Rom, as a spine runs through its stations.
                    0.5 * (2.0 * a
                        + (b - p) * t
                        + (2.0 * p - 5.0 * a + 4.0 * b - q) * t * t
                        + (3.0 * a - p - 3.0 * b + q) * t * t * t)
                }));
            }
        }
        line.push(WAY[last]);
        Self(line)
    }

    fn last(&self) -> usize {
        self.0.len() - 1
    }

    /// The bore's middle at `station`.
    fn middle(&self, station: usize) -> Vec3 {
        let [x, z, over, _] = self.0[station];
        Vec3::new(x, FLOOR + over, z)
    }

    /// Beside the way at `station`: `off` metres to the left of who walks
    /// in, `up` over the floor.
    fn beside(&self, station: usize, off: f32, up: f32) -> [f32; 3] {
        let ahead =
            self.middle((station + 1).min(self.last())) - self.middle(station.saturating_sub(1));
        let left = Vec2::new(ahead.z, -ahead.x).normalize();
        let [x, z, ..] = self.0[station];
        [x + left.x * off, FLOOR + up, z + left.y * off]
    }

    /// On the earth round `station`, `turn` radians from the left over the
    /// crown, `out` metres into it.
    fn earth(&self, station: usize, turn: f32, out: f32) -> [f32; 3] {
        let [_, _, over, radius] = self.0[station];
        let r = radius + out;
        self.beside(station, r * turn.cos(), over + r * turn.sin())
    }
}

// --- Coats ---

/// Turf: moss short enough to pass for a mown bank.
fn turf() -> SovereignMaterialSettings {
    let mut coat = textured(
        0.95,
        0.0,
        0.6,
        SovereignTextureConfig::Moss(SovereignMossConfig {
            seed: 57,
            cushion_scale: Fp64(4.0),
            dry_patches: Fp64(0.3),
            color_deep: Fp3([0.025, 0.047, 0.009]),
            color_dry: Fp3([0.214, 0.187, 0.051]),
            color_tip: Fp3([0.119, 0.187, 0.03]),
            ..Default::default()
        }),
    );
    coat.base_color = Fp3([1.0, 1.0, 0.9]);
    coat
}

/// Earth, `light` of its full brightness.
fn earth(light: f32) -> SovereignMaterialSettings {
    let mut coat = textured(
        0.95,
        0.0,
        0.6,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3([0.214, 0.119, 0.055]),
            color_shadow: Fp3([0.051, 0.025, 0.012]),
            normal_strength: Fp(5.5),
            ..Default::default()
        }),
    );
    coat.base_color = Fp3([light, 0.96 * light, 0.9 * light]);
    coat
}

/// [`earth`] as one sees it inside. The Catalogue's lights shine at night
/// only, and a way under a roof is dark at noon as well: a faint warmth of
/// its own, weaker where the earth is darker, keeps its shape readable.
fn earth_inside(light: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3([1.0, 0.56, 0.26]),
        emission_strength: Fp(0.03 * (light + 0.3)),
        ..earth(light)
    }
}

fn bark() -> SovereignMaterialSettings {
    let mut coat = textured(
        0.88,
        0.0,
        0.55,
        SovereignTextureConfig::Bark(SovereignBarkConfig {
            color_dark: Fp3([0.11, 0.07, 0.038]),
            color_light: Fp3([0.43, 0.32, 0.205]),
            furrow_multiplier: Fp64(0.45),
            ..Default::default()
        }),
    );
    coat.base_color = Fp3([0.74, 0.7, 0.64]);
    coat
}

fn rock(dark: [f32; 3], light: [f32; 3]) -> SovereignMaterialSettings {
    textured(
        0.95,
        0.0,
        0.33,
        SovereignTextureConfig::Rock(SovereignRockConfig {
            color_dark: Fp3(dark),
            color_light: Fp3(light),
            ..Default::default()
        }),
    )
}

/// The stones outside, dark with damp.
fn fieldstone() -> SovereignMaterialSettings {
    rock([0.018, 0.02, 0.011], [0.118, 0.127, 0.081])
}

/// The stones in the earth, pale.
fn flint() -> SovereignMaterialSettings {
    rock([0.107, 0.113, 0.089], [0.477, 0.462, 0.367])
}

fn blades(base: [f32; 3], tip: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        texture: SovereignTextureConfig::GrassTuft(SovereignGrassTuftConfig {
            color_base: Fp3(base),
            color_tip: Fp3(tip),
            ..Default::default()
        }),
        ..finish([1.0; 3], 0.85, 0.0)
    }
}

// --- The mound ---

/// The three swellings of the mound: middle and half axes. The turf is one
/// skin over them; [`skin`] asks them how high it lies.
const SWELLINGS: [[[f32; 3]; 2]; 3] = [
    [[0.0, 0.24, 2.3], [4.7, 4.35, 3.0]],
    [[-2.6, -0.06, 5.0], [6.4, 4.55, 5.1]],
    [[-5.6, -0.16, BACK], [4.1, 4.4, 4.6]],
];

/// The hood over the mouth, and what joins the first swelling to the second.
const HOOD: [[f32; 3]; 2] = [[0.3, 3.34, 1.5], [3.0, 1.7, 1.9]];
const SHOULDER: [[f32; 3]; 2] = [[-0.2, 0.1, 4.6], [5.0, 4.1, 4.4]];

/// The mouth is cut wider than the bore, so its lip is turf and roots.
const MOUTH: [[f32; 3]; 2] = [[0.0, 1.85, -0.6], [2.7, 2.6, 2.9]];

/// How far the carving stands off the lining (m), so that neither skin
/// comes through the other: in the front group, and in the back one a
/// little further, or the two would draw their carved sides in one place.
const CLEAR_OF_LINING: [f32; 2] = [0.36, 0.4];

/// The turf over the way: two groups, for one of the whole length would mesh
/// too coarse to hold the round of the mouth.
fn mound(way: &Way) -> Vec<Generator> {
    let swell = |[at, half]: [[f32; 3]; 2], blend| blob_ellipsoid(at, half, blend);
    let bore = |from: usize, to: usize, clear: f32| -> BlobElement {
        let (a, b) = (way.middle(from), way.middle(to));
        let radius = way.0[from][3].max(way.0[to][3]) + clear;
        let along = b - a;
        carved(blob_capsule(
            ((a + b) * 0.5).to_array(),
            radius,
            along.length() * 0.5,
            up_along(along.to_array()),
            0.05,
        ))
    };
    let bores = |end, clear| {
        [(0, 4), (4, 9), (9, 12), (12, 15), (15, 18), (18, end)]
            .into_iter()
            .map(move |(from, to)| bore(from, to, clear))
    };
    let mut front = vec![
        swell(SWELLINGS[0], 0.3),
        swell(SHOULDER, 0.9),
        swell(HOOD, 0.7),
        carved(swell(MOUTH, 0.12)),
    ];
    front.extend(bores(24, CLEAR_OF_LINING[0]));
    let mut back = vec![swell(SWELLINGS[1], 0.9), swell(SWELLINGS[2], 0.9)];
    back.extend(bores(way.last(), CLEAR_OF_LINING[1]));
    // Keep the second group out of the mouth.
    back.push(carved(blob_ellipsoid(
        [0.0, 1.4, -1.6],
        [4.0, 3.6, 3.4],
        0.05,
    )));
    [front, back]
        .into_iter()
        .map(|elements| prim(blob_group(elements, 48, turf()), [0.0; 3], id_quat()))
        .collect()
}

/// How high the turf lies over the ground at `x`, `z`; none where there is
/// no mound, or where the mouth is.
fn skin(x: f32, z: f32) -> Option<f32> {
    let top = SWELLINGS
        .iter()
        .chain([&HOOD, &SHOULDER])
        .filter_map(|[at, half]| {
            let rest = 1.0 - ((x - at[0]) / half[0]).powi(2) - ((z - at[2]) / half[2]).powi(2);
            (rest > 0.02).then(|| at[1] + half[1] * rest.sqrt())
        })
        .reduce(f32::max)?;
    let [at, half] = MOUTH;
    let from_mouth: f32 = [x, top, z]
        .iter()
        .zip(at.iter().zip(half))
        .map(|(v, (c, r))| ((v - c) / (r + 0.05)).powi(2))
        .sum();
    (from_mouth > 1.0).then_some(top)
}

/// The old roots that hold the mouth: x, y, z and thickness from the crown
/// down into the ground.
fn roots() -> Vec<Generator> {
    const ROOTS: [&[[f32; 4]]; 4] = [
        &[
            [0.3, 4.27, 1.0, 0.32],
            [0.57, 4.37, 0.51, 0.27],
            [1.41, 4.11, 0.43, 0.26],
            [1.89, 3.56, 0.34, 0.25],
            [2.5, 2.96, 0.07, 0.24],
            [2.71, 2.02, 0.06, 0.22],
            [2.72, 1.11, -0.11, 0.21],
            [2.38, 0.46, -0.1, 0.2],
            [2.88, -0.35, -0.9, 0.12],
        ],
        &[
            [-0.3, 4.27, 1.0, 0.3],
            [-0.43, 4.39, 0.43, 0.25],
            [-1.13, 4.04, 0.3, 0.24],
            [-1.78, 3.6, 0.24, 0.23],
            [-2.28, 3.06, 0.16, 0.21],
            [-2.57, 2.19, 0.14, 0.2],
            [-2.74, 1.41, 0.04, 0.19],
            [-2.33, 0.57, -0.14, 0.18],
            [-2.73, -0.35, -1.04, 0.11],
        ],
        &[
            [0.3, 4.27, 1.0, 0.26],
            [1.19, 4.45, 0.78, 0.22],
            [1.73, 4.23, 0.77, 0.22],
            [2.25, 3.93, 0.62, 0.21],
            [2.78, 3.47, 0.55, 0.21],
            [3.13, 2.81, 0.49, 0.21],
            [3.31, 2.23, 0.25, 0.2],
            [3.53, 1.48, 0.15, 0.2],
            [4.53, -0.35, -0.65, 0.12],
        ],
        &[
            [-0.3, 4.27, 1.0, 0.13],
            [0.49, 4.22, 0.32, 0.11],
            [-0.21, 4.17, 0.14, 0.1],
            [-0.56, 4.1, 0.15, 0.09],
            [-1.07, 4.04, -0.03, 0.08],
            [-1.62, 3.64, -0.04, 0.08],
            [-2.03, 3.28, -0.14, 0.07],
            [-2.14, 2.67, -0.21, 0.06],
            [-2.24, -0.35, -0.21, 0.04],
        ],
    ];
    ROOTS
        .iter()
        .map(|root| limb(root, [9, 4], bark()))
        .collect()
}

// --- Inside ---

/// The floor: three low heaps of trodden earth. The first is the root of
/// the piece; the second runs out through the mouth as its doorstep.
fn floors() -> Vec<Generator> {
    // Radius, height of the middle, height of the rim over the ground.
    let heap = |r: f32, top: f32, rim: f32, at: [f32; 3], light| {
        let rise = top - rim;
        let outline = [
            (r, -1.1),
            (r, rim),
            (0.8 * r, rim + 0.62 * rise),
            (0.45 * r, rim + 0.92 * rise),
            (0.0, top),
        ];
        firm(cut_round(&outline, 18, at, earth_inside(light)))
    };
    let stretched = |mut part: Generator, x, z| {
        part.transform.scale = Fp3([x, 1.0, z]);
        part
    };
    vec![
        heap(2.3, 0.44, 0.28, [-0.1, 0.0, BACK - 0.3], 0.7),
        stretched(heap(1.9, 0.47, 0.0, [0.0, 0.0, 1.35], 0.9), 1.06, 1.75),
        stretched(heap(2.0, 0.43, 0.28, [-3.9, 0.0, BACK], 0.7), 1.75, 1.06),
    ]
}

/// How much of a hollow limb is bore.
const HOLLOW: f32 = 0.93;

/// The earth one sees from inside, in four lengths: dark at the bend, where
/// neither end's light comes, and lighter toward the opening. Each starts
/// inside the one before it and a little wider, so no slit shows.
fn lining(way: &Way) -> Vec<Generator> {
    [
        (0, 6, 1, 1.0),
        (5, 11, 1, 0.62),
        (10, 17, 1, 0.4),
        (16, way.last(), 2, 0.7),
    ]
    .into_iter()
    .map(|(from, to, step, light)| {
        let stations: Vec<[f32; 4]> = (from..=to)
            .step_by(step)
            .map(|i| {
                let [x, y, z] = way.middle(i).to_array();
                let lap = if i == from && from > 0 { 0.05 } else { 0.0 };
                // Dug by hand, but true at both ends.
                let uneven = if i == 0 || i > 23 {
                    0.0
                } else {
                    0.05 * jitter(i, 3)
                };
                [x, y, z, (way.0[i][3] + uneven + lap) / HOLLOW]
            })
            .collect();
        hollow(limb(&stations, [20, 2], earth_inside(light)))
    })
    .collect()
}

/// The earth behind the opening, drawn together to a close. Its stations
/// lie on one line: over a bend this tight a limb's rings turn over, and one
/// would look through them.
fn closing() -> Generator {
    let stations = [
        [0.05, 1.9],
        [-0.25, 1.86],
        [-0.6, 1.5],
        [-0.8, 0.8],
        [-0.86, 0.02],
        [-0.9, 0.01],
    ]
    .map(|[on, radius]| [SEAM + on, FLOOR + 1.1, BACK, radius / HOLLOW]);
    hollow(limb(&stations, [20, 2], earth_inside(0.25)))
}

fn hollow(mut part: Generator) -> Generator {
    part.kind = with_cut(part.kind, [0.0, 1.0], [0.0, 1.0], HOLLOW);
    part
}

/// Roots that cross the way along the earth, from floor to floor.
fn ribs(way: &Way) -> Vec<Generator> {
    // Station, thickness, and how far along the way it leans.
    [
        (4.0, 0.11, 0.8),
        (8.0, 0.1, -1.2),
        (12.0, 0.11, 1.0),
        (18.0, 0.12, -0.8),
        (27.0, 0.13, 0.1),
    ]
    .iter()
    .enumerate()
    .map(|(n, &(station, thick, lean))| {
        const STEPS: usize = 9;
        let stations: Vec<[f32; 4]> = (0..STEPS)
            .map(|j| {
                let t = j as f32 / (STEPS - 1) as f32;
                let along = (station + lean * (2.0 * t - 1.0)).clamp(0.0, way.last() as f32);
                let first = (along as usize).min(way.last() - 1);
                let turn = (-42.0 + 264.0 * t + 5.0 * jitter(j, n)).to_radians();
                let out = 0.03 + 0.05 * jitter(j, n + 10);
                let [x, y, z] = Vec3::from(way.earth(first, turn, out))
                    .lerp(way.earth(first + 1, turn, out).into(), along - first as f32)
                    .to_array();
                let radius = thick * (1.0 - 0.4 * t) * (1.0 + 0.15 * jitter(j, n + 20));
                [x, y, z, radius]
            })
            .collect();
        limb(&stations, [7, 3], bark())
    })
    .collect()
}

/// The stones at the mouth's foot, and those the earth has let go of inside.
fn stones(way: &Way) -> Vec<Generator> {
    let stone = |n: usize, at: [f32; 3], size: f32, coat| {
        let of = |base: f32, more: f32, salt| size * (base + more * jitter(n, salt));
        let half = [of(1.0, 0.2, 1), of(0.75, 0.15, 2), of(0.95, 0.15, 3)];
        let turn = quat_mul(quat_y(3.0 * jitter(n, 4)), quat_x(0.35 * jitter(n, 5)));
        tipped(cushion(half, [0.7, 0.75], [6, 9], at, coat), turn)
    };
    let outside = [
        [3.2, -1.2, 0.5],
        [-3.1, -1.1, 0.42],
        [-3.7, -0.3, 0.7],
        [2.7, -2.0, 0.22],
        [4.3, -0.4, 0.36],
    ];
    // Station, side (1 the left of who walks in), size.
    let inside = [
        (5, 1.0, 0.3),
        (8, -1.0, 0.36),
        (12, 1.0, 0.34),
        (20, 1.0, 0.34),
        (24, -1.0, 0.3),
        (27, 1.0, 0.26),
    ];
    let mut all = Vec::new();
    for (n, [x, z, size]) in outside.into_iter().enumerate() {
        all.push(stone(n, [x, 0.15 * size, z], size, fieldstone()));
    }
    for (n, (station, side, size)) in inside.into_iter().enumerate() {
        let [_, _, over, radius] = way.0[station];
        let at = way.beside(station, side * 0.85 * radius, 0.55 * radius - over + 0.05);
        all.push(stone(n + 5, at, size, flint()));
    }
    all
}

/// Lantern mushrooms at the bend and round it. The big one, which is seen
/// from the mouth, carries the light, and its light hangs where it reaches
/// both legs of the way.
fn mushrooms(way: &Way) -> Vec<Generator> {
    const OUTLINE: [(f32, f32); 10] = [
        (0.0, 0.0),
        (0.13, 0.0),
        (0.085, 0.25),
        (0.07, 0.62),
        (0.3, 0.6),
        (0.62, 0.5),
        (0.66, 0.53),
        (0.55, 0.74),
        (0.3, 0.93),
        (0.0, 1.0),
    ];
    // Station, metres to the left, height, and whether it lights the way.
    [
        (12, 1.25, 0.5, true),
        (12, 0.95, 0.27, false),
        (13, 1.3, 0.33, false),
        (22, -1.2, 0.34, false),
        (23, -1.05, 0.2, false),
        (26, 1.2, 0.26, false),
    ]
    .into_iter()
    .enumerate()
    .map(|(n, (station, off, tall, lights))| {
        let at = way.beside(station, off, -0.02);
        let coat = glow([1.0, 0.64, 0.24], if lights { 1.6 } else { 0.8 });
        let outline = OUTLINE.map(|(r, h)| (r * tall, h * tall));
        let lean = quat_mul(quat_x(0.07 * jitter(n, 7)), quat_z(0.09 * jitter(n, 8)));
        let cap = tipped(cut_round(&outline, 11, at, coat), lean);
        if lights {
            lit_at(cap, Lamp::Bulb { over: 4.5 }, way.beside(14, 0.3, 1.4))
        } else {
            cap
        }
    })
    .collect()
}

// --- What bears a visitor ---

/// The solid parts, all of them hidden in the mound: walls along both sides
/// of the way, a rounded mass in each flank against who comes from outside,
/// and three domes over the way for who comes down on top.
fn bearing() -> Vec<Generator> {
    const THICK: f32 = 0.3;
    const FOOT: f32 = -0.6;
    // The middle of a wall, off the middle line: its face lies within the
    // thickness of the lining, clear of the bore.
    const OFF: f32 = 1.97 + THICK / 2.0;
    let wall = |a: [f32; 2], b: [f32; 2], top: f32| {
        let run = Vec2::from(b) - Vec2::from(a);
        let middle = (Vec2::from(a) + Vec2::from(b)) * 0.5;
        firm(prim(
            cuboid_tapered([THICK, top - FOOT, run.length()], 0.0, earth(0.5)),
            [middle.x, (top + FOOT) / 2.0, middle.y],
            quat_y(run.x.atan2(run.y)),
        ))
    };
    let mut parts = vec![
        // The outer side of the bend.
        wall([OFF + 0.32, 0.75], [OFF + 0.04, 3.4], 3.2),
        wall([OFF, 3.3], [OFF, 5.1], 3.35),
        wall([OFF, 5.0], [-0.2, BACK + OFF], 3.3),
        wall([0.0, BACK + OFF], [SEAM - 1.1, BACK + OFF], 3.34),
        // The inner side.
        wall([-OFF - 0.32, 0.75], [-OFF - 0.04, 3.2], 3.19),
        wall(
            [-OFF, BACK - OFF - 0.03],
            [SEAM - 1.1, BACK - OFF - 0.03],
            3.33,
        ),
        // Behind the opening.
        wall([SEAM - 1.2, BACK - 2.0], [SEAM - 1.2, BACK + 2.0], 3.31),
    ];
    for (at, half) in FLANKS {
        parts.push(firm(boss(half, [8, 12], at, earth(0.5))));
    }
    // Each over its own stretch of the way, clear of the crown under it.
    for ([at, half], cut) in [(HOOD, 4.45), (SHOULDER, 3.55), (SWELLINGS[1], 3.46)] {
        parts.push(dome(at, half, cut));
    }
    parts
}

/// The masses in the flanks: middle and half axes.
const FLANKS: [([f32; 3], [f32; 3]); 4] = [
    ([3.2, 0.0, 3.0], [1.15, 2.5, 2.4]),
    ([-4.6, 0.0, 1.95], [2.6, 2.1, 1.15]),
    ([-2.7, 0.0, 8.4], [4.4, 2.4, 1.15]),
    ([-8.1, 0.0, 5.1], [1.0, 2.2, 2.6]),
];

/// The top of a swelling from the height `cut` up, just under its turf.
fn dome(at: [f32; 3], half: [f32; 3], cut: f32) -> Generator {
    const STEPS: usize = 5;
    let tall = half[1] - 0.06;
    let foot = cut - at[1];
    let mut outline = vec![(0.0, foot)];
    for i in 0..=STEPS {
        let h = foot + (tall - foot) * (FRAC_PI_2 * i as f32 / STEPS as f32).sin();
        outline.push(((1.0 - (h / tall).powi(2)).max(0.0).sqrt(), h));
    }
    let mut part = firm(cut_round(&outline, 14, at, earth(0.5)));
    part.transform.scale = Fp3([half[0] * 0.97, 1.0, half[2] * 0.97]);
    part
}

// --- Small growth ---

/// A plant of many small ones: `sown` is where each stands and what it is,
/// `rules` what grows of it. One part for them all.
fn sown(
    sown: &[String],
    rules: &str,
    coats: impl IntoIterator<Item = (u16, SovereignMaterialSettings)>,
) -> Generator {
    let kind = GeneratorKind::LSystem {
        source_code: format!("omega: {}\n{rules}", sown.concat()),
        // P walks to a place and stands up there; C is a card of blades.
        finalization_code: "P(x,y,z) : * -> -(90)f(x)+(90)&(90)f(z)^(90)f(y)\n\
                            C(w,h) : * -> ~(0,2*w,1.25*h,1)"
            .to_string(),
        iterations: 4,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.02),
        elasticity: Fp(0.0),
        tropism: None,
        materials: coats.into_iter().collect(),
        prop_mappings: HashMap::from([(0, PropMeshType::Leaf)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 3,
    };
    prim(kind, [0.0; 3], id_quat())
}

/// One place in a [`sown`] plant: where, which way it is turned, how far it
/// leans, in degrees, and the rule that grows there.
fn place([x, y, z]: [f32; 3], turn: f32, lean: f32, rule: &str) -> String {
    format!("[P({x:.2},{y:.2},{z:.2})/({turn:.0})&({lean:.0}){rule}]")
}

/// A number in 0..1, the same on every machine.
fn chance(i: usize, salt: usize) -> f32 {
    0.5 + 0.5 * jitter(i, salt)
}

/// Rootlets hanging through the crown of the way.
fn rootlets(way: &Way) -> Generator {
    let all: Vec<String> = (0..38)
        .map(|i| {
            let station = 1 + (chance(i, 31) * 25.0) as usize;
            // Two throws, so that most hang near the middle.
            let turn = FRAC_PI_2 + 0.5 * (jitter(i, 32) + jitter(i, 33));
            place(
                way.earth(station, turn, 0.03),
                360.0 * chance(i, 34),
                180.0 - 13.0 * chance(i, 35),
                &format!("R({:.2})", 0.3 + 0.5 * chance(i, 36)),
            )
        })
        .collect();
    sown(
        &all,
        "R(l) : * -> ,(0)!(.028)F(.3*l)&(7)!(.02)F(.3*l)[/(140)&(30)!(.01)F(.25*l)]\
         &(-13)!(.013)F(.25*l)&(9)!(.006)F(.2*l)",
        [(0, bark())],
    )
}

/// Pebbles along both sides of the floor.
fn pebbles(way: &Way) -> Generator {
    let all: Vec<String> = (0..28)
        .map(|i| {
            let station = 1 + (chance(i, 41) * 25.0) as usize;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            place(
                way.beside(station, side * (0.9 + 0.5 * chance(i, 42)), 0.0),
                360.0 * chance(i, 43),
                80.0 + 20.0 * chance(i, 44),
                &format!("B({:.2})", 0.03 + 0.06 * chance(i, 45)),
            )
        })
        .collect();
    sown(
        &all,
        "B(s) : * -> ,(0)!(s)F(.5*s)!(.8*s)F(.35*s)",
        [(0, flint())],
    )
}

/// Grass on the mound: clumps of three tufts, a tuft three cards.
fn grass() -> Generator {
    let mut all = Vec::new();
    // Sown evenly over the mound's plan, turn by turn round its middle.
    for (i, turn) in turns(125) {
        let out = chance(i, 51).sqrt();
        let turn = 7.0 * TAU * chance(i, 52) + turn;
        let x = -2.9 + 7.2 * out * turn.cos();
        let z = 4.6 + 5.6 * out * turn.sin();
        // None at the foot, where the region's own ground begins.
        let Some(y) = skin(x, z).filter(|y| *y > 0.3) else {
            continue;
        };
        all.push(place(
            [x, y - 0.09, z],
            360.0 * chance(i, 53),
            9.0 * chance(i, 54),
            &format!(
                "{}({:.1})",
                if i % 2 == 0 { 'W' } else { 'M' },
                1.2 + 0.8 * chance(i, 55)
            ),
        ));
    }
    sown(
        &all,
        "W(s) : * -> [T(s)][/(40)&(90)f(.42)^(90)-(6)U(.8*s)][/(170)&(90)f(.5)^(90)-(6)T(.7*s)]\n\
         M(s) : * -> [U(s)][/(80)&(90)f(.45)^(90)-(6)T(.8*s)][/(230)&(90)f(.38)^(90)-(6)U(.65*s)]\n\
         T(s) : * -> ,(1)[C(.31*s,.24*s)][/(65)&(10)C(.3*s,.2*s)][/(125)&(8)C(.31*s,.18*s)]\n\
         U(s) : * -> ,(2)[C(.3*s,.22*s)][/(70)&(9)C(.3*s,.24*s)][/(130)&(9)C(.3*s,.18*s)]",
        [
            (1, blades([0.214, 0.342, 0.04], [0.538, 0.748, 0.133])),
            (2, blades([0.274, 0.319, 0.047], [0.787, 0.748, 0.214])),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
    use crate::catalogue::items::util::{placed, triangle_count};
    use crate::pds::record_size::{SOFT_RECORD_BUDGET_BYTES, serialized_record_bytes};

    const SET: RedrawnSet = RedrawnSet {
        pieces: &[&Burrow],
        reaching: &[],
        floating: &[],
    };
    redrawn_set_tests!(SET);

    /// Where a visitor's middle goes, from a step before the sill to the
    /// opening, in the piece's own frame: beside the middle line, too, as
    /// far as a person 0.4 m round keeps from the lining.
    fn walk() -> Vec<Vec3> {
        let way = Way::new();
        let mut line = vec![[0.0, FLOOR, -1.0]];
        for station in 0..=way.last() {
            line.extend([-1.0, 0.0, 1.0].map(|off| way.beside(station, off, 0.0)));
        }
        line.into_iter()
            .map(|at| Vec3::from(at) - Vec3::from(MIDDLE))
            .collect()
    }

    /// Nothing solid but the floor stands in the way, from the ankle to over
    /// a tall head, nor shows through the earth round it: every collider is
    /// a hull, so one part turned solid by a well-meant change would stop
    /// the burrow up.
    #[test]
    fn a_visitor_can_walk_in_to_the_opening() {
        let tree = Burrow.build("");
        let way = Way::new();
        let mut clear: Vec<Vec3> = Vec::new();
        for foot in walk() {
            clear.extend([0.35, 1.0, 1.7, 2.3].map(|up| foot + Vec3::Y * up));
        }
        for station in 0..=way.last() {
            // The earth, as far out as an uneven stretch of it lies.
            for step in 0..=20 {
                let turn = (-10.0 + 10.0 * step as f32).to_radians();
                clear.push(Vec3::from(way.earth(station, turn, 0.05)) - Vec3::from(MIDDLE));
            }
        }
        let mut solids = 0;
        for part in placed(&tree) {
            if !part.node.kind.common().is_some_and(|c| c.solid) {
                continue;
            }
            solids += 1;
            let points = crate::world_builder::primitive_points(&part.node.kind);
            let corners: Vec<Vec3> = points
                .iter()
                .map(|&p| part.world.transform_point(p))
                .collect();
            let hull =
                avian3d::prelude::Collider::convex_hull(&corners).expect("a solid part has a hull");
            for &at in &clear {
                let (_, inside) =
                    hull.project_point(Vec3::ZERO, bevy::math::Quat::IDENTITY, at, true);
                assert!(!inside, "a solid part stands in the way at {at}");
            }
        }
        assert_eq!(solids, 3 + 7 + 4 + 3, "floor, walls, flanks and domes");
    }

    /// What bears a visitor lies under the turf: it wears bare earth and
    /// would show as a brown patch.
    #[test]
    fn the_flanks_lie_under_the_turf() {
        for (at, half) in FLANKS {
            for (_, turn) in turns(24) {
                for step in 0..12 {
                    let up = FRAC_PI_2 * step as f32 / 12.0;
                    let x = at[0] + half[0] * turn.cos() * up.cos();
                    let y = at[1] + half[1] * up.sin();
                    let z = at[2] + half[2] * turn.sin() * up.cos();
                    if y > 0.15 {
                        let turf = skin(x, z).unwrap_or(0.0);
                        assert!(turf > y + 0.1, "({x}, {y}, {z}) shows: turf at {turf}");
                    }
                }
            }
        }
    }

    /// It is made to be added to a region that already holds much: under
    /// half the record a piece may take.
    #[test]
    fn it_is_a_light_piece() {
        let tree = Burrow.build("");
        let bytes = serialized_record_bytes(&tree).expect("serialises");
        let triangles = triangle_count(&tree);
        println!("{bytes} B, {triangles} triangles");
        assert!(bytes < SOFT_RECORD_BUDGET_BYTES / 2, "{bytes} B");
    }
}
