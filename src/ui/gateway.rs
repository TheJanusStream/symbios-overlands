//! Gateway destination picker (#748). Walking into a gateway zone
//! ([`GatewayMarker`]) opens a window listing the **room owner's** mutual
//! follows - visitors browse the owner's social neighbourhood, not their
//! own - with a search filter and a home row. Picking a destination
//! routes through the same [`UnsavedGuard`] flow as classic portals, with
//! `target_pos: None` so arrival resolves the destination record's
//! `default_landing` (#745).
//!
//! Lifecycle: [`watch_gateway_zone`] opens the window when somebody walks at
//! the front of a gateway, from a few metres out (#2074): the pane itself may
//! stand on a threshold or a flight of steps, and whoever walks at it means
//! it. The window stays until it is closed or the person has gone several
//! metres; meanwhile the walk stops at the pane ([`HeldAtGateway`]). Closing
//! it sets [`GatewayDismissed`], which keeps it closed until they have been
//! away that far.
//!
//! What it lists below the handle field is [`super::gateway_worlds`]; the word
//! over the arch is [`super::gateway_word`].

use avian3d::prelude::{CollidingEntities, LinearVelocity};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::avatar::BskyProfileCache;
use crate::guest::GuestVisit;
use crate::player::footing::Footing;
use crate::social::{MutualEntry, MutualsCache, MutualsState, request_mutuals};
use crate::state::{CurrentRoomDid, LocalPlayer, TravelingTo};
use crate::ui::avatar::draw_avatar_icon;
use crate::ui::chat::AVATAR_ICON_PX;
use crate::ui::unsaved_guard::{GuardedAction, UnsavedGuard};
use crate::world_builder::GatewayMarker;
use crate::world_builder::gateway::{HeldAt, HeldAtGateway};

use super::gateway_worlds::{Arranged, KnownWorlds, Settled, arrange, door_row, door_worlds};
use super::login::DoorWorlds;

/// Present while the destination picker is open. Carries the live search
/// text; the mutuals themselves stay in [`MutualsCache`].
#[derive(Resource, Default)]
pub struct GatewayPicker {
    pub search: String,
    /// Free-text destination (#1232 f24). The picker's reachable set is a
    /// function of a THIRD PARTY's follow graph - the room owner's mutuals -
    /// while its only text box filtered that list in memory under a
    /// "Search handle or name…" hint that promised a network lookup it
    /// never performed. A new account standing on its own gateway, which
    /// is precisely the user with no mutuals, saw a search box, an empty
    /// list and a Close button: nothing that could be travelled through.
    pub destination: String,
    /// Why the last attempt at `destination` was refused.
    pub destination_error: Option<String>,
    /// The rows' order as shown (#2074), held while the pointer is on the
    /// window.
    settled: Settled,
    /// Where the window was drawn last.
    drawn: Option<egui::Rect>,
}

/// In-flight `@handle` → DID resolve for the destination row.
///
/// A DID typed in full needs no lookup and goes straight to the guard; a
/// handle costs one `resolveHandle` round trip, which is what the login
/// form already spends before starting an OAuth dance for the same reason -
/// a typo fails in one request with a spelling hint instead of burning
/// the post-arrival record-fetch retry budget.
#[derive(Component)]
pub struct GatewayDestinationTask {
    /// What the user typed, kept as the label the travel carries (#1231
    /// f27) - they wrote the name, so it is the name they will recognise.
    typed: String,
    task: bevy::tasks::Task<Result<String, String>>,
}

/// The mutuals the picker lists, and how many a guest is not shown (#1970).
#[derive(Debug, PartialEq)]
pub(crate) struct GatewayRows<'a> {
    /// The rows, in the list's own order.
    pub rows: Vec<&'a MutualEntry>,
    /// Accounts left out of a guest's list because they asked apps not to
    /// show them to people who are not signed in, counted before the search
    /// filter so the note and the empty state do not move as the guest
    /// types. Always 0 for a signed-in viewer.
    pub hidden_from_guest: usize,
}

/// Which mutuals the picker lists (#1970): every one but the world's owner
/// and the viewer (both have rows of their own), narrowed by the search
/// `query` on handle or display name - and, for a `guest`, without the
/// accounts that asked not to be shown to people who are not signed in.
/// Bluesky's logged-out visibility setting asks apps not to SHOW such an
/// account, so even its handle in a list breaks it; a signed-in viewer's
/// list is unchanged. The portal's opt-out check still refuses a travel to
/// one that slips past ([`crate::guest::open_to_guests`]).
pub(crate) fn gateway_rows<'a>(
    mutuals: &'a [MutualEntry],
    owner_did: &str,
    self_did: Option<&str>,
    query: &str,
    guest: bool,
) -> GatewayRows<'a> {
    let query = query.to_lowercase();
    let mut hidden_from_guest = 0;
    let rows = mutuals
        .iter()
        // The owner's own room and your home row are already covered;
        // drop them from the list.
        .filter(|m| m.did != owner_did && Some(m.did.as_str()) != self_did)
        .filter(|m| {
            let hide = guest && m.opted_out;
            hidden_from_guest += usize::from(hide);
            !hide
        })
        .filter(|m| {
            query.is_empty()
                || m.handle.to_lowercase().contains(&query)
                || m.display_name
                    .as_deref()
                    .is_some_and(|n| n.to_lowercase().contains(&query))
        })
        .collect();
    GatewayRows {
        rows,
        hidden_from_guest,
    }
}

/// Present after the user closed the picker near its gateway. Cleared by
/// [`watch_gateway_zone`] once they have gone several metres from it, or to
/// another world, so the next walk-in opens the picker again.
#[derive(Resource)]
pub struct GatewayDismissed;

/// Open and close the picker by where the player is and where they are going,
/// and hold the walk at the pane while it is open (#2074).
///
/// Going into the pane itself opens it from any side, as it always did; from
/// the front, being on the way in a few metres before it does, and so does
/// pushing at a base too high to step on. Standing there does not, so a
/// visitor who arrives in front of a gateway is left alone.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn watch_gateway_zone(
    mut commands: Commands,
    players: Query<
        (
            &GlobalTransform,
            Option<&LinearVelocity>,
            Option<&CollidingEntities>,
            Option<&Footing>,
        ),
        With<LocalPlayer>,
    >,
    gateways: Query<(Entity, &GatewayMarker, &GlobalTransform)>,
    room: Option<Res<CurrentRoomDid>>,
    mut last_room: Local<Option<String>>,
    mut held: ResMut<HeldAtGateway>,
    picker: Option<Res<GatewayPicker>>,
    dismissed: Option<Res<GatewayDismissed>>,
    traveling: Option<Res<TravelingTo>>,
    guard: Option<Res<UnsavedGuard>>,
) {
    let Ok((body, velocity, touching, footing)) = players.single() else {
        held.set_if_neq(HeldAtGateway(None));
        return;
    };
    let velocity = velocity.map_or(Vec3::ZERO, |v| v.0);
    let pushes = footing.and_then(Footing::pushes);
    // Closed in another world: a visitor lands within reach of the next
    // world's own gateway, and that one has not been closed.
    let room = room.as_deref().map(|room| room.0.as_str());
    let moved = last_room.as_deref() != room;
    if moved {
        *last_room = room.map(str::to_owned);
    }

    let mut nearest: Option<(f32, HeldAt)> = None;
    let mut walks_in = false;
    for (entity, gateway, at) in &gateways {
        let seen = gateway.seen_from(at, body.translation());
        let touches = touching.is_some_and(|touching| touching.contains(&entity));
        if !touches && !seen.still_near() {
            continue;
        }
        walks_in |= touches || seen.opens_to(velocity, pushes);
        let distance = if touches { 0.0 } else { seen.distance() };
        if nearest.is_none_or(|(least, _)| distance < least) {
            let (gateway, at) = (*gateway, *at);
            nearest = Some((distance, HeldAt { gateway, at }));
        }
    }

    held.set_if_neq(HeldAtGateway(
        nearest.map(|(_, at)| at).filter(|_| picker.is_some()),
    ));
    if nearest.is_none() && picker.is_some() {
        commands.remove_resource::<GatewayPicker>();
    }
    let dismissed = dismissed.is_some();
    if dismissed && (nearest.is_none() || moved) {
        commands.remove_resource::<GatewayDismissed>();
    }
    // Open unless suppressed: an in-flight travel, a pending unsaved-edits
    // prompt, or a window closed and not yet walked away from.
    if walks_in && picker.is_none() && !dismissed && traveling.is_none() && guard.is_none() {
        commands.insert_resource(GatewayPicker::default());
    }
}

/// Small re-open chip while the player is still near a gateway whose picker
/// they closed (#842): the only way back in used to be walking off and back
/// ([`GatewayDismissed`]). Registered behind
/// `resource_exists::<GatewayDismissed>`, whose presence already implies
/// "still near".
pub fn gateway_reopen_chip_ui(
    mut commands: Commands,
    mut contexts: EguiContexts,
    picker: Option<Res<GatewayPicker>>,
    traveling: Option<Res<TravelingTo>>,
    guard: Option<Res<UnsavedGuard>>,
) {
    if picker.is_some() || traveling.is_some() || guard.is_some() {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    egui::Window::new("gateway-reopen-chip")
        .title_bar(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -24.0])
        .show(ctx, |ui| {
            if ui.button("⌖ Gateway - choose a destination").clicked() {
                commands.remove_resource::<GatewayDismissed>();
                commands.insert_resource(GatewayPicker::default());
            }
        });
}

/// Render the destination picker. Registered behind
/// `resource_exists::<GatewayPicker>`.
#[allow(clippy::too_many_arguments)]
pub fn gateway_picker_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    mut picker: ResMut<GatewayPicker>,
    mut mutuals: ResMut<MutualsCache>,
    current_room: Option<Res<CurrentRoomDid>>,
    session: Option<Res<AtprotoSession>>,
    guest: Option<Res<GuestVisit>>,
    profile_cache: Res<BskyProfileCache>,
    time: Res<Time>,
    resolve_tasks: Query<(), With<GatewayDestinationTask>>,
    mut known: ResMut<KnownWorlds>,
    mut front_door: Option<ResMut<DoorWorlds>>,
) {
    // Guarded-dirty (#879, generalised by #1274 f177): the widgets below take
    // `&mut` fields of this resource, and `ResMut::deref_mut` stamps the change
    // tick on ACCESS - so drawing the window marked it changed on every frame
    // whether or not anybody typed. Nothing reads this resource's change tick
    // today, and copying its strings in and out each frame to find that out
    // would cost more than the tick does. If a consumer is ever added, call
    // `set_changed()` on a real edit rather than deleting this line.
    if picker.is_added() {
        known.bypass_change_detection().opened();
        if let Some(front_door) = front_door.as_mut() {
            front_door.ask_again();
        }
    }
    let picker = picker.bypass_change_detection();
    let known = known.bypass_change_detection();
    let Some(room) = current_room.as_deref() else {
        return;
    };
    let owner_did = room.0.clone();
    request_mutuals(
        &mut commands,
        &mut mutuals,
        &owner_did,
        time.elapsed_secs_f64(),
    );

    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    // One deferred travel per frame at most; resolved after the window
    // closure so the borrow of `picker` stays simple.
    // The DID AND the name the row rendered (#1231 f27): the profile
    // cache is filled by peer-driven fetches only, so a mutual the viewer
    // has never shared a room with is not in it - and the overlay one
    // click after "@alice" said `did:plc:abcdefgh…` for the same person.
    let mut travel_to: Option<(String, String)> = None;
    /// Reserved width of the destination row's Go button, so the text
    /// field beside it does not resize as the button enables.
    const GO_BUTTON_WIDTH: f32 = 44.0;
    let mut go_to: Option<String> = None;
    let mut door_to: Option<(String, String)> = None;
    let mut retry_mutuals = false;
    let mut close = false;
    // Nothing moves under a pointer that is in use on the window; one that only
    // lay where the window opened holds nothing up.
    let pointing = ctx
        .pointer_latest_pos()
        .zip(picker.drawn)
        .is_some_and(|(pointer, window)| window.contains(pointer))
        && ctx.input(|i| i.pointer.time_since_last_movement()) < 3.0;
    let mut seen: Vec<String> = Vec::new();

    let window = egui::Window::new("Gateway")
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -64.0])
        .resizable(false)
        .collapsible(false)
        .fixed_size([380.0, 0.0])
        .show(ctx, |ui| {
            // The free-text row FIRST (#1232 f24): it is the only control
            // on this window that can reach somebody outside the room
            // owner's follow graph, and it used to not exist.
            ui.label("Go to a handle or DID:");
            let resolving = !resolve_tasks.is_empty();
            ui.horizontal(|ui| {
                let entry = crate::ui::affordances::text_edit_enabled(
                    ui,
                    !resolving,
                    "Looking up that handle - the field unlocks when it resolves",
                    egui::TextEdit::singleline(&mut picker.destination)
                        .hint_text("@alice.bsky.social")
                        .desired_width(ui.available_width() - GO_BUTTON_WIDTH),
                );
                let entered =
                    entry.lost_focus() && entry.ctx.input(|i| i.key_pressed(egui::Key::Enter));
                // Two different reasons disable this, so the hover has to
                // say WHICH (#1289) - "enter a handle" while a lookup is in
                // flight would be wrong, and the spinner below is the only
                // other cue for the resolving case.
                let go_blocked = if resolving {
                    Some("Looking up that handle - this will enable when it resolves")
                } else if picker.destination.trim().is_empty() {
                    Some("Enter a handle or DID to travel to")
                } else {
                    None
                };
                let go = ui
                    .add_enabled(go_blocked.is_none(), egui::Button::new("Go"))
                    .on_disabled_hover_text(go_blocked.unwrap_or_default());
                if go.clicked() || entered {
                    go_to = Some(picker.destination.trim().to_owned());
                }
            });
            if resolving {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Looking up that handle…");
                });
            }
            if let Some(error) = &picker.destination_error {
                ui.colored_label(crate::ui::theme::current(ui.ctx()).status.error, error);
            }

            ui.separator();
            ui.label("…or pick a world:");
            ui.add_space(4.0);
            crate::ui::affordances::text_edit(
                ui,
                egui::TextEdit::singleline(&mut picker.search)
                    // "Filter this list", not "Search" (#1232 f24): it has
                    // only ever matched the rows already fetched, and the
                    // old hint promised a lookup that never happened.
                    .hint_text("Filter this list…")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);

            // Home row - always available when away from home, above the
            // scroll list so it never has to be searched for.
            if let Some(s) = session.as_deref()
                && s.did != owner_did
            {
                ui.horizontal(|ui| {
                    draw_avatar_icon(
                        ui,
                        Some(s.did.as_str()),
                        Some(s.handle.as_str()),
                        &profile_cache,
                        AVATAR_ICON_PX,
                    );
                    ui.monospace(format!("@{} - home", s.handle));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Go").clicked() {
                            travel_to = Some((s.did.clone(), format!("@{}", s.handle)));
                        }
                    });
                });
                ui.separator();
            }

            let self_did = session.as_deref().map(|s| s.did.as_str());
            let mut people = GatewayRows {
                rows: Vec::new(),
                hidden_from_guest: 0,
            };
            let mut listed = false;
            match mutuals.get(&owner_did).map(|c| &c.state) {
                None | Some(MutualsState::Loading) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Looking up who this world's owner knows…");
                    });
                }
                Some(MutualsState::Failed(reason)) => {
                    // Plain language, and the raw chain stays in the log
                    // (#1232 f284): `app.bsky.graph.getFollows => 429` is a
                    // lexicon name on a control an ordinary visitor operates.
                    ui.colored_label(
                        crate::ui::theme::current(ui.ctx()).status.error,
                        crate::social::mutuals_error(reason),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Retrying shortly…");
                        if ui.small_button("Retry now").clicked() {
                            retry_mutuals = true;
                        }
                    });
                }
                Some(MutualsState::Ready(list)) => {
                    listed = true;
                    people = gateway_rows(
                        &list.mutuals,
                        &owner_did,
                        self_did,
                        &picker.search,
                        guest.is_some(),
                    );
                    if list.truncated {
                        ui.small("Large following - list may be incomplete.");
                    }
                    // The list a guest sees is shorter than the owner's
                    // mutuals, and says so rather than passing for all of
                    // them (#1970). Who was left out is the one thing it
                    // must not say.
                    if people.hidden_from_guest > 0 {
                        ui.small(GUEST_HIDDEN_NOTE);
                    }
                }
            }
            picker.settled.settle(known, &people.rows, pointing);
            let Arranged {
                people,
                door,
                without,
            } = arrange(
                people.rows,
                &picker.settled,
                door_worlds(
                    guest.is_some(),
                    front_door.as_mut().map(|worlds| worlds.reborrow()),
                ),
                &[owner_did.as_str(), self_did.unwrap_or_default()],
                &picker.search,
            );
            if listed && people.is_empty() && door.is_empty() && without.is_empty() {
                // Every empty state says the way out (#1232 f24): the row
                // above.
                ui.label(if picker.search.is_empty() {
                    "Nobody to list here yet - enter a handle above to go \
                     somewhere."
                } else {
                    "Nothing matches that filter - enter a handle above to go \
                     somewhere else."
                });
            }

            // The list grows with the screen (#834), and takes the height it
            // is given: this window has none of its own, and a scroll area in
            // one shows two rows (#2074). Under a quarter of the screen, so
            // that the gateway and whoever stands in it stay in sight.
            let list_cap = (ui.ctx().content_rect().height() * 0.22).clamp(96.0, 320.0);
            egui::ScrollArea::vertical()
                .max_height(list_cap)
                .min_scrolled_height(list_cap)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let mut person = |ui: &mut egui::Ui, m: &MutualEntry| {
                        let (go, visible) = person_row(ui, m, &profile_cache);
                        if go {
                            travel_to = Some((m.did.clone(), format!("@{}", m.handle)));
                        }
                        if visible {
                            seen.push(m.did.clone());
                        }
                    };
                    if !people.is_empty() {
                        ui.small("People this world's owner knows");
                    }
                    for m in people {
                        person(ui, m);
                    }
                    if !door.is_empty() {
                        ui.add_space(6.0);
                        ui.small(DOOR_HEADING);
                        for world in door {
                            if door_row(ui, world) {
                                door_to = Some((world.did.to_owned(), world.name.to_owned()));
                            }
                        }
                    }
                    if !without.is_empty() {
                        ui.add_space(6.0);
                        ui.small("They have not built a world yet");
                    }
                    for m in without {
                        person(ui, m);
                    }
                });

            ui.add_space(6.0);
            if ui.button("Close").clicked() {
                close = true;
            }
        });
    picker.drawn = window.map(|window| window.response.rect);
    known.want(seen);
    let mut travel_to = travel_to.or(door_to);

    if retry_mutuals {
        // Dropping the slot is the whole retry: `request_mutuals` runs at
        // the top of this system and dispatches whenever there is no slot.
        mutuals.forget(&owner_did);
    }

    // The free-text destination (#1232 f24). Validated by the login form's
    // own `validate_destination` - the two surfaces that ask "where do you
    // want to go" agree on what an answer looks like - and a handle costs
    // one `resolveHandle` round trip before the guard flow starts.
    if let Some(typed) = go_to {
        picker.destination_error = None;
        match crate::ui::login::validation::validate_destination(&typed) {
            Err(message) => picker.destination_error = Some(message),
            // Blank is "your own world", which the home row above already
            // offers by name; the Go button is disabled on empty input, so
            // this arm is only reachable via an all-whitespace entry.
            Ok(crate::ui::login::validation::Destination::Home) => {
                picker.destination_error = Some(String::from(
                    "Enter a handle or DID - the home row above goes home.",
                ));
            }
            Ok(crate::ui::login::validation::Destination::Did(did)) => {
                travel_to = Some((did.clone(), did));
            }
            Ok(crate::ui::login::validation::Destination::Handle(handle)) => {
                let lookup = handle.clone();
                let task = bevy::tasks::IoTaskPool::get().spawn(async move {
                    let fut = async {
                        let http = crate::config::http::default_client();
                        crate::pds::resolve_handle(&http, &lookup).await
                    };
                    crate::config::http::run_or(
                        fut,
                        Err(crate::config::http::timed_out("handle lookup")),
                    )
                    .await
                });
                commands.spawn(GatewayDestinationTask {
                    typed: format!("@{handle}"),
                    task,
                });
            }
        }
    }

    if let Some((target_did, target_label)) = travel_to {
        // Same guard flow as walking into a classic portal: the guard owns
        // the unsaved-edits question and then calls `begin_portal_travel`.
        // `target_pos: None` = arrive at the destination's default landing.
        commands.insert_resource(UnsavedGuard::new(GuardedAction::PortalTravel {
            via: crate::ui::unsaved_guard::TravelVia::Gateway,
            target_did,
            target_label: Some(target_label),
            target_pos: None,
        }));
        commands.remove_resource::<GatewayPicker>();
        // Suppress re-opening while still overlapping this gate (e.g. the
        // guard's "Stay here" path); walking out clears it.
        commands.insert_resource(GatewayDismissed);
    } else if close {
        commands.remove_resource::<GatewayPicker>();
        commands.insert_resource(GatewayDismissed);
    }
}

/// Over the front door's worlds in the window. True of every one of them, as
/// the door's own line is (#1984).
const DOOR_HEADING: &str = "Worlds to visit, built by AI agents";

/// One person's row: whether its button was pressed, and whether the row is
/// on screen.
fn person_row(
    ui: &mut egui::Ui,
    m: &MutualEntry,
    profile_cache: &BskyProfileCache,
) -> (bool, bool) {
    let row = ui.horizontal(|ui| {
        draw_avatar_icon(
            ui,
            Some(m.did.as_str()),
            Some(m.handle.as_str()),
            profile_cache,
            AVATAR_ICON_PX,
        );
        // Handle first, display name after (#1222 f295). The handle is
        // verified by the network; the display name is whatever its owner
        // typed, and rendering the spoofable field large with the verified
        // one greyed beside it inverted the trust order the rest of the app
        // gets right - a display name set to somebody else's handle produced
        // a row that read as that person. Chat and the People roster show
        // only the verified handle; this surface is the one strangers browse.
        ui.monospace(format!("@{}", m.handle));
        if let Some(name) = &m.display_name {
            ui.label(egui::RichText::new(name).weak());
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.button("Go").clicked()
        })
        .inner
    });
    (row.inner, ui.is_rect_visible(row.response.rect))
}

/// The note under a guest's mutuals list when accounts were left out of it
/// (#1970).
const GUEST_HIDDEN_NOTE: &str =
    "Accounts that asked not to be shown to guests, or could not be checked, are left out.";

/// Drain a finished destination lookup into the same guard flow every
/// other travel takes (#1232 f24).
///
/// A picker that has closed under the task - the player walked out of the
/// zone, or picked a mutual instead - takes the result nowhere: a travel
/// nobody is still asking for must not fire.
pub fn poll_gateway_destination(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut GatewayDestinationTask)>,
    picker: Option<ResMut<GatewayPicker>>,
) {
    let mut picker = picker;
    for (entity, mut lookup) in tasks.iter_mut() {
        let Some(result) = bevy::tasks::futures_lite::future::block_on(
            bevy::tasks::futures_lite::future::poll_once(&mut lookup.task),
        ) else {
            continue;
        };
        commands.entity(entity).despawn();
        let Some(picker) = picker.as_deref_mut() else {
            continue;
        };
        match result {
            Ok(did) => {
                commands.insert_resource(UnsavedGuard::new(GuardedAction::PortalTravel {
                    via: crate::ui::unsaved_guard::TravelVia::Gateway,
                    target_did: did,
                    // What the user typed, which is the name they will
                    // recognise on the overlay that follows (#1231 f27).
                    target_label: Some(lookup.typed.clone()),
                    target_pos: None,
                }));
                commands.remove_resource::<GatewayPicker>();
                commands.insert_resource(GatewayDismissed);
            }
            Err(reason) => {
                warn!("gateway destination lookup failed: {reason}");
                picker.destination_error = Some(destination_lookup_error(&reason));
            }
        }
    }
}

/// Plain language for a failed destination lookup (#1232 f24).
///
/// `resolve_handle`'s errors are XRPC chains, and this row is on the same
/// surface as the mutuals list whose lexicon leak #1232 f284 is about -
/// so it does not get to grow one of its own.
pub fn destination_lookup_error(raw: &str) -> String {
    if raw.contains("timed out") {
        return String::from("That lookup timed out - check your connection and try again.");
    }
    String::from("No account with that handle - check the spelling.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::login::validation::{Destination, validate_destination};

    /// THE SEQUENCE (#1232 f24): a visitor stands on a gateway, types a
    /// friend's handle into "Search handle or name…" and gets "No
    /// matches." The friend exists - they are simply not a mutual follow
    /// of whoever owns this room, and the box never performed a lookup at
    /// all. A new account on its own gateway, which is exactly the user
    /// with no mutuals, saw a search box, an empty list and a Close
    /// button: nothing that could be travelled through.
    ///
    /// The row asks the same question the login form asks, through the
    /// same validator, so the two cannot drift on what an answer is.
    #[test]
    fn the_destination_row_takes_the_same_answers_the_login_form_takes() {
        assert_eq!(
            validate_destination("@alice.bsky.social"),
            Ok(Destination::Handle("alice.bsky.social".into())),
            "a handle is resolved before the guard flow starts"
        );
        assert_eq!(
            validate_destination("did:plc:abcdefgh"),
            Ok(Destination::Did("did:plc:abcdefgh".into())),
            "a DID typed in full costs no lookup"
        );
        // A typo fails here with a spelling hint rather than becoming a
        // travel to nowhere.
        assert!(validate_destination("not a handle").is_err());
        assert_eq!(validate_destination("   "), Ok(Destination::Home));
    }

    fn mutual(did: &str, handle: &str, name: Option<&str>, opted_out: bool) -> MutualEntry {
        MutualEntry {
            did: did.into(),
            handle: handle.into(),
            display_name: name.map(str::to_owned),
            opted_out,
        }
    }

    fn dids(rows: &GatewayRows<'_>) -> Vec<String> {
        rows.rows.iter().map(|m| m.did.clone()).collect()
    }

    /// **A guest's list leaves out the accounts that asked not to be shown
    /// to people who are not signed in; a signed-in viewer's does not**
    /// (#1970). Bluesky's logged-out visibility setting asks apps not to
    /// SHOW such an account, and a row is its handle, name and picture.
    #[test]
    fn a_guest_is_not_shown_the_accounts_that_opted_out() {
        let list = vec![
            mutual("did:plc:amy", "amy.example", Some("Amy"), false),
            mutual("did:plc:bob", "bob.example", Some("Bob"), true),
            mutual("did:plc:cat", "cat.example", None, false),
        ];
        let guest = gateway_rows(&list, "did:plc:owner", None, "", true);
        assert_eq!(dids(&guest), vec!["did:plc:amy", "did:plc:cat"]);
        assert_eq!(guest.hidden_from_guest, 1);

        let signed_in = gateway_rows(&list, "did:plc:owner", Some("did:plc:me"), "", false);
        assert_eq!(
            dids(&signed_in),
            vec!["did:plc:amy", "did:plc:bob", "did:plc:cat"],
            "a signed-in viewer's list changed"
        );
        assert_eq!(signed_in.hidden_from_guest, 0);

        // A search cannot bring a hidden account back, by handle or name,
        // and the count does not move as the guest types.
        for query in ["bob", "BOB.example", "Bob"] {
            let searched = gateway_rows(&list, "did:plc:owner", None, query, true);
            assert!(searched.rows.is_empty(), "{query}");
            assert_eq!(searched.hidden_from_guest, 1, "{query}");
        }
        assert_eq!(
            dids(&gateway_rows(
                &list,
                "did:plc:owner",
                Some("did:plc:me"),
                "Bob",
                false
            )),
            vec!["did:plc:bob"]
        );
    }

    /// The rules the filter already held still hold, for both viewers: the
    /// world's owner and the viewer have rows of their own and are not
    /// listed, and the search matches handle or display name, ignoring
    /// case. An owner or self that opted out is not counted as hidden: it
    /// was never going to be a row.
    #[test]
    fn the_owner_self_and_search_rules_hold_for_every_viewer() {
        let list = vec![
            mutual("did:plc:owner", "owner.example", None, true),
            mutual("did:plc:me", "me.example", None, false),
            mutual("did:plc:amy", "amy.example", Some("Amy Pond"), false),
            mutual("did:plc:zed", "zed.example", None, false),
        ];
        for guest in [false, true] {
            let me = (!guest).then_some("did:plc:me");
            let all = gateway_rows(&list, "did:plc:owner", me, "", guest);
            let expected: Vec<&str> = if guest {
                // A guest has no account, so nobody in the list is "self".
                vec!["did:plc:me", "did:plc:amy", "did:plc:zed"]
            } else {
                vec!["did:plc:amy", "did:plc:zed"]
            };
            assert_eq!(dids(&all), expected, "guest {guest}");
            assert_eq!(all.hidden_from_guest, 0, "guest {guest}");
            assert_eq!(
                dids(&gateway_rows(&list, "did:plc:owner", me, "POND", guest)),
                vec!["did:plc:amy"],
                "a display name matches, any case (guest {guest})"
            );
            assert_eq!(
                dids(&gateway_rows(&list, "did:plc:owner", me, "zed.ex", guest)),
                vec!["did:plc:zed"],
                "a handle matches (guest {guest})"
            );
            assert!(
                gateway_rows(&list, "did:plc:owner", me, "owner", guest)
                    .rows
                    .is_empty(),
                "the owner is never a row (guest {guest})"
            );
        }
    }

    /// And a lookup that fails says so in English. This row shares a
    /// surface with the mutuals list whose lexicon leak #1232 f284 is
    /// about, so it does not get to grow one of its own.
    #[test]
    fn a_failed_destination_lookup_does_not_leak_the_chain() {
        for raw in [
            "resolveHandle => 400 Bad Request",
            "handle lookup timed out after 30s",
        ] {
            let shown = destination_lookup_error(raw);
            assert!(
                !shown.contains("=>") && !shown.contains("resolveHandle"),
                "{shown}"
            );
            assert!(shown.ends_with('.'), "{shown}");
        }
        assert_ne!(
            destination_lookup_error("resolveHandle => 400"),
            destination_lookup_error("handle lookup timed out after 30s")
        );
    }
}
