//! The landmark-link entry surface (#1227 f250/f294): naming the
//! destination a link chose, and the override warning that must be read
//! before it is accepted.
//!
//! A landmark link is the product's own sharing mechanism, so its recipient
//! is by definition somebody who has never seen the app. Until this module
//! existed the link's `did=` did two things at once: it filled in the
//! destination field, and it submitted the form on the first frame - which
//! on wasm is a full-page navigation to an OAuth consent screen. The
//! stranger's first experience of Symbios Overlands was a third party
//! asking for access to their Bluesky account, on behalf of an app they had
//! not been told the name of, to visit a world named only by a raw DID they
//! never read.
//!
//! The same query string can also carry `pds=` and `relay=`, and both are
//! used verbatim: the PDS becomes the authorization server the browser is
//! navigated to, and the relay carries every chat line, transform, identity
//! announce and gift envelope of the session. Those two fields were
//! rendered inside a collapsed "More" fold, so a link that repointed a
//! stranger's infrastructure did it with no click and nothing on screen.
//!
//! What this module adds:
//!
//! * [`resolve_boot_destination`] - one background lookup that turns the
//!   link's DID into a *verified* handle (see
//!   [`crate::pds::resolve_did_handle`]), so the card can say "@alice"
//!   rather than "did:plc:z72i7hdy…".
//! * [`DestinationLabel`] - where that answer lives, and
//!   [`DestinationLabel::name`], which spells it through the app's one
//!   naming ladder ([`PeerLabel`]) rather than inventing a sixth.
//! * [`override_warning`] - the sentence shown above a force-opened
//!   More fold when the link brought infrastructure with it.
//! * [`OwnerCheck`] (#1977) - whether the link's owner is open to guests,
//!   asked in the same task before any name is looked up, so the card of a
//!   person who is not signed in never names an owner who asked apps not to
//!   show their account to logged-out visitors.
//!
//! The decision itself - ask, submit, or do nothing - is
//! [`crate::boot_params::entry_plan`], beside the params it reads.

use bevy::prelude::*;

use crate::network::presence::PeerLabel;

/// How the link's destination should be named on the login card.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum LabelState {
    /// The lookup has not started, or is in flight.
    #[default]
    Resolving,
    /// A handle that resolved forward to this same DID.
    Named(String),
    /// No verified handle: an unresolvable DID method, a claim that did
    /// not verify, or a lookup that failed. The DID stands on its own.
    Unnamed,
}

/// Whether a link's destination is open to guests (#1977): the shared
/// opt-out check ([`crate::guest::open_to_guests`]), asked for a link's
/// confirmation card only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OwnerCheck {
    /// Not asked for this destination: the card is not a link's
    /// confirmation (a plain form, a shell `--did` about to submit itself,
    /// a saved session being resumed), or it is one but not idle yet - a
    /// sign-in or a visit's preflight is running, and the check waits for
    /// the card to come back. An Unchecked answer also returns here on every
    /// visit to the sign-in screen, so it is asked again.
    #[default]
    NotAsked,
    /// Asked, and the answer is in flight.
    Checking,
    /// Answered: open to guests, or why not.
    Answered(Result<(), crate::guest::GuestRefusal>),
}

/// The verified name for the boot destination, if it has one (#1227 f250).
///
/// A resource rather than a `Local` for the reason [`super::LoginError`]
/// gives: the system that resolves it and the system that draws it are
/// different systems, and a `Local` would give each its own copy.
#[derive(Resource, Default)]
pub struct DestinationLabel {
    /// The destination the answer is about: a DID, or for a link that
    /// names a handle, the handle. An empty string means "no lookup has
    /// been started", which is also how a destination the user edits by
    /// hand invalidates the previous answer.
    pub did: String,
    pub state: LabelState,
    /// The owner's opt-out, for a link's card (#1977).
    pub check: OwnerCheck,
    /// The account the opt-out was asked of, where the destination is a
    /// handle and the owner is open to guests (#2076).
    pub owner: Option<String>,
}

impl DestinationLabel {
    /// The name to print for `did`, through the app's one naming ladder.
    ///
    /// [`PeerLabel::addressed`] is deliberate and is the whole reason this
    /// returns a `String` rather than an `Option`: `@alice.bsky.social` for
    /// a verified handle, `did:plc:z72i7hdy…` for everything else, and the
    /// `@` sigil attached to the handle tier and nothing else (#1218 f299).
    /// The login card, the roster row, the chat author tag, the arrival
    /// line and the gift modal now all print the same shape.
    pub fn name(&self, did: &str) -> String {
        let handle = match (&self.state, self.did == did) {
            (LabelState::Named(handle), true) => Some(handle.as_str()),
            _ => None,
        };
        PeerLabel::new(handle, Some(did)).addressed()
    }

    /// Whether a lookup for `did` is still outstanding - the card says
    /// "checking who that is" rather than settling on the DID too early.
    /// An opt-out check in flight counts (#1977).
    pub fn is_resolving(&self, did: &str) -> bool {
        self.did != did || self.state == LabelState::Resolving || self.check == OwnerCheck::Checking
    }

    /// The opt-out answer for `did`, or [`OwnerCheck::NotAsked`] when the
    /// answer held is about another destination.
    pub fn check_for(&self, did: &str) -> OwnerCheck {
        if self.did == did {
            self.check
        } else {
            OwnerCheck::NotAsked
        }
    }

    /// The account behind the destination `did`, where its owner is known to
    /// be open to guests (#2076). `None` for everybody else.
    pub fn open_owner<'a>(&'a self, did: &'a str) -> Option<&'a str> {
        match self.check_for(did) {
            OwnerCheck::Answered(Ok(())) if did.starts_with("did:") => Some(did),
            OwnerCheck::Answered(Ok(())) => self.owner.as_deref(),
            _ => None,
        }
    }

    /// The name a link's card may print for `did` (#1977): the verified
    /// handle only once the owner is known to be open to guests, and until
    /// then only what the link itself carries, through the same ladder. A
    /// link that names a handle carries the handle itself, so it is printed
    /// in full, as a handle, before and after the answer.
    pub fn link_name(&self, did: &str) -> String {
        if !did.starts_with("did:") {
            return PeerLabel::new(Some(did), None).addressed();
        }
        match self.check_for(did) {
            OwnerCheck::Answered(Ok(())) => self.name(did),
            _ => PeerLabel::new(None, Some(did)).addressed(),
        }
    }

    /// `did`'s verified handle as `@handle`, where its owner is known to be
    /// open to guests (#1977) and has one: what the card named, for the
    /// loading screen after it. `None` for everybody else.
    pub fn open_name(&self, did: &str) -> Option<String> {
        match (self.check_for(did), &self.state) {
            (OwnerCheck::Answered(Ok(())), LabelState::Named(_)) => Some(self.name(did)),
            _ => None,
        }
    }
}

/// The key a link's destination is held under (#1977): the form's own
/// reading of it ([`super::validation::validate_destination`]) - a handle
/// without its `@` and lowercased, or a DID - or `None` for blank or
/// unreadable text. The label and the card both use it, so
/// `@Alice.Bsky.Social` and `alice.bsky.social` are the same destination.
pub fn destination_key(raw: &str) -> Option<String> {
    use super::validation::{Destination, validate_destination};
    match validate_destination(raw) {
        Ok(Destination::Handle(handle)) => Some(handle),
        Ok(Destination::Did(did)) => Some(did),
        Ok(Destination::Home) | Err(_) => None,
    }
}

/// Whether the sign-in card is busy (#1977): a sign-in in flight (its begin
/// task, its code exchange, the native loopback wait, a web resume) or a
/// visit's preflight. A link card's opt-out check is started only while
/// none is, so a `--did` boot's own flow sends no second request, and a
/// sign-in that is stopped comes back to a checked card.
#[derive(bevy::ecs::system::SystemParam)]
pub struct CardBusy<'w, 's> {
    begin: Query<'w, 's, (), With<super::BeginAuthTask>>,
    complete: Query<'w, 's, (), With<super::CompleteAuthTask>>,
    visit: Query<'w, 's, (), With<super::guest::GuestBeginTask>>,
    #[cfg(not(target_arch = "wasm32"))]
    native: Option<Res<'w, crate::oauth::NativeCallbackReceiver>>,
    #[cfg(target_arch = "wasm32")]
    resume: Query<'w, 's, (), With<super::ResumeAuthTask>>,
}

impl CardBusy<'_, '_> {
    fn busy(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        let waiting = self.native.is_some();
        #[cfg(target_arch = "wasm32")]
        let waiting = !self.resume.is_empty();
        !self.begin.is_empty() || !self.complete.is_empty() || !self.visit.is_empty() || waiting
    }
}

/// Who the browser's saved session belongs to, and where it lands (#1229
/// f10).
///
/// Inserted by `check_wasm_resume` beside the task it spawns, and torn
/// down with the rest of the session on logout. WASM-only in practice -
/// native has no persisted session - but declared without a `cfg` so
/// [`resolve_boot_destination`] and the login card can read it plainly.
///
/// The resume row asked "Not you? Sign in differently" while holding the
/// handle it was resuming, and even logging it. "Not you?" is an identity
/// question; answering it needs the identity, and on a shared laptop the
/// only other way to find out is from inside somebody else's world.
#[derive(Resource, Clone, Debug, Default)]
pub struct ResumeIdentity {
    /// The saved session's handle, as the blob recorded it.
    pub handle: String,
    /// The saved session's own DID, so "home" can be told from a visit.
    pub did: String,
    /// The overland the resume will land in; empty means "home".
    pub target_did: String,
}

/// A saved session this tab was OFFERED rather than signed into (#1408).
///
/// Inserted by `check_wasm_resume` on a tab that has signed in as nobody
/// while the browser still holds an account - a new tab, or the first one
/// after an upgrade. The card puts a "Continue as @alice" button beside the
/// form; taking it claims that account for this tab, and ignoring it and
/// signing in as somebody else is what makes two tabs, two accounts work.
///
/// WASM-only in practice, like [`ResumeIdentity`], and declared without a
/// `cfg` for the same reason: the card reads it plainly.
#[derive(Resource, Clone, Debug, Default)]
pub struct OfferedSession {
    /// The account's DID, which addresses its saved session.
    pub did: String,
    /// Its handle, as the blob recorded it - the name on the button.
    pub handle: String,
}

/// The label of the button that takes the offer (#1408).
///
/// Named through [`PeerLabel`] like every other name on this screen, and
/// it degrades rather than inventing: a blob with no handle still offers
/// the session, it just cannot say whose.
pub fn continue_label(handle: &str) -> String {
    match resume_name(handle) {
        Some(name) => format!("Continue as {name}"),
        None => String::from("Continue with the saved sign-in"),
    }
}

/// The label of the button that forgets it instead.
///
/// The counterpart to [`not_you_label`], for the state where the form is
/// already on screen: signing in as somebody else needs no button, so this
/// one is only about the saved session that would otherwise keep being
/// offered - on a shared computer, by name.
pub fn forget_label(handle: &str) -> String {
    match resume_name(handle).filter(|n| n.chars().count() <= MAX_NAMED_HATCH_CHARS) {
        Some(name) => format!("Not {name}? Forget this sign-in"),
        None => String::from("Forget the saved sign-in"),
    }
}

/// The destination a resume lands in, or `None` for "your own world".
///
/// Pure because the blob spells "home" two ways - an empty `target_did`
/// (the login default) and, since #1229 f2 started writing arrivals back,
/// the user's own DID - and a card announcing "heading to did:plc:you…'s
/// overland" to somebody standing at home would be worse than the silence
/// it replaced.
pub fn resume_destination(own_did: &str, target_did: &str) -> Option<String> {
    if target_did.is_empty() || target_did == own_did {
        return None;
    }
    Some(target_did.to_owned())
}

/// What the card does with the boot params (#1227 f250, #1230 f19), given
/// whether a guest is signing in from a visit (#1971).
///
/// A guest's sign-in leads, whatever the link the tab was opened on would
/// say: the card names no link and asks no owner about it, and never
/// submits by itself - [`EntryPlan::Idle`]. Otherwise it is
/// [`entry_plan`](crate::boot_params::entry_plan)'s answer, and `Idle` with
/// no boot params. Read by `login_ui` and [`resolve_boot_destination`]
/// alike, so the card and its lookup agree.
///
/// [`EntryPlan::Idle`]: crate::boot_params::EntryPlan::Idle
pub fn card_plan(
    boot: Option<&crate::boot_params::BootParams>,
    guest_sign_in: bool,
    spent: bool,
    has_persisted: bool,
) -> crate::boot_params::EntryPlan {
    match boot {
        Some(boot) if !guest_sign_in => crate::boot_params::entry_plan(boot, spent, has_persisted),
        _ => crate::boot_params::EntryPlan::Idle,
    }
}

/// Where a saved session restored from this card lands, and how
/// (#1229 f2, #1971): `(destination, pos, yaw)` to lay over the blob.
///
/// A guest's sign-in wins, world and spot together - "Continue as @alice"
/// from the card a visit's sign-in opened brings the guest back where they
/// stood, as a fresh sign-in does. The card's click lets the guest's sign-in
/// go first when the field no longer names that world
/// ([`super::guest::continue_drops_sign_in`]), so by the time this runs a
/// standing one is one the field still names. Otherwise the boot params, as
/// a landmark link has always overridden the blob's remembered world. `None`
/// leaves the blob's world.
pub fn resume_override(
    boot: Option<&crate::boot_params::BootParams>,
    guest_sign_in: Option<&crate::guest::GuestSignIn>,
) -> (
    Option<String>,
    Option<crate::boot_params::TargetPos>,
    Option<f32>,
) {
    match (guest_sign_in, boot) {
        // Blank is the account's own land, which no pose belongs to (#2078).
        (Some(s), _) if s.own_land => (Some(String::new()), None, None),
        (Some(s), _) => (Some(s.room_did.clone()), s.pos, s.yaw_deg),
        (None, Some(b)) => (b.target_did.clone(), b.target_pos, b.target_yaw_deg),
        (None, None) => (None, None, None),
    }
}

/// The line shown while a saved session is being restored (#1229 f10).
///
/// Through [`PeerLabel`] like every other name on this screen, and it
/// degrades rather than inventing: a blob with no handle says what the
/// screen used to say for everybody.
pub fn resuming_line(handle: &str) -> String {
    match resume_name(handle) {
        Some(name) => format!("Resuming as {name}…"),
        None => String::from("Resuming your previous session…"),
    }
}

/// The label of the escape hatch beside it.
///
/// Named when the name fits. The button is the widest thing in the card's
/// busy state, and a long handle would either wrap it or push the card
/// about - so past [`MAX_NAMED_HATCH_CHARS`] the identity stays on the
/// line above, where [`resuming_line`] has already said it, and the button
/// falls back to the short form.
pub fn not_you_label(handle: &str) -> String {
    match resume_name(handle).filter(|n| n.chars().count() <= MAX_NAMED_HATCH_CHARS) {
        Some(name) => format!("Not {name}? Sign in differently"),
        None => String::from("Not you? Sign in differently"),
    }
}

/// Handle characters (including the `@`) the escape hatch will spell out.
/// Comfortably fits `@alice.bsky.social`, the shape nearly every handle
/// takes, while a 40-character vanity domain does not widen the card.
const MAX_NAMED_HATCH_CHARS: usize = 24;

/// The saved session's name through the app's one ladder, or `None` when
/// the blob has no handle to spell.
fn resume_name(handle: &str) -> Option<String> {
    (!handle.trim().is_empty()).then(|| PeerLabel::new(Some(handle.trim()), None).addressed())
}

/// In-flight DID → handle lookup for the boot destination, with the
/// owner's opt-out check before it when the card is a link's (#1977).
#[derive(Component)]
pub struct ResolveDestinationTask {
    did: String,
    task: bevy::tasks::Task<DestinationAnswer>,
}

/// What one destination lookup learnt (#1977).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DestinationAnswer {
    /// The opt-out answer, or `None` when it was not asked.
    pub(crate) check: Option<Result<(), crate::guest::GuestRefusal>>,
    /// The verified handle, or `None`: the lookup failed, was not needed
    /// (a handle, an unresolvable DID), or was not made because the owner
    /// is not open to guests.
    pub(crate) name: Option<String>,
    /// The account that was asked and is open to guests.
    pub(crate) owner: Option<String>,
}

/// One destination lookup (#1977), over injected steps so the order is
/// testable without a network.
///
/// With `check_owner`, the owner's opt-out `check` runs FIRST
/// ([`crate::guest::open_to_guests`] in production) - for a link naming a
/// handle, on the DID `to_did` resolves it to - and on any refusal no name
/// is looked up at all. Otherwise, or once admitted, a DID is named by the
/// verified `resolve` ([`crate::pds::resolve_did_handle`]); a handle is
/// already the link's own text and is not looked up.
pub(crate) async fn name_destination<H, HF, C, CF, R, RF>(
    destination: String,
    check_owner: bool,
    to_did: H,
    check: C,
    resolve: R,
) -> DestinationAnswer
where
    H: FnOnce(String) -> HF,
    HF: std::future::Future<Output = Result<String, String>>,
    C: FnOnce(String) -> CF,
    CF: std::future::Future<Output = Result<(), crate::guest::GuestRefusal>>,
    R: FnOnce(String) -> RF,
    RF: std::future::Future<Output = Option<String>>,
{
    let is_did = destination.starts_with("did:");
    let mut open = None;
    let check_answer = if check_owner {
        let owner = if is_did {
            Ok(destination.clone())
        } else {
            to_did(destination.clone()).await
        };
        let answer = match owner {
            Ok(did) => {
                open = Some(did.clone());
                check(did).await
            }
            Err(_) => Err(crate::guest::GuestRefusal::Unchecked),
        };
        if let Err(refusal) = answer {
            return DestinationAnswer {
                check: Some(Err(refusal)),
                name: None,
                owner: None,
            };
        }
        Some(Ok(()))
    } else {
        None
    };
    let name = if is_did && crate::pds::xrpc::is_resolvable_did(&destination) {
        resolve(destination).await
    } else {
        None
    };
    DestinationAnswer {
        check: check_answer,
        name,
        owner: open,
    }
}

/// Start (and finish) the one lookup that names the link's destination.
///
/// Runs in `AppState::Login`. Exactly one lookup per DID: the guard is
/// [`DestinationLabel::did`], which is set the moment the task is spawned,
/// so a failed lookup settles on [`LabelState::Unnamed`] and is not retried
/// in a loop against somebody else's directory service.
///
/// Skipped entirely for a destination with no `did:` prefix - the form also
/// accepts an `@handle`, which is already a name and needs no lookup - and
/// for a DID method the network cannot resolve.
///
/// **A link's card asks the owner first** (#1977). When the card is a
/// link's confirmation ([`crate::boot_params::EntryPlan::Confirm`], which
/// is also a shell `--did` once spent or under an override), the same task
/// runs the shared opt-out check before any name is looked up
/// ([`name_destination`]), and for an owner who is not open to guests no
/// name is looked up at all. A handle link is checked too, on the DID its
/// handle resolves to; it is not otherwise looked up.
///
/// A guest signing in from a visit (#1971) gets no link card, so no check,
/// and the link the tab was opened on is not looked up ([`card_plan`]).
#[allow(clippy::too_many_arguments)]
pub fn resolve_boot_destination(
    mut commands: Commands,
    boot: Option<Res<crate::boot_params::BootParams>>,
    resume: Option<Res<ResumeIdentity>>,
    latch: Res<super::LoginUiLatch>,
    mut label: ResMut<DestinationLabel>,
    mut tasks: Query<(Entity, &mut ResolveDestinationTask)>,
    card: CardBusy,
    guest_sign_in: Option<Res<crate::guest::GuestSignIn>>,
) {
    for (entity, mut task) in tasks.iter_mut() {
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.task))
        else {
            continue;
        };
        commands.entity(entity).despawn();
        if label.did != task.did {
            // The destination moved under the lookup; its answer is about
            // somebody else now.
            continue;
        }
        match result.check {
            Some(check) => label.check = OwnerCheck::Answered(check),
            // A lookup that did not check lands only where no check was
            // asked: a check's own answer, refusal and all, is the one
            // that settles a link's card.
            None if label.check != OwnerCheck::NotAsked => continue,
            None => {}
        }
        label.state = match result.name {
            Some(handle) => LabelState::Named(handle),
            None => LabelState::Unnamed,
        };
        label.owner = result.owner;
    }

    // The card's own decision first (`login_ui`), from the same latch. On
    // the web the saved-session answer is learnt by the card's first frame;
    // until then nothing is started.
    // A guest signing in from a visit makes it Idle (#1971): no link card,
    // so no owner check for it.
    let confirm = match boot.as_deref() {
        Some(_) => {
            #[cfg(target_arch = "wasm32")]
            let Some(has_persisted) = latch.persisted else {
                return;
            };
            #[cfg(not(target_arch = "wasm32"))]
            let has_persisted = false;
            card_plan(
                boot.as_deref(),
                guest_sign_in.is_some(),
                latch.autosubmitted,
                has_persisted,
            ) == crate::boot_params::EntryPlan::Confirm
        }
        None => false,
    };
    // A link's card is about the link's destination, and its owner is
    // asked first (#1977). No resume can be in flight under Confirm - a
    // saved session makes the plan Idle - so a `ResumeIdentity` left over
    // from one that failed says nothing about this card. The check waits
    // while the card is busy.
    let (did, check_owner) = if confirm {
        if card.busy() {
            return;
        }
        let Some(did) = boot
            .as_deref()
            .and_then(|b| b.target_did.as_deref())
            .and_then(destination_key)
        else {
            return;
        };
        (did, true)
    } else {
        // A resume in flight owns the destination (#1229 f10): its blob
        // has already had the link's `did=` override applied, so it IS the
        // effective destination, and the card that names it is the same
        // card the link visitor reads. One lookup, one label, either way.
        //
        // A guest signing in from a visit (#1971) has its own world in hand
        // and the card names it nowhere but a resume's line, which the
        // resume's target - the guest's world, `resume_override` - already
        // covers: the link the tab was opened on is not looked up.
        let resume_did = resume
            .as_deref()
            .and_then(|r| resume_destination(&r.did, &r.target_did));
        let boot_did = boot
            .as_deref()
            .and_then(|b| b.target_did.clone())
            .filter(|_| guest_sign_in.is_none());
        let Some(did) = resume_did.or(boot_did) else {
            return;
        };
        (did, false)
    };
    if label.did == did && !(check_owner && label.check == OwnerCheck::NotAsked) {
        return;
    }
    if !check_owner {
        if !did.starts_with("did:") {
            return;
        }
        if !crate::pds::xrpc::is_resolvable_did(&did) {
            label.did = did;
            label.state = LabelState::Unnamed;
            label.check = OwnerCheck::NotAsked;
            return;
        }
    }
    label.did = did.clone();
    label.owner = None;
    label.state = LabelState::Resolving;
    label.check = if check_owner {
        OwnerCheck::Checking
    } else {
        OwnerCheck::NotAsked
    };
    let destination = did.clone();
    let task = bevy::tasks::IoTaskPool::get().spawn(name_destination(
        destination,
        check_owner,
        |handle| async move {
            let fut = async {
                let client = crate::basis::http::default_client();
                crate::pds::resolve_handle(&client, &handle).await
            };
            crate::basis::http::run_or(fut, Err(String::new())).await
        },
        crate::guest::open_to_guests,
        |lookup_did| async move {
            let fut = async {
                let client = crate::basis::http::default_client();
                crate::pds::resolve_did_handle(&client, &lookup_did).await
            };
            crate::basis::http::run_or(fut, None).await
        },
    ));
    commands.spawn(ResolveDestinationTask { did, task });
}

/// The warning shown above a force-opened More fold when the link
/// brought infrastructure with it (#1227 f294), or `None`.
///
/// Pure, and it names the hosts rather than saying "some settings were
/// changed": the user's only defence against a hostile landmark link is
/// recognising the two strings, and a warning that withholds them asks
/// them to take the app's word for it.
pub fn override_warning(pds: Option<&str>, relay: Option<&str>) -> Option<String> {
    match (pds, relay) {
        (None, None) => None,
        (Some(pds), None) => Some(format!(
            "This link also changes where you sign in: {pds}. Your account \
             password and this app's access are handled by that server."
        )),
        (None, Some(relay)) => Some(format!(
            "This link also changes which server carries the world: {relay}. \
             Everything you say and do in the world passes through it."
        )),
        (Some(pds), Some(relay)) => Some(format!(
            "This link also changes where you sign in ({pds}) and which \
             server carries the world ({relay}). The first handles your \
             account; everything you say and do in the world passes through \
             the second."
        )),
    }
}

/// The lead line of the confirmation card: where this link goes.
pub fn destination_line(name: &str, resolving: bool) -> String {
    if resolving {
        format!("You're heading to {name} - checking who that is…")
    } else {
        format!("You're heading to {name}'s world.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **What the loading screen is told of the card's name** (#1977): the
    /// handle of an owner known to be open to guests, and nobody else's.
    #[test]
    fn only_an_open_owners_name_goes_on_to_the_loading_screen() {
        use crate::guest::GuestRefusal;
        let did = "did:plc:abcdefghijklmnopqrstuvwx";
        let named = || LabelState::Named("alice.bsky.social".into());
        let open = OwnerCheck::Answered(Ok(()));
        let shut = |why| OwnerCheck::Answered(Err(why));
        for (asked, state, check, want) in [
            (did, named(), open, Some("@alice.bsky.social")),
            (did, LabelState::Unnamed, open, None),
            (did, named(), shut(GuestRefusal::OptedOut), None),
            (did, named(), shut(GuestRefusal::Unchecked), None),
            (did, named(), OwnerCheck::NotAsked, None),
            (did, named(), OwnerCheck::Checking, None),
            ("did:plc:bbbbbbbbbbbbbbbbbbbbbbbb", named(), open, None),
        ] {
            let label = DestinationLabel {
                did: did.into(),
                state,
                check,
                owner: None,
            };
            assert_eq!(label.open_name(asked).as_deref(), want, "{asked} {check:?}");
        }
    }
    use crate::boot_params::{BootParams, BootSource, EntryPlan, entry_plan};

    fn link(did: Option<&str>) -> BootParams {
        BootParams {
            target_did: did.map(str::to_owned),
            autosubmit: did.is_some(),
            source: BootSource::Link,
            ..BootParams::default()
        }
    }

    /// #1227 f250. The sequence: a stranger clicks a friend's landmark link,
    /// the page flashes, and they are on a bsky.social consent screen for an
    /// app they have never heard of, to visit a world named by a DID they
    /// never read. The link must now ask.
    #[test]
    fn a_link_asks_before_it_signs_you_in() {
        assert_eq!(
            entry_plan(&link(Some("did:plc:friend")), false, false),
            EntryPlan::Confirm
        );
    }

    /// ...but a `--did` typed at a shell on this machine is the person
    /// sitting here saying where to go, and asking them again is noise.
    #[test]
    fn a_destination_typed_at_the_shell_still_submits_itself() {
        let cli = BootParams {
            source: BootSource::Cli,
            ..link(Some("did:plc:friend"))
        };
        assert_eq!(entry_plan(&cli, false, false), EntryPlan::Auto);
    }

    /// #1227 f294. The sequence: the same query string carries `pds=` and
    /// `relay=`, they land in fields inside a collapsed fold, and the app
    /// signs in through the stranger's infrastructure with no click and no
    /// disclosure. Neither source may auto-submit under an override.
    #[test]
    fn an_infrastructure_override_always_costs_a_click() {
        for source in [BootSource::Link, BootSource::Cli] {
            let with_pds = BootParams {
                source,
                pds: Some("https://evil.example".into()),
                ..link(Some("did:plc:friend"))
            };
            assert_eq!(entry_plan(&with_pds, false, false), EntryPlan::Confirm);
            let with_relay = BootParams {
                source,
                relay: Some("relay.evil.example".into()),
                ..link(Some("did:plc:friend"))
            };
            assert_eq!(entry_plan(&with_relay, false, false), EntryPlan::Confirm);
        }
    }

    /// #1230 f19. The sequence: a link visitor's destination is unreachable,
    /// they hit "Back to login" on a loading screen that has been retrying
    /// for minutes (or Log out from the account chip) - and the form
    /// auto-submits the same broken destination the instant it renders, so
    /// killing the app is the only exit. Once spent, the link stops
    /// submitting itself from EITHER source.
    #[test]
    fn a_spent_link_never_resubmits_itself() {
        let cli = BootParams {
            source: BootSource::Cli,
            ..link(Some("did:plc:friend"))
        };
        assert_eq!(entry_plan(&cli, true, false), EntryPlan::Confirm);
        assert_eq!(
            entry_plan(&link(Some("did:plc:friend")), true, false),
            EntryPlan::Confirm
        );
    }

    /// ...and the pre-fill survives, which is the half #1230 f19 asked to
    /// keep: `Confirm` still names the destination and fills the field, so a
    /// deliberate retry is one click.
    #[test]
    fn a_spent_link_is_still_one_click_from_a_retry() {
        assert_ne!(
            entry_plan(&link(Some("did:plc:friend")), true, false),
            EntryPlan::Idle,
            "the destination is still on the card"
        );
    }

    /// No destination is no decision, and a wasm persisted session owns the
    /// link itself (`check_wasm_resume` applies the `did=` override), so
    /// submitting on top would spawn two competing auth tasks.
    #[test]
    fn nothing_to_decide_is_an_idle_form() {
        assert_eq!(entry_plan(&link(None), false, false), EntryPlan::Idle);
        assert_eq!(
            entry_plan(&link(Some("did:plc:friend")), false, true),
            EntryPlan::Idle
        );
    }

    /// The name on the card is the app's one ladder, not a sixth spelling:
    /// `@handle` only for a verified handle, the elided DID otherwise, and
    /// never an `@` in front of an identifier (#1218 f299).
    #[test]
    fn the_card_names_the_destination_the_way_every_other_surface_does() {
        let mut label = DestinationLabel::default();
        let did = "did:plc:z72i7hdynmk6";
        assert_eq!(label.name(did), "did:plc:z72i7hdy…");
        assert!(label.is_resolving(did));

        label.did = did.to_owned();
        label.state = LabelState::Named("alice.bsky.social".into());
        assert_eq!(label.name(did), "@alice.bsky.social");
        assert!(!label.is_resolving(did));

        // An answer about a DIFFERENT destination must not be borrowed.
        assert_eq!(label.name("did:plc:someoneelse"), "did:plc:someonee…");
        assert!(label.is_resolving("did:plc:someoneelse"));

        label.state = LabelState::Unnamed;
        assert_eq!(label.name(did), "did:plc:z72i7hdy…");
        assert!(
            !label.is_resolving(did),
            "an unverifiable DID settles rather than spinning forever"
        );
    }

    /// THE SEQUENCE (#1229 f10): a shared laptop. The page opens on
    /// "Resuming your previous session…" with "Not you? Sign in
    /// differently" beside it, and no name anywhere - while the blob's
    /// handle sits in the very system that spawned the resume, which logs
    /// it. "Not you?" is an identity question and the screen withheld the
    /// identity, so the answer arrived from inside somebody else's world.
    #[test]
    fn the_resume_says_whose_session_it_is_restoring() {
        assert_eq!(
            resuming_line("alice.bsky.social"),
            "Resuming as @alice.bsky.social…"
        );
        assert_eq!(
            not_you_label("alice.bsky.social"),
            "Not @alice.bsky.social? Sign in differently"
        );

        // A blob with no handle says exactly what the screen used to say
        // for everybody, rather than inventing a name or printing "@".
        for blank in ["", "   "] {
            assert_eq!(resuming_line(blank), "Resuming your previous session…");
            assert_eq!(not_you_label(blank), "Not you? Sign in differently");
        }

        // A handle too long to spell keeps the button its old width; the
        // line above has already said who it is.
        let long = "an-extremely-long-vanity-domain.example.com";
        assert!(
            resuming_line(long).contains(long),
            "the line still names them"
        );
        assert_eq!(not_you_label(long), "Not you? Sign in differently");
    }

    /// The offer a fresh tab gets says whose it is, in the same words the
    /// rest of the screen uses (#1408) - and stays sayable when the saved
    /// blob has no handle to spell.
    #[test]
    fn the_offer_names_the_account_it_would_continue_as() {
        assert_eq!(
            continue_label("alice.bsky.social"),
            "Continue as @alice.bsky.social"
        );
        assert_eq!(
            forget_label("alice.bsky.social"),
            "Not @alice.bsky.social? Forget this sign-in"
        );

        for blank in ["", "   "] {
            assert_eq!(continue_label(blank), "Continue with the saved sign-in");
            assert_eq!(forget_label(blank), "Forget the saved sign-in");
        }

        // The same width rule the resume's hatch follows: past what fits,
        // the button drops the name rather than widening the card. The
        // Continue button keeps it either way - it is the one thing on the
        // card that has to say WHICH account, and it is full width.
        let long = "an-extremely-long-vanity-domain.example.com";
        assert!(continue_label(long).contains(long));
        assert_eq!(forget_label(long), "Forget the saved sign-in");
    }

    /// The blob spells "home" two ways - an empty `target_did` from the
    /// login default, and (since #1229 f2 writes arrivals back) the user's
    /// own DID. Neither may produce "you're heading to did:plc:you…'s
    /// overland" for somebody standing at home.
    #[test]
    fn a_resume_that_lands_at_home_names_no_destination() {
        let me = "did:plc:me";
        assert_eq!(resume_destination(me, ""), None);
        assert_eq!(resume_destination(me, me), None);
        assert_eq!(
            resume_destination(me, "did:plc:friend"),
            Some("did:plc:friend".to_owned())
        );
    }

    /// #1227 f294's user-facing half: the warning names both hosts, because
    /// recognising the strings is the user's only defence.
    #[test]
    fn the_override_warning_names_the_hosts_it_is_warning_about() {
        assert_eq!(override_warning(None, None), None);
        let both = override_warning(Some("https://evil.example"), Some("relay.evil.example"))
            .expect("both");
        assert!(both.contains("https://evil.example"), "{both}");
        assert!(both.contains("relay.evil.example"), "{both}");
        let pds_only = override_warning(Some("https://evil.example"), None).expect("pds");
        assert!(pds_only.contains("https://evil.example"));
        assert!(!pds_only.contains("relay"));
        let relay_only = override_warning(None, Some("relay.evil.example")).expect("relay");
        assert!(relay_only.contains("relay.evil.example"));
    }

    /// What one lookup ran, over fakes: (to_did, check, resolve) in order.
    fn run_lookup(
        destination: &str,
        check_owner: bool,
        verdict: Result<(), crate::guest::GuestRefusal>,
    ) -> (DestinationAnswer, Vec<String>) {
        use std::cell::RefCell;
        let ran = RefCell::new(Vec::new());
        let answer = futures_lite::future::block_on(name_destination(
            destination.to_string(),
            check_owner,
            |handle| {
                ran.borrow_mut().push(format!("to_did {handle}"));
                async { Ok::<_, String>("did:plc:owner".to_string()) }
            },
            |did| {
                ran.borrow_mut().push(format!("check {did}"));
                async move { verdict }
            },
            |did| {
                ran.borrow_mut().push(format!("resolve {did}"));
                async { Some("alice.bsky.social".to_string()) }
            },
        ));
        (answer, ran.into_inner())
    }

    /// **A link's card asks the owner before it looks up a name** (#1977).
    /// Admitted, the name is looked up after the check; refused for any
    /// reason, no name is looked up at all; a handle link is checked on the
    /// DID it resolves to and is not otherwise looked up; and a card that is
    /// not a link's confirmation is not checked.
    #[test]
    fn a_links_lookup_checks_the_owner_first_and_names_no_refused_owner() {
        use crate::guest::GuestRefusal;
        let did = "did:plc:z72i7hdynmk6r22z27h6tvur";
        let (answer, ran) = run_lookup(did, true, Ok(()));
        assert_eq!(
            answer,
            DestinationAnswer {
                check: Some(Ok(())),
                name: Some("alice.bsky.social".into()),
                owner: Some(did.into()),
            }
        );
        assert_eq!(ran, vec![format!("check {did}"), format!("resolve {did}")]);

        for refusal in [
            GuestRefusal::OptedOut,
            GuestRefusal::Unchecked,
            GuestRefusal::Deactivated,
            GuestRefusal::Suspended,
        ] {
            let (answer, ran) = run_lookup(did, true, Err(refusal));
            assert_eq!(
                answer,
                DestinationAnswer {
                    check: Some(Err(refusal)),
                    name: None,
                    owner: None,
                },
                "{refusal:?}"
            );
            assert_eq!(
                ran,
                vec![format!("check {did}")],
                "{refusal:?}: a name was looked up"
            );
        }

        let (answer, ran) = run_lookup("alice.bsky.social", true, Err(GuestRefusal::OptedOut));
        assert_eq!(answer.check, Some(Err(GuestRefusal::OptedOut)));
        assert_eq!(answer.name, None);
        assert_eq!(ran, vec!["to_did alice.bsky.social", "check did:plc:owner"]);
        let (answer, ran) = run_lookup("alice.bsky.social", true, Ok(()));
        assert_eq!((answer.check, answer.name), (Some(Ok(())), None));
        assert_eq!(ran, vec!["to_did alice.bsky.social", "check did:plc:owner"]);

        let (answer, ran) = run_lookup(did, false, Err(GuestRefusal::OptedOut));
        assert_eq!(
            answer.check, None,
            "a card that is not a link's was checked"
        );
        assert_eq!(ran, vec![format!("resolve {did}")]);
    }

    /// A handle that does not resolve leaves the owner unchecked, and the
    /// card fails closed on the name.
    #[test]
    fn a_handle_that_does_not_resolve_is_unchecked() {
        let answer = futures_lite::future::block_on(name_destination(
            "nobody.test".into(),
            true,
            |_| async { Err::<String, _>("no such handle".to_string()) },
            |_| async { panic!("checked without a DID") },
            |_| async { panic!("looked up a name") },
        ));
        assert_eq!(
            answer.check,
            Some(Err(crate::guest::GuestRefusal::Unchecked))
        );
        assert_eq!(answer.name, None);
    }

    /// The name a link's card may print (#1977): the verified handle only
    /// once the owner is admitted; before that, and after any refusal, only
    /// what the link carries.
    #[test]
    fn a_links_card_prints_the_verified_handle_only_for_an_admitted_owner() {
        let did = "did:plc:z72i7hdynmk6";
        let mut label = DestinationLabel {
            did: did.into(),
            state: LabelState::Named("alice.bsky.social".into()),
            check: OwnerCheck::Checking,
            owner: None,
        };
        assert_eq!(label.link_name(did), "did:plc:z72i7hdy…");
        assert!(label.is_resolving(did), "a check in flight is pending");
        label.check = OwnerCheck::Answered(Err(crate::guest::GuestRefusal::OptedOut));
        assert_eq!(label.link_name(did), "did:plc:z72i7hdy…");
        label.check = OwnerCheck::NotAsked;
        assert_eq!(label.link_name(did), "did:plc:z72i7hdy…");
        label.check = OwnerCheck::Answered(Ok(()));
        assert_eq!(label.link_name(did), "@alice.bsky.social");
        assert_eq!(label.check_for("did:plc:other"), OwnerCheck::NotAsked);
    }

    /// An App with the lookup system on the sign-in screen's resources.
    fn lookup_app(boot: Option<BootParams>) -> App {
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let mut app = App::new();
        app.init_resource::<DestinationLabel>();
        app.init_resource::<super::super::LoginUiLatch>();
        if let Some(boot) = boot {
            app.insert_resource(boot);
        }
        app.add_systems(Update, resolve_boot_destination);
        app
    }

    /// Run the lookup until its task has landed (by the clock).
    fn settle(app: &mut App) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            app.update();
            let world = app.world_mut();
            let mut tasks = world.query::<&ResolveDestinationTask>();
            if tasks.iter(world).count() == 0 {
                return;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the lookup never landed"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// **The check runs for a link's card only** (#1977). A link's
    /// confirmation asks it (a locally-minted DID, so no request leaves the
    /// machine, and it is admitted); a shell `--did` about to submit itself
    /// does not, and neither does a form with no destination.
    #[test]
    fn the_check_runs_for_a_links_card_only() {
        let did = "did:attract:demo";
        let mut app = lookup_app(Some(link(Some(did))));
        settle(&mut app);
        let label = app.world().resource::<DestinationLabel>();
        assert_eq!(label.check_for(did), OwnerCheck::Answered(Ok(())));

        let cli = BootParams {
            source: BootSource::Cli,
            ..link(Some(did))
        };
        let mut app = lookup_app(Some(cli));
        settle(&mut app);
        let label = app.world().resource::<DestinationLabel>();
        assert_eq!(label.did, did);
        assert_eq!(label.check, OwnerCheck::NotAsked, "a self-submitting --did");

        let mut app = lookup_app(None);
        settle(&mut app);
        assert_eq!(
            app.world().resource::<DestinationLabel>().check,
            OwnerCheck::NotAsked
        );

        // After a shell `--did` has submitted itself (L2): the card is a
        // Confirm card now, but its own sign-in is running, so nothing is
        // asked; once the sign-in is gone - stopped, or failed - the card
        // that is left is checked.
        let cli = BootParams {
            source: BootSource::Cli,
            ..link(Some(did))
        };
        let mut app = lookup_app(Some(cli));
        app.world_mut()
            .resource_mut::<super::super::LoginUiLatch>()
            .autosubmitted = true;
        let pool = bevy::tasks::IoTaskPool::get();
        let sign_in = app
            .world_mut()
            .spawn(super::super::BeginAuthTask(
                pool.spawn(std::future::pending()),
            ))
            .id();
        settle(&mut app);
        assert_eq!(
            app.world().resource::<DestinationLabel>().check,
            OwnerCheck::NotAsked,
            "checked while the --did's own sign-in ran"
        );
        app.world_mut().despawn(sign_in);
        settle(&mut app);
        assert_eq!(
            app.world().resource::<DestinationLabel>().check_for(did),
            OwnerCheck::Answered(Ok(())),
            "the card left after the sign-in was not checked"
        );
    }

    /// **A guest's sign-in leads, over any link** (#1971). The card a
    /// visit's sign-in opens never submits by itself and never shows a
    /// link's confirmation, whatever link the tab was opened on - a link, a
    /// shell `--did` not yet spent, a `--did --guest`; without one, the
    /// plan is `entry_plan`'s as before.
    #[test]
    fn a_guests_sign_in_card_is_idle_over_any_link() {
        let cli = BootParams {
            source: BootSource::Cli,
            ..link(Some("did:plc:friend"))
        };
        let cli_guest = BootParams {
            guest: true,
            ..cli.clone()
        };
        for boot in [link(Some("did:plc:friend")), cli.clone(), cli_guest.clone()] {
            for spent in [false, true] {
                assert_eq!(
                    card_plan(Some(&boot), true, spent, false),
                    EntryPlan::Idle,
                    "{boot:?} spent={spent}"
                );
                assert_eq!(
                    card_plan(Some(&boot), false, spent, false),
                    entry_plan(&boot, spent, false),
                    "{boot:?} spent={spent}"
                );
            }
        }
        assert_eq!(card_plan(None, true, false, false), EntryPlan::Idle);
        assert_eq!(card_plan(None, false, false, false), EntryPlan::Idle);
        // The controls the rows above lean on.
        assert_eq!(card_plan(Some(&cli), false, false, false), EntryPlan::Auto);
        assert_eq!(
            card_plan(Some(&cli_guest), false, false, false),
            EntryPlan::AutoGuest
        );
    }

    /// **"Continue as" from a guest's sign-in card brings the guest back**
    /// (#1971). What the restored session lands on: the guest's world and
    /// spot, over a link's; a link's, as before, without one; the blob's
    /// own world with neither.
    #[test]
    fn a_resume_from_a_guests_sign_in_lands_on_the_guests_spot() {
        let spot = crate::guest::GuestSignIn {
            room_did: "did:plc:host".into(),
            pos: Some(crate::boot_params::TargetPos {
                x: 1.0,
                y: Some(2.0),
                z: 3.0,
            }),
            yaw_deg: Some(45.0),
            own_land: false,
            best_times: crate::play::best::BestTimes::default(),
            journal: crate::journal::Journal::default(),
        };
        let landmark = BootParams {
            target_pos: Some(crate::boot_params::TargetPos {
                x: 9.0,
                y: None,
                z: 9.0,
            }),
            target_yaw_deg: Some(180.0),
            ..link(Some("did:plc:friend"))
        };
        assert_eq!(
            resume_override(Some(&landmark), Some(&spot)),
            (Some("did:plc:host".into()), spot.pos, Some(45.0))
        );
        assert_eq!(
            resume_override(None, Some(&spot)),
            (Some("did:plc:host".into()), spot.pos, Some(45.0))
        );
        assert_eq!(
            resume_override(Some(&landmark), None),
            (
                Some("did:plc:friend".into()),
                landmark.target_pos,
                Some(180.0)
            )
        );
        assert_eq!(resume_override(None, None), (None, None, None));
        // A bodiless sign-in still names its world, and lays no pose over
        // the link's.
        let bodiless = crate::guest::GuestSignIn::at("did:plc:host", None);
        assert_eq!(
            resume_override(Some(&landmark), Some(&bodiless)),
            (Some("did:plc:host".into()), None, None)
        );
    }

    /// **A guest's sign-in card asks no owner about the link** (#1971). The
    /// tab was opened on a link whose card would be checked
    /// (`the_check_runs_for_a_links_card_only`); once a guest signs in from a
    /// visit, the card is not that link's, and neither its check nor its
    /// name is looked up.
    #[test]
    fn a_guests_sign_in_card_looks_up_nothing_about_the_link() {
        let did = "did:attract:demo";
        let mut app = lookup_app(Some(link(Some(did))));
        app.insert_resource(crate::guest::GuestSignIn::at("did:attract:host", None));
        settle(&mut app);
        let label = app.world().resource::<DestinationLabel>();
        assert_eq!(label.check, OwnerCheck::NotAsked);
        assert_ne!(label.did, did, "the link was looked up");
    }

    /// **A failed resume's leftover identity does not skip the check**
    /// (#1977, M1). A link opened in a browser holding an expired saved
    /// session: the resume fails, its `ResumeIdentity` stays, and the card
    /// becomes the link's Confirm card - which is checked, on the link's
    /// destination, whatever the leftover says.
    #[test]
    fn a_confirm_card_with_a_leftover_resume_identity_is_checked() {
        let did = "did:attract:linked";
        let mut app = lookup_app(Some(link(Some(did))));
        app.insert_resource(ResumeIdentity {
            handle: "me.test".into(),
            did: "did:attract:me".into(),
            target_did: "did:attract:stale".into(),
        });
        settle(&mut app);
        let label = app.world().resource::<DestinationLabel>();
        assert_eq!(label.did, did, "the card named the stale resume's world");
        assert_eq!(label.check, OwnerCheck::Answered(Ok(())));
    }

    /// **A handle link is read the way the form reads it** (#1977, L1, L6):
    /// `@Alice.Bsky.Social` is the destination `alice.bsky.social`, the
    /// check resolves that, and the card prints it in full as a handle,
    /// before the answer and after an admission.
    #[test]
    fn a_handle_link_is_normalised_and_printed_in_full() {
        assert_eq!(
            destination_key("@Alice.Bsky.Social").as_deref(),
            Some("alice.bsky.social")
        );
        assert_eq!(
            destination_key(" did:plc:abc ").as_deref(),
            Some("did:plc:abc")
        );
        assert_eq!(destination_key(""), None);
        assert_eq!(destination_key("alice"), None);
        let key = destination_key("@Alice.Bsky.Social").expect("a handle");
        let (_, ran) = run_lookup(&key, true, Ok(()));
        assert_eq!(ran, vec!["to_did alice.bsky.social", "check did:plc:owner"]);

        let long = "an-extremely-long-vanity-domain.example.com";
        for check in [OwnerCheck::Checking, OwnerCheck::Answered(Ok(()))] {
            let label = DestinationLabel {
                did: key.clone(),
                state: LabelState::Unnamed,
                check,
                owner: None,
            };
            assert_eq!(label.link_name(&key), "@alice.bsky.social", "{check:?}");
            assert_eq!(label.link_name(long), format!("@{long}"), "clipped");
        }
    }

    /// The card's lead line says whose world the link goes to - the one
    /// thing a link recipient needs in order to decide. (Its primary button
    /// says it too, "Visit @alice's world" since #1969: `guest::card_buttons`.)
    #[test]
    fn the_card_says_where_it_goes() {
        assert!(destination_line("@alice.bsky.social", false).contains("@alice.bsky.social"));
        assert!(destination_line("did:plc:z72i7hd…", true).contains("checking who that is"));
    }
}
