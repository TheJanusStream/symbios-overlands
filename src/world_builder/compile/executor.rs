//! The compile executor: the [`compile_room_record`] system and its
//! plan/execute internals.
//!
//! [`compile_room_record`] runs two phases:
//!
//! 1. **Plan** (on every record / heightmap change): fingerprint each
//!    placement ([`super::job::unit_fingerprint`]) and diff against
//!    [`super::job::CompiledWorld`]. Stale units are despawned immediately
//!    (anchor-recursive, plus their water planes); changed indices are
//!    queued ascending. Heightmap swaps, placement-count *shrinks*, and
//!    the first compile force a full rebuild (a flat `RoomEntity` sweep
//!    that also catches strays such as gizmo-detached prims), because
//!    snapped transforms resp. `PlacementMarker` indices would otherwise
//!    go stale. Count *growth* is an append (#979) and stays
//!    incremental: only the new tail builds, so dropping an item into a
//!    room never blinks the rest of the room out.
//! 2. **Execute** (every frame while a job is active): build queued
//!    units inside one wall-clock slice ([`super::job::slice_budget`]),
//!    resuming mid-grid / mid-scatter via [`super::job::UnitCursor`] (which
//!    carries the RNG, so a sliced build is byte-identical to a
//!    monolithic one). On completion: cache GC (full-coverage jobs
//!    only), the [`WorldCompiled`](super::super::WorldCompiled) gate marker,
//!    and one telemetry line into the diagnostics log.
//!
//! Both halves exist for the wasm build, where every millisecond of
//! compile runs on the main thread: the diff makes editor tweaks pay
//! for only what they touched, and the slice keeps even a full build
//! from freezing input and audio.

use avian3d::prelude::*;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy_symbios::materials::MaterialPalette;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use std::collections::VecDeque;

use crate::pds::{Placement, RoomRecord, ScatterBounds};
use crate::state::{CurrentRoomDid, LiveRoomRecord};
use crate::terrain::{FinishedHeightMap, OutgoingTerrain, TerrainMesh};
use crate::water::{WaterMaterial, WaterPlane, WaterSurfaces};

use super::super::image_cache::BlobImageCache;
use super::super::shape::ShapeMeshCache;
use super::super::{PlacementMarker, PlacementUnit, RoomEntity};

use super::dispatch::dispatch_top_level;
use super::job::{
    self, ActiveJob, CompileJob, CompiledUnit, CompiledWorld, CursorKind, FingerprintPass,
    QueuedUnit, StepOutcome, UnitCursor, unit_fingerprint,
};
use super::scatter::unit_f32;
use super::spawn_ctx::{GeneratorCaches, SpawnCtx, budget_exceeded, transform_from_data};

#[allow(clippy::too_many_arguments)]
pub(crate) fn compile_room_record(
    mut commands: Commands,
    record: Option<Res<LiveRoomRecord>>,
    existing: Query<(Entity, Option<&PlacementUnit>), With<RoomEntity>>,
    terrain_meshes: Query<Entity, (With<TerrainMesh>, Without<OutgoingTerrain>)>,
    heightmap: Option<Res<FinishedHeightMap>>,
    mut meshes: ResMut<Assets<Mesh>>,
    // Plain (signs, portals, particles) and the parts' weathered ones
    // (#1686), one parameter for Bevy's sixteen.
    (mut std_materials, mut materials): (
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<crate::weathered::WeatheredMaterial>>,
    ),
    mut water_materials: ResMut<Assets<WaterMaterial>>,
    mut images: ResMut<Assets<Image>>,
    palette: Option<Res<MaterialPalette>>,
    mut generator_caches: GeneratorCaches,
    current_room: Option<Res<CurrentRoomDid>>,
    mut blob_image_cache: ResMut<BlobImageCache>,
    mut blob_audio_cache: ResMut<super::super::audio_resolver::BlobAudioCache>,
    // The world's water, and a full rebuild asked for without a record
    // change (#1976) - paired for Bevy's sixteen. `Option` for the headless
    // embedders, which never ask for one.
    // The piece of the ground that moved, where somebody shaped only one.
    (mut water_surfaces, mut replan, mut ground_moved): (
        ResMut<WaterSurfaces>,
        Option<ResMut<super::job::ReplanRequest>>,
        Option<ResMut<crate::terrain::GroundMoved>>,
    ),
) {
    let Some(record) = record else {
        return;
    };
    let heightmap_changed = heightmap.as_ref().is_some_and(|h| h.is_changed());
    let moved = ground_moved
        .as_mut()
        .filter(|_| heightmap_changed)
        .and_then(|moved| moved.take());
    // A rebuild of the shown world under the record as it stands (#1976):
    // planned as a record change, from an empty `CompiledWorld`, so every
    // unit is built anew - and `LiveRoomRecord` is left unstamped, which
    // keeps the undo capture, the broadcast, the ambient settle window and
    // every other reader of that stamp out of it. Written only on the frame
    // it is pending (#1338).
    let replan_requested = match replan.as_mut() {
        Some(request) if request.is_pending() => request.take(),
        _ => false,
    };
    if replan_requested {
        // A job in flight is dropped with it: everything it spawned goes in
        // the full sweep below, mid-build unit and all, and a fresh job
        // starts its spawn budget and its cache touch-sets from nothing -
        // carried over, the budget would count the world twice.
        *generator_caches.world = CompiledWorld::default();
        *generator_caches.job = CompileJob::default();
    }
    let record_changed = record.is_changed() || replan_requested;
    if !record_changed && !heightmap_changed && generator_caches.job.0.is_none() {
        return;
    }
    // The change tick above is read off the `Res<LiveRoomRecord>`
    // wrapper; everything below wants the inner `RoomRecord`.
    let record = &record.0;

    // ---- Phase 1: plan -------------------------------------------------
    if record_changed || heightmap_changed {
        plan_job(
            &mut commands,
            &existing,
            record,
            heightmap_changed && moved.is_none(),
            moved.as_ref(),
            // Its sea and its lakes (#1760) - or Berlin's own bodies where a
            // geodata region's core has water (#1586, #1724).
            super::water::drawn_water(record, heightmap.as_deref()),
            &mut generator_caches.world,
            &mut generator_caches.job,
            &mut water_surfaces,
            &mut generator_caches.shape_mesh,
        );
        if generator_caches.job.0.is_none() {
            // Nothing to (re)build - an environment / effects / metadata
            // edit. The world for this record already exists, so the
            // loading gate may release.
            commands.insert_resource(super::super::WorldCompiled);
            return;
        }
    }

    // ---- Phase 2: execute one slice -------------------------------------
    // The job is moved out of its resource slot for the duration of the
    // slice so `SpawnCtx` can borrow its touch-sets / budget counters
    // while the loop still mutates its queue and cursor.
    let Some(mut job) = generator_caches.job.0.take() else {
        return;
    };
    let slice_start = Instant::now();
    let deadline = slice_start
        + generator_caches.slice.as_deref().map_or_else(
            || {
                job::slice_budget(
                    generator_caches.state.as_deref().map(State::get),
                    generator_caches.traveling.as_deref().map(|t| t.phase),
                    job.frames,
                )
            },
            |slice| slice.0,
        );
    let mut finished = false;
    // Cached at plan time (#673) so the per-frame slices don't re-scan
    // every generator; a record change replans before it could go stale.
    let room_water = job.room_water.clone();
    // Likewise the play roster (#1988), an `Arc` shared with the job.
    let play_roster = job.play_roster.clone();

    {
        let mut ctx = SpawnCtx {
            commands: &mut commands,
            record,
            meshes: &mut meshes,
            std_materials: &mut std_materials,
            materials: &mut materials,
            water_materials: &mut water_materials,
            images: &mut images,
            palette: palette.as_deref(),
            heightmap: heightmap.as_deref(),
            terrain_meshes: &terrain_meshes,
            lsystem_material_cache: &mut generator_caches.lsystem_material,
            lsystem_cache_touched: &mut job.touched.lsystem_material,
            lsystem_mesh_cache: &mut generator_caches.lsystem_mesh,
            lsystem_mesh_touched: &mut job.touched.lsystem_mesh,
            shape_material_cache: &mut generator_caches.shape_material,
            shape_material_touched: &mut job.touched.shape_material,
            shape_mesh_cache: &mut generator_caches.shape_mesh,
            prim_mesh_cache: &mut generator_caches.prim_mesh,
            prim_mesh_touched: &mut job.touched.prim_mesh,
            prim_material_cache: &mut generator_caches.prim_material,
            prim_material_touched: &mut job.touched.prim_material,
            upstream_shape_mesh_cache: &mut generator_caches.upstream_shape_mesh,
            shape_mesh_touched: &mut job.touched.shape_mesh,
            texture_cache: &mut generator_caches.texture,
            current_room: current_room.as_deref(),
            entities_spawned: &mut job.entities_spawned,
            budget_warned: &mut job.budget_warned,
            blob_image_cache: &mut blob_image_cache,
            blob_audio_cache: &mut blob_audio_cache,
            baked_audio_cache: &mut generator_caches.baked_audio,
            water_surfaces: &mut water_surfaces,
            placement_index: WaterPlane::NO_OWNER,
            avatar_mode: false,
            weathers: true,
            lights: true,
            light_owner: Default::default(),
            light_frame: None,
            local_avatar_mode: false,
            attachment_rkey: None,
            copy: &mut job.copy,
            draw_cuts: generator_caches
                .draw_cuts
                .as_deref()
                .copied()
                .unwrap_or_default(),
            // Set per node and per copy by the dispatch (#1604).
            spinning: false,
            at_rest: None,
            spin_epoch: 0.0,
            grid_layer: 0,
            individual: 0,
            shape_variant: None,
            // Set per placement by `dispatch_top_level` (#1949).
            frame: None,
            water_floor: None,
            // Which play pieces run, made at plan time with the job (#1988).
            play_roster: Some(&play_roster),
            play_looks: generator_caches.play_looks.as_deref_mut(),
        };

        loop {
            // The multiplicative entity cap stops the whole job, exactly
            // like the monolithic pass stopped its placement walk: the
            // in-flight unit is committed as-is and the rest is skipped
            // (their fingerprints stay unset, so a later edit retries).
            if budget_exceeded(*ctx.entities_spawned, ctx.budget_warned) {
                if let Some(cursor) = job.cursor.take() {
                    generator_caches.world.units[cursor.index] = CompiledUnit {
                        fingerprint: cursor.fingerprint,
                        anchor: Some(cursor.anchor),
                    };
                    job.units_built += 1;
                }
                // What the stop cost, for the user-facing report (#1211).
                if job.skipped_from.is_none() {
                    job.skipped_from = job.queue.front().map(|unit| unit.index);
                }
                job.skipped_units += job.queue.len() as u32;
                job.queue.clear();
            }
            if Instant::now() >= deadline {
                break;
            }

            if let Some(cursor) = job.cursor.as_mut() {
                ctx.placement_index = cursor.index;
                match step_unit(&mut ctx, cursor, deadline) {
                    StepOutcome::Yielded => break,
                    StepOutcome::Done => {
                        let cursor = job.cursor.take().expect("cursor checked above");
                        generator_caches.world.units[cursor.index] = CompiledUnit {
                            fingerprint: cursor.fingerprint,
                            anchor: Some(cursor.anchor),
                        };
                        job.units_built += 1;
                    }
                }
            } else if let Some(queued) = job.queue.pop_front() {
                ctx.placement_index = queued.index;
                match start_unit(&mut ctx, queued, &room_water, &mut job.keep_off) {
                    UnitStart::Committed(index, unit) => {
                        generator_caches.world.units[index] = unit;
                        job.units_built += 1;
                    }
                    UnitStart::InProgress(cursor) => {
                        job.cursor = Some(cursor);
                    }
                }
            } else {
                finished = true;
                break;
            }
        }
    }

    job.work += slice_start.elapsed();
    job.frames += 1;

    if !finished {
        generator_caches.job.0 = Some(job);
        return;
    }

    // ---- Job completion --------------------------------------------------
    // Cache GC is only sound when the job touched every placement: an
    // incremental job's touch-sets cover just the rebuilt units, and
    // evicting everything else would orphan the untouched world's
    // mesh / material handles. Stale entries from a removed generator
    // persist until the next full rebuild instead.
    if job.full {
        generator_caches
            .lsystem_material
            .entries
            .retain(|k, _| job.touched.lsystem_material.contains(k));
        generator_caches
            .lsystem_mesh
            .entries
            .retain(|k, _| job.touched.lsystem_mesh.contains(k));
        generator_caches
            .shape_material
            .entries
            .retain(|k, _| job.touched.shape_material.contains(k));
        // Its builds and its remembered failures alike (#1505).
        generator_caches.shape_mesh.retain(&job.touched.shape_mesh);
        // The content-addressed primitive caches (#918). Without this they
        // survived every rebuild and were bounded only by a 4096-entry
        // wholesale clear or logout, so each region re-roll permanently
        // added that region's prim meshes, materials, and - through the
        // materials - their procedural images: ~90 image and ~100 mesh
        // handles per re-roll, ~70 MB of RSS, never released (#919).
        //
        // Evicting is safe for the same reason it is for the caches above:
        // a cache entry is only a *second* owner of the handle, and every
        // live instance holds its own. What is evicted here is re-baked on
        // the next miss. That includes avatar-spawned prims, which share
        // these caches but populate their touch-sets outside the job - a
        // full room rebuild costs them one re-bake, and full rebuilds are
        // already when avatars are being rebuilt anyway.
        super::super::prim_cache::retain_touched(
            &mut generator_caches.prim_mesh,
            &job.touched.prim_mesh,
        );
        super::super::prim_cache::retain_touched(
            &mut generator_caches.prim_material,
            &job.touched.prim_material,
        );
        // The upstream `ShapeMeshCache` is keyed by float-exact terminal
        // footprint, has no eviction, and (unlike the caches above) exposes no
        // per-key retain - so a slider drag mints a fresh `Handle<Mesh>` per
        // distinct footprint that is otherwise pinned for the whole session,
        // an unbounded leak. It is only a derivation-time dedup accelerator:
        // every mesh it holds is also kept alive by the spawned entities and
        // the local `shape_mesh` cache's instances, so clearing it on each full
        // rebuild frees the orphaned footprints without touching live geometry
        // (a re-edited generator simply re-bakes its terminals on the next miss).
        generator_caches.upstream_shape_mesh.clear();

        // Anchor for the asset-growth watch (#921): the 1 Hz diagnostics
        // scraper snapshots handle counts into the per-rebuild mark gauges
        // whenever this counter advances. Counted here rather than sampled
        // there so "a full rebuild happened" has exactly one definition -
        // a job whose touch-sets covered every placement, i.e. the ones
        // after which everything unreferenced should have been released.
        // (`None` in headless embedders without the diagnostics plugin.)
        if let Some(metrics) = generator_caches.metrics.as_deref_mut() {
            metrics.incr(crate::diagnostics::names::RUNTIME_FULL_REBUILD_COUNT);
        }
    }

    let line = format!(
        "World compile: {} unit(s), {} entities, {:.1} ms over {} frame(s){}",
        job.units_built,
        job.entities_spawned,
        job.work.as_secs_f64() * 1000.0,
        job.frames,
        if job.full { " (full)" } else { "" },
    );
    info!("{line}");
    let now = generator_caches.time.elapsed_secs_f64();

    // The compile part of the world digest (#1146): the placement
    // fingerprints in index order, plus the entity count this job actually
    // produced. The count is the derived half and the one that matters - a
    // scatter's slope accept/reject (#1132) changes how many instances land,
    // so two peers that read the same record and placed a different number of
    // trees disagree here even though their records are identical.
    let compile_digest = crate::world_digest::compile_digest(
        generator_caches
            .world
            .units
            .iter()
            .map(|u| u.fingerprint.as_deref()),
        job.entities_spawned,
    );
    if let Some(digest) = generator_caches.digest.as_deref_mut() {
        digest.retarget(crate::world_digest::record_fingerprint(record));
        digest.compile = Some(compile_digest);
    }

    generator_caches.session_log.info(
        now,
        crate::diagnostics::event::EventPayload::WorldCompileCompleted {
            entity_count: job.entities_spawned,
            duration_secs: job.work.as_secs_f64(),
            digest: compile_digest,
            skipped_placements: job.skipped_units,
        },
    );
    // A budget stop is a user-facing fact (#1211), not a console line: the
    // resource feeds one toast and the World Editor footer, and a later
    // compile that builds everything clears it.
    if job.skipped_units > 0 {
        commands.insert_resource(super::super::WorldCompileTruncated {
            skipped_placements: job.skipped_units,
            first_skipped_index: job.skipped_from,
            announced: false,
        });
    } else {
        commands.remove_resource::<super::super::WorldCompileTruncated>();
    }

    // Unblock the loading gate: the world this record describes exists.
    // Idempotent on later jobs; removed by `ui::logout::cleanup_on_logout`.
    commands.insert_resource(super::super::WorldCompiled);
}

/// Diff the record against [`CompiledWorld`] and (re)build the job
/// queue. See the module docs for the full / incremental split.
///
/// A Shape node's grammar status names the placement and seed of a copy
/// that draws nothing, and a copy of the node writes it as it is built
/// (#1505). So where an incremental plan finds a placement pointed at
/// another generator, the statuses of the one it placed before are written
/// anew from the placements as they are, without building a copy of it
/// ([`ShapeMeshCache::statuses_under`]); and the statuses of a generator no
/// placement places any more are forgotten, whatever the plan.
#[allow(clippy::too_many_arguments)]
fn plan_job(
    commands: &mut Commands,
    existing: &Query<(Entity, Option<&PlacementUnit>), With<RoomEntity>>,
    record: &RoomRecord,
    heightmap_changed: bool,
    moved: Option<&crate::terrain::GroundArea>,
    room_water: crate::water::bodies::RoomWater,
    world: &mut CompiledWorld,
    job: &mut CompileJob,
    water_surfaces: &mut WaterSurfaces,
    shape_mesh: &mut ShapeMeshCache,
) {
    // What each generator is drawn with is read from the placements anew.
    shape_mesh.placements_changed();
    let placed_before = std::mem::take(&mut world.placed);
    let placed_now: Vec<Option<String>> = record
        .placements
        .iter()
        .map(|placement| job::placement_generator_ref(placement).map(str::to_owned))
        .collect();
    let placed: std::collections::HashSet<&str> =
        placed_now.iter().flatten().map(String::as_str).collect();

    // Indices whose spawned entities must be retired this plan. Filled
    // by the cursor abort + the diff below, then swept in one flat pass
    // over the `PlacementUnit` markers - anchor-recursive despawn alone
    // is NOT enough, because the gizmo detaches dragged prims from
    // their anchor hierarchy and the detachment outlives the drag
    // (pre-marker, rebuilding a gizmo-edited placement duplicated the
    // dragged subtree; a second water plane was the visible case).
    let mut retired: std::collections::HashSet<usize> = std::collections::HashSet::new();

    // Abort any mid-build unit first: its fingerprint was never
    // committed, so the diff below naturally re-queues it against the
    // *current* record.
    if let Some(active) = job.0.as_mut()
        && let Some(cursor) = active.cursor.take()
    {
        commands.entity(cursor.anchor).try_despawn();
        water_surfaces.retire(cursor.index, commands);
        retired.insert(cursor.index);
    }

    // One generator scan + one terrain serialisation for the whole pass
    // (#673): `room_water` - the room's water as drawn, its sea and its
    // lakes or Berlin's own bodies - feeds both the fingerprints below
    // and (via the job) `start_unit`'s dry-land walk during the execute
    // slices.
    let play_roster = std::sync::Arc::new(crate::play::PlayRoster::of(record));
    let fp_pass = FingerprintPass::new(record, &room_water, &play_roster);

    let len = record.placements.len();
    // Full when the heightmap was swapped (every snapped transform
    // sampled the old surface), when the placement count SHRANK
    // (removal shifts the indices of everything after the removed
    // entry, and indices are unit identity - `PlacementMarker` values
    // on surviving anchors would go stale), or on the first compile
    // for this world (empty `CompiledWorld`; full coverage is what
    // keeps the end-of-job cache GC and the full-rebuild metric sound
    // after a logout / attract teardown reset it).
    //
    // Count GROWTH is deliberately NOT full (#979): every live-record
    // mutation appends (`placements.push` - no call site inserts
    // mid-list), so existing indices keep their placements, their
    // fingerprints match, and the diff below no-ops them. Only the new
    // tail queues - which is what stops the whole room from blinking
    // out (flat despawn, multi-frame sliced respawn) every time an
    // item is dropped in from the catalogue or inventory, for the
    // owner and for every peer receiving the record broadcast. If a
    // mid-list insert is ever added, it must NOT ride this path
    // unaudited: a shifted unit that survives on a matching
    // fingerprint keeps its index-seeded Grid `random_yaw` stream
    // (`step_unit` seeds off the placement index), silently diverging
    // from what a from-scratch compile of the same record produces.
    let full = heightmap_changed || world.units.len() > len || world.units.is_empty();
    let mut queue: VecDeque<QueuedUnit> = VecDeque::new();

    if full {
        // Flat sweep of everything (marker-blind): also catches spawns
        // that never carried a unit marker, e.g. world-space particles
        // and one-shot audio voices.
        for (e, _) in existing.iter() {
            commands.entity(e).try_despawn();
        }
        water_surfaces.planes.clear();
        // Every variant is judged anew against the room's bound on merged
        // meshes, in the placements' order (#1578).
        shape_mesh.room_replanned();
        world.units = (0..len).map(|_| CompiledUnit::default()).collect();
        for (index, placement) in record.placements.iter().enumerate() {
            queue.push_back(QueuedUnit {
                index,
                fingerprint: unit_fingerprint(record, index, placement, &fp_pass),
            });
        }
    } else {
        // Appended placements enter the diff as never-compiled units
        // (`None` fingerprint, no anchor), so the per-index loop below
        // treats "new" and "stale" uniformly: the new tail always
        // mismatches and queues, the untouched prefix never does.
        if world.units.len() < len {
            world.units.resize_with(len, CompiledUnit::default);
        }
        for (index, placement) in record.placements.iter().enumerate() {
            let fingerprint = unit_fingerprint(record, index, placement, &fp_pass);
            // Built as it is, and on ground that is where it was.
            if fingerprint.is_some()
                && world.units[index].fingerprint == fingerprint
                && !moved.is_some_and(|area| super::moved::stands_on(area, record, placement))
            {
                continue;
            }
            // Stale unit: retire its spawned tree and its water planes
            // now, so a later unit in this same job (e.g. a scatter
            // sampling the water registry) never sees the old state.
            // The anchor-recursive despawn handles the (common) intact
            // hierarchy a frame earlier than the flat sweep can see
            // newly-spawned children; the marker sweep below catches
            // anything reparented out of it.
            if let Some(anchor) = world.units[index].anchor.take() {
                commands.entity(anchor).try_despawn();
            }
            water_surfaces.retire(index, commands);
            world.units[index].fingerprint = None;
            retired.insert(index);
            queue.push_back(QueuedUnit { index, fingerprint });
        }

        // A placement pointed at another generator (#1505) is rebuilt as
        // the new one alone, and the generator it placed before keeps the
        // statuses its copies wrote - which may name that placement's seed
        // as one that draws nothing. Where the generator is still placed,
        // each of its Shape nodes the cache remembers to draw nothing with
        // some seed is given, here, the status a copy of it that draws
        // would write with the placements as they are - without building
        // one, since its first copy left may be a scatter of thousands.
        // Queued, so a status a unit built after this plan writes comes
        // after it. (A generator placed no more loses its statuses below.)
        let mut rewritten: std::collections::HashSet<&str> = std::collections::HashSet::new();
        let mut statuses = Vec::new();
        for (index, now) in placed_now.iter().enumerate() {
            let Some(Some(was)) = placed_before.get(index) else {
                continue;
            };
            if now.as_deref() != Some(was.as_str())
                && placed.contains(was.as_str())
                && rewritten.insert(was.as_str())
            {
                statuses.extend(shape_mesh.statuses_under(record, was));
            }
        }
        if !statuses.is_empty() {
            commands.queue(move |ecs: &mut World| {
                if let Some(mut diagnostics) =
                    ecs.get_resource_mut::<super::super::grammar_diag::GrammarDiagnostics>()
                {
                    for (node, error) in statuses {
                        diagnostics.record(node, error);
                    }
                }
            });
        }

        // One flat ownership sweep for every retired unit. `try_despawn`
        // tolerates the overlap with the recursive anchor despawns
        // above (and with double-marked descendants).
        if !retired.is_empty() {
            for (e, unit) in existing.iter() {
                if unit.is_some_and(|u| retired.contains(&u.0)) {
                    commands.entity(e).try_despawn();
                }
            }
        }
    }

    // A generator no placement places any more draws nothing, and no copy
    // of it will write its statuses again: they go (#1505). Queued, so they
    // go before any status a unit built after this plan records.
    let mut unplaced: Vec<String> = placed_before
        .iter()
        .flatten()
        .filter(|was| !placed.contains(was.as_str()))
        .cloned()
        .collect();
    unplaced.sort_unstable();
    unplaced.dedup();
    if !unplaced.is_empty() {
        commands.queue(move |ecs: &mut World| {
            if let Some(mut statuses) =
                ecs.get_resource_mut::<super::super::grammar_diag::GrammarDiagnostics>()
            {
                statuses.forget_generators(&unplaced);
            }
        });
    }
    world.placed = placed_now;

    // The world is built again, in part or whole (#1988): the play kit's
    // runs end and its hunts reset on this count, not on a change tick of
    // the record that an edit building nothing would stamp too. Queued, so
    // the resource is made if a logout removed it.
    if full || !queue.is_empty() || !retired.is_empty() {
        commands.queue(|ecs: &mut World| {
            ecs.get_resource_or_init::<super::super::WorldRebuilds>()
                .bump();
        });
    }

    match job.0.as_mut() {
        // Replan of an in-flight job: the fresh diff already covers
        // everything the old queue still owed (uncommitted units have a
        // `None` fingerprint and always mismatch), so the queue is
        // replaced outright. Telemetry / touch-sets / spawn budget
        // accumulate across the replan, and `full` is sticky so the
        // end-of-job GC keeps full coverage.
        Some(active) => {
            active.queue = queue;
            active.full |= full;
            active.room_water = room_water;
            active.play_roster = play_roster;
            // What the record now keeps off is walked anew (#1776).
            active.keep_off = None;
        }
        None if queue.is_empty() => {}
        None => {
            let mut active = ActiveJob::new(queue, full, room_water);
            active.play_roster = play_roster;
            job.0 = Some(active);
        }
    }
}

/// Outcome of [`start_unit`]: simple units commit immediately, grid /
/// scatter units hand back a cursor for the slice loop to drive.
/// The cursor is boxed-by-variant-size standards large (it carries a
/// ChaCha RNG state), but the enum lives only for the duration of one
/// `start_unit` return - no arrays of it ever exist - so the size skew
/// clippy flags has no carrier to matter on.
#[allow(clippy::large_enum_variant)]
enum UnitStart {
    Committed(usize, CompiledUnit),
    InProgress(UnitCursor),
}

/// Begin one queued unit: resolve the anchor transform (snap /
/// dry-land walk), spawn the anchor, and either finish it on the spot
/// (`Absolute` / `Unknown`) or return the resume cursor for its cell
/// loop.
fn start_unit(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    queued: QueuedUnit,
    room_water: &crate::water::bodies::RoomWater,
    keep_off: &mut Option<super::job::KeepOff>,
) -> UnitStart {
    let index = queued.index;
    // Same reference-copy trick as `step_unit`: the placement borrows
    // the record, not `ctx`.
    let record = ctx.record;
    let placement = &record.placements[index];

    let (anchor_tf, snap, avoid_water) = match placement {
        Placement::Absolute {
            transform,
            snap_to_terrain,
            avoid_water,
            avoid_water_clearance,
            size,
            ..
        } => (
            transform_from_data(transform).with_scale(Vec3::ONE),
            *snap_to_terrain,
            super::pad::relocation_clearance(
                *avoid_water,
                avoid_water_clearance.0 * size.0,
                transform.scale.0[0],
            ),
        ),
        Placement::Scatter {
            bounds,
            snap_to_terrain,
            ..
        } => (
            super::scatter::scatter_anchor(bounds),
            *snap_to_terrain,
            None,
        ),
        // An instance set's anchor stands as a grid's does; its copies are
        // stood by the instance spawner, each on the ground under it
        // (#1643).
        Placement::Grid {
            transform,
            snap_to_terrain,
            ..
        }
        | Placement::Instances {
            transform,
            snap_to_terrain,
            ..
        } => (
            transform_from_data(transform).with_scale(Vec3::ONE),
            *snap_to_terrain,
            None,
        ),
        Placement::Unknown => {
            // Nothing to spawn; commit so the planner doesn't requeue.
            return UnitStart::Committed(
                index,
                CompiledUnit {
                    fingerprint: queued.fingerprint,
                    anchor: None,
                },
            );
        }
    };

    // Resolve Anchor world Y if snapped.
    let mut anchor_world_tf = anchor_tf;
    // A seeded world's place for a craft stands where the ground the compile
    // draws takes it - a jetty walked to its shore, placed at the water's
    // height - or is not drawn (#1782).
    if let Placement::Absolute {
        generator_ref,
        transform,
        snap_to_terrain,
        avoid_water,
        avoid_water_clearance,
        size,
        ..
    } = placement
        && let Some(hm_res) = ctx.heightmap
    {
        let tracks = crate::pds::find_terrain_config(record).map_or(&[][..], |t| &t.paths.tracks);
        match super::pad::place_stands(
            &super::pad::AnchorGround::new(hm_res, room_water),
            generator_ref,
            transform,
            *snap_to_terrain,
            *avoid_water,
            avoid_water_clearance.0 * size.0,
            tracks,
        ) {
            super::pad::PlaceStand::Not => {
                return UnitStart::Committed(
                    index,
                    CompiledUnit {
                        fingerprint: queued.fingerprint,
                        anchor: None,
                    },
                );
            }
            super::pad::PlaceStand::At(at) if !*snap_to_terrain => {
                anchor_world_tf.translation.x = at.x;
                anchor_world_tf.translation.z = at.z;
            }
            _ => {}
        }
    }
    if snap {
        if let Some(hm_res) = ctx.heightmap {
            // Water-avoiding placements slide to dry land before the
            // height sample (may move X/Z, preserves bearing), then off
            // over-steep ground (#905) - the safety net under the
            // derive-time proxy siting. Both walks are gated on the
            // seeded pipeline's `avoid_water` opt-in, so editor-authored
            // placements are never second-guessed. The editor walks an
            // anchor through the same function wherever it shows one
            // (#1399), so the two cannot disagree about where it stands.
            if let Some(clearance) = avoid_water {
                super::pad::relocate_snapped_anchor(
                    &super::pad::AnchorGround::new(hm_res, room_water),
                    &mut anchor_world_tf.translation,
                    clearance,
                );
            }
            // Absolute placements keep their authored Y as an offset
            // from the snapped terrain height (the seeded landmark
            // sinks its foundations 0.35 m); Scatter / Grid anchors
            // keep the historical replace semantics.
            let authored_y = if matches!(placement, Placement::Absolute { .. }) {
                anchor_world_tf.translation.y
            } else {
                0.0
            };
            // A seeded structure resolves against its whole footprint,
            // not the one point under its centre (#1008) - otherwise a
            // hillside tilts the building around that point and buries
            // its uphill wall. Everything else keeps the plain sample:
            // scatter instances re-sample per instance (they are point
            // objects), and an editor placement was positioned by hand
            // against exactly this height.
            //
            // Read through the shared resolver, not the heightmap: the
            // editor's preview, drag commit and snap toggle read the same
            // one, and a disagreement between them and this line lands in
            // the stored offset and compounds per drag (#1011).
            let ground = super::pad::snapped_ground_y(
                &hm_res.0,
                anchor_world_tf.translation.x,
                anchor_world_tf.translation.z,
                super::pad::snap_footing(placement),
            );
            anchor_world_tf.translation.y = ground + authored_y;
        } else {
            anchor_world_tf.translation.y = 0.0;
        }
    }

    // The unified outer Anchor entity. Every placement gets one, so a
    // top-level Cuboid and a deeply-nested fractal blueprint share the
    // same gizmo-friendly two-level layout: outer anchor at placement
    // pose, generator entity (and its descendants) at their own poses
    // beneath.
    let anchor = ctx
        .commands
        .spawn((
            anchor_world_tf,
            Visibility::default(),
            RigidBody::Static,
            PlacementMarker(index),
            RoomEntity,
            PlacementUnit(index),
        ))
        .id();

    match placement {
        Placement::Absolute {
            generator_ref,
            size,
            ..
        } => {
            // The name a world's games show and hide it by (#2020): the
            // whole placed tree under this anchor.
            ctx.commands
                .entity(anchor)
                .insert(crate::play::PlacedPiece(generator_ref.clone()));
            // One dispatch - atomic; a single blueprint stays the
            // smallest unit of work the slicer can schedule.
            dispatch_top_level(
                ctx,
                generator_ref,
                // The placement's own size goes in where a scattered copy's
                // does, on the root and not on the anchor, so the anchor
                // stays the plain pose the editor moves and the record
                // writes (#2080).
                Transform::from_scale(Vec3::splat(size.0)),
                anchor,
                &anchor_world_tf,
            );
            UnitStart::Committed(
                index,
                CompiledUnit {
                    fingerprint: queued.fingerprint,
                    anchor: Some(anchor),
                },
            )
        }
        // Its copies are drawn merged, over the frames after this one, by
        // the instance spawner (#1643): the unit is the anchor they hang
        // under, done here.
        Placement::Instances { .. } => {
            ctx.commands
                .entity(anchor)
                .insert(super::super::instances::InstanceSetRoot);
            UnitStart::Committed(
                index,
                CompiledUnit {
                    fingerprint: queued.fingerprint,
                    anchor: Some(anchor),
                },
            )
        }
        Placement::Grid { random_yaw, .. } => UnitStart::InProgress(UnitCursor {
            index,
            fingerprint: queued.fingerprint,
            anchor,
            anchor_world_tf,
            snap,
            kind: CursorKind::Grid {
                next_cell: 0,
                // Per-placement RNG so yaw stays deterministic across
                // peers without a user-facing seed field on Grid.
                rng: random_yaw.then(|| ChaCha8Rng::seed_from_u64(index as u64)),
            },
        }),
        Placement::Scatter {
            bounds,
            local_seed,
            count,
            naturalness,
            ..
        } => {
            // The biome filter's water, from the runtime registry as it
            // stands at unit start - placements that come before the
            // home-water spawn collapse to "no water" and the filter
            // accepts by default, exactly as in the monolithic pass: one
            // level read at the scatter's centre, as it always was, and a
            // lake's at each sample its reach takes in (#1727).
            let scatter_center_xz = match bounds {
                ScatterBounds::Circle { center, .. } => Vec2::new(center.0[0], center.0[1]),
                ScatterBounds::Rect { center, .. } => Vec2::new(center.0[0], center.0[1]),
            };
            // A built piece's pool counts where the ground at the centre
            // is no lower than its bottom (#1949).
            let centre_ground = ctx
                .heightmap
                .map(|hm| hm.world_height_at(scatter_center_xz.x, scatter_center_xz.y));
            let water = ctx
                .water_surfaces
                .for_scatter(scatter_center_xz, centre_ground);
            UnitStart::InProgress(UnitCursor {
                index,
                fingerprint: queued.fingerprint,
                anchor,
                anchor_world_tf,
                snap,
                kind: CursorKind::Scatter {
                    spawned: 0,
                    attempts: 0,
                    rng: ChaCha8Rng::seed_from_u64(*local_seed),
                    jitter_rng: Box::new(ChaCha8Rng::seed_from_u64(
                        local_seed ^ super::scatter::JITTER_SEED_SALT,
                    )),
                    clusters: super::scatter::cluster_centers(
                        bounds,
                        *count,
                        *local_seed,
                        naturalness.edge_falloff.0,
                    ),
                    water,
                    keep_off: keep_off
                        .get_or_insert_with(|| {
                            super::scatter::structure_exclusions(record, ctx.heightmap, room_water)
                                .into()
                        })
                        .clone(),
                },
            })
        }
        // `Unknown` returned `Committed` before the anchor spawn; the
        // other variants are covered by the arms above.
        Placement::Unknown => unreachable!("Unknown placements commit before the anchor spawn"),
    }
}

/// Drive the current unit's cell loop until it finishes or the slice
/// deadline passes. Cell-for-cell identical to the monolithic pass -
/// the cursor carries the RNG so resuming doesn't shift the stream.
fn step_unit(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    cursor: &mut UnitCursor,
    deadline: Instant,
) -> StepOutcome {
    // `ctx.record` is a shared reference field - copying it out gives a
    // borrow of the record itself, not of `ctx`, so the placement can
    // stay live across the `&mut ctx` dispatch calls below.
    let record = ctx.record;
    let placement = &record.placements[cursor.index];
    match (placement, &mut cursor.kind) {
        (
            Placement::Grid {
                generator_ref,
                counts,
                gaps,
                ..
            },
            CursorKind::Grid { next_cell, rng },
        ) => {
            let [cx, cy, cz] = *counts;
            let total = cx as u64 * cy as u64 * cz as u64;
            let [gx, gy, gz] = gaps.0;
            let start_x = -((cx as f32 - 1.0) * gx) / 2.0;
            let start_y = -((cy as f32 - 1.0) * gy) / 2.0;
            let start_z = -((cz as f32 - 1.0) * gz) / 2.0;

            while *next_cell < total {
                if budget_exceeded(*ctx.entities_spawned, ctx.budget_warned) {
                    return StepOutcome::Done;
                }
                if Instant::now() >= deadline {
                    return StepOutcome::Yielded;
                }
                // Linear → (ix, iy, iz) in the monolithic loop's order.
                let cell = *next_cell;
                let ix = (cell / (cy as u64 * cz as u64)) as u32;
                let iy = ((cell / cz as u64) % cy as u64) as u32;
                let iz = (cell % cz as u64) as u32;
                *next_cell += 1;

                let local_x = start_x + (ix as f32) * gx;
                let local_y = start_y + (iy as f32) * gy;
                let local_z = start_z + (iz as f32) * gz;

                let mut final_local_y = local_y;
                if cursor.snap {
                    let world_pos = cursor
                        .anchor_world_tf
                        .transform_point(Vec3::new(local_x, 0.0, local_z));
                    let world_y = ctx
                        .heightmap
                        .map(|hm| hm.world_height_at(world_pos.x, world_pos.z))
                        .unwrap_or(0.0);
                    let local_snapped = cursor
                        .anchor_world_tf
                        .compute_affine()
                        .inverse()
                        .transform_point3(Vec3::new(world_pos.x, world_y, world_pos.z));
                    final_local_y = local_snapped.y + local_y;
                }

                let rotation = if let Some(rng) = rng.as_mut() {
                    let yaw = unit_f32(rng) * std::f32::consts::PI;
                    Quat::from_rotation_y(yaw)
                } else {
                    Quat::IDENTITY
                };
                // Per-cell placement transform composes on top of the
                // generator's own root transform inside
                // `dispatch_top_level`. Yaw spins each cell around its
                // own Y axis so identical blueprints don't all face the
                // same way.
                let cell_tf =
                    Transform::from_xyz(local_x, final_local_y, local_z).with_rotation(rotation);
                // A cell is a copy, and a small one is cut by distance (#1480).
                ctx.begin_copy(generator_ref, &cell_tf);
                // The copies of one column share a spinner's clock (it
                // reads where a copy stands across the ground); their
                // lights are told apart by their layer.
                ctx.grid_layer = iy;
                dispatch_top_level(
                    ctx,
                    generator_ref,
                    cell_tf,
                    cursor.anchor,
                    &cursor.anchor_world_tf,
                );
                ctx.grid_layer = 0;
                ctx.end_copy(generator_ref);
            }
            StepOutcome::Done
        }
        (
            Placement::Scatter {
                generator_ref,
                bounds,
                count,
                biome_filter,
                random_yaw,
                avoid_urban,
                float_on_water,
                naturalness,
                ..
            },
            CursorKind::Scatter {
                spawned,
                attempts,
                rng,
                jitter_rng,
                clusters,
                water,
                keep_off,
            },
        ) => {
            let terrain_cfg = crate::pds::find_terrain_config(ctx.record);
            let max_attempts = count.saturating_mul(10).max(*count);

            let urban_exclusions = super::scatter::urban_exclusions(ctx.record, *avoid_urban);
            let tree_clearance =
                super::scatter::tree_clearance(ctx.record, generator_ref, ctx.heightmap);
            let filters = super::scatter::SampleFilters {
                biome_filter,
                terrain_cfg,
                water: &*water,
                urban_exclusions: &urban_exclusions,
                // `1 - normal.y` cutoff resolved once per unit (#912) - the
                // trigonometry would otherwise be paid per sample.
                slope_cutoff: super::scatter::slope_cutoff(naturalness),
                tree_clearance,
            };

            while *spawned < *count && *attempts < max_attempts {
                if budget_exceeded(*ctx.entities_spawned, ctx.budget_warned) {
                    return StepOutcome::Done;
                }
                if Instant::now() >= deadline {
                    return StepOutcome::Yielded;
                }
                *attempts += 1;
                let Some((world_x, mut world_y, world_z)) = super::scatter::try_sample(
                    bounds,
                    naturalness,
                    clusters,
                    rng,
                    ctx.heightmap,
                    &filters,
                ) else {
                    continue;
                };
                // A copy in a seeded footprint or on the arrival's ground is
                // suppressed (#1776): it spends its slot and its jitter draws
                // as if grown, and grows nothing - so every other copy keeps
                // its place and its pose.
                if super::scatter::inside_any(keep_off, world_x, world_z) {
                    super::scatter::instance_jitter(jitter_rng, naturalness);
                    *spawned += 1;
                    continue;
                }
                // Floating cover (#914) rides the water surface instead of
                // the submerged terrain the sample landed on. `max` so a
                // sample on dry shore keeps its bank height - floating only
                // ever lifts, it never sinks an instance into the ground.
                let mut afloat = false;
                if *float_on_water
                    && let Some(wl) =
                        crate::water::bodies::WaterAt::water_at(&*water, world_x, world_z)
                {
                    afloat = wl > world_y;
                    world_y = world_y.max(wl);
                }
                // The ground's slope under the copy, in the anchor's frame,
                // for `ground_tilt` (#1765): level where the copy floats -
                // water is level - and where there is no ground to read.
                let ground = match ctx.heightmap {
                    Some(hm) if naturalness.ground_tilt.0 > 0.0 && !afloat => {
                        cursor.anchor_world_tf.rotation.inverse() * hm.normal_at(world_x, world_z)
                    }
                    _ => Vec3::Y,
                };

                // Make scatter children of the anchor so grabbing the
                // gizmo moves the whole forest live.
                let local_pos = cursor
                    .anchor_world_tf
                    .compute_affine()
                    .inverse()
                    .transform_point3(Vec3::new(world_x, world_y, world_z));
                // One fixed group of draws from the side stream, taken
                // whether or not the knobs are on, so any of them can be
                // toggled without disturbing the others (#912).
                let jitter = super::scatter::instance_jitter(jitter_rng, naturalness);
                let cell_tf = super::scatter::instance_pose(
                    local_pos,
                    &jitter,
                    *random_yaw,
                    naturalness,
                    ground,
                );

                // A small scattered copy is cut by distance (#1480).
                ctx.begin_copy(generator_ref, &cell_tf);
                ctx.individual = naturalness.individual(*spawned);
                dispatch_top_level(
                    ctx,
                    generator_ref,
                    cell_tf,
                    cursor.anchor,
                    &cursor.anchor_world_tf,
                );
                ctx.individual = 0;
                ctx.end_copy(generator_ref);
                *spawned += 1;
            }

            if *spawned < *count {
                debug!(
                    "Scatter `{}` placed {}/{} points",
                    generator_ref, spawned, count
                );
            }
            StepOutcome::Done
        }
        // A cursor only exists for Grid / Scatter, and a record change
        // replans (aborting the cursor) before the placement kind could
        // differ - but stay total rather than panicking the frame loop.
        _ => StepOutcome::Done,
    }
}

#[cfg(test)]
mod tests {
    //! Planner-level ECS coverage (#979): what a replan tears down. The
    //! fingerprint inputs are unit-tested in [`super::super::job`]; these
    //! tests drive the real [`compile_room_record`] system in a minimal
    //! headless app and watch anchor entities across record edits - the
    //! entity-identity view of "the room must not blink when an item is
    //! appended, and must still rebuild wholesale when one is removed".

    use std::collections::HashMap;
    use std::sync::Arc;

    use super::*;
    use crate::pds::{Environment, Fp, Fp3, Fp4, Generator, GeneratorKind, TransformData};

    fn test_placement(x: f32) -> Placement {
        Placement::Absolute {
            generator_ref: "box".to_string(),
            transform: TransformData {
                translation: Fp3([x, 0.0, 0.0]),
                rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        }
    }

    fn test_record(placements: usize) -> RoomRecord {
        let mut generators = HashMap::new();
        generators.insert("box".to_string(), Generator::default_cuboid());
        RoomRecord {
            lex_type: "network.symbios.room".to_string(),
            environment: Environment::default(),
            generators,
            placements: (0..placements)
                .map(|i| test_placement(i as f32 * 4.0))
                .collect(),
            traits: HashMap::new(),
            contact_effects: Default::default(),
            default_landing: None,
            geo_source: None,
            identity: None,
            grown: None,
            opaque_refs: Default::default(),
            saved: Default::default(),
        }
    }

    /// A headless app carrying exactly the resources
    /// [`compile_room_record`]'s signature demands - no render, no
    /// terrain, no heightmap (`heightmap_changed` stays `false`, so the
    /// only full-rebuild triggers reachable here are the ones under
    /// test: first compile and count shrink).
    fn compile_app(record: RoomRecord) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<Image>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<crate::weathered::WeatheredMaterial>();
        app.init_asset::<WaterMaterial>();
        app.init_resource::<crate::world_builder::lsystem::LSystemMaterialCache>();
        app.init_resource::<crate::world_builder::lsystem::LSystemMeshCache>();
        app.init_resource::<crate::world_builder::shape::ShapeMaterialCache>();
        app.init_resource::<crate::world_builder::shape::ShapeMeshCache>();
        app.init_resource::<crate::world_builder::prim_cache::PrimMeshCache>();
        app.init_resource::<crate::world_builder::prim_cache::PrimMaterialCache>();
        app.init_resource::<bevy_symbios_shape::cache::ShapeMeshCache>();
        app.init_resource::<crate::world_builder::spatial_audio::BakedAudioCache>();
        app.insert_resource(crate::world_builder::fresh_texture_cache());
        app.init_resource::<CompiledWorld>();
        app.init_resource::<CompileJob>();
        app.init_resource::<WaterSurfaces>();
        app.init_resource::<BlobImageCache>();
        app.init_resource::<crate::world_builder::audio_resolver::BlobAudioCache>();
        app.init_resource::<crate::diagnostics::SessionLog>();
        app.insert_resource(LiveRoomRecord(record));
        app.add_systems(Update, compile_room_record);
        app
    }

    /// Update until the in-flight job drains. Panics rather than loops
    /// forever - a queue that never empties is itself a failure.
    fn settle(app: &mut App) {
        for _ in 0..64 {
            app.update();
            if app.world().resource::<CompileJob>().0.is_none() {
                return;
            }
        }
        panic!("compile job did not settle within 64 frames");
    }

    /// The Shape geometry cache the compile keeps.
    fn shape_cache(app: &App) -> &ShapeMeshCache {
        app.world().resource::<ShapeMeshCache>()
    }

    /// How many variants that draw nothing the Shape cache remembers.
    fn remembered_failures(app: &App) -> usize {
        shape_cache(app).failures.values().map(HashMap::len).sum()
    }

    fn unit_anchors(app: &App) -> Vec<Option<Entity>> {
        app.world()
            .resource::<CompiledWorld>()
            .units
            .iter()
            .map(|u| u.anchor)
            .collect()
    }

    /// Every spawned entity claimed by a placement unit, with its index.
    fn unit_members(app: &mut App) -> Vec<(Entity, usize)> {
        app.world_mut()
            .query::<(Entity, &PlacementUnit)>()
            .iter(app.world())
            .map(|(e, u)| (e, u.0))
            .collect()
    }

    /// #2020: a running area's node carries its item's name, at the root
    /// of its tree or nested in it, and draws nothing; an absolute
    /// placement's anchor carries the name of the item it places, by which a
    /// game shows and hides it, and a scattered copy's carries none.
    #[test]
    fn an_area_is_known_by_its_item_and_an_absolute_anchor_by_its_name() {
        use crate::for_tests::{absolute, area, record, scatter};
        use crate::play::{PlacedPiece, PlayArea, PlayZone};
        let mut tower = Generator::default_cuboid();
        tower.children.push(area());
        let record = record(
            vec![("plate", area()), ("tower", tower)],
            vec![absolute("plate"), absolute("tower"), scatter("plate")],
        );
        let mut app = compile_app(record);
        app.init_resource::<crate::play::looks::LookAssets>();
        settle(&mut app);

        let world = app.world_mut();
        let mut areas = world.query::<(&PlayArea, Option<&Children>, Has<PlayZone>)>();
        let mut seen: Vec<(String, usize, Vec<usize>)> = areas
            .iter(world)
            .map(|(area, children, zone)| {
                assert!(children.is_none() && !zone, "an area draws nothing");
                (area.name.clone(), area.placement, area.path.clone())
            })
            .collect();
        seen.sort();
        assert_eq!(
            seen,
            vec![("plate".into(), 0, vec![]), ("tower".into(), 1, vec![0])]
        );
        let mut anchors =
            world.query::<(&PlacementUnit, Option<&PlacedPiece>, Has<PlacementMarker>)>();
        let mut named: Vec<(usize, Option<String>)> = anchors
            .iter(world)
            .filter(|(_, _, anchor)| *anchor)
            .map(|(unit, placed, _)| (unit.0, placed.map(|placed| placed.0.clone())))
            .collect();
        named.sort();
        named.dedup();
        assert_eq!(
            named,
            vec![
                (0, Some("plate".into())),
                (1, Some("tower".into())),
                (2, None)
            ]
        );
    }

    /// #1988: the dispatch gives a running play piece its marker and its
    /// default look, and leaves an inert one (a scattered copy, a zone with
    /// no course) the bare anchor it was, but for a zone's World Editor
    /// outline (#1990, the test below); a zone whose look is `none` runs
    /// with no frame, and one whose look is `ring` with its one hoop
    /// (#1991). Each marker sits on the node the roster names.
    #[test]
    fn running_play_pieces_get_markers_and_looks_and_inert_ones_stay_bare() {
        use crate::for_tests::{absolute, record, scatter, token, zone};
        use crate::pds::{ZoneLook, ZoneRole};
        use crate::play::{PlayPiece, PlayRoster, PlayZone};
        let with = |mut generator: Generator, edit: &dyn Fn(&mut crate::pds::ZoneParams)| {
            if let GeneratorKind::Zone(params) = &mut generator.kind {
                edit(params);
            }
            generator
        };
        let mut start = with(zone("loop"), &|p| p.role = ZoneRole::Start);
        start.children.push(Generator::default_cuboid());
        start.children.push(token("gold"));
        let bare = with(zone("loop"), &|p| p.look = ZoneLook::None);
        let ring = with(zone("loop"), &|p| p.look = ZoneLook::Ring);
        let record = record(
            vec![
                ("start", start),
                ("coin", token("gold")),
                ("bare", bare),
                ("inert", zone("")),
                ("ring", ring),
            ],
            vec![
                absolute("start"),
                absolute("coin"),
                scatter("coin"),
                absolute("bare"),
                absolute("inert"),
                absolute("ring"),
            ],
        );
        let roster = PlayRoster::of(&record);
        let mut app = compile_app(record);
        app.init_resource::<crate::play::looks::LookAssets>();
        settle(&mut app);

        let world = app.world_mut();
        let mut nodes = world.query::<(
            &crate::world_builder::PrimMarker,
            &PlacementUnit,
            Option<&PlayZone>,
            Option<&PlayPiece>,
            Option<&Children>,
        )>();
        let mut seen = Vec::new();
        for (marker, unit, zone, piece, children) in nodes.iter(world) {
            if unit.0 == 2 {
                continue;
            }
            let kind = match (&marker.generator_ref[..], marker.path.as_slice()) {
                ("start", []) | ("coin", []) | ("bare", []) | ("inert", []) | ("ring", []) => {
                    "root"
                }
                ("start", [1]) => "nested coin",
                _ => continue,
            };
            let active = roster.is_active(unit.0, &marker.path);
            assert_eq!(
                active,
                zone.is_some() || piece.is_some(),
                "{} {:?} of unit {}: the marker follows the roster",
                marker.generator_ref,
                marker.path,
                unit.0
            );
            let looks = children.map_or(0, |children| {
                children
                    .iter()
                    .filter(|child| world.get::<Mesh3d>(*child).is_some())
                    .count()
            });
            seen.push((marker.generator_ref.clone(), kind, unit.0, active, looks));
        }
        seen.sort();
        assert_eq!(
            seen,
            vec![
                ("bare".into(), "root", 3, true, 0),
                ("coin".into(), "root", 1, true, 1),
                ("inert".into(), "root", 4, false, 0),
                // The ring's one amber hoop.
                ("ring".into(), "root", 5, true, 1),
                ("start".into(), "nested coin", 0, true, 1),
                // An arch's two posts and beam, and the cube hung below.
                ("start".into(), "root", 0, true, 4),
            ]
        );
        // The ring's hoop carries its built paint, for the glow and the dim.
        let mut zones = world.query::<(&crate::world_builder::PrimMarker, &Children)>();
        let ring_paints: Vec<crate::play::looks::Paint> = zones
            .iter(world)
            .filter(|(marker, _)| marker.generator_ref == "ring" && marker.path.is_empty())
            .flat_map(|(_, children)| children.iter())
            .filter_map(|child| world.get::<crate::play::looks::FramePaint>(child))
            .map(|paint| paint.0)
            .collect();
        assert_eq!(ring_paints, vec![crate::play::looks::Paint::Gate]);
        // The scattered coins (unit 2): bare anchors, every one.
        let mut copies = world.query::<(&PlacementUnit, Option<&PlayPiece>)>();
        let scattered: Vec<bool> = copies
            .iter(world)
            .filter(|(unit, _)| unit.0 == 2)
            .map(|(_, piece)| piece.is_some())
            .collect();
        assert!(!scattered.is_empty() && scattered.iter().all(|piece| !piece));

        // The play kit's rebuild signal: the first build counts, a record
        // change that rebuilds nothing does not, a removal does.
        let rebuilds = |app: &App| {
            app.world()
                .resource::<crate::world_builder::WorldRebuilds>()
                .count()
        };
        assert_eq!(rebuilds(&app), 1, "the first build counts");
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .set_changed();
        settle(&mut app);
        assert_eq!(rebuilds(&app), 1, "a plan that rebuilds nothing");
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements
            .pop();
        settle(&mut app);
        assert_eq!(rebuilds(&app), 2, "a removal counts");
    }

    /// #1990: every zone node of a room carries its outline for the World
    /// Editor - a running one, one with no course and a scattered copy alike,
    /// each saying whether it runs - and a collectible none.
    #[test]
    fn every_zone_node_carries_its_outline_running_or_not() {
        use crate::for_tests::{absolute, record, scatter, token, zone};
        use crate::pds::ZoneRole;
        use crate::play::outline::ZoneOutline;
        let mut gate = zone("loop");
        if let GeneratorKind::Zone(params) = &mut gate.kind {
            params.order = 4;
        }
        let record = record(
            vec![("gate", gate), ("inert", zone("")), ("coin", token("gold"))],
            vec![
                absolute("gate"),
                absolute("inert"),
                scatter("gate"),
                absolute("coin"),
            ],
        );
        let mut app = compile_app(record);
        app.init_resource::<crate::play::looks::LookAssets>();
        settle(&mut app);
        let world = app.world_mut();
        let mut outlines = world.query::<(&PlacementUnit, &ZoneOutline)>();
        let mut seen: Vec<(usize, bool)> = outlines
            .iter(world)
            .map(|(unit, outline)| {
                assert_eq!(outline.role, ZoneRole::Gate);
                assert_eq!(outline.volume.size, Vec3::new(6.0, 4.0, 2.0));
                (unit.0, outline.runs)
            })
            .collect();
        seen.sort();
        seen.dedup();
        assert_eq!(
            seen,
            vec![(0, true), (1, false), (2, false)],
            "the placed gate runs; the nameless zone and the scattered copies do not"
        );
    }

    /// #1988 critic M1: a world holding a piece a newer client wrote (here a
    /// zone with a field this build does not know) counts no rebuild for a
    /// plan that rebuilds nothing. Its unit's fingerprint was `None`, so
    /// every stamp of the record - an edit to the sky, a peer's edit far
    /// away - rebuilt it and ended every visitor's run.
    #[test]
    fn a_newer_clients_piece_counts_no_rebuild_for_a_plan_that_builds_nothing() {
        use crate::for_tests::{absolute, record};
        let newer: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.zone",
            "course": "loop",
            "laps": 3,
        }))
        .expect("a newer zone reads");
        let mut app = compile_app(record(
            vec![("box", Generator::default_cuboid()), ("newer", newer)],
            vec![absolute("box"), absolute("newer")],
        ));
        settle(&mut app);
        let rebuilds = |app: &App| {
            app.world()
                .resource::<crate::world_builder::WorldRebuilds>()
                .count()
        };
        assert_eq!(rebuilds(&app), 1, "the first build counts");
        for _ in 0..3 {
            app.world_mut()
                .resource_mut::<LiveRoomRecord>()
                .set_changed();
            settle(&mut app);
        }
        assert_eq!(rebuilds(&app), 1, "three plans that rebuild nothing");
    }

    /// #1686: a room's parts are drawn under the weather - every mesh the
    /// compile spawns is a part's material that weathers, none a plain one.
    #[test]
    fn a_room_s_parts_weather() {
        let mut app = compile_app(test_record(2));
        settle(&mut app);
        let world = app.world_mut();
        let mut parts = world.query::<&MeshMaterial3d<crate::weathered::WeatheredMaterial>>();
        let handles: Vec<_> = parts.iter(world).map(|m| m.0.clone()).collect();
        assert!(!handles.is_empty(), "the room draws parts");
        let materials = world.resource::<Assets<crate::weathered::WeatheredMaterial>>();
        for handle in &handles {
            let material = materials.get(handle).expect("a live material");
            assert!(material.extension.weathers, "a room's part weathers");
        }
        let mut plain = world.query::<&MeshMaterial3d<StandardMaterial>>();
        assert_eq!(plain.iter(world).count(), 0, "no part is left plain");
    }

    /// #1512: a turned rect scatter's anchor - the frame its copies hang
    /// from, and face by when they keep no yaw of their own - turns as the
    /// sampler lays the rect out. Its X ran mirrored from the rect's.
    #[test]
    fn a_turned_rect_scatters_anchor_turns_as_the_rect_is_laid_out() {
        let rotation = 0.6;
        let mut record = test_record(0);
        record.placements = vec![Placement::Scatter {
            generator_ref: "box".to_string(),
            bounds: ScatterBounds::Rect {
                center: crate::pds::Fp2([10.0, -4.0]),
                extents: crate::pds::Fp2([40.0, 5.0]),
                rotation: Fp(rotation),
            },
            count: 4,
            local_seed: 7,
            biome_filter: Default::default(),
            snap_to_terrain: false,
            random_yaw: false,
            avoid_urban: false,
            float_on_water: false,
            naturalness: Default::default(),
        }];
        let mut app = compile_app(record);
        settle(&mut app);
        let anchor = unit_anchors(&app)[0].expect("the scatter spawned its anchor");
        let turn = app
            .world()
            .get::<Transform>(anchor)
            .expect("the anchor has a transform")
            .rotation;
        let (x, z) = super::super::scatter::rect_point([0.0, 0.0], rotation, 1.0, 0.0);
        let along = turn * Vec3::X;
        assert!(
            (along - Vec3::new(x, 0.0, z)).length() < 1e-5,
            "the anchor's X runs along {along}, the rect's along ({x}, 0, {z})"
        );
    }

    #[test]
    fn append_keeps_existing_units_alive() {
        let mut app = compile_app(test_record(3));
        settle(&mut app);
        let anchors_before = unit_anchors(&app);
        assert_eq!(anchors_before.len(), 3);
        assert!(anchors_before.iter().all(|a| a.is_some()));
        let members_before = unit_members(&mut app);
        assert!(!members_before.is_empty());

        // The catalogue / inventory drop shape: one appended placement.
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements
            .push(test_placement(99.0));
        settle(&mut app);

        let anchors_after = unit_anchors(&app);
        assert_eq!(anchors_after.len(), 4);
        // The prefix anchors are the SAME entities - never despawned,
        // never respawned. `Entity` equality includes the generation,
        // so a despawn recycled into the same slot would still fail.
        assert_eq!(
            &anchors_after[..3],
            &anchors_before[..],
            "append must not touch existing units"
        );
        // Their whole spawned trees survive too, not just the anchors.
        for (entity, index) in &members_before {
            assert!(
                app.world().get_entity(*entity).is_ok(),
                "unit {index} member despawned by an append"
            );
        }
        assert!(anchors_after[3].is_some(), "appended unit must compile");
    }

    /// #1976: a replan request builds every unit again from nothing - every
    /// anchor new, every old member gone - without stamping the record,
    /// whose stamp the undo capture, the peer broadcast and the ambient
    /// settle window read as an edit; and a frame with no request after it
    /// builds nothing.
    #[test]
    fn a_replan_request_rebuilds_every_unit_without_stamping_the_record() {
        let mut app = compile_app(test_record(3));
        app.init_resource::<super::super::job::ReplanRequest>();
        settle(&mut app);
        let anchors_before = unit_anchors(&app);
        let members_before = unit_members(&mut app);
        let stamped = app
            .world()
            .get_resource_change_ticks::<LiveRoomRecord>()
            .expect("the record")
            .changed;

        app.world_mut()
            .resource_mut::<super::super::job::ReplanRequest>()
            .request();
        settle(&mut app);

        assert!(
            !app.world()
                .resource::<super::super::job::ReplanRequest>()
                .is_pending(),
            "the request was not taken"
        );
        let anchors_after = unit_anchors(&app);
        assert_eq!(anchors_after.len(), 3);
        for (before, after) in anchors_before.iter().zip(&anchors_after) {
            assert!(after.is_some(), "a unit was not built again");
            assert_ne!(before, after, "a unit was kept, not built again");
        }
        for (entity, index) in &members_before {
            assert!(
                app.world().get_entity(*entity).is_err(),
                "unit {index} kept a member from before the replan"
            );
        }
        assert_eq!(
            app.world()
                .get_resource_change_ticks::<LiveRoomRecord>()
                .expect("the record")
                .changed,
            stamped,
            "the replan stamped LiveRoomRecord"
        );

        let anchors_settled = unit_anchors(&app);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(
            unit_anchors(&app),
            anchors_settled,
            "it rebuilt again unasked"
        );
    }

    #[test]
    fn append_to_an_empty_room_compiles() {
        // 0 → 1 rides the first-compile (empty `CompiledWorld`) full
        // path; there is nothing to preserve, but the drop must build.
        let mut app = compile_app(test_record(0));
        settle(&mut app);
        assert!(unit_anchors(&app).is_empty());

        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements
            .push(test_placement(0.0));
        settle(&mut app);

        let anchors = unit_anchors(&app);
        assert_eq!(anchors.len(), 1);
        assert!(anchors[0].is_some());
    }

    #[test]
    fn removal_still_rebuilds_wholesale() {
        // Removal shifts every later index, so index identity is void:
        // the shrink must tear the whole compiled world down and rebuild
        // it under the new indices.
        let mut app = compile_app(test_record(3));
        settle(&mut app);
        let anchors_before = unit_anchors(&app);

        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements
            .remove(0);
        settle(&mut app);

        let anchors_after = unit_anchors(&app);
        assert_eq!(anchors_after.len(), 2);
        assert!(anchors_after.iter().all(|a| a.is_some()));
        for anchor in anchors_before.iter().flatten() {
            assert!(
                app.world().get_entity(*anchor).is_err(),
                "stale anchor survived a shrink"
            );
        }
    }

    #[test]
    fn content_edit_after_append_stays_scoped() {
        // Composition check: an append followed by a transform edit of
        // one OLD unit rebuilds that unit alone - the append must not
        // have wedged the diff's index bookkeeping.
        let mut app = compile_app(test_record(2));
        settle(&mut app);
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements
            .push(test_placement(99.0));
        settle(&mut app);
        let anchors_before = unit_anchors(&app);
        assert_eq!(anchors_before.len(), 3);

        {
            let mut record = app.world_mut().resource_mut::<LiveRoomRecord>();
            let Placement::Absolute { transform, .. } = &mut record.0.placements[1] else {
                panic!("test record uses Absolute placements");
            };
            transform.translation.0[2] += 5.0;
        }
        settle(&mut app);

        let anchors_after = unit_anchors(&app);
        assert_eq!(anchors_after[0], anchors_before[0], "unit 0 untouched");
        assert_eq!(anchors_after[2], anchors_before[2], "unit 2 untouched");
        assert_ne!(anchors_after[1], anchors_before[1], "unit 1 rebuilt");
    }

    /// #1586, #1724: a region built from real Berlin draws its own bodies
    /// of water in place of the record's sea, each at its own level over its
    /// own cells, whatever height its record gives the layer; any other
    /// region its sea at the record's. Only the terrain's own water gives
    /// way: water hung lower in the tree keeps its height and rectangle, as
    /// the room's water (`room_water_level`) never reads it.
    #[test]
    fn a_berlin_regions_water_is_drawn_as_its_own_bodies() {
        let planes = |ground: Option<crate::terrain::geo::GeoGround>, nested: bool| {
            let mut record = test_record(0);
            let mut terrain = Generator::from_kind(GeneratorKind::Terrain(Default::default()));
            let mut water = Generator::from_kind(GeneratorKind::Water {
                surface: Default::default(),
            });
            if nested {
                // A pool on a platform: water as the child of a box.
                water.transform.translation = Fp3([0.0, 5.0, 0.0]);
                let mut platform = Generator::default_cuboid();
                platform.children.push(water);
                terrain.children.push(platform);
            } else {
                terrain.children.push(water);
            }
            record
                .generators
                .insert("base_terrain".to_string(), terrain);
            record.placements = vec![Placement::Absolute {
                generator_ref: "base_terrain".to_string(),
                transform: TransformData::default(),
                snap_to_terrain: false,
                avoid_water: false,
                avoid_water_clearance: Fp(0.0),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            }];
            let mut app = compile_app(record);
            let mut map = super::super::pad::wet_ramp();
            map.1 = ground.map(Into::into);
            app.insert_resource(map);
            settle(&mut app);
            let mut planes: Vec<(f32, bool)> = app
                .world()
                .resource::<WaterSurfaces>()
                .planes
                .iter()
                .map(|plane| (plane.world_from_local.translation.y, plane.cells.is_some()))
                .collect();
            planes.sort_by(|a, b| a.0.total_cmp(&b.0));
            planes
        };
        assert_eq!(planes(None, false), [(0.0, false)], "the record's own sea");
        // Two pools of Berlin's, 1.8 m apart, as a lock's two reaches are.
        use geodata::berlin::LandUse;
        let heights = super::super::pad::wet_ramp().0;
        let pool = |x0: usize| -> Vec<Option<LandUse>> {
            (0..129 * 129)
                .map(|i| (x0..x0 + 12).contains(&(i % 129)) && (50..80).contains(&(i / 129)))
                .map(|wet| wet.then_some(LandUse::Water))
                .collect()
        };
        let (lower, upper) = (pool(20), pool(90));
        let water = [
            crate::terrain::geo::GeoGround::water_of_cover(&heights, &lower, 30.5),
            crate::terrain::geo::GeoGround::water_of_cover(&heights, &upper, 32.3),
        ]
        .concat();
        let cover = lower.iter().zip(&upper).map(|(a, b)| a.or(*b)).collect();
        let berlin = crate::terrain::geo::GeoGround::from_cover(129, 1.0, cover, water);
        assert_eq!(
            planes(Some(berlin.clone()), false),
            [(30.5, true), (32.3, true)],
            "Berlin's own bodies, each at its level over its cells"
        );
        assert_eq!(
            planes(Some(berlin), true),
            [(5.0, false)],
            "the platform's pool keeps its own"
        );
    }

    /// #1760, #1725, #1726: a terrain water layer over the room's sea is a
    /// lake round its point - drawn over its dip alone and answered there
    /// alone - beside the sea, drawn as it always was. On a plateau at 30 m
    /// with a dip round (40, 0) whose floor is at 22 m, and a valley at 4 m
    /// to its west: a lake at 26 m holds the dip, and the valley below its
    /// level reads the sea's. A lake whose point stands dry draws nothing.
    #[test]
    fn a_lake_over_the_sea_is_drawn_and_answered_in_its_dip_alone() {
        let compiled = |lake_at: (f32, f32), ground: bool| {
            let mut record = test_record(0);
            let mut terrain = Generator::from_kind(GeneratorKind::Terrain(Default::default()));
            for (x, level, z) in [(0.0, 2.0, 0.0), (lake_at.0, 26.0, lake_at.1)] {
                let mut water = Generator::from_kind(GeneratorKind::Water {
                    surface: Default::default(),
                });
                water.transform.translation = Fp3([x, level, z]);
                terrain.children.push(water);
            }
            record
                .generators
                .insert("base_terrain".to_string(), terrain);
            record.placements = vec![Placement::Absolute {
                generator_ref: "base_terrain".to_string(),
                transform: TransformData::default(),
                snap_to_terrain: false,
                avoid_water: false,
                avoid_water_clearance: Fp(0.0),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            }];
            let mut hm = bevy_symbios_ground::HeightMap::new(121, 121, 1.0);
            for cz in 0..121 {
                for cx in 0..121 {
                    let (x, z) = (cx as f32 - 60.0, cz as f32 - 60.0);
                    let land = if x < 0.0 {
                        4.0
                    } else {
                        (4.0 + x * 1.3).min(30.0)
                    };
                    let dip = ((x - 40.0).powi(2) + z.powi(2)).sqrt();
                    *hm.get_mut(cx, cz) = if dip < 20.0 { 22.0 + dip * 0.3 } else { land };
                }
            }
            let mut app = compile_app(record);
            if ground {
                app.insert_resource(FinishedHeightMap(hm, None));
            }
            settle(&mut app);
            let volumes = app
                .world_mut()
                .query_filtered::<(), With<crate::terrain::WaterVolume>>()
                .iter(app.world())
                .count();
            // The lake layer's own node, which the editor selects and moves:
            // where the record puts it, whatever its water is drawn as.
            let node = app
                .world_mut()
                .query::<(&crate::world_builder::PrimMarker, &Transform)>()
                .iter(app.world())
                .find(|(marker, _)| marker.path == [1])
                .map(|(_, transform)| transform.translation);
            (
                app.world().resource::<WaterSurfaces>().clone(),
                volumes,
                node,
            )
        };

        let (surfaces, volumes, node) = compiled((40.0, 0.0), true);
        assert_eq!(node, Some(Vec3::new(40.0, 26.0, 0.0)), "the layer's node");
        assert_eq!(
            (surfaces.planes.len(), volumes),
            (2, 2),
            "the sea and the lake"
        );
        let at = |x: f32, z: f32| surfaces.surface_at(Vec3::new(x, 0.0, z)).map(|(_, y)| y);
        assert_eq!(at(40.0, 0.0), Some(26.0), "the dip: the lake's");
        assert_eq!(at(28.0, 0.0), Some(26.0));
        assert_eq!(at(-15.0, 0.0), Some(2.0), "the valley: the sea's");
        assert_eq!(
            at(40.0, 30.0),
            Some(2.0),
            "the plateau: the sea's, far under it"
        );
        // A body in the valley at 10 m is under the lake's level, and in no
        // water: the sea is below it and the lake is not there.
        assert!(surfaces.query(Vec3::new(-15.0, 10.0, 0.0)).is_none());
        let swimming = surfaces
            .query(Vec3::new(40.0, 25.0, 0.0))
            .expect("in the lake");
        assert!((swimming.depth - 1.0).abs() < 1e-4);
        // #1949: the sea and the lake have no bottom, and answer the same at
        // every height a body can be - far under the sea, on its bed, at the
        // lake's floor, over both, in the sky.
        assert!(surfaces.planes.iter().all(|plane| plane.depth.is_none()));
        for (x, z) in [(40.0, 0.0), (28.0, 0.0), (-15.0, 0.0), (40.0, 30.0)] {
            for y in [-1.0e4, -50.0, 0.0, 2.0, 22.0, 26.0, 31.0, 500.0, 1.0e4] {
                assert_eq!(
                    surfaces.surface_at(Vec3::new(x, y, z)).map(|(_, y)| y),
                    at(x, z),
                    "({x}, {y}, {z})"
                );
            }
        }

        let (dry, volumes, node) = compiled((40.0, 40.0), true);
        assert_eq!((dry.planes.len(), volumes), (1, 1), "the sea alone");
        assert!(dry.planes[0].cells.is_none());
        assert_eq!(
            node,
            Some(Vec3::new(40.0, 26.0, 40.0)),
            "a dry lake's node stays, for the editor to move it into a dip"
        );

        // Before the ground is built a lake is nowhere - not a plane over
        // the world at its level - and its node stands where it will.
        let (unbuilt, volumes, node) = compiled((40.0, 0.0), false);
        assert_eq!((unbuilt.planes.len(), volumes), (1, 1), "the sea alone");
        assert_eq!(unbuilt.planes[0].world_from_local.translation.y, 2.0);
        // The sea is registered in the world's frame (#1949): under the
        // terrain's anchor at the origin, its own transform to the bit.
        assert_eq!(
            unbuilt.planes[0].world_from_local,
            Transform::from_xyz(0.0, 2.0, 0.0)
        );
        assert_eq!(unbuilt.planes[0].depth, None);
        assert_eq!(node, Some(Vec3::new(40.0, 26.0, 0.0)));
    }

    /// #1949: water inside a built piece is answered where it is drawn - in
    /// the world's frame, its placement's and every ancestor's composed
    /// with its own - and only down to its bottom. A basin (a 10 x 2 x 10 m
    /// box) holding water 0.885 m over its centre, placed at (100, 0, 100)
    /// and raised to 50 m at (-100, 50, -100), turned a quarter: its water
    /// is at each place and at neither's height round the origin, where its
    /// own transform alone put both; and a body on the ground under the
    /// raised basin is in none of it, while one standing in it is. Unset,
    /// the bottom is the basin's floor; set, its depth under the level.
    #[test]
    fn water_in_a_built_piece_is_where_it_is_drawn_down_to_its_bottom() {
        let compiled = |depth: Option<f32>| {
            let extent =
                (crate::config::terrain::GRID_SIZE - 1) as f32 * crate::config::terrain::CELL_SCALE;
            let mut water = Generator::from_kind(GeneratorKind::Water {
                surface: crate::pds::WaterSurface {
                    depth: depth.map(Fp),
                    ..Default::default()
                },
            });
            // An 8 m square of water: the plane is drawn the world across,
            // scaled down to the basin.
            water.transform.translation = Fp3([0.0, 0.885, 0.0]);
            water.transform.scale = Fp3([8.0 / extent, 1.0, 8.0 / extent]);
            let mut basin = Generator::default_cuboid();
            let GeneratorKind::Cuboid { size, .. } = &mut basin.kind else {
                panic!("the default cuboid is a cuboid");
            };
            *size = Fp3([10.0, 2.0, 10.0]);
            basin.children.push(water);
            let mut record = test_record(0);
            record.generators.insert("basin".to_string(), basin);
            let quarter = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
            record.placements = [[100.0, 0.0, 100.0], [-100.0, 50.0, -100.0]]
                .into_iter()
                .map(|at| Placement::Absolute {
                    generator_ref: "basin".to_string(),
                    transform: TransformData {
                        translation: Fp3(at),
                        rotation: Fp4(quarter.to_array()),
                        scale: Fp3([1.0, 1.0, 1.0]),
                    },
                    snap_to_terrain: false,
                    avoid_water: false,
                    avoid_water_clearance: Fp(0.0),
                    seed: None,
                    params: Default::default(),
                    size: Default::default(),
                })
                .collect();
            let mut app = compile_app(record);
            settle(&mut app);
            app.world().resource::<WaterSurfaces>().clone()
        };
        let surfaces = compiled(None);
        assert_eq!(surfaces.planes.len(), 2);
        let level = |p: Vec3| surfaces.surface_at(p).map(|(_, y)| y);
        let near = |got: Option<f32>, want: f32| got.is_some_and(|y| (y - want).abs() < 1e-4);

        assert!(
            near(level(Vec3::new(100.0, 0.5, 100.0)), 0.885),
            "the basin"
        );
        assert!(
            near(level(Vec3::new(103.5, 0.5, 96.5)), 0.885),
            "its corner"
        );
        assert_eq!(level(Vec3::new(105.0, 0.5, 100.0)), None, "past its side");
        for y in [-1.0, 0.885, 50.885] {
            assert_eq!(level(Vec3::new(0.0, y, 0.0)), None, "the origin at {y}");
        }

        let raised = Vec3::new(-100.0, 50.0, -100.0);
        let bottoms = |surfaces: &WaterSurfaces| -> Vec<f32> {
            surfaces
                .planes
                .iter()
                .map(|plane| {
                    plane.world_from_local.translation.y
                        - plane.depth.expect("a built piece's water has a depth")
                })
                .collect()
        };
        let agree = |got: Vec<f32>, want: [f32; 2]| {
            got.iter()
                .zip(want)
                .all(|(got, want)| (got - want).abs() < 1e-4)
        };
        assert!(
            agree(bottoms(&surfaces), [-1.0, 49.0]),
            "each basin's floor: {:?}",
            bottoms(&surfaces)
        );
        assert!(
            near(level(raised + Vec3::Y * 0.2), 50.885),
            "standing in it"
        );
        assert_eq!(level(raised.with_y(0.4)), None, "on the ground under it");
        let wading = surfaces.query(raised + Vec3::Y * 0.2).expect("in it");
        assert!((wading.depth - 0.685).abs() < 1e-4);
        assert!(surfaces.query(raised.with_y(0.4)).is_none());
        assert!(surfaces.query_signed(raised.with_y(0.4)).is_none());

        // A depth of half a metre: its bottom is that under its level.
        let shallow = compiled(Some(0.5));
        assert!(
            agree(bottoms(&shallow), [0.385, 50.385]),
            "{:?}",
            bottoms(&shallow)
        );
        assert_eq!(shallow.surface_at(raised + Vec3::Y * 0.2), None, "under it");
    }

    /// An 8 m square of water `lift` over its parent's centre, the plane
    /// drawn the world across scaled down to it (#1949's tests).
    fn basin_water(lift: f32) -> Generator {
        let extent =
            (crate::config::terrain::GRID_SIZE - 1) as f32 * crate::config::terrain::CELL_SCALE;
        let mut water = Generator::from_kind(GeneratorKind::Water {
            surface: Default::default(),
        });
        water.transform.translation = Fp3([0.0, lift, 0.0]);
        water.transform.scale = Fp3([8.0 / extent, 1.0, 8.0 / extent]);
        water
    }

    /// A box `size` across holding [`basin_water`] `lift` over its centre.
    fn basin(size: [f32; 3], lift: f32) -> Generator {
        let mut basin = Generator::default_cuboid();
        let GeneratorKind::Cuboid { size: s, .. } = &mut basin.kind else {
            panic!("the default cuboid is a cuboid");
        };
        *s = Fp3(size);
        basin.children.push(basin_water(lift));
        basin
    }

    /// #1949: each copy of a Grid placement registers its water at its own
    /// cell - two across, two stacked 5 m apart - in the grid's frame at
    /// (100, 0, 100), and each layer's water is no water to the layer under
    /// it, the basin's floor its bottom.
    #[test]
    fn a_grids_copies_each_register_their_water_at_their_own_cell() {
        let mut record = test_record(0);
        record
            .generators
            .insert("basin".to_string(), basin([10.0, 1.0, 10.0], 0.885));
        record.placements = vec![Placement::Grid {
            generator_ref: "basin".to_string(),
            transform: TransformData {
                translation: Fp3([100.0, 0.0, 100.0]),
                ..Default::default()
            },
            counts: [2, 2, 1],
            gaps: Fp3([20.0, 5.0, 0.0]),
            snap_to_terrain: false,
            random_yaw: false,
        }];
        let mut app = compile_app(record);
        settle(&mut app);
        let surfaces = app.world().resource::<WaterSurfaces>().clone();
        assert_eq!(surfaces.planes.len(), 4, "a plane a copy");
        let level = |p: Vec3| surfaces.surface_at(p).map(|(_, y)| y);
        let near = |got: Option<f32>, want: f32| got.is_some_and(|y| (y - want).abs() < 1e-4);
        for x in [90.0, 110.0] {
            for cell_y in [-2.5, 2.5] {
                let water = cell_y + 0.885;
                assert!(
                    near(level(Vec3::new(x, water - 0.3, 100.0)), water),
                    "the copy at ({x}, {cell_y}): {:?}",
                    level(Vec3::new(x, water - 0.3, 100.0))
                );
            }
            // Under the upper copy's floor, over the lower copy's water.
            assert!(near(level(Vec3::new(x, 1.5, 100.0)), -1.615), "between");
        }
        assert_eq!(
            level(Vec3::new(100.0, 0.0, 100.0)),
            None,
            "between the columns"
        );
        assert_eq!(level(Vec3::new(0.0, 0.5, 0.0)), None, "the origin");
    }

    /// #1949: water three nodes down - a box placed at (50, 0, -50), a box
    /// 10 m over it turned a quarter and stretched twice along X and Z, a
    /// box 3 m along that one's X, and the water - is registered where the
    /// whole chain puts it: (50, 10.885, -56), 16 m square.
    #[test]
    fn water_three_nodes_down_registers_where_the_chain_puts_it() {
        let mut grandchild = basin([2.0, 1.0, 2.0], 0.885);
        grandchild.transform.translation = Fp3([3.0, 0.0, 0.0]);
        let mut child = Generator::default_cuboid();
        child.transform = TransformData {
            translation: Fp3([0.0, 10.0, 0.0]),
            rotation: Fp4(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2).to_array()),
            scale: Fp3([2.0, 1.0, 2.0]),
        };
        child.children.push(grandchild);
        let mut root = Generator::default_cuboid();
        root.children.push(child);
        let mut record = test_record(0);
        record.generators.insert("tower".to_string(), root);
        record.placements = vec![Placement::Absolute {
            generator_ref: "tower".to_string(),
            transform: TransformData {
                translation: Fp3([50.0, 0.0, -50.0]),
                ..Default::default()
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        }];
        let mut app = compile_app(record);
        settle(&mut app);
        let surfaces = app.world().resource::<WaterSurfaces>().clone();
        assert_eq!(surfaces.planes.len(), 1);
        let level = |x: f32, z: f32| surfaces.surface_at(Vec3::new(x, 10.7, z)).map(|(_, y)| y);
        let near = |got: Option<f32>, want: f32| got.is_some_and(|y| (y - want).abs() < 1e-4);
        assert!(near(level(50.0, -56.0), 10.885), "{:?}", level(50.0, -56.0));
        assert!(near(level(57.5, -63.5), 10.885), "its corner");
        assert_eq!(level(59.0, -56.0), None, "past its side");
        assert_eq!(level(0.0, 0.0), None, "the origin");
        assert_eq!(level(50.0, -53.0), level(50.0, -59.0), "centred");
    }

    /// #1399: the editor reads a snapped Absolute anchor exactly where this
    /// compile draws it, walk and all, and a record carrying that pose with
    /// snap off draws in the same place - the snap toggle's "turning it OFF
    /// keeps it where it is". Compiled for real: the editor's reading is
    /// only worth its agreement with the executor.
    #[test]
    fn the_editor_reads_a_snapped_anchor_where_the_compile_draws_it() {
        let snapped = |x: f32, avoid_water: bool| Placement::Absolute {
            generator_ref: "box".to_string(),
            transform: TransformData {
                translation: Fp3([x, -0.35, 0.0]),
                ..Default::default()
            },
            snap_to_terrain: true,
            avoid_water,
            avoid_water_clearance: Fp(3.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        };
        let mut record = test_record(0);
        // The seeded layout: the room's water is a child of its terrain,
        // here at 0 - the line `wet_ramp` is drawn against.
        let mut terrain = Generator::from_kind(GeneratorKind::Terrain(Default::default()));
        terrain
            .children
            .push(Generator::from_kind(GeneratorKind::Water {
                surface: Default::default(),
            }));
        record
            .generators
            .insert("base_terrain".to_string(), terrain);
        record.placements = vec![
            // Controls first. Seeded, recorded on dry ground: stays.
            snapped(44.0, true),
            // Hand-placed in the water: never second-guessed.
            snapped(25.0, false),
            // Seeded, recorded in the water: walked out along its bearing.
            snapped(25.0, true),
        ];
        let room_water_y = crate::pds::room::water::room_water_level(&record);
        assert_eq!(room_water_y, Some(0.0));
        let room_water = crate::water::bodies::RoomWater::sea_alone(room_water_y);

        let mut app = compile_app(record);
        app.insert_resource(super::super::pad::wet_ramp());
        settle(&mut app);
        let drawn = |app: &App| -> Vec<Vec3> {
            unit_anchors(app)
                .into_iter()
                .map(|anchor| {
                    let anchor = anchor.expect("every unit spawns an anchor");
                    app.world()
                        .get::<Transform>(anchor)
                        .expect("an anchor")
                        .translation
                })
                .collect()
        };
        let bits = |v: Vec3| v.to_array().map(f32::to_bits);
        let snapped_poses = drawn(&app);

        // The fixture does what it says: the walk moved the seeded anchor
        // recorded in the water, and nothing else.
        let xz = |v: Vec3| [v.x, v.z];
        assert_eq!(xz(snapped_poses[0]), [44.0, 0.0]);
        assert_eq!(xz(snapped_poses[1]), [25.0, 0.0]);
        assert_eq!(xz(snapped_poses[2]), [37.0, 0.0], "walked 12 m out");

        let hm = super::super::pad::wet_ramp();
        let mut record = app.world().resource::<LiveRoomRecord>().0.clone();
        for (i, placement) in record.placements.iter_mut().enumerate() {
            let Placement::Absolute {
                generator_ref,
                transform,
                snap_to_terrain,
                avoid_water,
                avoid_water_clearance,
                ..
            } = placement
            else {
                panic!("test record uses Absolute placements");
            };
            let read = crate::world_builder::snapped_absolute_anchor(
                &crate::world_builder::AnchorGround::new(&hm, &room_water),
                generator_ref,
                transform,
                *avoid_water,
                avoid_water_clearance.0,
            );
            assert_eq!(
                bits(read),
                bits(snapped_poses[i]),
                "placement {i}: the editor reads {read}, the compile draws {}",
                snapped_poses[i]
            );
            // Un-snapped the way the editor's toggle does it: the pose it
            // was drawn at becomes its absolute translation.
            transform.translation = Fp3(read.to_array());
            *snap_to_terrain = false;
        }
        app.world_mut().resource_mut::<LiveRoomRecord>().0 = record;
        settle(&mut app);
        for (i, (after, before)) in drawn(&app).into_iter().zip(&snapped_poses).enumerate() {
            assert_eq!(
                bits(after),
                bits(*before),
                "placement {i} moved from {before} to {after} when snap was turned off"
            );
        }
    }

    /// [`compile_app`] with avian's physics running beside the compile, one
    /// fixed step per update, as `tests/freeze_rigid_body.rs` stands it up.
    fn compile_app_with_physics(record: RoomRecord) -> App {
        let mut app = compile_app(record);
        app.add_plugins(TransformPlugin);
        app.add_plugins(crate::player::GamePhysics);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 64.0),
        ));
        app.insert_resource(Time::<Fixed>::from_hz(64.0));
        app.finish();
        app.cleanup();
        app
    }

    /// #1453, found live: the admin said the agent's gateway did nothing.
    /// Under a NON-solid root, every collider kept the offset from the
    /// placement's static body that avian gave it before any transform had
    /// propagated, because the tree was hung together bottom-up and avian
    /// never learnt that the anchor had colliders below it: a walk-in zone
    /// drawn at (13, 24.6, -30) collided at (0, 2.25, 0). A solid part, a
    /// gateway's zone and a solid part two levels down must each collide
    /// where they are drawn - in a placement turned and moved off the origin.
    #[test]
    fn colliders_under_a_non_solid_root_collide_where_they_are_drawn() {
        let tree: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.cuboid", "size": [1000, 1000, 1000], "solid": false,
            "children": [
                {"$type": "network.symbios.gen.cuboid", "size": [10000, 10000, 10000],
                 "solid": true, "transform": {"translation": [0, 20000, 0]}},
                {"$type": "network.symbios.gen.gateway", "size": [30000, 40000, 10000],
                 "transform": {"translation": [30000, 20000, 0]}},
                {"$type": "network.symbios.gen.cuboid", "size": [1000, 1000, 1000],
                 "solid": false, "transform": {"translation": [0, 0, 20000]},
                 "children": [
                    {"$type": "network.symbios.gen.cuboid", "size": [10000, 10000, 10000],
                     "solid": true, "transform": {"translation": [0, 10000, 0]}}
                 ]}
            ]
        }))
        .expect("wire JSON");
        let mut record = test_record(0);
        record.generators.insert("tree".into(), tree);
        let turn = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        record.placements.push(Placement::Absolute {
            generator_ref: "tree".into(),
            transform: TransformData {
                translation: Fp3([10.0, 0.0, -5.0]),
                rotation: Fp4(turn.to_array()),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
        let mut app = compile_app_with_physics(record);
        settle(&mut app);
        for _ in 0..4 {
            app.update();
        }

        let colliders: Vec<(Vec3, Vec3)> = app
            .world_mut()
            .query_filtered::<(&Position, &GlobalTransform), (With<ColliderMarker>, Without<RigidBody>)>()
            .iter(app.world())
            .map(|(position, global)| (position.0, global.translation()))
            .collect();
        assert_eq!(
            colliders.len(),
            3,
            "two solid parts and a zone: {colliders:?}"
        );
        for (collides_at, drawn_at) in colliders {
            assert!(
                collides_at.distance(drawn_at) < 1e-3,
                "collides at {collides_at}, drawn at {drawn_at}"
            );
        }
    }

    /// Round every seat of the catalogue there is room to stand for whoever goes to it,
    /// where they are asked to sit down and so near that nothing of the piece holds them
    /// from there on (#2170, #2174).
    #[test]
    fn there_is_room_by_every_seat_of_the_catalogue() {
        use crate::life::seats::{Place, Seats};
        use bevy::ecs::system::RunSystemOnce;
        let (mut seen, mut none) = (0, Vec::new());
        for entry in crate::catalogue::entries() {
            let piece = entry.build("did:plc:sitter");
            let places: Vec<Place> = Seats::of_piece(&piece, Transform::IDENTITY);
            if places.is_empty() {
                continue;
            }
            seen += places.len();
            let mut record = test_record(0);
            record.generators.insert("piece".into(), piece);
            record.placements.push(Placement::Absolute {
                generator_ref: "piece".into(),
                transform: TransformData::default(),
                snap_to_terrain: false,
                avoid_water: false,
                avoid_water_clearance: Fp(0.0),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            });
            let mut app = compile_app_with_physics(record);
            settle(&mut app);
            for _ in 0..4 {
                app.update();
            }
            let slug = entry.slug();
            let without = app
                .world_mut()
                .run_system_once(move |query: SpatialQuery, solids: crate::camera::Solids| {
                    let body = Collider::capsule(0.28, 1.5 - 2.0 * 0.28);
                    let is_free = |at: Vec3| {
                        let filter = SpatialQueryFilter::default();
                        query
                            .shape_intersections(&body, at, Quat::IDENTITY, &filter)
                            .is_empty()
                    };
                    // How high the floor is, or the ground where there is none.
                    let floor = |at: Vec3| {
                        let off = solids.off(at, Dir3::NEG_Y, at.y.max(0.0));
                        off.map_or(0.0, |off| at.y - off)
                    };
                    let mut without = Vec::new();
                    // A seat alone has nothing under it, and is there to be put on something.
                    for place in places.iter().filter(|place| place.at.y > 0.1) {
                        let by = Vec3::new(place.before.x, place.at.y + 0.3, place.before.y);
                        let round = |k: i32, n: f32| {
                            Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / n) * Vec3::X
                        };
                        let has_room = (0..=21).any(|ring| {
                            (0..24).any(|k| {
                                let at = by + round(k, 24.0) * (0.05 * ring as f32);
                                let feet = at.with_y(floor(at));
                                // On no bench.
                                let level = (0..4).all(|k| {
                                    (floor(at + round(k, 4.0) * 0.2) - feet.y).abs() < 0.05
                                });
                                // Their feet well over it, whose own plate is no matter.
                                level
                                    && is_free(feet + Vec3::Y * 0.9)
                                    && place.offers(feet, &solids).is_some()
                            })
                        });
                        if !has_room {
                            without.push(format!("{slug} at {}", place.at));
                        }
                    }
                    without
                })
                .expect("the query runs");
            none.extend(without);
        }
        assert!(seen > 20, "{seen} places");
        assert!(none.is_empty(), "no room by {none:#?}");
    }

    /// One is asked to sit down on a bench with a back from before it and from its
    /// side, not from behind; on the bench of a long table from behind as well; and on
    /// a stool, which might be a chair, from all sides but that (#2174).
    #[test]
    fn a_seat_is_offered_over_no_back() {
        use crate::life::seats::{Place, Seats};
        use bevy::ecs::system::RunSystemOnce;
        for (slug, at, over) in [
            ("bench", 0.0, false),
            ("harbour_tavern", 0.5, true),
            ("square_chess_table", 0.0, false),
        ] {
            let piece = crate::catalogue::by_slug(slug)
                .expect("a piece")
                .build("did:plc:sitter");
            let places: Vec<Place> = Seats::of_piece(&piece, Transform::IDENTITY);
            let place = *places.iter().find(|place| place.at.y > at).expect("a seat");
            let mut record = test_record(0);
            record.generators.insert("piece".into(), piece);
            record.placements.push(Placement::Absolute {
                generator_ref: "piece".into(),
                transform: TransformData::default(),
                snap_to_terrain: false,
                avoid_water: false,
                avoid_water_clearance: Fp(0.0),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            });
            let mut app = compile_app_with_physics(record);
            settle(&mut app);
            for _ in 0..4 {
                app.update();
            }
            let offers = move |ahead: f32, beside: f32| {
                let off = place.looks * ahead + place.looks.perp() * beside;
                let feet = Vec3::new(place.at.x + off.x, place.at.y - 0.45, place.at.z + off.y);
                move |solids: crate::camera::Solids| place.offers(feet, &solids).is_some()
            };
            let world = app.world_mut();
            let mut asks = |ahead, beside| {
                world
                    .run_system_once(offers(ahead, beside))
                    .expect("the query runs")
            };
            assert!(asks(0.5, 0.0), "{slug}: from before it");
            assert!(asks(0.1, 0.8), "{slug}: from its side");
            assert_eq!(asks(-0.6, 0.0), over, "{slug}: from behind");
            assert!(!asks(2.2, 0.0), "{slug}: from afar");
        }
    }

    /// A half (#2101) stands where the world draws its node: in a house
    /// placed twice, the second one turned, scaled and tilted. The first
    /// placed counts for whoever comes; the second leads out all the same; a
    /// copy strewn by a grid leads out and is never arrived at. What shuts an
    /// opening is a wall where the opening is drawn.
    #[test]
    fn halves_stand_where_the_world_draws_them() {
        use crate::crossing::Opening;
        use crate::crossing::door::{self, Gate, Pane, Verdict, Why};
        const HERE: &str = "did:plc:here";
        let half = |name: &str, to: &str| {
            serde_json::json!({
                "$type": "network.symbios.gen.portal", "target_did": HERE,
                "target_pos": [0, 0, 0], "name": name, "to": to,
                "transform": {"translation": [0, 10000, 30000]}
            })
        };
        let tree = |json| serde_json::from_value::<Generator>(json).expect("wire JSON");
        let mut record = test_record(0);
        record.generators.insert(
            "house".into(),
            tree(serde_json::json!({
                "$type": "network.symbios.gen.cuboid", "size": [1000, 1000, 1000],
                "solid": false, "children": [half("burrow", "door")]
            })),
        );
        for (name, to) in [("door", "burrow"), ("lone", "nobody"), ("strewn", "door")] {
            record.generators.insert(name.into(), tree(half(name, to)));
        }
        let lean = Quat::from_rotation_y(0.5 * std::f32::consts::PI) * Quat::from_rotation_x(0.2);
        let place = |name: &str, at: [f32; 3], turn: Quat, size: f32| Placement::Absolute {
            generator_ref: name.into(),
            transform: TransformData {
                translation: Fp3(at),
                rotation: Fp4(turn.to_array()),
                ..Default::default()
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: crate::pds::PlacementSize(size),
        };
        record.placements = vec![
            place("house", [0.0; 3], Quat::IDENTITY, 1.0),
            place("house", [40.0, 0.0, 0.0], lean, 2.0),
            place("door", [80.0, 0.0, 0.0], Quat::IDENTITY, 1.0),
            place("lone", [120.0, 0.0, 0.0], lean, 1.0),
            Placement::Grid {
                generator_ref: "strewn".into(),
                transform: TransformData {
                    translation: Fp3([160.0, 0.0, 0.0]),
                    ..Default::default()
                },
                counts: [2, 1, 1],
                gaps: Fp3([6.0, 6.0, 6.0]),
                snap_to_terrain: false,
                random_yaw: false,
            },
        ];
        let mut app = compile_app_with_physics(record);
        app.insert_resource(CurrentRoomDid(HERE.into()));
        door::register(&mut app);
        settle(&mut app);
        for _ in 0..6 {
            app.update();
        }

        let stands: Vec<(Entity, Opening, Gate, GlobalTransform)> = app
            .world_mut()
            .query::<(Entity, &Opening, &Gate, &GlobalTransform)>()
            .iter(app.world())
            .map(|(entity, opening, gate, at)| (entity, opening.clone(), *gate, *at))
            .collect();
        assert_eq!(stands.len(), 6, "{stands:?}");
        let of = |placement: usize| {
            stands
                .iter()
                .find(|(_, opening, ..)| opening.key.0 == placement)
                .expect("it stands")
        };
        let (first, second, door) = (of(0), of(1), of(2));
        assert_eq!(first.1.key.1, vec![0], "the way down its tree");
        assert_eq!(door.2.verdict, Verdict::Open);
        assert_eq!(door.2.far, Some(first.0), "the first placed counts");
        assert_eq!((first.2.far, second.2.far), (Some(door.0), Some(door.0)));
        let drawn = Vec3::new(40.0, 0.0, 0.0) + lean * (Vec3::new(0.0, 1.0, 3.0) * 2.0);
        let frame = crate::crossing::frame::Frame::of(&second.3, second.1.size).expect("a frame");
        assert!(frame.floor.distance(drawn) < 1e-3, "{frame:?} {drawn}");
        assert!(
            (frame.size.x - 6.0).abs() < 1e-3,
            "twice as wide: {frame:?}"
        );
        for (_, opening, gate, _) in &stands {
            if opening.key.0 == 4 {
                assert!(!opening.arrives, "a strewn copy is not arrived at");
                assert_eq!(gate.verdict, Verdict::Shut(Why::LeadsElsewhere));
            }
        }

        // The record alone says the same of where they stand, for whoever asks
        // from another region.
        for placed in crate::pds::halves_of(&app.world().resource::<LiveRoomRecord>().0) {
            let drawn = of(placed.placement).3.translation();
            assert!(
                drawn.distance(Vec3::from(placed.at)) < 1e-3,
                "{placed:?} {drawn}"
            );
        }

        let lone = of(3);
        assert_eq!(lone.2.verdict, Verdict::Shut(Why::NobodyThere));
        let wall: Vec<(Vec3, Vec3)> = app
            .world_mut()
            .query_filtered::<(
                &Position,
                &GlobalTransform,
                &ChildOf,
                &avian3d::prelude::ColliderOf,
            ), (With<Pane>, Without<avian3d::prelude::Sensor>)>()
            .iter(app.world())
            .filter(|(_, _, parent, _)| parent.parent() == lone.0)
            .map(|(at, drawn, ..)| (at.0, drawn.translation()))
            .collect();
        let middle = lone.3.transform_point(Vec3::Y * 1.5);
        assert_eq!(
            wall.len(),
            1,
            "one pane, solid, of a body that stands still"
        );
        assert!(wall[0].0.distance(middle) < 1e-3, "{wall:?} {middle}");
        assert!(wall[0].1.distance(middle) < 1e-3, "{wall:?} {middle}");
    }

    /// #1604: a part that turns carries its spinner, and neither it nor
    /// anything below it is solid - a primitive or a grammar's walls - while
    /// the root that does not turn keeps its collider. Every spinner of one
    /// copy shares its clock offset (a copy's cogs stay meshed), and two
    /// copies draw different ones (a row of windmills is not in lockstep).
    #[test]
    fn a_turning_part_spins_without_colliders_and_shares_its_copys_clock() {
        use crate::world_builder::PrimMarker;
        use crate::world_builder::spin::Spinner;
        use avian3d::prelude::Collider;
        let mill: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.cuboid", "size": [10000, 10000, 10000], "solid": true,
            "children": [
                {"$type": "network.symbios.gen.cylinder", "radius": 2000, "height": 2000,
                 "resolution": 12, "solid": true, "transform": {"translation": [0, 60000, 0]},
                 "spin": {"axis": [0, 0, 10000],
                          "terms": [{"$type": "network.symbios.spin.constant", "rate": 300000}]},
                 "children": [
                    {"$type": "network.symbios.gen.cuboid", "size": [80000, 5000, 1000],
                     "solid": true},
                    {"$type": "network.symbios.gen.shape",
                     "grammar_source": "Lot --> Extrude(2) I(\"Wall\")",
                     "root_rule": "Lot", "footprint": [20_000, 0, 10_000], "seed": "1",
                     "solid_meshes": ["Wall"]}
                 ]},
                {"$type": "network.symbios.gen.cuboid", "size": [5000, 5000, 5000],
                 "solid": true, "transform": {"translation": [0, 20000, 0]},
                 "spin": {"terms": [{"$type": "network.symbios.spin.swing",
                                     "amplitude": 100000, "period": 20000}]}},
                // The control: the same walls, standing still, collide.
                {"$type": "network.symbios.gen.shape",
                 "grammar_source": "Lot --> Extrude(2) I(\"Wall\")",
                 "root_rule": "Lot", "footprint": [20_000, 0, 10_000], "seed": "1",
                 "solid_meshes": ["Wall"], "transform": {"translation": [30000, 0, 0]}}
            ]
        }))
        .expect("wire JSON");
        let mut record = test_record(2);
        record.generators.insert("box".into(), mill);
        let mut app = compile_app(record);
        settle(&mut app);

        let nodes: Vec<(usize, Vec<usize>, Option<f64>, bool)> = app
            .world_mut()
            .query::<(&PrimMarker, &PlacementUnit, Option<&Spinner>, Has<Collider>)>()
            .iter(app.world())
            .map(|(marker, unit, spinner, solid)| {
                (
                    unit.0,
                    marker.path.clone(),
                    spinner.map(Spinner::epoch),
                    solid,
                )
            })
            .collect();
        let node = |unit: usize, path: &[usize]| {
            nodes
                .iter()
                .find(|(u, p, ..)| *u == unit && p == path)
                .unwrap_or_else(|| panic!("no node {path:?} in copy {unit}: {nodes:?}"))
        };
        for unit in 0..2 {
            let (.., root_spins, root_solid) = node(unit, &[]);
            assert!(
                root_spins.is_none() && *root_solid,
                "the tower stands and is solid"
            );
            let (.., hub, hub_solid) = node(unit, &[0]);
            let (.., sail, sail_solid) = node(unit, &[0, 0]);
            let (.., walls, walls_solid) = node(unit, &[0, 1]);
            let (.., pendulum, pendulum_solid) = node(unit, &[1]);
            let (.., still_walls_solid) = node(unit, &[2]);
            assert!(still_walls_solid, "walls that do not turn collide");
            assert!(
                hub.is_some() && pendulum.is_some(),
                "both turning parts spin"
            );
            assert!(
                sail.is_none() && walls.is_none(),
                "a part below rides along"
            );
            assert!(
                !hub_solid && !sail_solid && !walls_solid && !pendulum_solid,
                "nothing that turns collides: {nodes:?}"
            );
            assert_eq!(hub, pendulum, "one copy, one clock");
        }
        assert_ne!(node(0, &[0]).2, node(1, &[0]).2, "two copies, two clocks");
    }

    /// #1935: a part that slides or swells carries a spinner, with no spin
    /// of its own, and neither it nor anything below it is solid - while a
    /// still part beside it keeps its collider. A light on the sliding part
    /// hangs below it, so it moves with it.
    #[test]
    fn a_sliding_or_swelling_part_moves_without_colliders() {
        use crate::world_builder::PrimMarker;
        use crate::world_builder::light::NodeLight;
        use crate::world_builder::spin::Spinner;
        use avian3d::prelude::Collider;
        let yard: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.cuboid", "size": [10000, 10000, 10000], "solid": true,
            "children": [
                {"$type": "network.symbios.gen.cuboid", "size": [5000, 5000, 5000],
                 "solid": true, "transform": {"translation": [0, 20000, 0]},
                 "slide": {"terms": [{"$type": "network.symbios.slide.swing",
                                      "amplitude": 3000, "period": 40000}]},
                 "light": {"offset": [0, 10000, 0]},
                 "children": [
                    {"$type": "network.symbios.gen.cuboid", "size": [2000, 2000, 2000],
                     "solid": true}
                 ]},
                {"$type": "network.symbios.gen.sphere", "radius": 5000, "resolution": 8,
                 "solid": true, "transform": {"translation": [30000, 0, 0]},
                 "swell": {"weights": [0, 10000, 0], "keep_volume": true,
                           "terms": [{"$type": "network.symbios.swell.swing",
                                      "amount": 1500, "period": 30000}]}},
                // The control: the same box, standing still, collides.
                {"$type": "network.symbios.gen.cuboid", "size": [5000, 5000, 5000],
                 "solid": true, "transform": {"translation": [-30000, 0, 0]}}
            ]
        }))
        .expect("wire JSON");
        let mut record = test_record(1);
        record.generators.insert("box".into(), yard);
        let mut app = compile_app(record);
        settle(&mut app);

        let nodes: Vec<(Entity, Vec<usize>, bool, bool)> = app
            .world_mut()
            .query::<(Entity, &PrimMarker, Has<Spinner>, Has<Collider>)>()
            .iter(app.world())
            .map(|(e, marker, moves, solid)| (e, marker.path.clone(), moves, solid))
            .collect();
        let node = |path: &[usize]| {
            nodes
                .iter()
                .find(|(_, p, ..)| p == path)
                .unwrap_or_else(|| panic!("no node {path:?}: {nodes:?}"))
        };
        let (_, _, root_moves, root_solid) = node(&[]);
        assert!(!root_moves && *root_solid, "the yard stands and is solid");
        let (buoy, _, buoy_moves, buoy_solid) = node(&[0]);
        let (_, _, rider_moves, rider_solid) = node(&[0, 0]);
        let (_, _, cap_moves, cap_solid) = node(&[1]);
        let (_, _, _, still_solid) = node(&[2]);
        assert!(*buoy_moves && *cap_moves, "a slide alone, a swell alone");
        assert!(!rider_moves, "a part below rides along");
        assert!(
            !buoy_solid && !rider_solid && !cap_solid,
            "nothing that slides or swells collides: {nodes:?}"
        );
        assert!(still_solid, "a box that stands still collides");
        let lit: Vec<Entity> = app
            .world_mut()
            .query_filtered::<&ChildOf, With<NodeLight>>()
            .iter(app.world())
            .map(ChildOf::parent)
            .collect();
        assert_eq!(lit, vec![*buoy], "the light hangs below the sliding part");
    }

    /// #1921: a lit node carries its light as a child - a point light where
    /// the record says, a spot turned to its aim, under a turning node that
    /// carries it round - each at nothing until the budget fades it in, its
    /// seed the copy's own; a node without a light gets none.
    #[test]
    fn a_lit_node_carries_its_light_and_an_unlit_one_none() {
        use crate::world_builder::PrimMarker;
        use crate::world_builder::light::NodeLight;
        use crate::world_builder::spin::Spinner;
        let lamp: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.cuboid", "size": [10000, 10000, 10000], "solid": false,
            "light": {"offset": [0, 20000, 0]},
            "children": [
                {"$type": "network.symbios.gen.cylinder", "radius": 2000, "height": 2000,
                 "resolution": 12, "solid": false, "transform": {"translation": [0, 60000, 0]},
                 "spin": {"terms": [{"$type": "network.symbios.spin.constant", "rate": 300000}]},
                 "light": {"range": 120000, "dusk_to_dawn": false,
                           "shape": {"$type": "network.symbios.light.spot",
                                     "aim": [10000, 0, 0], "inner": 100000, "outer": 200000}}},
                {"$type": "network.symbios.gen.cuboid", "size": [5000, 5000, 5000], "solid": false}
            ]
        }))
        .expect("wire JSON");
        let mut record = test_record(2);
        record.generators.insert("box".into(), lamp);
        let mut app = compile_app(record);
        settle(&mut app);

        type Lit<'a> = (
            &'a ChildOf,
            &'a NodeLight,
            &'a Transform,
            Option<&'a PointLight>,
            Option<&'a SpotLight>,
            &'a Visibility,
        );
        let mut lights = app.world_mut().query::<Lit>();
        type Drawn = (
            Entity,
            NodeLight,
            Transform,
            Option<PointLight>,
            Option<SpotLight>,
            Visibility,
        );
        let lit: Vec<Drawn> = lights
            .iter(app.world())
            .map(|(parent, light, tf, point, spot, visibility)| {
                (
                    parent.parent(),
                    light.clone(),
                    *tf,
                    point.cloned(),
                    spot.cloned(),
                    *visibility,
                )
            })
            .collect();
        assert_eq!(lit.len(), 4, "two lit nodes in each of two copies");
        let world = app.world();
        let node_of = |e: Entity| {
            let marker = world.get::<PrimMarker>(e).expect("a room node");
            let unit = world.get::<PlacementUnit>(e).expect("a placed node").0;
            (unit, marker.path.clone())
        };
        let mut seeds = Vec::new();
        for (parent, light, tf, point, spot, visibility) in &lit {
            let (unit, path) = node_of(*parent);
            assert_eq!(light.level, 0.0, "faded in by the budget, not the spawn");
            assert_eq!(*visibility, Visibility::Hidden);
            seeds.push((unit, path.clone(), light.seed));
            match path.as_slice() {
                [] => {
                    let point = point.as_ref().expect("a point light");
                    assert_eq!(point.intensity, 0.0);
                    assert!(!point.shadow_maps_enabled);
                    assert_eq!(point.range, crate::pds::light::DEFAULT_RANGE_M);
                    assert!(light.dusk_to_dawn);
                    assert_eq!(tf.translation, Vec3::new(0.0, 2.0, 0.0));
                }
                [0] => {
                    let spot = spot.as_ref().expect("a spot");
                    assert_eq!(spot.range, 12.0);
                    assert!((spot.outer_angle - 20f32.to_radians()).abs() < 1e-6);
                    assert!(!light.dusk_to_dawn);
                    assert!(
                        tf.forward().dot(Vec3::X) > 0.999,
                        "the spot shines along its aim: {:?}",
                        tf.forward()
                    );
                    assert!(
                        world.get::<Spinner>(*parent).is_some(),
                        "under the turning hub"
                    );
                }
                other => panic!("a light on {other:?}"),
            }
        }
        seeds.sort();
        assert_ne!(seeds[0].2, seeds[1].2, "two nodes, two seeds");
        assert_ne!(seeds[0].2, seeds[2].2, "two copies, two seeds");
    }

    /// #1922: the copies of one grid column share a spinner's clock (it
    /// reads where a copy stands across the ground), but each copy's light
    /// has a seed of its own - so they flicker apart, and a respawned one
    /// takes up only its own fade - while the spinners keep their clock.
    #[test]
    fn a_grid_columns_stacked_lamps_have_seeds_of_their_own() {
        use crate::world_builder::light::NodeLight;
        let mut record = test_record(0);
        let mut lamp = Generator::default_cuboid();
        lamp.light = Some(crate::pds::LightSource::default());
        record.generators.insert("box".into(), lamp);
        record.placements.push(
            serde_json::from_value(serde_json::json!({
                "$type": "network.symbios.place.grid",
                "generator_ref": "box",
                "counts": [2, 3, 1],
                "gaps": [40000, 30000, 40000],
                "snap_to_terrain": false,
            }))
            .expect("a grid reads"),
        );
        let mut app = compile_app(record);
        settle(&mut app);
        let mut lights = app.world_mut().query::<&NodeLight>();
        let mut seeds: Vec<u64> = lights.iter(app.world()).map(|l| l.seed).collect();
        assert_eq!(seeds.len(), 6, "a lamp in each of six copies");
        seeds.sort_unstable();
        seeds.dedup();
        assert_eq!(seeds.len(), 6, "six lamps, six seeds");
        let epoch = |y: f32| crate::world_builder::spin::copy_epoch(0, Vec3::new(-2.0, y, 0.0));
        assert_eq!(
            epoch(-3.0),
            epoch(3.0),
            "control: a column shares its clock"
        );
    }

    /// #1506: a Shape node's terminals listed solid collide where they are
    /// drawn, each as the box of its scope - in a placement turned and moved
    /// off the origin, under a non-solid root - and the rest do not: the
    /// wall holds a point inside it, the doorway beside it holds none.
    /// Listing the door instead, an edit, swaps them, so a changed list is
    /// not answered from the cached spawn list. The two are drawn merged,
    /// one mesh for the one material they wear (#1578), so each middle is
    /// found inside a drawn mesh's box rather than at a terminal's own.
    #[test]
    fn a_grammar_s_solid_terminals_collide_where_they_are_drawn() {
        use bevy::ecs::system::RunSystemOnce;
        let house = |solid: &[&str]| -> Generator {
            serde_json::from_value(serde_json::json!({
                "$type": "network.symbios.gen.cuboid", "size": [1000, 1000, 1000], "solid": false,
                "children": [{
                    "$type": "network.symbios.gen.shape",
                    "grammar_source": "Lot --> Extrude(2) Split(X) { ~1: Wall | ~1: Door }\n\
                                       Wall --> I(\"Wall\")\nDoor --> I(\"Door\")",
                    "root_rule": "Lot",
                    "footprint": [40_000, 0, 10_000],
                    "seed": "1",
                    "solid_meshes": solid,
                    "transform": {"translation": [0, 5_000, 0]},
                }]
            }))
            .expect("wire JSON")
        };
        let mut record = test_record(0);
        record.generators.insert("house".into(), house(&["Wall"]));
        let turn = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        record.placements.push(Placement::Absolute {
            generator_ref: "house".into(),
            transform: TransformData {
                translation: Fp3([10.0, 0.0, -5.0]),
                rotation: Fp4(turn.to_array()),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
        // The middle of each 2 x 2 x 1 m terminal, from the node's frame
        // (wall at x 0..2, door at x 2..4, 0.5 m up the root) to the world.
        let world = |x: f32| Vec3::new(10.0, 0.0, -5.0) + turn * Vec3::new(x, 1.5, 0.5);
        let (wall, door) = (world(1.0), world(3.0));
        let mut app = compile_app_with_physics(record);
        let held = |app: &mut App| {
            settle(app);
            for _ in 0..4 {
                app.update();
            }
            let drawn: Vec<(Handle<Mesh>, GlobalTransform)> = app
                .world_mut()
                .query::<(&Mesh3d, &GlobalTransform)>()
                .iter(app.world())
                .map(|(mesh, global)| (mesh.0.clone(), *global))
                .collect();
            let meshes = app.world().resource::<Assets<Mesh>>();
            for at in [wall, door] {
                assert!(
                    drawn.iter().any(|(mesh, global)| {
                        let local = global.affine().inverse().transform_point3(at);
                        meshes
                            .get(mesh)
                            .and_then(bevy::camera::primitives::MeshAabb::get_aabb)
                            .is_some_and(|aabb| {
                                (local - Vec3::from(aabb.center))
                                    .abs()
                                    .cmple(Vec3::from(aabb.half_extents) + 1e-3)
                                    .all()
                            })
                    }),
                    "a terminal is drawn at {at}: {} meshes drawn",
                    drawn.len()
                );
            }
            app.world_mut()
                .run_system_once(move |query: SpatialQuery| {
                    [wall, door].map(|at| {
                        !query
                            .point_intersections(at, &SpatialQueryFilter::default())
                            .is_empty()
                    })
                })
                .expect("the spatial query runs")
        };
        assert_eq!(held(&mut app), [true, false], "the wall is solid");

        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .generators
            .insert("house".into(), house(&["Door"]));
        assert_eq!(held(&mut app), [false, true], "the door is solid now");
    }

    /// #1506, the critic's case: the flat walls `Comp(Faces)` hands out, on
    /// a node scaled 2 x 1 x 1, collide where they are drawn - a ray at
    /// mid-height meets the far side wall 1 mm thick where it stands, and
    /// one a metre past the building's end meets nothing. avian scales a
    /// compound's pieces along each piece's own axes, and a side wall is
    /// turned in the node: given as a turned box, its collider ran double
    /// its length past both ends of the building.
    #[test]
    fn flat_solid_walls_collide_where_drawn_on_a_scaled_node() {
        use bevy::ecs::system::RunSystemOnce;
        let house: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.shape",
            "grammar_source": "Lot --> Extrude(3) Comp(Faces) { Side: Wall }\nWall --> I(\"Wall\")",
            "root_rule": "Lot",
            "footprint": [40_000, 0, 100_000],
            "seed": "1",
            "solid_meshes": ["Wall"],
            "transform": {"scale": [20_000, 10_000, 10_000]},
        }))
        .expect("wire JSON");
        let mut record = test_record(0);
        record.generators.insert("house".into(), house);
        record.placements.push(placed("house", 0, None));
        let mut app = compile_app_with_physics(record);
        settle(&mut app);
        for _ in 0..4 {
            app.update();
        }
        // The block stands over x 0..8 (4 m scaled 2) and z 0..10.
        let hits = app
            .world_mut()
            .run_system_once(|query: SpatialQuery| {
                [5.0_f32, 11.0, -1.0].map(|z| {
                    query
                        .cast_ray(
                            Vec3::new(20.0, 1.5, z),
                            Dir3::NEG_X,
                            40.0,
                            true,
                            &SpatialQueryFilter::default(),
                        )
                        .map(|hit| hit.distance)
                })
            })
            .expect("the spatial query runs");
        let [inside, past_the_end, before_the_start] = hits;
        let met = inside.expect("the side wall at x = 8 stops the ray");
        assert!((met - 12.0).abs() < 0.01, "met at {met}");
        assert_eq!(past_the_end, None, "an invisible wall past z = 10");
        assert_eq!(before_the_start, None, "an invisible wall before z = 0");
    }

    /// The node seed of [`tower`]'s grammar.
    const OWN_SEED: u64 = 1;

    /// A grammar whose height its seed draws (#1505): `Extrude(rand(2, 9))`
    /// on a 2 m square, so two seeds draw two towers. `seed` is the node's
    /// own.
    fn tower(seed: u64) -> Generator {
        serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.shape",
            "grammar_source": "Lot --> Extrude(rand(2, 9)) I(\"Block\")",
            "root_rule": "Lot",
            "footprint": [20_000, 0, 20_000],
            "seed": seed.to_string(),
        }))
        .expect("a Shape node")
    }

    /// An unsnapped absolute placement of `name` 10 m along per `slot`, with
    /// `seed` or none.
    fn placed(name: &str, slot: usize, seed: Option<u64>) -> Placement {
        Placement::Absolute {
            generator_ref: name.to_string(),
            transform: TransformData {
                translation: Fp3([slot as f32 * 10.0, 0.0, 0.0]),
                rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed,
            params: Default::default(),
            size: Default::default(),
        }
    }

    /// A room of `tower(OWN_SEED)` placed once per entry of `seeds`.
    fn towers(seeds: &[Option<u64>]) -> RoomRecord {
        let mut record = test_record(0);
        record
            .generators
            .insert("tower".to_string(), tower(OWN_SEED));
        record.placements = seeds
            .iter()
            .enumerate()
            .map(|(slot, seed)| placed("tower", slot, *seed))
            .collect();
        record
    }

    /// What each unit draws: every entity under its anchor with a mesh, as
    /// the bits of its transform under its parent and its mesh, in spawn
    /// order.
    fn drawn(app: &App) -> Vec<Vec<([u32; 10], AssetId<Mesh>)>> {
        let world = app.world();
        unit_anchors(app)
            .into_iter()
            .map(|anchor| {
                let mut parts = Vec::new();
                let mut todo = vec![anchor.expect("every unit spawns an anchor")];
                while let Some(entity) = todo.pop() {
                    if let (Some(tf), Some(mesh)) =
                        (world.get::<Transform>(entity), world.get::<Mesh3d>(entity))
                    {
                        let bits = [
                            tf.translation.to_array(),
                            tf.scale.to_array(),
                            [tf.rotation.x, tf.rotation.y, tf.rotation.z],
                        ]
                        .concat()
                        .into_iter()
                        .chain([tf.rotation.w])
                        .map(f32::to_bits)
                        .collect::<Vec<u32>>();
                        parts.push((bits.try_into().expect("ten floats"), mesh.id()));
                    }
                    if let Some(children) = world.get::<Children>(entity) {
                        todo.extend(children.iter().rev());
                    }
                }
                parts
            })
            .collect()
    }

    /// #1505: a placement's seed replaces its Shape node's own - not mixed
    /// with it. Two placements of one generator with two seeds draw two
    /// towers, a placement whose seed is the node's own draws, to the bit,
    /// what an unseeded one draws, and a seeded placement draws what the
    /// same tree with that seed written into it draws unseeded - the tree
    /// the agent's z-fighting check and the render tool read
    /// (`Generator::with_shape_seed`).
    #[test]
    fn a_placement_s_seed_replaces_its_shape_nodes_seed() {
        let mut record = towers(&[None, Some(OWN_SEED), Some(7), Some(8)]);
        record
            .generators
            .insert("tower_7".to_string(), tower(OWN_SEED).with_shape_seed(7));
        record.placements.push(placed("tower_7", 4, None));
        let mut app = compile_app(record);
        settle(&mut app);
        let drawn = drawn(&app);

        assert_eq!(drawn[0].len(), 1, "one block a tower: {:?}", drawn[0]);
        assert_eq!(drawn[1], drawn[0], "its own seed draws what no seed draws");
        assert_ne!(drawn[2], drawn[0], "seed 7 draws another tower");
        assert_ne!(drawn[3], drawn[2], "and seed 8 a third");
        assert_eq!(
            drawn[4], drawn[2],
            "the tree with 7 written into it draws what the placement's 7 draws"
        );
    }

    /// #1643: an absolute placement's grammar values are read over its
    /// grammar's own, each set of values its own variant in the cache, and
    /// a placement with none draws the grammar as it is.
    #[test]
    fn a_placement_s_values_are_read_over_its_grammars_own() {
        let mut record = test_record(0);
        let wide: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.shape",
            "grammar_source": "attr W = 1\nLot --> Size(W, 1, 1) I(\"Block\")",
            "root_rule": "Lot",
            "footprint": [10_000, 10_000, 10_000],
            "seed": "5",
        }))
        .expect("a Shape node");
        record.generators.insert("wide".to_string(), wide);
        let valued = |slot: usize, w: Option<f32>| {
            let mut placement = placed("wide", slot, None);
            if let (Placement::Absolute { params, .. }, Some(w)) = (&mut placement, w) {
                params.0.insert("W".to_string(), Fp(w));
            }
            placement
        };
        record.placements = vec![valued(0, None), valued(1, Some(2.0)), valued(2, Some(3.0))];
        let mut app = compile_app(record);
        settle(&mut app);
        let widths: Vec<f32> = drawn(&app)
            .iter()
            .map(|parts| f32::from_bits(parts[0].0[3]))
            .collect();
        assert_eq!(widths, [1.0, 2.0, 3.0]);
        let held: usize = shape_cache(&app).builds.values().map(HashMap::len).sum();
        assert_eq!(held, 3, "each set of values keeps its own derivation");
    }

    /// #1643: an instance set's unit is its anchor, stood as a grid's is and
    /// marked for the instance spawner, which draws its copies under it
    /// over the frames after; the compile spawns none of them.
    #[test]
    fn an_instance_set_is_its_anchor_marked_for_the_spawner() {
        let mut record = test_record(0);
        record.placements.push(Placement::Instances {
            generator_ref: "box".into(),
            transform: TransformData {
                translation: Fp3([4.0, 9.0, -2.0]),
                ..TransformData::default()
            },
            snap_to_terrain: false,
            solid: crate::pds::InstanceSolid::Shell,
            variants: Vec::new(),
            copies: vec![crate::pds::InstanceCopy::at(1.0, 1.0, 0.0); 3],
            line: None,
        });
        let mut app = compile_app(record);
        settle(&mut app);
        let anchor = unit_anchors(&app)[0].expect("an anchor");
        let world = app.world();
        assert!(
            world
                .get::<crate::world_builder::instances::InstanceSetRoot>(anchor)
                .is_some()
        );
        assert_eq!(world.get::<PlacementMarker>(anchor).map(|m| m.0), Some(0));
        assert_eq!(
            world.get::<Transform>(anchor).map(|t| t.translation),
            Some(Vec3::new(4.0, 9.0, -2.0))
        );
        assert!(
            world.get::<Children>(anchor).is_none(),
            "the copies are the spawner's"
        );
    }

    /// #1644: an edit of a set's copies alone keeps its unit - its anchor
    /// stays, for the instance spawner to follow the copies in place - and
    /// an edit of the set itself builds the unit anew.
    #[test]
    fn a_sets_copies_edited_keep_its_anchor() {
        let mut record = test_record(0);
        record.placements.push(Placement::Instances {
            generator_ref: "box".into(),
            transform: TransformData::default(),
            snap_to_terrain: false,
            solid: crate::pds::InstanceSolid::Shell,
            variants: Vec::new(),
            copies: vec![crate::pds::InstanceCopy::at(1.0, 1.0, 0.0)],
            line: None,
        });
        let mut app = compile_app(record);
        settle(&mut app);
        let first = unit_anchors(&app)[0];
        let edit = |app: &mut App, f: &dyn Fn(&mut Placement)| {
            f(&mut app
                .world_mut()
                .resource_mut::<LiveRoomRecord>()
                .0
                .placements[0]);
            settle(app);
        };
        edit(&mut app, &|placement| {
            if let Placement::Instances { copies, .. } = placement {
                copies.push(crate::pds::InstanceCopy::at(3.0, 1.0, 90.0));
            }
        });
        assert_eq!(unit_anchors(&app)[0], first, "copies alone keep the anchor");
        edit(&mut app, &|placement| {
            if let Placement::Instances { solid, .. } = placement {
                *solid = crate::pds::InstanceSolid::Box;
            }
        });
        assert_ne!(unit_anchors(&app)[0], first, "the set itself builds anew");
    }

    /// A grammar of a row of three 1 m blocks, all of one material: drawn
    /// merged, one mesh (#1578).
    fn row_of_three() -> Generator {
        serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.shape",
            "grammar_source": "Lot --> Extrude(1) Repeat(X, 1) { Cell }\nCell --> I(\"Block\")",
            "root_rule": "Lot",
            "footprint": [30_000, 0, 10_000],
            "seed": "1",
        }))
        .expect("a Shape node")
    }

    /// #1578: what the room's buildings merge stays under a bound, every
    /// variant its compile draws together - a merged building charges the
    /// room's entity budget a mesh a material, so that budget does not stop
    /// a seed of its own on each of many copies. With room held for three
    /// more terminals, two seeded rows of three blocks added to the room
    /// are judged in order: the first is drawn merged, one mesh, and the
    /// second as its three blocks, as before. A full plan judges them again
    /// against what the room draws then, so the room held before is gone
    /// and the second row, refused once, is drawn merged.
    #[test]
    fn a_room_merges_no_more_than_its_bound() {
        use crate::world_builder::shape::MERGE_ROOM_MAX_BOXES;
        let mut record = test_record(1);
        record.generators.insert("row".to_string(), row_of_three());
        let mut app = compile_app(record);
        settle(&mut app);
        app.world_mut()
            .resource_mut::<ShapeMeshCache>()
            .hold_merged(("elsewhere".to_string(), 0), MERGE_ROOM_MAX_BOXES - 3);
        let edit = |app: &mut App, f: &dyn Fn(&mut RoomRecord)| {
            f(&mut app.world_mut().resource_mut::<LiveRoomRecord>().0);
            settle(app);
        };
        edit(&mut app, &|record| {
            record.placements.push(placed("row", 1, Some(3)));
            record.placements.push(placed("row", 2, Some(4)));
        });
        let meshes = |app: &App| -> Vec<usize> { drawn(app).iter().map(Vec::len).collect() };
        assert_eq!(
            meshes(&app)[1..],
            [1, 3],
            "the first row merged, the second past the bound"
        );

        // The box taken away: a full plan.
        edit(&mut app, &|record| {
            record.placements.remove(0);
        });
        assert_eq!(meshes(&app), [1, 1], "both rows merged, judged again");
    }

    /// #1505: the geometry cache keeps one entry per node and seed. Three
    /// seeds and the node's own each keep theirs across a second compile
    /// (a full one: a placement removed) - the same derivation, not a
    /// re-derived copy - and the variant no placement draws any more is
    /// dropped by that compile's cache GC.
    #[test]
    fn each_seed_keeps_its_own_geometry_and_a_dropped_one_goes() {
        let mut app = compile_app(towers(&[Some(3), Some(4), Some(5), None]));
        settle(&mut app);
        let cached = |app: &App| -> Vec<((String, u64), usize)> {
            let mut entries: Vec<((String, u64), usize)> = shape_cache(app)
                .builds
                .iter()
                .flat_map(|(node, seeds)| {
                    seeds.iter().map(|(seed, built)| {
                        (
                            (node.clone(), *seed),
                            Arc::as_ptr(&built.value).cast::<()>() as usize,
                        )
                    })
                })
                .collect();
            entries.sort();
            entries
        };
        let first = cached(&app);
        let key = |seed: u64| ("tower".to_string(), seed);
        assert_eq!(
            first.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(),
            [key(OWN_SEED), key(3), key(4), key(5)],
            "one entry per seed drawn"
        );

        // Placement 2 (seed 5) removed: a shrink, so a full rebuild and GC.
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements
            .remove(2);
        settle(&mut app);
        let kept: Vec<((String, u64), usize)> =
            first.into_iter().filter(|(k, _)| *k != key(5)).collect();
        assert_eq!(
            cached(&app),
            kept,
            "the live variants kept their derivations, and seed 5's went"
        );
    }

    /// #1505: a seed change rebuilds the placement it is on, and no other -
    /// the per-placement fingerprint hashes the placement's JSON, the seed
    /// among it - and the rebuilt one draws the new seed; taking the seed
    /// off draws the node's own again.
    #[test]
    fn a_seed_change_rebuilds_its_placement_alone() {
        // The last tower is unseeded: what the node's own seed draws.
        let mut app = compile_settled(towers(&[Some(3), Some(4), Some(5), None]));
        let (anchors, before) = (unit_anchors(&app), drawn(&app));

        let reseed = |app: &mut App, seed: Option<u64>| {
            let mut record = app.world_mut().resource_mut::<LiveRoomRecord>();
            let Placement::Absolute { seed: at, .. } = &mut record.0.placements[1] else {
                panic!("towers are placed absolutely");
            };
            *at = seed;
        };
        reseed(&mut app, Some(9));
        settle(&mut app);
        let (after, now) = (unit_anchors(&app), drawn(&app));
        for unit in [0, 2, 3] {
            assert_eq!(after[unit], anchors[unit], "unit {unit} untouched");
            assert_eq!(now[unit], before[unit], "unit {unit} draws as it did");
        }
        assert_ne!(after[1], anchors[1], "unit 1 rebuilt");
        assert_ne!(now[1], before[1], "unit 1 draws seed 9");

        reseed(&mut app, None);
        settle(&mut app);
        assert_ne!(unit_anchors(&app)[1], after[1], "unit 1 rebuilt again");
        assert_eq!(
            drawn(&app)[1],
            before[3],
            "unseeded, it draws the node's own seed"
        );
    }

    /// [`compile_app`] for `record`, settled.
    fn compile_settled(record: RoomRecord) -> App {
        let mut app = compile_app(record);
        settle(&mut app);
        app
    }

    /// #1505: the seed is for shape grammars and nothing else. A tree of a
    /// stochastic L-system under a box, placed with a seed and without,
    /// draws the same meshes in the same places - though the L-system with
    /// that seed written into its own draws another shrub, so a seed that
    /// reached it would show.
    #[test]
    fn a_seed_on_a_tree_with_no_grammar_draws_it_as_before() {
        let mut shrub = crate::catalogue::by_slug("lsys_dead_shrub")
            .expect("a stochastic L-system in the catalogue")
            .build("");
        // Plain materials: the meshes are what is compared.
        if let GeneratorKind::LSystem { materials, .. } = &mut shrub.kind {
            materials.clear();
        }
        let mut tree = Generator::default_cuboid();
        tree.children.push(shrub.clone());
        let mut reseeded = tree.clone();
        if let GeneratorKind::LSystem { seed, .. } = &mut reseeded.children[0].kind {
            *seed = 99;
        }
        let mut record = test_record(0);
        record.generators.insert("shrub".to_string(), tree);
        record.generators.insert("shrub_99".to_string(), reseeded);
        record.placements = vec![
            placed("shrub", 0, None),
            placed("shrub", 1, Some(99)),
            placed("shrub_99", 2, None),
        ];
        let app = compile_settled(record);
        let drawn = drawn(&app);
        assert!(drawn[0].len() >= 2, "a box and a shrub: {:?}", drawn[0]);
        assert_ne!(
            drawn[2], drawn[0],
            "fixture: the L-system's own seed changes what it draws"
        );
        assert_eq!(drawn[1], drawn[0], "a placement's seed leaves it alone");
    }

    /// #1505: a placement's seed reaches every Shape node of the tree it
    /// plants, however deep - not the root alone. Every Ashmere house is a
    /// grammar under a primitive; here a box holds one tower and a second
    /// box, which holds another. Placed with the towers' own seed it draws
    /// what it draws with none; placed with 7, what the tree with 7 written
    /// into both towers draws.
    #[test]
    fn a_placement_s_seed_reaches_every_grammar_under_a_primitive() {
        let mut upper = Generator::default_cuboid();
        upper.transform.translation = Fp3([0.0, 3.0, 0.0]);
        upper.children.push(tower(OWN_SEED));
        let mut house = Generator::default_cuboid();
        house.children = vec![tower(OWN_SEED), upper];
        let mut record = test_record(0);
        record
            .generators
            .insert("house_7".to_string(), house.with_shape_seed(7));
        record.generators.insert("house".to_string(), house);
        record.placements = vec![
            placed("house", 0, None),
            placed("house", 1, Some(OWN_SEED)),
            placed("house", 2, Some(7)),
            placed("house_7", 3, None),
        ];
        let drawn = drawn(&compile_settled(record));

        assert_eq!(drawn[0].len(), 4, "two boxes, two towers: {:?}", drawn[0]);
        assert_eq!(drawn[1], drawn[0], "their own seed draws what none draws");
        assert_ne!(drawn[2], drawn[0], "fixture: 7 draws other towers");
        assert_eq!(
            drawn[2], drawn[3],
            "7 reaches both towers, the one in the second box too"
        );
    }

    /// #1505: a placement's seed is for shape grammars alone. A particle
    /// system in the tree keeps its own seed, so every copy of one
    /// generator emits the same stream - houses moved onto one shared
    /// generator keep their houses but share one chimney's smoke, which
    /// docs/building.md says. A box with a grammar and an emitter of seed
    /// 42, placed with no seed, with 7 and with 42: each emitter's RNG
    /// starts from 42.
    #[test]
    fn a_placement_s_seed_leaves_a_particle_system_its_own() {
        let mut smoke = Generator::from_kind(GeneratorKind::default_particles());
        let GeneratorKind::ParticleSystem(params) = &mut smoke.kind else {
            panic!("default_particles is a particle system");
        };
        params.seed = 42;
        let mut house = Generator::default_cuboid();
        house.children = vec![tower(OWN_SEED), smoke];
        let mut record = test_record(0);
        record.generators.insert("house".to_string(), house);
        record.placements = vec![
            placed("house", 0, None),
            placed("house", 1, Some(7)),
            placed("house", 2, Some(42)),
        ];
        let app = compile_settled(record);
        let world = app.world();
        let seeds: Vec<Vec<[u8; 32]>> = unit_anchors(&app)
            .into_iter()
            .map(|anchor| {
                let mut seeds = Vec::new();
                let mut todo = vec![anchor.expect("every unit spawns an anchor")];
                while let Some(entity) = todo.pop() {
                    if let Some(state) =
                        world.get::<crate::world_builder::particles::EmitterState>(entity)
                    {
                        seeds.push(state.rng.get_seed());
                    }
                    if let Some(children) = world.get::<Children>(entity) {
                        todo.extend(children.iter());
                    }
                }
                seeds
            })
            .collect();
        let own = ChaCha8Rng::seed_from_u64(42).get_seed();
        assert_eq!(seeds, vec![vec![own]; 3]);
        assert_ne!(
            drawn(&app)[1],
            drawn(&app)[0],
            "fixture: the placement's 7 reached the grammar"
        );
    }

    /// A grammar that tosses a coin by its seed (#1505): a 2 m block, or
    /// nothing - and a derivation that draws nothing is a grammar error.
    /// `seed` is the node's own.
    fn coin_hut(seed: u64) -> Generator {
        serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.shape",
            "grammar_source": "Lot --> 50% Solid | 50% Void\n\
                               Solid --> Extrude(2) I(\"Block\")\n\
                               Void --> NIL",
            "root_rule": "Lot",
            "footprint": [20_000, 0, 20_000],
            "seed": seed.to_string(),
        }))
        .expect("a Shape node")
    }

    /// Seeds for [`coin_hut`]: two that draw its block, and one that draws
    /// nothing - found by deriving, so that a change in how the grammar
    /// engine tosses its coins moves the seeds, not the test.
    fn hut_seeds() -> ([u64; 2], u64) {
        let draws = |seed: u64| {
            coin_hut(seed)
                .kind
                .shape_def()
                .expect("a Shape node")
                .derive()
                .is_ok()
        };
        let mut good = (1..64).filter(|&seed| draws(seed));
        let good = [
            good.next().expect("a seed that draws"),
            good.next().expect("a second"),
        ];
        let bad = (1..64)
            .find(|&seed| !draws(seed))
            .expect("a seed that draws nothing");
        (good, bad)
    }

    /// #1505: a Shape node drawn with several seeds shows an error as long
    /// as the world draws it with a seed that fails - whichever copy
    /// compiled last, and after a compile that rebuilt only a copy that
    /// draws. A hut whose own seed draws its block, placed with no seed and
    /// with a seed that draws nothing: the node's grammar status names the
    /// failing placement and seed, in either order and after the unseeded
    /// copy alone is moved (a cache hit); it clears once that placement's
    /// seed draws, and once the grammar is fixed for the failing seed.
    #[test]
    fn a_failing_seed_keeps_its_grammar_error_showing() {
        use crate::world_builder::grammar_diag::{GrammarDiagnostics, GrammarStatus};
        let ([own, other], bad) = hut_seeds();
        let compiled = |seeds: [Option<u64>; 2]| {
            let mut record = test_record(0);
            record.generators.insert("hut".to_string(), coin_hut(own));
            record.placements = seeds
                .iter()
                .enumerate()
                .map(|(slot, seed)| placed("hut", slot, *seed))
                .collect();
            let mut app = compile_app(record);
            app.init_resource::<GrammarDiagnostics>();
            settle(&mut app);
            app
        };
        let status = |app: &App| {
            app.world()
                .resource::<GrammarDiagnostics>()
                .get("hut")
                .cloned()
        };
        let failing = |at: usize| {
            Some(GrammarStatus::Error {
                message: format!(
                    "with placement #{at}'s seed {bad}: \
                     grammar produced no geometry (no terminal shapes)"
                ),
            })
        };
        let edit = |app: &mut App, change: &dyn Fn(&mut RoomRecord)| {
            change(&mut app.world_mut().resource_mut::<LiveRoomRecord>().0);
            settle(app);
        };

        for (seeds, at) in [([Some(bad), None], 0), ([None, Some(bad)], 1)] {
            let app = compiled(seeds);
            let drawn = drawn(&app);
            assert_eq!(
                (drawn[at].len(), drawn[1 - at].len()),
                (0, 1),
                "fixture: {seeds:?} draw nothing and a block"
            );
            assert_eq!(status(&app), failing(at), "{seeds:?}");
        }

        let mut app = compiled([Some(bad), None]);
        let anchors = unit_anchors(&app);
        edit(&mut app, &|record| {
            let Placement::Absolute { transform, .. } = &mut record.placements[1] else {
                panic!("huts are placed absolutely");
            };
            transform.translation.0[2] += 5.0;
        });
        let moved = unit_anchors(&app);
        assert_eq!(moved[0], anchors[0], "fixture: the failing copy is kept");
        assert_ne!(moved[1], anchors[1], "fixture: the unseeded one rebuilt");
        assert_eq!(status(&app), failing(0), "a rebuilt copy that draws");

        edit(&mut app, &|record| {
            let Placement::Absolute { seed, .. } = &mut record.placements[0] else {
                panic!("huts are placed absolutely");
            };
            *seed = Some(other);
        });
        assert_eq!(status(&app), Some(GrammarStatus::Ok), "reseeded to draw");
        // What no placement draws any more is forgotten when the node is
        // next derived - here with the placement's new seed - a dead build
        // too, not kept until a full compile.
        let failed = |app: &App| {
            shape_cache(app)
                .failures
                .get("hut")
                .is_some_and(|seeds| seeds.contains_key(&bad))
        };
        assert!(!failed(&app), "forgotten at the reseed");
        // And a full compile's GC drops one that no copy derived since: the
        // failing placement removed, the copy left hits the cache.
        let mut app = compiled([Some(bad), None]);
        assert!(failed(&app), "fixture: remembered while drawn");
        edit(&mut app, &|record| {
            record.placements.remove(0);
        });
        assert!(!failed(&app), "dropped by a full compile's GC");
        assert_eq!(status(&app), Some(GrammarStatus::Ok), "the copy left draws");

        let mut app = compiled([Some(bad), None]);
        edit(&mut app, &|record| {
            let GeneratorKind::Shape { grammar_source, .. } =
                &mut record.generators.get_mut("hut").expect("the hut").kind
            else {
                panic!("the hut is a Shape node");
            };
            *grammar_source = "Lot --> Extrude(2) I(\"Block\")".to_string();
        });
        assert_eq!(drawn(&app)[0].len(), 1, "fixed, the failing seed draws");
        assert_eq!(status(&app), Some(GrammarStatus::Ok), "fixed");
    }

    /// Point placement `at` of the live record at the test record's box,
    /// as the Placements tab's Item combo does, and settle.
    fn retarget(app: &mut App, at: usize) {
        {
            let mut live = app.world_mut().resource_mut::<LiveRoomRecord>();
            let Placement::Absolute { generator_ref, .. } = &mut live.0.placements[at] else {
                panic!("placed absolutely");
            };
            *generator_ref = "box".to_string();
        }
        settle(app);
    }

    /// Give placement `at` of the live record `seed`, and settle.
    fn reseed(app: &mut App, at: usize, seed: Option<u64>) {
        {
            let mut live = app.world_mut().resource_mut::<LiveRoomRecord>();
            let Placement::Absolute { seed: given, .. } = &mut live.0.placements[at] else {
                panic!("placed absolutely");
            };
            *given = seed;
        }
        settle(app);
    }

    /// A room of [`coin_hut`] with its own seed `own` as "hut", placed
    /// once per entry of `seeds`, beside the test record's "box"; compiled,
    /// with the grammar statuses kept.
    fn huts(own: u64, seeds: &[Option<u64>]) -> App {
        let mut record = test_record(0);
        record.generators.insert("hut".to_string(), coin_hut(own));
        record.placements = seeds
            .iter()
            .enumerate()
            .map(|(slot, seed)| placed("hut", slot, *seed))
            .collect();
        let mut app = compile_app(record);
        app.init_resource::<crate::world_builder::grammar_diag::GrammarDiagnostics>();
        settle(&mut app);
        app
    }

    /// The grammar status of the node filed under `key`.
    fn status_of(
        app: &App,
        key: &str,
    ) -> Option<crate::world_builder::grammar_diag::GrammarStatus> {
        app.world()
            .resource::<crate::world_builder::grammar_diag::GrammarDiagnostics>()
            .get(key)
            .cloned()
    }

    /// The status of a hut drawn with `seed` by placement `at`, which draws
    /// nothing.
    fn drew_nothing(
        at: usize,
        seed: u64,
    ) -> Option<crate::world_builder::grammar_diag::GrammarStatus> {
        Some(crate::world_builder::grammar_diag::GrammarStatus::Error {
            message: format!(
                "with placement #{at}'s seed {seed}: \
                 grammar produced no geometry (no terminal shapes)"
            ),
        })
    }

    /// A seed with which [`coin_hut`] draws nothing, other than `not`.
    fn another_seed_drawing_nothing(not: u64) -> u64 {
        (1..256)
            .find(|&seed| {
                seed != not
                    && coin_hut(seed)
                        .kind
                        .shape_def()
                        .expect("a Shape node")
                        .derive()
                        .is_err()
            })
            .expect("a second seed that draws nothing")
    }

    /// #1505: a placement that drew the hut with a seed that draws nothing,
    /// pointed at another item, takes its error with it. The edit rebuilds
    /// that unit, as the box, and writes the hut's status anew from the
    /// placements as they are - where they are planned, not by building the
    /// hut's copy left again: Ok, since no placement draws the hut with a
    /// failing seed any more. The hut left was moved first, so its copy,
    /// built again by a compile that does not end in a GC, read the failing
    /// seed last: what it read must not outlive the placements it read.
    #[test]
    fn a_retargeted_failing_placement_leaves_no_error_behind() {
        let ([own, _], bad) = hut_seeds();
        let mut app = huts(own, &[Some(bad), None]);
        {
            let mut live = app.world_mut().resource_mut::<LiveRoomRecord>();
            let Placement::Absolute { transform, .. } = &mut live.0.placements[1] else {
                panic!("placed absolutely");
            };
            transform.translation.0[2] += 5.0;
        }
        settle(&mut app);
        assert_eq!(status_of(&app, "hut"), drew_nothing(0, bad), "fixture");
        let anchors = unit_anchors(&app);
        retarget(&mut app, 0);
        let now = unit_anchors(&app);
        assert_ne!(now[0], anchors[0], "unit 0 rebuilt as the box");
        assert_eq!(now[1], anchors[1], "the hut left is not built again");
        assert_eq!(
            status_of(&app, "hut"),
            Some(crate::world_builder::grammar_diag::GrammarStatus::Ok)
        );
    }

    /// #1505: of two placements drawing the hut with seeds that draw
    /// nothing, the one the status names - the copy compiled last - is
    /// pointed at the box: the status names the other, which still draws
    /// the hut so.
    #[test]
    fn a_retargeted_failing_placement_leaves_the_error_still_drawn() {
        let ([own, _], bad) = hut_seeds();
        let worse = another_seed_drawing_nothing(bad);
        let mut app = huts(own, &[Some(bad), Some(worse)]);
        assert_eq!(status_of(&app, "hut"), drew_nothing(1, worse), "fixture");
        retarget(&mut app, 1);
        assert_eq!(status_of(&app, "hut"), drew_nothing(0, bad));
    }

    /// #1505: a generator no placement places draws nothing, and has no
    /// status to show - not the error naming the seed of the placement that
    /// left it. The hut's only placement pointed at the box, and a yard's
    /// only placement removed: neither the hut's own status nor the one of
    /// the grammar under the yard's box is left.
    #[test]
    fn a_generator_no_placement_places_keeps_no_status() {
        let ([own, _], bad) = hut_seeds();
        let mut app = huts(own, &[Some(bad)]);
        assert_eq!(status_of(&app, "hut"), drew_nothing(0, bad), "fixture");
        retarget(&mut app, 0);
        assert_eq!(status_of(&app, "hut"), None, "pointed at the box");

        let mut yard = Generator::default_cuboid();
        yard.children.push(coin_hut(own));
        let mut record = test_record(1);
        record.generators.insert("yard".to_string(), yard);
        record.placements.push(placed("yard", 1, Some(bad)));
        let mut app = compile_app(record);
        app.init_resource::<crate::world_builder::grammar_diag::GrammarDiagnostics>();
        settle(&mut app);
        assert_eq!(status_of(&app, "yard/0"), drew_nothing(1, bad), "fixture");
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements
            .remove(1);
        settle(&mut app);
        assert_eq!(status_of(&app, "yard/0"), None, "removed");
    }

    /// #1505: pointing a placement at another item rebuilds only that unit
    /// where the generator it placed before draws with every seed: the
    /// other copy of it is not built again, so it does not blink.
    #[test]
    fn a_retarget_off_a_generator_that_draws_rebuilds_nothing_else() {
        let mut app = compile_settled(towers(&[Some(3), None]));
        let anchors = unit_anchors(&app);
        retarget(&mut app, 0);
        let now = unit_anchors(&app);
        assert_ne!(now[0], anchors[0], "unit 0 rebuilt as the box");
        assert_eq!(now[1], anchors[1], "the tower left is not built again");
    }

    /// #1505: nor where the generator it placed before draws nothing with
    /// the seed that placement gave it. Its statuses are written anew where
    /// the placements are planned, from what the cache remembers, so no
    /// copy of it is built again to write them - here a scatter of the hut,
    /// its first copy left, which would blink out and fill back in over
    /// many frames to rewrite one line.
    #[test]
    fn a_retarget_off_a_failing_generator_builds_no_copy_left_again() {
        use crate::world_builder::grammar_diag::GrammarStatus;
        let ([own, _], bad) = hut_seeds();
        let mut record = test_record(0);
        record.generators.insert("hut".to_string(), coin_hut(own));
        record.placements = vec![scattered("hut", 500), placed("hut", 1, Some(bad))];
        let mut app = compile_app(record);
        app.init_resource::<crate::world_builder::grammar_diag::GrammarDiagnostics>();
        settle(&mut app);
        assert_eq!(status_of(&app, "hut"), drew_nothing(1, bad), "fixture");
        let anchors = unit_anchors(&app);
        retarget(&mut app, 1);
        let now = unit_anchors(&app);
        assert_ne!(now[1], anchors[1], "fixture: unit 1 rebuilt as the box");
        assert_eq!(now[0], anchors[0], "the scatter left is not built again");
        assert_eq!(status_of(&app, "hut"), Some(GrammarStatus::Ok));
    }

    /// #1505: a placement's seed changed through many values - a person
    /// trying one variant after another - leaves no trail of them in the
    /// cache. Each change is an incremental compile, which runs no GC; the
    /// variant no placement draws any more is forgotten when the node is
    /// next derived.
    #[test]
    fn a_seed_changed_through_many_values_keeps_no_trail() {
        let mut app = compile_settled(towers(&[Some(3), None]));
        let unseeded = unit_anchors(&app)[1];
        for seed in 10..20 {
            reseed(&mut app, 0, Some(seed));
        }
        assert_eq!(
            unit_anchors(&app)[1],
            unseeded,
            "fixture: incremental compiles alone"
        );
        let mut held: Vec<(String, u64)> = shape_cache(&app)
            .builds
            .iter()
            .flat_map(|(node, seeds)| seeds.keys().map(move |seed| (node.clone(), *seed)))
            .collect();
        held.sort();
        let key = |seed: u64| ("tower".to_string(), seed);
        assert_eq!(held, [key(OWN_SEED), key(19)]);
    }

    /// A box holding `grammars` Shape nodes whose grammar draws nothing
    /// whatever its seed (#1505).
    fn barren(grammars: usize) -> Generator {
        let nothing: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.shape",
            "grammar_source": "Lot --> NIL",
            "root_rule": "Lot",
            "footprint": [20_000, 0, 20_000],
            "seed": "1",
        }))
        .expect("a Shape node");
        let mut root = Generator::default_cuboid();
        root.children = vec![nothing; grammars];
        root
    }

    /// #1505: a copy that draws nothing spawns nothing, so the room's
    /// entity budget does not bound what the cache remembers of such
    /// copies: 33 grammars that draw nothing, placed 32 times with 32
    /// seeds, are 1056 variants, of which the cache remembers
    /// `MAX_REMEMBERED_FAILURES` - and the status still shows the error.
    #[test]
    fn a_compile_remembers_so_many_failures_and_no_more() {
        use crate::world_builder::shape::MAX_REMEMBERED_FAILURES;
        let mut record = test_record(0);
        record.generators.insert("g".to_string(), barren(33));
        record.placements = (1..=32)
            .map(|seed| placed("g", seed, Some(seed as u64)))
            .collect();
        let mut app = compile_app(record);
        app.init_resource::<crate::world_builder::grammar_diag::GrammarDiagnostics>();
        settle(&mut app);
        assert_eq!(remembered_failures(&app), MAX_REMEMBERED_FAILURES);
        assert!(
            matches!(
                status_of(&app, "g/0"),
                Some(crate::world_builder::grammar_diag::GrammarStatus::Error { .. })
            ),
            "{:?}",
            status_of(&app, "g/0")
        );
    }

    /// #1505: the compile's touch-set holds only the variants the cache
    /// holds, so it is bounded as the cache is, and not by the number of
    /// copies that draw nothing: one unit of more grammars that draw
    /// nothing than the cache remembers, with a scatter after it that keeps
    /// the job running past the first frame, leaves no more touched than
    /// remembered.
    #[test]
    fn the_touch_set_holds_only_what_the_cache_holds() {
        use crate::world_builder::shape::MAX_REMEMBERED_FAILURES;
        let mut record = test_record(0);
        record
            .generators
            .insert("g".to_string(), barren(MAX_REMEMBERED_FAILURES + 76));
        record.placements = vec![
            placed("g", 0, Some(7)),
            Placement::Scatter {
                generator_ref: "box".to_string(),
                bounds: ScatterBounds::Circle {
                    center: crate::pds::Fp2([0.0, 0.0]),
                    radius: Fp(50.0),
                },
                count: 100_000,
                local_seed: 7,
                biome_filter: Default::default(),
                snap_to_terrain: false,
                random_yaw: false,
                avoid_urban: false,
                float_on_water: false,
                naturalness: Default::default(),
            },
        ];
        let mut app = compile_app(record);
        app.update();
        assert_eq!(
            remembered_failures(&app),
            MAX_REMEMBERED_FAILURES,
            "fixture: more drew nothing than are remembered"
        );
        let job = app.world().resource::<CompileJob>();
        let active = job
            .0
            .as_ref()
            .expect("fixture: the scatter keeps the job running");
        assert!(
            active.touched.shape_mesh.len() <= MAX_REMEMBERED_FAILURES,
            "{} touched",
            active.touched.shape_mesh.len()
        );
    }

    /// #1505: a Shape node that never drew nothing writes its status without
    /// a look at any other node's failures - which a world of seeded copies
    /// can hold a thousand of - where it used to go through them all for
    /// every copy it drew. A hut whose seed draws nothing is its own to
    /// look at.
    #[test]
    fn a_node_that_never_failed_looks_at_no_failure() {
        let ([own, _], bad) = hut_seeds();
        let mut record = towers(&[Some(3), None, Some(4)]);
        record.generators.insert("hut".to_string(), coin_hut(own));
        record.placements.push(placed("hut", 3, Some(bad)));
        record.placements.push(placed("hut", 4, None));
        let mut app = compile_app(record);
        {
            let mut cache = app.world_mut().resource_mut::<ShapeMeshCache>();
            for node in 0..1000 {
                let failed = Err("grammar produced no geometry (no terminal shapes)".to_owned());
                assert!(cache.remember((format!("dead/{node}"), 1), 1, &failed));
            }
        }
        settle(&mut app);
        // The hut's copy that draws has its own one failure in view; the
        // towers, none.
        assert_eq!(shape_cache(&app).failures_in_view, 1);
    }

    /// Seeds with which [`coin_hut`] draws its block, `n` of them.
    fn seeds_that_draw(n: usize) -> Vec<u64> {
        let seeds: Vec<u64> = (1..1024)
            .filter(|&seed| {
                coin_hut(seed)
                    .kind
                    .shape_def()
                    .expect("a Shape node")
                    .derive()
                    .is_ok()
            })
            .take(n)
            .collect();
        assert_eq!(seeds.len(), n, "fixture: {n} seeds that draw");
        seeds
    }

    /// A scatter of `count` copies of `name` round the origin.
    fn scattered(name: &str, count: u32) -> Placement {
        Placement::Scatter {
            generator_ref: name.to_string(),
            bounds: ScatterBounds::Circle {
                center: crate::pds::Fp2([0.0, 0.0]),
                radius: Fp(50.0),
            },
            count,
            local_seed: 7,
            biome_filter: Default::default(),
            snap_to_terrain: false,
            random_yaw: false,
            avoid_urban: false,
            float_on_water: false,
            naturalness: Default::default(),
        }
    }

    /// #2156: a scatter of three individuals grows its plant from its own
    /// seed and the two after it, copy by copy in turn, each meshed once -
    /// and the copies stand where they stood when they were all one plant.
    #[test]
    fn a_scatter_mixes_its_plants_individuals() {
        /// Where a copy stands, and its meshes with their vertices.
        type Drawn = (Vec3, Vec<(usize, AssetId<Mesh>)>);

        let plant = || {
            let mut plant = crate::catalogue::by_slug("lsys_coneflower")
                .expect("the catalogue's coneflower")
                .build("");
            let GeneratorKind::LSystem { iterations, .. } = &mut plant.kind else {
                panic!("the coneflower is an L-system");
            };
            *iterations = 9;
            plant
        };
        let grown = |seed_after: u64, individuals: u32| {
            let mut record = test_record(0);
            let mut plant = plant();
            if let GeneratorKind::LSystem { seed, .. } = &mut plant.kind {
                *seed += seed_after;
            }
            record.generators.insert("plant".to_string(), plant);
            let mut scatter = scattered("plant", 9);
            if let Placement::Scatter { naturalness, .. } = &mut scatter {
                naturalness.individuals = individuals;
            }
            record.placements = vec![scatter];
            let mut app = compile_app(record);
            settle(&mut app);
            let mut copies: Vec<Drawn> = Vec::new();
            let roots: Vec<(Vec3, Vec<Entity>)> = app
                .world_mut()
                .query::<(&crate::world_builder::PrimMarker, &Transform, &Children)>()
                .iter(app.world())
                .filter(|(marker, ..)| marker.generator_ref == "plant")
                .map(|(_, at, parts)| (at.translation, parts.iter().collect()))
                .collect();
            let meshes = app.world().resource::<Assets<Mesh>>();
            for (at, parts) in roots {
                let drawn = parts
                    .iter()
                    .filter_map(|&part| app.world().get::<Mesh3d>(part))
                    .map(|mesh| {
                        let vertices = meshes.get(&mesh.0).map_or(0, Mesh::count_vertices);
                        (vertices, mesh.0.id())
                    })
                    .collect();
                copies.push((at, drawn));
            }
            copies.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
            copies
        };
        // A copy by what it draws, told apart by its meshes' vertices.
        let kinds = |copies: &[Drawn]| {
            let mut kinds: Vec<Vec<usize>> = copies
                .iter()
                .map(|(_, parts)| {
                    let mut sizes: Vec<usize> = parts.iter().map(|part| part.0).collect();
                    sizes.sort_unstable();
                    sizes
                })
                .collect();
            kinds.sort();
            kinds
        };
        let (one, mixed) = (grown(0, 0), grown(0, 3));
        assert_eq!((one.len(), mixed.len()), (9, 9), "fixture: every copy");
        for (a, b) in one.iter().zip(&mixed) {
            assert_eq!(a.0, b.0, "mixing them moved a copy");
        }
        let mut expected = Vec::new();
        for after in 0..3 {
            expected.extend_from_slice(&kinds(&grown(after, 1))[..3]);
        }
        expected.sort();
        assert_eq!(kinds(&mixed), expected, "three of each seed");
        let mut distinct = expected.clone();
        distinct.dedup();
        assert_eq!(distinct.len(), 3, "fixture: three seeds, three plants");
        // Nine copies, and no more meshes than three plants have.
        let meshes: std::collections::HashSet<_> = mixed
            .iter()
            .flat_map(|(_, parts)| parts.iter().map(|part| part.1))
            .collect();
        let parts: usize = distinct.iter().map(Vec::len).sum();
        assert_eq!(meshes.len(), parts, "each individual is meshed once");
    }

    /// #1765: a scatter's copies tilt with the ground as far as
    /// `ground_tilt` asks, compiled for real on a ramp rising half a metre
    /// per metre of +X: at 0 they stand upright, at 1 each one's up is the
    /// ground's normal under it, at a half they lean half the slope - and
    /// the tilt moves none of them, since it draws nothing from either
    /// stream.
    #[test]
    fn a_scatter_tilts_its_copies_with_the_ground_without_moving_them() {
        let copies = |ground_tilt: f32| {
            let mut record = test_record(0);
            let mut scatter = scattered("box", 12);
            if let Placement::Scatter { naturalness, .. } = &mut scatter {
                naturalness.ground_tilt = Fp(ground_tilt);
            }
            record.placements = vec![scatter];
            let mut hm = bevy_symbios_ground::HeightMap::new(121, 121, 1.0);
            for cz in 0..121 {
                for cx in 0..121 {
                    *hm.get_mut(cx, cz) = 0.5 * (cx as f32 - 60.0);
                }
            }
            let mut app = compile_app(record);
            app.insert_resource(FinishedHeightMap(hm, None));
            settle(&mut app);
            let mut copies: Vec<(Vec3, Vec3)> = app
                .world_mut()
                .query::<(&crate::world_builder::PrimMarker, &Transform)>()
                .iter(app.world())
                .filter(|(marker, _)| marker.generator_ref == "box" && marker.path.is_empty())
                .map(|(_, tf)| (tf.translation, tf.rotation * Vec3::Y))
                .collect();
            copies.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.z.total_cmp(&b.0.z)));
            copies
        };
        let ground = Vec3::new(-0.5, 1.0, 0.0).normalize();
        let slope = ground.angle_between(Vec3::Y);
        let (upright, half, lying) = (copies(0.0), copies(0.5), copies(1.0));
        assert_eq!(upright.len(), 12, "fixture: every copy placed");
        for (at, up) in &upright {
            assert!((*up - Vec3::Y).length() < 1e-6, "upright at {at}: {up}");
        }
        for (at, up) in &half {
            let lean = up.angle_between(Vec3::Y);
            assert!((lean - slope * 0.5).abs() < 1e-3, "half at {at}: {lean}");
        }
        for (at, up) in &lying {
            assert!((*up - ground).length() < 1e-3, "lying at {at}: {up}");
        }
        let places = |copies: &[(Vec3, Vec3)]| copies.iter().map(|c| c.0).collect::<Vec<_>>();
        assert_eq!(places(&upright), places(&lying), "the tilt moved a copy");
        assert_eq!(places(&upright), places(&half));
    }

    /// A scatter's copies of the test box, each as its translation in its
    /// anchor's frame, its up in the world - its own turn under its
    /// anchor's, read off the anchor it hangs from.
    fn tilted_copies(app: &mut App) -> Vec<(Vec3, Vec3)> {
        let copies: Vec<(Vec3, Quat, Entity)> = app
            .world_mut()
            .query::<(&crate::world_builder::PrimMarker, &Transform, &ChildOf)>()
            .iter(app.world())
            .filter(|(marker, ..)| marker.generator_ref == "box" && marker.path.is_empty())
            .map(|(_, tf, child_of)| (tf.translation, tf.rotation, child_of.parent()))
            .collect();
        copies
            .into_iter()
            .map(|(at, rotation, anchor)| {
                let anchor = app.world().get::<Transform>(anchor).expect("its anchor");
                (at, anchor.rotation * (rotation * Vec3::Y))
            })
            .collect()
    }

    /// #1765: the ground's normal is turned into a copy's anchor frame, so
    /// a copy of a turned rect scatter, yawed at random, lies on the ground
    /// in the world: on a ramp falling off both axes, each copy's world up
    /// is the ground's normal.
    #[test]
    fn a_turned_scatter_lays_its_copies_on_the_ground_in_the_world() {
        let mut record = test_record(0);
        record.placements = vec![Placement::Scatter {
            generator_ref: "box".to_string(),
            bounds: ScatterBounds::Rect {
                center: crate::pds::Fp2([5.0, -3.0]),
                extents: crate::pds::Fp2([30.0, 20.0]),
                rotation: Fp(0.9),
            },
            count: 12,
            local_seed: 11,
            biome_filter: Default::default(),
            snap_to_terrain: false,
            random_yaw: true,
            avoid_urban: false,
            float_on_water: false,
            naturalness: crate::pds::ScatterNaturalness {
                ground_tilt: Fp(1.0),
                ..Default::default()
            },
        }];
        let mut hm = bevy_symbios_ground::HeightMap::new(121, 121, 1.0);
        for cz in 0..121 {
            for cx in 0..121 {
                *hm.get_mut(cx, cz) = 0.4 * (cx as f32 - 60.0) + 0.3 * (cz as f32 - 60.0);
            }
        }
        let mut app = compile_app(record);
        app.insert_resource(FinishedHeightMap(hm, None));
        settle(&mut app);
        let ground = Vec3::new(-0.4, 1.0, -0.3).normalize();
        let copies = tilted_copies(&mut app);
        assert_eq!(copies.len(), 12, "fixture: every copy placed");
        for (at, up) in copies {
            assert!((up - ground).length() < 1e-3, "at {at}: {up} on {ground}");
        }
    }

    /// #1765: a copy floating on water stays level - water is level -
    /// while a copy of the same scatter on the bank lies on its slope: a
    /// floating scatter over a ramp that runs under a sea at 0 m.
    #[test]
    fn a_floating_copy_stays_level_and_a_copy_on_the_bank_lies_on_it() {
        let mut record = test_record(0);
        let mut terrain = Generator::from_kind(GeneratorKind::Terrain(Default::default()));
        terrain
            .children
            .push(Generator::from_kind(GeneratorKind::Water {
                surface: Default::default(),
            }));
        record
            .generators
            .insert("base_terrain".to_string(), terrain);
        let mut scatter = scattered("box", 24);
        if let Placement::Scatter {
            naturalness,
            float_on_water,
            biome_filter,
            ..
        } = &mut scatter
        {
            naturalness.ground_tilt = Fp(1.0);
            *float_on_water = true;
            biome_filter.water = crate::pds::WaterRelation::Both;
        }
        record.placements = vec![
            Placement::Absolute {
                generator_ref: "base_terrain".to_string(),
                transform: TransformData::default(),
                snap_to_terrain: false,
                avoid_water: false,
                avoid_water_clearance: Fp(0.0),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            },
            scatter,
        ];
        // Under the sea west of x = 0, a bank rising half a metre a metre
        // east of it.
        let mut hm = bevy_symbios_ground::HeightMap::new(121, 121, 1.0);
        for cz in 0..121 {
            for cx in 0..121 {
                *hm.get_mut(cx, cz) = 0.5 * (cx as f32 - 60.0);
            }
        }
        let mut app = compile_app(record);
        app.insert_resource(FinishedHeightMap(hm, None));
        settle(&mut app);
        let bank = Vec3::new(-0.5, 1.0, 0.0).normalize();
        let copies = tilted_copies(&mut app);
        let (afloat, ashore): (Vec<_>, Vec<_>) = copies.iter().partition(|(at, _)| at.x < 0.0);
        assert!(
            !afloat.is_empty() && !ashore.is_empty(),
            "fixture: {copies:?}"
        );
        for (at, up) in afloat {
            assert!((up - Vec3::Y).length() < 1e-6, "afloat at {at}: {up}");
        }
        for (at, up) in ashore {
            assert!((up - bank).length() < 1e-3, "ashore at {at}: {up}");
        }
    }

    /// #1505: nor does a node that did draw nothing with some seed go
    /// through the placements for every copy of it that draws. A scatter of
    /// 500 huts after ten copies placed with seeds that draw and one with a
    /// seed that draws nothing reads the placements to find that seed once,
    /// not once for each of its copies - at a thousand placements, that
    /// made a scatter of 100 000 take six times as long to build as with no
    /// seed failing. Every copy still writes the error.
    #[test]
    fn a_scatter_of_a_node_that_fails_reads_the_placements_once() {
        let ([own, _], bad) = hut_seeds();
        let mut record = test_record(0);
        record.generators.insert("hut".to_string(), coin_hut(own));
        record.placements = seeds_that_draw(10)
            .into_iter()
            .enumerate()
            .map(|(slot, seed)| placed("hut", slot, Some(seed)))
            .collect();
        record.placements.push(placed("hut", 10, Some(bad)));
        record.placements.push(scattered("hut", 500));
        let placements = record.placements.len();
        let mut app = compile_app(record);
        app.init_resource::<crate::world_builder::grammar_diag::GrammarDiagnostics>();
        settle(&mut app);
        assert_eq!(status_of(&app, "hut"), drew_nothing(10, bad));
        let read = shape_cache(&app).placements_in_view;
        assert!(
            read <= placements,
            "{read} placements read, of {placements}"
        );
    }

    /// #1505: what a node's copies read of its failing seeds is read again
    /// once a failure is remembered. An edit that leaves the hut's grammar
    /// drawing as it did - a comment added - builds its copies again in
    /// order: the first reads no failure a seed of it still draws (the one
    /// remembered is of the grammar before the edit), and the one after the
    /// copy that fails must read the failure that copy has just left, and
    /// name it.
    #[test]
    fn a_failure_remembered_is_read_by_the_copies_after_it() {
        let ([own, other], bad) = hut_seeds();
        let mut app = huts(own, &[Some(own), Some(bad), Some(other)]);
        assert_eq!(status_of(&app, "hut"), drew_nothing(1, bad), "fixture");
        {
            let mut live = app.world_mut().resource_mut::<LiveRoomRecord>();
            let GeneratorKind::Shape { grammar_source, .. } =
                &mut live.0.generators.get_mut("hut").expect("the hut").kind
            else {
                panic!("the hut is a Shape node");
            };
            grammar_source.insert_str(0, "// the same grammar, edited\n");
        }
        let anchors = unit_anchors(&app);
        settle(&mut app);
        let now = unit_anchors(&app);
        assert!(
            (0..3).all(|at| now[at] != anchors[at]),
            "fixture: every copy built again"
        );
        assert_eq!(status_of(&app, "hut"), drew_nothing(1, bad));
    }
}
