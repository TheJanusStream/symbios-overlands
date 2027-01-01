//! Portal travel: reading the local player's collision-sensor set and
//! driving the async ATProto room-record fetch that carries them to a new
//! world.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::diagnostics::SessionLog;
use crate::diagnostics::event::EventPayload;
use crate::guest::GuestRefusal;
use crate::next_region::{Entry, EntryOutcome, NextRegion};
use crate::pds::{FetchError, RoomRecord, fetch_room_record};
use crate::state::{
    CurrentRoomDid, LiveRoomRecord, LocalPlayer, RemotePeer, RoomRecordRecovery, TravelPhase,
    TravelingTo,
};
use crate::world_builder::PortalMarker;

/// An in-flight destination room-record fetch.
///
/// `pub` (with a private field) so `ui::logout::clear_editor_state_on_logout`
/// can sweep these entities (#1140) and `ui::travel`'s *Cancel travel*
/// button can despawn them (#1231 f25): the task carries neither `LocalPlayer` nor
/// `RoomEntity`, so the logout despawn passes it by - and on wasm dropping
/// a `Task` does not cancel the work behind it, so an abandoned fetch
/// really does resolve inside the NEXT session.
#[derive(Component)]
pub struct PortalTravelTask {
    pub(super) task: bevy::tasks::Task<TravelOutcome>,
    /// The DID this fetch was dispatched for. [`poll_portal_travel_tasks`]
    /// refuses a result whose target does not match the travel that is
    /// actually pending, so a task outliving its own `TravelingTo` can
    /// never install a room nobody asked for.
    target_did: String,
    /// The generated world of an owner without a saved one, where it was
    /// made while the traveller still walked up to the door (#2100).
    made: Option<Box<RoomRecord>>,
}

/// What a travel task brings back (#1969): the destination's record fetch,
/// or - for a guest only - the owner's refusal, learnt before any fetch.
pub(crate) type TravelOutcome = Result<Result<Option<RoomRecord>, FetchError>, GuestRefusal>;

/// The travel's async work (#1969): for a guest, the shared opt-out check
/// first ([`crate::guest::open_to_guests`] in production), and only if the
/// owner is open to guests the record fetch; a signed-in traveller goes
/// straight to the fetch and is never checked. Generic over both, so the
/// order is testable without a network.
pub(super) async fn travel_outcome<C, CF, F, FF>(
    target_did: String,
    guest: bool,
    check: C,
    fetch: F,
) -> TravelOutcome
where
    C: FnOnce(String) -> CF,
    CF: std::future::Future<Output = Result<(), GuestRefusal>>,
    F: FnOnce(String) -> FF,
    FF: std::future::Future<Output = Result<Option<RoomRecord>, FetchError>>,
{
    if guest {
        check(target_did.clone()).await?;
    }
    Ok(fetch(target_did).await)
}

/// Where a guest's journey stops before any world is installed: the
/// sentence its toast says and the reason the session log records, or the
/// fetch to go on with.
///
/// Two kinds of stop, both for a guest only:
///
/// - the destination's owner is not open to guests (#1969), learnt before
///   anything was fetched;
/// - the fetch failed in a way the loading gate turns a guest away for
///   ([`crate::guest::refused_world`], #1970): a record this build cannot
///   read, or no such account. A signed-in traveller is shown the owner's
///   default world under a recovery banner for the first; a guest cannot
///   act on that banner, and the default would stand in front of them as
///   the owner's world. A failure that leaves its question open (the
///   network, the account's server) already ends every traveller's journey
///   with the "walk into the portal again" toast, and stays that way.
///
/// No saved world is not a stop: the generated default is that account's
/// world as everyone sees it (owner decision 1 of 2026-12-01).
pub(super) fn guest_stop(
    outcome: TravelOutcome,
    guest: bool,
) -> Result<Result<Option<RoomRecord>, FetchError>, (&'static str, String)> {
    use crate::diagnostics::event::FetchStatus;
    let fetched = match outcome {
        Ok(fetched) => fetched,
        Err(refusal) => {
            return Err((
                refusal.sentence(),
                format!("not open to guests: {refusal:?}"),
            ));
        }
    };
    let status = match &fetched {
        Err(FetchError::Decode(_)) => FetchStatus::DecodeError,
        Err(FetchError::NoSuchIdentity) => FetchStatus::NoSuchIdentity,
        _ => return Ok(fetched),
    };
    match crate::guest::refused_world(status) {
        Some(sentence) if guest => {
            let err = fetched
                .err()
                .map(|err| format!("{err:?}"))
                .unwrap_or_default();
            Err((sentence, format!("world refused to a guest: {err}")))
        }
        _ => Ok(fetched),
    }
}

/// Record the room a travel landed in for the next load's resume (#1229 f2),
/// unless a guest travelled (#1969): a guest has no saved session of its
/// own, and writing one would point a signed-in session of this browser at
/// wherever the visit went.
pub(super) fn remember_travelled_room(guest: bool, target_did: &str, remember: impl FnOnce(&str)) {
    if !guest {
        remember(target_did);
    }
}

/// Suppresses portal interactions for a brief window after a successful
/// teleport. Without this, a portal whose `target_pos` lands the player
/// inside any portal collider (the source itself or one at the
/// destination) would re-fire `handle_portal_interaction` every frame:
/// each invocation snaps the player back to `target_pos` and zeros their
/// velocity, preventing the player from ever moving out of the overlap
/// - a permanent soft-lock until logout.
///
/// `until_secs` is taken against `Time::elapsed_secs_f64()`; the cooldown
/// is "long enough for a humanoid to walk out of a typical portal
/// collider, short enough that deliberate re-entry feels responsive."
#[derive(Resource)]
pub struct PortalCooldown {
    pub until_secs: f64,
}

pub(crate) const PORTAL_COOLDOWN_SECS: f64 = 0.75;

/// The local player has walked into an inter-room portal, been stopped
/// for it, and is waiting on the unsaved-edits question (#1297 group 3).
///
/// A REQUEST, not a gate: `ui::travel::raise_guard_for_portal_contact`
/// turns it into a [`GuardedAction::PortalTravel`](crate::ui::unsaved_guard::GuardedAction)
/// and drops it, in one command flush, so no frame sees the contact
/// consumed with no guard standing. The portal used to insert the guard
/// itself, which made the world's one physical travel trigger the only
/// non-`ui` surface raising a `ui` dialog; the other four
/// (gateway rows, People *Visit*, the account menu, and the guard's own
/// re-ask) always were `ui`.
///
/// Held until it is consumed, and re-entry is gated on its presence, so
/// a player still overlapping the collider does not queue a second one.
/// Session-scoped: a logout mid-question must not leave it for the next
/// login (`ui::logout::session_scoped_resources!`).
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct PortalContact {
    /// The overland the portal leads to.
    pub target_did: String,
    /// Where in it the portal lands the player.
    pub target_pos: Vec3,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_portal_interaction(
    mut commands: Commands,
    mut players: Query<
        (
            &CollidingEntities,
            &mut Transform,
            &mut Position,
            &mut LinearVelocity,
            &mut AngularVelocity,
        ),
        With<LocalPlayer>,
    >,
    // Not an opening's (#2101): that is walked through, not touched.
    portals: Query<&PortalMarker, Without<crate::crossing::Opening>>,
    current_room: Option<Res<CurrentRoomDid>>,
    traveling: Option<Res<TravelingTo>>,
    held: Res<super::AttentionHeld>,
    contact: Option<Res<PortalContact>>,
    cooldown: Option<Res<PortalCooldown>>,
    time: Res<Time>,
    // The play kit's count of moves the body did not make itself (#1988).
    mut relocations: Option<ResMut<super::BodyRelocations>>,
) {
    // Guard against re-entry: once a travel task is in flight, the player
    // keeps coasting through the portal collider for several frames. Without
    // this check the Update system would spawn a fresh IoTaskPool fetch each
    // frame, flooding the pool and stalling every other background task.
    if traveling.is_some() {
        return;
    }
    // A modal is already up - don't stack another action behind it
    // (#852, widened by #1241 f164). This asked about the unsaved-edits
    // guard alone, so a player who kept walking under a GIFT OFFER (which
    // blocks the pointer but not the keys) could raise the guard behind
    // it: two modals, one of them invisible under the other. Both kinds
    // now arrive folded into one answer (#1297 group 3).
    if held.0 {
        return;
    }
    // A contact already raised and not yet answered. The player is still
    // standing in the collider, so without this the next frame would ask
    // again - and the guard the ui raises from the first one has not
    // reached `AttentionHeld` yet on the frame the request is made.
    if contact.is_some() {
        return;
    }
    // Post-teleport cooldown: keeps a portal-overlapping arrival from
    // immediately re-firing this system and locking the player into a
    // single point. See [`PortalCooldown`].
    let now = time.elapsed_secs_f64();
    if let Some(cd) = cooldown.as_deref()
        && now < cd.until_secs
    {
        return;
    }

    let Ok((collisions, mut tf, mut pos, mut lv, mut av)) = players.single_mut() else {
        return;
    };

    for entity in collisions.iter() {
        let Ok(portal) = portals.get(*entity) else {
            continue;
        };

        let same_room = current_room
            .as_deref()
            .map(|r| r.0 == portal.target_did)
            .unwrap_or(false);
        if same_room {
            // The physics' own position too: the vehicles' fixed steps read
            // it (#1548), and avian takes a moved `Transform` into it only
            // at its next step, after them.
            tf.translation = portal.target_pos;
            pos.0 = portal.target_pos;
            if let Some(relocations) = relocations.as_deref_mut() {
                relocations.bump();
            }
            lv.0 = Vec3::ZERO;
            av.0 = Vec3::ZERO;
            // Engage the cooldown so a portal whose target_pos lies
            // inside its own (or another portal's) collider can't
            // soft-lock the player by re-firing each frame.
            commands.insert_resource(PortalCooldown {
                until_secs: now + PORTAL_COOLDOWN_SECS,
            });
        } else {
            // Inter-room portal: Freeze the player and hand the travel to
            // the unsaved-edits guard. Zero momentum so the player doesn't
            // re-collide with the portal on the next frame.
            //
            // The guard owns the dirty decision: when the local user has
            // no unpublished room edits it calls [`begin_portal_travel`]
            // on the very next frame without showing anything; when they
            // do, it offers Publish / Discard / Stay first. Starting the
            // fetch directly here would bypass that choice and silently
            // overwrite the live record.
            //
            // What is published here is the CONTACT (#1297 group 3); the
            // guard is raised from it on the ui side, beside the four
            // other surfaces that raise the same dialog.
            lv.0 = Vec3::ZERO;
            av.0 = Vec3::ZERO;
            commands.insert_resource(PortalContact {
                target_did: portal.target_did.clone(),
                target_pos: portal.target_pos,
            });
        }
        break;
    }
}

/// Start the inter-room travel: pin [`TravelingTo`] (which suppresses
/// further portal interaction until the swap completes or fails) and
/// dispatch the async destination room-record fetch. Called by the
/// unsaved-edits guard once any dirty-record question is settled.
/// `target_pos: None` (#745) arrives at the destination record's
/// `default_landing` - see [`TravelingTo`].
///
/// `guest` is whether a guest travels (#1969): then the task asks first
/// whether the destination's owner is open to guests, by the same check the
/// sign-in card's door runs, and fetches nothing if not.
pub(crate) fn begin_portal_travel(
    commands: &mut Commands,
    session_log: &mut SessionLog,
    now: f64,
    target_did: String,
    target_label: Option<String>,
    target_pos: Option<Vec3>,
    guest: bool,
) {
    // The `[Timeline]` has rendered "portal → did" since the analyzer was
    // written, and docs/diagnostics.md promises it - but nothing emitted it,
    // so a session with several hops read as a session with none (#1144).
    session_log.info(
        now,
        EventPayload::PortalTravelInitiated {
            target_did: target_did.clone(),
        },
    );
    commands.insert_resource(TravelingTo {
        target_did: target_did.clone(),
        target_pos,
        target_label,
        phase: TravelPhase::Fetching,
    });
    // A journey lands at rest: momentum a rebuild's hold kept for the body
    // it may be taking over is not handed back (#1976).
    commands.queue(super::drop_held_momentum);

    // Asked for already, while the traveller walked up to the door (#2100)?
    // Then the journey goes on from there; else it asks now. Queued, because
    // what is ready lies in the world and this has only its commands.
    commands.queue(move |world: &mut World| {
        // The clock on the wall: what is ready ages in a tab nobody looks
        // at too, where the game's own stands still.
        let now = world
            .get_resource::<Time<Real>>()
            .map_or(now, |clock| clock.elapsed_secs_f64());
        // Through an opening one goes on its far owner's yes (#2101), which
        // keeps no longer than their yes to guests.
        let on_a_yes = guest
            || world
                .get_resource::<crate::crossing::journey::Passage>()
                .is_some_and(|passage| passage.needs_a_yes(&target_did));
        let entry = world
            .get_resource_mut::<NextRegion>()
            .and_then(|mut next| next.enter(&target_did, on_a_yes, now));
        let (task, made) = match entry {
            Some(Entry { outcome, made }) => (
                match outcome {
                    EntryOutcome::OnItsWay(task) => task,
                    EntryOutcome::AskAgain => ask_for_region(target_did.clone(), guest),
                    EntryOutcome::Here(outcome) => {
                        bevy::tasks::IoTaskPool::get().spawn(async move { *outcome })
                    }
                },
                made,
            ),
            None => (ask_for_region(target_did.clone(), guest), None),
        };
        world.spawn(PortalTravelTask {
            task,
            target_did,
            made,
        });
    });
}

/// Ask for `did`'s region as a journey does (#1969): for a guest the owner's
/// opt-out first, then its record. Shared by the journey itself and by
/// [`crate::next_region`], which asks a few steps before the door.
pub(crate) fn ask_for_region(did: String, guest: bool) -> bevy::tasks::Task<TravelOutcome> {
    // `reqwest` spawns internal timer/IO futures the moment it issues
    // a request, which panics with "there is no reactor running"
    // unless the future is driven inside a tokio runtime. The
    // `IoTaskPool` is a plain async-executor, so on native we build
    // a per-task single-threaded runtime (same pattern as every
    // other HTTP-spawning site in the crate - see
    // `network::spawn_peer_avatar_fetch` /
    // `lib::spawn_avatar_record_fetch`). wasm32 has no tokio; the
    // browser's JS runtime backs `fetch`, so the bare future works.
    bevy::tasks::IoTaskPool::get().spawn(travel_outcome(
        did,
        guest,
        crate::guest::open_to_guests,
        |fetch_did| async move {
            let fut = async {
                let client = crate::basis::http::default_client();
                fetch_room_record(&client, &fetch_did).await
            };
            crate::basis::http::run_or(
                fut,
                Err(crate::pds::FetchError::Network(
                    crate::basis::http::timed_out("portal room fetch"),
                )),
            )
            .await
        },
    ))
}

/// End a journey that never arrived - refused, failed or cancelled - with
/// the player still in the world they set out from.
///
/// The marker usually just goes. But a rebuild of that world may be under
/// way (#1976) - its compile not done, so `WorldCompiled` absent - and the
/// journey's marker was what held the player through it: dropping it would
/// let them loose among colliders not yet spawned again. Then the marker
/// becomes the rebuild's own, naming the world they are in, and the
/// rebuild's gate lets them go.
pub(crate) fn end_journey_unarrived(commands: &mut Commands, compiled: bool, room: Option<&str>) {
    match room {
        Some(room) if !compiled => commands.insert_resource(TravelingTo {
            target_did: room.to_owned(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Rebuilding,
        }),
        _ => commands.remove_resource::<TravelingTo>(),
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn poll_portal_travel_tasks(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut PortalTravelTask)>,
    mut traveling: Option<ResMut<TravelingTo>>,
    mut room_record: Option<ResMut<LiveRoomRecord>>,
    mut stored_room: Option<ResMut<crate::state::StoredRoomRecord>>,
    mut current_did: Option<ResMut<CurrentRoomDid>>,
    mut chat: ResMut<crate::state::ChatHistory>,
    mut session_log: ResMut<SessionLog>,
    // Paired in one tuple because this system is at Bevy's 16-parameter
    // ceiling: the relay to reconnect to, and whether a guest is travelling
    // (#1967), who reconnects to nothing.
    // And whether a rebuild of the world being left is under way (#1976),
    // which a journey ending where it began must go on holding for.
    // And what went in at an opening (#2101), which the far half may refuse.
    (relay_host, guest, compiled, passage): (
        Option<Res<crate::state::RelayHost>>,
        Option<Res<crate::guest::GuestVisit>>,
        Option<Res<crate::world_builder::WorldCompiled>>,
        Option<Res<crate::crossing::journey::Passage>>,
    ),
    peers: Query<Entity, With<RemotePeer>>,
    mut players: Query<
        (
            &mut Transform,
            &mut Position,
            &mut Rotation,
            &mut LinearVelocity,
            &mut AngularVelocity,
        ),
        With<LocalPlayer>,
    >,
    time: Res<Time>,
    mut toasts: ResMut<crate::notify::Toasts>,
    profile_cache: Res<crate::avatar::BskyProfileCache>,
    mut undo_signals: ResMut<crate::state::RoomWriteSignals>,
    // Cleared when the swap lands (#1204): the cache's own contract is
    // "cleared on room transitions" so a self-updating `DidPfp` source is
    // re-fetched in the next world, and logout was its only clear site.
    // The audio cache only forgets that the world left asked for a sound at
    // a web address (#1976); its clips are content-addressed and kept.
    // `Option`: the app that travels without sound need not register it.
    (mut blob_image_cache, mut blob_audio_cache): (
        ResMut<crate::world_builder::image_cache::BlobImageCache>,
        Option<ResMut<crate::world_builder::audio_resolver::BlobAudioCache>>,
    ),
) {
    for (entity, mut task) in tasks.iter_mut() {
        let Some(result) = bevy::tasks::futures_lite::future::block_on(
            bevy::tasks::futures_lite::future::poll_once(&mut task.task),
        ) else {
            continue;
        };

        commands.entity(entity).despawn();
        let Some(travel_data) = traveling.as_deref_mut() else {
            continue;
        };
        // The result has to belong to the travel that is still pending
        // (#1140). Logout despawns these tasks, but on wasm the work
        // behind a dropped `Task` keeps running and a survivor landing in
        // a later session would hot-swap the room, the socket and the
        // player's position for a portal nobody walked through. Comparing
        // targets makes the poll answer only its own question.
        if task.target_did != travel_data.target_did {
            continue;
        }
        // And only the first answer is the arrival: a second one for the same
        // journey would swap the region once more and begin its building anew.
        if travel_data.phase != TravelPhase::Fetching {
            continue;
        }

        // 1. Resolve the new record. The four arms preserve the original
        // owner's PDS contents - substituting the default on a transient
        // network failure would silently destroy the destination user's
        // real room as soon as they (or any autosave hook) clicked
        // "Save". Mirrors the loading-pipeline policy in
        // `loading::poll_room_record_task`.
        let elapsed = time.elapsed_secs_f64();
        // A guest's travel the destination's owner is not open to (#1969),
        // or whose world could not be opened (#1970, [`guest_stop`]):
        // nothing is installed - the room, its stored copy and the room DID
        // stay the world the guest is in, and no recovery banner is raised
        // for a world the guest never entered. The travel ends as a failed
        // fetch does, with the refusal's own words.
        let result = match guest_stop(result, guest.is_some()) {
            Ok(fetched) => fetched,
            Err((sentence, reason)) => {
                info!("Portal travel refused for a guest: {reason}");
                session_log.warn(
                    elapsed,
                    EventPayload::PortalTravelFailed {
                        target_did: travel_data.target_did.clone(),
                        reason,
                    },
                );
                toasts.error(sentence, elapsed);
                end_journey_unarrived(
                    &mut commands,
                    compiled.is_some(),
                    current_did.as_deref().map(|room| room.0.as_str()),
                );
                commands.insert_resource(PortalCooldown {
                    until_secs: elapsed + PORTAL_COOLDOWN_SECS,
                });
                continue;
            }
        };
        // Through an opening the far half has the last word, in the record this
        // journey brings (#2101): it may have been shut, renamed or taken away
        // since it was asked. Nothing is swapped then.
        let far_word = passage
            .as_deref()
            .filter(|passage| passage.target_did == travel_data.target_did)
            .and_then(|passage| match &result {
                Ok(record) => passage.refused(record.as_ref()),
                Err(FetchError::Decode(_)) => passage.refused(None),
                // Out of reach: said below, as for any door.
                Err(_) => None,
            });
        if let Some(why) = far_word {
            session_log.warn(
                elapsed,
                EventPayload::PortalTravelFailed {
                    target_did: travel_data.target_did.clone(),
                    reason: format!("the far opening: {why:?}"),
                },
            );
            toasts.info(why.words(), elapsed);
            end_journey_unarrived(
                &mut commands,
                compiled.is_some(),
                current_did.as_deref().map(|room| room.0.as_str()),
            );
            continue;
        }
        // A guest's travel got this far only past the opt-out check, which
        // read the owner's labels and found them open: a photo there asks no
        // second time (#1973).
        if guest.is_some() {
            crate::guest::seed_admitted_owner(&mut commands, &travel_data.target_did);
        }
        let mut new_record = match result {
            // Owner has saved a record - install it. A clean install also
            // clears any recovery banner a previous room raised (#840):
            // carrying it into this room would offer a "Reset PDS to
            // default" against a HEALTHY record.
            Ok(Some(r)) => {
                commands.remove_resource::<RoomRecordRecovery>();
                r
            }
            // 404: the destination owner has never published an overland.
            // Synthesising the default is safe - and clean, so the
            // stale-banner sweep applies here too (#840) - but it is not a
            // silent success (#1232 f28). The visitor cannot tell
            // "@alice's overland" from "a world we invented for a DID
            // that may not even exist", and the second is exactly what a
            // mistyped link produces. It is also the one piece of social
            // information worth having here: this person has not set
            // theirs up yet.
            Ok(None) => {
                commands.remove_resource::<RoomRecordRecovery>();
                toasts.info(
                    format!(
                        "{} hasn't built a world yet - this one is generated from their identifier.",
                        crate::network::presence::travel_label(
                            &profile_cache,
                            &travel_data.target_did,
                            travel_data.target_label.as_deref(),
                        )
                    ),
                    elapsed,
                );
                match task.made.take() {
                    Some(made) => *made,
                    None => crate::worlds::build_room_for_did(&travel_data.target_did),
                }
            }
            // Schema-incompatible record on the PDS: not transient, so
            // retrying won't help. Fall through to the default and raise
            // a recovery banner the destination owner can clear by
            // re-publishing.
            Err(FetchError::Decode(msg)) => {
                // The record is its owner's words, and a decoder's message
                // quotes them: the logs get its size (#1432). The recovery
                // marker keeps the message - the owner's to read.
                let logged = crate::pds::xrpc::decode_for_log(&msg);
                session_log.warn(
                    elapsed,
                    EventPayload::RoomRecoveryBannerRaised {
                        reason: logged.clone(),
                    },
                );
                warn!(
                    "Portal travel decode error ({logged}) - installing default + recovery marker"
                );
                commands.insert_resource(RoomRecordRecovery {
                    // Decode by construction - this is the `FetchError::Decode`
                    // arm, the one cause that knows the stored record is
                    // unreadable rather than merely unread (#1265 f210).
                    cause: crate::state::RecoveryCause::Decode,
                    reason: msg.clone(),
                });
                crate::worlds::build_room_for_did(&travel_data.target_did)
            }
            // Transient failure (DNS, timeout, 5xx, DID resolution
            // hiccup): abort the travel and keep the player in the
            // current room. The destination owner's real record stays
            // safe; the user can walk into the portal again to retry.
            Err(err) => {
                session_log.warn(
                    elapsed,
                    EventPayload::PortalTravelFailed {
                        target_did: travel_data.target_did.clone(),
                        reason: format!("{err:?}"),
                    },
                );
                warn!("Portal travel fetch failed: {:?} - aborting travel", err);
                // The player just unfreezes with zero explanation without
                // this - "the portal did nothing" (#842).
                toasts.error(
                    format!(
                        "Couldn't reach {}'s world - walk {} again to retry.",
                        crate::network::presence::travel_label(
                            &profile_cache,
                            &travel_data.target_did,
                            travel_data.target_label.as_deref(),
                        ),
                        if passage.is_some() {
                            "through the opening"
                        } else {
                            "into the portal"
                        }
                    ),
                    elapsed,
                );
                end_journey_unarrived(
                    &mut commands,
                    compiled.is_some(),
                    current_did.as_deref().map(|room| room.0.as_str()),
                );
                // Brief cooldown so the player isn't immediately
                // re-pulled into the same failing fetch by their own
                // collision overlap with the source portal.
                commands.insert_resource(PortalCooldown {
                    until_secs: elapsed + PORTAL_COOLDOWN_SECS,
                });
                continue;
            }
        };
        new_record.sanitize();
        // Captured before the record moves into the resources below: a
        // travel with no baked target (gateway, #745) arrives at the
        // destination owner's configured landing pose.
        let destination_landing = new_record.default_landing;

        // 2. Hot-swap the ECS Resources (Triggers `world_builder` automatically!)
        if let Some(rec) = room_record.as_mut() {
            rec.0 = new_record.clone();
            // Wholesale replacement the editor didn't author: the undo
            // capture must reset to a fresh baseline, not record this as
            // an edit (#862). The room-DID identity key would catch a
            // cross-DID travel anyway; the signal also covers a self-loop
            // portal back into the same room.
            undo_signals.foreign = true;
        }
        if let Some(stored) = stored_room.as_mut() {
            **stored = crate::state::StoredRoomRecord(new_record);
        }
        if let Some(did) = current_did.as_mut() {
            did.0 = travel_data.target_did.clone();
        }
        // The browser's saved session follows the player (#1229 f2). It
        // used to record only where they FIRST signed in, so a reload
        // silently teleported anyone who had travelled back to their
        // login-time room - and a visitor onboarded through a friend's
        // landmark link was returned to that friend's world forever.
        remember_travelled_room(
            guest.is_some(),
            &travel_data.target_did,
            crate::oauth::remember_room,
        );
        // A same-owner record held for the room being left (#1203) is a
        // question about a world this session is no longer in.
        commands.remove_resource::<crate::state::OtherSessionRoom>();
        // And so is a save of it held back over another session's copy
        // (#2068); an avatar's or an inventory's asks again at the next Save.
        commands.remove_resource::<crate::state::SaveQuestions>();
        blob_image_cache.clear();
        if let Some(audio) = blob_audio_cache.as_mut() {
            audio.bypass_change_detection().forget_asked_external();
        }

        // 3. Hot-swap the WebRTC Socket
        commands.remove_resource::<bevy_symbios_multiuser::prelude::SymbiosMultiuserConfig<
            crate::protocol::OverlandsMessage,
        >>();
        // A guest meets nobody (#1967): nothing installs `RelayHost` for a
        // guest, so this is already a no-op for one - and stays one, explicitly,
        // should a relay host ever outlive the account that set it, because a
        // socket opened here is the guest announcing itself to everyone in the
        // destination world.
        if guest.is_none()
            && let Some(host) = relay_host.as_deref()
        {
            commands.insert_resource(bevy_symbios_multiuser::prelude::SymbiosMultiuserConfig::<
                crate::protocol::OverlandsMessage,
            > {
                room_url: format!("wss://{}/overlands/{}", host.0, travel_data.target_did),
                ice_servers: crate::config::network::ice_servers(),
                _marker: std::marker::PhantomData,
            });
        }

        // 3a. Despawn the origin-region's remote peers. Tearing down the
        // multiuser socket above *should* surface `Disconnected` events for
        // each peer, but those events fan through the plugin's own systems
        // next frame and are not guaranteed to sweep the ECS entities -
        // leaving mute, frozen chassis sitting at the origin's last
        // broadcast transform in the new region. The fresh socket's
        // `Connected` events will re-spawn each peer we still share a
        // room with. `try_despawn` tolerates the case where a parent
        // despawn (e.g. an in-flight avatar rebuild queued this frame)
        // already took a child down.
        for peer_entity in &peers {
            commands.entity(peer_entity).try_despawn();
        }

        // 4. Teleport player and clear momentum. A baked portal target is
        // used verbatim (classic portals, translation only - facing is
        // left alone, as ever). Without one, the destination's
        // `default_landing` supplies position *and* facing; without that,
        // the legacy origin scatter. Landing heights are provisional when
        // the pose is drop-pin (`y: None`) - the destination heightmap
        // doesn't exist yet at this point (the record swap above only
        // *queued* the terrain rebuild), so we park at y = 0 and let
        // `lift_player_above_new_ground` snap the chassis onto the new
        // ground the frame the heightmap lands, exactly as it already does
        // for re-seeds and stale baked targets.
        if let Ok((mut tf, mut pos, mut rot, mut lv, mut av)) = players.single_mut() {
            let (arrival, landed) = match travel_data.target_pos {
                Some(pos) => (pos, None),
                None => match destination_landing {
                    Some(landing) => (
                        Vec3::new(
                            landing.pos.0[0],
                            landing.y.map(|y| y.0).unwrap_or(0.0),
                            landing.pos.0[1],
                        ),
                        Some(landing),
                    ),
                    None => {
                        let (x, z) = super::random_spawn_xz();
                        (Vec3::new(x, 0.0, z), None)
                    }
                },
            };
            // The physics' own pose with it, as for a hop within a room.
            tf.translation = arrival;
            pos.0 = arrival;
            if let Some(landing) = landed {
                tf.rotation = Quat::from_rotation_y(landing.yaw_deg.0.to_radians());
                rot.0 = tf.rotation;
                // A first-person view turns to the landing too (#1750), and
                // the camera looks down at its pitch (#1777).
                commands.write_message(super::FacingSet::at(tf.rotation, &landing));
            }
            lv.0 = Vec3::ZERO;
            av.0 = Vec3::ZERO;
        }

        // 5. Clean up state
        chat.messages.clear();
        // Arrival line (#842): the hard cut wipes the world AND the chat
        // history in the same frame - say where we landed and why the
        // scrollback vanished.
        chat.push(
            None,
            "system",
            format!(
                "Arrived in {}'s world - chat history starts fresh here.",
                crate::network::presence::travel_label(
                    &profile_cache,
                    &travel_data.target_did,
                    travel_data.target_label.as_deref(),
                )
            ),
        );
        // NOT removed here (#1231 f20). The record has landed; the
        // destination has not been built. Releasing the freeze now dropped
        // the player at the landing pose - `y = 0` for a gateway hop, and
        // frequently under the ground still standing where they left - to
        // watch terrain regen and a time-sliced compile assemble the world
        // around them with no overlay at all, in the one journey the
        // loading screen's vocabulary already covers.
        //
        // `WorldCompiled` goes with it: the marker is still standing from
        // the world being LEFT, so without dropping it the gate would see
        // a finished compile that finished somewhere else.
        // `check_loading_complete` reads it only in `AppState::Loading`,
        // which this is not.
        travel_data.phase = TravelPhase::Building;
        commands.remove_resource::<crate::world_builder::WorldCompiled>();
        session_log.info(
            elapsed,
            EventPayload::PortalTravelCompleted {
                target_did: travel_data.target_did.clone(),
            },
        );
        // Engage the post-arrival cooldown so a portal at the
        // destination whose collider envelops the spawn position can't
        // immediately yank the player back through.
        commands.insert_resource(PortalCooldown {
            until_secs: elapsed + PORTAL_COOLDOWN_SECS,
        });
    }
}

/// How long nothing at all may be under way for a journey that still waits.
/// Longer than the wait for a ground that never comes
/// (`world_builder::the_ground_has_come`), after which the region is built
/// on what stands.
const NEVER_BUILT_SECS: f64 = 30.0;

/// What a journey behind its curtain can be waiting for.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct UnderWay<'w> {
    ground: Option<Res<'w, crate::terrain::TerrainTask>>,
    fetched: Option<Res<'w, crate::terrain::geo::GeoTerrainJob>>,
    compile: Option<Res<'w, crate::world_builder::compile::CompileJob>>,
    clock: Option<Res<'w, Time<Real>>>,
}

impl UnderWay<'_> {
    fn any(&self) -> bool {
        let compiling = |job: &Res<_>| {
            let job: &crate::world_builder::compile::CompileJob = job;
            job.progress().is_some()
        };
        self.ground.is_some()
            || self.fetched.is_some()
            || self.compile.as_ref().is_some_and(compiling)
    }

    fn now(&self) -> f64 {
        self.clock
            .as_ref()
            .map_or(0.0, |clock| clock.elapsed_secs_f64())
    }
}

/// How far off its landing's facing an arrival may look and be left as it is
/// (radians): the rounding of a turn read back.
const FACING_ALREADY: f32 = 0.002;

/// Release the arrival gate once the destination actually exists (#1231
/// f20).
///
/// The two conditions are the ones `loading::check_loading_complete` waits
/// on for the same stretch of work - a finished heightmap and a finished
/// compile - because it is the same stretch of work. A travel that lands
/// on a terrain config serialising identically to the one being left never
/// drops `FinishedHeightMap` at all, so that arm is already satisfied and
/// the gate closes on the compile alone.
///
/// Releasing also snaps the chassis onto the ground it arrived above.
/// `lift_player_above_new_ground` covers the common case, but it fires on
/// `FinishedHeightMap::is_added` - precisely the case an identical terrain
/// config does not produce - and a gateway hop with a drop-pin landing
/// arrives at a literal `y = 0.0`, so the one arrival that got no lift was
/// the one most likely to need it.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn release_travel_on_arrival(
    mut commands: Commands,
    traveling: Option<Res<TravelingTo>>,
    heightmap: Option<Res<crate::terrain::FinishedHeightMap>>,
    compiled: Option<Res<crate::world_builder::WorldCompiled>>,
    room: Option<Res<LiveRoomRecord>>,
    live: Option<Res<crate::state::LiveAvatarRecord>>,
    mut players: Query<
        (
            &mut Position,
            &mut LinearVelocity,
            &mut AngularVelocity,
            Option<&mut super::helicopter::RotorLift>,
            (
                Option<&mut super::airplane::Throttle>,
                Option<&mut super::flight::Flight>,
            ),
            Option<&mut Rotation>,
        ),
        With<LocalPlayer>,
    >,
    // A world built again where the player stands (#1976).
    mut rebuild: crate::world_builder::media_rebuild::RebuildGate,
    // What went in at an opening (#2101) comes out of one.
    passage: Option<ResMut<crate::crossing::journey::Passage>>,
    under_way: UnderWay,
    mut idle_since: Local<Option<f64>>,
) {
    let Some(traveling) = traveling.as_deref() else {
        return;
    };
    match traveling.phase {
        TravelPhase::Fetching => {
            *idle_since = None;
            return;
        }
        TravelPhase::Building => {}
        // Nothing moved the player, so nothing lands them: no heightmap is
        // waited for - the rebuild regenerates no ground - and no snap or
        // set-down follows. The rebuild's own gate waits for the compile
        // and the instance sets, and a craft held in the air goes on flying
        // from where it was held.
        TravelPhase::Rebuilding => {
            rebuild.release_when_built(&mut commands);
            return;
        }
    }
    let (Some(heightmap), Some(_)) = (heightmap.as_deref(), compiled.as_deref()) else {
        // Something is still to come - or nothing ever will, the ground
        // having failed. Then the player is let go all the same: held behind
        // the curtain they could not even travel home (#2100).
        if under_way.any() {
            *idle_since = None;
        } else if under_way.now() - *idle_since.get_or_insert(under_way.now()) > NEVER_BUILT_SECS {
            warn!("nothing is building this world any more - letting the player go");
            *idle_since = None;
            commands.remove_resource::<TravelingTo>();
        }
        return;
    };
    *idle_since = None;
    if passage.is_some_and(|mut passage| passage.lands(&traveling.target_did)) {
        return;
    }
    if let Ok((mut pos, mut lin, mut ang, lift, (throttle, flight), rot)) = players.single_mut() {
        // An arrival at the destination's landing - no baked target - is set
        // down where a spawn there is (#1589): the landing was taken before
        // the ground it lands on existed. On Berlin's it is walked ashore,
        // and what was seeded since may have moved it to a square of its own
        // (#2162), whose paving its height stands on.
        if traveling.target_pos.is_none()
            && let Some(room) = room.as_deref()
        {
            let landed = crate::world_builder::compile::landing_on(&room.0, heightmap);
            let (x, z) = match &landed {
                Some(landed) => (landed.pos.0[0], landed.pos.0[1]),
                None => crate::world_builder::compile::landing_ashore(
                    &room.0,
                    heightmap,
                    (pos.x, pos.z),
                ),
            };
            if (x, z) != (pos.x, pos.z) {
                // Its height too, which was the ground's where it was: the
                // landing's own, or the lowest there is, for the snap below.
                let y = landed.and_then(|landed| landed.y).map_or(0.0, |y| y.0);
                pos.0 = Vec3::new(x, y, z);
            }
            // And it turns to what its landing faces, as a spawn there does:
            // a walked Berlin landing to its gate, a seeded viewpoint to its
            // landmark where that stands (#1777).
            if let (Some(landed), Some(mut rot)) = (landed, rot) {
                let facing = Quat::from_rotation_y(landed.yaw_deg.0.to_radians());
                if rot.0.angle_between(facing) > FACING_ALREADY {
                    rot.0 = facing;
                    commands.write_message(super::FacingSet::at(rot.0, &landed));
                }
            }
        }
        let clearance = live
            .as_deref()
            .map_or(crate::basis::bodies::SPAWN_HEIGHT_OFFSET, |live| {
                super::preset::set_down_height(&live.0.locomotion)
            });
        super::hotswap::snap_above_ground(heightmap, clearance, &mut pos, &mut lin, &mut ang);
        // Arrived, it is set down at the landing: a craft that flew into
        // the gateway comes down there rather than hanging over it (#1612),
        // and an airplane stays there, her throttle closed (#1615).
        super::helicopter::set_down(lift);
        super::airplane::set_down(throttle);
        super::flight::set_down(flight);
    }
    // The editor selection belonging to the world we LEFT is dropped by
    // `ui::room::clear_selection_on_room_change`, which watches
    // `CurrentRoomDid` (#1237 f142, moved out of here by #1297 group 3).
    // It fires a few frames EARLIER than this - at the record swap rather
    // than at the arrival release - which is if anything more correct:
    // the index is stale from the moment the record is replaced.
    commands.remove_resource::<TravelingTo>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::FinishedHeightMap;
    use crate::world_builder::WorldCompiled;
    use bevy_symbios_ground::HeightMap;

    /// A world holding a travel in its Building phase, a local player at
    /// `y`, and whichever gate conditions are asked for.
    fn arriving(y: f32, heightmap: bool, compiled: bool) -> World {
        let mut world = World::new();
        world.insert_resource(TravelingTo {
            target_did: "did:plc:alice".into(),
            target_pos: None,
            target_label: Some("@alice.bsky.social".into()),
            phase: TravelPhase::Building,
        });
        if heightmap {
            // 3x3 grid, 2 m cells, ground flat at 10 m - well above the
            // `y = 0.0` a gateway hop with a drop-pin landing arrives at.
            let mut hm = HeightMap::new(3, 3, 2.0);
            for cell in hm.data_mut() {
                *cell = 10.0;
            }
            world.insert_resource(FinishedHeightMap(hm, None));
        }
        if compiled {
            world.insert_resource(WorldCompiled);
        }
        world.spawn((
            LocalPlayer,
            Position(Vec3::new(0.0, y, 0.0)),
            LinearVelocity(Vec3::new(0.0, -12.0, 0.0)),
            AngularVelocity(Vec3::ZERO),
        ));
        world
    }

    fn run_gate(world: &mut World) {
        world
            .run_system_cached(release_travel_on_arrival)
            .expect("the arrival gate runs");
    }

    /// THE SEQUENCE (#1231 f20): the player walks through a portal. The
    /// record lands, `TravelingTo` was removed on that frame, the freeze
    /// released and the card vanished - while terrain regen had not
    /// started and the time-sliced compile had not run. They were dropped
    /// at the landing pose, watched the destination assemble around them,
    /// and for a gateway hop that pose is a literal `y = 0.0`, frequently
    /// below the ground still standing where they left.
    ///
    /// The gate now waits on the two conditions `check_loading_complete`
    /// waits on for the same work.
    #[test]
    fn the_arrival_gate_holds_until_the_destination_exists() {
        for (heightmap, compiled) in [(false, false), (true, false), (false, true)] {
            let mut world = arriving(0.0, heightmap, compiled);
            run_gate(&mut world);
            assert!(
                world.contains_resource::<TravelingTo>(),
                "released with heightmap={heightmap} compiled={compiled}: the \
                 world the player is standing in does not exist yet"
            );
        }

        let mut world = arriving(0.0, true, true);
        run_gate(&mut world);
        assert!(
            !world.contains_resource::<TravelingTo>(),
            "both conditions met - the freeze has to release"
        );
    }

    /// A journey has an end whatever happens (#2100): with nothing standing
    /// and nothing under way, the player is let go rather than held behind
    /// the curtain for good. While something is being built they are held for
    /// as long as it takes.
    #[test]
    fn a_world_nobody_builds_lets_the_player_go() {
        let later = |world: &mut World, secs: f32| {
            world
                .resource_mut::<Time<Real>>()
                .advance_by(std::time::Duration::from_secs_f32(secs));
            run_gate(world);
        };
        let long = NEVER_BUILT_SECS as f32 + 1.0;

        let mut world = arriving(0.0, true, false);
        world.init_resource::<Time<Real>>();
        later(&mut world, 1.0);
        later(&mut world, NEVER_BUILT_SECS as f32 - 1.0);
        assert!(world.contains_resource::<TravelingTo>(), "let go early");
        later(&mut world, 2.0);
        assert!(!world.contains_resource::<TravelingTo>(), "held for good");

        bevy::tasks::AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let mut world = arriving(0.0, false, false);
        world.init_resource::<Time<Real>>();
        world.insert_resource(crate::terrain::TerrainTask::reshape(
            HeightMap::new(3, 3, 2.0),
            None,
            0.0,
            None,
        ));
        later(&mut world, long);
        later(&mut world, long);
        assert!(world.contains_resource::<TravelingTo>(), "a slow ground");
    }

    /// And releasing puts the player on the ground rather than inside it.
    /// `lift_player_above_new_ground` fires on `FinishedHeightMap::
    /// is_added`, which a destination whose terrain config serialises
    /// identically to the origin's never produces - so the one arrival
    /// that never got a lift was the gateway hop that lands at `y = 0.0`.
    #[test]
    fn releasing_the_gate_stands_the_player_on_the_new_ground() {
        let mut world = arriving(0.0, true, true);
        run_gate(&mut world);
        let mut players = world.query::<(&Position, &LinearVelocity)>();
        let (pos, vel) = players.iter(&world).next().expect("the local player");
        assert!(pos.y >= 10.0, "left at y={} with the ground at 10 m", pos.y);
        assert_eq!(
            vel.0,
            Vec3::ZERO,
            "the fall the arrival pose implied must not be carried into the \
             new world"
        );
    }

    /// #1976: a world built again where the player stands is held behind
    /// the same gate - and released where it holds them: a rotorcraft aloft
    /// is not set down, a player above the ground is not stood on it, and
    /// the body is told its kept momentum is its own again. The gate waits
    /// for the compile (a frame old, so the last anchors' instance sets have
    /// started; the sets themselves are waited for in
    /// `media_rebuild::tests::the_hold_waits_for_the_instance_sets`), asks
    /// for no heightmap - a rebuild regenerates no ground - and lets go at
    /// the deadline whatever stands.
    #[test]
    fn a_rebuild_releases_the_player_where_they_were_held() {
        use crate::world_builder::media_rebuild::{MediaRebuildState, REBUILD_HOLD_DEADLINE_SECS};
        let record = crate::vehicles::avatar_for_did("did:plc:agentofflineair222222222");
        // No heightmap at all.
        let mut world = arriving(60.0, false, false);
        world.resource_mut::<TravelingTo>().phase = TravelPhase::Rebuilding;
        world.insert_resource(crate::state::LiveAvatarRecord(record));
        world.insert_resource(MediaRebuildState::sent_at(0.0));
        world.init_resource::<Time>();
        let player = world
            .query_filtered::<Entity, With<LocalPlayer>>()
            .single(&world)
            .expect("the local player");
        world.entity_mut(player).insert((
            super::super::helicopter::RotorLift::aloft(),
            super::super::HeldMomentum::new(Vec3::Z, Vec3::ZERO, None),
        ));
        run_gate(&mut world);
        assert!(
            world.contains_resource::<TravelingTo>(),
            "released before the world was built again"
        );

        world.insert_resource(WorldCompiled);
        run_gate(&mut world);
        assert!(
            world.contains_resource::<TravelingTo>(),
            "released the frame the compile ended"
        );
        run_gate(&mut world);
        assert!(!world.contains_resource::<TravelingTo>(), "never released");
        let at = world.entity(player);
        assert_eq!(
            at.get::<super::super::helicopter::RotorLift>(),
            Some(&super::super::helicopter::RotorLift::aloft()),
            "set down by a rebuild"
        );
        assert_eq!(
            at.get::<Position>().map(|p| p.0),
            Some(Vec3::new(0.0, 60.0, 0.0))
        );
        assert_eq!(
            at.get::<LinearVelocity>().map(|v| v.0),
            Some(Vec3::new(0.0, -12.0, 0.0)),
            "the gate touched the body a rebuild held"
        );
        assert!(
            at.get::<super::super::HeldMomentum>()
                .is_some_and(|m| m.released()),
            "the kept momentum was not handed back"
        );
        assert_eq!(world.resource::<MediaRebuildState>().rebuilding(), None);

        // A rebuild that never finishes lets go at the deadline.
        let mut world = arriving(60.0, false, false);
        world.resource_mut::<TravelingTo>().phase = TravelPhase::Rebuilding;
        world.insert_resource(MediaRebuildState::sent_at(
            -REBUILD_HOLD_DEADLINE_SECS - 1.0,
        ));
        world.init_resource::<Time>();
        run_gate(&mut world);
        assert!(
            !world.contains_resource::<TravelingTo>(),
            "held past the deadline"
        );
    }

    /// #1976: a journey that ends without arriving while a rebuild of the
    /// world it set out from is under way (`WorldCompiled` absent) leaves
    /// the player held for that rebuild, by its own marker on the world they
    /// are in; with no rebuild under way the marker just goes.
    #[test]
    fn a_journey_ended_mid_rebuild_keeps_the_rebuilds_hold() {
        use bevy::ecs::system::RunSystemOnce;
        let journey = |world: &mut World| {
            world.insert_resource(TravelingTo {
                target_did: "did:plc:alice".into(),
                target_pos: None,
                target_label: Some("@alice.bsky.social".into()),
                phase: TravelPhase::Fetching,
            });
        };
        for compiled in [false, true] {
            let mut world = World::new();
            journey(&mut world);
            world
                .run_system_once(move |mut commands: Commands| {
                    end_journey_unarrived(&mut commands, compiled, Some("did:plc:home"));
                })
                .expect("the end runs");
            let marker = world.get_resource::<TravelingTo>();
            if compiled {
                assert!(
                    marker.is_none(),
                    "a journey ended with no rebuild kept its marker"
                );
            } else {
                let marker = marker.expect("the rebuild's hold was dropped");
                assert_eq!(
                    (
                        marker.phase,
                        marker.target_did.as_str(),
                        marker.target_label.as_deref()
                    ),
                    (TravelPhase::Rebuilding, "did:plc:home", None)
                );
            }
        }
    }

    /// A rotorcraft that flew into the gateway arrives SET DOWN (#1612): it
    /// keeps the same chassis through a travel, and one still aloft from
    /// the flight in hung over the landing, the complaint the landed state
    /// was for. It starts landed, and clear of the ground by its own box -
    /// the spawn's metre for a seeded Zeppelin, and further for a taller
    /// airship: a hot-air balloon, a floater or a long steam dirigible
    /// (#1658-#1663), or one published before #1657, whose box reaches its
    /// slung gondola.
    #[test]
    fn a_rotorcraft_arrives_set_down_at_its_own_height() {
        let record = crate::vehicles::avatar_for_did("did:plc:agentofflineair222222222");
        let clearance = super::super::preset::set_down_height(&record.locomotion);
        let mut world = arriving(0.0, true, true);
        world.insert_resource(crate::state::LiveAvatarRecord(record));
        let player = world
            .query_filtered::<Entity, With<LocalPlayer>>()
            .single(&world)
            .expect("the local player");
        world
            .entity_mut(player)
            .insert(super::super::helicopter::RotorLift::aloft());
        run_gate(&mut world);
        let at = world.entity(player);
        assert_eq!(
            at.get::<super::super::helicopter::RotorLift>(),
            Some(&super::super::helicopter::RotorLift::default()),
            "arrived still aloft"
        );
        let y = at.get::<Position>().expect("a position").y;
        assert!(
            y >= 10.0 + clearance - 1e-4,
            "set down at y={y} with the ground at 10 m and a clearance of {clearance}"
        );
    }

    /// #2162: what is seeded into Berlin once its street level lands moves the
    /// landing onto a square, after the record a traveller came with was read:
    /// they are set down on the square all the same, on its paving and facing
    /// over it.
    #[test]
    fn an_arrival_is_set_down_where_its_landing_has_moved_to() {
        use crate::pds::{DefaultLanding, Fp, Fp2};
        let mut world = arriving(0.0, true, true);
        let mut record = crate::worlds::build_room_for_did("did:test:arrival");
        record.default_landing = Some(DefaultLanding {
            pos: Fp2([12.0, -7.0]),
            y: Some(Fp(13.5)),
            yaw_deg: Fp(90.0),
            ..Default::default()
        });
        world.insert_resource(LiveRoomRecord(record));
        world.init_resource::<Messages<super::super::FacingSet>>();
        let player = world
            .query_filtered::<Entity, With<LocalPlayer>>()
            .single(&world)
            .expect("the player");
        // Where the landing was before, raised to the ground there.
        world.entity_mut(player).insert((
            Position(Vec3::new(1.0, 40.0, 2.0)),
            Rotation(Quat::IDENTITY),
        ));
        run_gate(&mut world);
        let at = world.entity(player);
        assert_eq!(
            at.get::<Position>().expect("a position").0,
            Vec3::new(12.0, 13.5, -7.0)
        );
        let facing = Quat::from_rotation_y(90f32.to_radians());
        assert_eq!(at.get::<Rotation>().expect("a turn").0, facing);
        let told = world
            .resource_mut::<Messages<super::super::FacingSet>>()
            .drain()
            .count();
        assert_eq!(told, 1, "the camera turns with them");
    }

    /// #1777: an arrival at a seeded world's viewpoint turns, once the world
    /// stands, to its landmark where the compile stood it - walked off water
    /// the probe that sited it missed - as a spawn there does, and tells the
    /// camera; where the landmark stands as it was sited, the arrival keeps
    /// the landing's facing and says nothing.
    #[test]
    fn an_arrival_turns_to_its_landmark_where_it_stands() {
        use crate::pds::{DefaultLanding, Fp, Fp2, Placement};
        let mut record = (0u64..)
            .map(|seed| crate::worlds::build_room_with_source(seed, "did:test:arrival", None))
            .find(|record| crate::pds::room::water::room_water_level(record).is_some())
            .expect("a seeded world with water");
        let sea = crate::pds::room::water::room_water_level(&record).expect("its sea");
        let landmark = [40.0, 0.0];
        for placement in &mut record.placements {
            if let Placement::Absolute {
                generator_ref,
                transform,
                avoid_water_clearance,
                ..
            } = placement
                && generator_ref == "landmark"
            {
                transform.translation.0 = [landmark[0], 0.0, landmark[1]];
                transform.scale.0 = [1.0; 3];
                *avoid_water_clearance = Fp(3.0);
            }
        }
        // Looking at the landmark from the landing, as the derive faces it.
        let given = libm::atan2f(-landmark[0], -(landmark[1] - 100.0))
            .to_degrees()
            .rem_euclid(360.0);
        record.default_landing = Some(DefaultLanding {
            pos: Fp2([0.0, 100.0]),
            yaw_deg: Fp(given),
            pitch_deg: Some(Fp(12.0)),
            avoid_water: true,
            ..Default::default()
        });
        // 400 m of dry land 2 m a cell, its landmark in a pond or not.
        let ground = |pond: bool| {
            let mut hm = HeightMap::new(201, 201, 2.0);
            for row in 0..201 {
                for col in 0..201 {
                    let (x, z) = (col as f32 * 2.0 - 200.0, row as f32 * 2.0 - 200.0);
                    let wet = pond && (x - landmark[0]).hypot(z - landmark[1]) < 12.0;
                    hm.set(col, row, if wet { sea - 3.0 } else { sea + 5.0 });
                }
            }
            FinishedHeightMap(hm, None)
        };
        for pond in [true, false] {
            let mut world = World::new();
            world.insert_resource(TravelingTo {
                target_did: "did:test:arrival".into(),
                target_pos: None,
                target_label: None,
                phase: TravelPhase::Building,
            });
            world.insert_resource(ground(pond));
            world.insert_resource(WorldCompiled);
            world.insert_resource(LiveRoomRecord(record.clone()));
            world.init_resource::<Messages<super::super::FacingSet>>();
            let player = world
                .spawn((
                    LocalPlayer,
                    Position(Vec3::new(0.0, 0.0, 100.0)),
                    Rotation(Quat::from_rotation_y(given.to_radians())),
                    LinearVelocity(Vec3::ZERO),
                    AngularVelocity(Vec3::ZERO),
                ))
                .id();
            run_gate(&mut world);
            let turned = world
                .entity(player)
                .get::<Rotation>()
                .expect("a rotation")
                .0;
            let told: Vec<_> = world
                .resource_mut::<Messages<super::super::FacingSet>>()
                .drain()
                .collect();
            if !pond {
                assert_eq!(turned, Quat::from_rotation_y(given.to_radians()));
                assert!(told.is_empty(), "{told:?}");
                continue;
            }
            let landed = crate::world_builder::compile::landing_on(
                &record,
                world.resource::<FinishedHeightMap>(),
            )
            .expect("a landing");
            assert_ne!(landed.yaw_deg.0, given, "the landmark was walked");
            assert_eq!(turned, Quat::from_rotation_y(landed.yaw_deg.0.to_radians()));
            assert_eq!(
                told,
                vec![super::super::FacingSet(turned, Some(12.0_f32.to_radians()))]
            );
        }
    }

    /// Whether a portal travel that lands in `did:plc:alice`'s saved world
    /// leaves a relay config behind, with a relay host standing - a
    /// guest's (`guest`) or an account's.
    fn arrival_leaves_a_relay_config(guest: bool) -> bool {
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let mut world = World::new();
        world.insert_resource(TravelingTo {
            target_did: "did:plc:alice".into(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Fetching,
        });
        world.insert_resource(crate::state::RelayHost("relay.test".into()));
        if guest {
            world.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(14)));
        }
        world.init_resource::<crate::state::ChatHistory>();
        world.init_resource::<SessionLog>();
        world.init_resource::<Time>();
        world.init_resource::<crate::notify::Toasts>();
        world.init_resource::<crate::avatar::BskyProfileCache>();
        world.init_resource::<crate::state::RoomWriteSignals>();
        world.init_resource::<crate::world_builder::image_cache::BlobImageCache>();
        let record = crate::worlds::build_room_for_did("did:plc:alice");
        let task = bevy::tasks::IoTaskPool::get().spawn(async move { Ok(Ok(Some(record))) });
        // `IoTaskPool::spawn` hands the answer to a real executor, so a poll
        // could race it: wait for the answer itself, by the clock rather than
        // by a count of polls, so one poll is the arrival.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !task.is_finished() {
            assert!(
                std::time::Instant::now() < deadline,
                "the answer never came"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        world.spawn(PortalTravelTask {
            task,
            target_did: "did:plc:alice".into(),
            made: None,
        });
        world
            .run_system_cached(poll_portal_travel_tasks)
            .expect("the poll runs");
        assert_eq!(
            world.resource::<TravelingTo>().phase,
            TravelPhase::Building,
            "the travel never landed"
        );
        world.contains_resource::<bevy_symbios_multiuser::prelude::SymbiosMultiuserConfig<
            crate::protocol::OverlandsMessage,
        >>()
    }

    /// **A guest's portal arrival opens no socket** (#1967), even with a relay
    /// host standing - which nothing installs for a guest, and which this
    /// guard keeps harmless should one ever outlive the account that set it.
    /// An account's arrival reconnects to the destination's room as before.
    #[test]
    fn a_guests_portal_arrival_leaves_no_relay_config() {
        assert!(
            arrival_leaves_a_relay_config(false),
            "the premise: an account reconnects"
        );
        assert!(
            !arrival_leaves_a_relay_config(true),
            "a guest's arrival opened a socket"
        );
    }

    /// The gate is for the second half only. A fetch still in flight is
    /// the first half, and releasing it there would abandon the travel.
    #[test]
    fn a_fetch_still_in_flight_is_not_an_arrival() {
        let mut world = arriving(0.0, true, true);
        world.resource_mut::<TravelingTo>().phase = TravelPhase::Fetching;
        run_gate(&mut world);
        assert!(world.contains_resource::<TravelingTo>());
    }

    /// The world a guest stands in before a portal travel, with a finished
    /// travel task carrying `outcome` for `did:plc:bob`.
    fn guest_travel_world(outcome: TravelOutcome) -> World {
        travel_world(outcome, true)
    }

    /// The same world for a guest or, with `guest` false, a signed-in
    /// traveller.
    fn travel_world(outcome: TravelOutcome, guest: bool) -> World {
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let mut world = World::new();
        world.insert_resource(TravelingTo {
            target_did: "did:plc:bob".into(),
            target_pos: None,
            target_label: None,
            phase: TravelPhase::Fetching,
        });
        if guest {
            world.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(7)));
        }
        let home = crate::worlds::build_room_for_did("did:plc:alice");
        world.insert_resource(LiveRoomRecord(home.clone()));
        world.insert_resource(crate::state::StoredRoomRecord(home));
        world.insert_resource(CurrentRoomDid("did:plc:alice".into()));
        // Built: a journey ended here leaves no rebuild's hold behind (#1976).
        world.insert_resource(WorldCompiled);
        world.init_resource::<crate::state::ChatHistory>();
        world.init_resource::<SessionLog>();
        world.init_resource::<Time>();
        world.init_resource::<crate::notify::Toasts>();
        world.init_resource::<crate::avatar::BskyProfileCache>();
        world.init_resource::<crate::state::RoomWriteSignals>();
        world.init_resource::<crate::world_builder::image_cache::BlobImageCache>();
        let task = bevy::tasks::IoTaskPool::get().spawn(async move { outcome });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !task.is_finished() {
            assert!(
                std::time::Instant::now() < deadline,
                "the answer never came"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        world.spawn(PortalTravelTask {
            task,
            target_did: "did:plc:bob".into(),
            made: None,
        });
        world
    }

    /// **Nobody comes in at a half whose owner has not said yes** (#2101), asked
    /// of the very record the journey brings: a far half that leads elsewhere,
    /// is shut or is gone ends the journey with nothing swapped; one that leads
    /// back swaps the worlds as every journey does.
    #[test]
    fn the_far_half_has_the_last_word_before_anything_is_swapped() {
        use crate::pds::{Generator, GeneratorKind, Half};
        let theirs = |half: Option<Half>| {
            let mut record = crate::worlds::build_room_for_did("did:plc:bob");
            if let Some(half) = half {
                record.generators.insert(
                    "arch".into(),
                    Generator::from_kind(GeneratorKind::Portal {
                        target_did: "did:plc:alice".into(),
                        target_pos: crate::pds::Fp3([0.0; 3]),
                        half,
                    }),
                );
                record.placements.push(crate::for_tests::absolute("arch"));
            }
            record
        };
        let half = |to: &str, shut: bool| Half {
            name: "cellar".into(),
            to: to.into(),
            shut,
            ..Default::default()
        };
        for (what, far, comes_in) in [
            ("leads back", Some(half("door", false)), true),
            ("leads elsewhere", Some(half("roof", false)), false),
            ("shut", Some(half("door", true)), false),
            ("gone", None, false),
        ] {
            let mut world = travel_world(Ok(Ok(Some(theirs(far)))), false);
            world.insert_resource(crate::crossing::journey::Passage::under_way(
                "did:plc:alice",
                "door",
                "did:plc:bob",
                "cellar",
            ));
            world
                .run_system_cached(poll_portal_travel_tasks)
                .expect("the poll runs");
            let now_in = &world.resource::<CurrentRoomDid>().0;
            assert_eq!(now_in == "did:plc:bob", comes_in, "{what}");
            assert_eq!(world.contains_resource::<TravelingTo>(), comes_in, "{what}");
            assert_eq!(toasts_of(&world).len(), usize::from(!comes_in), "{what}");
        }
    }

    /// **A guest's refused travel changes nothing but ends the travel**
    /// (#1969). The owner of the destination is not open to guests: the
    /// room, its stored copy and the room DID stay the world the guest is
    /// in, the refusal is toasted in its own words, the travel ends with a
    /// cooldown as a failed fetch does, and the log says why.
    #[test]
    fn a_guests_refused_travel_leaves_the_room_and_toasts_the_refusal() {
        let mut world = guest_travel_world(Err(GuestRefusal::OptedOut));
        let before = serde_json::to_value(&world.resource::<LiveRoomRecord>().0).expect("json");
        world
            .run_system_cached(poll_portal_travel_tasks)
            .expect("the poll runs");
        assert!(
            !world.contains_resource::<TravelingTo>(),
            "the travel stayed"
        );
        assert!(world.contains_resource::<PortalCooldown>(), "no cooldown");
        assert_eq!(world.resource::<CurrentRoomDid>().0, "did:plc:alice");
        assert_eq!(
            serde_json::to_value(&world.resource::<LiveRoomRecord>().0).expect("json"),
            before,
            "the live room changed"
        );
        assert_eq!(
            serde_json::to_value(&world.resource::<crate::state::StoredRoomRecord>().0)
                .expect("json"),
            before,
            "the stored room changed"
        );
        let shown: Vec<String> = world
            .resource::<crate::notify::Toasts>()
            .shown()
            .iter()
            .map(|(_, text)| (*text).to_owned())
            .collect();
        assert_eq!(shown, vec![GuestRefusal::OptedOut.sentence().to_string()]);
        assert!(
            world.resource::<SessionLog>().iter().any(|event| matches!(
                &event.payload,
                EventPayload::PortalTravelFailed { target_did, reason }
                    if target_did == "did:plc:bob" && reason.contains("OptedOut")
            )),
            "no PortalTravelFailed with the reason"
        );
    }

    /// The toasts a world has shown, oldest first.
    fn toasts_of(world: &World) -> Vec<String> {
        world
            .resource::<crate::notify::Toasts>()
            .shown()
            .iter()
            .map(|(_, text)| (*text).to_owned())
            .collect()
    }

    /// **A guest's portal to a world this build cannot read is refused**
    /// (#1970). A signed-in traveller is shown the owner's default world
    /// under a recovery banner; a guest cannot act on that banner, and the
    /// default would stand in front of them as the owner's world. So the
    /// room, its stored copy and the room DID stay the world the guest is
    /// in, no banner is raised, the loading gate's own sentence is toasted,
    /// and the journey ends with a cooldown.
    #[test]
    fn a_guests_portal_to_an_unreadable_world_is_refused_and_changes_nothing() {
        let mut world = guest_travel_world(Ok(Err(FetchError::Decode(
            "invalid type: string \"the owners words\"".into(),
        ))));
        let before = serde_json::to_value(&world.resource::<LiveRoomRecord>().0).expect("json");
        world
            .run_system_cached(poll_portal_travel_tasks)
            .expect("the poll runs");
        assert!(
            !world.contains_resource::<TravelingTo>(),
            "the travel stayed"
        );
        assert!(world.contains_resource::<PortalCooldown>(), "no cooldown");
        assert!(
            !world.contains_resource::<RoomRecordRecovery>(),
            "a recovery banner was raised for a guest"
        );
        assert_eq!(world.resource::<CurrentRoomDid>().0, "did:plc:alice");
        assert_eq!(
            serde_json::to_value(&world.resource::<LiveRoomRecord>().0).expect("json"),
            before,
            "the live room changed"
        );
        assert_eq!(
            serde_json::to_value(&world.resource::<crate::state::StoredRoomRecord>().0)
                .expect("json"),
            before,
            "the stored room changed"
        );
        let sentence =
            crate::guest::refused_world(crate::diagnostics::event::FetchStatus::DecodeError)
                .expect("a decode error turns a guest away");
        assert_eq!(toasts_of(&world), vec![sentence.to_string()]);
        let log = world.resource::<SessionLog>();
        assert!(
            log.iter().any(|event| matches!(
                &event.payload,
                EventPayload::PortalTravelFailed { target_did, .. } if target_did == "did:plc:bob"
            )),
            "no PortalTravelFailed"
        );
        assert!(
            !log.iter().any(|event| matches!(
                &event.payload,
                EventPayload::RoomRecoveryBannerRaised { .. }
            )),
            "the log says a banner was raised"
        );
        // The record is its owner's words, and the decoder's message quotes
        // them (#1432): the reason the log keeps names its size, not them.
        let reasons: Vec<&str> = log
            .iter()
            .filter_map(|event| match &event.payload {
                EventPayload::PortalTravelFailed { reason, .. } => Some(reason.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(reasons.len(), 1, "{reasons:?}");
        assert!(
            !reasons[0].contains("invalid type") && !reasons[0].contains("owners words"),
            "the owner's words reached the log: {}",
            reasons[0]
        );
    }

    /// The premise of the test above: a signed-in traveller through the
    /// same portal still gets the owner's default world and the recovery
    /// banner, as before #1970.
    #[test]
    fn a_signed_in_portal_to_an_unreadable_world_still_opens_the_default() {
        let mut world = travel_world(Ok(Err(FetchError::Decode("bad".into()))), false);
        world
            .run_system_cached(poll_portal_travel_tasks)
            .expect("the poll runs");
        assert_eq!(world.resource::<CurrentRoomDid>().0, "did:plc:bob");
        let mut default = crate::worlds::build_room_for_did("did:plc:bob");
        default.sanitize();
        assert_eq!(
            serde_json::to_value(&world.resource::<LiveRoomRecord>().0).expect("json"),
            serde_json::to_value(&default).expect("json"),
            "not the owner's default world"
        );
        let recovery = world
            .get_resource::<RoomRecordRecovery>()
            .expect("the recovery banner");
        assert_eq!(recovery.cause, crate::state::RecoveryCause::Decode);
        assert_eq!(world.resource::<TravelingTo>().phase, TravelPhase::Building);
    }

    /// **A guest's portal to an account that does not exist says so** in
    /// the loading gate's words (#1970), not "walk into the portal again to
    /// retry", which no retry can make true. A signed-in traveller's toast
    /// is unchanged. Both journeys end where they began.
    #[test]
    fn a_guests_portal_to_no_such_account_says_there_is_none() {
        let mut guest = guest_travel_world(Ok(Err(FetchError::NoSuchIdentity)));
        guest
            .run_system_cached(poll_portal_travel_tasks)
            .expect("the poll runs");
        let sentence =
            crate::guest::refused_world(crate::diagnostics::event::FetchStatus::NoSuchIdentity)
                .expect("no such account turns a guest away");
        assert_eq!(toasts_of(&guest), vec![sentence.to_string()]);
        assert!(!guest.contains_resource::<TravelingTo>());
        assert!(guest.contains_resource::<PortalCooldown>());
        assert_eq!(guest.resource::<CurrentRoomDid>().0, "did:plc:alice");

        let mut signed_in = travel_world(Ok(Err(FetchError::NoSuchIdentity)), false);
        signed_in
            .run_system_cached(poll_portal_travel_tasks)
            .expect("the poll runs");
        let shown = toasts_of(&signed_in);
        assert_eq!(shown.len(), 1, "{shown:?}");
        assert!(
            shown[0].contains("walk into the portal again to retry"),
            "{shown:?}"
        );
        assert!(!signed_in.contains_resource::<TravelingTo>());
        assert_eq!(signed_in.resource::<CurrentRoomDid>().0, "did:plc:alice");
    }

    /// Which outcomes stop a guest's journey, and that none stops a
    /// signed-in traveller's: the table [`guest_stop`] is, beside the poll
    /// tests above. A failure that leaves its question open, and no saved
    /// world, go on for both.
    #[test]
    fn only_a_refusal_or_a_world_that_cannot_be_opened_stops_a_guest() {
        let stops = |outcome: TravelOutcome, guest: bool| guest_stop(outcome, guest).is_err();
        assert!(stops(Err(GuestRefusal::OptedOut), true));
        assert!(stops(Ok(Err(FetchError::Decode("x".into()))), true));
        assert!(stops(Ok(Err(FetchError::NoSuchIdentity)), true));
        let open_questions: [fn() -> FetchError; 3] = [
            || FetchError::Network("dns".into()),
            || FetchError::PdsError(503),
            || FetchError::DidResolutionFailed,
        ];
        for open in open_questions {
            assert!(!stops(Ok(Err(open())), true), "{:?}", open());
        }
        assert!(
            !stops(Ok(Ok(None)), true),
            "no saved world opens the default"
        );
        assert!(!stops(
            Ok(Ok(Some(crate::worlds::build_room_for_did("did:plc:bob")))),
            true
        ));
        assert!(!stops(Ok(Err(FetchError::Decode("x".into()))), false));
        assert!(!stops(Ok(Err(FetchError::NoSuchIdentity)), false));
    }

    /// The premise of the test above: the same world with an admitted
    /// travel does change the room DID, so the refusal is what kept it.
    #[test]
    fn a_guests_admitted_travel_lands() {
        let record = crate::worlds::build_room_for_did("did:plc:bob");
        let mut world = guest_travel_world(Ok(Ok(Some(record))));
        world
            .run_system_cached(poll_portal_travel_tasks)
            .expect("the poll runs");
        assert_eq!(world.resource::<CurrentRoomDid>().0, "did:plc:bob");
    }

    /// **Only a guest is checked, and before anything is fetched** (#1969).
    /// A refused guest fetches nothing; an admitted one fetches; a
    /// signed-in traveller is never checked at all.
    #[test]
    fn only_a_guests_travel_runs_the_opt_out_check_and_before_the_fetch() {
        use std::cell::Cell;
        let run = |guest: bool, verdict: Result<(), GuestRefusal>| {
            let checked = Cell::new(false);
            let fetched = Cell::new(false);
            let outcome = futures_lite::future::block_on(travel_outcome(
                "did:plc:bob".into(),
                guest,
                |did| {
                    assert_eq!(did, "did:plc:bob");
                    checked.set(true);
                    async move { verdict }
                },
                |did| {
                    assert_eq!(did, "did:plc:bob");
                    fetched.set(true);
                    async { Ok(None) }
                },
            ));
            (outcome.map(|_| ()), checked.get(), fetched.get())
        };
        assert_eq!(
            run(true, Err(GuestRefusal::OptedOut)),
            (Err(GuestRefusal::OptedOut), true, false)
        );
        assert_eq!(run(true, Ok(())), (Ok(()), true, true));
        assert_eq!(
            run(false, Err(GuestRefusal::OptedOut)),
            (Ok(()), false, true),
            "a signed-in traveller was checked"
        );
    }

    /// **A guest's travel is not remembered as the browser's resume room**
    /// (#1969): only a signed-in traveller's is.
    #[test]
    fn only_a_signed_in_travel_is_remembered_for_the_next_load() {
        use std::cell::RefCell;
        let remembered = RefCell::new(Vec::new());
        remember_travelled_room(true, "did:plc:guestwent", |did| {
            remembered.borrow_mut().push(did.to_string())
        });
        remember_travelled_room(false, "did:plc:accountwent", |did| {
            remembered.borrow_mut().push(did.to_string())
        });
        assert_eq!(remembered.into_inner(), vec!["did:plc:accountwent"]);
    }

    /// #2100: what was asked for on the way to the door is what the journey
    /// goes on with - nobody is asked a second time - and a second answer to
    /// a journey that has arrived swaps nothing.
    #[test]
    fn a_journey_goes_on_from_what_was_ready_and_lands_once() {
        let mut world = travel_world(Ok(Ok(None)), false);
        let answer = world
            .query_filtered::<Entity, With<PortalTravelTask>>()
            .single(&world)
            .expect("the test's own answer");
        world.despawn(answer);
        let mut ready = crate::worlds::build_room_for_did("did:plc:bob");
        ready.default_landing = None;
        world.insert_resource(NextRegion::holding("did:plc:bob", ready.clone(), 0.0));
        let mut log = SessionLog::default();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut commands = Commands::new(&mut queue, &world);
        begin_portal_travel(
            &mut commands,
            &mut log,
            1.0,
            "did:plc:bob".into(),
            None,
            None,
            false,
        );
        queue.apply(&mut world);
        let landed = |world: &mut World| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
            while world.query::<&PortalTravelTask>().iter(world).count() > 0 {
                assert!(std::time::Instant::now() < deadline, "never landed");
                world
                    .run_system_cached(poll_portal_travel_tasks)
                    .expect("the poll runs");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        };
        landed(&mut world);
        assert_eq!(world.resource::<CurrentRoomDid>().0, "did:plc:bob");
        ready.sanitize();
        assert!(!crate::pds::records_differ(
            &world.resource::<LiveRoomRecord>().0,
            &ready
        ));

        // The second answer, to a journey that is building by now.
        let late = crate::worlds::build_room_for_did("did:plc:late");
        world.spawn(PortalTravelTask {
            task: bevy::tasks::IoTaskPool::get().spawn(async move { Ok(Ok(Some(late))) }),
            target_did: "did:plc:bob".into(),
            made: None,
        });
        landed(&mut world);
        assert!(
            !crate::pds::records_differ(&world.resource::<LiveRoomRecord>().0, &ready),
            "the second answer was installed"
        );
    }
}
