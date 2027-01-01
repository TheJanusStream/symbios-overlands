//! What the clouds are made of (#2164): a map of where they stand and how
//! high, and a block of curls that frays them. Both are worked out once, when
//! the program starts, and read by both cloud shaders - a march through a
//! cloud asks dozens of times, and would be far too dear if every answer had
//! to be worked out.
//!
//! Both repeat without a seam: the map every [`MAP_UNITS`] of the room's
//! `cloud_scale` (5 km at 320 m), the curls every few puffs.
//!
//! Beside each of its values the map holds how steeply it rises round there
//! ([`steepness`]), which says how long a step the walk may take in the clear.
//!
//! The values of the map are spread as the field's always were
//! ([`spread`]), so `cfg::FIELD_THRESHOLDS` holds for it and a cover still
//! covers that share of the sky.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::tasks::futures_lite::future::{block_on, poll_once};
use bevy::tasks::{AsyncComputeTaskPool, Task};

use crate::basis::clouds as cfg;
use crate::pace::{Hurry, Pace};

/// The map's width and height (texels), and how many of the room's
/// `cloud_scale` it spans. `cloud_common.wesl` holds the second as well.
const MAP: usize = 512;
pub(super) const MAP_UNITS: usize = 16;
/// The width, height and depth of the block of curls (texels).
const CURLS: usize = 64;

/// The pictures the cloud material is given. Until they are there the deck is
/// not drawn: a material waits for its pictures.
#[derive(Resource)]
pub struct CloudMaps {
    pub(super) map: Handle<Image>,
    pub(super) curls: Handle<Image>,
    work: Work,
}

enum Work {
    /// Not begun: the first frame does that.
    Due,
    Away(Task<Baked>),
    Done,
}

struct Baked {
    map: Vec<u8>,
    curls: Vec<u8>,
}

impl FromWorld for CloudMaps {
    fn from_world(world: &mut World) -> Self {
        let images = world.resource::<Assets<Image>>();
        let (map, curls) = (images.reserve_handle(), images.reserve_handle());
        Self {
            map,
            curls,
            work: Work::Due,
        }
    }
}

impl CloudMaps {
    /// The same pictures, for the world behind an opening.
    pub(crate) fn lent(&self) -> Self {
        Self {
            map: self.map.clone(),
            curls: self.curls.clone(),
            work: Work::Done,
        }
    }

    /// Whether the pictures are still being made.
    pub fn pending(&self) -> bool {
        !matches!(self.work, Work::Done)
    }
}

/// Has the pictures made, and puts them where the material looks for them.
pub(super) fn hang_the_maps(mut maps: ResMut<CloudMaps>, mut images: ResMut<Assets<Image>>) {
    let baked = match &mut maps.bypass_change_detection().work {
        Work::Done => return,
        Work::Away(task) => block_on(poll_once(task)),
        due @ Work::Due => {
            *due = Work::Away(AsyncComputeTaskPool::get().spawn(bake()));
            return;
        }
    };
    let Some(baked) = baked else {
        return;
    };
    let side = |n: usize| n as u32;
    let pictures = [
        (
            &maps.map,
            baked.map,
            side(MAP),
            1,
            TextureDimension::D2,
            TextureFormat::Rg16Float,
        ),
        (
            &maps.curls,
            baked.curls,
            side(CURLS),
            side(CURLS),
            TextureDimension::D3,
            TextureFormat::R8Unorm,
        ),
    ];
    for (handle, texels, wide, deep, dimension, format) in pictures {
        let picture = picture(texels, wide, deep, dimension, format);
        if let Err(error) = images.insert(handle.id(), picture) {
            warn!("The clouds have lost a picture of theirs: {error}");
        }
    }
    maps.work = Work::Done;
}

async fn bake() -> Baked {
    let mut pace = Pace::gently(&Hurry::default());
    let map = map_texels(&mut pace).await;
    let steep = steepness(&map, &mut pace).await;
    Baked {
        // In bytes the sides of the clouds would be terraced: a step of one
        // is four metres of cloud.
        map: std::iter::zip(with_mips::<2>(map, MAP), with_mips::<2>(steep, MAP))
            .flat_map(|(n, steep)| [n, steep])
            .flat_map(|n| half::f16::from_f32(n).to_le_bytes())
            .collect(),
        curls: with_mips::<3>(curl_texels(&mut pace).await, CURLS)
            .into_iter()
            .map(|curl| (curl.clamp(0.0, 1.0) * 255.0).round() as u8)
            .collect(),
    }
}

/// `texels`, every level of them, as a picture that repeats.
fn picture(
    texels: Vec<u8>,
    wide: u32,
    deep: u32,
    dimension: TextureDimension,
    format: TextureFormat,
) -> Image {
    let mut image = Image::default();
    image.texture_descriptor.size = Extent3d {
        width: wide,
        height: wide,
        depth_or_array_layers: deep,
    };
    image.texture_descriptor.dimension = dimension;
    image.texture_descriptor.format = format;
    image.texture_descriptor.mip_level_count = wide.ilog2() + 1;
    image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.data = Some(texels);
    image
}

/// A repeatable roll of the dice, 0 to 1.
fn roll(x: u32, y: u32, z: u32, salt: u32) -> f32 {
    let mut h = x
        .wrapping_mul(0x8da6_b343)
        .wrapping_add(y.wrapping_mul(0xd816_3841))
        .wrapping_add(z.wrapping_mul(0xcb1a_b31f))
        .wrapping_add(salt.wrapping_mul(0x9e37_79b9));
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846c_a68b);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

/// Smooth hills and hollows about 0, `cells` of them across the tile and the
/// same again past its edge: gradient noise. `at` in tiles.
struct Hills {
    cells: usize,
    leans: Vec<Vec2>,
    aside: Vec2,
}

impl Hills {
    fn new(cells: usize, salt: u32) -> Self {
        let n = cells as u32;
        let leans = (0..n * n)
            .map(|i| Vec2::from_angle(roll(i % n, i / n, 0, salt) * std::f32::consts::TAU))
            .collect();
        // Aside, so that no two of them share the lines they are 0 on.
        let aside = Vec2::new(roll(0, 0, 1, salt), roll(0, 0, 2, salt));
        Self {
            cells,
            leans,
            aside,
        }
    }

    fn at(&self, at: Vec2) -> f32 {
        let p = at * self.cells as f32 + self.aside;
        let (cell, f) = (p.floor(), p - p.floor());
        let corner = |dx: i32, dy: i32| {
            let n = self.cells as i32;
            let (x, y) = (
                (cell.x as i32 + dx).rem_euclid(n),
                (cell.y as i32 + dy).rem_euclid(n),
            );
            self.leans[(y * n + x) as usize].dot(f - Vec2::new(dx as f32, dy as f32))
        };
        let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
        let low = corner(0, 0) * (1.0 - u.x) + corner(1, 0) * u.x;
        let high = corner(0, 1) * (1.0 - u.x) + corner(1, 1) * u.x;
        low * (1.0 - u.y) + high * u.y
    }
}

/// Hills with `octaves` of ever smaller ones on them.
struct Rolling(Vec<Hills>);

impl Rolling {
    fn new(cells: usize, octaves: usize, salt: u32) -> Self {
        Self(
            (0..octaves)
                .map(|o| Hills::new(cells << o, salt + o as u32))
                .collect(),
        )
    }

    fn at(&self, at: Vec2) -> f32 {
        let (mut sum, mut weight, mut share) = (0.0, 0.0, 1.0);
        for hills in &self.0 {
            sum += hills.at(at) * share;
            weight += share;
            share *= 0.5;
        }
        sum / weight
    }
}

/// Domes that lean against each other, `cells` by `cells` of them across the
/// tile: 1 on top of one, down to 0 between them. It is what makes a cloud
/// swell like a cauliflower.
struct Domes {
    cells: usize,
    tops: Vec<Vec2>,
}

impl Domes {
    fn new(cells: usize, salt: u32) -> Self {
        let n = cells as u32;
        Self {
            cells,
            tops: (0..n * n)
                .map(|i| Vec2::new(roll(i % n, i / n, 0, salt), roll(i % n, i / n, 1, salt)))
                .collect(),
        }
    }

    fn at(&self, at: Vec2) -> f32 {
        let p = at * self.cells as f32;
        let (cell, f) = (p.floor().as_ivec2(), p - p.floor());
        let n = self.cells as i32;
        let mut nearest = 1.0_f32;
        for dy in -1..=1 {
            let row = (cell.y + dy).rem_euclid(n) * n;
            for dx in -1..=1 {
                let top = self.tops[(row + (cell.x + dx).rem_euclid(n)) as usize];
                let away = top + Vec2::new(dx as f32, dy as f32) - f;
                nearest = nearest.min(away.length_squared());
            }
        }
        1.0 - nearest
    }
}

/// How the map is mixed: the cells of its rolling ground, of what pushes that
/// about and how far (tiles), and the domes on it with their shares.
const GROUND: usize = 14;
const PUSH: (usize, f32) = (12, 0.55 / MAP_UNITS as f32);
const DOMES: [(usize, f32); 2] = [(22, 0.5), (48, 0.24)];

/// The map's first level.
async fn map_texels(pace: &mut Pace) -> Vec<f32> {
    let ground = Rolling::new(GROUND, 3, 1);
    let push = [Rolling::new(PUSH.0, 2, 11), Rolling::new(PUSH.0, 2, 21)];
    let domes = DOMES.map(|(cells, share)| (Domes::new(cells, cells as u32), share));
    let mut field = Vec::with_capacity(MAP * MAP);
    for y in 0..MAP {
        for x in 0..MAP {
            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / MAP as f32;
            let at = at + Vec2::new(push[0].at(at), push[1].at(at)) * PUSH.1;
            let swells: f32 = domes
                .iter()
                .map(|(domes, share)| domes.at(at) * share)
                .sum();
            field.push(ground.at(at) + swells);
        }
        pace.rest().await;
    }
    let told = spread(&field);
    pace.rest().await;
    field.iter().map(|&value| told.of(value)).collect()
}

/// How steeply the map rises from each texel to any other near it, in its
/// value for each of the room's `cloud_scale`: on a straight way from there
/// the field is nowhere more than that times the way over what it is there. A
/// walk in the clear can take so long a step, and no longer, or it goes
/// through the top of a cloud without having seen it.
///
/// What is near is looked at texel by texel, and what is further off by the
/// highest of each two and each four. Further still no cloud rises so steeply
/// as [`GENTLEST`], which is the least that is ever said.
async fn steepness(map: &[f32], pace: &mut Pace) -> Vec<f32> {
    /// From how many cells off, and to how many, each time.
    const RINGS: [(f32, i32); 3] = [(0.0, 5), (2.0, 6), (2.9, 10)];
    /// How much nearer than its middle the top of a cell of several may be.
    const NEARER: f32 = 0.35;
    let mut steep = vec![GENTLEST; MAP * MAP];
    let (mut low, mut high) = (map.to_vec(), map.to_vec());
    for (level, (from, to)) in RINGS.into_iter().enumerate() {
        let side = MAP >> level;
        if level > 0 {
            low = halved(&low, side, f32::min);
            high = halved(&high, side, f32::max);
        }
        let nearer = if level > 0 { NEARER } else { 0.0 };
        let per_cell = (MAP / MAP_UNITS) as f32 / (1 << level) as f32;
        let around: Vec<(usize, usize, f32)> = (-to..=to)
            .flat_map(|dy| (-to..=to).map(move |dx| (dx, dy)))
            .filter_map(|(dx, dy)| {
                let off = (dx as f32).hypot(dy as f32);
                let wrapped = |d: i32| d.rem_euclid(side as i32) as usize;
                (off > from && off <= to as f32)
                    .then(|| (wrapped(dx), wrapped(dy), per_cell / (off - nearer)))
            })
            .collect();
        for y in 0..side {
            for x in 0..side {
                let here = 0.5 * (low[y * side + x] + high[y * side + x]);
                let most = around.iter().fold(GENTLEST, |most, &(dx, dy, per)| {
                    let there = high[(y + dy) % side * side + (x + dx) % side];
                    most.max((there - here) * per)
                });
                for fine in 0..1 << (2 * level) {
                    let (fx, fy) = (fine % (1 << level), fine >> level);
                    let at = ((y << level) + fy) * MAP + (x << level) + fx;
                    steep[at] = steep[at].max(most);
                }
            }
            pace.rest().await;
        }
    }
    steep
}

/// The least [`steepness`] says: that of a cloud's side which rises twice as
/// far as it goes, where the cloud is as tall as most are for their width.
const GENTLEST: f32 = 0.48;

/// Each two by two of `cells` as one, `side` of them to a side afterwards.
fn halved(cells: &[f32], side: usize, one_of: fn(f32, f32) -> f32) -> Vec<f32> {
    let wide = side * 2;
    (0..side * side)
        .map(|i| {
            let at = i / side * 2 * wide + i % side * 2;
            let pair = |at: usize| one_of(cells[at], cells[at + 1]);
            one_of(pair(at), pair(at + wide))
        })
        .collect()
}

/// Turns the values of a field into those with the spread the clouds' always
/// had: about one half, [`cfg::FIELD_SPREAD`] to a side, as a bell.
struct Spread {
    least: f32,
    per_bin: f32,
    /// At the edges of the bins, one more than there are of those.
    values: Vec<f32>,
}

impl Spread {
    fn of(&self, value: f32) -> f32 {
        let at = ((value - self.least) * self.per_bin).max(0.0);
        let bin = (at as usize).min(self.values.len() - 2);
        let (from, to) = (self.values[bin], self.values[bin + 1]);
        from + (to - from) * (at - bin as f32).min(1.0)
    }
}

fn spread(field: &[f32]) -> Spread {
    const BINS: usize = 8192;
    /// How far inside of the field's bounds every value stays.
    const CLEAR: f32 = 0.002;
    let least = field.iter().copied().fold(f32::MAX, f32::min);
    let most = field.iter().copied().fold(f32::MIN, f32::max);
    let per_bin = BINS as f32 / (most - least).max(1.0e-6);
    let mut counts = vec![0_u32; BINS];
    for &value in field {
        counts[(((value - least) * per_bin) as usize).min(BINS - 1)] += 1;
    }
    let mut below = 0_u32;
    let values = std::iter::once(0)
        .chain(counts)
        .map(|count| {
            below += count;
            let share = f64::from(below) / field.len() as f64;
            let value = 0.5 + cfg::FIELD_SPREAD * bell(share) as f32;
            value.clamp(cfg::FIELD_MIN + CLEAR, cfg::FIELD_MAX - CLEAR)
        })
        .collect();
    Spread {
        least,
        per_bin,
        values,
    }
}

/// How many spreads from the middle of a bell the value lies that `share` of
/// all are under. Abramowitz and Stegun 26.2.23, good to 0.0005.
fn bell(share: f64) -> f64 {
    let tail = share.min(1.0 - share).max(1.0e-9);
    let t = (-2.0 * tail.ln()).sqrt();
    let out = t
        - (2.515_517 + t * (0.802_853 + t * 0.010_328))
            / (1.0 + t * (1.432_788 + t * (0.189_269 + t * 0.001_308)));
    if share < 0.5 { -out } else { out }
}

/// The curls' cells across the block, and their shares.
const PUFFS: [(usize, f32); 3] = [(4, 0.6), (9, 0.27), (19, 0.13)];

/// The first level of the block of curls: balls that lean against each other,
/// 1 in the middle of one and 0 between them, smaller ones on larger.
async fn curl_texels(pace: &mut Pace) -> Vec<f32> {
    let puffs = PUFFS.map(|(cells, share)| {
        let n = cells as u32;
        let middles: Vec<Vec3> = (0..n * n * n)
            .map(|i| {
                let (x, y, z) = (i % n, i / n % n, i / (n * n));
                Vec3::from_array([0, 1, 2].map(|k| roll(x, y, z, 31 * n + k)))
            })
            .collect();
        (cells, share, middles)
    });
    let mut texels = Vec::with_capacity(CURLS * CURLS * CURLS);
    for z in 0..CURLS {
        for y in 0..CURLS {
            for x in 0..CURLS {
                let at = (Vec3::new(x as f32, y as f32, z as f32) + 0.5) / CURLS as f32;
                let mut curl = 0.0;
                for (cells, share, middles) in &puffs {
                    let n = *cells as i32;
                    let p = at * n as f32;
                    let (cell, f) = (p.floor().as_ivec3(), p - p.floor());
                    let mut nearest = 1.0_f32;
                    for dz in -1..=1 {
                        for dy in -1..=1 {
                            for dx in -1..=1 {
                                let beside = IVec3::new(dx, dy, dz);
                                let of = (cell + beside).rem_euclid(IVec3::splat(n));
                                let middle = middles[((of.z * n + of.y) * n + of.x) as usize];
                                let away = middle + beside.as_vec3() - f;
                                nearest = nearest.min(away.length_squared());
                            }
                        }
                    }
                    curl += (1.0 - nearest) * share;
                }
                texels.push(curl);
            }
            pace.rest().await;
        }
    }
    texels
}

/// `texels`, a square (`D` 2) or a block (`D` 3) `side` wide, with every
/// smaller level after it: a texel of the next is the mean of those it covers.
fn with_mips<const D: usize>(mut texels: Vec<f32>, side: usize) -> Vec<f32> {
    let (mut from, mut side) = (0, side);
    while side > 1 {
        let half = side / 2;
        let deep = if D == 3 { half } else { 1 };
        for z in 0..deep {
            for y in 0..half {
                for x in 0..half {
                    let mut sum = 0.0;
                    for i in 0..1_usize << D {
                        let (dx, dy, dz) = (i & 1, i >> 1 & 1, i >> 2);
                        let at = ((z * 2 + dz) * side + y * 2 + dy) * side + x * 2 + dx;
                        sum += texels[from + at];
                    }
                    texels.push(sum / (1_usize << D) as f32);
                }
            }
        }
        from += side.pow(D as u32);
        side = half;
    }
    texels
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The map's first level, as the program makes it.
    pub(crate) fn map() -> Vec<f32> {
        block_on(map_texels(&mut Pace::at_once()))
    }

    /// Every level is there, in the size the picture says, and a level's mean
    /// is that of the one before it.
    #[test]
    fn every_level_of_a_picture_is_there() {
        let block: Vec<f32> = (0..8 * 8 * 8).map(|i| (i * 37 % 251) as f32).collect();
        let whole = with_mips::<3>(block.clone(), 8);
        assert_eq!(whole.len(), 512 + 64 + 8 + 1);
        let mean = |texels: &[f32]| texels.iter().sum::<f32>() / texels.len() as f32;
        for level in [&whole[512..576], &whole[576..584], &whole[584..]] {
            assert!((mean(level) - mean(&block)).abs() < 0.01, "{}", mean(level));
        }
        assert_eq!(
            with_mips::<2>(vec![0.5; 16 * 16], 16).len(),
            256 + 64 + 16 + 4 + 1
        );
    }

    /// Nowhere near a texel does the map rise more steeply than it says there,
    /// or a step in the clear would go through a cloud.
    #[test]
    fn the_map_rises_no_steeper_than_it_says() {
        let map = map();
        let steep = block_on(steepness(&map, &mut Pace::at_once()));
        let (mut steeper, mut looked) = (0, 0);
        for from in (0..MAP * MAP).step_by(37) {
            let (x, y) = (from % MAP, from / MAP);
            for (dx, dy) in [
                (1, 0),
                (0, 3),
                (MAP - 7, 2),
                (9, MAP - 11),
                (MAP - 20, MAP - 5),
                (30, 21),
            ] {
                let there = map[(y + dy) % MAP * MAP + (x + dx) % MAP];
                let off = [dx, dy].map(|d| d.min(MAP - d) as f32);
                let way = off[0].hypot(off[1]) * MAP_UNITS as f32 / MAP as f32;
                looked += 1;
                steeper += usize::from(there > map[from] + steep[from] * way * 1.01);
            }
        }
        // A cell of four is a little rough about where its top is.
        assert!(steeper * 1000 < looked, "{steeper} of {looked}");
        let mean = steep.iter().sum::<f32>() / steep.len() as f32;
        assert!(mean < 3.0 * GENTLEST, "the walk would crawl: {mean}");
    }

    /// Neither picture shows where it begins again: the step over its edge is
    /// no greater than the steps inside it.
    #[test]
    fn both_pictures_repeat_without_a_seam() {
        let map = map();
        let step = |a: usize, b: usize| (map[a] - map[b]).abs();
        let (mut over, mut inside) = (0.0, 0.0);
        for i in 0..MAP {
            over += step(i * MAP, i * MAP + MAP - 1) + step(i, (MAP - 1) * MAP + i);
            inside += step(i * MAP + 200, i * MAP + 201) + step(200 * MAP + i, 201 * MAP + i);
        }
        assert!(over < inside * 1.5, "{over} over the edge, {inside} inside");

        let curls = block_on(curl_texels(&mut Pace::at_once()));
        let (mut over, mut inside) = (0.0, 0.0);
        for i in 0..CURLS * CURLS {
            let (y, z) = (i % CURLS, i / CURLS);
            let row = (z * CURLS + y) * CURLS;
            over += (curls[row] - curls[row + CURLS - 1]).abs();
            inside += (curls[row + 30] - curls[row + 31]).abs();
        }
        assert!(over < inside * 1.5, "{over} over the edge, {inside} inside");
    }
}
