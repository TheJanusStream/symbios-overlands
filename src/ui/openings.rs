//! What one reads and answers in front of an opening (#2101): where it leads,
//! or why nobody goes in - and what is to become of unsaved work.
//!
//! # The question comes early
//!
//! Leaving a world lets go of what is not saved in it, and every other door
//! asks about that when one is through it, with a dialog that stops the game.
//! In front of an opening that would throw a runner out of their jump. So the
//! question stands on the sign while they still walk up ([`UnsavedWork`]), as
//! a card that stops nobody; until it is answered - or the save it asked for
//! is done - the opening is held shut, and whoever turns away has lost
//! nothing. Whoever is in the opening is through.
//!
//! [`set_out`] has the last word all the same: a change made between the
//! card's last look and the line turns the body back a step before it, and
//! nothing is let go that nobody was asked about.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::avatar::BskyProfileCache;
use crate::crossing::door::{Gate, Verdict, Why};
use crate::crossing::frame::Frame;
use crate::crossing::journey::{Passage, Stage};
use crate::crossing::{Opening, Unsaved, UnsavedWork};
use crate::guest::GuestVisit;
use crate::network::presence::travel_label;
use crate::oauth::OauthRefreshCtx;
use crate::state::{CurrentRoomDid, LocalPlayer, TravelingTo};
use crate::ui::editable::RecoveryMarkers;
use crate::ui::travel::{PORTAL_PROMPT_RADIUS_M, WorldNames};
use crate::ui::unsaved_guard::{
    GuardFeedbacks, GuardPublishTasks, GuardRecords, GuardedAction, TravelVia, UnsavedGuard,
};
use avian3d::prelude::LinearVelocity;
use bevy_symbios_multiuser::auth::AtprotoSession;

/// The openings, as the sign reads them.
pub(crate) type Openings<'w, 's> =
    Query<'w, 's, (&'static Opening, &'static Gate, &'static GlobalTransform)>;

/// The nearest opening whose sign can be read from `from`.
pub(crate) fn opening_near<'a>(
    openings: &'a Openings,
    from: Vec3,
) -> Option<(&'a Opening, &'a Gate)> {
    openings_within(openings, from, PORTAL_PROMPT_RADIUS_M)
        // One that a game hides says nothing to anybody.
        .filter(|(.., gate)| gate.verdict != Verdict::Hidden)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, opening, gate)| (opening, gate))
}

fn openings_within<'a>(
    openings: &'a Openings,
    from: Vec3,
    reach: f32,
) -> impl Iterator<Item = (f32, &'a Opening, &'a Gate)> {
    openings.iter().filter_map(move |(opening, gate, at)| {
        let far = Frame::of(at, opening.size)?.distance(from);
        (far <= reach).then_some((far, opening, gate))
    })
}

/// How many seconds ahead of an opening its card is up, and at most how far.
const CARD_SECS: f32 = 5.0;
const CARD_MOST_M: f32 = 40.0;

/// The least time between two looks at whether there is unsaved work (s): it
/// compares two whole records.
const LOOK_AGAIN_SECS: f64 = 0.5;

fn leads_away(opening: &Opening, room: Option<&CurrentRoomDid>) -> bool {
    !opening.target_did.is_empty() && room.is_none_or(|room| room.0 != opening.target_did)
}

fn owns(session: Option<&AtprotoSession>, room: Option<&CurrentRoomDid>) -> bool {
    matches!((session, room), (Some(session), Some(room)) if session.did == room.0)
}

/// The way out of here `opening` is, as the unsaved work's own rules know it.
fn leaving(target_did: &str, target_pos: Vec3) -> GuardedAction {
    GuardedAction::PortalTravel {
        via: TravelVia::Portal,
        target_did: target_did.to_owned(),
        target_label: None,
        target_pos: Some(target_pos),
    }
}

/// Look whether there is unsaved work while somebody is on their way to an
/// opening that leads out.
#[allow(clippy::too_many_arguments)]
pub fn mind_unsaved_work(
    mut unsaved: ResMut<UnsavedWork>,
    records: GuardRecords,
    tasks: GuardPublishTasks,
    session: Option<Res<AtprotoSession>>,
    room: Option<Res<CurrentRoomDid>>,
    players: Query<(&GlobalTransform, Option<&LinearVelocity>), With<LocalPlayer>>,
    openings: Openings,
    time: Res<Time>,
    // Whether there was any at the last look, and when that was.
    mut looked: Local<Option<(bool, f64)>>,
    mut stale: Local<bool>,
    mut staged: Local<bool>,
) {
    *stale |= records.room_touched();
    // "Go without saving" was said of the work as it was then. What is edited
    // after it is asked about again.
    let had_staged = std::mem::replace(&mut *staged, records.sound_staged());
    if unsaved.without.is_some() && (records.room_edited() || (*staged && !had_staged)) {
        unsaved.without = None;
    }
    let near = players.single().is_ok_and(|(at, velocity)| {
        let speed = velocity.map_or(0.0, |velocity| velocity.0.length());
        let reach = (speed * CARD_SECS).clamp(PORTAL_PROMPT_RADIUS_M, CARD_MOST_M);
        openings_within(&openings, at.translation(), reach)
            .any(|(_, opening, _)| leads_away(opening, room.as_deref()))
    });
    if !near || !owns(session.as_deref(), room.as_deref()) {
        // Whoever turns away is asked again.
        unsaved.set_if_neq(UnsavedWork::default());
        *looked = None;
        return;
    }
    let now = time.elapsed_secs_f64();
    let dirty = match *looked {
        Some((dirty, at)) if !*stale || now - at < LOOK_AGAIN_SECS => dirty,
        _ => {
            *stale = false;
            let dirty = records.unsaved_room();
            *looked = Some((dirty, now));
            dirty
        }
    };
    let state = match (dirty, tasks.saving_room()) {
        (false, _) => Unsaved::Nothing,
        (true, true) => Unsaved::Saving,
        (true, false) => Unsaved::Asks,
    };
    if unsaved.state != state {
        unsaved.state = state;
    }
    if state == Unsaved::Nothing && unsaved.without.is_some() {
        unsaved.without = None;
    }
}

/// Whoever is over the line of an opening that leads out sets out from here:
/// the one place a journey through an opening begins.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn set_out(
    mut commands: Commands,
    passage: Option<ResMut<Passage>>,
    records: GuardRecords,
    unsaved: Res<UnsavedWork>,
    session: Option<Res<AtprotoSession>>,
    room: Option<Res<CurrentRoomDid>>,
    (guard, traveling, guest): (
        Option<Res<UnsavedGuard>>,
        Option<Res<TravelingTo>>,
        Option<Res<GuestVisit>>,
    ),
    time: Res<Time>,
    mut log: ResMut<crate::diagnostics::SessionLog>,
) {
    let Some(mut passage) = passage.filter(|passage| passage.stage == Stage::AtTheLine) else {
        return;
    };
    let asked = unsaved.without.as_deref() == Some(passage.target_did.as_str());
    let unasked = !asked && owns(session.as_deref(), room.as_deref()) && records.unsaved_room();
    // Another question is up already, or another journey is under way.
    if unasked || guard.is_some() || traveling.is_some() {
        passage.stage = Stage::TurnedBack;
        return;
    }
    passage.stage = Stage::OnTheWay;
    commands.queue(crate::ui::drafts::let_go(leaving(
        &passage.target_did,
        passage.target_pos,
    )));
    crate::player::begin_portal_travel(
        &mut commands,
        &mut log,
        time.elapsed_secs_f64(),
        passage.target_did.clone(),
        None,
        Some(passage.target_pos),
        guest.is_some(),
    );
}

/// The line on the sign, if it has one. `leads_to` is the far world's name,
/// for an opening that leads out of this one.
fn sign_text(verdict: Verdict, leads_to: Option<&str>) -> Option<String> {
    match (verdict, leads_to) {
        (Verdict::Shut(why), _) => Some(why.words().to_owned()),
        (Verdict::Asking, Some(_)) => Some("Asking the other side…".to_owned()),
        (Verdict::Open, Some(name)) => Some(format!("Leads to {name}'s world")),
        _ => None,
    }
}

/// The sign itself, bottom centre, where a portal's stands - with the question
/// about unsaved work on it while that is what keeps the opening shut.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn opening_sign_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    players: Query<&GlobalTransform, With<LocalPlayer>>,
    openings: Openings,
    room: Option<Res<CurrentRoomDid>>,
    (traveling, guard, gateway_dismissed): (
        Option<Res<TravelingTo>>,
        Option<Res<UnsavedGuard>>,
        Option<Res<crate::ui::gateway::GatewayDismissed>>,
    ),
    profiles: Res<BskyProfileCache>,
    names: Res<WorldNames>,
    guest: Option<Res<GuestVisit>>,
    mut unsaved: ResMut<UnsavedWork>,
    mut records: GuardRecords,
    mut feedbacks: GuardFeedbacks,
    recoveries: RecoveryMarkers,
    (session, refresh): (Option<Res<AtprotoSession>>, Option<Res<OauthRefreshCtx>>),
    time: Res<Time>,
) {
    if traveling.is_some() || guard.is_some() || gateway_dismissed.is_some() {
        return;
    }
    let Some((opening, gate)) = players.single().ok().and_then(|at| {
        // The card is up as soon as its question holds the opening shut, the
        // sign once one can read it.
        openings_within(&openings, at.translation(), CARD_MOST_M)
            .filter(|(far, _, gate)| {
                gate.verdict != Verdict::Hidden
                    && (*far <= PORTAL_PROMPT_RADIUS_M || asks(gate.verdict))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, opening, gate)| (opening, gate))
    }) else {
        return;
    };
    let did = opening.target_did.as_str();
    let name = leads_away(opening, room.as_deref()).then(|| {
        if guest.is_some() && names.hidden_for_guest(did) {
            "somebody".to_owned()
        } else {
            travel_label(&profiles, did, names.get(did))
        }
    });
    let Some(text) = sign_text(gate.verdict, name.as_deref()) else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    egui::Window::new("opening-sign")
        .title_bar(false)
        .resizable(false)
        .interactable(asks(gate.verdict))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -24.0])
        .show(ctx, |ui| {
            if !asks(gate.verdict) {
                ui.label(text);
                return;
            }
            let theme = crate::ui::theme::current(ui.ctx());
            let name = name.as_deref().unwrap_or("another");
            if unsaved.state == Unsaved::Saving {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Saving…");
                });
            } else {
                ui.label("You have unsaved changes to this world.");
                if let Some(why) = feedbacks.room_failure() {
                    ui.colored_label(theme.status.error, why);
                }
            }
            let blocked = records.save_blocked(&recoveries);
            let signed_in = session.as_deref().zip(refresh.as_deref());
            ui.horizontal(|ui| {
                if unsaved.state != Unsaved::Saving
                    && ui
                        .add_enabled(
                            blocked.is_none() && signed_in.is_some(),
                            egui::Button::new("Save"),
                        )
                        .on_disabled_hover_text(blocked.unwrap_or_default())
                        .clicked()
                    && let (Some((session, refresh)), Some(room)) = (signed_in, room.as_deref())
                {
                    records.save_room(
                        &mut commands,
                        &mut feedbacks,
                        session,
                        refresh,
                        room.0.clone(),
                        time.elapsed_secs_f64(),
                    );
                }
                if ui
                    .add(crate::ui::confirm::danger_button(
                        "Go without saving",
                        &theme,
                    ))
                    .on_hover_text(format!(
                        "They are let go of once you step through to {name}'s world"
                    ))
                    .clicked()
                {
                    unsaved.without = Some(did.to_owned());
                }
            });
        });
}

/// Whether it is unsaved work that keeps an opening shut.
fn asks(verdict: Verdict) -> bool {
    matches!(verdict, Verdict::Shut(Why::Unsaved | Why::Saving))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_says_where_it_leads_or_why_not() {
        assert_eq!(sign_text(Verdict::Open, None), None, "within one world");
        assert_eq!(sign_text(Verdict::ArriveOnly, None), None);
        assert_eq!(sign_text(Verdict::Hidden, Some("@bob")), None);
        assert_eq!(
            sign_text(Verdict::Open, Some("@bob")).as_deref(),
            Some("Leads to @bob's world")
        );
        assert_eq!(
            sign_text(Verdict::Shut(Why::FarLatch), Some("@bob")).as_deref(),
            Some("Shut from the other side.")
        );
        assert!(asks(Verdict::Shut(Why::Unsaved)) && !asks(Verdict::Shut(Why::FarLatch)));
    }

    /// "Go without saving" is said of the work there is, and of none that comes
    /// after it: an edit made on the way to the opening is asked about anew.
    #[test]
    fn what_is_edited_after_the_answer_is_asked_about_again() {
        use crate::state::{LiveRoomRecord, StoredRoomRecord};
        use bevy::ecs::system::RunSystemOnce as _;
        const HERE: &str = "did:plc:alice";
        const BOB: &str = "did:plc:bob";
        let mut app = App::new();
        let world = app.world_mut();
        let saved = crate::seeded_defaults::build_room_for_did(HERE);
        let mut live = saved.clone();
        live.placements.pop();
        live.generators.clear();
        world.insert_resource(LiveRoomRecord(live));
        world.insert_resource(StoredRoomRecord(saved.clone()));
        world.init_resource::<crate::ui::room::RoomEditorState>();
        world.init_resource::<crate::ui::avatar::AvatarEditorState>();
        world.init_resource::<Time>();
        world.init_resource::<UnsavedWork>();
        world.insert_resource(
            crate::oauth::stand_in::stand_in_session(HERE, "alice").expect("a session"),
        );
        world.insert_resource(CurrentRoomDid(HERE.into()));
        world.spawn((LocalPlayer, GlobalTransform::default()));
        world.spawn((
            Opening {
                half: default(),
                target_did: BOB.into(),
                target_pos: Vec3::ZERO,
                size: Vec3::new(3.0, 3.0, 0.0),
                key: (0, Vec::new()),
                arrives: true,
            },
            Gate::default(),
            GlobalTransform::from_xyz(0.0, 0.0, -4.0),
        ));
        app.add_systems(Update, mind_unsaved_work);
        let without = |app: &App| app.world().resource::<UnsavedWork>().without.is_some();
        app.update();
        assert_eq!(app.world().resource::<UnsavedWork>().state, Unsaved::Asks);
        app.world_mut().resource_mut::<UnsavedWork>().without = Some(BOB.into());
        app.update();
        app.update();
        assert!(without(&app), "it stands while nothing is edited");
        app.world_mut()
            .run_system_once(|mut live: ResMut<LiveRoomRecord>| {
                live.0.placements.pop();
            })
            .expect("it runs");
        app.update();
        assert!(!without(&app), "an edit after it");
        app.world_mut().resource_mut::<UnsavedWork>().without = Some(BOB.into());
        app.world_mut().resource_mut::<LiveRoomRecord>().0 = saved;
        app.update();
        assert!(!without(&app));
    }

    /// Nothing is let go that nobody was asked about: with unsaved work in the
    /// owner's own world whoever is over the line is turned back, and with it
    /// saved, or given up on for this very opening, the journey begins.
    #[test]
    fn nobody_sets_out_over_unsaved_work_unasked() {
        use crate::state::{LiveRoomRecord, StoredRoomRecord};
        const HERE: &str = "did:plc:alice";
        const BOB: &str = "did:plc:bob";
        for (what, edited, without, goes) in [
            ("nothing unsaved", false, None, true),
            ("unsaved", true, None, false),
            (
                "given up on for another",
                true,
                Some("did:plc:carol"),
                false,
            ),
            ("given up on", true, Some(BOB), true),
        ] {
            let mut world = World::new();
            let saved = crate::seeded_defaults::build_room_for_did(HERE);
            let mut live = saved.clone();
            if edited {
                live.placements.pop();
                live.generators.clear();
            }
            world.insert_resource(LiveRoomRecord(live));
            world.insert_resource(StoredRoomRecord(saved));
            world.init_resource::<crate::ui::room::RoomEditorState>();
            world.init_resource::<crate::ui::avatar::AvatarEditorState>();
            world.init_resource::<crate::diagnostics::SessionLog>();
            world.insert_resource(crate::next_region::NextRegion::told(BOB, Ok(Vec::new())));
            world.init_resource::<Time>();
            world.insert_resource(
                crate::oauth::stand_in::stand_in_session(HERE, "alice").expect("a session"),
            );
            world.insert_resource(CurrentRoomDid(HERE.into()));
            world.insert_resource(UnsavedWork {
                state: Unsaved::Nothing,
                without: without.map(str::to_owned),
            });
            let mut passage = Passage::under_way(HERE, "door", BOB, "cellar");
            passage.stage = Stage::AtTheLine;
            world.insert_resource(passage);
            world.run_system_cached(set_out).expect("it runs");
            let stage = world.resource::<Passage>().stage;
            let expected = if goes {
                Stage::OnTheWay
            } else {
                Stage::TurnedBack
            };
            assert_eq!(stage, expected, "{what}");
            assert_eq!(world.contains_resource::<TravelingTo>(), goes, "{what}");
        }
    }
}
