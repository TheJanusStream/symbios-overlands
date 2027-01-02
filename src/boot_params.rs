//! Boot-time parameters supplied via WASM URL query string or native CLI.
//!
//! Picks up an optional destination, target spawn position, target spawn
//! yaw, and PDS/relay overrides at app startup, plus native `--guest`. The
//! login UI pre-fills its form from this resource; what it then does is
//! [`entry_plan`]'s decision, one [`EntryPlan`]:
//!
//! - [`EntryPlan::Idle`] - the ordinary form: no destination, or a web tab
//!   with a saved session to resume or to offer. A resume applies the
//!   destination itself; an offer's "Continue as" does.
//! - [`EntryPlan::Confirm`] - the card names the destination and waits for a
//!   click, to sign in or to visit without signing in. Every link that names
//!   a destination gets this, on a tab with no saved session (#1227): a
//!   `?did=` was written by somebody else, so a URL never submits itself. So
//!   does a shell `--did` beside a `--pds` / `--relay` override (#1227
//!   f294), or once the boot destination has been used (#1230 f19): this
//!   process has carried somebody into a world on it ([`BootEntrySpent`],
//!   never cleared), or this visit to the form has already pressed for it
//!   ([`LoginUiLatch::autosubmitted`](crate::ui::login::LoginUiLatch::autosubmitted)).
//! - [`EntryPlan::Auto`] - sign in without asking: an unspent shell `--did`
//!   with no override, typed by the person at this machine.
//! - [`EntryPlan::AutoGuest`] - the same with `--guest`: visit the `--did`
//!   world without signing in (#1969). A URL has no such key.
//!
//! A guest signing in from a visit (#1971) keeps the card at `Idle`
//! whatever these params say ([`card_plan`](crate::ui::login::entry::card_plan)).
//! See [`build_landmark_link`] for the inverse used by the Copy Landmark
//! Link button, and [`landmark_pose`], the pose both that link and a guest's
//! sign-in take from the body.
//!
//! On WASM, [`detect`] reads `window.location.search`, parses our params,
//! and scrubs them from the URL bar (preserving `?code=&state=` when an
//! OAuth callback is concurrently in flight) so they do not stray into the
//! URL we ship to the authorization server. A copy is stashed in the tab's
//! `sessionStorage` and read back by a load whose URL carries none of ours
//! ([`boot_from_query`]) - the OAuth return leg, or a reload - so a denied
//! sign-in still knows where the link pointed. The tab's first arrival in a
//! world spends the stash and takes any of our params left in the address
//! bar ([`spend_boot_link`], #1981): from then on a reload replays nothing,
//! so a signed-in reload resumes where the person is and a guest's reload
//! opens the plain form. On native it parses `argv` via clap.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Public origin where the WASM build is served. Used as the base URL for
/// landmark links emitted on either target so the link is shareable to
/// anyone with a browser. Mirrors `oauth::WASM_REDIRECT_URI` deliberately -
/// the redirect URI is registered with the authorization server and
/// changes there require a coordinated client-metadata redeploy, so we
/// duplicate the constant here rather than coupling boot params to the
/// OAuth module.
pub const LANDMARK_BASE_URL: &str = "https://thejanusstream.github.io/symbios-overlands";

/// Spawn position. The y component is optional so a hand-typed
/// `pos=x,z` link can mean "drop me here, height from the heightmap"
/// while the round-trip emitted by [`build_landmark_link`] always uses
/// the exact `x,y,z` form.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct TargetPos {
    pub x: f32,
    /// `None` → resolve height from the heightmap at spawn time;
    /// `Some(y)` → this y, raised to what the arriving body needs over the
    /// ground where it is lower (#1978, `player::spawn::spawn_pose`).
    pub y: Option<f32>,
    pub z: f32,
}

/// Where the boot params came from (#1227 f250).
///
/// The distinction is the whole of the fix: a `--did` on the command line
/// was typed by the person sitting at the machine, and submitting it
/// without asking is doing what they said. A `?did=` in a URL was written
/// by somebody else and clicked by a stranger who has not yet been told
/// what this app is or whose world the link points at - and on wasm the
/// submit is a full-page navigation to an OAuth consent screen, so the
/// first thing that stranger sees is a third party asking for account
/// access.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BootSource {
    /// A URL query string: a link somebody else wrote.
    #[default]
    Link,
    /// argv on this machine: a human at a shell.
    Cli,
}

/// Boot-time configuration captured from the URL query string (WASM) or
/// argv (native). All fields are optional; emptiness is the common case.
#[derive(Resource, Clone, Debug, Default)]
pub struct BootParams {
    pub target_did: Option<String>,
    pub target_pos: Option<TargetPos>,
    pub target_yaw_deg: Option<f32>,
    pub pds: Option<String>,
    pub relay: Option<String>,
    /// True when the boot input contained a `did=` (URL) or `--did` (CLI):
    /// a destination was supplied, so the login form has something to say
    /// about where this session is going. `pds=` / `relay=` alone are
    /// config without a destination and set nothing here.
    ///
    /// This is no longer "submit the form for me" - see [`entry_plan`],
    /// which decides between asking and submitting.
    pub autosubmit: bool,
    /// Which door the params came through ([`BootSource`]).
    pub source: BootSource,
    /// Native `--guest` (#1969): visit the `--did` world without signing in.
    /// Only the shell can set it - a URL has no such key, and
    /// [`entry_plan`] reads it only for [`BootSource::Cli`] - because a
    /// link never presses anything for the person it was sent to (#1227).
    pub guest: bool,
}

/// What the login form should do about a destination it was handed
/// (#1227 f250/f294, #1230 f19).
///
/// Pure, and the one place the decision lives, because it is the same
/// decision reached from four directions: a cold page load, a cold
/// process start, a return to the form after an aborted load, and a
/// return after a logout. Before this the answer was `b.autosubmit`
/// alone, which said yes to all four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryPlan {
    /// Ordinary form. No destination, or a web tab with a saved session to
    /// resume or to offer, which applies the destination itself. (The card
    /// also stays here while a guest signs in from a visit, whatever the
    /// params say: [`card_plan`](crate::ui::login::entry::card_plan).)
    Idle,
    /// Pre-fill and *name* the destination, but the click is the user's.
    Confirm,
    /// Submit without asking.
    Auto,
    /// Visit without signing in, without asking (#1969): native
    /// `--did X --guest`, typed at this machine's shell.
    AutoGuest,
}

/// Set once this session's boot params have actually carried somebody into
/// a world (#1230 f19).
///
/// App-lifetime, like [`BootParams`] itself, and deliberately NOT part of
/// [`crate::ui::login::LoginUiLatch`]: that latch is reset on
/// `OnEnter(AppState::Login)` so a re-entry behaves like a fresh page
/// load, which is exactly what made the loading screen's abort and Log out
/// re-fire the same flow. Inserted by the arrival half both installers
/// share, so by a sign-in
/// ([`install_completed_session`](crate::ui::login::complete::install_completed_session))
/// and by a visit without signing in
/// ([`install_guest_visit`](crate::ui::login::complete::install_guest_visit))
/// alike, and never removed - a logout tears the session down, not the fact
/// that this process has already spent the link it was started with.
#[derive(Resource, Default, Debug)]
pub struct BootEntrySpent;

/// Decide [`EntryPlan`] (#1227 f250/f294, #1230 f19).
///
/// * `spent` - the boot destination has been used: this process has
///   carried somebody into a world on it ([`BootEntrySpent`], set when a
///   sign-in or a guest's visit arrives and never cleared), or this visit to
///   the form has already pressed for it
///   ([`LoginUiLatch::autosubmitted`](crate::ui::login::LoginUiLatch::autosubmitted),
///   which starts from [`BootEntrySpent`] on every entry to the form).
///   `BootEntrySpent` is never cleared, because `AppState::Login` is
///   re-entered by the loading screen's abort and by Log out, and re-firing
///   the flow there was the entire defect in #1230 f19: for a link visitor
///   both escape hatches led straight back into the load they were
///   escaping, so killing the app was the only exit - and Log out did not
///   log out, because the browser bounced off a live IdP session back into
///   the same world.
/// * `has_persisted` - wasm has a saved session to resume or to offer; the
///   resume path, or the offer's "Continue as", applies the `did=` override
///   itself, and auto-submitting on top would spawn two competing auth
///   tasks or answer the offer's question for the person.
///
/// A `pds=` or `relay=` override never auto-submits, whatever the source
/// (#1227 f294). Those two parameters choose the OAuth authorization
/// server the browser is navigated to and the relay every chat message,
/// transform and gift envelope of the session flows through; they arrive
/// in the same query string as the destination, and they were rendered
/// inside a collapsed fold. A link that repoints a stranger's
/// infrastructure must not be able to spend their click for them.
///
/// `--guest` (#1969) turns the shell's [`EntryPlan::Auto`] into
/// [`EntryPlan::AutoGuest`] under exactly the same conditions, the override
/// rule included: an override says the person meant to sign in somewhere,
/// so the card asks. A link's `guest` is never read - nothing a URL carries
/// presses a button.
pub fn entry_plan(params: &BootParams, spent: bool, has_persisted: bool) -> EntryPlan {
    if !params.autosubmit {
        return EntryPlan::Idle;
    }
    if has_persisted {
        return EntryPlan::Idle;
    }
    let overrides_infrastructure = params.pds.is_some() || params.relay.is_some();
    if params.source == BootSource::Cli && !spent && !overrides_infrastructure {
        return if params.guest {
            EntryPlan::AutoGuest
        } else {
            EntryPlan::Auto
        };
    }
    // Everything else still NAMES the destination and pre-fills the form -
    // a spent link is one click from a retry, which is what #1230 f19 asked
    // to keep. Only the automatic submit is withdrawn.
    EntryPlan::Confirm
}

impl BootParams {
    /// True when *anything* was supplied. Used to gate the form pre-fill so
    /// a default-empty `BootParams` never overwrites the existing form
    /// defaults.
    pub fn is_any(&self) -> bool {
        self.target_did.is_some()
            || self.target_pos.is_some()
            || self.target_yaw_deg.is_some()
            || self.pds.is_some()
            || self.relay.is_some()
    }
}

/// Parse a `pos=` value. Accepts `x,z` (drop-pin form, y resolved from
/// heightmap) or `x,y,z` (exact). Returns `None` if the string is malformed
/// or any component is non-finite.
pub fn parse_pos(s: &str) -> Option<TargetPos> {
    let parts: Vec<&str> = s.split(',').map(str::trim).collect();
    match parts.len() {
        2 => {
            let x: f32 = parts[0].parse().ok()?;
            let z: f32 = parts[1].parse().ok()?;
            (x.is_finite() && z.is_finite()).then_some(TargetPos { x, y: None, z })
        }
        3 => {
            let x: f32 = parts[0].parse().ok()?;
            let y: f32 = parts[1].parse().ok()?;
            let z: f32 = parts[2].parse().ok()?;
            (x.is_finite() && y.is_finite() && z.is_finite()).then_some(TargetPos {
                x,
                y: Some(y),
                z,
            })
        }
        _ => None,
    }
}

/// Parse a `rot=` value as yaw in degrees. Rejects NaN and infinities.
pub fn parse_yaw_deg(s: &str) -> Option<f32> {
    let v: f32 = s.trim().parse().ok()?;
    v.is_finite().then_some(v)
}

/// Where a body stands and which way it faces, as a landmark link writes it:
/// the transform's translation, and its yaw in degrees.
///
/// Every locomotion preset's yaw is in the chassis transform - the humanoid
/// walk controller slerps a person's chassis rotation toward the movement
/// direction (the rigid-body solver keeps the capsule axis-aligned via
/// `LockedAxes`), a beast lying along its capsule is turned by the solver
/// about Y (#1802), and the vehicle presets are torque-driven, so their
/// chassis rotation already matches the visual yaw. Shared by Copy Landmark
/// Link and a guest's sign-in (#1971), so the spot a guest is brought back to
/// is the spot a link from the same place would name.
pub fn landmark_pose(tf: &Transform) -> (Vec3, f32) {
    (
        tf.translation,
        tf.rotation.to_euler(EulerRot::YXZ).0.to_degrees(),
    )
}

/// Build the landmark URL for `(did, pos, yaw_deg)`. The output is a
/// fully-qualified HTTPS link to the WASM page; recipients on native can
/// also paste it as `--did=… --pos=… --rot=…` after stripping the host
/// prefix - same param names by design.
pub fn build_landmark_link(did: &str, pos: Vec3, yaw_deg: f32) -> String {
    use url::form_urlencoded::byte_serialize;
    let did_enc: String = byte_serialize(did.as_bytes()).collect();
    format!(
        "{}?did={}&pos={:.2},{:.2},{:.2}&rot={:.1}",
        LANDMARK_BASE_URL, did_enc, pos.x, pos.y, pos.z, yaw_deg
    )
}

// ────────────────────────────────────────────────────────────────────────
// WASM: read window.location.search; scrub our params, preserving code/state
// ────────────────────────────────────────────────────────────────────────

/// What one parse of a query string yielded.
pub struct ParsedQuery {
    pub params: BootParams,
    /// At least one of `did` / `pos` / `rot` / `pds` / `relay` was present,
    /// so the URL bar has something of ours to scrub.
    pub had_our_param: bool,
    /// An OAuth `code=` / `state=` pair is riding along and must survive
    /// the scrub for `check_wasm_callback`.
    pub had_oauth_passthrough: bool,
}

/// Parse a URL query string into [`BootParams`]. Pure, and split out of
/// [`detect`] so the whole of the landmark-link contract - which keys are
/// ours, which set a destination, what an empty value means - is testable
/// without a browser (#1227 f250).
pub fn parse_query(query: &str) -> ParsedQuery {
    let mut params = BootParams {
        source: BootSource::Link,
        ..BootParams::default()
    };
    let mut had_oauth_passthrough = false;
    let mut had_our_param = false;

    for (k, v) in url::form_urlencoded::parse(query.as_bytes()) {
        match k.as_ref() {
            "did" => {
                let trimmed = v.trim();
                if !trimmed.is_empty() {
                    params.target_did = Some(trimmed.to_owned());
                    params.autosubmit = true;
                }
                had_our_param = true;
            }
            "pos" => {
                params.target_pos = parse_pos(&v);
                had_our_param = true;
            }
            "rot" => {
                params.target_yaw_deg = parse_yaw_deg(&v);
                had_our_param = true;
            }
            "pds" => {
                let trimmed = v.trim();
                if !trimmed.is_empty() {
                    params.pds = Some(trimmed.to_owned());
                }
                had_our_param = true;
            }
            "relay" => {
                let trimmed = v.trim();
                if !trimmed.is_empty() {
                    params.relay = Some(trimmed.to_owned());
                }
                had_our_param = true;
            }
            "code" | "state" => {
                had_oauth_passthrough = true;
            }
            _ => {}
        }
    }

    ParsedQuery {
        params,
        had_our_param,
        had_oauth_passthrough,
    }
}

/// Re-encode the params this app owns as a query string, in a fixed key
/// order so a round trip through [`parse_query`] is stable.
///
/// Used to stash the landmark before the URL bar is scrubbed (#1227 f250):
/// `detect` strips `did=`/`pos=`/`rot=` with `history.replaceState`, and a
/// denied or errored OAuth callback drops the pending blob too - so the
/// user landed back on a form that no longer knew where they had been
/// going, with failure copy that never mentioned the lost landmark.
pub fn encode_our_params(params: &BootParams) -> String {
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    if let Some(did) = &params.target_did {
        serializer.append_pair("did", did);
    }
    if let Some(pos) = &params.target_pos {
        let encoded = match pos.y {
            Some(y) => format!("{:.2},{:.2},{:.2}", pos.x, y, pos.z),
            None => format!("{:.2},{:.2}", pos.x, pos.z),
        };
        serializer.append_pair("pos", &encoded);
    }
    if let Some(yaw) = params.target_yaw_deg {
        serializer.append_pair("rot", &format!("{yaw:.1}"));
    }
    if let Some(pds) = &params.pds {
        serializer.append_pair("pds", pds);
    }
    if let Some(relay) = &params.relay {
        serializer.append_pair("relay", relay);
    }
    serializer.finish()
}

/// `sessionStorage` key the landmark is stashed under across the OAuth
/// redirect. Session-scoped by design: the round trip stays in one tab, and
/// a stash that outlived the tab would resurrect somebody else's
/// destination on a later visit. Spent - removed - at the tab's first
/// arrival in a world ([`spend_boot_link`], #1981).
///
/// Defined on every target although only the wasm build writes it, so the
/// namespacing test over every key the app writes to browser storage
/// (`oauth::tests::every_key_the_app_writes_to_browser_storage_is_distinct`)
/// can name it: the suite has no wasm runner.
pub const BOOT_STASH_KEY: &str = "overlands_boot_params";

/// What a page load boots with (#1227 f250, #1981), from its query string
/// and this tab's store. Pure over [`KeyValue`](crate::oauth::KeyValue), so
/// the stash's whole life is testable without a browser; [`detect`] is this
/// over the address bar and `sessionStorage`.
///
/// - The URL carries some of ours: a link was opened. Its params are
///   stashed for the rest of the tab's life - until the first arrival spends
///   them ([`spend_boot_stash`]) - and a guest's remembered sign-in spot from
///   before it is forgotten: a link opened in the tab is a new choice of
///   where to go, as a new visit is (#1979). A link none of whose params
///   reads (`?did=`) removes the stash instead, so an earlier link's
///   unspent stash cannot answer for it on a later load.
/// - It carries none: a plain visit, or a load the authorization server sent
///   back, whose query string is its own. The stash answers if it is still
///   there - the OAuth return leg before any arrival, where it is what lets
///   a denied sign-in say where it had been going. A spent stash is gone, so
///   a reload after an arrival boots with nothing: no link card, and no
///   override over a resume (`ui::login::entry::resume_override`).
pub fn boot_from_query(query: &str, tab: &dyn crate::oauth::KeyValue) -> ParsedQuery {
    let parsed = parse_query(query);
    if parsed.had_our_param {
        let encoded = encode_our_params(&parsed.params);
        if encoded.is_empty() {
            tab.remove(BOOT_STASH_KEY);
        } else {
            tab.set(BOOT_STASH_KEY, &encoded);
        }
        crate::guest::remove_sign_in_spot(tab);
        return parsed;
    }
    match stashed_params(tab) {
        Some(params) => ParsedQuery { params, ..parsed },
        None => parsed,
    }
}

/// The stash read back, when there is one that names anything of ours.
/// Left in place: only an arrival spends it ([`spend_boot_stash`]), so the
/// OAuth return leg after a denial still finds it.
fn stashed_params(tab: &dyn crate::oauth::KeyValue) -> Option<BootParams> {
    let encoded = tab.get(BOOT_STASH_KEY)?;
    let parsed = parse_query(&encoded);
    parsed.had_our_param.then_some(parsed.params)
}

/// Spend this tab's boot stash (#1981): the link it holds has carried
/// somebody into a world, so no later load of the tab - a reload, the OAuth
/// return leg of a later sign-in - may replay it. Removed rather than
/// flagged: a spent stash and none at all mean the same to
/// [`boot_from_query`], and a link opened in the tab afterwards writes a
/// fresh one.
pub fn spend_boot_stash(tab: &dyn crate::oauth::KeyValue) {
    tab.remove(BOOT_STASH_KEY);
}

/// `query` without the params this app owns (`did`, `pos`, `rot`, `pds`,
/// `relay`), every other pair kept in order - or `None` when it carries none
/// of ours, so there is nothing to rewrite (#1981).
pub fn query_without_ours(query: &str) -> Option<String> {
    const OURS: [&str; 5] = ["did", "pos", "rot", "pds", "relay"];
    let pairs: Vec<(String, String)> = url::form_urlencoded::parse(query.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    if !pairs.iter().any(|(k, _)| OURS.contains(&k.as_str())) {
        return None;
    }
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in pairs.iter().filter(|(k, _)| !OURS.contains(&k.as_str())) {
        serializer.append_pair(k, v);
    }
    Some(serializer.finish())
}

/// The boot link has done its job (#1981): called by the arrival both
/// installers share (`ui::login::complete::install_arrival`), beside
/// [`BootEntrySpent`], which says the same for this process. On the web the
/// tab's stash is spent ([`spend_boot_stash`]) and the address bar loses any
/// of our params still in it ([`query_without_ours`], with
/// `history.replaceState`), so a reload resumes where the person is, or
/// lands a guest on the plain form, rather than replaying the link. Native
/// has neither: `argv` is read once per process, and `BootEntrySpent` already
/// keeps it from acting twice.
pub fn spend_boot_link() {
    #[cfg(target_arch = "wasm32")]
    {
        spend_boot_stash(&crate::oauth::wasm::tab_store());
        scrub_address_after_arrival();
    }
}

/// Rewrite the address bar without our params, on the page's own path, if
/// it still carries any (#1981). Same origin by construction, so the
/// browser accepts it wherever the page is served.
#[cfg(target_arch = "wasm32")]
fn scrub_address_after_arrival() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let location = window.location();
    let search = location.search().unwrap_or_default();
    let Some(query) = query_without_ours(search.trim_start_matches('?')) else {
        return;
    };
    let path = location.pathname().unwrap_or_default();
    let hash = location.hash().unwrap_or_default();
    let target = if query.is_empty() {
        format!("{path}{hash}")
    } else {
        format!("{path}?{query}{hash}")
    };
    if let Ok(history) = window.history() {
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&target));
    }
}

/// Read the URL query string and pop our params into a `BootParams`
/// ([`boot_from_query`] over this tab's `sessionStorage`). Strips the
/// consumed params from the URL bar in a single `history.replaceState`
/// call, leaving any `code=` / `state=` intact for `check_wasm_callback`.
///
/// When the URL carries none of ours, the tab's stash is consulted: that is
/// the OAuth return leg, where the authorization server has replaced our
/// query string with its own and a denied login would otherwise land on a
/// blank form (#1227 f250). After the tab's first arrival there is none
/// (#1981).
#[cfg(target_arch = "wasm32")]
pub fn detect() -> BootParams {
    let Some(window) = web_sys::window() else {
        return BootParams::default();
    };
    let search = window.location().search().unwrap_or_default();
    let query = search.trim_start_matches('?');
    let parsed = boot_from_query(query, &crate::oauth::wasm::tab_store());
    if parsed.had_our_param {
        scrub_our_params(query, parsed.had_oauth_passthrough);
    }
    parsed.params
}

/// Native build: parse argv via clap. The CLI flags mirror the WASM URL
/// query keys 1:1 so a landmark link can be hand-translated; `--guest` is
/// the one flag a link has no key for (#1969).
#[cfg(not(target_arch = "wasm32"))]
pub fn detect() -> BootParams {
    use clap::Parser;
    params_from_cli(CliArgs::parse())
}

/// [`BootParams`] from parsed argv. Split from [`detect`] so the flags'
/// meaning is testable without the process's own arguments.
#[cfg(not(target_arch = "wasm32"))]
fn params_from_cli(args: CliArgs) -> BootParams {
    let mut params = BootParams {
        source: BootSource::Cli,
        ..BootParams::default()
    };
    if let Some(did) = args.did.and_then(non_empty) {
        params.target_did = Some(did);
        params.autosubmit = true;
    }
    if let Some(p) = args.pos.as_deref().and_then(parse_pos) {
        params.target_pos = Some(p);
    }
    if let Some(rot) = args.rot.filter(|v| v.is_finite()) {
        params.target_yaw_deg = Some(rot);
    }
    if let Some(pds) = args.pds.and_then(non_empty) {
        params.pds = Some(pds);
    }
    if let Some(relay) = args.relay.and_then(non_empty) {
        params.relay = Some(relay);
    }
    // A visit needs a world to visit: clap refuses `--guest` without
    // `--did`, and a blank `--did` names none either.
    params.guest = args.guest && params.target_did.is_some();
    params
}

#[cfg(not(target_arch = "wasm32"))]
fn non_empty(s: String) -> Option<String> {
    let t = s.trim().to_owned();
    (!t.is_empty()).then_some(t)
}

#[cfg(target_arch = "wasm32")]
fn scrub_our_params(query: &str, keep_oauth: bool) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(history) = window.history() else {
        return;
    };
    let mut retained: Vec<(String, String)> = Vec::new();
    if keep_oauth {
        for (k, v) in url::form_urlencoded::parse(query.as_bytes()) {
            if k == "code" || k == "state" {
                retained.push((k.into_owned(), v.into_owned()));
            }
        }
    }
    let new_query = if retained.is_empty() {
        String::new()
    } else {
        let mut serializer = url::form_urlencoded::Serializer::new(String::from("?"));
        for (k, v) in &retained {
            serializer.append_pair(k, v);
        }
        serializer.finish()
    };
    let target = format!("{}/{}", LANDMARK_BASE_URL, new_query);
    let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&target));
}

// ────────────────────────────────────────────────────────────────────────
// Native: clap argument struct
// ────────────────────────────────────────────────────────────────────────

#[cfg(not(target_arch = "wasm32"))]
#[derive(clap::Parser, Debug)]
#[command(name = "symbios-overlands", about = "Symbios Overlands client")]
struct CliArgs {
    /// Destination DID (omit for your home overland).
    #[arg(long)]
    did: Option<String>,
    /// Spawn position: `x,z` (height from heightmap) or `x,y,z` (that height, or higher where the body would sink into the ground).
    #[arg(long, value_name = "X,Z|X,Y,Z")]
    pos: Option<String>,
    /// Spawn yaw in degrees, counter-clockwise seen from above (0 faces -Z;
    /// 90 faces -X), as a landmark link's `rot=` and a room's landing count it.
    #[arg(long, value_name = "DEG")]
    rot: Option<f32>,
    /// Override the PDS URL (e.g. `https://bsky.social`).
    #[arg(long, value_name = "URL")]
    pds: Option<String>,
    /// Override the relay host (e.g. `relay.example.com`).
    #[arg(long, value_name = "HOST")]
    relay: Option<String>,
    /// Visit the `--did` world without signing in, as a guest: walk alone,
    /// nothing you build or change is saved.
    #[arg(long, requires = "did")]
    guest: bool,
}

// ────────────────────────────────────────────────────────────────────────
// Clipboard
// ────────────────────────────────────────────────────────────────────────

/// A finished clipboard write, waiting to be told to the user.
///
/// `label` is the success wording ("Path copied"); `text` is what was
/// asked for, echoed into the failure toast so it can still be selected
/// by hand when the write did not land.
pub struct ClipboardOutcome {
    pub label: String,
    pub text: String,
    pub result: Result<(), String>,
}

/// Where clipboard writes report what they actually did (#1141).
///
/// Native's `arboard` write finishes before the call returns; the
/// browser's `navigator.clipboard.writeText` returns a **Promise**, and
/// the old wasm path threw it away (`let _ = …`) and returned `Ok(())`.
/// That promise rejects when the document is not focused, when the
/// permission is denied, and when the click was not treated as a user
/// activation - which egui's synthetic frame timing can lose on some
/// browsers. Every caller mapped that `Ok` to a green "Copied: …" toast,
/// so the user pasted nothing after being told it had worked, and the
/// landmark link is the app's primary "come and visit" affordance.
///
/// A queue rather than a return value because the answer is not
/// available on the frame the button was clicked. Both targets push
/// through it so there is one place the wording lives, and
/// [`drain_clipboard_outcomes`] is the only thing that toasts.
#[derive(bevy::prelude::Resource, Default, Clone)]
pub struct ClipboardQueue(std::sync::Arc<std::sync::Mutex<Vec<ClipboardOutcome>>>);

impl ClipboardQueue {
    /// Ask for `text` to be put on the clipboard, reporting the outcome
    /// under `label` once it is known.
    pub fn copy(&self, text: &str, label: &str) {
        let outcome = |result| ClipboardOutcome {
            label: label.to_string(),
            text: text.to_string(),
            result,
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.push(outcome(write_to_clipboard_native(text)));
        }
        #[cfg(target_arch = "wasm32")]
        {
            match wasm_clipboard_promise(text) {
                Err(e) => self.push(outcome(Err(e))),
                Ok(promise) => {
                    // The egui click handler is synchronous, so the only
                    // way to learn whether the browser accepted the write
                    // is to await the promise on the microtask queue and
                    // land the answer in the queue a later frame drains.
                    let sink = self.clone();
                    let outcome_label = label.to_string();
                    let outcome_text = text.to_string();
                    wasm_bindgen_futures::spawn_local(async move {
                        let result = wasm_bindgen_futures::JsFuture::from(promise)
                            .await
                            .map(|_| ())
                            .map_err(|e| {
                                js_sys::Reflect::get(
                                    &e,
                                    &wasm_bindgen::JsValue::from_str("message"),
                                )
                                .ok()
                                .and_then(|m| m.as_string())
                                .unwrap_or_else(|| String::from("the browser refused the write"))
                            });
                        sink.push(ClipboardOutcome {
                            label: outcome_label,
                            text: outcome_text,
                            result,
                        });
                    });
                }
            }
        }
    }

    fn push(&self, outcome: ClipboardOutcome) {
        if let Ok(mut queue) = self.0.lock() {
            queue.push(outcome);
        }
    }

    /// Take everything reported since the last drain.
    pub fn take(&self) -> Vec<ClipboardOutcome> {
        self.0
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }
}

/// Put `text` on the OS clipboard via `arboard`. Synchronous: by the time
/// this returns the write has either landed or failed.
#[cfg(not(target_arch = "wasm32"))]
fn write_to_clipboard_native(text: &str) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| format!("clipboard init: {e}"))?;
    cb.set_text(text.to_owned())
        .map_err(|e| format!("clipboard set_text: {e}"))
}

/// Start a browser clipboard write and hand back its Promise, or the
/// reason no write could be started at all.
#[cfg(target_arch = "wasm32")]
fn wasm_clipboard_promise(text: &str) -> Result<js_sys::Promise, String> {
    let window = web_sys::window().ok_or_else(|| "no window".to_string())?;
    let navigator = window.navigator();
    // `navigator.clipboard` is undefined outside secure contexts (plain
    // HTTP, sandboxed iframes without clipboard permission). web-sys
    // projects the property as always-present, and calling `write_text`
    // through an undefined reference throws a JS TypeError that unwinds
    // straight through the Bevy frame loop - probe for it first.
    let clipboard_prop = js_sys::Reflect::get(
        navigator.as_ref(),
        &wasm_bindgen::JsValue::from_str("clipboard"),
    )
    .map_err(|_| "clipboard probe failed".to_string())?;
    if clipboard_prop.is_undefined() || clipboard_prop.is_null() {
        return Err("Clipboard API unavailable (insecure context or sandboxed iframe)".to_string());
    }
    Ok(navigator.clipboard().write_text(text))
}

/// Toast whatever the clipboard writes turned out to have done.
///
/// The success wording is the caller's `label`; a failure names the
/// reason **and** repeats the text, because a copy that did not land
/// leaves the user with nothing else to work from.
pub fn drain_clipboard_outcomes(
    queue: bevy::prelude::Res<ClipboardQueue>,
    mut toasts: bevy::prelude::ResMut<crate::notify::Toasts>,
    time: bevy::prelude::Res<bevy::prelude::Time>,
) {
    let now = time.elapsed_secs_f64();
    for outcome in queue.take() {
        match outcome.result {
            Ok(()) => toasts.success(outcome.label, now),
            Err(reason) => toasts.error(format!("Copy failed ({reason}) - {}", outcome.text), now),
        }
    }
}

// ────────────────────────────────────────────────────────────────────────
// File download (WASM)
// ────────────────────────────────────────────────────────────────────────

/// Trigger a browser "save file" download of the text `contents` under
/// `filename` (WASM only): [`download_bytes`] over its UTF-8 bytes, which is
/// what a string part of a `Blob` is.
#[cfg(target_arch = "wasm32")]
pub fn download_text_file(filename: &str, mime: &str, contents: &str) -> Result<(), String> {
    download_bytes(filename, mime, contents.as_bytes())
}

/// Trigger a browser "save file" download of `bytes` under `filename`, typed
/// `mime` (WASM only - native builds write the same data straight to disk):
/// the diagnostics log's text and the photo card's JPEG (#1974). Wraps the
/// bytes in an in-memory `Blob` (one `Uint8Array` part), mints an object URL,
/// wires it to a hidden `<a download>`, and synthesises a click - the
/// standard "export to file" web idiom, and the download-log counterpart to
/// [`write_to_clipboard`]. Must be called from a user-gesture handler (an
/// egui button click qualifies). The object URL is revoked on a *deferred*
/// timer, not synchronously: the browser reads the blob on a task scheduled
/// after `click()` returns, so an immediate revoke can tear the `blob:` URL
/// down before its bytes are read and produce an empty file (Firefox bug
/// 1282407 - the same reason FileSaver.js defers it).
#[cfg(target_arch = "wasm32")]
pub fn download_bytes(filename: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
    use wasm_bindgen::JsCast;

    let window = web_sys::window().ok_or_else(|| "no window".to_string())?;
    let document = window.document().ok_or_else(|| "no document".to_string())?;

    // Blob from a single byte part, tagged with its MIME so a browser that
    // ignores the `download` hint still treats it as what it is. The
    // `Uint8Array` is a copy in JS memory, so the bytes outlive this call.
    let part = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::of1(&part);
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts)
        .map_err(|_| "blob create failed".to_string())?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| "object URL create failed".to_string())?;

    // A hidden `<a href=blob download=filename>` click drives the save dialog.
    let anchor = document
        .create_element("a")
        .map_err(|_| "anchor create failed".to_string())?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| "anchor cast failed".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(filename);

    // Firefox only fires the download for a synthetic click when the anchor is
    // actually in the document; attach it (hidden), click, then remove it.
    if let Some(body) = document.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    } else {
        // No <body> (shouldn't happen in a rendered app) - try the detached
        // click, which Chromium honours.
        anchor.click();
    }

    // Defer the revoke: the download task that reads the blob is scheduled
    // *after* this call returns, so revoking now can race it to an empty file.
    // A one-shot timer (self-freeing `once_into_js` closure) keeps the URL alive
    // long enough; 60 s comfortably covers a slow "Save As" prompt. If the timer
    // can't be scheduled, revoke inline rather than leak the blob URL.
    let url_for_revoke = url.clone();
    let revoke = wasm_bindgen::closure::Closure::once_into_js(move || {
        let _ = web_sys::Url::revoke_object_url(&url_for_revoke);
    });
    if window
        .set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), 60_000)
        .is_err()
    {
        let _ = web_sys::Url::revoke_object_url(&url);
    }
    Ok(())
}

#[cfg(test)]
mod landmark_link_tests {
    use super::*;

    /// #1227 f250. The landmark-link contract, which was untestable while
    /// it lived inside a `web_sys` call: which keys are ours, which of them
    /// arms a destination, and what an empty value means.
    #[test]
    fn a_landmark_link_yields_a_destination_a_pose_and_a_source() {
        let parsed = parse_query("did=did%3Aplc%3Afriend&pos=1.50,2.00,3.50&rot=90.0");
        assert!(parsed.had_our_param);
        assert!(!parsed.had_oauth_passthrough);
        assert_eq!(parsed.params.target_did.as_deref(), Some("did:plc:friend"));
        assert_eq!(
            parsed.params.target_pos,
            Some(TargetPos {
                x: 1.5,
                y: Some(2.0),
                z: 3.5
            })
        );
        assert_eq!(parsed.params.target_yaw_deg, Some(90.0));
        assert!(parsed.params.autosubmit, "a did= is a destination");
        assert_eq!(
            parsed.params.source,
            BootSource::Link,
            "a query string is somebody else's link, whatever it contains"
        );
    }

    /// An empty `did=` is not a destination - it must not arm anything -
    /// but it is still ours, so it is still scrubbed from the URL bar.
    #[test]
    fn an_empty_destination_arms_nothing_and_is_still_ours() {
        let parsed = parse_query("did=&pds=");
        assert!(parsed.had_our_param);
        assert_eq!(parsed.params.target_did, None);
        assert!(!parsed.params.autosubmit);
        assert_eq!(parsed.params.pds, None);
    }

    /// The OAuth return leg: `code=`/`state=` must survive the scrub, and
    /// none of it is ours.
    #[test]
    fn an_oauth_callback_is_recognised_and_owns_none_of_our_keys() {
        let parsed = parse_query("code=abc&state=xyz");
        assert!(parsed.had_oauth_passthrough);
        assert!(!parsed.had_our_param);
        assert!(!parsed.params.autosubmit);
    }

    /// #1227 f250, the half the refuter confirmed exactly: `detect` scrubs
    /// `did=`/`pos=`/`rot=` from the URL bar, and a denied callback drops
    /// the pending blob - so the user landed back on a form that no longer
    /// knew where they had been going. The stash is what survives that, and
    /// it only works if it round-trips.
    #[test]
    fn a_stashed_landmark_comes_back_intact() {
        let original = parse_query(
            "did=did%3Aplc%3Afriend&pos=10.25,-4.50&rot=-33.5&pds=https%3A%2F%2Fpds.example&relay=relay.example",
        )
        .params;
        let restored = parse_query(&encode_our_params(&original)).params;
        assert_eq!(restored.target_did, original.target_did);
        assert_eq!(restored.target_pos, original.target_pos);
        assert_eq!(restored.target_yaw_deg, original.target_yaw_deg);
        assert_eq!(restored.pds, original.pds);
        assert_eq!(restored.relay, original.relay);
        assert!(restored.autosubmit);
        // A drop-pin pose (no y) must not come back as an exact one at y=0:
        // the height is resolved from the destination's heightmap, and a
        // literal 0 would park the arrival under the ground.
        assert_eq!(restored.target_pos.and_then(|p| p.y), None);
    }

    /// **A web link never visits by itself** (#1969, #1227): `guest=` is no
    /// key of ours, so a link carrying it parses as the same link without
    /// it - a card that asks - and a stashed copy brings none back.
    #[test]
    fn a_web_guest_parameter_has_no_effect() {
        for query in [
            "did=did%3Aplc%3Afriend&guest=1",
            "did=did%3Aplc%3Afriend&guest=true",
            "guest&did=did%3Aplc%3Afriend",
        ] {
            let parsed = parse_query(query);
            assert!(!parsed.params.guest, "{query}");
            assert_eq!(parsed.params.source, BootSource::Link);
            assert_eq!(
                entry_plan(&parsed.params, false, false),
                EntryPlan::Confirm,
                "{query}: a link asks"
            );
            let restored = parse_query(&encode_our_params(&parsed.params)).params;
            assert!(!restored.guest, "{query}: the stash");
        }
        // Even a link whose params somehow said guest is never pressed:
        // `entry_plan` reads `guest` for the shell only.
        let forged = BootParams {
            guest: true,
            ..parse_query("did=did%3Aplc%3Afriend").params
        };
        assert_eq!(entry_plan(&forged, false, false), EntryPlan::Confirm);
    }

    /// Nothing to stash stays nothing - an empty encode must not write a
    /// stash that a later plain visit would read back as a destination.
    #[test]
    fn an_empty_boot_encodes_to_nothing() {
        assert!(encode_our_params(&BootParams::default()).is_empty());
        assert!(!parse_query("").had_our_param);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A landmark's yaw is the chassis heading alone** (#1971): a craft
    /// pitched on a slope and rolled keeps its heading, not a pitch-polluted
    /// one, and the position is the translation as it stands.
    #[test]
    fn a_landmark_pose_is_the_translation_and_the_heading() {
        let tf = Transform::from_xyz(12.5, 3.25, -40.0).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            135f32.to_radians(),
            20f32.to_radians(),
            5f32.to_radians(),
        ));
        let (pos, yaw) = landmark_pose(&tf);
        assert_eq!(pos, Vec3::new(12.5, 3.25, -40.0));
        assert!((yaw - 135.0).abs() < 1e-3, "yaw {yaw}");
    }

    /// **A copy the clipboard refused says so, and hands the text back**
    /// (#1141).
    ///
    /// The wasm path used to discard `writeText`'s Promise and return
    /// `Ok(())`, so every call site toasted a green "Copied: …" whether
    /// or not the write landed - and `navigator.clipboard.writeText`
    /// rejects on a document that is not focused, on a denied permission,
    /// and when the click was not treated as a user activation. Asserting
    /// on the toast the person reads, through the real system, because
    /// that string is the whole defect: a silent failure is recoverable,
    /// a false success is not.
    #[test]
    fn a_refused_copy_is_reported_with_the_text_that_did_not_land() {
        let mut app = bevy::prelude::App::new();
        app.add_plugins(bevy::time::TimePlugin);
        app.init_resource::<ClipboardQueue>();
        app.init_resource::<crate::notify::Toasts>();
        app.add_systems(bevy::prelude::Update, drain_clipboard_outcomes);

        let queue = app.world().resource::<ClipboardQueue>().clone();
        queue.push(ClipboardOutcome {
            label: String::from("Copied: https://example/room"),
            text: String::from("https://example/room"),
            result: Err(String::from("Document is not focused")),
        });
        queue.push(ClipboardOutcome {
            label: String::from("Path copied"),
            text: String::from("/tmp/session.log"),
            result: Ok(()),
        });
        app.update();

        let toasts = app.world().resource::<crate::notify::Toasts>();
        let shown = toasts.shown();
        assert_eq!(shown.len(), 2, "one toast per outcome: {shown:?}");
        assert_eq!(shown[0].0, crate::notify::ToastKind::Error);
        assert!(
            shown[0].1.contains("Document is not focused"),
            "the failure names the browser's reason: {:?}",
            shown[0].1
        );
        assert!(
            shown[0].1.contains("https://example/room"),
            "and repeats the text, since the user now has nothing else: {:?}",
            shown[0].1
        );
        assert_eq!(shown[1].0, crate::notify::ToastKind::Success);
        assert_eq!(shown[1].1, "Path copied");

        // Drained, not re-read: a second frame must not re-toast.
        app.update();
        let shown = app.world().resource::<crate::notify::Toasts>().shown();
        assert_eq!(shown.len(), 2, "outcomes are taken, not peeked: {shown:?}");
    }

    #[test]
    fn parse_pos_xz_form() {
        let p = parse_pos("10.5, 20.0").unwrap();
        assert_eq!(p.x, 10.5);
        assert_eq!(p.z, 20.0);
        assert!(p.y.is_none());
    }

    #[test]
    fn parse_pos_xyz_form() {
        let p = parse_pos("1,2,3").unwrap();
        assert_eq!(p.x, 1.0);
        assert_eq!(p.y, Some(2.0));
        assert_eq!(p.z, 3.0);
    }

    #[test]
    fn parse_pos_rejects_nan_and_arity() {
        assert!(parse_pos("nope").is_none());
        assert!(parse_pos("1,2,3,4").is_none());
        assert!(parse_pos("nan,0").is_none());
        assert!(parse_pos("1,inf,3").is_none());
        assert!(parse_pos("").is_none());
    }

    #[test]
    fn parse_yaw_basic() {
        assert_eq!(parse_yaw_deg("180"), Some(180.0));
        assert_eq!(parse_yaw_deg("-90.5"), Some(-90.5));
        assert!(parse_yaw_deg("nan").is_none());
        assert!(parse_yaw_deg("inf").is_none());
        assert!(parse_yaw_deg("foo").is_none());
        // Trimmed, because a hand-pasted landmark link can carry whitespace
        // around the value and the yaw is worth keeping when it does.
        assert_eq!(parse_yaw_deg("  -33.5  "), Some(-33.5));
    }

    #[test]
    fn landmark_link_round_trip() {
        let link = build_landmark_link("did:plc:abc", Vec3::new(10.0, 5.0, -3.0), 90.0);
        assert!(link.contains("did=did%3Aplc%3Aabc"), "link was: {link}");
        assert!(link.contains("pos=10.00,5.00,-3.00"), "link was: {link}");
        assert!(link.contains("rot=90.0"), "link was: {link}");
    }

    /// `--guest` (#1969): the shell's visit without signing in. It needs a
    /// `--did` (clap refuses it alone), it marks the params a guest's, and
    /// the plan is `AutoGuest` exactly where `--did` alone would be `Auto`:
    /// unspent, no override. Spent (#1230 f19) or with an override (#1227
    /// f294) the card asks instead, from either flag set.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_guest_flag_needs_a_did_and_visits_only_where_did_would_sign_in() {
        use clap::Parser;
        let parse = |argv: &[&str]| {
            CliArgs::try_parse_from(
                std::iter::once("symbios-overlands").chain(argv.iter().copied()),
            )
        };
        let err = parse(&["--guest"]).expect_err("--guest without --did");
        assert_eq!(err.kind(), clap::error::ErrorKind::MissingRequiredArgument);

        let guest =
            params_from_cli(parse(&["--did", "did:plc:friend", "--guest"]).expect("parses"));
        assert!(guest.guest);
        assert_eq!(guest.source, BootSource::Cli);
        assert_eq!(guest.target_did.as_deref(), Some("did:plc:friend"));
        assert_eq!(entry_plan(&guest, false, false), EntryPlan::AutoGuest);
        assert_eq!(
            entry_plan(&guest, true, false),
            EntryPlan::Confirm,
            "a spent --guest is never re-fired"
        );
        let with_relay = params_from_cli(
            parse(&["--did=did:plc:friend", "--guest", "--relay=relay.example"]).expect("parses"),
        );
        assert_eq!(entry_plan(&with_relay, false, false), EntryPlan::Confirm);

        let plain = params_from_cli(parse(&["--did", "did:plc:friend"]).expect("parses"));
        assert!(!plain.guest);
        assert_eq!(entry_plan(&plain, false, false), EntryPlan::Auto);
        assert_eq!(entry_plan(&plain, true, false), EntryPlan::Confirm);

        // A blank --did names no world, so there is nothing to visit.
        let blank = params_from_cli(parse(&["--did", " ", "--guest"]).expect("parses"));
        assert!(!blank.guest);
        assert_eq!(entry_plan(&blank, false, false), EntryPlan::Idle);

        let none = params_from_cli(parse(&[]).expect("parses"));
        assert!(!none.guest);
        assert_eq!(entry_plan(&none, false, false), EntryPlan::Idle);
    }

    #[test]
    fn boot_params_is_any() {
        let mut p = BootParams::default();
        assert!(!p.is_any());
        p.target_yaw_deg = Some(0.0);
        assert!(p.is_any());
    }
}

#[cfg(test)]
mod boot_stash_tests {
    //! The tab's boot stash across loads (#1981), and where it meets a
    //! guest's kept sign-in spot (#1979): over a map standing in for one
    //! tab's `sessionStorage`, each "load" a fresh [`boot_from_query`].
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

    const LINK: &str = "did=did%3Aplc%3Afriend&pos=1.00,2.00,3.00&rot=90.0";

    /// **A link none of whose params reads replaces the stash with nothing**
    /// (#1981): link A's sign-in was refused, so its stash is unspent; the
    /// person then loads `?did=`. That load gets the plain form, and so must
    /// its reload and its sign-in's return leg - not link A's card.
    #[test]
    fn a_link_that_reads_as_nothing_removes_an_unspent_stash() {
        let tab = Tab::default();
        boot_from_query(LINK, &tab);
        let empty = boot_from_query("did=", &tab);
        assert!(empty.had_our_param, "the control: `did=` is ours");
        assert!(!empty.params.is_any(), "{:?}", empty.params);
        assert_eq!(tab.get(BOOT_STASH_KEY), None, "link A's stash is gone");
        let reload = boot_from_query("", &tab);
        assert!(!reload.params.is_any(), "{:?}", reload.params);
    }

    /// **Before any arrival the stash still names the link** (#1227 f250):
    /// the load the authorization server sends back after a denial carries
    /// its own query, none of ours, and still boots with the link's world
    /// and pose - a Confirm card naming it.
    #[test]
    fn before_any_arrival_the_return_leg_still_knows_the_link() {
        let tab = Tab::default();
        let opened = boot_from_query(LINK, &tab);
        assert!(opened.had_our_param);
        let back = boot_from_query("error=access_denied&state=xyz", &tab);
        assert!(
            !back.had_our_param,
            "nothing of ours to scrub on the return leg"
        );
        assert_eq!(back.params.target_did.as_deref(), Some("did:plc:friend"));
        assert_eq!(back.params.target_yaw_deg, Some(90.0));
        assert!(back.params.autosubmit);
        assert_eq!(
            crate::ui::login::entry::card_plan(Some(&back.params), false, false, false),
            EntryPlan::Confirm
        );
    }

    /// **The first arrival spends the stash** (#1981): a later load of the
    /// tab - a reload - boots with nothing, so its card is the plain form
    /// rather than the link's, and a saved session's resume is not
    /// overridden to the link's world and pose (`resume_override` leaves the
    /// blob's world, where the person is). The same tab before the arrival
    /// replays the link, which is the defect.
    #[test]
    fn the_first_arrival_spends_the_stash_and_a_reload_replays_nothing() {
        let tab = Tab::default();
        boot_from_query(LINK, &tab);
        let before = boot_from_query("", &tab);
        assert_eq!(
            crate::ui::login::entry::resume_override(Some(&before.params), None).0,
            Some("did:plc:friend".into()),
            "the control: unspent, a reload replays the link"
        );

        spend_boot_stash(&tab);
        assert_eq!(tab.get(BOOT_STASH_KEY), None);
        let reload = boot_from_query("", &tab);
        assert!(!reload.params.is_any(), "{:?}", reload.params);
        assert_eq!(
            crate::ui::login::entry::card_plan(Some(&reload.params), false, false, false),
            EntryPlan::Idle,
            "a guest's reload lands on the plain form, not the link's card"
        );
        assert_eq!(
            crate::ui::login::entry::resume_override(Some(&reload.params), None),
            (None, None, None),
            "a signed-in reload resumes where the person is"
        );
        // A link opened in the tab afterwards is a new stash, unspent.
        boot_from_query("did=did%3Aplc%3Aother", &tab);
        let again = boot_from_query("", &tab);
        assert_eq!(again.params.target_did.as_deref(), Some("did:plc:other"));
    }

    /// **The arrival spends the link** (#1981): the arrival both installers
    /// share calls [`spend_boot_link`] beside `BootEntrySpent`. The browser
    /// half cannot run here (#1147), so the call is pinned in the source.
    #[test]
    fn the_shared_arrival_spends_the_boot_link() {
        let source = include_str!("ui/login/complete.rs");
        let body = source
            .split_once("fn install_arrival(")
            .and_then(|(_, rest)| rest.split_once("\n}\n"))
            .map(|(body, _)| body)
            .expect("install_arrival is there");
        let spent = body
            .find("crate::boot_params::spend_boot_link();")
            .expect("the arrival no longer spends the boot link");
        let marker = body
            .find("commands.insert_resource(crate::boot_params::BootEntrySpent);")
            .expect("the arrival no longer marks the process spent");
        assert!(marker < spent, "spent together, the process first");
    }

    /// **A guest's spot comes back on a reload after the stash is spent**
    /// (#1979 with #1981): a tab opened on a link, the visit arrived (the
    /// stash spent), the guest pressed the chip's sign-in (the spot kept),
    /// then reloaded or cancelled on the consent page. The load boots with no
    /// link, and the kept spot gives the card the guest's world and spot - a
    /// resume over it lands there too.
    #[test]
    fn a_guests_spot_survives_a_reload_after_the_stash_is_spent() {
        let tab = Tab::default();
        boot_from_query(LINK, &tab);
        spend_boot_stash(&tab);
        let spot = crate::guest::GuestSignIn {
            room_did: "did:plc:host".into(),
            pos: Some(TargetPos {
                x: 4.0,
                y: Some(5.0),
                z: 6.0,
            }),
            yaw_deg: Some(30.0),
            own_land: false,
            best_times: crate::play::best::BestTimes::default(),
            journal: crate::journal::Journal::default(),
        };
        crate::guest::write_sign_in_spot(&tab, &spot, 1_000_000);

        let reload = boot_from_query("", &tab);
        assert!(!reload.params.is_any());
        let kept = crate::guest::read_sign_in_spot(&tab, 1_000_000 + 60_000);
        assert_eq!(kept.as_ref(), Some(&spot));
        assert_eq!(
            crate::ui::login::entry::card_plan(Some(&reload.params), kept.is_some(), false, false),
            EntryPlan::Idle
        );
        assert_eq!(
            crate::ui::login::entry::resume_override(Some(&reload.params), kept.as_ref()),
            (Some("did:plc:host".into()), spot.pos, spot.yaw_deg)
        );
    }

    /// **A link opened in the tab forgets a kept spot** (#1979): it is a new
    /// choice of where to go, as a new visit is. A load the authorization
    /// server sent back, carrying none of ours, keeps it.
    #[test]
    fn a_new_link_forgets_a_kept_spot_and_the_return_leg_keeps_it() {
        let tab = Tab::default();
        let spot = crate::guest::GuestSignIn::at("did:plc:host", None);
        crate::guest::write_sign_in_spot(&tab, &spot, 0);
        boot_from_query("code=abc&state=xyz", &tab);
        assert_eq!(crate::guest::read_sign_in_spot(&tab, 1), Some(spot));
        boot_from_query(LINK, &tab);
        assert_eq!(tab.get(crate::guest::GUEST_SIGN_IN_KEY), None);
    }

    /// The address bar after an arrival keeps everything that is not ours,
    /// and is left alone when it carries nothing of ours (#1981).
    #[test]
    fn the_address_after_an_arrival_loses_only_our_params() {
        assert_eq!(query_without_ours(""), None);
        assert_eq!(query_without_ours("utm_source=x"), None);
        assert_eq!(query_without_ours(LINK), Some(String::new()));
        assert_eq!(
            query_without_ours("utm_source=x&did=did%3Aplc%3Aa&pds=h&lang=de"),
            Some("utm_source=x&lang=de".into())
        );
    }
}
