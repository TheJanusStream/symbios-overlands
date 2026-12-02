//! The door (#1969): visiting a world without signing in, from the sign-in
//! card.
//!
//! Two buttons on the card lead here. A link's card ([`EntryPlan::Confirm`])
//! puts "Visit @alice's world" first and "Sign in to enter" second, so the
//! stranger a link was sent to is one click from the world (owner decision 3
//! of 2026-12-01, #1227); the plain form offers "Visit without signing in"
//! beside the sign-in, using the Destination field. Native `--did X --guest`
//! presses it for the person at the shell ([`EntryPlan::AutoGuest`]); a link
//! never presses anything.
//!
//! A press spawns a [`GuestBeginTask`], the preflight: the field is read by
//! [`validation::validate_destination`] (through [`door`]), an `@handle` is
//! resolved to its DID, and the shared opt-out check
//! ([`crate::guest::open_to_guests`], which portal travel runs too) reads the
//! owner's labels and lets [`admission`](crate::guest::admission) decide.
//! [`poll_guest_begin_task`] then either starts the visit through
//! [`install_guest_visit`] - no identity and no relay - or puts the reason on
//! the card and starts nothing.
//!
//! [`EntryPlan::Confirm`]: crate::boot_params::EntryPlan::Confirm
//! [`EntryPlan::AutoGuest`]: crate::boot_params::EntryPlan::AutoGuest

use bevy::prelude::*;

use crate::boot_params::{BootParams, TargetPos};
use crate::guest::GuestRefusal;
use crate::state::AppState;

use super::LoginError;
use super::complete::install_guest_visit;
use super::validation::{self, Destination};

/// A visit the preflight let through: whose world, and where to stand in it.
pub struct GuestAdmitted {
    pub room_did: String,
    pub spawn_pos: Option<TargetPos>,
    pub spawn_yaw_deg: Option<f32>,
}

/// The admitted visit, or the sentence the card shows instead.
type GuestOutcome = Result<GuestAdmitted, String>;

/// The preflight of a visit without signing in, in flight (#1969). While one
/// exists the card shows that it is checking, and the login screen's world
/// backdrop is held off ([`super::mirror_login_activity`] counts it), since
/// the screen is about to hand over.
#[derive(Component)]
pub struct GuestBeginTask(bevy::tasks::Task<GuestOutcome>);

#[cfg(test)]
impl GuestBeginTask {
    /// A preflight that never lands, on `pool`: for a test that asks only
    /// whether one EXISTS.
    pub(crate) fn pending(pool: &bevy::tasks::TaskPool) -> Self {
        Self(pool.spawn(std::future::pending()))
    }
}

/// Why the door is shut while a sign-in is under way: a sign-in that lands
/// during a visit installs its account over the visit, so the two are never
/// in flight together. A web tab's saved-session resume counts.
pub(crate) const SIGN_IN_UNDER_WAY: &str =
    "A sign-in is under way. You can visit without signing in once it ends.";

/// Why a press of the door started nothing on a blank Destination: blank
/// means "your own world", and a visit without an account has no world of
/// its own.
pub(crate) const NO_DESTINATION: &str =
    "Type whose world to visit in Destination above - an @handle like alice.bsky.social.";

/// Why a press of the door started nothing on a Destination it cannot read,
/// or a DID that is not written as one.
pub(crate) const NOT_A_DESTINATION: &str = "Destination above is not a world to visit - type an \
     @handle like alice.bsky.social, or a did:… identifier.";

/// The line the card shows while the preflight runs.
pub(crate) const CHECKING_LINE: &str = "Checking that this world is open to guests…";

/// What a press of the door visits, or why it starts nothing (#1969). Pure:
/// the press acts on this answer, and a refusal goes on the card's error
/// line.
///
/// The field goes through the sign-in form's own reader,
/// [`validation::validate_destination`], so the two agree on what a
/// destination is; refused on top are "your own world" (a blank field) and a
/// DID not written the way a resolvable one is
/// ([`is_did_syntax`](crate::pds::xrpc::is_did_syntax)), with every
/// unreadable answer told one way.
pub fn door(field: &str, sign_in_in_flight: bool) -> Result<Destination, &'static str> {
    if sign_in_in_flight {
        return Err(SIGN_IN_UNDER_WAY);
    }
    match validation::validate_destination(field) {
        Ok(Destination::Home) => Err(NO_DESTINATION),
        Ok(Destination::Did(did)) if !crate::pds::xrpc::is_did_syntax(&did) => {
            Err(NOT_A_DESTINATION)
        }
        Ok(destination) => Ok(destination),
        Err(_) => Err(NOT_A_DESTINATION),
    }
}

/// Why the door's button is greyed, if it is (#1969): only while a sign-in
/// runs. A blank or unreadable Destination leaves it pressable, and the
/// press says why it started nothing ([`door`]) on the card's error line,
/// where it can be read without hovering.
pub fn door_greyed(sign_in_in_flight: bool) -> Option<&'static str> {
    sign_in_in_flight.then_some(SIGN_IN_UNDER_WAY)
}

/// Whether the card is idle - its buttons drawn and pressable (#1969): no
/// sign-in in flight, no preflight, and no hand-over under way. The
/// hand-over is the frame after an admitted preflight lands, when the task
/// is gone but the visit is installed and the state change is still
/// pending; a press then would start a sign-in on top of the visit.
pub fn card_idle(sign_in_in_flight: bool, visiting: bool, handing_over: bool) -> bool {
    !sign_in_in_flight && !visiting && !handing_over
}

/// What a button on the card does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardAction {
    /// Start a sign-in.
    SignIn,
    /// Visit without signing in.
    Visit,
}

/// The card's two buttons, primary first (#1969).
///
/// `link_name` is the name of the world a link chose, while the Destination
/// field still names it: then the visit leads, one click, and signing in is
/// the second choice (owner decision 3) - unless the link also names an
/// account server or a relay (`link_signs_in`), which only a sign-in uses,
/// so the sign-in leads and the visit is the second choice. Otherwise the
/// sign-in leads, as it always has, and the visit stands beside it.
pub fn card_buttons(link_name: Option<&str>, link_signs_in: bool) -> [(CardAction, String); 2] {
    match link_name {
        Some(name) if link_signs_in => [
            (CardAction::SignIn, String::from("Sign in to enter")),
            (CardAction::Visit, format!("Visit {name}'s world")),
        ],
        Some(name) => [
            (CardAction::Visit, format!("Visit {name}'s world")),
            (CardAction::SignIn, String::from("Sign in to enter")),
        ],
        None => [
            (CardAction::SignIn, String::from("Enter the Overlands")),
            (CardAction::Visit, String::from("Visit without signing in")),
        ],
    }
}

/// What Enter presses (#848, #1969): from an Advanced field - the account
/// server or the relay, which only a sign-in reads - always the sign-in;
/// from the Destination field, the card's primary, whichever it is.
pub fn enter_presses(
    primary: CardAction,
    from_destination: bool,
    from_advanced: bool,
) -> Option<CardAction> {
    if from_advanced {
        Some(CardAction::SignIn)
    } else if from_destination {
        Some(primary)
    } else {
        None
    }
}

/// Whether the Destination field still names the boot destination: the two
/// read as the same handle or DID. A blank or unreadable field names none.
pub fn same_destination(field: &str, boot: &str) -> bool {
    match (
        validation::validate_destination(field),
        validation::validate_destination(boot),
    ) {
        (Ok(a), Ok(b)) => a != Destination::Home && a == b,
        _ => false,
    }
}

/// The spawn pose a visit carries: the link's (or the shell's), while the
/// field still names the destination it came with. A visit somewhere else
/// lands where that world lands anybody.
pub fn visit_pose(boot: Option<&BootParams>, field: &str) -> (Option<TargetPos>, Option<f32>) {
    match boot {
        Some(boot)
            if boot
                .target_did
                .as_deref()
                .is_some_and(|did| same_destination(field, did)) =>
        {
            (boot.target_pos, boot.target_yaw_deg)
        }
        _ => (None, None),
    }
}

/// `handle`'s DID, through the public AppView, bounded here by `run_or`
/// (the client's own timeouts on native, a browser timer on the web). A
/// timeout says so in words that are not a sign-in stage's, so the card
/// neither rewrites it nor offers a saved session's Retry beside it.
async fn resolve_destination_handle(handle: String) -> Result<String, String> {
    let too_slow =
        format!("Looking up @{handle} took too long - check your connection and try again.");
    let lookup = async move {
        let http = crate::config::http::default_client();
        crate::pds::resolve_handle(&http, &handle).await
    };
    crate::config::http::run_or(lookup, Err(too_slow)).await
}

/// The preflight's chain (#1969) over injected steps, so its order is
/// testable without a network: an `@handle` is resolved to its DID
/// (`resolve`), then the owner's opt-out is checked (`check`, the shared
/// [`crate::guest::opt_out_check`] in production). The world's DID, or the
/// sentence the card shows.
async fn preflight<R, RF, C, CF>(
    destination: Destination,
    resolve: R,
    check: C,
) -> Result<String, String>
where
    R: FnOnce(String) -> RF,
    RF: std::future::Future<Output = Result<String, String>>,
    C: FnOnce(String) -> CF,
    CF: std::future::Future<Output = Result<(), GuestRefusal>>,
{
    let room_did = match destination {
        Destination::Did(did) => did,
        Destination::Handle(handle) => resolve(handle).await?,
        Destination::Home => return Err(NO_DESTINATION.to_string()),
    };
    check(room_did.clone())
        .await
        .map_err(|refusal| refusal.sentence().to_string())?;
    Ok(room_did)
}

/// Spawn the preflight for `destination` (#1969), the way the sign-in's
/// begin task is spawned: on the I/O pool, every request bounded inside its
/// own fetch. Steps: [`preflight`] over the real handle lookup and the
/// shared opt-out check.
pub(crate) fn spawn_guest_begin_task(
    commands: &mut Commands,
    destination: Destination,
    spawn_pos: Option<TargetPos>,
    spawn_yaw_deg: Option<f32>,
) {
    let task = bevy::tasks::IoTaskPool::get().spawn(async move {
        let room_did = preflight(
            destination,
            resolve_destination_handle,
            crate::guest::open_to_guests,
        )
        .await?;
        Ok(GuestAdmitted {
            room_did,
            spawn_pos,
            spawn_yaw_deg,
        })
    });
    commands.spawn(GuestBeginTask(task));
}

/// Drain finished [`GuestBeginTask`]s (#1969): an admitted visit is started
/// through [`install_guest_visit`] - the visit and the arrival, no identity
/// and no relay - and a refused one puts its sentence on the card and
/// leaves nothing behind, still on the sign-in screen.
pub fn poll_guest_begin_task(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut GuestBeginTask)>,
    mut next_state: ResMut<NextState<AppState>>,
    mut login_error: ResMut<LoginError>,
) {
    for (entity, mut task) in &mut tasks {
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.0))
        else {
            continue;
        };
        commands.entity(entity).despawn();
        match result {
            Ok(admitted) => install_guest_visit(
                &mut commands,
                &mut next_state,
                admitted.room_did,
                admitted.spawn_pos,
                admitted.spawn_yaw_deg,
            ),
            Err(sentence) => {
                info!("A visit without signing in was not started: {sentence}");
                login_error.0 = Some(sentence);
            }
        }
    }
}

/// `OnExit(Login)`: drop a preflight still in flight. Its answer is about a
/// sign-in screen that is no longer there, and polled on the next visit to
/// the form it would start a visit nobody asked for then.
pub fn cancel_guest_begin_tasks(
    mut commands: Commands,
    tasks: Query<Entity, With<GuestBeginTask>>,
) {
    for entity in &tasks {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    /// **The door says why a press started nothing** (#1969): a blank
    /// Destination is "your own world", which a visit without an account
    /// does not have; an unreadable one is not a world, and neither is a DID
    /// not written as a resolvable one (L1); a readable one opens with the
    /// form's own reading of it.
    #[test]
    fn a_blank_or_unreadable_destination_shuts_the_door_with_its_reason() {
        for blank in ["", "   ", "@"] {
            assert_eq!(door(blank, false), Err(NO_DESTINATION), "{blank:?}");
        }
        for unreadable in [
            "alice",
            "alice bsky social",
            "did:plc:",
            "did:",
            "did:plc:abc123",
            "did:foo:bar",
            "did:key:z6Mk",
            "did:web:exa mple.com",
            "did:web:example.com/path",
        ] {
            assert_eq!(
                door(unreadable, false),
                Err(NOT_A_DESTINATION),
                "{unreadable:?}"
            );
        }
        assert_eq!(
            door("@Alice.Bsky.Social", false),
            Ok(Destination::Handle("alice.bsky.social".into()))
        );
        assert_eq!(
            door("did:plc:abcdefghijklmnopqrstuvwx", false),
            Ok(Destination::Did("did:plc:abcdefghijklmnopqrstuvwx".into()))
        );
        assert_eq!(
            door("did:web:example.com", false),
            Ok(Destination::Did("did:web:example.com".into()))
        );
    }

    /// **The door is greyed only while a sign-in runs** (#1969, L3): a
    /// blank or unreadable Destination leaves it pressable, and the press
    /// puts the reason on the card's error line instead of a hover nobody
    /// finds.
    #[test]
    fn the_door_is_greyed_only_while_a_sign_in_runs() {
        assert_eq!(door_greyed(true), Some(SIGN_IN_UNDER_WAY));
        assert_eq!(door_greyed(false), None);
    }

    /// **The card is not idle while a visit hands over** (#1969, L7): the
    /// frame after an admitted preflight has no task left, but a visit is
    /// installed and the state change pending, and a press then would
    /// start a sign-in on top of the visit.
    #[test]
    fn the_card_is_not_idle_while_a_visit_hands_over() {
        assert!(card_idle(false, false, false));
        assert!(!card_idle(false, false, true), "idle during the hand-over");
        assert!(!card_idle(true, false, false));
        assert!(!card_idle(false, true, false));
    }

    /// **Enter from an Advanced field always signs in** (#1969, L4): the
    /// account server and the relay are read only by a sign-in, so typing
    /// one and pressing Enter must not start a visit, even on a link's card
    /// where the visit leads. From the Destination field Enter presses the
    /// primary, as before.
    #[test]
    fn enter_from_an_advanced_field_signs_in_and_from_destination_presses_the_primary() {
        for primary in [CardAction::Visit, CardAction::SignIn] {
            assert_eq!(
                enter_presses(primary, false, true),
                Some(CardAction::SignIn)
            );
            assert_eq!(enter_presses(primary, true, true), Some(CardAction::SignIn));
            assert_eq!(enter_presses(primary, true, false), Some(primary));
            assert_eq!(enter_presses(primary, false, false), None);
        }
    }

    /// **The preflight resolves a handle, then checks, then admits** (#1969).
    /// Over fakes: the checked DID is the one the handle resolved to, a
    /// refusal comes back as its sentence, a failed lookup comes back as
    /// its own words without a check, and a DID is checked as typed.
    #[test]
    fn the_preflight_resolves_then_runs_the_shared_check() {
        use std::cell::RefCell;
        let checked = RefCell::new(Vec::<String>::new());
        let run = |destination: Destination,
                   resolved: Result<String, String>,
                   verdict: Result<(), GuestRefusal>| {
            futures_lite::future::block_on(preflight(
                destination,
                |_handle| async move { resolved },
                |did| {
                    checked.borrow_mut().push(did);
                    async move { verdict }
                },
            ))
        };
        assert_eq!(
            run(
                Destination::Handle("bob.test".into()),
                Ok("did:plc:bob".into()),
                Ok(())
            ),
            Ok("did:plc:bob".into())
        );
        assert_eq!(
            run(
                Destination::Handle("bob.test".into()),
                Ok("did:plc:bob".into()),
                Err(GuestRefusal::OptedOut)
            ),
            Err(GuestRefusal::OptedOut.sentence().to_string())
        );
        assert_eq!(
            run(
                Destination::Did("did:plc:carol".into()),
                Err("never asked".into()),
                Err(GuestRefusal::Unchecked)
            ),
            Err(GuestRefusal::Unchecked.sentence().to_string())
        );
        assert_eq!(
            run(
                Destination::Handle("nobody.test".into()),
                Err("No account is called @nobody.test.".into()),
                Ok(())
            ),
            Err("No account is called @nobody.test.".into())
        );
        assert_eq!(
            checked.into_inner(),
            vec!["did:plc:bob", "did:plc:bob", "did:plc:carol"],
            "a check ran on the wrong DID, or after a failed lookup"
        );
    }

    /// **The door is shut while a sign-in is in flight** (#1969, A2's critic):
    /// a web resume that lands mid-visit installs its account over the visit,
    /// and so does any other sign-in. The reason wins over the field, so a
    /// filled-in Destination does not open it.
    #[test]
    fn the_door_is_shut_while_a_resume_or_any_sign_in_is_in_flight() {
        for field in ["", "alice.bsky.social", "did:plc:abc123", "alice"] {
            assert_eq!(door(field, true), Err(SIGN_IN_UNDER_WAY), "{field:?}");
        }
    }

    /// The reasons are the card's words: the sign-in one on the greyed
    /// button's hover, and each, for a press the door refused, as the card's
    /// error - which must not rewrite them.
    #[test]
    fn the_doors_reasons_pass_through_the_card_unchanged() {
        for reason in [SIGN_IN_UNDER_WAY, NO_DESTINATION, NOT_A_DESTINATION] {
            assert_eq!(
                super::super::friendly_login_error(reason),
                (reason.to_string(), None),
                "{reason}"
            );
        }
    }

    /// A link's card leads with the visit, one click (owner decision 3,
    /// #1227 holds: nothing is pressed for the stranger) - unless the link
    /// names an account server or a relay, which only a sign-in uses (L4);
    /// the plain form leads with the sign-in and offers the visit beside it.
    #[test]
    fn a_links_card_leads_with_the_visit_and_the_plain_form_with_the_sign_in() {
        assert_eq!(
            card_buttons(Some("@alice.bsky.social"), false),
            [
                (CardAction::Visit, "Visit @alice.bsky.social's world".into()),
                (CardAction::SignIn, "Sign in to enter".into()),
            ]
        );
        assert_eq!(
            card_buttons(Some("@alice.bsky.social"), true),
            [
                (CardAction::SignIn, "Sign in to enter".into()),
                (CardAction::Visit, "Visit @alice.bsky.social's world".into()),
            ],
            "a link carrying pds= or relay= leads with the sign-in"
        );
        assert_eq!(
            card_buttons(Some("did:plc:z72i7hdy…"), false),
            [
                (CardAction::Visit, "Visit did:plc:z72i7hdy…'s world".into()),
                (CardAction::SignIn, "Sign in to enter".into()),
            ]
        );
        assert_eq!(
            card_buttons(None, true),
            card_buttons(None, false),
            "the plain form is the same either way"
        );
        assert_eq!(
            card_buttons(None, false),
            [
                (CardAction::SignIn, "Enter the Overlands".into()),
                (CardAction::Visit, "Visit without signing in".into()),
            ]
        );
    }

    /// The link's name and pose belong to the link's destination: they stay
    /// while the field still names it, however it is spelt, and go the
    /// moment it names somewhere else.
    #[test]
    fn the_links_pose_follows_the_field_only_while_it_names_the_link() {
        let pos = TargetPos {
            x: 1.0,
            y: None,
            z: 2.0,
        };
        let boot = BootParams {
            target_did: Some("Alice.Bsky.Social".into()),
            target_pos: Some(pos),
            target_yaw_deg: Some(90.0),
            autosubmit: true,
            ..BootParams::default()
        };
        assert!(same_destination("@alice.bsky.social", "Alice.Bsky.Social"));
        assert!(same_destination(" did:plc:abc ", "did:plc:abc"));
        assert!(!same_destination("", ""), "blank is nobody's world");
        assert!(!same_destination("alice", "alice"), "unreadable names none");
        assert!(!same_destination("bob.bsky.social", "alice.bsky.social"));
        assert_eq!(
            visit_pose(Some(&boot), "@alice.bsky.social"),
            (Some(pos), Some(90.0))
        );
        assert_eq!(visit_pose(Some(&boot), "bob.bsky.social"), (None, None));
        assert_eq!(visit_pose(Some(&boot), ""), (None, None));
        assert_eq!(visit_pose(None, "alice.bsky.social"), (None, None));
    }

    /// An App with the poll registered on the sign-in screen, as `run` has
    /// it.
    fn poll_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin));
        app.init_state::<AppState>();
        app.init_resource::<LoginError>();
        app.add_systems(
            Update,
            poll_guest_begin_task.run_if(in_state(AppState::Login)),
        );
        app.add_systems(OnExit(AppState::Login), cancel_guest_begin_tasks);
        app
    }

    /// A finished task with `outcome`, spawned into `app`.
    fn spawn_finished(app: &mut App, outcome: GuestOutcome) {
        let pool = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let task = pool.spawn(async move { outcome });
        let give_up_at = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !task.is_finished() && std::time::Instant::now() < give_up_at {
            std::thread::yield_now();
        }
        assert!(task.is_finished(), "the task never landed");
        app.world_mut().spawn(GuestBeginTask(task));
    }

    fn tasks_left(app: &mut App) -> usize {
        let world = app.world_mut();
        let mut tasks = world.query_filtered::<(), With<GuestBeginTask>>();
        tasks.iter(world).count()
    }

    fn state(app: &App) -> AppState {
        app.world().resource::<State<AppState>>().get().clone()
    }

    /// **An admitted visit starts; a refused one starts nothing** (#1969).
    /// The admitted poll leaves a `GuestVisit` and moves on to Loading, with
    /// the destination's pose handed forward; the refused one leaves the
    /// sentence on the card, no visit, no arrival, and the sign-in screen.
    #[test]
    fn the_poll_starts_an_admitted_visit_and_leaves_a_refused_one_on_the_card() {
        let mut app = poll_app();
        let pos = TargetPos {
            x: 3.0,
            y: Some(4.0),
            z: 5.0,
        };
        spawn_finished(
            &mut app,
            Ok(GuestAdmitted {
                room_did: "did:plc:bob".into(),
                spawn_pos: Some(pos),
                spawn_yaw_deg: Some(45.0),
            }),
        );
        app.update();
        app.update();
        assert_eq!(state(&app), AppState::Loading);
        assert!(app.world().contains_resource::<crate::guest::GuestVisit>());
        assert_eq!(
            app.world().resource::<crate::state::CurrentRoomDid>().0,
            "did:plc:bob"
        );
        let placement = app
            .world()
            .resource::<crate::state::PendingSpawnPlacement>();
        assert_eq!(placement.pos, Some(pos));
        assert_eq!(placement.yaw_deg, Some(45.0));
        assert_eq!(tasks_left(&mut app), 0, "the task is drained");

        let mut app = poll_app();
        let refusal = GuestRefusal::OptedOut.sentence().to_string();
        spawn_finished(&mut app, Err(refusal.clone()));
        app.update();
        app.update();
        assert_eq!(state(&app), AppState::Login);
        assert!(!app.world().contains_resource::<crate::guest::GuestVisit>());
        assert!(
            !app.world()
                .contains_resource::<crate::boot_params::BootEntrySpent>(),
            "a refused visit spent the link"
        );
        assert!(
            !app.world()
                .contains_resource::<crate::state::CurrentRoomDid>()
        );
        assert_eq!(app.world().resource::<LoginError>().0, Some(refusal));
    }

    /// A preflight still running when the sign-in screen goes is dropped,
    /// so its answer cannot start a visit on a later visit to the form.
    #[test]
    fn a_preflight_still_running_when_the_screen_goes_is_dropped() {
        let mut app = poll_app();
        let pool = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        app.world_mut()
            .spawn(GuestBeginTask(pool.spawn(std::future::pending())));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Loading);
        app.update();
        assert_eq!(state(&app), AppState::Loading);
        assert_eq!(
            tasks_left(&mut app),
            0,
            "the preflight outlived the sign-in screen"
        );
    }
}
