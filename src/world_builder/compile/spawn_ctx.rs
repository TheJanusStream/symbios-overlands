//! Per-pass [`SpawnCtx`], the bundled [`GeneratorCaches`] system param,
//! the spawn-budget cap, and the shared `Transform` builder.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_symbios::materials::MaterialPalette;
use bevy_symbios_shape::cache::ShapeMeshCache as UpstreamShapeMeshCache;
use bevy_symbios_texture::TextureCache;
use std::collections::HashSet;

use crate::pds::{RoomRecord, TransformData};
use crate::state::CurrentRoomDid;
use crate::terrain::{FinishedHeightMap, OutgoingTerrain, TerrainMesh};
use crate::water::{WaterMaterial, WaterSurfaces};

use super::super::audio_resolver::BlobAudioCache;
use super::super::draw_distance::{CopyRecorder, DrawDistanceCuts};
use super::super::grammar_budget::{Account, Reduced};
use super::super::grammar_diag::GrammarStatus;
use super::super::image_cache::BlobImageCache;
use super::super::lsystem::{LSystemMaterialCache, LSystemMeshCache};
use super::super::shape::{ShapeMaterialCache, ShapeMeshCache};

/// Bundled per-generator caches for the compile pass. Bevy 0.18 imposes a
/// 16-parameter ceiling on `IntoSystem`, and `compile_room_record` already
/// hugged that bound; collapsing the four geometry / material caches into
/// one `SystemParam` struct keeps the signature inside the budget when
/// future generators need their own caches alongside L-system and Shape.
#[derive(SystemParam)]
pub struct GeneratorCaches<'w> {
    pub(crate) lsystem_material: ResMut<'w, LSystemMaterialCache>,
    pub(crate) lsystem_mesh: ResMut<'w, LSystemMeshCache>,
    pub(crate) shape_material: ResMut<'w, ShapeMaterialCache>,
    pub(crate) shape_mesh: ResMut<'w, ShapeMeshCache>,
    /// Content-addressed primitive dedup (#918). Primitives have no
    /// per-generator cache, so without these a scatter allocates one
    /// `Mesh` and one `StandardMaterial` per instance.
    pub(crate) prim_mesh: ResMut<'w, super::super::prim_cache::PrimMeshCache>,
    pub(crate) prim_material: ResMut<'w, super::super::prim_cache::PrimMaterialCache>,
    /// Mesh-asset dedup shared with every other consumer of
    /// `bevy_symbios_shape` (e.g. avatar visualisers): a generator's
    /// `(profile, size)` mesh handle is reused across compile passes and
    /// across generators with the same terminal geometry.
    pub(crate) upstream_shape_mesh: ResMut<'w, UpstreamShapeMeshCache>,
    /// Content-keyed baked-audio buffers shared across constructs and
    /// compile passes - see
    /// [`BakedAudioCache`](super::super::spatial_audio::BakedAudioCache).
    /// Bundled here (rather than as its own system param) to stay under
    /// Bevy's 16-parameter `IntoSystem` ceiling on
    /// `compile_room_record`; same for the fields below.
    pub(crate) baked_audio: ResMut<'w, super::super::spatial_audio::BakedAudioCache>,
    /// Content-fingerprinted procedural-texture dedup shared with the
    /// upstream `bevy_symbios_texture` patch system. Consulted by
    /// `build_procedural_material_async` *before* it dispatches a bake,
    /// so identical configs (every boulder of a rock scatter, a rebuilt
    /// unchanged prim) clone three `Handle<Image>`s instead of queueing
    /// a fresh 512² generation task - which on wasm would run
    /// monolithically on the main thread.
    pub(crate) texture: ResMut<'w, TextureCache>,
    /// Per-placement compiled state (fingerprints + anchors) the diff
    /// planner reads and the executor commits into - see
    /// [`CompiledWorld`](super::job::CompiledWorld).
    pub(crate) world: ResMut<'w, super::job::CompiledWorld>,
    /// The in-flight sliced compile job, if any - see
    /// [`CompileJob`](super::job::CompileJob).
    pub(crate) job: ResMut<'w, super::job::CompileJob>,
    /// Clock for the executor's telemetry timestamp.
    pub(crate) time: Res<'w, Time>,
    /// Whether anybody plays while the world is built, or waits for it: the
    /// app's state and the journey under way decide how long a slice may be
    /// ([`slice_budget`](super::job::slice_budget)). `Option`: headless
    /// embedders have neither.
    pub(crate) state: Option<Res<'w, State<crate::state::AppState>>>,
    pub(crate) traveling: Option<Res<'w, crate::state::TravelingTo>>,
    /// How long a slice may be where neither says it: the region seen through
    /// an opening is built in what time the game grants it (#2102).
    pub(crate) slice: Option<Res<'w, super::job::BuildSlice>>,
    /// Session log for the per-job compile telemetry event.
    pub(crate) session_log: ResMut<'w, crate::diagnostics::SessionLog>,
    /// Metrics registry, for the full-rebuild counter that anchors the
    /// per-rebuild asset-mark gauges (#921) - the 1 Hz scraper watches the
    /// counter and snapshots handle counts when it advances.
    ///
    /// `Option` for two reasons (#924): headless embedders (the render
    /// tool, minimal test apps) run the spawn machinery without the
    /// diagnostics plugin, and this is also the ONLY metrics access any
    /// system reaching the registry through this bundle may have - a
    /// sibling `ResMut<MetricsRegistry>` parameter next to a param that
    /// contains `GeneratorCaches` is a B0002 aliasing panic at schedule
    /// build, which unit tests never catch. Route through this field.
    pub(crate) metrics: Option<ResMut<'w, crate::diagnostics::MetricsRegistry>>,
    /// The local peer's world digest (#1146). The executor writes the compile
    /// part here at job completion. Bundled for the same 16-parameter reason
    /// as the fields above.
    ///
    /// `Option` on the same grounds as `metrics`: headless embedders build a
    /// world without the app's resources, and a digest nobody exchanges is
    /// not worth requiring them to insert.
    pub(crate) digest: Option<ResMut<'w, crate::world_digest::WorldDigest>>,
    /// The ground-cover draw-distance cuts in force (#1480), which a
    /// finished scattered copy is stamped with - see
    /// [`draw_distance`](super::super::draw_distance). `Option` for the
    /// embedders `metrics` names: without the resource nothing is cut.
    pub(crate) draw_cuts: Option<Res<'w, DrawDistanceCuts>>,
    /// The play pieces' shared look assets (#1988). `Option` for the
    /// embedders `metrics` names: without it the pieces run undrawn.
    pub play_looks: Option<ResMut<'w, crate::play::looks::LookAssets>>,
}

/// Hard ceiling on the number of `spawn_generator` calls a single
/// `compile_room_record` pass is allowed to make. The per-axis sanitiser
/// caps are *additive* (1024 placements × 100k scatter × 1024 nodes/tree)
/// and their product is many orders of magnitude past anything a real room
/// produces - this is the multiplicative bound.
///
/// 500_000 was chosen so a single legitimate scatter at
/// `MAX_SCATTER_COUNT = 100_000` over a 1–5-node generator tree fits with
/// headroom for a handful of additional placements in the same room. A
/// scatter dense enough to exhaust this on its own is already past the
/// authoring envelope and the cap fail-stops the compile so the rest of
/// the frame stays interactive.
pub(crate) const MAX_ROOM_ENTITIES: u32 = 500_000;

/// Returns `true` once the running spawn count has reached the budget.
/// The first overshoot logs a warning; subsequent calls in the same pass
/// stay quiet so a runaway record doesn't flood the log.
pub fn budget_exceeded(spawned: u32, warned: &mut bool) -> bool {
    if spawned >= MAX_ROOM_ENTITIES {
        if !*warned {
            warn!(
                "Room entity budget {} exceeded; remaining placements skipped",
                MAX_ROOM_ENTITIES
            );
            *warned = true;
        }
        true
    } else {
        false
    }
}

pub(crate) fn transform_from_data(t: &TransformData) -> Transform {
    Transform::from(t)
}

/// Parameter bundle for recursive generator spawning - a plain struct
/// keeps the call sites readable while avoiding a 12-argument signature.
/// Commands and Query carry separate `('w, 's)` lifetimes from the
/// SystemParam pair; we can't unify them here without making the borrow
/// checker invariance rules break at the call site, so they get independent
/// parameters.
pub struct SpawnCtx<'a, 'wc, 'sc, 'wq, 'sq> {
    pub(crate) commands: &'a mut Commands<'wc, 'sc>,
    pub(crate) record: &'a RoomRecord,
    pub(crate) meshes: &'a mut Assets<Mesh>,
    /// Plain materials: a sign's panel, a portal's faces, a gateway's veil,
    /// a particle's - what the weather is not drawn on.
    pub(crate) std_materials: &'a mut Assets<StandardMaterial>,
    /// The parts' materials (#1686): every procedural and fallback material
    /// a part is drawn with, weathering when [`Self::weathers`] says.
    pub(crate) materials: &'a mut Assets<crate::weathered::WeatheredMaterial>,
    pub(crate) water_materials: &'a mut Assets<WaterMaterial>,
    /// Image asset store. Threaded through so every procedural material
    /// helper can hand it to
    /// [`bevy_symbios_texture::build_procedural_material_async`] for the
    /// fast cache-hit path (the helper writes generated `Handle<Image>`s
    /// directly into the just-built material when the cache fires).
    pub(crate) images: &'a mut Assets<Image>,
    pub(crate) palette: Option<&'a MaterialPalette>,
    pub(crate) heightmap: Option<&'a FinishedHeightMap>,
    pub(crate) terrain_meshes:
        &'a Query<'wq, 'sq, Entity, (With<TerrainMesh>, Without<OutgoingTerrain>)>,
    /// Persistent, hash-invalidated material cache. A single scatter
    /// placement with count=100 would otherwise allocate 100 fresh
    /// `StandardMaterial`s *and* enqueue 100 identical foliage texture
    /// tasks for the same slot - and across compile passes an unchanged
    /// slot would re-bake every time the record is patched. The cache
    /// keys on `(generator_ref, slot)` and reuses the handle whenever the
    /// content hash of `SovereignMaterialSettings` is identical.
    pub(crate) lsystem_material_cache: &'a mut LSystemMaterialCache,
    /// `(generator_ref, slot)` keys touched this compile pass. Populated
    /// as we resolve material handles so the caller can GC stale entries.
    pub(crate) lsystem_cache_touched: &'a mut HashSet<(String, u16)>,
    /// Persistent mesh cache. A single scatter placement with `count=100_000`
    /// would otherwise re-derive / re-interpret / re-mesh the L-system on
    /// every spawn, pegging the main thread for minutes and allocating
    /// 100_000 unique `Handle<Mesh>` entries. The cache keys on
    /// `generator_ref` and reuses the baked `Handle<Mesh>` bucket across
    /// every scatter point whenever the geometry fingerprint matches.
    pub(crate) lsystem_mesh_cache: &'a mut LSystemMeshCache,
    /// `generator_ref` keys touched this compile pass so the caller can GC
    /// meshes belonging to generators removed from the record.
    pub(crate) lsystem_mesh_touched: &'a mut HashSet<String>,
    /// Shape grammar material cache - sister of `lsystem_material_cache`,
    /// keyed by `(generator_ref, slot_name)` because the upstream
    /// interpreter emits string slot names from `Mat("...")` rather than
    /// the L-system's u8 slot ids.
    pub(crate) shape_material_cache: &'a mut ShapeMaterialCache,
    /// `(generator_ref, slot_name)` keys touched this compile pass so the
    /// caller can GC stale shape material handles.
    pub(crate) shape_material_touched: &'a mut HashSet<(String, String)>,
    /// Shape grammar geometry cache - derives once per
    /// `(generator_ref, seed, geometry_hash)` and shares the per-terminal
    /// `Handle<Mesh>` list across every scatter/grid spawn; the seed is the
    /// node's own or its absolute placement's (#1505).
    pub(crate) shape_mesh_cache: &'a mut ShapeMeshCache,
    /// Content-addressed primitive mesh / material dedup - see
    /// [`prim_cache`](super::super::prim_cache).
    pub(crate) prim_mesh_cache: &'a mut super::super::prim_cache::PrimMeshCache,
    /// Content-hash keys touched this pass, recorded on **hit and miss**
    /// alike so the caller can GC (#919). Recording only misses would
    /// evict exactly the entries that are working.
    pub(crate) prim_mesh_touched: &'a mut HashSet<u64>,
    pub(crate) prim_material_cache: &'a mut super::super::prim_cache::PrimMaterialCache,
    /// See [`Self::prim_mesh_touched`].
    pub(crate) prim_material_touched: &'a mut HashSet<u64>,
    /// Upstream mesh-asset dedup. Whereas `shape_mesh_cache` caches the full
    /// post-derivation instance list per generator, this cache dedupes
    /// individual `Handle<Mesh>` by `(profile, size)` across every generator
    /// in the world.
    pub(crate) upstream_shape_mesh_cache: &'a mut UpstreamShapeMeshCache,
    /// `(generator_ref, seed)` keys touched this compile pass so the caller
    /// can GC shape meshes belonging to generators removed from the record,
    /// and the variants of a generator no placement draws any more (#1505).
    pub(crate) shape_mesh_touched: &'a mut HashSet<(String, u64)>,
    /// Cross-generator procedural-texture dedup - see
    /// [`GeneratorCaches::texture`]. Unlike the per-generator material
    /// caches above it also covers primitives, which have no
    /// generator-level cache of their own: without it every boulder of
    /// a rebuilt rock scatter re-bakes an identical texture set.
    pub(crate) texture_cache: &'a mut TextureCache,
    /// DID of the room we're currently compiling. Portal generators skip the
    /// ATProto profile-picture fetch when `target_did` equals this (an
    /// intra-room portal has no remote identity to paint onto its top face).
    pub(crate) current_room: Option<&'a CurrentRoomDid>,
    /// Running count of entities spawned this compile pass. Compared
    /// against [`MAX_ROOM_ENTITIES`] to fail-stop pathological records
    /// whose per-axis sanitiser caps still multiply into a frame-killing
    /// total.
    pub(crate) entities_spawned: &'a mut u32,
    /// Latch that flips on the first budget overshoot so the warning
    /// fires once per pass instead of once per skipped spawn.
    pub(crate) budget_warned: &'a mut bool,
    /// Source-keyed coalescing cache for image fetches used by both
    /// [`Sign`](crate::pds::GeneratorKind::Sign) generators and Portal
    /// top-face profile pictures. The first requester for a given source
    /// (URL / atproto blob / DID-pfp) registers a pending task here;
    /// every subsequent requester sharing that source enqueues its
    /// material handle on the existing pending list instead of issuing a
    /// redundant HTTPS round trip.
    pub(crate) blob_image_cache: &'a mut BlobImageCache,
    /// Source-keyed coalescing cache for Referenced-audio fetches -
    /// the sister of [`blob_image_cache`](Self::blob_image_cache) for ambient + per-construct
    /// audio that comes from an URL or ATProto blob. Constructs with
    /// a `SovereignAudioConfig::Referenced` audio field flow through
    /// this cache on every spawn so a room scattering many constructs
    /// pointing at the same source pays one round-trip.
    pub(crate) blob_audio_cache: &'a mut BlobAudioCache,
    /// Content-keyed baked-audio buffers (see
    /// [`BakedAudioCache`](super::super::spatial_audio::BakedAudioCache)):
    /// procedural construct audio resolves through this so identical
    /// configs - within a pass and across recompiles - share one bake.
    pub(crate) baked_audio_cache: &'a mut super::super::spatial_audio::BakedAudioCache,
    /// Runtime water-surface registry. Cleared at the top of each compile
    /// pass and pushed to from `spawn_water_volume`. Read by the scatter
    /// biome filter (this pass) and rover buoyancy (every fixed step).
    pub(crate) water_surfaces: &'a mut WaterSurfaces,
    /// Index of the `RoomRecord` placement currently being compiled -
    /// stamped onto the water planes this unit spawns so the
    /// incremental compiler can retire exactly them on a rebuild.
    /// [`WaterPlane::NO_OWNER`](crate::water::WaterPlane::NO_OWNER) in
    /// avatar mode (no placement owns avatar visuals).
    pub(crate) placement_index: usize,
    /// `true` when the spawner is producing avatar visuals rather than
    /// room geometry. Avatar mode skips three room-specific behaviours
    /// in every spawn arm: (1) `RoomEntity` insertion (avatars manage
    /// their own cleanup via the chassis's child despawn), (2)
    /// `PrimMarker` insertion (room-only gizmo addressing - but see
    /// `local_avatar_mode` for the avatar's own gizmo marker), and (3)
    /// collider attachment in `spawn_primitive_entity` (the locomotion
    /// preset's chassis collider is the only physics body on an
    /// avatar).
    pub(crate) avatar_mode: bool,
    /// Whether the parts this tree spawns are drawn under the weather
    /// (#1686): a room's, and an instance set's (whose templates spawn in
    /// `avatar_mode`), but not an avatar's, what it wears or rides, or an
    /// item preview's.
    pub(crate) weathers: bool,
    /// Whether a node carrying a light source spawns it (#1921, #1924):
    /// a room's nodes, an avatar's and what it wears, its own and every
    /// peer's - but not an item preview's, whose light would light the
    /// world round the player as well as its picture, nor an instance
    /// set's template, whose copies are drawn merged and have no node to
    /// light from (see [`crate::world_builder::light`]).
    pub(crate) lights: bool,
    /// Whose avatar tree this is, and which of their trees (#1924): what
    /// an avatar's light seeds are salted with
    /// ([`avatar_light_seed`](crate::world_builder::light::avatar_light_seed)),
    /// so two players' craft built alike flicker apart. Unread outside
    /// `avatar_mode`.
    pub(crate) light_owner: crate::world_builder::light::LightOwner<'a>,
    /// The entity an avatar's tree hangs under - its chassis, a worn prop's
    /// root - in whose frame its lights' fades are kept
    /// ([`BodyLight`](crate::world_builder::light::BodyLight)). `None`
    /// outside `avatar_mode`.
    pub(crate) light_frame: Option<Entity>,
    /// `true` only when the avatar being spawned is the **local** player's
    /// own avatar - implies `avatar_mode` is also `true`. Drives
    /// `AvatarVisualPrim` insertion so the editor gizmo can target the
    /// local player's visuals tree without also picking up remote peers'
    /// avatars (whose visuals are not locally editable).
    pub(crate) local_avatar_mode: bool,
    /// `Some(rkey)` when the tree being spawned is one of the LOCAL
    /// player's worn props (#1098): every node then carries an
    /// [`AttachmentPrim`](crate::world_builder::AttachmentPrim) keyed by
    /// that attachment record, the worn-item twin of the visuals-path
    /// marker. Implies `avatar_mode`; never combined with
    /// `local_avatar_mode` (a prop is not a visuals-tree node).
    pub(crate) attachment_rkey: Option<String>,
    /// The scattered or gridded copy being spawned, if any (#1480): every
    /// spawner reports the entities that draw a mesh through
    /// [`Self::note_part`], and the compile stamps them with their size
    /// class's draw distance when the copy is done. Outside a copy - an
    /// absolute placement, an avatar - it records nothing.
    pub(crate) copy: &'a mut CopyRecorder,
    /// The draw-distance cuts in force, which [`Self::end_copy`] stamps.
    pub(crate) draw_cuts: DrawDistanceCuts,
    /// Whether the node being spawned turns, slides or swells, or hangs
    /// below one that does (#1604, #1935). Every spawner leaves such a node
    /// without a solid collider: it would move with the part, under bodies
    /// its static anchor never wakes, and a spin, slide or swell is the
    /// record's word that the part is for looking at. Sensors - a portal's,
    /// a gateway's - keep theirs.
    pub(crate) spinning: bool,
    /// Where the node being spawned rests, when it rides the waves or hangs
    /// below one that does (#2161): the entity the riding one hangs under,
    /// and the node's place from there. A moored boat is solid, and a solid
    /// that goes up and down with the waves would push at whoever stands in
    /// it: its colliders lie still, where it rests.
    pub(crate) at_rest: Option<(Entity, Transform)>,
    /// The clock offset every spinner of the copy being spawned shares -
    /// see [`crate::world_builder::spin::copy_epoch`]. Zero outside a room
    /// placement.
    pub(crate) spin_epoch: f64,
    /// Which of a grid's stacked layers the copy being spawned stands on
    /// (its count up, from 0), 0 for every other placement: what tells
    /// apart the lights of one grid column, whose copies share one
    /// [`Self::spin_epoch`] - see [`crate::world_builder::light::light_seed`].
    pub(crate) grid_layer: u32,
    /// Which individual of its scatter's plant the copy being spawned is
    /// ([`ScatterNaturalness::individuals`](crate::pds::ScatterNaturalness),
    /// #2156): added to the seed of every L-system in it. 0 for every other
    /// placement, whose plants are as their record says.
    pub(crate) individual: u32,
    /// The variant of an instance set a template is grown with (#1643):
    /// its seed and values in place of any placement's. `None` outside a
    /// template.
    pub(crate) shape_variant: Option<&'a crate::pds::InstanceVariant>,
    /// The world's frame of the node being spawned (#1949): the placement
    /// anchor's pose times every node's from the root down, kept by
    /// [`spawn_generator`](super::dispatch::spawn_generator) on the way down
    /// and back up. A water plane is registered in it, where it is drawn;
    /// the drawn plane is hung under its parent and needs none of it.
    /// `None` outside a room placement - an avatar's tree, a template, an
    /// item preview, whose frame moves with what carries it: a water plane
    /// there is drawn and not registered, as one registered in its parent's
    /// frame would be phantom water round the world's origin.
    ///
    /// Composed as [`Transform`]s, as the registry keeps them: exact for
    /// every chain but one that turns a child inside a parent stretched
    /// unevenly, whose shear no `Transform` holds.
    pub(crate) frame: Option<Transform>,
    /// The floor of the piece holding the Water node being spawned
    /// (#1949): the world height of the bottom of its parent node's box,
    /// where the parent has one ([`crate::pds::ruin::kind_box`]) and the
    /// [`Self::frame`] is known. Set by the dispatch for a Water child
    /// alone, and cleared after it.
    pub(crate) water_floor: Option<f32>,
    /// Which play pieces run (#1988): the roster of the record a room
    /// compile is building, made once a plan. `None` outside a room compile
    /// (an avatar's tree, an item preview), where no piece runs - and an
    /// instance set's template never asks, being in `avatar_mode`.
    pub(crate) play_roster: Option<&'a crate::play::PlayRoster>,
    /// The play pieces' shared look assets (#1988). `None` where the app
    /// keeps none (a headless embedder that did not register the looks):
    /// the pieces then run undrawn.
    pub(crate) play_looks: Option<&'a mut crate::play::looks::LookAssets>,
}

impl<'a> SpawnCtx<'a, '_, '_, '_, '_> {
    /// The seed every Shape node of the tree being spawned derives with in
    /// place of its own (#1505): the seed of the absolute placement the room
    /// compile is building, when it names one, or of the instance set's
    /// variant a template is grown with (#1643). Read from the record at the
    /// unit's index rather than carried beside it, so it cannot outlive the
    /// unit it belongs to: a scatter or grid unit, and an avatar (which no
    /// placement owns), have none.
    pub(crate) fn placement_shape_seed(&self) -> Option<u64> {
        if let Some(variant) = self.shape_variant {
            return variant.seed;
        }
        if self.avatar_mode {
            return None;
        }
        self.record
            .placements
            .get(self.placement_index)
            .and_then(crate::pds::Placement::shape_seed)
    }

    /// The values every Shape node of the tree being spawned reads over its
    /// grammar's own (#1643), from where [`Self::placement_shape_seed`]
    /// reads the seed. Borrowed from the record or the variant, not from
    /// `self`, so the spawner may go on writing through `self` while it
    /// holds them.
    pub(crate) fn placement_shape_params(&self) -> Option<&'a crate::pds::GrammarParams> {
        if let Some(variant) = self.shape_variant {
            return Some(&variant.params);
        }
        if self.avatar_mode {
            return None;
        }
        self.record
            .placements
            .get(self.placement_index)
            .and_then(crate::pds::Placement::shape_params)
    }

    /// Start spawning one copy of `generator_ref` at `cell_tf` in its
    /// placement's anchor (#1480).
    pub(crate) fn begin_copy(&mut self, generator_ref: &str, cell_tf: &Transform) {
        self.copy.begin_copy(generator_ref, cell_tf);
    }

    /// `entity` draws `mesh`, at `local` under the node being spawned
    /// (#1480). Called by every spawner right after it spawns a `Mesh3d`.
    pub(crate) fn note_part(&mut self, entity: Entity, mesh: &Handle<Mesh>, local: &Transform) {
        self.copy.note(entity, mesh, local, self.meshes);
    }

    /// The copy [`Self::begin_copy`] started is spawned: stamp its parts
    /// (#1480).
    pub(crate) fn end_copy(&mut self, generator_ref: &str) {
        self.copy
            .end_copy(generator_ref, self.commands, &self.draw_cuts);
    }

    /// Record a grammar compile outcome into
    /// [`crate::world_builder::grammar_diag::GrammarDiagnostics`] (#829),
    /// keyed so the editors can look it up: room compiles use the
    /// generator's record key; the LOCAL avatar uses the avatar editor's
    /// fixed root key (the synthetic `avatar/<id>` cache namespace would
    /// never match a UI selection); REMOTE peers' grammars are not
    /// recorded - a neighbour's broken tree is not the local editor's
    /// business. Queued as a command (the spawn paths have no resource
    /// access - same zero-signature-ripple idiom as the texture-cache
    /// counters), applied when this compile's command buffer drains.
    pub(crate) fn record_grammar_status(
        &mut self,
        generator_ref: &str,
        path: &[usize],
        error: Option<String>,
    ) {
        self.file_grammar_status(generator_ref, path, GrammarStatus::of(error));
    }

    /// The grammar of `account` is drawn: as it is written, or `reduced` to
    /// fit its budget (#2069), which its maker is told at the node and the
    /// log once for the whole body or world.
    pub(crate) fn record_grammar_drawn(
        &mut self,
        account: &Account<'_>,
        generator_ref: &str,
        path: &[usize],
        reduced: Option<&Reduced>,
    ) {
        let Some(reduced) = reduced else {
            self.file_grammar_status(generator_ref, path, GrammarStatus::Ok);
            return;
        };
        let message = reduced.sentence(account.scope);
        if self.shape_mesh_cache.grammars.tell(account) {
            warn!("grammar `{generator_ref}`: {message}");
        }
        self.file_grammar_status(generator_ref, path, GrammarStatus::Reduced { message });
    }

    fn file_grammar_status(&mut self, generator_ref: &str, path: &[usize], status: GrammarStatus) {
        let key = if !self.avatar_mode {
            // Already path-qualified: `generator_ref` IS the synthetic
            // cache key the dispatch built for this node (#1250 f84).
            generator_ref.to_string()
        } else if self.local_avatar_mode {
            // The avatar's base is the synthetic `avatar/<id>` namespace,
            // which no UI selection matches - so the root segment is
            // swapped for the editor's own, and the PATH is kept, or every
            // grammar node in a worn tree would file under one key.
            super::dispatch::synthetic_cache_key(crate::pds::avatar::VISUALS_ROOT_NAME, path)
        } else {
            return;
        };
        self.commands.queue(move |world: &mut World| {
            if let Some(mut diag) =
                world.get_resource_mut::<crate::world_builder::grammar_diag::GrammarDiagnostics>()
            {
                diag.file(key, status);
            }
        });
    }
}
