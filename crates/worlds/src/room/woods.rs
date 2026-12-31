//! Where a seeded world's woods stand (#2090): groves with an edge, chosen
//! by a slow noise over the land and by what the place offers - behind the
//! landmark, at the foot of a slope, along the water - and never strewn
//! evenly.
//!
//! The stands of [`super::scatters`] still strew a tree here and there over
//! the whole land, fewer of them than they did ([`strewn`]). The woods are
//! copies of the same trees,
//! in small discs that overlap: a wood is a heart and the lobes it grew
//! towards the best ground beside it, so its edge follows the land. Where a
//! biome grows no wood the same choice of ground gets what lies there
//! instead: drifts of boulders, blocks of ice.
//!
//! Sited after the arrival, the settlement, its paths and all else, and
//! clear of them; the view from the landing down to the landmark stays
//! open. The compile keeps every copy off what stands besides (#1776), by
//! the full map, which this has not seen.

use super::crafts::{Ground, Kept};
use super::scatters::TreeSpecies;
use super::siting::TerrainProbe;
use super::viewpoint::Viewpoint;
use crate::pds::generator::TortureParams;
use crate::pds::texture::SovereignTextureConfig;
use crate::pds::{
    BiomeFilter, Fp, Fp2, Fp3, Generator, GeneratorKind, Placement, PrimCommon, ScatterBounds,
    SovereignMaterialSettings, WaterRelation,
};
use crate::seeded::scene::BiomeArchetype;

/// Sub-stream salt distinct from every sibling room deriver.
const WOODS_STREAM_SALT: u64 = 0x2090_0D50_2090_0D50;

/// The most entities a world's groves add to it: kept back from the
/// vegetation budget the stands and the ground cover share, and small beside
/// it.
pub const MOST_ENTITIES: u64 = 4_000;

/// How much of its stands' trees a world with woods keeps strewn over the
/// land: the rest is what its woods are made of, so that they cost a
/// browser little more than the even strewing did.
const STREWN: f64 = 0.5;

/// The share of a stand's count that `biome` strews evenly.
pub fn strewn(biome: BiomeArchetype) -> f64 {
    if share(biome).woods > 0 { STREWN } else { 1.0 }
}

/// The generator a glacial world's blocks of ice are placed by.
pub const ICE: &str = "ice_block";

/// What grows or lies in a grove.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crop {
    /// The trees of the world's stand of this index.
    Stand(usize),
    /// One tree of that stand on a spot of its own (#2092).
    Tree(usize),
    /// The world's boulders.
    Boulders,
    /// Blocks of ice.
    Ice,
}

/// One disc of a wood.
#[derive(Clone, Copy, Debug)]
pub struct Grove {
    pub crop: Crop,
    pub at: [f32; 2],
    pub radius: f32,
    pub count: u32,
    pub local_seed: u64,
}

/// How much a biome's land carries.
struct Share {
    /// How many woods, and of how many discs each at the most.
    woods: usize,
    lobes: usize,
    /// How wide a disc is (m), and the ground one tree of it has (m2).
    radius: f32,
    room: f32,
    /// Whether trees line the water, and one stands beside the first view.
    shore: bool,
    frame: bool,
    /// How many drifts of rock or ice.
    drifts: usize,
}

fn share(biome: BiomeArchetype) -> Share {
    use BiomeArchetype::*;
    let wood = |woods, lobes, radius, room| Share {
        woods,
        lobes,
        radius,
        room,
        shore: true,
        frame: true,
        drifts: 0,
    };
    match biome {
        Jungle => wood(3, 3, 30.0, 92.0),
        TemperateForest | Boreal => wood(3, 3, 32.0, 100.0),
        Lush => wood(3, 3, 29.0, 100.0),
        Wetland => wood(3, 3, 28.0, 100.0),
        Coastal => wood(3, 3, 26.0, 100.0),
        Meadow => wood(3, 2, 22.0, 95.0),
        Savanna => wood(4, 2, 30.0, 210.0),
        Alpine => Share {
            shore: false,
            drifts: 3,
            ..wood(3, 3, 28.0, 95.0)
        },
        Tundra => Share {
            shore: false,
            drifts: 3,
            ..wood(3, 2, 24.0, 95.0)
        },
        // Dry land: a stand here and there, and the rock that weathered out.
        Arid | Badlands | Volcanic => Share {
            shore: false,
            drifts: 6,
            ..wood(4, 1, 24.0, 110.0)
        },
        Glacial => Share {
            woods: 0,
            shore: false,
            frame: false,
            drifts: 7,
            ..wood(0, 0, 24.0, 100.0)
        },
    }
}

/// The nearest a wood's middle stands to the landing, and the farthest (m):
/// round the arrival the ground is open, and past the fog nobody sees one.
const NEAREST: f32 = 34.0;
const FARTHEST: f32 = 300.0;

/// How far ahead of an arrival by the water no wood hides it (m, #2092).
const OVER_WATER: f32 = 75.0;

/// And how far ahead of one on a height (m, #2116).
const BELOW: f32 = 95.0;

/// How far apart two woods stand at the least, middle to middle (m).
const APART: f32 = 95.0;

/// The steepest ground a wood is chosen on (rise over run).
const STEEPEST: f32 = 0.42;

/// How far over the water a wood's middle stands on the probe (m), which
/// reads the shore by metres off.
const FREEBOARD: f32 = 1.5;

/// The steepest ground still called the foot of a slope, how far off the
/// slope is looked for (m), and how much it must rise to there (m).
const FOOT_SLOPE: f32 = 0.2;
const FOOT_REACH: f32 = 40.0;
const FOOT_RISE: f32 = 9.0;

/// Eight ways round, for looking about without a sine: two peers must
/// choose alike.
const WAYS: [[f32; 2]; 8] = [
    [1.0, 0.0],
    [0.707, 0.707],
    [0.0, 1.0],
    [-0.707, 0.707],
    [-1.0, 0.0],
    [-0.707, -0.707],
    [0.0, -1.0],
    [0.707, -0.707],
];

/// A number of 0 to 1 for the lattice point `(x, z)` of `seed`.
fn hash(seed: u64, x: i64, z: i64) -> f32 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (z as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

/// Smooth noise of 0 to 1 whose hills lie some `wave` metres apart.
fn noise(seed: u64, at: [f32; 2], wave: f32) -> f32 {
    let (gx, gz) = (at[0] / wave, at[1] / wave);
    let (x, z) = (gx.floor(), gz.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, tz) = (ease(gx - x), ease(gz - z));
    let h = |i, j| hash(seed, x as i64 + i, z as i64 + j);
    let near = h(0, 0) + (h(1, 0) - h(0, 0)) * tx;
    let far = h(0, 1) + (h(1, 1) - h(0, 1)) * tx;
    near + (far - near) * tz
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dz) = (a[0] - b[0], a[1] - b[1]);
    (dx * dx + dz * dz).sqrt()
}

/// Whether a species makes a wood: a tree with a crown over a trunk.
fn is_canopy(species: TreeSpecies) -> bool {
    !matches!(
        species,
        TreeSpecies::Bush
            | TreeSpecies::Fern
            | TreeSpecies::WoodFern
            | TreeSpecies::Banana
            | TreeSpecies::Fiddlehead
            | TreeSpecies::SiphonLily
    )
}

/// Whether a species makes a wood to stand in (#2092): a crown over a
/// visitor's head, unlike a cactus or a dead shrub.
fn shades(species: TreeSpecies) -> bool {
    is_canopy(species)
        && !matches!(
            species,
            TreeSpecies::Cactus
                | TreeSpecies::DeadShrub
                | TreeSpecies::Agave
                | TreeSpecies::PricklyPear
                | TreeSpecies::NerveFan
                | TreeSpecies::GlassReed
        )
}

/// The highest ground the trees of the world of `scene` and `room_seed` grow
/// on (world Y), as [`Land::treeline`] has it; `None` for a world without a
/// tree to stand under (#2092).
pub fn grove_line(scene: &crate::seeded::SceneCharacter, room_seed: u64) -> Option<f32> {
    let shape = crate::TerrainShape::from_scene(scene, room_seed);
    let grows = super::scatters::TreeScatters::from_scene(scene, room_seed)
        .scatters
        .iter()
        .any(|stand| shades(stand.species));
    (grows && share(scene.biome).woods > 0).then(|| {
        treeline(
            shape.height_scale,
            shape.water_level_fraction * shape.height_scale,
        )
    })
}

/// The highest a tree grows (world Y) in a world whose land stands `height`
/// tall round water at `water`.
pub fn treeline(height: f32, water: f32) -> f32 {
    water + 0.65 * (height - water).max(1.0)
}

/// Whether a species likes its feet by the water.
fn likes_water(species: TreeSpecies) -> bool {
    matches!(
        species,
        TreeSpecies::Mangrove | TreeSpecies::Palm | TreeSpecies::Birch | TreeSpecies::Bamboo
    )
}

/// What the woods are sited by.
pub struct Land<'a> {
    pub probe: &'a TerrainProbe,
    pub view: &'a Viewpoint,
    /// The landmark the arrival looks at, and its ground's radius.
    pub landmark: ([f32; 2], f32),
    /// What already stands, its paths among it.
    pub kept: &'a Kept,
    /// The highest a tree grows (world Y).
    pub treeline: f32,
}

impl Land<'_> {
    /// How far `at` lies ahead of the landing, and how far aside of the way
    /// to the landmark.
    fn ahead(&self, at: [f32; 2]) -> (f32, f32) {
        let [tx, tz] = self.view.way;
        let (dx, dz) = (at[0] - self.view.landing[0], at[1] - self.view.landing[1]);
        (dx * tx + dz * tz, dx * -tz + dz * tx)
    }

    /// Whether a disc of `radius` at `at` leaves the arrival and the view to
    /// the landmark open: outside a wedge that widens with the way, up to
    /// just past the landmark - and off the water a shore's arrival looks
    /// over (#2092), out to [`OVER_WATER`].
    fn leaves_the_view(&self, at: [f32; 2], radius: f32) -> bool {
        if self.view.layout == super::layout::Layout::Shore {
            let [tx, tz] = self.view.toward;
            let (dx, dz) = (at[0] - self.view.landing[0], at[1] - self.view.landing[1]);
            let (on, off) = (dx * tx + dz * tz, dx * -tz + dz * tx);
            if on > -radius && on < OVER_WATER && off.abs() < 8.0 + 0.45 * on.max(0.0) + radius {
                return false;
            }
        }
        // Who looks out over a country sees no crowns before it, from a height
        // least of all; one under trees has them all round.
        let open = match self.view.layout {
            super::layout::Layout::Rise => Some((BELOW, 0.55)),
            super::layout::Layout::Forecourt | super::layout::Layout::Foot => Some((65.0, 0.4)),
            _ => None,
        };
        if let Some((far, wide)) = open {
            let [tx, tz] = self.view.toward;
            let (dx, dz) = (at[0] - self.view.landing[0], at[1] - self.view.landing[1]);
            let (on, off) = (dx * tx + dz * tz, dx * -tz + dz * tx);
            if on > -radius && on < far && off.abs() < 9.0 + wide * on.max(0.0) + radius {
                return false;
            }
        }
        let (ahead, aside) = self.ahead(at);
        let (mark, _) = self.ahead(self.landmark.0);
        let wedge = 9.0 + 0.16 * ahead.max(0.0);
        ahead < -radius || ahead > mark + self.landmark.1 || aside.abs() > wedge + radius
    }

    /// Whether anything can grow or lie at `at`.
    fn is_ground(&self, at: [f32; 2], highest: f32) -> bool {
        let edge = self.probe.half_extent() - 24.0;
        let y = self.probe.height_between(at);
        at[0].abs() < edge
            && at[1].abs() < edge
            && y > self.probe.water_y() + FREEBOARD
            && y < highest
            && self.probe.slope_at(at) < STEEPEST
    }

    /// How much `at` offers a wood: the noise, and more where it would
    /// stand behind the landmark, at the foot of a slope or by the water.
    fn offer(&self, at: [f32; 2], seed: u64) -> f32 {
        let mut offer = 0.7 * noise(seed, at, 110.0) + 0.3 * noise(seed ^ 1, at, 45.0);
        let shore = self.probe.shore_distance(at);
        if shore < 60.0 {
            offer += 0.18;
        }
        if self.is_foot(at) {
            offer += 0.25;
        }
        let (ahead, aside) = self.ahead(at);
        let (mark, _) = self.ahead(self.landmark.0);
        let past = ahead - mark - self.landmark.1;
        if (0.0..120.0).contains(&past) && aside.abs() < 30.0 + 0.4 * past {
            offer += 0.45;
        }
        // Nearer is seen better, and what lies ahead is seen first.
        let far = distance(at, self.view.landing);
        offer += 0.25 * (1.0 - far / FARTHEST);
        if ahead > 0.0 {
            offer += 0.15;
        }
        offer
    }

    /// Whether `at` lies at the foot of a slope.
    fn is_foot(&self, at: [f32; 2]) -> bool {
        let y = self.probe.height_between(at);
        self.probe.slope_at(at) < FOOT_SLOPE
            && WAYS.iter().any(|w| {
                let up = [at[0] + w[0] * FOOT_REACH, at[1] + w[1] * FOOT_REACH];
                self.probe.height_between(up) > y + FOOT_RISE
            })
    }

    /// Every point a probe cell apart where `radius` metres of wood may
    /// stand, the best offer first.
    fn places(&self, radius: f32, highest: f32, seed: u64) -> Vec<([f32; 2], f32)> {
        let landing = self.view.landing;
        let step = self.probe.cell_size();
        let steps = (FARTHEST / step) as i32;
        let mut places: Vec<([f32; 2], f32)> = (-steps..=steps)
            .flat_map(|j| (-steps..=steps).map(move |i| (i, j)))
            .map(|(i, j)| [landing[0] + i as f32 * step, landing[1] + j as f32 * step])
            .filter(|at| {
                let far = distance(*at, landing);
                (NEAREST + radius * 0.5..=FARTHEST).contains(&far)
                    && self.is_ground(*at, highest)
                    && self.leaves_the_view(*at, radius)
                    && self.kept.clear(&Ground::disc(*at, radius * 0.35), 0.0)
            })
            .map(|at| (at, self.offer(at, seed)))
            .collect();
        // Stable: equals keep their rows, as every peer's do.
        places.sort_by(|a, b| b.1.total_cmp(&a.1));
        places
    }
}

/// The groves of a world of `biome`, whose stands grow `stands`.
pub fn choose(
    land: &Land,
    biome: BiomeArchetype,
    stands: &[TreeSpecies],
    room_seed: u64,
) -> Vec<Grove> {
    let seed = room_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ WOODS_STREAM_SALT;
    let share = share(biome);
    let mut groves: Vec<Grove> = Vec::new();
    let mut plant = |crop, at, radius, count: f32| {
        let n = groves.len() as u64;
        groves.push(Grove {
            crop,
            at,
            radius,
            count: (count.round() as u32).max(1),
            local_seed: seed.wrapping_add((n + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93)),
        });
    };
    let canopy: Vec<usize> = (0..stands.len())
        .filter(|&i| is_canopy(stands[i]))
        .collect();
    let low: Vec<usize> = (0..stands.len())
        .filter(|&i| !is_canopy(stands[i]))
        .collect();

    if !canopy.is_empty() {
        let places = land.places(share.radius, land.treeline, seed);
        let mut hearts: Vec<[f32; 2]> = Vec::new();
        for wood in 0..share.woods {
            let Some(&(heart, _)) = places
                .iter()
                .find(|(at, _)| hearts.iter().all(|other| distance(*at, *other) >= APART))
            else {
                break;
            };
            hearts.push(heart);
            // A wood is of one kind of tree, another strewn among it.
            let main = canopy[wood % canopy.len()];
            let other = canopy[(wood + 1) % canopy.len()];
            let mut discs = vec![heart];
            while discs.len() < share.lobes {
                // The best ground a lobe's width from the wood so far.
                let next = places.iter().find(|(at, _)| {
                    let near = discs
                        .iter()
                        .map(|disc| distance(*at, *disc))
                        .fold(f32::INFINITY, f32::min);
                    (0.8 * share.radius..1.25 * share.radius).contains(&near)
                        && hearts[..wood]
                            .iter()
                            .all(|h| distance(*at, *h) >= APART * 0.6)
                });
                match next {
                    Some(&(at, _)) => discs.push(at),
                    None => break,
                }
            }
            for (k, &at) in discs.iter().enumerate() {
                let size = 0.8 + 0.4 * hash(seed, k as i64, wood as i64 + 50);
                let radius = share.radius * size;
                let trees = std::f32::consts::PI * radius * radius / share.room;
                if k > 0 && k % 3 == 2 && other != main {
                    plant(Crop::Stand(other), at, radius, trees);
                } else {
                    plant(Crop::Stand(main), at, radius, trees);
                }
                // The wood's hem: what grows low, wider than the trees.
                if let Some(&bush) = low.get(wood % low.len().max(1)) {
                    plant(Crop::Stand(bush), at, radius * 1.3, trees * 0.25);
                }
            }
        }

        // A line of trees along the water, the nearest stretch of it.
        if share.shore {
            let main = canopy
                .iter()
                .copied()
                .find(|&i| likes_water(stands[i]))
                .unwrap_or(canopy[0]);
            let mut bank: Vec<([f32; 2], f32)> = land
                .places(6.0, land.treeline, seed)
                .into_iter()
                .filter(|(at, _)| land.probe.shore_distance(*at) < 26.0)
                .map(|(at, _)| (at, distance(at, land.view.landing)))
                .collect();
            bank.sort_by(|a, b| a.1.total_cmp(&b.1));
            if let Some(&(first, _)) = bank.first() {
                let mut line = vec![first];
                while line.len() < 9 {
                    let next = bank.iter().find(|(at, _)| {
                        let last = distance(*at, line[line.len() - 1]);
                        (13.0..26.0).contains(&last)
                            && line.iter().all(|other| distance(*at, *other) >= 13.0)
                    });
                    match next {
                        Some(&(at, _)) => line.push(at),
                        None => break,
                    }
                }
                if line.len() >= 3 {
                    for at in line {
                        plant(Crop::Stand(main), at, 5.0, 2.0);
                    }
                }
            }
        }

        // A tree beside the first view, past the gate and the monument: a near
        // edge to it, its crown reaching into the frame and no further.
        let grove = land.view.trees();
        if !grove.is_empty() {
            // The wood the visitor stands in (#2092): each tree on its own
            // spot, as the arrival chose them, clear of all but the ground
            // the settlement keeps for that arrival.
            let main = canopy
                .iter()
                .copied()
                .find(|&i| shades(stands[i]))
                .unwrap_or(canopy[0]);
            let kept = Kept(
                land.kept
                    .0
                    .iter()
                    .copied()
                    .filter(|ground| ground.a != land.view.landing || ground.b != ground.a)
                    .collect(),
            );
            for at in grove {
                if land.is_ground(at, land.treeline) && kept.clear(&Ground::disc(at, 1.0), 0.5) {
                    plant(Crop::Tree(main), at, 1.0, 1.0);
                }
            }
        } else if share.frame && land.view.layout != super::layout::Layout::Shore {
            // Not by the water, whose view it would stand across (#2092).
            let [tx, tz] = land.view.way;
            let landing = land.view.landing;
            let spot = [28.0, 33.0, 38.0, 24.0]
                .into_iter()
                .flat_map(|on| {
                    [1.0, -1.0]
                        .into_iter()
                        .flat_map(move |side| [0.72, 0.64].map(|t| (on, side * on * t)))
                })
                .map(|(on, aside)| {
                    [
                        landing[0] + tx * on - tz * aside,
                        landing[1] + tz * on + tx * aside,
                    ]
                })
                .find(|at| {
                    land.is_ground(*at, land.treeline)
                        && land.leaves_the_view(*at, 4.0)
                        && land.kept.clear(&Ground::disc(*at, 1.5), 5.0)
                });
            if let Some(at) = spot {
                plant(Crop::Stand(canopy[0]), at, 2.0, 1.0);
            }
        }
    }

    if share.drifts > 0 {
        let crop = if biome == BiomeArchetype::Glacial {
            Crop::Ice
        } else {
            Crop::Boulders
        };
        let places = land.places(12.0, f32::INFINITY, seed ^ 2);
        let mut drifts: Vec<[f32; 2]> = Vec::new();
        for drift in 0..share.drifts {
            let Some(&(at, _)) = places
                .iter()
                .find(|(at, _)| drifts.iter().all(|other| distance(*at, *other) >= 48.0))
            else {
                break;
            };
            drifts.push(at);
            let radius = 12.0 + 12.0 * hash(seed, drift as i64, 90);
            plant(crop, at, radius, radius * 1.1);
        }
    }
    groves
}

/// A block of ice, broken off and frozen in again: a rough lump taller than
/// it is wide, blue where the light goes through it.
fn ice_block() -> Generator {
    Generator::from_kind(GeneratorKind::Cuboid {
        size: Fp3([2.8, 3.2, 2.2]),
        common: PrimCommon {
            solid: true,
            material: SovereignMaterialSettings {
                base_color: Fp3([0.72, 0.86, 0.95]),
                roughness: Fp(0.25),
                uv_scale: Fp(0.4),
                texture: SovereignTextureConfig::Ice(Default::default()),
                ..Default::default()
            },
            torture: TortureParams {
                twist: Fp(0.5),
                taper: Fp2([0.75, 0.45]),
                shear: Fp2([0.45, 0.2]),
                ..Default::default()
            },
            ..Default::default()
        },
    })
}

/// Put `groves` into the world: scatters of the generators its stands
/// (`tree_scatter_0` and on) and its boulders have, and one of ice where
/// there is some. `stands` are each stand's species and what one of its
/// trees costs in entities, `(height, water)` the world's.
pub fn wire(
    groves: &[Grove],
    stands: &[(TreeSpecies, u64)],
    (height, water): (f32, f32),
    generators: &mut std::collections::HashMap<String, Generator>,
    placements: &mut Vec<Placement>,
) {
    let cost = |grove: &Grove| {
        let each = match grove.crop {
            Crop::Stand(i) | Crop::Tree(i) => stands.get(i).map_or(1, |(_, each)| *each),
            Crop::Boulders | Crop::Ice => 1,
        };
        each * u64::from(grove.count)
    };
    let asked: u64 = groves.iter().map(cost).sum();
    let share = (MOST_ENTITIES as f64 / asked.max(1) as f64).min(1.0);
    if groves.iter().any(|grove| grove.crop == Crop::Ice) {
        generators.insert(ICE.to_string(), ice_block());
    }
    for grove in groves {
        let (generator_ref, naturalness, biomes) = match grove.crop {
            Crop::Stand(i) => {
                let Some((species, _)) = stands.get(i) else {
                    continue;
                };
                let mut n = super::scatters::stand_naturalness(*species, height, water);
                // The grove itself is the clump, and its rim thins out.
                n.clumping = Fp(0.15);
                n.edge_falloff = Fp(0.5);
                (format!("tree_scatter_{i}"), n, vec![0, 1])
            }
            // Where its arrival read the ground: on snow and in a marsh as well,
            // where no wood of the stand's own grows.
            Crop::Tree(i) => {
                let Some((species, _)) = stands.get(i) else {
                    continue;
                };
                let mut n = super::scatters::stand_naturalness(*species, height, water);
                n.clumping = Fp(0.0);
                n.edge_falloff = Fp(0.0);
                n.altitude_band = None;
                n.above_water_band = None;
                (format!("tree_scatter_{i}"), n, vec![0, 1, 2, 3])
            }
            Crop::Boulders | Crop::Ice => {
                let mut n = super::rocks::field_naturalness();
                n.edge_falloff = Fp(0.9);
                n.scale_jitter = Fp(0.6);
                let name = match grove.crop {
                    Crop::Ice => ICE,
                    _ => "boulder",
                };
                (name.to_string(), n, vec![0, 1, 2, 3])
            }
        };
        placements.push(Placement::Scatter {
            generator_ref,
            bounds: ScatterBounds::Circle {
                center: Fp2(grove.at),
                radius: Fp(grove.radius),
            },
            count: ((f64::from(grove.count) * share) as u32).max(1),
            local_seed: grove.local_seed,
            biome_filter: BiomeFilter {
                biomes,
                water: WaterRelation::Above,
            },
            snap_to_terrain: true,
            random_yaw: true,
            avoid_urban: true,
            float_on_water: false,
            naturalness,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gen_jobs::HeightmapData;

    /// A land of 512 m that rises to the north, a lake in its south-east.
    fn land() -> TerrainProbe {
        let (grid, cell) = (129usize, 4.0f32);
        let mut data = Vec::with_capacity(grid * grid);
        for z in 0..grid {
            for x in 0..grid {
                let (x, z) = ((x as f32 - 64.0) * cell, (z as f32 - 64.0) * cell);
                let hill = (-z - 60.0).max(0.0) * 0.3;
                let lake = (1.0 - distance([x, z], [150.0, 90.0]) / 80.0).max(0.0) * 30.0;
                data.push(12.0 + hill - lake);
            }
        }
        TerrainProbe::new(
            &HeightmapData {
                width: grid as u32,
                height: grid as u32,
                scale: cell,
                data,
            },
            6.0,
        )
    }

    const VIEW: Viewpoint = Viewpoint::looking([0.0, 60.0], [0.0, -1.0], 0.0);

    /// Woods stand clear of the arrival, of the view to the landmark and of
    /// what was built, and the same seed chooses the same ones.
    #[test]
    fn woods_leave_the_first_view_and_what_stands_alone() {
        let probe = land();
        let house = Ground::disc([-60.0, 20.0], 14.0);
        let kept = Kept(vec![house]);
        let land = Land {
            probe: &probe,
            view: &VIEW,
            landmark: ([0.0, 0.0], 12.0),
            kept: &kept,
            treeline: 60.0,
        };
        let stands = [
            TreeSpecies::Sympodial,
            TreeSpecies::Birch,
            TreeSpecies::Bush,
        ];
        for seed in 0..40 {
            let groves = choose(&land, BiomeArchetype::TemperateForest, &stands, seed);
            assert!(groves.len() > 8, "seed {seed}: {} groves", groves.len());
            for grove in &groves {
                // A hem reaches past the wood it is round by its own rule.
                let hem = matches!(grove.crop, Crop::Stand(i) if !is_canopy(stands[i]));
                let r = grove.radius / if hem { 1.3 } else { 1.0 };
                assert!(
                    land.leaves_the_view(
                        grove.at,
                        r.min(share(BiomeArchetype::TemperateForest).radius)
                    ),
                    "seed {seed}: {grove:?}"
                );
                assert!(distance(grove.at, VIEW.landing) > 20.0, "{grove:?}");
                assert!(distance(grove.at, [-60.0, 20.0]) > 14.0, "{grove:?}");
            }
            let again = choose(&land, BiomeArchetype::TemperateForest, &stands, seed);
            assert_eq!(format!("{groves:?}"), format!("{again:?}"));
        }
    }

    /// Where nothing grows the same ground carries rock or ice.
    #[test]
    fn a_bare_land_has_drifts() {
        let probe = land();
        let kept = Kept(Vec::new());
        let land = Land {
            probe: &probe,
            view: &VIEW,
            landmark: ([0.0, 0.0], 12.0),
            kept: &kept,
            treeline: 60.0,
        };
        for (biome, crop) in [
            (BiomeArchetype::Glacial, Crop::Ice),
            (BiomeArchetype::Volcanic, Crop::Boulders),
            (BiomeArchetype::Arid, Crop::Boulders),
        ] {
            let groves = choose(&land, biome, &[], 7);
            assert!(groves.len() >= 3, "{biome:?}: {}", groves.len());
            assert!(groves.iter().all(|grove| grove.crop == crop));
        }
    }

    /// Every scatter names a generator its world has, and a glacial world's
    /// ice is one of them.
    #[test]
    fn every_grove_is_planted_from_a_generator_of_its_world() {
        for seed in 0..60u64 {
            let record = crate::build_room(seed, "did:test:woods");
            for placement in &record.placements {
                if let Placement::Scatter { generator_ref, .. } = placement {
                    assert!(
                        record.generators.contains_key(generator_ref),
                        "seed {seed}: {generator_ref}"
                    );
                }
            }
        }
    }
}
