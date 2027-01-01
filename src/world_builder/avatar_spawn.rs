//! Public avatar-side wrapper around the room compiler's recursive
//! [`super::compile::spawn_generator`] machinery. Routes a
//! [`Generator`] tree through the same dispatch arms (primitives,
//! LSystem, Shape) that rooms use, but with `avatar_mode = true` on
//! [`super::compile::SpawnCtx`] - [`spawn_detached_tree`], which a geodata
//! region's middle ring also spawns its buildings through (#1587) - so
//! each spawn arm:
//!
//!   1. Skips the `RoomEntity` cleanup tag (avatar children live under
//!      the chassis hierarchy and despawn through it).
//!   2. Skips the `PrimMarker` editor-gizmo tag (avatars have no
//!      gizmo in v1).
//!   3. Skips per-primitive collider attachment (the locomotion
//!      preset's chassis collider is the only physics body on an
//!      avatar).
//!
//! For an avatar, Terrain / Water / Portal kinds are stripped upstream by
//! [`crate::pds::sanitize_avatar_visuals`], and an instance set strips its
//! water ([`super::instances::strip_for_distance`]). The item preview's
//! tree is not stripped: its water is drawn and never registered for the
//! physics, as a detached tree has no world frame to register it in
//! (#1949, [`super::compile::SpawnCtx::frame`]). Every caller still
//! provides the same mutable references the room compiler needs (caches,
//! foliage tasks, water surface registry, …) - most of those are unused
//! here but the borrow shapes have to match the existing `SpawnCtx`.

use std::collections::HashSet;

use bevy::prelude::*;
use bevy_symbios::materials::MaterialPalette;

use super::compile::{GeneratorCaches, SpawnCtx, spawn_generator};
use super::image_cache::BlobImageCache;
use super::light::LightOwner;
use crate::pds::{Generator, RoomRecord};
use crate::state::CurrentRoomDid;
use crate::terrain::{FinishedHeightMap, OutgoingTerrain, TerrainMesh};
use crate::water::{WaterMaterial, WaterSurfaces};
use crate::weathered::WeatheredMaterial;

/// Compile an avatar's `visuals` Generator tree into Bevy entities,
/// parented under `chassis`. The visuals root's transform composes
/// with each node's local transform; the chassis (a parent rigid
/// body) provides the world-space anchor.
///
/// Existing chassis children must be despawned by the caller before
/// invoking - the avatar mode does not tag entities with `RoomEntity`,
/// so the compile pass's cleanup query won't reach them.
///
/// Mutable references mirror the room compiler's
/// [`super::compile::SpawnCtx`]; most are unused for avatars (water,
/// portal, terrain, room-record) but the borrow shapes must match the
/// existing struct. Pass an `&crate::worlds::build_room_for_did("")` for `record` and
/// any matching `Query` for `terrain_meshes`. The caches **must** be
/// the same persistent-resource handles the room compiler reads from -
/// sharing keeps a humanoid avatar with an LSystem cape from
/// double-baking textures already cached for an identical room asset.
#[allow(clippy::too_many_arguments)]
pub fn spawn_avatar_visuals_subtree(
    commands: &mut Commands,
    chassis: Entity,
    visuals: &Generator,
    meshes: &mut Assets<Mesh>,
    std_materials: &mut Assets<StandardMaterial>,
    materials: &mut Assets<WeatheredMaterial>,
    water_materials: &mut Assets<WaterMaterial>,
    images: &mut Assets<Image>,
    palette: Option<&MaterialPalette>,
    heightmap: Option<&FinishedHeightMap>,
    terrain_meshes: &Query<Entity, (With<TerrainMesh>, Without<OutgoingTerrain>)>,
    caches: &mut GeneratorCaches,
    blob_image_cache: &mut BlobImageCache,
    blob_audio_cache: &mut super::audio_resolver::BlobAudioCache,
    water_surfaces: &mut WaterSurfaces,
    record: &RoomRecord,
    current_room: Option<&CurrentRoomDid>,
    is_local: bool,
    // The attachment record this tree is a worn prop of (#1098): every
    // node then carries an `AttachmentPrim` marker instead of the local
    // avatar's visuals-path marker. `None` for body visuals.
    attachment: Option<&str>,
    // Whether its lit nodes spawn their lights (#1924), and whose they are:
    // a body's and a worn prop's do, an item preview's do not - see
    // `SpawnCtx::lights` and `SpawnCtx::light_owner`.
    lights: Option<LightOwner<'_>>,
) {
    // Synthetic generator-ref namespace so the persistent caches don't
    // collide between simultaneous avatar spawns and room generators.
    // Every avatar shares the prefix; per-instance distinction comes
    // from chassis-entity ID embedded in the cache key.
    let cache_key = format!("avatar/{}", chassis.index());

    // The visuals root carries its own transform - which the spawner
    // applies to the entity it creates. Parent that entity to the
    // chassis so the chassis's world transform anchors the whole tree.
    // The root is tagged `AvatarVisualRoot` (with its authored base
    // transform) so the player gait-animation layer has a stable,
    // rebuild-safe handle to offset.
    let local_tf = transform_from_data(&visuals.transform);
    let (root, _) = spawn_detached_tree(
        commands,
        chassis,
        visuals,
        &cache_key,
        local_tf,
        meshes,
        std_materials,
        materials,
        water_materials,
        images,
        palette,
        heightmap,
        terrain_meshes,
        caches,
        blob_image_cache,
        blob_audio_cache,
        water_surfaces,
        record,
        current_room,
        is_local,
        attachment,
        None,
        // An avatar, what it wears and rides, and an item preview draw dry.
        false,
        lights,
    );
    if let Some(root) = root {
        commands.entity(root).insert(super::AvatarVisualRoot {
            base_translation: local_tf.translation,
            base_rotation: local_tf.rotation,
        });
    }
}

/// Spawn `tree` under `parent` with no room behaviour, as an avatar's
/// visuals are (see the module docs): its root at `transform` in the
/// parent's frame, its caches filed under `cache_key`. Answers the root and
/// how many entities the tree spawned.
///
/// Every tree spawned under one `cache_key` shares its derived grammar and
/// meshes, so a key per distinct tree, not per copy, is what lets copies
/// instance one another: every avatar spawns under its own key, and an
/// instance set each variant's template under its own (#1643), its Shape
/// nodes drawn with `variant`'s seed and values. Its parts are drawn under
/// the weather when `weathers` (#1686): an instance set's are, an
/// avatar's are not. Its lit nodes spawn their lights when `lights` is
/// `Some` (#1924), seeded as that owner's and kept in the frame of
/// `parent`: an avatar's and what it wears do, an instance set's template
/// and an item preview do not (see `SpawnCtx::lights`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_detached_tree(
    commands: &mut Commands,
    parent: Entity,
    tree: &Generator,
    cache_key: &str,
    transform: Transform,
    meshes: &mut Assets<Mesh>,
    std_materials: &mut Assets<StandardMaterial>,
    materials: &mut Assets<WeatheredMaterial>,
    water_materials: &mut Assets<WaterMaterial>,
    images: &mut Assets<Image>,
    palette: Option<&MaterialPalette>,
    heightmap: Option<&FinishedHeightMap>,
    terrain_meshes: &Query<Entity, (With<TerrainMesh>, Without<OutgoingTerrain>)>,
    caches: &mut GeneratorCaches,
    blob_image_cache: &mut BlobImageCache,
    blob_audio_cache: &mut super::audio_resolver::BlobAudioCache,
    water_surfaces: &mut WaterSurfaces,
    record: &RoomRecord,
    current_room: Option<&CurrentRoomDid>,
    is_local: bool,
    attachment: Option<&str>,
    variant: Option<&crate::pds::InstanceVariant>,
    weathers: bool,
    lights: Option<LightOwner<'_>>,
) -> (Option<Entity>, u32) {
    // Touch-sets are scratch state for the room compiler's GC pass at
    // the end of compile_room_record. Avatar spawning doesn't run
    // through that GC, but `spawn_lsystem_entity` and
    // `spawn_shape_entity` write to them unconditionally, so we
    // provide local sinks. The cache entries the avatar fills in stay
    // pinned across frames - their next room rebuild will sweep them
    // through the regular GC because the keys carry the avatar's
    // generator-ref string. Pinning is fine: a cached LSystem mesh is
    // cheap to keep until the avatar editor drops the kind.
    let mut lsystem_cache_touched: HashSet<(String, u16)> = HashSet::new();
    let mut lsystem_mesh_touched: HashSet<String> = HashSet::new();
    let mut shape_material_touched: HashSet<(String, String)> = HashSet::new();
    let mut shape_mesh_touched: HashSet<(String, u64)> = HashSet::new();
    // Throwaway, like the sets above: the room compile owns the prim caches'
    // GC, and an avatar spawn is not a full pass over the world, so it has
    // no standing to decide what stays (#919).
    let mut prim_mesh_touched: HashSet<u64> = HashSet::new();
    let mut prim_material_touched: HashSet<u64> = HashSet::new();

    let mut entities_spawned: u32 = 0;
    let mut budget_warned = false;
    // Its grammars are counted anew, as every one of them is drawn anew.
    caches.shape_mesh.grammars.restart(cache_key);

    let mut ctx = SpawnCtx {
        commands,
        record,
        meshes,
        std_materials,
        materials,
        water_materials,
        images,
        palette,
        heightmap,
        terrain_meshes,
        lsystem_material_cache: &mut caches.lsystem_material,
        lsystem_cache_touched: &mut lsystem_cache_touched,
        lsystem_mesh_cache: &mut caches.lsystem_mesh,
        lsystem_mesh_touched: &mut lsystem_mesh_touched,
        shape_material_cache: &mut caches.shape_material,
        shape_material_touched: &mut shape_material_touched,
        shape_mesh_cache: &mut caches.shape_mesh,
        prim_mesh_cache: &mut caches.prim_mesh,
        prim_mesh_touched: &mut prim_mesh_touched,
        prim_material_cache: &mut caches.prim_material,
        prim_material_touched: &mut prim_material_touched,
        upstream_shape_mesh_cache: &mut caches.upstream_shape_mesh,
        shape_mesh_touched: &mut shape_mesh_touched,
        texture_cache: &mut caches.texture,
        current_room,
        entities_spawned: &mut entities_spawned,
        budget_warned: &mut budget_warned,
        blob_image_cache,
        blob_audio_cache,
        baked_audio_cache: &mut caches.baked_audio,
        water_surfaces,
        // No placement owns avatar visuals - any water plane an avatar
        // tree spawns survives incremental room rebuilds and only falls
        // to a full-pass registry clear.
        placement_index: crate::water::WaterPlane::NO_OWNER,
        avatar_mode: true,
        weathers,
        lights: lights.is_some(),
        light_owner: lights.unwrap_or_default(),
        light_frame: Some(parent),
        local_avatar_mode: is_local,
        attachment_rkey: attachment.map(str::to_string),
        // An avatar is no scattered copy: nothing here is cut by distance
        // (#1480), and this recorder never starts one.
        copy: &mut Default::default(),
        draw_cuts: Default::default(),
        // Set per node by the dispatch (#1604); a body or a worn prop is no
        // placement's copy, so its spinners share the clock unshifted.
        spinning: false,
        at_rest: None,
        spin_epoch: 0.0,
        grid_layer: 0,
        individual: 0,
        shape_variant: variant,
        // A detached tree moves with what carries it: no world frame to
        // register water in (#1949). The avatar sanitiser and the instance
        // sets strip water before it gets here; an item preview's does not,
        // and its water is drawn and not registered.
        frame: None,
        water_floor: None,
        // No play piece runs in a detached tree (#1988): an avatar's, what
        // it wears, an instance set's template, an item preview.
        play_roster: None,
        play_looks: None,
    };
    let root = spawn_generator(&mut ctx, tree, cache_key, &[], transform, Some(parent));
    (root, entities_spawned)
}

/// The record a detached tree is spawned against: no dispatch arm it
/// reaches reads it - the avatar sanitiser strips Terrain / Water / Portal
/// upstream, and that Water arm is the only `ctx.record` reader - so one
/// shared default is a safe read-only sentinel. `RoomRecord::default` runs
/// the whole seeded-defaults pipeline (terrain shape, palette, scatters, a
/// generator tree), and a detached spawn is NOT rare - `rebuild_local_visuals`
/// fires every frame while the avatar editor mutates the record, and
/// `detect_remote_change` once per remote peer per avatar update - so it is
/// built ONCE and the same instance lent to every spawn (#638).
pub(crate) fn detached_record() -> &'static RoomRecord {
    static SENTINEL: std::sync::OnceLock<RoomRecord> = std::sync::OnceLock::new();
    SENTINEL.get_or_init(|| crate::worlds::build_room_for_did(""))
}

/// PDS `TransformData` → Bevy `Transform`, its rotation normalised (#1565).
fn transform_from_data(t: &crate::pds::TransformData) -> Transform {
    Transform::from(t)
}
