//! What the rock is made from: the ground as it was when it was looked at -
//! its heights, where it is a cliff, what paints it - read once, and by every
//! piece of rock made on a thread of its own.

use std::hash::{BuildHasher, Hash, Hasher};
use std::sync::Arc;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_symbios_ground::{HeightMap, SplatMapper};

use super::beds::Beds;
use crate::config::terrain::crags as cfg;
use crate::ground_cover::CoverMask;
use crate::pace::Pace;
use crate::terrain::far::{mix, noise, smoothstep};
use crate::terrain::tunnels::Tunnels;

/// A land as its rock sees it.
pub(super) struct Land {
    /// Heightmap points a side, the metres between them, and half the land's
    /// side.
    side: usize,
    cell: f32,
    pub half: f32,
    heights: Vec<f32>,
    normals: Vec<Vec3>,
    /// How much of a cliff each point is, 0 to 1.
    cliff: Vec<f32>,
    /// How far its rock may stand out, 0 to 1: hardly at all where somebody
    /// on foot comes up against it, as they would stand in it.
    room: Vec<f32>,
    /// What is built.
    built: Arc<CoverMask>,
    mapper: SplatMapper,
    pub beds: Beds,
    pub seed: u32,
    /// The pieces that have rock in them, each with a mark of all it is made
    /// from: one of the same mark looks the same.
    pub pieces: HashMap<IVec2, u64>,
}

impl Land {
    /// Look at the land `hm`, its paint laid by `mapper`. Nothing stands
    /// where `built` says something is, nor at a tunnel's mouth. With a pause
    /// wherever `pace` wants one: in a browser it is done between the frames.
    pub(super) async fn survey(
        hm: &HeightMap,
        mapper: SplatMapper,
        built: Arc<CoverMask>,
        tunnels: Option<&Arc<Tunnels>>,
        seed: u32,
        pace: &mut Pace,
    ) -> Self {
        let (side, cell) = (hm.width(), hm.scale());
        let heights = hm.data().to_vec();
        pace.rest().await;
        let normals: Vec<Vec3> = hm.normals_grid().iter().map(|n| Vec3::from(*n)).collect();
        let (low, high) = heights
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), &y| (l.min(y), h.max(y)));
        let mut land = Self {
            side,
            cell,
            half: (side - 1) as f32 * cell * 0.5,
            heights,
            normals,
            cliff: Vec::with_capacity(side * side),
            room: Vec::with_capacity(side * side),
            built,
            mapper,
            beds: Beds::of(seed, low, high),
            seed,
            pieces: HashMap::default(),
        };
        for row in 0..side {
            pace.rest().await;
            for i in row * side..(row + 1) * side {
                let cliff = land.cliff_at(i, tunnels);
                land.cliff.push(cliff);
            }
        }
        for row in 0..side {
            pace.rest().await;
            for i in row * side..(row + 1) * side {
                let room = land.room_at(i);
                land.room.push(room);
            }
        }
        land.find_pieces(pace).await;
        land
    }

    /// How much of a cliff the heightmap's point `i` is, 0 to 1.
    fn cliff_at(&self, i: usize, tunnels: Option<&Arc<Tunnels>>) -> f32 {
        let slope = 1.0 - self.normals[i].y;
        if slope < cfg::STEEP_FROM - 0.05 {
            return 0.0;
        }
        let at = Vec2::new((i % self.side) as f32, (i / self.side) as f32) * self.cell - self.half;
        let ragged = 0.1 * (noise(at / 9.0, self.seed ^ 0x21) - 0.5);
        let steep = smoothstep(cfg::STEEP_FROM, cfg::STEEP_FULL, slope + ragged);
        if steep <= 0.0 {
            return 0.0;
        }
        let rock = shares(&self.mapper, self.heights[i], slope)[2];
        // The ground's shader paints loose stone over every slope, in the
        // look of its rock.
        let rock = rock.max(scree_at(at, self.normals[i].y));
        let painted = smoothstep(cfg::PAINTED_FROM, cfg::PAINTED_FULL, rock);
        if painted <= 0.0
            || !free(&self.built, at)
            || tunnels.is_some_and(|t| near_an_opening(t, at))
        {
            return 0.0;
        }
        steep * painted
    }

    /// How far the rock at the heightmap's point `i` may stand out, 0 to 1.
    fn room_at(&self, i: usize) -> f32 {
        if self.cliff[i] <= 0.0 {
            return 0.0;
        }
        let side = self.side as i32;
        let (x, z) = (i as i32 % side, i as i32 / side);
        let near = (cfg::REACHED_M.0 / self.cell).ceil() as i32;
        let mut over = cfg::REACHED_M.1;
        for z in (z - near).max(0)..=(z + near).min(side - 1) {
            for x in (x - near).max(0)..=(x + near).min(side - 1) {
                let there = (z * side + x) as usize;
                if 1.0 - self.normals[there].y < cfg::STEEP_FROM {
                    over = over.min((self.heights[i] - self.heights[there]).abs());
                }
            }
        }
        smoothstep(0.3, 1.0, over / cfg::REACHED_M.1)
    }

    /// Say which pieces have rock in them, and the mark of each.
    async fn find_pieces(&mut self, pace: &mut Pace) {
        // What lies in all of them alike.
        let mut all = bevy::platform::hash::FixedHasher.build_hasher();
        format!("{:?}", self.mapper.rules).hash(&mut all);
        (self.seed, self.side, self.cell.to_bits()).hash(&mut all);
        let n = (self.half / cfg::CHUNK_M).ceil() as i32;
        let mut pieces = HashMap::default();
        for at in (-n..n).flat_map(|z| (-n..n).map(move |x| IVec2::new(x, z))) {
            pace.rest().await;
            // A stone comes from as far as it falls.
            let lo = at.as_vec2() * cfg::CHUNK_M - 10.0;
            let points = || self.points(lo, cfg::CHUNK_M + 20.0);
            if points().all(|i| self.cliff[i] <= 0.02) {
                continue;
            }
            let mut mark = all.clone();
            for i in points() {
                (self.heights[i].to_bits(), self.cliff[i].to_bits()).hash(&mut mark);
            }
            self.hash_built(lo, cfg::CHUNK_M + 20.0, &mut mark);
            pieces.insert(at, mark.finish());
        }
        self.pieces = pieces;
    }

    /// What is built in the square from `lo`, `side` metres wide, and as far
    /// round it as it keeps rock off.
    fn hash_built(&self, lo: Vec2, side: f32, mark: &mut impl Hasher) {
        let (size, texel) = (self.built.size(), self.built.texel());
        let at = |p: Vec2| {
            let t = (p - self.built.origin()) / texel;
            t.clamp(Vec2::ZERO, Vec2::splat(size as f32)).as_uvec2()
        };
        let (a, b) = (
            at(lo - cfg::KEEP_OFF - texel),
            at(lo + side + cfg::KEEP_OFF + texel),
        );
        for z in a.y as usize..b.y as usize {
            mark.write(&self.built.bytes()[z * size + a.x as usize..z * size + b.x as usize]);
        }
    }

    /// The metres between the heightmap's points.
    pub(super) fn cell(&self) -> f32 {
        self.cell
    }

    /// The cell `xz` lies in and how far into it.
    fn place(&self, xz: Vec2) -> (usize, Vec2) {
        let most = (self.side - 1) as f32;
        let g = ((xz + self.half) / self.cell).clamp(Vec2::ZERO, Vec2::splat(most));
        let low = g.floor().min(Vec2::splat(most - 1.0));
        (low.y as usize * self.side + low.x as usize, g - low)
    }

    /// The drawn ground's height (`ground_cover::mesh_height`'s).
    pub(super) fn height(&self, xz: Vec2) -> f32 {
        let (i, f) = self.place(xz);
        let h = &self.heights;
        let (tl, tr, bl, br) = (h[i], h[i + 1], h[i + self.side], h[i + self.side + 1]);
        if f.x + f.y <= 1.0 {
            tl + (tr - tl) * f.x + (bl - tl) * f.y
        } else {
            br + (bl - br) * (1.0 - f.x) + (tr - br) * (1.0 - f.y)
        }
    }

    /// The ground's upward normal.
    pub(super) fn normal(&self, xz: Vec2) -> Vec3 {
        let (i, f) = self.place(xz);
        let n = &self.normals;
        let near = n[i].lerp(n[i + 1], f.x);
        let far = n[i + self.side].lerp(n[i + self.side + 1], f.x);
        near.lerp(far, f.y).normalize_or(Vec3::Y)
    }

    /// How much of a cliff the ground is, 0 to 1.
    pub(super) fn cliff(&self, xz: Vec2) -> f32 {
        self.read(&self.cliff, xz)
    }

    /// How far its rock may stand out, 0 to 1.
    pub(super) fn room(&self, xz: Vec2) -> f32 {
        self.read(&self.room, xz)
    }

    /// What `c`, a value a point, says of `xz`.
    fn read(&self, c: &[f32], xz: Vec2) -> f32 {
        let (i, f) = self.place(xz);
        let near = c[i] + (c[i + 1] - c[i]) * f.x;
        let far = c[i + self.side] + (c[i + self.side + 1] - c[i + self.side]) * f.x;
        near + (far - near) * f.y
    }

    /// The heightmap's points in the square from `lo`, `side` metres wide,
    /// and the next ones round it.
    fn points(&self, lo: Vec2, side: f32) -> impl Iterator<Item = usize> {
        let (row, most) = (self.side, Vec2::splat((self.side - 1) as f32));
        let at = |p: Vec2| ((p + self.half) / self.cell).clamp(Vec2::ZERO, most);
        let (a, b) = (at(lo).floor(), at(lo + side).ceil());
        (a.y as usize..=b.y as usize)
            .flat_map(move |z| (a.x as usize..=b.x as usize).map(move |x| z * row + x))
    }

    /// Whether nothing is built at `xz`.
    pub(super) fn free(&self, xz: Vec2) -> bool {
        free(&self.built, xz)
    }

    /// How much of the paint at `xz` is the steep layer's, 0 to 1, or would
    /// be on ground a little steeper.
    pub(super) fn rocky(&self, xz: Vec2) -> f32 {
        let slope = 1.0 - self.normal(xz).y;
        shares(&self.mapper, self.height(xz), slope.max(cfg::STEEP_FROM))[2]
    }

    /// What grows or lies on a ledge at height `y`: the paint of level
    /// ground there, a share a layer.
    pub(super) fn level_paint(&self, y: f32) -> [f32; 4] {
        shares(&self.mapper, y, 0.03)
    }
}

/// The shares of the four layers on ground `slope` steep at height `y`; its
/// steep layer where no rule says anything, as the ground's shader has it.
fn shares(mapper: &SplatMapper, y: f32, slope: f32) -> [f32; 4] {
    let raw: [f32; 4] = std::array::from_fn(|i| mapper.rules[i].weight(y, slope));
    let total: f32 = raw.iter().sum();
    if total > f32::EPSILON {
        raw.map(|w| w / total)
    } else {
        [0.0, 0.0, 1.0, 0.0]
    }
}

/// `ground_common.wesl`'s `scree_at`: where the ground is painted in loose
/// stone.
pub(super) fn scree_at(xz: Vec2, up: f32) -> f32 {
    const FROM: f32 = 0.93;
    const FULL: f32 = 0.74;
    if up >= FROM {
        return 0.0;
    }
    let n = value_noise(xz / 7.3 + Vec2::new(2.3, -5.1)) * 0.5
        + value_noise(xz / 2.1 + Vec2::new(-8.7, 4.9)) * 0.3
        + value_noise(xz / 0.7 + Vec2::new(6.1, 1.3)) * 0.2;
    let steep = 1.0 - smoothstep(FULL, FROM, up);
    smoothstep(0.62, 0.74, n + 0.34 * steep) * smoothstep(0.0, 0.25, steep)
}

fn value_noise(p: Vec2) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let u = f * f * (3.0 - 2.0 * f);
    let near = mix(hash21(i), hash21(i + Vec2::X), u.x);
    let far = mix(hash21(i + Vec2::Y), hash21(i + Vec2::ONE), u.x);
    mix(near, far, u.y)
}

fn hash21(p: Vec2) -> f32 {
    let fract = |v: Vec3| v - v.floor();
    let p3 = fract(Vec3::new(p.x, p.y, p.x) * 0.1031);
    let p3 = p3 + p3.dot(Vec3::new(p3.y, p3.z, p3.x) + 33.33);
    let h = (p3.x + p3.y) * p3.z;
    h - h.floor()
}

/// Whether nothing is built within [`cfg::KEEP_OFF`] of `at`. It looks at
/// places half a metre apart or a texel, whichever is more.
fn free(built: &CoverMask, at: Vec2) -> bool {
    let size = built.size() as i32;
    let step = (0.5 / built.texel()).floor().max(1.0);
    let reach = (cfg::KEEP_OFF / (built.texel() * step)).ceil() as i32;
    let here = ((at - built.origin()) / built.texel()).floor().as_ivec2();
    (-reach..=reach).all(|dz| {
        (-reach..=reach).all(|dx| {
            let t = here + IVec2::new(dx, dz) * step as i32;
            t.min_element() < 0
                || t.max_element() >= size
                || built.bytes()[(t.y * size + t.x) as usize] != crate::ground_cover::mask::BLOCKED
        })
    })
}

/// Whether a tunnel opens within [`cfg::KEEP_OFF`] of `at`.
fn near_an_opening(tunnels: &Tunnels, at: Vec2) -> bool {
    tunnels.openings().iter().any(|quad| {
        let lo = quad.iter().copied().reduce(Vec2::min).unwrap_or(at);
        let hi = quad.iter().copied().reduce(Vec2::max).unwrap_or(at);
        at.cmpge(lo - 2.0 * cfg::KEEP_OFF).all() && at.cmple(hi + 2.0 * cfg::KEEP_OFF).all()
    })
}
