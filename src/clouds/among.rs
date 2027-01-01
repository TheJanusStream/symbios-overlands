//! What stands and what flies among the clouds, for a browser (#2164).
//!
//! A cloud has to know how far off the thing behind it is, or it is drawn
//! over what stands in it or before it. Elsewhere the shader reads that from
//! the depth of the picture. WebGL2 does not let it, so there it is told two
//! things instead:
//!
//! * **what stands**: a chart of the world's tops - its hills, its towers -
//!   where the walk through the clouds ends ([`Peaks`]);
//! * **who flies**: how far off the nearest two are ([`splits`]). The clouds
//!   are drawn in that many parts more, each at its own distance, farthest
//!   first: what flies hides the part behind it as it hides anything, and is
//!   hidden by the one before it.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy_symbios_ground::HeightMap;

use super::{CloudLayer, CloudMaterial, ROOM, TALLEST};
use crate::ground_cover::{GroundCover, ShelterMap};
use crate::state::{LocalPlayer, RemotePeer};
use crate::terrain::FinishedHeightMap;

/// Texels across the chart of the tops: some four metres each.
const CHART: usize = 256;

/// A height no cloud hangs under: that of a world with no chart.
pub(super) const NO_PEAKS: Vec4 = Vec4::new(0.0, 0.0, 0.0, -1.0e9);

/// The world's tops: the highest thing over each texel, ground or roof, and
/// down to where it is solid. What hangs in the air - a dock in the sky, a
/// floating island - has air under it, and the clouds behind that show.
struct Peaks {
    tops: Vec<f32>,
    lowest: Vec<f32>,
    /// The chart's low corner in world XZ, and how wide it is (m).
    corner: Vec2,
    wide: f32,
}

/// So near to the ground (m) is what reaches down to it no longer held to
/// hang in the air, and this is how far down it is solid then.
const STANDS_M: f32 = 12.0;
const ALL_DOWN: f32 = -10_000.0;

impl Peaks {
    fn of(ground: &HeightMap, roofs: Option<&ShelterMap>) -> Self {
        let wide = ground.width().saturating_sub(1).max(1) as f32 * ground.scale();
        let corner = Vec2::splat(-wide * 0.5);
        let texel = |at: Vec2| {
            let on = (at - corner) / wide * CHART as f32;
            let on = on.clamp(Vec2::ZERO, Vec2::splat(CHART as f32 - 1.0));
            on.y as usize * CHART + on.x as usize
        };
        // A ground of few vertices leaves texels without one: they begin with
        // the nearest.
        let mut tops: Vec<f32> = (0..CHART * CHART)
            .map(|k| {
                let at = (Vec2::new((k % CHART) as f32, (k / CHART) as f32) + 0.5) / CHART as f32;
                let on = (at * (wide / ground.scale())).round();
                ground.get(on.x as usize, on.y as usize)
            })
            .collect();
        for z in 0..ground.height() {
            for x in 0..ground.width() {
                let k = texel(corner + Vec2::new(x as f32, z as f32) * ground.scale());
                tops[k] = tops[k].max(ground.get(x, z));
            }
        }
        let mut lowest = vec![ALL_DOWN; CHART * CHART];
        let mut built = vec![(f32::MIN, f32::MAX); CHART * CHART];
        for (at, top, from) in roofs.into_iter().flat_map(ShelterMap::solid) {
            let held = &mut built[texel(at)];
            *held = (held.0.max(top), held.1.min(from));
        }
        for (k, (top, from)) in built.into_iter().enumerate() {
            if top > tops[k] {
                if from > tops[k] + STANDS_M {
                    lowest[k] = from;
                }
                tops[k] = top;
            }
        }
        Self {
            tops,
            lowest,
            corner,
            wide,
        }
    }

    /// What the shader finds a place on the chart by, and the highest of all.
    fn frame(&self) -> Vec4 {
        let highest = self.tops.iter().copied().fold(f32::MIN, f32::max);
        Vec4::new(self.corner.x, self.corner.y, 1.0 / self.wide, highest)
    }

    fn picture(&self) -> Image {
        let side = CHART as u32;
        let mut image = Image::new(
            Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            std::iter::zip(&self.tops, &self.lowest)
                .flat_map(|(&top, &lowest)| [top, lowest])
                .flat_map(|height| half::f16::from_f32(height).to_le_bytes())
                .collect(),
            TextureFormat::Rg16Float,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
        image
    }
}

/// Charts the world's tops anew when the ground or what stands on it has
/// changed.
pub(super) fn chart_the_peaks(
    ground: Option<Res<FinishedHeightMap>>,
    cover: Option<Res<GroundCover>>,
    mut drawn_for: Local<Option<u32>>,
    decks: Query<&MeshMaterial3d<CloudMaterial>, With<CloudLayer>>,
    mut materials: ResMut<Assets<CloudMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(ground) = ground else {
        return;
    };
    let revision = cover.as_ref().map_or(0, |cover| cover.revision);
    if !ground.is_changed() && *drawn_for == Some(revision) {
        return;
    }
    *drawn_for = Some(revision);
    let peaks = Peaks::of(&ground.0, cover.as_ref().map(|cover| &cover.shelter_map));
    let picture = images.add(peaks.picture());
    for deck in &decks {
        if let Some(mut material) = materials.get_mut(&deck.0) {
            material.extension.uniforms.peaks = peaks.frame();
            material.extension.peaks = Some(picture.clone());
        }
    }
}

/// How far behind whoever flies the next part of the clouds begins (m): past
/// the craft they are in, and so much of the way more for the flat faces of
/// the dome, whose middles lie nearer than their corners.
const BEHIND_M: f32 = 14.0;
const BEHIND_SHARE: f32 = 0.02;
/// How far off they are still minded (m).
const MINDED_M: f32 = 1500.0;

/// Where the clouds between the heights `floor` and `ceiling` are parted for
/// an eye at `eye` by the nearest two of `flyers`: how far off in `x` and `y`,
/// 0 for none. One who is as good as beside another needs no part of their
/// own, and nobody does who is nearer than the clouds come.
fn splits(eye: Vec3, flyers: impl Iterator<Item = Vec3>, floor: f32, ceiling: f32) -> Vec4 {
    let mut off: Vec<f32> = flyers
        .filter(|at| (floor - BEHIND_M..ceiling + BEHIND_M).contains(&at.y))
        .map(|at| at.distance(eye) * (1.0 + BEHIND_SHARE) + BEHIND_M)
        .filter(|off| (ROOM + 4.0..MINDED_M).contains(off))
        .collect();
    off.sort_by(f32::total_cmp);
    off.dedup_by(|next, kept| *next - *kept < BEHIND_M);
    let nth = |n: usize| off.get(n).copied().unwrap_or(0.0);
    Vec4::new(nth(0), nth(1), 0.0, 0.0)
}

/// Parts the clouds for who flies among them: oneself, seen from further off
/// than the clouds keep clear of the eye, and everybody else.
#[allow(clippy::type_complexity)]
pub(super) fn mind_the_flyers(
    camera: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
    flyers: Query<&GlobalTransform, Or<(With<LocalPlayer>, With<RemotePeer>)>>,
    decks: Query<&MeshMaterial3d<CloudMaterial>, With<CloudLayer>>,
    mut materials: ResMut<Assets<CloudMaterial>>,
) {
    /// A step of theirs this short needs no new uniforms (m).
    const A_STEP: f32 = 1.0;
    let Ok(camera) = camera.single() else {
        return;
    };
    for deck in &decks {
        let Some(clouds) = materials.get(&deck.0).map(|m| m.extension.uniforms) else {
            continue;
        };
        let wanted = splits(
            camera.translation(),
            flyers.iter().map(GlobalTransform::translation),
            clouds.height,
            clouds.height + clouds.depth * TALLEST,
        );
        if (wanted - clouds.splits).abs().max_element() > A_STEP
            && let Some(mut material) = materials.get_mut(&deck.0)
        {
            material.extension.uniforms.splits = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chart holds the ground where it is highest, and a roof over it.
    #[test]
    fn the_chart_holds_hills_and_roofs() {
        let mut ground = HeightMap::new(513, 513, 2.0);
        ground.data_mut()[100 * 513 + 300] = 240.0;
        let mut roofs = ShelterMap::open(1024, 1.0, Vec2::splat(-512.0));
        // A tower in two pieces, the upper on the lower, and a dock in the sky.
        let square = |low: f32, high: f32| {
            [[low, low], [high, low], [high, high], [low, high]].map(Vec2::from)
        };
        roofs.raise(&square(-20.0, -8.0), &|_| 50.0, 0.0, false);
        roofs.raise(&square(-20.0, -8.0), &|_| 90.0, 50.0, false);
        roofs.raise(&square(40.0, 60.0), &|_| 310.0, 300.0, false);
        let peaks = Peaks::of(&ground, Some(&roofs));
        let frame = peaks.frame();
        assert_eq!(frame, Vec4::new(-512.0, -512.0, 1.0 / 1024.0, 310.0));
        let at = |x: f32, z: f32| {
            let on = ((Vec2::new(x, z) - frame.truncate().truncate()) * frame.z * CHART as f32)
                .as_uvec2();
            let k = on.y as usize * CHART + on.x as usize;
            (peaks.tops[k], peaks.lowest[k])
        };
        assert_eq!(
            at(300.0 * 2.0 - 512.0, 100.0 * 2.0 - 512.0),
            (240.0, ALL_DOWN)
        );
        assert_eq!(at(-14.0, -14.0), (90.0, ALL_DOWN));
        assert_eq!(at(50.0, 50.0), (310.0, 300.0), "there is air under it");
        assert_eq!(at(200.0, 200.0), (0.0, ALL_DOWN));
        // A small world has more texels than vertices, and ground in all.
        let small = Peaks::of(&HeightMap::new(65, 65, 2.0), None);
        assert!(small.tops.iter().all(|&top| top == 0.0));
    }

    /// The clouds are parted behind the nearest two who are up there, and by
    /// nobody who walks under them, sits beside the eye or is out of sight.
    #[test]
    fn the_clouds_are_parted_behind_the_nearest_two() {
        let eye = Vec3::new(0.0, 300.0, 0.0);
        let part = |flyers: &[Vec3]| {
            let parts = splits(eye, flyers.iter().copied(), 250.0, 400.0);
            (parts.x, parts.y)
        };
        let off = |x: f32| Vec3::new(x, 300.0, 0.0);
        assert_eq!(part(&[]), (0.0, 0.0));
        assert_eq!(
            part(&[off(5.0), off(5000.0), Vec3::new(50.0, 20.0, 0.0)]),
            (0.0, 0.0)
        );
        let (one, two) = part(&[off(600.0), off(200.0), off(90.0)]);
        assert!(
            (one - 105.8).abs() < 0.01 && (two - 218.0).abs() < 0.01,
            "{one} {two}"
        );
        let (one, two) = part(&[off(90.0), off(95.0)]);
        assert!((one - 105.8).abs() < 0.01 && two == 0.0, "{one} {two}");
    }
}
