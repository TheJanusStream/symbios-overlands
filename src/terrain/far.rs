//! The far land (#2091): what lies behind a world's edge. A procedural
//! world is a square a kilometre across, and until this it ended there: a
//! straight edge with the empty sky behind it, from the ground and from any
//! aircraft. Round it lies land now - hills, a range, tables, dunes, a wall
//! of ice, a cone, or open sea with islands in it - out to where the haze
//! has taken it all.
//!
//! **Drawn only.** It has no collider, casts no shadow, and nothing that
//! asks for the ground sees it: the heightmap, the walkable extent, the
//! siting, the grass and the return of people who leave the edge
//! (`config::rover::WORLD_EDGE_MARGIN`) are all as they were. Nobody goes
//! there; it reads as far, not as a place kept from anyone, so no kind of
//! it stands all the way round a world like a fence.
//!
//! **From the record alone** ([`FarPlan::of`]): the terrain's seed and
//! shape, its ground layers and its water say what it is, and no field was
//! added for it, so everybody in a world sees the same and every world
//! saved before has one. A world of low relief - the hand-made ones are -
//! gets low hills. A square of Berlin lies in what lies round the city, a
//! plain of fields and woods. An owner who wants the edge and the empty sky
//! has them by `Environment::open_edge` (#2106).
//!
//! **The seam.** The mesh starts on the real land's edge, at its heights
//! and normals, and follows the edge outward, ever more blurred, before its
//! own relief rises: from the ground and from above no line shows where one
//! ends. It is drawn with the ground's own material, the very handle, so
//! the ground's textures, the grass on it, the damp shore, the rain and the
//! snow run on over the edge. What tells the two apart in `splat.wesl` is
//! the mesh: this one has vertex colours, which carry its layer weights -
//! the ground's come from the weight map, which ends at the edge.
//!
//! **The water** runs on too ([`lay_far_sea`]): where the room's sea spans
//! the land, a flat ring of it in the sea's own material, handle and all.
//!
//! **The air.** Bevy's fog adds its own light with every metre and would
//! whiten the far land to nothing long before the sky took it. So past
//! `config::terrain::far::AIR_FROM` metres from the eye the ground and the
//! sea lie in `sky_common.wesl`'s `far_air` instead: the fog adds no more,
//! and what is behind goes on into the very sky drawn there, by how thick
//! the fog is, and wholly before the mesh ends. In thick fog the far land is
//! simply gone.

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy_symbios_ground::{HeightMap, SplatMapper};

use crate::config::terrain::far as cfg;
use crate::pds::{RoomRecord, SovereignGeneratorKind, SovereignTextureConfig};
use crate::splat::SplatTerrainMaterial;
use crate::state::LiveRoomRecord;
use crate::water::sea::{LIES_AS_IT_IS, PAST_THE_EDGE, is_a_sheet, sheet_uniform};
use crate::water::{WaterMaterial, WaterPlane, WaterPlaneIndex, WaterSurfaces};

use super::{FinishedHeightMap, OutgoingTerrain, SplatMaterialHandle, TerrainMesh};

/// The far land's mesh, a child of the terrain it lies round, so it stands
/// and goes with it.
#[derive(Component)]
pub(crate) struct FarLand;

/// The sea outside the world's edge.
#[derive(Component)]
pub(crate) struct FarSea;

/// What stands round a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FarKind {
    /// Soft hills, higher ones behind.
    Hills,
    /// Long ridges one behind the other.
    Ridges,
    /// A range of peaks.
    Range,
    /// Flat-topped tables with steep sides.
    Tables,
    /// Great dunes.
    Dunes,
    /// The front of an ice sheet.
    Ice,
    /// A cone or two over low hills.
    Cones,
    /// Open sea with islands in it.
    Islands,
    /// Fields and woods, nearly flat: round a square of Berlin.
    Plain,
}

/// What the far land of a world is made from, all of it read from the
/// record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FarPlan {
    pub(crate) kind: FarKind,
    /// The terrain's own seed, folded: two worlds of a kind have different
    /// skylines.
    seed: u32,
    /// The height of the far land's highest ground over the edge (m).
    rise: f32,
    /// The room's sea level.
    sea: Option<f32>,
    /// How high in the splat rules' height the highest far ground reads (m):
    /// into the snow band in a cold world, under it in a warm one.
    top: f32,
    /// How much of the far land's green stands as woods, 0 to 1.
    woods: f32,
}

impl FarPlan {
    /// The far land of `record`; none round a world that hangs in nothing.
    pub(crate) fn of(record: &RoomRecord) -> Option<Self> {
        use FarKind::*;
        use SovereignTextureConfig as T;
        if record.environment.open_edge {
            return None;
        }
        let terrain = crate::pds::find_terrain_config(record)
            .cloned()
            .unwrap_or_default();
        // As the wire holds them: a world and its saved self stand in the
        // same land.
        let height = terrain.bands_over().on_wire().0.max(1.0);
        let talus = terrain.thermal_talus_angle.on_wire().0;
        let grass_top = terrain.material.rules[0].height_max.on_wire().0;
        let snow_from = terrain.material.rules[3].height_min.on_wire().0;
        let sea = crate::pds::room::water::room_water_level(record);
        let flooded = sea.map_or(0.0, |sea| sea / height);
        let mesa = terrain.generator_kind == SovereignGeneratorKind::VoronoiTerracing
            && terrain.voronoi_num_terraces >= 3;
        // Berlin's heights are its own, whatever the terrain's fields say.
        let square = record.geo_source.as_ref();
        let kind = match &terrain.material.layers[0] {
            _ if square.is_some() => Plain,
            T::Ice(_) => Ice,
            T::Lava(_) => Cones,
            _ if flooded >= cfg::ISLANDS_FROM => Islands,
            T::CrackedEarth(_) => Tables,
            _ if mesa => Tables,
            T::Sand(_) if grass_top < cfg::DUNES_UNDER_GRASS => Dunes,
            _ if height >= cfg::RANGE_FROM && talus >= cfg::RANGE_TALUS => Range,
            _ if height >= cfg::RIDGES_FROM => Ridges,
            _ => Hills,
        };
        // The land's own relief sets the far land's: a world of low hills
        // lies among hills, one of crags under mountains.
        let (per_metre, least, most) = match kind {
            Hills => (5.4, 100.0, 220.0),
            Ridges => (4.8, 190.0, 310.0),
            Range => (6.5, 380.0, 560.0),
            Tables => (2.4, 70.0, 165.0),
            Dunes => (5.0, 130.0, 210.0),
            Ice => (2.4, 90.0, 140.0),
            Cones => (7.0, 280.0, 440.0),
            Islands => (4.4, 100.0, 270.0),
            Plain => (0.0, cfg::PLAIN_RISE, cfg::PLAIN_RISE),
        };
        let rise = (height * per_metre).clamp(least, most);
        let top = height
            * if snow_from < cfg::SNOW_WORLD {
                match kind {
                    Range | Ridges | Cones | Ice => 1.0,
                    _ => 0.9 * snow_from + 0.1,
                }
            } else {
                (snow_from - cfg::UNDER_SNOW).max(0.1)
            };
        let woods = match &terrain.material.layers[0] {
            T::ForestFloor(_) => 0.85,
            T::Moss(_) => 0.6,
            T::Ground(_) => 0.4,
            _ => 0.0,
        };
        let woods = match kind {
            Plain if woods > 0.0 => cfg::PLAIN_WOODS,
            _ => woods,
        };
        let place = square.map_or(0, |square| {
            (square.min_e as u32).wrapping_mul(0x9E37_79B1) ^ square.min_n as u32
        });
        Some(Self {
            kind,
            seed: (terrain.seed ^ (terrain.seed >> 32)) as u32 ^ 0x5EA5_1DE5 ^ place,
            rise,
            sea,
            top,
            woods,
        })
    }
}

// ---------------------------------------------------------------------------
// Noise: a lattice hash and arithmetic alone, the same on every client.
// ---------------------------------------------------------------------------

pub(super) fn hash(x: i32, z: i32, seed: u32) -> f32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// Smooth value noise in `0..=1`, one feature a unit across.
pub(super) fn noise(p: Vec2, seed: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let (x, z) = (i.x as i32, i.y as i32);
    let a = hash(x, z, seed);
    let b = hash(x + 1, z, seed);
    let c = hash(x, z + 1, seed);
    let d = hash(x + 1, z + 1, seed);
    (a + (b - a) * u.x) * (1.0 - u.y) + (c + (d - c) * u.x) * u.y
}

/// Three octaves of [`noise`], `0..=1`, about 0.5.
pub(super) fn fbm(p: Vec2, seed: u32) -> f32 {
    (noise(p, seed) * 4.0
        + noise(p * 2.03 + 17.3, seed ^ 1) * 2.0
        + noise(p * 4.11 - 9.1, seed ^ 2))
        / 7.0
}

/// Sharp crests, `0..=1`: four octaves folded at their middle, each finer
/// one standing on the crests of the one before.
fn ridged(p: Vec2, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut weight = 1.0;
    let mut amplitude = 0.55;
    let mut q = p;
    for octave in 0..4 {
        let crest = 1.0 - (2.0 * noise(q, seed ^ (octave * 7 + 3)) - 1.0).abs();
        let crest = crest * crest * weight;
        weight = (crest * 1.8).min(1.0);
        sum += crest * amplitude;
        amplitude *= 0.5;
        q = q * 2.07 + 11.7;
    }
    (sum / 0.95).min(1.0)
}

pub(super) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// ---------------------------------------------------------------------------
// The land's edge
// ---------------------------------------------------------------------------

/// The point at share `f` (`0..1`) of the way round the square of half side
/// 1, corners at the quarters.
fn round_the_square(f: f32) -> Vec2 {
    let along = (f * 4.0).rem_euclid(4.0);
    let t = 2.0 * along.fract() - 1.0;
    match along as u32 {
        0 => Vec2::new(t, -1.0),
        1 => Vec2::new(1.0, t),
        2 => Vec2::new(-t, 1.0),
        _ => Vec2::new(-1.0, -t),
    }
}

/// A closed line of values round the world, read as means over a stretch.
struct Round {
    sums: Vec<f64>,
}

impl Round {
    fn new(values: impl Iterator<Item = f32>) -> Self {
        let mut sums = vec![0.0];
        for value in values {
            sums.push(sums[sums.len() - 1] + f64::from(value));
        }
        Self { sums }
    }

    fn len(&self) -> usize {
        self.sums.len() - 1
    }

    /// The sum of the first `upto` values, the line repeating.
    fn upto(&self, upto: f64) -> f64 {
        let n = self.len() as f64;
        let turns = (upto / n).floor();
        let rest = upto - turns * n;
        let i = (rest as usize).min(self.len() - 1);
        let part = rest - i as f64;
        turns * self.sums[self.len()] + self.sums[i] + (self.sums[i + 1] - self.sums[i]) * part
    }

    /// The mean over the share `window` of the line, `f` its middle.
    fn mean(&self, f: f32, window: f32) -> f32 {
        let n = self.len() as f64;
        let half = (f64::from(window) * n * 0.5).max(0.5);
        let at = f64::from(f) * n + 0.5;
        ((self.upto(at + half) - self.upto(at - half)) / (2.0 * half)) as f32
    }
}

/// The real land's edge, as the far land starts from it.
struct Edge<'a> {
    hm: &'a HeightMap,
    half: f32,
    /// The edge's heights, its rise outward (m/m), and how much of it lies
    /// under the sea, round the world.
    heights: Round,
    slopes: Round,
    wet: Round,
}

impl<'a> Edge<'a> {
    fn new(hm: &'a HeightMap, sea: Option<f32>) -> Self {
        let half = (hm.width() - 1) as f32 * hm.scale() * 0.5;
        let at = |j: usize| round_the_square(j as f32 / cfg::EDGE_POINTS as f32);
        let height = |p: Vec2| super::ground_height(hm, p.x, p.y);
        let heights: Vec<f32> = (0..cfg::EDGE_POINTS)
            .map(|j| height(at(j) * half))
            .collect();
        let back = (cfg::SLOPE_OVER / half).min(0.5);
        let slopes = Round::new((0..cfg::EDGE_POINTS).map(|j| {
            let rise = heights[j] - height(at(j) * half * (1.0 - back));
            (rise / (back * half)).clamp(-cfg::SLOPE_MOST, cfg::SLOPE_MOST)
        }));
        let under = |h: &f32| sea.is_some_and(|sea| *h < sea) as u8 as f32;
        Self {
            hm,
            half,
            wet: Round::new(heights.iter().map(under)),
            heights: Round::new(heights.into_iter()),
            slopes,
        }
    }
}

// ---------------------------------------------------------------------------
// The relief
// ---------------------------------------------------------------------------

/// How far out loop `i`'s vertices lie past the edge at unit bearing `dir`.
/// The first few follow the edge; past those each loop wanders in and out
/// with the bearing, so no skyline is a circle's.
fn loop_out(plan: &FarPlan, i: usize, dir: Vec2) -> f32 {
    let out = loops(plan.kind)[i];
    let settled = smoothstep(200.0, 900.0, out) * (1.0 - smoothstep(3400.0, 5000.0, out));
    let wander = noise(dir * 1.7 + 40.0, plan.seed ^ 0x31) - 0.5;
    out * (1.0 + cfg::WANDER * settled * wander)
}

/// The loops of vertices round the world, by how far past its edge they
/// lie (m).
fn loops(kind: FarKind) -> &'static [f32] {
    match kind {
        // A front: its foot and its lip close together, twice for the
        // tables, one row behind the other.
        FarKind::Ice => &[
            0.0, 10.0, 45.0, 140.0, 400.0, 900.0, 1180.0, 1200.0, 1225.0, 1500.0, 2300.0, 3400.0,
            5600.0,
        ],
        FarKind::Tables => &[
            0.0, 10.0, 45.0, 140.0, 400.0, 860.0, 980.0, 1040.0, 1500.0, 1560.0, 2100.0, 2220.0,
            2300.0, 3100.0, 5600.0,
        ],
        _ => &[
            0.0, 10.0, 45.0, 140.0, 380.0, 680.0, 1000.0, 1350.0, 1700.0, 2050.0, 2450.0, 2900.0,
            3700.0, 5600.0,
        ],
    }
}

/// The relief at `p` (world XZ), `out` metres past the edge on loop `i`, at
/// bearing `dir`: metres over the ground the land runs out at.
fn relief(plan: &FarPlan, i: usize, p: Vec2, dir: Vec2, out: f32, half: f32) -> f32 {
    let s = plan.seed;
    // Where round the horizon the land stands high, and where it opens.
    let big = noise(dir * 1.35 + 9.0, s ^ 0x77) * 0.75 + noise(dir * 3.1 - 5.0, s ^ 0x78) * 0.25;
    let open = smoothstep(0.24, 0.62, big);
    let foothills =
        plan.rise.min(110.0) * 0.32 * smoothstep(120.0, 1100.0, out) * fbm(p / 620.0, s);
    let shape = match plan.kind {
        FarKind::Hills | FarKind::Islands => {
            // Islands stand near and alone; behind a lawn it takes hills cut
            // clear of one another to make a skyline.
            let (low, high) = match plan.kind {
                FarKind::Hills => (0.36, 0.66),
                _ => (0.25, 0.85),
            };
            let near = smoothstep(200.0, 1300.0, out) * fbm(p / 760.0, s ^ 5) * 0.55;
            let behind = smoothstep(1200.0, 2700.0, out)
                * smoothstep(low, high, fbm(p / 1350.0, s ^ 6))
                * mix(0.4, 1.0, open);
            near.max(behind)
        }
        FarKind::Ridges => {
            // Long crests along one bearing of the world's own, bent a
            // little.
            let a = hash(3, 1, s) * std::f32::consts::TAU;
            let (across, along) = (Vec2::new(a.cos(), a.sin()), Vec2::new(-a.sin(), a.cos()));
            let bend = (fbm(p / 1500.0, s ^ 7) - 0.5) * 900.0;
            let u = (p.dot(across) + bend) / 780.0;
            let crest = 1.0 - (2.0 * u.rem_euclid(1.0) - 1.0).abs();
            let along = mix(
                0.45,
                1.0,
                noise(Vec2::new(u.floor(), p.dot(along) / 1300.0), s ^ 8),
            );
            let rise = smoothstep(350.0, 2300.0, out);
            rise * (crest * crest * (3.0 - 2.0 * crest) * along * 0.85
                + 0.2 * ridged(p / 520.0, s ^ 9))
                * mix(0.5, 1.0, open)
        }
        FarKind::Plain => {
            // Level fields, and far off a few wooded heights by themselves.
            let swell = smoothstep(200.0, 1500.0, out) * fbm(p / 1100.0, s ^ 5) * 0.2;
            let heights = smoothstep(1300.0, 2700.0, out)
                * smoothstep(0.46, 0.74, fbm(p / 1300.0, s ^ 6))
                * mix(0.35, 1.0, open);
            swell.max(heights)
        }
        FarKind::Range => {
            let rise =
                smoothstep(800.0, 2500.0, out) * (1.0 - 0.45 * smoothstep(3000.0, 4600.0, out));
            rise * mix(0.25, 1.0, open) * mix(0.25, 1.0, ridged(p / 1500.0, s ^ 11))
        }
        FarKind::Dunes => {
            // Star dunes far off: a long windward slope and a short lee.
            let a = hash(5, 2, s) * std::f32::consts::TAU;
            let wind = Vec2::new(a.cos(), a.sin());
            let bend = (fbm(p / 900.0, s ^ 13) - 0.5) * 1100.0;
            let u = ((p.dot(wind) + bend) / 820.0).rem_euclid(1.0);
            let wave = if u < 0.72 { u / 0.72 } else { (1.0 - u) / 0.28 };
            let rise = smoothstep(150.0, 1900.0, out);
            rise * wave
                * wave
                * (3.0 - 2.0 * wave)
                * mix(0.35, 1.0, fbm(p / 1250.0, s ^ 14))
                * mix(0.5, 1.0, open)
        }
        FarKind::Ice => {
            // The front stands from its lip on, broken at its top, and sinks
            // to snowfields where the horizon opens.
            let stands = smoothstep(0.30, 0.46, big);
            let jag = noise(dir * 58.0, s ^ 15) * 0.22 + noise(dir * 17.0, s ^ 16) * 0.2;
            let lip = match i {
                0..=6 => 0.0,
                7 => 0.72 + jag * 0.5,
                8 => 0.72 + jag,
                _ => 0.9 + 0.5 * smoothstep(1300.0, 3400.0, out) * fbm(p / 1100.0, s ^ 17),
            };
            stands * lip
        }
        FarKind::Tables => {
            // Two rows of tables, each its own cut of the horizon.
            let cut = |freq: f32, salt: u32, from: f32| {
                smoothstep(from, from + 0.045, noise(dir * freq + 3.0, s ^ salt))
            };
            let front = cut(3.4, 19, 0.56) * 0.55;
            let back = cut(2.3, 23, 0.42) * mix(0.8, 1.0, noise(dir * 2.3 + 3.0, s ^ 29));
            match i {
                0..=5 => 0.0,
                6 => front * 0.45,
                7 | 8 => front,
                9 | 10 => back * 0.12,
                11 => back * 0.5,
                12 | 13 => back,
                _ => back * 0.8,
            }
        }
        FarKind::Cones => {
            let mut cones = 0.0f32;
            for k in 0..2 {
                if k == 1 && hash(7, 7, s) < 0.45 {
                    break;
                }
                let a = hash(k, 31, s) * std::f32::consts::TAU;
                let far = half + mix(1900.0, 2500.0, hash(k, 32, s));
                let foot = mix(1500.0, 1150.0, k as f32);
                let d = (p - Vec2::new(a.cos(), a.sin()) * far).length() / foot;
                let flank = (1.0 - d).max(0.0).powi(2) * 1.25;
                // A crater: the top cut off.
                cones = cones.max(flank.min(0.9) * mix(1.0, 0.6, k as f32));
            }
            let hills = smoothstep(900.0, 2400.0, out)
                * smoothstep(0.36, 0.66, fbm(p / 1100.0, s ^ 6))
                * mix(0.4, 1.0, open);
            cones.max(0.34 * hills)
        }
    };
    foothills + plan.rise * shape
}

// ---------------------------------------------------------------------------
// The mesh
// ---------------------------------------------------------------------------

/// The parts of the far land's mesh.
struct FarMesh {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// Build the far land of `plan` round `hm`, coloured by `mapper`'s rules.
fn build(plan: &FarPlan, hm: &HeightMap, mapper: &SplatMapper) -> FarMesh {
    let edge = Edge::new(hm, plan.sea);
    let half = edge.half;
    let mut positions: Vec<Vec3> = Vec::new();
    let mut starts: Vec<(usize, usize)> = Vec::new();
    // A strip under the real land's own edge, so that no crack shows
    // between its grid and this coarser one.
    let tuck = (cfg::TUCK_IN / half).min(0.5);
    starts.push((0, cfg::EDGE_POINTS));
    for j in 0..cfg::EDGE_POINTS {
        let p = round_the_square(j as f32 / cfg::EDGE_POINTS as f32) * half * (1.0 - tuck);
        positions.push(Vec3::new(
            p.x,
            super::ground_height(hm, p.x, p.y) - cfg::TUCK_UNDER,
            p.y,
        ));
    }
    let count = loops(plan.kind).len();
    for i in 0..count {
        let points = if i == 0 {
            cfg::EDGE_POINTS
        } else {
            cfg::SEGMENTS
        };
        starts.push((positions.len(), points));
        for j in 0..points {
            let f = j as f32 / points as f32;
            positions.push(vertex(plan, &edge, i, f));
        }
    }
    let mut indices = Vec::new();
    for pair in starts.windows(2) {
        stitch(pair[0], pair[1], &positions, &mut indices);
    }

    let mut normals = vec![Vec3::ZERO; positions.len()];
    for t in indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| positions[i as usize]);
        let face = (b - a).cross(c - a);
        for &i in t {
            normals[i as usize] += face;
        }
    }
    for normal in &mut normals {
        *normal = normal.normalize_or(Vec3::Y);
    }
    // The seam takes the real land's own light.
    for j in 0..2 * cfg::EDGE_POINTS {
        let p = positions[j];
        let at = |v: f32| (v + half).clamp(0.0, 2.0 * half);
        normals[j] = Vec3::from_array(hm.get_normal_at(at(p.x), at(p.z)));
    }

    let mut weights: Vec<[f32; 4]> = positions
        .iter()
        .zip(&normals)
        .map(|(p, n)| weights_at(plan, &edge, mapper, *p, *n))
        .collect();
    // Two loops lie many times further apart than two vertices along one:
    // read as they fall, a patch of grass or snow would be a rectangle with
    // two straight sides. So each loop's are drawn out along it by about
    // half as far as the next loop lies.
    let outs = loops(plan.kind);
    for (i, &(start, count)) in starts[1..].iter().enumerate().skip(2) {
        let apart = outs[i] - outs[i - 1];
        let step = std::f32::consts::TAU * (half + outs[i]) / count as f32;
        let window = (apart / step / count as f32).min(0.1);
        let own = &mut weights[start..start + count];
        let lines: [Round; 4] =
            std::array::from_fn(|layer| Round::new(own.iter().map(|w| w[layer])));
        for (j, w) in own.iter_mut().enumerate() {
            *w = std::array::from_fn(|layer| lines[layer].mean(j as f32 / count as f32, window));
        }
    }
    FarMesh {
        positions,
        normals,
        weights,
        indices,
    }
}

/// The vertex of loop `i` at share `f` of the way round.
fn vertex(plan: &FarPlan, edge: &Edge, i: usize, f: f32) -> Vec3 {
    let half = edge.half;
    let square = round_the_square(f);
    if i == 0 {
        let p = square * half;
        return Vec3::new(p.x, super::ground_height(edge.hm, p.x, p.y), p.y);
    }
    let dir = square.normalize();
    let out = loop_out(plan, i, dir);
    // From the square's shape to a circle's.
    let rounded = smoothstep(60.0, 1700.0, out);
    let p = (square * (half + out)).lerp(dir * (half + out) * 1.12, rounded);

    // The land runs on from its edge, blurred the more the further out,
    // and on up or down the way the edge was going.
    let window = |out: f32, m: f32| ((out * m) / (8.0 * half)).min(0.32);
    let mut base = edge.heights.mean(f, window(out, 1.1))
        + edge.slopes.mean(f, window(out + 12.0, 1.1)) * out * (-out / cfg::SLOPE_FADES).exp();
    let mut land = 1.0;
    if let Some(sea) = plan.sea {
        let bed = sea - cfg::SEA_BED;
        let sinks = if plan.kind == FarKind::Islands {
            // Open water all round, whatever the edge does.
            smoothstep(60.0, 420.0, out)
        } else {
            smoothstep(0.35, 0.7, edge.wet.mean(f, window(out + 60.0, 1.6)))
                * smoothstep(30.0, 320.0, out)
        };
        // Land that is no bay keeps dry.
        let dry = base.max(sea + cfg::SHORE * smoothstep(60.0, 400.0, out));
        base = mix(
            mix(base, dry, smoothstep(40.0, 200.0, out) * (1.0 - sinks)),
            bed,
            sinks,
        );
        // Out in the water stand islands, and the far shore of a bay.
        let shores = noise(dir * 1.9 + 21.0, plan.seed ^ 0x91);
        let stands = if plan.kind == FarKind::Islands {
            smoothstep(0.50, 0.68, fbm(p / 900.0 + dir * 0.7, plan.seed ^ 0x92))
                * smoothstep(700.0, 1300.0, out)
                * (1.0 - smoothstep(3200.0, 4200.0, out))
        } else {
            smoothstep(0.42, 0.58, shores) * smoothstep(1300.0, 2100.0, out)
        };
        let shore = mix(bed, sea + cfg::SHORE, stands);
        base = base.max(shore * sinks + base * (1.0 - sinks));
        land = mix(1.0, stands, sinks);
    }
    let y = base + relief(plan, i, p, dir, out, half) * land;
    Vec3::new(p.x, y, p.y)
}

/// Triangles between two closed loops of vertices (first index, count),
/// facing up, however many each has.
fn stitch(a: (usize, usize), b: (usize, usize), positions: &[Vec3], indices: &mut Vec<u32>) {
    let (mut i, mut j) = (0, 0);
    let at = |(start, count): (usize, usize), k: usize| (start + k % count) as u32;
    while i < a.1 || j < b.1 {
        // Step along whichever loop lags behind.
        let next_a = (i + 1) as f32 / a.1 as f32;
        let next_b = (j + 1) as f32 / b.1 as f32;
        let step_a = j >= b.1 || (i < a.1 && next_a <= next_b);
        let mut t = if step_a {
            i += 1;
            [at(a, i - 1), at(a, i), at(b, j)]
        } else {
            j += 1;
            [at(b, j), at(b, j - 1), at(a, i)]
        };
        let [p, q, r] = t.map(|k| positions[k as usize].xz());
        if (q - p).perp_dot(r - p) > 0.0 {
            t.swap(1, 2);
        }
        indices.extend(t);
    }
}

/// The ground layers' shares at a vertex, by the world's own splat rules.
/// Two readings differ from the ground's. Its height is read against how
/// high the far land stands, not in metres: by the ground's rules a hill
/// twice as high as the world's would be bare earth or snow all over. And
/// its slopes are read steeper the further off they are: this mesh rounds a
/// crag to a ramp, which would carry a lawn.
///
/// Berlin's ground goes by what stands on it and not by those rules; so the
/// plain round it has its green, and bare fields in it.
fn weights_at(plan: &FarPlan, edge: &Edge, mapper: &SplatMapper, p: Vec3, n: Vec3) -> [f32; 4] {
    let out = p.x.abs().max(p.z.abs()) - edge.half;
    if plan.kind == FarKind::Plain {
        let field = 0.85 * smoothstep(0.54, 0.60, noise(p.xz() / 520.0, plan.seed ^ 0x51));
        return [1.0 - field, field, 0.0, 0.0];
    }
    let own = smoothstep(150.0, 900.0, out);
    let low = plan.sea.unwrap_or(0.0).max(0.0);
    let share = ((p.y - low) / (plan.rise * 0.95)).clamp(0.0, 1.0);
    let height = mix(p.y, low + (plan.top - low).max(0.0) * share, own);
    let steeper = 1.0 + own * (cfg::STEEPER - 1.0);
    let level = Vec2::new(n.x, n.z) * steeper;
    let slope = 1.0 - n.y / (level.length_squared() + n.y * n.y).sqrt();
    let raw: [f32; 4] = std::array::from_fn(|i| mapper.rules[i].weight(height, slope));
    let total: f32 = raw.iter().sum();
    if total > f32::EPSILON {
        raw.map(|w| w / total)
    } else {
        // As the ground reads a slope no rule covers: rock.
        [0.0, 0.0, 1.0, 0.0]
    }
}

/// The mesh the GPU takes: the ground's own attributes - its UVs run on
/// past 0 and 1, so its textures do - and the weights as vertex colours.
/// No CPU copy is kept, as none is of the ground's.
fn mesh_of(parts: FarMesh, half: f32) -> Mesh {
    let uvs: Vec<[f32; 2]> = parts
        .positions
        .iter()
        .map(|p| [(p.x + half) / (2.0 * half), (p.z + half) / (2.0 * half)])
        .collect();
    let tangents: Vec<[f32; 4]> = parts
        .normals
        .iter()
        .map(|n| {
            let t = (Vec3::X - *n * n.x).normalize_or(Vec3::X);
            [t.x, t.y, t.z, 1.0]
        })
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, parts.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, parts.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, parts.weights)
    .with_inserted_indices(Indices::U32(parts.indices))
}

// ---------------------------------------------------------------------------
// Systems
// ---------------------------------------------------------------------------

/// The far land's systems, the same for the game and the render tool. They
/// wait for the terrain and the record by themselves, and lie idle until
/// either moves.
pub(super) fn register(app: &mut App) {
    app.add_systems(
        Update,
        (
            lay_far_land.after(super::heightmap::spawn_terrain_mesh),
            lay_far_sea,
            haze_the_far_land
                .after(crate::drawn_environment::DrawEnvironmentSet)
                .after(super::splat::apply_splat_textures),
        ),
    );
}

/// Lay the far land round the terrain that stands: when a new one is
/// spawned, and when an edit of the record moves what it is made from (a
/// water level, a splat rule).
#[allow(clippy::too_many_arguments)]
fn lay_far_land(
    mut commands: Commands,
    record: Option<Res<LiveRoomRecord>>,
    heightmap: Option<Res<FinishedHeightMap>>,
    material: Option<Res<SplatMaterialHandle>>,
    terrain: Query<Entity, (With<TerrainMesh>, Without<OutgoingTerrain>)>,
    standing: Query<Entity, With<FarLand>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    reshaped: Option<Res<super::LastReshaped>>,
    mut laid: Local<Option<(FarPlan, String)>>,
) {
    let (Some(record), Some(heightmap), Some(material), Some(mut meshes)) =
        (record, heightmap, material, meshes)
    else {
        return;
    };
    // Somebody shaped the ground where this land begins: it has to begin at
    // the new heights, and nothing else says so.
    let at_the_edge = reshaped.is_some_and(|piece| {
        let inside = heightmap.walkable_half_extent() - cfg::SLOPE_OVER - heightmap.0.scale();
        piece.is_changed()
            && (piece.0.lo.min_element() < -inside || piece.0.hi.max_element() > inside)
    });
    let fresh = material.is_changed() || at_the_edge;
    if !fresh && !record.is_changed() {
        return;
    }
    let Ok(terrain) = terrain.single() else {
        return;
    };
    let mapper = super::splat::record_splat_mapper(Some(&record.0));
    let wanted = FarPlan::of(&record.0).map(|plan| (plan, format!("{:?}", mapper.rules)));
    if !fresh && wanted == *laid {
        return;
    }
    for entity in &standing {
        commands.entity(entity).try_despawn();
    }
    *laid = wanted;
    let Some((plan, _)) = &*laid else {
        return;
    };
    let hm = &heightmap.0;
    let started = bevy::platform::time::Instant::now();
    let parts = build(plan, hm, &mapper);
    info!(
        "far land: {:?}, {} triangles, {:.1} ms",
        plan,
        parts.indices.len() / 3,
        started.elapsed().as_secs_f32() * 1000.0
    );
    let half = (hm.width() - 1) as f32 * hm.scale() * 0.5;
    commands.entity(terrain).with_children(|parent| {
        parent.spawn((
            FarLand,
            Mesh3d(meshes.add(mesh_of(parts, half))),
            MeshMaterial3d(material.0.clone()),
            NotShadowCaster,
        ));
    });
}

/// Whether `plane` is the room's sea over the whole of a land of half side
/// `half`: level, unbounded, and no smaller than the land.
fn is_the_sea(plane: &WaterPlane, half: f32) -> bool {
    let tf = &plane.world_from_local;
    let reach = plane.local_half_extents * tf.scale.xz().abs();
    plane.owner != WaterPlane::NO_OWNER
        && plane.cells.is_none()
        && plane.depth.is_none()
        && (tf.rotation * Vec3::X).x.abs() > 0.9999
        && (tf.rotation * Vec3::Y).y > 0.9999
        && reach.x + 1.0 >= half + tf.translation.x.abs()
        && reach.y + 1.0 >= half + tf.translation.z.abs()
}

/// What the sea outside was laid from: its material, its level and the
/// rectangle it starts at.
type SeaKey = (AssetId<WaterMaterial>, [f32; 5]);

/// Run the room's sea on past the world's edge: a flat ring round its
/// plane, drawn with the plane's own material, so its waves, its colours and
/// the sky in it go on without a line. Water to nobody: the registry the
/// physics asks has the plane alone.
#[allow(clippy::too_many_arguments)]
fn lay_far_sea(
    mut commands: Commands,
    record: Option<Res<LiveRoomRecord>>,
    heightmap: Option<Res<FinishedHeightMap>>,
    surfaces: Option<Res<WaterSurfaces>>,
    waters: Query<(&WaterPlaneIndex, &MeshMaterial3d<WaterMaterial>)>,
    standing: Query<Entity, With<FarSea>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<WaterMaterial>>>,
    mut laid: Local<Option<SeaKey>>,
) {
    // Berlin's waters are its own bodies, and end with it.
    let sea = record
        .zip(heightmap)
        .zip(surfaces)
        .filter(|((record, _), _)| record.0.geo_source.is_none() && !record.0.environment.open_edge)
        .and_then(|((_, heightmap), surfaces)| {
            let half = heightmap.walkable_half_extent();
            waters.iter().find_map(|(index, material)| {
                let plane = surfaces.planes.get(index.0)?;
                is_the_sea(plane, half).then(|| {
                    let tf = plane.world_from_local;
                    let reach = plane.local_half_extents * tf.scale.xz().abs();
                    let [x, y, z] = tf.translation.to_array();
                    // A sea that is a sheet runs on itself for a way (#2161).
                    let on = if is_a_sheet(&tf, plane.local_half_extents, plane.depth) {
                        PAST_THE_EDGE
                    } else {
                        0.0
                    };
                    let reach = reach + on;
                    (material.0.clone(), [x, y, z, reach.x, reach.y])
                })
            })
        });
    // The room's own sea lies in the far air with what runs on from it.
    if let Some((material, [.., reach_x, reach_z])) = &sea
        && let Some(mut materials) = materials
        && let Some(as_it_is) = materials.get(material).map(|m| &m.extension.uniforms)
    {
        let sheet = if as_it_is.sheet.w > 0.0 {
            sheet_uniform(Vec2::new(*reach_x, *reach_z))
        } else {
            as_it_is.sheet
        };
        if (as_it_is.scatter_color.w != cfg::AIR_FROM || as_it_is.sheet != sheet)
            && let Some(mut m) = materials.get_mut(material)
        {
            m.extension.uniforms.scatter_color.w = cfg::AIR_FROM;
            m.extension.uniforms.sheet = sheet;
        }
    }
    let wanted = sea.as_ref().map(|(material, at)| (material.id(), *at));
    if wanted == *laid && (wanted.is_some() != standing.is_empty()) {
        return;
    }
    for entity in &standing {
        commands.entity(entity).try_despawn();
    }
    *laid = wanted;
    if let (Some((material, [x, y, z, reach_x, reach_z])), Some(mut meshes)) = (sea, meshes) {
        commands.spawn((
            FarSea,
            Mesh3d(meshes.add(sea_ring(Vec2::new(reach_x, reach_z)))),
            MeshMaterial3d(material),
            Transform::from_xyz(x, y, z),
            NotShadowCaster,
        ));
    }
}

/// A flat ring from the rectangle of half sides `inner` out to
/// [`cfg::SEA_OUT`] past it.
fn sea_ring(inner: Vec2) -> Mesh {
    let corners = [
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
    ];
    let positions: Vec<Vec3> = [Vec2::ZERO, Vec2::splat(cfg::SEA_OUT)]
        .iter()
        .flat_map(|out| corners.map(|c| c * (inner + *out)))
        .map(|p| Vec3::new(p.x, 0.0, p.y))
        .collect();
    let mut indices = Vec::new();
    for k in 0..4u32 {
        let next = (k + 1) % 4;
        indices.extend([k, next, k + 4, next, next + 4, k + 4]);
    }
    let vertices = positions.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; vertices])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![LIES_AS_IT_IS; vertices])
    .with_inserted_indices(Indices::U32(indices))
}

/// Keep the far air as the room's is drawn: the sky it goes into and from
/// where on, and the woods on the far land, in the ground's material -
/// written only when they moved, as a material write rebuilds its bind
/// group (#1675).
fn haze_the_far_land(
    drawn: Option<Res<crate::drawn_environment::DrawnEnvironment>>,
    record: Option<Res<LiveRoomRecord>>,
    material: Option<Res<SplatMaterialHandle>>,
    materials: Option<ResMut<Assets<SplatTerrainMaterial>>>,
) {
    let (Some(drawn), Some(record), Some(material), Some(mut materials)) =
        (drawn, record, material, materials)
    else {
        return;
    };
    if !drawn.is_changed() && !record.is_changed() && !material.is_changed() {
        return;
    }
    let sky = crate::sky::drawn_sky(&drawn.env);
    let far_sky = sky.zenith.truncate().extend(sky.look.x);
    let plan = FarPlan::of(&record.0);
    // A world that hangs in nothing keeps the room's own fog throughout.
    let begins = if plan.is_some() { cfg::AIR_FROM } else { 0.0 };
    let far_air = Vec4::new(sky.look.w, begins, cfg::GONE_FROM, cfg::GONE_BY);
    let far_look = Vec4::new(cfg::SEAM_M, plan.map_or(0.0, |plan| plan.woods), 0.0, 0.0);
    let handle = &material.0;
    let stale = materials.get(handle).is_some_and(|m| {
        let u = &m.extension.uniforms;
        u.far_sky != far_sky || u.far_air != far_air || u.far_look != far_look
    });
    if stale && let Some(mut m) = materials.get_mut(handle) {
        let u = &mut m.extension.uniforms;
        u.far_sky = far_sky;
        u.far_air = far_air;
        u.far_look = far_look;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A land of 511 cells of 2 m, rolling, higher to the east.
    fn land() -> HeightMap {
        let mut hm = HeightMap::new(512, 512, 2.0);
        for z in 0..512usize {
            for x in 0..512usize {
                let (u, v) = (x as f32 / 511.0, z as f32 / 511.0);
                let y = 14.0 + 12.0 * u + 5.0 * (u * 23.0).sin() * (v * 17.0).cos();
                hm.set(x, z, y);
            }
        }
        hm
    }

    /// The seeds the whole of these tests ask: worlds on their own ground.
    fn worlds() -> impl Iterator<Item = (u64, RoomRecord)> {
        (0..60u64).filter_map(|seed| {
            let did = format!("did:seed:{seed}");
            let record = crate::worlds::build_room_with_source(seed, &did, None);
            record.geo_source.is_none().then_some((seed, record))
        })
    }

    /// What lies round a world comes from its record: the same from the
    /// record read back from the wire, one of its own for every seed, every
    /// kind of it somewhere, low hills round a world nobody shaped, a plain
    /// of its own round every square of Berlin, and none where the owner
    /// wants none (#2106).
    #[test]
    fn a_world_s_far_land_is_its_records() {
        let mut kinds = std::collections::HashSet::new();
        let mut plans = Vec::new();
        for (seed, record) in worlds() {
            let plan = FarPlan::of(&record).expect("a world on its own ground has one");
            let read: RoomRecord =
                serde_json::from_str(&serde_json::to_string(&record).unwrap()).unwrap();
            assert_eq!(FarPlan::of(&read), Some(plan), "seed {seed}");
            kinds.insert(plan.kind);
            plans.push(plan.seed);
        }
        assert!(kinds.len() >= 6, "{kinds:?}");
        let all = plans.len();
        plans.sort();
        plans.dedup();
        assert_eq!(plans.len(), all, "two worlds under one skyline");
        let plain =
            FarPlan::of(&crate::worlds::build_room_for_did("")).expect("a plain world has one");
        assert!(plain.rise <= 220.0, "{plain:?}");

        let square = |min_e: i32| RoomRecord {
            geo_source: Some(crate::pds::GeoSource::berlin(geodata::GeoSquare {
                min_e,
                min_n: 5_820_000,
                size_m: 1000,
            })),
            ..crate::worlds::build_room_for_did("")
        };
        let one = FarPlan::of(&square(390_000)).expect("a square has one");
        assert_eq!(one.kind, FarKind::Plain);
        assert_ne!(Some(one), FarPlan::of(&square(391_000)));

        for mut record in [crate::worlds::build_room_for_did(""), square(390_000)] {
            record.environment.open_edge = true;
            let read: RoomRecord =
                serde_json::from_str(&serde_json::to_string(&record).unwrap()).unwrap();
            assert!(read.environment.open_edge);
            assert_eq!(FarPlan::of(&read), None);
        }
    }

    /// The mesh round every kind of world: it starts on the real land's
    /// edge, at its height, within a triangle's sag; every triangle faces
    /// up; its weights share the ground out; it stays within its triangles
    /// ([`cfg::EDGE_POINTS`]); and it runs on until the haze has taken all
    /// of it, seen from the middle of the world's nearest edge.
    #[test]
    fn the_far_land_starts_on_the_edge_and_ends_in_the_haze() {
        use FarKind::*;
        let hm = land();
        let half = 511.0;
        let record = crate::worlds::build_room_for_did("");
        let mapper = super::super::splat::record_splat_mapper(Some(&record));
        let plain = FarPlan::of(&record).unwrap();
        for kind in [
            Hills, Ridges, Range, Tables, Dunes, Ice, Cones, Islands, Plain,
        ] {
            for sea in [None, Some(18.0)] {
                let plan = FarPlan {
                    kind,
                    sea,
                    rise: 200.0,
                    ..plain
                };
                let mesh = build(&plan, &hm, &mapper);
                assert!(mesh.indices.len() / 3 <= 15_000, "{kind:?}");
                for p in &mesh.positions[cfg::EDGE_POINTS..2 * cfg::EDGE_POINTS] {
                    let ground = super::super::ground_height(&hm, p.x, p.z);
                    assert!((p.y - ground).abs() < 1.0e-3, "{kind:?}: {p} on {ground}");
                    let out = p.x.abs().max(p.z.abs());
                    assert!((out - half).abs() < 1.0e-2, "{kind:?}: {p}");
                }
                for t in mesh.indices.as_chunks::<3>().0 {
                    let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
                    assert!((b - a).cross(c - a).y >= 0.0, "{kind:?}: {a} {b} {c}");
                }
                for (p, w) in mesh.positions.iter().zip(&mesh.weights) {
                    assert!(p.is_finite(), "{kind:?}");
                    assert!(
                        (w.iter().sum::<f32>() - 1.0).abs() < 1.0e-3,
                        "{kind:?}: {w:?}"
                    );
                }
                let last = &mesh.positions[mesh.positions.len() - cfg::SEGMENTS..];
                for p in last {
                    let reach = (p.xz() - Vec2::new(half, 0.0)).length();
                    assert!(reach >= cfg::GONE_BY, "{kind:?}: ends in sight at {reach}");
                }
            }
        }
        const { assert!(cfg::SEA_OUT > cfg::GONE_BY && cfg::GONE_BY > cfg::GONE_FROM) };
    }

    /// Nothing the far land draws stands in the first metres past the edge:
    /// what a person at the edge has before them is their own land running
    /// on, no wall.
    #[test]
    fn the_land_runs_on_before_it_rises() {
        let hm = land();
        let record = crate::worlds::build_room_for_did("");
        let mapper = super::super::splat::record_splat_mapper(Some(&record));
        let plain = FarPlan::of(&record).unwrap();
        for (kind, rise) in [(FarKind::Range, 340.0), (FarKind::Ice, 100.0)] {
            let plan = FarPlan {
                kind,
                rise,
                ..plain
            };
            let mesh = build(&plan, &hm, &mapper);
            for p in &mesh.positions[cfg::EDGE_POINTS..] {
                let out = p.x.abs().max(p.z.abs()) - 511.0;
                if out < 150.0 {
                    let edge = p.xz().clamp(Vec2::splat(-511.0), Vec2::splat(511.0));
                    let ground = super::super::ground_height(&hm, edge.x, edge.y);
                    assert!(
                        p.y - ground <= 4.0 + 0.35 * out,
                        "{kind:?}: {p}, {out} m out over {ground}"
                    );
                }
            }
        }
    }

    /// The sea outside is laid round the room's own sea and no other water:
    /// not a lake's rectangle, and not a river's slope.
    #[test]
    fn only_a_sea_over_the_whole_land_runs_on() {
        let plane = |reach: f32, turn: Quat| WaterPlane {
            world_from_local: Transform::from_xyz(0.0, 4.0, 0.0).with_rotation(turn),
            local_half_extents: Vec2::splat(reach),
            flow_strength: 0.0,
            owner: 0,
            cells: None,
            depth: None,
            withheld: false,
        };
        assert!(is_the_sea(&plane(520.0, Quat::IDENTITY), 511.0));
        assert!(!is_the_sea(&plane(60.0, Quat::IDENTITY), 511.0));
        assert!(!is_the_sea(
            &plane(520.0, Quat::from_rotation_z(0.1)),
            511.0
        ));
    }

    /// The water's shader goes into the sky where the ground's does.
    #[test]
    fn the_sea_goes_with_the_land() {
        let wgsl = include_str!("../../assets/shaders/water.wesl");
        for line in [
            format!("const FAR_GONE_FROM: f32 = {:?};", cfg::GONE_FROM),
            format!("const FAR_GONE_BY: f32 = {:?};", cfg::GONE_BY),
        ] {
            assert!(wgsl.contains(&line), "water.wesl moved: {line}");
        }
    }
}
