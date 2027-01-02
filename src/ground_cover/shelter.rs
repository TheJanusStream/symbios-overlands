//! What shelters the ground from what falls (#1685): the highest static
//! shape over each texel of the cover's grid, drawn on the CPU from the
//! same colliders as the cover ([`super::footprint::tops`]) whenever the
//! cover is. The rain and the snow fold away under it
//! (`crate::weather::precipitation`), and the ground and the grass stay dry
//! where it stands well clear of the ground (`super::sheltered_layer`).
//!
//! A texel is sheltered by a shape when its centre lies under the shape's
//! outline, as the cover mask is blocked; its height there is the shape's
//! top - a triangle's plane, so the rain falls on a pitched roof up to its
//! slope, and everywhere else the highest point of the piece.
//!
//! Each texel holds two heights. What falls and the ground stop at the
//! highest shape of all; the world's parts (#1686, `weathered.wesl`) stand
//! dry under the highest shape that is not an instance set's voxel shell
//! (`world_builder::instances::VoxelShell`), which stands up to a voxel
//! over the roof it encloses - stepped where the roof slopes, so the roof
//! would shelter itself in steps.

use bevy::asset::RenderAssetUsages;
use bevy::math::Vec2;
use bevy::prelude::Image;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::mask::convex_spans;

/// The tops over the cover's grid: a square of texels, row-major with rows
/// along +Z, as the cover mask's - minus infinity where nothing stands over
/// a texel.
#[derive(Clone, Debug, PartialEq)]
pub struct ShelterMap {
    /// Texels per side.
    size: usize,
    /// Metres per texel.
    texel: f32,
    /// World XZ of the grid's low corner.
    origin: Vec2,
    /// The highest shape's top: what falls and the ground stop at.
    top: Vec<f32>,
    /// The highest top but a voxel shell's: what a part stands under.
    part_top: Vec<f32>,
    /// How far down the shapes over a texel reach, infinity where nothing
    /// stands: what hangs in the air has air under it.
    lowest: Vec<f32>,
}

impl ShelterMap {
    /// A map `size` texels square, each `texel` metres, its low corner at
    /// world `origin`, open to the sky everywhere.
    pub fn open(size: usize, texel: f32, origin: Vec2) -> Self {
        Self {
            size,
            texel,
            origin,
            top: vec![f32::NEG_INFINITY; size * size],
            part_top: vec![f32::NEG_INFINITY; size * size],
            lowest: vec![f32::INFINITY; size * size],
        }
    }

    /// Texels per side.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Metres per texel.
    pub fn texel(&self) -> f32 {
        self.texel
    }

    /// World XZ of the grid's low corner.
    pub fn origin(&self) -> Vec2 {
        self.origin
    }

    /// Raise each texel whose centre lies inside the convex polygon
    /// `outline` to `top` at its centre, where that is higher than what the
    /// texel holds - the parts' height too, unless the shape is a voxel
    /// `shell`. The shape's own lowest point is `lowest`.
    pub fn raise(&mut self, outline: &[Vec2], top: &dyn Fn(Vec2) -> f32, lowest: f32, shell: bool) {
        let (size, texel, origin) = (self.size, self.texel, self.origin);
        let (tops, part_tops) = (&mut self.top, &mut self.part_top);
        let lowests = &mut self.lowest;
        convex_spans(size, texel, origin, outline, |j, i0, i1| {
            for i in i0..=i1 {
                let at = top(origin + (Vec2::new(i as f32, j as f32) + 0.5) * texel);
                let k = j * size + i;
                tops[k] = tops[k].max(at);
                lowests[k] = lowests[k].min(lowest);
                if !shell {
                    part_tops[k] = part_tops[k].max(at);
                }
            }
        });
    }

    /// The highest top over world `xz`, its texel's: minus infinity under
    /// the open sky and off the grid.
    pub fn top_at(&self, xz: Vec2) -> f32 {
        self.texel_at(xz).map_or(f32::NEG_INFINITY, |k| self.top[k])
    }

    /// What a part at world `xz` stands under: [`Self::top_at`] but for
    /// voxel shells. The GPU's green.
    pub fn part_top_at(&self, xz: Vec2) -> f32 {
        self.texel_at(xz)
            .map_or(f32::NEG_INFINITY, |k| self.part_top[k])
    }

    /// The index of the texel over world `xz`, or `None` off the grid.
    fn texel_at(&self, xz: Vec2) -> Option<usize> {
        let g = ((xz - self.origin) / self.texel).floor();
        let last = self.size as f32;
        if !(0.0..last).contains(&g.x) || !(0.0..last).contains(&g.y) {
            return None;
        }
        Some(g.y as usize * self.size + g.x as usize)
    }

    /// The texels something stands over: each one's centre in world XZ and
    /// the top there. Most of a world is open sky, so a reader that wants
    /// only these passes the rest at the cost of a scan.
    pub fn covered(&self) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        self.top
            .iter()
            .enumerate()
            .filter(|(_, top)| top.is_finite())
            .map(|(k, &top)| {
                let (i, j) = (k % self.size, k / self.size);
                (
                    self.origin + (Vec2::new(i as f32, j as f32) + 0.5) * self.texel,
                    top,
                )
            })
    }

    /// The texels a part stands under something in: each one's index, its
    /// centre in world XZ and the top there.
    pub fn roofs(&self) -> impl Iterator<Item = (u32, Vec2, f32)> + '_ {
        self.part_top
            .iter()
            .enumerate()
            .filter(|(_, top)| top.is_finite())
            .map(|(k, &top)| {
                let (i, j) = (k % self.size, k / self.size);
                let at = self.origin + (Vec2::new(i as f32, j as f32) + 0.5) * self.texel;
                (k as u32, at, top)
            })
    }

    /// The same, with how far down what stands there reaches.
    pub fn solid(&self) -> impl Iterator<Item = (Vec2, f32, f32)> + '_ {
        let lowest = std::iter::zip(&self.top, &self.lowest)
            .filter(|(top, _)| top.is_finite())
            .map(|(_, &lowest)| lowest);
        std::iter::zip(self.covered(), lowest).map(|((at, top), lowest)| (at, top, lowest))
    }

    /// The share of the texels something stands over.
    pub fn covered_share(&self) -> f32 {
        let covered = self.top.iter().filter(|t| t.is_finite()).count();
        covered as f32 / self.top.len().max(1) as f32
    }

    /// The map as the GPU reads it: one `Rgba16Float` texel each, read texel
    /// by texel (`textureLoad`) - red the top, green the parts' - minus
    /// infinity under the open sky - and blue `daylight`'s texel
    /// ([`super::daylight`]), GPU only. Half a float keeps a height to a
    /// quarter metre at 500 m.
    pub fn image(&self, daylight: &[f32]) -> Image {
        let size = self.size as u32;
        let bytes = self
            .top
            .iter()
            .zip(&self.part_top)
            .zip(daylight)
            .flat_map(|((&t, &p), &d)| {
                let [t0, t1] = half::f16::from_f32(t).to_le_bytes();
                let [p0, p1] = half::f16::from_f32(p).to_le_bytes();
                let [d0, d1] = half::f16::from_f32(d).to_le_bytes();
                [t0, t1, p0, p1, d0, d1, 0, 0]
            })
            .collect();
        Image::new(
            Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            bytes,
            TextureFormat::Rgba16Float,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> ShelterMap {
        ShelterMap::open(8, 1.0, Vec2::splat(-4.0))
    }

    fn square(lo: f32, hi: f32) -> [Vec2; 4] {
        [
            Vec2::new(lo, lo),
            Vec2::new(hi, lo),
            Vec2::new(hi, hi),
            Vec2::new(lo, hi),
        ]
    }

    /// A roof raises the texels under it to its top, a higher one over part
    /// of it raises those further, and a lower one leaves them as they are;
    /// the open sky stays open.
    #[test]
    fn the_highest_shape_over_a_texel_is_its_top() {
        let mut m = map();
        assert_eq!(m.covered_share(), 0.0);
        m.raise(&square(-2.0, 2.0), &|_| 3.0, 0.0, false);
        assert_eq!(m.top_at(Vec2::new(0.5, 0.5)), 3.0);
        assert_eq!(m.top_at(Vec2::new(3.5, 3.5)), f32::NEG_INFINITY, "open sky");
        m.raise(&square(0.0, 2.0), &|_| 5.0, 0.0, false);
        m.raise(&square(-2.0, 2.0), &|_| 1.0, 0.0, false);
        assert_eq!(m.top_at(Vec2::new(0.5, 0.5)), 5.0, "the higher one");
        assert_eq!(
            m.top_at(Vec2::new(-1.5, -1.5)),
            3.0,
            "the lower one is under it"
        );
        assert_eq!(m.covered_share(), 16.0 / 64.0);
        assert_eq!(
            m.top_at(Vec2::new(40.0, 0.0)),
            f32::NEG_INFINITY,
            "off the grid"
        );
    }

    /// A slope is read at each texel's centre.
    #[test]
    fn a_slope_is_read_at_each_centre() {
        let mut m = map();
        m.raise(&square(-4.0, 4.0), &|xz| 10.0 + xz.x, 0.0, false);
        assert_eq!(m.top_at(Vec2::new(-3.9, 0.0)), 10.0 - 3.5);
        assert_eq!(m.top_at(Vec2::new(3.9, 0.0)), 10.0 + 3.5);
    }

    /// A voxel shell raises what falls stops at, and not what a part
    /// stands under: a roof's own shell stands over it in steps.
    #[test]
    fn a_shell_shelters_what_falls_and_not_a_part() {
        let mut m = map();
        m.raise(&square(-2.0, 2.0), &|_| 3.0, 0.0, false);
        m.raise(&square(-2.0, 2.0), &|_| 4.0, 0.0, true);
        let at = Vec2::new(0.5, 0.5);
        assert_eq!(m.top_at(at), 4.0);
        assert_eq!(m.part_top_at(at), 3.0, "the roof under the shell");
        m.raise(&square(2.0, 4.0), &|_| 6.0, 0.0, true);
        assert_eq!(m.top_at(Vec2::new(3.5, 3.5)), 6.0);
        assert_eq!(
            m.part_top_at(Vec2::new(3.5, 3.5)),
            f32::NEG_INFINITY,
            "a shell alone shelters no part"
        );
    }

    /// The GPU's texels: eight bytes each, the top, the parts' and the
    /// daylight in half a float apiece, the sky's minus infinity kept.
    #[test]
    fn the_image_holds_each_top_in_half_a_float() {
        let mut m = map();
        m.raise(&square(-2.0, 2.0), &|_| 3.25, 0.0, false);
        m.raise(&square(-2.0, 2.0), &|_| 4.5, 0.0, true);
        let mut day = vec![1.0; 64];
        day[4 * 8 + 4] = 0.25;
        let image = m.image(&day);
        assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba16Float);
        let bytes = image.data.expect("the texels");
        assert_eq!(bytes.len(), 64 * 8);
        let at = |i: usize, j: usize, channel: usize| {
            let k = (j * 8 + i) * 8 + channel * 2;
            half::f16::from_le_bytes([bytes[k], bytes[k + 1]]).to_f32()
        };
        assert_eq!(at(4, 4, 0), 4.5, "red: the shell's top");
        assert_eq!(at(4, 4, 1), 3.25, "green: the part's");
        assert_eq!(at(4, 4, 2), 0.25, "blue: the daylight");
        assert_eq!(at(0, 0, 2), 1.0);
        assert_eq!(at(0, 0, 0), f32::NEG_INFINITY);
        assert_eq!(at(0, 0, 1), f32::NEG_INFINITY);
    }
}
