//! The ground somebody shaped by hand, over the land that was generated.
//!
//! The terrain's numbers make a land and rain on it, which takes seconds;
//! the record's shapes ([`crate::pds::land_shapes`]) are laid over it after,
//! which takes a fraction of one. So the generated land is kept
//! ([`GeneratedLand`]) and an edit that only shapes ([`super::TerrainTask::reshape`])
//! starts from it. The standing ground is not torn down for that: its heights
//! are replaced where they are, its collider and mesh swapped under the
//! material it already wears ([`swap_reshaped_ground`]), and only its weights
//! are laid anew (`splat::apply_splat_textures`).
//!
//! Two readers go on reading the generated land: the streets, which are
//! traced on it and laid over the shaped ground, and the lots cut between
//! them ([`generated_land`]). A hill raised beside a saved city moves no
//! house of it.
//!
//! What stands on the ground is told which piece of it moved
//! ([`GroundMoved`]), so that a hill in one corner does not build the whole
//! world again.

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;
use bevy_symbios_ground::HeightMap;

use super::far::FarLand;
use super::{FinishedHeightMap, OutgoingTerrain, TerrainMesh};
use crate::offload::{GenJob, GenResult};
use crate::pds::{LandShapeKind, RoomRecord, find_terrain_config};
use crate::splat::SplatTerrainMaterial;

/// What a record lays over its generated land: `None` where nobody shaped
/// it, and nothing of the way the ground is built changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shaping {
    shapes: Vec<gen_jobs::ground::Shape>,
    /// What is dug through the land once the shapes lie on it (#2122).
    tunnels: Vec<crate::pds::ShapedPiece>,
    /// The sea a bay is sunk under, in a world with one.
    sea: Option<f32>,
    /// How steeply the land goes into that sea at least, where it is told to
    /// (#2165).
    shore: Option<f32>,
}

impl Shaping {
    pub(crate) fn of(record: &RoomRecord) -> Option<Self> {
        let terrain = find_terrain_config(record)?;
        let (shapes, tunnels) = (terrain.engine_shapes(), terrain.tunnels());
        let sea = sea(record);
        let slope = terrain.shore_slope.on_wire().0;
        let shore = (sea.is_some() && slope > 0.0).then_some(slope);
        (!shapes.is_empty() || !tunnels.is_empty() || shore.is_some()).then_some(Self {
            shapes,
            tunnels,
            sea,
            shore,
        })
    }

    /// Its tunnels through `land`, which has the shapes on it already.
    pub(super) fn dig(&self, land: &HeightMap) -> Option<super::tunnels::Dug> {
        super::tunnels::dig(land, &self.tunnels, self.sea)
    }

    /// Whether anything of it lifts the land: a tunnel alone moves no height.
    pub(super) fn moves_the_land(&self) -> bool {
        !self.shapes.is_empty() || self.shore.is_some()
    }

    /// `land` with the shapes on it, worked out here and now.
    pub(crate) fn lay(&self, land: &HeightMap) -> HeightMap {
        if !self.moves_the_land() {
            return land.clone();
        }
        match self.job(land).run_land() {
            GenResult::Heightmap(shaped) => super::heightmap::heightmap_from_data(shaped),
            _ => unreachable!("a shaping job yields a heightmap"),
        }
    }

    fn job(&self, land: &HeightMap) -> GenJob {
        let shapes = in_corner_frame(&self.shapes, half(land));
        let land = gen_jobs::HeightmapData {
            width: land.width() as u32,
            height: land.height() as u32,
            scale: land.scale(),
            data: land.data().to_vec(),
        };
        match (self.sea, self.shore) {
            (Some(sea), Some(slope)) => GenJob::ShapeCoast {
                land,
                shapes,
                sea,
                slope,
            },
            (sea, _) => GenJob::ShapeLand { land, shapes, sea },
        }
    }

    /// [`Self::lay`] off the main thread. A worker that has no answer - one
    /// from a browser's cache, older than shapes - costs this page a moment
    /// of its own instead of the ground: a world is never shown without the
    /// hill its other visitors stand on.
    pub(super) async fn laid_on(&self, land: &HeightMap) -> HeightMap {
        if !self.moves_the_land() {
            return land.clone();
        }
        match crate::offload::offload(self.job(land)).await {
            GenResult::Heightmap(shaped) => super::heightmap::heightmap_from_data(shaped),
            _ => self.lay(land),
        }
    }
}

/// From a land's middle, which is the world's, to its corner (m).
fn half(land: &HeightMap) -> Vec2 {
    Vec2::new(
        land.width().saturating_sub(1) as f32,
        land.height().saturating_sub(1) as f32,
    ) * land.scale()
        * 0.5
}

/// `shapes` as a heightmap counts its metres, whose corner lies `corner`
/// before the world's middle.
fn in_corner_frame(
    shapes: &[gen_jobs::ground::Shape],
    corner: Vec2,
) -> Vec<gen_jobs::ground::Shape> {
    shapes
        .iter()
        .cloned()
        .map(|mut shape| {
            shape.move_by(corner.to_array());
            shape
        })
        .collect()
}

/// The height of the sea in `record`'s world, where it has water.
pub fn sea(record: &RoomRecord) -> Option<f32> {
    use crate::pds::room::water::{sea_level, terrain_layers};
    sea_level(&terrain_layers(record))
}

/// What of the record beside the terrain moves its shaped ground, for its
/// key: the sea where a bay reaches for it, a tunnel must stay out of it or the
/// land is set off from it, and nothing else.
pub(super) fn key_of_sea(
    cfg: &crate::pds::SovereignTerrainConfig,
    record: &RoomRecord,
) -> Option<String> {
    let reached_for = cfg
        .shapes
        .iter()
        .filter_map(crate::pds::LandShape::piece)
        .any(|piece| matches!(piece.kind, LandShapeKind::Bay | LandShapeKind::Tunnel));
    (reached_for || cfg.shore_slope.0 > 0.0).then(|| format!("|sea={:?}", sea(record)))
}

/// The land under a shaped ground, as it was generated, with what a Berlin
/// region's ground carries beside its heights. Here only while shapes lie on
/// the land: without them the [`FinishedHeightMap`] is that land.
#[derive(Resource)]
pub(crate) struct GeneratedLand(pub(crate) FinishedHeightMap);

/// The land the streets and the lots are read off: the one under the shapes.
pub(crate) fn generated_land<'a>(
    ground: &'a FinishedHeightMap,
    generated: Option<&'a GeneratedLand>,
) -> &'a FinishedHeightMap {
    generated.map_or(ground, |land| &land.0)
}

/// A piece of the land with shapes on it, roughly and at once: what a hand
/// that still pulls at one of them is shown. Coarser than the ground it
/// stands for and without the rain, and nothing is built from it.
pub(crate) struct Sketch {
    laid: gen_jobs::ground::ShapedLand,
    /// Its lowest X and Z in the world.
    corner: Vec2,
}

impl Sketch {
    /// The most samples it has from side to side.
    const MOST: f32 = 96.0;

    /// The piece `area` of `land` under `shapes`; `None` past its edges.
    pub(crate) fn of(
        land: &HeightMap,
        shapes: &[gen_jobs::ground::Shape],
        sea: Option<f32>,
        area: GroundArea,
    ) -> Option<Self> {
        let size = Vec2::new(land.width() as f32, land.height() as f32) - 1.0;
        let half = half(land);
        let cell = |at: Vec2| (at + half) / land.scale();
        let lo = cell(area.lo).floor().clamp(Vec2::ZERO, size);
        let hi = cell(area.hi).ceil().clamp(Vec2::ZERO, size);
        let step = ((hi - lo).max_element() / Self::MOST).ceil().max(1.0);
        let count = ((hi - lo) / step).floor() + 1.0;
        if !count.is_finite() || count.min_element() < 2.0 {
            return None;
        }
        let mut piece = HeightMap::new(count.x as usize, count.y as usize, land.scale() * step);
        for z in 0..piece.height() {
            for x in 0..piece.width() {
                let at = [lo.x + x as f32 * step, lo.y + z as f32 * step].map(|v| v as usize);
                piece.set(x, z, land.data()[at[1] * land.width() + at[0]]);
            }
        }
        let away = lo * land.scale();
        let shapes = in_corner_frame(shapes, half - away);
        let sea = sea.unwrap_or_else(|| piece.data().iter().copied().fold(f32::MAX, f32::min));
        let mut laid = gen_jobs::ground::ShapedLand::new(piece);
        laid.lay_dry(&shapes, sea);
        Some(Self {
            laid,
            corner: away - half,
        })
    }

    /// The land at `at` in the world's X and Z: before the shapes, and with
    /// them.
    pub(crate) fn heights(&self, at: Vec2) -> [f32; 2] {
        let at = (at - self.corner).max(Vec2::ZERO);
        [self.laid.generated(), self.laid.land()].map(|land| land.get_height_at(at.x, at.y))
    }
}

/// A piece of the ground in the world's X and Z (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GroundArea {
    pub(crate) lo: Vec2,
    pub(crate) hi: Vec2,
}

impl GroundArea {
    /// The smallest piece holding every sample the two differ in and what is
    /// drawn between those and their neighbours; `None` where they are one
    /// ground.
    fn between(before: &HeightMap, after: &HeightMap) -> Option<Self> {
        let width = after.width();
        let (mut lo, mut hi) = ([usize::MAX; 2], [0usize; 2]);
        for (n, (a, b)) in before.data().iter().zip(after.data()).enumerate() {
            if a.to_bits() != b.to_bits() {
                let at = [n % width, n / width];
                for j in 0..2 {
                    lo[j] = lo[j].min(at[j]);
                    hi[j] = hi[j].max(at[j]);
                }
            }
        }
        if lo[0] == usize::MAX {
            return None;
        }
        let half = half(after);
        let cell = Vec2::splat(after.scale());
        let world = |p: [usize; 2]| Vec2::new(p[0] as f32, p[1] as f32) * after.scale() - half;
        Some(Self {
            lo: world(lo) - cell,
            hi: world(hi) + cell,
        })
    }

    fn join(self, other: Self) -> Self {
        Self {
            lo: self.lo.min(other.lo),
            hi: self.hi.max(other.hi),
        }
    }

    /// Whether a disc of `radius` round `at` touches it.
    pub(crate) fn touches(&self, at: Vec2, radius: f32) -> bool {
        at.distance_squared(at.clamp(self.lo, self.hi)) <= radius * radius
    }
}

/// How much of the ground has moved since the world was last built on it:
/// what [`crate::world_builder`] builds again when the heights change. A
/// heights' change nobody put here counts as all of it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum GroundMoved {
    #[default]
    Unsaid,
    Everywhere,
    Within(GroundArea),
}

impl GroundMoved {
    fn note(&mut self, area: GroundArea) {
        *self = match *self {
            Self::Unsaid => Self::Within(area),
            Self::Within(before) => Self::Within(before.join(area)),
            Self::Everywhere => Self::Everywhere,
        };
    }

    /// The piece that moved, where only one did; nothing is left to say.
    pub(crate) fn take(&mut self) -> Option<GroundArea> {
        match std::mem::take(self) {
            Self::Within(area) => Some(area),
            Self::Unsaid | Self::Everywhere => None,
        }
    }
}

/// The piece the last landing moved, while a ground reshaped in place
/// stands: who is somewhere else on it is left alone.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(crate) struct LastReshaped(pub(crate) GroundArea);

/// Present for the frame a reshaped ground landed in: its mesh and collider
/// wait in [`super::heightmap::PrebuiltGround`] to be swapped in.
#[derive(Resource)]
pub(super) struct ReshapedGround;

/// Put `heights` in the place of the `standing` ones and say what moved.
pub(super) fn land_in_place(
    commands: &mut Commands,
    standing: &mut FinishedHeightMap,
    ground: FinishedHeightMap,
) {
    let mut area = GroundArea::between(&standing.0, &ground.0);
    // Where a tunnel opens the land the ground is another one too, though no
    // height moved: what grew there must go, and come back when it is filled.
    let opened = |ground: &FinishedHeightMap| -> Vec<GroundArea> {
        ground
            .tunnels()
            .map_or_else(Vec::new, |tunnels| tunnels.areas().collect())
    };
    let (before, after) = (opened(standing), opened(&ground));
    if before != after {
        for piece in before.into_iter().chain(after) {
            area = Some(area.map_or(piece, |area| area.join(piece)));
        }
    }
    let geo = standing.1.take().and_then(|beside| beside.geo);
    let tunnels = ground.1.and_then(|beside| beside.tunnels);
    *standing = FinishedHeightMap(ground.0, super::Beside::of(geo, tunnels));
    if let Some(area) = area {
        commands.insert_resource(LastReshaped(area));
        commands.queue(move |world: &mut World| {
            world.get_resource_or_init::<GroundMoved>().note(area);
        });
    }
    commands.insert_resource(ReshapedGround);
}

/// Give the standing ground the collider and the mesh of its new heights:
/// the same body and the same material, in one frame, so nobody ever stands
/// on nothing and nothing flashes. Its weights are owed after.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn swap_reshaped_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    heights: Res<FinishedHeightMap>,
    mut prebuilt: Option<ResMut<super::heightmap::PrebuiltGround>>,
    mut dress: super::heightmap::TunnelDress,
    tunnels: Query<(), With<super::heightmap::TunnelPart>>,
    terrain: Query<(Entity, &Children), (With<TerrainMesh>, Without<OutgoingTerrain>)>,
    // The land behind the edge wears the same material (#2108).
    ground: Query<
        (),
        (
            With<MeshMaterial3d<SplatTerrainMaterial>>,
            Without<FarLand>,
            Without<crate::crossing::see_through::Elsewhere>,
            // A tunnel's own rock is changed whole, below.
            Without<super::heightmap::TunnelPart>,
            // So is the rock on its cliffs, by `crags` (#2163).
            Without<super::crags::Crag>,
        ),
    >,
    mut splat: ResMut<super::TerrainSplatState>,
) {
    commands.remove_resource::<ReshapedGround>();
    let parts = super::heightmap::ground_parts(&mut commands, &mut prebuilt, &heights);
    let Ok((root, children)) = terrain.single() else {
        return;
    };
    let mesh = parts.mesh.into_handle(&mut meshes);
    commands.entity(root).insert(parts.collider);
    for old in children.iter().filter(|child| tunnels.contains(*child)) {
        commands.entity(old).despawn();
    }
    dress.spawn(&mut commands, &mut meshes, root, parts.tunnels);
    for child in children.iter().filter(|child| ground.contains(*child)) {
        // Its bounds are the old hill's: worked out anew without them.
        commands
            .entity(child)
            .insert(Mesh3d(mesh.clone()))
            .remove::<Aabb>();
    }
    splat.owe_weights();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(n: usize) -> HeightMap {
        HeightMap::new(n, n, 2.0)
    }

    /// What a hand is shown while it pulls is where the ground will be, but
    /// for the grid it is seen through.
    #[test]
    fn a_sketch_stands_where_the_ground_will() {
        use crate::pds::{LandShapeKind, ShapedPiece};
        let mut land = flat(257);
        land.data_mut().fill(4.0);
        let mut hill = ShapedPiece::new(LandShapeKind::Hill, [[60.0, -80.0]]);
        hill.weathered = crate::pds::Fp(0.0);
        let shapes = vec![hill.engine().expect("a hill moves the land")];
        let area = GroundArea {
            lo: Vec2::new(0.0, -140.0),
            hi: Vec2::new(400.0, -20.0),
        };
        let sketch = Sketch::of(&land, &shapes, None, area).expect("a piece of it");
        let shaped = Shaping {
            shapes,
            ..Default::default()
        }
        .lay(&land);
        for at in [
            Vec2::new(60.0, -80.0),
            Vec2::new(80.0, -90.0),
            Vec2::new(30.0, -60.0),
            Vec2::new(200.0, -100.0),
        ] {
            let [before, after] = sketch.heights(at);
            assert_eq!(before, 4.0);
            let stands = super::super::ground_height(&shaped, at.x, at.y);
            assert!(
                (after - stands).abs() < 0.5,
                "{at}: {after} against {stands}"
            );
        }
        assert!(sketch.heights(Vec2::new(60.0, -80.0))[1] > 15.0);
        let off = GroundArea {
            lo: Vec2::splat(900.0),
            hi: Vec2::splat(950.0),
        };
        assert!(Sketch::of(&land, &[], None, off).is_none());
    }

    /// A Berlin square is as large as the square, whatever its record's grid
    /// says: a shape stands where it was put on a land of any size.
    #[test]
    fn a_shape_stands_where_it_was_put_on_a_land_of_any_size() {
        use crate::pds::{LandShapeKind, ShapedPiece};
        let hill = ShapedPiece::new(LandShapeKind::Hill, [[60.0, -80.0]]);
        let shaping = Shaping {
            shapes: hill.engine().into_iter().collect(),
            ..Default::default()
        };
        for (cells, scale) in [(257, 2.0), (301, 1.0), (129, 3.7)] {
            let shaped = shaping.lay(&HeightMap::new(cells, cells, scale));
            let height = |x, z| super::super::ground_height(&shaped, x, z);
            assert!(height(60.0, -80.0) > 12.0, "{cells} by {scale}");
            assert_eq!(height(-60.0, 80.0), 0.0, "{cells} by {scale}");
        }
    }

    /// A land told to go into its sea at a slope does so, shapes on it or
    /// not, and anew where the sea rises; one that is told nothing, or has no
    /// sea, lies as it was generated (#2165).
    #[test]
    fn a_land_is_set_off_from_its_sea() {
        let mut record = crate::worlds::build_room_with_source(10, "did:plc:shore", None);
        let level = sea(&record).expect("a seeded world has a sea");
        let terrain = |record: &mut RoomRecord, slope: f32| {
            let terrain = crate::pds::find_terrain_config_mut(record).expect("a terrain");
            terrain.shapes.clear();
            terrain.shore_slope = crate::pds::Fp(slope);
        };
        terrain(&mut record, 0.0);
        assert!(Shaping::of(&record).is_none());
        let told_nothing = super::super::TerrainKeys::of(&record).expect("a key");

        terrain(&mut record, 0.1);
        let told = super::super::TerrainKeys::of(&record).expect("a key");
        assert_ne!(told.ground, told_nothing.ground);
        assert_eq!(told.generated, told_nothing.generated);
        assert!(told.ground.ends_with(&format!("|sea={:?}", Some(level))));
        let shaping = Shaping::of(&record).expect("it is told to");
        assert!(shaping.moves_the_land());

        // A plain that rises a centimetre a metre, across its shore.
        let mut plain = flat(129);
        for z in 0..129 {
            for x in 0..129 {
                plain.set(x, z, level + (x as f32 - 64.3) * 0.02);
            }
        }
        let laid = shaping.lay(&plain);
        let over = |x: f32| super::super::ground_height(&laid, x, 0.0) - level;
        assert!(over(6.0) > 0.6 && over(-24.0) < -0.6, "on either side");

        for generator in record.generators.values_mut() {
            generator.children.clear();
        }
        assert!(sea(&record).is_none() && Shaping::of(&record).is_none());
    }

    #[test]
    fn the_area_holds_what_differs_and_its_neighbours() {
        let before = flat(11);
        assert_eq!(GroundArea::between(&before, &before), None);
        let mut after = flat(11);
        after.set(5, 5, 1.0);
        after.set(7, 6, 1.0);
        let area = GroundArea::between(&before, &after).expect("two samples moved");
        assert_eq!(area.lo, Vec2::new(-2.0, -2.0));
        assert_eq!(area.hi, Vec2::new(6.0, 4.0));
        assert!(area.touches(Vec2::ZERO, 0.0));
        assert!(!area.touches(Vec2::new(9.0, 0.0), 2.0));
        assert!(area.touches(Vec2::new(9.0, 0.0), 3.5));
    }

    /// The land behind the world's edge wears the ground's own material and
    /// hangs under the same terrain, its corner in another place: given the
    /// ground's new mesh it is a second ground, half a world aside (#2108).
    #[test]
    fn a_shaped_ground_leaves_the_land_behind_the_edge_alone() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<SplatTerrainMaterial>>();
        world.init_resource::<Assets<crate::weathered::WeatheredMaterial>>();
        world.init_resource::<super::super::TerrainSplatState>();
        world.insert_resource(FinishedHeightMap(flat(17), None));
        world
            .run_system_once(super::super::heightmap::spawn_terrain_mesh)
            .expect("the spawn runs");
        let root = world
            .query_filtered::<Entity, With<TerrainMesh>>()
            .single(&world)
            .expect("one terrain");
        let ground = world.get::<Children>(root).expect("its mesh")[0];
        let material = world
            .get::<MeshMaterial3d<SplatTerrainMaterial>>(ground)
            .expect("the ground's material")
            .clone();
        let behind = Mesh3d(world.resource::<Assets<Mesh>>().reserve_handle());
        let far = world
            .spawn((FarLand, behind.clone(), material.clone(), ChildOf(root)))
            .id();
        // So does the rock on its cliffs (#2163).
        let crag = world
            .spawn((
                super::super::crags::Crag,
                behind.clone(),
                material,
                ChildOf(root),
            ))
            .id();
        let before = world.get::<Mesh3d>(ground).expect("drawn").clone();

        world.insert_resource(ReshapedGround);
        world
            .run_system_once(swap_reshaped_ground)
            .expect("the swap runs");
        assert_ne!(
            world.get::<Mesh3d>(ground),
            Some(&before),
            "the ground takes its new shape"
        );
        assert_eq!(world.get::<Mesh3d>(far), Some(&behind));
        assert_eq!(world.get::<Mesh3d>(crag), Some(&behind));
    }

    /// A tunnel dug into the ground that stands opens it in place, and its
    /// insides go with it when it is filled in (#2122).
    #[test]
    fn a_tunnel_comes_and_goes_in_place() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<SplatTerrainMaterial>>();
        world.init_resource::<Assets<crate::weathered::WeatheredMaterial>>();
        world.init_resource::<super::super::TerrainSplatState>();
        let hm = super::super::tunnels::tests::ridge();
        world.insert_resource(FinishedHeightMap(hm.clone(), None));
        world
            .run_system_once(super::super::heightmap::spawn_terrain_mesh)
            .expect("the spawn runs");
        let parts = |world: &mut World| {
            world
                .query::<(&super::super::TunnelPart, &ChildOf)>()
                .iter(world)
                .count()
        };
        assert_eq!(parts(&mut world), 0, "no tunnel, nothing of one");
        let piece = super::super::tunnels::tests::through();
        let dug = super::super::tunnels::dig(&hm, &[piece], None).expect("a tunnel");
        let beside = super::super::Beside::of(None, Some(dug.plan.clone()));
        for (beside, some) in [(beside.clone(), true), (None, false), (beside, true)] {
            world.insert_resource(FinishedHeightMap(hm.clone(), beside));
            world.insert_resource(ReshapedGround);
            world
                .run_system_once(swap_reshaped_ground)
                .expect("the swap runs");
            assert_eq!(parts(&mut world) > 1, some);
        }
    }

    /// Two pieces moved before the world is built again are both built; a
    /// ground that landed whole is never taken for a piece of one.
    #[test]
    fn what_moved_is_kept_until_it_is_taken() {
        let at = |x: f32| GroundArea {
            lo: Vec2::splat(x),
            hi: Vec2::splat(x + 1.0),
        };
        let mut moved = GroundMoved::default();
        assert_eq!(moved.take(), None, "nobody said: all of it");
        moved.note(at(0.0));
        moved.note(at(5.0));
        assert_eq!(
            moved.take(),
            Some(GroundArea {
                lo: Vec2::ZERO,
                hi: Vec2::splat(6.0)
            })
        );
        moved = GroundMoved::Everywhere;
        moved.note(at(0.0));
        assert_eq!(moved.take(), None);
    }
}
