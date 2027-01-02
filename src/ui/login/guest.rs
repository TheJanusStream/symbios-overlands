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
//! Under the plain form's buttons, the worlds to visit
//! ([`super::worlds`], #1984) start the same preflight for a world's DID,
//! one press each.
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

/// What the owner's opt-out check said during a preflight, and about which
/// destination (#1977): the destination as the form reads it (a handle or a
/// DID, [`super::entry::destination_key`]'s spelling), and the answer.
/// `None` when the check never ran - a handle that did not resolve.
type OwnerAnswer = Option<(String, Result<(), GuestRefusal>)>;

/// A preflight's result: the outcome, and the owner's answer for the card's
/// label ([`poll_guest_begin_task`]).
type Preflighted = (GuestOutcome, OwnerAnswer);

/// The preflight of a visit without signing in, in flight (#1969). While one
/// exists the card shows that it is checking, and the login screen's world
/// backdrop is held off ([`super::mirror_login_activity`] counts it), since
/// the screen is about to hand over.
#[derive(Component)]
pub struct GuestBeginTask(bevy::tasks::Task<Preflighted>);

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
    "Under More, type whose world to go to - an @handle like alice.bsky.social.";

/// Why a press of the door started nothing on a Destination it cannot read,
/// or a DID that is not written as one.
pub(crate) const NOT_A_DESTINATION: &str = "What is typed under More is not a world to visit - type an \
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

/// What a button on the card does. Hashed into each button's egui id, so
/// a press on one never lands on the other when the card swaps them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
            (CardAction::SignIn, String::from(SIGN_IN_TO_ENTER)),
            (CardAction::Visit, format!("Visit {name}'s world")),
        ],
        Some(name) => [
            (CardAction::Visit, format!("Visit {name}'s world")),
            (CardAction::SignIn, String::from(SIGN_IN_TO_ENTER)),
        ],
        None => [
            (CardAction::SignIn, String::from(SIGN_IN_FOR_LAND)),
            (CardAction::Visit, String::from(VISIT_WITHOUT_SIGNING_IN)),
        ],
    }
}

/// The sign-in's button wherever no link is involved (#2077): what signing
/// in brings, for somebody who does not know.
pub(crate) const SIGN_IN_FOR_LAND: &str = "Sign in to have your own land";

/// The plain form's door (#1969). The worlds to visit show exactly where it
/// does ([`super::worlds::worlds_section`], #1984).
pub(crate) const VISIT_WITHOUT_SIGNING_IN: &str = "Visit without signing in";

/// The line a link's card leads with for an owner who asked apps not to
/// show their account to logged-out visitors (#1977): it names nobody.
pub(crate) const OPTED_OUT_LINE: &str = "A link to a world that opens only after signing in.";

/// The line a link's card leads with when whether the owner is open to
/// guests could not be checked (#1977): no resolved name is shown.
pub(crate) const UNCHECKED_LINE: &str =
    "Overlands could not check whether this world is open to guests.";

/// The card's own lines for an owner whose account is gone from view
/// (#1977). Not the door's sentences, which end "cannot be visited" - above
/// a "Sign in to enter" that would contradict itself.
pub(crate) const DEACTIVATED_LINE: &str = "The account that owns this world is deactivated.";
pub(crate) const SUSPENDED_LINE: &str = "The account that owns this world has been suspended.";

/// The frame's second line, under a lead that names the destination or
/// says it could not be checked. Written for a visitor who is not signed in
/// (#1971, from A4's review): their own world is reached only by signing
/// in, and the card may well lead with the visit, so it says both halves.
pub(crate) const FRAME_NOTE: &str = "A link chose this destination. To go somewhere else, or to your own land, change it under More.";

/// The frame's second line under a refusal (#1977): the destination is not
/// one the card describes, so only the way elsewhere stays.
pub(crate) const FRAME_NOTE_CLOSED: &str =
    "To go to your own land instead, clear the destination under More.";

/// What a guest's sign-in card says while its field still names the world
/// the guest signed in from (#1971), when the guest's spot is remembered.
/// Not "this spot": the screen behind the card is the login backdrop's
/// world, not the one the guest left.
pub(crate) const SIGN_IN_RETURN_SPOT: &str = "Signing in brings you back to where you were.";

/// The same, when the guest had no body yet and only the world is
/// remembered.
pub(crate) const SIGN_IN_RETURN_WORLD: &str =
    "Signing in brings you back to the world you were visiting.";

/// The same card's line after "Get your own land" (#2078), while its field is
/// blank: what happens next, and that nothing was lost by leaving.
pub(crate) const SIGN_IN_OWN_LAND: &str =
    "Signing in takes you to a land of your own. You can come back to visit any time.";

/// Whether "Continue as" on a guest's sign-in card lets the guest's spot go
/// first (#1971): a guest's sign-in stands and the field no longer names its
/// world, by the test the note and [`entry_pose`] go by. The restored session
/// then lands as it did before a guest could sign in from a visit - on a
/// link's world, or the saved session's own ([`super::entry::resume_override`]).
///
/// Read only by the web card's "Continue as" (a native build has no saved
/// session to offer), so the native build does not call it.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn continue_drops_sign_in(sign_in: Option<&crate::guest::GuestSignIn>, field: &str) -> bool {
    sign_in.is_some_and(|s| {
        if s.own_land {
            !field.trim().is_empty()
        } else {
            !same_destination(field, &s.room_did)
        }
    })
}

/// The guest's sign-in card's note (#1971), or `None` once the field names
/// another world - by the same test [`entry_pose`] carries the spot by.
pub fn sign_in_note(sign_in: &crate::guest::GuestSignIn, field: &str) -> Option<&'static str> {
    if sign_in.own_land {
        return field.trim().is_empty().then_some(SIGN_IN_OWN_LAND);
    }
    if !same_destination(field, &sign_in.room_did) {
        return None;
    }
    Some(if sign_in.pos.is_some() {
        SIGN_IN_RETURN_SPOT
    } else {
        SIGN_IN_RETURN_WORLD
    })
}

/// The door on a link's card when the owner could not be checked (#1977):
/// it names nobody, and a press runs the preflight, which checks again.
pub(crate) const VISIT_THIS_WORLD: &str = "Visit this world";

/// The sign-in button on a link's card.
const SIGN_IN_TO_ENTER: &str = "Sign in to enter";

/// How a link's card leads (#1977).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardLead {
    /// The card may name the destination, as it always has
    /// ([`super::entry::destination_line`]).
    Named,
    /// The card names nobody and says this instead: the owner could not
    /// be checked.
    Line(&'static str),
    /// The card names nobody and says this instead: the owner refused, and
    /// only the sign-in stands.
    Closed(&'static str),
}

/// The frame's second line under `lead` (#1977).
pub fn frame_note(lead: &CardLead) -> &'static str {
    match lead {
        CardLead::Named | CardLead::Line(_) => FRAME_NOTE,
        CardLead::Closed(_) => FRAME_NOTE_CLOSED,
    }
}

/// Said on a link's card where the world behind it is one nobody has saved:
/// the land an account's name grows, which a visitor could take for
/// somebody's work (#1232 f28).
pub const NOTHING_BUILT_YET: &str =
    "Nothing has been built here yet: this is the land it starts as.";

/// What a link's confirmation card shows, by the owner's opt-out check
/// (#1977, owner decision of 2026-12-02): how it leads, and its buttons,
/// primary first. Pure, so each answer's card is testable on its own.
///
/// `link_name` is as for [`card_buttons`]: the link's name while the
/// Destination field still names the link's destination, `None` once it
/// names another - the plain form, whatever the check said.
///
/// - Not answered yet: the card's pending state, as before the check.
/// - Admitted: as before the check.
/// - The owner opted out: no name, [`OPTED_OUT_LINE`], and only the sign-in.
/// - Deactivated or suspended: no name, the card's own line for it
///   ([`DEACTIVATED_LINE`], [`SUSPENDED_LINE`]), and only the sign-in.
/// - Not checkable: no name, [`UNCHECKED_LINE`], and a door that names
///   nobody, [`VISIT_THIS_WORLD`], beside the sign-in.
pub fn link_card(
    check: super::entry::OwnerCheck,
    link_name: Option<&str>,
    link_signs_in: bool,
) -> (CardLead, Vec<(CardAction, String)>) {
    use super::entry::OwnerCheck;
    let lead = match check {
        OwnerCheck::NotAsked | OwnerCheck::Checking | OwnerCheck::Answered(Ok(())) => {
            CardLead::Named
        }
        OwnerCheck::Answered(Err(GuestRefusal::OptedOut)) => CardLead::Closed(OPTED_OUT_LINE),
        OwnerCheck::Answered(Err(GuestRefusal::Deactivated)) => CardLead::Closed(DEACTIVATED_LINE),
        OwnerCheck::Answered(Err(GuestRefusal::Suspended)) => CardLead::Closed(SUSPENDED_LINE),
        OwnerCheck::Answered(Err(GuestRefusal::Unchecked)) => CardLead::Line(UNCHECKED_LINE),
    };
    let Some(name) = link_name else {
        return (lead, card_buttons(None, link_signs_in).to_vec());
    };
    let sign_in = (CardAction::SignIn, String::from(SIGN_IN_TO_ENTER));
    let buttons = match check {
        OwnerCheck::NotAsked | OwnerCheck::Checking | OwnerCheck::Answered(Ok(())) => {
            card_buttons(Some(name), link_signs_in).to_vec()
        }
        OwnerCheck::Answered(Err(GuestRefusal::Unchecked)) => {
            let visit = (CardAction::Visit, String::from(VISIT_THIS_WORLD));
            if link_signs_in {
                vec![sign_in, visit]
            } else {
                vec![visit, sign_in]
            }
        }
        OwnerCheck::Answered(Err(_)) => vec![sign_in],
    };
    (lead, buttons)
}

/// The text of a link card's lead line (#1977): the destination named,
/// when the card may name it, or the line that names nobody.
pub fn lead_text(lead: &CardLead, name: &str, resolving: bool) -> String {
    match lead {
        CardLead::Named => super::entry::destination_line(name, resolving),
        CardLead::Line(line) | CardLead::Closed(line) => (*line).to_string(),
    }
}

/// What Enter presses (#848, #1969): from a field under More - the account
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

/// The spawn pose a sign-in or a visit from the card carries (#1971).
///
/// While a guest is signing in from a visit, only the guest's own spot
/// counts, and only while the field still names that world by
/// [`same_destination`] against its DID - the same test the card's return
/// note is drawn by ([`sign_in_note`]), so the note shows exactly while the
/// spot is carried. A field cleared, edited to somewhere else, or holding the
/// owner's handle instead of the DID carries no pose: the boot params' pose
/// is spent by then, and a shell `--pos` or a `?pos=` with no world must not
/// come back over it.
///
/// Otherwise the link's (or the shell's), while the field still names the
/// destination it came with ([`visit_pose`]); else a shell `--pos` that
/// named no world, while the field is blank - "my own world, here". A field
/// cleared or edited to somewhere else lands where that world lands anybody.
pub fn entry_pose(
    boot: Option<&BootParams>,
    guest_sign_in: Option<&crate::guest::GuestSignIn>,
    field: &str,
) -> (Option<TargetPos>, Option<f32>) {
    if let Some(s) = guest_sign_in {
        return if same_destination(field, &s.room_did) {
            (s.pos, s.yaw_deg)
        } else {
            (None, None)
        };
    }
    match boot {
        Some(b)
            if b.target_did.is_none()
                && validation::validate_destination(field) == Ok(Destination::Home) =>
        {
            (b.target_pos, b.target_yaw_deg)
        }
        _ => visit_pose(boot, field),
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
        let http = crate::basis::http::default_client();
        crate::pds::resolve_handle(&http, &handle).await
    };
    crate::basis::http::run_or(lookup, Err(too_slow)).await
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
    let key = match &destination {
        Destination::Handle(handle) => handle.clone(),
        Destination::Did(did) => did.clone(),
        Destination::Home => String::new(),
    };
    let task = bevy::tasks::IoTaskPool::get().spawn(async move {
        // The owner's answer, kept for the link card's label (#1977).
        let answer = std::sync::Mutex::new(None);
        let outcome = preflight(destination, resolve_destination_handle, |did| {
            let answer = &answer;
            async move {
                let said = crate::guest::open_to_guests(did).await;
                if let Ok(mut slot) = answer.lock() {
                    *slot = Some(said);
                }
                said
            }
        })
        .await
        .map(|room_did| GuestAdmitted {
            room_did,
            spawn_pos,
            spawn_yaw_deg,
        });
        let said = answer.into_inner().ok().flatten();
        (outcome, said.map(|said| (key, said)))
    });
    commands.spawn(GuestBeginTask(task));
}

/// Drain finished [`GuestBeginTask`]s (#1969): an admitted visit is started
/// through [`install_guest_visit`] - the visit and the arrival, no identity
/// and no relay - and a refused one puts its sentence on the card and
/// leaves nothing behind, still on the sign-in screen.
///
/// The owner's answer is written to the link card's label when it is about
/// the link's destination (#1977), so a "Visit this world" press the owner
/// refuses turns the card into that refusal's card.
pub fn poll_guest_begin_task(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut GuestBeginTask)>,
    mut next_state: ResMut<NextState<AppState>>,
    mut login_error: ResMut<LoginError>,
    mut label: Option<ResMut<super::entry::DestinationLabel>>,
) {
    for (entity, mut task) in &mut tasks {
        let Some((result, owner)) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.0))
        else {
            continue;
        };
        commands.entity(entity).despawn();
        if let (Some((key, said)), Some(label)) = (owner, label.as_deref_mut())
            && label.did == key
        {
            label.check = super::entry::OwnerCheck::Answered(said);
            if said.is_err() {
                label.state = super::entry::LabelState::Unnamed;
            } else if let Ok(admitted) = &result
                && !key.starts_with("did:")
            {
                // A link that named a handle: from here on the world is known
                // by its account, and keeps the name the card showed.
                label.did = admitted.room_did.clone();
                label.state = super::entry::LabelState::Named(key);
            }
        }
        match result {
            Ok(admitted) => {
                // The check just read the owner's labels and found them
                // open: a photo there asks no second time (#1973).
                crate::guest::seed_admitted_owner(&mut commands, &admitted.room_did);
                install_guest_visit(
                    &mut commands,
                    &mut next_state,
                    admitted.room_did,
                    admitted.spawn_pos,
                    admitted.spawn_yaw_deg,
                )
            }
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

    /// **Enter from a field under More always signs in** (#1969, L4): the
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
                (CardAction::SignIn, SIGN_IN_FOR_LAND.into()),
                (CardAction::Visit, "Visit without signing in".into()),
            ]
        );
    }

    /// **A link's card follows the owner's check** (#1977, owner decision
    /// of 2026-12-02). Admitted, or not answered yet, is the card as before;
    /// an owner who opted out is named nowhere and only the sign-in stands;
    /// a deactivated or suspended one says so with only the sign-in; one
    /// that could not be checked is named nowhere but keeps a door that
    /// names nobody. Once the field names another destination it is the
    /// plain form, and a link that signs in somewhere leads with the
    /// sign-in.
    #[test]
    fn a_links_card_follows_the_owners_check() {
        use super::super::entry::OwnerCheck;
        let name = Some("@alice.bsky.social");
        let visit = |label: &str| (CardAction::Visit, label.to_string());
        let sign_in = (CardAction::SignIn, String::from("Sign in to enter"));
        for pending in [
            OwnerCheck::NotAsked,
            OwnerCheck::Checking,
            OwnerCheck::Answered(Ok(())),
        ] {
            assert_eq!(
                link_card(pending, name, false),
                (CardLead::Named, card_buttons(name, false).to_vec()),
                "{pending:?}"
            );
        }
        assert_eq!(
            link_card(
                OwnerCheck::Answered(Err(GuestRefusal::OptedOut)),
                name,
                false
            ),
            (CardLead::Closed(OPTED_OUT_LINE), vec![sign_in.clone()])
        );
        // The card's own lines, never the door's "cannot be visited" above
        // a "Sign in to enter" (M2).
        for (gone, line) in [
            (GuestRefusal::Deactivated, DEACTIVATED_LINE),
            (GuestRefusal::Suspended, SUSPENDED_LINE),
        ] {
            assert_eq!(
                link_card(OwnerCheck::Answered(Err(gone)), name, false),
                (CardLead::Closed(line), vec![sign_in.clone()]),
                "{gone:?}"
            );
            assert!(!line.contains("cannot be visited"), "{line}");
        }
        assert_eq!(
            DEACTIVATED_LINE,
            "The account that owns this world is deactivated."
        );
        assert_eq!(
            SUSPENDED_LINE,
            "The account that owns this world has been suspended."
        );
        // Under a refusal the frame drops "A link chose this destination."
        // and keeps the way elsewhere (L7); the rest keep the whole line.
        for refused in [
            GuestRefusal::OptedOut,
            GuestRefusal::Deactivated,
            GuestRefusal::Suspended,
        ] {
            let (lead, _) = link_card(OwnerCheck::Answered(Err(refused)), name, false);
            assert_eq!(
                frame_note(&lead),
                "To go to your own land instead, clear the destination under More.",
                "{refused:?}"
            );
        }
        for open in [
            OwnerCheck::Answered(Ok(())),
            OwnerCheck::Checking,
            OwnerCheck::Answered(Err(GuestRefusal::Unchecked)),
        ] {
            let (lead, _) = link_card(open, name, false);
            assert_eq!(
                frame_note(&lead),
                "A link chose this destination. To go somewhere else, or to your own land, change it under More.",
                "{open:?}"
            );
        }
        let unchecked = OwnerCheck::Answered(Err(GuestRefusal::Unchecked));
        assert_eq!(
            UNCHECKED_LINE,
            "Overlands could not check whether this world is open to guests."
        );
        assert_eq!(
            link_card(unchecked, name, false),
            (
                CardLead::Line(UNCHECKED_LINE),
                vec![visit(VISIT_THIS_WORLD), sign_in.clone()]
            )
        );
        assert_eq!(
            link_card(unchecked, name, true).1,
            vec![sign_in.clone(), visit(VISIT_THIS_WORLD)],
            "a link that signs in somewhere leads with the sign-in"
        );
        // No refusal's card names anybody, in its lead or its buttons.
        for refusal in [
            GuestRefusal::OptedOut,
            GuestRefusal::Unchecked,
            GuestRefusal::Deactivated,
            GuestRefusal::Suspended,
        ] {
            let (lead, buttons) = link_card(OwnerCheck::Answered(Err(refusal)), name, false);
            let text = lead_text(&lead, "@alice.bsky.social", false);
            assert!(!text.contains("alice"), "{refusal:?}: {text}");
            for (_, label) in &buttons {
                assert!(!label.contains("alice"), "{refusal:?}: {label}");
            }
            // With no door, Enter signs in.
            if !buttons
                .iter()
                .any(|(action, _)| *action == CardAction::Visit)
            {
                assert_eq!(
                    enter_presses(buttons[0].0, true, false),
                    Some(CardAction::SignIn),
                    "{refusal:?}"
                );
            }
            // An edited field is the plain form, whatever the check said.
            assert_eq!(
                link_card(OwnerCheck::Answered(Err(refusal)), None, false).1,
                card_buttons(None, false).to_vec(),
                "{refusal:?}"
            );
        }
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

    /// **The spot a sign-in or a visit from the card carries** (#1971):
    /// a guest's own spot while the field names the world they signed in
    /// from by its DID, and nothing else while a guest signs in; without
    /// one, the link's while the field names the link's, a shell `--pos`
    /// with no world while it is blank - and nothing once it is cleared or
    /// edited to somewhere else. This is what reaches `PendingAuth`. The
    /// card's note goes by the same test.
    #[test]
    fn the_entry_pose_follows_the_field() {
        let link_pos = TargetPos {
            x: 1.0,
            y: None,
            z: 2.0,
        };
        let guest_pos = TargetPos {
            x: -5.0,
            y: Some(12.0),
            z: 7.5,
        };
        let boot = BootParams {
            target_did: Some("did:plc:link".into()),
            target_pos: Some(link_pos),
            target_yaw_deg: Some(90.0),
            autosubmit: true,
            ..BootParams::default()
        };
        let spot = crate::guest::GuestSignIn {
            room_did: "did:plc:host".into(),
            pos: Some(guest_pos),
            yaw_deg: Some(-30.0),
            own_land: false,
            best_times: crate::play::best::BestTimes::default(),
            journal: crate::journal::Journal::default(),
        };
        let here = (Some(guest_pos), Some(-30.0));
        let linked = (Some(link_pos), Some(90.0));
        let none = (None, None);
        type Row<'a> = (
            &'a str,
            Option<&'a BootParams>,
            Option<&'a crate::guest::GuestSignIn>,
            &'a str,
            (Option<TargetPos>, Option<f32>),
        );
        let table: &[Row] = &[
            // Boot only.
            (
                "boot, field names it",
                Some(&boot),
                None,
                "did:plc:link",
                linked,
            ),
            (
                "boot, field edited",
                Some(&boot),
                None,
                "did:plc:other",
                none,
            ),
            ("boot, field cleared", Some(&boot), None, "", none),
            // A guest's sign-in only.
            (
                "guest, field names it",
                None,
                Some(&spot),
                "did:plc:host",
                here,
            ),
            (
                "guest, spelt apart",
                None,
                Some(&spot),
                " did:plc:host ",
                here,
            ),
            (
                "guest, field edited",
                None,
                Some(&spot),
                "did:plc:other",
                none,
            ),
            ("guest, field cleared", None, Some(&spot), "", none),
            // Both: the guest's world wins, and the link's pose is spent.
            (
                "both, guest's world",
                Some(&boot),
                Some(&spot),
                "did:plc:host",
                here,
            ),
            (
                "both, link's world",
                Some(&boot),
                Some(&spot),
                "did:plc:link",
                none,
            ),
            // The owner's handle in place of the DID names the world to a
            // person, but not by `same_destination`: no pose - and no note,
            // the card and the pose going by the one test.
            (
                "guest, field holds the handle",
                Some(&boot),
                Some(&spot),
                "@host.bsky.social",
                none,
            ),
            (
                "both, field edited",
                Some(&boot),
                Some(&spot),
                "did:plc:other",
                none,
            ),
            ("both, field cleared", Some(&boot), Some(&spot), "", none),
            ("neither", None, None, "did:plc:host", none),
        ];
        for (case, boot, sign_in, field, want) in table {
            assert_eq!(entry_pose(*boot, *sign_in, field), *want, "{case}");
        }
        // A shell `--pos` that named no world means the person's own world,
        // here - while the field is blank, as it always reached a sign-in.
        let own = BootParams {
            target_did: None,
            source: crate::boot_params::BootSource::Cli,
            ..boot.clone()
        };
        assert_eq!(entry_pose(Some(&own), None, ""), linked);
        assert_eq!(entry_pose(Some(&own), None, "did:plc:other"), none);
        assert_eq!(entry_pose(Some(&own), Some(&spot), "did:plc:host"), here);
        // ...but not once a guest signs in: a spent `--pos` (or a `?pos=`
        // with no world) does not come back over a blank field.
        assert_eq!(entry_pose(Some(&own), Some(&spot), ""), none);
        assert_eq!(entry_pose(Some(&own), Some(&spot), "did:plc:other"), none);
        // The note goes by the same test as the pose.
        assert_eq!(sign_in_note(&spot, "@host.bsky.social"), None);
        assert_eq!(sign_in_note(&spot, ""), None);
        assert_eq!(sign_in_note(&spot, "did:plc:other"), None);
        assert_eq!(
            sign_in_note(&spot, " did:plc:host "),
            Some(SIGN_IN_RETURN_SPOT)
        );
        // A guest with no body yet: the world alone.
        let bodiless = crate::guest::GuestSignIn::at("did:plc:host", None);
        assert_eq!(
            entry_pose(Some(&boot), Some(&bodiless), "did:plc:host"),
            none
        );
        assert_eq!(
            sign_in_note(&bodiless, "did:plc:host"),
            Some(SIGN_IN_RETURN_WORLD)
        );
        assert_eq!(
            SIGN_IN_RETURN_SPOT,
            "Signing in brings you back to where you were."
        );
        assert_eq!(
            SIGN_IN_RETURN_WORLD,
            "Signing in brings you back to the world you were visiting."
        );
    }

    /// **"Continue as" follows the field** (#1971): it lets a guest's spot
    /// go first exactly when the field no longer names the guest's world -
    /// edited, cleared, or holding the owner's handle - and never without a
    /// guest's sign-in standing.
    #[test]
    fn continue_follows_the_field() {
        let spot = crate::guest::GuestSignIn::at("did:plc:host", None);
        assert!(!continue_drops_sign_in(Some(&spot), "did:plc:host"));
        assert!(!continue_drops_sign_in(Some(&spot), " did:plc:host "));
        assert!(continue_drops_sign_in(Some(&spot), "did:plc:other"));
        assert!(continue_drops_sign_in(Some(&spot), ""));
        assert!(continue_drops_sign_in(Some(&spot), "@host.bsky.social"));
        assert!(!continue_drops_sign_in(None, "did:plc:other"));
        assert!(!continue_drops_sign_in(None, ""));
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
        spawn_finished_with(app, outcome, None);
    }

    /// [`spawn_finished`], with the owner's answer the preflight learnt.
    fn spawn_finished_with(app: &mut App, outcome: GuestOutcome, owner: OwnerAnswer) {
        let pool = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let task = pool.spawn(async move { (outcome, owner) });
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

    /// **A refused press turns the link card into the refused card**
    /// (#1977, L4): the preflight's answer for the link's own destination
    /// is written to the label, so a "Visit this world" the owner refuses
    /// leaves the opted-out card behind, not the Unchecked one. An answer
    /// about another destination is not borrowed.
    #[test]
    fn a_preflights_answer_for_the_links_destination_settles_the_card() {
        use super::super::entry::{DestinationLabel, LabelState, OwnerCheck};
        let did = "did:plc:abcdefghijklmnopqrstuvwx";
        for (key, want) in [
            (did, OwnerCheck::Answered(Err(GuestRefusal::OptedOut))),
            (
                "did:plc:bbbbbbbbbbbbbbbbbbbbbbbb",
                OwnerCheck::Answered(Err(GuestRefusal::Unchecked)),
            ),
        ] {
            let mut app = poll_app();
            app.insert_resource(DestinationLabel {
                did: did.into(),
                state: LabelState::Unnamed,
                check: OwnerCheck::Answered(Err(GuestRefusal::Unchecked)),
                owner: None,
            });
            let sentence = GuestRefusal::OptedOut.sentence().to_string();
            spawn_finished_with(
                &mut app,
                Err(sentence.clone()),
                Some((key.to_string(), Err(GuestRefusal::OptedOut))),
            );
            app.update();
            assert_eq!(
                app.world().resource::<DestinationLabel>().check,
                want,
                "{key}"
            );
            assert_eq!(app.world().resource::<LoginError>().0, Some(sentence));
        }
    }

    /// A link that named a handle: its world keeps that name under the
    /// account the handle led to, for the loading screen.
    #[test]
    fn a_handle_links_name_goes_with_the_visit() {
        use super::super::entry::{DestinationLabel, LabelState, OwnerCheck};
        let room = "did:plc:abcdefghijklmnopqrstuvwx";
        let mut app = poll_app();
        app.insert_resource(DestinationLabel {
            did: "alice.bsky.social".into(),
            state: LabelState::Unnamed,
            check: OwnerCheck::Answered(Ok(())),
            owner: None,
        });
        spawn_finished_with(
            &mut app,
            Ok(GuestAdmitted {
                room_did: room.into(),
                spawn_pos: None,
                spawn_yaw_deg: None,
            }),
            Some(("alice.bsky.social".into(), Ok(()))),
        );
        app.update();
        let label = app.world().resource::<DestinationLabel>();
        assert_eq!(label.open_name(room).as_deref(), Some("@alice.bsky.social"));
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
