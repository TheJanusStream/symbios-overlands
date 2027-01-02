//! World compiler: turns a `RoomRecord` recipe into ECS entities.
//!
//! This plugin owns every entity spawned from the active room recipe. When
//! the owner edits the record - locally through the world editor or
//! remotely via a `RoomStateUpdate` broadcast - the compiler diffs the
//! placement list per-unit and rebuilds only the placements that changed,
//! spreading the work across frames on a wall-clock budget. Heightmap
//! swaps and placement-count changes still force a full rebuild that
//! despawns every previously-spawned `RoomEntity`; see [`compile`] for
//! the incremental + time-sliced engine in detail.
//!
//! Terrain heightmap generation stays in the [`crate::terrain`] plugin because the collider
//! must be solid before `AppState::InGame` starts; the recipe's
//! `Terrain` generator is recorded here as a no-op spawn but its `traits`
//! are still applied to the already-existing terrain mesh. Water, shapes
//! and l-systems are compiled fresh on every rebuild.
//!
//! **Determinism:** scatter placements use `ChaCha8Rng` seeded by the
//! placement's `local_seed` so every peer visiting the same DID sees the
//! same objects in the same locations. `thread_rng()` is explicitly
//! forbidden here - OS entropy would desynchronise the shared reality.
//!
//! ## Sub-module map
//!
//! * [`compile`] - the main `compile_room_record` system + its
//!   per-`GeneratorKind` dispatcher, its atmospheric sibling
//!   `apply_environment_state`, the shared `SpawnCtx`, and the scatter /
//!   biome math helpers.
//! * [`lsystem`] - L-system geometry + material caches and the spawn path.
//! * [`shape`] - CGA shape-grammar geometry + material caches and the
//!   per-terminal spawn path; the architectural sibling of [`lsystem`].
//! * [`crate::mesher`] - Primitive-generator meshes (the sixteen parametric kinds,
//!   Cuboid through Superellipsoid / Spine / Lathe / BlobGroup - see
//!   its own module docs) and the parametric mesh/collider builders
//!   shared by their spawn arm.
//! * [`portal`] - portal cube spawning. The top-face profile picture is
//!   delegated to [`image_cache::BlobImageCache`] via a `SignSource::DidPfp`
//!   request so portals coalesce with Sign generators against the same
//!   source.
//! * [`image_cache`] - source-keyed coalescing cache for image fetches,
//!   shared by Sign generators, the Portal top face, and ParticleSystem
//!   textures. Three resolver paths (URL / atproto blob / DID-pfp) feed
//!   into the same Pending/Ready state machine so a room with many panels
//!   pointing at the same source issues exactly one HTTPS round trip; the
//!   cache key includes the sampler filter so Linear panels and Nearest
//!   pixel-art particles coexist as separate GPU images.
//! * [`blob_fetch`] - shared capped HTTPS / ATProto-blob byte fetcher
//!   used by [`image_cache`] and the [`crate::interaction::audio`] cue
//!   cache, so the wasm/native split and the OOM-guarding chunk loop
//!   live in exactly one place.
//! * [`sign`] - Sign generator spawner: textured plane with the full
//!   StandardMaterial toggles, image fetched asynchronously through
//!   [`image_cache`].
//! * [`particles`] - CPU + ECS particle emitter for `ParticleSystem`:
//!   per-frame spawn / motion / age systems, optional sprite-sheet atlas
//!   animation, and avian3d collisions.
//! * [`instances`] - instance sets (#1643): each variant of a set's
//!   generator grown once, baked into merged near and voxel far forms
//!   ([`instances::bake`]), and every copy drawn from them over the frames
//!   after the compile.
//! * [`avatar_spawn`] - re-entry point that walks an avatar's `visuals`
//!   tree through the same dispatch arms with `SpawnCtx::avatar_mode = true`
//!   so room-only behaviours (RoomEntity tag, PrimMarker, per-prim
//!   colliders) are skipped.
//! * [`material`] - water volume spawn, procedural material bridge, and
//!   foliage texture task polling.
//! * [`gateway`] - Gateway zone spawning (#747): the sensor volume carrying
//!   the gateway marker at the mouth of a themed gate structure, which the
//!   picker in [`crate::ui::gateway`] watches.
//! * [`audio_resolver`] - source-keyed coalescing cache for referenced audio
//!   fetches; sister to [`image_cache`], sharing [`blob_fetch`] and the same
//!   FIFO-bounded eviction.
//! * [`spatial_audio`] - per-construct bake-and-attach: the
//!   [`crate::loading`] ambient pipeline at per-entity granularity, so a
//!   node's `audio` field plays from that node's own position.
//! * [`light`] - each lit node's light (#1921), the nearest drawn at once
//!   within WebGL2's cluster index list, faded in and out.
//! * [`voice_budget`] - the looping-voice budget (#1557): only the nearest
//!   audible construct hums and engine voices hold a player, and the rest
//!   leave the mixer until the listener comes near.
//! * [`surface_bake`] - offload-routed surface-texture bakes (#807), so wasm
//!   generates through the worker pool instead of the upstream rayon path.
//! * [`generator_cache`] - the shared per-generator cache family and the
//!   content-fingerprint helpers behind the L-system and Shape geometry /
//!   material caches.
//! * [`prim_cache`] - content-addressed primitive mesh / material dedup; the
//!   primitives' equivalent of the per-generator caches.
//! * [`grammar_diag`] - per-generator grammar compile status, so a parse or
//!   derivation failure surfaces in the editor instead of a `warn!` nobody
//!   reads.
//! * [`draw_distance`] - the player's ground-cover draw distance (#1480):
//!   small scattered copies sized once per generator and cut by distance
//!   with a zero-margin `VisibilityRange`, kept on the setting and the fog.
//! * `doors` - the parts that open for who comes near (#2174), worked by
//!   [`spin`].
//! * [`media_rebuild`] - the shown world built again when the outside-media
//!   policy switches (#1976), the player held behind the arrival gate.

pub mod asset_failure;
pub(crate) mod audio_probe;
pub mod audio_resolver;
pub mod avatar_spawn;
pub mod blade;
pub(crate) mod blob_fetch;
pub mod compile;
mod crown;
pub(crate) mod doors;
pub(crate) mod draw_distance;
pub mod far_tree;
pub mod gateway;
mod generator_cache;
pub(crate) mod grammar_budget;
pub mod grammar_diag;
pub mod image_cache;
pub mod instances;
pub mod light;
// `pub(crate)` for the render tool's `--room-census` (#810), which calls the
// pure `build_lsystem_geometry` to count spawn-time L-system expansion.
pub mod lsystem;
mod material;
pub(crate) mod media_rebuild;
pub mod particles;
pub mod portal;
pub mod prim_cache;
pub(crate) mod rooms;
mod shape;
mod sign;
pub mod spatial_audio;
pub mod spin;
mod surface_bake;
mod textures_ahead;
pub(crate) use surface_bake::PendingSurfaceBakes;
pub(crate) use textures_ahead::TexturesAhead;
pub mod voice_budget;
pub(crate) mod words;

use crate::pds::{Placement, PropMeshType, RoomRecord, ScatterBounds};
use crate::state::{AppState, LiveRoomRecord};
use crate::terrain::FinishedHeightMap;
use crate::water::{WaterMaterial, WaterSurfaces};
use avian3d::prelude::Sensor;
use bevy::asset::RenderAssetUsages;
use bevy::math::Isometry3d;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub use compile::pad::{AnchorGround, detached_reach, snapped_absolute_anchor};
pub use compile::pad::{snap_footing, snapped_ground_y};
#[cfg(test)]
pub(crate) use doors::glazes;
pub use doors::{Leaf, Pane};
pub use lsystem::{LSystemMaterialCache, LSystemMeshCache};
pub(crate) use material::rough_reflectance;
#[cfg(test)]
pub(crate) use shape::solid_of;
#[cfg(all(any(test, feature = "test-kit"), unix))]
pub use shape::spawned;
pub use shape::{ShapeMaterialCache, ShapeMeshCache};

/// Capacity (entries) of the shared procedural-[`TextureCache`].
///
/// 64 was chosen in #625 to bound the wasm heap (a 512² entry pins ~3 MiB of
/// albedo + normal + ORM pixels, so the upstream 256-entry default allowed
/// ~768 MiB) - but that was before WS1 (#909) added 8 plant generators and
/// WS3 (#911) the ground-cover tier. Measured in #915: the cache sat pinned
/// at 64 from the second re-roll on, with 350 misses against 58 hits -
/// FIFO was evicting the *seed-independent* catalogue textures (ground
/// cover, plant variants) between rooms and re-baking them every re-roll at
/// ~41 ms each. 128 holds a couple of rooms' distinct configs, so the
/// stable catalogue set survives while the genuinely per-seed entries
/// (splat, particle sprites) churn. Worst case doubles to ~384 MiB, but the
/// realistic cost is far lower: per-class bake resolutions (#356) put most
/// vegetation textures at 256² (~0.8 MiB), not 512².
///
/// [`TextureCache`]: bevy_symbios_texture::TextureCache
pub const TEXTURE_CACHE_CAPACITY: usize = 128;

/// A fresh, empty [`TextureCache`](bevy_symbios_texture::TextureCache) at the
/// shared [`TEXTURE_CACHE_CAPACITY`]. Single source for the resource the plugin
/// and the headless render tool insert at startup, and the one logout re-inserts
/// to reclaim the previous room's cached textures (#625).
pub fn fresh_texture_cache() -> bevy_symbios_texture::TextureCache {
    bevy_symbios_texture::TextureCache::memory(TEXTURE_CACHE_CAPACITY)
}

/// Register the resources + plugins the generator spawn path
/// (`avatar_spawn::spawn_avatar_visuals_subtree` / `compile::spawn_generator`)
/// reads, *minus* the room-compile systems and `AppState` gating that
/// [`WorldBuilderPlugin`] adds. The headless render tool
/// (`crates/render`) calls this to drive the real spawn path outside
/// the full game app, so its renders match what the game produces. Mirrors
/// the resource set in [`WorldBuilderPlugin::build`]; keep the two in sync.
pub fn register_headless_spawn(app: &mut App) {
    app.add_plugins(MaterialPlugin::<WaterMaterial>::default())
        // Foliage wind (#916). The render tool takes a still, so the sway
        // itself contributes nothing to a contact sheet - but the material is
        // registered here anyway because *this* is the headless path that
        // actually creates the foliage render pipeline. Without it, a broken
        // `wind.wesl` would first surface in a browser.
        .add_plugins(crate::wind::VegetationWindPlugin)
        // The world's parts (#1686): registered here for the same reason,
        // and because every part the spawn path makes is one.
        .add_plugins(crate::weathered::WeatheredMaterialPlugin)
        .add_plugins(bevy_symbios_texture::SymbiosTexturePlugin::default())
        .insert_resource(fresh_texture_cache())
        .init_resource::<LSystemMaterialCache>()
        .init_resource::<LSystemMeshCache>()
        .init_resource::<ShapeMaterialCache>()
        .init_resource::<ShapeMeshCache>()
        .init_resource::<prim_cache::PrimMeshCache>()
        .init_resource::<prim_cache::PrimMaterialCache>()
        .init_resource::<bevy_symbios_shape::cache::ShapeMeshCache>()
        .init_resource::<compile::CompiledWorld>()
        .init_resource::<compile::CompileJob>()
        .init_resource::<WaterSurfaces>()
        .init_resource::<image_cache::BlobImageCache>()
        .init_resource::<audio_resolver::BlobAudioCache>()
        .init_resource::<spatial_audio::BakedAudioCache>()
        .init_resource::<particles::ParticleQuadMesh>()
        .init_resource::<particles::ParticleAtlasMeshes>()
        // The compile executor records a `WorldCompileCompleted` event through
        // `GeneratorCaches::session_log`; init it here so this plugin stays
        // self-sufficient in tests / the render tool. `init_resource` never
        // overwrites, so the sink-backed `SessionLog` that `DiagnosticsPlugin`
        // inserts in the full app still wins.
        .init_resource::<crate::diagnostics::SessionLog>();
    // Parts turn here too (#1604), on the app's own clock rather than UTC:
    // the render tool steps that clock by hand, so a clip's frame `k` shows
    // every spinner at `k / fps` seconds on every run.
    spin::register(app, spin::SpinClock::Scene);
    // The sea's chart and its waves' time (#2161).
    crate::water::sea::register(app);
    // The world's banner (#1783), so a render shows it as the game does.
    crate::banner::register(app);
    // And the words on its signs (#2084).
    app.add_systems(Update, words::draw_words);
    // Authored lights (#1921), so a render lights the world as the game does.
    light::register(app);
    // The play pieces' looks (#1988), drawn as the game draws them.
    crate::play::looks::register(app);
}

/// Register the room-compile systems themselves - the half of
/// [`WorldBuilderPlugin`] that [`register_headless_spawn`] leaves out -
/// gated on *resources* rather than on `AppState`, for an embedder that has
/// no states: the headless render tool's `--world` mode.
///
/// What runs: [`compile::compile_room_record`] once a terrain mesh exists
/// (the same dependency the game's arm has, because `dispatch_top_level`
/// applies the record's traits to that mesh), the atmosphere patch
/// [`compile::apply_environment_state`], and the pollers that land the
/// compile's asynchronous asset work - blob images, blob audio, spatial
/// audio bakes and offloaded surface bakes. Not registered: the editor
/// visualiser, the rebuild toast, the asset-retry plumbing and the contact
/// recipes, none of which has a reader in a headless app, and the voice
/// budget ([`voice_budget`]), which would rank for a listener the tool's
/// cameras do not carry - so a construct's voice lands held back and the
/// tool stays silent.
///
/// Call it *with* [`register_headless_spawn`] (the resources) and
/// `terrain::register_headless_terrain` (the heightmap the compile waits
/// on). **Keep in step with [`WorldBuilderPlugin::build`]**: a compile
/// system added there and not here makes a world sheet quietly disagree
/// with the game. The region seen through an opening is built by it as well
/// (#2102).
pub fn register_headless_compile(app: &mut App) {
    app.init_resource::<surface_bake::PendingSurfaceBakes>()
        .init_resource::<asset_failure::AssetRetryRequests>()
        .add_systems(
            Update,
            (
                compile::compile_room_record.run_if(
                    any_with_component::<crate::terrain::TerrainMesh>
                        .and_then(resource_exists::<crate::state::LiveRoomRecord>),
                ),
                compile::apply_environment_state
                    .after(crate::drawn_environment::DrawEnvironmentSet)
                    .after(compile::compile_room_record),
                image_cache::poll_blob_image_tasks,
                audio_resolver::poll_blob_audio_tasks,
                spatial_audio::poll_spatial_audio_tasks,
                surface_bake::poll_surface_bakes,
            ),
        );
    // A `--world` render culls ground cover as a default-settings visitor's
    // game does (#1480): the tool's `LocalSettings` are the defaults.
    draw_distance::register(app);
    // Far trees (#2090), drawn as the game draws them.
    far_tree::register(app);
    // Instance sets (#1643), drawn as the game draws them.
    instances::register(app);
}

/// Marks an in-scene portal cube and carries the destination coordinates the
/// interaction system reads when the local player's sensor-collision set
/// touches it.
#[derive(Component, Clone)]
pub struct PortalMarker {
    pub target_did: String,
    pub target_pos: Vec3,
}

/// Marks a gateway interaction zone (#747). Carries no destination - the
/// player-side interaction system opens the destination picker, which
/// lists the *current room owner's* mutual follows at interaction time
/// (see [`crate::social::MutualsCache`]).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct GatewayMarker {
    /// The pane as authored (m): its width, height and thickness.
    pub size: Vec3,
}

/// Marker attached to every entity spawned from the active `RoomRecord`.
/// Despawning all of these is how the compiler applies a record update
/// without double-spawning anything.
#[derive(Component)]
pub struct RoomEntity;

/// Index of the `RoomRecord` placement whose compile pass spawned this
/// entity. The incremental compiler's unit teardown despawns by a flat
/// sweep over this marker - NOT by anchor-recursive despawn alone -
/// because entities can leave their anchor's hierarchy after spawning:
/// the 3D gizmo detaches a dragged prim from its parent
/// (`GizmoDetachedPrim`) and the detachment outlives the drag. Before
/// this marker existed, rebuilding a gizmo-edited placement left the
/// detached subtree behind as a duplicate (most visibly: a second
/// water plane after dragging the water layer's Y).
///
/// Avatar-mode spawns carry [`PlacementUnit::NONE`] - no placement owns
/// them, and only the full-pass `RoomEntity` sweep (which ignores this
/// marker) or their own lifecycle retires them.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacementUnit(pub usize);

impl PlacementUnit {
    /// Sentinel for spawns outside the placement system. Shares the
    /// value of [`WaterPlane::NO_OWNER`](crate::water::WaterPlane::NO_OWNER)
    /// - both mean "no placement index will ever match this".
    pub const NONE: usize = crate::water::WaterPlane::NO_OWNER;
}

/// Present once `compile_room_record` has completed at least one pass
/// for the active session. The loading gate
/// ([`crate::loading::check_loading_complete`]) waits on this, so the
/// all-green checklist can't hand over to `InGame` while the world is
/// still an empty heightfield - on wasm the first compile is the
/// longest single-frame stall of the whole boot, and it belongs behind
/// the loading screen. Removed by `ui::logout::cleanup_on_logout` so the
/// next login waits again.
#[derive(Resource)]
pub struct WorldCompiled;

/// How many times the room compile has planned a rebuild of the shown
/// world, in part or whole (#1988): the first build, every edit that
/// changed a placement's fingerprint, a removal, a new heightmap, a media
/// rebuild. Bumped by the compile's planner when its plan builds or tears
/// down anything; an edit that rebuilds nothing (an environment tweak) does
/// not count.
///
/// The play kit's signal that the world was built again: a course run ends
/// without a time and the hunts reset on a new count. A count rather than a
/// change tick, because `LiveRoomRecord` is stamped by any `deref_mut`, and
/// a marker re-inserted at the end of every job would also stamp on a job
/// that rebuilt nothing.
///
/// Session-scoped (`ui::logout::session_scoped_resources!`); the planner
/// makes it again on its next count.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldRebuilds(u64);

impl WorldRebuilds {
    /// The count so far.
    pub fn count(&self) -> u64 {
        self.0
    }

    /// One more rebuild planned.
    pub(crate) fn bump(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

/// The placement the World Editor has in focus, or `None` (#1297 step 4).
///
/// `Some(idx)` means all of: the World Editor window is open, this is the
/// owner's own room, the Placements tab is showing, and row `idx` is the
/// selected anchor. [`draw_placement_visualizers`] outlines that placement
/// and reads nothing else - it used to read the editor's whole state and
/// the toolbar's access gate itself, which pointed the dependency arrow
/// from the world pipeline into the egui layer. One `Option<usize>` is
/// what it ever read, so one `Option<usize>` is what crosses now: the
/// [`crate::player::RigHold`] shape of #1158.
///
/// Mirrored once per frame in `PreUpdate` by
/// [`crate::ui::room::mirror_placement_focus`], the only writer, guarded
/// (#879) so the resource is not marked changed every frame. Absent editor
/// state or an absent access gate (before login, the headless render tool)
/// reads as `None`. The overlay therefore draws the PREVIOUS frame's panel
/// state - the mirror runs before the egui pass that changes it, exactly
/// as `RigHold` does - which is acceptable for an outline that trails a
/// list click by one frame.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacementFocus {
    /// Index into `RoomRecord::placements` of the focused row.
    pub selected: Option<usize>,
}

/// A world rebuild the owner asked for and is waiting on (#1249 f270).
///
/// Re-roll is the headline creative gesture of a seeded world and it was the
/// app's worst feedback desert: `build_room` runs the whole nine-deriver
/// procedural pipeline synchronously inside the egui frame - a hard
/// main-thread stall, worse on wasm, which is single-threaded - and the record
/// swap then triggers a flat despawn and a sliced respawn of the entire room.
/// Nothing on that path wrote a toast, set a status line or showed a spinner,
/// so the only available interpretation of the world blinking out and
/// reassembling was "something crashed".
///
/// Inserted by the editor on the click, consumed by
/// [`announce_world_rebuilt`] when the compile that follows completes.
#[derive(Resource)]
pub struct RebuildAnnounce {
    /// What the owner asked for, in their words - the second toast repeats
    /// it so a new world and a Load-from-PDS do not read identically.
    pub what: String,
    /// `Time::elapsed_secs_f64` at the click, so a rebuild that never
    /// completes cannot leave a marker that fires on somebody else's
    /// compile an hour later.
    pub since_secs: f64,
}

/// How long a [`RebuildAnnounce`] waits for its compile before giving up on
/// saying anything. Generously past the worst observed rebuild; the point is
/// only that the marker cannot outlive the gesture it belongs to.
const REBUILD_ANNOUNCE_DEADLINE_SECS: f64 = 120.0;

/// Say that the rebuild the owner asked for has finished (#1249 f270).
///
/// `WorldCompiled` is (re)inserted at the end of every compile job - and on
/// an edit that turns out to need no rebuild at all - so the marker is what
/// scopes the toast to the gesture that asked for one.
pub fn announce_world_rebuilt(
    mut commands: Commands,
    announce: Option<Res<RebuildAnnounce>>,
    compiled: Option<Res<WorldCompiled>>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
) {
    let Some(announce) = announce else {
        return;
    };
    let now = time.elapsed_secs_f64();
    if now - announce.since_secs > REBUILD_ANNOUNCE_DEADLINE_SECS {
        commands.remove_resource::<RebuildAnnounce>();
        return;
    }
    if compiled.is_some_and(|c| c.is_changed()) {
        toasts.success(format!("{} - your world is ready.", announce.what), now);
        commands.remove_resource::<RebuildAnnounce>();
    }
}

/// The last compile hit [`compile::MAX_ROOM_ENTITIES`] and abandoned the
/// rest of its placement queue (#1211). Inserted at job completion when
/// that happened, removed by a completion that did not, and swept on
/// logout. Until this existed the only report was one `warn!` in the
/// console: the completion event and the info line read like a success,
/// and the owner concluded they had deleted their own buildings.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct WorldCompileTruncated {
    /// Placements never built - the tail of the list, in index order.
    pub skipped_placements: u32,
    /// The first placement index that was not built.
    pub first_skipped_index: Option<usize>,
    /// The one-shot toast has fired for this compile
    /// (`ui::room::announce_compile_truncation`).
    pub announced: bool,
}

/// One-frame delay latch for the first compile of a `Loading` pass
/// (#849). [`arm_world_compile`] inserts this the frame the compile's
/// dependencies (room record + terrain mesh) are satisfied; the compile
/// itself is gated on it, so the loading screen gets one full rendered
/// frame to present its "Building world - may pause" row *before* the
/// first compile slice can stall the main thread (multi-second on
/// wasm). Irrelevant once `InGame` (the compile condition ORs the state
/// in); removed by `ui::logout::cleanup_on_logout` so the next login delays
/// again.
#[derive(Resource)]
pub struct WorldCompileArmed;

/// Insert [`WorldCompileArmed`] one frame ahead of the first compile -
/// see the latch's docs. Runs only during `AppState::Loading`.
fn arm_world_compile(
    mut commands: Commands,
    armed: Option<Res<WorldCompileArmed>>,
    record: Option<Res<crate::state::LiveRoomRecord>>,
    terrain: Query<(), With<crate::terrain::TerrainMesh>>,
) {
    if armed.is_none() && record.is_some() && !terrain.is_empty() {
        commands.insert_resource(WorldCompileArmed);
    }
}

/// Whether a journey's region may be built: its own ground is here (#2100).
///
/// The record changes hands before the ground does. A compile begun in
/// between built the new region on nothing - a second and more of it in a
/// browser, behind the curtain - and was thrown away whole the moment the
/// ground landed, since every height is read from it. True for everything
/// that is not a journey: an edit's compile waits for no terrain, as ever.
///
/// Where no ground has come and none is being built for
/// [`GROUND_NEVER_CAME_SECS`], the region is built on what there is: a
/// journey has an end whatever went wrong on the way.
#[allow(clippy::too_many_arguments)] // Bevy condition: each arg is a distinct resource.
fn the_ground_has_come(
    traveling: Option<Res<crate::state::TravelingTo>>,
    record: Option<Res<crate::state::LiveRoomRecord>>,
    ground: Option<Res<crate::terrain::FinishedHeightMap>>,
    source: Option<Res<crate::terrain::HeightMapSource>>,
    task: Option<Res<crate::terrain::TerrainTask>>,
    fetched: Option<Res<crate::terrain::geo::GeoTerrainJob>>,
    clock: Option<Res<Time<Real>>>,
    mut idle_since: Local<Option<f64>>,
) -> bool {
    if !traveling.is_some_and(|t| t.phase == crate::state::TravelPhase::Building) {
        return true;
    }
    let Some(record) = record else {
        return true;
    };
    let come =
        ground.is_some() && crate::terrain::heightmap_is_current(&record.0, source.as_deref());
    if come || task.is_some() || fetched.is_some() {
        *idle_since = None;
        return come;
    }
    let now = clock.map_or(0.0, |clock| clock.elapsed_secs_f64());
    let waited = now - *idle_since.get_or_insert(now);
    if waited < GROUND_NEVER_CAME_SECS {
        return false;
    }
    warn_once!("no ground came for this world - building it on the one that stands");
    true
}

/// How long nobody may be building the ground a journey waits for. A healthy
/// one is begun the frame after the swap.
const GROUND_NEVER_CAME_SECS: f64 = 10.0;

/// Tags the root entity of a `Placement::Absolute` with its index into the
/// live `RoomRecord::placements` vec. `editor_gizmo` reads this to map a
/// selected-in-UI placement to its 3D entity and to commit the gizmo's
/// final Transform back into the record when the user releases the mouse.
#[derive(Component)]
pub struct PlacementMarker(pub usize);

/// Marks a mesh entity carrying one material group of a primitive (#959),
/// with the face each of its triangles belongs to.
///
/// A prim with no per-face overrides renders as a single entity that carries
/// this alongside its `Mesh3d`; a split one puts it on each render child.
/// Either way a raycast hit resolves to a face by looking its
/// `triangle_index` up in [`faces`](Self::faces) - the click-to-pick path
/// (#961). The table is shared, so every instance of a scattered prop points
/// at one allocation.
#[derive(Component, Clone)]
pub struct PrimFaceGroup {
    pub faces: std::sync::Arc<crate::mesher::FaceTable>,
}

/// Tags every entity spawned from a node inside a named [`crate::pds::Generator`]
/// blueprint. Carries the generator's name plus the child-index chain from
/// the blueprint root so `editor_gizmo` can (a) find every live instance
/// matching a UI-selected node and (b) resolve the dragged Transform back
/// to its slot in the recipe. The path for the blueprint root is an empty
/// `Vec`; each descendant appends its child index at each depth.
#[derive(Component, Clone)]
pub struct PrimMarker {
    pub generator_ref: String,
    pub path: Vec<usize>,
}

/// Avatar-side counterpart to [`PrimMarker`], attached only to nodes
/// spawned for the **local** player's avatar `visuals` tree. Carries the
/// child-index chain from the visuals root so `editor_gizmo` can map an
/// avatar-editor row selection back to a live entity and write the
/// dragged Transform back into `LiveAvatarRecord.0.visuals`.
///
/// Remote peers' avatar visuals deliberately omit this marker - their
/// pose is replicated from the network and is not editable locally - so a
/// query for `&AvatarVisualPrim` is implicitly scoped to the local
/// avatar without a separate `LocalPlayer` filter.
#[derive(Component, Clone)]
pub struct AvatarVisualPrim {
    pub path: Vec<usize>,
}

/// Marker on every node of one of the LOCAL player's worn props (#1098):
/// the attachment record it belongs to and the path into that record's
/// item tree - the worn-item twin of [`AvatarVisualPrim`], so a part of a
/// worn item can be tree-selected, scene-picked and gizmo-dragged exactly
/// like a part of a region asset. Peers' outfits omit it (their records
/// are not editable here), so a query for it is implicitly local-scoped.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct AttachmentPrim {
    /// The attachment record's key.
    pub rkey: String,
    /// Child-index chain into the record's `item` tree; empty = the root.
    pub path: Vec<usize>,
}

/// Marker on the single **root** entity of an avatar's spawned visuals tree
/// (the one direct chassis child the whole generator tree hangs from) -
/// local and remote alike. Carries the root's authored local transform so
/// the cosmetic gait-animation layer (`player::gait`) can compose bounce /
/// sway offsets on top of it each frame without accumulating drift, and so
/// an editor rebuild (which respawns the root with a fresh marker) resets
/// cleanly.
#[derive(Component, Clone)]
pub struct AvatarVisualRoot {
    pub base_translation: Vec3,
    pub base_rotation: Quat,
}

pub struct WorldBuilderPlugin;

impl Plugin for WorldBuilderPlugin {
    fn build(&self, app: &mut App) {
        crate::water::sea::register(app);
        app.add_plugins(MaterialPlugin::<WaterMaterial>::default())
            // Content-fingerprinted procedural-texture dedup, consulted by
            // `build_procedural_material` before dispatching a bake and
            // populated by the upstream `patch_material_textures` (for the
            // parts' weathered material, #1686)
            // system (which takes it as an optional resource - inserting it
            // here is what switches caching on). Survives room *changes* by
            // design (keys are pure content hashes, so a revisited room re-uses
            // its textures), but is re-inserted fresh on logout so one user's
            // textures don't outlive their session (#625). See
            // [`TEXTURE_CACHE_CAPACITY`] for the sizing rationale.
            .insert_resource(fresh_texture_cache())
            // In-flight offloaded surface bakes (#807) - wasm's replacement
            // for the upstream texture task pool; empty on native.
            .init_resource::<surface_bake::PendingSurfaceBakes>()
            .init_resource::<LSystemMaterialCache>()
            .init_resource::<LSystemMeshCache>()
            .init_resource::<ShapeMaterialCache>()
            .init_resource::<ShapeMeshCache>()
            .init_resource::<prim_cache::PrimMeshCache>()
            .init_resource::<prim_cache::PrimMaterialCache>()
            .init_resource::<bevy_symbios_shape::cache::ShapeMeshCache>()
            .init_resource::<compile::CompiledWorld>()
            .init_resource::<compile::CompileJob>()
            .init_resource::<compile::ReplanRequest>()
            .init_resource::<media_rebuild::MediaRebuildState>()
            .init_resource::<WaterSurfaces>()
            .init_resource::<image_cache::BlobImageCache>()
            .init_resource::<audio_resolver::BlobAudioCache>()
            .init_resource::<asset_failure::AssetRetryRequests>()
            .init_resource::<PlacementFocus>()
            .init_resource::<spatial_audio::BakedAudioCache>()
            .init_resource::<particles::ParticleQuadMesh>()
            .init_resource::<particles::ParticleAtlasMeshes>()
            // `not(Login)` rather than `in_state(InGame)`: the room
            // compile is by far the longest single-frame stall on the
            // wasm build (every entity + collider + L-system / shape
            // derivation lands synchronously on the main thread), so it
            // now runs during `Loading` - behind the loading screen -
            // and the gate waits on [`WorldCompiled`] before unveiling
            // the world. The compile additionally waits for a terrain
            // mesh entity: `dispatch_top_level` applies the record's
            // traits to it, and during Loading the mesh only spawns a
            // frame after `FinishedHeightMap` lands - compiling inside
            // that gap would silently skip the terrain traits.
            .add_systems(
                Update,
                arm_world_compile.run_if(in_state(AppState::Loading)),
            )
            .add_systems(
                Update,
                (
                    // The `WorldCompileArmed` OR keeps the first Loading
                    // compile one rendered frame behind its dependencies
                    // (#849) without gating in-game rebuilds.
                    compile::compile_room_record.run_if(
                        any_with_component::<crate::terrain::TerrainMesh>
                            .and_then(
                                in_state(AppState::InGame)
                                    .or_else(resource_exists::<WorldCompileArmed>)
                                    // The attract demo world (#897) compiles
                                    // directly: there is no loading screen in
                                    // `Login` for the one-frame arm delay to
                                    // protect.
                                    .or_else(resource_exists::<crate::attract::AttractScene>),
                            )
                            .and_then(the_ground_has_come),
                    ),
                    compile::apply_environment_state
                        .after(crate::drawn_environment::DrawEnvironmentSet)
                        .after(compile::compile_room_record),
                    compile::apply_contact_recipes,
                    image_cache::poll_blob_image_tasks,
                    // Say when a new world has finished rebuilding
                    // (#1249 f270).
                    announce_world_rebuilt,
                    // The editor's "Retry now" (#1247): drops a settled
                    // failure so the next request re-attempts it.
                    asset_failure::apply_asset_retries,
                    spatial_audio::poll_spatial_audio_tasks,
                    // Offloaded surface bakes (#807) - populated only on wasm
                    // (native dispatches through the upstream patch system);
                    // an empty-map no-op everywhere else.
                    surface_bake::poll_surface_bakes,
                    draw_placement_visualizers,
                )
                    // Historically `not(Login)`; widened so the attract
                    // backdrop's demo world (#897) compiles and polls its
                    // asset fetches on the login screen.
                    .run_if(crate::attract::world_pipeline_active),
            )
            // The viewer's external-asset preference (#1248 f298), published
            // where the request path can read it. In `PreUpdate` and in every
            // state (#1967), so every request this frame - the room compile,
            // the loading gate's ambient bed, a sign's image - reads the
            // policy as it stands this frame. Unordered in `Update`, a guest's
            // first frames read the stamp the login screen left, which is the
            // account setting's "on".
            .add_systems(PreUpdate, asset_failure::stamp_asset_policy)
            // The shown world built again when that policy switches (#1976).
            // Before the compile, so the gate's `WorldCompiled` is taken down
            // before a compile finishing this frame could put it back.
            .add_systems(
                Update,
                media_rebuild::rebuild_on_media_policy_change
                    .before(compile::compile_room_record)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                OnExit(AppState::InGame),
                media_rebuild::forget_built_media_policy,
            )
            // Audio-reference resolver poll runs in Loading too - the
            // loading gate's ambient-bake path dispatches Referenced
            // fetches before InGame is entered, and the gate would
            // hang if the resolver wasn't polling yet.
            .add_systems(Update, audio_resolver::poll_blob_audio_tasks)
            .add_systems(
                Update,
                (
                    particles::update_emitter_motion,
                    particles::tick_emitter_spawn,
                    particles::tick_particles,
                )
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            );
        // A world-space particle draws on its emitter's layers (#1748).
        particles::register_layer_follow(app);
        // The player's ground-cover draw distance (#1480), kept on every
        // scattered small copy the compile stamps.
        draw_distance::register(app);
        // Grown things seen from far off, drawn as pictures (#2090).
        far_tree::register(app);
        // Instance sets' copies, drawn merged after the compile (#1643).
        instances::register(app);
        // The looping-voice budget (#1557): every construct voice the pollers
        // above attach arrives held back, and only this gives it a player.
        voice_budget::register(app);
        // Parts that turn (#1604), on the wall clock: every client shows a
        // windmill's sails at the same angle. Not state-gated - the attract
        // backdrop and the avatar previews turn their parts as well.
        spin::register(app, spin::SpinClock::utc());
        // The world's banner (#1783), drawn for every sign that shows it.
        crate::banner::register(app);
        // The words on signs (#2084), a picture a frame.
        app.add_systems(Update, words::draw_words);
        // Authored lights (#1921): the nearest drawn, faded in and out.
        light::register(app);
        // The play pieces' looks (#1988): their shared assets, and the
        // tokens' turn and bob.
        crate::play::looks::register(app);
        // Those who live here (#2160).
        crate::life::register(app);
    }
}

fn create_foliage_card(width: f32, height: f32) -> Mesh {
    let positions: Vec<[f32; 3]> = vec![
        [-width / 2.0, 0.0, 0.0],
        [width / 2.0, 0.0, 0.0],
        [width / 2.0, height, 0.0],
        [-width / 2.0, height, 0.0],
    ];
    let normals: Vec<[f32; 3]> = vec![[0.0, 0.0, 1.0]; 4];
    let uvs: Vec<[f32; 2]> = vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let indices = Indices::U32(vec![0, 1, 2, 0, 2, 3]);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(indices);
    crate::mesher::tangents::generate(&mut mesh);
    mesh
}

/// Raw mesh geometry for one [`PropMeshType`] - the primitive an L-system prop
/// (leaf / fruit / cone / …) renders as. Foliage variants (Leaf, Twig) are
/// billboard cards whose UV layout matches the upstream `bevy_symbios_texture`
/// card convention (V=1 at the base).
///
/// Pure (no `Assets<Mesh>`), so `build_lsystem_geometry` can bake each prop's
/// mesh directly into its material bucket at geometry-build time (#812) - one
/// tree drops from ~1,500 prop entities to a handful of merged mesh buckets,
/// killing the per-frame `BinnedRenderPhase` churn that ratcheted wasm memory
/// (#811). The geometry is identical to what the old per-prop child entities
/// carried, so renders are unchanged.
pub(crate) fn prop_mesh_geometry(kind: PropMeshType) -> Mesh {
    match kind {
        // `Unknown` is a prop shape from a newer engine (#1119); it renders
        // as the leaf card an unmapped slot already falls back to, so a
        // forest built by a newer client still reads as a forest here.
        PropMeshType::Leaf | PropMeshType::Unknown => create_foliage_card(0.5, 0.8),
        PropMeshType::Twig => create_foliage_card(0.7, 1.0),
        PropMeshType::Sphere => Sphere::new(0.2).mesh().ico(2).unwrap(),
        PropMeshType::Cone => Cone::new(0.15, 0.4).mesh().resolution(8).into(),
        PropMeshType::Cylinder => Cylinder::new(0.1, 0.5).mesh().resolution(8).into(),
        PropMeshType::Cube => Cuboid::new(0.3, 0.3, 0.3).into(),
        PropMeshType::Blade => blade::mesh(),
    }
}

/// An empty triangle-list mesh carrying exactly the attribute set the turtle
/// mesher writes on every branch bucket (`POSITION`/`NORMAL`/`COLOR`/`UV_0`,
/// U32 indices). Seeds a per-material bucket for props whose material id has no
/// branch geometry, so [`Mesh::merge`] - which requires the source to cover
/// every destination attribute - accepts the baked prop meshes (#812).
pub(crate) fn empty_bucket_mesh() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, Vec::<[f32; 3]>::new());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, Vec::<[f32; 3]>::new());
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, Vec::<[f32; 4]>::new());
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, Vec::<[f32; 2]>::new());
    mesh.insert_indices(Indices::U32(Vec::new()));
    mesh
}

/// Applies the record's `traits` entries for `generator_ref` to `entity`
/// - currently just the `sensor` trait, which inserts a `Sensor` component.
fn apply_traits(commands: &mut Commands, entity: Entity, record: &RoomRecord, generator_ref: &str) {
    let Some(traits) = record.traits.get(generator_ref) else {
        return;
    };
    for t in traits {
        if t == "sensor" {
            commands.entity(entity).insert(Sensor);
        }
    }
}

/// Remove every component that `apply_traits` could have attached. Used on
/// long-lived entities (e.g. the terrain mesh) that survive a room rebuild
/// so a trait deletion actually lands on the live entity instead of
/// leaving the old component stuck in place.
fn reset_traits(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).remove::<Sensor>();
}

/// The turn of a rect scatter's outline: laid flat (the rect's Y onto +Z),
/// then turned as the sampler lays the rect out (#1512).
fn rect_outline_turn(rotation: f32) -> Quat {
    compile::scatter::rect_turn(rotation) * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
}

/// Outline the focused placement (#1297 step 4): a sphere for an Absolute
/// anchor, a flat circle or rectangle for a Scatter's bounds, the cell
/// grid for a Grid.
///
/// Reads only [`PlacementFocus`], which already folds in the gate the
/// gizmo and its highlight use (#1237 f142): the World Editor open, on
/// the owner's own room, on the Placements tab. This overlay once had
/// NEITHER an ownership nor a panel gate - a visitor who travelled with a
/// placement selected arrived in a stranger's overland to find a glowing
/// green circle floating over their terrain, indexed into the
/// newly-arrived room's placements - and the mirror is where that gate
/// lives now.
fn draw_placement_visualizers(
    mut gizmos: Gizmos<crate::editor_gizmo::EditorOverlayGizmos>,
    focus: Res<PlacementFocus>,
    record: Option<Res<LiveRoomRecord>>,
    heightmap: Option<Res<FinishedHeightMap>>,
    // The room's water a seeded anchor is walked against, and the ground and
    // the terrain water layers it was found from: found again only when
    // they change, a lake being a flood of the ground (#1727). The ground by
    // its last change, which this system sees however long it went unrun.
    mut water: Local<(
        Option<bevy::ecs::change_detection::Tick>,
        Vec<Transform>,
        crate::water::bodies::RoomWater,
    )>,
) {
    let Some(idx) = focus.selected else {
        return;
    };
    let Some(record) = record else {
        return;
    };
    let record = &record.0;
    let Some(placement) = record.placements.get(idx) else {
        return;
    };

    // Resolve through the shared readers so each outline sits where the
    // compile will actually put the anchor (#1008/#1011) - for an
    // Absolute placement, through `snapped_absolute_anchor` below.
    let footing = snap_footing(placement);
    let get_y = |x: f32, z: f32| -> f32 {
        heightmap
            .as_deref()
            .map(|hm| snapped_ground_y(&hm.0, x, z, footing))
            .unwrap_or(0.0)
    };

    let color = Color::srgb(0.0, 1.0, 0.5);

    match placement {
        Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain,
            avoid_water,
            avoid_water_clearance,
            size,
            ..
        } => {
            let mut pos = Vec3::from_array(transform.translation.0);
            // A seeded jetty, unsnapped, meets the shore (#1782).
            let jetty = !*snap_to_terrain && generator_ref == crate::seeded::names::JETTY;
            if (*snap_to_terrain || jetty)
                && let Some(hm) = heightmap.as_deref()
            {
                // Match the compile executor's Absolute semantics: the
                // authored Y is an OFFSET from the terrain height, not
                // replaced by it - a preview that drops the offset shows
                // the gizmo at the wrong altitude (#700) - and a seeded
                // placement is first walked off water and steep ground,
                // so the sphere marks the building, not the spot its
                // record names (#1399).
                let layers = crate::pds::room::water::terrain_layers(record);
                let ground = heightmap.as_ref().map(|h| h.last_changed());
                if water.0 != ground || water.1 != layers {
                    water.2 = crate::water::bodies::RoomWater::from_layers(&layers, Some(hm));
                    (water.0, water.1) = (ground, layers);
                }
                let ground = AnchorGround::new(hm, &water.2);
                if jetty {
                    // Where the compile draws it; where its record puts it
                    // when the ground takes it nowhere (#1782).
                    let tracks = crate::pds::find_terrain_config(record)
                        .map_or(&[][..], |t| &t.paths.tracks);
                    if let compile::pad::PlaceStand::At(at) = compile::pad::place_stands(
                        &ground,
                        generator_ref,
                        transform,
                        *snap_to_terrain,
                        *avoid_water,
                        avoid_water_clearance.0 * size.0,
                        tracks,
                    ) {
                        pos = at;
                    }
                } else {
                    pos = snapped_absolute_anchor(
                        &ground,
                        generator_ref,
                        transform,
                        *avoid_water,
                        avoid_water_clearance.0 * size.0,
                    );
                }
            }
            gizmos.sphere(pos, 1.0, color);
        }
        Placement::Scatter {
            bounds,
            snap_to_terrain,
            ..
        } => match bounds {
            ScatterBounds::Circle { center, radius } => {
                let mut pos = Vec3::new(center.0[0], 0.0, center.0[1]);
                if *snap_to_terrain {
                    pos.y = get_y(pos.x, pos.z);
                }
                let iso = Isometry3d::new(pos, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
                gizmos.circle(iso, radius.0, color);
            }
            ScatterBounds::Rect {
                center,
                extents,
                rotation,
            } => {
                let mut pos = Vec3::new(center.0[0], 0.0, center.0[1]);
                if *snap_to_terrain {
                    pos.y = get_y(pos.x, pos.z);
                }
                let size = Vec2::new(extents.0[0] * 2.0, extents.0[1] * 2.0);
                gizmos.rect(
                    Isometry3d::new(pos, rect_outline_turn(rotation.0)),
                    size,
                    color,
                );
            }
        },
        Placement::Grid {
            transform,
            counts,
            gaps,
            snap_to_terrain,
            ..
        } => {
            let mut pos = Vec3::from_array(transform.translation.0);
            if *snap_to_terrain {
                pos.y = get_y(pos.x, pos.z);
            }
            let rot = Transform::from(transform).rotation;
            let w = ((counts[0] as f32) - 1.0).max(0.0) * gaps.0[0];
            let h = ((counts[1] as f32) - 1.0).max(0.0) * gaps.0[1];
            let d = ((counts[2] as f32) - 1.0).max(0.0) * gaps.0[2];

            // Draw 3 intersecting planes as an elegant bounding volume visualization
            let iso = Isometry3d::new(pos, rot);
            gizmos.rect(iso, Vec2::new(w + 1.0, d + 1.0), color);
            gizmos.rect(
                Isometry3d::new(
                    pos,
                    rot * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                ),
                Vec2::new(w + 1.0, h + 1.0),
                color,
            );
            gizmos.rect(
                Isometry3d::new(
                    pos,
                    rot * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                ),
                Vec2::new(d + 1.0, h + 1.0),
                color,
            );
        }
        // An instance set (#1643): its anchor, and each copy where the
        // spawner stands it, a ring with a stroke along its front - copies
        // are drawn merged, so the editor cannot pick them yet (#1644).
        Placement::Instances {
            generator_ref,
            transform,
            snap_to_terrain,
            variants,
            copies,
            ..
        } => {
            let anchor = Transform::from(transform).with_scale(Vec3::ONE);
            let mut at = anchor.translation;
            if *snap_to_terrain {
                at.y = get_y(at.x, at.z);
            }
            gizmos.sphere(at, 1.0, color);
            let flat = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
            for copy in copies.iter().take(MAX_COPIES_MARKED) {
                let [x, y, z] = copy.position();
                let mut pos = anchor.translation + anchor.rotation * Vec3::new(x, y, z);
                if *snap_to_terrain {
                    // On the ground the spawner stands it on: a seeded
                    // hamlet's house on the highest within its reach (#1797).
                    let variant = usize::try_from(copy.variant)
                        .ok()
                        .and_then(|variant| variants.get(variant));
                    let footing = compile::pad::copy_footing(generator_ref, variant, copy);
                    let ground = heightmap
                        .as_deref()
                        .map_or(0.0, |hm| snapped_ground_y(&hm.0, pos.x, pos.z, footing));
                    pos.y = ground + y;
                }
                let front = anchor.rotation * copy.rotation() * Vec3::NEG_Z;
                gizmos.circle(Isometry3d::new(pos, flat), 0.6, color);
                gizmos.line(pos, pos + front * 1.2, color);
            }
        }
        _ => {}
    }
}

/// The most copies of an instance set the editor marks: past it the ring
/// per copy costs more than it tells.
const MAX_COPIES_MARKED: usize = 4_096;

#[cfg(test)]
mod journey_ground_tests {
    use super::*;
    use crate::state::{LiveRoomRecord, TravelPhase, TravelingTo};
    use crate::terrain::{FinishedHeightMap, HeightMapSource};

    /// #2100: on a journey the region is built once its own ground is here,
    /// not on the ground left behind nor on none; anything that is no journey
    /// waits for no ground.
    #[test]
    fn a_journeys_region_waits_for_its_own_ground() {
        let mut world = World::new();
        let may = |world: &mut World| {
            world
                .run_system_cached(the_ground_has_come)
                .expect("the condition runs")
        };
        let record = crate::worlds::build_room_for_did("did:plc:bob");
        let own = crate::terrain::terrain_source_key(&record);
        world.insert_resource(LiveRoomRecord(record));
        assert!(may(&mut world), "an edit waits for nothing");
        world.insert_resource(TravelingTo {
            target_did: "did:plc:bob".into(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Building,
        });
        assert!(!may(&mut world), "built on no ground");
        let flat = bevy_symbios_ground::HeightMap::new(3, 3, 2.0);
        world.insert_resource(FinishedHeightMap(flat, None));
        world.insert_resource(HeightMapSource(Some("the one left".into())));
        assert!(!may(&mut world), "built on the ground left behind");
        world.insert_resource(HeightMapSource(own));
        assert!(may(&mut world));
        world.resource_mut::<TravelingTo>().phase = TravelPhase::Fetching;
        world.insert_resource(HeightMapSource(None));
        assert!(may(&mut world), "still in the region one leaves");
    }

    /// A journey has an end whatever happens (#2100): where nobody builds
    /// the ground it waits for, the world is built on the one that stands.
    #[test]
    fn a_ground_nobody_builds_is_not_waited_for_for_ever() {
        let mut world = World::new();
        let mut clock = Time::<Real>::default();
        clock.advance_by(std::time::Duration::from_secs(1));
        world.insert_resource(clock);
        world.insert_resource(LiveRoomRecord(crate::worlds::build_room_for_did(
            "did:plc:bob",
        )));
        world.insert_resource(TravelingTo {
            target_did: "did:plc:bob".into(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Building,
        });
        let mut after = |secs: f32| {
            world
                .resource_mut::<Time<Real>>()
                .advance_by(std::time::Duration::from_secs_f32(secs));
            world
                .run_system_cached(the_ground_has_come)
                .expect("the condition runs")
        };
        assert!(!after(0.0));
        assert!(!after(GROUND_NEVER_CAME_SECS as f32 - 1.0));
        assert!(after(2.0));
    }
}

#[cfg(test)]
mod rect_outline_tests {
    use super::*;

    /// #1512: a turned rect scatter's outline has its corners where the
    /// sampler puts the rect's corners. It was drawn turned the other way,
    /// mirrored from where the copies stand.
    #[test]
    fn a_turned_rect_outline_stands_where_its_copies_do() {
        let (center, extents) = ([12.0, -8.0], [32.0, 16.0]);
        for rotation in [0.3_f32, 0.9, 2.2, -1.1] {
            let outline = Isometry3d::new(
                Vec3::new(center[0], 0.0, center[1]),
                rect_outline_turn(rotation),
            );
            for (sx, sz) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                let (lx, lz) = (sx * extents[0], sz * extents[1]);
                // `gizmos.rect` draws a corner at `isometry * (x, y, 0)`.
                let drawn = outline * Vec3::new(lx, lz, 0.0);
                let (x, z) = compile::scatter::rect_point(center, rotation, lx, lz);
                assert!(
                    (drawn - Vec3::new(x, 0.0, z)).length() < 1e-3,
                    "turned {rotation}: corner ({lx}, {lz}) drawn at {drawn}, sampled at ({x}, {z})"
                );
            }
        }
    }
}
