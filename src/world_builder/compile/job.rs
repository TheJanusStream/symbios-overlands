//! State types for the incremental, time-sliced compile engine, plus
//! the per-placement fingerprint the diff planner keys on.
//!
//! The engine itself lives in [`super::compile_room_record`]: on every
//! record change it *plans* (diff the per-placement fingerprints
//! against [`CompiledWorld`], despawn the stale units, queue the
//! changed indices) and then *executes* the queue a few milliseconds
//! per frame ([`slice_budget`]), resuming mid-scatter / mid-grid via
//! [`UnitCursor`]. Two properties fall out of that split:
//!
//! - **Incrementality** - an edit that touches one generator rebuilds
//!   only the placements referencing it; environment-only edits queue
//!   nothing at all.
//! - **Bounded stalls** - even a full rebuild (first load, heightmap
//!   change) spreads its spawning over frames instead of freezing the
//!   wasm main thread for the whole world.
//!
//! Determinism is unaffected: units are queued in ascending placement
//! order (preserving the authored water-before-scatter convention) and
//! every cursor carries its RNG, so a sliced build is byte-identical
//! to a monolithic one.

use std::collections::{HashSet, VecDeque};
use std::time::Duration;

use bevy::prelude::*;
use rand_chacha::ChaCha8Rng;

use crate::pds::{Placement, RoomRecord};
use crate::state::{AppState, TravelPhase};

/// Per-frame wall-clock budget for the executor while somebody plays. ~5 ms
/// leaves room for the rest of the frame at 30 FPS even on the
/// single-threaded wasm build, while a typical seeded room still compiles in
/// a handful of frames. The budget bounds *slices*, not units: a single
/// placement whose blueprint is one enormous derivation (first uncached
/// L-system bake) remains atomic and can overshoot.
pub(super) const SLICE_BUDGET: Duration = Duration::from_millis(5);

/// [`SLICE_BUDGET`] while the player is held and only waits behind the
/// loading page (#2066). At 5 ms the page spent
/// most of each frame on everything but the world: hypha's 3 s of building
/// were spread over 180 frames. 50 ms still lets the page count its seconds
/// and answer its button about twenty times a second.
pub(super) const WAITING_SLICE_BUDGET: Duration = Duration::from_millis(50);

/// The same behind a journey's veil (#2100), which has nothing to press and
/// says that it can pause. Every frame there costs a browser more than a
/// tenth of a second besides what is built in it, so a few long slices are
/// over sooner than many short ones; but a picture that stands still for
/// longer than half a second looks like one that has died. Measured from the
/// door to the first step, and the longest standstill: hypha's 2.0 s and
/// 0.40 s, against 2.0 s and 0.54 s with slices of 300 ms.
pub(super) const JOURNEY_SLICE_BUDGET: Duration = Duration::from_millis(200);

/// The budget of a world that is built beside the one somebody is in: the
/// region seen through an opening (#2102). [`slice_budget`] says it otherwise.
#[derive(Resource, Clone, Copy, Debug)]
pub struct BuildSlice(pub Duration);

/// The budget for a frame in `state`, with a journey in `phase` if any.
///
/// The login page keeps the short slice: there the world is a backdrop to a
/// form somebody types into. So does a journey still fetching: the player
/// looks at the world they are in, and nothing is being built.
///
/// `slices` is how many the job has had.
pub(super) fn slice_budget(
    state: Option<&AppState>,
    phase: Option<TravelPhase>,
    slices: u32,
) -> Duration {
    if matches!(phase, Some(TravelPhase::Building | TravelPhase::Rebuilding)) {
        // In the frame after the first slice the browser makes the shaders of
        // all it brought - for hypha's a quarter of a second - so nothing is
        // built in that one.
        if slices == 1 {
            Duration::ZERO
        } else {
            JOURNEY_SLICE_BUDGET
        }
    } else if state == Some(&AppState::Loading) {
        WAITING_SLICE_BUDGET
    } else {
        SLICE_BUDGET
    }
}

/// What one placement compiled to, as far as the planner cares: the
/// fingerprint it was built from and the anchor entity that roots its
/// spawned tree.
#[derive(Default)]
pub(super) struct CompiledUnit {
    /// `None` when the unit has never compiled (or was invalidated and
    /// not yet rebuilt) - always re-queued by the next plan.
    pub(super) fingerprint: Option<String>,
    /// The unit's `PlacementMarker` anchor. `None` for
    /// `Placement::Unknown` (which spawns nothing) and for
    /// not-yet-rebuilt units.
    pub(super) anchor: Option<Entity>,
}

/// Per-placement compiled state for the active room. The diff planner
/// compares fresh fingerprints against this; the executor commits each
/// unit here as it completes.
///
/// Reset by `ui::logout::cleanup_on_logout` and the attract-scene teardown
/// (both despawn every `RoomEntity` outside the planner, so an identical
/// record afterwards must compile from scratch). A placements-length
/// *shrink* resets it wholesale - indices are unit identity, and
/// `PlacementMarker` values on surviving anchors would go stale under a
/// removal shift. A length *growth* only extends it (#979): live-record
/// mutations append, so surviving indices keep their placements and the
/// diff rebuilds nothing but the new tail.
#[derive(Resource, Default)]
pub struct CompiledWorld {
    pub(super) units: Vec<CompiledUnit>,
    /// The generator each placement placed when the world was last
    /// planned, by index (#1505): what a placement pointed at another
    /// generator placed before, and which generators the room placed.
    pub(super) placed: Vec<Option<String>>,
}

/// A request to build the shown world again from scratch, from the live
/// record as it stands (#1976).
///
/// The compile replans on a change of the live record or the heightmap. A
/// switch of the outside-media policy is neither, and stamping
/// `LiveRoomRecord` to fake one would reach every other reader of that
/// stamp: the undo capture, the peer broadcast, the ambient settle window,
/// the terrain, roads, lots, grass and instance followers, the editors.
/// So the compile ORs this into its record change instead, and resets
/// [`CompiledWorld`] as it takes it: every unit is planned anew, which is a
/// full rebuild - the flat `RoomEntity` sweep and every placement queued.
///
/// Written only by `world_builder::media_rebuild`; taken by
/// `compile_room_record`, which writes it only on the frame it is pending.
#[derive(Resource, Default, Debug)]
pub struct ReplanRequest {
    pending: bool,
}

impl ReplanRequest {
    /// Ask for a full rebuild on the compile's next run.
    pub(crate) fn request(&mut self) {
        self.pending = true;
    }

    /// Whether a rebuild is asked for and not yet taken.
    pub(crate) fn is_pending(&self) -> bool {
        self.pending
    }

    /// Take the request: `true` once per request.
    pub(super) fn take(&mut self) -> bool {
        std::mem::take(&mut self.pending)
    }
}

/// The in-flight sliced compile job, if any. At most one exists; a
/// record change while a job is active re-plans the queue against the
/// units committed so far (the in-progress unit is aborted and
/// re-queued by the diff, since its fingerprint was never committed).
#[derive(Resource, Default)]
pub struct CompileJob(pub(super) Option<ActiveJob>);

impl CompileJob {
    /// How far the in-flight compile has got: `(units built, units total)`,
    /// or `None` when no job is running (#1230 f281).
    ///
    /// The loading screen's longest and least legible phase was a bare
    /// spinner with a warning that it "may pause a few seconds", although
    /// the job has counted its own work since #351. No new bookkeeping: the
    /// numbers are `units_built`, the queue length, and the unit currently
    /// mid-build. What was actually missing is this accessor - every field
    /// of [`ActiveJob`] is `pub(super)`, so a `Res<CompileJob>` parameter on
    /// its own could read nothing.
    ///
    /// `total` is the size of THIS job, not of the world: an incremental
    /// re-plan rebuilds only what changed, and reporting "3 of 480" for a
    /// three-unit diff would be a worse lie than the spinner.
    pub fn progress(&self) -> Option<(u32, u32)> {
        let job = self.0.as_ref()?;
        let remaining = job.queue.len() as u32 + job.cursor.is_some() as u32;
        Some((job.units_built, job.units_built + remaining))
    }

    /// Whether a compile is in flight: the world is still being built, and
    /// some of what the record places may not stand yet. The play kit
    /// detects nothing meanwhile (#1988): a hunt could complete short of
    /// its pieces still to come, a course be run past gates not yet there.
    pub fn is_running(&self) -> bool {
        self.0.is_some()
    }

    /// A job running, with nothing left to build: for a test of what waits
    /// on a compile.
    #[cfg(test)]
    pub(crate) fn running() -> Self {
        CompileJob(Some(ActiveJob::new(
            VecDeque::new(),
            true,
            Default::default(),
        )))
    }
}

/// One placement waiting to be (re)built, with the fingerprint the
/// rebuild will be committed under.
pub(super) struct QueuedUnit {
    pub(super) index: usize,
    pub(super) fingerprint: Option<String>,
}

/// Cache touch-sets accumulated across every slice of one job. Only a
/// job with full coverage may GC against them - an incremental job
/// touches only the rebuilt units' keys, and evicting everything else
/// would orphan the untouched world's mesh/material handles.
#[derive(Default)]
pub(super) struct TouchSets {
    pub(super) lsystem_material: HashSet<(String, u16)>,
    pub(super) lsystem_mesh: HashSet<String>,
    pub(super) shape_material: HashSet<(String, String)>,
    /// `(node key, seed)`: one per variant of a Shape node drawn (#1505).
    pub(super) shape_mesh: HashSet<(String, u64)>,
    /// Content-hash keys of the primitive caches (#919). Unlike the sets
    /// above these are not generator refs - the prim caches are keyed by
    /// content so one entry can serve many generators - but the GC
    /// argument is identical: a full job touches every key the live world
    /// needs, so anything untouched is unreachable.
    pub(super) prim_mesh: HashSet<u64>,
    pub(super) prim_material: HashSet<u64>,
}

pub(super) struct ActiveJob {
    /// Unit indices still to build, ascending (preserves the authored
    /// placement order - water registered before the scatters that
    /// sample it, matching the monolithic pass).
    pub(super) queue: VecDeque<QueuedUnit>,
    /// Resume state for the unit currently mid-build, when its grid /
    /// scatter loop outlived the previous slice.
    pub(super) cursor: Option<UnitCursor>,
    /// `true` when this job (re)builds every placement - the only case
    /// where the end-of-job cache GC is sound, and the case the loading
    /// gate's first pass always hits.
    pub(super) full: bool,
    pub(super) touched: TouchSets,
    /// Multiplicative spawn budget across the whole job (mirrors the
    /// monolithic pass's per-pass cap).
    pub(super) entities_spawned: u32,
    pub(super) budget_warned: bool,
    /// Units abandoned when the budget tripped (#1211): how many, and the
    /// first index - the owner's clue to which rows are missing.
    pub(super) skipped_units: u32,
    pub(super) skipped_from: Option<usize>,
    /// The room's water at plan time (`drawn_water`: its sea and lakes,
    /// #1727), for `start_unit`'s dry-land walk. Cached on the job so the
    /// execute slices don't re-scan every generator each frame (#673); a
    /// replan recomputes it, and the record cannot change between plans
    /// without triggering one.
    pub(super) room_water: crate::water::bodies::RoomWater,
    /// Which play pieces run (#1988), made at plan time with the
    /// fingerprints that carry it, and replaced by every replan.
    pub(super) play_roster: std::sync::Arc<crate::play::PlayRoster>,
    /// What every scatter keeps off (#1776,
    /// [`structure_exclusions`](super::scatter::structure_exclusions)),
    /// walked once a plan when its first scatter starts: a replan - which a
    /// new heightmap or record always brings - clears it.
    pub(super) keep_off: Option<KeepOff>,
    /// The scattered copy being spawned and each generator's size class,
    /// measured on its first copy this job (#1480) - see
    /// [`CopyRecorder`](super::super::draw_distance::CopyRecorder).
    pub(super) copy: super::super::draw_distance::CopyRecorder,
    // --- telemetry (#351) ---
    pub(super) work: Duration,
    pub(super) frames: u32,
    pub(super) units_built: u32,
}

impl ActiveJob {
    pub(super) fn new(
        queue: VecDeque<QueuedUnit>,
        full: bool,
        room_water: crate::water::bodies::RoomWater,
    ) -> Self {
        Self {
            queue,
            cursor: None,
            full,
            touched: TouchSets::default(),
            entities_spawned: 0,
            budget_warned: false,
            skipped_units: 0,
            skipped_from: None,
            room_water,
            play_roster: Default::default(),
            keep_off: None,
            copy: Default::default(),
            work: Duration::ZERO,
            frames: 0,
            units_built: 0,
        }
    }
}

/// `(centre_x, centre_z, radius²)` of the ground every scatter keeps off
/// ([`structure_exclusions`](super::scatter::structure_exclusions), #1776),
/// shared by every scatter of a plan.
pub(super) type KeepOff = std::sync::Arc<[(f32, f32, f32)]>;

/// Resume point inside a multi-cell unit. The anchor and its resolved
/// world transform are computed once at unit start; the kind carries
/// the loop state (including the RNG, so the sample stream across
/// slices is byte-identical to an unsliced run).
pub(super) struct UnitCursor {
    pub(super) index: usize,
    /// Fingerprint to commit when the unit completes (from the queue).
    pub(super) fingerprint: Option<String>,
    pub(super) anchor: Entity,
    pub(super) anchor_world_tf: Transform,
    pub(super) snap: bool,
    pub(super) kind: CursorKind,
}

pub(super) enum CursorKind {
    Grid {
        /// Linearised next cell: `((ix * cy) + iy) * cz + iz`, matching
        /// the monolithic loop's iteration order.
        next_cell: u64,
        /// Present when `random_yaw` - seeded once at unit start.
        rng: Option<ChaCha8Rng>,
    },
    Scatter {
        spawned: u32,
        attempts: u32,
        /// Positions only (#912). Every per-instance decoration moved to
        /// `jitter_rng`, which is what makes the naturalness filters
        /// purely subtractive - see `super::scatter`.
        rng: ChaCha8Rng,
        /// Per-instance scale / tilt / yaw stream, seeded off the same
        /// `local_seed` but salted apart from `rng`. Boxed because a
        /// second inline `ChaCha8Rng` would make this variant twice the
        /// size of `Grid` and inflate every cursor.
        jitter_rng: Box<ChaCha8Rng>,
        /// Cluster seeds for `ScatterNaturalness::clumping`, derived once
        /// at unit start from `local_seed`. Always populated, so enabling
        /// clumping changes only the contraction.
        clusters: Vec<(f32, f32)>,
        /// The water the samples are judged against, read from the planes
        /// spawned when the scatter started, matching the monolithic pass
        /// ([`crate::water::ScatterWater`]): the level over its centre, and
        /// a lake's at each sample its reach takes in (#1727).
        water: crate::water::ScatterWater,
        /// The seeded footprints and the landing it keeps off, where the
        /// compile stands them ([`ActiveJob::keep_off`], #1776).
        keep_off: KeepOff,
    },
}

/// Outcome of one executor step on the current unit.
pub(super) enum StepOutcome {
    /// Budget expired mid-unit; cursor updated, resume next slice.
    Yielded,
    /// The unit finished; commit it.
    Done,
}

/// `generator_ref` of a placement, if it has one.
pub(super) fn placement_generator_ref(placement: &Placement) -> Option<&str> {
    placement.generator_ref()
}

/// Serialise everything that determines one placement's compiled
/// output into a stable string:
///
/// - the placement itself,
/// - the generator tree it references (children are embedded, so the
///   whole blueprint is covered) and that generator's `traits` entry,
/// - the room's water for `avoid_water` placements (the dry-land walk
///   asks it the level at each probe),
/// - the terrain config + the room's water for biome-filtered scatters
///   (`dominant_biome` reads the terrain rules; the filter's water
///   relation reads the registry at each sample - the room's water, its
///   sea and its lakes, is a sound proxy for the planes those filters
///   target in practice; a scatter near a *moved scattered pond* can go
///   stale until the next full rebuild, which heightmap edits and
///   placement-count changes both force).
///
/// Once-per-planning-pass fingerprint inputs that are pure functions of
/// the whole record: the room's water, the terrain config and what every
/// scatter keeps off (#1776), all serialised up front. The water is the one drawn - its sea's level, and
/// its bodies' levels and cells (`RoomWater::key`, #1727): a lake's, or
/// Berlin's own in a region built from real Berlin (#1724) - and the
/// bodies' cells and Berlin's land use, which a scatter's biome filter reads
/// there instead of the terrain rules, change only with the heightmap,
/// whose every swap is a full rebuild. Before this
/// existed, every `unit_fingerprint` call re-scanned all generators
/// (`room_water_level` + `find_terrain_config`) - O(placements ×
/// generators) per pass in the editing loop (#673). Scoped to a single pass ONLY: the fingerprint is
/// the planner's change-detection source of truth, so caching these
/// across passes would be a correctness trap.
///
/// A `None` field means its serialisation failed; the consuming
/// fingerprint arm then returns `None` ("always rebuild"), matching the
/// previous per-call behaviour.
pub(super) struct FingerprintPass {
    water_level: Option<serde_json::Value>,
    terrain: Option<serde_json::Value>,
    /// What every scatter keeps off (#1776): each seeded structure's place
    /// and ground radius, the world's landing with its facing, its paths,
    /// its orchard's trees and its hamlet's houses - `Value::Null` for a
    /// world with none.
    kept_off: Option<serde_json::Value>,
    /// Which play pieces run (#1988), whose slice for a placement joins its
    /// fingerprint: the roster is a function of the whole record, so a
    /// course added before a placement can make that placement's zones
    /// inert though its own entry did not change.
    play: std::sync::Arc<crate::play::PlayRoster>,
}

impl FingerprintPass {
    pub(super) fn new(
        record: &RoomRecord,
        room_water: &crate::water::bodies::RoomWater,
        play: &std::sync::Arc<crate::play::PlayRoster>,
    ) -> Self {
        // Only what the keep-outs read: where each seeded structure's record
        // stands it, how wide its ground and its craft's room past it
        // (#1798), and whether it is the landmark a
        // seeded landing looks at (#1777) - and the gate a walked Berlin
        // landing turns to, the signature feature (#1781) and the crafts'
        // places (#1782), water-avoiding or not, snapped or not - not its
        // generator, seed or params, whose edits leave every scatter as it
        // was, but for which craft's place the generator is (#1905).
        let mut rooms = crate::grounds::craft_room::CraftRooms::new(record);
        let structures: Vec<[f32; 8]> = record
            .placements
            .iter()
            .filter_map(|placement| match placement {
                Placement::Absolute {
                    generator_ref,
                    transform,
                    snap_to_terrain,
                    avoid_water,
                    avoid_water_clearance,
                    size,
                    ..
                } => {
                    // A craft's room round its place (#1798), however it was
                    // placed (#1905): by its name, or by the catalogue entry
                    // its generator is - which an edit of that generator can
                    // change, so the room and the clearance it keeps are
                    // part of the key.
                    let craft = rooms.of(generator_ref);
                    let kept = *snap_to_terrain
                        && (*avoid_water || generator_ref == crate::seeded::names::GATEWAY)
                        || crate::seeded::names::KEPT_BY_NAME.contains(&generator_ref.as_str())
                        || craft.is_some();
                    kept.then(|| {
                        [
                            transform.translation.0[0],
                            transform.translation.0[2],
                            craft.map_or(avoid_water_clearance.0, |craft| {
                                craft.clearance(avoid_water_clearance.0)
                            }) * size.0,
                            transform.scale.0[0],
                            f32::from(u8::from(generator_ref == crate::seeded::names::LANDMARK)),
                            f32::from(u8::from(*avoid_water)),
                            f32::from(u8::from(*snap_to_terrain)),
                            craft.map_or(0.0, |craft| craft.room),
                        ]
                    })
                }
                _ => None,
            })
            .collect();
        // The land a scatter samples, not its grass (#1700) nor its fields'
        // colours (#1791).
        let land = crate::pds::find_terrain_config(record).map(|terrain| terrain.unshaped().land());
        // The paths every scatter keeps off (#1779): their lines and width,
        // the tracks (#1782), each at its own, and the fields' ground (#1791).
        let paths = land
            .as_ref()
            .map(|land| &land.paths)
            .filter(|paths| !paths.is_empty())
            .map(|paths| (&paths.lines, paths.width, &paths.tracks, &paths.fields));
        // The ground a seeded orchard's trees stand on (#1791).
        let orchards: Vec<[f32; 6]> = crate::grounds::keep_off::orchard_grounds(record)
            .into_iter()
            .map(|(middle, along, [hl, hd])| [middle.x, middle.y, along.x, along.y, hl, hd])
            .collect();
        // The ground a seeded hamlet's houses stand on (#1797): its copies
        // are no part of its set's unit, so the scatters' must carry them.
        let houses: Vec<[f32; 3]> = crate::grounds::hamlet::hamlet_grounds(record)
            .into_iter()
            .map(|(x, z, reach)| [x, z, reach])
            .collect();
        // And its quay (#2117), whose lengths are copies as well.
        let quays: Vec<[f32; 6]> = crate::grounds::hamlet::quay_grounds(record)
            .into_iter()
            .map(|(middle, along, [hl, hd])| [middle.x, middle.y, along.x, along.y, hl, hd])
            .collect();
        Self {
            water_level: Some(room_water.key()),
            terrain: serde_json::to_value(&land).ok(),
            kept_off: if structures.is_empty()
                && record.default_landing.is_none()
                && paths.is_none()
                && orchards.is_empty()
                && houses.is_empty()
                && quays.is_empty()
            {
                Some(serde_json::Value::Null)
            } else {
                // The pitch reaches the camera's ground back, and a landing
                // that avoids water keeps its view clear (#1777).
                let landing = record.default_landing.as_ref().map(|landing| {
                    [
                        landing.pos.0[0],
                        landing.pos.0[1],
                        landing.yaw_deg.0,
                        landing.pitch_deg.map_or(f32::NAN, |pitch| pitch.0),
                        f32::from(u8::from(landing.avoid_water)),
                    ]
                });
                serde_json::to_value((&structures, landing, paths, &orchards, &houses, &quays)).ok()
            },
            play: play.clone(),
        }
    }
}

/// Routed through `serde_json::to_value` so any `HashMap`-backed field
/// serialises key-sorted (`Value::Object` is BTreeMap-backed; the
/// `preserve_order` feature is off). `None` when a whole-record input could
/// not be read (the water line, the terrain, what the scatters keep off) -
/// the planner treats that as "always rebuild". A placement or generator a
/// newer client wrote, which refuses to serialise by design, is keyed by
/// [`refusing_value`] and [`generator_value`] instead.
pub(super) fn unit_fingerprint(
    record: &RoomRecord,
    index: usize,
    placement: &Placement,
    pass: &FingerprintPass,
) -> Option<String> {
    let generator_ref = placement_generator_ref(placement);
    let generator = generator_ref.and_then(|r| record.generators.get(r));
    let traits_entry = generator_ref.and_then(|r| record.traits.get(r));

    let mut extras = serde_json::Map::new();
    match placement {
        Placement::Absolute {
            avoid_water: true, ..
        } => {
            extras.insert("water_level".into(), pass.water_level.clone()?);
        }
        // The biome allow-list, the slope cutoff and the microbiome bands
        // all resolve against the terrain generator and/or the water line,
        // so any of them makes the compiled output depend on both.
        Placement::Scatter {
            biome_filter,
            naturalness,
            ..
        } => {
            if !biome_filter.is_noop()
                || naturalness.max_slope_deg.is_some()
                || naturalness.above_water_band.is_some()
                || naturalness.altitude_band.is_some()
            {
                extras.insert("water_level".into(), pass.water_level.clone()?);
                extras.insert("terrain".into(), pass.terrain.clone()?);
            }
            // Every scatter keeps off the seeded structures, where the
            // water walks them, and off the landing (#1776).
            let kept_off = pass.kept_off.clone()?;
            if !kept_off.is_null() {
                extras.insert("water_level".into(), pass.water_level.clone()?);
                extras.insert("kept_off".into(), kept_off);
            }
        }
        _ => {}
    }
    // The play pieces this placement runs (#1988), only where it runs any:
    // every other unit's fingerprint stays as it was.
    let play = pass.play.unit(index);
    if !play.is_empty() {
        extras.insert("play".into(), serde_json::to_value(play).ok()?);
    }

    let mut placement_value = refusing_value(placement);
    // An instance set's copies are followed by its build in place (#1644):
    // what they are is no part of the unit the compile builds.
    if matches!(placement, Placement::Instances { .. })
        && let Some(fields) = placement_value.as_object_mut()
    {
        fields.remove("copies");
        // Nor is the line they were laid along (#2084), but that there is
        // one: its copies are drawn with their lights.
        if fields.contains_key("line") {
            fields.insert("line".into(), true.into());
        }
    }
    // A terrain's grass (#1700) is drawn by the grass's and the ground's
    // shaders from the live record: no unit builds it, so the terrain's own
    // unit - its anchor and everything riding on it - is keyed on its land.
    let generator_value = match generator {
        Some(
            generator @ crate::pds::Generator {
                kind: crate::pds::GeneratorKind::Terrain(terrain),
                ..
            },
        ) => {
            let mut land = generator.clone();
            // Nor its shapes: the ground says itself what they moved, when
            // it lands (`terrain::GroundMoved`).
            land.kind = crate::pds::GeneratorKind::Terrain(terrain.unshaped().land());
            generator_value(&land)
        }
        Some(generator) => generator_value(generator),
        None => serde_json::Value::Null,
    };
    let v = serde_json::json!({
        "placement": placement_value,
        "generator": generator_value,
        "traits": serde_json::to_value(traits_entry).ok()?,
        "extras": extras,
    });
    Some(v.to_string())
}

/// A value's part of a fingerprint: its JSON, or, where it refuses to
/// serialise, its `Debug` form.
///
/// Content a newer client wrote refuses by design (#1111): an unknown
/// placement, kind or value reads as its `Unknown` arm, and an unknown field
/// on a play piece is kept by name, and none of them can be written back.
/// Such a unit's fingerprint used to be `None` - "always rebuild" - so every
/// plan rebuilt it, and since #1988 every rebuild ends the play kit's runs
/// and resets its hunts: one newer gate in a world, and an edit to its sky
/// ended every visitor's run. Its `Debug` form carries every field it was
/// read with, so it changes when anything this build draws of it does, and
/// what a newer client changed inside an `Unknown` is nothing this build
/// draws. Never JSON-shaped like the serialisable form: a `Debug` string
/// cannot collide with an object.
fn refusing_value<T: serde::Serialize + std::fmt::Debug>(value: &T) -> serde_json::Value {
    serde_json::to_value(value).unwrap_or_else(|_| serde_json::Value::String(format!("{value:?}")))
}

/// A generator tree's part of a fingerprint: its JSON, or, for a tree that
/// refuses to serialise (see [`refusing_value`]), the tree node by node -
/// each node's JSON without its children, or, for the node that refuses,
/// its `Debug` form - so the nodes that serialise stay key-sorted and only
/// the refusing node itself is printed. A refusing node's own `HashMap`s
/// (an L-system's or a shape's materials) print in a per-copy order, so a
/// fresh copy of the record (a broadcast, a refresh) can rebuild that unit
/// once, as an edit would.
fn generator_value(generator: &crate::pds::Generator) -> serde_json::Value {
    serde_json::to_value(generator).unwrap_or_else(|_| {
        let mut node = generator.clone();
        node.children = Vec::new();
        serde_json::Value::Array(vec![
            refusing_value(&node),
            generator.children.iter().map(generator_value).collect(),
        ])
    })
}

#[cfg(test)]
mod tests {
    //! The fingerprint is the planner's entire decision input, so it
    //! carries the unit coverage; the executor's ECS flow is exercised
    //! by the existing integration suite plus manual smoke tests.
    use super::{
        ActiveJob, CompileJob, FingerprintPass, JOURNEY_SLICE_BUDGET, QueuedUnit, SLICE_BUDGET,
        WAITING_SLICE_BUDGET, slice_budget, unit_fingerprint,
    };
    use crate::pds::{Fp, RoomRecord};
    use crate::state::{AppState, TravelPhase};
    use std::collections::VecDeque;

    /// #2066. A long slice only where nobody can act: behind the loading page
    /// and behind a journey's veil. The login page's backdrop, a journey still
    /// fetching, an edit in play and an embedder without states keep the short
    /// one, which is what keeps typing and walking smooth.
    #[test]
    fn a_slice_is_long_only_while_the_player_waits() {
        for state in [None, Some(AppState::Login), Some(AppState::InGame)] {
            for phase in [None, Some(TravelPhase::Fetching)] {
                for slices in [0, 1, 9] {
                    assert_eq!(slice_budget(state.as_ref(), phase, slices), SLICE_BUDGET);
                }
            }
        }
        let loading = slice_budget(Some(&AppState::Loading), None, 0);
        assert_eq!(loading, WAITING_SLICE_BUDGET);
        for phase in [TravelPhase::Building, TravelPhase::Rebuilding] {
            let held = |slices| slice_budget(Some(&AppState::InGame), Some(phase), slices);
            assert_eq!([held(0), held(2), held(9)], [JOURNEY_SLICE_BUDGET; 3]);
            assert_eq!(held(1), std::time::Duration::ZERO, "the shaders' frame");
        }
    }

    /// #1230 f281. The loading screen's longest and least legible phase was
    /// a numberless spinner under a warning that it "may pause a few
    /// seconds" - although the job has counted `units_built` since #351.
    /// The finding's refuter was right that the screen could not read them:
    /// every field of `ActiveJob` is `pub(super)`, so a `Res<CompileJob>`
    /// parameter alone would have read nothing. This is the accessor that
    /// was missing.
    #[test]
    fn a_running_compile_can_say_how_far_it_has_got() {
        assert_eq!(
            CompileJob::default().progress(),
            None,
            "no job is not zero progress"
        );

        let queue: VecDeque<QueuedUnit> = (0..3)
            .map(|index| QueuedUnit {
                index,
                fingerprint: None,
            })
            .collect();
        let mut job = ActiveJob::new(queue, true, Default::default());
        job.units_built = 2;
        let running = CompileJob(Some(job));
        assert_eq!(
            running.progress(),
            Some((2, 5)),
            "two built plus three queued is five units in THIS job"
        );
    }

    /// The last slice: an empty queue with everything built reports a
    /// finished ratio rather than a division by nothing, and the row's own
    /// `total > 0` filter keeps a not-yet-planned job on the bare spinner.
    #[test]
    fn a_job_with_nothing_queued_reports_a_whole_ratio() {
        let mut job = ActiveJob::new(VecDeque::new(), true, Default::default());
        job.units_built = 7;
        assert_eq!(CompileJob(Some(job)).progress(), Some((7, 7)));
        let empty = ActiveJob::new(VecDeque::new(), true, Default::default());
        assert_eq!(
            CompileJob(Some(empty)).progress(),
            Some((0, 0)),
            "a job that has planned nothing yet counts nothing"
        );
    }

    fn fingerprints(record: &RoomRecord) -> Vec<Option<String>> {
        // Same once-per-pass construction the planner uses.
        let pass = FingerprintPass::new(
            record,
            &crate::water::bodies::RoomWater::sea_alone(crate::pds::room::water::room_water_level(
                record,
            )),
            &std::sync::Arc::new(crate::play::PlayRoster::of(record)),
        );
        record
            .placements
            .iter()
            .enumerate()
            .map(|(index, p)| unit_fingerprint(record, index, p, &pass))
            .collect()
    }

    #[test]
    fn fingerprints_are_stable_across_serialisations() {
        let record = crate::worlds::build_room_for_did("did:plc:fp_test");
        assert!(!record.placements.is_empty());
        let a = fingerprints(&record);
        let b = fingerprints(&record);
        assert_eq!(a, b);
        assert!(a.iter().all(|fp| fp.is_some()));
    }

    /// A grass edit (#1700) - every setting of the terrain's grass group -
    /// recompiles no unit: not the terrain's own, its water and props
    /// riding on its anchor, nor a scatter laid on its land. The grass's
    /// and the ground's shaders draw it from the live record.
    #[test]
    fn grass_edits_change_no_unit() {
        use crate::pds::{Fp3, GeneratorKind, SovereignGrassConfig};
        let mut record = crate::worlds::build_room_for_did("did:plc:fp_test");
        let before = fingerprints(&record);
        let terrain = record
            .generators
            .values_mut()
            .find_map(|generator| match &mut generator.kind {
                GeneratorKind::Terrain(terrain) => Some(terrain),
                _ => None,
            })
            .expect("the seeded world has a terrain");
        terrain.grass = SovereignGrassConfig {
            color_base: Some(Fp3([0.2, 0.15, 0.05])),
            dry_share: Some(Fp(0.7)),
            flower_share: Some(Fp(0.4)),
            layer_density: Some([Fp(1.0); 4]),
            thickness: Some(Fp(0.5)),
            sway: Some(Fp(1.5)),
            ..SovereignGrassConfig::default()
        };
        assert_eq!(fingerprints(&record), before);
    }

    /// #1777: every scatter is rebuilt when the gate a walked Berlin landing
    /// turns to moves - water-avoiding or not - and when the landmark a
    /// seeded landing looks at is another placement: both decide which way
    /// the arrival camera stands, and the ground behind it is kept off.
    #[test]
    fn the_gate_and_the_landmark_reach_every_scatters_fingerprint() {
        use crate::pds::Placement;
        // On its own ground, where a seeded world has a landmark.
        let mut record = crate::worlds::build_room_with_source(0, "did:plc:fp_test", None);
        let scatter = record
            .placements
            .iter()
            .position(|p| matches!(p, Placement::Scatter { .. }))
            .expect("a seeded scatter");
        let named = |name: &'static str| move |p: &Placement| matches!(p, Placement::Absolute { generator_ref, .. } if generator_ref == name);
        let gate = record
            .placements
            .iter()
            .position(named(crate::seeded::names::GATEWAY))
            .expect("a seeded gate");
        let before = fingerprints(&record)[scatter].clone();
        // Made the owner's own - walked off nothing - the gate still counts.
        if let Placement::Absolute { avoid_water, .. } = &mut record.placements[gate] {
            *avoid_water = false;
        }
        let owned = fingerprints(&record)[scatter].clone();
        assert_ne!(owned, before);
        if let Placement::Absolute { transform, .. } = &mut record.placements[gate] {
            transform.translation.0[0] += 5.0;
        }
        assert_ne!(fingerprints(&record)[scatter], owned, "a moved gate");
        let moved = fingerprints(&record)[scatter].clone();
        if let Some(Placement::Absolute { generator_ref, .. }) = record
            .placements
            .iter_mut()
            .find(|p| named(crate::seeded::names::LANDMARK)(p))
        {
            *generator_ref = "landmark_copy".into();
        }
        assert_ne!(fingerprints(&record)[scatter], moved, "another landmark");
    }

    /// #1779: every scatter is rebuilt when a world's paths change, which
    /// it keeps off.
    #[test]
    fn a_path_edit_reaches_every_scatters_fingerprint() {
        use crate::pds::{Fp2, GeneratorKind, Placement};
        let mut record = crate::worlds::build_room_with_source(0, "did:plc:fp_test", None);
        let scatter = record
            .placements
            .iter()
            .position(|p| matches!(p, Placement::Scatter { .. }))
            .expect("a seeded scatter");
        let before = fingerprints(&record)[scatter].clone();
        for generator in record.generators.values_mut() {
            if let GeneratorKind::Terrain(terrain) = &mut generator.kind {
                terrain
                    .paths
                    .lines
                    .push(vec![Fp2([1.0, 2.0]), Fp2([30.0, 2.0])]);
            }
        }
        assert_ne!(fingerprints(&record)[scatter], before);
    }

    /// #1797: every scatter is rebuilt when a seeded town's house moves,
    /// which it keeps off - though the set's own unit is not, its copies
    /// being followed in place (#1644).
    #[test]
    fn a_towns_moved_house_reaches_every_scatters_fingerprint() {
        use crate::pds::Placement;
        let farm = crate::seeded::recipe::Recipe::for_seed(34)
            .with("land=valley,place=farm,theme=ruralfarmland,climate=meadow")
            .expect("a recipe");
        let mut record = crate::worlds::build_room_of(farm, "did:plc:fp_test");
        let scatter = record
            .placements
            .iter()
            .position(|p| matches!(p, Placement::Scatter { .. }))
            .expect("a seeded scatter");
        let houses = record
            .placements
            .iter()
            .position(|p| {
                p.generator_ref()
                    .is_some_and(crate::seeded::names::is_house_set)
            })
            .expect("a seeded town's houses");
        let before = fingerprints(&record);
        if let Placement::Instances { copies, .. } = &mut record.placements[houses] {
            copies[0].x_cm += 500;
        }
        let after = fingerprints(&record);
        assert_ne!(after[scatter], before[scatter], "a moved house");
        assert_eq!(after[houses], before[houses], "its set followed in place");
    }

    /// And so when a length of its quay moves (#2117).
    #[test]
    fn a_towns_moved_quay_reaches_every_scatters_fingerprint() {
        use crate::pds::Placement;
        let harbour = crate::seeded::recipe::Recipe::for_seed(34)
            .with("land=harbour,place=harbourfront,theme=medieval,climate=coastal")
            .expect("a recipe");
        let mut record = crate::worlds::build_room_of(harbour, "did:plc:fp_test");
        let scatter = record
            .placements
            .iter()
            .position(|p| matches!(p, Placement::Scatter { .. }))
            .expect("a seeded scatter");
        let before = fingerprints(&record);
        let quay = record
            .placements
            .iter_mut()
            .find(|p| p.generator_ref() == Some(crate::seeded::names::QUAY));
        let Some(Placement::Instances { copies, .. }) = quay else {
            panic!("a harbour town has its quay");
        };
        copies[0].x_cm += 500;
        assert_ne!(fingerprints(&record)[scatter], before[scatter]);
    }

    /// #1791: every scatter is rebuilt when a field's ground or a seeded
    /// orchard moves, which it keeps off - and no unit, nor the terrain's
    /// heightmap, when a field is recoloured or its strips widened, which
    /// only the ground's shader draws.
    #[test]
    fn a_field_or_an_orchard_edit_reaches_the_scatters_and_a_recolour_nothing() {
        use crate::pds::{Fp, Fp3, GeneratorKind, Placement};
        // A farm on its own ground, with fields and an orchard.
        let farm = crate::seeded::recipe::Recipe::for_seed(34)
            .with("land=valley,place=farm,theme=ruralfarmland,climate=meadow")
            .expect("a recipe");
        let mut record = crate::worlds::build_room_of(farm, "did:plc:fp_test");
        let scatter = record
            .placements
            .iter()
            .position(|p| matches!(p, Placement::Scatter { .. }))
            .expect("a seeded scatter");
        fn terrain(record: &mut RoomRecord) -> &mut crate::pds::SovereignTerrainConfig {
            record
                .generators
                .values_mut()
                .find_map(|generator| match &mut generator.kind {
                    GeneratorKind::Terrain(terrain) => Some(terrain),
                    _ => None,
                })
                .expect("the seeded world has a terrain")
        }
        let heightmap = |record: &mut RoomRecord| {
            let cfg = terrain(record).clone();
            crate::terrain::terrain_fingerprint(&cfg, record)
        };
        assert!(!terrain(&mut record).paths.fields.is_empty(), "a field");
        let before = fingerprints(&record);
        let ground = heightmap(&mut record);
        let field = &mut terrain(&mut record).paths.fields[0];
        field.crops[0] = Fp3([0.9, 0.1, 0.1]);
        field.strip = Fp(field.strip.0 + 2.0);
        assert_eq!(fingerprints(&record), before, "a recolour");
        assert_eq!(heightmap(&mut record), ground, "a recolour");
        terrain(&mut record).paths.fields[0].center.0[0] += 5.0;
        assert_ne!(
            fingerprints(&record)[scatter],
            before[scatter],
            "a field moved"
        );
        let moved = fingerprints(&record)[scatter].clone();
        let Some(Placement::Grid { counts, .. }) = record.placements.iter_mut().find(|p| {
            matches!(p, Placement::Grid { generator_ref, .. }
                if generator_ref == crate::seeded::names::ORCHARD)
        }) else {
            panic!("a seeded orchard");
        };
        counts[0] -= 1;
        assert_ne!(fingerprints(&record)[scatter], moved, "an orchard edited");
    }

    #[test]
    fn environment_edits_change_no_unit() {
        let mut record = crate::worlds::build_room_for_did("did:plc:fp_test");
        let before = fingerprints(&record);
        // The most-dragged editor sliders: sky and fog. Neither feeds
        // any placement's compiled output.
        record.environment.sky_color.0 = [0.1, 0.2, 0.3];
        record.environment.fog_visibility = Fp(123.0);
        assert_eq!(fingerprints(&record), before);
    }

    #[test]
    fn generator_edit_changes_only_referencing_units() {
        let mut record = crate::worlds::build_room_for_did("did:plc:fp_test");
        let before = fingerprints(&record);

        // Pick the generator referenced by the first placement and
        // perturb it; only placements referencing it may change.
        let target_ref = super::placement_generator_ref(&record.placements[0])
            .expect("seeded placements carry a generator_ref")
            .to_string();
        let g = record
            .generators
            .get_mut(&target_ref)
            .expect("referenced generator exists");
        g.transform.translation.0[1] += 1.0;

        let after = fingerprints(&record);
        for (i, placement) in record.placements.iter().enumerate() {
            let references_target =
                super::placement_generator_ref(placement) == Some(target_ref.as_str());
            if references_target {
                assert_ne!(after[i], before[i], "unit {i} references the edit");
            } else {
                assert_eq!(after[i], before[i], "unit {i} must be untouched");
            }
        }
    }

    #[test]
    fn traits_edit_changes_only_the_keyed_units() {
        let mut record = crate::worlds::build_room_for_did("did:plc:fp_test");
        let target_ref = super::placement_generator_ref(&record.placements[0])
            .unwrap()
            .to_string();
        let before = fingerprints(&record);
        // Insert a fresh traits entry for the first placement's ref. An
        // empty list still differs from "no entry" (`[]` vs `null` in
        // the serialised form), which is exactly the edit shape the
        // traits editor produces when a row is first added.
        record.traits.insert(target_ref.clone(), Vec::new());
        let after = fingerprints(&record);
        for (i, placement) in record.placements.iter().enumerate() {
            let keyed = super::placement_generator_ref(placement) == Some(target_ref.as_str());
            if keyed {
                assert_ne!(after[i], before[i]);
            } else {
                assert_eq!(after[i], before[i]);
            }
        }
    }

    /// #1988 critic M1: content a newer client wrote - a zone with a field
    /// this build does not know, a kind it does not know, the same zone
    /// nested under a known node, a placement it does not know - refuses to
    /// serialise by design, and its unit's fingerprint was `None`, which
    /// rebuilt it on every plan and so ended the play kit's runs on every
    /// edit. Each is keyed now: alike for a fresh copy of the record, and
    /// changed by what this build draws of it.
    #[test]
    fn content_a_newer_client_wrote_is_keyed_not_rebuilt_every_plan() {
        use crate::for_tests::{absolute, record};
        let parse = |json: serde_json::Value| -> crate::pds::Generator {
            serde_json::from_value(json).expect("a generator")
        };
        let newer = || {
            let zone = parse(serde_json::json!({
                "$type": "network.symbios.gen.zone",
                "size": [60000, 40000, 20000],
                "course": "loop",
                "laps": 3,
            }));
            let mut parent = crate::pds::Generator::default_cuboid();
            parent
                .children
                .push(crate::pds::Generator::default_cuboid());
            parent.children.push(zone.clone());
            let unknown_placement: crate::pds::Placement = serde_json::from_value(
                serde_json::json!({"$type": "network.symbios.place.from_the_future", "n": 1}),
            )
            .expect("an unknown placement reads");
            record(
                vec![
                    ("zone", zone),
                    (
                        "kind",
                        parse(serde_json::json!({
                            "$type": "network.symbios.gen.from_the_future",
                            "glow": 2,
                        })),
                    ),
                    ("parent", parent),
                ],
                vec![
                    absolute("zone"),
                    absolute("kind"),
                    absolute("parent"),
                    unknown_placement,
                ],
            )
        };
        let mut world = newer();
        for name in ["zone", "kind", "parent"] {
            assert!(
                serde_json::to_value(&world.generators[name]).is_err(),
                "{name} refuses to serialise, as the fallback is for"
            );
        }
        assert!(serde_json::to_value(&world.placements[3]).is_err());

        let keyed = fingerprints(&world);
        assert!(keyed.iter().all(Option::is_some), "{keyed:?}");
        assert_eq!(fingerprints(&newer()), keyed, "a fresh copy keys alike");

        // What this build draws of them still rebuilds them: the zone moved,
        // and the nested zone moved under its known parent.
        world
            .generators
            .get_mut("zone")
            .expect("the zone")
            .transform
            .translation
            .0[0] += 1.0;
        world
            .generators
            .get_mut("parent")
            .expect("the parent")
            .children[1]
            .transform
            .translation
            .0[1] += 1.0;
        let moved = fingerprints(&world);
        assert_ne!(moved[0], keyed[0], "the moved zone");
        assert_eq!(moved[1], keyed[1], "the unknown kind, untouched");
        assert_ne!(moved[2], keyed[2], "the parent of the moved zone");
        assert_eq!(moved[3], keyed[3], "the unknown placement, untouched");
    }
}
