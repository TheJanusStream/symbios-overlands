//! The chart of a world's water (#2161): for every cell of its ground how
//! deep the water over it is, how far off the shore lies, how much open water
//! the wind has to raise a wave on there, and how gently the shore goes in.
//!
//! The water's own mesh knows none of this - it is a flat sheet, and what
//! lies under it is another mesh - and a browser cannot read the depth of
//! what is drawn behind it. So it is worked out here, once for each ground,
//! from the heights and the levels, and `water.wesl` reads it as a texture:
//! its colour goes by the depth, its foam and its surf by the shore, its
//! waves by the room they have. What floats reads the same chart, so the
//! waves that lift a boat are the ones that are drawn ([`super::waves`]).
//!
//! Charted is water whose bottom is the ground: the sea, the lakes, Berlin's
//! bodies and a river laid down a slope. The water of a built piece has the
//! piece's floor for a bottom ([`WaterPlane::depth`]) and keeps the look it
//! had.

use bevy::math::{Vec2, Vec3, Vec4};

use super::WaterPlane;
use super::bodies::CellGrid;

/// The most open water that counts (m).
pub const FETCH_MOST: f32 = 300.0;

/// How far off a shore is still written down, on the water and on the land.
const SHORE_MOST: f32 = 120.0;

/// The deepest water written down, and the highest ground over it (m).
const DEPTH_MOST: f32 = 60.0;

/// A shore that rises less steeply than the first of these (m a metre) is a
/// beach, on which waves run out; one steeper than the second is a bank or a
/// wall, which they slap against.
const BEACH: (f32, f32) = (0.22, 0.65);

/// How much a bearing counts whatever the wind does, beside one the wind
/// blows along: waves turn round corners.
const ROUND_CORNERS: f32 = 0.35;

/// How far past the chart's edge the sea is the open sea (m): nothing is
/// known of the ground out there.
const OPEN_PAST: f32 = 160.0;

/// What the chart says of a place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sounding {
    /// How deep the still water is (m); under zero, how high the ground
    /// stands over the nearest.
    pub depth: f32,
    /// How far the shore lies off (m); under zero on the land.
    pub shore: f32,
    /// How much open water the wind has to raise a wave on (m).
    pub fetch: f32,
    /// How much of a beach the nearest shore is, 0 to 1.
    pub beach: f32,
}

impl Sounding {
    /// The open sea.
    pub const OPEN: Self = Self {
        depth: DEPTH_MOST,
        shore: SHORE_MOST,
        fetch: FETCH_MOST,
        beach: 0.0,
    };

    fn to_vec4(self) -> Vec4 {
        Vec4::new(self.depth, self.shore, self.fetch, self.beach)
    }

    fn from_vec4(v: Vec4) -> Self {
        Self {
            depth: v.x,
            shore: v.y,
            fetch: v.z,
            beach: v.w,
        }
    }
}

/// The chart: a sounding for every cell of the ground's grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    pub grid: CellGrid,
    /// Row by row, as the heights are.
    pub soundings: Vec<Vec4>,
}

impl Chart {
    /// The chart of `planes` over the ground whose cells stand at `ground`,
    /// the wind raising waves toward `toward`. The sea runs on past the
    /// world's edge where `open`. None where no water is over the ground.
    pub fn of(
        grid: CellGrid,
        ground: impl Fn(u32, u32) -> f32,
        planes: &[WaterPlane],
        toward: Vec2,
        open: bool,
    ) -> Option<Self> {
        let (w, h) = (grid.width as usize, grid.height as usize);
        let cells = w * h;
        if w < 3 || h < 3 {
            return None;
        }
        let ground: Vec<f32> = (0..cells)
            .map(|i| ground((i % w) as u32, (i / w) as u32))
            .collect();
        let levels = levels(grid, planes);
        let wet: Vec<bool> = (0..cells).map(|i| levels[i] > ground[i]).collect();
        if !wet.contains(&true) {
            return None;
        }
        // Where the nearest dry ground lies to a cell of water, and the
        // nearest water to a dry one.
        let to_dry = nearest(w, h, |i| !wet[i]);
        let to_wet = nearest(w, h, |i| wet[i]);
        let apart = |i: usize, j: usize| {
            let d = |a: usize, b: usize| a.abs_diff(b) as f32;
            d(i % w, j % w).hypot(d(i / w, j / w)) * grid.scale
        };
        let slope = |i: usize| {
            let (x, z) = (i % w, i / w);
            let (x0, x1) = (x.saturating_sub(1), (x + 1).min(w - 1));
            let (z0, z1) = (z.saturating_sub(1), (z + 1).min(h - 1));
            let along = |a: usize, b: usize, over: usize| {
                (ground[b] - ground[a]) / (over.max(1) as f32 * grid.scale)
            };
            along(z * w + x0, z * w + x1, x1 - x0).hypot(along(z0 * w + x, z1 * w + x, z1 - z0))
        };
        let fetch = fetches(w, h, grid.scale, &wet, toward, open);
        let mut beach: Vec<f32> = (0..cells)
            .map(|i| match if wet[i] { to_dry[i] } else { to_wet[i] } {
                Some(j) => 1.0 - smoothstep(BEACH.0, BEACH.1, slope(j)),
                None => 0.0,
            })
            .collect();
        blur(w, h, &mut beach, 2);
        let soundings = (0..cells)
            .map(|i| {
                let (level, shore) = if wet[i] {
                    let shore = to_dry[i].map_or(SHORE_MOST, |j| apart(i, j) - grid.scale * 0.5);
                    (levels[i], shore)
                } else {
                    // There is water somewhere: a dry cell has a nearest.
                    let j = to_wet[i].unwrap_or(i);
                    (levels[j], grid.scale * 0.5 - apart(i, j))
                };
                Sounding {
                    depth: (level - ground[i]).clamp(-DEPTH_MOST, DEPTH_MOST),
                    shore: shore.clamp(-SHORE_MOST, SHORE_MOST),
                    fetch: fetch[i],
                    beach: beach[i],
                }
                .to_vec4()
            })
            .collect();
        Some(Self { grid, soundings })
    }

    /// What it says of world `at`, between its cells as the shader reads it.
    pub fn sound(&self, at: Vec2) -> Sounding {
        let (w, h) = (self.grid.width as usize, self.grid.height as usize);
        let (x0, z0) = self.grid.world_of((0, 0));
        let along = |v: f32, from: f32, n: usize| {
            let f = ((v - from) / self.grid.scale).clamp(0.0, (n - 1) as f32);
            let i = (f as usize).min(n - 2);
            (i, f - i as f32)
        };
        let ((x, fx), (z, fz)) = (along(at.x, x0, w), along(at.y, z0, h));
        let cell = |x: usize, z: usize| self.soundings[z * w + x];
        let near = cell(x, z).lerp(cell(x + 1, z), fx);
        let far = cell(x, z + 1).lerp(cell(x + 1, z + 1), fx);
        let past = (at.abs() - self.span() * 0.5).max_element().max(0.0);
        let open = smoothstep(0.0, OPEN_PAST, past);
        Sounding::from_vec4(near.lerp(far, fz).lerp(Sounding::OPEN.to_vec4(), open))
    }

    /// What the shader turns a place into its texture's coordinates by:
    /// over how many metres it lies, along x and along z.
    pub fn span(&self) -> Vec2 {
        Vec2::new(self.grid.width as f32, self.grid.height as f32) * self.grid.scale
    }

    /// Its texels, four half floats each.
    pub fn texels(&self) -> Vec<u8> {
        self.soundings
            .iter()
            .flat_map(|s| s.to_array())
            .flat_map(|v| half::f16::from_f32(v).to_le_bytes())
            .collect()
    }
}

/// The level of the charted water over each cell, the highest where two lie
/// over one another; under everything where there is none.
fn levels(grid: CellGrid, planes: &[WaterPlane]) -> Vec<f32> {
    let w = grid.width as usize;
    let mut levels = vec![f32::NEG_INFINITY; w * grid.height as usize];
    let mut raise = |x: usize, z: usize, level: f32| {
        let at = &mut levels[z * w + x];
        *at = at.max(level);
    };
    for plane in planes.iter().filter(|plane| plane.is_charted()) {
        if let Some(cells) = plane.cells.as_ref().filter(|cells| cells.grid == grid) {
            let level = plane.world_from_local.translation.y;
            for (z, first, past) in cells.mask.runs() {
                for x in first..past {
                    raise(x as usize, z as usize, level);
                }
            }
            continue;
        }
        let into = plane.world_from_local.compute_affine().inverse();
        for z in 0..grid.height {
            for x in 0..grid.width {
                let (wx, wz) = grid.world_of((x, z));
                let level = plane.level_at(wx, wz);
                let local = into.transform_point3(Vec3::new(wx, level, wz)).abs();
                if local.x <= plane.local_half_extents.x && local.z <= plane.local_half_extents.y {
                    raise(x as usize, z as usize, level);
                }
            }
        }
    }
    levels
}

/// For each cell the nearest one that `is`, by the straight distance: the
/// lower envelope of a row's parabolas, over the columns' own answers
/// (Felzenszwalb and Huttenlocher). None where no cell is.
fn nearest(w: usize, h: usize, is: impl Fn(usize) -> bool) -> Vec<Option<usize>> {
    const NONE: u32 = u32::MAX;
    // Down each column: the row of its nearest.
    let mut column = vec![NONE; w * h];
    for x in 0..w {
        let mut last = None;
        for z in 0..h {
            last = if is(z * w + x) { Some(z) } else { last };
            column[z * w + x] = last.map_or(NONE, |row| row as u32);
        }
        let mut next: Option<usize> = None;
        for z in (0..h).rev() {
            next = if is(z * w + x) { Some(z) } else { next };
            let up = column[z * w + x];
            if let Some(down) = next
                && (up == NONE || down - z < z - up as usize)
            {
                column[z * w + x] = down as u32;
            }
        }
    }
    // Along each row: whose column's answer is the nearest of all.
    let mut found = vec![None; w * h];
    let mut hull: Vec<(usize, f32, f32)> = Vec::with_capacity(w);
    for z in 0..h {
        hull.clear();
        for x in 0..w {
            let row = column[z * w + x];
            if row == NONE {
                continue;
            }
            let off = (row as usize).abs_diff(z) as f32;
            let base = off * off + (x * x) as f32;
            loop {
                let Some(&(px, pbase, from)) = hull.last() else {
                    hull.push((x, base, f32::NEG_INFINITY));
                    break;
                };
                let cross = (base - pbase) / (2.0 * (x - px) as f32);
                if cross <= from {
                    hull.pop();
                } else {
                    hull.push((x, base, cross));
                    break;
                }
            }
        }
        let mut k = 0;
        for x in 0..w {
            while k + 1 < hull.len() && hull[k + 1].2 <= x as f32 {
                k += 1;
            }
            found[z * w + x] = hull
                .get(k)
                .map(|&(px, ..)| column[z * w + px] as usize * w + px);
        }
    }
    found
}

/// How much open water the wind has at each cell: the way to the shore it
/// blows from, over eight bearings, those along `toward` counting most.
fn fetches(w: usize, h: usize, scale: f32, wet: &[bool], toward: Vec2, open: bool) -> Vec<f32> {
    let toward = toward.normalize_or_zero();
    let mut sum = vec![0.0f32; w * h];
    let mut run = vec![0.0f32; w * h];
    let mut total = 0.0;
    for (dx, dz) in [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ] {
        let way = Vec2::new(dx as f32, dz as f32);
        let step = way.length() * scale;
        let weight = ROUND_CORNERS + way.normalize().dot(toward).max(0.0);
        total += weight;
        let outside = if open { FETCH_MOST } else { 0.0 };
        for row in 0..h {
            let z = if dz < 0 { h - 1 - row } else { row };
            for col in 0..w {
                let x = if dx < 0 { w - 1 - col } else { col };
                let i = z * w + x;
                run[i] = if wet[i] {
                    let from = (x as i32 - dx, z as i32 - dz);
                    let inside = (0..w as i32).contains(&from.0) && (0..h as i32).contains(&from.1);
                    let before = if inside {
                        run[from.1 as usize * w + from.0 as usize]
                    } else {
                        outside
                    };
                    (before + step).min(FETCH_MOST)
                } else {
                    0.0
                };
                sum[i] += run[i] * weight;
            }
        }
    }
    for v in &mut sum {
        *v /= total;
    }
    // Eight bearings leave streaks; and the shore's dry cells take their
    // neighbours', so that nothing falls off on the way to them.
    let mut share: Vec<f32> = wet.iter().map(|&wet| f32::from(u8::from(wet))).collect();
    for _ in 0..2 {
        blur(w, h, &mut sum, 3);
        blur(w, h, &mut share, 3);
    }
    for (v, share) in sum.iter_mut().zip(&share) {
        *v /= share.max(1.0e-3);
    }
    sum
}

/// The mean over a square `reach` cells to each side, the edge's cells
/// repeated past it.
fn blur(w: usize, h: usize, values: &mut [f32], reach: usize) {
    let mut line = Vec::new();
    let mut along = |values: &mut [f32], from: usize, step: usize, n: usize| {
        line.clear();
        line.extend((0..n).map(|i| values[from + i * step]));
        let at = |i: isize| line[i.clamp(0, n as isize - 1) as usize];
        let reach = reach as isize;
        let mut sum: f32 = (-reach..=reach).map(at).sum();
        for i in 0..n as isize {
            values[from + i as usize * step] = sum / (2 * reach + 1) as f32;
            sum += at(i + reach + 1) - at(i - reach);
        }
    };
    for z in 0..h {
        along(values, z * w, 1, w);
    }
    for x in 0..w {
        along(values, x, w, h);
    }
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::Transform;

    fn grid(side: u32) -> CellGrid {
        CellGrid {
            width: side,
            height: side,
            scale: 2.0,
        }
    }

    fn sea(y: f32) -> WaterPlane {
        WaterPlane {
            world_from_local: Transform::from_xyz(0.0, y, 0.0),
            local_half_extents: Vec2::splat(500.0),
            flow_strength: 0.0,
            owner: 0,
            cells: None,
            depth: None,
            withheld: false,
        }
    }

    /// A shore that goes in evenly toward +x, one metre in ten, the water's
    /// edge at x = 0.
    fn beach(open: bool, toward: Vec2) -> Chart {
        let grid = grid(129);
        Chart::of(
            grid,
            |x, z| 5.0 - grid.world_of((x, z)).0 * 0.1,
            &[sea(5.0)],
            toward,
            open,
        )
        .expect("there is water")
    }

    #[test]
    fn a_beach_is_charted_as_it_lies() {
        let chart = beach(true, Vec2::NEG_X);
        for x in [-60.0f32, -21.0, 7.0, 40.0, 90.0] {
            let at = chart.sound(Vec2::new(x, 11.0));
            assert!((at.depth - x * 0.1).abs() < 0.01, "{x}: {at:?}");
            assert!((at.shore - x).abs() < 2.1, "{x}: {at:?}");
            assert!(at.beach > 0.9, "{x}: {at:?}");
        }
    }

    /// The wind has all the sea to raise waves on where it blows in from
    /// it, and none where it blows off the land.
    #[test]
    fn a_wind_off_the_land_raises_little() {
        let at = Vec2::new(12.0, 0.0);
        let onto = beach(true, Vec2::NEG_X).sound(at).fetch;
        let off = beach(true, Vec2::X).sound(at).fetch;
        assert!(onto > 150.0 && off < onto * 0.6, "{onto} {off}");
        // A sea that ends with its world has no more than that.
        let ends = beach(false, Vec2::NEG_X).sound(at).fetch;
        assert!(ends < onto * 0.7, "{ends} {onto}");
    }

    /// Behind a wall across the water lies a harbour.
    #[test]
    fn a_harbour_has_little_open_water_and_no_beach() {
        let grid = grid(129);
        let chart = Chart::of(
            grid,
            |x, z| {
                let (x, z) = grid.world_of((x, z));
                let wall = x.abs().max(z.abs());
                if (20.0..=26.0).contains(&wall) {
                    8.0
                } else {
                    0.0
                }
            },
            &[sea(5.0)],
            Vec2::X,
            true,
        )
        .expect("there is water");
        let inside = chart.sound(Vec2::ZERO);
        let outside = chart.sound(Vec2::new(-90.0, 0.0));
        assert!(
            inside.fetch < 30.0 && outside.fetch > 120.0,
            "{inside:?} {outside:?}"
        );
        assert!(inside.beach < 0.1, "{inside:?}");
        assert!((inside.shore - 19.0).abs() < 2.1, "{inside:?}");
    }

    /// The nearest cell is the nearest there is: against a look at them all.
    #[test]
    fn the_nearest_is_the_nearest() {
        let (w, h) = (37, 23);
        let is = |i: usize| (i * 7919) % 53 == 3;
        let found = nearest(w, h, is);
        let apart = |i: usize, j: usize| {
            let (dx, dz) = ((i % w).abs_diff(j % w), (i / w).abs_diff(j / w));
            dx * dx + dz * dz
        };
        for (i, near) in found.iter().enumerate() {
            let near = near.expect("there are some");
            assert!(is(near));
            let least = (0..w * h).filter(|&j| is(j)).map(|j| apart(i, j)).min();
            assert_eq!(Some(apart(i, near)), least, "at {i}");
        }
        assert!(nearest(w, h, |_| false).iter().all(Option::is_none));
    }

    /// A world with none has no chart, and the water of a built piece is on
    /// none.
    #[test]
    fn only_water_over_the_ground_is_charted() {
        let grid = grid(33);
        let of = |plane: WaterPlane| Chart::of(grid, |_, _| 0.0, &[plane], Vec2::X, true);
        assert!(of(sea(-1.0)).is_none());
        assert!(of(sea(1.0)).is_some());
        let pool = WaterPlane {
            depth: Some(1.0),
            ..sea(1.0)
        };
        assert!(of(pool).is_none());
    }
}
