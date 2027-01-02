//! Drains [`CompleteAuthTask`]s - the `code` → token exchange + service-
//! token round-trip - and installs the resulting session resources.
//! Shared installer [`install_completed_session`] is also called by the
//! WASM resume path so the two pipelines never drift on the post-auth step.
//! [`install_guest_visit`] is the other way into `Loading` (#1966): a visit
//! without an account, sharing only the arrival half ([`install_arrival`]).

use std::marker::PhantomData;
use std::sync::Arc;

use bevy::prelude::*;
use bevy_symbios_multiuser::auth::AtprotoSession;
use bevy_symbios_multiuser::prelude::*;
use bevy_symbios_multiuser::signaller::{TokenSource, TokenSourceRes};
use proto_blue_oauth::OAuthClient;

use crate::oauth::{self, PendingAuth};
use crate::protocol::OverlandsMessage;
use crate::state::{AppState, CurrentRoomDid, PendingSpawnPlacement, RelayHost};

use super::{CompleteAuthTask, CompletedSession, LoginError};

/// Drain finished [`CompleteAuthTask`]s. On success installs the session
/// resources and transitions to `Loading`; on failure surfaces the error
/// into [`LoginError`] so the user can retry.
///
/// An in-game re-authentication (#1214) takes the other branch: with
/// [`SessionExpired`](crate::ui::reauth::SessionExpired) present this is
/// not a login, it is a credential swap under a world that is still
/// standing, so it must not touch `AppState` or the socket config. See
/// [`crate::ui::reauth::install_reauthenticated_session`].
pub fn poll_complete_auth_task(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut CompleteAuthTask)>,
    mut next_state: ResMut<NextState<AppState>>,
    mut login_error: ResMut<LoginError>,
    relay_host: Option<Res<RelayHost>>,
    mut expired: Option<ResMut<crate::ui::reauth::SessionExpired>>,
    reauth_sinks: crate::ui::reauth::ReauthSinks,
) {
    // `ReauthSinks` borrows the three publish-status resources for the whole
    // system, so the re-auth branch consumes it once - hence the `Option`
    // dance rather than a call inside the loop. In practice at most one
    // completion task exists at a time.
    let mut sinks = Some(reauth_sinks);
    for (entity, mut task) in tasks.iter_mut() {
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.0))
        else {
            continue;
        };
        commands.entity(entity).despawn();
        // Answered either way: no interrupted sign-in left to explain (#1719).
        crate::oauth::end_sign_in_exchange();
        match result {
            Ok(completed) => match (expired.as_deref_mut(), sinks.take()) {
                (Some(expired), Some(sinks)) => {
                    // A refusal (the account did not match) leaves the
                    // expired state up with the reason on it, so the modal
                    // can say which account is required.
                    expired.notice = crate::ui::reauth::install_reauthenticated_session(
                        &mut commands,
                        expired,
                        completed,
                        sinks,
                    );
                    if expired.notice.is_some() {
                        expired.dismissed = false;
                    }
                }
                _ => install_completed_session(
                    &mut commands,
                    &mut next_state,
                    completed,
                    relay_host.as_deref(),
                ),
            },
            Err(msg) => {
                warn!("Login failed: {msg}");
                login_error.0 = Some(msg);
            }
        }
    }
}

/// Shared post-auth installation: insert session resources, hand off the
/// optional spawn pose, build the relay socket config, and transition to
/// `Loading`. Used by both fresh-login (`poll_complete_auth_task`) and
/// resume (`poll_resume_task`) so the two paths can never drift on the
/// installation step.
pub(crate) fn install_completed_session(
    commands: &mut Commands,
    next_state: &mut NextState<AppState>,
    completed: CompletedSession,
    relay_host: Option<&RelayHost>,
) {
    let CompletedSession {
        session,
        refresh_ctx,
        service_token,
        room_did,
        spawn_pos,
        spawn_yaw_deg,
    } = completed;
    info!("Authenticated as {} ({})", session.handle, session.did);
    // This tab has an account now, so it has nothing left to be offered
    // (#1408). Dropped here rather than at logout because the offer would
    // otherwise outlive the sign-in that answered it, and the account it
    // names may be signed out by then - leaving the login screen a
    // "Continue as @alice" button that does nothing at all.
    commands.remove_resource::<super::entry::OfferedSession>();
    // Signed in, so no guest visit stands (#1966): the loading gate takes the
    // guest's body and stash instead of the account's while one does.
    commands.remove_resource::<crate::guest::GuestVisit>();
    let relay_url = format!(
        "wss://{}/overlands/{}",
        relay_host.map(|r| r.0.as_str()).unwrap_or(""),
        room_did
    );
    // A guest who signed in from a visit brings its best times (#1994):
    // handed to the prefs layer, for this account, before the arrival takes
    // the spot off.
    let to = session.did.clone();
    commands.queue(move |world: &mut World| crate::prefs::carry_what_a_guest_has(world, &to));
    // A signed-in arrival is where a reload comes back to.
    install_arrival(
        commands,
        next_state,
        room_did,
        spawn_pos,
        spawn_yaw_deg,
        true,
    );
    commands.insert_resource(session);
    commands.insert_resource(refresh_ctx);

    let source = TokenSource::new(Some(service_token));
    commands.insert_resource(TokenSourceRes(source));

    commands.insert_resource(SymbiosMultiuserConfig::<OverlandsMessage> {
        room_url: relay_url,
        ice_servers: crate::config::network::ice_servers(),
        _marker: PhantomData,
    });
}

/// Start a guest visit (#1966): the per-visit [`GuestVisit`] and the arrival,
/// and nothing else. No identity and no relay are installed - no
/// `AtprotoSession`, `OauthRefreshCtx`, `TokenSourceRes`,
/// `SymbiosMultiuserConfig` or `RelayHost` - and any of them an earlier
/// attempt left standing is removed, so nothing a guest does can be saved and
/// nobody is met, by construction.
///
/// The offer a tab was shown ("Continue as @alice") is left standing: a visit
/// answers nothing about the account, and signing in from the guest view
/// still wants it.
///
/// Called by the door's preflight, `guest::poll_guest_begin_task` (#1969),
/// once the visit is admitted.
///
/// [`GuestVisit`]: crate::guest::GuestVisit
pub(crate) fn install_guest_visit(
    commands: &mut Commands,
    next_state: &mut NextState<AppState>,
    room_did: String,
    spawn_pos: Option<crate::boot_params::TargetPos>,
    spawn_yaw_deg: Option<f32>,
) {
    let did = crate::guest::guest_did(chrono::Utc::now().timestamp_millis());
    info!("Visiting {room_did} as a guest ({did})");
    // A sign-in that failed or was cancelled on the form, or a web resume
    // whose refresh token had expired, leaves a `RelayHost` standing, and a
    // portal hop would build a relay config from it. A visit carries nothing
    // of an account; a later sign-in installs all five anew.
    commands.remove_resource::<RelayHost>();
    commands.remove_resource::<AtprotoSession>();
    commands.remove_resource::<oauth::OauthRefreshCtx>();
    commands.remove_resource::<TokenSourceRes>();
    commands.remove_resource::<SymbiosMultiuserConfig<OverlandsMessage>>();
    // A visit carries nothing of an account's - nor an earlier visit's bests
    // left by a "Continue as" whose resume failed (#1990 critic L5).
    commands.remove_resource::<crate::prefs::CarriedBests>();
    commands.remove_resource::<crate::journal::CarriedJournal>();
    commands.insert_resource(crate::guest::GuestVisit::new(did));
    // Not remembered (`remember = false`): a guest has no account, so it has
    // no saved session to keep a reload destination in - a guest's reload
    // opens the plain form, the arrival having spent the tab's boot stash
    // (#1981). And `oauth::remember_room`
    // rewrites the saved session of whichever account this tab last named,
    // so a visit would otherwise move that account's way back.
    install_arrival(
        commands,
        next_state,
        room_did,
        spawn_pos,
        spawn_yaw_deg,
        false,
    );
}

/// The arrival half both installers share: the form's last error taken off,
/// the boot destination spent, a guest's remembered sign-in spot taken off,
/// the current room set (and remembered for a
/// reload when `remember`), the spawn pose handed forward, and `Loading`.
fn install_arrival(
    commands: &mut Commands,
    next_state: &mut NextState<AppState>,
    room_did: String,
    spawn_pos: Option<crate::boot_params::TargetPos>,
    spawn_yaw_deg: Option<f32>,
    remember: bool,
) {
    // Arrived, so no earlier failure stands: the form must not show it
    // again at the next Log out (#1719). An interrupted sign-in's notice is
    // set on a load that may still resume an older session, or be offered
    // one, and nothing else took the words off. Cleared in place, not
    // inserted, so a world without the resource gains none here; and only
    // when set, since a mutable borrow alone marks it changed.
    commands.queue(|world: &mut World| {
        if world
            .get_resource::<LoginError>()
            .is_some_and(|e| e.0.is_some())
        {
            world.resource_mut::<LoginError>().0 = None;
        }
    });
    // The boot params have now done their job (#1230 f19). `AppState::Login`
    // is re-entered by the loading screen's abort and by Log out, and until
    // this marker existed both landed on a form that auto-submitted the same
    // destination on its first frame - so a link visitor whose destination
    // was unreachable could not abort, and Log out did not log out (the
    // browser bounced off a live IdP session straight back into the world).
    // The destination itself is kept: the field stays pre-filled, so a
    // deliberate retry is still one click.
    commands.insert_resource(crate::boot_params::BootEntrySpent);
    // The same for the tab (#1981): on the web its boot stash is spent and
    // the address bar loses our params, so a reload resumes where the person
    // is - or opens the plain form for a guest - instead of replaying the
    // link. Before this arrival the stash still answers the OAuth return leg.
    crate::boot_params::spend_boot_link();
    // A guest's sign-in has arrived, or a new visit was chosen (#1971):
    // either way the spot the guest chip remembered has done its job, and a
    // later Log out must not reopen the card on it. Only an arrival takes it
    // off - a failed or cancelled sign-in keeps the card filled in - and the
    // tab's kept copy goes with it (#1979).
    commands.remove_resource::<crate::guest::GuestSignIn>();
    crate::guest::forget_sign_in_spot();
    commands.insert_resource(CurrentRoomDid(room_did.clone()));
    // Where a reload should come back to (#1229 f2). On the resume path
    // this is where a landmark link's in-memory `did=` override becomes
    // the persisted destination: the link chose this world, the user
    // accepted it, and "reload puts me back where I was" is the promise
    // the field's own doc makes.
    if remember {
        oauth::remember_room(&room_did);
    }

    if spawn_pos.is_some() || spawn_yaw_deg.is_some() {
        commands.insert_resource(PendingSpawnPlacement {
            pos: spawn_pos,
            yaw_deg: spawn_yaw_deg,
        });
    }

    next_state.set(AppState::Loading);
}

/// Spawn the async task that exchanges `code` for tokens, builds the
/// [`AtprotoSession`], and fetches the relay service token.
pub(super) fn spawn_complete_task(
    commands: &mut Commands,
    client: Arc<OAuthClient>,
    pending: PendingAuth,
    code: String,
) {
    let pool = bevy::tasks::IoTaskPool::get();
    let task = pool.spawn(async move {
        let fut = async {
            let completed = oauth::complete_authorization(&client, &pending, &code).await?;
            let oauth::CompletedAuth {
                session: oauth_session,
                did,
                handle,
                pds_url,
                server_metadata,
                #[cfg(target_arch = "wasm32")]
                dpop_jwk,
                #[cfg(not(target_arch = "wasm32"))]
                    dpop_jwk: _,
            } = completed;
            let session = AtprotoSession {
                did,
                handle,
                pds_url,
                session: oauth_session,
            };
            let refresh_ctx = crate::oauth::OauthRefreshCtx {
                client: client.clone(),
                server_metadata: server_metadata.clone(),
                // Native keeps this session in memory; wasm saves its
                // rotations through `wasm::update_persisted_token_set`.
                rotation_sink: None,
            };

            // Persist the session blob to localStorage *before* the
            // service-token round-trip so a network failure on that call
            // doesn't strand the user with a usable PDS session that they
            // can't restore on reload. We re-persist the rotated token
            // set on every subsequent refresh via
            // `wasm::update_persisted_token_set`.
            #[cfg(target_arch = "wasm32")]
            {
                let blob = oauth::wasm::PersistedSession {
                    token_set: session.session.token_set(),
                    dpop_jwk,
                    server_metadata,
                    did: session.did.clone(),
                    handle: session.handle.clone(),
                    pds_url: session.pds_url.clone(),
                    relay_host: pending.relay_host.clone(),
                    target_did: pending.target_did.clone(),
                };
                match oauth::wasm::save_persisted(&blob) {
                    // Saved and claimed by this tab: a page lost from here on
                    // is resumed on its next load (offered, in a tab copied
                    // from it), so no sign-in is lost and the mark goes now -
                    // not when the result is polled, which takes a frame a
                    // tab out of frames never gets (#1719).
                    Ok(()) => oauth::wasm::end_sign_in_exchange(),
                    Err(e) => warn!("save_persisted: {e}"),
                }
            }

            let service_token = crate::oauth::get_relay_service_auth(&session, &pending.relay_host)
                .await
                .map_err(|e| format!("get_relay_service_auth: {e}"))?;
            let room_did = if pending.target_did.is_empty() {
                session.did.clone()
            } else {
                pending.target_did.clone()
            };
            Ok::<_, String>(CompletedSession {
                session,
                refresh_ctx,
                service_token,
                room_did,
                spawn_pos: pending.target_pos,
                spawn_yaw_deg: pending.target_yaw_deg,
            })
        };
        crate::basis::http::run_or(fut, Err(crate::basis::http::timed_out("login completion")))
            .await
    });
    commands.spawn(CompleteAuthTask(task));
}
