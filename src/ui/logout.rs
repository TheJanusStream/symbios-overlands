//! Logout cleanup: despawn game entities and remove session/game resources
//! when transitioning from [`crate::state::AppState::InGame`] back to
//! [`crate::state::AppState::Login`].
//!
//! It lives under `ui` (#1297 group 2, owner decision 2026-09-10)
//! because that is what it tears down. Seventeen of the types it
//! names are `ui`'s own - the two editors, four publish tasks, the
//! gateway picker pair, the unsaved-edits guard, the reauth door -
//! and inverting that would have meant seventeen mirrors published
//! for one reader that only wants to drop them. The direction of the
//! dependency was right; the file was on the wrong side of it.
//! Nothing outside calls in but `crate::run` (the plugin) and
//! [`crate::loading`] (the on-demand run of [`cleanup_on_logout`]).
//!
//! Runs on `OnExit(AppState::InGame)`. Removing the
//! [`bevy_symbios_multiuser::prelude::SymbiosMultiuserConfig`] resource
//! tears down the existing matchbox socket on the next frame (see
//! `bevy_symbios_multiuser` docs).

use bevy::prelude::*;
use bevy::tasks::IoTaskPool;
use bevy_symbios_multiuser::auth::{AtprotoSession, logout as revoke_oauth_tokens};
use bevy_symbios_multiuser::prelude::SymbiosMultiuserConfig;
use bevy_symbios_multiuser::signaller::TokenSourceRes;

use crate::avatar::BskyProfileCache;
use crate::network::PeerAvatarCache;
use crate::oauth::OauthRefreshCtx;
use crate::pds::{AvatarRecord, InventoryRecord, RoomRecord};
use crate::protocol::OverlandsMessage;
use crate::state::{
    AppState, ChatHistory, CurrentRoomDid, LiveAvatarRecord, LiveInventoryRecord, LiveRoomRecord,
    LocalPlayer, PendingOutgoingOffers, PublishFeedback, RelayHost, RemotePeer, RoomRecordRecovery,
    StoredAvatarRecord, StoredInventoryRecord, StoredRoomRecord,
};
use crate::world_builder::RoomEntity;
use crate::world_builder::image_cache::BlobImageCache;

pub struct LogoutPlugin;

impl Plugin for LogoutPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnExit(AppState::InGame),
            (cleanup_on_logout, clear_editor_state_on_logout),
        )
        // Aborting a stuck loading screen (#849) is a real logout: the
        // session, socket config and caches were installed on Loading
        // entry and `OnExit(InGame)` is never reached. `loading` used to
        // run this teardown by `run_system_cached`, which pointed the
        // arrow from the domain into `ui` once the file moved here
        // (#1297 group 2). It watches the flag instead - which is how
        // `TerrainPlugin`'s own teardown has always reacted to it, and
        // the flag is deliberately kept alive through the aborting frame
        // for exactly this. `AbortLoading` is dropped on the
        // `OnEnter(Login)` edge the abort sets in motion, and the state
        // condition keeps this to the one frame.
        .add_systems(
            Update,
            cleanup_on_logout
                .run_if(in_state(AppState::Loading))
                .run_if(resource_exists::<crate::loading::AbortLoading>),
        );
    }
}

/// The resources one logged-in session owns, and the teardown that drops
/// them - declared **once** so the two can never disagree (#1140, finding
/// 118 of #1152).
///
/// The bug this exists to prevent: `CurrentRoomDid` was installed by
/// `ui::login::complete::install_completed_session` and had no remove site
/// anywhere in the crate, so the previous session's room DID sat in the
/// world across a logout. It was harmless only because the next login
/// happened to overwrite it - `TravelingTo` next door was not harmless at
/// all. Every entry below is a resource whose value is a claim about ONE
/// session (who is logged in, which room, what is in flight); an
/// app-lifetime resource that merely needs *resetting* is not listed here,
/// because removing it would panic the next frame that reads it - those
/// live in `cleanup_on_logout` as `insert_resource(Default)` instead.
///
/// The list generates both the teardown and the name set the drift test
/// diffs the login install set against, so adding a type here is the whole
/// change; forgetting to add one fails
/// `every_resource_login_installs_is_torn_down_at_logout`.
macro_rules! session_scoped_resources {
    ($($ty:ty),* $(,)?) => {
        /// Drop every session-scoped resource. Split out of
        /// [`cleanup_on_logout`] so the list is one declaration rather
        /// than a run of hand-written lines a new resource can miss.
        fn remove_session_scoped_resources(commands: &mut Commands) {
            $(commands.remove_resource::<$ty>();)*
        }

        /// The same list as type names, for the drift test.
        #[cfg(test)]
        fn session_scoped_resource_names() -> Vec<&'static str> {
            vec![$(std::any::type_name::<$ty>()),*]
        }
    };
}

session_scoped_resources! {
    // Identity. Removing `SymbiosMultiuserConfig` tears down the matchbox
    // socket on the next frame (see the module docs above).
    AtprotoSession,
    crate::oauth::OauthRefreshCtx,
    TokenSourceRes,
    SymbiosMultiuserConfig<OverlandsMessage>,
    RelayHost,
    // A guest's visit (#1966): the per-visit identifier its body is seeded
    // from. The next visitor is somebody else.
    crate::guest::GuestVisit,
    // Which overland this session was visiting, and the arrival pose the
    // login handed forward. `PendingSpawnPlacement` is normally consumed by
    // `player::spawn`, but a logout from the loading screen (#849) never
    // reaches it.
    CurrentRoomDid,
    crate::state::PendingSpawnPlacement,
    // In-flight portal travel (#1140). `TravelingTo` is otherwise removed
    // only inside `poll_portal_travel_tasks`, so logging out mid-fetch left
    // it pinned: every drive system early-returns while it is present, so
    // the next login started frozen under a travel overlay that never
    // cleared. The entity carrying the fetch is swept in
    // `clear_editor_state_on_logout`.
    crate::state::TravelingTo,
    crate::player::PortalCooldown,
    // A portal contact raised but not yet turned into the guard
    // (#1297 group 3). One frame wide in the normal case, but a
    // logout landing inside that frame would hand the next login a
    // request to travel to the previous user's neighbour.
    crate::player::PortalContact,
    // The three records and their stored mirrors: the previous user's
    // world, body and stash.
    LiveRoomRecord,
    StoredRoomRecord,
    LiveAvatarRecord,
    StoredAvatarRecord,
    LiveInventoryRecord,
    StoredInventoryRecord,
    // Recovery markers (#840): a fresh login must not open with the
    // previous session's "incompatible record" banner offering to reset a
    // repo it has never read.
    RoomRecordRecovery,
    crate::state::AvatarRecordRecovery,
    crate::state::InventoryRecordRecovery,
    // A failed inventory save's doubt about `stored` (#1845) is about the
    // previous session's stash.
    crate::state::InventorySaveUnsettled,
    // Defensive: the unsaved-edits guard removes itself when it proceeds,
    // but if anything else ever drives the InGame->Login edge while a
    // dialog is open, a stale guard must not greet the next login.
    crate::ui::unsaved_guard::UnsavedGuard,
    // A held same-owner room record awaiting the keep-or-take answer
    // (#1203) is a claim about this session's world.
    crate::state::OtherSessionRoom,
    // As is a save held back until its question is answered (#2068).
    crate::state::SaveQuestions,
    // A gift set aside to make room for (#1220 f288) belongs to the session
    // that received it: the sender is gone with the socket, and the next
    // login must not open holding a stranger's lantern.
    crate::state::HeldOffer,
    // The expired-session door (#1214) names a DID and the unsaved work
    // that belonged to it; a fresh login must not open under it.
    crate::ui::reauth::SessionExpired,
    // The gateway picker pair (#748): logging out while standing in a
    // gateway zone must not leave the picker (or its dismissal latch)
    // armed for the next session.
    crate::ui::gateway::GatewayPicker,
    // On the way through an opening (#2101): the next session is not.
    crate::crossing::journey::Passage,
    crate::ui::gateway::GatewayDismissed,
    // Who the browser's saved session belonged to (#1229 f10). Inserted by
    // `check_wasm_resume`, not by `install_completed_session`, so the drift
    // test cannot see it - and a stale one is not merely cosmetic: the
    // destination resolver PREFERS the resume's target over the boot
    // params, so the previous user's world would out-rank the landmark
    // link the next visitor arrived on.
    crate::ui::login::entry::ResumeIdentity,
    // The world this session compiled is despawned in `cleanup_on_logout`,
    // so the next login's loading gate must wait for a fresh compile pass -
    // and the per-unit fingerprints must not short-circuit it into skipping
    // the rebuild of a now-empty scene. Any in-flight sliced job is dropped
    // with them (its queue indexes the old record). `WorldCompileArmed`
    // re-arms the one-frame compile delay for the next Loading pass (#849).
    crate::world_builder::WorldCompiled,
    crate::world_builder::WorldCompileArmed,
    // The last compile's budget-stop report (#1211) is about a world that
    // is being despawned.
    crate::world_builder::WorldCompileTruncated,
    // Photo mode (#1972) ends when the person leaves the world: the next
    // arrival must not open behind a viewfinder with its interface hidden.
    crate::ui::photo::PhotoMode,
    // The photo in hand (#1973) - its frame, pixels and preview texture -
    // goes with it.
    crate::ui::photo::PhotoShot,
    // The play kit (#1988): the visitor's run, hunts and found tokens, what
    // the HUD reads of them, and the two counts the runtime watches - the
    // body's moves it did not make itself, and the world's rebuilds. The
    // runtime installs its three again on the next world's entry, and the
    // compile makes its count again on its next plan.
    crate::play::runtime::PlayState,
    crate::play::PlayProgress,
    crate::player::BodyRelocations,
    crate::world_builder::WorldRebuilds,
    // The run panel's held results (#1989): a finish or a completed hunt
    // shown for a few seconds must not greet the next session. The best
    // times themselves are the account's prefs, which `prefs` swaps, and
    // are deliberately not here.
    crate::play::hud::PanelHold,
    // A world's games (#2020): what they did this visit, what they hide,
    // the sounds and lines and the move they queued. The runtime installs
    // them again on the next world's entry.
    crate::play::rules::RulesState,
    crate::play::rules::HiddenPieces,
    crate::play::rules::RuleCues,
    crate::player::RuleMoveRequest,
}

/// Reset the two editor windows' cross-frame state and sweep any in-flight
/// portal fetch (#1140).
///
/// Kept out of [`cleanup_on_logout`], which already sits at Bevy's 16-param
/// ceiling - the same reason `ui::undo::clear_history_on_logout` is its own
/// system.
///
/// `AvatarEditorState` and `RoomEditorState` are app-lifetime
/// `init_resource`s, so they are *reset*, never removed. The avatar half is
/// the one that bit: a worn-prop selection made before logging out keeps
/// `holds_avatar_still()` true on the first `InGame` frame of the NEXT
/// login, which freezes the new chassis and pins the rig to
/// rest - while `sync_gizmo_selection` finds no entity carrying that rkey,
/// so there is no gizmo on screen to explain it or to click away. The
/// release path (`release_hidden_selections`) only runs under
/// `in_state(InGame)`, so nothing between the two sessions could ever have
/// cleared it. The same resource also carried the previous account's
/// wardrobe listing across the boundary, where one click on a row would
/// have made the new user wear - and republish under the old user's rkey -
/// a body from a repo they do not own.
///
/// `RoomEditorState` is reset alongside it. Its stale selection names a
/// generator in a room that no longer exists, so nothing freezes and no
/// other identity's data is exposed - but it is the same resource with the
/// same lifetime and the same absence of any other teardown, and leaving
/// exactly one of the pair behind is how the next reader concludes that
/// editor state is meant to survive a logout.
///
/// The Inventory's selection goes too (#1301). A stash item is selected by
/// NAME, and a name is a claim about one user's stash: carried across, it
/// would pre-select - and ask the item preview to stage - whatever the next
/// account happens to have under that name. The Catalogue's selection is a
/// slug in a list compiled into the binary, the same for everyone, and is
/// deliberately left alone - but a Load into my world it has parked behind
/// its confirmation (#1841) is the previous account's click, and is
/// dropped: the next account would otherwise be asked to replace its
/// world with something it never chose.
fn clear_editor_state_on_logout(
    mut commands: Commands,
    travel_tasks: Query<Entity, With<crate::player::PortalTravelTask>>,
    mut avatar_editor: ResMut<crate::ui::avatar::AvatarEditorState>,
    mut room_editor: ResMut<crate::ui::room::RoomEditorState>,
    mut inventory_browser: ResMut<crate::ui::inventory::InventoryBrowser>,
    catalogue_browser: Option<ResMut<crate::ui::catalogue::CatalogueBrowser>>,
    in_flight: SessionTasks,
) {
    *avatar_editor = crate::ui::avatar::AvatarEditorState::default();
    *room_editor = crate::ui::room::RoomEditorState::default();
    *inventory_browser = crate::ui::inventory::InventoryBrowser::default();
    if let Some(mut catalogue) = catalogue_browser {
        catalogue.cancel_pending_load();
    }
    // Neither `LocalPlayer` nor `RoomEntity`, so `cleanup_on_logout`'s
    // despawn sweep never reaches these. Dropping the `Task` is enough on
    // native; on wasm the work behind it keeps running (project memory,
    // #560-563), which is why `poll_portal_travel_tasks` also refuses a
    // result whose target does not match the pending travel.
    for entity in &travel_tasks {
        commands.entity(entity).try_despawn();
    }
    in_flight.despawn_all(&mut commands);
}

/// Every bare task entity a session can leave in flight (#1204): the four
/// PDS writes, a world loading from the Inventory (#1839), the mutuals walk
/// and the two blob fetches. None carries
/// `LocalPlayer` or `RoomEntity`, so the entity sweep in
/// [`cleanup_on_logout`] never reached them, and the publish polls run only
/// `InGame` - so a save fired just before logout sat un-polled and landed in
/// the NEXT session, pinning the previous session's record as that
/// session's stored mirror (the dirty baseline, the Revert target, and the
/// attachment delete set). The poll systems also refuse a result whose DID
/// is not the current session's, for the wasm case where a dropped task's
/// fetch keeps running.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct SessionTasks<'w, 's> {
    room_publish: Query<'w, 's, Entity, With<crate::ui::room::PublishRoomTask>>,
    room_reset: Query<'w, 's, Entity, With<crate::ui::room::ResetRoomTask>>,
    avatar_publish: Query<'w, 's, Entity, With<crate::ui::avatar::PublishAvatarTask>>,
    inventory_publish: Query<'w, 's, Entity, With<crate::ui::inventory::PublishInventoryTask>>,
    /// A world being loaded from the Inventory (#1839): it would land in
    /// the next session's world.
    world_load: Query<'w, 's, Entity, With<crate::ui::inventory::LoadWorldTask>>,
    /// A world given to this session being fetched (#1844): it would land
    /// in the next session's stash, and answer the giver in its name.
    gift_world: Query<'w, 's, Entity, With<crate::ui::inventory::GiftWorldTask>>,
    mutuals: Query<'w, 's, Entity, With<crate::social::MutualsFetchTask>>,
    blob_audio: Query<'w, 's, Entity, With<crate::world_builder::audio_resolver::BlobAudioTask>>,
    blob_image: Query<'w, 's, Entity, With<crate::world_builder::image_cache::BlobImageTask>>,
    /// A world-name lookup (#1970): it would settle in the next session's
    /// `WorldNames`, where a guest could be told a name its own check would
    /// have kept back.
    world_names: Query<'w, 's, Entity, With<crate::ui::travel::ResolvePortalNameTask>>,
    /// A photographed world's owner's label read (#1972): it would settle in
    /// the next session's `OwnerLabels`.
    owner_labels: Query<'w, 's, Entity, With<crate::ui::photo::OwnerLabelsTask>>,
    /// A photo being developed (#1973): it would land in the next
    /// session's photo mode.
    developing: Query<'w, 's, Entity, With<crate::ui::photo::DevelopTask>>,
    /// The report of a photo being written to disk (#1974): dropped with
    /// the session, since its toast would name a world left behind. The
    /// write itself is detached and finishes (#1973 L3): a Save that was
    /// clicked keeps its file.
    #[cfg(not(target_arch = "wasm32"))]
    photo_saves: Query<'w, 's, Entity, With<crate::ui::photo::PhotoSaveTask>>,
}

impl SessionTasks<'_, '_> {
    fn despawn_all(&self, commands: &mut Commands) {
        let all = self
            .room_publish
            .iter()
            .chain(self.room_reset.iter())
            .chain(self.avatar_publish.iter())
            .chain(self.inventory_publish.iter())
            .chain(self.world_load.iter())
            .chain(self.gift_world.iter())
            .chain(self.mutuals.iter())
            .chain(self.blob_audio.iter())
            .chain(self.blob_image.iter())
            .chain(self.world_names.iter())
            .chain(self.owner_labels.iter())
            .chain(self.developing.iter());
        for entity in all {
            commands.entity(entity).try_despawn();
        }
        #[cfg(not(target_arch = "wasm32"))]
        for entity in self.photo_saves.iter() {
            commands.entity(entity).try_despawn();
        }
    }
}

// Grab-bag teardown system at Bevy's 16-param ceiling: the session-scoped caches
// ride in a tuple param (their combined type trips `type_complexity`) to stay
// under it, so both lints are expected here.
//
// `pub(crate)`: besides the `OnExit(InGame)` registration above, the
// loading screen's "Back to login" abort path (#849) runs this on demand
// via `commands.run_system_cached` - aborting a stuck load is a real
// logout (session, sockets, caches), it just never reached `InGame`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn cleanup_on_logout(
    mut commands: Commands,
    players: Query<Entity, With<LocalPlayer>>,
    peers: Query<Entity, With<RemotePeer>>,
    room_entities: Query<Entity, With<RoomEntity>>,
    session: Option<Res<AtprotoSession>>,
    refresh_ctx: Option<Res<OauthRefreshCtx>>,
    mut chat: ResMut<ChatHistory>,
    // Grouped into one tuple param to stay within Bevy's 16-param system arity;
    // the per-generator and primitive caches ride along here for the same reason (#625).
    (
        mut session_log,
        mut metrics,
        time,
        mut shape_mesh,
        mut shape_material,
        mut lsystem_mesh,
        mut lsystem_material,
        mut prim_mesh,
        mut prim_material,
        mut egui_textures,
        mut portal_names,
        guest,
    ): (
        ResMut<crate::diagnostics::SessionLog>,
        ResMut<crate::diagnostics::MetricsRegistry>,
        Res<Time>,
        ResMut<crate::world_builder::ShapeMeshCache>,
        ResMut<crate::world_builder::ShapeMaterialCache>,
        ResMut<crate::world_builder::LSystemMeshCache>,
        ResMut<crate::world_builder::LSystemMaterialCache>,
        ResMut<crate::world_builder::prim_cache::PrimMeshCache>,
        ResMut<crate::world_builder::prim_cache::PrimMaterialCache>,
        // Rides in the tuple for the arity reason above; needed to release
        // egui's strong handles on the profile images (#1125).
        ResMut<bevy_egui::EguiUserTextures>,
        // Likewise (#1231 f27) - this system is at the 16-parameter
        // ceiling, and the portal-name map is one more thing to forget.
        ResMut<crate::ui::travel::WorldNames>,
        // Likewise (#1967): whether the teardown ends a guest's visit,
        // which must leave this tab's saved sign-in alone.
        Option<Res<crate::guest::GuestVisit>>,
    ),
    mut avatar_cache: ResMut<PeerAvatarCache>,
    mut bsky_cache: ResMut<BskyProfileCache>,
    mut blob_image_cache: ResMut<BlobImageCache>,
    mut pending_offers: ResMut<PendingOutgoingOffers>,
    mut baked_audio_cache: ResMut<crate::world_builder::spatial_audio::BakedAudioCache>,
    mut upstream_shape_mesh: ResMut<bevy_symbios_shape::cache::ShapeMeshCache>,
    ambient_players: Query<Entity, With<crate::loading::AmbientPlayer>>,
    mut playing_ambient: ResMut<crate::loading::PlayingAmbient>,
) {
    // Best-effort: revoke the OAuth tokens at the user's PDS (RFC 7009)
    // before we drop the session. Fire-and-forget on IoTaskPool because
    // the network round-trip mustn't block the OnExit transition or
    // delay the local-state cleanup below - local state is wiped
    // regardless of the network outcome.
    //
    // See `bevy_symbios_multiuser::auth::logout` for the refresh-then-access
    // ordering rationale and the documented best-effort semantics.
    if let (Some(session), Some(ctx)) = (session.as_deref(), refresh_ctx.as_deref()) {
        let session = session.clone();
        let client = ctx.client.clone();
        let metadata = ctx.server_metadata.clone();
        IoTaskPool::get()
            .spawn(async move {
                // `run_or` rather than a hand-rolled cfg fork (#1129): it
                // reuses the process-shared Tokio runtime on native and
                // bounds the browser fetch on wasm. Revocation is
                // best-effort by design, so a timeout is logged and the
                // local state is cleared regardless - but an unbounded
                // wait would leave this detached task alive for the rest
                // of the page's life.
                let fut = revoke_oauth_tokens(&session, &client, &metadata);
                if let Err(e) = crate::basis::http::run_or(
                    fut,
                    Err(bevy_symbios_multiuser::error::SymbiosError::AuthFailed(
                        crate::basis::http::timed_out("token revocation"),
                    )),
                )
                .await
                {
                    warn!("OAuth token revocation failed; clearing local state anyway: {e}");
                }
            })
            .detach();
    }

    // Despawn game-world entities (recursive by default in Bevy 0.18).
    //
    // `try_despawn` swallows the `EntityMutableFetchError` that fires
    // when an entity has already been despawned this frame - which can
    // happen when a parent's recursive despawn reaches a child before
    // the child's own queue entry runs, or when a deferred closure
    // queued by a gameplay system (e.g. `commands.queue(...)` in the
    // avatar paint pipeline) lands in the same apply pass. The warnings
    // are harmless but noisy; using `try_despawn` keeps the log clean
    // without masking genuine lifecycle bugs elsewhere.
    for e in &players {
        commands.entity(e).try_despawn();
    }
    for e in &peers {
        commands.entity(e).try_despawn();
    }
    // Also drop every world-compiler output (L-systems, scatter props,
    // water volumes). `terrain.rs` despawns the heightfield on its own
    // `OnExit(InGame)` hook, but the world builder does not - without
    // this loop, trees and shapes from the previous room would sit
    // orphaned in the ECS until the next room loaded.
    for e in &room_entities {
        commands.entity(e).try_despawn();
    }
    // The ambient bed plays on its own `AmbientPlayer` entity, which is not
    // a `RoomEntity` / player / peer, so nothing above reaches it. Without
    // this it would keep looping after logout and - because the next
    // login's `spawn` path can't see a survivor it didn't track - leave two
    // overlapping loops playing. Despawn it and forget the handle.
    for e in &ambient_players {
        commands.entity(e).try_despawn();
    }
    playing_ambient.clear();

    // Every resource that belongs to the departing session, in one
    // declaration shared with the login-install drift test - see
    // [`session_scoped_resources`]. Hand-written runs of `remove_resource`
    // are what let `CurrentRoomDid` and `TravelingTo` survive a logout
    // (#1140).
    remove_session_scoped_resources(&mut commands);
    commands.insert_resource(crate::world_builder::compile::CompiledWorld::default());
    commands.insert_resource(crate::world_builder::compile::CompileJob::default());
    // The photographed owners' labels (#1972), forgotten with the session
    // that read them, as `WorldNames` is.
    commands.insert_resource(crate::guest::OwnerLabels::default());

    // Reset (don't remove - these are app-lifetime `init_resource`s, so
    // a missing one would panic the next editor frame) every per-record
    // publish-status line back to `Idle`, so re-logging in as a
    // different user never shows the previous session's stale
    // "✓ Saved (Ns ago)".
    commands.insert_resource(PublishFeedback::<RoomRecord>::default());
    // UiPanels is deliberately NOT reset here (#820): panel layout is a
    // preference persisted by `crate::prefs`, per account since #1407, so
    // logging back in reopens the same windows - and the dismissed
    // first-run Controls hint stays dismissed instead of greeting the
    // user every session. `prefs::follow_session_prefs` swaps it, with
    // the rest of the account's settings, on the first frame without a
    // session.
    commands.insert_resource(PublishFeedback::<AvatarRecord>::default());
    commands.insert_resource(PublishFeedback::<InventoryRecord>::default());
    // Toasts are session-scoped feedback: a "Copied: …" from the old
    // session must not greet the next login's first InGame frames.
    commands.insert_resource(crate::notify::Toasts::default());
    // What was rolled in the window for new worlds (#2119), a world being
    // made and the way back from one: all of the session's own world.
    commands.insert_resource(crate::ui::new_world::NewWorld::default());
    // And what was rolled in the window for new avatars (#2121).
    commands.insert_resource(crate::ui::new_avatar::NewAvatar::default());
    // The page open in the travel journal (#2175), and the photos unpacked for
    // it. The journal itself goes with its account (`journal::keep`).
    commands.insert_resource(crate::ui::journal::JournalView::default());
    // Grammar compile statuses (#829) describe the OLD session's world;
    // the next login's arrival compile rewrites its own set.
    commands.insert_resource(crate::world_builder::grammar_diag::GrammarDiagnostics::default());
    // The gateway picker's mutuals cache (#1204): a public follow graph
    // keyed by room owner, so nothing identity-scoped crosses the boundary
    // - but its slots age against `Time::elapsed`, which does not reset,
    // so a `Failed` slot from the old session suppressed the new user's
    // first retry and a `Ready` one showed a list no fetch had run for.
    commands.insert_resource(crate::social::MutualsCache::default());
    // Who has a world (#2074) ages by the same clock.
    commands.insert_resource(crate::ui::gateway_worlds::KnownWorlds::default());
    // The signed-in owner's mute list (#1223 f292) is NOT reset here any
    // more (#1407). `prefs::follow_session_prefs` saves it to the departing
    // account on the first frame without a session and only then empties
    // it; a reset here ran first, and would have saved an empty list under
    // the account that was leaving. Until the next sign-in installs its
    // own, nothing on a shared machine is muted by somebody else's list.
    // The blob-audio cache (#1204): content-keyed like the baked-audio
    // cache cleared below, and for the same reason - its retained
    // `AudioSource` buffers are memory the next session would inherit.
    // Re-inserted rather than cleared because this system is at Bevy's
    // parameter ceiling.
    commands.insert_resource(crate::world_builder::audio_resolver::BlobAudioCache::default());

    // Drop the persisted session blob so the next page load lands back
    // on the login screen instead of silently restoring the stale
    // identity. WASM-only: native sessions aren't persisted today.
    //
    // Not at the end of a guest's visit (#1967). A guest signed nobody in,
    // but this tab can still name an account: a resume that timed out keeps
    // the blob and the tab's pointer on purpose, for its Retry. Forgetting
    // "this tab's" session then deletes that account's saved sign-in from
    // the shared store, for every tab.
    if forgets_this_tabs_sign_in(guest.as_deref()) {
        #[cfg(target_arch = "wasm32")]
        crate::oauth::wasm::clear_persisted();
    }

    // Reset in-memory buffers so the next session starts fresh. Whole
    // resource, not just `messages`: `unread` drove the toolbar badge into
    // the next login, and since #1140 the half-typed input line lives here
    // too - a draft is one keystroke from being sent under a new identity.
    *chat = ChatHistory::default();
    // Roll the diagnostic stream into a fresh segment: flush the departing
    // session to disk, then clear the in-memory tail so the next user's HUD
    // starts blank. The on-disk NDJSON file keeps the full history (the segment
    // boundary is marked in it), so no post-mortem data is lost while the GUI
    // shows nothing cross-session.
    session_log.reset_segment(time.elapsed_secs_f64(), "logout");
    session_log.flush();
    // Wipe the metrics registry too, so one session's counters/gauges/histograms
    // never bleed into the next login (parallels the session-log reset above).
    metrics.clear();
    // Drop the peer avatar cache so a new login can't see the previous
    // user's peers; the cache lives by DID, so a stale entry would install
    // a stranger's vessel the moment a new session's peer Identity claim
    // happened to match a DID from the old room.
    avatar_cache.clear();
    // Likewise for the bsky profile material cache - if the previous user
    // lingered on a peer's pfp we don't want to render it on someone else
    // after a DID collision.
    // Releasing egui's strong handles is what actually frees the profile
    // images (#1125): `add_image` was given `EguiTextureHandle::Strong`, so
    // clearing the map alone left every icon this session ever decoded
    // resident for the life of the page.
    for evicted in bsky_cache.clear() {
        egui_textures.remove_image(&evicted.image);
    }
    // Same argument for the portal-name map (#1231 f27): DID-keyed answers
    // this account's session went and asked for, on rooms the next account
    // may never see. Cleared rather than removed - it is `init_resource`d,
    // so the systems that read it run with it present from app build.
    portal_names.clear();
    // The shared blob image cache holds `Handle<Image>` keyed by source
    // (URL / atproto blob / DID-pfp) across compile passes for both Sign
    // generators and Portal top-face pfps; same DID-collision argument
    // applies, and any pending tasks that complete after logout would
    // otherwise paint the previous session's image into a fresh
    // generator pointing at the same source.
    blob_image_cache.clear();
    // Pending outgoing offers are session-scoped - a new login must not
    // inherit the previous user's outstanding gifts (different DID, the
    // recipient could never authenticate a response back into the map).
    pending_offers.by_id.clear();
    pending_offers.next_id = 0;
    // Baked-audio buffers are content-keyed (not session-keyed), but
    // dropping them on logout releases the pinned AudioSource bytes and
    // any in-flight Pending waiter lists that point at entities the
    // teardown above just despawned.
    baked_audio_cache.clear();

    // The upstream shape-mesh cache is keyed by float-exact terminal footprint
    // and never evicts, so an editing session's slider drags pin a growing set
    // of `Handle<Mesh>` that otherwise survives logout into the next session.
    // Drop them here (the full-rebuild GC bounds it within a session; this
    // bounds it across login cycles). See `world_builder::compile`.
    upstream_shape_mesh.clear();

    // The four per-generator geometry/material caches (Shape + L-system) are
    // bounded within a session by the full-rebuild GC, but nothing else clears
    // them at logout - so the last room's `Handle<Mesh>` / `Handle<StandardMaterial>`
    // survive into the next login. Drop them here (#625).
    shape_mesh.clear();
    shape_material.clear();
    lsystem_mesh.clear();
    lsystem_material.clear();
    // The content-addressed primitive caches (#918) have no generator ref to
    // GC against, so within a session they are bounded only by capacity -
    // making them the same retention hazard, and clearing them here the same
    // fix (#625).
    prim_mesh.clear();
    prim_material.clear();

    // The procedural `TextureCache` (FIFO-64, ~192 MiB worst case) is content-
    // keyed and deliberately survives room *changes*, but nothing clears it at
    // logout - its retained `Handle<Image>`s are the dominant texture memory the
    // next session would inherit. Re-insert a fresh one to release them (#625).
    commands.insert_resource(crate::world_builder::fresh_texture_cache());
}

/// Whether a teardown forgets this tab's saved sign-in (#1967): every one
/// does, except the end of a guest's visit, which signed nobody in. Pure, so
/// the rule is tested natively; the forgetting itself runs only on the web.
fn forgets_this_tabs_sign_in(guest: Option<&crate::guest::GuestVisit>) -> bool {
    guest.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::ecs::world::CommandQueue;

    /// Apply `f` against a scratch world through a real `Commands`, so the
    /// tests exercise the same deferred path the systems do.
    fn with_commands(world: &mut World, f: impl FnOnce(&mut Commands)) {
        let mut queue = CommandQueue::default();
        let mut commands = Commands::new(&mut queue, world);
        f(&mut commands);
        queue.apply(world);
    }

    fn resource_names(world: &World) -> Vec<String> {
        world
            .iter_resources()
            .map(|(_, info, _)| info.name().to_string())
            .collect()
    }

    /// A minimal but real [`crate::ui::login::CompletedSession`]. Nothing
    /// here talks to the network - the point is only that
    /// `install_completed_session` runs its full body and inserts exactly
    /// the resources it inserts in production.
    fn completed_session() -> crate::ui::login::CompletedSession {
        use proto_blue_oauth::types::TokenSet;
        use proto_blue_oauth::{DpopKey, DpopNonceCache, OAuthSession};

        let token_set = TokenSet {
            issuer: "https://example.invalid".into(),
            sub: "did:plc:alice".into(),
            scope: "atproto".into(),
            access_token: "access".into(),
            refresh_token: Some("refresh".into()),
            token_type: "DPoP".into(),
            expires_at: Some("2099-01-01T00:00:00Z".into()),
            aud: None,
        };
        let session = std::sync::Arc::new(OAuthSession::with_fetch_handler(
            token_set,
            DpopKey::generate().expect("dpop keygen"),
            DpopNonceCache::new(),
            std::sync::Arc::new(crate::oauth::capped_fetch::CappedFetcher::new()),
        ));
        // Deserialised rather than hand-built: `OAuthServerMetadata` has no
        // `Default` and its optional half is irrelevant here.
        let server_metadata = serde_json::from_str(
            r#"{"issuer":"https://example.invalid",
                "authorization_endpoint":"https://example.invalid/authorize",
                "token_endpoint":"https://example.invalid/token"}"#,
        )
        .expect("server metadata");

        crate::ui::login::CompletedSession {
            session: AtprotoSession {
                did: "did:plc:alice".into(),
                handle: "alice.test".into(),
                pds_url: "https://example.invalid".into(),
                session,
            },
            refresh_ctx: OauthRefreshCtx {
                client: crate::oauth::OauthClientRes::default().0,
                server_metadata,
                rotation_sink: None,
            },
            service_token: "service-token".into(),
            room_did: "did:plc:bob".into(),
            spawn_pos: Some(crate::boot_params::TargetPos {
                x: 1.0,
                y: None,
                z: 2.0,
            }),
            spawn_yaw_deg: Some(90.0),
        }
    }

    /// The guard for the `CurrentRoomDid` class of leak (#1140): a login
    /// installs a resource, nobody ever removes it, and it sits in the
    /// world across the logout into the next user's session. Diffing the
    /// two sets means the omission fails here rather than surfacing as
    /// "the game is broken" three sessions later.
    ///
    /// It fails against the pre-#1140 teardown: `CurrentRoomDid` and
    /// `PendingSpawnPlacement` were installed at `complete.rs:73`/`:88` and
    /// had zero remove sites in the crate.
    #[test]
    fn every_resource_login_installs_is_torn_down_at_logout() {
        let mut world = World::new();
        // `World::new()` seeds its own bookkeeping resources (Bevy's
        // `DefaultQueryFilters`, for one), so the install set is the
        // difference, not the whole world.
        let before: Vec<String> = resource_names(&world);

        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_completed_session(
                commands,
                &mut next_state,
                completed_session(),
                Some(&RelayHost("relay.test".into())),
            );
        });

        let installed: Vec<String> = resource_names(&world)
            .into_iter()
            .filter(|name| !before.contains(name))
            .collect();
        assert!(
            !installed.is_empty(),
            "the install path inserted nothing - the test is measuring the wrong thing"
        );

        let torn_down = session_scoped_resource_names();
        for name in installed {
            if outlives_a_session(&name).is_some() {
                continue;
            }
            assert!(
                torn_down.contains(&name.as_str()),
                "login installs {name} but logout never removes it; add it to \
                 `session_scoped_resources!`, or to `OUTLIVES_A_SESSION` with the \
                 reason it is a fact about the process rather than the session"
            );
        }
    }

    /// What the guest installer adds to an empty world, by type name.
    fn guest_install_set() -> Vec<String> {
        let mut world = World::new();
        let before: Vec<String> = resource_names(&world);
        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_guest_visit(
                commands,
                &mut next_state,
                "did:plc:bob".into(),
                Some(crate::boot_params::TargetPos {
                    x: 1.0,
                    y: None,
                    z: 2.0,
                }),
                Some(90.0),
            );
        });
        assert!(
            matches!(next_state, NextState::Pending(AppState::Loading)),
            "the guest installer did not move on to Loading"
        );
        resource_names(&world)
            .into_iter()
            .filter(|name| !before.contains(name))
            .collect()
    }

    /// The guest's twin of the drift test above (#1966): every resource a
    /// visit installs is torn down when it ends, through the same list a
    /// signed-in session's teardown is generated from. It fails with
    /// `GuestVisit` left out of `session_scoped_resources!`.
    #[test]
    fn every_resource_the_guest_installer_installs_is_torn_down() {
        let installed = guest_install_set();
        assert!(
            installed
                .iter()
                .any(|name| name == std::any::type_name::<crate::guest::GuestVisit>()),
            "the guest installer did not install the visit - the test is measuring the wrong thing"
        );
        let torn_down = session_scoped_resource_names();
        for name in installed {
            if outlives_a_session(&name).is_some() {
                continue;
            }
            assert!(
                torn_down.contains(&name.as_str()),
                "the guest installer installs {name} but logout never removes it; add it to \
                 `session_scoped_resources!`, or to `OUTLIVES_A_SESSION` with the \
                 reason it is a fact about the process rather than the session"
            );
        }
    }

    /// A guest holds no identity and no relay (#1966): the installer inserts
    /// none of the five resources a signed-in session's identity and socket
    /// are made of, so no save path has a session to write with and the
    /// relay has no config to open a socket from. It inserts exactly the
    /// visit and the arrival - the closed list is what makes the absence a
    /// claim rather than an accident of what was checked.
    #[test]
    fn the_guest_installer_installs_no_identity_and_no_relay() {
        let installed = guest_install_set();
        for absent in [
            std::any::type_name::<AtprotoSession>(),
            std::any::type_name::<OauthRefreshCtx>(),
            std::any::type_name::<TokenSourceRes>(),
            std::any::type_name::<SymbiosMultiuserConfig<OverlandsMessage>>(),
            std::any::type_name::<RelayHost>(),
        ] {
            assert!(
                !installed.iter().any(|name| name == absent),
                "the guest installer installed {absent}"
            );
        }
        let mut installed = installed;
        installed.sort();
        let mut want = vec![
            std::any::type_name::<crate::guest::GuestVisit>().to_string(),
            std::any::type_name::<crate::boot_params::BootEntrySpent>().to_string(),
            std::any::type_name::<CurrentRoomDid>().to_string(),
            std::any::type_name::<crate::state::PendingSpawnPlacement>().to_string(),
        ];
        want.sort();
        assert_eq!(installed, want, "the guest installer's set moved");
    }

    /// A visit answers nothing about the account a tab was offered (#1966),
    /// unlike a sign-in: "Continue as @alice" still stands under the guest
    /// view, where signing in still wants it.
    #[test]
    fn a_guest_visit_leaves_the_offer_the_tab_was_shown() {
        let mut world = World::new();
        world.insert_resource(crate::ui::login::OfferedSession {
            did: "did:plc:alice".into(),
            handle: "alice.test".into(),
        });
        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_guest_visit(
                commands,
                &mut next_state,
                "did:plc:bob".into(),
                None,
                None,
            );
        });
        assert!(
            world.contains_resource::<crate::ui::login::OfferedSession>(),
            "a guest visit dropped the offer"
        );
    }

    /// Signing in ends a guest visit (#1966). While `GuestVisit` stands the
    /// loading gate installs the guest's seeded body and empty stash instead
    /// of fetching the account's, so a visit left under a session would greet
    /// the account with a stranger's body - and Save would publish it.
    #[test]
    fn signing_in_ends_a_guest_visit() {
        let mut world = World::new();
        world.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(1)));
        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_completed_session(
                commands,
                &mut next_state,
                completed_session(),
                Some(&RelayHost("relay.test".into())),
            );
        });
        assert!(
            !world.contains_resource::<crate::guest::GuestVisit>(),
            "the guest visit outlived the sign-in"
        );
    }

    /// **An arrival takes a guest's remembered sign-in spot off** (#1971).
    /// The guest chip's sign-in leaves [`GuestSignIn`](crate::guest::GuestSignIn)
    /// for the card; once a sign-in has arrived - fresh, or "Continue as" -
    /// or a new visit was chosen, a later Log out must not reopen the card
    /// on that old spot. Both installers take it off (through their shared
    /// arrival), and it fails with that removal taken out.
    #[test]
    fn both_installers_take_a_guests_sign_in_spot_off() {
        let spot = || crate::guest::GuestSignIn::at("did:plc:host", None);
        let mut world = World::new();
        world.insert_resource(spot());
        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_completed_session(
                commands,
                &mut next_state,
                completed_session(),
                Some(&RelayHost("relay.test".into())),
            );
        });
        assert!(
            !world.contains_resource::<crate::guest::GuestSignIn>(),
            "the remembered spot outlived the sign-in"
        );

        let mut world = World::new();
        world.insert_resource(spot());
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_guest_visit(
                commands,
                &mut next_state,
                "did:plc:bob".into(),
                None,
                None,
            );
        });
        assert!(
            !world.contains_resource::<crate::guest::GuestSignIn>(),
            "the remembered spot outlived a new visit"
        );
    }

    /// **A signed-in arrival hands a guest's visit bests on before it takes
    /// the spot off** (#1994): the prefs layer finds them as
    /// [`CarriedBests`](crate::prefs::CarriedBests). A new visit hands
    /// nothing on: a guest's times last the visit.
    #[test]
    fn a_signed_in_arrival_hands_the_visits_bests_on() {
        let spot = || {
            let mut spot = crate::guest::GuestSignIn::at("did:plc:host", None);
            spot.best_times.record(
                crate::play::best::Board::Course,
                "did:plc:host",
                "Dune Loop",
                83_412,
            );
            spot
        };
        let mut world = World::new();
        world.insert_resource(spot());
        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_completed_session(
                commands,
                &mut next_state,
                completed_session(),
                Some(&RelayHost("relay.test".into())),
            );
        });
        assert!(!world.contains_resource::<crate::guest::GuestSignIn>());
        assert_eq!(
            world.get_resource::<crate::prefs::CarriedBests>(),
            Some(&crate::prefs::CarriedBests {
                bests: spot().best_times,
                to: "did:plc:alice".into(),
            }),
            "carried to the account that arrived"
        );

        // A new visit hands nothing on, and drops what an earlier one left
        // (critic L5).
        let mut world = World::new();
        world.insert_resource(spot());
        world.insert_resource(crate::prefs::CarriedBests {
            bests: spot().best_times,
            to: "did:plc:alice".into(),
        });
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_guest_visit(
                commands,
                &mut next_state,
                "did:plc:bob".into(),
                None,
                None,
            );
        });
        assert!(!world.contains_resource::<crate::prefs::CarriedBests>());
    }

    /// **A guest's sign-in spot outlives the end of the visit** (#1971). The
    /// guest chip leaves it and then ends the visit along Leave's path, so
    /// `cleanup_on_logout`'s teardown at `OnExit(InGame)` runs between the
    /// click and the card that reads it: listing it in
    /// `session_scoped_resources!` would empty the card. Neither installer's
    /// drift test sees it (neither installs it), so this one holds the line.
    #[test]
    fn a_guests_sign_in_outlives_the_end_of_the_visit() {
        let name = std::any::type_name::<crate::guest::GuestSignIn>();
        assert!(
            !session_scoped_resource_names().contains(&name),
            "{name} is torn down at the end of the visit, before the card reads it"
        );
        let mut world = World::new();
        world.insert_resource(crate::guest::GuestSignIn::at("did:plc:host", None));
        with_commands(&mut world, remove_session_scoped_resources);
        assert!(world.contains_resource::<crate::guest::GuestSignIn>());
    }

    /// **Only the listed sites add or remove a guest's sign-in spot**
    /// (#1971, #1979). Every non-test line under `src/` that names
    /// `GuestSignIn` beside a resource write - `insert_resource`,
    /// `init_resource`, `remove_resource`, `take`, `resource_mut`,
    /// `get_resource_mut` - is one of five, each in the function it belongs
    /// to: the guest chip puts it in, and so does the web boot from the tab's
    /// kept copy; the installers' shared arrival, the guard's declined leave
    /// and a "Continue as" whose field names another world take it off. So a
    /// sign-in that fails or is cancelled - at the form, during the
    /// exchange, on the native loopback, or a resume that fails - leaves it,
    /// and the card stays filled in for the next try. A line that breaks
    /// after its opening parenthesis or turbofish is read with the next.
    ///
    /// The tab's kept copy (#1979) is held to the same sites: every call of
    /// a `*sign_in_spot*` function outside `guest.rs` is listed too - the
    /// chip's write beside its insert, a forget beside each of the three
    /// removals, the boot's read beside its insert - plus one with no
    /// resource beside it, a link opened in the tab forgetting the copy
    /// before the boot reads it (`boot_params::boot_from_query`).
    #[test]
    fn only_the_listed_sites_add_or_remove_a_guests_sign_in_spot() {
        use crate::ui::fonts::glyph_coverage_tests::{
            code_only, non_test_source, rust_sources_under,
        };
        const VERBS: &[&str] = &[
            "insert_resource",
            "init_resource",
            "remove_resource",
            "resource_mut",
            "get_resource_mut",
            ".take(",
            "take::<",
        ];
        const LISTED: &[(&str, &str, &str)] = &[
            (
                "src/ui/toolbar.rs",
                "fn leave_to_sign_in(",
                "commands.insert_resource::<crate::guest::GuestSignIn>(sign_in);",
            ),
            (
                "src/ui/login/complete.rs",
                "fn install_arrival(",
                "commands.remove_resource::<crate::guest::GuestSignIn>();",
            ),
            (
                "src/ui/unsaved_guard.rs",
                "fn close(",
                "commands.remove_resource::<crate::guest::GuestSignIn>();",
            ),
            (
                "src/ui/login/mod.rs",
                "pub fn login_ui(",
                "commands.remove_resource::<crate::guest::GuestSignIn>();",
            ),
            (
                "src/lib.rs",
                "pub fn build_client_app(",
                "app.insert_resource::<guest::GuestSignIn>(sign_in);",
            ),
            // The tab's kept copy (#1979), beside each of the above.
            (
                "src/ui/toolbar.rs",
                "fn leave_to_sign_in(",
                "crate::guest::store_sign_in_spot(&sign_in);",
            ),
            (
                "src/ui/login/complete.rs",
                "fn install_arrival(",
                "crate::guest::forget_sign_in_spot();",
            ),
            (
                "src/ui/unsaved_guard.rs",
                "fn close(",
                "crate::guest::forget_sign_in_spot();",
            ),
            (
                "src/ui/login/mod.rs",
                "pub fn login_ui(",
                "crate::guest::forget_sign_in_spot();",
            ),
            (
                "src/lib.rs",
                "pub fn build_client_app(",
                "if let Some(sign_in) = guest::sign_in_spot_on_boot() {",
            ),
            (
                "src/boot_params.rs",
                "pub fn boot_from_query(",
                "crate::guest::remove_sign_in_spot(tab);",
            ),
        ];
        let root = env!("CARGO_MANIFEST_DIR");
        let mut found: Vec<(String, String, String)> = Vec::new();
        for path in rust_sources_under("src") {
            let source = std::fs::read_to_string(&path).expect("source readable");
            let code = code_only(&non_test_source(&source));
            let rel = path
                .strip_prefix(root)
                .expect("under the crate")
                .display()
                .to_string();
            let lines: Vec<&str> = code.lines().collect();
            let mut enclosing = String::new();
            // `non_test_source` cannot blank a test module holding a raw
            // string (`code_only` does not lex them - this file's own
            // `completed_session` is one), so a `#[test]` function is
            // skipped by its attribute as well.
            let mut in_test = false;
            let mut previous = "";
            for (i, line) in lines.iter().enumerate() {
                let trimmed = line.trim();
                if let Some(at) = trimmed.find("fn ")
                    && trimmed[..at].split_whitespace().all(|w| {
                        matches!(w, "pub" | "pub(crate)" | "pub(super)" | "async" | "const")
                    })
                {
                    // The parenthesis after the name, not `pub(crate)`'s.
                    let open = trimmed[at..]
                        .find('(')
                        .map_or(trimmed.len() - 1, |offset| at + offset);
                    enclosing = trimmed[..=open].to_string();
                    in_test = previous == "#[test]";
                }
                if !trimmed.is_empty() {
                    previous = trimmed;
                }
                if in_test {
                    continue;
                }
                // A call of the kept copy's functions, outside the module
                // that defines them (#1979).
                let defines = trimmed.starts_with("pub fn ") || trimmed.starts_with("fn ");
                if rel != "src/guest.rs" && !defines && trimmed.contains("sign_in_spot") {
                    found.push((rel.clone(), enclosing.clone(), trimmed.to_string()));
                    continue;
                }
                if !VERBS.iter().any(|verb| trimmed.contains(verb)) {
                    continue;
                }
                let mut statement = trimmed.to_string();
                if (trimmed.ends_with('(') || trimmed.ends_with("::<"))
                    && let Some(next) = lines.get(i + 1)
                {
                    statement.push_str(next.trim());
                }
                if statement.contains("GuestSignIn") {
                    found.push((rel.clone(), enclosing.clone(), statement));
                }
            }
        }
        for site in &found {
            assert!(
                LISTED.iter().any(|(file, func, line)| site.0 == *file
                    && site.1 == *func
                    && site.2 == *line),
                "an unlisted write of the guest's sign-in spot: {site:?}"
            );
        }
        for (file, func, line) in LISTED {
            assert!(
                found
                    .iter()
                    .any(|site| site.0 == *file && site.1 == *func && site.2 == *line),
                "a listed site is gone or moved: {file} {func} {line}"
            );
        }
        assert_eq!(found.len(), LISTED.len(), "{found:#?}");
    }

    /// A visit leaves nothing of an account standing (#1966). A sign-in that
    /// failed or was cancelled on the form, or a web resume whose refresh
    /// token had expired, leaves a `RelayHost` behind - here the whole
    /// identity and relay set, the worst case - and a portal hop would build
    /// a relay config from it. The installer clears all five; it fails with
    /// any of its removals taken out.
    #[test]
    fn a_visit_clears_the_identity_and_relay_an_earlier_attempt_left() {
        let mut world = World::new();
        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_completed_session(
                commands,
                &mut next_state,
                completed_session(),
                Some(&RelayHost("relay.test".into())),
            );
        });
        world.insert_resource(RelayHost("relay.test".into()));
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_guest_visit(
                commands,
                &mut next_state,
                "did:plc:bob".into(),
                None,
                None,
            );
        });
        assert!(world.contains_resource::<crate::guest::GuestVisit>());
        assert!(!world.contains_resource::<AtprotoSession>(), "a session");
        assert!(
            !world.contains_resource::<OauthRefreshCtx>(),
            "a refresh ctx"
        );
        assert!(
            !world.contains_resource::<TokenSourceRes>(),
            "a token source"
        );
        assert!(
            !world.contains_resource::<SymbiosMultiuserConfig<OverlandsMessage>>(),
            "a relay config"
        );
        assert!(!world.contains_resource::<RelayHost>(), "a relay host");
    }

    /// The end of a guest's visit keeps this tab's saved sign-in (#1967),
    /// and every other teardown forgets it, as before.
    #[test]
    fn the_end_of_a_visit_keeps_this_tabs_saved_sign_in() {
        assert!(forgets_this_tabs_sign_in(None), "a sign-out forgets it");
        let visit = crate::guest::GuestVisit::new(crate::guest::guest_did(1));
        assert!(!forgets_this_tabs_sign_in(Some(&visit)), "a visit keeps it");
    }

    /// The web's forgetting sits behind that rule (#1967). No test runs on
    /// wasm, so the source is the witness: the teardown's one call to
    /// `clear_persisted` is inside the block the rule opens.
    #[test]
    fn the_teardown_forgets_the_tabs_sign_in_only_through_the_rule() {
        let source = include_str!("logout.rs");
        let production = &source[..source
            .find("\n#[cfg(test)]\nmod tests")
            .expect("the test module")];
        let call = "crate::oauth::wasm::clear_persisted();";
        assert_eq!(production.matches(call).count(), 1, "one forgetting");
        let at = production.find(call).expect("the call");
        let guard = production[..at]
            .rfind("if forgets_this_tabs_sign_in(guest.as_deref()) {")
            .expect("the rule guards the forgetting");
        assert!(
            !production[guard..at].contains('}'),
            "the call sits inside the rule's block"
        );
    }

    /// A sign-in that succeeds takes whatever the form last said off it - an
    /// interrupted sign-in's notice above all (#1719), which is set on a load
    /// that may still resume an older session, or be offered one, and would
    /// otherwise wait on the form for the next Log out. It clears in place:
    /// a world without the resource gains none, which the teardown diff above
    /// relies on.
    #[test]
    fn a_sign_in_that_succeeds_takes_the_last_error_off_the_form() {
        use crate::ui::login::LoginError;

        let install = |world: &mut World| {
            let mut next_state = NextState::<AppState>::default();
            with_commands(world, |commands| {
                crate::ui::login::complete::install_completed_session(
                    commands,
                    &mut next_state,
                    completed_session(),
                    Some(&RelayHost("relay.test".into())),
                );
            });
        };

        let mut world = World::new();
        world.insert_resource(LoginError(Some(
            crate::oauth::GRAPHICS_FAILED_NOTICE.to_string(),
        )));
        install(&mut world);
        assert_eq!(
            world.resource::<LoginError>().0,
            None,
            "the notice outlived the sign-in"
        );

        let mut bare = World::new();
        install(&mut bare);
        assert!(
            bare.get_resource::<LoginError>().is_none(),
            "the install inserted a LoginError the world did not have"
        );
    }

    /// The deliberate exceptions: resources the login path installs whose
    /// value is a claim about this PROCESS, not about who is logged in, so
    /// tearing them down at logout would be the bug rather than the fix.
    ///
    /// Kept beside the drift test rather than in `session_scoped_resources!`
    /// because that macro's whole job is to generate a teardown, and these
    /// must not have one. Each entry carries its reason; an unexplained
    /// entry here is a hole in the check the test exists to be.
    const OUTLIVES_A_SESSION: &[(&str, &str)] = &[(
        "symbios_overlands::boot_params::BootEntrySpent",
        "#1230 f19. The marker says the URL/CLI destination this process was \
         started with has already carried somebody into a world. Logout is one \
         of the exact two doors that re-enter AppState::Login - the other is \
         the loading screen's abort - and clearing it there would re-arm the \
         auto-submit those doors exist to escape, which is the whole defect.",
    )];

    fn outlives_a_session(name: &str) -> Option<&'static str> {
        OUTLIVES_A_SESSION
            .iter()
            .find(|(candidate, _)| *candidate == name)
            .map(|(_, reason)| *reason)
    }

    /// The exception list must name real types. A rename that silently
    /// turned an entry into dead text would re-open the hole it documents.
    #[test]
    fn every_documented_exception_is_a_resource_login_actually_installs() {
        let mut world = World::new();
        let before: Vec<String> = resource_names(&world);
        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_completed_session(
                commands,
                &mut next_state,
                completed_session(),
                Some(&RelayHost("relay.test".into())),
            );
        });
        let installed: Vec<String> = resource_names(&world)
            .into_iter()
            .filter(|name| !before.contains(name))
            .collect();
        for (name, reason) in OUTLIVES_A_SESSION {
            assert!(
                installed.iter().any(|installed| installed == name),
                "{name} is listed as outliving a session but login does not \
                 install it - stale exception"
            );
            assert!(!reason.is_empty(), "{name} has no recorded reason");
        }
    }

    /// #1204 (finding 194). Sequence: press Save, then log out while the
    /// spinner is up ("Discard & log out" or "Cancel (save continues)").
    /// The publish task entity was on no sweep list and its poll runs only
    /// `InGame`, so it sat until the next login and then wrote
    /// `stored = published` into the NEW session - a stranger's record as
    /// the dirty baseline, the Revert target and the attachment delete
    /// set. Every in-flight task a session can leave behind is swept.
    #[test]
    fn logging_out_mid_save_leaves_no_task_behind() {
        let mut world = World::new();
        world.insert_resource(crate::ui::avatar::AvatarEditorState::default());
        world.insert_resource(crate::ui::room::RoomEditorState::default());
        world.insert_resource(crate::ui::inventory::InventoryBrowser::default());
        let pool = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let pending = || pool.spawn(std::future::pending());
        world.spawn(crate::ui::room::PublishRoomTask {
            task: pending(),
            did: "did:plc:alice".into(),
            spawned_at: 0.0,
            record_bytes: None,
            published: crate::worlds::build_room_for_did("did:plc:alice"),
        });
        world.spawn(crate::ui::room::ResetRoomTask {
            task: pending(),
            did: "did:plc:alice".into(),
            spawned_at: 0.0,
            record_bytes: None,
            published: crate::worlds::build_room_for_did("did:plc:alice"),
        });
        world.spawn(crate::ui::avatar::PublishAvatarTask {
            task: pool.spawn(std::future::pending()),
            did: "did:plc:alice".into(),
            spawned_at: 0.0,
            record_bytes: None,
            published: crate::vehicles::avatar_for_did("did:plc:alice"),
            written_body: None,
            attempt: Vec::new(),
        });
        world.spawn(crate::ui::inventory::PublishInventoryTask {
            task: pool.spawn(std::future::pending()),
            did: "did:plc:alice".into(),
            spawned_at: 0.0,
            record_bytes: None,
            published: InventoryRecord::default(),
            bound: crate::pds::inventory::SaveBound(0),
        });
        world.spawn(crate::world_builder::audio_resolver::BlobAudioTask {
            key: crate::world_builder::audio_resolver::AudioReferenceKey::Url(
                "https://example.invalid/a.ogg".into(),
            ),
            task: pool.spawn(std::future::pending::<
                crate::world_builder::blob_fetch::FetchedBytes,
            >()),
            previous: None,
        });
        // A world-name lookup (#1970): settling in the next session, it
        // could tell a guest a name its own check would have kept back.
        world.spawn(crate::ui::travel::ResolvePortalNameTask::settling(
            "did:plc:bob",
            crate::ui::travel::WorldNameAnswer::Named(Some("bob.example".into())),
        ));
        // A photographed owner's label read (#1972).
        world.spawn(crate::ui::photo::OwnerLabelsTask::pending("did:plc:bob"));
        // A photo being developed (#1973).
        world.spawn(crate::ui::photo::DevelopTask::pending());
        // Only the task entities - `World::new()` seeds bookkeeping
        // entities of its own.
        fn in_flight(world: &mut World) -> usize {
            world
                .query_filtered::<Entity, Or<(
                    With<crate::ui::room::PublishRoomTask>,
                    With<crate::ui::room::ResetRoomTask>,
                    With<crate::ui::avatar::PublishAvatarTask>,
                    With<crate::ui::inventory::PublishInventoryTask>,
                    With<crate::world_builder::audio_resolver::BlobAudioTask>,
                    With<crate::ui::travel::ResolvePortalNameTask>,
                    With<crate::ui::photo::OwnerLabelsTask>,
                    With<crate::ui::photo::DevelopTask>,
                )>>()
                .iter(world)
                .count()
        }
        assert_eq!(
            in_flight(&mut world),
            8,
            "precondition: eight in-flight tasks"
        );

        world
            .run_system_once(clear_editor_state_on_logout)
            .expect("teardown system");

        assert_eq!(
            in_flight(&mut world),
            0,
            "an in-flight write or fetch must not outlive the session that started it"
        );
    }

    /// **Photo mode ends when the person leaves the world** (#1972): the
    /// session teardown at `OnExit(InGame)` - and at an aborted load - drops
    /// it, so the next arrival does not open behind a viewfinder with its
    /// interface hidden.
    #[test]
    fn leaving_the_world_ends_photo_mode() {
        let mut world = World::new();
        world.insert_resource(crate::ui::photo::PhotoMode::Preview);
        world.insert_resource(crate::ui::photo::PhotoShot::new());
        with_commands(&mut world, remove_session_scoped_resources);
        assert!(!world.contains_resource::<crate::ui::photo::PhotoMode>());
        assert!(
            !world.contains_resource::<crate::ui::photo::PhotoShot>(),
            "the photo in hand outlived the session"
        );
    }

    /// **A result held on the run panel ends with the session** (#1989): a
    /// finish shown a moment before logout does not greet the next arrival.
    /// The best times are the account's and stay for `prefs` to swap.
    #[test]
    fn leaving_the_world_drops_the_run_panels_held_results() {
        let mut world = World::new();
        world.insert_resource(crate::play::hud::PanelHold::default());
        world.insert_resource(crate::play::best::BestTimes::default());
        with_commands(&mut world, remove_session_scoped_resources);
        assert!(!world.contains_resource::<crate::play::hud::PanelHold>());
        assert!(
            world.contains_resource::<crate::play::best::BestTimes>(),
            "the account's bests are the prefs layer's to swap"
        );
    }

    /// The travel half of #1140. Sequence: walk into a portal, let the
    /// destination fetch start, and log out from the toolbar before it
    /// lands. `TravelingTo` was removed only inside
    /// `poll_portal_travel_tasks`, so it survived - and every drive system
    /// early-returns while it is present, which is a frozen avatar under a
    /// "Traveling to …" overlay on the next login, followed by an
    /// unrequested room swap when the old fetch finally resolves.
    #[test]
    fn logging_out_mid_travel_leaves_no_travel_state_behind() {
        let mut world = World::new();
        world.insert_resource(CurrentRoomDid("did:plc:alice".into()));
        world.insert_resource(crate::state::TravelingTo {
            target_did: "did:plc:bob".into(),
            target_pos: None,
            target_label: None,
            phase: crate::state::TravelPhase::Fetching,
        });
        world.insert_resource(crate::player::PortalCooldown { until_secs: 12.0 });

        with_commands(&mut world, remove_session_scoped_resources);

        assert!(!world.contains_resource::<crate::state::TravelingTo>());
        assert!(!world.contains_resource::<crate::player::PortalCooldown>());
        assert!(!world.contains_resource::<CurrentRoomDid>());
    }

    /// The avatar-editor half of #1140. Sequence: select a worn prop so the
    /// offset gizmo comes up, log out with the Avatar window still open
    /// (`UiPanels` is deliberately persisted, #820), log back in - as
    /// anyone. `AvatarEditorState` is an app-lifetime `init_resource` that
    /// no teardown touched, so `holds_avatar_still()` was already true on
    /// the new session's first frame and parked the fresh chassis with no
    /// gizmo on screen to release.
    #[test]
    fn a_worn_prop_selection_does_not_survive_logout() {
        let mut world = World::new();
        let mut editor = crate::ui::avatar::AvatarEditorState::default();
        editor.select_attachment_from_scene_pick("3lkabcxyz".into());
        assert!(
            editor.holds_avatar_still(),
            "precondition: the freeze holds"
        );
        world.insert_resource(editor);
        world.insert_resource(crate::ui::room::RoomEditorState::default());
        world.insert_resource(crate::ui::inventory::InventoryBrowser::default());

        world
            .run_system_once(clear_editor_state_on_logout)
            .expect("teardown system");

        let editor = world.resource::<crate::ui::avatar::AvatarEditorState>();
        assert!(
            !editor.holds_avatar_still(),
            "a selection made in the previous session still freezes the new one's body"
        );
        assert_eq!(editor.gizmo().worn_prop(), None);
    }

    /// The Inventory half of #1301. Sequence: select "lantern" in the
    /// Inventory, log out, log in as someone else who also owns a
    /// "lantern". The selection is a name, and a name is only meaningful in
    /// the stash it was picked from - surviving the boundary, it would
    /// pre-select the next account's item and stage it in the preview.
    #[test]
    fn an_inventory_selection_does_not_survive_logout() {
        let mut world = World::new();
        world.insert_resource(crate::ui::avatar::AvatarEditorState::default());
        world.insert_resource(crate::ui::room::RoomEditorState::default());
        let mut browser = crate::ui::inventory::InventoryBrowser::default();
        browser.select("lantern", 12.0);
        world.insert_resource(browser);

        world
            .run_system_once(clear_editor_state_on_logout)
            .expect("teardown system");

        let browser = world.resource::<crate::ui::inventory::InventoryBrowser>();
        assert_eq!(
            browser.selected_name(),
            None,
            "the previous session's pick is still selected"
        );
        assert_eq!(browser.picked_at(), 0.0, "and still stamped");
    }

    /// #1841: a Catalogue Load into my world parked behind its confirmation
    /// is the previous account's click; the selection, a compiled-in slug,
    /// stays.
    #[test]
    fn a_parked_catalogue_load_does_not_survive_logout() {
        let mut world = World::new();
        world.insert_resource(crate::ui::avatar::AvatarEditorState::default());
        world.insert_resource(crate::ui::room::RoomEditorState::default());
        world.insert_resource(crate::ui::inventory::InventoryBrowser::default());
        let mut catalogue = crate::ui::catalogue::CatalogueBrowser::default();
        catalogue.select_for_test(Some("worlds_medieval"), 3.0);
        catalogue.park_load_for_test("worlds_medieval");
        world.insert_resource(catalogue);

        world
            .run_system_once(clear_editor_state_on_logout)
            .expect("teardown system");

        let catalogue = world.resource::<crate::ui::catalogue::CatalogueBrowser>();
        assert!(
            !catalogue.load_is_pending(),
            "the old account's Load is still parked"
        );
        assert_eq!(catalogue.selected_slug(), Some("worlds_medieval"));
    }

    /// Signing in answers the offer a fresh tab was shown (#1408).
    ///
    /// THE SEQUENCE: a new tab is offered "Continue as @alice" and the
    /// person signs in as @bob instead, then logs out. `check_wasm_resume`
    /// is page-load scoped and does not run again, so an offer left in the
    /// world would still be on the card - naming an account that may have
    /// been signed out since, behind a button that could then do nothing at
    /// all. Installing a session is where a tab stops being offerable.
    #[test]
    fn signing_in_clears_the_offer_the_tab_was_shown() {
        let mut world = World::new();
        world.insert_resource(crate::ui::login::OfferedSession {
            did: "did:plc:alice".into(),
            handle: "alice.test".into(),
        });
        let mut next_state = NextState::<AppState>::default();
        with_commands(&mut world, |commands| {
            crate::ui::login::complete::install_completed_session(
                commands,
                &mut next_state,
                completed_session(),
                Some(&RelayHost("relay.test".into())),
            );
        });
        assert!(
            !world.contains_resource::<crate::ui::login::OfferedSession>(),
            "the offer outlived the sign-in that answered it"
        );
    }

    /// Logout's teardown leaves the account's settings alone (#1407).
    ///
    /// `prefs::follow_session_prefs` saves them to the DEPARTING account on
    /// the first frame without a session, and every system in this file runs
    /// before that - `OnExit(InGame)`, or the frame an aborted loading screen
    /// tears down. So a reset here is not a reset: it is saved as that
    /// account's own choice. The mute list had such a reset until #1407 -
    /// harmless while a separate map kept every account's stored list, and
    /// under the per-account swap it would have unmuted everybody an account
    /// had muted, every time it logged out.
    ///
    /// A scan rather than a run, because `cleanup_on_logout` sits at Bevy's
    /// parameter ceiling and a world that satisfies it would be most of the
    /// app; the rule itself is one line - the teardown's code does not name
    /// a resource the prefs layer owns.
    #[test]
    fn the_teardown_leaves_the_accounts_settings_for_prefs_to_save() {
        let source = include_str!("logout.rs");
        let (teardown, _) = source
            .split_once("#[cfg(test)]\nmod tests")
            .expect("the file has a test module");
        let mut faults = Vec::new();
        for owned in [
            "UiPanels",
            "LocalSettings",
            "WindowLayout",
            "MutedDids",
            "GizmoFramePref",
            "AudioMuted",
            "BestTimes",
            "LoginScreenSettings",
            "PrefsOwner",
        ] {
            for (n, line) in teardown.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                if code.contains(owned) {
                    faults.push(format!("logout.rs:{}: {}", n + 1, line.trim()));
                }
            }
        }
        assert!(
            faults.is_empty(),
            "the logout teardown touches a prefs-owned resource, which would be \
             saved as the departing account's own setting:\n  {}",
            faults.join("\n  ")
        );
    }
}
