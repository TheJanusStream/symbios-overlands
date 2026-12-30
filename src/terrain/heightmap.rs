//! Async heightmap generation + the terrain mesh / collider spawner.

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy_symbios_ground::{
    HeightMap, HeightMapMeshBuilder, NormalMethod, build_heightfield_collider,
};

use crate::config::terrain as tcfg;
use crate::offload::{GenJob, GenResult};
use crate::pace::Pace;
use crate::pds::terrain::heightmap_params;
use crate::splat::{SplatExtension, SplatTerrainMaterial, SplatUniforms};
use crate::state::LiveRoomRecord;

use super::{FinishedHeightMap, OutgoingTerrain, SplatMaterialHandle, TerrainMesh, TerrainTask};

/// A new ground as the terrain task hands it over (#1904): its heights, and
/// the mesh and heightfield collider built from them off the main thread.
pub(super) struct BuiltGround {
    /// The heights and, for a Berlin region, what covers them: what lands as
    /// the [`FinishedHeightMap`].
    heights: FinishedHeightMap,
    /// The land under the shapes laid on it, where there are any.
    generated: Option<super::reshape::GeneratedLand>,
    /// Whether it takes the place of a standing ground that differs only by
    /// its shapes, instead of being spawned.
    in_place: bool,
    /// The job's own grid and the content digest of its samples (#1146),
    /// for the session log and the world digest.
    width: u32,
    height: u32,
    digest: u64,
    parts: GroundParts,
}

/// What of a ground is spawned: its mesh and its collider, and those of the
/// tunnels dug through it.
pub(super) struct GroundParts {
    pub mesh: GroundMesh,
    pub collider: Collider,
    pub tunnels: TunnelParts,
}

/// The insides of the tunnels (#2122): what is seen of them, and what bears.
#[derive(Default)]
pub(super) struct TunnelParts {
    seen: Vec<(GroundMesh, super::tunnels::Look)>,
    solid: Vec<(Collider, bool)>,
}

impl From<super::tunnels::Dug> for TunnelParts {
    fn from(dug: super::tunnels::Dug) -> Self {
        Self {
            seen: dug
                .parts
                .into_iter()
                .map(|part| (GroundMesh::Loose(Box::new(part.mesh)), part.look))
                .collect(),
            solid: dug.colliders,
        }
    }
}

/// On everything a tunnel is made of, a child of the ground it runs through:
/// it goes when the ground is shaped anew, and the new ones come with that.
#[derive(Component)]
pub(crate) struct TunnelPart {
    /// Whether it is the ground itself, and not something that stands on it:
    /// what grows on the ground asks.
    pub ground: bool,
}

/// What a tunnel's parts are dressed in.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct TunnelDress<'w> {
    ground: Option<Res<'w, SplatMaterialHandle>>,
    images: ResMut<'w, Assets<Image>>,
    built: ResMut<'w, Assets<crate::weathered::WeatheredMaterial>>,
}

impl TunnelDress<'_> {
    /// Hang the tunnels' parts under the ground `root`, whose material the
    /// rock of them wears too.
    pub(super) fn spawn(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        root: Entity,
        parts: TunnelParts,
    ) {
        let Some(ground) = self.ground.as_ref().map(|ground| ground.0.clone()) else {
            return;
        };
        self.spawn_in(commands, meshes, root, parts, ground);
    }

    fn spawn_in(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        root: Entity,
        parts: TunnelParts,
        ground: Handle<SplatTerrainMaterial>,
    ) {
        for (mesh, look) in parts.seen {
            let mesh = Mesh3d(mesh.into_handle(meshes));
            let mut part = commands.spawn((
                mesh,
                Transform::IDENTITY,
                TunnelPart { ground: false },
                ChildOf(root),
            ));
            match look {
                super::tunnels::Look::Land => part.insert(MeshMaterial3d(ground.clone())),
                super::tunnels::Look::Built(made) => {
                    let gradient = self.images.add(super::tunnels::daylight_image());
                    let surface = super::tunnels::surface(made, gradient);
                    part.insert(MeshMaterial3d(
                        self.built.add(crate::weathered::weathered(surface, false)),
                    ))
                }
            };
        }
        for (collider, ground) in parts.solid {
            commands.spawn((
                collider,
                Transform::IDENTITY,
                TunnelPart { ground },
                ChildOf(root),
            ));
        }
    }
}

/// The ground's mesh: in hand, or among the app's own already, where the
/// ground was seen through an opening before anybody went through it (#2102).
/// Then it is on the graphics card, and its twelve megabytes do not go there
/// twice.
pub(super) enum GroundMesh {
    Loose(Box<Mesh>),
    Kept(Handle<Mesh>),
}

impl GroundMesh {
    pub(super) fn into_handle(self, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        match self {
            Self::Loose(mesh) => meshes.add(*mesh),
            Self::Kept(mesh) => mesh,
        }
    }
}

impl BuiltGround {
    /// The same ground once more, for a world that only shows it (#2102). The
    /// two share the mesh and the collider's shape; the heights are a copy.
    pub(super) fn shared(&mut self, meshes: &mut Assets<Mesh>) -> Self {
        let mut twice = |mesh: &mut GroundMesh| {
            let kept = std::mem::replace(mesh, GroundMesh::Kept(Handle::default()));
            let kept = kept.into_handle(meshes);
            *mesh = GroundMesh::Kept(kept.clone());
            GroundMesh::Kept(kept)
        };
        let parts = GroundParts {
            mesh: twice(&mut self.parts.mesh),
            collider: self.parts.collider.clone(),
            tunnels: TunnelParts {
                seen: self
                    .parts
                    .tunnels
                    .seen
                    .iter_mut()
                    .map(|(mesh, look)| (twice(mesh), *look))
                    .collect(),
                solid: self.parts.tunnels.solid.clone(),
            },
        };
        let copy =
            |ground: &FinishedHeightMap| FinishedHeightMap(ground.0.clone(), ground.1.clone());
        Self {
            heights: copy(&self.heights),
            generated: self
                .generated
                .as_ref()
                .map(|land| super::reshape::GeneratedLand(copy(&land.0))),
            in_place: false,
            width: self.width,
            height: self.height,
            digest: self.digest,
            parts,
        }
    }

    /// Land it in a `world` where none stands, as [`poll_terrain_task`] does
    /// for a task's.
    pub(super) fn lay(self, source: Option<String>, world: &mut World) {
        world.insert_resource(self.heights);
        world.insert_resource(super::GroundMoved::Everywhere);
        if let Some(generated) = self.generated {
            world.insert_resource(generated);
        }
        world.insert_resource(super::HeightMapSource(source));
        world.insert_resource(PrebuiltGround(Some(self.parts)));
    }
}

/// Build the ground `result` describes: the task half of the terrain's
/// landing (#1904). `None` where the job answered with something that is
/// not a heightmap.
///
/// The mesh, its tangents and the collider were built inline in
/// [`spawn_terrain_mesh`], about 0.94 s on the shipped 512-square grid, all
/// of it a frame the game did not draw. Built here, in the task the
/// heightmap job lands through, the standing ground stays drawn and solid
/// while it runs, and the frame the new one lands in only spawns it. On the
/// web the task pool is the main thread, so there it is the same work at
/// another moment; what took it from a second to a few tens of milliseconds
/// on both is [`super::tangents`].
///
/// A ground built ahead of a journey is built gently: somebody is walking
/// meanwhile (#2100). So is a large one that takes a standing one's place
/// ([`super::pace_of_an_edit`]).
pub(super) async fn build_ground(
    result: GenResult,
    mut ground: Option<super::geo::GeoGround>,
    shaping: Option<super::reshape::Shaping>,
    mut pace: Pace,
) -> Option<BuiltGround> {
    let GenResult::Heightmap(data) = result else {
        return None;
    };
    let land = heightmap_from_data(data);
    let Some(shaping) = shaping else {
        return Some(finish_ground(land, ground.take(), None, None, false, &mut pace).await);
    };
    let shaped = shaping.laid_on(&land).await;
    // Berlin's streets come meshed on Berlin's ground: they are lifted with
    // it, and run where they ran.
    if let Some(streets) = ground.as_ref().and_then(|ground| ground.streets()) {
        streets.lift(|x, z| shaped.get_height_at(x, z) - land.get_height_at(x, z));
    }
    let under = shaping.moves_the_land().then(|| {
        super::reshape::GeneratedLand(FinishedHeightMap(land, ground.clone().map(Into::into)))
    });
    Some(finish_ground(shaped, ground, under, Some(&shaping), false, &mut pace).await)
}

/// Build the ground that takes the standing one's place when only its shapes
/// changed: `land`, the generated one, with `shaping` laid on it.
pub(super) async fn build_reshaped(
    land: HeightMap,
    shaping: Option<super::reshape::Shaping>,
    mut pace: Pace,
) -> Option<BuiltGround> {
    let Some(shaping) = shaping else {
        return Some(finish_ground(land, None, None, None, true, &mut pace).await);
    };
    let shaped = shaping.laid_on(&land).await;
    let under = shaping
        .moves_the_land()
        .then(|| super::reshape::GeneratedLand(FinishedHeightMap(land, None)));
    Some(finish_ground(shaped, None, under, Some(&shaping), true, &mut pace).await)
}

/// The mesh and the collider of `hm`, and what lands with them.
async fn finish_ground(
    hm: HeightMap,
    ground: Option<super::geo::GeoGround>,
    generated: Option<super::reshape::GeneratedLand>,
    shaping: Option<&super::reshape::Shaping>,
    in_place: bool,
    pace: &mut Pace,
) -> BuiltGround {
    let (width, height) = (hm.width() as u32, hm.height() as u32);
    let digest = crate::world_digest::heightmap_digest(width, height, hm.data());
    pace.rest().await;
    let mut mesh = terrain_mesh_at(&hm, (hm.width() - 1) as f32 * hm.scale(), pace).await;
    pace.rest().await;
    // Built with parry's internal-edge fix since bevy_symbios_ground 0.6: on
    // the plain heightfield a box meeting the ground at speed took the edge
    // between two cells for a wall and lost most of its speed in one step
    // (#1538).
    let mut collider = build_heightfield_collider(&hm);
    // Somebody dug through it (#2122): the hole is cut out of both, and what
    // is inside comes with them.
    let mut plan = None;
    let mut tunnels = TunnelParts::default();
    if let Some(dug) = shaping.and_then(|shaping| shaping.dig(&hm)) {
        dug.open_mesh(&mut mesh, &hm);
        collider = dug.open_collider(&collider);
        plan = Some(dug.plan.clone());
        tunnels = dug.into();
    }
    BuiltGround {
        heights: FinishedHeightMap(hm, super::Beside::of(ground, plan)),
        generated,
        in_place,
        width,
        height,
        digest,
        parts: GroundParts {
            mesh: GroundMesh::Loose(Box::new(mesh)),
            collider,
            tunnels,
        },
    }
}

/// The mesh and the collider the terrain task built for `hm`, or, for one
/// inserted without them, built here.
pub(super) fn ground_parts(
    commands: &mut Commands,
    prebuilt: &mut Option<ResMut<PrebuiltGround>>,
    heights: &FinishedHeightMap,
) -> GroundParts {
    let parts = prebuilt.as_mut().and_then(|prebuilt| prebuilt.0.take());
    if prebuilt.is_some() {
        commands.remove_resource::<PrebuiltGround>();
    }
    parts.unwrap_or_else(|| {
        let hm = &heights.0;
        let world_extent = (hm.width() - 1) as f32 * hm.scale();
        let mut mesh = build_terrain_mesh(hm, world_extent);
        let mut collider = build_heightfield_collider(hm);
        let mut tunnels = TunnelParts::default();
        if let Some(dug) = heights.tunnels().and_then(|plan| plan.dig_again(hm)) {
            dug.open_mesh(&mut mesh, hm);
            collider = dug.open_collider(&collider);
            tunnels = dug.into();
        }
        GroundParts {
            mesh: GroundMesh::Loose(Box::new(mesh)),
            collider,
            tunnels,
        }
    })
}

/// The mesh and the collider the terrain task built for the
/// [`FinishedHeightMap`] landed beside them, for [`spawn_terrain_mesh`] to
/// spawn (#1904). Both are inserted by [`poll_terrain_task`] and the spawn
/// runs right after it, in the same frame, so this never outlives the frame
/// it lands in; a heightmap inserted without one - by a test or a tool -
/// is built inline.
#[derive(Resource)]
pub(super) struct PrebuiltGround(Option<GroundParts>);

impl PrebuiltGround {
    /// Whether the task's mesh and collider are still here for the spawn to
    /// take: a landing's heights come with them (#1904).
    #[cfg(test)]
    pub(super) fn holds_parts(&self) -> bool {
        self.0.is_some()
    }
}

pub(super) fn start_terrain_generation(
    mut commands: Commands,
    record: Res<LiveRoomRecord>,
    time: Res<Time>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
    mut fetcher: Option<ResMut<crate::geodata::GeoFetcher>>,
    // The region behind a door, made ready while one walked up to it (#2100).
    mut next: Option<ResMut<crate::next_region::NextRegion>>,
    outgoing: Query<(), With<OutgoingTerrain>>,
) {
    // `find_terrain_config` walks the generator map in sorted-key order so
    // every peer compiling this record picks the same entry - `HashMap`
    // iteration is SipHash-randomised per process, and without the helper
    // two clients could generate different terrains from the same record.
    let cfg = crate::pds::find_terrain_config(&record.0)
        .cloned()
        .unwrap_or_default();

    // The heightmap is the only product of this task. Roads are re-meshed
    // separately by `roads::maybe_rebuild_roads`, which drapes over the
    // finished heightmap and reacts to road-config edits without a regen.
    // Dispatched through `offload` so the heavy noise + erosion run off the
    // schedule (native: AsyncComputeTaskPool; wasm: task pool / Web Worker).
    let now = time.elapsed_secs_f64();
    let source = super::terrain_source_key(&record.0);
    // A new terrain: any earlier fallback's reason no longer applies.
    commands.remove_resource::<super::geo::GeoTerrainFallback>();

    // This very ground may be here already, or on its way (#2100).
    if let Some(ground) = next
        .as_deref_mut()
        .and_then(|next| next.take_ground(source.as_ref()))
    {
        ground.hand_over(&mut commands, &mut session_log, now);
        return;
    }

    // A region built from real Berlin fetches its ground instead (#1584).
    if let Some(square) = record
        .0
        .geo_source
        .as_ref()
        .and_then(crate::pds::GeoSource::berlin_square)
    {
        if let Some(fetcher) = fetcher.as_deref_mut() {
            commands.insert_resource(super::geo::start(fetcher, square, &cfg, now, source));
            return;
        }
        warn!("no geodata fetcher in this app - drawing the region's terrain from its seed");
    }

    let task = crate::offload::offload(GenJob::Heightmap(heightmap_params(&cfg)));
    // Mark the offload lifecycle (#631) so the `offload.task_never_resolves`
    // stall rule can pair this dispatch with its completion in the offline
    // analyzer. This system is gated on `not(TerrainTask)`, so it emits exactly
    // once per generation, not per frame.
    session_log.info(
        now,
        crate::diagnostics::event::EventPayload::OffloadJobStarted {
            job: "heightmap".into(),
        },
    );
    commands.insert_resource(TerrainTask::new(
        task,
        now,
        source,
        None,
        super::reshape::Shaping::of(&record.0),
        !outgoing.is_empty(),
    ));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn poll_terrain_task(
    mut commands: Commands,
    mut task_res: ResMut<TerrainTask>,
    time: Res<Time>,
    mut metrics: ResMut<crate::diagnostics::MetricsRegistry>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
    record: Option<Res<LiveRoomRecord>>,
    // `Option` for the reason `GeneratorCaches::metrics` is: headless
    // embedders (the render tool, minimal test apps) run terrain generation
    // without the network plugin that owns the digest resource, and a digest
    // nobody exchanges is not worth making them insert.
    mut digest: Option<ResMut<crate::world_digest::WorldDigest>>,
    mut standing: Option<ResMut<FinishedHeightMap>>,
) {
    if let Some(result) =
        futures_lite::future::block_on(futures_lite::future::poll_once(&mut task_res.0))
    {
        let now = time.elapsed_secs_f64();
        let spawned_at = task_res.1;
        commands.remove_resource::<TerrainTask>();
        match result {
            // Since #1904 the task lands a BUILT ground, so the latency and
            // the durations below run to the mesh and the collider built
            // behind the heightmap (tens of milliseconds of them).
            Some(built) => {
                crate::diagnostics::samplers::heightmap_latency_secs(
                    &mut metrics,
                    now - spawned_at,
                );
                let hm_digest = built.digest;
                if let Some(digest) = digest.as_deref_mut() {
                    if let Some(record) = record.as_ref() {
                        digest.retarget(crate::world_digest::record_fingerprint(&record.0));
                    }
                    digest.heightmap = Some(hm_digest);
                }

                // Typed completion for the B-2 loading-gate heightmap distro.
                session_log.info(
                    now,
                    crate::diagnostics::event::EventPayload::HeightmapGenCompleted {
                        duration_secs: now - spawned_at,
                        width: built.width,
                        height: built.height,
                        digest: hm_digest,
                    },
                );
                // Generic offload-lifecycle completion (#631) - pairs with the
                // `OffloadJobStarted { job: "heightmap" }` at dispatch so the
                // stall rule can measure the round-trip.
                session_log.info(
                    now,
                    crate::diagnostics::event::EventPayload::OffloadJobCompleted {
                        job: "heightmap".into(),
                        duration_secs: now - spawned_at,
                    },
                );
                // The heights land with the ground built from them, which
                // `spawn_terrain_mesh` spawns next in this same frame: no
                // reader of the heights sees them while the old ground
                // still stands (#1904). A geodata region's ground rides in
                // the heights (#1586).
                match standing.as_deref_mut().filter(|_| built.in_place) {
                    // Only its shapes changed: the ground stands, and what
                    // moved of it is said.
                    Some(standing) => {
                        super::reshape::land_in_place(&mut commands, standing, built.heights)
                    }
                    None => {
                        commands.insert_resource(built.heights);
                        commands.insert_resource(super::GroundMoved::Everywhere);
                        commands.remove_resource::<super::LastReshaped>();
                    }
                }
                match built.generated {
                    Some(generated) => commands.insert_resource(generated),
                    None => commands.remove_resource::<super::GeneratedLand>(),
                }
                commands.insert_resource(super::HeightMapSource(task_res.2.clone()));
                commands.insert_resource(PrebuiltGround(Some(built.parts)));
            }
            // A heightmap job only ever yields a heightmap, so no ground was
            // built; count the unexpected variant as an offload error (E-4)
            // rather than panicking - and say so on the loading screen
            // (#1230 f21). Marking the failure is what stops
            // `start_terrain_generation` re-dispatching the same job on the
            // next frame and every frame after it: the task resource is
            // already gone by the time this arm runs, so the start condition
            // was satisfied again immediately.
            None => {
                crate::diagnostics::samplers::offload_job_error(&mut metrics);
                let reason = String::from("the terrain job returned something that isn't terrain");
                session_log.error(
                    now,
                    crate::diagnostics::event::EventPayload::OffloadJobFailed {
                        job: "heightmap".into(),
                        reason: reason.clone(),
                    },
                );
                warn!("heightmap offload job yielded an unexpected result - terrain will not load");
                commands.insert_resource(super::TerrainGenFailed { reason });
            }
        }
    }
}

/// The room's ground mesh: heightfield triangles, area-weighted normals, one
/// UV tile across the whole world, tangents for the splat material's normal
/// maps - and no CPU copy.
///
/// **Why `RENDER_WORLD` only (#1134).** At the default 512-square grid this
/// mesh is roughly 19 MB of positions, normals, UVs, tangents and indices.
/// With `MAIN_WORLD` set - the `RenderAssetUsages` default, which this used
/// to take - Bevy keeps that copy alive in `Assets<Mesh>` for the room's whole
/// life, and builds a fresh one on every re-roll. On wasm linear memory is
/// never returned to the browser, so each of those copies is a permanent floor
/// under the heap: the #565/#625 ratchet, of which this was the single largest
/// identified contributor. #565 established `RENDER_WORLD`-only as the safe
/// pattern for textures and stopped there; this is the mesh half of it.
///
/// Nothing in the main world reads terrain vertices any more. The editor's two
/// `MeshRayCast` pick sites used to - a `RENDER_WORLD` mesh answers
/// `try_attribute` with `ExtractedToRenderWorld`, so the mesh ray silently
/// stops seeing the ground - and they now ask the heightfield collider built
/// beside this mesh instead. That is the same surface described as physics
/// rather than as triangles, and it costs nothing extra because the collider
/// has to exist regardless: the player stands on it.
fn build_terrain_mesh(hm: &HeightMap, world_extent: f32) -> Mesh {
    futures_lite::future::block_on(terrain_mesh_at(hm, world_extent, &mut Pace::at_once()))
}

/// The mesh of `hm` before anything is dug through it.
#[cfg(test)]
pub(super) fn mesh_of(hm: &HeightMap) -> Mesh {
    build_terrain_mesh(hm, (hm.width() - 1) as f32 * hm.scale())
}

/// [`build_terrain_mesh`] at a `pace`.
async fn terrain_mesh_at(hm: &HeightMap, world_extent: f32, pace: &mut Pace) -> Mesh {
    let mut mesh = HeightMapMeshBuilder::new()
        .with_normal_method(NormalMethod::AreaWeighted)
        .with_uv_tile_size(world_extent)
        .build(hm);
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    pace.rest().await;

    // mikktspace's tangents, read off the grid in a few tens of milliseconds
    // rather than the 0.93 s `Mesh::generate_tangents` took (#1904).
    let tangents = super::tangents::of(&mesh, pace).await;
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
    mesh
}

#[allow(clippy::too_many_arguments)] // Bevy system: each arg is a distinct resource/query.
pub(super) fn spawn_terrain_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SplatTerrainMaterial>>,
    // Its images and its built materials are the ground's own here too.
    mut dress: TunnelDress,
    hm_res: Res<FinishedHeightMap>,
    mut prebuilt: Option<ResMut<PrebuiltGround>>,
    did: Option<Res<crate::state::CurrentRoomDid>>,
    outgoing: Query<Entity, With<OutgoingTerrain>>,
) {
    // Atomic hand-off from the previous terrain (which has been displaying
    // the player on its collider while the new heightmap generated) to the
    // freshly-spawned one. Queuing the despawn before the new-entity spawn
    // keeps the command order correct - the old colliders are gone by the
    // time physics observes a transform, and no frame ever has zero terrain
    // in the world.
    for e in &outgoing {
        commands.entity(e).try_despawn();
    }

    let hm = &hm_res.0;
    let world_extent = (hm.width() - 1) as f32 * hm.scale();
    let half = world_extent * 0.5;

    // The ground the terrain task built off the main thread (#1904); one
    // inserted directly, by a test or a tool, is built here.
    let GroundParts {
        mesh,
        collider,
        tunnels,
    } = ground_parts(&mut commands, &mut prebuilt, &hm_res);
    let mesh = mesh.into_handle(&mut meshes);
    let images = &mut dress.images;

    // Generate D2Array placeholders to satisfy WGPU validation until the real arrays load
    let albedo_placeholder = images.add(Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 4,
        },
        TextureDimension::D2,
        vec![255u8; 16],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ));

    let normal_placeholder = images.add(Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 4,
        },
        TextureDimension::D2,
        [128u8, 128, 255, 255].repeat(4),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    ));

    // The weight map is a two-layer array (the weights, then the shelter,
    // #1685): its stand-in must be one too, all zero - no weight, open sky.
    let weight_placeholder = images.add(crate::ground_cover::weight_image(
        &crate::ground_cover::WeightLayer {
            width: 1,
            height: 1,
            bytes: vec![0; 4],
        },
        None,
        None,
    ));

    // Material starts disabled (flat colour) until the texture tasks finish.
    let placeholder = bevy::pbr::ExtendedMaterial {
        base: super::splat::placeholder_surface(),
        extension: SplatExtension {
            weight_map: weight_placeholder,
            albedo_array: albedo_placeholder.clone(),
            normal_array: normal_placeholder.clone(),
            uniforms: SplatUniforms {
                tile_scale: crate::basis::ground::TILE_SCALE,
                enabled: 0,
                triplanar_scale: crate::basis::ground::TILE_SCALE / world_extent.max(1.0),
                triplanar_sharpness: tcfg::splat::TRIPLANAR_SHARPNESS,
                // Damp-ground darkening stays OFF until the splat pass
                // resolves the room's water line (#913). The material
                // starts as a flat placeholder anyway, and a zero strength
                // is exactly the pre-#913 terrain.
                water_y: 0.0,
                moisture_depth: tcfg::splat::MOISTURE_DEPTH,
                moisture_strength: 0.0,
                // The far-ground fade to the layer means (#1320) is fixed for
                // the room's life, so it is set once here like the tile scale.
                // It only acts inside the splat branch, so the placeholder is
                // unaffected.
                albedo_fade_near: tcfg::splat::ALBEDO_FADE_NEAR,
                albedo_fade_far: tcfg::splat::ALBEDO_FADE_FAR,
                // No weather on the ground until `splat::weather_the_ground`
                // lays the drawn one on it (#1683).
                wetness: 0.0,
                snow: 0.0,
                snow_line: 0.0,
                snow_feather: 1.0,
                // No grass on the ground until the grass lays the room's on
                // it (`grass::show_grass_on_the_ground`, #1695).
                grass_carpet: 0.0,
                grass_dry_share: 0.0,
                storm: 0.0,
                grass_base: Vec4::ZERO,
                grass_tip: Vec4::ZERO,
                grass_dry: Vec4::ZERO,
                grass_layer_density: Vec4::ZERO,
                wind: Vec4::ZERO,
                grass_flower: Vec4::ZERO,
                grass_shape: Vec4::ZERO,
                // No lakes until the splat pass reads the room's (#1727).
                lakes: Vec4::ZERO,
                // No fields until the record's are read (#1791).
                fields: Vec4::ZERO,
                field_frame: Default::default(),
                field_size: Default::default(),
                field_crops: Default::default(),
                // The air of the land behind the edge (#2091), which
                // `far::haze_the_far_land` keeps as it is drawn.
                far_sky: Vec4::ZERO,
                far_air: Vec4::ZERO,
                far_look: Vec4::ZERO,
                layer_repeats: Vec4::ONE,
            },
            ..default()
        },
    };
    let mat_handle = materials.add(placeholder);
    commands.insert_resource(SplatMaterialHandle(mat_handle.clone()));

    // A geodata region's streets (#1595), in the theme's road look: taken
    // out of the ground, which keeps no copy of what the GPU now holds.
    let streets = hm_res
        .ground()
        .and_then(|ground| ground.streets())
        .and_then(|streets| streets.take())
        .map(|parts| {
            super::roads::road_surfaces(
                &parts,
                super::roads::road_theme(did.as_deref(), None),
                &Default::default(),
                &mut meshes,
                &mut dress.built,
            )
        });
    let road_offset = super::roads::road_offset(hm);

    let ground_material = mat_handle.clone();
    let root = commands
        .spawn((
            Transform::IDENTITY,
            Visibility::default(),
            InheritedVisibility::default(),
            ViewVisibility::default(),
            RigidBody::Static,
            collider,
            TerrainMesh,
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(mat_handle),
                Transform::from_xyz(-half, 0.0, -half),
            ));
            // Berlin's streets ride with the ground they were meshed on: a
            // child's collider joins the terrain's static body, and goes with
            // it.
            for surface in streets.into_iter().flatten() {
                let mut street = parent.spawn((
                    Mesh3d(surface.mesh),
                    MeshMaterial3d(surface.material),
                    road_offset,
                    surface.kind,
                ));
                if let Some(collider) = surface.collider {
                    street.insert(collider);
                }
            }
        })
        .id();
    dress.spawn_in(&mut commands, &mut meshes, root, tunnels, ground_material);

    // Roads are spawned separately by `roads::maybe_rebuild_roads` (it drapes
    // over this finished heightmap and reacts to road-config edits). Water is
    // spawned by the `world_builder` module from the active record's `Water`.
}

/// Rebuild a [`HeightMap`] from the plain data returned by the offload job.
pub(super) fn heightmap_from_data(d: gen_jobs::HeightmapData) -> HeightMap {
    let mut hm = HeightMap::new(d.width as usize, d.height as usize, d.scale);
    hm.data_mut().copy_from_slice(&d.data);
    hm
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp, SovereignTerrainConfig};

    /// #1704: the ground is built from the terrain's floats as the wire
    /// holds them, so an owner's slider stopped between two steps of the
    /// 1/10 000 grid draws the ground its peers draw from the record - and a
    /// terrain already on the grid, every saved world's, is built from its
    /// floats exactly as they are. Every float `heightmap_params` reads is
    /// set off the grid here, so one it read past the grid fails the first
    /// check.
    #[test]
    fn the_ground_is_built_from_the_floats_the_wire_holds() {
        let off = SovereignTerrainConfig {
            cell_scale: Fp(2.000_03),
            height_scale: Fp(41.234_57),
            persistence: Fp(0.512_345),
            lacunarity: Fp(2.012_345),
            base_frequency: Fp(4.123_456),
            ds_roughness: Fp(0.567_891),
            inertia: Fp(0.051_234),
            erosion_rate: Fp(0.312_345),
            deposition_rate: Fp(0.298_765),
            evaporation_rate: Fp(0.020_123),
            capacity_factor: Fp(8.012_345),
            thermal_talus_angle: Fp(0.051_234),
            ..SovereignTerrainConfig::default()
        };
        let saved: SovereignTerrainConfig = crate::pds::read_back(&off).expect("a terrain writes");
        let floats = |c: &SovereignTerrainConfig| {
            [
                c.cell_scale,
                c.height_scale,
                c.persistence,
                c.lacunarity,
                c.base_frequency,
                c.ds_roughness,
                c.inertia,
                c.erosion_rate,
                c.deposition_rate,
                c.evaporation_rate,
                c.capacity_factor,
                c.thermal_talus_angle,
            ]
        };
        for (set, read) in floats(&off).into_iter().zip(floats(&saved)) {
            assert_ne!(set, read, "{set:?} is set off the grid");
        }
        assert_eq!(heightmap_params(&off), heightmap_params(&saved));
        // On the grid, every float is read exactly as it is held.
        let params = heightmap_params(&saved);
        let read = [
            params.cell_scale,
            params.height_scale,
            params.persistence,
            params.lacunarity,
            params.base_frequency,
            params.ds_roughness,
            params.inertia,
            params.erosion_rate,
            params.deposition_rate,
            params.evaporation_rate,
            params.capacity_factor,
            params.thermal_talus_angle,
        ];
        for (read, held) in read.into_iter().zip(floats(&saved)) {
            assert_eq!(read.to_bits(), held.0.to_bits());
        }
        // A height scale of 512 or more, as the wire reads one, is built as
        // it is held too (#1705): 756.0842 is one the old f32 rounding moved
        // a step, and 16 777 217 the first integer an f32 cannot hold whole.
        for n in [7_560_842_i64, 16_777_217] {
            let held: Fp = serde_json::from_str(&n.to_string()).expect("a height scale reads");
            let tall = SovereignTerrainConfig {
                height_scale: held,
                ..SovereignTerrainConfig::default()
            };
            assert_eq!(
                heightmap_params(&tall).height_scale.to_bits(),
                held.0.to_bits()
            );
        }
    }

    /// #1595: a geodata region's streets spawn with its terrain - children
    /// of its root, at the road offset, the deck and the structure with
    /// their colliders, no CPU copy kept - and the ground hands them over,
    /// keeping none.
    #[test]
    fn a_berlin_grounds_streets_spawn_with_its_terrain() {
        use bevy::ecs::system::RunSystemOnce;
        use geodata::berlin::{Dedication, StreetAxis};
        use geodata::request::Bbox;

        use super::super::geo::GeoGround;
        use super::super::geo::streets::{CoreFrame, Streets, mesh_streets};
        use super::super::roads::{RoadSurfaceKind, road_offset};

        // A T of 8 m streets on flat ground, 101 points 2 m apart.
        let (n, cell) = (101, 2.0);
        let frame = CoreFrame {
            bbox: Bbox {
                min_e: 0,
                min_n: 0,
                max_e: 202,
                max_n: 202,
            },
            grid: n as u32,
            cell,
        };
        let axis = |line: Vec<[f64; 2]>| StreetAxis {
            uuid: String::new(),
            lines: vec![line],
            width: Some(8.0),
            lanes: None,
            separated: false,
            pedestrian: false,
            dedication: Dedication::Municipal,
        };
        let streets = Streets {
            axes: vec![
                axis(vec![[20.0, 101.0], [180.0, 101.0]]),
                axis(vec![[101.0, 101.0], [101.0, 20.0]]),
            ],
            carriageways: Vec::new(),
        };
        let hm = HeightMap::new(n, n, cell);
        let parts = mesh_streets(&streets, frame, &hm).expect("the T meshes");
        let ground = GeoGround::from_cover(n as u32, cell, vec![None; n * n], Vec::new())
            .with_streets(parts);
        let offset = road_offset(&hm);

        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<Assets<crate::weathered::WeatheredMaterial>>();
        world.init_resource::<Assets<SplatTerrainMaterial>>();
        world.insert_resource(FinishedHeightMap(hm, Some(ground.into())));
        world
            .run_system_once(spawn_terrain_mesh)
            .expect("the spawn runs");

        let root = world
            .query_filtered::<Entity, With<TerrainMesh>>()
            .single(&world)
            .expect("one terrain");
        let children: Vec<Entity> = world.get::<Children>(root).unwrap().iter().collect();
        let surfaces: Vec<(RoadSurfaceKind, bool, Transform, Handle<Mesh>)> = children
            .iter()
            .filter_map(|&c| {
                let kind = *world.get::<RoadSurfaceKind>(c)?;
                Some((
                    kind,
                    world.get::<Collider>(c).is_some(),
                    *world.get::<Transform>(c)?,
                    world.get::<Mesh3d>(c)?.0.clone(),
                ))
            })
            .collect();
        let kinds: Vec<RoadSurfaceKind> = surfaces.iter().map(|s| s.0).collect();
        assert!(
            kinds.contains(&RoadSurfaceKind::Deck) && kinds.contains(&RoadSurfaceKind::Structure)
        );
        let meshes = world.resource::<Assets<Mesh>>();
        for (kind, collides, transform, mesh) in &surfaces {
            assert_eq!(*collides, *kind != RoadSurfaceKind::Neon, "{:?}", transform);
            assert_eq!(*transform, offset);
            assert_eq!(
                meshes.get(mesh).unwrap().asset_usage,
                RenderAssetUsages::RENDER_WORLD
            );
        }
        let ground = world.resource::<FinishedHeightMap>().ground().unwrap();
        assert!(
            ground.streets().unwrap().with(|_| ()).is_none(),
            "handed over"
        );
    }

    /// The terrain mesh must reach `Assets<Mesh>` without a CPU copy.
    ///
    /// The sequence this guards is a room re-roll: `spawn_terrain_mesh` runs
    /// once per completed heightmap, and with the `RenderAssetUsages` default
    /// each run leaves its ~19 MB of vertex data resident in the main world
    /// for the life of the room. On wasm the allocator never hands that back
    /// to the browser, so every roll raises the floor (#565/#625). A single
    /// bit is all that separates the two behaviours, and nothing else in the
    /// build would notice it flipping back, so it is asserted directly.
    #[test]
    fn terrain_mesh_keeps_no_main_world_vertex_copy() {
        let hm = HeightMap::new(16, 16, 1.0);
        let mesh = build_terrain_mesh(&hm, 15.0);

        assert_eq!(
            mesh.asset_usage,
            RenderAssetUsages::RENDER_WORLD,
            "terrain mesh must be RENDER_WORLD-only: a MAIN_WORLD copy is \
             permanent on wasm, and the editor's pick sites no longer read it"
        );
        assert!(
            !mesh.asset_usage.contains(RenderAssetUsages::MAIN_WORLD),
            "MAIN_WORLD set - the vertex data will be retained per re-roll"
        );
    }

    /// The size of what the flag stops retaining, at the shipped default
    /// grid. Printed rather than merely asserted so the number in #1134 has a
    /// measurement behind it and not an estimate; `--nocapture` shows it.
    ///
    /// Asserted loosely (tens of MB, not an exact figure) because the exact
    /// total moves whenever the upstream mesher changes its attribute set,
    /// and the point of the test is the order of magnitude: this is a large
    /// buffer, once per re-roll, permanent on wasm.
    #[test]
    fn the_default_grid_mesh_is_tens_of_megabytes() {
        let hm = HeightMap::new(512, 512, 1.0);
        let mesh = build_terrain_mesh(&hm, 511.0);

        let vertex_bytes = mesh.get_vertex_size() as usize * mesh.count_vertices();
        let index_bytes = mesh.indices().map(|i| i.len() * 4).unwrap_or(0);
        let total = vertex_bytes + index_bytes;
        println!(
            "terrain mesh at the default 512-square grid: {} vertices, \
             {vertex_bytes} vertex bytes + {index_bytes} index bytes = {:.1} MB",
            mesh.count_vertices(),
            total as f64 / 1_048_576.0,
        );

        assert!(
            total > 8 * 1_048_576,
            "expected tens of MB, measured {total} bytes - if the mesher got \
             this much cheaper, #1134's premise is worth re-reading"
        );
    }

    /// The mesh is still fully built before its usage is narrowed: the splat
    /// material samples a normal map, which needs tangents, and a mesh whose
    /// tangent generation was skipped renders flat-lit rather than failing.
    #[test]
    fn terrain_mesh_carries_tangents_for_the_splat_normal_maps() {
        let hm = HeightMap::new(16, 16, 1.0);
        let mesh = build_terrain_mesh(&hm, 15.0);

        assert!(
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
            "no tangents - the splat material's normal maps would be unlit"
        );
    }

    /// The physics stands on the drawn ground (#1543): the collider, centred
    /// on the terrain entity, meets the mesh, which sits half its extent back
    /// from it, out to the map's edges. Built a cell wider each way, as
    /// bevy_symbios_ground built it before 0.7, it stood 0.29 m off this
    /// plane 500 m out.
    #[test]
    fn the_terrain_collider_stands_on_the_drawn_ground() {
        // The shipped grid, 512 samples 2 m apart, as one plane sloping 0.3
        // along X and 0.1 along Z: the mesh's surface is the plane.
        let (n, cell) = (512, 2.0);
        let mut hm = HeightMap::new(n, n, cell);
        for z in 0..n {
            for x in 0..n {
                hm.set(x, z, (0.3 * x as f32 + 0.1 * z as f32) * cell);
            }
        }
        // Placed as `spawn_terrain_mesh` places them: the collider on the
        // entity's origin, the mesh `half` back on both axes.
        let half = (hm.width() - 1) as f32 * hm.scale() * 0.5;
        let collider = build_heightfield_collider(&hm);
        for (x, z) in [
            (0.0, 0.0),
            (250.0, 0.0),
            (-250.0, 0.0),
            (500.0, 0.0),
            (0.0, 500.0),
            (400.0, -400.0),
            (-510.0, 510.0),
        ] {
            let drawn = 0.3 * (x + half) + 0.1 * (z + half);
            let (distance, _) = collider
                .cast_ray(
                    Vec3::ZERO,
                    Quat::IDENTITY,
                    Vec3::new(x, 1000.0, z),
                    Vec3::NEG_Y,
                    5000.0,
                    true,
                )
                .expect("the collider is under the point");
            let solid = 1000.0 - distance;
            assert!(
                (solid - drawn).abs() < 0.01,
                "at ({x}, {z}) the collider stands at {solid:.3} m, the ground is drawn at {drawn:.3}"
            );
        }
    }

    /// #1904: the frame a ground lands in spawns the mesh and the collider
    /// the terrain task built, and builds neither itself - that build, run
    /// inline here, was the 0.94 s frame. The task's parts are told apart
    /// from what these heights would build by their size: a single cell
    /// against the heights' 64 x 64.
    #[test]
    fn the_landing_frame_spawns_the_ground_the_task_built() {
        use bevy::ecs::system::RunSystemOnce;

        let cell = HeightMap::new(2, 2, 128.0);
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<crate::weathered::WeatheredMaterial>>();
        world.init_resource::<Assets<SplatTerrainMaterial>>();
        world.insert_resource(FinishedHeightMap(HeightMap::new(65, 65, 2.0), None));
        world.insert_resource(PrebuiltGround(Some(GroundParts {
            mesh: GroundMesh::Loose(Box::new(build_terrain_mesh(&cell, 128.0))),
            collider: build_heightfield_collider(&cell),
            tunnels: TunnelParts::default(),
        })));
        world
            .run_system_once(spawn_terrain_mesh)
            .expect("the spawn runs");

        let (root, collider) = world
            .query_filtered::<(Entity, &Collider), With<TerrainMesh>>()
            .single(&world)
            .map(|(root, collider)| (root, collider.clone()))
            .expect("one terrain");
        let heights = collider
            .shape()
            .as_heightfield()
            .expect("a heightfield")
            .heights();
        assert_eq!(
            (heights.nrows(), heights.ncols()),
            (2, 2),
            "the landing frame built its own collider"
        );
        let child = world.get::<Children>(root).expect("the ground's mesh")[0];
        let mesh = &world.get::<Mesh3d>(child).expect("a mesh").0;
        assert_eq!(
            world
                .resource::<Assets<Mesh>>()
                .get(mesh)
                .unwrap()
                .count_vertices(),
            4,
            "the landing frame built its own mesh"
        );
        assert!(
            !world.contains_resource::<PrebuiltGround>(),
            "the task's parts outlived the frame they landed in"
        );
    }
}
