//! Avatar fetch plugin: resolves a peer's Bluesky profile picture and
//! caches it as both a `Handle<Image>` and an `egui::TextureId`. The
//! cached image is consumed by the chat and People panels (where it
//! renders as a small icon next to each author's name).
//!
//! In-world avatar bodies do **not** carry the profile picture anymore -
//! the unified-avatar work moved that decoration to the egui side. The
//! cache is still keyed on DID so a peer who rejoins a room - or several
//! peers entering a portal at once that share DIDs with peers seen
//! earlier in the session - can skip the HTTPS round trip entirely and
//! render with the already-resident image.
//!
//! On native builds the profile blob is fetched straight from
//! `cdn.bsky.app`. On WASM that CDN lacks CORS headers, so
//! `fetch_image_bytes` instead resolves the author's PDS from their DID
//! document and downloads the raw blob via `com.atproto.sync.getBlob`.

use bevy::prelude::*;
use bevy_egui::{EguiTextureHandle, EguiUserTextures};
use bevy_symbios_multiuser::auth::AtprotoSession;
use serde::Deserialize;

use crate::network::presence::{FetchState, PeerLabel, PeerResolve, RetryBackoff};
use crate::state::{AppState, LocalPlayer, RemotePeer};

pub struct AvatarPlugin;

impl Plugin for AvatarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BskyProfileCache>().add_systems(
            Update,
            (
                fetch_local_avatar,
                retry_peer_profile_fetches,
                trigger_avatar_fetches,
                poll_avatar_tasks,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        );
    }
}

/// Baked result of a completed bsky profile fetch. Cached per-DID so a
/// peer who rejoins a room - or several peers entering a portal at once
/// that share DIDs with peers seen earlier in the session - can skip the
/// HTTPS round trip entirely and render with the already-resident image.
#[derive(Clone)]
pub struct CachedBskyProfile {
    /// Raw image asset handle. Kept so the egui texture remains valid
    /// across rebuilds; holders take a `Handle<Image>` clone.
    pub image: Handle<Image>,
    /// `egui::TextureId` reference to the same image, ready to drop into
    /// `egui::Image::from_texture` calls in chat / people panels.
    pub egui_texture: bevy_egui::egui::TextureId,
    pub handle: Option<String>,
}

/// DID → cached bsky profile picture. Cleared on logout (see
/// `ui::logout::cleanup_on_logout`) so a new session can't render a previous
/// user's peer with whatever was left over in GPU asset storage.
///
/// FIFO-bounded at [`crate::config::network::MAX_BSKY_PROFILE_CACHE_ENTRIES`]
/// (#1125), mirroring `PeerAvatarCache`. Logout was previously the only
/// thing that ever removed an entry, so a session that met many DIDs grew
/// until it ended.
///
/// **Dropping an entry is not enough to free its image.** `add_image` is
/// given an `EguiTextureHandle::Strong`, so egui holds a strong handle of
/// its own and the asset outlives anything this map does - which is why
/// both [`insert`](Self::insert) and [`clear`](Self::clear) hand the
/// removed entries back rather than dropping them: the caller has
/// `EguiUserTextures` and must call `remove_image` on each.
#[derive(Resource, Default)]
pub struct BskyProfileCache {
    by_did: std::collections::HashMap<String, CachedBskyProfile>,
    order: std::collections::VecDeque<String>,
}

impl BskyProfileCache {
    /// Empty the cache, returning every entry so the caller can release
    /// its egui texture. Dropping the returned entries alone frees
    /// nothing - see the type docs.
    #[must_use = "the returned entries still hold egui's strong image handles"]
    pub fn clear(&mut self) -> Vec<CachedBskyProfile> {
        self.order.clear();
        self.by_did.drain().map(|(_, entry)| entry).collect()
    }

    /// Cache `profile` under `did`, returning any entries evicted to stay
    /// within the bound. Re-caching a DID refreshes its position rather
    /// than adding a second queue entry, so one peer reconnecting
    /// repeatedly cannot evict everyone else.
    #[must_use = "evicted entries still hold egui's strong image handles"]
    pub fn insert(&mut self, did: String, profile: CachedBskyProfile) -> Vec<CachedBskyProfile> {
        let mut evicted = Vec::new();
        if let Some(previous) = self.by_did.remove(&did) {
            self.order.retain(|d| d != &did);
            evicted.push(previous);
        }
        while self.order.len() >= crate::config::network::MAX_BSKY_PROFILE_CACHE_ENTRIES {
            match self.order.pop_front() {
                Some(oldest) => evicted.extend(self.by_did.remove(&oldest)),
                None => break,
            }
        }
        self.order.push_back(did.clone());
        self.by_did.insert(did, profile);
        evicted
    }

    /// Look up a cached profile by DID. Returns `None` when the fetch is
    /// still in flight or the profile has no avatar set on bsky.
    pub fn get(&self, did: &str) -> Option<&CachedBskyProfile> {
        self.by_did.get(did)
    }
}

#[derive(Component)]
pub struct AvatarFetchPending {
    pub did: String,
}

/// Result of an ATProto profile fetch: the image blob (if any) and the
/// authoritative handle published alongside the DID's profile record.
/// Peer-supplied handles on the wire are untrusted - only the handle
/// returned by `app.bsky.actor.getProfile` for the authenticated DID is
/// authoritative.
#[derive(Default)]
pub struct AvatarFetchResult {
    pub bytes: Option<Vec<u8>>,
    pub handle: Option<String>,
    /// Whether the fetch FAILED, as distinct from succeeding for someone
    /// who has no picture (#1217 f326).
    ///
    /// Every failure path used to return `AvatarFetchResult::default()`,
    /// which is byte-identical to a clean profile with nothing in it - so
    /// the caller could not tell a transport error from a bare account, and
    /// a failure therefore had no state, no retry and no surface. A peer
    /// whose `getProfile` hiccuped once at join time was nameless for the
    /// rest of the session.
    pub failed: bool,
    /// The account asked apps not to show it to people who are not signed
    /// in, and the fetch was asked on a guest's behalf (#1970): no picture
    /// was fetched and no handle is carried.
    pub hidden_from_guests: bool,
}

impl AvatarFetchResult {
    /// The result every failure path returns, including the timeout
    /// fallback handed to [`crate::config::http::run_or`].
    pub fn failed() -> Self {
        Self {
            failed: true,
            ..Self::default()
        }
    }
}

#[derive(Component)]
pub struct AvatarFetchTask {
    pub did: String,
    pub task: bevy::tasks::Task<AvatarFetchResult>,
}

/// Fetched profile-picture bytes waiting for a frame with decode budget left
/// (#1128).
///
/// The fetch's OTHER result - the profile-verified handle - is promoted the
/// moment the task completes, before any of this: a peer's name in the chat
/// HUD must not wait behind a queue of image decodes, and the join line is
/// written from it. Only the picture waits.
#[derive(Component)]
pub struct PendingAvatarImage {
    did: String,
    bytes: Vec<u8>,
    /// The profile-verified handle from the same fetch. Already written to
    /// the peer entity; carried here too because the cache entry records it
    /// alongside the picture and is only created once the picture decodes.
    handle: Option<String>,
}

/// How many profile pictures this build will decode in one frame.
///
/// Same argument as the sign cache's
/// [`MAX_DECODES_PER_FRAME`](crate::world_builder::image_cache::MAX_DECODES_PER_FRAME),
/// applied to the other fetched-image path: the transfer is off-thread but
/// `image::load_from_memory` runs in this poll system, and on wasm that is the
/// frame thread - `IoTaskPool` there is `spawn_local`, so moving the decode
/// into the task would move it nowhere. A portal hop that brings in a dozen
/// peers at once resolves a dozen profile fetches within a frame or two of
/// each other, and each is a full-resolution decode of whatever that peer
/// uploaded. Spread over frames they are icons appearing; taken together they
/// are a stall.
const MAX_AVATAR_DECODES_PER_FRAME: usize = 1;

fn fetch_local_avatar(
    mut commands: Commands,
    session: Option<Res<AtprotoSession>>,
    player: Query<Entity, Added<LocalPlayer>>,
) {
    let Some(sess) = session else { return };
    let Ok(entity) = player.single() else { return };
    let did = sess.did.clone();
    spawn_avatar_task(&mut commands, entity, did);
}

/// Presence line for a peer who has just become announceable (#844/#1218
/// f338): "joined" is announced at identification, not at raw socket
/// connect - that's the first moment there is a trustworthy name to print.
/// Styled as the same system authorship the portal arrival line uses; does
/// NOT bump the unread badge (presence is ambience, not a message).
///
/// One line per peer, ever, enforced by [`PeerResolve::announced`], and off
/// the SAME [`PeerLabel`] ladder the departure line uses. The two used to be
/// triggered by different facts: departures degraded through three name
/// tiers and printed unconditionally, arrivals required a resolved handle -
/// so a peer whose `getProfile` failed produced a farewell to somebody the
/// log said had never arrived.
fn announce_arrival(
    chat: &mut crate::state::ChatHistory,
    resolve: &mut PeerResolve,
    label: &PeerLabel,
    muted: bool,
) {
    // A muted person is not announced (#1219 f289), and `announced` stays
    // false so their departure is suppressed by the same fact - the presence
    // pair balances on one decision instead of two. Presence lines are chat
    // rows carrying a name, and they were the one channel a blocked user
    // retained to put theirs in front of the person who blocked them: a
    // reconnect loop scrolls a 500-entry history clean.
    if resolve.announced || muted {
        return;
    }
    resolve.announced = true;
    chat.push(
        None,
        "system",
        format!("{} joined the room.", label.addressed()),
    );
}

/// Re-arm a failed profile fetch once its backoff elapses (#1217 f326).
///
/// [`trigger_avatar_fetches`] removes [`AvatarFetchPending`] before spawning
/// and never re-adds it, and [`AvatarFetchPending`] is inserted from exactly
/// one site - the moment a peer's DID resolves. One HTTP hiccup there was
/// therefore permanent for the session: the roster said "identifying…"
/// forever and the arrival line never printed. Re-inserting the marker is
/// all a retry needs; the existing pipeline does the rest.
#[allow(clippy::type_complexity)]
fn retry_peer_profile_fetches(
    mut commands: Commands,
    peers: Query<
        (Entity, &RemotePeer, &PeerResolve),
        (Without<AvatarFetchPending>, Without<AvatarFetchTask>),
    >,
    time: Res<Time>,
) {
    let now = time.elapsed_secs_f64();
    for (entity, peer, resolve) in peers.iter() {
        if !resolve.profile.retry_due(now) {
            continue;
        }
        let Some(did) = peer.did.clone() else {
            continue;
        };
        // `try_insert`, here and at every other command in this file
        // (#1411): the target is a peer entity, `network::lifecycle`
        // despawns those the frame a transport drops, and the two systems
        // are unordered - so a queued insert can land on an entity that is
        // already gone. Under Bevy 0.19 that aborts the client (#1410); a
        // profile fetch for a peer who has left is simply nothing to do.
        commands
            .entity(entity)
            .try_insert(AvatarFetchPending { did });
    }
}

fn trigger_avatar_fetches(
    mut commands: Commands,
    pending: Query<(Entity, &AvatarFetchPending)>,
    cache: Res<BskyProfileCache>,
    mut peers: Query<(&mut RemotePeer, &mut PeerResolve)>,
    mut chat: ResMut<crate::state::ChatHistory>,
) {
    for (entity, pending) in pending.iter() {
        let did = pending.did.clone();
        commands.entity(entity).try_remove::<AvatarFetchPending>();

        // Cache hit - install the verified handle directly. The bsky CDN
        // charges us a round trip per DID per session otherwise, and a
        // portal clustering 20 familiar peers at once would stall every
        // chassis on the IoTaskPool until those fetches unwind.
        if let Some(cached) = cache.by_did.get(&did) {
            if let Ok((mut peer, mut resolve)) = peers.get_mut(entity) {
                // The profile question is answered either way: an entry is
                // only ever cached from a fetch that came back. A cached
                // entry with no handle is a profile that carries none, not
                // a failure to retry.
                resolve.profile = FetchState::Landed;
                if let Some(handle) = cached.handle.clone() {
                    peer.handle = Some(handle);
                }
                let label = PeerLabel::new(peer.handle.as_deref(), peer.did.as_deref());
                announce_arrival(&mut chat, &mut resolve, &label, peer.muted);
            }
            continue;
        }

        spawn_avatar_task(&mut commands, entity, did);
    }
}

fn spawn_avatar_task(commands: &mut Commands, entity: Entity, did: String) {
    // Blocking ATProto profile fetches belong on `IoTaskPool`; mixing them
    // onto `AsyncComputeTaskPool` would pin its core-count-sized workers on
    // socket reads and stall GLTF/asset work for every other system.
    let pool = bevy::tasks::IoTaskPool::get();
    let did_for_fetch = did.clone();
    let task = pool.spawn(async move {
        // A peer is somebody a signed-in viewer meets: a guest meets nobody
        // (#1967), and its own profile is not fetched, so nothing is hidden.
        let fut = fetch_avatar_bytes(did_for_fetch, false);
        // A timeout is a failure, not an empty profile (#1217 f326).
        crate::config::http::run_or(fut, AvatarFetchResult::failed()).await
    });
    commands
        .entity(entity)
        .try_insert(AvatarFetchTask { did, task });
}

#[allow(clippy::too_many_arguments)]
fn poll_avatar_tasks(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut AvatarFetchTask)>,
    mut parked: Query<(Entity, &mut PendingAvatarImage)>,
    mut peers: Query<(&mut RemotePeer, &mut PeerResolve)>,
    mut images: ResMut<Assets<Image>>,
    mut egui_textures: ResMut<EguiUserTextures>,
    mut cache: ResMut<BskyProfileCache>,
    mut chat: ResMut<crate::state::ChatHistory>,
    time: Res<Time>,
) {
    let now = time.elapsed_secs_f64();
    let mut decoded_this_frame = 0usize;

    // Bytes parked on an earlier frame go first, so a picture cannot be
    // starved by a room that keeps producing new arrivals.
    for (entity, mut pending) in parked.iter_mut() {
        if decoded_this_frame >= MAX_AVATAR_DECODES_PER_FRAME {
            break;
        }
        decoded_this_frame += 1;
        let did = pending.did.clone();
        let bytes = std::mem::take(&mut pending.bytes);
        let handle = pending.handle.take();
        commands.entity(entity).try_remove::<PendingAvatarImage>();
        decode_and_cache_avatar(
            &did,
            &bytes,
            handle,
            &mut images,
            &mut egui_textures,
            &mut cache,
        );
    }

    for (entity, mut task) in tasks.iter_mut() {
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.task))
        else {
            continue;
        };

        let did = task.did.clone();
        commands.entity(entity).try_remove::<AvatarFetchTask>();

        // Promote the profile-verified handle to the authoritative one on
        // the peer entity. The handle field on `OverlandsMessage::Identity`
        // is peer-supplied and cannot be trusted - a malicious peer could
        // claim any string they like to impersonate another user in the
        // chat HUD or disconnect log. Only a handle resolved from the
        // authenticated DID's profile record is safe to display.
        let verified_handle = result.handle.clone();
        if let Ok((mut peer, mut resolve)) = peers.get_mut(entity) {
            if let Some(handle) = verified_handle.clone() {
                peer.handle = Some(handle);
            }
            // Failure now has a state and a retry (#1217 f326). Note the
            // asymmetry: the arrival line is announced in BOTH branches. On
            // success it carries the verified handle, which is the best name
            // and the reason the announcement waits at all; on failure it
            // falls back down the ladder, because the alternative is the
            // departure line printing for someone the room was never told
            // had arrived (#1218 f338).
            let next = if result.failed {
                FetchState::Failed(RetryBackoff::after_failure(resolve.profile.backoff(), now))
            } else {
                FetchState::Landed
            };
            resolve.profile = next;
            let label = PeerLabel::new(peer.handle.as_deref(), peer.did.as_deref());
            announce_arrival(&mut chat, &mut resolve, &label, peer.muted);
        }

        let Some(bytes) = result.bytes else { continue };

        // Past the frame's decode budget - park the bytes and pick them up
        // next frame. The handle above has already landed, so nothing the
        // player reads by name is waiting on this.
        if decoded_this_frame >= MAX_AVATAR_DECODES_PER_FRAME {
            commands.entity(entity).try_insert(PendingAvatarImage {
                did,
                bytes,
                handle: verified_handle,
            });
            continue;
        }
        decoded_this_frame += 1;
        decode_and_cache_avatar(
            &did,
            &bytes,
            verified_handle,
            &mut images,
            &mut egui_textures,
            &mut cache,
        );
    }
}

/// Decode fetched profile-picture bytes at icon size and record them against
/// `did`, evicting whatever the bounded cache pushes out.
///
/// Split out of [`poll_avatar_tasks`] so a fetch that lands past the frame's
/// decode budget and one that is picked up a frame later run the identical
/// path - the only difference between them being when.
fn decode_and_cache_avatar(
    did: &str,
    bytes: &[u8],
    handle: Option<String>,
    images: &mut Assets<Image>,
    egui_textures: &mut EguiUserTextures,
    cache: &mut BskyProfileCache,
) {
    // Downscale BEFORE the image reaches `Assets<Image>` (#1125): what is
    // retained is what is stored, and this is only ever drawn at
    // `AVATAR_ICON_PX`. On wasm the source comes from the DID's own PDS
    // rather than the resizing bsky CDN, so without this an entry is
    // whatever the owner uploaded. The shrink is `decode_image_capped`'s
    // job now (#1128) so that every fetched-image path has to name a
    // working size, and none can quietly retain a source-sized frame.
    let Ok(dyn_img) = crate::world_builder::blob_fetch::decode_image_capped(
        bytes,
        "Avatar image",
        crate::config::network::BSKY_PROFILE_ICON_PX,
    ) else {
        return;
    };

    let img = Image::from_dynamic(
        dyn_img,
        true,
        bevy::asset::RenderAssetUsages::MAIN_WORLD | bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    let image_handle = images.add(img);
    // `add_image` takes an `EguiTextureHandle`; wrap the strong
    // handle so egui shares ownership and the texture survives any
    // later release on our side. The cloned handle still lives in
    // `CachedBskyProfile.image` so the asset stays GC-anchored even
    // if egui drops its half.
    let egui_texture = egui_textures.add_image(EguiTextureHandle::Strong(image_handle.clone()));

    for evicted in cache.insert(
        did.to_string(),
        CachedBskyProfile {
            image: image_handle,
            egui_texture,
            handle,
        },
    ) {
        // Releases egui's strong handle; the asset is freed once ours
        // goes out of scope with `evicted`.
        egui_textures.remove_image(&evicted.image);
    }
}

#[derive(Deserialize)]
struct BskyProfile {
    avatar: Option<String>,
    handle: Option<String>,
    /// Read for the one label a guest's view honours (#1970).
    #[serde(
        default = "crate::guest::no_labels",
        deserialize_with = "crate::guest::lenient_labels"
    )]
    labels: Option<Vec<crate::guest::ProfileLabel>>,
}

/// Fetch `did`'s profile and its picture from the public AppView.
///
/// `for_guest` is whether the picture is for a guest's eyes (#1970): then an
/// account that asked apps not to show it to people who are not signed in -
/// by [`crate::guest::admission`]'s rule, read off the same answer - gets no
/// picture fetched and no handle carried, only
/// [`AvatarFetchResult::hidden_from_guests`].
pub(crate) async fn fetch_avatar_bytes(did: String, for_guest: bool) -> AvatarFetchResult {
    let mut out = AvatarFetchResult::default();
    // Owner monuments and portals ask for their room owner's PFP, and the
    // login backdrop's demo world owns itself under a synthetic
    // `did:attract:…`. The AppView answers 400 for any DID it cannot
    // resolve, so a profile-less identity would log a failure warning on
    // every attract scene. Skip the round-trip instead.
    if !crate::pds::xrpc::is_resolvable_did(&did) {
        return out;
    }
    let client = crate::config::http::default_client();

    let url = format!(
        "https://public.api.bsky.app/xrpc/app.bsky.actor.getProfile?actor={}",
        did
    );

    let Ok(resp) = client.get(&url).send().await else {
        return AvatarFetchResult::failed();
    };
    if !resp.status().is_success() {
        bevy::log::warn!("Failed to fetch profile for {}: {}", did, resp.status());
        return AvatarFetchResult::failed();
    }

    let Ok(profile) = resp.json::<BskyProfile>().await else {
        return AvatarFetchResult::failed();
    };
    if hidden_for(&profile, for_guest) {
        out.hidden_from_guests = true;
        return out;
    }
    out.handle = profile.handle;

    if let Some(avatar_url) = profile.avatar {
        out.bytes = fetch_image_bytes(&client, &did, &avatar_url).await;
    }
    out
}

/// Whether `profile` is kept from the viewer: only for a guest, and only
/// for an account [`crate::guest::hidden_from_guests`] says so of (#1970).
fn hidden_for(profile: &BskyProfile, for_guest: bool) -> bool {
    for_guest && crate::guest::hidden_from_guests(profile.labels.as_deref())
}

#[cfg(not(target_arch = "wasm32"))]
async fn fetch_image_bytes(
    client: &reqwest::Client,
    did: &str,
    avatar_url: &str,
) -> Option<Vec<u8>> {
    // `crate::pds::fetch_blob_bytes_capped` streams chunks and aborts
    // past `MAX_FETCH_BODY_BYTES`. Without this, a hostile bsky CDN /
    // PDS hosting an attacker-controlled DID could return an
    // infinitely-streaming body (`/dev/zero` over HTTP) and `reqwest`
    // would buffer the whole stream into memory until the client OOMs.
    let bytes = crate::pds::xrpc::fetch_blob_bytes_capped(client, avatar_url).await;
    if bytes.is_none() {
        bevy::log::warn!("Failed to fetch avatar image for {}", did);
    }
    bytes
}

/// WASM: cdn.bsky.app lacks CORS headers, so resolve the user's PDS from
/// their DID document and fetch the raw blob via `com.atproto.sync.getBlob`.
#[cfg(target_arch = "wasm32")]
async fn fetch_image_bytes(
    client: &reqwest::Client,
    did: &str,
    avatar_url: &str,
) -> Option<Vec<u8>> {
    let cid = avatar_url.rsplit('/').next()?.split('@').next()?;
    let pds = resolve_pds(client, did).await?;
    let blob_url = format!(
        "{}/xrpc/com.atproto.sync.getBlob?did={}&cid={}",
        pds, did, cid
    );
    // Same size-cap rationale as the native path - a hostile PDS
    // serving `com.atproto.sync.getBlob` can otherwise stream a
    // multi-gigabyte body and OOM the WASM client.
    let bytes = crate::pds::xrpc::fetch_blob_bytes_capped(client, &blob_url).await;
    if bytes.is_none() {
        bevy::log::warn!("Failed to fetch avatar blob for {}", did);
    }
    bytes
}

#[cfg(target_arch = "wasm32")]
use crate::pds::resolve_pds;

#[cfg(test)]
mod guest_picture_tests {
    use super::*;

    /// **A profile is kept from a guest's eyes when it opted out** (#1970),
    /// read off the same `getProfile` answer the picture comes from: the
    /// opt-out label applies unless negated, unreadable labels fail closed,
    /// and a signed-in viewer is never kept from anything.
    #[test]
    fn a_guest_is_not_shown_the_picture_of_an_account_that_opted_out() {
        let profile = |labels: serde_json::Value| -> BskyProfile {
            let mut body = serde_json::json!({
                "did": "did:plc:bob",
                "handle": "bob.example",
                "avatar": "https://cdn.example/img/avatar/plain/did:plc:bob/bafk@jpeg",
            });
            if !labels.is_null() {
                body["labels"] = labels;
            }
            serde_json::from_value(body).expect("a profile reads")
        };
        let label = |neg: Option<bool>| {
            let mut l = serde_json::json!({
                "src": "did:plc:bob",
                "uri": "at://did:plc:bob/app.bsky.actor.profile/self",
                "val": crate::guest::NO_UNAUTHENTICATED,
                "cts": "2026-12-01T00:00:00Z",
            });
            if let Some(neg) = neg {
                l["neg"] = neg.into();
            }
            l
        };
        let opted = profile(serde_json::json!([label(None)]));
        let withdrawn = profile(serde_json::json!([label(Some(true))]));
        let plain = profile(serde_json::Value::Null);
        let odd = profile(serde_json::json!("not a list"));

        assert!(hidden_for(&opted, true));
        assert!(!hidden_for(&withdrawn, true));
        assert!(!hidden_for(&plain, true));
        assert!(hidden_for(&odd, true), "unreadable labels fail closed");
        for signed_in in [&opted, &withdrawn, &plain, &odd] {
            assert!(!hidden_for(signed_in, false));
        }
        assert_eq!(plain.handle.as_deref(), Some("bob.example"));
    }
}

#[cfg(test)]
mod profile_cache_tests {
    use super::*;
    use bevy_egui::egui;

    /// An entry with a distinguishable texture id. `Handle::default()` is
    /// enough here: what is under test is the eviction bookkeeping, not the
    /// asset it points at.
    fn entry(tag: u64) -> CachedBskyProfile {
        CachedBskyProfile {
            image: Handle::default(),
            egui_texture: egui::TextureId::User(tag),
            handle: None,
        }
    }

    /// #1125: the cache was populated by every peer Identity and emptied
    /// only at logout, so a relay or peer set churning DIDs grew a guest's
    /// heap for the whole session - and wasm never gives heap back.
    #[test]
    fn the_cache_evicts_oldest_first_past_its_bound() {
        let mut cache = BskyProfileCache::default();
        let bound = crate::config::network::MAX_BSKY_PROFILE_CACHE_ENTRIES;
        for i in 0..bound {
            assert!(
                cache
                    .insert(format!("did:plc:{i}"), entry(i as u64))
                    .is_empty(),
                "nothing is evicted while there is room"
            );
        }
        let evicted = cache.insert(String::from("did:plc:one-too-many"), entry(9999));
        assert_eq!(evicted.len(), 1, "exactly one entry makes way");
        assert_eq!(
            evicted[0].egui_texture,
            egui::TextureId::User(0),
            "and it is the oldest"
        );
        assert!(cache.get("did:plc:0").is_none());
        assert!(cache.get("did:plc:one-too-many").is_some());
    }

    /// One peer reconnecting repeatedly must not evict everyone else: a
    /// re-cache refreshes the DID's slot rather than queueing a second one.
    /// The stale entry still comes back, because its egui handle needs
    /// releasing just as an evicted one does.
    #[test]
    fn re_caching_a_did_replaces_its_entry_without_consuming_a_slot() {
        let mut cache = BskyProfileCache::default();
        assert!(cache.insert(String::from("did:plc:a"), entry(1)).is_empty());
        assert!(cache.insert(String::from("did:plc:b"), entry(2)).is_empty());

        let replaced = cache.insert(String::from("did:plc:a"), entry(3));
        assert_eq!(replaced.len(), 1, "the superseded entry is handed back");
        assert_eq!(replaced[0].egui_texture, egui::TextureId::User(1));
        assert_eq!(
            cache.get("did:plc:a").map(|p| p.egui_texture),
            Some(egui::TextureId::User(3))
        );
        assert!(
            cache.get("did:plc:b").is_some(),
            "nobody else was disturbed"
        );
    }

    /// Clearing hands every entry back for the same reason eviction does:
    /// `add_image` was given a STRONG handle, so egui outlives this map and
    /// dropping entries frees nothing on its own. Before #1125 logout
    /// cleared the map and left every icon the session had decoded resident
    /// for the life of the page.
    #[test]
    fn clearing_returns_every_entry_so_its_texture_can_be_released() {
        let mut cache = BskyProfileCache::default();
        for i in 0..8 {
            let _ = cache.insert(format!("did:plc:{i}"), entry(i));
        }
        let released = cache.clear();
        assert_eq!(released.len(), 8, "every entry comes back to be released");
        assert!(cache.get("did:plc:0").is_none());
        // And the queue is emptied with the map, so the next insert starts
        // from a clean bound rather than an inherited backlog.
        assert!(
            cache
                .insert(String::from("did:plc:fresh"), entry(99))
                .is_empty(),
            "a cleared cache has room again"
        );
    }
}

#[cfg(test)]
mod presence_tests {
    use super::*;

    fn peer_id(n: u8) -> bevy_symbios_multiuser::prelude::PeerId {
        serde_json::from_str(&format!("\"00000000-0000-0000-0000-0000000000{n:02}\""))
            .expect("a well-formed uuid")
    }

    fn remote(n: u8, did: &str) -> RemotePeer {
        RemotePeer {
            peer_id: peer_id(n),
            did: Some(did.to_owned()),
            handle: None,
            muted: false,
            avatar: None,
            build: None,
            connected_at: 0.0,
        }
    }

    /// #1411, the peer half of #1410's crash. THE SEQUENCE: a peer's
    /// transport drops in the same frame a system queues something onto
    /// their entity - here the profile retry, but every attach site in this
    /// file, `social`, `network::presence`, `network::peer_cache`,
    /// `player::gait`, `player::attachments` and `player::rigged::build` has
    /// the same shape.
    ///
    /// `network::lifecycle` despawns the peer through `Commands`, and these
    /// systems are unordered against it, so the despawn can be applied
    /// first. Bevy 0.19 sends an `insert` into a despawned entity to the
    /// default error handler, which panics - and the client aborts because
    /// somebody left at the wrong moment.
    ///
    /// `chain_ignore_deferred` pins that interleaving: it orders the
    /// departure first WITHOUT a sync point, so the retry still sees the
    /// peer in its query and both command queues are applied afterwards.
    #[test]
    fn a_peer_who_leaves_in_the_same_frame_does_not_abort_the_client() {
        #[derive(Resource)]
        struct Leaving(Entity);

        fn drop_the_transport(mut commands: Commands, leaving: Res<Leaving>) {
            // What `network::lifecycle` does when a transport reports the
            // peer gone.
            commands.entity(leaving.0).despawn();
        }

        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), bevy::time::TimePlugin));
        app.add_systems(
            Update,
            (drop_the_transport, retry_peer_profile_fetches).chain_ignore_deferred(),
        );

        // Both are due a retry, so the system queues an insert for each.
        let due = || PeerResolve {
            profile: FetchState::Failed(RetryBackoff {
                attempts: 1,
                wait_secs: 2.0,
                failed_at: -100.0,
            }),
            ..PeerResolve::default()
        };
        let leaving = app
            .world_mut()
            .spawn((remote(1, "did:plc:leaving"), due()))
            .id();
        let staying = app
            .world_mut()
            .spawn((remote(2, "did:plc:staying"), due()))
            .id();
        app.insert_resource(Leaving(leaving));

        // The assertion is that this does not panic.
        app.update();

        assert!(
            app.world().get_entity(leaving).is_err(),
            "precondition: the peer really did leave"
        );
        assert!(
            app.world().entity(staying).contains::<AvatarFetchPending>(),
            "and the peer who stayed is still re-armed - a tolerant command \
             skips the entity that went, not the rest of the pass"
        );
    }

    /// #1217 f326. The sequence: a peer's `getProfile` call errors once, at
    /// join time. `AvatarFetchPending` is inserted from exactly one site -
    /// the moment their DID resolves - and `trigger_avatar_fetches` removes
    /// it before spawning and never re-adds it. So the roster said
    /// "identifying…" for the rest of the session, the arrival line never
    /// printed, and chat from them was signed with a fallback.
    #[test]
    fn a_failed_profile_fetch_is_tried_again_once_its_backoff_elapses() {
        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), bevy::time::TimePlugin));
        app.add_systems(Update, retry_peer_profile_fetches);

        // Dated before the app's clock started, so the wait has elapsed -
        // `TimePlugin` recomputes `Time` in `First`, so an advance made from
        // a test would be gone by the time the system runs.
        let elapsed = app
            .world_mut()
            .spawn((
                remote(1, "did:plc:hiccup"),
                PeerResolve {
                    profile: FetchState::Failed(RetryBackoff {
                        attempts: 1,
                        wait_secs: 2.0,
                        failed_at: -100.0,
                    }),
                    ..PeerResolve::default()
                },
            ))
            .id();
        let waiting = app
            .world_mut()
            .spawn((
                remote(2, "did:plc:stillwaiting"),
                PeerResolve {
                    profile: FetchState::Failed(RetryBackoff {
                        attempts: 1,
                        wait_secs: 2.0,
                        failed_at: 0.0,
                    }),
                    ..PeerResolve::default()
                },
            ))
            .id();
        let landed = app
            .world_mut()
            .spawn((
                remote(3, "did:plc:fine"),
                PeerResolve {
                    profile: FetchState::Landed,
                    ..PeerResolve::default()
                },
            ))
            .id();

        app.update();

        assert!(
            app.world().entity(elapsed).contains::<AvatarFetchPending>(),
            "re-arming the marker is all a retry needs - the pipeline does the rest"
        );
        assert!(!app.world().entity(waiting).contains::<AvatarFetchPending>());
        assert!(!app.world().entity(landed).contains::<AvatarFetchPending>());
    }

    /// #1218 f338. The presence log has to balance. A peer whose profile
    /// fetch fails still arrives - announced off the same ladder the
    /// departure line uses - because the alternative is a farewell to
    /// somebody the room was never told about.
    #[test]
    fn an_arrival_is_announced_once_with_the_best_name_available() {
        let mut chat = crate::state::ChatHistory::default();
        let mut resolve = PeerResolve::default();

        // The profile failed: no handle, but the relay authenticated a DID.
        announce_arrival(
            &mut chat,
            &mut resolve,
            &PeerLabel::new(None, Some("did:plc:z72i7hdynmk6r22z27h6tvur")),
            false,
        );
        assert_eq!(chat.messages.len(), 1);
        assert_eq!(
            chat.messages[0].text, "did:plc:z72i7hdy… joined the room.",
            "the arrival side now degrades through the ladder the departure side always had"
        );
        assert!(resolve.announced);

        // The handle lands later - the room is not told twice.
        announce_arrival(
            &mut chat,
            &mut resolve,
            &PeerLabel::new(
                Some("sam.bsky.social"),
                Some("did:plc:z72i7hdynmk6r22z27h6tvur"),
            ),
            false,
        );
        assert_eq!(chat.messages.len(), 1, "one arrival line per peer, ever");
    }

    /// #1219 f289. The sequence: a harasser is muted, disconnects and rejoins
    /// on a loop, and the chat log fills with their name - the one channel a
    /// blocked person keeps for putting it in front of you. Suppressing the
    /// ARRIVAL is what suppresses the departure too: `announced` stays false,
    /// and `should_announce_departure` reads it.
    #[test]
    fn a_muted_peer_gets_no_presence_lines_at_all() {
        let mut chat = crate::state::ChatHistory::default();
        let mut resolve = PeerResolve::default();

        announce_arrival(
            &mut chat,
            &mut resolve,
            &PeerLabel::new(Some("them.bsky.social"), Some("did:plc:them")),
            true,
        );
        assert!(chat.messages.is_empty());
        assert!(
            !resolve.announced,
            "the room was never told, so it must not be told they left either"
        );
        assert!(!crate::network::presence::should_announce_departure(
            true,
            resolve.announced,
            true,
        ));
    }

    /// #1217 f326. Every failure path used to return
    /// `AvatarFetchResult::default()` - byte-identical to a clean profile
    /// with no picture - so the caller could not tell a transport error from
    /// a bare account, and a failure had no state to retry from.
    #[test]
    fn a_failure_is_distinguishable_from_a_profile_with_nothing_in_it() {
        assert!(AvatarFetchResult::failed().failed);
        assert!(
            !AvatarFetchResult::default().failed,
            "an account with no picture and no handle is a finished answer"
        );
    }
}
