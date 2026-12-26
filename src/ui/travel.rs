//! Travel visibility (#842): the in-flight overlay and the portal
//! approach prompt.
//!
//! Portal travel used to be invisible - [`TravelingTo`] suppressed every
//! drive system with zero on-screen sign, and classic portals never said
//! WHERE they lead while committing travel on mere collider contact.
//! This module adds the two read-only surfaces:
//!
//! * [`travel_overlay_ui`] - a card while a travel is in flight:
//!   destination name, spinner, elapsed seconds. It covers BOTH halves of
//!   the journey (#1231 f20) - the record fetch, which a *Cancel travel*
//!   button can give up on, and the terrain regen plus world compile that
//!   follow it, behind a veil, because the alternative was watching the
//!   destination assemble from inside the ground.
//! * [`portal_prompt_ui`] - a bottom-center line while the player is
//!   NEAR (not yet touching) an inter-room portal, naming the
//!   destination before contact commits the travel.
//!
//! Destination naming goes through [`travel_label`]: the name the surface
//! that started the travel already had, else the bsky profile cache, else
//! the DID's head - all of it spelled by
//! [`PeerLabel`](crate::network::presence::PeerLabel), the app's one
//! naming ladder.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::avatar::BskyProfileCache;
use crate::guest::GuestVisit;
use crate::network::presence::travel_label;
use crate::state::{CurrentRoomDid, LocalPlayer, TravelPhase, TravelingTo};
use crate::ui::unsaved_guard::{GuardedAction, TravelVia, UnsavedGuard};
use crate::world_builder::PortalMarker;

/// How close (m) the player must be to a portal for the approach prompt.
/// Comfortably outside the portal colliders the themes build (~1-2 m
/// half-extents), so the prompt appears before contact commits.
pub(crate) const PORTAL_PROMPT_RADIUS_M: f32 = 7.0;

/// Opacity of the veil painted over the scene while the destination is
/// still being built. Not fully opaque on purpose - the world coming up
/// underneath is the progress cue the compile itself cannot give.
const ARRIVAL_VEIL_ALPHA: f32 = 0.88;

/// How long nothing is said of a journey whose end is seen already (s).
const QUIET_SECS: f64 = 4.0;

/// How long it takes to lift once the world stands (s).
const VEIL_LIFTS_SECS: f32 = 0.35;

/// The veil over a world that is still being built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Veil {
    /// The colour the opening one went through gives it, if it gives one
    /// (#2102).
    colour: Option<[f32; 3]>,
    /// How much of it is left, 1 while the world is built.
    left: f32,
}

impl Veil {
    /// The veil after `passed` seconds more of a journey in `phase`.
    fn after(
        was: Option<Self>,
        phase: Option<TravelPhase>,
        colour: Option<[f32; 3]>,
        passed: f32,
    ) -> Option<Self> {
        match phase {
            Some(TravelPhase::Building | TravelPhase::Rebuilding) => Some(Self {
                // The passage may be over before the building is.
                colour: colour.or(was.filter(|was| was.left >= 1.0).and_then(|was| was.colour)),
                left: 1.0,
            }),
            _ => was
                .map(|was| Self {
                    left: was.left - passed / VEIL_LIFTS_SECS,
                    ..was
                })
                .filter(|veil| veil.left > 0.0),
        }
    }
}

/// The veil (#1231 f20). Until the arrival gate existed the player was
/// released at the landing pose the frame the RECORD landed - `y = 0`
/// for a gateway hop, frequently below the terrain still standing where
/// they left - and the destination materialised around them over
/// several seconds. Freezing them there without a veil would only trade
/// a moving underground camera for a still one.
///
/// It comes at once, with the world it hides, and lifts softly.
fn hang_veil(
    contexts: &mut EguiContexts,
    veil: &mut Option<Veil>,
    phase: Option<TravelPhase>,
    colour: Option<[f32; 3]>,
    passed: f32,
) {
    *veil = Veil::after(*veil, phase, colour, passed);
    let Some(veil) = *veil else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let colour = veil.colour.map_or_else(
        || crate::ui::theme::current(ctx).backdrop_bottom,
        |colour| {
            let [r, g, b] = colour.map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8);
            egui::Color32::from_rgb(r, g, b)
        },
    );
    ctx.layer_painter(egui::LayerId::background()).rect_filled(
        ctx.viewport_rect(),
        0.0,
        colour.gamma_multiply(ARRIVAL_VEIL_ALPHA * veil.left),
    );
}

/// What the overlay says for a travel in `phase` heading to `name`.
///
/// Pure so the two halves' wording is testable, and separate sentences
/// because they are separate waits: one is a request to somebody else's
/// server, the other is this machine building a world.
pub(crate) fn travel_headline(phase: TravelPhase, name: &str) -> String {
    match phase {
        TravelPhase::Fetching => format!("Traveling to {name}'s world…"),
        TravelPhase::Building => format!("Building {name}'s world…"),
        // The outside-media switch (#1976): no journey, the same world.
        TravelPhase::Rebuilding => format!("Rebuilding {name}'s world…"),
    }
}

/// [`travel_headline`] for a destination named to nobody (#1970): a guest's
/// travel to a world whose owner asked apps not to show their account to
/// people who are not signed in. No name, no identifier.
pub(crate) fn unnamed_travel_headline(phase: TravelPhase) -> &'static str {
    match phase {
        TravelPhase::Fetching => "Traveling to another world…",
        TravelPhase::Building => "Building another world…",
        TravelPhase::Rebuilding => "Rebuilding this world…",
    }
}

/// Always-on-top in-flight card while [`TravelingTo`] exists: where we
/// are going, a spinner, and how long the journey has been running. The
/// `Local` start stamp arms on the rising edge and clears when the
/// travel resolves either way.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn travel_overlay_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    traveling: Option<Res<TravelingTo>>,
    tasks: Query<Entity, With<crate::player::PortalTravelTask>>,
    profile_cache: Res<BskyProfileCache>,
    // The verified handles of the worlds this session knows (#1976): a
    // rebuild in place carries no label of its own, and the world being
    // rebuilt is the one the account chip already names this way.
    world_names: Res<WorldNames>,
    // Whether a rebuild of this world is under way, and which world it is
    // (#1976): a cancelled journey goes on holding the player for it.
    // And whether a guest travels (#1970), who is not told the name of a
    // world whose owner is not open to guests.
    (compiled, room, guest): (
        Option<Res<crate::world_builder::WorldCompiled>>,
        Option<Res<crate::state::CurrentRoomDid>>,
        Option<Res<GuestVisit>>,
    ),
    (passage, seeing): (
        Option<Res<crate::crossing::journey::Passage>>,
        Option<Res<crate::crossing::see_through::SeeThrough>>,
    ),
    time: Res<Time>,
    (mut started_at, mut veil): (Local<Option<f64>>, Local<Option<Veil>>),
) {
    let covered = seeing.is_some_and(|seeing| seeing.covers());
    hang_veil(
        &mut contexts,
        &mut veil,
        // Where what is to come stands before one's eyes there is nothing to
        // veil (#2102).
        traveling
            .as_deref()
            .filter(|_| !covered)
            .map(|travel| travel.phase),
        passage.and_then(|passage| passage.curtain),
        time.delta_secs(),
    );
    let Some(traveling) = traveling.as_deref() else {
        *started_at = None;
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let started = *started_at.get_or_insert(now);

    // A second or two on the way through an opening, with the place before
    // one's eyes, needs no word about it.
    if covered && now - started < QUIET_SECS {
        return;
    }

    let headline = if guest.is_some() && world_names.hidden_for_guest(&traveling.target_did) {
        unnamed_travel_headline(traveling.phase).to_owned()
    } else {
        let destination = travel_label(
            &profile_cache,
            &traveling.target_did,
            traveling
                .target_label
                .as_deref()
                .or_else(|| world_names.get(&traveling.target_did)),
        );
        travel_headline(traveling.phase, &destination)
    };
    egui::Window::new("travel-overlay")
        .title_bar(false)
        .resizable(false)
        // Interactable for the Cancel button (#1231 f25). It claims only
        // this small card's rect for pointer input; the avatar is parked
        // for the duration either way, so the camera gating that costs is
        // not gating anything the player could be doing.
        .anchor(egui::Align2::CENTER_TOP, [0.0, 48.0])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("{headline} ({:.0}s)", (now - started).max(0.0)));
            });
            match traveling.phase {
                // A fetch can outlast a minute - `fetch_room_record`
                // resolves the DID and then reads the record, each under
                // its own 30 s bound - and the player sits motionless for
                // all of it. #1129 established that a stalled network
                // operation must be escapable; this was the one that
                // wasn't, and the target-match guard in
                // `poll_portal_travel_tasks` already makes a late-arriving
                // result harmless.
                TravelPhase::Fetching => {
                    if ui
                        .button("Cancel travel")
                        .on_hover_text("Stay where you are and keep playing")
                        .clicked()
                    {
                        for entity in tasks.iter() {
                            commands.entity(entity).despawn();
                        }
                        crate::player::end_journey_unarrived(
                            &mut commands,
                            compiled.is_some(),
                            room.as_deref().map(|room| room.0.as_str()),
                        );
                        // The same brief cooldown the failure arm sets, so
                        // the portal the player is still standing in does
                        // not immediately pull them back through.
                        commands.insert_resource(crate::player::PortalCooldown {
                            until_secs: now + crate::player::PORTAL_COOLDOWN_SECS,
                        });
                    }
                }
                // Nothing to cancel: the record is installed and the world
                // being left no longer exists. Saying what the wait is for
                // is all that is owed, and it is what the loading screen
                // says for the same work - a rebuild in place (#1976) is the
                // same work.
                TravelPhase::Building | TravelPhase::Rebuilding => {
                    ui.label(
                        egui::RichText::new("Terrain and props - this can pause for a moment.")
                            .small()
                            .color(crate::ui::theme::current(ui.ctx()).text_weak),
                    );
                }
            }
        });
}

/// Why "Travel to my world" is unavailable, or `None` (#1232 f251).
///
/// Pure, and it exists because the account chip is the ONLY route home
/// that does not require walking into a gateway collider. The gateway
/// picker's home row lives inside a window that exists only while the
/// player overlaps a `GatewayMarker` sensor - and a landmark link can put
/// the arrival anywhere, with no map, compass or marker pointing at the
/// gate. A first-time visitor who could not find their way back had one
/// exit, and it was Log out.
///
/// Disabled with a reason rather than hidden, the #851 idiom the World
/// Editor button and the People *Visit* button already follow: an absent
/// control cannot carry a tooltip, and "you are already home" is a
/// perfectly good thing to say out loud.
pub fn home_travel_blocked(
    already_home: bool,
    traveling: Option<TravelPhase>,
    guard_open: bool,
) -> Option<&'static str> {
    if already_home {
        return Some("You are already in your own world");
    }
    match traveling {
        Some(TravelPhase::Rebuilding) => return Some(crate::state::WORLD_REBUILDING_REASON),
        Some(_) => return Some("Finish or cancel the current travel first"),
        None => {}
    }
    if guard_open {
        return Some("Answer the unsaved-edits prompt first");
    }
    None
}

/// Verified names for the inter-room portals this room contains (#1231
/// f27).
///
/// The approach prompt is the safety affordance that lets a player decide
/// whether to keep walking, and for anybody they have not already met it
/// read as a hex string: a classic portal carries a DID and nothing else,
/// and `BskyProfileCache` is filled only by peer-driven fetches, so it was
/// never going to have the answer.
///
/// The lookup is [`crate::pds::resolve_did_handle`] - the bidirectionally
/// verified one #1227 built, not `getProfile`'s claim - because this is a
/// prompt about whether to enter a stranger's world, and a prompt that can
/// be made to print somebody else's name is worse than one that prints an
/// identifier.
///
/// A key's presence means "asked"; its value is the answer so far. A
/// lookup that fails settles as `None` and is never retried, exactly as
/// [`crate::ui::login::entry::resolve_boot_destination`] settles: retrying
/// in a loop against somebody else's directory service is not a thing a
/// prompt should do.
///
/// **A guest is not told the name of a world whose owner is not open to
/// guests** (#1970). A guest's lookup for a portal runs the opt-out check
/// first ([`crate::guest::open_to_guests`], the door's and the portal's own,
/// failing closed); a refusal looks no name up and marks the world hidden
/// instead, so [`Self::get`] stays `None` for it and the prompt and the
/// overlay name nobody.
#[derive(Resource, Default)]
pub struct WorldNames {
    names: std::collections::HashMap<String, Option<String>>,
    /// Worlds a guest's lookup found closed to guests (#1970).
    hidden_for_guest: std::collections::HashSet<String>,
}

/// How many worlds one session will name. A room's portals are authored by
/// its owner and bounded by the record's placement cap, but travel
/// accumulates rooms - so the map is bounded like the profile cache beside
/// it, and past the cap every reader falls back to the DID.
const MAX_WORLD_NAMES: usize = 64;

impl WorldNames {
    /// The verified handle for `did`, if one has landed.
    pub fn get(&self, did: &str) -> Option<&str> {
        self.names.get(did).and_then(Option::as_deref)
    }

    /// Whether a guest's lookup found `did`'s owner not open to guests
    /// (#1970): its world is named to nobody.
    pub fn hidden_for_guest(&self, did: &str) -> bool {
        self.hidden_for_guest.contains(did)
    }

    fn asked(&self, did: &str) -> bool {
        self.names.contains_key(did)
    }

    /// Settle one lookup's answer.
    fn settle(&mut self, did: String, answer: WorldNameAnswer) {
        match answer {
            WorldNameAnswer::Named(name) => {
                self.names.insert(did, name);
            }
            WorldNameAnswer::HiddenForGuest => {
                self.names.insert(did.clone(), None);
                self.hidden_for_guest.insert(did);
            }
        }
    }

    /// Forget every answer. Called on logout for the reason
    /// [`BskyProfileCache`] is: these are DID-keyed lookups this account's
    /// session went and made, about rooms the next account may never see.
    /// The worlds hidden from a guest go with them (#1970).
    pub fn clear(&mut self) {
        self.names.clear();
        self.hidden_for_guest.clear();
    }
}

/// What one world-name lookup learnt (#1970).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum WorldNameAnswer {
    /// The verified handle, or `None` when the lookup failed.
    Named(Option<String>),
    /// The world's owner is not open to guests, or that could not be
    /// checked: a guest is told no name, and none was looked up.
    HiddenForGuest,
}

/// One world-name lookup (#1970): with `check_guest`, the opt-out `check`
/// first ([`crate::guest::open_to_guests`] in production), and on a
/// refusal no name is looked up; otherwise, or once admitted, the verified
/// `resolve` ([`crate::pds::resolve_did_handle`], #1231 f27). Generic over
/// both, so the order is testable without a network.
pub(crate) async fn world_name<C, CF, R, RF>(
    did: String,
    check_guest: bool,
    check: C,
    resolve: R,
) -> WorldNameAnswer
where
    C: FnOnce(String) -> CF,
    CF: std::future::Future<Output = Result<(), crate::guest::GuestRefusal>>,
    R: FnOnce(String) -> RF,
    RF: std::future::Future<Output = Option<String>>,
{
    if check_guest && check(did.clone()).await.is_err() {
        return WorldNameAnswer::HiddenForGuest;
    }
    WorldNameAnswer::Named(resolve(did).await)
}

/// Which worlds to name this frame, each with whether a guest's opt-out
/// check runs first (#1970): the room the player stands in, never checked -
/// a guest standing in it was already admitted at the door or the portal -
/// and the portal being approached, checked for a guest.
pub(crate) fn lookups_wanted(
    current_room: Option<&str>,
    approached_portal: Option<&str>,
    guest: bool,
) -> Vec<(String, bool)> {
    current_room
        .map(|room| (room.to_owned(), false))
        .into_iter()
        .chain(approached_portal.map(|did| (did.to_owned(), guest)))
        .collect()
}

/// In-flight DID → verified handle lookup for a portal destination.
///
/// `pub(crate)` for the logout sweep (`ui::logout::SessionTasks`): a lookup
/// started in one session must not settle in the next, where a guest could
/// be told a name its own check would have kept back (#1970).
#[derive(Component)]
pub struct ResolvePortalNameTask {
    did: String,
    task: bevy::tasks::Task<WorldNameAnswer>,
}

#[cfg(test)]
impl ResolvePortalNameTask {
    /// A lookup for `did` that settles with `answer` once the pool runs it.
    pub(crate) fn settling(did: &str, answer: WorldNameAnswer) -> Self {
        let pool = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        Self {
            did: did.to_owned(),
            task: pool.spawn(async move { answer }),
        }
    }
}

/// Name the worlds the player can see the names of: the one they are
/// standing in, and the portal they are walking towards.
///
/// Deliberately NOT part of [`portal_prompt_ui`] or of `toolbar_ui`: a UI
/// system that spawns network tasks is how a render path acquires a fetch
/// storm. One lookup per DID per session, and the portal half starts only
/// for a portal already inside the prompt radius - so a room full of
/// portals costs nothing until somebody walks up to one.
///
/// The **current room** was added by #1276 f46, and it is the answer to
/// that finding's own refuter. The account chip printed the room's raw
/// `did:plc:…` at a visitor; the obvious fix - run it through the profile
/// cache - buys a shorter DID and not a name, because [`BskyProfileCache`]
/// is filled by peer-driven fetches only, and the owner of a world you are
/// visiting is usually not standing in it. This is the same lookup the
/// portal prompt already trusted for the same question, and it is a
/// VERIFIED handle: `pds::resolve_did_handle` resolves the DID's
/// `alsoKnownAs` claim forward through the public AppView and requires it
/// to come back to the same DID. A label saying whose world you are in
/// must not be forgeable by whoever controls the DID document.
pub fn resolve_world_names(
    mut commands: Commands,
    players: Query<&GlobalTransform, With<LocalPlayer>>,
    portals: Query<(&PortalMarker, &GlobalTransform), Without<avian3d::prelude::ColliderDisabled>>,
    current_room: Option<Res<CurrentRoomDid>>,
    mut names: ResMut<WorldNames>,
    mut tasks: Query<(Entity, &mut ResolvePortalNameTask)>,
    guest: Option<Res<GuestVisit>>,
) {
    for (entity, mut task) in tasks.iter_mut() {
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.task))
        else {
            continue;
        };
        commands.entity(entity).despawn();
        // Overwrites the `None` placed at spawn time; a failure leaves it,
        // which is what stops the retry.
        names.settle(task.did.clone(), result);
    }

    // The room first, and NOT gated on the player query: the chip shows the
    // room name from the moment the world is entered, and on a travel the
    // local player is parked and may not be spawned yet.
    let approached = players
        .single()
        .ok()
        .and_then(|tf| nearest_portal_did(&portals, current_room.as_deref(), tf.translation()));
    for (did, check_guest) in lookups_wanted(
        current_room.as_deref().map(|room| room.0.as_str()),
        approached.as_deref(),
        guest.is_some(),
    ) {
        ask(&mut commands, &mut names, did, check_guest);
    }
}

/// Start one DID → verified handle lookup, unless this session already
/// asked, the DID is unusable, or the map is full.
///
/// Marked asked at SPAWN time, not at completion: the caller runs every
/// frame the player stands near a portal or stands in a world, so a
/// completion-time mark would spawn one task per frame for the whole wait.
///
/// `check_guest`: a guest's lookup, which asks first whether the owner is
/// open to guests ([`world_name`], #1970).
fn ask(commands: &mut Commands, names: &mut WorldNames, did: String, check_guest: bool) {
    if names.asked(&did) || !did.starts_with("did:") || names.names.len() >= MAX_WORLD_NAMES {
        return;
    }
    if !crate::pds::xrpc::is_resolvable_did(&did) {
        names.names.insert(did, None);
        return;
    }
    names.names.insert(did.clone(), None);
    let lookup_did = did.clone();
    let task = bevy::tasks::IoTaskPool::get().spawn(world_name(
        lookup_did,
        check_guest,
        crate::guest::open_to_guests,
        |lookup_did| async move {
            let fut = async {
                let client = crate::config::http::default_client();
                crate::pds::resolve_did_handle(&client, &lookup_did).await
            };
            crate::config::http::run_or(fut, None).await
        },
    ));
    commands.spawn(ResolvePortalNameTask { did, task });
}

/// The DID of the nearest inter-room portal inside the prompt radius.
///
/// Shared by the prompt, the name lookup and the arrival's line, which makes
/// room for the prompt (`ui::arrival`), so that they can never disagree about
/// which portal is being approached.
pub(crate) fn nearest_portal_did<F: bevy::ecs::query::QueryFilter>(
    portals: &Query<(&PortalMarker, &GlobalTransform), F>,
    current_room: Option<&CurrentRoomDid>,
    player_pos: Vec3,
) -> Option<String> {
    portals
        .iter()
        .filter(|(marker, _)| current_room.is_none_or(|room| room.0 != marker.target_did))
        .map(|(marker, tf)| (marker, tf.translation().distance(player_pos)))
        .filter(|(_, distance)| *distance <= PORTAL_PROMPT_RADIUS_M)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(marker, _)| marker.target_did.clone())
}

/// Turn a [`PortalContact`](crate::player::PortalContact) into
/// the unsaved-edits question (#1297 group 3).
///
/// The portal is the app's one PHYSICAL travel trigger: you walk into a
/// collider. The other four surfaces that start a travel - a gateway row,
/// People *Visit*, the account menu's destination list, and the guard's
/// own re-ask - are all `ui`, and all raise
/// [`GuardedAction::PortalTravel`] themselves. The portal used to as
/// well, which made `player` the only non-`ui` module inserting a `ui`
/// dialog resource. It publishes the contact instead and this raises the
/// dialog, so all five raise sites sit on one side of the line.
///
/// The removal and the insert ride ONE command flush, so no frame ever
/// sees the contact consumed with no guard standing - which matters
/// because `handle_portal_interaction` keys its re-entry check on exactly
/// those two facts.
///
/// `target_label: None`: a portal in the world carries a DID and nothing
/// else, so [`travel_label`] resolves what it can at render time. The
/// gateway and People rows DO carry a name and pass it (#1231 f27).
pub fn raise_guard_for_portal_contact(
    mut commands: Commands,
    contact: Option<Res<crate::player::PortalContact>>,
    (guard, traveling): (Option<Res<UnsavedGuard>>, Option<Res<TravelingTo>>),
) {
    let Some(contact) = contact.as_deref() else {
        return;
    };
    // The body still overlaps the door the frame after it was answered, and
    // where this runs before the portal reads its contacts that made a second
    // request: the journey was begun twice, everything asked for twice, and
    // the second answer began the building anew (#2100).
    if guard.is_some() || traveling.is_some() {
        commands.remove_resource::<crate::player::PortalContact>();
        return;
    }
    commands.insert_resource(UnsavedGuard::new(GuardedAction::PortalTravel {
        via: TravelVia::Portal,
        target_did: contact.target_did.clone(),
        target_label: None,
        target_pos: Some(contact.target_pos),
    }));
    commands.remove_resource::<crate::player::PortalContact>();
}

/// Bottom-center approach prompt naming an inter-room portal's
/// destination before collider contact commits the travel. Same-room
/// teleporters are skipped (they act instantly and stay local), as is
/// everything while a travel or guard dialog is already in progress.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn portal_prompt_ui(
    mut contexts: EguiContexts,
    players: Query<&GlobalTransform, With<LocalPlayer>>,
    // An opening has a sign of its own (`ui::openings`), and one that a game's
    // rule hides leads nowhere for as long as it does.
    portals: Query<
        (&PortalMarker, &GlobalTransform),
        (
            Without<crate::crossing::Opening>,
            Without<avian3d::prelude::ColliderDisabled>,
        ),
    >,
    openings: crate::ui::openings::Openings,
    current_room: Option<Res<CurrentRoomDid>>,
    traveling: Option<Res<TravelingTo>>,
    guard: Option<Res<UnsavedGuard>>,
    profile_cache: Res<BskyProfileCache>,
    names: Res<WorldNames>,
    // A gateway underfoot outranks a portal nearby (#1261 f35) - see the
    // gate below.
    gateway_dismissed: Option<Res<crate::ui::gateway::GatewayDismissed>>,
    guest: Option<Res<GuestVisit>>,
) {
    if traveling.is_some() || guard.is_some() {
        return;
    }
    // #1261 f35: the gateway re-open chip anchors at exactly this point -
    // `CENTER_BOTTOM` with a -24 offset - so standing in a gateway zone
    // within 7 m of an owner-placed portal drew two opaque cards of
    // different widths through each other. This window is
    // `.interactable(false)`, so nothing was stealing the chip's clicks;
    // the damage was that neither card could be read.
    //
    // The chip wins because it is about where the player IS STANDING and
    // it is the one with a control on it. The picker, which the chip
    // replaces, sits at -64 and never collided - that offset is the
    // evidence the stacking was reasoned about for two of the three
    // surfaces and not the third.
    if gateway_dismissed.is_some() {
        return;
    }
    let Ok(player_tf) = players.single() else {
        return;
    };
    if crate::ui::openings::opening_near(&openings, player_tf.translation()).is_some() {
        return;
    }
    let Some(target_did) =
        nearest_portal_did(&portals, current_room.as_deref(), player_tf.translation())
    else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    // The verified name if `resolve_world_names` has landed one, else the
    // ladder's next rung (#1231 f27). A portal carries a DID and nothing
    // else, so this is the one travel surface with no label to carry.
    let destination = travel_label(&profile_cache, &target_did, names.get(&target_did));
    let text = portal_prompt_text(
        &destination,
        guest.is_some() && names.hidden_for_guest(&target_did),
    );
    egui::Window::new("portal-prompt")
        .title_bar(false)
        .resizable(false)
        .interactable(false)
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -24.0])
        .show(ctx, |ui| {
            ui.label(text);
        });
}

/// What the portal approach prompt says (#1970): the destination's name,
/// or - for a guest, at a world whose owner is not open to guests - that
/// it opens only after signing in, naming nobody.
pub(crate) fn portal_prompt_text(name: &str, hidden_for_guest: bool) -> String {
    if hidden_for_guest {
        return String::from("This portal leads to a world that opens only after signing in.");
    }
    format!("Portal to {name}'s world - keep walking to travel")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE SEQUENCE (#1232 f251): a visitor arrives in a stranger's world
    /// through a landmark link, which can drop them anywhere, and wants to
    /// go back to their own. The only home affordance in the app was a row
    /// inside a window that exists solely while standing inside the host's
    /// gate - with no map, compass or marker pointing at it. Their one
    /// remaining exit was Log out, which is the action the app itself
    /// guards as destructive.
    #[test]
    fn the_route_home_says_why_it_is_unavailable_rather_than_vanishing() {
        assert_eq!(home_travel_blocked(false, None, false), None);
        // The most useful reason of the three: standing in your own world
        // is the one state with no cue anywhere else on screen.
        assert!(
            home_travel_blocked(true, None, false)
                .expect("already home")
                .contains("already"),
        );
        assert!(home_travel_blocked(false, Some(TravelPhase::Fetching), false).is_some());
        assert!(home_travel_blocked(false, None, true).is_some());
        // Ordered most-fundamental-first, like `wear_blocked_reason`: an
        // owner standing at home mid-travel is told the thing that will
        // still be true when the travel ends.
        assert_eq!(
            home_travel_blocked(true, Some(TravelPhase::Building), true),
            home_travel_blocked(true, None, false)
        );
        // #1976: a world rebuilt where the player stands is no journey.
        assert_eq!(
            home_travel_blocked(false, Some(TravelPhase::Rebuilding), false),
            Some(crate::state::WORLD_REBUILDING_REASON)
        );
    }

    /// **The prompt names nobody to a guest at a world closed to guests**
    /// (#1970): it says the world opens after signing in. Anybody else, and
    /// a guest at an open world, is told the name as before; the overlay's
    /// unnamed headline carries no name either.
    #[test]
    fn the_portal_prompt_names_nobody_at_a_world_closed_to_guests() {
        assert_eq!(
            portal_prompt_text("@bob.example", true),
            "This portal leads to a world that opens only after signing in."
        );
        assert_eq!(
            portal_prompt_text("@bob.example", false),
            "Portal to @bob.example's world - keep walking to travel"
        );
        for phase in [
            TravelPhase::Fetching,
            TravelPhase::Building,
            TravelPhase::Rebuilding,
        ] {
            let line = unnamed_travel_headline(phase);
            assert!(!line.contains('@') && !line.contains("did:"), "{line}");
        }
        assert_eq!(
            unnamed_travel_headline(TravelPhase::Fetching),
            "Traveling to another world…"
        );
    }

    /// **A guest's lookup asks the owner first, and a refusal looks no
    /// name up** (#1970): opted out, or not checkable, is hidden. An
    /// admitted guest, and a signed-in viewer (never checked), get the
    /// verified name.
    #[test]
    fn a_guests_world_name_lookup_runs_the_opt_out_check_first() {
        use crate::guest::GuestRefusal;
        use std::cell::Cell;
        let run = |check_guest: bool, verdict: Result<(), GuestRefusal>| {
            let checked = Cell::new(false);
            let resolved = Cell::new(false);
            let answer = futures_lite::future::block_on(world_name(
                "did:plc:bob".into(),
                check_guest,
                |did| {
                    assert_eq!(did, "did:plc:bob");
                    checked.set(true);
                    async move { verdict }
                },
                |did| {
                    assert_eq!(did, "did:plc:bob");
                    resolved.set(true);
                    async { Some(String::from("bob.example")) }
                },
            ));
            (answer, checked.get(), resolved.get())
        };
        let named = WorldNameAnswer::Named(Some("bob.example".into()));
        assert_eq!(
            run(true, Err(GuestRefusal::OptedOut)),
            (WorldNameAnswer::HiddenForGuest, true, false)
        );
        assert_eq!(
            run(true, Err(GuestRefusal::Unchecked)),
            (WorldNameAnswer::HiddenForGuest, true, false),
            "a check that could not answer fails closed"
        );
        assert_eq!(run(true, Ok(())), (named.clone(), true, true));
        assert_eq!(
            run(false, Err(GuestRefusal::OptedOut)),
            (named, false, true),
            "a signed-in viewer was checked"
        );
    }

    /// **The room the player stands in is never checked; the approached
    /// portal is, for a guest only** (#1970). A guest in a world was
    /// admitted to it at the door or the portal.
    #[test]
    fn only_a_guests_approached_portal_is_checked_never_the_room() {
        assert_eq!(
            lookups_wanted(Some("did:plc:alice"), Some("did:plc:bob"), true),
            vec![
                ("did:plc:alice".to_string(), false),
                ("did:plc:bob".to_string(), true)
            ]
        );
        assert_eq!(
            lookups_wanted(Some("did:plc:alice"), Some("did:plc:bob"), false),
            vec![
                ("did:plc:alice".to_string(), false),
                ("did:plc:bob".to_string(), false)
            ]
        );
        assert_eq!(
            lookups_wanted(Some("did:plc:alice"), None, true),
            vec![("did:plc:alice".to_string(), false)]
        );
        assert_eq!(
            lookups_wanted(None, Some("did:plc:bob"), true),
            vec![("did:plc:bob".to_string(), true)]
        );
    }

    /// A portal that a game's rule hides is not announced (#2101), and does not
    /// stand before one that shows.
    #[test]
    fn a_hidden_portal_is_not_announced() {
        use avian3d::prelude::ColliderDisabled;
        use bevy::ecs::system::RunSystemOnce as _;
        let mut world = World::new();
        let portal = |did: &str, x: f32| {
            (
                PortalMarker {
                    target_did: did.into(),
                    target_pos: Vec3::ZERO,
                },
                GlobalTransform::from_xyz(x, 0.0, 0.0),
            )
        };
        world.spawn((portal("did:plc:near", 1.0), ColliderDisabled));
        let near = |world: &mut World| {
            world
                .run_system_once(
                    |portals: Query<
                        (&PortalMarker, &GlobalTransform),
                        Without<ColliderDisabled>,
                    >| nearest_portal_did(&portals, None, Vec3::ZERO),
                )
                .expect("it runs")
        };
        assert_eq!(near(&mut world), None);
        world.spawn(portal("did:plc:far", 3.0));
        assert_eq!(near(&mut world).as_deref(), Some("did:plc:far"));
    }

    /// Settle one finished lookup through the real system, with no room
    /// and no player, so nothing new is asked.
    fn settled(answer: WorldNameAnswer, guest: bool) -> WorldNames {
        let mut world = World::new();
        world.init_resource::<WorldNames>();
        if guest {
            world.insert_resource(GuestVisit::new(crate::guest::guest_did(3)));
        }
        let lookup = ResolvePortalNameTask::settling("did:plc:bob", answer);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !lookup.task.is_finished() {
            assert!(std::time::Instant::now() < deadline, "never settled");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        world.spawn(lookup);
        world
            .run_system_cached(resolve_world_names)
            .expect("the system runs");
        world.remove_resource::<WorldNames>().expect("names")
    }

    /// **A world closed to guests is hidden, with no name; an open one is
    /// named** (#1970), and logout forgets both.
    #[test]
    fn an_opted_out_portal_target_is_hidden_for_a_guest_and_named_otherwise() {
        let mut hidden = settled(WorldNameAnswer::HiddenForGuest, true);
        assert!(hidden.hidden_for_guest("did:plc:bob"));
        assert_eq!(hidden.get("did:plc:bob"), None);
        assert!(
            hidden.asked("did:plc:bob"),
            "a hidden world is not asked again"
        );

        let named = settled(WorldNameAnswer::Named(Some("bob.example".into())), false);
        assert!(!named.hidden_for_guest("did:plc:bob"));
        assert_eq!(named.get("did:plc:bob"), Some("bob.example"));

        hidden.clear();
        assert!(!hidden.hidden_for_guest("did:plc:bob"));
        assert!(!hidden.asked("did:plc:bob"));
    }

    /// #2100: a door touched once is one journey. The body overlaps the door
    /// for some frames, and a contact read again after the first was answered
    /// began the journey a second time - every request made twice, and the
    /// new region's building begun anew when the second answer came.
    #[test]
    fn a_contact_while_already_on_the_way_asks_for_nothing() {
        let contact = || crate::player::PortalContact {
            target_did: "did:plc:bob".into(),
            target_pos: Vec3::ZERO,
        };
        let raised = |world: &mut World| {
            world.insert_resource(contact());
            world
                .run_system_cached(raise_guard_for_portal_contact)
                .expect("the system runs");
            assert!(!world.contains_resource::<crate::player::PortalContact>());
            world.remove_resource::<UnsavedGuard>().is_some()
        };
        let mut world = World::new();
        assert!(raised(&mut world), "the first contact asks");
        world.insert_resource(TravelingTo {
            target_did: "did:plc:bob".into(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Fetching,
        });
        assert!(!raised(&mut world), "a journey was begun twice");
    }

    /// #1231 f20. The two halves of a journey are two different waits and
    /// say so: one is a request to somebody else's server, the other is
    /// this machine building a world.
    #[test]
    fn the_overlay_names_the_half_of_the_journey_it_is_in() {
        let fetching = travel_headline(TravelPhase::Fetching, "@alice.bsky.social");
        let building = travel_headline(TravelPhase::Building, "@alice.bsky.social");
        // #1976: the world built again where the player stands is no
        // journey, and does not read as one.
        let rebuilding = travel_headline(TravelPhase::Rebuilding, "@alice.bsky.social");
        assert!(fetching.contains("Traveling to"), "{fetching}");
        assert!(building.contains("Building"), "{building}");
        assert!(rebuilding.contains("Rebuilding"), "{rebuilding}");
        assert!(!rebuilding.contains("Traveling"), "{rebuilding}");
        assert_ne!(fetching, building);
        for line in [&fetching, &building, &rebuilding] {
            assert!(line.contains("@alice.bsky.social"), "{line}");
        }
    }
}
