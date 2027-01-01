//! The sea as it stands (#2161): the sheet it is drawn as, the chart it lies
//! on, the clock its waves go by - and how high it is, for what floats
//! ([`Sea::lift`], which [`WaterSurfaces::surface_at`] answers with).

use std::sync::Arc;

use bevy::asset::{AssetEventSystems, RenderAssetUsages};
use bevy::camera::CameraUpdateSystems;
use bevy::camera::visibility::VisibilitySystems;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::SimulationLightSystems;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, Task};
use futures_lite::future::{block_on, poll_once};

use super::below;
use super::bodies::{BodyCells, CellGrid};
use super::chart::{Chart, Sounding};
use super::mirror;
use super::waves::{self, Waves};
use super::{WaterMaterial, WaterPlane, WaterPlaneIndex, WaterSurfaces};
use crate::state::LiveRoomRecord;
use crate::terrain::FinishedHeightMap;
use crate::world_builder::spin::SpinClock;

/// How many cells the sheet has from its middle to its rim.
#[cfg(not(target_arch = "wasm32"))]
const CELLS: u32 = 112;
#[cfg(target_arch = "wasm32")]
const CELLS: u32 = 80;

/// How far the sheet reaches from the eye (m): over a world and what of the
/// sea past its edge belongs to it, from wherever one looks at it.
const REACH: f32 = 3000.0;

/// How far past the world's edge the sheet goes on, where the sea does (m):
/// further than its waves are seen to move, so that the still ring that
/// takes over from it joins on where both are flat.
pub(crate) const PAST_THE_EDGE: f32 = 400.0;

/// The UV of a mesh that wears a sheet's material and lies where it is: no
/// share of a sheet is more than 1.
pub(crate) const LIES_AS_IT_IS: Vec2 = Vec2::splat(2.0);

/// A water narrower than this either way (m) is drawn as it lies: it has no
/// room for waves one could see the shape of.
const SHEET_FROM: f32 = 200.0;

/// How far the waves' clock and the shader's may drift before the shader is
/// told again (s). A wave a metre long moves a hand's breadth in it.
const DRIFT_S: f32 = 0.03;

/// Whether the water of `plane`, over the ground, is drawn as the sheet that
/// lies round the eye: a wide one that is level, unturned and unscaled.
pub(crate) fn is_a_sheet(at: &Transform, half: Vec2, depth: Option<f32>) -> bool {
    depth.is_none()
        && half.min_element() * 2.0 >= SHEET_FROM
        && at.rotation.angle_between(Quat::IDENTITY) < 1.0e-3
        && at.scale.abs_diff_eq(Vec3::ONE, 1.0e-4)
}

/// What the shader is told of a sheet over water with half sides `half`.
pub(crate) fn sheet_uniform(half: Vec2) -> Vec4 {
    Vec4::new(half.x, half.y, REACH, CELLS as f32)
}

/// The sheet's mesh, for water with half sides `half`. Its UVs are its shares
/// of the way from its middle to its rim, by which the shader lays it round
/// the eye; its positions are only what the water covers, so that it is known
/// from where it is in sight. Its cells come from the middle out: the nearest
/// wave is drawn first, and hides what lies behind it.
pub(crate) fn sheet(half: Vec2) -> Mesh {
    let n = CELLS as i32;
    let side = (2 * n + 1) as u32;
    let half = half + PAST_THE_EDGE;
    let shares: Vec<[f32; 2]> = (-n..=n)
        .flat_map(|z| (-n..=n).map(move |x| [x as f32 / n as f32, z as f32 / n as f32]))
        .collect();
    let positions: Vec<[f32; 3]> = shares
        .iter()
        .map(|[x, z]| [x * half.x, 0.0, z * half.y])
        .collect();
    let mut cells: Vec<(i32, i32)> = (-n..n).flat_map(|z| (-n..n).map(move |x| (x, z))).collect();
    let ring = |v: i32| if v < 0 { -v - 1 } else { v };
    cells.sort_by_key(|&(x, z)| ring(x).max(ring(z)));
    let at = |x: i32, z: i32| (z + n) as u32 * side + (x + n) as u32;
    let indices = cells
        .into_iter()
        .flat_map(|(x, z)| {
            let (a, b, c, d) = (at(x, z), at(x, z + 1), at(x + 1, z + 1), at(x + 1, z));
            [a, b, c, a, c, d]
        })
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shares)
    .with_inserted_indices(Indices::U32(indices))
}

/// What a chart was made from: made anew when one of these moves.
#[derive(Clone, Debug, PartialEq)]
struct Made {
    /// Each charted plane: where it lies, its half sides and its cells.
    planes: Vec<(Transform, Vec2, Option<Arc<BodyCells>>)>,
    toward: Vec2,
    open: bool,
}

/// The chart in use, what it was made from, and the picture of it.
#[derive(Resource, Default)]
struct Charted {
    chart: Option<Arc<Chart>>,
    picture: Option<Handle<Image>>,
    made: Option<Made>,
    /// The next one, of ground that somebody has just shaped.
    drawn: Option<Task<Option<Chart>>>,
}

impl Charted {
    fn take(&mut self, chart: Option<Chart>, images: &mut Assets<Image>) {
        if self.chart.as_deref() == chart.as_ref() {
            return;
        }
        // A picture of its own each time, as a material holds on to the
        // texture it was bound to.
        self.picture = chart.as_ref().map(|chart| images.add(picture(chart)));
        self.chart = chart.map(Arc::new);
    }
}

/// The waves as they stand now, in [`WaterSurfaces::sea`]. Empty where there
/// is no water over the ground, or before it is charted: nothing is lifted
/// then.
#[derive(Clone, Debug, Default)]
pub struct Sea {
    chart: Option<Arc<Chart>>,
    /// The waves of each plane, by its index.
    waves: Arc<[Option<Waves>]>,
    clock: f32,
}

impl Sea {
    /// How far the water of plane `plane` stands over its level at world
    /// `at`, or under it (m): what is drawn there, but for the surf.
    pub fn lift(&self, plane: usize, at: Vec2) -> f32 {
        match (self.chart.as_ref(), self.waves.get(plane)) {
            (Some(chart), Some(Some(waves))) => {
                let sounding = chart.sound(at);
                if sounding.depth <= 0.0 {
                    return 0.0;
                }
                waves.lift(at, self.clock, sounding)
            }
            _ => 0.0,
        }
    }

    /// What the chart says of world `at`.
    pub fn sound(&self, at: Vec2) -> Option<Sounding> {
        self.chart.as_ref().map(|chart| chart.sound(at))
    }

    /// A sea of `waves` on plane 0 over `chart`, at `clock`.
    #[cfg(test)]
    pub(crate) fn of(chart: Chart, waves: Waves, clock: f32) -> Self {
        Self {
            chart: Some(Arc::new(chart)),
            waves: [Some(waves)].into(),
            clock,
        }
    }
}

/// Everything here, in the game, in a region seen through an opening and in
/// the drawing tool.
pub(crate) fn register(app: &mut App) {
    app.init_resource::<Charted>()
        .init_resource::<below::Below>()
        .init_resource::<mirror::Mirror>()
        .add_systems(
            PostUpdate,
            (
                (chart_the_water, lay_the_water_on_the_chart, keep_the_tide).chain(),
                (
                    below::look_from_below.after(TransformSystems::Propagate),
                    (below::close_the_deep, below::drift_below),
                )
                    .chain()
                    .after(keep_the_tide),
                mirror::hold_the_mirror
                    .after(keep_the_tide)
                    .after(below::look_from_below)
                    .after(TransformSystems::Propagate)
                    .before(AssetEventSystems)
                    .before(CameraUpdateSystems)
                    .before(VisibilitySystems::UpdateFrusta),
                mirror::no_shadows_in_it
                    .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                    .before(SimulationLightSystems::UpdateLightFrusta),
                mirror::spare_the_mirror
                    .after(VisibilitySystems::CheckVisibility)
                    .before(VisibilitySystems::MarkNewlyHiddenEntitiesInvisible),
            ),
        );
}

/// Chart the water when the ground or the water on it has changed: at once for
/// a world one comes into, and off the frame while somebody shapes its ground -
/// a large one takes half a second - with the old chart in use until then.
fn chart_the_water(
    ground: Option<Res<FinishedHeightMap>>,
    surfaces: Option<Res<WaterSurfaces>>,
    record: Option<Res<LiveRoomRecord>>,
    waters: Query<(&WaterPlaneIndex, &MeshMaterial3d<WaterMaterial>)>,
    materials: Option<Res<Assets<WaterMaterial>>>,
    images: Option<ResMut<Assets<Image>>>,
    mut charted: ResMut<Charted>,
) {
    let (Some(ground), Some(surfaces), Some(materials), Some(mut images)) =
        (ground, surfaces, materials, images)
    else {
        return;
    };
    if let Some(task) = &mut charted.drawn
        && let Some(chart) = block_on(poll_once(task))
    {
        charted.drawn = None;
        charted.take(chart, &mut images);
    }
    if !ground.is_changed() && !surfaces.is_changed() {
        return;
    }
    let record = record.as_ref().map(|record| &record.0);
    let made = Made {
        planes: surfaces
            .planes
            .iter()
            .filter(|plane| plane.is_charted())
            .map(|plane| {
                let WaterPlane {
                    world_from_local,
                    local_half_extents,
                    cells,
                    ..
                } = plane;
                (*world_from_local, *local_half_extents, cells.clone())
            })
            .collect(),
        toward: waters
            .iter()
            .filter_map(|(index, material)| {
                let plane = surfaces.planes.get(index.0)?;
                let waves = materials.get(&material.0)?.extension.waves;
                (plane.is_charted() && plane.cells.is_none()).then(|| waves.toward())
            })
            .next()
            .unwrap_or(Vec2::X),
        // Berlin's waters end with it, and so does a world that hangs in
        // nothing: as in `terrain::far`.
        open: record.is_some_and(|r| r.geo_source.is_none() && !r.environment.open_edge),
    };
    let same_water = charted.made.as_ref() == Some(&made);
    if !ground.is_changed() && same_water {
        return;
    }
    let hm = ground.0.clone();
    let planes = surfaces.planes.clone();
    let (toward, open) = (made.toward, made.open);
    let chart = move || {
        let ground = |x: u32, z: u32| hm.get(x as usize, z as usize);
        Chart::of(CellGrid::of(&hm), ground, &planes, toward, open)
    };
    charted.made = Some(made);
    if same_water && charted.chart.is_some() {
        let task = AsyncComputeTaskPool::get().spawn(async move { chart() });
        charted.drawn = Some(task);
    } else {
        charted.drawn = None;
        charted.take(chart(), &mut images);
    }
}

/// The chart as the shader reads it.
fn picture(chart: &Chart) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: chart.grid.width,
            height: chart.grid.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        chart.texels(),
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Tell every water over the ground of the chart, and take down its waves.
/// Written only where it differs: a material that is written is bound anew.
fn lay_the_water_on_the_chart(
    charted: Res<Charted>,
    surfaces: Option<ResMut<WaterSurfaces>>,
    waters: Query<(&WaterPlaneIndex, &MeshMaterial3d<WaterMaterial>)>,
    materials: Option<ResMut<Assets<WaterMaterial>>>,
) {
    let (Some(mut surfaces), Some(mut materials)) = (surfaces, materials) else {
        return;
    };
    let mut of_planes = vec![None; surfaces.planes.len()];
    for (index, material) in &waters {
        let Some(plane) = surfaces.planes.get(index.0) else {
            continue;
        };
        let Some(water) = materials.get(&material.0).map(|m| &m.extension) else {
            continue;
        };
        let on_chart = plane.is_charted();
        if on_chart {
            of_planes[index.0] = Some(water.waves_now());
        }
        let picture = charted.picture.as_ref().filter(|_| on_chart);
        let span = charted
            .chart
            .as_ref()
            .filter(|_| on_chart)
            .map(|c| c.span());
        let chart = span.map_or(Vec4::ZERO, |span| {
            Vec4::new(1.0 / span.x, 1.0 / span.y, 1.0, 0.0)
        });
        if (water.chart.as_ref() != picture || water.uniforms.chart != chart)
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            material.extension.chart = picture.cloned();
            material.extension.uniforms.chart = chart;
        }
    }
    let sea = &mut surfaces.bypass_change_detection().sea;
    if *sea.waves != of_planes[..] {
        sea.waves = of_planes.into();
    }
    sea.chart = charted.chart.clone();
}

/// Take the waves' time, and tell the shaders how far it is from theirs once
/// that is off by more than an eye would see.
pub(crate) fn keep_the_tide(
    clock: Option<ResMut<SpinClock>>,
    time: Res<Time>,
    real: Res<Time<Real>>,
    surfaces: Option<ResMut<WaterSurfaces>>,
    materials: Option<ResMut<Assets<WaterMaterial>>>,
) {
    let (Some(mut clock), Some(mut surfaces), Some(mut materials)) = (clock, surfaces, materials)
    else {
        return;
    };
    let now = waves::clock(clock.bypass_change_detection().now(&time, &real));
    surfaces.bypass_change_detection().sea.clock = now;
    let tide = waves::ahead(now, time.elapsed_secs_wrapped());
    let off: Vec<_> = materials
        .iter()
        .filter(|(_, m)| !m.extension.elsewhere)
        .filter(|(_, m)| waves::ahead(m.extension.uniforms.tide, tide).abs() > DRIFT_S)
        .map(|(id, _)| id)
        .collect();
    for id in off {
        if let Some(mut material) = materials.get_mut(id) {
            material.extension.uniforms.tide = tide;
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::pds::WaterSurface;
    use crate::pds::types::Fp;

    /// Open water, twenty metres of it up to a level of 3 m, at `clock`.
    pub(crate) fn open(clock: f32) -> WaterSurfaces {
        let plane = WaterPlane {
            world_from_local: Transform::from_xyz(0.0, 3.0, 0.0),
            local_half_extents: Vec2::splat(500.0),
            flow_strength: 0.0,
            owner: 0,
            cells: None,
            depth: None,
            withheld: false,
        };
        let grid = CellGrid {
            width: 65,
            height: 65,
            scale: 4.0,
        };
        let chart = Chart::of(
            grid,
            |_, _| -17.0,
            std::slice::from_ref(&plane),
            Vec2::X,
            true,
        );
        let waves = Waves::of(&WaterSurface {
            wave_scale: Fp(1.0),
            ..WaterSurface::default()
        });
        WaterSurfaces {
            planes: vec![plane],
            sea: Sea::of(chart.expect("there is water"), waves, clock),
        }
    }

    /// What floats goes up and down with the water and leans with its slope,
    /// a long thing less than a short one; what was worked out for good knows
    /// of no waves.
    #[test]
    fn what_floats_rides_the_waves() {
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        let (mut leans, mut long_leans) = (0.0_f32, 0.0_f32);
        for k in 0..120 {
            let water = open(k as f32 * 0.25);
            let at = Vec3::new(6.0, 2.0, -9.0);
            let (lift, lean) = water.ride(at, 1.0).expect("there is water");
            least = least.min(lift);
            most = most.max(lift);
            leans = leans.max((lean * Vec3::Y).angle_between(Vec3::Y));
            let (_, lean) = water.ride(at, 30.0).expect("there is water");
            long_leans = long_leans.max((lean * Vec3::Y).angle_between(Vec3::Y));
            let (_, level) = water.surface_at(at).expect("there is water");
            assert!((level - 3.0 - lift).abs() < 0.12, "{level} {lift}");
            assert_eq!(water.still_at(at), Some((0, 3.0)));
        }
        assert!(most > 0.3 && least < -0.3, "{least} {most}");
        assert!(
            leans > 0.1 && long_leans < 0.5 * leans,
            "{leans} {long_leans}"
        );
        assert!(open(0.0).ride(Vec3::X * 900.0, 1.0).is_none());
    }

    /// The sheet is drawn of water that lies level and has the ground for its
    /// bottom, not of a pool and not of a river down a slope.
    #[test]
    fn only_level_open_water_is_a_sheet() {
        let level = Transform::from_xyz(0.0, 3.0, 0.0);
        let half = Vec2::splat(500.0);
        assert!(is_a_sheet(&level, half, None));
        assert!(!is_a_sheet(&level, half, Some(2.0)));
        let slope = level.with_rotation(Quat::from_rotation_z(0.2));
        assert!(!is_a_sheet(&slope, half, None));
    }

    /// A placement built anew takes its water off the list and puts it at the
    /// end: every other water goes on being shown as the one it is.
    #[test]
    fn a_water_keeps_its_number_when_another_goes() {
        let mut world = World::new();
        let mut surfaces = open(0.0);
        let plane = surfaces.planes[0].clone();
        surfaces.planes = (0..4)
            .map(|owner| WaterPlane {
                owner,
                ..plane.clone()
            })
            .collect();
        let waters: Vec<Entity> = (0..4)
            .map(|n| world.spawn(WaterPlaneIndex(n)).id())
            .collect();
        surfaces.retire(1, &mut world.commands());
        world
            .commands()
            .spawn(WaterPlaneIndex(surfaces.planes.len()));
        surfaces.planes.push(WaterPlane { owner: 1, ..plane });
        surfaces.retire(7, &mut world.commands());
        world.flush();
        let number = |water: Entity| world.get::<WaterPlaneIndex>(water).map(|n| n.0);
        for (water, owner) in [(0, 0), (2, 2), (3, 3)] {
            let n = number(waters[water]).expect("it stays");
            assert_eq!(surfaces.planes[n].owner, owner);
        }
        assert_eq!(number(waters[1]), None, "its own is gone");
    }

    /// Coming into a world its water is charted at once; while its ground is
    /// shaped the old chart serves until the new one is drawn.
    #[test]
    fn shaped_ground_is_charted_beside_the_frame() {
        use bevy_symbios_ground::HeightMap;

        let mut app = App::new();
        let ground = |y: f32| {
            let mut hm = HeightMap::new(65, 65, 4.0);
            hm.data_mut().fill(y);
            FinishedHeightMap(hm, None)
        };
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<WaterMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Charted>()
            .insert_resource(open(0.0))
            .insert_resource(ground(-17.0))
            .add_systems(Update, chart_the_water);
        let depth = |app: &App| {
            let chart = app.world().resource::<Charted>().chart.as_ref()?;
            Some(chart.sound(Vec2::ZERO).depth.round())
        };
        app.update();
        assert_eq!(depth(&app), Some(20.0), "at once");
        app.insert_resource(ground(-2.0));
        app.update();
        assert_eq!(depth(&app), Some(20.0), "the old one serves");
        for _ in 0..500 {
            if depth(&app) == Some(5.0) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            app.update();
        }
        panic!("no new chart: {:?}", depth(&app));
    }
}
