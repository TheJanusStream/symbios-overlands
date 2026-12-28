//! [`LoadedRecord`] policy impls for the three PDS record types, plus
//! the `OnEnter(AppState::Loading)` systems that kick each fetch off.
//!
//! The pipeline itself (task component, backoff, poll, retry timer)
//! lives in [`super::fetch`]; everything here is the per-record policy
//! the trait captures:
//!
//! | record    | retries | unrecoverable hook                         |
//! |-----------|---------|--------------------------------------------|
//! | Room      | 12      | raises [`RoomRecordRecovery`] banner       |
//! | Avatar    | 12      | raises [`AvatarRecordRecovery`] (#840)     |
//! | Inventory | 2       | raises [`InventoryRecordRecovery`] (#840)  |
//!
//! Every unrecoverable fallback installs the default as Live AND Stored,
//! which makes "dirty" read clean while the real record still sits on
//! the PDS - the recovery markers are what stop the next routine publish
//! from clobbering it (#840). A later clean fetch clears them.

use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::*;
use bevy::tasks::Task;

use crate::attract::ahead::BuiltAhead;
use crate::diagnostics::event::RecordKind;
use crate::pds::{self, AvatarRecord, FetchError, InventoryRecord, RoomRecord};
use crate::state::{
    AvatarRecordRecovery, CurrentRoomDid, InventoryRecordRecovery, LiveAvatarRecord,
    LiveInventoryRecord, LiveRoomRecord, RecoveryCause, RoomRecordRecovery, StoredAvatarRecord,
    StoredInventoryRecord, StoredRoomRecord,
};

use super::fetch::{LoadedRecord, dispatch, spawn_record_fetch};

/// Shared retry budget for the gameplay-critical fetches. The backoff
/// saturates at 60 s after six attempts, so twelve attempts buys roughly
/// ten minutes of real-time retrying against a flaky PDS - past that,
/// persistent failure is overwhelmingly more likely than a transient
/// hiccup. Without the cap, a misbehaving endpoint would spin the
/// IoTaskPool indefinitely; on `wasm32` it would also pile up an
/// unbounded sequence of setTimeout futures in the browser event loop.
const MAX_RECORD_FETCH_ATTEMPTS: u32 = 12;

impl LoadedRecord for RoomRecord {
    const LABEL: &'static str = "Room";
    const RECORD_KIND: RecordKind = RecordKind::Room;
    const MAX_ATTEMPTS: u32 = MAX_RECORD_FETCH_ATTEMPTS;

    fn dispatch_fetch(did: String) -> Task<Result<Option<Self>, FetchError>> {
        dispatch(move |client| async move { pds::fetch_room_record(&client, &did).await })
    }

    fn default_for(did: &str) -> Self {
        // Zero-configuration homeworld: the owner has not customised
        // their overland yet (or it can't be read), so synthesise the
        // canonical default recipe keyed to their DID.
        crate::worlds::build_room_for_did(did)
    }

    fn install(mut self, commands: &mut Commands) {
        self.sanitize();
        info!(
            "Room record loaded: {} generators, {} placements",
            self.generators.len(),
            self.placements.len()
        );
        commands.insert_resource(StoredRoomRecord(self.clone()));
        commands.insert_resource(LiveRoomRecord(self));
    }

    /// Surface a recovery banner - falling back to the default silently
    /// would risk a publish click clobbering the real record.
    ///
    /// The cause rides along (#1265 f210): the deliberate overwrite the
    /// banner offers is the remedy for a record this build cannot decode
    /// and a hard delete of a healthy one when the server was merely
    /// unreachable, so only the room banner branches on it.
    fn on_unrecoverable(commands: &mut Commands, cause: RecoveryCause, reason: String) {
        commands.insert_resource(RoomRecordRecovery { cause, reason });
    }

    fn clear_recovery(commands: &mut Commands) {
        commands.remove_resource::<RoomRecordRecovery>();
    }
}

/// What the owner's own avatar record is put through before it goes live
/// ([`LoadedRecord::install`]): sanitised, and stood on the shape its body
/// takes (`restore_body_shape`). **A flight section a client older than it
/// dropped comes back only to a winged body** (#1875), whose kind its record
/// says, and as its body flies. **Nothing gives a generator body a section it
/// was not given** (#1861): its visuals are no sound witness of wings - a pair
/// of swaying lanterns swings as a pair of wings does - so its dropped section
/// stays dropped.
pub(crate) fn settle_installed(record: &mut AvatarRecord) {
    record.sanitize();
    if pds::avatar::locomotion::restore_body_shape(record) {
        info!(
            "Avatar record: the on-foot preset was saved for another kind of body - \
             refitted to its body"
        );
    }
}

impl LoadedRecord for AvatarRecord {
    const LABEL: &'static str = "Avatar";
    const RECORD_KIND: RecordKind = RecordKind::Avatar;
    const MAX_ATTEMPTS: u32 = MAX_RECORD_FETCH_ATTEMPTS;

    fn dispatch_fetch(did: String) -> Task<Result<Option<Self>, FetchError>> {
        dispatch(move |client| async move { pds::fetch_avatar_record(&client, &did).await })
    }

    fn default_for(did: &str) -> Self {
        crate::vehicles::avatar_for_did(did)
    }

    /// The owner's own record, arrived with its body resolved, stood on the
    /// shape its body takes (`restore_body_shape`): a beast that a client
    /// older than its shape saved upright - such a client drops the key it
    /// cannot read on write-back - back on its lying capsule (#1802), or it
    /// would hang from a person's capsule as tall as its trunk is long; and
    /// a person whose wardrobe entry another app re-saved under a beast's
    /// lying collider back on their feet (#1803). What was fetched comes so
    /// already (`fetch_avatar_record`); a record out of a file or a draft does
    /// not. Refitted in BOTH copies,
    /// so nothing reads as unsaved: the owner did nothing, and Save offering
    /// itself on arrival would say they had. The published record keeps the
    /// preset it was saved with until the owner's next save of anything, which
    /// carries the refit with it; peers refit it as they read it.
    fn install(mut self, commands: &mut Commands) {
        settle_installed(&mut self);
        commands.insert_resource(LiveAvatarRecord(self.clone()));
        commands.insert_resource(StoredAvatarRecord(self));
    }

    /// The default was installed as Live AND Stored, so "dirty" reads
    /// clean while the real record still sits on the PDS - without this
    /// marker the next routine avatar publish clobbers it (#840). The
    /// Avatar editor shows a banner and gates the first publish behind
    /// a confirm while the marker is present.
    /// `cause` is unused here on purpose: this banner already words itself
    /// cause-neutrally ("could not be loaded") and offers nothing
    /// destructive, so there is nothing for it to branch. It stays on the
    /// hook so a banner that *does* branch never has to re-derive it.
    fn on_unrecoverable(commands: &mut Commands, _cause: RecoveryCause, reason: String) {
        commands.insert_resource(AvatarRecordRecovery { reason });
    }

    fn clear_recovery(commands: &mut Commands) {
        commands.remove_resource::<AvatarRecordRecovery>();
    }
}

impl LoadedRecord for InventoryRecord {
    const LABEL: &'static str = "Inventory";
    const RECORD_KIND: RecordKind = RecordKind::Inventory;
    /// Two quick retries (2 s + 4 s of backoff), then fall through to
    /// the empty default. The old budget of ZERO meant one transient
    /// blip installed an empty stash presented as a green success - and
    /// the next publish wiped the real one (#840). The stash still isn't
    /// gameplay-critical, so it doesn't get the room/avatar ten-minute
    /// budget; the recovery marker below covers the fall-through.
    const MAX_ATTEMPTS: u32 = 2;

    fn dispatch_fetch(did: String) -> Task<Result<Option<Self>, FetchError>> {
        dispatch(move |client| async move { pds::fetch_inventory_record(&client, &did).await })
    }

    fn default_for(_did: &str) -> Self {
        InventoryRecord::default()
    }

    fn install(mut self, commands: &mut Commands) {
        self.sanitize();
        commands.insert_resource(LiveInventoryRecord(self.clone()));
        commands.insert_resource(StoredInventoryRecord(self));
        // A fresh copy is what the data server holds: no failed save's
        // doubt about `stored` outlives it (#1845).
        commands.remove_resource::<crate::state::InventorySaveUnsettled>();
    }

    /// The session runs "degraded": the stash shows empty while items
    /// may still exist on the PDS (#840). The Inventory window shows a
    /// banner and gates the first publish behind a confirm while the
    /// marker is present.
    /// Cause-neutral for the same reason as the avatar's.
    fn on_unrecoverable(commands: &mut Commands, _cause: RecoveryCause, reason: String) {
        commands.insert_resource(InventoryRecordRecovery { reason });
    }

    fn clear_recovery(commands: &mut Commands) {
        commands.remove_resource::<InventoryRecordRecovery>();
    }
}

/// Kick off the async ATProto `getRecord` fetch for the room the client
/// is visiting. Runs exactly once on entry to `AppState::Loading`; the
/// result is picked up by `poll_record_task::<RoomRecord>` on subsequent
/// frames.
///
/// Not where the world was built ahead of the visit (#2076), and its record
/// with it: [`adopt_world_built_ahead`] accounts for that one.
pub(crate) fn start_room_record_fetch(
    mut commands: Commands,
    room_did: Res<CurrentRoomDid>,
    ahead: Option<Res<BuiltAhead>>,
    time: Res<Time>,
) {
    if ahead.is_some() {
        return;
    }
    spawn_record_fetch::<RoomRecord>(
        &mut commands,
        room_did.0.clone(),
        0,
        time.elapsed_secs_f64(),
    );
}

/// The world was built behind the sign-in card, and its record is in: say so
/// as the fetch's own poll would have (#2076).
pub(crate) fn adopt_world_built_ahead(
    mut commands: Commands,
    ahead: Res<BuiltAhead>,
    mut outcomes: ResMut<super::fetch::RecordFetchOutcomes>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
    time: Res<Time>,
) {
    outcomes.set(RecordKind::Room, ahead.status);
    RoomRecord::clear_recovery(&mut commands);
    session_log.info(
        time.elapsed_secs_f64(),
        crate::diagnostics::event::EventPayload::RecordFetchCompleted {
            record: RecordKind::Room,
            did: ahead.did().to_owned(),
            status: ahead.status,
            duration_secs: 0.0,
        },
    );
}

/// The `OnEnter(AppState::Loading)` systems that bring in the local player's
/// two records, registered by `crate::run` and by the gate's own test from
/// this one place:
///
/// - for an account, the avatar and inventory fetches from its PDS;
/// - for a guest ([`crate::guest::is_guest`]), [`install_guest_records`]
///   instead - a guest has no repo to fetch from (#1966);
///
/// and account for a world that was built ahead ([`adopt_world_built_ahead`]).
///
/// All run after [`super::reset_fetch_outcomes`], with its insert applied:
/// the guest's outcomes are written on the entry frame itself, and the reset
/// landing after them would wipe them.
pub(crate) fn local_record_starts() -> ScheduleConfigs<ScheduleSystem> {
    (
        super::reset_fetch_outcomes,
        (
            install_guest_records.run_if(crate::guest::is_guest),
            (start_avatar_record_fetch, start_inventory_record_fetch)
                .run_if(not(crate::guest::is_guest)),
            adopt_world_built_ahead.run_if(resource_exists::<BuiltAhead>),
        ),
    )
        .chain()
        .into_configs()
}

/// A guest's two per-player records, installed on the loading gate's entry
/// frame as a fetch would install them (#1966): the guest's seeded person
/// ([`crate::guest::guest_avatar`]) and an empty stash, Live and Stored
/// alike, each recorded as a clean outcome - a green row on the loading
/// screen, and no stale recovery marker left standing.
pub(crate) fn install_guest_records(
    mut commands: Commands,
    guest: Res<crate::guest::GuestVisit>,
    mut outcomes: ResMut<super::fetch::RecordFetchOutcomes>,
) {
    install_guest_record(
        &mut commands,
        &mut outcomes,
        crate::guest::guest_avatar(&guest.did),
    );
    install_guest_record(&mut commands, &mut outcomes, InventoryRecord::default());
}

fn install_guest_record<R: LoadedRecord>(
    commands: &mut Commands,
    outcomes: &mut super::fetch::RecordFetchOutcomes,
    record: R,
) {
    outcomes.set(R::RECORD_KIND, crate::diagnostics::event::FetchStatus::Ok);
    R::clear_recovery(commands);
    record.install(commands);
}

/// Kick off the async `getRecord` fetch for the local player's avatar.
/// Silently no-ops if the user never logged in (session absent), in
/// which case [`super::check_loading_complete`] will also refuse to
/// advance - we never reach Loading without a session or a guest visit
/// in normal flow, and a guest's records come from
/// [`install_guest_records`] instead.
pub(crate) fn start_avatar_record_fetch(
    mut commands: Commands,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    time: Res<Time>,
) {
    let Some(sess) = session else {
        warn!("start_avatar_record_fetch: no session - local avatar will not load");
        return;
    };
    spawn_record_fetch::<AvatarRecord>(&mut commands, sess.did.clone(), 0, time.elapsed_secs_f64());
}

/// Kick off the best-effort inventory fetch for the local player.
pub(crate) fn start_inventory_record_fetch(
    mut commands: Commands,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    time: Res<Time>,
) {
    let Some(sess) = session else {
        return;
    };
    spawn_record_fetch::<InventoryRecord>(
        &mut commands,
        sess.did.clone(),
        0,
        time.elapsed_secs_f64(),
    );
}

#[cfg(test)]
mod tests {

    /// **A body that swings a pair of parts is not given wings it was not
    /// given** (#1861's critic): the stand-in bird's own record, its flight
    /// section dropped as a client older than the section drops it, goes live
    /// walking. A heuristic that restored a section from a swinging pair gave
    /// swaying lanterns a take-off in place of the owner's jump.
    #[test]
    fn a_dropped_flight_section_is_not_restored_from_the_body() {
        use crate::pds::avatar::locomotion::LocomotionConfig;
        let mut record: AvatarRecord = serde_json::from_str(include_str!(
            "../../tests/fixtures/winged/standin_bird_avatar.json"
        ))
        .expect("the bird decodes");
        let LocomotionConfig::Humanoid(p) = &mut record.locomotion else {
            panic!("the bird walks on foot");
        };
        assert!(p.flies(), "the fixture flies");
        p.flight = None;
        settle_installed(&mut record);
        let LocomotionConfig::Humanoid(p) = &record.locomotion else {
            panic!("still on foot");
        };
        assert!(!p.flies(), "a dropped section came back from the body");
    }
    use super::*;
    use crate::pds::avatar::LocomotionPreset;
    use crate::pds::avatar::ResolvedRig;
    use crate::pds::avatar::locomotion::Beast;
    use crate::pds::{HumanoidParams, LocomotionConfig};
    use bevy::ecs::system::RunSystemOnce;

    /// An App with the loading gate's per-player starts as `crate::run`
    /// registers them ([`local_record_starts`]) and its completion check, the
    /// rest of what the gate waits on stubbed: the heightmap, the room's two
    /// copies (its fetch is the network's, and public for a guest), the
    /// ambient bed and the compiled world.
    fn gate_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.init_state::<crate::state::AppState>();
        // As `crate::run` has it: app-lifetime, and replaced on every entry.
        app.init_resource::<super::super::fetch::RecordFetchOutcomes>();
        app.add_systems(
            OnEnter(crate::state::AppState::Loading),
            local_record_starts(),
        );
        app.add_systems(
            Update,
            super::super::check_loading_complete.run_if(in_state(crate::state::AppState::Loading)),
        );
        let room = crate::worlds::build_room_for_did("did:plc:bob");
        app.insert_resource(crate::terrain::FinishedHeightMap(
            bevy_symbios_ground::HeightMap::new(8, 8, 1.0),
            None,
        ));
        app.insert_resource(StoredRoomRecord(room.clone()));
        app.insert_resource(LiveRoomRecord(room));
        app.insert_resource(super::super::AmbientHandle(None));
        app.insert_resource(crate::world_builder::WorldCompiled);
        app
    }

    fn state(app: &App) -> crate::state::AppState {
        app.world()
            .resource::<State<crate::state::AppState>>()
            .get()
            .clone()
    }

    /// **A guest reaches the world** (#1966). Without a session the avatar and
    /// inventory starts return early and the gate waits forever on the two
    /// per-player records; a guest's are installed on the entry frame - its
    /// seeded person and an empty stash, Live and Stored - and recorded as
    /// clean outcomes that the entry's own outcome reset does not wipe.
    #[test]
    fn a_guest_reaches_the_world_through_the_loading_gate() {
        let mut app = gate_app();
        app.world_mut()
            .run_system_once(
                |mut commands: Commands, mut next: ResMut<NextState<crate::state::AppState>>| {
                    crate::ui::login::complete::install_guest_visit(
                        &mut commands,
                        &mut next,
                        "did:plc:bob".into(),
                        None,
                        None,
                    );
                },
            )
            .expect("the installer runs");
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(state(&app), crate::state::AppState::InGame);
        let did = app
            .world()
            .resource::<crate::guest::GuestVisit>()
            .did
            .clone();
        let mut want = crate::guest::guest_avatar(&did);
        settle_installed(&mut want);
        assert_eq!(app.world().resource::<LiveAvatarRecord>().0, want);
        assert_eq!(app.world().resource::<StoredAvatarRecord>().0, want);
        assert!(
            app.world()
                .resource::<LiveInventoryRecord>()
                .0
                .generators
                .is_empty()
        );
        assert!(
            app.world()
                .resource::<StoredInventoryRecord>()
                .0
                .generators
                .is_empty()
        );
        let outcomes = app
            .world()
            .resource::<super::super::fetch::RecordFetchOutcomes>();
        assert_eq!(
            outcomes.avatar,
            Some(crate::diagnostics::event::FetchStatus::Ok)
        );
        assert_eq!(
            outcomes.inventory,
            Some(crate::diagnostics::event::FetchStatus::Ok)
        );
        assert_eq!(
            fetch_tasks::<AvatarRecord>(&mut app),
            0,
            "the avatar fetch started for a guest"
        );
        assert_eq!(
            fetch_tasks::<InventoryRecord>(&mut app),
            0,
            "the inventory fetch started for a guest"
        );
    }

    /// How many fetches of `R` are in flight.
    fn fetch_tasks<R: LoadedRecord>(app: &mut App) -> usize {
        let world = app.world_mut();
        world
            .query::<&super::super::fetch::RecordFetchTask<R>>()
            .iter(world)
            .count()
    }

    /// The signed-in branch (#1966): with a session the entry starts the
    /// avatar and inventory fetches and installs nothing itself, so a run
    /// condition flipped on the chain cannot hang every signed-in load
    /// unnoticed. A `did:key` has no document to fetch, so the tasks start
    /// and no request is made.
    #[test]
    fn a_signed_in_entry_starts_both_fetches_and_installs_nothing_itself() {
        let mut app = gate_app();
        app.insert_resource(crate::player::visuals::signed_in(
            "did:key:z6MkhaXgBZDvotDkL5257faiztiGiC2QtKLGpbnnEGta2doK",
        ));
        app.world_mut()
            .resource_mut::<NextState<crate::state::AppState>>()
            .set(crate::state::AppState::Loading);
        app.update();
        assert_eq!(fetch_tasks::<AvatarRecord>(&mut app), 1);
        assert_eq!(fetch_tasks::<InventoryRecord>(&mut app), 1);
        assert!(!app.world().contains_resource::<LiveAvatarRecord>());
        assert!(!app.world().contains_resource::<LiveInventoryRecord>());
        let outcomes = app
            .world()
            .resource::<super::super::fetch::RecordFetchOutcomes>();
        assert_eq!(outcomes.avatar, None);
        assert_eq!(outcomes.inventory, None);
    }

    /// The control: with neither a session nor a guest visit the gate still
    /// waits, as it always has - nothing stands in for the missing records.
    #[test]
    fn with_neither_a_session_nor_a_guest_the_gate_still_waits() {
        let mut app = gate_app();
        app.world_mut()
            .resource_mut::<NextState<crate::state::AppState>>()
            .set(crate::state::AppState::Loading);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(state(&app), crate::state::AppState::Loading);
        assert!(!app.world().contains_resource::<LiveAvatarRecord>());
        assert!(!app.world().contains_resource::<LiveInventoryRecord>());
    }

    /// An App with the room's half of the loading gate as `crate::run`
    /// registers it - the abort, the room poll and the completion check,
    /// chained, the refusal's escalation in `PostUpdate`, and the sign-in
    /// card's `OnEnter(Login)` edge - plus the real logout teardown
    /// (`LogoutPlugin`), which an abort runs. Everything else the gate waits
    /// on stands already, so the room's answer alone decides where it goes.
    fn room_answer_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.init_state::<crate::state::AppState>();
        app.init_resource::<super::super::fetch::RecordFetchOutcomes>()
            .init_resource::<crate::diagnostics::SessionLog>()
            .init_resource::<crate::diagnostics::MetricsRegistry>()
            .init_resource::<crate::ui::login::LoginError>();
        app.add_systems(
            Update,
            (
                super::super::abort_loading_to_login,
                super::super::poll_record_task::<RoomRecord>,
                super::super::check_loading_complete,
            )
                .chain()
                .run_if(in_state(crate::state::AppState::Loading)),
        )
        .add_systems(
            PostUpdate,
            super::super::raise_abort_on_refusal.run_if(in_state(crate::state::AppState::Loading)),
        )
        .add_systems(
            OnEnter(crate::state::AppState::Login),
            (
                super::super::clear_abort_flag,
                crate::ui::login::show_loading_refusal,
            ),
        );
        // The logout teardown and what it takes.
        app.add_plugins(crate::ui::logout::LogoutPlugin)
            .init_resource::<crate::state::ChatHistory>()
            .init_resource::<crate::world_builder::ShapeMeshCache>()
            .init_resource::<crate::world_builder::ShapeMaterialCache>()
            .init_resource::<crate::world_builder::LSystemMeshCache>()
            .init_resource::<crate::world_builder::LSystemMaterialCache>()
            .init_resource::<crate::world_builder::prim_cache::PrimMeshCache>()
            .init_resource::<crate::world_builder::prim_cache::PrimMaterialCache>()
            .init_resource::<bevy_egui::EguiUserTextures>()
            .init_resource::<crate::ui::travel::WorldNames>()
            .init_resource::<crate::network::PeerAvatarCache>()
            .init_resource::<crate::avatar::BskyProfileCache>()
            .init_resource::<crate::world_builder::image_cache::BlobImageCache>()
            .init_resource::<crate::state::PendingOutgoingOffers>()
            .init_resource::<crate::world_builder::spatial_audio::BakedAudioCache>()
            .init_resource::<bevy_symbios_shape::cache::ShapeMeshCache>()
            .init_resource::<super::super::PlayingAmbient>();
        // What the gate waits on besides the room.
        app.insert_resource(crate::terrain::FinishedHeightMap(
            bevy_symbios_ground::HeightMap::new(8, 8, 1.0),
            None,
        ));
        app.insert_resource(super::super::AmbientHandle(None));
        app.insert_resource(crate::world_builder::WorldCompiled);
        let avatar = crate::vehicles::avatar_for_did("did:plc:visitor");
        app.insert_resource(LiveAvatarRecord(avatar.clone()));
        app.insert_resource(StoredAvatarRecord(avatar));
        app.insert_resource(LiveInventoryRecord(InventoryRecord::default()));
        app.insert_resource(StoredInventoryRecord(InventoryRecord::default()));
        app
    }

    /// Where the gate ends when `did:plc:bob`'s room fetch, at `attempt`,
    /// answers `answer`: the state after a few frames, and whether any of
    /// them was `InGame`.
    fn answer_the_room(
        app: &mut App,
        attempt: u32,
        answer: Result<Option<RoomRecord>, FetchError>,
    ) -> (crate::state::AppState, bool) {
        app.world_mut()
            .resource_mut::<NextState<crate::state::AppState>>()
            .set(crate::state::AppState::Loading);
        app.update();
        assert_eq!(state(app), crate::state::AppState::Loading);
        app.world_mut().spawn(
            super::super::fetch::RecordFetchTask::<RoomRecord>::answered(
                "did:plc:bob",
                attempt,
                answer,
            ),
        );
        let mut reached_the_world = false;
        for _ in 0..6 {
            app.update();
            reached_the_world |= state(app) == crate::state::AppState::InGame;
        }
        (state(app), reached_the_world)
    }

    /// The three ways a room fetch fails, each with the attempt that makes
    /// it terminal.
    fn failures() -> [(crate::diagnostics::event::FetchStatus, u32, FetchError); 3] {
        use crate::diagnostics::event::FetchStatus;
        [
            (
                FetchStatus::Exhausted,
                MAX_RECORD_FETCH_ATTEMPTS,
                FetchError::Network("connection refused".into()),
            ),
            (
                FetchStatus::DecodeError,
                0,
                FetchError::Decode("an unknown field".into()),
            ),
            (FetchStatus::NoSuchIdentity, 0, FetchError::NoSuchIdentity),
        ]
    }

    /// **A guest whose world fails to load goes back to the sign-in card,
    /// told why** (#1967), for each of the three failures. A signed-in
    /// visitor is shown the owner's generated default under a recovery
    /// banner; for a guest that default would stand as the owner's world,
    /// and the banner offers an overwrite it could never make. So nothing is
    /// installed - no default world, no recovery marker - the load is turned
    /// back by the loading screen's own abort, and the sentence survives
    /// that abort's logout teardown onto the card. Nothing of the visit is
    /// left for a later sign-in.
    #[test]
    fn a_guests_failed_world_goes_back_to_the_sign_in_card_told_why() {
        for (status, attempt, error) in failures() {
            let mut app = room_answer_app();
            app.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(15)));
            let (ended, reached_the_world) = answer_the_room(&mut app, attempt, Err(error));
            let world = app.world();
            assert_eq!(ended, crate::state::AppState::Login, "{status:?}");
            assert!(!reached_the_world, "{status:?} showed a world");
            assert_eq!(
                world
                    .resource::<crate::ui::login::LoginError>()
                    .0
                    .as_deref(),
                crate::guest::refused_world(status),
                "{status:?} reached the card without its sentence"
            );
            assert!(
                world.get_resource::<LiveRoomRecord>().is_none(),
                "{status:?}"
            );
            assert!(
                world.get_resource::<StoredRoomRecord>().is_none(),
                "{status:?}"
            );
            assert!(
                world.get_resource::<RoomRecordRecovery>().is_none(),
                "{status:?}"
            );
            assert!(
                world
                    .get_resource::<super::super::LoadingRefused>()
                    .is_none(),
                "{status:?}: the refusal outlived the card"
            );
            assert!(world.get_resource::<super::super::AbortLoading>().is_none());
            assert!(
                world.get_resource::<crate::guest::GuestVisit>().is_none(),
                "{status:?}: the visit outlived the abort"
            );
        }
    }

    /// **The refusal's teardown runs once** (#1967). The abort flag is raised
    /// in `PostUpdate`, where the loading screen's own button raises it, so
    /// it meets the logout teardown on one frame. The witness is a field the
    /// teardown resets, read after each frame: set again after every reset, it
    /// is reset on exactly one frame on the way to the sign-in card. A
    /// teardown that also fires on a later frame - a second registration on
    /// the state's exit edge, say - resets it on two.
    #[test]
    fn a_guests_refusal_runs_the_logout_teardown_once() {
        const SENTINEL: usize = 7;
        let (status, attempt, error) = failures().into_iter().next().expect("a failure");
        let mut app = room_answer_app();
        app.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(17)));
        app.world_mut()
            .resource_mut::<NextState<crate::state::AppState>>()
            .set(crate::state::AppState::Loading);
        app.update();
        app.world_mut().spawn(
            super::super::fetch::RecordFetchTask::<RoomRecord>::answered(
                "did:plc:bob",
                attempt,
                Err(error),
            ),
        );
        app.world_mut()
            .resource_mut::<crate::state::ChatHistory>()
            .unread = SENTINEL;
        let mut teardowns = 0;
        for _ in 0..8 {
            app.update();
            let mut chat = app.world_mut().resource_mut::<crate::state::ChatHistory>();
            if chat.unread != SENTINEL {
                teardowns += 1;
                chat.unread = SENTINEL;
            }
        }
        assert_eq!(state(&app), crate::state::AppState::Login, "{status:?}");
        assert_eq!(
            teardowns, 1,
            "{status:?}: the teardown ran {teardowns} times"
        );
    }

    /// No saved world is not a failure (owner decision 1 of 2026-12-01): a
    /// guest visiting an account that has not built one walks into its
    /// generated default, as everyone does - with no sentence on any card.
    #[test]
    fn a_guest_visiting_an_unbuilt_world_walks_into_its_generated_default() {
        let mut app = room_answer_app();
        app.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(16)));
        let (ended, _) = answer_the_room(&mut app, 0, Ok(None));
        let world = app.world();
        assert_eq!(ended, crate::state::AppState::InGame);
        let mut want = crate::worlds::build_room_for_did("did:plc:bob");
        want.sanitize();
        assert_eq!(
            serde_json::to_value(&world.resource::<LiveRoomRecord>().0).expect("writes"),
            serde_json::to_value(&want).expect("writes")
        );
        assert_eq!(world.resource::<crate::ui::login::LoginError>().0, None);
        assert!(
            world
                .get_resource::<super::super::LoadingRefused>()
                .is_none()
        );
        assert!(world.get_resource::<RoomRecordRecovery>().is_none());
    }

    /// The signed-in control: the same three failures fall back exactly as
    /// before - the generated default, Live and Stored, under the recovery
    /// marker, and on into the world.
    #[test]
    fn a_signed_in_visitors_failed_world_still_falls_back_to_the_default() {
        for (status, attempt, error) in failures() {
            let mut app = room_answer_app();
            app.insert_resource(crate::player::visuals::signed_in("did:plc:alice"));
            let (ended, _) = answer_the_room(&mut app, attempt, Err(error));
            let world = app.world();
            assert_eq!(ended, crate::state::AppState::InGame, "{status:?}");
            let mut want = crate::worlds::build_room_for_did("did:plc:bob");
            want.sanitize();
            assert_eq!(
                serde_json::to_value(&world.resource::<LiveRoomRecord>().0).expect("writes"),
                serde_json::to_value(&want).expect("writes"),
                "{status:?}"
            );
            assert!(
                world.get_resource::<StoredRoomRecord>().is_some(),
                "{status:?}"
            );
            assert!(
                world.get_resource::<RoomRecordRecovery>().is_some(),
                "{status:?}"
            );
            assert_eq!(world.resource::<crate::ui::login::LoginError>().0, None);
            assert!(
                world
                    .get_resource::<super::super::LoadingRefused>()
                    .is_none()
            );
        }
    }

    /// The owner's horse as an older client wrote it back: its fitted
    /// preset with the shape it could not read dropped, decoded here as a
    /// peer decodes the published record.
    fn stripped_horse() -> (AvatarRecord, HumanoidParams) {
        let mut record = AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = record.body.rigged_mut() {
            rig.resolved = Some(ResolvedRig {
                body: crate::pds::avatar::locomotion::default_beast(Beast::Horse),
                attachments: Vec::new(),
            });
        }
        let LocomotionConfig::Humanoid(fitted) =
            crate::vehicles::beast_record(Beast::Horse).locomotion
        else {
            unreachable!("a beast on foot");
        };
        let mut wire = serde_json::to_value(&*fitted).expect("writes");
        wire.as_object_mut().expect("an object").remove("shape");
        let mut old: HumanoidParams = serde_json::from_value(wire).expect("reads");
        old.sanitize();
        assert!(!old.is_lying(), "the premise: the shape is gone");
        record.locomotion = old.into_config();
        (record, *fitted)
    }

    /// **A beast saved without its shape stands on it again on its owner's
    /// client, and as published for a peer** (#1802): installed as the
    /// owner's own record, it lies on the capsule its body fits - in the
    /// live copy and the stored one alike, so nothing reads as unsaved - and
    /// a person's record installs exactly as it arrived. The published
    /// record, which is what a peer reads and sanitises, keeps the upright
    /// preset it was saved with: the defence is the owner's alone.
    #[test]
    fn a_beast_saved_without_its_shape_stands_on_it_again_for_its_owner() {
        let (published, fitted) = stripped_horse();
        let mut world = World::new();
        published.clone().install(&mut world.commands());
        world.flush();
        let live = &world.resource::<LiveAvatarRecord>().0;
        let LocomotionConfig::Humanoid(p) = &live.locomotion else {
            panic!("the owner's horse went off foot");
        };
        assert_eq!(**p, fitted, "the owner's horse is not its fit");
        assert!(
            !crate::pds::avatar::avatar_is_dirty(live, &world.resource::<StoredAvatarRecord>().0),
            "the refit reads as unsaved work"
        );
        // As a peer reads the record it was published as.
        let mut peer: AvatarRecord =
            serde_json::from_value(serde_json::to_value(&published).expect("writes"))
                .expect("reads");
        peer.sanitize();
        let LocomotionConfig::Humanoid(seen) = &peer.locomotion else {
            panic!("a peer's horse went off foot");
        };
        assert!(!seen.is_lying(), "a peer's copy was refitted");
        // A person installs as it arrived.
        let mut person = AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = person.body.rigged_mut() {
            rig.resolved = Some(ResolvedRig {
                body: crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:install"),
                attachments: Vec::new(),
            });
        }
        let mut world = World::new();
        person.clone().install(&mut world.commands());
        world.flush();
        let mut want = person;
        want.sanitize();
        assert_eq!(world.resource::<LiveAvatarRecord>().0, want);
    }

    /// **A person saved under a beast's lying collider stands up on their
    /// owner's client, and lies as published for a peer** (#1803): the
    /// mirror of the beast's defence above. A wardrobe entry re-saved as a
    /// person by another app, under a record still carrying the horse's
    /// fit, installs on the stature rule's upright capsule with the default
    /// person's mass, jump and run - and a tuning no body sizes, here the
    /// acceleration, as it was - in the live copy and the stored one alike,
    /// so nothing reads as unsaved. A body this build cannot read keeps the
    /// lying preset a newer client wrote for it.
    #[test]
    fn a_person_saved_under_a_lying_preset_stands_up_for_its_owner() {
        use crate::pds::types::Fp;
        let body = crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:install-person");
        let LocomotionConfig::Humanoid(horse) =
            crate::vehicles::beast_record(Beast::Horse).locomotion
        else {
            unreachable!("a beast on foot");
        };
        let lying = HumanoidParams {
            acceleration: Fp(17.5),
            ..(*horse).clone()
        };
        assert!(lying.is_lying(), "the premise: the horse's collider lies");
        let wearing = |body: crate::pds::avatar::EngineAvatarRecord| {
            let mut record = AvatarRecord::wearing("3jzfcijpj2z2a");
            if let Some(rig) = record.body.rigged_mut() {
                rig.resolved = Some(ResolvedRig {
                    body,
                    attachments: Vec::new(),
                });
            }
            record.locomotion = lying.clone().into_config();
            record
        };
        let published = wearing(body.clone());
        let mut world = World::new();
        published.clone().install(&mut world.commands());
        world.flush();
        let live = &world.resource::<LiveAvatarRecord>().0;
        let LocomotionConfig::Humanoid(p) = &live.locomotion else {
            panic!("the owner's person went off foot");
        };
        let person = HumanoidParams::default();
        let want = crate::pds::avatar::fit_on_foot(
            &body,
            &HumanoidParams {
                mass: person.mass,
                jump_impulse: person.jump_impulse,
                walk_speed: person.walk_speed,
                ..lying.clone()
            },
        );
        assert!(!want.is_lying(), "the premise: the stature rule stands");
        assert_eq!(
            **p, want,
            "the owner's person still lies on the horse's collider"
        );
        assert_eq!(p.acceleration, Fp(17.5), "a tuning no body sizes moved");
        assert!(
            !crate::pds::avatar::avatar_is_dirty(live, &world.resource::<StoredAvatarRecord>().0),
            "the refit reads as unsaved work"
        );
        // As a peer reads the record it was published as.
        let mut peer: AvatarRecord =
            serde_json::from_value(serde_json::to_value(&published).expect("writes"))
                .expect("reads");
        peer.sanitize();
        let LocomotionConfig::Humanoid(seen) = &peer.locomotion else {
            panic!("a peer's person went off foot");
        };
        assert!(seen.is_lying(), "a peer's copy was refitted");
        // A body this build cannot read installs as it arrived.
        let mut unknown = body;
        unknown.archetype = symbios_avatar::Archetype::Unknown {
            type_name: String::from("network.symbios.avatar.archetype#bird"),
            fields: serde_json::Map::new(),
        };
        let mut world = World::new();
        wearing(unknown.clone()).install(&mut world.commands());
        world.flush();
        let mut want = wearing(unknown);
        want.sanitize();
        assert_eq!(
            world.resource::<LiveAvatarRecord>().0.locomotion,
            want.locomotion,
            "an unknown body's preset was refitted"
        );
    }
}
