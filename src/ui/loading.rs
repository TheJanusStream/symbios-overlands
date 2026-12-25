//! Loading-screen progress panel.
//!
//! `AppState::Loading` gates on six tasks (heightmap, room / avatar /
//! inventory record fetches, ambient-audio bake, room compile - see
//! [`crate::loading::check_loading_complete`]), and a slow PDS
//! round-trip can hold the gate for many seconds while the fetch
//! machinery retries with exponential backoff. A bare spinner gives the
//! user no way to tell "still working" from "stuck", so this panel
//! lists each gate task with its live status, including the retry
//! countdown + last failure reason the backoff markers carry.
//!
//! Everything shown here is read straight from the same ECS state the
//! gate itself checks: a row is *done* exactly when the resource the
//! gate waits on is present, *retrying* exactly while a
//! [`PendingRecordRetry`] marker exists for that record type, and
//! *waiting* while its upstream dependency (everything funnels through
//! the room record) hasn't landed yet - no fake-busy spinners (#849).
//!
//! The panel is also the escape hatch: "Retry now" short-circuits a
//! backoff window, and "Back to login" aborts the whole pass via
//! [`crate::loading::AbortLoading`] - before #849 a dead PDS could only
//! be escaped by killing the app.
//!
//! A guest (#1968) loads the same gate under a guest's words
//! ([`loading_copy`]): the body row reads "Your visitor", there is no
//! inventory row, and the escape hatch goes back to the sign-in screen.
//!
//! The page says which world is coming, by the name and the line the door
//! has for it and with its picture behind the words. A world that was built
//! behind the sign-in card (#2076) is on show already, and no page is drawn
//! over it: where it is not quite finished, a small line at the foot of the
//! screen says so ([`ahead_line`]).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::diagnostics::anomaly::LoadingClock;
use crate::diagnostics::anomaly::rules::GATE_STALL_SECS;
use crate::diagnostics::event::FetchStatus;
use crate::loading::AmbientHandle;
use crate::loading::fetch::{
    LoadedRecord, PendingRecordRetry, RecordFetchOutcomes, RecordFetchTask, fallback_note,
    is_failure_fallback, spawn_record_fetch,
};
use crate::pds::{AvatarRecord, InventoryRecord, RoomRecord};
use crate::state::{CurrentRoomDid, LiveAvatarRecord, LiveInventoryRecord, LiveRoomRecord};
use crate::terrain::FinishedHeightMap;

/// Gate-elapsed past which the countdown turns amber ("slower than a healthy
/// load"); it turns red at the D-engine critical stall threshold
/// [`GATE_STALL_SECS`]. A normal login load settles in a few seconds.
const GATE_WARN_SECS: f64 = 15.0;

/// The escape hatch's label and the cost it now states (#1230 f32).
///
/// Named constants because the honesty is the fix: `abort_loading_to_login`
/// runs the shared logout teardown - token revocation at the user's PDS,
/// and on wasm the persisted session cleared - and the old "Back to login"
/// promised a one-click retry instead.
const ABORT_BUTTON_LABEL: &str = "Cancel and log out";
const ABORT_BUTTON_NOTE: &str = "You'll need to sign in again.";

/// A guest's escape hatch (#1968). A guest has no sign-in to lose - the
/// teardown keeps this tab's saved one (`logout::forgets_this_tabs_sign_in`)
/// and revokes nothing - so it is named for where it goes, and carries no
/// note about signing in again.
const GUEST_ABORT_BUTTON_LABEL: &str = "Back to the sign-in screen";

/// What the loading screen says that depends on who is loading (#1968): the
/// per-player rows' names, and the escape hatch. Pure, so the guest's and
/// the account's copy are tested side by side.
#[derive(Debug, PartialEq, Eq)]
struct LoadingCopy {
    /// The avatar row: an account's own avatar, or the body a guest's visit
    /// is given.
    avatar_row: &'static str,
    /// The inventory row, or `None` for a guest, who owns none - their
    /// stash is installed empty, and a row that turns green over nothing
    /// says nothing.
    inventory_row: Option<&'static str>,
    /// The escape hatch's label.
    abort_label: &'static str,
    /// What the escape hatch costs, or `None` when it costs nothing.
    abort_note: Option<&'static str>,
    /// What a record server that keeps failing leads to, and the way out.
    retry_note: String,
}

fn loading_copy(guest: bool) -> LoadingCopy {
    if guest {
        LoadingCopy {
            avatar_row: "Your visitor",
            inventory_row: None,
            abort_label: GUEST_ABORT_BUTTON_LABEL,
            abort_note: None,
            // A guest's world fetch that runs out of retries goes back to
            // the sign-in screen (#1967), never on to a generated default.
            retry_note: format!(
                "The server that keeps this world is not answering - if it stays down, you \
                 go back to the sign-in screen in a few minutes. \"{GUEST_ABORT_BUTTON_LABEL}\" \
                 leaves now."
            ),
        }
    } else {
        LoadingCopy {
            avatar_row: "Your avatar",
            inventory_row: Some("Your inventory"),
            abort_label: ABORT_BUTTON_LABEL,
            abort_note: Some(ABORT_BUTTON_NOTE),
            retry_note: String::from(
                "A server is not answering. If it stays down, loading \
                 continues with a default in a few minutes. \"Cancel and log \
                 out\" leaves now.",
            ),
        }
    }
}

/// The steps, by what each of them does to the world that is coming.
const ROOM_ROW: &str = "Fetching the world";
const LAND_ROW: &str = "Shaping the land";
const SOUND_ROW: &str = "Getting its sounds ready";
const BUILD_ROW: &str = "Putting everything in its place";
/// While it is under way: it can hold the whole app for a moment.
const BUILDING_ROW: &str = "Putting everything in its place - may pause for a few seconds";
/// What a step waits for that has not begun.
const FOR_THE_WORLD: &str = "the world";
const FOR_THE_LAND: &str = "the land";

/// How long a world built ahead may take to finish before anything is said
/// about it (s): shorter, and the line would only flash.
const SAY_NOTHING_SECS: f64 = 0.4;

/// Whose world is loading (#1267 f34, #2077): one's own; one of the door's
/// worlds by the name on its picture; a link's by the handle its card showed
/// (`carried`, [`DestinationLabel::open_name`](crate::ui::login::DestinationLabel::open_name):
/// nobody who opted out is named, #1977); any other by `label`, the app's
/// naming ladder.
fn heading(
    room: Option<&str>,
    me: Option<(&str, &str)>,
    carried: Option<&str>,
    label: impl FnOnce(&str) -> String,
) -> String {
    let Some(room) = room else {
        return String::from("Generating your world…");
    };
    if let Some((_, handle)) = me.filter(|(did, _)| *did == room) {
        return format!("Loading your world - @{handle}");
    }
    if let Some(name) = crate::ui::login::door_name(room) {
        return format!("Loading {name}");
    }
    match carried {
        Some(name) => format!("Loading {name}'s world"),
        None => format!("Loading {}'s world", label(room)),
    }
}

/// Row-block width, in a window that has it. Wide enough that a retrying row
/// (spinner + label + countdown + "Retry now") stays on one line - the old
/// 340 px wrapped it into a jumble (#849).
const ROWS_WIDTH: f32 = 470.0;

/// Colour + suffix for the live elapsed line by how long the gate has been
/// open. Pure over `elapsed` so it unit-tests without egui. The red tier
/// deliberately does NOT say "stalled": with the room fetch's ~10-minute
/// retry budget, a load past [`GATE_STALL_SECS`] is usually still making
/// (slow) progress, and the per-row status is the honest detail (#849).
fn gate_elapsed_style(elapsed: f64, th: &crate::ui::theme::Theme) -> (egui::Color32, &'static str) {
    if elapsed >= GATE_STALL_SECS {
        (th.status.error, " - much longer than usual")
    } else if elapsed >= GATE_WARN_SECS {
        (th.status.warn, " - slower than usual")
    } else {
        (th.text_strong, "")
    }
}

/// Display state of one gate task.
enum RowStatus {
    /// The gate resource is present.
    Done,
    /// The gate resource is present, but only because the fetch fell
    /// back to the default after a FAILURE (decode error / exhausted
    /// retries / an identity that does not exist) - rendered amber, not
    /// as a green success (#840). A 404 default (fresh account) still
    /// counts as [`RowStatus::Done`]. Carries the note naming which of
    /// them happened (#1230 f22).
    ///
    /// Owned rather than `&'static str` since #1246 f341: the ambient row's
    /// note names the reason a Referenced soundtrack could not be fetched,
    /// which is built from the failure and not from a fixed list.
    Fallback(String),
    /// The fetch succeeded and there is something to say about WHAT it
    /// found (#1232 f28): a 404 at somebody else's DID means they have not
    /// built this yet, and the visitor is standing in a world synthesised
    /// from their identifier. A green tick, because nothing went wrong -
    /// with the note beside it, because "@alice's overland" and "a world
    /// we invented for a DID" are not the same place.
    DoneWithNote(&'static str),
    /// Work is in flight (fetching / generating / baking). Carries the
    /// `(attempt, max)` pair while a retry attempt is in flight, so the
    /// counter stays visible through the marker-despawn gap between a
    /// retry firing and its task resolving (#849).
    Active(Option<(u32, u32)>),
    /// Work is in flight and counts its own units - the world compile
    /// (#1230 f281). The longest phase of the gate was a bare spinner
    /// although the job has counted `units_built` since #351.
    Progress { done: u32, total: u32 },
    /// Not started because an upstream dependency hasn't landed - shown
    /// as an honest "waiting on …" instead of a fake-busy spinner (#849).
    Blocked(&'static str),
    /// The work failed and nothing is retrying it (#1230 f21). Three of
    /// the six rows had no way to say this at all, so the most alarming
    /// loading failure rendered identically to a slow, healthy load -
    /// under an elapsed line that actively reassures.
    Failed(String),
    /// A transient fetch failure is waiting out its backoff window.
    Retrying {
        attempt: u32,
        max: u32,
        in_secs: f64,
        /// What the failed attempt reported, shown small under the row.
        reason: String,
    },
}

/// What the user clicked on a row this frame.
#[derive(PartialEq, Eq)]
enum RowAction {
    None,
    /// Fire the pending retry immediately instead of waiting out the
    /// backoff window.
    RetryNow,
    /// Start the failed work again from scratch (#1230 f21) - there is no
    /// pending retry to short-circuit, because nothing was retrying.
    RestartFailed,
}

/// Derive a record row's status from its gate resource, its terminal
/// fetch outcome, retry markers and the in-flight task's attempt
/// counter. While neither the resource nor a retry marker exists the
/// fetch is in flight (the start systems dispatch on the first Loading
/// frame).
fn record_row<R: LoadedRecord>(
    resource_present: bool,
    outcome: Option<FetchStatus>,
    retry: Option<&PendingRecordRetry<R>>,
    in_flight_attempt: Option<u32>,
    now: f64,
) -> RowStatus {
    if resource_present {
        if let Some(status) = outcome.filter(|status| is_failure_fallback(*status)) {
            return RowStatus::Fallback(fallback_note(status).to_string());
        }
        if outcome == Some(FetchStatus::NotBuiltYet) {
            return RowStatus::DoneWithNote(fallback_note(FetchStatus::NotBuiltYet));
        }
        return RowStatus::Done;
    }
    if let Some(marker) = retry {
        return RowStatus::Retrying {
            attempt: marker.attempt(),
            max: R::MAX_ATTEMPTS,
            in_secs: (marker.fire_at_secs() - now).max(0.0),
            reason: marker.reason().to_string(),
        };
    }
    RowStatus::Active(
        in_flight_attempt
            .filter(|attempt| *attempt > 0)
            .map(|attempt| (attempt, R::MAX_ATTEMPTS)),
    )
}

/// One labelled status line: check-mark, spinner, waiting note, or retry
/// countdown (with its failure reason and a "Retry now" escape hatch).
fn draw_row(ui: &mut egui::Ui, label: &str, status: RowStatus) -> RowAction {
    let mut action = RowAction::None;
    // A retrying row's failure reason renders on its own indented line
    // below the row proper - set inside the closure, drawn after it.
    let mut retry_reason: Option<String> = None;
    ui.horizontal_wrapped(|ui| {
        match status {
            RowStatus::Done => {
                ui.colored_label(
                    crate::ui::theme::current(ui.ctx()).status.ok,
                    crate::ui::affordances::CHECK,
                );
                ui.label(label);
            }
            RowStatus::DoneWithNote(note) => {
                let theme = crate::ui::theme::current(ui.ctx());
                ui.colored_label(theme.status.ok, crate::ui::affordances::CHECK);
                ui.label(label);
                ui.colored_label(theme.text_weak, note);
            }
            RowStatus::Fallback(note) => {
                let amber = crate::ui::theme::current(ui.ctx()).status.warn;
                ui.colored_label(amber, "⚠");
                ui.label(label);
                ui.colored_label(amber, &note);
            }
            RowStatus::Progress { done, total } => {
                ui.spinner();
                ui.label(label);
                ui.colored_label(
                    crate::ui::theme::current(ui.ctx()).text_weak,
                    format!("{done} of {total}"),
                );
            }
            RowStatus::Failed(reason) => {
                let red = crate::ui::theme::current(ui.ctx()).status.error;
                ui.colored_label(red, crate::ui::affordances::CROSS);
                ui.label(label);
                ui.colored_label(red, "- failed");
                if ui.small_button("Try again").clicked() {
                    action = RowAction::RestartFailed;
                }
                retry_reason = Some(reason);
            }
            RowStatus::Active(attempt) => {
                ui.spinner();
                ui.label(label);
                if let Some((attempt, max)) = attempt {
                    ui.colored_label(
                        crate::ui::theme::current(ui.ctx()).status.warn,
                        format!("(attempt {attempt}/{max})"),
                    );
                }
            }
            RowStatus::Blocked(on) => {
                ui.label("…");
                ui.label(label);
                ui.weak(format!("- waits for {on}"));
            }
            RowStatus::Retrying {
                attempt,
                max,
                in_secs,
                reason,
            } => {
                ui.spinner();
                ui.label(label);
                ui.colored_label(
                    crate::ui::theme::current(ui.ctx()).status.warn,
                    format!(
                        "retrying in {:.0}s (attempt {attempt}/{max})",
                        in_secs.ceil()
                    ),
                );
                if ui.small_button("Retry now").clicked() {
                    action = RowAction::RetryNow;
                }
                retry_reason = Some(reason);
            }
        };
    });
    // Surface the failure under the row so "retrying" isn't a mystery;
    // truncated hard (on a char boundary) because FetchError debug
    // strings can carry full URLs.
    if let Some(reason) = retry_reason {
        let reason = crate::notify::elide(&reason, 90);
        ui.horizontal(|ui| {
            ui.add_space(22.0);
            ui.weak(egui::RichText::new(reason).small());
        });
    }
    action
}

/// Everything the loading gate itself waits on, bundled as a
/// [`SystemParam`] so [`loading_ui`] stays under Bevy's 16-param
/// `IntoSystem` ceiling.
#[derive(SystemParam)]
pub struct GateState<'w> {
    heightmap: Option<Res<'w, FinishedHeightMap>>,
    live_room: Option<Res<'w, LiveRoomRecord>>,
    live_avatar: Option<Res<'w, LiveAvatarRecord>>,
    live_inventory: Option<Res<'w, LiveInventoryRecord>>,
    ambient: Option<Res<'w, AmbientHandle>>,
    /// Why there is no ambient bed, when the reason is a failure (#1246
    /// f341).
    ambient_failed: Option<Res<'w, crate::loading::AmbientResolveFailed>>,
    world_compiled: Option<Res<'w, crate::world_builder::WorldCompiled>>,
    /// The in-flight sliced compile, for the progress ratio (#1230 f281).
    compile_job: Option<Res<'w, crate::world_builder::compile::CompileJob>>,
    /// Set when the terrain job answered with something that is not a
    /// heightmap (#1230 f21).
    terrain_failed: Option<Res<'w, crate::terrain::TerrainGenFailed>>,
    /// A geodata region's terrain while it is fetched (#1584), and the
    /// fetcher it waits on - the row counts its two answers.
    geo_terrain: Option<Res<'w, crate::terrain::geo::GeoTerrainJob>>,
    geo_fetcher: Option<Res<'w, crate::geodata::GeoFetcher>>,
    /// Why a Berlin region shows its procedural ground instead (#1584).
    geo_fallback: Option<Res<'w, crate::terrain::geo::GeoTerrainFallback>>,
}

/// Per-record retry markers + in-flight tasks, bundled for the same
/// reason as [`GateState`].
#[derive(SystemParam)]
pub struct RecordRows<'w, 's> {
    room_retries: Query<'w, 's, (Entity, &'static PendingRecordRetry<RoomRecord>)>,
    avatar_retries: Query<'w, 's, (Entity, &'static PendingRecordRetry<AvatarRecord>)>,
    inventory_retries: Query<'w, 's, (Entity, &'static PendingRecordRetry<InventoryRecord>)>,
    room_tasks: Query<'w, 's, &'static RecordFetchTask<RoomRecord>>,
    avatar_tasks: Query<'w, 's, &'static RecordFetchTask<AvatarRecord>>,
    inventory_tasks: Query<'w, 's, &'static RecordFetchTask<InventoryRecord>>,
}

/// Despawn `R`'s pending retry marker(s) and refire the fetch right now -
/// the "Retry now" click. The respawn mirrors
/// [`crate::loading::fetch::fire_pending_record_retries`] exactly; only
/// the deadline check is skipped.
fn retry_now<R: LoadedRecord>(
    commands: &mut Commands,
    retries: &Query<(Entity, &'static PendingRecordRetry<R>)>,
    now: f64,
) {
    for (entity, marker) in retries.iter() {
        commands.entity(entity).despawn();
        spawn_record_fetch::<R>(commands, marker.did().to_string(), marker.attempt(), now);
    }
}

/// Render the loading screen: destination + elapsed heading, one live
/// status row per gate task in dependency order, and the abort escape
/// hatch. Registered in `crate::run` under `EguiPrimaryContextPass`
/// while in `AppState::Loading`.
#[allow(clippy::too_many_arguments)]
pub fn loading_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    gate: GateState,
    rows: RecordRows,
    outcomes: Res<RecordFetchOutcomes>,
    time: Res<Time>,
    loading_clock: Res<LoadingClock>,
    session: Option<Res<AtprotoSession>>,
    current_room: Option<Res<CurrentRoomDid>>,
    // #1267 f34: the heading printed a stranger's DID verbatim - 32
    // characters, centred, the most prominent text in the app - while
    // every travel surface routes the same value through `travel_label`.
    // The cache is empty for a stranger this early, which is fine: the
    // ladder's last rung elides the identifier instead of printing it
    // whole.
    profiles: Option<Res<crate::avatar::BskyProfileCache>>,
    // A guest's rows and exit say a guest's words (#1968).
    guest: Option<Res<crate::guest::GuestVisit>>,
    // The name the link's card showed.
    card: Option<Res<crate::ui::login::DestinationLabel>>,
    // The world that was built behind the card.
    ahead: Option<Res<crate::attract::ahead::BuiltAhead>>,
    mut pictures: crate::ui::login::door::Pictures,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let copy = loading_copy(guest.is_some());
    // Destination identity: whose overland this loading screen ends in.
    let room = current_room.as_deref().map(|room| room.0.as_str());
    let carried = card
        .as_deref()
        .zip(room)
        .and_then(|(c, did)| c.open_name(did));
    let title = heading(
        room,
        session
            .as_deref()
            .map(|s| (s.did.as_str(), s.handle.as_str())),
        carried.as_deref(),
        |did| match profiles.as_deref() {
            Some(cache) => crate::network::presence::travel_label(cache, did, None),
            None => crate::network::presence::PeerLabel::new(None, Some(did)).addressed(),
        },
    );
    let elapsed = loading_clock
        .entered_at()
        .map(|entered| (now - entered).max(0.0));
    if ahead.is_some_and(|world| world.is_in_view()) {
        if elapsed.is_some_and(|waited| waited > SAY_NOTHING_SECS)
            && ahead_line(ctx, &title, copy.abort_label)
        {
            commands.insert_resource(crate::loading::AbortLoading);
        }
        return;
    }

    let room_status = record_row::<RoomRecord>(
        gate.live_room.is_some(),
        outcomes.room,
        rows.room_retries.iter().next().map(|(_, m)| m),
        rows.room_tasks.iter().next().map(|t| t.attempt()),
        now,
    );
    let avatar_status = record_row::<AvatarRecord>(
        gate.live_avatar.is_some(),
        outcomes.avatar,
        rows.avatar_retries.iter().next().map(|(_, m)| m),
        rows.avatar_tasks.iter().next().map(|t| t.attempt()),
        now,
    );
    let inventory_status = record_row::<InventoryRecord>(
        gate.live_inventory.is_some(),
        outcomes.inventory,
        rows.inventory_retries.iter().next().map(|(_, m)| m),
        rows.inventory_tasks.iter().next().map(|t| t.attempt()),
        now,
    );
    let room_landed = gate.live_room.is_some();
    // Terrain generation, the ambient bake and the world compile all
    // dispatch off the room record, so until it lands
    // they are honestly *waiting*, not working (#849).
    let terrain_status = if gate.heightmap.is_some() {
        match gate.geo_fallback.as_deref() {
            // Amber, with the reason: the ground is there, but it is not
            // all of the Berlin the record asks for (#1584, #1586).
            Some(fallback) => {
                RowStatus::Fallback(format!("- {} {}", fallback.reason, fallback.lost.instead()))
            }
            None => RowStatus::Done,
        }
    } else if let Some(failed) = gate.terrain_failed.as_deref() {
        // #1230 f21. Until this row existed the failing job re-dispatched
        // itself every frame behind a spinner labelled "working", for the
        // whole session.
        RowStatus::Failed(failed.reason.clone())
    } else if !room_landed {
        RowStatus::Blocked(FOR_THE_WORLD)
    } else if let (
        Some(crate::terrain::geo::GeoTerrainJob::Fetching { requests, .. }),
        Some(fetcher),
    ) = (gate.geo_terrain.as_deref(), gate.geo_fetcher.as_deref())
    {
        // Berlin's ground on its way (#1584, #1586): the terrain's and the
        // land use's legend and render.
        let (done, total) = requests.ids().fold((0, 0), |(done, total), id| {
            (done + u32::from(fetcher.is_settled(id)), total + 1)
        });
        RowStatus::Progress { done, total }
    } else {
        RowStatus::Active(None)
    };
    // A failed ambient fetch used to be indistinguishable from a
    // successful bake and from a room with no audio at all, because all
    // three install `AmbientHandle` and the row asked only whether the
    // resource existed (#1246 f341). The visitor stood in total silence
    // under a green check, and so did the owner - the only person who can
    // fix the URL.
    let ambient_status = if let Some(failed) = gate.ambient_failed.as_deref() {
        RowStatus::Fallback(format!("- {}", failed.failure.reason.sentence()))
    } else if gate.ambient.is_some() {
        RowStatus::Done
    } else if !room_landed {
        RowStatus::Blocked(FOR_THE_WORLD)
    } else {
        RowStatus::Active(None)
    };
    let world_status = if gate.world_compiled.is_some() {
        RowStatus::Done
    } else if !room_landed {
        RowStatus::Blocked(FOR_THE_WORLD)
    } else if gate.heightmap.is_none() {
        RowStatus::Blocked(FOR_THE_LAND)
    } else {
        // The job counts its own units (#1230 f281); show them. Before the
        // first slice has planned a queue there is nothing to count, and a
        // bare spinner is the honest answer for that handful of frames.
        // Rendered at least one frame before the first compile slice runs
        // (see `world_builder::WorldCompileArmed`), so the pause warning is
        // on screen when the wasm main-thread stall hits.
        match gate
            .compile_job
            .as_deref()
            .and_then(|job| job.progress())
            .filter(|(_, total)| *total > 0)
        {
            Some((done, total)) => RowStatus::Progress { done, total },
            None => RowStatus::Active(None),
        }
    };
    let world_building = matches!(
        world_status,
        RowStatus::Active(_) | RowStatus::Progress { .. }
    );

    let any_retrying = [&room_status, &avatar_status, &inventory_status]
        .iter()
        .any(|s| matches!(s, RowStatus::Retrying { .. }));

    let theme = crate::ui::theme::current(ctx);
    let world = room.and_then(crate::ui::login::worlds::door_world);
    crate::ui::login::paint_backdrop(ctx, &theme);
    if let Some(picture) = world.and_then(|world| pictures.get(ctx, world.picture)) {
        paint_picture(ctx, picture);
    }
    page_card(ctx, &theme, |ui| {
        ui.vertical_centered(|ui| {
            ui.heading(egui::RichText::new(title).color(theme.text_strong));
            if let Some(world) = world {
                ui.label(world.line);
            }
            // Live elapsed line (C-5): amber past the warn point, red past
            // the D critical stall threshold.
            if let Some(elapsed) = elapsed {
                let (color, note) = gate_elapsed_style(elapsed, &theme);
                let unit = if elapsed.round() == 1.0 {
                    "second"
                } else {
                    "seconds"
                };
                ui.colored_label(color, format!("{elapsed:.0} {unit}{note}"));
            }
            if any_retrying {
                // State the eventual outcome so a long retry crawl isn't
                // open-ended dread: the budget is finite and the fallback
                // is a playable default (#849).
                ui.weak(copy.retry_note.as_str());
            }
        });
        ui.add_space(12.0);
        // Dependency order: everything below the first row waits on it.
        if draw_row(ui, ROOM_ROW, room_status) == RowAction::RetryNow {
            retry_now::<RoomRecord>(&mut commands, &rows.room_retries, now);
        }
        if draw_row(ui, LAND_ROW, terrain_status) == RowAction::RestartFailed {
            // Dropping the marker is the whole restart: the start condition
            // it blocks re-fires next frame.
            commands.remove_resource::<crate::terrain::TerrainGenFailed>();
        }
        if draw_row(ui, copy.avatar_row, avatar_status) == RowAction::RetryNow {
            retry_now::<AvatarRecord>(&mut commands, &rows.avatar_retries, now);
        }
        if let Some(label) = copy.inventory_row
            && draw_row(ui, label, inventory_status) == RowAction::RetryNow
        {
            retry_now::<InventoryRecord>(&mut commands, &rows.inventory_retries, now);
        }
        draw_row(ui, SOUND_ROW, ambient_status);
        // Honest warning: the compile can pause the app for a few seconds
        // (single-threaded on wasm).
        let build_row = if world_building {
            BUILDING_ROW
        } else {
            BUILD_ROW
        };
        draw_row(ui, build_row, world_status);
        ui.add_space(12.0);
        ui.vertical_centered(|ui| {
            // Escape hatch (#849): abort the pass and return to the login
            // form. One click - a dead PDS must not require killing the app.
            //
            // Named for what it does (#1230 f32). `abort_loading_to_login`
            // runs the shared `logout::cleanup_on_logout`, which fires the
            // RFC 7009 token revocation at the user's PDS and, on wasm,
            // clears the persisted session - so "Back to login" promised a
            // one-click retry and delivered a full re-authentication, to a
            // user who is by definition already frustrated. The teardown is
            // correct; only the promise was wrong.
            if ui.button(copy.abort_label).clicked() {
                commands.insert_resource(crate::loading::AbortLoading);
            }
            if let Some(note) = copy.abort_note {
                ui.weak(egui::RichText::new(note).small());
            }
            // The scroll area cuts at its content's edge, and the button's
            // outline lies on it.
            ui.add_space(2.0);
        });
    });
}

/// The page's words on a panel in the middle of the window, as wide as they
/// need and the window allows.
fn page_card(
    ctx: &egui::Context,
    theme: &crate::ui::theme::Theme,
    words: impl FnOnce(&mut egui::Ui),
) {
    use crate::config::ui::login as cfg;
    let edges = 2.0 * (cfg::EDGE_PAD + cfg::CARD_INNER_MARGIN);
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::new("loading-page"))
        .order(egui::Order::Middle)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            crate::ui::login::card_frame(theme).show(ui, |ui| {
                ui.set_width(ROWS_WIDTH.min(screen.width() - edges));
                egui::ScrollArea::vertical()
                    .max_height((screen.height() - edges).max(80.0))
                    .show(ui, words);
            });
        });
}

/// `picture` over the whole window, as much of its middle as fills the
/// window's shape unsqueezed.
fn paint_picture(ctx: &egui::Context, picture: egui::TextureId) {
    let rect = ctx.content_rect();
    let shape = rect.width() / rect.height().max(1.0);
    let of_picture = shape / crate::config::ui::login::TILE_PICTURE_ASPECT;
    let part = egui::vec2(of_picture.min(1.0), (1.0 / of_picture).min(1.0));
    let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.5), part);
    ctx.layer_painter(egui::LayerId::background())
        .image(picture, rect, uv, egui::Color32::WHITE);
}

/// The one line over a world that is on show and not quite finished: whose it
/// is, and the way back. Whether the way back was pressed.
fn ahead_line(ctx: &egui::Context, title: &str, back: &str) -> bool {
    let theme = crate::ui::theme::current(ctx);
    egui::Area::new(egui::Id::new("loading-ahead"))
        .order(egui::Order::Middle)
        .anchor(
            egui::Align2::CENTER_BOTTOM,
            egui::vec2(0.0, -crate::config::ui::login::EDGE_PAD),
        )
        .show(ctx, |ui| {
            crate::ui::login::card_frame(&theme)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(title);
                        ui.button(back).clicked()
                    })
                    .inner
                })
                .inner
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #1230 f32. The sequence: a user waiting out a slow load clicks "Back
    /// to login" expecting to step back one screen and try again - and
    /// `abort_loading_to_login` runs the shared `logout::cleanup_on_logout`,
    /// which fires the RFC 7009 token revocation at their PDS and, on wasm,
    /// clears the persisted session. The teardown is correct; the label
    /// promised the cheap thing and delivered a full re-authentication, to
    /// somebody already frustrated enough to be hunting for an exit. It is
    /// also the ONLY escape from a stuck load, so the surprise lands on the
    /// user least able to absorb it.
    #[test]
    fn the_only_escape_from_a_stuck_load_says_what_it_costs() {
        assert!(
            ABORT_BUTTON_LABEL.to_lowercase().contains("log out"),
            "{ABORT_BUTTON_LABEL} still promises a step back, not a logout"
        );
        assert!(
            ABORT_BUTTON_NOTE.to_lowercase().contains("sign in again"),
            "{ABORT_BUTTON_NOTE} does not state the cost"
        );
    }

    /// **The heading carries on what the last screen said**: the name on
    /// the picture, the handle on the link's card, one's own - and the short
    /// form of the account where no name may be told.
    #[test]
    fn the_heading_names_the_world_as_the_screen_before_did() {
        const ASHMERE: &str = "did:plc:dwhgmzz27dllc3k2nmlznv3n";
        const ALICE: &str = "did:plc:abcdefghijklmnopqrstuvwx";
        let me = Some((ALICE, "alice.bsky.social"));
        for (room, me, carried, want) in [
            (Some(ASHMERE), None, None, "Loading Ashmere"),
            (
                Some(ALICE),
                None,
                Some("@alice.bsky.social"),
                "Loading @alice.bsky.social's world",
            ),
            (Some(ALICE), None, None, "Loading did:plc:abcdefgh…'s world"),
            (
                Some(ALICE),
                me,
                None,
                "Loading your world - @alice.bsky.social",
            ),
            (Some(ASHMERE), me, None, "Loading Ashmere"),
            (None, None, None, "Generating your world…"),
        ] {
            let said = heading(room, me, carried, |did| {
                crate::network::presence::PeerLabel::new(None, Some(did)).addressed()
            });
            assert_eq!(said, want);
        }
    }

    /// The text one frame of the REAL `loading_ui` paints, for a guest's
    /// visit or an account's, both loading `did:plc:host`'s world - built
    /// ahead, where `ahead` is, and so many seconds into the loading.
    fn painted_loading_screen(
        guest: bool,
        ahead: Option<(crate::attract::ahead::BuiltAhead, f64)>,
    ) -> Vec<String> {
        use crate::ui::headless::Headless as _;
        use bevy::ecs::system::RunSystemOnce;
        fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| texts(s, out)),
                _ => {}
            }
        }
        let mut world = World::new();
        world.init_resource::<bevy_egui::EguiUserTextures>();
        let context = world
            .spawn((
                bevy_egui::EguiContext::default(),
                bevy_egui::PrimaryEguiContext,
            ))
            .id();
        let ctx = world
            .get_mut::<bevy_egui::EguiContext>(context)
            .expect("the context entity just spawned")
            .get_mut()
            .clone();
        world.init_resource::<RecordFetchOutcomes>();
        world.init_resource::<Time>();
        world.init_resource::<LoadingClock>();
        if let Some((ahead, waited)) = ahead {
            world.insert_resource(ahead);
            world.insert_resource(LoadingClock::entered(0.0));
            world
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f64(waited));
        }
        world.insert_resource(CurrentRoomDid(String::from("did:plc:host")));
        if guest {
            world.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(4)));
        } else {
            world.insert_resource(crate::ui::room::placement_focus_tests::session(
                "did:plc:visitor",
            ));
        }
        let mut painted = Vec::new();
        for frame in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                time: Some(f64::from(frame) / 60.0),
                ..Default::default()
            };
            let output = ctx.run_headless(input, |_| {
                world
                    .run_system_once(loading_ui)
                    .expect("the loading screen draws");
            });
            painted.clear();
            output
                .shapes
                .iter()
                .for_each(|clipped| texts(&clipped.shape, &mut painted));
        }
        painted
    }

    /// **The steps are said in plain words**, to a guest and an account
    /// alike, and call nobody's world theirs (#1968): drawn by the real
    /// `loading_ui`.
    #[test]
    fn the_steps_are_plain_words_and_call_no_world_yours() {
        for guest in [false, true] {
            let painted = painted_loading_screen(guest, None);
            for row in [ROOM_ROW, LAND_ROW, SOUND_ROW, BUILD_ROW] {
                assert!(painted.iter().any(|t| t == row), "{row}: {painted:?}");
            }
            for word in ["recipe", "heightmap", "record", "Your world", "Elapsed"] {
                assert!(
                    !painted.iter().any(|t| t.contains(word)),
                    "{word}: {painted:?}"
                );
            }
        }
    }

    /// **No page is drawn over a world that is on show** (#2076): nothing at
    /// first, then the one line with the way back. A world whose land is not
    /// there yet has the page.
    #[test]
    fn a_world_built_ahead_keeps_the_screen() {
        use crate::attract::ahead::BuiltAhead;
        let ahead = |in_view| BuiltAhead::with_land("did:plc:host", in_view);
        assert_eq!(
            painted_loading_screen(true, Some((ahead(true), 0.1))),
            Vec::<String>::new()
        );
        let line = painted_loading_screen(true, Some((ahead(true), 2.0)));
        assert!(
            line.iter().any(|t| t == GUEST_ABORT_BUTTON_LABEL),
            "{line:?}"
        );
        assert!(line.iter().any(|t| t.starts_with("Loading ")), "{line:?}");
        assert!(!line.iter().any(|t| t == LAND_ROW), "{line:?}");
        let page = painted_loading_screen(true, Some((ahead(false), 2.0)));
        assert!(page.iter().any(|t| t == LAND_ROW), "{page:?}");
    }

    /// **A guest's loading screen says a guest's words** (#1968), beside an
    /// account's, which stay exactly as they were: the body row is "Your
    /// visitor", there is no inventory row for somebody who owns none, and
    /// the escape hatch goes back to the sign-in screen with no note about
    /// signing in again - a guest has no sign-in to lose. A guest's long
    /// retry leads back to the sign-in screen, never on to a default world
    /// (#1967), and names the button it really has.
    #[test]
    fn a_guest_loads_under_a_guests_rows_and_exit() {
        let account = loading_copy(false);
        assert_eq!(account.avatar_row, "Your avatar");
        assert_eq!(account.inventory_row, Some("Your inventory"));
        assert_eq!(account.abort_label, ABORT_BUTTON_LABEL);
        assert_eq!(account.abort_note, Some(ABORT_BUTTON_NOTE));
        assert!(account.retry_note.contains("continues with a default"));

        let guest = loading_copy(true);
        assert_eq!(guest.avatar_row, "Your visitor");
        assert_eq!(guest.inventory_row, None);
        assert_eq!(guest.abort_label, "Back to the sign-in screen");
        assert_eq!(guest.abort_note, None);
        assert!(
            !guest.abort_label.to_lowercase().contains("log out"),
            "a guest has nothing to log out of"
        );
        assert!(
            guest.retry_note.contains("sign-in screen"),
            "{}",
            guest.retry_note
        );
        assert!(
            guest.retry_note.contains(GUEST_ABORT_BUTTON_LABEL),
            "{}",
            guest.retry_note
        );
        for word in ["default", "record", "login", "log out", "sign in again"] {
            assert!(
                !guest.retry_note.contains(word),
                "a guest's retry note says {word}: {}",
                guest.retry_note
            );
        }
    }

    #[test]
    fn gate_elapsed_style_thresholds() {
        let th = crate::ui::theme::Theme::dark();
        // Fresh load → neutral (no suffix).
        assert_eq!(gate_elapsed_style(0.0, &th).1, "");
        assert_eq!(gate_elapsed_style(GATE_WARN_SECS - 0.1, &th).1, "");
        // Past the warn point → amber.
        assert_eq!(
            gate_elapsed_style(GATE_WARN_SECS, &th).1,
            " - slower than usual"
        );
        assert_eq!(
            gate_elapsed_style(GATE_STALL_SECS - 0.1, &th).1,
            " - slower than usual"
        );
        // Past the D critical stall threshold → red, but NOT the old
        // "stalled" wording: the retry budget runs ~10 minutes, so a slow
        // load is usually still progressing (#849).
        assert_eq!(
            gate_elapsed_style(GATE_STALL_SECS, &th).1,
            " - much longer than usual"
        );
    }

    /// THE SEQUENCE (#1232 f28): a visitor follows a link to somebody's
    /// world. That DID has published nothing - perhaps it is not even an
    /// account they use - so the DID-seeded default is synthesised and the
    /// loading row renders a green tick with no note at all. They arrive in
    /// a plausible-looking landscape and have no way to know nobody made
    /// it. The owner's OWN 404 is the zero-configuration homeworld and must
    /// stay exactly as wordless as it was.
    #[test]
    fn a_strangers_empty_repo_is_not_reported_as_a_finished_world() {
        let visited = record_row::<crate::pds::RoomRecord>(
            true,
            Some(FetchStatus::NotBuiltYet),
            None,
            None,
            0.0,
        );
        match visited {
            RowStatus::DoneWithNote(note) => {
                assert!(note.contains("haven't built"), "{note}");
            }
            _ => panic!("expected a noted success"),
        }

        // The owner's own first login: unchanged, and silent.
        assert!(matches!(
            record_row::<crate::pds::RoomRecord>(
                true,
                Some(FetchStatus::NotFound),
                None,
                None,
                0.0
            ),
            RowStatus::Done
        ));
        assert!(fallback_note(FetchStatus::NotFound).is_empty());

        // And it is not a FAILURE: nothing is amber, and nothing offers to
        // reset a repo whose only problem is being empty.
        assert!(!is_failure_fallback(FetchStatus::NotBuiltYet));
    }
}
