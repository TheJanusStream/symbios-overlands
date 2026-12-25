//! Loading-phase plumbing: the shared record-fetch state machine
//! (instantiated for room / avatar / inventory), exponential-backoff
//! retry, the seeded ambient-audio bake, and the all-resources-present
//! gate that unblocks `AppState::InGame`.
//!
//! All three fetches run in parallel during [`AppState::Loading`]. Room
//! and avatar fetches retry transient failures with capped exponential
//! backoff (deferred through the frame loop, not by parking
//! `IoTaskPool` workers); inventory is best-effort and falls through to
//! an empty stash on any failure. The per-record policy lives in one
//! [`fetch::LoadedRecord`] impl each - see the sub-module map below.
//!
//! The frame the room record lands, [`start_ambient_bake`] dispatches
//! the gate's fifth task: rendering the room's
//! `environment.ambient_audio` recipe to WAV off the main thread (or
//! handing a `Referenced` source to
//! [`crate::world_builder::audio_resolver`]) and publishing the result
//! as [`AmbientHandle`]; [`ambient::swap_ambient_player_to_handle`] turns
//! that handle into the looping ambient player in-game, after a short
//! settle window so the sink isn't born during a stall.
//!
//! [`check_loading_complete`] only transitions to `InGame` once every
//! resource the first `InGame` frame depends on is present, so a slow
//! PDS round-trip cannot strand a half-loaded recipe behind the world
//! builder - or start gameplay silent.
//!
//! ## Sub-module map
//!
//! * [`fetch`] - the generic machinery: [`fetch::LoadedRecord`] policy
//!   trait, `RecordFetchTask<R>` / `PendingRecordRetry<R>` components,
//!   the shared poll + backoff-retry systems, and the IoTaskPool /
//!   tokio dispatch wrapper.
//! * [`records`] - the three `LoadedRecord` impls (room raises the
//!   recovery banner, avatar retries quietly, inventory is best-effort)
//!   and the `OnEnter(Loading)` start systems.
//! * [`ambient`] - the ambient-audio bake task, [`AmbientHandle`],
//!   the settle-gated in-game ambient-player spawn/swap, and the
//!   [`AmbientSettle`] de-chop window.

pub mod fetch;
mod records;

mod ambient;

pub(crate) use ambient::{
    AmbientBakeTask, AmbientRebakePending, AmbientRebakeTask, AmbientSettle, LiveAmbientConfig,
    PlayingAmbient, arm_ambient_settle, poll_ambient_task, rebake_ambient_on_record_change,
    reset_ambient_bake_state, start_ambient_bake, swap_ambient_player_to_handle,
    tick_ambient_settle,
};
pub use ambient::{AmbientHandle, AmbientPlayer, AmbientResolveFailed};
// The world ambient patch's bake numbers, which the audio pop-out auditions
// at (#1330), and the real bake-job builder its tests compare them with - and
// which the native-only render tool's `--ambient-wav` bakes with (#1519).
#[cfg(any(test, not(target_arch = "wasm32")))]
pub(crate) use ambient::ambient_bake_job;
pub(crate) use ambient::{AMBIENT_PATCH_SAMPLE_RATE, AMBIENT_PATCH_SECS};
pub(crate) use fetch::{fire_pending_record_retries, poll_record_task};
pub(crate) use records::{local_record_starts, settle_installed, start_room_record_fetch};

use bevy::prelude::*;

/// `OnEnter(Loading)`: forget the previous pass's terminal fetch
/// outcomes (#840) so a portal hop's loading screen doesn't inherit the
/// last login's fallback markers.
pub(crate) fn reset_fetch_outcomes(mut commands: Commands) {
    commands.insert_resource(fetch::RecordFetchOutcomes::default());
}

/// `OnEnter(InGame)`: one toast naming every record whose fetch fell
/// back to a default for a FAILURE reason (#840) - the loading screen's
/// amber rows scroll away with the state change, and without this the
/// only trace of "your avatar is not your avatar" was the session log.
pub(crate) fn toast_fetch_fallbacks(
    outcomes: Res<fetch::RecordFetchOutcomes>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
) {
    let fallen = outcomes.failure_fallback_labels();
    if fallen.is_empty() {
        return;
    }
    let plural = fallen.len() > 1;
    toasts.warn(
        format!(
            "Using default{} for {} - the stored cop{} could not be loaded. \
             Saving would overwrite what's stored.",
            if plural { "s" } else { "" },
            fallen.join(", "),
            if plural { "ies" } else { "y" },
        ),
        time.elapsed_secs_f64(),
    );
}

/// `OnEnter(InGame)`: say once that the room's soundtrack could not be
/// loaded (#1246 f341).
///
/// Separate from [`toast_fetch_fallbacks`] rather than folded into it: that
/// toast's sentence is about a stored RECORD being replaced by a default and
/// ends with a warning about overwriting it on save, which is true of the
/// avatar and false of a soundtrack. What a visitor needs here is the
/// difference between a broken room and a quiet one.
pub(crate) fn toast_ambient_failure(
    failed: Option<Res<AmbientResolveFailed>>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
) {
    let Some(failed) = failed else {
        return;
    };
    toasts.warn(
        format!(
            "No soundtrack in this world - {}",
            failed.failure.reason.sentence()
        ),
        time.elapsed_secs_f64(),
    );
}

use crate::state::{
    AppState, LiveAvatarRecord, LiveInventoryRecord, LiveRoomRecord, StoredAvatarRecord,
    StoredInventoryRecord, StoredRoomRecord,
};
use crate::terrain;

/// Marker resource inserted by the loading screen's "Back to login"
/// button (#849). Consumed by [`abort_loading_to_login`] on the next
/// `Update` - the click handler only raises the flag so the teardown
/// runs as a proper system with command-flush ordering, not inside an
/// egui closure.
#[derive(Resource)]
pub struct AbortLoading;

/// Why the loading gate itself turned a load back (#1967), when the player
/// did not click the abort: the sentence the sign-in card shows next.
///
/// Raised by the record poll for a guest whose world could not be opened
/// ([`crate::guest::refused_world`]). A domain resource rather than a write
/// to the login card's error, which is the ui layer's: the card takes the
/// sentence on its `OnEnter(Login)` edge and drops this. Not session-scoped
/// on purpose - it has to outlive the abort's own teardown, which is a
/// logout - and the only edge that can follow it is that one.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub(crate) struct LoadingRefused(pub(crate) String);

/// Turn a [`LoadingRefused`] into the abort the button raises (#1967), in
/// `PostUpdate` like the button's own click: the next `Update` then runs
/// [`abort_loading_to_login`] and both shared teardowns that watch
/// [`AbortLoading`] together and once. Raised from inside `Update`'s
/// loading chain instead, the flag would land at a sync point the logout
/// teardown is unordered against, which could then run on two frames.
pub(crate) fn raise_abort_on_refusal(
    mut commands: Commands,
    refused: Option<Res<LoadingRefused>>,
    abort: Option<Res<AbortLoading>>,
) {
    if refused.is_some() && abort.is_none() {
        commands.insert_resource(AbortLoading);
    }
}

/// Escape hatch from a stuck loading screen (#849): tear down everything
/// the `Loading` pass has built or dispatched so far and return to the
/// login form. Before this, the only exit from a dead PDS was killing
/// the app - the logout cleanup ran on `OnExit(InGame)` only, which a
/// stuck load never reaches.
///
/// Aborting is a real logout (the session, socket config and caches were
/// already installed on Loading entry), and BOTH shared teardowns react
/// to the still-visible [`AbortLoading`] flag from their own plugin
/// registrations - the terrain one always did, and the session one joined
/// it under #1297 group 3 rather than have this module reach into the ui
/// layer the teardown moved to. Only the Loading-specific in-flight state
/// - fetch tasks, backoff markers, the ambient bake - is drained here.
#[allow(clippy::type_complexity)]
pub(crate) fn abort_loading_to_login(
    mut commands: Commands,
    abort: Option<Res<AbortLoading>>,
    refused: Option<Res<LoadingRefused>>,
    mut next_state: ResMut<NextState<AppState>>,
    in_flight: Query<
        Entity,
        Or<(
            With<fetch::RecordFetchTask<crate::pds::RoomRecord>>,
            With<fetch::RecordFetchTask<crate::pds::AvatarRecord>>,
            With<fetch::RecordFetchTask<crate::pds::InventoryRecord>>,
            With<fetch::PendingRecordRetry<crate::pds::RoomRecord>>,
            With<fetch::PendingRecordRetry<crate::pds::AvatarRecord>>,
            With<fetch::PendingRecordRetry<crate::pds::InventoryRecord>>,
            With<AmbientBakeTask>,
        )>,
    >,
) {
    if abort.is_none() {
        return;
    }
    // The flag is deliberately NOT removed here: the terrain teardown
    // (registered in `TerrainPlugin`) keys off it during this same
    // frame, and an auto-inserted sync point could otherwise apply the
    // removal before that system runs. [`clear_abort_flag`] drops it on
    // the `OnEnter(Login)` edge this abort sets in motion.
    if refused.is_some() {
        info!("Loading refused for a guest - returning to login");
    } else {
        info!("Loading aborted by user - returning to login");
    }
    // Dropping a task entity drops its Task, which cancels the async
    // work (and on wasm aborts the underlying browser fetch).
    for e in in_flight.iter() {
        commands.entity(e).despawn();
    }
    commands.remove_resource::<AmbientHandle>();
    commands.remove_resource::<AmbientResolveFailed>();
    commands.remove_resource::<ambient::AmbientLoopStart>();
    commands.remove_resource::<ambient::AmbientBakeStarted>();
    next_state.set(AppState::Login);
}

/// `OnEnter(Login)`: drop a spent [`AbortLoading`] flag. Kept alive
/// through the aborting frame on purpose (see
/// [`abort_loading_to_login`]); once the state edge fires it must not
/// leak into the next session's Loading pass, where it would abort it
/// instantly.
pub(crate) fn clear_abort_flag(mut commands: Commands) {
    commands.remove_resource::<AbortLoading>();
}

/// How long a world's sound may hold the loading screen once everything else
/// is there (s). A bed takes a second or two; one that takes longer - a worker
/// that never answers, a sound file on a slow server - is not worth a closed
/// door (#2069).
pub(crate) const SOUND_WAIT_SECS: f64 = 10.0;

/// Transition out of `Loading` only once *every* resource the first
/// `InGame` frame relies on is present:
///
/// - [`terrain::FinishedHeightMap`] - collider is solid
/// - [`LiveRoomRecord`] - live room recipe (world builder consumes this)
/// - [`StoredRoomRecord`] - committed snapshot used by the Load-from-PDS button
/// - [`LiveAvatarRecord`] - live avatar driving `spawn_local_player`
/// - [`StoredAvatarRecord`] - committed snapshot used by the Load-from-PDS button
/// - [`LiveInventoryRecord`] / [`StoredInventoryRecord`] - owner's Generator stash
/// - [`AmbientHandle`] - ambient audio either baked or explicitly absent, or
///   [`SOUND_WAIT_SECS`] gone by with nothing else missing (#2069): the world
///   opens silent, and the bed starts when its bake lands
/// - [`WorldCompiled`](crate::world_builder::WorldCompiled) - the room
///   compile has produced the world's entities. The compile runs during
///   `Loading` (see the registration note in
///   [`crate::world_builder::WorldBuilderPlugin`]) precisely so its
///   multi-second wasm main-thread stall lands behind the loading
///   screen instead of right after an "everything done" checklist.
///
/// Advancing early leaves the poll systems orphaned (they only run in
/// `Loading`), which would strand a slower PDS round-trip and leave the
/// owner unable to edit what was never fetched.
#[allow(clippy::too_many_arguments)]
pub(crate) fn check_loading_complete(
    finished_hm: Option<Res<terrain::FinishedHeightMap>>,
    room_record: Option<Res<LiveRoomRecord>>,
    stored_room: Option<Res<StoredRoomRecord>>,
    live_avatar: Option<Res<LiveAvatarRecord>>,
    stored_avatar: Option<Res<StoredAvatarRecord>>,
    live_inventory: Option<Res<LiveInventoryRecord>>,
    stored_inventory: Option<Res<StoredInventoryRecord>>,
    ambient: Option<Res<AmbientHandle>>,
    world_compiled: Option<Res<crate::world_builder::WorldCompiled>>,
    // The clock on the wall: the game's own counts a frame of a second, of
    // which loading has many, as a quarter.
    time: Res<Time<Real>>,
    // Since when the sound alone has held the gate; `None` while something
    // else does, which also starts each pass of `Loading` afresh.
    mut sound_alone_since: Local<Option<f64>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let rest_is_ready = finished_hm.is_some()
        && room_record.is_some()
        && stored_room.is_some()
        && live_avatar.is_some()
        && stored_avatar.is_some()
        && live_inventory.is_some()
        && stored_inventory.is_some()
        && world_compiled.is_some();
    if !rest_is_ready {
        *sound_alone_since = None;
        return;
    }
    if ambient.is_none() {
        let now = time.elapsed_secs_f64();
        if now - *sound_alone_since.get_or_insert(now) < SOUND_WAIT_SECS {
            return;
        }
        warn!("the world's sound is not ready after {SOUND_WAIT_SECS} s - going in without it");
    }
    *sound_alone_since = None;
    next_state.set(AppState::InGame);
}

#[cfg(test)]
mod gate_tests {
    use super::*;

    /// A gate with everything there but the sound, and a clock moved by hand.
    fn ready_but_silent() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs(1),
            ))
            .insert_state(AppState::Loading)
            .add_systems(
                Update,
                check_loading_complete.run_if(in_state(AppState::Loading)),
            );
        let room = crate::pds::RoomRecord::default_for_did("did:plc:gate");
        let avatar = crate::pds::AvatarRecord::default_for_did("did:plc:gate");
        let inventory = crate::pds::InventoryRecord::default();
        app.insert_resource(LiveRoomRecord(room.clone()))
            .insert_resource(StoredRoomRecord(room))
            .insert_resource(LiveAvatarRecord(avatar.clone()))
            .insert_resource(StoredAvatarRecord(avatar))
            .insert_resource(LiveInventoryRecord(inventory.clone()))
            .insert_resource(StoredInventoryRecord(inventory))
            .insert_resource(terrain::FinishedHeightMap(
                bevy_symbios_ground::HeightMap::new(4, 4, 1.0),
                None,
            ));
        app
    }

    fn waited(app: &mut App, updates: usize) -> bool {
        for _ in 0..updates {
            app.update();
        }
        *app.world().resource::<State<AppState>>().get() == AppState::InGame
    }

    /// #2069: a sound that never comes holds the door for ten seconds and no
    /// longer, counted from when it is the last thing missing.
    #[test]
    fn a_sound_that_never_comes_does_not_keep_the_world_shut() {
        let mut app = ready_but_silent();
        // The world itself is still being built: no wait is long enough.
        assert!(!waited(&mut app, 30));
        app.insert_resource(crate::world_builder::WorldCompiled);
        assert!(!waited(&mut app, 8), "the sound gets its ten seconds");
        assert!(waited(&mut app, 6), "and not much more");
    }

    /// A sound that is there, or is not wanted, holds nothing up.
    #[test]
    fn a_ready_world_opens_at_once() {
        let mut app = ready_but_silent();
        app.insert_resource(crate::world_builder::WorldCompiled)
            .insert_resource(AmbientHandle(None));
        assert!(waited(&mut app, 2));
    }
}
