//! Network (network/).

/// Broadcast identity to peers every N fixed-update ticks.
pub const IDENTITY_BROADCAST_INTERVAL_TICKS: u32 = 60;
/// How long (seconds) after a peer connects we keep waiting for its
/// [`crate::protocol::OverlandsMessage::Hello`] before reading the silence
/// as "this build predates the protocol handshake" (#1121).
///
/// `Hello` rides the same reliable broadcast as `Identity`, once every
/// [`IDENTITY_BROADCAST_INTERVAL_TICKS`] ticks - one second at the 60 Hz
/// fixed step - plus one immediately on connect. Three seconds is
/// therefore three chances missed, not one, so a slow handshake or a
/// single dropped announce does not accuse a compatible peer. The cost of
/// being wrong is one wrong chip on one row, and it corrects itself the
/// moment a `Hello` lands.
pub const PROTOCOL_ANNOUNCE_GRACE_SECS: f64 = 3.0;
/// Fallback spacing (seconds) between consecutive Transform broadcasts
/// from a given peer, used by the jitter buffer to assign synthetic
/// playout timestamps when WebRTC delivers packets in a burst.
///
/// Broadcasts fire once per `FixedUpdate` tick, so the *true* spacing is
/// exactly the fixed timestep. The live value is therefore read from
/// `Time<Fixed>` at plugin build (see
/// [`crate::network::SmootherConfigRes::from_fixed_timestep`]) rather than
/// assumed here - that keeps the buffer's expected cadence provably equal
/// to the real broadcast rate, so the synthetic playout clock cannot drift
/// against wall clock and repeatedly slam the `MAX_JITTER_DRIFT_SECS`
/// ceiling. This constant is used only as a fallback if `Time<Fixed>` is
/// unavailable; it mirrors Bevy's default fixed timestep of 64 Hz.
pub const EXPECTED_BROADCAST_INTERVAL_SECS: f64 = 1.0 / 64.0;
/// Maximum amount (seconds) a jitter-buffered playout timestamp is
/// allowed to sit ahead of wall-clock `now`.  If the sender's clock
/// runs faster than ours, `(last + expected).max(now)` would
/// accumulate drift forever, eventually pushing the newest sample so
/// far into the future that `now - KINEMATIC_RENDER_DELAY_SECS`
/// becomes older than every buffered sample - the Hermite spline
/// then degenerates into a snap to the earliest sample and the
/// remote mesh lags visibly.  The ceiling rebases drift to live
/// wall-clock instead of letting it run away.
pub const MAX_JITTER_DRIFT_SECS: f64 = 0.5;
/// Delay (seconds) for the jitter buffer when smoothing remote peer
/// transforms.  Rendering peers this far in the past guarantees a window
/// of samples to interpolate between, hiding dropped packets.
pub const KINEMATIC_RENDER_DELAY_SECS: f64 = 0.1;
/// Maximum number of transform samples retained in each peer's buffer.
pub const KINEMATIC_BUFFER_CAPACITY: usize = 32;
/// Maximum absolute value of any coordinate component accepted from a
/// remote Transform packet. `f32::MAX` is finite (so passes an
/// `is_finite()` guard) but `f32::MAX - (-f32::MAX)` overflows to
/// `+Inf` inside the Hermite tangent computation, which then poisons
/// the avian3d broadphase via the local rigid body's neighbour list.
/// 1e6 m is ~3 orders of magnitude beyond plausible play space and
/// leaves ~32 orders of headroom before f32 arithmetic overflows.
pub const MAX_REMOTE_COORD_ABS: f32 = 1.0e6;

// --- Stationary bandwidth throttling ------------------------------------
/// Linear speed (m/s) at or below which the rover is considered stationary
/// and transform broadcasts are throttled to save bandwidth.
pub const STATIONARY_SPEED_THRESHOLD: f32 = 0.1;
/// Angular speed (rad/s) at or below which the rover is considered
/// rotationally at rest.  Both linear and angular thresholds must be met
/// before throttling kicks in, so a spinning-in-place chassis still
/// streams smooth rotation updates at full rate.
pub const STATIONARY_ANGULAR_THRESHOLD: f32 = 0.05;
/// Only send a transform every N-th tick while stationary.  At the 64 Hz
/// `FixedUpdate` tick this yields ~2 Hz (64 / 30 ≈ 2.1).
pub const STATIONARY_BROADCAST_DIVISOR: u32 = 30;
/// How far the body may have turned since the last pose sent, radians,
/// and still count as at rest (#1746). A walker in first person turns
/// with the eyes where it stands, by writing its rotation while avian's
/// velocities stay at rest - which the two thresholds above cannot see,
/// so its look-turns reached peers at the rest rate, half a second late.
pub const STATIONARY_TURN_RADIANS: f32 = 0.01;

// --- Reliable-message chunking (#716) -----------------------------------
// A WebRTC data-channel message has a hard whole-message ceiling of
// 65536 bytes (64 KiB): `webrtc-sctp` rejects anything larger with
// `ErrOutboundPacketTooLarge` *before* fragmentation, and neither
// `matchbox_socket` 0.14 nor `bevy_symbios_multiuser` 0.6 raises,
// negotiates, or chunks around it (native advertises no
// `a=max-message-size`, so browser peers cap browser→native at the same
// 64 KiB RFC-8841 default). The send is fire-and-forget - the app never
// sees the failure - so a full `RoomStateUpdate` for a heavily-authored
// room silently stops reaching guests. We therefore split large reliable
// payloads into sub-ceiling chunks at the application layer and reassemble
// them on the far side.

/// Serialized-byte budget for one chunk's `data` field. Kept well under
/// the 64 KiB SCTP whole-message ceiling so the bincode envelope
/// `bevy_symbios_multiuser` wraps each `ChunkedPayload` in (enum tag +
/// `msg_id`/`seq`/`total` + the `Vec` length prefix, ~20 bytes) never
/// pushes the wire message over the wall. Also the direct-send threshold:
/// a payload that serializes to `<=` this rides one message unchunked.
pub const RELIABLE_CHUNK_DATA_BYTES: usize = 48 * 1024;

/// Total bytes the inbound chunk-reassembly buffer may hold across all
/// in-flight partial messages before the oldest partials are evicted. A
/// DoS bound: a peer streaming half-finished chunk sets cannot grow a
/// guest's resident set without limit. Sized for a couple of concurrent
/// max-size (900 KiB) reassemblies with headroom.
pub const MAX_REASSEMBLY_BUFFER_BYTES: usize = 4 * 1024 * 1024;

/// Bookkeeping cost charged against
/// [`MAX_REASSEMBLY_BUFFER_BYTES`] for one in-flight reassembly, on top
/// of the payload bytes it holds (#1114).
///
/// The budget used to count payload only, which a flooding peer walked
/// straight past: a one-byte fragment with a fresh `msg_id` allocates a
/// slot vector for the whole declared message plus a `Partial` and a
/// HashMap entry - some hundreds of bytes - and charged one byte for it.
/// The cap could therefore never be reached, and partials grew until the
/// ten-second age sweep happened to catch them.
///
/// `PER_SLOT` is `size_of::<Option<Vec<u8>>>()` (24 on 64-bit); `BASE`
/// covers the `Partial` struct, the map entry and allocator overhead.
/// Both are deliberately approximate: the point is that opening a
/// reassembly costs something, not that the figure is exact.
pub const REASSEMBLY_SLOT_OVERHEAD_BYTES: usize = 24;
/// See [`REASSEMBLY_SLOT_OVERHEAD_BYTES`].
pub const REASSEMBLY_PARTIAL_OVERHEAD_BYTES: usize = 128;

/// Most in-flight reassemblies one peer may hold open (#1114).
///
/// A byte budget alone cannot bound the *count*, and the count is what
/// the per-fragment sweep costs are proportional to. The sender chunks
/// one message at a time, so a handful covers every legitimate case
/// (an interleaved directed room push plus a broadcast, say); past it
/// the peer's own oldest partial is dropped to make room. Per-sender,
/// so a flooding peer can only ever evict its own work.
pub const MAX_REASSEMBLIES_PER_PEER: usize = 8;

/// Most in-flight reassemblies across all peers. With the per-peer cap
/// above this is a second-order guard for a room full of peers all
/// chunking at once.
pub const MAX_REASSEMBLIES_TOTAL: usize = 64;

/// How often the stale-partial sweep may run, in seconds (#1114).
///
/// The sweep is O(partials) and used to run on *every* fragment, so a
/// flooding peer made the per-frame drain quadratic and pinned the main
/// thread. Partials are only ever dropped for being older than
/// [`MAX_REASSEMBLY_AGE_SECS`], so running it on a timer instead costs
/// at most one extra sweep interval of lifetime for a dead partial.
pub const REASSEMBLY_SWEEP_INTERVAL_SECS: f64 = 1.0;

/// How long a failed rigged-body resolution is left alone before the
/// peer's references are tried again, and how far that wait doubles
/// (#1113).
///
/// A reference that cannot resolve - a wardrobe rkey minted by "wear a
/// fresh body" but not yet published, a deleted record, a PDS that is
/// down - used to be retried by every client in the room on every
/// frame, because nothing recorded the failure: one peer with a
/// dangling pointer turned every guest into a continuous load generator
/// against `plc.directory` and a stranger's PDS. The backoff is per
/// reference *set*, so the moment the peer edits what they wear (or
/// finally publishes it) the wait is discarded and the new references
/// resolve immediately.
pub const RIG_RESOLVE_RETRY_BASE_SECS: f64 = 2.0;

/// Minimum seconds between two rigged-body resolutions for the SAME
/// peer, whatever they are wearing (#1126).
///
/// The failure backoff above is keyed by reference set, which is right
/// for a reference that cannot resolve and useless against a peer whose
/// references keep *succeeding*: `resolved` is `#[serde(skip)]`, so
/// every inbound `AvatarStateUpdate` arrives unresolved, and a peer
/// alternating between two valid outfits presents a changed set every
/// time. Each round trip then costs every guest in the room a DID
/// document plus a wardrobe record plus up to sixteen attachments, to
/// hosts of the peer's choosing, on the shared `IoTaskPool` - the same
/// pool room loads, gifts and profile fetches queue on.
///
/// So this floor is unconditional rather than "unless the set changed":
/// a condition on the set is exactly what the alternating case defeats.
/// Five seconds is invisible to the legitimate case - a wearer's own
/// edits are already debounced and only need to arrive eventually -
/// and turns an unbounded amplifier into a bounded trickle.
pub const RIG_RESOLVE_MIN_INTERVAL_SECS: f64 = 5.0;
/// Ceiling for the doubling in [`RIG_RESOLVE_RETRY_BASE_SECS`]. A minute
/// is long enough that a room full of unresolvable peers costs nothing,
/// and short enough that a PDS coming back up is picked up while the
/// visitor is still there.
pub const RIG_RESOLVE_RETRY_MAX_SECS: f64 = 60.0;

/// First wait (seconds) before a failed per-peer fetch - the avatar
/// record, the bsky profile, the relationship query - is tried again,
/// and how far that wait doubles (#1217/#1218).
///
/// Each of those fetches used to be one-shot: spawned from a single
/// site on the peer's DID resolving, with no failure state and no
/// retry. One HTTP hiccup at join time therefore lasted the whole
/// session - a DID-seeded stranger standing in for the avatar someone
/// actually published, or a permanent "identifying…" on a peer who was
/// talking to you. Doubling from two seconds keeps a transient blip
/// invisible while an outage settles into a slow poll instead of a load
/// generator aimed at a stranger's PDS.
///
/// The arithmetic is shared with [`RIG_RESOLVE_RETRY_BASE_SECS`] above
/// through `network::presence::next_wait_secs`; these two carry their
/// own numbers because the wardrobe fan-out is N+2 records per attempt
/// and these are one.
pub const PEER_FETCH_RETRY_BASE_SECS: f64 = 2.0;
/// Ceiling for the doubling in [`PEER_FETCH_RETRY_BASE_SECS`]. Matches
/// [`RIG_RESOLVE_RETRY_MAX_SECS`]: long enough that a room full of
/// unreachable peers costs nothing, short enough that a PDS coming back
/// up is picked up while the visitor is still in the room.
pub const PEER_FETCH_RETRY_MAX_SECS: f64 = 60.0;
/// The fewest seconds between the starts of two refreshes of one DID's
/// remembered avatar (#1489), a re-run after a save notice included: a
/// peer whose link flaps, or who sends notices at will, is fetched once
/// a window, not once a reconnect or a notice. A refresh inside the
/// window waits for its end and is not dropped; a retry after a failed
/// attempt keeps its own doubling wait.
pub const PEER_AVATAR_REFRESH_MIN_SECS: f64 = 10.0;
/// Refreshes of remembered avatars running at once (#1489). A hop into a
/// room of familiar faces takes them a few at a time: a fetch holds an
/// IO thread while it runs.
pub const PEER_AVATAR_REFRESHES_IN_FLIGHT: usize = 2;

/// The public web profile for a DID (#1223 f291).
///
/// The app has no report path of its own and its mute is machine-local,
/// so the escalation a user actually has is the one Bluesky provides -
/// block and report at the ATProto layer, where they mean something
/// beyond this client. `bsky.app` resolves a DID in the actor position
/// exactly as it resolves a handle.
pub fn bsky_profile_url(did: &str) -> String {
    format!("https://bsky.app/profile/{did}")
}

/// Seconds of silence from a peer before the roster says they are not
/// responding (#1224 f335).
///
/// A peer entity was despawned by exactly ONE path - the transport's
/// `Disconnected` event - and the client had no liveness check of its
/// own. So whenever the transport failed to report a drop (a wedged
/// data channel, a suspended browser tab, a relay that loses a peer
/// without closing the channel) a body stood frozen indefinitely,
/// counted in the roster and offered as a gift and Visit target that
/// would never answer. A ghost is worse than an absence: it makes the
/// room look occupied.
///
/// Generous against the true cadence: a parked peer still broadcasts
/// every [`STATIONARY_BROADCAST_DIVISOR`]th 64 Hz tick, about twice a
/// second, so fifteen seconds is roughly thirty missed packets.
pub const PEER_QUIET_SECS: f64 = 15.0;

/// Seconds of silence before the peer is despawned outright, with the
/// same presence line the disconnect path writes (#1224 f335).
///
/// Long, because the cost of being wrong is asymmetric: a peer wrongly
/// swept reappears on their next sign of life - the sweep remembers
/// them (#1429; before it did, a swept peer whose tab woke stayed
/// bodiless until their connection cycled) - but a body removed from
/// under a conversation is jarring. Two minutes is well past any
/// transport hiccup and well short of "this room has been lying to me
/// all session".
pub const PEER_GHOST_SECS: f64 = 120.0;

/// How long a swept peer is remembered, so their next transform,
/// identity or hello brings them back (#1429). Their connection
/// usually still stands - a browser tab asleep in the background - and
/// the transport says nothing when it wakes. A connection the transport
/// does close is forgotten at once; this bounds one it never does.
pub const PEER_SWEPT_MEMORY_SECS: f64 = 30.0 * 60.0;

/// Radius (metres) of the translucent stand-in body drawn for a
/// chassis whose real one has not arrived yet (#1217 f328).
///
/// Shared by the peer stand-in and the owner's own (#1255): two
/// differently-shaped placeholders would read as two different kinds
/// of absence, and there is only one.
pub const BODY_PLACEHOLDER_RADIUS: f32 = 0.32;
/// Length (metres) of the stand-in capsule's cylindrical section; the
/// total height is this plus twice [`BODY_PLACEHOLDER_RADIUS`], so
/// roughly a person. A peer chassis broadcasts its transform from the
/// body's centre, and the capsule is centred on its own origin, so the
/// stand-in stands where the peer stands.
pub const BODY_PLACEHOLDER_LENGTH: f32 = 1.06;
/// Colour of the stand-in. Deliberately a translucent neutral and not
/// anything a body could be: the point is that it reads as a placeholder
/// rather than as a person who chose to look like this.
pub const BODY_PLACEHOLDER_COLOR: bevy::prelude::Color =
    bevy::prelude::Color::srgba(0.62, 0.68, 0.78, 0.35);

/// Maximum age (seconds) a partial reassembly is kept before it is
/// discarded. Chunks of one message ride the ordered Reliable channel and
/// complete in well under a second on any live link; a partial older than
/// this means the sender vanished mid-message, so the fragments are dead
/// weight.
pub const MAX_REASSEMBLY_AGE_SECS: f64 = 10.0;

/// Minimum spacing (seconds) between successive `RoomStateUpdate`
/// broadcasts. The owner's editor rewrites `LiveRoomRecord` every frame a
/// slider moves; without this debounce a drag would re-broadcast (and,
/// for a large room, re-chunk) the whole record ~60×/s, flooding the
/// ordered Reliable channel and stalling every other reliable message
/// behind head-of-line blocking. The final drag state is always flushed,
/// so guests still converge on the released value - just ~7 Hz instead of
/// per-frame.
pub const ROOM_BROADCAST_MIN_INTERVAL_SECS: f64 = 0.15;

/// The same for a world so heavy that its update goes packed (#2144): on the
/// wire it is lighter than many another, but it is up to three times as much
/// for every guest to read and build.
pub const ROOM_BROADCAST_PACKED_INTERVAL_SECS: f64 = 0.3;

/// The fewest seconds between the starts of two fetches of the room a
/// guest stands in, after its owner's save notices (#1499). A notice is
/// a message the owner sends at will, and each fetch is the whole world,
/// a manifest and every generator record, so notices inside the window
/// wait for its end, the newest of them standing for the rest: delayed,
/// never dropped. An agent saving a world after each change costs its
/// visitors one fetch a window, not one a save.
pub const ROOM_REFRESH_MIN_INTERVAL_SECS: f64 = 10.0;
/// First wait (seconds) after a failed fetch of a saved room, doubling
/// to [`ROOM_REFRESH_RETRY_MAX_SECS`] (#1499).
pub const ROOM_REFRESH_RETRY_BASE_SECS: f64 = 2.0;
/// Ceiling for the doubling in [`ROOM_REFRESH_RETRY_BASE_SECS`].
pub const ROOM_REFRESH_RETRY_MAX_SECS: f64 = 30.0;
/// Failed fetches of one saved room before a guest stops asking (#1499):
/// its owner's next save notice asks again. The world already standing
/// stays, so giving up costs a guest the save, never the world.
pub const ROOM_REFRESH_MAX_ATTEMPTS: u32 = 4;

/// Maximum age (seconds) an `IncomingOfferDialog` is allowed to sit on
/// screen before it is auto-declined and evicted. Without this, an
/// ignored garbage offer would hold the busy-gate forever and lock the
/// recipient out of receiving legitimate gifts for the rest of the
/// session - the dialog's anti-flood property "exactly one offer at a
/// time" turns into a denial-of-service vector when no human is watching
/// to dismiss it. 90 s is long enough for an attentive user to read and
/// respond; past that, declining on the user's behalf is friendlier than
/// silently breaking gifting.
pub const OFFER_DIALOG_TIMEOUT_SECS: f64 = 90.0;

/// Maximum age (seconds) an entry in `PendingOutgoingOffers` is kept
/// before it is treated as abandoned and swept. A peer that goes
/// offline, ignores the packet, or runs a modified client that drops
/// the response would otherwise leave the sender's entry resident
/// forever - across a long session, that's an unbounded leak any
/// peer can provoke. Picked well above
/// [`OFFER_DIALOG_TIMEOUT_SECS`] so a genuine reply (declined-on-
/// timeout from the recipient) still races its own pending entry.
pub const PENDING_OFFER_TIMEOUT_SECS: f64 = 180.0;

/// How long before its giver's [`PENDING_OFFER_TIMEOUT_SECS`] runs out a
/// given world must be answered (#1844). Its parts are fetched after
/// Accept and it is answered when they land, so a slow fetch could
/// answer after the giver's entry was swept - where the answer is
/// dropped, and the giver is told "didn't answer in time" about a world
/// the recipient kept: the opposite outcomes for one offer that
/// `network::lifecycle`'s wall clock exists to rule out (#1216). The
/// margin covers the two machines' clocks disagreeing and the answer's
/// trip; a fetch still running past it gives up and answers `NotFetched`
/// while the giver is still listening.
pub const GIFT_WORLD_ANSWER_MARGIN_SECS: f64 = 30.0;

/// Maximum number of (DID → `AvatarRecord`) entries kept in
/// `PeerAvatarCache`. The cache is only cleared on logout, so a
/// busy hub-room - or a malicious relay cycling thousands of
/// authenticated DIDs in and out - would otherwise grow the
/// resident set without bound across a long session. 256 covers
/// the vast majority of real rooms (a portal-cluster hop brings
/// in low-double-digit peers) while bounding worst-case memory.
pub const MAX_PEER_AVATAR_CACHE_ENTRIES: usize = 256;

/// Maximum number of (DID → cached bsky profile picture) entries kept
/// in `BskyProfileCache` (#1125).
///
/// The unbounded sibling of [`MAX_PEER_AVATAR_CACHE_ENTRIES`], and the
/// more expensive one: each entry holds a decoded `Image` rather than a
/// record. It is populated by every peer Identity and cleared only on
/// logout, so a relay or peer set churning DIDs grew a guest's heap for
/// the length of the session - and wasm never returns heap to the OS.
/// Same bound as its sibling for the same reason: a portal-cluster hop
/// brings in low-double-digit peers.
pub const MAX_BSKY_PROFILE_CACHE_ENTRIES: usize = 256;

/// Edge length the cached profile picture is downscaled to before it
/// reaches `Assets<Image>` (#1125).
///
/// Every consumer draws it through `draw_avatar_icon` at
/// `AVATAR_ICON_PX` (18 logical px), so 64 covers 3.5× device pixel
/// ratio with room to spare. What it replaces is what the source
/// actually is: the bsky CDN resizes, but the wasm path fetches from
/// the DID's own PDS, where the blob is whatever the owner uploaded -
/// up to the 4096 px decode cap, which is 64 MiB of RGBA for ONE
/// entry. Storing the icon at icon size makes each entry 16 KiB, so
/// the bound above is a few megabytes rather than gigabytes.
pub const BSKY_PROFILE_ICON_PX: u32 = 64;

/// How often (seconds) to re-issue the relay **service-auth** token that
/// the WebRTC signaller presents on every (re)connect. `getServiceAuth`
/// mints a short-lived JWT (~60 s on bsky) and the app fetches it once at
/// login; without periodic renewal, any reconnect (portal hop, dead-socket
/// respawn, network flap) more than a token-lifetime later re-handshakes
/// with an expired token and the relay rejects it HTTP 401 (its `exp`
/// hardening), so peers silently fail to (re)join the room (#714). Chosen
/// well inside the relay's own 60 s `exp` leeway so the token the signaller
/// reads at reconnect time is always valid regardless of the exact PDS TTL.
pub const SERVICE_TOKEN_REFRESH_SECS: f64 = 45.0;

/// Consecutive relay service-auth refresh failures after which the client
/// stops treating the outage as a hiccup and says so (#1215).
///
/// At [`SERVICE_TOKEN_REFRESH_SECS`] apart, three in a row is a bit over
/// two minutes of a credential that cannot be renewed - comfortably past
/// any single transient PDS error, and still inside the window where the
/// user's own remedy (sign in again) is worth offering before they have
/// spent an hour building in a world they can no longer rejoin.
pub const SERVICE_TOKEN_FAILURES_BEFORE_ALARM: u64 = 3;

// --- WebRTC ICE (NAT traversal) -----------------------------------------
/// Public STUN servers used for WebRTC ICE server-reflexive candidate
/// discovery. Without at least one STUN server the client gathers only
/// host (and mDNS `.local`) candidates, so two peers on different networks
/// can complete relay signalling yet never form a peer-to-peer data
/// channel - each then sees an empty region. STUN covers full-cone and
/// (port-)restricted-cone NATs; symmetric NAT additionally needs a TURN
/// relay (see [`TURN`]). Peers on the same LAN connect via host candidates
/// regardless, which is why the missing ICE config went unnoticed in
/// same-network testing.
pub const STUN_URLS: &[&str] = &[
    "stun:stun.l.google.com:19302",
    "stun:stun1.l.google.com:19302",
    "stun:stun.cloudflare.com:3478",
];

/// Static TURN configuration. TURN relays media through an operator-run
/// server and therefore needs provisioned credentials, so it is unset by
/// default: fill in a deployed TURN endpoint + long-term credentials (or
/// later wire them from runtime config) to reach peers that STUN alone
/// cannot - chiefly those behind symmetric NAT or UDP-blocking firewalls.
/// An empty `url` runs STUN-only. `matchbox_socket` 0.14 exposes a single
/// [`bevy_symbios_multiuser::prelude::RtcIceServerConfig`], so the TURN url
/// shares the entry's credential with the STUN urls; browsers apply the
/// credential only to `turn:`/`turns:` urls and ignore it for `stun:`, so
/// listing both in one entry is safe.
pub struct TurnConfig {
    pub url: &'static str,
    pub username: &'static str,
    pub credential: &'static str,
}

/// The active TURN relay. `url: ""` disables TURN (STUN-only).
pub const TURN: TurnConfig = TurnConfig {
    url: "",
    username: "",
    credential: "",
};

/// Build the ICE server configuration for the multiuser socket
/// ([`bevy_symbios_multiuser::prelude::SymbiosMultiuserConfig`]'s
/// `ice_servers` field). Returns `None` only when neither STUN nor TURN is
/// configured, which reverts to host-candidate-only (LAN-only) P2P.
pub fn ice_servers() -> Option<bevy_symbios_multiuser::prelude::RtcIceServerConfig> {
    use bevy_symbios_multiuser::prelude::RtcIceServerConfig;
    let mut urls: Vec<String> = STUN_URLS.iter().map(|s| s.to_string()).collect();
    let mut username = None;
    let mut credential = None;
    if !TURN.url.is_empty() {
        urls.push(TURN.url.to_string());
        username = Some(TURN.username.to_string());
        credential = Some(TURN.credential.to_string());
    }
    if urls.is_empty() {
        return None;
    }
    Some(RtcIceServerConfig {
        urls,
        username,
        credential,
    })
}
