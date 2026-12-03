//! OAuth 2.0 + DPoP login flow.
//!
//! Collects PDS, Relay Host, and an optional destination DID, then drives
//! the atproto OAuth authorization-code flow via [`crate::oauth`]. The
//! authenticated handle is learnt back from the authorization response,
//! so no handle input is needed from the user. The flow is target-specific:
//!
//! - **WASM** - `sessionStorage` carries the pending-auth blob across the
//!   page redirect; the callback lands back on the hosted page with
//!   `?code=&state=` and `check_wasm_callback` kicks off the code
//!   exchange on the next frame.
//! - **Native** - a background `tiny_http` loopback server catches the
//!   redirect; the pending-auth blob lives in
//!   `crate::oauth::NativePendingAuthRes` and [`poll_native_callback`]
//!   drains the channel.
//!
//! ## Sub-module map
//!
//! * [`begin`] - drains [`BeginAuthTask`]s and hands the resulting URL
//!   to the platform-specific browser-launch path.
//! * [`complete`] - drains [`CompleteAuthTask`]s, installs session
//!   resources, transitions to `Loading`. Also home to the shared
//!   `install_completed_session` + `spawn_complete_task` helpers.
//! * [`native_callback`] (native only) - polls the loopback callback
//!   channel and triggers the code exchange.
//! * `wasm_resume` (wasm only) - `?code=&state=` URL parser + persisted-
//!   session resume task + its drainer.
//! * [`posts`] - the login-screen Bluesky feed: recent `#Overlands` posts
//!   fetched unauthenticated via `app.bsky.feed.getAuthorFeed`.
//! * [`entry`] - the landmark-link entry surface (#1227): the verified
//!   DID → handle lookup that names the destination, the infrastructure
//!   override warning, and the copy for the confirmation card that
//!   replaced the first-frame auto-submit.
//! * [`boot_order`] - the order of a web load's two sign-in one-shots, the
//!   callback before the resume (#1960).
//! * [`guest`] - the door (#1969): "Visit @alice's world" on a link's card,
//!   "Visit without signing in" on the plain form, and the preflight task
//!   that admits a visit without an account or says why not.
//! * [`worlds`] - the door's worlds to visit (#1984): the agents' regions
//!   under the plain form's buttons, each one press to a visit, shown only
//!   when the owner's labels, read once per showing, say they may be.

mod begin;
mod boot_order;
// `pub(crate)`: `install_completed_session` is the login half of the
// session-scoped resource pair `logout::session_scoped_resources!`
// declares, and the drift test guarding that pair runs it directly (#1140).
pub(crate) mod complete;
pub mod entry;
mod errors;
mod guest;
// #1214: the expired-session sentence is needed in-game too - a publish
// whose token refresh came back `invalid_grant` used to render the raw
// Rust error chain as its primary feedback.
pub use errors::friendly_login_error;
// #1228 f6: the retry gate and the "did this failure keep the saved
// session" question. Re-exported (rather than left crate-private) because
// both are pure, both are tested here, and only the wasm build calls them.
pub use errors::{ErrorField, error_field, resume_keeps_session, resume_retry_offered};
#[cfg(not(target_arch = "wasm32"))]
mod native_callback;
mod posts;
// `pub`: #1232 f24's gateway destination row reuses `validate_destination`
// so the two surfaces that accept "where do you want to go" agree on what
// an answer looks like.
pub mod validation;
#[cfg(target_arch = "wasm32")]
mod wasm_resume;
mod worlds;

pub use begin::poll_begin_auth_task;
pub use boot_order::{BootDecision, BootDecisionOrder};
pub use complete::poll_complete_auth_task;
pub use entry::{DestinationLabel, OfferedSession, ResumeIdentity, resolve_boot_destination};
pub use guest::{cancel_guest_begin_tasks, poll_guest_begin_task};
#[cfg(not(target_arch = "wasm32"))]
pub use native_callback::poll_native_callback;
pub use posts::{LoginPostFeed, poll_login_feed_fetch, start_login_feed_fetch};
#[cfg(target_arch = "wasm32")]
pub use wasm_resume::{
    ResumeAuthTask, ResumeLatch, check_wasm_callback, check_wasm_resume, poll_resume_task,
};
pub use worlds::{DoorWorlds, forget_door_worlds, poll_door_worlds_read, start_door_worlds_read};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::boot_params::BootParams;
use crate::oauth::{self, OauthClientRes, PendingAuth};
use crate::state::RelayHost;

/// (auth_url, pending)
type BeginOutcome = Result<(String, PendingAuth), String>;

/// Bundle returned by the fresh-login + resume async tasks. Replaces a
/// 4-tuple so adding the optional spawn pose did not turn the call sites
/// into positional-noise.
pub struct CompletedSession {
    pub session: AtprotoSession,
    pub refresh_ctx: crate::oauth::OauthRefreshCtx,
    pub service_token: String,
    pub room_did: String,
    /// Carried from the URL/CLI boot params (fresh login) or from the
    /// `BootParams` resource (resume). `None` ⇒ random spawn scatter.
    pub spawn_pos: Option<crate::boot_params::TargetPos>,
    pub spawn_yaw_deg: Option<f32>,
}

type CompleteOutcome = Result<CompletedSession, String>;

/// In-flight authorization initiation (PAR + `authorize`). On completion we
/// either navigate the tab (WASM) or launch the system browser (native).
#[derive(Component)]
pub struct BeginAuthTask(bevy::tasks::Task<BeginOutcome>);

/// In-flight `code` → token exchange + service-token round-trip, running
/// after the OAuth callback delivers an authorization code.
#[derive(Component)]
pub struct CompleteAuthTask(bevy::tasks::Task<CompleteOutcome>);

impl CompleteAuthTask {
    /// A sign-in finished somewhere other than this screen - the agent
    /// daemon's session, resumed from its file (#1415) - handed to
    /// [`poll_complete_auth_task`] so it is installed exactly as a fresh
    /// login is. While it runs it also holds the login screen's world
    /// backdrop off, since [`mirror_login_activity`] counts these tasks.
    #[cfg(unix)]
    pub(crate) fn resumed_elsewhere(
        task: bevy::tasks::Task<Result<CompletedSession, String>>,
    ) -> Self {
        Self(task)
    }
}

/// Spawn the `authorize()` round-trip for an already-known destination.
///
/// The login form's own path (in [`login_ui`]) validates a typed PDS,
/// relay and destination first and carries the boot-param spawn pose; this
/// one starts from values the app already holds, which is the in-game
/// re-authentication case (#1214) - same client, same PDS, same relay, same
/// room. Both hand the resulting [`BeginAuthTask`] to
/// [`poll_begin_auth_task`], so the browser-launch and pending-blob
/// handling stay in one place.
pub fn spawn_begin_auth_task(
    commands: &mut Commands,
    client: std::sync::Arc<proto_blue_oauth::OAuthClient>,
    pds_url: String,
    relay_host: String,
    target_did: String,
) {
    let pool = bevy::tasks::IoTaskPool::get();
    let task = pool.spawn(async move {
        let fut = async move {
            let (auth_url, pending) =
                oauth::begin_authorization(&client, &pds_url, &relay_host, &target_did).await?;
            Ok::<_, String>((auth_url, pending))
        };
        crate::config::http::run_or(
            fut,
            Err(crate::config::http::timed_out("authorization request")),
        )
        .await
    });
    commands.spawn(BeginAuthTask(task));
}

/// Latest login-pipeline failure, shown underneath the login form.
///
/// Kept as a Bevy `Resource` rather than a `Local` on either UI system so
/// the rendering system and the polling system share a single authoritative
/// buffer - a `Local<LoginError>` would give each system its own private
/// copy and silently swallow every message.
#[derive(Resource, Default)]
pub struct LoginError(pub Option<String>);

/// One-shot latches used by [`login_ui`] to drive the URL/CLI boot-param
/// pre-fill and the matching auto-submit. Tracked as a `Resource` rather
/// than `Local`s on the UI system because `Local`s persist for the whole
/// app lifetime: once a user logged in once with `boot.autosubmit=true`,
/// logged out, and returned to the login screen, the `Local`-backed
/// flags would still read `true`, and a still-valid `boot.autosubmit`
/// would silently fail to refire. Resetting this resource on
/// [`reset_login_ui_latch`] (run on `OnEnter(AppState::Login)`) lets a
/// re-entry behave the same as a fresh page load without forcing the
/// user to reload.
#[derive(Resource, Default)]
pub struct LoginUiLatch {
    /// Set the first frame the form copies values from `BootParams`.
    /// After that, `BootParams` is ignored so user edits to the form
    /// fields aren't silently overwritten by a re-render.
    pub prefilled: bool,
    /// Set the first frame the form fires the auto-submit. Latched so a
    /// re-render before the [`BeginAuthTask`] entity becomes visible
    /// doesn't double-fire.
    ///
    /// Also the seat of #1230 f19's fix: [`reset_login_ui_latch`] no
    /// longer clears it unconditionally. A boot destination that has
    /// already carried this process into a world
    /// ([`crate::boot_params::BootEntrySpent`]) starts every later visit
    /// to the form pre-latched, so the loading screen's abort and Log out
    /// land on a form that stays put.
    pub autosubmitted: bool,
    /// Whether this page load has a saved session to restore or to be
    /// offered (#1408), answered once per visit to the form rather than
    /// once per frame.
    ///
    /// `oauth::wasm::has_saved_session` reads localStorage and deserialises
    /// a blob; the entry decision (#1227) needs the answer every frame, and
    /// asking the browser sixty times a second for a fact that changes at
    /// most once per visit is not a bargain worth making. Cleared by the
    /// two things that change it mid-visit - "Not you? Sign in differently"
    /// on a resume, and "Forget this sign-in" on an offer.
    pub persisted: Option<bool>,
    /// Set the first frame the idle form gives keyboard focus to the
    /// destination field (#848), so the type-then-Enter reflex works
    /// without a mouse. One-shot so later frames don't steal focus back
    /// from wherever the user tabbed to.
    pub focused: bool,
    /// The field the newest error is about (#1234 f14), armed the frame
    /// [`LoginError`] changes and consumed by whichever field renders it.
    ///
    /// Enter-to-submit fires on `lost_focus()`, so validation runs with the
    /// caret already gone and `focused` already spent - every error left a
    /// keyboard-first user with no focused widget at all. For a PDS or
    /// relay error the fold naming the field is shut as well, which is the
    /// case #1229 f1 cares about: the account server IS a login input, and
    /// a non-Bluesky identity's only route to a working sign-in is through
    /// it.
    pub error_focus: Option<ErrorField>,
}

/// Reset the [`LoginUiLatch`] when the app (re)enters
/// [`crate::state::AppState::Login`]. Fires on initial state entry too,
/// which is harmless: the resource starts at default already. The
/// load-bearing case is the *re-entry* after logout - the pre-fill and
/// the focus one-shot must behave as they would on a fresh page load.
///
/// The auto-submit half is the exception (#1230 f19). `AppState::Login`
/// is re-entered by exactly two escape hatches - the loading screen's
/// "Back to login" and the toolbar's Log out - and re-arming the
/// auto-submit there sent a link visitor straight back into the flow they
/// were escaping, which for a dead destination meant killing the app was
/// the only exit. Once [`crate::boot_params::BootEntrySpent`] exists the
/// latch comes back already fired, so the form pre-fills (a retry is still
/// one click) and stays put.
///
/// It also forgets a link card's Unchecked answer (#1977), so the owner is
/// asked again on this visit to the form rather than left unanswerable for
/// the rest of the process. A definite answer stays.
pub fn reset_login_ui_latch(
    mut latch: ResMut<LoginUiLatch>,
    spent: Option<Res<crate::boot_params::BootEntrySpent>>,
    label: Option<ResMut<entry::DestinationLabel>>,
) {
    *latch = LoginUiLatch {
        autosubmitted: spent.is_some(),
        ..LoginUiLatch::default()
    };
    if let Some(mut label) = label
        && label.check == entry::OwnerCheck::Answered(Err(crate::guest::GuestRefusal::Unchecked))
    {
        label.check = entry::OwnerCheck::NotAsked;
    }
}

/// `OnEnter(Login)`: put the loading gate's refusal on the card (#1967) - a
/// guest whose world could not be opened lands here, by the abort's own
/// teardown, and reads why. The refusal is the domain's
/// ([`crate::loading::LoadingRefused`]); the card's error is this layer's.
/// Taken once: the resource is dropped, so a later visit to the form does
/// not show it again.
pub(crate) fn show_loading_refusal(
    mut commands: Commands,
    refused: Option<Res<crate::loading::LoadingRefused>>,
    mut login_error: ResMut<LoginError>,
) {
    let Some(refused) = refused else {
        return;
    };
    login_error.0 = Some(refused.0.clone());
    commands.remove_resource::<crate::loading::LoadingRefused>();
}

/// Native-only bundle of the loopback-listener resources [`login_ui`]
/// needs for the browser-waiting state (#847): presence of the receiver
/// marks the stretch between browser launch and callback, the server
/// handle powers *Cancel*, and the retained URL powers *Copy login URL*.
/// Bundled as a [`SystemParam`] struct to stay clear of Bevy's 16-param
/// `IntoSystem` ceiling, which already bites `login_ui` (see
/// [`posts::retry_fetch`]).
#[cfg(not(target_arch = "wasm32"))]
#[derive(SystemParam)]
pub struct NativeWaitState<'w> {
    receiver: Option<Res<'w, oauth::NativeCallbackReceiver>>,
    server: Option<ResMut<'w, oauth::NativeCallbackServerRes>>,
    auth_url: Option<Res<'w, oauth::NativeAuthUrl>>,
}

/// WASM-only bundle for the persisted-session resume state (#847): the
/// in-flight [`wasm_resume::ResumeAuthTask`]s, so [`login_ui`] can show
/// "Resuming session…" instead of a fully-clickable form racing the
/// resume, plus the escape hatch that cancels it.
#[cfg(target_arch = "wasm32")]
#[derive(SystemParam)]
pub struct WasmResumeState<'w, 's> {
    resume_tasks: Query<'w, 's, Entity, With<wasm_resume::ResumeAuthTask>>,
    /// The resume one-shot, so the Retry button on a recoverable failure
    /// can re-arm it without touching the saved session (#1228 f6) - and so
    /// the Continue button can re-arm it once this tab has claimed the
    /// account it offers (#1408).
    latch: ResMut<'w, wasm_resume::ResumeLatch>,
    /// Whose session is being resumed, and where it lands (#1229 f10).
    identity: Option<Res<'w, entry::ResumeIdentity>>,
    /// A saved session this tab was offered rather than signed into
    /// (#1408): the account behind the "Continue as @alice" button.
    offer: Option<Res<'w, entry::OfferedSession>>,
}

/// The things the login card needs beside its form state and its sign-in
/// tasks, bundled because `login_ui` sits one parameter under Bevy's
/// 16-param `IntoSystem` ceiling and #1227 and #1234 both wanted that slot.
///
/// `label` is the verified name for a landmark link's destination (#1227
/// f250), `clipboard` is where "Copy login URL" reports what it actually
/// did (#1234 f8), `settings` carries the login screen's own theme picker
/// (#1276 f39), `guest_tasks`, `visit` and `next_state` are the door's
/// preflight in flight and its hand-over (#1969), and `worlds` is the door's
/// worlds to visit (#1984): unrelated to each other,
/// related only in that none justifies the last free slot on its own.
#[derive(SystemParam)]
pub struct LoginCardDeps<'w, 's> {
    label: Res<'w, entry::DestinationLabel>,
    /// A visit without signing in being checked (#1969): the card shows that
    /// it is checking, with a Cancel, instead of the form's buttons.
    guest_tasks: Query<'w, 's, Entity, With<guest::GuestBeginTask>>,
    /// A visit already installed, and a state change already asked for: the
    /// frame after an admitted preflight lands, which is not idle (#1969).
    visit: Option<Res<'w, crate::guest::GuestVisit>>,
    next_state: Res<'w, NextState<crate::state::AppState>>,
    /// Native-only: "Copy login URL" is the fallback for a browser that
    /// would not open, and wasm has no such failure to recover from - the
    /// tab IS the browser.
    #[cfg(not(target_arch = "wasm32"))]
    clipboard: Res<'w, crate::boot_params::ClipboardQueue>,
    /// The theme, for the picker at the foot of the card (#1276 f39).
    ///
    /// Written through the guarded-dirty idiom like every other writer of
    /// this resource: the widget gets a LOCAL and the write-back happens on
    /// a real change, or the prefs debounce would re-save for every frame
    /// the login screen is on screen. `no_widget_writes_straight_through_a_
    /// resmut` sees a bundled `ResMut` since #1276 f39 and will say so.
    settings: ResMut<'w, crate::state::LocalSettings>,
    /// A guest who chose to sign in from a visit (#1971): the world to fill
    /// the field with, and the spot the sign-in brings them back to.
    guest_sign_in: Option<Res<'w, crate::guest::GuestSignIn>>,
    /// The door's worlds to visit (#1984): whether the card has wanted them
    /// this showing, and the ones the owner's labels let it show.
    worlds: ResMut<'w, worlds::DoorWorlds>,
}

#[derive(Clone)]
pub struct LoginFormState {
    pds: String,
    relay_host: String,
    target_did: String,
}

impl Default for LoginFormState {
    fn default() -> Self {
        Self {
            pds: crate::config::login::DEFAULT_PDS.into(),
            relay_host: crate::config::login::DEFAULT_RELAY_HOST.into(),
            target_did: crate::config::login::DEFAULT_TARGET_DID.into(),
        }
    }
}

/// The hero's two tagline lines (#1349): what a newcomer gets, in words
/// that need no protocol knowledge. Also what `index.html`'s
/// `og:description` says, joined by a dash - the two are asserted equal
/// in `hero_copy::the_hero_and_the_page_description_agree`, because they had
/// drifted apart once already (the HTML said "shared", the app did not).
pub(crate) const HERO_LINE_1: &str = "A free and open creative virtual world.";
pub(crate) const HERO_LINE_2: &str = "Build yours, then walk into your friends'.";

#[allow(clippy::too_many_arguments)]
pub fn login_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    mut form: Local<LoginFormState>,
    mut latch: ResMut<LoginUiLatch>,
    boot: Option<Res<BootParams>>,
    login_error: Res<LoginError>,
    oauth_client: Res<OauthClientRes>,
    begin_tasks: Query<Entity, With<BeginAuthTask>>,
    complete_tasks: Query<Entity, With<CompleteAuthTask>>,
    mut feed: ResMut<LoginPostFeed>,
    theme: Res<crate::ui::theme::CurrentTheme>,
    attract: Option<Res<crate::attract::AttractScene>>,
    terrain_mesh: Query<(), With<crate::terrain::TerrainMesh>>,
    mut card: LoginCardDeps,
    #[cfg(not(target_arch = "wasm32"))] mut native: NativeWaitState,
    #[cfg(target_arch = "wasm32")] mut wasm: WasmResumeState,
) {
    // First-frame pre-fill from URL/CLI boot params. Done as a one-shot
    // (`latch.prefilled`) so a subsequent re-render does not stomp on
    // edits the user made after landing on the form. `pds` / `relay`
    // fall back to the form defaults when not provided so an empty boot
    // input behaves identically to the prior release.
    //
    // The form is a `Local` and lives for the process, so a re-entry after
    // logout starts by clearing the destination (#1204): the hint says
    // "blank for your own world", and the previous session's typed
    // friend - or the previous USER's, on a shared machine - must not be
    // a routing decision nobody made this time. The PDS / relay fields
    // are operator config and keep their values.
    if !latch.prefilled {
        form.target_did = crate::config::login::DEFAULT_TARGET_DID.into();
        if let Some(boot) = boot.as_deref()
            && boot.is_any()
        {
            if let Some(did) = &boot.target_did {
                form.target_did = did.clone();
            }
            if let Some(pds) = &boot.pds {
                form.pds = pds.clone();
            }
            if let Some(relay) = &boot.relay {
                form.relay_host = relay.clone();
            }
        }
        // A guest signing in from a visit (#1971): the world they were in,
        // ahead of the link the tab was opened on - that link has had its
        // turn, and this is where the guest chose to come back to.
        if let Some(sign_in) = card.guest_sign_in.as_deref() {
            form.target_did = sign_in.room_did.clone();
        }
        latch.prefilled = true;
    }
    // Arm the error's field the frame the error lands (#1234 f14), not
    // every frame it is shown - a caret that keeps snapping back would be
    // worse than one that never moves. Read from the sentence the user is
    // SHOWN, which is where the pipeline stages acquire "(under
    // Advanced)"; the raw chain names no field.
    if login_error.is_changed() {
        latch.error_focus = login_error
            .0
            .as_deref()
            .map(|raw| errors::error_field(&errors::friendly_login_error(raw).0))
            .filter(|field| *field != ErrorField::None);
    }
    // egui `Context` is Arc-backed, so cloning it is cheap and lets us
    // paint the hero and both cards from this one system without holding
    // a `&mut EguiContexts` borrow across the `.show()` calls.
    let ctx = contexts.ctx_mut().unwrap().clone();

    use crate::config::ui::login as cfg;

    // Full-screen sky gradient behind everything (#896) - without it the
    // login screen floats over the raw `ClearColor`, which reads as an
    // unfinished tool rather than the doorway to a world. Once the
    // attract backdrop's demo world (#897) has a terrain mesh to show,
    // the gradient steps aside and the world takes over.
    let world_backdrop_visible = attract.is_some() && !terrain_mesh.is_empty();
    if !world_backdrop_visible {
        paint_backdrop(&ctx, &theme.0);
    }

    let screen = ctx.content_rect();

    // Hero wordmark + tagline, centred. Mirrors the HTML loading
    // screen's teal wordmark so loading → login reads as
    // one continuous brand surface instead of a visual-language reset.
    //
    // The hero carries its own contrast guarantee - a translucent panel
    // of the theme's window fill - over BOTH backdrops (#1258 f237).
    // It used to be chromeless over the flat gradient, on the reasoning
    // that those were "colours the theme already vouches for"; the
    // measurement said otherwise. In the light palette the 32 pt
    // wordmark in `theme.accent` sat at 2.08:1 over its own sky and the
    // 15 pt taglines at 3.12:1, both failing even the large-text
    // threshold. Over the frame they are 4.6:1 and 5.7:1 - and this is
    // the screen a user meets before they have a theme picker.
    let hero_frame = egui::Frame::new()
        .fill(theme.0.window_fill.gamma_multiply(HERO_FRAME_ALPHA))
        .corner_radius(10.0)
        .inner_margin(12.0);
    let hero = egui::Area::new(egui::Id::new("login-hero"))
        .anchor(
            egui::Align2::CENTER_TOP,
            [0.0, screen.height() * cfg::HERO_TOP_FRAC],
        )
        .show(&ctx, |ui| {
            hero_frame.show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("SYMBIOS OVERLANDS")
                            .size(cfg::WORDMARK_TEXT_SIZE)
                            .strong()
                            .color(theme.0.accent),
                    );
                    ui.add_space(6.0);
                    // Two labels, not one wrapping label (#898): a wrap
                    // just before the final word orphaned "friends." on
                    // its own line, and each label centres itself.
                    //
                    // What the lines say (#1349): the promise, not the
                    // mechanism. A newcomer does not know what "seeded"
                    // or "ATProto" buys them; a world of their own and
                    // their friends' worlds a doorway away, they do.
                    ui.label(
                        egui::RichText::new(HERO_LINE_1)
                            .size(cfg::TAGLINE_TEXT_SIZE)
                            .color(theme.0.text_weak),
                    );
                    ui.label(
                        egui::RichText::new(HERO_LINE_2)
                            .size(cfg::TAGLINE_TEXT_SIZE)
                            .color(theme.0.text_weak),
                    );
                });
            });
        });

    // Card-pair geometry, computed fresh from the live screen rect each
    // frame: the pair centres as a group, cards shrink on cramped
    // viewports, and the feed card drops underneath the login card when
    // the two can't sit side by side.
    let margin2 = 2.0 * cfg::CARD_INNER_MARGIN;
    let max_card_w = (screen.width() - 2.0 * cfg::EDGE_PAD - margin2).max(120.0);
    let login_w = cfg::CARD_WIDTH.min(max_card_w);
    let feed_w = cfg::FEED_CARD_WIDTH.min(max_card_w);
    let login_outer = login_w + margin2;
    let feed_outer = feed_w + margin2;
    let pair_w = login_outer + cfg::CARD_GUTTER + feed_outer;
    let stacked = pair_w + 2.0 * cfg::EDGE_PAD > screen.width();
    let cards_top =
        (screen.height() * cfg::CARDS_TOP_FRAC).max(hero.response.rect.bottom() + cfg::CARD_GUTTER);
    let login_x = if stacked {
        screen.center().x - login_outer / 2.0
    } else {
        screen.center().x - pair_w / 2.0
    };

    let login_resp = egui::Area::new(egui::Id::new("login-card"))
        .fixed_pos(egui::pos2(login_x, cards_top))
        .show(&ctx, |ui| {
            // How far egui slid the card up this frame, as it does when the
            // card was taller than the room below `cards_top`. The worlds
            // list measures its room from where the card was placed, not
            // from where it slid to, so a slide cannot feed a taller list
            // (#1984).
            let slide = (cards_top - ui.max_rect().top()).max(0.0);
            card_frame(&theme.0).show(ui, |ui| {
                ui.set_width(login_w);
                let redirecting = !begin_tasks.is_empty();
                let completing = !complete_tasks.is_empty();
                // Target-specific third busy state (#847): on native, the
                // stretch between browser launch and loopback callback; on
                // WASM, the silent persisted-session resume that used to
                // hide behind a fully-clickable form.
                #[cfg(not(target_arch = "wasm32"))]
                let waiting = native.receiver.is_some();
                #[cfg(target_arch = "wasm32")]
                let waiting = !wasm.resume_tasks.is_empty();
                // Any of the three is a sign-in that will install an account
                // when it lands, so the door stays shut while one runs
                // (#1969): landing during a visit, it would install that
                // account over the visit.
                let sign_in_in_flight = redirecting || completing || waiting;
                // The fourth busy state: a visit without signing in is being
                // checked (#1969).
                let visiting = !card.guest_tasks.is_empty();
                // The frame after an admitted preflight: the task is gone,
                // but the visit is installed and the move to Loading is
                // pending. Drawing the buttons then would let a press start
                // a sign-in on top of the visit.
                let handing_over = card.visit.is_some()
                    || !matches!(*card.next_state, NextState::Unchanged);
                let idle = guest::card_idle(sign_in_in_flight, visiting, handing_over);

                // This browser has a saved session and this tab has signed
                // in as nobody (#1408): OFFER it, above the form, rather
                // than resuming it behind the person's back. Taking the
                // offer claims that account for this tab and re-arms
                // `check_wasm_resume`, which then restores it exactly as a
                // reload would; ignoring it and signing in below is what
                // makes a second tab a second account.
                #[cfg(target_arch = "wasm32")]
                if idle
                    && let Some(offer) = wasm.offer.as_deref().cloned()
                {
                    // Full width so it is unmissable, but not the accent
                    // fill the Enter button carries: on this screen the
                    // primary action is still "go", and two identical
                    // primaries would make the person choose between
                    // buttons instead of between accounts.
                    let take = ui.add_sized(
                        [ui.available_width(), cfg::ENTER_BUTTON_HEIGHT],
                        egui::Button::new(
                            egui::RichText::new(entry::continue_label(&offer.handle)).strong(),
                        ),
                    );
                    if take.clicked() {
                        oauth::wasm::claim_session(&offer.did);
                        commands.remove_resource::<entry::OfferedSession>();
                        // The guest's spot rides "Continue as" only while the
                        // field still names the guest's world (#1971), as it
                        // rides a fresh sign-in.
                        if guest::continue_drops_sign_in(
                            card.guest_sign_in.as_deref(),
                            &form.target_did,
                        ) {
                            // The visit's bests still go to the account
                            // (#1994), wherever it arrives.
                            let to = offer.did.clone();
                            commands.queue(move |world: &mut World| {
                                crate::prefs::carry_guest_bests(world, &to);
                            });
                            commands.remove_resource::<crate::guest::GuestSignIn>();
                            crate::guest::forget_sign_in_spot();
                        }
                        wasm.latch.rearm();
                    }
                    if ui
                        .button(entry::forget_label(&offer.handle))
                        .on_hover_text(
                            "Removes this browser's saved sign-in for that account. \
                             Anything open in another tab keeps running.",
                        )
                        .clicked()
                    {
                        oauth::wasm::forget_offered_session(&offer.did);
                        commands.remove_resource::<entry::OfferedSession>();
                        latch.persisted = Some(false);
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                }

                // The account server is a login INPUT, not decoration
                // (#1229 f1): `begin_authorization` discovers the
                // authorization server from the typed PDS rather than from
                // the user's identity, so an account that does not live on
                // bsky.social is sent to bsky.social's login page, which
                // cannot sign it in. The only visible copy said "Bluesky",
                // and the one field that fixes it sat inside a collapsed
                // fold labelled with protocol jargon. Both halves are named
                // here, and a `discover_server:` failure now opens that fold
                // itself (#1234 f14).
                ui.label(
                    egui::RichText::new(
                        "Sign in with your Bluesky account, or any ATProto account.",
                    )
                    .color(theme.0.text_weak),
                );
                ui.label(
                    egui::RichText::new(
                        "Not on bsky.social? Set your account server under Advanced.",
                    )
                    .small()
                    .color(theme.0.text_weak),
                );
                ui.add_space(10.0);

                // What, if anything, the boot params get to do (#1227
                // f250/f294, #1230 f19). One pure decision, read here and
                // acted on in three places: this card, the Advanced fold
                // below, and the submit at the bottom.
                //
                // On WASM a saved session is preferred over any of it:
                // `check_wasm_resume` skips the OAuth redirect entirely and
                // already applies the URL `did=` override, so doing anything
                // here would spawn a second, competing auth task. An OFFER
                // counts (#1408): it is not resuming by itself, but the
                // Continue button above applies that same override, and
                // auto-submitting a fresh login over a card that is asking
                // which account to use would answer the question for the
                // person.
                #[cfg(target_arch = "wasm32")]
                let has_persisted = *latch
                    .persisted
                    .get_or_insert_with(oauth::wasm::has_saved_session);
                #[cfg(not(target_arch = "wasm32"))]
                let has_persisted = false;
                // A guest signing in from a visit makes the plan Idle (#1971):
                // the sign-in leads, no link is named or checked, and
                // nothing submits by itself.
                let plan = entry::card_plan(
                    boot.as_deref(),
                    card.guest_sign_in.is_some(),
                    latch.autosubmitted,
                    has_persisted,
                );
                let boot_did = boot.as_deref().and_then(|b| b.target_did.as_deref());
                // The link's destination, named - and named through the same
                // ladder the roster row and the chat author tag use, so the
                // stranger reads "@alice.bsky.social" here and recognises it
                // everywhere afterwards. The verified handle only once the
                // owner is known to be open to guests (#1977): until then,
                // only what the link carries. Held under the form's own
                // reading of the link, as the lookup holds it.
                let link_key = boot_did
                    .map(|raw| entry::destination_key(raw).unwrap_or_else(|| raw.to_string()));
                let destination_name = link_key.as_deref().map(|key| card.label.link_name(key));
                let owner_check = link_key
                    .as_deref()
                    .map(|key| card.label.check_for(key))
                    .unwrap_or_default();
                let overrides = boot
                    .as_deref()
                    .and_then(|b| entry::override_warning(b.pds.as_deref(), b.relay.as_deref()));

                // A link's card: the frame below is drawn, and the door's
                // worlds to visit never are (#1984).
                let link_card = matches!(plan, crate::boot_params::EntryPlan::Confirm)
                    && link_key.is_some();
                // The confirmation card that replaced the first-frame
                // auto-submit (#1227 f250). A landmark link's recipient is by
                // definition somebody who has never seen this app; they were
                // being sent to an OAuth consent screen before being told
                // whose world the link points at or what the app is.
                //
                // An owner who is not open to guests is not named at all
                // (#1977): the lead says so instead (`guest::link_card`).
                if matches!(plan, crate::boot_params::EntryPlan::Confirm)
                    && let (Some(key), Some(name)) = (link_key.as_deref(), destination_name.as_deref())
                {
                    let (lead, _) = guest::link_card(owner_check, None, false);
                    let text = guest::lead_text(&lead, name, card.label.is_resolving(key));
                    link_frame(ui, &text, guest::frame_note(&lead), &theme.0);
                    ui.add_space(8.0);
                }
                // A guest signing in from a visit is told where the sign-in
                // brings them (#1971) - while the field still names that
                // world, which is exactly while `guest::entry_pose` carries
                // the spot.
                if let Some(note) = card
                    .guest_sign_in
                    .as_deref()
                    .and_then(|sign_in| guest::sign_in_note(sign_in, &form.target_did))
                {
                    return_note(ui, note, &theme.0);
                    ui.add_space(8.0);
                }
                // The security half (#1227 f294). `pds=` and `relay=` arrive
                // in the same query string as the destination and are used
                // verbatim - the first becomes the authorization server the
                // browser is navigated to, the second carries every chat
                // line, transform and gift envelope of the session - and
                // both were rendered inside a fold that is collapsed by
                // default. Named, in warn amber, above a fold that opens
                // itself.
                if let Some(warning) = &overrides {
                    ui.colored_label(theme.0.status.warn, warning);
                    ui.add_space(8.0);
                }

                // Enter-to-submit (#848): a field that just lost focus to the
                // Enter key reads as "I'm done typing - go". Which field
                // decides what it presses (#1969): see `guest::enter_presses`.
                let enter_on = |resp: &egui::Response| {
                    resp.lost_focus() && resp.ctx.input(|i| i.key_pressed(egui::Key::Enter))
                };
                let mut enter_in_destination = false;
                let mut enter_in_advanced = false;

                ui.label(egui::RichText::new("Destination").strong());
                // A stable id (#1971): the field's auto id counts the widgets
                // drawn above it, and the guest's return note above comes
                // and goes with the field's own text - so the first edit that
                // hid it moved the field to a new id, and egui dropped its
                // focus mid-word. Nothing above the Advanced fields changes
                // while one of them has focus, so they keep their auto ids.
                let dest_resp = crate::ui::affordances::text_edit(
                    ui,
                    egui::TextEdit::singleline(&mut form.target_did)
                        .id_salt("login-destination")
                        .hint_text("@friend.bsky.social - blank for your own world")
                        .desired_width(f32::INFINITY),
                );
                enter_in_destination |= enter_on(&dest_resp);
                if !latch.focused {
                    dest_resp.request_focus();
                    latch.focused = true;
                }
                if latch.error_focus == Some(ErrorField::Destination) {
                    dest_resp.request_focus();
                    latch.error_focus = None;
                }

                // The PDS / relay endpoints are operator plumbing nobody
                // should touch on a first login - folded away so the first
                // screen doesn't lead with a bare IP that reads as sketchy.
                // Opened by default when the boot params brought an
                // override with them (#1227 f294) - `default_open`, not
                // `open`, so the user can still fold it away once they have
                // read it. Nothing about a plain login changes.
                //
                // Forced open for the one frame after an error about a
                // field inside it (#1234 f14): `.open(Some(true))` only
                // while `error_focus` names one, so egui's remembered state
                // takes over from the next frame and the fold stays
                // collapsible.
                let force_advanced = latch.error_focus.is_some_and(ErrorField::is_advanced);
                egui::CollapsingHeader::new("Advanced")
                    .default_open(overrides.is_some())
                    .open(force_advanced.then_some(true))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // "Account server", not "ATProto PDS" (#1229
                            // f1): the label is the only thing telling a
                            // non-Bluesky user that this row is what their
                            // sign-in depends on, and a protocol acronym
                            // told them nothing.
                            ui.label("Account server:");
                            let pds = ui.text_edit_singleline(&mut form.pds).on_hover_text(
                                "Where your ATProto account lives - bsky.social for a Bluesky account, or your own host.",
                            );
                            if latch.error_focus == Some(ErrorField::Pds) {
                                pds.request_focus();
                                latch.error_focus = None;
                            }
                            enter_in_advanced |= enter_on(&pds);
                        });
                        ui.horizontal(|ui| {
                            ui.label("P2P Relay Host:");
                            let relay = ui.text_edit_singleline(&mut form.relay_host);
                            if latch.error_focus == Some(ErrorField::Relay) {
                                relay.request_focus();
                                latch.error_focus = None;
                            }
                            enter_in_advanced |= enter_on(&relay);
                        });
                    });

                ui.add_space(8.0);

                // The door (#1969). While the field still names the world a
                // link chose, the card leads with visiting it - one click,
                // and the stranger the link was sent to is in (owner decision
                // 3); signing in is the second button. Otherwise the sign-in
                // leads, and "Visit without signing in" stands beside it,
                // going wherever the field says. A link that names an
                // account server or a relay leads with the sign-in, which
                // is the only thing that reads them.
                let link_name = matches!(plan, crate::boot_params::EntryPlan::Confirm)
                    .then_some(boot_did)
                    .flatten()
                    .filter(|did| guest::same_destination(&form.target_did, did))
                    .and(destination_name.as_deref());
                let link_signs_in = boot
                    .as_deref()
                    .is_some_and(|b| b.pds.is_some() || b.relay.is_some());
                let (_, buttons) = guest::link_card(owner_check, link_name, link_signs_in);
                let door = guest::door(&form.target_did, sign_in_in_flight);
                let enter = guest::enter_presses(
                    buttons[0].0,
                    enter_in_destination,
                    enter_in_advanced,
                );

                let mut begin_now = false;
                let mut visit_now = false;
                if idle {
                    // The primary call to action - full card width, oversized,
                    // and filled with the identity accent (#855, teal - was a
                    // one-off green) so it reads as *the* thing to do on the
                    // login screen rather than a peer of the text fields - and
                    // the second choice under it. Enter-to-submit (#848)
                    // presses the primary from Destination, and the sign-in
                    // from an Advanced field (`guest::enter_presses`).
                    let (sign_in, visit) = card_buttons_ui(ui, &buttons, enter, &theme.0);
                    begin_now |= sign_in;
                    visit_now |= visit;
                    // Auto-submit, now only where a human at this machine
                    // typed the destination themselves and has not already
                    // spent it (`entry_plan`): `--did` signs in, `--did
                    // --guest` visits. A link never gets here. Still latched
                    // on `latch.autosubmitted` so we never double-fire if the
                    // form re-renders before the task spawns.
                    match plan {
                        crate::boot_params::EntryPlan::Auto => {
                            begin_now = true;
                            latch.autosubmitted = true;
                        }
                        crate::boot_params::EntryPlan::AutoGuest => {
                            visit_now = true;
                            latch.autosubmitted = true;
                        }
                        crate::boot_params::EntryPlan::Idle
                        | crate::boot_params::EntryPlan::Confirm => {}
                    }
                } else if visiting || handing_over {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(guest::CHECKING_LINE);
                    });
                    // No Cancel once the visit is handing over: it has
                    // started, and the screen is going.
                    if visiting && ui.button("Cancel").clicked() {
                        // Dropping the task stops it on native; on the web
                        // the requests behind it run to their end anyway.
                        // Discarding is still safe: the answer has nowhere
                        // to land, because only the poll of a live task
                        // starts a visit, and this one is despawned.
                        for e in card.guest_tasks.iter() {
                            commands.entity(e).despawn();
                        }
                        commands.insert_resource(LoginError(None));
                    }
                } else if completing {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Completing authentication…");
                    });
                    // Escape hatch for a hung exchange (#848). The
                    // authorization code is single-use, so a cancelled
                    // exchange can't be resumed - the user just starts a
                    // fresh login, which is exactly what the form offers.
                    if ui.button("Cancel").clicked() {
                        for e in complete_tasks.iter() {
                            commands.entity(e).despawn();
                        }
                        // Ended on purpose: nothing for a later load to
                        // explain (#1719).
                        crate::oauth::end_sign_in_exchange();
                        commands.insert_resource(LoginError(None));
                    }
                } else if redirecting {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Contacting your data server…");
                    });
                    if ui.button("Cancel").clicked() {
                        // Dropping the task aborts the discovery round-trip.
                        for e in begin_tasks.iter() {
                            commands.entity(e).despawn();
                        }
                        commands.insert_resource(LoginError(None));
                    }
                } else {
                    // `waiting` - the target-specific stretch.
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Complete the login in your browser…");
                        });
                        // The other half of #1234 f7. Cancel-then-Enter
                        // leaves an older consent tab open, and approving
                        // it is refused - correctly - by a listener bound
                        // to a newer `state`. The browser now says so; this
                        // is the same fact on the surface that is still
                        // spinning, so the two agree.
                        ui.label(
                            egui::RichText::new(
                                "More than one login tab open? Finish in the newest one.",
                            )
                            .small()
                            .color(theme.0.text_weak),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("Cancel").clicked() {
                                // Shut the loopback listener down promptly
                                // (frees the port for the next attempt) and
                                // drop the rest of the attempt's resources.
                                if let Some(server) = native.server.as_mut()
                                    && let Some(mut handle) = server.0.take()
                                {
                                    handle.shutdown();
                                }
                                commands.remove_resource::<oauth::NativeCallbackReceiver>();
                                commands.remove_resource::<oauth::NativeCallbackServerRes>();
                                commands.remove_resource::<oauth::NativePendingAuthRes>();
                                commands.remove_resource::<oauth::NativeAuthUrl>();
                                commands.insert_resource(LoginError(None));
                            }
                            if let Some(url) = native.auth_url.as_deref()
                                && ui
                                    .button("Copy login URL")
                                    .on_hover_text(
                                        "Paste into any browser on this machine \
                                     to finish signing in",
                                    )
                                    .clicked()
                            {
                                // Through the queue, not `ctx.copy_text`
                                // (#1234 f8). This button is the documented
                                // fallback for "Couldn't open your browser
                                // automatically" - the one moment on this
                                // screen where the user is already in a
                                // failure path - and it reported nothing at
                                // all, success or failure. `ClipboardQueue`
                                // owns both outcomes; `drain_clipboard_outcomes`
                                // and `toast_ui` now run in the Login chain
                                // too, so the answer is on screen.
                                card.clipboard
                                    .copy(&url.0, "Login URL copied - paste it into a browser");
                            }
                        });
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        // Say who, and where (#1229 f10). The blob's handle
                        // was in hand - this very path logs it - while the
                        // card asked an identity question without the
                        // identity, which on a shared laptop is answerable
                        // only from inside somebody else's world.
                        let handle = wasm
                            .identity
                            .as_deref()
                            .map(|i| i.handle.clone())
                            .unwrap_or_default();
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(entry::resuming_line(&handle));
                        });
                        if let Some(target) = wasm
                            .identity
                            .as_deref()
                            .and_then(|i| entry::resume_destination(&i.did, &i.target_did))
                        {
                            ui.label(
                                egui::RichText::new(entry::destination_line(
                                    &card.label.name(&target),
                                    card.label.is_resolving(&target),
                                ))
                                .small()
                                .color(theme.0.text_weak),
                            );
                        }
                        ui.add_space(4.0);
                        if ui.button(entry::not_you_label(&handle)).clicked() {
                            // Cancel the in-flight resume (dropping the task
                            // aborts it), forget the persisted session, and
                            // fall back to the idle form. Latch autosubmit
                            // off so a boot `did=` link doesn't immediately
                            // re-fire a login the user just backed out of.
                            oauth::wasm::clear_persisted();
                            for e in wasm.resume_tasks.iter() {
                                commands.entity(e).despawn();
                            }
                            latch.autosubmitted = true;
                            latch.persisted = Some(false);
                            // The saved session is gone, so its destination
                            // must stop out-ranking the boot params in
                            // `resolve_boot_destination` (#1229 f10).
                            commands.remove_resource::<entry::ResumeIdentity>();
                            commands.insert_resource(LoginError(None));
                        }
                    }
                }
                // The door stays in view while a sign-in runs, shut, saying
                // why (#1969): a web resume landing during a visit would
                // install its account over the visit, and so would any other
                // sign-in.
                if sign_in_in_flight
                    && let Some((_, label)) = buttons
                        .iter()
                        .find(|(action, _)| *action == guest::CardAction::Visit)
                {
                    ui.add_space(4.0);
                    door_button(
                        ui,
                        label,
                        false,
                        guest::door_greyed(sign_in_in_flight),
                        &theme.0,
                    );
                }
                // A visit without signing in (#1969): the door's own answer
                // decides, and a press it refused - a click, Enter, or the
                // shell's `--guest` - puts the reason on the card's error
                // line. No relay host is set: a guest has none.
                if visit_now {
                    match door.clone() {
                        Err(reason) => {
                            commands.insert_resource(LoginError(Some(reason.to_string())));
                        }
                        Ok(destination) => {
                            commands.insert_resource(LoginError(None));
                            // From a guest's sign-in card, a visit to the
                            // same world goes back to the same spot (#1971).
                            let (pos, yaw) = guest::entry_pose(
                                boot.as_deref(),
                                card.guest_sign_in.as_deref(),
                                &form.target_did,
                            );
                            info!("Guest visit: checking destination={destination:?}");
                            guest::spawn_guest_begin_task(&mut commands, destination, pos, yaw);
                        }
                    }
                }
                // Validate at the form (#848) so a blank relay or typo'd
                // destination fails right here with a readable message,
                // instead of minutes later deep in the pipeline.
                if begin_now {
                    match validation::validate_form(&form.pds, &form.relay_host, &form.target_did) {
                        Err(msg) => {
                            commands.insert_resource(LoginError(Some(msg)));
                        }
                        Ok(validated) => {
                            commands.insert_resource(LoginError(None));
                            // Reflect the normalisation (scheme prepended,
                            // stray scheme stripped) back into the form so
                            // what runs is what the user sees.
                            form.pds = validated.pds_url.clone();
                            form.relay_host = validated.relay_host.clone();
                            // The spot a guest signs in from, or the
                            // link's - each while the field still names its
                            // world (#1971).
                            let (entry_pos, entry_yaw) = guest::entry_pose(
                                boot.as_deref(),
                                card.guest_sign_in.as_deref(),
                                &form.target_did,
                            );
                            info!(
                                "OAuth begin: pds={} relay={} destination={:?}",
                                validated.pds_url, validated.relay_host, validated.destination
                            );
                            commands.insert_resource(RelayHost(validated.relay_host.clone()));

                            let client = oauth_client.0.clone();
                            let pool = bevy::tasks::IoTaskPool::get();
                            let task = pool.spawn(async move {
                                let validation::ValidatedForm {
                                    pds_url,
                                    relay_host,
                                    destination,
                                } = validated;
                                let fut = async move {
                                    let target_did = match destination {
                                        validation::Destination::Home => String::new(),
                                        validation::Destination::Did(did) => did,
                                        // An @handle destination resolves to a
                                        // DID up front - a typo fails in one
                                        // round-trip with a spelling hint,
                                        // instead of burning the post-login
                                        // record-fetch retry budget.
                                        validation::Destination::Handle(handle) => {
                                            let http = crate::config::http::default_client();
                                            crate::pds::resolve_handle(&http, &handle).await?
                                        }
                                    };
                                    let (auth_url, mut pending) = oauth::begin_authorization(
                                        &client,
                                        &pds_url,
                                        &relay_host,
                                        &target_did,
                                    )
                                    .await?;
                                    // Carry the spawn pose across the OAuth
                                    // redirect - the AS strips our query params, so
                                    // this is the only path that survives.
                                    pending.target_pos = entry_pos;
                                    pending.target_yaw_deg = entry_yaw;
                                    Ok::<_, String>((auth_url, pending))
                                };
                                crate::config::http::run_or(
                                    fut,
                                    Err(crate::config::http::timed_out("authorization request")),
                                )
                                .await
                            });
                            commands.spawn(BeginAuthTask(task));
                        }
                    }
                }

                if let Some(err) = &login_error.0 {
                    let (friendly, details) = errors::friendly_login_error(err);
                    ui.colored_label(crate::ui::theme::current(ui.ctx()).status.error, friendly);
                    if let Some(raw) = details {
                        ui.collapsing("Details", |ui| {
                            // Body, not `.small()` (#1259 f243): this is
                            // the raw error chain, opened by somebody who
                            // is already stuck and about to paste it
                            // somewhere. It was the smallest type on the
                            // screen.
                            ui.label(raw);
                        });
                    }
                    // The cheap retry the copy has always promised (#1228
                    // f6). A relay outage is the likeliest transient failure
                    // on this screen, and until now "try again" meant the
                    // whole OAuth dance - consent page, wasm bundle reload -
                    // to reach the same call. With the saved session still in
                    // hand, re-arming the one-shot re-runs just the resume.
                    // Only while idle (#1969): a Retry during a preflight
                    // would start a resume that lands over the visit.
                    #[cfg(target_arch = "wasm32")]
                    if idle && errors::resume_retry_offered(err, has_persisted) {
                        ui.add_space(4.0);
                        if ui
                            .button("Retry")
                            .on_hover_text(
                                "Try your saved session again - no need to sign in from scratch",
                            )
                            .clicked()
                        {
                            wasm.latch.rearm();
                            commands.insert_resource(LoginError(None));
                        }
                    }
                }

                // The door's worlds to visit (#1984): where the plain form
                // offers "Visit without signing in", greyed by that button's
                // rule. Below the buttons and the error line, so its arrival -
                // the frame the labels' read answers - moves none of the
                // form's buttons under the pointer. The card asks for the
                // read here; `worlds::start_door_worlds_read` makes it, once
                // per showing, and nothing is drawn until it has answered.
                let offers_plain_door = buttons.iter().any(|(action, label)| {
                    *action == guest::CardAction::Visit && label == guest::VISIT_WITHOUT_SIGNING_IN
                });
                // Not while a page load's own sign-in runs on the web - the
                // silent resume of a saved session (`waiting`) or the return
                // from the authorization server (`completing`): nobody chose
                // the door there, and the list would flash in greyed under
                // "Resuming as…" and ask the AppView on every signed-in
                // reload. A sign-in this card started keeps it greyed, as it
                // keeps the door.
                let page_load_sign_in = cfg!(target_arch = "wasm32") && (waiting || completing);
                let section = if page_load_sign_in {
                    worlds::WorldsSection::Hidden
                } else {
                    worlds::worlds_section(link_card, offers_plain_door, idle, sign_in_in_flight)
                };
                if section != worlds::WorldsSection::Hidden {
                    if !card.worlds.wanted() {
                        card.worlds.want();
                    }
                    let greyed = match section {
                        worlds::WorldsSection::Greyed(reason) => Some(reason),
                        worlds::WorldsSection::Open | worlds::WorldsSection::Hidden => None,
                    };
                    // Its share of the screen, and never past the room the
                    // card's foot needs above the screen's bottom edge.
                    let cap = screen.height() * cfg::WORLDS_MAX_HEIGHT_FRAC;
                    let lowest =
                        screen.bottom() - cfg::EDGE_PAD - cfg::WORLDS_FOOTER_RESERVE - slide;
                    if let Some(did) =
                        worlds_ui(ui, card.worlds.shown(), greyed, cap, lowest, &theme.0)
                    {
                        match worlds::world_press(did, sign_in_in_flight) {
                            Err(reason) => {
                                commands.insert_resource(LoginError(Some(reason.to_string())));
                            }
                            Ok(destination) => {
                                commands.insert_resource(LoginError(None));
                                info!("Guest visit from the door's worlds: checking {did}");
                                // The world's own arrival: no pose.
                                guest::spawn_guest_begin_task(
                                    &mut commands,
                                    destination,
                                    None,
                                    None,
                                );
                            }
                        }
                    }
                }

                // A visitor without an ATProto account needs a path (#848);
                // account creation lives with Bluesky, not us.
                ui.add_space(8.0);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label("New here?");
                    if ui.link("Create a free Bluesky account").clicked() {
                        crate::ui::affordances::open_url_in_browser(crate::config::login::SIGNUP_URL);
                    }
                });

                // The theme picker, on the one screen that had none (#1276
                // f39). High contrast exists "for low-vision use and harsh
                // ambient light" and lived only inside a window gated on
                // `AppState::InGame` - so the single journey a low-vision
                // user has to complete before anything else was the one
                // journey where it could not be turned on.
                //
                // Three labels here rather than registering the whole
                // Settings window for `AppState::Login`, which was the
                // finding's first suggestion. Settings is nine sections and
                // most of them are wrong before sign-in: `muted_people_section`
                // reads `MutedDids`, and `prefs::follow_session_prefs`
                // installs that at the moment a session appears - so a
                // pre-login list is nobody's, and an edit to it would land
                // under whichever account signed in next. That is #1223
                // f292's defect, reintroduced by a registration line.
                // Settings is also a `WindowChrome`-placed window, and the
                // login screen deliberately draws no toolbar and no windows
                // at all: it is two frameless `Area`s centred as a pair.
                //
                // Interface SIZE needs nothing here - `theme::sync_ui_scale`
                // runs unconditionally in `Update`, so Ctrl+plus and
                // Ctrl+minus already work on this screen and are already
                // persisted.
                //
                // Both are the LOGIN SCREEN's pair since #1407, not any
                // account's: nobody is signed in here, so the pick lands in
                // the live `LocalSettings`, and
                // `prefs::mirror_login_screen_settings` carries it into the
                // machine's `LoginScreenSettings`. An account's own pair
                // replaces it at sign-in (a new account starts from it), and
                // it comes back at logout.
                //
                // At the foot of the card and not in a corner of the screen
                // on purpose: the card carries its own contrast guarantee
                // over both backdrops (#1258 f237, #1283, #1284), the pair's
                // geometry is computed from the live screen rect every frame,
                // and a floating control would have to re-earn all of that
                // over a live world backdrop.
                ui.add_space(8.0);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Display:").color(theme.0.text_weak));
                    // Guarded-dirty (#879): the widget gets the local.
                    let mut pick = card.settings.theme;
                    let mut picked = false;
                    for pref in [
                        crate::ui::theme::UserTheme::Dark,
                        crate::ui::theme::UserTheme::Light,
                        crate::ui::theme::UserTheme::HighContrast,
                    ] {
                        picked |= ui
                            .selectable_value(&mut pick, pref, pref.label())
                            .changed();
                    }
                    if picked {
                        card.settings.theme = pick;
                    }
                });
                ui.label(
                    egui::RichText::new(
                        "Applies immediately and is remembered on this device. \
                         Once you are signed in, each account keeps its own \
                         under Settings.",
                    )
                    .small()
                    .color(theme.0.text_weak),
                );
            });
        });

    // Latest #Overlands posts from the configured Bluesky handle, in its
    // own card beside the login card (underneath it when a narrow
    // viewport stacks the pair). The render helper is action-driven so
    // this system owns the side-effects (browser open, fetch retry).
    let feed_pos = if stacked {
        egui::pos2(
            screen.center().x - feed_outer / 2.0,
            login_resp.response.rect.bottom() + cfg::CARD_GUTTER,
        )
    } else {
        egui::pos2(login_x + login_outer + cfg::CARD_GUTTER, cards_top)
    };
    egui::Area::new(egui::Id::new("login-feed-card"))
        .fixed_pos(feed_pos)
        .show(&ctx, |ui| {
            card_frame(&theme.0).show(ui, |ui| {
                ui.set_width(feed_w);
                ui.label(
                    egui::RichText::new(posts::feed_panel_title())
                        .size(cfg::FEED_HEADING_TEXT_SIZE)
                        .strong(),
                );
                ui.label(
                    egui::RichText::new(posts::feed_panel_subtitle())
                        .small()
                        .color(theme.0.text_weak),
                );
                ui.add_space(6.0);
                // Balanced-pair cap: never taller than the height
                // budget, never past the bottom of a short viewport.
                let avail_h =
                    (screen.bottom() - cfg::EDGE_PAD - ui.next_widget_position().y).max(120.0);
                let max_h = (screen.height() * cfg::FEED_MAX_HEIGHT_FRAC).min(avail_h);
                egui::ScrollArea::vertical()
                    .max_height(max_h)
                    // Load-bearing inside an auto-sized `Area` (#898): the
                    // area ui reports only a placeholder available height
                    // (~64 px), and the scroll viewport is `min(available,
                    // max_height)` floored by `min_scrolled_height` - so
                    // without raising that floor to the real budget, the
                    // feed collapses to a 64 px slit. Content shorter than
                    // the budget still auto-shrinks.
                    .min_scrolled_height(max_h)
                    .show(ui, |ui| match posts::render_login_feed_panel(ui, &feed) {
                        posts::LoginFeedAction::None => {}
                        posts::LoginFeedAction::Retry => {
                            posts::retry_fetch(&mut commands, &mut feed);
                        }
                        posts::LoginFeedAction::OpenUrl(url) => {
                            crate::ui::affordances::open_url_in_browser(&url);
                        }
                    });
            });
        });

    // The bottom-right stack: the backdrop control (#978) and the
    // Feedback link (#1291), anchored away from the card pair because
    // neither acts on the login.
    //
    // ONE area holding both, and the whole stack is unconditional. The
    // re-roll chip used to own this corner and the area was gated on
    // `attract.is_some()` - so hanging Feedback inside it would have made
    // a permanent affordance disappear for anyone who turned "Live world
    // backdrop" off in Settings. The backdrop control is what is
    // conditional; the corner is not.
    //
    // Backdrop control: the demo world behind the login screen is a fresh
    // random seed every visit, and it is the first thing the app ever
    // shows of what it makes - so let a visitor roll again on demand
    // instead of reloading the page to see a second one. Shown whenever a
    // demo world is armed and disabled until it is actually on screen.
    // `reroll_attract_scene` holds `AttractScene` across the swap so the
    // chip itself never blinks out; the disabled stretch is the rebuild,
    // and it doubles as the progress cue that the flat gradient alone
    // doesn't give.
    {
        egui::Area::new(egui::Id::new("login-backdrop-reroll"))
            .anchor(egui::Align2::RIGHT_BOTTOM, [-cfg::EDGE_PAD, -cfg::EDGE_PAD])
            .show(&ctx, |ui| {
                card_frame(&theme.0)
                    .inner_margin(cfg::REROLL_INNER_MARGIN)
                    .show(ui, |ui| {
                        // Natural widths, NOT justified to the column
                        // (#1290): "available width" inside an auto-sized
                        // area is last pass's own measurement, so anything
                        // that fills it is feeding a ratchet its own
                        // output. Every button here is `Extend`, and the
                        // area settles at the widest label's width.
                        if attract.is_some() {
                            // `Extend`, never wrap (#1290). An anchored,
                            // auto-sized `Area` offers its content exactly
                            // the width it measured last pass, so a
                            // wrappable two-word chip sits on a knife edge:
                            // the pass that switches palette offers a point
                            // less than high contrast's wider control
                            // stroke needs, the label wraps to "New / worl
                            // / d", the area measures the wrapped width,
                            // and it never recovers. A chip this short has
                            // no business wrapping in either case.
                            let reroll = ui.add_enabled(
                                world_backdrop_visible,
                                egui::Button::new("New world")
                                    .wrap_mode(egui::TextWrapMode::Extend),
                            );
                            let reroll = if world_backdrop_visible {
                                reroll
                                    .on_hover_text("Seed a different world behind the login screen")
                            } else {
                                reroll.on_disabled_hover_text("Building the backdrop world…")
                            };
                            if reroll.clicked() {
                                commands.insert_resource(crate::attract::AttractReroll);
                            }
                        }
                        // Feedback (#1291), below the backdrop control by
                        // the owner's call. The board is itself an ATProto
                        // app, so the account a visitor is about to sign in
                        // with is the one that can post there - which is
                        // why this is worth offering BEFORE they get in,
                        // and not only from the account menu.
                        crate::ui::affordances::external_link_button(
                            ui,
                            "Feedback",
                            crate::config::ui::FEEDBACK_URL,
                            "Report a bug, ask for a feature, or vote on \
                             what other people have asked for",
                        );
                    });
            });
    }
}

/// Opacity of the hero's frame over whichever backdrop is showing. Not
/// 1.0 so the world (or the sky) still reads through it as depth; not
/// lower, because the frame is the hero's whole contrast guarantee -
/// the `hero_contrast` guards measure the text against exactly this
/// blend.
const HERO_FRAME_ALPHA: f32 = 0.85;

/// Full-screen vertical gradient (zenith → horizon) painted on egui's
/// background layer, beneath every `Area`. Colours come from the
/// semantic theme ([`crate::ui::theme::Theme::backdrop_top`] /
/// [`crate::ui::theme::Theme::backdrop_bottom`]) so all three palettes
/// keep their contrast guarantees.
fn paint_backdrop(ctx: &egui::Context, theme: &crate::ui::theme::Theme) {
    let rect = ctx.content_rect();
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), theme.backdrop_top);
    mesh.colored_vertex(rect.right_top(), theme.backdrop_top);
    mesh.colored_vertex(rect.right_bottom(), theme.backdrop_bottom);
    mesh.colored_vertex(rect.left_bottom(), theme.backdrop_bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ctx.layer_painter(egui::LayerId::background())
        .add(egui::Shape::mesh(mesh));
}

/// Shared chrome for the login-screen cards: a rounded, bordered,
/// softly drop-shadowed panel - deliberately *not* an [`egui::Window`],
/// so nothing on the pre-world screen looks draggable or closable.
fn card_frame(theme: &crate::ui::theme::Theme) -> egui::Frame {
    egui::Frame::new()
        .fill(theme.window_fill)
        .stroke(egui::Stroke::new(theme.border_stroke_width, theme.border))
        .corner_radius(crate::config::ui::login::CARD_CORNER_RADIUS)
        .inner_margin(crate::config::ui::login::CARD_INNER_MARGIN)
        .shadow(egui::epaint::Shadow {
            offset: [0, 6],
            blur: 24,
            spread: 0,
            color: egui::Color32::from_black_alpha(80),
        })
}

/// The link's confirmation frame (#1227 f250): its lead line, then `note`,
/// how to go elsewhere instead ([`guest::frame_note`]).
fn link_frame(ui: &mut egui::Ui, lead: &str, note: &str, theme: &crate::ui::theme::Theme) {
    egui::Frame::new()
        .fill(theme.chart_fill)
        .corner_radius(6.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.label(egui::RichText::new(lead).color(theme.text_strong));
            ui.label(egui::RichText::new(note).small().color(theme.text_weak));
        });
}

/// The note on a guest's sign-in card (#1971), in the link frame's look.
fn return_note(ui: &mut egui::Ui, note: &str, theme: &crate::ui::theme::Theme) {
    egui::Frame::new()
        .fill(theme.chart_fill)
        .corner_radius(6.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.label(egui::RichText::new(note).color(theme.text_strong));
        });
}

/// The idle card's buttons, primary first (#1969, #1977), and which was
/// pressed: a click, or Enter where [`guest::enter_presses`] sends it.
/// `(sign in, visit)`.
fn card_buttons_ui(
    ui: &mut egui::Ui,
    buttons: &[(guest::CardAction, String)],
    enter: Option<guest::CardAction>,
    theme: &crate::ui::theme::Theme,
) -> (bool, bool) {
    let (mut sign_in, mut visit) = (false, false);
    for (index, (action, label)) in buttons.iter().enumerate() {
        let primary = index == 0;
        if !primary {
            ui.add_space(4.0);
        }
        // Each button under its action's own id (#1977): when a link card's
        // answer swaps "Visit ..." for "Sign in to enter" in the same slot, a
        // press begun on one cannot complete on the other.
        let clicked = ui
            .push_id(action, |ui| match action {
                guest::CardAction::SignIn => card_button(ui, label, primary, theme).clicked(),
                guest::CardAction::Visit => door_button(ui, label, primary, None, theme).clicked(),
            })
            .inner;
        let pressed = clicked || enter == Some(*action);
        match action {
            guest::CardAction::SignIn => sign_in |= pressed,
            guest::CardAction::Visit => visit |= pressed,
        }
    }
    (sign_in, visit)
}

/// The door's worlds to visit (#1984), when any may be shown: the heading,
/// the line saying who built them, and one full-width row per world - its
/// name, "by @handle", and its line - in a scroll area held to `max_h`, so
/// the card never runs off a short screen. Every row greyed, with `greyed`
/// on its hover, while that is `Some`. The DID of the row pressed.
fn worlds_ui(
    ui: &mut egui::Ui,
    shown: &[worlds::ShownWorld],
    greyed: Option<&'static str>,
    cap: f32,
    lowest: f32,
    theme: &crate::ui::theme::Theme,
) -> Option<&'static str> {
    use crate::config::ui::login as cfg;
    if shown.is_empty() {
        return None;
    }
    // Too little room for two rows, even with the card sliding into the gap
    // under the title, and the section is not drawn at all: a short screen
    // keeps the form, its foot and the title clear, as before the list.
    let rows_room = lowest - ui.next_widget_position().y - cfg::WORLDS_HEAD_HEIGHT;
    if rows_room < cfg::WORLDS_MIN_HEIGHT - cfg::WORLDS_OVERRUN {
        return None;
    }
    let mut pressed = None;
    ui.add_space(8.0);
    ui.separator();
    ui.label(egui::RichText::new(worlds::HEADING).strong());
    ui.label(
        egui::RichText::new(worlds::AGENT_LINE)
            .small()
            .color(theme.text_weak),
    );
    ui.add_space(4.0);
    // At most `cap`, and ending no lower than `lowest`, measured where the
    // list starts: below that the card's foot - the Display row above all -
    // needs the room (#1984). Never fewer than two rows (the check above).
    let max_h = cap
        .min(lowest - ui.next_widget_position().y)
        .max(cfg::WORLDS_MIN_HEIGHT);
    egui::ScrollArea::vertical()
        .id_salt("door-worlds")
        .max_height(max_h)
        // As the feed card's (#898): inside an auto-sized `Area` the offered
        // height is a placeholder, so the floor is the real budget; a list
        // shorter than it still shrinks to fit.
        .min_scrolled_height(max_h)
        .show(ui, |ui| {
            // Justified and left-aligned: each row is the card's width, its
            // text starting at the left edge.
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                for world in shown {
                    let mut job = egui::text::LayoutJob::default();
                    let style = ui.style().clone();
                    for (text, append) in [
                        (
                            egui::RichText::new(world.name)
                                .strong()
                                .color(theme.text_strong),
                            "  ",
                        ),
                        (
                            egui::RichText::new(world.by_line())
                                .small()
                                .color(theme.text_weak),
                            "\n",
                        ),
                        (egui::RichText::new(world.line).small(), ""),
                    ] {
                        text.append_to(
                            &mut job,
                            &style,
                            egui::FontSelection::Default,
                            egui::Align::Min,
                        );
                        if !append.is_empty() {
                            egui::RichText::new(append).small().append_to(
                                &mut job,
                                &style,
                                egui::FontSelection::Default,
                                egui::Align::Min,
                            );
                        }
                    }
                    let clicked = ui
                        .push_id(("door-world", world.did), |ui| {
                            ui.add_enabled_ui(greyed.is_none(), |ui| {
                                ui.add(egui::Button::new(job).wrap())
                            })
                            .inner
                            .on_disabled_hover_text(greyed.unwrap_or_default())
                            .clicked()
                        })
                        .inner;
                    if clicked {
                        pressed = Some(world.did);
                    }
                    ui.add_space(2.0);
                }
            });
        });
    pressed
}

/// One of the card's two buttons (#1969): the primary oversized, full width
/// and filled with the identity accent, the second plain and full width.
fn card_button(
    ui: &mut egui::Ui,
    label: &str,
    primary: bool,
    theme: &crate::ui::theme::Theme,
) -> egui::Response {
    use crate::config::ui::login as cfg;
    if primary {
        ui.add_sized(
            [ui.available_width(), cfg::ENTER_BUTTON_HEIGHT],
            egui::Button::new(
                egui::RichText::new(label)
                    .size(cfg::ENTER_BUTTON_TEXT_SIZE)
                    .strong()
                    .color(theme.accent_fill_text),
            )
            .fill(theme.accent_fill),
        )
    } else {
        ui.add_sized(
            [ui.available_width(), cfg::SECONDARY_BUTTON_HEIGHT],
            egui::Button::new(label),
        )
    }
}

/// The door's button (#1969): [`card_button`], greyed with `greyed` on its
/// hover - only while a sign-in runs ([`guest::door_greyed`]). What the
/// Destination field says never greys it: a press it cannot act on says why
/// on the card's error line.
fn door_button(
    ui: &mut egui::Ui,
    label: &str,
    primary: bool,
    greyed: Option<&'static str>,
    theme: &crate::ui::theme::Theme,
) -> egui::Response {
    ui.add_enabled_ui(greyed.is_none(), |ui| {
        card_button(ui, label, primary, theme)
    })
    .inner
    .on_disabled_hover_text(greyed.unwrap_or_default())
}

/// #1258 f237: the login hero is the only screen a user meets before
/// they can reach the theme picker, so its text owes AA on whatever is
/// behind it - and what is behind it is one of two things, the attract
/// world or [`paint_backdrop`]'s flat gradient.
///
/// Neither is measurable directly (a terrain render, and a gradient
/// whose sampled band depends on where the hero lands), so the guard
/// measures the surface that stands between them and the text: the
/// hero's own frame, composited over the gradient's two ENDPOINTS,
/// which bracket every band it can sample. The world backdrop is
/// darker than the light palette's sky at every point that matters,
/// so the pale end of the gradient is the worst case for both.
#[cfg(test)]
mod hero_contrast {
    use crate::ui::theme::{Theme, composite_over, contrast_ratio};

    /// WCAG AA for normal text. The taglines are 15 pt, the wordmark 32
    /// pt (large text, 3:1) - held to the stricter figure because both
    /// clear it and a regression should be loud.
    const AA_TEXT: f32 = 4.5;

    #[test]
    fn hero_reads_over_every_backdrop() {
        for (palette, t) in [
            ("dark", Theme::dark()),
            ("light", Theme::light()),
            ("high_contrast", Theme::high_contrast()),
        ] {
            let frame = t.window_fill.gamma_multiply(super::HERO_FRAME_ALPHA);
            for (edge, sky) in [("top", t.backdrop_top), ("bottom", t.backdrop_bottom)] {
                let behind = composite_over(frame, sky);
                let wordmark = contrast_ratio(t.accent, behind);
                assert!(
                    wordmark >= AA_TEXT,
                    "{palette}: wordmark is {wordmark:.2}:1 over the {edge} of the backdrop"
                );
                let tagline = contrast_ratio(t.text_weak, behind);
                assert!(
                    tagline >= AA_TEXT,
                    "{palette}: tagline is {tagline:.2}:1 over the {edge} of the backdrop"
                );
            }
        }
    }

    /// The frame is the guarantee, so it may not become a no-op: an
    /// alpha at 1.0 would hide the world it sits on, and the unframed
    /// arm this replaced is what let the light wordmark ship at 2.08:1.
    #[test]
    fn the_hero_frame_is_translucent_and_present() {
        const { assert!(super::HERO_FRAME_ALPHA > 0.5 && super::HERO_FRAME_ALPHA < 1.0) };
        let fill = Theme::light()
            .window_fill
            .gamma_multiply(super::HERO_FRAME_ALPHA);
        assert!(fill.a() < 255, "the hero frame stopped being translucent");
    }
}

/// Source-scanning guards for the two WASM-only login paths (#1228).
///
/// `wasm_resume` is not compiled on native, so nothing else in the test
/// suite can see it at all - and the defects here are both *absences*: a
/// missing timeout wrapper and a `Local<bool>` that cannot be re-armed.
/// Reading the source is the idiom `oauth::service_token` already uses for
/// a property that is about the code rather than a value it produces.
#[cfg(test)]
mod wasm_path_guards {
    /// The body of a top-level `fn` whose signature starts with `head`.
    fn body_of<'a>(source: &'a str, head: &str) -> &'a str {
        source
            .split_once(head)
            .unwrap_or_else(|| panic!("no `{head}` in this file any more"))
            .1
            .split_once("\n}\n")
            .expect("a brace-balanced body")
            .0
    }

    /// THE SEQUENCE (#1228 f3): an owner returns after a few hours on a
    /// flaky network. The persisted access token has expired, so the resume
    /// awaits `refresh_session` - and the wasm reqwest client routes through
    /// the browser's fetch API, which exposes no timeout controls and has no
    /// idle-body limit. The screen sits on "Resuming your previous session…"
    /// forever, with a button that forgets the saved session as its only
    /// exit.
    ///
    /// These are the two spawn sites this module's doc says never drift, and
    /// the bound #1129 introduced is exactly what they drifted on: the fresh
    /// login got it, the resume - the common path of the deployed target -
    /// did not.
    #[test]
    fn both_login_spawn_sites_bound_their_futures() {
        for (file, source, head) in [
            (
                "complete.rs",
                include_str!("complete.rs"),
                "pub(super) fn spawn_complete_task(",
            ),
            (
                "wasm_resume.rs",
                include_str!("wasm_resume.rs"),
                "fn spawn_resume_task(",
            ),
        ] {
            assert!(
                body_of(source, head).contains("http::run_or"),
                "{file}: every fetch site is bounded on both targets (#1129)"
            );
        }
    }

    /// THE SEQUENCE (#1228 f6): the relay is down. The resume fails with
    /// copy promising a retry, but the one-shot that drives it was a
    /// `Local<bool>` - spent for the rest of the page load - so the only
    /// affordance left re-ran the entire OAuth redirect, consent page and
    /// wasm bundle reload included, to reach the same failing call.
    #[test]
    fn the_resume_one_shot_can_be_rearmed_without_forgetting_the_session() {
        let source = include_str!("wasm_resume.rs");
        let body = body_of(source, "pub fn check_wasm_resume(");
        assert!(
            body.contains("ResMut<ResumeLatch>"),
            "the resume latch must be a Resource a Retry click can reach"
        );
        assert!(
            !body.contains("Local<bool>"),
            "a Local is spent for the whole page load - that was the defect"
        );
        // And the button that re-arms it must not be the one that clears
        // the blob: those are the two different exits.
        let card = include_str!("mod.rs");
        assert!(card.contains("wasm.latch.rearm()"), "no Retry wiring");
        let retry_block = card
            .split_once("errors::resume_retry_offered(")
            .expect("the retry gate is read in the card")
            .1
            .split_once("wasm.latch.rearm()")
            .expect("just asserted")
            .0;
        assert!(
            !retry_block.contains("clear_persisted"),
            "Retry must keep the saved session - forgetting it is the OTHER \
             button, and having only that one was the defect"
        );
    }

    /// **The link card names through `link_name`** (#1977, L5): the
    /// stretch of `login_ui` that names a link's destination - its frame
    /// and its buttons - reads the label through `link_name`, which shows a
    /// verified handle only for an admitted owner, and never through `name`,
    /// which shows it regardless.
    #[test]
    fn the_link_card_names_its_destination_through_link_name() {
        let body = crate::ui::fonts::glyph_coverage_tests::code_only(body_of(
            include_str!("mod.rs"),
            "pub fn login_ui(",
        ));
        let confirm = body
            .split_once("let link_key")
            .expect("login_ui keys the link's destination")
            .1
            .split_once("guest::enter_presses(")
            .expect("and then decides what Enter presses")
            .0;
        assert!(confirm.contains("card.label.link_name("), "{confirm}");
        assert!(!confirm.contains("card.label.name("), "{confirm}");
    }

    /// **No resume starts over a visit being checked** (#1969, L7). Both
    /// halves are wasm-only and so invisible to the rest of the suite: the
    /// one-shot waits, unspent, while a preflight exists, and the card's
    /// Retry is offered only while the card is idle.
    #[test]
    fn no_resume_starts_while_the_doors_preflight_runs() {
        let body = body_of(include_str!("wasm_resume.rs"), "pub fn check_wasm_resume(");
        let (before_spend, _) = body
            .split_once("latch.spent = true;")
            .expect("the one-shot spends its latch");
        let waits = before_spend
            .split_once("if !guest_tasks.is_empty() {")
            .expect("check_wasm_resume no longer waits for the door's preflight")
            .1
            .trim_start();
        assert!(waits.starts_with("return;"), "it waits by returning early");
        assert!(body.contains("With<super::guest::GuestBeginTask>"));
        let card = body_of(include_str!("mod.rs"), "pub fn login_ui(");
        assert!(
            card.contains("if idle && errors::resume_retry_offered("),
            "the Retry is offered outside idle"
        );
    }

    /// **The spot rides every way in from a guest's sign-in card** (#1971).
    /// A fresh sign-in puts `guest::entry_pose` into `PendingAuth` - on the
    /// web the only thing that survives the redirect, on native what the
    /// loopback exchange lands with - and a visit from the card takes the
    /// same pose; "Continue as" lays `entry::resume_override` over the
    /// saved session, so the restored session lands on the guest's world and
    /// spot - once its click has let the spot go where the field names
    /// another world. The resume half is wasm-only and so invisible to the
    /// rest of the suite.
    #[test]
    fn a_guests_spot_rides_every_way_in() {
        let card = crate::ui::fonts::glyph_coverage_tests::code_only(body_of(
            include_str!("mod.rs"),
            "pub fn login_ui(",
        ));
        let begin = card
            .split_once("if begin_now {")
            .expect("the card begins a sign-in")
            .1;
        let pose = begin
            .split_once("let (entry_pos, entry_yaw) = guest::entry_pose(")
            .expect("the sign-in no longer takes its pose from entry_pose")
            .1
            .split_once(");")
            .expect("a closed call")
            .0;
        assert!(pose.contains("card.guest_sign_in.as_deref()"), "{pose}");
        assert!(begin.contains("pending.target_pos = entry_pos;"));
        assert!(begin.contains("pending.target_yaw_deg = entry_yaw;"));
        let visit = card
            .split_once("if visit_now {")
            .expect("the card begins a visit")
            .1
            .split_once("if begin_now {")
            .expect("before the sign-in")
            .0;
        assert!(
            visit.contains("guest::entry_pose(") && visit.contains("card.guest_sign_in.as_deref()"),
            "a visit from the card no longer takes the guest's spot"
        );
        assert!(!card.contains("visit_pose("), "a second pose rule");

        // "Continue as" lets the guest's spot go first once the field names
        // another world, by the pure decision a native test pins
        // (`guest::tests::continue_follows_the_field`).
        let take = card
            .split_once("if take.clicked() {")
            .expect("the Continue button is wired in the card")
            .1
            .split_once("wasm.latch.rearm()")
            .expect("and re-arms the resume")
            .0;
        let drops = take
            .split_once("if guest::continue_drops_sign_in(")
            .expect("Continue no longer asks whether the field still names the guest's world")
            .1;
        assert!(
            drops.contains("card.guest_sign_in.as_deref()") && drops.contains("&form.target_did"),
            "{drops}"
        );
        assert!(
            drops.contains("commands.remove_resource::<crate::guest::GuestSignIn>();"),
            "{drops}"
        );

        let resume = crate::ui::fonts::glyph_coverage_tests::code_only(body_of(
            include_str!("wasm_resume.rs"),
            "pub fn check_wasm_resume(",
        ));
        assert!(resume.contains("guest_sign_in: Option<Res<crate::guest::GuestSignIn>>"));
        assert!(
            resume.contains(
                "super::entry::resume_override(boot.as_deref(), guest_sign_in.as_deref())"
            ),
            "the resume no longer lays the guest's spot over the blob"
        );
        assert!(resume.contains("blob.target_did = did;"));
        let spawn = resume
            .split_once("spawn_resume_task(")
            .expect("the resume spawns its task")
            .1;
        assert!(
            spawn.contains("override_pos,") && spawn.contains("override_yaw,"),
            "the resume does not land on the override's pose"
        );
    }

    /// THE SEQUENCE (#1408): a second tab, opened to run a second account.
    /// It is OFFERED the account the browser used last rather than signed
    /// into it, so the tab that is already running keeps its session.
    ///
    /// Two halves, both wasm-only and so invisible to the rest of the
    /// suite. The offer arm must not spawn the resume it is declining to
    /// make; and the Continue button must claim the account for this tab
    /// before re-arming the one-shot, or `check_wasm_resume` would find the
    /// same "this tab is nobody" state, offer it again, and the button
    /// would do nothing at all.
    #[test]
    fn an_offered_session_is_not_resumed_until_the_tab_claims_it() {
        let source = include_str!("wasm_resume.rs");
        let offer_arm = source
            .split_once("SavedSession::Offer(blob)) => {")
            .expect("the offer arm is where the decision is made")
            .1
            .split_once("None => return,")
            .expect("the arms end at the empty case")
            .0;
        assert!(
            offer_arm.contains("OfferedSession"),
            "an offer has to reach the card, or it is just a silent refusal to resume"
        );
        assert!(
            !offer_arm.contains("spawn_resume_task"),
            "offering is precisely NOT resuming - the whole point of #1408"
        );

        let card = include_str!("mod.rs");
        let take = card
            .split_once("if take.clicked() {")
            .expect("the Continue button is wired in the card")
            .1
            .split_once("\n                    }")
            .expect("a brace-balanced arm")
            .0;
        assert!(
            take.contains("claim_session"),
            "taking the offer must make the account THIS TAB's, or the \
             re-armed one-shot only offers it again"
        );
        assert!(
            take.contains("latch.rearm()"),
            "and must re-arm the one-shot that does the restoring"
        );
    }
}

#[cfg(test)]
mod link_card_paint_tests {
    //! What a link's card PAINTS for each answer of the owner's opt-out
    //! check (#1977): one frame of the card's own frame and buttons, read
    //! back from the painted text and the AccessKit tree.
    use super::entry::OwnerCheck;
    use super::guest;
    use super::{card_buttons_ui, link_frame};
    use crate::guest::GuestRefusal;
    use crate::ui::headless::Headless as _;
    use bevy_egui::egui;

    /// The link's DID, whose handle `alice.bsky.social` the lookup verified.
    const LINK_DID: &str = "did:plc:z72i7hdynmk6r22z27h6tvur";

    /// One frame of a link card for `check`, the link naming [`LINK_DID`]
    /// and the label holding its verified handle, named as `login_ui` names
    /// it (`DestinationLabel::link_name`): the painted texts and the
    /// AccessKit button labels.
    fn paint(check: OwnerCheck) -> (Vec<String>, Vec<String>) {
        let label = super::entry::DestinationLabel {
            did: LINK_DID.into(),
            state: super::entry::LabelState::Named("alice.bsky.social".into()),
            check,
        };
        let name = label.link_name(LINK_DID);
        let (lead, _) = guest::link_card(check, None, false);
        let (_, buttons) = guest::link_card(check, Some(&name), false);
        let note = guest::frame_note(&lead);
        let lead = guest::lead_text(&lead, &name, label.is_resolving(LINK_DID));
        let theme = crate::ui::theme::Theme::dark();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(480.0, 400.0),
            )),
            ..Default::default()
        };
        let output = ctx.run_headless(input, |ui| {
            link_frame(ui, &lead, note, &theme);
            card_buttons_ui(ui, &buttons, None, &theme);
        });
        fn texts_of(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        texts_of(shape, out);
                    }
                }
                _ => {}
            }
        }
        let mut painted = Vec::new();
        for clipped in &output.shapes {
            texts_of(&clipped.shape, &mut painted);
        }
        // Top to bottom: the tree's own order is not the drawing order.
        let mut named_buttons: Vec<(f64, String)> = output
            .platform_output
            .accesskit_update
            .map(|update| {
                update
                    .nodes
                    .iter()
                    .filter(|(_, node)| node.role() == egui::accesskit::Role::Button)
                    .filter_map(|(_, node)| Some((node.bounds()?.y0, node.label()?.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        named_buttons.sort_by(|a, b| a.0.total_cmp(&b.0));
        (
            painted,
            named_buttons.into_iter().map(|(_, label)| label).collect(),
        )
    }

    /// **An opted-out owner's link card names nobody** (#1977): neither the
    /// handle nor any resolved name is painted or announced, the line says
    /// the world opens only after signing in, and the one button is the
    /// sign-in.
    #[test]
    fn an_opted_out_link_card_names_nobody_and_offers_only_the_sign_in() {
        let (painted, buttons) = paint(OwnerCheck::Answered(Err(GuestRefusal::OptedOut)));
        for text in painted.iter().chain(&buttons) {
            assert!(!text.contains("alice"), "named the owner: {text}");
        }
        assert!(
            painted
                .iter()
                .any(|t| t == "A link to a world that opens only after signing in."),
            "{painted:?}"
        );
        assert_eq!(buttons, vec!["Sign in to enter".to_string()]);
    }

    /// The premise: an admitted owner's card names them, as before.
    #[test]
    fn an_admitted_link_card_names_the_owner() {
        let (painted, buttons) = paint(OwnerCheck::Answered(Ok(())));
        assert!(
            painted
                .iter()
                .any(|t| t == "You're heading to @alice.bsky.social's world."),
            "{painted:?}"
        );
        assert_eq!(
            buttons,
            vec![
                "Visit @alice.bsky.social's world".to_string(),
                "Sign in to enter".to_string()
            ]
        );
    }

    /// **An owner who could not be checked keeps a door that names nobody**
    /// (#1977): "Visit this world", whose press runs the preflight that
    /// checks again, beside the sign-in.
    #[test]
    fn an_unchecked_link_card_keeps_visit_this_world() {
        let (painted, buttons) = paint(OwnerCheck::Answered(Err(GuestRefusal::Unchecked)));
        for text in painted.iter().chain(&buttons) {
            assert!(!text.contains("alice"), "named the owner: {text}");
        }
        assert_eq!(
            buttons,
            vec![
                "Visit this world".to_string(),
                "Sign in to enter".to_string()
            ]
        );
    }

    /// **While the check runs the card names nobody beyond the link**
    /// (#1977, L5): the pending lead and the door carry only the link's own
    /// DID, though the label already holds a verified handle.
    #[test]
    fn a_pending_link_card_names_nobody_beyond_what_the_link_carries() {
        let (painted, buttons) = paint(OwnerCheck::Checking);
        for text in painted.iter().chain(&buttons) {
            assert!(!text.contains("alice"), "named the owner: {text}");
        }
        assert!(
            painted
                .iter()
                .any(|t| t == "You're heading to did:plc:z72i7hdy… - checking who that is…"),
            "{painted:?}"
        );
        assert_eq!(buttons[0], "Visit did:plc:z72i7hdy…'s world");
    }

    /// A deactivated or suspended owner's card says so in its own words,
    /// names nobody, and offers only the sign-in.
    #[test]
    fn a_gone_owners_link_card_says_why_and_offers_only_the_sign_in() {
        for (gone, line) in [
            (
                GuestRefusal::Deactivated,
                "The account that owns this world is deactivated.",
            ),
            (
                GuestRefusal::Suspended,
                "The account that owns this world has been suspended.",
            ),
        ] {
            let (painted, buttons) = paint(OwnerCheck::Answered(Err(gone)));
            assert!(painted.iter().any(|t| t == line), "{painted:?}");
            assert!(
                !painted
                    .iter()
                    .any(|t| t.contains("A link chose this destination")),
                "{painted:?}"
            );
            assert!(!painted.iter().any(|t| t.contains("alice")), "{painted:?}");
            assert_eq!(buttons, vec!["Sign in to enter".to_string()], "{gone:?}");
        }
    }
}

#[cfg(test)]
mod readme_promise_tests {
    //! The README's promises, each tied to the code that keeps it: visiting
    //! without an account (#1233 f267, turned round by #1969), the photo
    //! entry (#1974), and that no generative AI model is in the app (#1965).
    //!
    //! Until the door existed the README had to say a landmark link needed
    //! an account: a friend quoted "anyone can drop into a specific spot in
    //! someone else's world" at somebody, who clicked it and was asked to
    //! authorise an app against a Bluesky account they did not have. Now the
    //! link opens without one, and the README says so - which is only true
    //! while the card's code reaches the preflight and the preflight reaches
    //! the guest installer. Guarded here because prose is what drifted.

    use crate::ui::fonts::glyph_coverage_tests::code_only;

    const README: &str = include_str!("../../../README.md");

    /// The body of the top-level `fn` whose signature starts with `head`,
    /// comments and literals blanked: what the function DOES, not what its
    /// comments say it does.
    fn code_of(source: &str, head: &str) -> String {
        let body = source
            .split_once(head)
            .unwrap_or_else(|| panic!("no `{head}` any more"))
            .1
            .split_once("\n}\n")
            .expect("a brace-balanced body")
            .0;
        code_only(body)
    }

    /// The landmark-link paragraph from its "Shareable landmark links" on.
    fn landmark_paragraph() -> &'static str {
        README
            .split_once("Shareable landmark links")
            .expect("the landmark-link sentence is still in the README")
            .1
            .split("\n\n")
            .next()
            .expect("its paragraph")
    }

    /// (a) **The link opens without an account, and the code says so too.**
    /// The landmark sentence promises it; the card's `login_ui` spawns the
    /// door's preflight (in code, not in a comment), the preflight is a
    /// `GuestBeginTask`, and its poll starts the visit through
    /// `install_guest_visit` - the installer that brings no identity.
    #[test]
    fn the_readme_promises_a_link_opens_without_an_account_and_the_card_has_the_door() {
        let paragraph = landmark_paragraph()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let sentence = paragraph.split('.').next().expect("its first sentence");
        assert!(
            sentence.contains("without an account"),
            "the landmark sentence must say the link opens without an account: {sentence}"
        );
        assert!(
            !sentence.contains("ATProto account"),
            "the landmark sentence still says an account is needed: {sentence}"
        );

        let card = code_of(include_str!("mod.rs"), "pub fn login_ui(");
        assert!(
            card.contains("guest::spawn_guest_begin_task("),
            "login_ui no longer spawns the door's preflight"
        );
        let guest = include_str!("guest.rs");
        assert!(
            code_of(guest, "pub(crate) fn spawn_guest_begin_task(")
                .contains("commands.spawn(GuestBeginTask("),
            "the preflight is no longer a GuestBeginTask"
        );
        assert!(
            code_of(guest, "pub fn poll_guest_begin_task(").contains("install_guest_visit("),
            "the preflight's poll no longer starts the visit through install_guest_visit"
        );
    }

    /// (b) **The README names the limits**: a guest walks alone, nothing is
    /// saved, outside pictures and sounds stay off unless switched on for
    /// the visit, and an owner who opted out is not open. "Alone" and
    /// "nothing saved" are true by construction - the guest installer brings
    /// no session and no relay - and A1's test pins that construction, so it
    /// must still exist for the sentence to stand.
    #[test]
    fn the_readme_names_a_guests_limits_and_the_installer_test_backs_them() {
        // One space between words: the README wraps its lines anywhere.
        let paragraph = landmark_paragraph()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for (needle, limit) in [
            ("walks alone", "a guest meets nobody"),
            (
                "nothing they build or change is saved",
                "a guest saves nothing",
            ),
            (
                "Settings for the visit",
                "outside media is off unless switched on",
            ),
            ("not open to guests", "an owner who opted out is closed"),
        ] {
            assert!(
                paragraph.contains(needle),
                "the README no longer says {limit} ({needle:?}): {paragraph}"
            );
        }
        let logout = include_str!("../logout.rs");
        let backing = logout
            .split_once("fn the_guest_installer_installs_no_identity_and_no_relay()")
            .expect("A1's no-identity, no-relay test is gone, and the README's limits with it")
            .0;
        assert!(
            backing.trim_end().ends_with("#[test]"),
            "A1's no-identity, no-relay test is no longer a test"
        );
    }

    /// (c) **The photo sentence names a menu entry that exists** (#1974).
    /// The README tells a reader to choose "Take a photo" in the account
    /// menu or a guest's; that is only true while the sentence quotes the
    /// entry's own label and both chips' menus draw it - in code, not in a
    /// comment - through the one `photo_item`, which shows that label.
    #[test]
    fn the_readme_photo_sentence_names_the_menu_entry_both_chips_draw() {
        let entry = crate::ui::photo::TAKE_A_PHOTO;
        let paragraph = landmark_paragraph()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let quoted = format!("\"{entry}\"");
        let sentence = paragraph
            .split(". ")
            .find(|s| s.contains(&quoted))
            .unwrap_or_else(|| panic!("no README sentence quotes the menu entry {quoted}"));
        for needle in ["account menu", "guest's"] {
            assert!(
                sentence.contains(needle),
                "the photo sentence no longer says where the entry is ({needle:?}): {sentence}"
            );
        }

        let toolbar = include_str!("../toolbar.rs");
        // A method: its body ends at the first close brace at its own indent.
        let item = toolbar
            .split_once("    fn photo_item(")
            .expect("no `photo_item` any more")
            .1
            .split_once("\n    }\n")
            .expect("a brace-balanced method")
            .0;
        assert!(
            code_only(item).contains("photo::TAKE_A_PHOTO"),
            "photo_item no longer shows the entry's label"
        );
        for chip in ["fn guest_chip(", "pub fn toolbar_ui("] {
            let body = code_of(toolbar, chip);
            assert!(
                body.contains(".photo_item("),
                "`{chip}` no longer draws the photo entry"
            );
        }
    }

    /// Libraries that run AI models, by exact crate name: the frameworks and
    /// runtimes that can run a generative model, and the bindings to the
    /// common local language and speech engines.
    const INFERENCE_CRATES: &[&str] = &[
        "burn",
        "candle-core",
        "kalosm",
        "llm",
        "mistralrs",
        "onnxruntime",
        "ort",
        "rten",
        "rust-bert",
        "tch",
        "tensorflow",
        "torch-sys",
        "tract-core",
        "whisper-rs",
        "wonnx",
    ];

    /// The same, by family prefix, for the ones that come in many crates.
    const INFERENCE_FAMILIES: &[&str] = &[
        "burn-",
        "candle-",
        "llama-cpp",
        "llama_cpp",
        "mistralrs-",
        "ort-",
        "tract-",
    ];

    /// (d) **No AI model runs in the app** (#1965). The README says no
    /// generative AI model makes the app's images, shapes or sounds; that
    /// stays true while no library that runs AI models is in the build.
    /// `Cargo.lock` is the whole workspace's resolution - every member, every
    /// feature, every target - so a crate on the lists above anywhere in it
    /// fails here, until someone has read the README's "What stays free, and
    /// how it is made" and kept the crate out or changed what the README
    /// says. Cargo.lock is not tracked; cargo writes it before it builds any
    /// test.
    #[test]
    fn the_readme_says_no_generative_ai_and_no_inference_crate_is_in_the_build() {
        // One space between words: the README wraps its lines anywhere.
        let readme = README.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            readme.contains("No generative AI model makes the app's images, shapes or sounds."),
            "the README no longer says that no generative AI model makes what the app shows: \
             change this test with it"
        );
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock");
        let lock =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let names: Vec<&str> = lock
            .lines()
            .filter_map(|line| line.strip_prefix("name = \"")?.strip_suffix('"'))
            .collect();
        // The whole tree, not a fragment of it: Overlands resolves to hundreds.
        assert!(
            names.len() > 300,
            "{} read as {} packages",
            path.display(),
            names.len()
        );
        let found: Vec<&str> = names
            .into_iter()
            .filter(|name| {
                INFERENCE_CRATES.contains(name)
                    || INFERENCE_FAMILIES
                        .iter()
                        .any(|family| name.starts_with(*family))
            })
            .collect();
        assert!(
            found.is_empty(),
            "a library that runs AI models is in the build: {found:?}. The README promises \
             that no generative AI model makes the app's images, shapes or sounds - keep the \
             crate out, or change the README's \"What stays free, and how it is made\" and \
             this test together"
        );
    }
}

/// Publish [`crate::attract::LoginActivity`] from this frame's task
/// markers and latch (#1297 step 1) - the ONE writer of that resource,
/// and the `ui::avatar::mirror_rig_hold` shape a third time.
///
/// The attract backdrop used to query [`BeginAuthTask`],
/// [`CompleteAuthTask`], the wasm resume task and [`LoginUiLatch`]
/// itself, which pointed the dependency arrow from the login-screen
/// backdrop into the egui layer. It asked one question of the tasks -
/// is any of them running - and read one flag off the latch, so that is
/// what crosses. The tasks stay here: every spawn and every drain of
/// them is a `ui::login` system.
///
/// `PreUpdate`, unconditionally, and guarded (#879). With no latch at
/// all (a harness that never entered `Login`) the flag reads `false`.
///
/// A visit's preflight counts as a flight too (#1969): the screen hands
/// over to `Loading` when it lands, so a backdrop seeded behind it would be
/// built only to be thrown away.
pub fn mirror_login_activity(
    begin: Query<(), With<BeginAuthTask>>,
    complete: Query<(), With<CompleteAuthTask>>,
    #[cfg(target_arch = "wasm32")] resume: Query<(), With<ResumeAuthTask>>,
    visit: Query<(), With<guest::GuestBeginTask>>,
    latch: Option<Res<LoginUiLatch>>,
    mut activity: ResMut<crate::attract::LoginActivity>,
) {
    #[allow(unused_mut)]
    let mut auth_in_flight = !begin.is_empty() || !complete.is_empty() || !visit.is_empty();
    #[cfg(target_arch = "wasm32")]
    {
        auth_in_flight |= !resume.is_empty();
    }
    let next = crate::attract::LoginActivity {
        auth_in_flight,
        autosubmitted: latch.as_deref().is_some_and(|latch| latch.autosubmitted),
    };
    // Guarded write (#879): an unconditional `*activity = next` would mark
    // the resource changed every frame.
    if *activity != next {
        *activity = next;
    }
}

#[cfg(test)]
mod entry_latch_tests {
    use super::*;
    use crate::boot_params::BootEntrySpent;

    /// **An Unchecked answer is asked again on the next visit to the form**
    /// (#1977, L4); a definite one stays.
    #[test]
    fn entering_the_sign_in_screen_forgets_only_an_unchecked_answer() {
        use crate::guest::GuestRefusal;
        for (held, want) in [
            (
                entry::OwnerCheck::Answered(Err(GuestRefusal::Unchecked)),
                entry::OwnerCheck::NotAsked,
            ),
            (
                entry::OwnerCheck::Answered(Err(GuestRefusal::OptedOut)),
                entry::OwnerCheck::Answered(Err(GuestRefusal::OptedOut)),
            ),
            (
                entry::OwnerCheck::Answered(Ok(())),
                entry::OwnerCheck::Answered(Ok(())),
            ),
        ] {
            let mut world = World::new();
            world.init_resource::<LoginUiLatch>();
            world.insert_resource(entry::DestinationLabel {
                did: "did:plc:owner".into(),
                state: entry::LabelState::Unnamed,
                check: held,
            });
            world
                .run_system_cached(reset_login_ui_latch)
                .expect("the reset runs");
            assert_eq!(
                world.resource::<entry::DestinationLabel>().check,
                want,
                "{held:?}"
            );
        }
    }

    fn latch_after_entering_login(spent: bool) -> LoginUiLatch {
        let mut world = World::new();
        world.insert_resource(LoginUiLatch {
            prefilled: true,
            autosubmitted: true,
            persisted: Some(true),
            focused: true,
            error_focus: Some(ErrorField::Pds),
        });
        if spent {
            world.insert_resource(BootEntrySpent);
        }
        world
            .run_system_cached(reset_login_ui_latch)
            .expect("the latch reset runs");
        world.remove_resource::<LoginUiLatch>().expect("latch")
    }

    /// #1230 f19. The sequence: a link visitor's destination is unreachable,
    /// they press "Back to login" on a loading screen that has been retrying
    /// for minutes (or Log out from the account chip) - and the form
    /// auto-submits the same broken destination the instant it renders.
    /// `AppState::Login` is re-entered by exactly those two escape hatches,
    /// and this reset is what used to re-arm the flow they were escaping.
    ///
    /// Once the boot params have carried somebody into a world, the latch
    /// comes back already fired.
    #[test]
    fn re_entering_login_after_a_completed_login_does_not_rearm_the_auto_submit() {
        let after = latch_after_entering_login(true);
        assert!(
            after.autosubmitted,
            "the escape hatch must land on a form that stays put"
        );
        // Everything else still behaves like a fresh page load - the
        // pre-fill re-runs, so the destination is one click from a retry.
        assert!(!after.prefilled);
        assert!(!after.focused);
        assert!(after.persisted.is_none());
        assert!(
            after.error_focus.is_none(),
            "a fresh visit is not still pointing at the last visit's error"
        );
    }

    /// A cold start has spent nothing, so a `--did` typed at the shell is
    /// still allowed to submit itself.
    #[test]
    fn a_cold_start_still_arms_the_auto_submit() {
        assert!(!latch_after_entering_login(false).autosubmitted);
    }
}

#[cfg(test)]
mod login_activity_tests {
    use super::*;
    use crate::attract::LoginActivity;
    use bevy::ecs::system::RunSystemOnce;

    /// A task that never resolves, on a test-owned one-thread pool: the
    /// mirror asks only whether the marker EXISTS, and a real round-trip
    /// needs a network. Never polled; cancelled when its entity despawns.
    fn pool() -> &'static bevy::tasks::TaskPool {
        static POOL: std::sync::OnceLock<bevy::tasks::TaskPool> = std::sync::OnceLock::new();
        POOL.get_or_init(|| bevy::tasks::TaskPoolBuilder::new().num_threads(1).build())
    }

    fn mirrored(app: &mut App) -> LoginActivity {
        app.world_mut()
            .run_system_once(mirror_login_activity)
            .expect("the mirror runs");
        *app.world().resource::<LoginActivity>()
    }

    /// #1297 step (1), the `RigHold` shape a third time. The attract
    /// backdrop used to query the three task markers and the latch
    /// itself to ask "is this login screen transient?"; now two booleans
    /// cross, and this is the one place the mapping can go wrong. Each
    /// marker on its own must read as in flight, and must RELEASE on
    /// despawn - a latched `true` would hold the demo world off for the
    /// whole login, which is the failure the backdrop's own guards exist
    /// to avoid the other way round.
    #[test]
    fn the_login_activity_mirrors_every_task_marker_and_the_latch_including_absence() {
        let mut app = App::new();
        app.init_resource::<LoginActivity>();

        // No latch and no tasks - nothing is happening.
        assert_eq!(
            mirrored(&mut app),
            LoginActivity::default(),
            "an absent latch and no tasks must read as idle"
        );

        let begin = app
            .world_mut()
            .spawn(BeginAuthTask(pool().spawn(std::future::pending())))
            .id();
        assert!(
            mirrored(&mut app).auth_in_flight,
            "an authorization initiation is in flight"
        );
        app.world_mut().despawn(begin);
        assert!(!mirrored(&mut app).auth_in_flight, "and it releases");

        let complete = app
            .world_mut()
            .spawn(CompleteAuthTask(pool().spawn(std::future::pending())))
            .id();
        assert!(
            mirrored(&mut app).auth_in_flight,
            "a code-to-token exchange is in flight"
        );
        app.world_mut().despawn(complete);
        assert!(!mirrored(&mut app).auth_in_flight, "and it releases");

        // A visit's preflight (#1969): the screen hands over when it lands,
        // so the backdrop must not be seeded behind it.
        let visit = app
            .world_mut()
            .spawn(guest::GuestBeginTask::pending(pool()))
            .id();
        assert!(
            mirrored(&mut app).auth_in_flight,
            "a visit without signing in is being checked"
        );
        app.world_mut().despawn(visit);
        assert!(!mirrored(&mut app).auth_in_flight, "and it releases");

        // The third marker is the persisted-session resume, whose type
        // exists only in the wasm build; the mirror's wasm arm is the same
        // `is_empty()` as the two above and is not reachable from a native
        // test.
        #[cfg(target_arch = "wasm32")]
        {
            let resume = app
                .world_mut()
                .spawn(ResumeAuthTask(pool().spawn(std::future::pending())))
                .id();
            assert!(mirrored(&mut app).auth_in_flight, "a resume is in flight");
            app.world_mut().despawn(resume);
            assert!(!mirrored(&mut app).auth_in_flight, "and it releases");
        }

        // The latch's flag crosses as itself, independent of the tasks.
        app.insert_resource(LoginUiLatch {
            autosubmitted: true,
            ..Default::default()
        });
        assert_eq!(
            mirrored(&mut app),
            LoginActivity {
                auth_in_flight: false,
                autosubmitted: true,
            }
        );
        app.world_mut().resource_mut::<LoginUiLatch>().autosubmitted = false;
        assert!(
            !mirrored(&mut app).autosubmitted,
            "the reset latch reads back"
        );
    }
}

#[cfg(test)]
mod hero_copy {
    //! The login hero and the web page's `og:description` are the same
    //! sentence pair (#1349). They are the two first-impression surfaces a
    //! newcomer meets, and they had drifted once already: the HTML said
    //! "shared worlds", the app said "worlds". `cargo doc` cannot see a
    //! string in an HTML attribute, so this reads the file.

    use super::{HERO_LINE_1, HERO_LINE_2};

    const INDEX_HTML: &str = include_str!("../../../index.html");

    #[test]
    fn the_hero_and_the_page_description_agree() {
        let expect = format!("content=\"{} - {}\"", HERO_LINE_1.trim_end_matches('.'), {
            let mut second = HERO_LINE_2.to_string();
            if let Some(first) = second.get_mut(0..1) {
                first.make_ascii_lowercase();
            }
            second
        });
        assert!(
            INDEX_HTML.contains(&expect),
            "index.html's og:description must be the hero's two lines joined by a dash: {expect}"
        );
    }

    #[test]
    fn the_hero_says_what_a_newcomer_gets_not_how_it_works() {
        for line in [HERO_LINE_1, HERO_LINE_2] {
            for jargon in ["ATProto", "seeded", "peer-to-peer", "PDS", "DID", "WebRTC"] {
                assert!(
                    !line.contains(jargon),
                    "hero line {line:?} leans on the mechanism ({jargon}) instead of the promise"
                );
            }
        }
    }
}

#[cfg(test)]
mod guest_sign_in_card_tests {
    //! The card a guest's sign-in opens (#1971): one frame of the REAL
    //! `login_ui` at a time, beside the REAL destination lookup, read back
    //! from the painted text and the AccessKit tree. Every DID here is
    //! locally minted (`did:attract:`), so neither a visit's preflight nor
    //! the owner check sends a request anywhere.
    use super::guest;
    use crate::boot_params::{BootParams, BootSource, TargetPos};
    use crate::ui::headless::Headless as _;
    use bevy::prelude::*;
    use bevy_egui::egui;

    /// The link the tab was opened on.
    const LINK: &str = "did:attract:link";
    /// The world the guest was visiting.
    const HOST: &str = "did:attract:host";

    /// A landmark link to [`LINK`]: its card is a Confirm card, whose owner
    /// the lookup checks.
    fn link_boot() -> BootParams {
        BootParams {
            target_did: Some(LINK.into()),
            target_pos: Some(TargetPos {
                x: 9.0,
                y: None,
                z: 9.0,
            }),
            target_yaw_deg: Some(180.0),
            autosubmit: true,
            source: BootSource::Link,
            ..BootParams::default()
        }
    }

    /// A shell `--did <LINK> --guest`, not yet spent: its card visits by
    /// itself (`EntryPlan::AutoGuest`).
    fn shell_visit_boot() -> BootParams {
        BootParams {
            source: BootSource::Cli,
            guest: true,
            ..link_boot()
        }
    }

    /// A sign-in screen on `boot`, with `sign_in` when a guest chose to sign
    /// in from a visit.
    struct Card {
        world: World,
        ctx: egui::Context,
        frame: u32,
        /// The card, registered once so its `Local` form lives across
        /// frames as it does in the app.
        card: bevy::ecs::system::SystemId,
        /// The destination lookup, which runs beside it in the app.
        lookup: bevy::ecs::system::SystemId,
        /// The screen the card is drawn on, in points.
        screen: egui::Vec2,
    }

    impl Card {
        fn new(boot: BootParams, sign_in: Option<crate::guest::GuestSignIn>) -> Self {
            bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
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
            ctx.enable_accesskit();
            world.init_resource::<super::LoginUiLatch>();
            world.init_resource::<super::LoginError>();
            world.init_resource::<crate::oauth::OauthClientRes>();
            world.init_resource::<super::LoginPostFeed>();
            world.init_resource::<crate::ui::theme::CurrentTheme>();
            world.init_resource::<super::entry::DestinationLabel>();
            world.init_resource::<NextState<crate::state::AppState>>();
            world.init_resource::<crate::boot_params::ClipboardQueue>();
            world.init_resource::<crate::state::LocalSettings>();
            // Never read here: the start system that would ask the AppView
            // is not run, so the card's worlds stay unasked unless a test
            // settles them.
            world.init_resource::<super::worlds::DoorWorlds>();
            world.insert_resource(boot);
            if let Some(sign_in) = sign_in {
                world.insert_resource(sign_in);
            }
            let card = world.register_system(super::login_ui);
            let lookup = world.register_system(super::entry::resolve_boot_destination);
            Self {
                world,
                ctx,
                frame: 0,
                card,
                lookup,
                screen: egui::vec2(1600.0, 1000.0),
            }
        }

        /// One frame with `events`: the painted text and the buttons' labels,
        /// top to bottom.
        fn frame(&mut self, events: Vec<egui::Event>) -> (Vec<String>, Vec<String>) {
            let (painted, buttons) = self.frame_with_nodes(events);
            (
                painted,
                buttons.into_iter().map(|(label, _, _)| label).collect(),
            )
        }

        /// [`Self::frame`], each button with its centre and whether it is
        /// disabled.
        fn frame_with_nodes(
            &mut self,
            events: Vec<egui::Event>,
        ) -> (Vec<String>, Vec<(String, egui::Pos2, bool)>) {
            fn texts_of(shape: &egui::Shape, out: &mut Vec<String>) {
                match shape {
                    egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
                    egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| texts_of(s, out)),
                    _ => {}
                }
            }
            self.world.run_system(self.lookup).expect("the lookup runs");
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.screen)),
                time: Some(f64::from(self.frame) / 60.0),
                events,
                ..Default::default()
            };
            self.frame += 1;
            let world = &mut self.world;
            let card = self.card;
            let output = self.ctx.run_headless(input, |_| {
                world.run_system(card).expect("the card draws");
            });
            let mut painted = Vec::new();
            for clipped in &output.shapes {
                texts_of(&clipped.shape, &mut painted);
            }
            let mut buttons: Vec<(f64, String, egui::Pos2, bool)> = output
                .platform_output
                .accesskit_update
                .map(|update| {
                    update
                        .nodes
                        .iter()
                        .filter(|(_, node)| node.role() == egui::accesskit::Role::Button)
                        .filter_map(|(_, node)| {
                            let b = node.bounds()?;
                            Some((
                                b.y0,
                                node.label()?.to_string(),
                                egui::pos2(
                                    ((b.x0 + b.x1) / 2.0) as f32,
                                    ((b.y0 + b.y1) / 2.0) as f32,
                                ),
                                node.is_disabled(),
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default();
            buttons.sort_by(|a, b| a.0.total_cmp(&b.0));
            (
                painted,
                buttons
                    .into_iter()
                    .map(|(_, label, at, disabled)| (label, at, disabled))
                    .collect(),
            )
        }

        /// A few frames with nothing pressed; the last one's painted text and
        /// buttons.
        fn settle(&mut self) -> (Vec<String>, Vec<String>) {
            let mut last = self.frame(Vec::new());
            for _ in 0..2 {
                last = self.frame(Vec::new());
            }
            last
        }

        /// Whether anything was started: a sign-in, a visit's preflight.
        fn started(&mut self) -> bool {
            let mut begin = self
                .world
                .query_filtered::<(), With<super::BeginAuthTask>>();
            let mut visit = self
                .world
                .query_filtered::<(), With<guest::GuestBeginTask>>();
            begin.iter(&self.world).count() + visit.iter(&self.world).count() > 0
        }

        /// The destination the lookup last took up.
        fn looked_up(&self) -> &str {
            &self.world.resource::<super::entry::DestinationLabel>().did
        }
    }

    fn here() -> crate::guest::GuestSignIn {
        crate::guest::GuestSignIn {
            room_did: HOST.into(),
            pos: Some(TargetPos {
                x: 1.0,
                y: Some(2.0),
                z: 3.0,
            }),
            yaw_deg: Some(45.0),
            best_times: crate::play::best::BestTimes::default(),
        }
    }

    fn key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// **A guest's sign-in card leads with the sign-in and says it comes
    /// back** (#1971). Opened on a tab a landmark link started, the card
    /// fills the field with the guest's world, not the link's; says
    /// "Signing in brings you back to where you were."; shows no link
    /// sentence and names no link; leads with the sign-in with the door
    /// beside it; and the lookup running beside it neither checks nor looks
    /// up the link (it does both for the same tab without the sign-in,
    /// `the_same_tab_without_a_guests_sign_in_shows_the_links_card`).
    /// Editing the field to another world takes the note away, as it takes
    /// the spot (`guest::entry_pose`).
    #[test]
    fn a_guests_sign_in_card_leads_with_the_sign_in_and_says_it_comes_back() {
        let mut card = Card::new(link_boot(), Some(here()));
        let (painted, buttons) = card.settle();
        assert!(
            painted.iter().any(|t| t == HOST),
            "the field does not name the guest's world: {painted:?}"
        );
        assert!(!painted.iter().any(|t| t.contains(LINK)), "{painted:?}");
        assert!(
            painted
                .iter()
                .any(|t| t == "Signing in brings you back to where you were."),
            "{painted:?}"
        );
        for link in ["A link chose", "You're heading to", "could not check"] {
            assert!(
                !painted.iter().any(|t| t.contains(link)),
                "{link}: {painted:?}"
            );
        }
        assert_eq!(
            buttons
                .iter()
                .filter(|b| *b == "Enter the Overlands" || *b == "Visit without signing in")
                .collect::<Vec<_>>(),
            ["Enter the Overlands", "Visit without signing in"]
        );
        assert_ne!(card.looked_up(), LINK, "the link was looked up");
        assert_eq!(
            card.world
                .resource::<super::entry::DestinationLabel>()
                .check,
            super::entry::OwnerCheck::NotAsked
        );

        // Somewhere else: select the field's text and type another world.
        let events = vec![
            egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            },
            egui::Event::Text("did:attract:other".into()),
        ];
        let _ = card.frame(events);
        let (painted, _) = card.settle();
        assert!(
            painted.iter().any(|t| t == "did:attract:other"),
            "the edit did not land: {painted:?}"
        );
        assert!(
            !painted
                .iter()
                .any(|t| t.starts_with("Signing in brings you back")),
            "{painted:?}"
        );
        assert!(!card.started());
    }

    /// **A guest's sign-in card starts nothing by itself** (#1971), over a
    /// tab whose own card would: a shell `--did --guest` not yet spent
    /// presses the visit by itself on the plain card (the control below),
    /// and on the guest's sign-in card waits for a press.
    ///
    /// Read from the card's own auto-submit latch and its error line, not
    /// only from a started task: any DID the door would let through is one
    /// the preflight looks up over the network, so the boot names a locally
    /// minted world the door refuses - the press still happens, latches,
    /// and says why on the error line, with nothing sent anywhere.
    #[test]
    fn a_guests_sign_in_card_starts_nothing_by_itself() {
        let mut card = Card::new(shell_visit_boot(), Some(here()));
        let _ = card.settle();
        assert!(
            !card.world.resource::<super::LoginUiLatch>().autosubmitted,
            "the guest's card pressed a button by itself"
        );
        assert!(card.world.resource::<super::LoginError>().0.is_none());
        assert!(!card.started(), "the guest's card started something");

        let mut plain = Card::new(shell_visit_boot(), None);
        let _ = plain.settle();
        assert!(
            plain.world.resource::<super::LoginUiLatch>().autosubmitted,
            "the control: the shell's card presses the visit by itself"
        );
        assert_eq!(
            plain.world.resource::<super::LoginError>().0.as_deref(),
            Some(guest::NOT_A_DESTINATION),
            "the control: the door refused the local world it pressed"
        );
    }

    /// **Typing in the field keeps its focus while the note comes and
    /// goes** (#1971). The note above the field follows the field's own
    /// text, so the first Backspace in the pre-filled world hides it; the
    /// field must keep its focus through that - and through typing the world
    /// back in, which shows the note again - or the next keystroke goes
    /// nowhere until a click.
    #[test]
    fn the_field_keeps_its_focus_while_the_note_comes_and_goes() {
        let mut card = Card::new(link_boot(), Some(here()));
        let _ = card.settle();
        let typed = |card: &mut Card, events: Vec<egui::Event>, want: &str, note: bool| {
            let _ = card.frame(events);
            let (painted, _) = card.frame(Vec::new());
            assert!(
                painted.iter().any(|t| t == want),
                "the field does not read {want:?}: {painted:?}"
            );
            assert_eq!(
                painted
                    .iter()
                    .any(|t| t.starts_with("Signing in brings you back")),
                note,
                "{painted:?}"
            );
        };
        // The Backspace hides the note.
        typed(
            &mut card,
            vec![key(egui::Key::Backspace)],
            "did:attract:hos",
            false,
        );
        // The next keystroke still lands.
        typed(
            &mut card,
            vec![egui::Event::Text("x".into())],
            "did:attract:hosx",
            false,
        );
        // Typing the world back in shows the note again...
        typed(
            &mut card,
            vec![key(egui::Key::Backspace)],
            "did:attract:hos",
            false,
        );
        typed(&mut card, vec![egui::Event::Text("t".into())], HOST, true);
        // ...and one more keystroke still lands.
        typed(
            &mut card,
            vec![egui::Event::Text("2".into())],
            "did:attract:host2",
            false,
        );
    }

    /// The premise: the same tab without a guest's sign-in shows the link's
    /// card, sentence and all, and no return note - and the lookup beside
    /// it takes the link up.
    #[test]
    fn the_same_tab_without_a_guests_sign_in_shows_the_links_card() {
        let mut card = Card::new(link_boot(), None);
        let (painted, _) = card.settle();
        assert!(
            painted
                .iter()
                .any(|t| t.contains("A link chose this destination")),
            "{painted:?}"
        );
        assert!(
            !painted
                .iter()
                .any(|t| t.starts_with("Signing in brings you back")),
            "{painted:?}"
        );
        assert_eq!(card.looked_up(), LINK, "the control: the lookup ran");
        assert!(!card.started());
    }

    /// A world on the door's list whose owner is locally minted, so the
    /// preflight a press starts sends no request.
    fn test_world() -> super::worlds::ShownWorld {
        super::worlds::ShownWorld {
            name: "Test Meadow",
            line: "A meadow that exists only in this test.",
            did: "did:attract:meadow",
            handle: "meadow-ai.bsky.social".into(),
        }
    }

    /// A card on `boot` whose worlds' read has answered with [`test_world`].
    fn card_with_worlds(boot: BootParams) -> Card {
        let mut card = Card::new(boot, None);
        card.world
            .insert_resource(super::worlds::DoorWorlds::settled(vec![test_world()]));
        card
    }

    /// The row's button: its label, centre and whether it is disabled.
    fn world_row(card: &mut Card) -> Option<(String, egui::Pos2, bool)> {
        let (_, buttons) = card.frame_with_nodes(Vec::new());
        buttons
            .into_iter()
            .find(|(label, _, _)| label.contains("Test Meadow"))
    }

    fn press(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// The whole roster, as the read would show it.
    fn roster_worlds() -> Vec<super::worlds::ShownWorld> {
        super::worlds::ROSTER
            .iter()
            .map(|world| super::worlds::ShownWorld {
                name: world.name,
                line: world.line,
                did: world.did,
                handle: "someone-ai.bsky.social".into(),
            })
            .collect()
    }

    /// **The worlds list keeps the card on the screen and off the title**
    /// (#1984): with the whole roster listed, the list takes the room left
    /// above the card's foot - which holds the Display row, the only way to
    /// high contrast before signing in (#1276 f39) - and scrolls; it keeps
    /// two rows on a laptop's short browser window, all seven on a tall
    /// screen, and on a shorter screen still it is left out. Never does the
    /// card run past the screen's edge or slide up over the title.
    #[test]
    fn the_worlds_list_keeps_the_card_on_screen_and_off_the_title() {
        for (w, h, least_rows) in [
            (1366.0, 650.0, 2),
            (1440.0, 760.0, 3),
            (1600.0, 1000.0, 7),
            (1280.0, 600.0, 0),
        ] {
            let mut card = Card::new(BootParams::default(), None);
            card.screen = egui::vec2(w, h);
            card.world
                .insert_resource(super::worlds::DoorWorlds::settled(roster_worlds()));
            let _ = card.settle();
            let (painted, _) = card.frame(Vec::new());
            let (_, buttons) = card.frame_with_nodes(Vec::new());
            let rect = |id: &str| {
                card.ctx
                    .memory(|m| m.area_rect(egui::Id::new(id)))
                    .expect("laid out")
            };
            let (login, hero) = (rect("login-card"), rect("login-hero"));
            assert!(
                login.bottom() <= h,
                "{w}x{h}: the card ends at {:.0}",
                login.bottom()
            );
            assert!(
                login.top() >= hero.bottom(),
                "{w}x{h}: the card ({:.0}) covers the title (to {:.0})",
                login.top(),
                hero.bottom()
            );
            assert!(
                buttons
                    .iter()
                    .any(|(label, at, _)| label == "High contrast" && at.y < h),
                "{w}x{h}: no Display row on the screen"
            );
            let display = buttons
                .iter()
                .find(|(label, _, _)| label == "High contrast")
                .map(|(_, at, _)| at.y)
                .expect("the Display row");
            // A row is in view when its centre sits above the list's foot,
            // which lies about 70 px above the Display row's centre: the
            // separator and the "New here?" row come between.
            let rows = buttons
                .iter()
                .filter(|(label, _, _)| label.contains(" by @"))
                .collect::<Vec<_>>();
            let in_view = rows
                .iter()
                .filter(|(_, at, _)| at.y < display - 68.0)
                .count();
            if least_rows == 0 {
                assert!(rows.is_empty(), "{w}x{h}: {} rows drawn", rows.len());
                assert!(
                    !painted.iter().any(|t| t == super::worlds::HEADING),
                    "{w}x{h}: the heading drawn without its rows"
                );
            } else {
                assert!(
                    in_view >= least_rows,
                    "{w}x{h}: {in_view} rows in view, wanted {least_rows}"
                );
            }
        }
    }

    /// **The plain form lists the worlds to visit, below its buttons**
    /// (#1984): the heading, the line saying who built them, and a row
    /// naming the world, its owner's verified handle as "by @handle" and its
    /// line - drawn under "Visit without signing in", so it moves neither
    /// button. The card asks for the read the first frame it would show it.
    #[test]
    fn the_plain_form_lists_the_worlds_to_visit_below_its_buttons() {
        let mut unasked = Card::new(BootParams::default(), None);
        let (painted, _) = unasked.settle();
        assert!(
            unasked
                .world
                .resource::<super::worlds::DoorWorlds>()
                .wanted(),
            "the plain form did not ask for the read"
        );
        assert!(
            !painted.iter().any(|t| t == super::worlds::HEADING),
            "nothing is drawn before the read answers: {painted:?}"
        );

        let mut card = card_with_worlds(BootParams::default());
        let (painted, buttons) = card.settle();
        for text in [super::worlds::HEADING, super::worlds::AGENT_LINE] {
            assert!(painted.iter().any(|t| t == text), "{text}: {painted:?}");
        }
        let row = buttons
            .iter()
            .position(|b| b.contains("Test Meadow"))
            .unwrap_or_else(|| panic!("no row: {buttons:?}"));
        assert!(
            buttons[row].contains("by @meadow-ai.bsky.social"),
            "{buttons:?}"
        );
        assert!(buttons[row].contains("A meadow that exists only in this test."));
        let door = buttons
            .iter()
            .position(|b| b == "Visit without signing in")
            .expect("the plain door");
        assert!(door < row, "the list is not below the buttons: {buttons:?}");
        assert!(
            !world_row(&mut card).expect("the row").2,
            "greyed while idle"
        );
    }

    /// **A link's card has no worlds to visit** (#1984): its door is the
    /// link's, one click, and the list is neither drawn nor read for it.
    #[test]
    fn a_links_card_has_no_worlds_to_visit() {
        let mut card = Card::new(link_boot(), None);
        card.world
            .insert_resource(super::worlds::DoorWorlds::default());
        let (painted, buttons) = card.settle();
        assert!(
            !painted.iter().any(|t| t == super::worlds::HEADING),
            "{painted:?}"
        );
        assert!(
            !card.world.resource::<super::worlds::DoorWorlds>().wanted(),
            "a link's card asked for the read"
        );
        let mut settled = card_with_worlds(link_boot());
        let (painted, buttons_settled) = settled.settle();
        assert!(
            !painted.iter().any(|t| t == super::worlds::HEADING),
            "{painted:?}"
        );
        for list in [&buttons, &buttons_settled] {
            assert!(!list.iter().any(|b| b.contains("Test Meadow")), "{list:?}");
        }
    }

    /// **The rows are greyed while a sign-in runs** (#1984), by the door's
    /// own rule, and a press on one starts nothing.
    #[test]
    fn the_worlds_are_greyed_while_a_sign_in_runs() {
        let mut card = card_with_worlds(BootParams::default());
        let pool = bevy::tasks::IoTaskPool::get();
        card.world.spawn(super::BeginAuthTask(
            pool.spawn(std::future::pending::<super::BeginOutcome>()),
        ));
        let _ = card.settle();
        let (_, at, disabled) = world_row(&mut card).expect("the row stays in view");
        assert!(disabled, "the row is pressable while a sign-in runs");
        let _ = card.frame(vec![egui::Event::PointerMoved(at)]);
        let _ = card.frame(vec![press(at, true)]);
        let _ = card.frame(vec![press(at, false)]);
        let mut visits = card
            .world
            .query_filtered::<(), With<guest::GuestBeginTask>>();
        assert_eq!(
            visits.iter(&card.world).count(),
            0,
            "a greyed row started a visit"
        );
    }

    /// **One press on a row starts a visit to that world through the
    /// door's preflight** (#1984): a `GuestBeginTask`, which - the owner's
    /// opt-out read and admitted - installs the visit into that world's DID,
    /// with no pose.
    #[test]
    fn a_press_on_a_world_visits_it_through_the_preflight() {
        let mut card = card_with_worlds(BootParams::default());
        let _ = card.settle();
        let (_, at, _) = world_row(&mut card).expect("the row");
        let _ = card.frame(vec![egui::Event::PointerMoved(at)]);
        let _ = card.frame(vec![press(at, true)]);
        let _ = card.frame(vec![press(at, false)]);
        assert!(card.started(), "the press started nothing");

        let poll = card.world.register_system(guest::poll_guest_begin_task);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !card
            .world
            .contains_resource::<crate::state::CurrentRoomDid>()
        {
            assert!(
                std::time::Instant::now() < deadline,
                "the preflight never landed"
            );
            card.world.run_system(poll).expect("the poll runs");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(
            card.world.resource::<crate::state::CurrentRoomDid>().0,
            "did:attract:meadow"
        );
        assert!(card.world.contains_resource::<crate::guest::GuestVisit>());
        assert!(
            !card
                .world
                .contains_resource::<crate::state::PendingSpawnPlacement>(),
            "a world on the list lands where it lands anybody"
        );
    }
}
