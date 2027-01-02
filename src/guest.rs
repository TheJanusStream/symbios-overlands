//! Guest viewing (#1962): walking into a world without signing in.
//!
//! **A guest holds no [`AtprotoSession`] at all.** What it holds instead is a
//! [`GuestVisit`]: a synthetic per-visit identifier, `did:guest:<16 hex>`,
//! used for one thing only - seeding what is drawn locally for the guest, its
//! body above all. Two promises then hold by construction rather than by a
//! guard at every site:
//!
//! - **Nothing is saved.** Every save path needs the session, and there is
//!   none to hand it.
//! - **Nobody is met.** The relay starts only when something inserts its
//!   config, and nothing inserts `RelayHost`, `TokenSourceRes` or
//!   `SymbiosMultiuserConfig` for a guest.
//!
//! `did:guest:` names no account anywhere: it fails both
//! [`is_resolvable_did`](crate::pds::xrpc::is_resolvable_did) and
//! [`is_did_syntax`](crate::pds::xrpc::is_did_syntax), so no lookup is ever
//! made for it, as for the login backdrop's `did:attract:`.
//!
//! A domain module, outside `src/ui`, so the world and the player may read
//! the visit without importing the ui layer
//! (`ui::tests::the_mirrored_consumers_do_not_import_the_ui_layer`). The
//! installer that starts a visit sits beside the sign-in's, in the login
//! layer; the loading gate's two per-player records come from
//! [`guest_avatar`] and an empty stash while a visit stands.
//!
//! **Who may be visited** (#1969): anyone, unless the world's owner has asked
//! apps not to show their account to people who are not signed in -
//! [`admission`] over the labels [`fetch_profile_labels`] reads from the
//! owner's public profile (or, when the AppView has none,
//! [`fetch_pds_profile_labels`] from their own profile record), failing
//! closed when it cannot read them. [`opt_out_check`] is that chain, run by
//! the sign-in card's door and by a guest's portal travel alike. A surface
//! that names accounts to somebody not signed in without admitting a visit
//! judges the labels that come with its own answer instead, through
//! [`hidden_from_guests`]: the gateway list, profile pictures, and the
//! door's worlds to visit, read in one batch by [`fetch_guest_profiles`]
//! (#1984).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::diagnostics::event::FetchStatus;
use crate::pds::{AvatarRecord, GaitParams};
use crate::state::LocalSettings;

/// The method every guest identifier is written under.
const GUEST_DID_PREFIX: &str = "did:guest:";

/// A visit without an account: present exactly while a guest is in a world
/// (or loading one), and torn down with the rest of a session's resources.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct GuestVisit {
    /// The per-visit identifier ([`guest_did`]): a seed for what is drawn
    /// locally, never sent anywhere and never looked up.
    pub did: String,
    /// Whether pictures and sounds from other websites load for this visit.
    /// Off unless the guest switches it on in Settings for the visit (owner
    /// decision 4 of 2026-12-01).
    pub external_media: bool,
}

impl GuestVisit {
    /// A visit under `did`, with external media off.
    pub fn new(did: String) -> Self {
        Self {
            did,
            external_media: false,
        }
    }
}

/// A guest who chose to sign in, and the spot to come back to (#1971).
///
/// Inserted by the guest chip's "Sign in to build, chat and be seen" just
/// before the visit ends along Leave's path, so the login card can name the
/// world the guest was in and carry the pose through the sign-in. Removed by
/// both installers - a completed sign-in has arrived, and a new visit is a
/// new choice - by the unsaved-edits guard when the guest declines to leave
/// after all, and by "Continue as" once the field names another world. A
/// failed or cancelled sign-in keeps it, so the card stays filled in for the
/// next try. `logout::tests::only_the_listed_sites_add_or_remove_a_guests_sign_in_spot`
/// holds that list.
///
/// Deliberately NOT one of `logout::session_scoped_resources!`: the
/// teardown at the end of the visit runs between the click and the card, and
/// would take it before the card reads it.
///
/// On the web it is kept in this tab's `sessionStorage` too
/// ([`GUEST_SIGN_IN_KEY`], #1979), written beside the chip's insert
/// ([`store_sign_in_spot`]), read back into the resource at boot
/// ([`read_sign_in_spot`], within [`SIGN_IN_SPOT_TTL_MS`]) and forgotten
/// beside every removal ([`forget_sign_in_spot`]) - so a Cancel on the consent
/// page, or a reload before the sign-in, comes back to the card on the
/// guest's world and spot rather than the tab's link. Nothing is submitted
/// by itself either way (#1227). Native keeps it in memory, which outlives
/// a sign-in there.
#[derive(Resource, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GuestSignIn {
    /// The world the guest was visiting.
    pub room_did: String,
    /// Where the guest stood, when a body was there to read.
    pub pos: Option<crate::boot_params::TargetPos>,
    /// Which way the guest faced, in degrees.
    pub yaw_deg: Option<f32>,
    /// The guest pressed "Get your own land" (#2078): the sign-in brings them
    /// to that and not back here. The world above is still remembered, as
    /// where the visit was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_land: bool,
    /// The best times the visit set (#1994), read off the visit at the
    /// chip's press: the signed-in arrival hands them to the prefs layer,
    /// which keeps each against the account's own at the faster of the two -
    /// what the panel's "Sign in to keep your best time" promises. Empty,
    /// and left off the tab's copy, for a visit that set none.
    #[serde(
        default,
        skip_serializing_if = "crate::play::best::BestTimes::is_empty"
    )]
    pub best_times: crate::play::best::BestTimes,
    /// The travel journal the visit wrote (#2175), on the same way into the
    /// account.
    #[serde(default, skip_serializing_if = "crate::journal::Journal::is_empty")]
    pub journal: crate::journal::Journal,
}

impl GuestSignIn {
    /// The sign-in for a guest in `room_did` whose body stands at `body`
    /// (`None` while there is no body yet: the world alone is remembered).
    /// The pose is [`landmark_pose`](crate::boot_params::landmark_pose), the
    /// one Copy Landmark Link writes, so both name the same spot. A guest is
    /// always a person (owner decision 3 of 2026-12-01), standing upright.
    pub fn at(room_did: &str, body: Option<&Transform>) -> Self {
        let pose = body.map(crate::boot_params::landmark_pose);
        Self {
            room_did: room_did.to_owned(),
            pos: pose.map(|(p, _)| crate::boot_params::TargetPos {
                x: p.x,
                y: Some(p.y),
                z: p.z,
            }),
            yaw_deg: pose.map(|(_, yaw)| yaw),
            own_land: false,
            best_times: crate::play::best::BestTimes::default(),
            journal: crate::journal::Journal::default(),
        }
    }

    /// Where the sign-in leads: the world the guest was in, or - blank, as
    /// the sign-in's own field reads it - the land of their own they asked
    /// for (#2078).
    pub fn destination(&self) -> &str {
        if self.own_land { "" } else { &self.room_did }
    }
}

/// `sessionStorage` key a guest's sign-in spot is kept under on the web
/// (#1979), beside the boot stash
/// ([`BOOT_STASH_KEY`](crate::boot_params::BOOT_STASH_KEY)). Per tab, so a
/// sign-in started in one tab never fills another's card - except a copy of
/// the tab (Duplicate Tab, a restored session), which starts with this
/// tab's `sessionStorage`; [`SIGN_IN_SPOT_TTL_MS`] is what keeps an old
/// copy from applying. Defined on every target for the namespacing test
/// over every key the app writes.
pub const GUEST_SIGN_IN_KEY: &str = "overlands_guest_sign_in";

/// How long a kept sign-in spot applies after the chip's press (#1979):
/// thirty minutes.
///
/// A sign-in round trip takes minutes, not seconds: the consent page, a
/// password manager or a typed password, a second factor, perhaps a reset
/// in another tab - and the Cancel or the reload this key exists for can
/// come at any point of it, or after the guest has read the card for a
/// while. Half an hour covers that with room to spare. It is short enough
/// that a copy of the tab taken later - Duplicate Tab, or the browser
/// restoring yesterday's session, both of which copy `sessionStorage` -
/// finds the spot expired and opens the plain form, rather than a card
/// naming a world the person left long ago.
pub const SIGN_IN_SPOT_TTL_MS: i64 = 30 * 60 * 1000;

/// How far a kept sign-in spot's stamp may lie ahead of the clock and still
/// apply (#1979): a minute. The stamp and the check read the same clock, and
/// it can step back between the press and the reload - an NTP correction, a
/// laptop waking - so a second's step must not cost the guest their spot. A
/// stamp further ahead is not one this tab wrote, and does not apply.
pub const SIGN_IN_SPOT_CLOCK_SKEW_MS: i64 = 60 * 1000;

/// A [`GuestSignIn`] as kept in [`GUEST_SIGN_IN_KEY`]: the spot, and the
/// wall-clock millisecond it was kept at.
#[derive(serde::Serialize, serde::Deserialize)]
struct StoredSignIn {
    #[serde(flatten)]
    sign_in: GuestSignIn,
    saved_at_ms: i64,
}

/// Keep `sign_in` in `tab`, stamped `now_ms` (#1979).
pub fn write_sign_in_spot(tab: &dyn crate::oauth::KeyValue, sign_in: &GuestSignIn, now_ms: i64) {
    let stored = StoredSignIn {
        sign_in: sign_in.clone(),
        saved_at_ms: now_ms,
    };
    if let Ok(json) = serde_json::to_string(&stored) {
        tab.set(GUEST_SIGN_IN_KEY, &json);
    }
}

/// The spot kept in `tab`, when it was kept no longer than
/// [`SIGN_IN_SPOT_TTL_MS`] before `now_ms` (#1979). One that has expired,
/// was stamped more than [`SIGN_IN_SPOT_CLOCK_SKEW_MS`] later than now, names
/// no world or does not read is removed, so it cannot apply on a later load
/// either. The age is a checked difference: a stamp from no clock (a
/// hand-edited value at either end of `i64`) is one that does not read.
pub fn read_sign_in_spot(tab: &dyn crate::oauth::KeyValue, now_ms: i64) -> Option<GuestSignIn> {
    let raw = tab.get(GUEST_SIGN_IN_KEY)?;
    let fresh = serde_json::from_str::<StoredSignIn>(&raw)
        .ok()
        .filter(|stored| {
            now_ms.checked_sub(stored.saved_at_ms).is_some_and(|age| {
                (-SIGN_IN_SPOT_CLOCK_SKEW_MS..=SIGN_IN_SPOT_TTL_MS).contains(&age)
            })
        })
        .filter(|stored| !stored.sign_in.room_did.trim().is_empty());
    if fresh.is_none() {
        remove_sign_in_spot(tab);
    }
    fresh.map(|stored| stored.sign_in)
}

/// Remove the spot kept in `tab` (#1979).
pub fn remove_sign_in_spot(tab: &dyn crate::oauth::KeyValue) {
    tab.remove(GUEST_SIGN_IN_KEY);
}

/// Keep `sign_in` in this tab's `sessionStorage` (#1979), beside the
/// guest chip's insert of the resource. A no-op on native, which keeps the
/// resource itself across a sign-in.
pub fn store_sign_in_spot(sign_in: &GuestSignIn) {
    #[cfg(target_arch = "wasm32")]
    write_sign_in_spot(
        &crate::oauth::wasm::tab_store(),
        sign_in,
        chrono::Utc::now().timestamp_millis(),
    );
    #[cfg(not(target_arch = "wasm32"))]
    let _ = sign_in;
}

/// Forget the spot kept in this tab's `sessionStorage` (#1979), beside each
/// removal of the resource. A no-op on native.
pub fn forget_sign_in_spot() {
    #[cfg(target_arch = "wasm32")]
    remove_sign_in_spot(&crate::oauth::wasm::tab_store());
}

/// The spot this tab kept, read once at boot into the resource (#1979).
#[cfg(target_arch = "wasm32")]
pub fn sign_in_spot_on_boot() -> Option<GuestSignIn> {
    read_sign_in_spot(
        &crate::oauth::wasm::tab_store(),
        chrono::Utc::now().timestamp_millis(),
    )
}

/// The guest identifier for the wall-clock millisecond `ms`: `did:guest:`
/// and sixteen hex digits, so two visits a millisecond apart are two bodies.
pub fn guest_did(ms: i64) -> String {
    format!("{GUEST_DID_PREFIX}{ms:016x}")
}

/// The body a guest walks in: a person seeded from the visit's identifier,
/// whatever family that seed would roll for an account (the owner's default:
/// humanoid only). Deterministic - the same identifier is the same person.
///
/// The gait is the seed's own [`GaitParams::for_seed`], which is what
/// `vehicles::seeded_gait` gives every seed whose family is the
/// person; the craft idles it folds in for a boat or a skiff seed would set a
/// person heaving like a hull.
pub fn guest_avatar(did: &str) -> AvatarRecord {
    let seed = crate::seeded::fnv1a_64(did);
    let (body, locomotion) = crate::vehicles::build_humanoid_for_seed(seed);
    AvatarRecord {
        lex_type: crate::pds::AVATAR_COLLECTION.into(),
        body,
        locomotion,
        gait: Some(GaitParams::for_seed(seed)),
        saved: Default::default(),
    }
}

/// Run condition: a guest visit stands.
pub fn is_guest(guest: Option<Res<GuestVisit>>) -> bool {
    guest.is_some()
}

/// The identifier the local player's locally drawn details are seeded from:
/// the account's DID when signed in, the visit's when a guest, and none on
/// the login screen.
pub fn local_seed_did<'a>(
    session: Option<&'a AtprotoSession>,
    guest: Option<&'a GuestVisit>,
) -> Option<&'a str> {
    session
        .map(|s| s.did.as_str())
        .or_else(|| guest.map(|g| g.did.as_str()))
}

/// [`local_seed_did`] as one system parameter (#1967): the systems that seed
/// the local body's gait, its lights and the lights of what it wears read
/// nothing else from the session, and several of them sit near Bevy's
/// sixteen-parameter ceiling, so the visit rides in the slot the session
/// took.
#[derive(SystemParam)]
pub struct LocalSeed<'w> {
    session: Option<Res<'w, AtprotoSession>>,
    guest: Option<Res<'w, GuestVisit>>,
}

impl LocalSeed<'_> {
    /// The identifier the local player's details are seeded from.
    pub fn did(&self) -> Option<&str> {
        local_seed_did(self.session.as_deref(), self.guest.as_deref())
    }
}

/// Whether pictures and sounds from other websites load right now (#1967):
/// the visit's own switch for a guest, and the viewer's saved setting
/// otherwise. A guest's choice lives on the [`GuestVisit`], not in
/// [`LocalSettings`], because the setting defaults to on and belongs to the
/// login screen or an account - and a guest's settings last for the visit
/// (owner decision 4 of 2026-12-01).
pub fn effective_external(settings: &LocalSettings, guest: Option<&GuestVisit>) -> bool {
    match guest {
        Some(visit) => visit.external_media,
        None => settings.load_external_assets,
    }
}

/// What a guest is told on the sign-in card when the world it tried to visit
/// could not be opened (#1967), or `None` when the fetch's outcome opens a
/// world after all.
///
/// A signed-in visitor whose fetch fails is shown the owner's generated
/// default world under a recovery banner; a guest cannot act on that banner,
/// and the default would stand in front of them as the owner's world. So
/// each FAILURE sends a guest back instead, saying which failure it was. No
/// saved world (`NotFound`, `NotBuiltYet`) is not a failure: the generated
/// default is that account's world as everyone sees it (owner decision 1 of
/// 2026-12-01).
pub fn refused_world(status: FetchStatus) -> Option<&'static str> {
    match status {
        FetchStatus::Exhausted => Some(
            "The server that keeps this world did not answer, so the world could not be \
             opened. Try again later.",
        ),
        FetchStatus::DecodeError => Some(
            "This world is saved in a form this version of Overlands cannot read, so it \
             could not be opened.",
        ),
        FetchStatus::NoSuchIdentity => {
            Some("There is no account with that identifier, so there is no world to visit.")
        }
        FetchStatus::Ok
        | FetchStatus::NotFound
        | FetchStatus::NotBuiltYet
        | FetchStatus::TransientError
        | FetchStatus::BestEffortFallback => None,
    }
}

/// The label an account sets on itself to ask apps not to show it to people
/// who are not signed in (#1969, owner decision 2 of 2026-12-01): Bluesky's
/// logged-out visibility setting, a global label value any account may
/// self-apply and any app showing content without a sign-in is asked to
/// honour.
pub const NO_UNAUTHENTICATED: &str = "!no-unauthenticated";

/// One label on an account's public profile, as the AppView's
/// `app.bsky.actor.getProfile` lists it under `labels`. Only the two fields
/// admission reads are kept; the rest of a label (its source, subject,
/// signature, timestamps) decides nothing here.
#[derive(serde::Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileLabel {
    /// The label's value, such as [`NO_UNAUTHENTICATED`].
    pub val: String,
    /// `true` when the label NEGATES an earlier one of the same value - a
    /// withdrawal, so it counts as not set. Absent means `false`.
    #[serde(default)]
    pub neg: Option<bool>,
}

impl ProfileLabel {
    /// Whether this label asks for what its value says: not a negation.
    fn applies(&self) -> bool {
        self.neg != Some(true)
    }
}

/// Why a visit without signing in was not started (#1969), each with the
/// sentence the sign-in card shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuestRefusal {
    /// The owner asked apps not to show their account to people who are
    /// not signed in ([`NO_UNAUTHENTICATED`]).
    OptedOut,
    /// Whether the owner asked that could not be learnt: the network, a
    /// timeout, a server error or an answer that would not read. Refused
    /// rather than assumed: an owner who asked must never be shown anyway
    /// because a check failed.
    Unchecked,
    /// The owning account is deactivated.
    Deactivated,
    /// The owning account has been taken down: by its host, or by the
    /// AppView's own moderation.
    Suspended,
}

impl GuestRefusal {
    /// What the sign-in card says. None of these carries a needle
    /// `friendly_login_error` would swap for a sign-in sentence.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::OptedOut => {
                "The owner of this world has asked apps not to show their account to \
                 people who are not signed in, so the world opens only after signing in."
            }
            Self::Unchecked => {
                "Overlands could not check whether this world is open to guests, so it \
                 was not opened. Try again in a moment."
            }
            Self::Deactivated => {
                "The account that owns this world is deactivated, so the world cannot be \
                 visited."
            }
            Self::Suspended => {
                "The account that owns this world has been suspended, so the world cannot \
                 be visited."
            }
        }
    }
}

/// Whether a guest may open a world whose owner's profile carries `labels`
/// (#1969). The ONLY rule is the owner's opt-out: any account may be
/// visited, saved world or not (owner decision 1 of 2026-12-01), unless a
/// label says [`NO_UNAUTHENTICATED`] and does not negate it.
pub fn admission(labels: &[ProfileLabel]) -> Result<(), GuestRefusal> {
    if labels
        .iter()
        .any(|label| label.val == NO_UNAUTHENTICATED && label.applies())
    {
        return Err(GuestRefusal::OptedOut);
    }
    Ok(())
}

/// Serde default for a profile view's `labels` (#1970): a profile with no
/// `labels` key carries none.
pub(crate) fn no_labels() -> Option<Vec<ProfileLabel>> {
    Some(Vec::new())
}

/// Serde `deserialize_with` for a profile view's `labels` (#1970), for the
/// accounts a guest is shown other than a world's owner: the list, or `None`
/// when it is there and does not read as one. One odd label must not fail
/// the whole answer it sits in - a page of mutuals, a profile picture - for
/// every viewer; [`hidden_from_guests`] counts `None` as opted out.
pub(crate) fn lenient_labels<'de, D>(deserializer: D) -> Result<Option<Vec<ProfileLabel>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).ok())
}

/// Whether an account whose profile carries `labels` must not be shown to a
/// guest (#1970): [`admission`]'s rule, failing closed on labels that did
/// not read ([`lenient_labels`]).
pub(crate) fn hidden_from_guests(labels: Option<&[ProfileLabel]>) -> bool {
    labels.is_none_or(|labels| admission(labels).is_err())
}

/// Byte cap on a profile body. A profile view is a few kilobytes - a
/// description of at most 2,560 bytes and a label list - so a quarter of a
/// megabyte is generous, and a hostile or broken answer cannot pin more. The
/// owner's own profile record, read from their PDS, is smaller still.
const MAX_PROFILE_BODY_BYTES: usize = 256 * 1024;

/// The public AppView's profile method, read without a session, as
/// `avatar::fetch_avatar_bytes` reads it for a profile picture.
const PROFILE_URL: &str = "https://public.api.bsky.app/xrpc/app.bsky.actor.getProfile";

/// The collection of an account's profile record, read from its PDS when
/// the AppView has no profile for it.
const PROFILE_COLLECTION: &str = "app.bsky.actor.profile";

/// The `$type` of the label list a record carries on itself.
const SELF_LABELS_TYPE: &str = "com.atproto.label.defs#selfLabels";

/// What the public AppView said about an owner's profile (#1969): its labels,
/// or that it has no such profile - which is not an answer about the labels,
/// so the owner's own PDS is asked next ([`opt_out_check`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppViewProfile {
    /// The profile view, with the labels it lists (none is an empty list).
    Labels(Vec<ProfileLabel>),
    /// The AppView answered `400 InvalidRequest "Profile not found"`.
    NotFound,
}

/// What the public profile answer means for admission (#1969): the labels
/// to judge, a definite "no such profile", or the refusal. Pure, so the
/// fail-closed table is testable without a network.
///
/// `status` is `None` when no answer came at all (transport failure,
/// timeout); `body` is `None` when it could not be read under its cap. The
/// AppView answers a failure with the XRPC error envelope
/// `{"error": "...", "message": "..."}`:
///
/// - `AccountDeactivated` and `AccountTakedown` refuse, saying which;
/// - status 400 with `"error": "InvalidRequest"` and
///   `"message": "Profile not found"` is [`AppViewProfile::NotFound`], and
///   only that exact answer is;
/// - anything else - a server error, a rate limit, another refusal, a body
///   that does not read - fails closed as [`GuestRefusal::Unchecked`].
pub(crate) fn classify_profile_answer(
    status: Option<u16>,
    body: Option<&[u8]>,
) -> Result<AppViewProfile, GuestRefusal> {
    #[derive(serde::Deserialize)]
    struct ProfileView {
        #[serde(default)]
        labels: Vec<ProfileLabel>,
    }
    let Some(status) = status else {
        return Err(GuestRefusal::Unchecked);
    };
    let body = body.ok_or(GuestRefusal::Unchecked)?;
    if (200..300).contains(&status) {
        return serde_json::from_slice::<ProfileView>(body)
            .map(|view| AppViewProfile::Labels(view.labels))
            .map_err(|_| GuestRefusal::Unchecked);
    }
    if !(400..500).contains(&status) {
        return Err(GuestRefusal::Unchecked);
    }
    let envelope = read_error_envelope(body).ok_or(GuestRefusal::Unchecked)?;
    match envelope.error.as_deref() {
        Some("AccountDeactivated") => Err(GuestRefusal::Deactivated),
        Some("AccountTakedown") => Err(GuestRefusal::Suspended),
        Some("InvalidRequest")
            if status == 400 && envelope.message.as_deref() == Some("Profile not found") =>
        {
            Ok(AppViewProfile::NotFound)
        }
        _ => Err(GuestRefusal::Unchecked),
    }
}

/// What the owner's PDS said about their profile record (#1969), asked when
/// the AppView has no profile: the labels the record carries on itself, or
/// the refusal. Pure, like [`classify_profile_answer`].
///
/// - A record whose `value` has no `labels` carries none.
/// - `labels` must be a `com.atproto.label.defs#selfLabels` object whose
///   `values` each name a `val`; any other shape fails closed.
/// - `400` with `"error": "RecordNotFound"` is an account with no profile
///   record, so no label.
/// - Anything else fails closed as [`GuestRefusal::Unchecked`].
pub(crate) fn classify_pds_profile_answer(
    status: Option<u16>,
    body: Option<&[u8]>,
) -> Result<Vec<ProfileLabel>, GuestRefusal> {
    let Some(status) = status else {
        return Err(GuestRefusal::Unchecked);
    };
    let body = body.ok_or(GuestRefusal::Unchecked)?;
    if (200..300).contains(&status) {
        let record: serde_json::Value =
            serde_json::from_slice(body).map_err(|_| GuestRefusal::Unchecked)?;
        let value = record
            .get("value")
            .and_then(serde_json::Value::as_object)
            .ok_or(GuestRefusal::Unchecked)?;
        let Some(labels) = value.get("labels") else {
            return Ok(Vec::new());
        };
        return self_labels(labels).ok_or(GuestRefusal::Unchecked);
    }
    if status == 400
        && read_error_envelope(body).is_some_and(|e| e.error.as_deref() == Some("RecordNotFound"))
    {
        return Ok(Vec::new());
    }
    Err(GuestRefusal::Unchecked)
}

/// The values of a `selfLabels` object, or `None` for any other shape.
fn self_labels(labels: &serde_json::Value) -> Option<Vec<ProfileLabel>> {
    let labels = labels.as_object()?;
    if labels.get("$type")?.as_str()? != SELF_LABELS_TYPE {
        return None;
    }
    labels
        .get("values")?
        .as_array()?
        .iter()
        .map(|entry| {
            Some(ProfileLabel {
                val: entry.get("val")?.as_str()?.to_string(),
                neg: None,
            })
        })
        .collect()
}

/// The XRPC error envelope, read leniently: either field may be absent.
#[derive(serde::Deserialize)]
struct ErrorEnvelope {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    message: Option<String>,
}

fn read_error_envelope(body: &[u8]) -> Option<ErrorEnvelope> {
    serde_json::from_slice(body).ok()
}

/// GET `url` and read the status and the body under the profile caps
/// ([`MAX_PROFILE_BODY_BYTES`] for a success, the shared error cap
/// otherwise). `(None, None)` when no answer came.
async fn get_capped(client: &reqwest::Client, url: url::Url) -> (Option<u16>, Option<Vec<u8>>) {
    get_capped_under(client, url, MAX_PROFILE_BODY_BYTES).await
}

/// [`get_capped`] with `success_cap` for a successful body.
async fn get_capped_under(
    client: &reqwest::Client,
    url: url::Url,
    success_cap: usize,
) -> (Option<u16>, Option<Vec<u8>>) {
    use crate::pds::xrpc::{MAX_ERROR_BODY_BYTES, read_capped_body};
    let Ok(resp) = client.get(url).send().await else {
        return (None, None);
    };
    let status = resp.status();
    let cap = if status.is_success() {
        success_cap
    } else {
        MAX_ERROR_BODY_BYTES
    };
    let body = if resp.content_length().is_some_and(|len| len as usize > cap) {
        None
    } else {
        read_capped_body(resp, cap).await
    };
    (Some(status.as_u16()), body)
}

/// The labels on `did`'s public profile (#1969), read from the public
/// AppView without a session, or why the visit is refused
/// ([`classify_profile_answer`]).
///
/// An identifier of a method the network cannot resolve has no profile
/// anywhere, so no request is made: it counts as no labels, and the world
/// fetch refuses it as naming nobody. Bounded like every fetch, here rather
/// than by the caller: the client's own timeouts on native, `run_or` on the
/// web (a timeout is [`GuestRefusal::Unchecked`]), and the body read under a
/// cap.
pub async fn fetch_profile_labels(did: String) -> Result<AppViewProfile, GuestRefusal> {
    if !crate::pds::xrpc::is_resolvable_did(&did) {
        return Ok(AppViewProfile::Labels(Vec::new()));
    }
    let read = async move {
        let url = url::Url::parse_with_params(PROFILE_URL, [("actor", did.as_str())])
            .map_err(|_| GuestRefusal::Unchecked)?;
        let client = crate::basis::http::default_client();
        let (status, body) = get_capped(&client, url).await;
        classify_profile_answer(status, body.as_deref())
    };
    crate::basis::http::run_or(read, Err(GuestRefusal::Unchecked)).await
}

/// The labels `did`'s own profile record carries on itself (#1969), read
/// from the owner's PDS with `com.atproto.repo.getRecord` - asked only when
/// the AppView has no profile for them ([`classify_pds_profile_answer`]).
///
/// The PDS is found the way the world fetch finds it
/// ([`resolve_pds_outcome`](crate::pds::xrpc::resolve_pds_outcome)): a DID
/// that definitively resolves to nobody carries no label (the world fetch
/// then refuses it as naming nobody); one that could not be resolved right
/// now fails closed. Bounded here by `run_or`, the query encoded, the body
/// read under a cap.
pub async fn fetch_pds_profile_labels(did: String) -> Result<Vec<ProfileLabel>, GuestRefusal> {
    use crate::pds::xrpc::{FetchError, resolve_pds_outcome};
    let read = async move {
        let client = crate::basis::http::default_client();
        let pds = match resolve_pds_outcome(&client, &did).await {
            Ok(pds) => pds,
            Err(FetchError::NoSuchIdentity) => return Ok(Vec::new()),
            Err(_) => return Err(GuestRefusal::Unchecked),
        };
        let url = url::Url::parse_with_params(
            &format!("{pds}/xrpc/com.atproto.repo.getRecord"),
            [
                ("repo", did.as_str()),
                ("collection", PROFILE_COLLECTION),
                ("rkey", "self"),
            ],
        )
        .map_err(|_| GuestRefusal::Unchecked)?;
        let (status, body) = get_capped(&client, url).await;
        classify_pds_profile_answer(status, body.as_deref())
    };
    crate::basis::http::run_or(read, Err(GuestRefusal::Unchecked)).await
}

/// **The label chain** (#1969), the one way a profile's labels are read
/// without a session, over injected fetchers so its order is testable
/// without a network: the AppView's labels; on its "Profile not found", the
/// owner's PDS profile record. Any fetch that cannot answer has already
/// failed closed as [`GuestRefusal::Unchecked`]. Shared by the opt-out check
/// ([`opt_out_check`]), which admits a visit by it, and the photo card's
/// read ([`read_profile_labels`]), which judges the labels itself.
pub async fn labels_chain<A, AF, P, PF>(
    did: String,
    appview: A,
    pds: P,
) -> Result<Vec<ProfileLabel>, GuestRefusal>
where
    A: FnOnce(String) -> AF,
    AF: std::future::Future<Output = Result<AppViewProfile, GuestRefusal>>,
    P: FnOnce(String) -> PF,
    PF: std::future::Future<Output = Result<Vec<ProfileLabel>, GuestRefusal>>,
{
    match appview(did.clone()).await? {
        AppViewProfile::Labels(labels) => Ok(labels),
        AppViewProfile::NotFound => pds(did).await,
    }
}

/// **The opt-out check** (#1969), shared by the door and by portal travel:
/// the [`labels_chain`], then [`admission`].
pub async fn opt_out_check<A, AF, P, PF>(
    did: String,
    appview: A,
    pds: P,
) -> Result<(), GuestRefusal>
where
    A: FnOnce(String) -> AF,
    AF: std::future::Future<Output = Result<AppViewProfile, GuestRefusal>>,
    P: FnOnce(String) -> PF,
    PF: std::future::Future<Output = Result<Vec<ProfileLabel>, GuestRefusal>>,
{
    admission(&labels_chain(did, appview, pds).await?)
}

/// [`opt_out_check`] over the network: the public AppView, then the owner's
/// PDS.
pub async fn open_to_guests(did: String) -> Result<(), GuestRefusal> {
    opt_out_check(did, fetch_profile_labels, fetch_pds_profile_labels).await
}

/// The labels on `did`'s profile, read along the [`labels_chain`], or
/// `None` when they could not be read - which [`hidden_from_guests`] counts
/// as opted out. For a surface that judges the labels itself rather than
/// admitting a visit: the photo card's caption (#1972), which names a
/// world's owner only when they have not asked to be kept from people who
/// are not signed in.
pub async fn read_profile_labels<A, AF, P, PF>(
    did: String,
    appview: A,
    pds: P,
) -> Option<Vec<ProfileLabel>>
where
    A: FnOnce(String) -> AF,
    AF: std::future::Future<Output = Result<AppViewProfile, GuestRefusal>>,
    P: FnOnce(String) -> PF,
    PF: std::future::Future<Output = Result<Vec<ProfileLabel>, GuestRefusal>>,
{
    labels_chain(did, appview, pds).await.ok()
}

/// [`read_profile_labels`] over the network: the public AppView, then the
/// owner's PDS.
pub async fn profile_labels(did: String) -> Option<Vec<ProfileLabel>> {
    read_profile_labels(did, fetch_profile_labels, fetch_pds_profile_labels).await
}

/// The public AppView's batched profile method (#1984): up to
/// [`MAX_PROFILES_PER_READ`] accounts in one request, without a session.
const PROFILES_URL: &str = "https://public.api.bsky.app/xrpc/app.bsky.actor.getProfiles";

/// The most accounts `getProfiles` takes in one request.
pub const MAX_PROFILES_PER_READ: usize = 25;

/// Byte cap on a batched profile body: [`MAX_PROFILES_PER_READ`] profiles at
/// the single profile's cap would be generous many times over, so a quarter
/// of that is still far more than a real answer needs.
const MAX_PROFILES_BODY_BYTES: usize = MAX_PROFILES_PER_READ * MAX_PROFILE_BODY_BYTES / 4;

/// One account as a batched profile read lists it (#1984): who, the handle
/// the AppView verified for it (`handle.invalid` when it could not), and its
/// labels - `None` when they are there and do not read, which
/// [`hidden_from_guests`] counts as opted out.
#[derive(serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct GuestProfile {
    pub did: String,
    pub handle: String,
    #[serde(default = "no_labels", deserialize_with = "lenient_labels")]
    pub labels: Option<Vec<ProfileLabel>>,
}

/// What a `getProfiles` answer lists, or `None` when it is not an answer to
/// read (#1984): no answer, a status other than success, or a body that is
/// not a profile list. Each profile is read on its own, so one that does not
/// read is left out - and an account left out of the answer is one the
/// caller cannot show, failing closed - while the rest still count. Pure.
pub(crate) fn classify_profiles_answer(
    status: Option<u16>,
    body: Option<&[u8]>,
) -> Option<Vec<GuestProfile>> {
    #[derive(serde::Deserialize)]
    struct Profiles {
        profiles: Vec<serde_json::Value>,
    }
    if !(200..300).contains(&status?) {
        return None;
    }
    let profiles = serde_json::from_slice::<Profiles>(body?).ok()?.profiles;
    Some(
        profiles
            .into_iter()
            .filter_map(|profile| serde_json::from_value(profile).ok())
            .collect(),
    )
}

/// The profiles of `dids` from the public AppView in one request (#1984),
/// or `None` when the read failed - every account then unshown. Bounded like
/// [`fetch_profile_labels`]: `run_or`, and the body read under a cap. At
/// most [`MAX_PROFILES_PER_READ`] are asked for; any past that are not.
///
/// The AppView only: a surface that judges the labels arriving with its own
/// answer reads no owner's PDS, like the gateway list (#1970).
pub(crate) async fn fetch_guest_profiles(dids: Vec<String>) -> Option<Vec<GuestProfile>> {
    let read = async move {
        let url = url::Url::parse_with_params(
            PROFILES_URL,
            dids.iter()
                .take(MAX_PROFILES_PER_READ)
                .map(|did| ("actors", did.as_str())),
        )
        .ok()?;
        let client = crate::basis::http::default_client();
        let (status, body) = get_capped_under(&client, url, MAX_PROFILES_BODY_BYTES).await;
        classify_profiles_answer(status, body.as_deref())
    };
    crate::basis::http::run_or(read, None).await
}

/// How many worlds' owners one session keeps the labels of, bounded like
/// `ui::travel::WorldNames`.
pub const MAX_OWNER_LABELS: usize = 64;

/// Where the read of one world owner's labels stands (#1972, #1973).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnerLabelRead {
    /// Asked, not answered yet. `retry` when this is the one second try a
    /// failed read gets.
    Pending { retry: bool },
    /// The labels, as read - or, for a world a guest was admitted into, the
    /// admission's own answer that the owner is open ([`OwnerLabels::admit`]).
    Read(Vec<ProfileLabel>),
    /// The read could not be answered. `retried` once the second try has
    /// failed too: then no more are made this session.
    Failed { retried: bool },
}

/// The profile labels of the worlds' owners this session has needed them
/// for (#1972), keyed by the world's DID: the photo card names an owner only
/// when these say they have not opted out ([`hidden_from_guests`]). Read on
/// demand when photo mode opens in a world, or seeded by a guest's admission
/// into it, which has just read them ([`Self::admit`]). Domain-owned, so the
/// door (`ui::login`) and portal travel (`player::portal`) can seed it
/// without importing the photo card. Reset at logout.
#[derive(Resource, Default, Debug)]
pub struct OwnerLabels {
    reads: std::collections::HashMap<String, OwnerLabelRead>,
}

impl OwnerLabels {
    /// Where the read for `did`'s owner stands; `None` when never asked.
    pub fn read(&self, did: &str) -> Option<&OwnerLabelRead> {
        self.reads.get(did)
    }

    /// The labels read for `did`'s owner, or `None` - unread, failed or
    /// still running, which the caption counts as opted out.
    pub fn labels(&self, did: &str) -> Option<&[ProfileLabel]> {
        match self.reads.get(did) {
            Some(OwnerLabelRead::Read(labels)) => Some(labels),
            _ => None,
        }
    }

    /// Whether the read for `did` is still running.
    pub fn pending(&self, did: &str) -> bool {
        matches!(self.reads.get(did), Some(OwnerLabelRead::Pending { .. }))
    }

    /// A guest was just admitted into `did`'s world (#1969): the opt-out
    /// check read the owner's labels and found them open, so a photo there
    /// asks no second time (#1973 L3). Within the bound. The admission's
    /// answer always goes in, over any earlier read, pending, settled or
    /// failed: it is the freshest word on the owner's labels there is.
    pub fn admit(&mut self, did: &str) {
        if self.reads.len() >= MAX_OWNER_LABELS && !self.reads.contains_key(did) {
            return;
        }
        self.reads
            .insert(did.to_owned(), OwnerLabelRead::Read(Vec::new()));
    }

    /// Whether a read for `did` should start now, and if so marks it
    /// pending: never asked (within the bound), or failed once and this is
    /// a fresh entry into the viewfinder (`entering`), which earns the one
    /// retry. Returns whether the start is the retry, or `None` for no
    /// start.
    pub fn begin(&mut self, did: &str, entering: bool) -> Option<bool> {
        let retry = match self.reads.get(did) {
            None if self.reads.len() < MAX_OWNER_LABELS => false,
            Some(OwnerLabelRead::Failed { retried: false }) if entering => true,
            _ => return None,
        };
        self.reads
            .insert(did.to_owned(), OwnerLabelRead::Pending { retry });
        Some(retry)
    }

    /// A read for `did` settled: `Some` labels, or `None` for a failure.
    pub fn settle(&mut self, did: &str, labels: Option<Vec<ProfileLabel>>) {
        let retried = matches!(
            self.reads.get(did),
            Some(OwnerLabelRead::Pending { retry: true })
        );
        let read = match labels {
            Some(labels) => OwnerLabelRead::Read(labels),
            None => OwnerLabelRead::Failed { retried },
        };
        self.reads.insert(did.to_owned(), read);
    }
}

/// Seed [`OwnerLabels`] with a guest's admission into `did`'s world
/// (#1973 L3), from wherever the admission landed - the door's poll or
/// portal travel's - without either holding the resource: a queued write,
/// applied with the frame's other commands.
pub fn seed_admitted_owner(commands: &mut Commands, did: &str) {
    let did = did.to_owned();
    commands.queue(move |world: &mut World| {
        world.get_resource_or_init::<OwnerLabels>().admit(&did);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A guest's sign-in remembers the spot a landmark link would name**
    /// (#1971). The pose is the person's translation and heading, as
    /// [`landmark_pose`](crate::boot_params::landmark_pose) reads them, and a
    /// guest with no body yet is remembered by world alone.
    #[test]
    fn a_guests_sign_in_takes_the_landmark_pose() {
        let tf = Transform::from_xyz(12.5, 3.25, -40.0)
            .with_rotation(Quat::from_rotation_y(135f32.to_radians()));
        let s = GuestSignIn::at("did:plc:world", Some(&tf));
        assert_eq!(s.room_did, "did:plc:world");
        assert_eq!(
            s.pos,
            Some(crate::boot_params::TargetPos {
                x: 12.5,
                y: Some(3.25),
                z: -40.0,
            })
        );
        let (link_pos, link_yaw) = crate::boot_params::landmark_pose(&tf);
        assert_eq!(s.yaw_deg, Some(link_yaw));
        assert_eq!(link_pos, tf.translation);
        assert!((link_yaw - 135.0).abs() < 1e-3, "yaw {link_yaw}");

        let bodiless = GuestSignIn::at("did:plc:world", None);
        assert_eq!(
            bodiless,
            GuestSignIn {
                room_did: "did:plc:world".into(),
                pos: None,
                yaw_deg: None,
                own_land: false,
                best_times: crate::play::best::BestTimes::default(),
                journal: crate::journal::Journal::default(),
            }
        );
    }

    /// **The opt-out read fails closed** (#1969, the main session's decision
    /// within owner decision 2). Only a readable profile or a definite "not
    /// found" lets the visit go on to admission; a deactivated or suspended
    /// account is refused by name, and every answer that says nothing - no
    /// answer, a server error, a rate limit, an unreadable body, another
    /// refusal - refuses with the try-again sentence, so an owner who opted
    /// out is never shown because a check failed.
    #[test]
    fn the_profile_answer_admits_only_what_it_can_read() {
        let label = |val: &str, neg: Option<bool>| ProfileLabel {
            val: val.into(),
            neg,
        };
        let opted = br#"{"did":"did:plc:a","handle":"a.test","labels":[{"src":"did:plc:a","uri":"at://did:plc:a/app.bsky.actor.profile/self","val":"!no-unauthenticated","cts":"2026-01-01T00:00:00Z"}]}"#;
        let negated = br#"{"did":"did:plc:a","labels":[{"val":"!no-unauthenticated","neg":true}]}"#;
        type Want = Result<AppViewProfile, GuestRefusal>;
        let labels = |list: Vec<ProfileLabel>| Ok(AppViewProfile::Labels(list));
        type Row<'a> = (Option<u16>, Option<&'a [u8]>, Want);
        let table: &[Row] = &[
            // A readable profile: its labels, or none.
            (
                Some(200),
                Some(opted),
                labels(vec![label(NO_UNAUTHENTICATED, None)]),
            ),
            (
                Some(200),
                Some(negated),
                labels(vec![label(NO_UNAUTHENTICATED, Some(true))]),
            ),
            (Some(200), Some(br#"{"did":"did:plc:a"}"#), labels(Vec::new())),
            (Some(200), Some(br#"{"labels":[]}"#), labels(Vec::new())),
            // Only the exact "no such profile" answer sends the check on to
            // the owner's PDS (L2): status 400, InvalidRequest, that message.
            (
                Some(400),
                Some(br#"{"error":"InvalidRequest","message":"Profile not found"}"#),
                Ok(AppViewProfile::NotFound),
            ),
            (
                Some(404),
                Some(br#"{"error":"InvalidRequest","message":"Profile not found"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(404),
                Some(br#"{"message":"Profile not found"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(400),
                Some(br#"{"message":"Profile not found"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(400),
                Some(br#"{"error":"NotFound","message":"Profile not found"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            // The account is gone from view: refused by name.
            (
                Some(400),
                Some(br#"{"error":"AccountDeactivated","message":"Account is deactivated"}"#),
                Err(GuestRefusal::Deactivated),
            ),
            (
                Some(400),
                Some(br#"{"error":"AccountTakedown","message":"Account has been suspended"}"#),
                Err(GuestRefusal::Suspended),
            ),
            // Everything that says nothing fails closed.
            (None, None, Err(GuestRefusal::Unchecked)),
            (Some(200), None, Err(GuestRefusal::Unchecked)),
            (Some(200), Some(b"<html>"), Err(GuestRefusal::Unchecked)),
            (
                Some(200),
                Some(br#"{"labels":"nope"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(500),
                Some(br#"{"error":"InternalServerError"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (Some(502), Some(b"Bad Gateway"), Err(GuestRefusal::Unchecked)),
            (
                Some(503),
                Some(br#"{"message":"Profile not found"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(429),
                Some(br#"{"error":"RateLimitExceeded","message":"Rate Limit Exceeded"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(400),
                Some(br#"{"error":"InvalidRequest","message":"Error: actor must be a valid did or a handle"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (Some(400), None, Err(GuestRefusal::Unchecked)),
            (Some(400), Some(b"not json"), Err(GuestRefusal::Unchecked)),
            (Some(301), Some(b""), Err(GuestRefusal::Unchecked)),
        ];
        for (status, body, want) in table {
            assert_eq!(
                &classify_profile_answer(*status, *body),
                want,
                "status {status:?} body {:?}",
                body.map(String::from_utf8_lossy)
            );
        }
    }

    /// Every refusal has its own sentence for the sign-in card, shown as
    /// given: none may carry a needle `friendly_login_error` would swap for
    /// a sign-in sentence or a field `error_field` would focus, none may
    /// speak the wire's words, and none may say "timed out after", which
    /// would offer a web tab's saved session a Retry beside it.
    #[test]
    fn each_refusal_says_its_own_sentence_in_the_cards_words() {
        let all = [
            GuestRefusal::OptedOut,
            GuestRefusal::Unchecked,
            GuestRefusal::Deactivated,
            GuestRefusal::Suspended,
        ];
        let mut said: Vec<&str> = all.iter().map(|r| r.sentence()).collect();
        for sentence in &said {
            assert_eq!(
                crate::ui::login::friendly_login_error(sentence),
                (sentence.to_string(), None),
                "rewritten on the card: {sentence}"
            );
            assert_eq!(
                crate::ui::login::error_field(sentence),
                crate::ui::login::ErrorField::None,
                "{sentence}"
            );
            for word in [
                "PDS",
                "record",
                "room",
                "fetch",
                "DID",
                "label",
                "logged",
                "timed out after",
            ] {
                assert!(!sentence.contains(word), "says {word}: {sentence}");
            }
            assert!(sentence.contains("world"), "{sentence}");
        }
        said.sort_unstable();
        said.dedup();
        assert_eq!(said.len(), all.len(), "two refusals share a sentence");
    }

    /// **The owner's PDS answers only in its own words** (#1969). Asked when
    /// the AppView has no profile: a record's self-labels are read, a record
    /// without labels or no record at all (`RecordNotFound`) carries none,
    /// and every other shape or answer fails closed.
    #[test]
    fn the_pds_profile_answer_reads_self_labels_and_fails_closed_otherwise() {
        let opted = br#"{"uri":"at://did:plc:a/app.bsky.actor.profile/self","value":{"$type":"app.bsky.actor.profile","displayName":"A","labels":{"$type":"com.atproto.label.defs#selfLabels","values":[{"val":"!no-unauthenticated"}]}}}"#;
        let opted_label = vec![ProfileLabel {
            val: NO_UNAUTHENTICATED.into(),
            neg: None,
        }];
        type Want = Result<Vec<ProfileLabel>, GuestRefusal>;
        type Row<'a> = (Option<u16>, Option<&'a [u8]>, Want);
        let table: &[Row] = &[
            (Some(200), Some(opted), Ok(opted_label)),
            (
                Some(200),
                Some(br#"{"value":{"displayName":"A"}}"#),
                Ok(Vec::new()),
            ),
            (
                Some(200),
                Some(br#"{"value":{"labels":{"$type":"com.atproto.label.defs#selfLabels","values":[]}}}"#),
                Ok(Vec::new()),
            ),
            (
                Some(400),
                Some(br#"{"error":"RecordNotFound","message":"Could not locate record"}"#),
                Ok(Vec::new()),
            ),
            // Any other shape of `labels` fails closed.
            (
                Some(200),
                Some(br#"{"value":{"labels":[{"val":"!no-unauthenticated"}]}}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(200),
                Some(br#"{"value":{"labels":{"values":[{"val":"!no-unauthenticated"}]}}}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(200),
                Some(br#"{"value":{"labels":{"$type":"com.example#other","values":[]}}}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(200),
                Some(br#"{"value":{"labels":{"$type":"com.atproto.label.defs#selfLabels","values":[{"value":"x"}]}}}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(200),
                Some(br#"{"value":{"labels":null}}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (Some(200), Some(br#"{"uri":"x"}"#), Err(GuestRefusal::Unchecked)),
            (Some(200), Some(b"<html>"), Err(GuestRefusal::Unchecked)),
            // Every other answer fails closed.
            (None, None, Err(GuestRefusal::Unchecked)),
            (Some(200), None, Err(GuestRefusal::Unchecked)),
            (
                Some(404),
                Some(br#"{"error":"RecordNotFound"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(400),
                Some(br#"{"error":"InvalidRequest","message":"RecordNotFound"}"#),
                Err(GuestRefusal::Unchecked),
            ),
            (
                Some(500),
                Some(br#"{"error":"InternalServerError"}"#),
                Err(GuestRefusal::Unchecked),
            ),
        ];
        for (status, body, want) in table {
            assert_eq!(
                &classify_pds_profile_answer(*status, *body),
                want,
                "status {status:?} body {:?}",
                body.map(String::from_utf8_lossy)
            );
        }
    }

    /// **The opt-out check reads the labels, falls back to the owner's PDS
    /// only on "Profile not found", and lets [`admission`] decide** (#1969).
    /// Over fakes, each case says which fetchers ran: the PDS is never asked
    /// when the AppView answered, and a refusal from either is final.
    #[test]
    fn the_opt_out_check_reads_the_labels_then_admission_decides() {
        use std::cell::Cell;
        let opted = || {
            vec![ProfileLabel {
                val: NO_UNAUTHENTICATED.into(),
                neg: None,
            }]
        };
        let negated = || {
            vec![ProfileLabel {
                val: NO_UNAUTHENTICATED.into(),
                neg: Some(true),
            }]
        };
        type AppViewAnswer = Result<AppViewProfile, GuestRefusal>;
        type PdsAnswer = Result<Vec<ProfileLabel>, GuestRefusal>;
        type Case = (
            &'static str,
            AppViewAnswer,
            Option<PdsAnswer>,
            Result<(), GuestRefusal>,
        );
        let cases: Vec<Case> = vec![
            (
                "opted out",
                Ok(AppViewProfile::Labels(opted())),
                None,
                Err(GuestRefusal::OptedOut),
            ),
            (
                "negated",
                Ok(AppViewProfile::Labels(negated())),
                None,
                Ok(()),
            ),
            (
                "no labels",
                Ok(AppViewProfile::Labels(Vec::new())),
                None,
                Ok(()),
            ),
            (
                "unchecked",
                Err(GuestRefusal::Unchecked),
                None,
                Err(GuestRefusal::Unchecked),
            ),
            (
                "not found, then the PDS profile carries the label",
                Ok(AppViewProfile::NotFound),
                Some(Ok(opted())),
                Err(GuestRefusal::OptedOut),
            ),
            (
                "not found, then RecordNotFound",
                Ok(AppViewProfile::NotFound),
                Some(Ok(Vec::new())),
                Ok(()),
            ),
            (
                "not found, then the PDS cannot answer",
                Ok(AppViewProfile::NotFound),
                Some(Err(GuestRefusal::Unchecked)),
                Err(GuestRefusal::Unchecked),
            ),
        ];
        for (case, appview_answer, pds_answer, want) in cases {
            let appview_asked = Cell::new(None::<String>);
            let pds_asked = Cell::new(None::<String>);
            let pds_reply = pds_answer.clone().unwrap_or(Ok(Vec::new()));
            let got = futures_lite::future::block_on(opt_out_check(
                "did:plc:owner".into(),
                |did| {
                    appview_asked.set(Some(did));
                    async { appview_answer }
                },
                |did| {
                    pds_asked.set(Some(did));
                    async { pds_reply }
                },
            ));
            assert_eq!(got, want, "{case}");
            assert_eq!(
                appview_asked.take().as_deref(),
                Some("did:plc:owner"),
                "{case}"
            );
            assert_eq!(
                pds_asked.take().is_some(),
                pds_answer.is_some(),
                "{case}: the PDS was asked when it should not be, or not when it should"
            );
        }
    }

    /// **The photo card's label read follows the same chain and fails
    /// closed** (#1972): the AppView's labels as they are, the owner's PDS
    /// record only on "Profile not found", and `None` for any read that did
    /// not answer - which [`hidden_from_guests`] counts as opted out, so an
    /// owner whose labels could not be read is never named on a photo.
    #[test]
    fn the_photo_label_read_falls_back_once_and_fails_closed() {
        let opted = || {
            vec![ProfileLabel {
                val: NO_UNAUTHENTICATED.into(),
                neg: None,
            }]
        };
        type Case = (
            &'static str,
            Result<AppViewProfile, GuestRefusal>,
            Result<Vec<ProfileLabel>, GuestRefusal>,
            Option<Vec<ProfileLabel>>,
            bool,
        );
        let cases: Vec<Case> = vec![
            (
                "the AppView's labels",
                Ok(AppViewProfile::Labels(opted())),
                Ok(Vec::new()),
                Some(opted()),
                true,
            ),
            (
                "no labels",
                Ok(AppViewProfile::Labels(Vec::new())),
                Ok(opted()),
                Some(Vec::new()),
                false,
            ),
            (
                "the AppView could not answer",
                Err(GuestRefusal::Unchecked),
                Ok(Vec::new()),
                None,
                true,
            ),
            (
                "a suspended account",
                Err(GuestRefusal::Suspended),
                Ok(Vec::new()),
                None,
                true,
            ),
            (
                "not found, then the PDS record's own label",
                Ok(AppViewProfile::NotFound),
                Ok(opted()),
                Some(opted()),
                true,
            ),
            (
                "not found, then no label",
                Ok(AppViewProfile::NotFound),
                Ok(Vec::new()),
                Some(Vec::new()),
                false,
            ),
            (
                "not found, then the PDS could not answer",
                Ok(AppViewProfile::NotFound),
                Err(GuestRefusal::Unchecked),
                None,
                true,
            ),
        ];
        for (case, appview, pds, want, hidden) in cases {
            let got = futures_lite::future::block_on(read_profile_labels(
                "did:plc:owner".into(),
                |_| async { appview },
                |_| async { pds },
            ));
            assert_eq!(got, want, "{case}");
            assert_eq!(hidden_from_guests(got.as_deref()), hidden, "{case}");
        }
    }

    /// **A guest's external media follows the visit, never the saved
    /// setting** (#1967). The setting defaults to on, so a guest who read it
    /// would fetch from hosts the world's owner chose from the first frame
    /// of every visit; a signed-in viewer keeps reading it exactly as
    /// before.
    #[test]
    fn external_media_follows_the_visit_for_a_guest_and_the_setting_otherwise() {
        let setting = |on: bool| LocalSettings {
            load_external_assets: on,
            ..LocalSettings::default()
        };
        let visit = |on: bool| GuestVisit {
            external_media: on,
            ..GuestVisit::new(guest_did(3))
        };
        for (settings, guest, want) in [
            (setting(true), None, true),
            (setting(false), None, false),
            (setting(true), Some(visit(false)), false),
            (setting(false), Some(visit(false)), false),
            (setting(false), Some(visit(true)), true),
            (setting(true), Some(visit(true)), true),
        ] {
            assert_eq!(
                effective_external(&settings, guest.as_ref()),
                want,
                "setting {} visit {:?}",
                settings.load_external_assets,
                guest.as_ref().map(|g| g.external_media)
            );
        }
        // The premise the table leans on: the setting starts on, a visit off.
        assert!(LocalSettings::default().load_external_assets);
        assert!(!effective_external(
            &LocalSettings::default(),
            Some(&GuestVisit::new(guest_did(4)))
        ));
    }

    /// Each failure has its own sentence, and nothing else refuses: no saved
    /// world opens the generated default for a guest as for anyone (owner
    /// decision 1). The sentences are shown on the sign-in card as given, so
    /// none may carry a needle `friendly_login_error` would swap for a
    /// sign-in sentence, and none may speak the wire's words.
    #[test]
    fn only_a_failed_fetch_turns_a_guest_away_and_each_says_which() {
        let failures = [
            FetchStatus::Exhausted,
            FetchStatus::DecodeError,
            FetchStatus::NoSuchIdentity,
        ];
        let mut said = Vec::new();
        for status in failures {
            let sentence = refused_world(status).unwrap_or_else(|| panic!("{status:?}"));
            assert_eq!(
                crate::ui::login::friendly_login_error(sentence),
                (sentence.to_string(), None),
                "{status:?} is rewritten on the card"
            );
            for word in ["PDS", "record", "room", "fetch", "decode", "DID"] {
                assert!(
                    !sentence.contains(word),
                    "{status:?} says {word}: {sentence}"
                );
            }
            assert!(sentence.contains("world"), "{sentence}");
            said.push(sentence);
        }
        said.sort_unstable();
        said.dedup();
        assert_eq!(said.len(), failures.len(), "two failures share a sentence");
        for status in [
            FetchStatus::Ok,
            FetchStatus::NotFound,
            FetchStatus::NotBuiltYet,
            FetchStatus::TransientError,
            FetchStatus::BestEffortFallback,
        ] {
            assert_eq!(refused_world(status), None, "{status:?}");
        }
    }

    /// Lines of `source`'s production half that take the session as a bare
    /// `Res` or `ResMut`, or read it with `World::resource`/`resource_mut`
    /// (#1967), and how many take it behind `Option`.
    ///
    /// A system whose `Res<AtprotoSession>` is missing fails parameter
    /// validation - a panic in every debug-assertion build (#1738) - and a
    /// guest holds no session at all, so that shape is a crash on the first
    /// frame a guest reaches it; `World::resource` panics the same way.
    /// Comments, literals and test modules are blanked by the shared lexer
    /// (`fonts::glyph_coverage_tests::non_test_source` and `code_only`);
    /// whitespace is dropped, so a parameter split over lines reads as one.
    fn session_params(source: &str) -> (Vec<usize>, usize) {
        use crate::ui::fonts::glyph_coverage_tests::{code_only, non_test_source};
        let code = code_only(&non_test_source(source));
        let mut flat = String::new();
        let mut line_of = Vec::new();
        for (n, line) in code.lines().enumerate() {
            for c in line.chars().filter(|c| !c.is_whitespace()) {
                flat.push(c);
                line_of.push(n + 1);
            }
        }
        let mut bare = Vec::new();
        let mut optional = 0;
        for wrapper in ["Res<", "ResMut<"] {
            for (at, _) in flat.match_indices(wrapper) {
                // `MyRes<`, `GuestRes<`: another name.
                if flat[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
                {
                    continue;
                }
                let mut args = &flat[at + wrapper.len()..];
                if let Some(rest) = args.strip_prefix('\'') {
                    let Some(comma) = rest.find(',') else {
                        continue;
                    };
                    args = &rest[comma + 1..];
                }
                let Some(close) = args.find(['>', ',']) else {
                    continue;
                };
                let path = &args[..close];
                if path != "AtprotoSession" && !path.ends_with("::AtprotoSession") {
                    continue;
                }
                if flat[..at].ends_with("Option<") {
                    optional += 1;
                } else {
                    bare.push(line_of[flat[..at].chars().count()]);
                }
            }
        }
        // The exclusive-system and command-closure shape. The leading `.`
        // keeps `get_resource`, `contains_resource` and `remove_resource`
        // out: none of them panics on a missing session.
        for call in [".resource::<", ".resource_mut::<"] {
            for (at, _) in flat.match_indices(call) {
                let args = &flat[at + call.len()..];
                let Some(close) = args.find('>') else {
                    continue;
                };
                let path = &args[..close];
                if path == "AtprotoSession" || path.ends_with("::AtprotoSession") {
                    bare.push(line_of[flat[..at].chars().count()]);
                }
            }
        }
        bare.sort_unstable();
        (bare, optional)
    }

    /// The matcher on the shapes it must see and the ones it must not, so the
    /// scan below cannot pass by seeing nothing.
    #[test]
    fn the_session_param_matcher_tells_bare_from_optional() {
        let bare = "fn a(session: Res<AtprotoSession>) {}\n\
                    fn b(s: Res<'w, AtprotoSession>) {}\n\
                    fn c(s: ResMut<bevy_symbios_multiuser::auth::AtprotoSession>) {}\n\
                    fn d(\n    s: Res<\n        'w,\n        AtprotoSession,\n    >,\n) {}\n\
                    fn e(app: &App) -> String { app.world().resource::<AtprotoSession>().did.clone() }\n\
                    fn f(w: &mut World) { w.resource_mut::<bevy_symbios_multiuser::auth::AtprotoSession>(); }\n";
        assert_eq!(session_params(bare), (vec![1, 2, 3, 5, 10, 11], 0));
        let fine = "fn a(s: Option<Res<AtprotoSession>>) {}\n\
                    fn b(s: Option<Res<'w, bevy_symbios_multiuser::auth::AtprotoSession>>) {}\n\
                    fn c(s: Option<\n    ResMut<AtprotoSession>,\n>) {}\n\
                    // fn d(s: Res<AtprotoSession>) {}\n\
                    fn e() { let _ = \"Res<AtprotoSession>\"; }\n\
                    fn f(s: Res<AtprotoSessionCache>, t: MyRes<AtprotoSession>) {}\n\
                    fn g(s: Res<OauthRefreshCtx>) {}\n\
                    fn h(w: &World) { w.get_resource::<AtprotoSession>(); w.contains_resource::<AtprotoSession>(); }\n\
                    fn i(mut c: Commands) { c.remove_resource::<AtprotoSession>(); }\n";
        assert_eq!(session_params(fine), (Vec::new(), 3));
        let tested = "fn a(s: Option<Res<AtprotoSession>>) {}\n\
                      #[cfg(test)]\nmod tests {\n    fn t(s: Res<AtprotoSession>) {}\n}\n";
        assert_eq!(session_params(tested), (Vec::new(), 1));
    }

    /// **No production system takes the session unconditionally** (#1967).
    /// A guest holds none, so a bare `Res<AtprotoSession>` anywhere outside
    /// the tests fails parameter validation on the first frame it runs for a
    /// guest - a panic in the dev loop, the agent's daemon and the suite
    /// (#1738). The floor on the `Option` count keeps the walk honest: a
    /// lexer that desynced, or a walk that read nothing, would report no
    /// bare site either.
    #[test]
    fn no_production_system_takes_the_session_unconditionally() {
        use crate::ui::fonts::glyph_coverage_tests::rust_sources_under;
        // Sanctioned bare reads, by file and count, so a second one or a
        // stale entry both fail. The render tool's avatar editor builds its
        // App around the stand-in session it has just inserted, and no guest
        // ever runs the render tool.
        const SANCTIONED: &[(&str, usize)] = &[("crates/render/src/editor.rs", 1)];
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut offenders = Vec::new();
        let mut optional = 0;
        for path in rust_sources_under("src") {
            let source = std::fs::read_to_string(&path).expect("source is readable");
            let (bare, seen) = session_params(&source);
            optional += seen;
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let allowed = SANCTIONED
                .iter()
                .find(|(file, _)| *file == rel)
                .map_or(0, |(_, count)| *count);
            if bare.len() != allowed {
                offenders.push(format!("{rel}:{bare:?} (sanctioned: {allowed})"));
            }
        }
        assert!(
            offenders.is_empty(),
            "a system takes the session as a bare Res, and a guest has none: {offenders:?}"
        );
        assert!(
            optional >= 40,
            "only {optional} optional session params seen: the scan is not reading the tree"
        );
    }

    /// The account wins, the visit stands in for it, and with neither there
    /// is nobody to seed from. The session is the shared signed-in fixture
    /// (`ui::room::placement_focus_tests::session`).
    #[test]
    fn the_local_seed_is_the_account_then_the_visit_then_nobody() {
        let guest = GuestVisit::new(guest_did(7));
        assert_eq!(
            local_seed_did(None, Some(&guest)),
            Some("did:guest:0000000000000007")
        );
        assert_eq!(local_seed_did(None, None), None);
        let session = crate::ui::room::placement_focus_tests::session("did:plc:alice");
        assert_eq!(
            local_seed_did(Some(&session), Some(&guest)),
            Some("did:plc:alice")
        );
        assert_eq!(local_seed_did(Some(&session), None), Some("did:plc:alice"));
    }

    /// A visit starts with pictures and sounds from other websites off.
    #[test]
    fn a_visit_starts_with_external_media_off() {
        assert!(!GuestVisit::new(guest_did(1)).external_media);
    }
}

#[cfg(test)]
mod kept_sign_in_tests {
    //! A guest's sign-in spot kept in the tab (#1979) and the door's batched
    //! profile read (#1984), over a map standing in for `sessionStorage` and
    //! canned answers.
    use super::*;
    use crate::oauth::KeyValue;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Tab(RefCell<HashMap<String, String>>);

    impl KeyValue for Tab {
        fn get(&self, key: &str) -> Option<String> {
            self.0.borrow().get(key).cloned()
        }
        fn set(&self, key: &str, value: &str) {
            self.0.borrow_mut().insert(key.into(), value.into());
        }
        fn remove(&self, key: &str) {
            self.0.borrow_mut().remove(key);
        }
    }

    fn spot() -> GuestSignIn {
        GuestSignIn {
            room_did: "did:plc:host".into(),
            pos: Some(crate::boot_params::TargetPos {
                x: 1.5,
                y: Some(-2.0),
                z: 3.25,
            }),
            yaw_deg: Some(270.0),
            own_land: false,
            best_times: crate::play::best::BestTimes::default(),
            journal: crate::journal::Journal::default(),
        }
    }

    /// **The tab's copy carries the visit's bests and journal** (#1994, #2175), so a sign-in
    /// that reloads the page - the OAuth round trip on the web - still hands
    /// them to the account. A visit that set none writes no key at all, and
    /// a copy kept before the field reads with none.
    #[test]
    fn a_kept_spot_carries_the_visits_bests() {
        use crate::play::best::{BestTimes, Board};
        let saved = 1_700_000_000_000_i64;
        let tab = Tab::default();
        let mut with_bests = spot();
        with_bests
            .best_times
            .record(Board::Course, "did:plc:host", "Dune Loop", 83_412);
        with_bests
            .best_times
            .record(Board::Hunt, "did:plc:host", "Gold", 45_200);
        with_bests.journal.arrive("did:plc:host", "2027-01-02");
        write_sign_in_spot(&tab, &with_bests, saved);
        assert_eq!(read_sign_in_spot(&tab, saved + 1), Some(with_bests));

        write_sign_in_spot(&tab, &spot(), saved);
        let raw = tab.get(GUEST_SIGN_IN_KEY).expect("kept");
        assert!(
            !raw.contains("best_times") && !raw.contains("journal"),
            "{raw}"
        );
        assert_eq!(read_sign_in_spot(&tab, saved + 1), Some(spot()));
        assert_eq!(spot().best_times, BestTimes::default());
    }

    /// **A kept spot is read back within its expiry, and only then**
    /// (#1979): the world and pose come back whole up to
    /// [`SIGN_IN_SPOT_TTL_MS`] after the press, and through a clock that
    /// stepped back by up to [`SIGN_IN_SPOT_CLOCK_SKEW_MS`]; past the expiry -
    /// an old copy of the tab - or stamped further in the future, or stamped
    /// so far off that its age does not fit an `i64`, it does not apply and is
    /// removed, so no later load reads it either.
    #[test]
    fn a_kept_spot_is_read_back_within_its_expiry_and_ignored_after_it() {
        let saved = 1_700_000_000_000_i64;
        let tab = Tab::default();
        write_sign_in_spot(&tab, &spot(), saved);
        assert_eq!(read_sign_in_spot(&tab, saved), Some(spot()));
        assert_eq!(read_sign_in_spot(&tab, saved + 5 * 60 * 1000), Some(spot()));
        assert_eq!(
            read_sign_in_spot(&tab, saved + SIGN_IN_SPOT_TTL_MS),
            Some(spot()),
            "still read, and left in place, within the expiry"
        );
        assert_eq!(
            read_sign_in_spot(&tab, saved + SIGN_IN_SPOT_TTL_MS + 1),
            None
        );
        assert_eq!(
            tab.get(GUEST_SIGN_IN_KEY),
            None,
            "an expired spot is removed"
        );

        write_sign_in_spot(&tab, &spot(), saved);
        assert_eq!(
            read_sign_in_spot(&tab, saved - SIGN_IN_SPOT_CLOCK_SKEW_MS),
            Some(spot()),
            "a clock that stepped back by a minute keeps the spot"
        );
        assert_eq!(
            read_sign_in_spot(&tab, saved - SIGN_IN_SPOT_CLOCK_SKEW_MS - 1),
            None,
            "stamped further in the future"
        );
        assert_eq!(tab.get(GUEST_SIGN_IN_KEY), None);

        write_sign_in_spot(&tab, &spot(), i64::MIN);
        assert_eq!(
            read_sign_in_spot(&tab, saved),
            None,
            "an age that does not fit is no age, and no panic"
        );
        assert_eq!(tab.get(GUEST_SIGN_IN_KEY), None);

        let bodiless = GuestSignIn::at("did:plc:host", None);
        write_sign_in_spot(&tab, &bodiless, saved);
        assert_eq!(read_sign_in_spot(&tab, saved + 1), Some(bodiless));
    }

    /// A kept spot that does not read, or names no world, is removed rather
    /// than applied; removing one leaves nothing behind.
    #[test]
    fn an_unreadable_kept_spot_is_removed() {
        let tab = Tab::default();
        for junk in [
            "",
            "{",
            "{\"room_did\":\"did:plc:x\"}",
            "{\"room_did\":\" \",\"pos\":null,\"yaw_deg\":null,\"saved_at_ms\":0}",
        ] {
            tab.set(GUEST_SIGN_IN_KEY, junk);
            assert_eq!(read_sign_in_spot(&tab, 1), None, "{junk:?}");
            assert_eq!(tab.get(GUEST_SIGN_IN_KEY), None, "{junk:?}");
        }
        write_sign_in_spot(&tab, &spot(), 0);
        remove_sign_in_spot(&tab);
        assert_eq!(read_sign_in_spot(&tab, 1), None);
    }

    /// **The batched profile answer is read profile by profile** (#1984):
    /// each listed account with its handle and labels; a profile that does
    /// not read is left out while the rest count; odd labels read as `None`
    /// (opted out); and anything but a successful profile list - no answer,
    /// an error status, a body that is not one - is no answer.
    #[test]
    fn the_batched_profile_answer_is_read_profile_by_profile() {
        let body = br#"{"profiles":[
            {"did":"did:plc:a","handle":"a-ai.bsky.social","labels":[]},
            {"did":"did:plc:b","handle":"b-ai.bsky.social",
             "labels":[{"val":"!no-unauthenticated","src":"did:plc:b"}]},
            {"did":"did:plc:c","handle":"handle.invalid"},
            {"did":"did:plc:d","handle":"d-ai.bsky.social","labels":"odd"},
            {"handle":"no-did.bsky.social"}
        ]}"#;
        let read = classify_profiles_answer(Some(200), Some(body)).expect("an answer");
        assert_eq!(read.len(), 4, "the profile with no DID is left out");
        assert_eq!(read[0].labels.as_deref(), Some(&[][..]));
        assert!(hidden_from_guests(read[1].labels.as_deref()));
        assert_eq!(read[2].handle, "handle.invalid");
        assert_eq!(
            read[2].labels.as_deref(),
            Some(&[][..]),
            "no labels key, none"
        );
        assert_eq!(read[3].labels, None, "labels that do not read");
        assert!(hidden_from_guests(read[3].labels.as_deref()));

        assert_eq!(classify_profiles_answer(None, None), None);
        assert_eq!(classify_profiles_answer(Some(200), None), None);
        assert_eq!(classify_profiles_answer(Some(500), Some(body)), None);
        assert_eq!(
            classify_profiles_answer(Some(400), Some(br#"{"error":"InvalidRequest"}"#)),
            None
        );
        assert_eq!(classify_profiles_answer(Some(200), Some(b"not json")), None);
        assert_eq!(classify_profiles_answer(Some(200), Some(b"{}")), None);
    }
}
