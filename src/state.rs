//! Shared ECS state: the `AppState` enum driving the login/loading/ingame
//! state machine, marker components for the local player and remote peers,
//! the rolling chat log, and the live/stored avatar + room + inventory
//! record resources backing the "Live UX" editor paradigm. (The per-peer
//! transform jitter buffer lives in `network`, and the diagnostics session
//! log lives in `diagnostics`.)
//!
//! Peer-to-peer item-offer bookkeeping also lives here:
//! [`IncomingOfferDialog`] is the single active "someone sent you a gift"
//! modal (concurrent offers are auto-declined with "busy" at the network
//! layer), and [`PendingOutgoingOffers`] tracks offers the local user has
//! sent but not yet received a response for, keyed by a session-unique
//! `offer_id` the recipient echoes back in its reply.

use std::marker::PhantomData;

use bevy::prelude::*;

use crate::config;
use crate::network::ChatDelivery;
use crate::pds::{AvatarRecord, InventoryRecord, RoomRecord};

/// Application state machine. `Loading` waits on all six loading tasks -
/// the async heightmap generation task, the ATProto PDS room-record fetch,
/// the local avatar-record fetch, the local inventory-record fetch, the
/// seeded ambient-audio bake, *and* the room compile (`WorldCompiled`) -
/// before handing off to `InGame`, so the terrain collider is solid, every
/// recipe (room + avatar + inventory) is resident, the ambient bed is ready
/// to play, and the world's entities exist when the first gameplay frame
/// runs.
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Login,
    Loading,
    InGame,
}

/// Marks the local player's chassis entity.
#[derive(Component)]
pub struct LocalPlayer;

/// Marks a remote peer's visual entity.
#[derive(Component)]
pub struct RemotePeer {
    pub peer_id: bevy_symbios_multiuser::prelude::PeerId,
    pub did: Option<String>,
    pub handle: Option<String>,
    /// When true: chat messages are ignored and the vessel is hidden.
    pub muted: bool,
    /// Last-applied avatar record from this peer (used to detect changes and
    /// hot-swap archetypes). `None` until the async PDS fetch completes.
    pub avatar: Option<AvatarRecord>,
    /// What wire protocol this peer announced (#1121), from its
    /// [`crate::protocol::OverlandsMessage::Hello`]. `None` means no `Hello`
    /// has arrived - which after
    /// [`crate::config::network::PROTOCOL_ANNOUNCE_GRACE_SECS`] is itself the
    /// answer: the peer is running a build from before the handshake existed,
    /// and its wire layout is unknowable.
    pub build: Option<PeerBuild>,
    /// `Time::elapsed_secs_f64` at the moment this peer connected - the clock
    /// the `Hello` grace period runs against.
    pub connected_at: f64,
}

/// A peer's self-declared wire protocol and build string (#1121).
///
/// Both fields are peer-supplied over an unauthenticated data channel, so
/// nothing this client accepts is gated on them: the protocol number drives
/// a chip on the peer's own row and a session-log line, and decides only what
/// this client SENDS that peer - the first-person flag
/// ([`crate::protocol::FIRST_PERSON_SINCE`]) and a whole avatar or world
/// gift ([`crate::protocol::WHOLE_GIFTS_SINCE`], #1844). The build string is
/// only ever displayed. A peer that lies mislabels itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerBuild {
    /// The peer's [`crate::protocol::PROTOCOL_VERSION`].
    pub protocol: u16,
    /// Human-readable version+sha, for naming the two builds in a bug report
    /// - or [`UNRECOGNISED_BUILD`] (see [`PeerBuild::announced`]).
    pub build: String,
}

/// What stands for a build string that is not in this game's shape.
pub const UNRECOGNISED_BUILD: &str = "unrecognised build";

impl PeerBuild {
    /// What a peer's `Hello` announced, with its build string kept only in
    /// the shape this game names its own builds in (#1432).
    ///
    /// Anything else is the peer's own text, and it would reach every place
    /// the build is shown: its People row, and the warning and session-log
    /// line a mismatch writes - files an agent reads. Checked here, where
    /// the string arrives, so no reader downstream has to.
    pub fn announced(protocol: u16, build: String) -> Self {
        let build = if crate::protocol::is_build_id(&build) {
            build
        } else {
            UNRECOGNISED_BUILD.to_owned()
        };
        Self { protocol, build }
    }
}

/// How this peer's wire compatibility reads right now (#1121). Derived, not
/// stored: [`RemotePeer::compatibility`] computes it from the announcement and
/// the elapsed grace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerCompatibility {
    /// A `Hello` arrived and its protocol equals ours.
    Compatible,
    /// A `Hello` arrived announcing a different protocol.
    Mismatched(u16),
    /// No `Hello` yet, and the grace period has not elapsed.
    Pending,
    /// No `Hello`, and the grace period has elapsed - a pre-handshake build.
    Unannounced,
}

impl RemotePeer {
    /// Read this peer's wire compatibility as of `now`.
    ///
    /// The `Unannounced` arm is the case that matters in practice and the one
    /// a version field alone would miss: every build that shipped before
    /// #1121 announces nothing, so silence - not a number - is how the live
    /// incompatibility presents itself.
    pub fn compatibility(&self, now: f64) -> PeerCompatibility {
        match &self.build {
            Some(b) if b.protocol == crate::protocol::PROTOCOL_VERSION => {
                PeerCompatibility::Compatible
            }
            Some(b) => PeerCompatibility::Mismatched(b.protocol),
            None if now - self.connected_at >= config::network::PROTOCOL_ANNOUNCE_GRACE_SECS => {
                PeerCompatibility::Unannounced
            }
            None => PeerCompatibility::Pending,
        }
    }
}

/// Social-graph resonance state derived from the unauthenticated ATProto
/// `getRelationships` lexicon call.  Updated asynchronously after the peer's
/// Identity arrives so the game loop is never blocked on network I/O.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SocialResonance {
    /// State not yet queried or in flight.
    #[default]
    Unknown,
    /// Query finished: the local actor and remote peer do **not** follow each
    /// other bidirectionally.
    None,
    /// Query finished: both `following` and `followedBy` were present.
    Mutual,
    /// The query could not be answered - a non-2xx response, a transport
    /// error, a JSON decode failure or the wrapping timeout (#1218 f297).
    ///
    /// This arm exists because the three failure paths used to return
    /// [`None`](Self::None), whose doc comment asserts a fact about the
    /// social graph that a failed lookup cannot support. The ★ is the only
    /// trust signal the social UI carries - it is what a user leans on
    /// deciding whether to accept a gift or follow a stranger through a
    /// portal - and a signal that fails closed with no distinction between
    /// "no" and "couldn't ask" quietly under-reports friends.
    ///
    /// Retried on the shared doubling backoff, so a transient AppView hiccup
    /// does not settle a relationship for the session.
    Failed,
}

/// One row in the rolling chat HUD. The optional `did` is filled in when
/// the message originated from a known peer entity (or from the local
/// session) so the chat panel can look up the author's bsky profile
/// picture in [`crate::avatar::BskyProfileCache`] and render it as a
/// small icon next to the handle. Messages with no DID - e.g. an
/// unauthenticated test write - render text-only with a placeholder.
#[derive(Clone, Debug)]
pub struct ChatEntry {
    pub did: Option<String>,
    pub author: String,
    pub text: String,
    /// Wall-clock arrival time as Unix seconds (#846). The old field was
    /// a pre-formatted minutes-since-app-launch string - meaningless
    /// across peers and sessions. Raw epoch here; the HUD renders local
    /// HH:MM via [`clock_hhmm`].
    pub at_epoch_secs: i64,
    /// What became of this line if WE sent it (#1213). Inbound chat,
    /// presence lines and system notices carry
    /// [`ChatDelivery::NotApplicable`] and render no annotation; a local
    /// send that reached nobody renders a weak suffix, because pushing it
    /// into the HUD byte-identically to a delivered one made the sender's
    /// own window the lie.
    pub delivery: ChatDelivery,
}

/// Current wall-clock time as Unix seconds. `chrono`'s clock is backed
/// by JS `Date` on wasm (`wasmbind`), so this is safe on both targets -
/// `std::time::SystemTime` panics on wasm32 (known gotcha).
pub fn now_epoch_secs() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Real seconds elapsed since a wall-clock stamp taken by
/// [`now_epoch_secs`] (#1216).
///
/// The clock every deadline the OTHER end is also counting has to run on.
/// Bevy's `Res<Time>` is the virtual clock, which clamps each frame's delta
/// to `DEFAULT_MAX_DELTA` (250 ms): a suspended laptop or a backgrounded tab
/// advances `elapsed` by a quarter second, not by the wall-clock gap. Two
/// machines that were asleep for different lengths therefore accumulate
/// different amounts of "time", and a gift offer can expire on the sender
/// while the recipient still has a live dialog - the sender toasted that
/// nobody answered while the recipient was accepting.
///
/// Clamped at zero: a wall clock can step backwards (NTP, a timezone-naive
/// user setting the date), and a negative age would read as a deadline that
/// has receded. Erring toward "just arrived" delays an expiry rather than
/// firing one early, which is the safe direction for a countdown a person
/// is watching.
///
/// Keep `Res<Time>` for anything that should pause with the game; a
/// deadline shared with a peer is not one of those.
pub fn real_secs_since(epoch_secs: i64) -> f64 {
    (now_epoch_secs() - epoch_secs).max(0) as f64
}

/// Render an epoch stamp as the viewer's local `HH:MM` (#846).
pub fn clock_hhmm(epoch_secs: i64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp(epoch_secs, 0)
        .map(|utc| {
            utc.with_timezone(&chrono::Local)
                .format("%H:%M")
                .to_string()
        })
        // The app's one spelling of "unknown" is the em dash (#1264
        // f231); `--:--` was this function's private dialect, and it
        // reads as a time whose digits happen to be missing rather than
        // as a stamp that could not be resolved.
        .unwrap_or_else(|| "\u{2014}".to_owned())
}

/// Rolling chat history shown in the HUD.
#[derive(Resource, Default)]
pub struct ChatHistory {
    pub messages: Vec<ChatEntry>,
    /// Messages arrived since the Chat window was last open - drives the
    /// toolbar's "Chat (n)" badge (#835), which is the only way an
    /// incoming message is visible at all with the window shut.
    ///
    /// `network::inbound` counts EVERY arrival; `ui::toolbar` zeroes this
    /// on every frame the window is open, and that clear is the whole of
    /// the "was it seen" rule (#1297). The inbound handler used to ask
    /// `UiPanels` first, which made the network layer read the egui layer
    /// to answer a question the egui layer answers a few systems later
    /// anyway.
    pub unread: usize,
    /// The half-typed line sitting in the chat input (#1140). It lived in
    /// a `Local<String>` on `chat_ui`, which no teardown can reach - so a
    /// sentence typed before logging out was still in the box when the
    /// NEXT user logged in on the same machine. Anything session-scoped
    /// has to live somewhere logout can scrub, and the history it belongs
    /// to is already that place.
    pub draft: String,
    /// How many entries have ever been pushed (#1417). `messages` is capped
    /// and cleared on travel, so neither its length nor an index says which
    /// lines are new; this count only ever grows (until logout replaces the
    /// whole history), so a reader that remembers it knows exactly how many
    /// arrived since it last looked. The agent client turns them into
    /// events that way.
    pub pushed: u64,
}

impl ChatHistory {
    /// Append a wall-clock-stamped entry, enforcing the rolling cap
    /// (#846). The cap used to live only on the inbound path - local
    /// sends and the presence/system lines grew the history unboundedly.
    /// EVERY writer routes through here now.
    pub fn push(
        &mut self,
        did: Option<String>,
        author: impl Into<String>,
        text: impl Into<String>,
    ) {
        self.push_with(did, author, text, ChatDelivery::NotApplicable);
    }

    /// Append a line the LOCAL user just sent, stamped with what actually
    /// became of it (#1213). Only `chat_ui` calls this - every other writer
    /// is reporting something that already arrived, and uses [`push`].
    ///
    /// [`push`]: ChatHistory::push
    pub fn push_sent(
        &mut self,
        did: Option<String>,
        author: impl Into<String>,
        text: impl Into<String>,
        delivery: ChatDelivery,
    ) {
        self.push_with(did, author, text, delivery);
    }

    /// The single funnel both public writers route through, so the rolling
    /// cap and the wall-clock stamp cannot be bypassed by either.
    fn push_with(
        &mut self,
        did: Option<String>,
        author: impl Into<String>,
        text: impl Into<String>,
        delivery: ChatDelivery,
    ) {
        self.messages.push(ChatEntry {
            did,
            author: author.into(),
            text: text.into(),
            at_epoch_secs: now_epoch_secs(),
            delivery,
        });
        self.pushed += 1;
        let cap = crate::config::ui::chat::MAX_HISTORY_ENTRIES;
        if self.messages.len() > cap {
            let drop = self.messages.len() - cap;
            self.messages.drain(..drop);
        }
    }
}

/// Relay hostname captured at login, used when building the room URL.
#[derive(Resource, Clone)]
pub struct RelayHost(pub String);

/// The DID of the room (overland) we are currently visiting.
/// If the user leaves the login field blank, this defaults to their own DID
/// (i.e. "home").
#[derive(Resource, Clone)]
pub struct CurrentRoomDid(pub String);

/// Which half of a journey is running (#1231 f20).
///
/// The two halves look nothing alike from the player's seat and had to be
/// told apart: the first is a network wait that can be given up on, the
/// second is a local build that cannot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TravelPhase {
    /// Fetching the destination's room record. Cancellable - nothing has
    /// been swapped yet, and the fetch can outlast a minute on a bad
    /// network (#1231 f25).
    Fetching,
    /// The record has landed and been installed; the terrain is
    /// regenerating and the world is compiling a time-slice at a time.
    /// Nothing to cancel - the world being left no longer exists.
    Building,
    /// No journey: the world being shown is built again where it stands,
    /// because the outside-media policy switched (#1976). The same wait as
    /// [`Self::Building`] behind the same veil and the same hold, released
    /// by the same gate - but the player has not moved, so the release
    /// leaves them where they are: no landing, and nothing set down.
    Rebuilding,
}

/// Why something a held player cannot do is unavailable while the world is
/// rebuilt where they stand (#1976): one reason, on every surface that would
/// otherwise say the player is travelling - which they are not.
pub const WORLD_REBUILDING_REASON: &str = "The world is being rebuilt - a moment.";

/// Whether photo mode is on (#1972, #1973), in any of its states: framing,
/// the shutter, developing or the preview.
///
/// Read by `editor_gizmo`'s two scene pickers, so a click into the world
/// picks nothing and opens no scene menu while a photo is in hand, and by
/// `player`'s freeze, which holds the body - an airborne craft included,
/// with its momentum kept for the release - for the whole of photo mode.
///
/// Written once a frame in `PreUpdate` by `ui::photo::mirror_photo_mode`
/// from the ui layer's photo mode - the `player::RigHold` shape of #1158.
/// Default `false`: a frame with no mirror picks and moves as before.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhotoModeOn(pub bool);

/// Inserted when the player touches an inter-room portal. Freezes local
/// movement and triggers an async fetch of the target room record while
/// keeping the player in AppState::InGame.
///
/// It stays through the [`Building`](TravelPhase::Building) half too
/// (#1231 f20). It used to be removed the frame the *record* landed, which
/// is several seconds before the destination exists: the freeze released
/// and the card vanished while terrain regen had not started and the
/// time-sliced compile had not run, so the player was dropped at the
/// landing pose - `y = 0` for a gateway hop, frequently below the ground
/// still under their feet - to watch the world assemble around them with
/// no overlay, spinner or line. Every suppressor in the app already keys
/// off `TravelingTo.is_some()`, so carrying a phase on it rather than
/// adding a second marker is what makes it impossible to miss one.
#[derive(Resource, Clone)]
pub struct TravelingTo {
    pub target_did: String,
    /// Arrival position. `Some` for a classic portal with a baked target;
    /// `None` (#745, gateway travel) defers to the destination record's
    /// `default_landing` - resolved when the fetched record lands, falling
    /// back to the legacy origin scatter when the destination has none.
    pub target_pos: Option<Vec3>,
    /// The name the surface that started this travel already had for the
    /// destination (#1231 f27), or `None` when it had none.
    ///
    /// `BskyProfileCache` is filled by peer-driven fetches only, so a
    /// gateway row that just rendered "@alice" does NOT put her in it -
    /// and the overlay one click later fell back to `did:plc:abcdefgh…`
    /// for the same person. The row had the handle; it just threw it away.
    pub target_label: Option<String>,
    pub phase: TravelPhase,
}

/// Spawn-pose handoff from the login pipeline (fresh login or resume) into
/// `spawn_local_player`. Inserted by the login completion / resume systems
/// when the URL/CLI boot params asked for a non-default pose; consumed and
/// removed by `spawn_local_player` on the first `InGame` frame so a later
/// portal travel or `respawn_if_fallen` can't retroactively reapply it.
#[derive(Resource, Clone, Debug)]
pub struct PendingSpawnPlacement {
    pub pos: Option<crate::boot_params::TargetPos>,
    pub yaw_deg: Option<f32>,
}

/// Outcome of the most recent "Save" round-trip for one
/// editable record. Carried inside the per-record [`PublishFeedback`]
/// resource and rendered verbatim by the shared
/// [`crate::ui::editable::publish_status_line`], so every editor's
/// status line looks and counts identically (the same `(Ns ago)` timer
/// for both Success *and* Failed).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum PublishStatus {
    #[default]
    Idle,
    /// A save is in flight; `since_secs` is when it was dispatched, so the
    /// status line can count up against the task deadline (#1206).
    Publishing {
        since_secs: f64,
    },
    Success {
        at_secs: f64,
    },
    Failed {
        at_secs: f64,
        message: String,
        /// Retrying this save cannot work (#1214): the OAuth refresh token
        /// is expired or revoked, so the identical failure follows every
        /// click. The Save row reads it as a refusal, and
        /// `report_publish_failure` skips the panel force-open that would
        /// otherwise point the owner back at the button that cannot succeed.
        terminal: bool,
    },
}

/// Per-record publish-status resource. Generic over the record type so
/// the Room, Avatar and Inventory editors each get their **own**
/// instance: publishing one record can no longer overwrite another
/// editor's status line - the bug that came from a single shared
/// `PublishFeedback`. One is registered per record in [`crate::run`]
/// (`PublishFeedback<RoomRecord>`, `<AvatarRecord>`,
/// `<InventoryRecord>`).
#[derive(Resource)]
pub struct PublishFeedback<R: Send + Sync + 'static> {
    pub status: PublishStatus,
    /// Throttled cache of what the live record's next save would write,
    /// feeding the shared row's budget readout (#694, #1207). Refreshed by
    /// each editor at
    /// [`crate::config::ui::editor::SIZE_READOUT_REFRESH_SECS`] cadence
    /// while its window is open - a full serialize per frame would be
    /// wasted work. Default (unmeasured) until the window first opens.
    pub live_size: crate::pds::record_size::SizeReadout,
    /// When `live_size` was last refreshed (`Time::elapsed_secs_f64`).
    pub live_bytes_at: Option<f64>,
    /// How long the save in flight may run before it is given up, when that
    /// is not the fixed [`crate::basis::http::PUBLISH_TASK_DEADLINE`]: an
    /// Inventory save is many requests - the listing of the saved stash,
    /// the probes, the batches - each bounded on its own, and its deadline
    /// grows with them (#1839, #1845) - so the status line names THAT
    /// deadline ([`crate::ui::editable::status_line_text_within`]). Set for
    /// every Inventory save; `None` for the World and the Avatar, whose
    /// deadline is the fixed one. Kept by the save's poll.
    pub gives_up_after_secs: Option<f64>,
    _record: PhantomData<fn() -> R>,
}

impl PublishStatus {
    /// Whether a save is in flight - the one state the Save row disables
    /// every button in.
    pub fn is_publishing(&self) -> bool {
        matches!(self, Self::Publishing { .. })
    }
}

// Hand-written (not derived): `#[derive(Default)]` would wrongly demand
// `R: Default`, but no record type implements `Default` the same way
// (Room/Avatar are DID-seeded). `PhantomData<fn() -> R>` is
// `Send + Sync` for *any* `R`, so the resource bound only needs
// `R: 'static`.
impl<R: Send + Sync + 'static> Default for PublishFeedback<R> {
    fn default() -> Self {
        Self {
            status: PublishStatus::Idle,
            live_size: crate::pds::record_size::SizeReadout::default(),
            live_bytes_at: None,
            gives_up_after_secs: None,
            _record: PhantomData,
        }
    }
}

/// What kept the loader from installing the owner's real record (#1265 f210).
///
/// The two causes have **opposite remedies**, and the room banner used to
/// assert the first one whatever had happened. A decode failure is permanent -
/// the record on the PDS exists, this build cannot read it, no amount of
/// retrying helps, and deliberately overwriting it is the way out. An
/// unreachable server is the reverse: the stored record is very probably
/// healthy and simply unread, and that same overwrite is a hard delete of it.
/// So the cause has to travel with the reason string; a free-text `reason`
/// alone let "PDS unreachable - …" render under the headline "incompatible
/// with this build", above a button that destroys the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryCause {
    /// The stored record was fetched and could not be decoded against this
    /// build's schema (lexicon drift, a partially-migrated field). Permanent,
    /// and the one cause that knows the stored record is unusable *here*.
    Decode,
    /// The record was never read at all - the retry budget ran out, or the
    /// identity did not resolve. Says nothing about the stored record's
    /// health, so nothing may be offered that destroys it.
    Unreachable,
}

/// Present when the room-record fetch fell through to the default homeworld
/// without reading the owner's real record - either the PDS response could
/// not be decoded against the current `RoomRecord` schema, or the fetch never
/// succeeded ([`RecoveryCause`]). The world editor shows a recovery banner
/// while this resource is set, and on `Decode` only it also offers the
/// deliberate overwrite that gets the owner out of a permanently unreadable
/// record.
#[derive(Resource, Debug, Clone)]
pub struct RoomRecordRecovery {
    /// Which of the two situations this is - the banner's headline, its
    /// detail prefix and whether the destructive reset is offered at all
    /// all branch on it.
    pub cause: RecoveryCause,
    /// Human-readable decode or fetch error, shown in the banner so the
    /// owner understands why recovery is active.
    pub reason: String,
}

/// Present when the avatar-record fetch fell back to the DID default for
/// an unrecoverable reason - decode failure or an exhausted retry budget
/// (#840). Live and Stored are both the default, so "dirty" reads clean
/// while the real record still sits on the PDS: the Avatar editor shows
/// a banner and the first publish asks for confirmation before it
/// overwrites the stored copy. Cleared by a successful fetch, by that
/// confirmed publish, and on logout.
#[derive(Resource, Debug, Clone)]
pub struct AvatarRecordRecovery {
    /// Human-readable fetch/decode error, shown in the banner.
    pub reason: String,
}

/// Present when the inventory fetch fell back to the empty default after
/// its (short) retry budget (#840) - the session is "degraded": the
/// stash shows empty while items may still exist on the PDS, and an
/// unconfirmed publish would wipe them. Same lifecycle as
/// [`AvatarRecordRecovery`].
#[derive(Resource, Debug, Clone)]
pub struct InventoryRecordRecovery {
    /// Human-readable fetch error, shown in the banner.
    pub reason: String,
}

/// Present after an inventory save failed (#1845) until one lands or a
/// fresh copy of the stash is fetched: a failed save's outcome is not
/// known - a timeout, or a connection lost after the request was sent, may
/// have landed some or all of it - so `stored` may be behind the data
/// server. While it stands the inventory counts as having something to
/// save even when `live` equals `stored`: a Revert after such a failure
/// (`live = stored`) would otherwise read "nothing to save", and the
/// reverted edit - or an item deleted and then reverted - would be what
/// the next login shows. A save plans against what the data server holds,
/// so the save it allows writes exactly what is needed, nothing when
/// nothing is. Read by the Save row, Ctrl+S, the logout guard and the
/// agent's `save inventory`.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct InventorySaveUnsettled;

/// The local player's **live** avatar record - what the editor sliders
/// mutate in real time and what gets broadcast to peers. Diverges from
/// `StoredAvatarRecord` until the owner presses "Publish" (or reverts).
#[derive(Resource, Clone)]
pub struct LiveAvatarRecord(pub AvatarRecord);

/// The last known PDS-persisted avatar record. Populated by the loading
/// fetch and replaced on a successful publish; used by the "Load from PDS" button
/// to restore the sliders to the committed state.
#[derive(Resource, Clone)]
pub struct StoredAvatarRecord(pub AvatarRecord);

/// A room record from the owner's other session, held back because this
/// session has unpublished edits. Present only while the question is open;
/// session-scoped (torn down at logout, dropped on portal travel).
///
/// Lives here rather than in `ui::other_session` for the same reason
/// [`RoomWriteSignals`] does (#1297): its writers are `network::inbound`
/// (which parks the record) and `player::portal` (which drops it on the
/// way out of the room), both domain systems that were importing the
/// egui layer to name a record. The keep-or-take DIALOG stays in
/// `ui::other_session`, which is where a modal belongs.
#[derive(Resource, Debug)]
pub struct OtherSessionRoom {
    pub record: RoomRecord,
}

/// Why a save of an `R` wrote nothing and asks instead (#2068).
#[derive(Debug)]
pub enum SaveQuestionCause<R> {
    /// Another session saved since this one loaded.
    Changed(crate::pds::ChangedElsewhere<R>),
    /// The saved copy holds what this build would drop.
    Newer(crate::pds::NewerCopy),
}

/// One held-back save, waiting for a person or the agent to answer.
#[derive(Debug)]
pub struct SaveQuestion<R> {
    pub cause: SaveQuestionCause<R>,
    /// What saving this session's copy would remove from the other one, in
    /// words, as judged when the save was held back.
    pub lost: Vec<String>,
}

/// The open questions of held-back saves, one per record (#2068). Present
/// only while one is open; session-scoped (torn down at logout, dropped on
/// portal travel). Its writers are the save polls, its dialog and its
/// answers are `ui::save_question`'s.
#[derive(Resource, Debug, Default)]
pub struct SaveQuestions {
    pub room: Option<SaveQuestion<RoomRecord>>,
    pub avatar: Option<SaveQuestion<AvatarRecord>>,
    pub inventory: Option<SaveQuestion<crate::pds::InventoryRecord>>,
}

impl SaveQuestions {
    pub fn is_empty(&self) -> bool {
        self.room.is_none() && self.avatar.is_none() && self.inventory.is_none()
    }

    /// Take the question about `kind` off the table, unanswered.
    pub fn drop_one(&mut self, kind: crate::diagnostics::event::RecordKind) {
        use crate::diagnostics::event::RecordKind;
        match kind {
            RecordKind::Room => self.room = None,
            RecordKind::Avatar => self.avatar = None,
            RecordKind::Inventory => self.inventory = None,
        }
    }
}

/// What the inbound arm does with a same-owner `RoomStateUpdate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SameOwnerUpdate {
    /// Identical to the local live record - the echo. Touch nothing.
    Ignore,
    /// Local is clean: install it, and say so.
    Apply,
    /// Local has unpublished edits: park it and ask.
    Hold,
}

/// The decision, pure so it can be tested without a socket.
pub fn classify_same_owner_update(
    local_dirty: bool,
    incoming_equals_live: bool,
) -> SameOwnerUpdate {
    if incoming_equals_live {
        SameOwnerUpdate::Ignore
    } else if local_dirty {
        SameOwnerUpdate::Hold
    } else {
        SameOwnerUpdate::Apply
    }
}

/// The local **live** room record - what the World Editor's widgets,
/// the 3D gizmo commit and the inventory drag-drop mutate in place, and
/// what the world compiler / terrain / network broadcast read each
/// frame. Diverges from [`StoredRoomRecord`] until the owner Publishes
/// (or reverts via Load / Reset). This is the same Live/Stored split
/// [`LiveAvatarRecord`] and [`LiveInventoryRecord`] use, so all three
/// editors share one mental model and one Save/Load/Reset
/// implementation ([`crate::ui::editable`]).
/// Raised by the non-editor writers of [`LiveRoomRecord`] in the same
/// system (and frame) that writes the record, consumed by
/// [`crate::ui::undo::capture_room_history`] when it observes the
/// corresponding tick.
/// The avatar record has no non-editor writers, so no counterpart
/// exists for it.
///
/// Lives here rather than in `ui::undo` (#1158): its writers are
/// `network::inbound`, `terrain::lots` and `player::portal` - domain
/// systems that were importing the egui layer for two bools. The undo
/// STACK stays in `ui::undo`, which is where an editor's history
/// belongs; this is the signal that crosses into it.
#[derive(Resource, Default)]
pub struct RoomWriteSignals {
    /// Portal travel / inbound owner broadcast - clear the history.
    pub foreign: bool,
    /// Lot auto-population - fold into the current entry.
    pub derived: bool,
}

#[derive(Resource, Clone)]
pub struct LiveRoomRecord(pub RoomRecord);

/// The last known PDS-persisted room record. [`LiveRoomRecord`] is
/// mutated immediately by the world editor; this one stays pinned to
/// the committed state so "Load from PDS" can discard uncommitted edits
/// and the derived dirty indicator (`records_differ(live, stored)`) has
/// a reference point to diff against. Only the publish-poll system
/// repins it (on success), so the dirty check stays meaningful.
#[derive(Resource, Clone)]
pub struct StoredRoomRecord(pub RoomRecord);

/// Local-only UX preferences that are *not* stored on the PDS (they
/// describe how this client renders the world, not the world itself).
/// Persisted per account on this machine by [`crate::prefs`] (#820,
/// #1407); grow it only with `#[serde(default)]`-compatible fields so old
/// prefs files keep loading.
///
/// Always the settings on screen NOW: the signed-in account's, or while
/// nobody is signed in, defaults under the login screen's theme and size
/// ([`LoginScreenSettings`]). `prefs::follow_session_prefs` swaps the
/// contents when the account changes, so every reader keeps reading this
/// one resource.
#[derive(Resource, Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct LocalSettings {
    /// When true, remote peer transforms are smoothed with a Hermite spline
    /// applied to a delayed jitter buffer.  When false, peers snap to the
    /// latest received packet (useful for debugging raw network latency).
    pub smooth_kinematics: bool,
    /// Which shipped UI palette this account uses (#857, #1407). Applied by
    /// `ui::theme::sync_theme_from_settings`; old prefs files without
    /// the field default to Dark via the struct-level `serde(default)`.
    pub theme: crate::ui::theme::UserTheme,
    /// Camera ground-avoidance mode (#872): whether (and how) the orbit
    /// camera is pulled in to keep terrain out of the shot. Old prefs
    /// files default to the camera-position-only check.
    pub camera_ground_avoidance: crate::camera::CameraGroundAvoidance,
    /// Headroom the ground avoidance keeps between the camera and the
    /// terrain surface, in metres (#872).
    pub camera_ground_clearance_m: f32,
    /// Under a roof the orbit camera stands inside with the body (#2109). On
    /// by default - old prefs files get it through the struct-level
    /// `serde(default)`. Read by `camera::under_a_roof`.
    pub camera_comes_inside: bool,
    /// Draw the world through an orthographic camera instead of a
    /// perspective one (#1603): nothing shrinks with distance, as in a map
    /// or an isometric game. Off by default; old prefs files default off
    /// through the struct-level `serde(default)`. Applied by
    /// `camera::follow_projection_setting`.
    pub orthographic_camera: bool,
    /// Zooming in past the closest orbit looks through the body's own eyes,
    /// and zooming out comes back (#1745). On by default - old prefs files
    /// get it through the struct-level `serde(default)` - and only the zoom's
    /// way in is switched by it: V changes the view either way, and a zoom
    /// out still leaves the eyes. Read by `camera::first_person`.
    pub zoom_into_first_person: bool,
    /// In first person the mouse turns the head with no button held, a
    /// crosshair marks where it points, and a click acts there (#1754). Off
    /// by default - old prefs files get it through the struct-level
    /// `serde(default)`. Esc frees the pointer for the windows and a click on
    /// the world takes it back. Read by `camera::first_person`.
    pub first_person_mouse_look: bool,
    /// How loudly the room's contact effects are allowed to play (#1221
    /// f308). The visual counterpart to the app-wide audio mute, and the
    /// accessibility control the app lacked for flashing and motion.
    pub effects_intensity: EffectsIntensity,
    /// Hang each remote peer's name over their body (#1226 f325). On by
    /// default: without it there is no in-world identity at all, and every
    /// social action the product ships - Mute, Visit, drag-to-gift - is
    /// addressed to a roster row that nothing connects to a body. Off is
    /// for the user who would rather have an uncluttered view of a busy
    /// room than a name over everybody in it.
    pub show_peer_nametags: bool,
    /// Interface scale, applied as egui's `zoom_factor` (#1259 f239).
    ///
    /// The app shipped with no text-size control of any kind, so the
    /// three-palette picker was the whole of its accessibility surface -
    /// and egui's built-in Ctrl+plus / Ctrl+minus, which has always
    /// worked, was documented nowhere and forgotten at every launch
    /// because nothing serialises egui's `Options`. This field is the
    /// durable home for it: [`crate::ui::theme::sync_ui_scale`] pushes it
    /// into the context AND reads the keyboard zoom back out, so the two
    /// controls are one setting.
    ///
    /// Clamped to
    /// [`crate::config::ui::UI_SCALE_MIN`]..=[`crate::config::ui::UI_SCALE_MAX`]
    /// on the way in: a prefs file naming 0.05 would leave the UI
    /// unreadable with no way to reach the slider that fixes it.
    pub ui_scale: f32,
    /// Follow `Url` asset references - images and sounds a record names by
    /// web address - as opposed to the ATProto ones (`AtprotoBlob`,
    /// `DidPfp`), which stay inside Bluesky infrastructure (#1248 f298).
    ///
    /// **What this is really about.** A room reached through a portal or a
    /// gateway is a stranger's, and its record can name any host it likes.
    /// Standing in it makes your client fetch from that host, which discloses
    /// your IP address, roughly where you are, and - for a contact cue, which
    /// fires on touch - when you arrived and when you left. #1127 removed the
    /// crude half of that (http, loopback, private ranges); what remains is
    /// inherent to following an address somebody else chose, and until now it
    /// was neither disclosed nor refusable.
    ///
    /// On by default, because most authored imagery in the product is a URL
    /// and defaulting off would make every visited world worse without the
    /// visitor understanding why. The point is that the choice exists and is
    /// stated.
    pub load_external_assets: bool,
    /// How far from the camera small scattered things - grass, ferns, moss,
    /// reeds, anything up to [`crate::config::draw_distance::SMALL_MAX_M`] -
    /// are still drawn, in metres (#1480); things up to twice that size are
    /// drawn twice as far, and trees and buildings always. Every drawn part
    /// costs a browser CPU each frame whatever its size on screen, and ground
    /// cover is most of a planted world's parts.
    ///
    /// [`crate::config::draw_distance::UNLIMITED_M`] or more is Unlimited: no
    /// cut, drawn out to the fog as before. Old prefs files take
    /// [`crate::config::draw_distance::DEFAULT_M`] through the struct-level
    /// `serde(default)`. Snapped onto the slider's grid and clamped to its
    /// ends on the way in, by `world_builder::draw_distance`, so a hand-edited
    /// file can neither cut at the player's feet nor mint a range per value.
    pub ground_cover_draw_distance_m: f32,
    /// How far off a tree is drawn in full before it changes to a picture of
    /// itself, as a multiple of the usual distance (#2168), which goes by the
    /// tree's size ([`crate::world_builder::far_tree`]). Clamped to the
    /// slider's ends where it is read.
    pub full_detail: f32,
    /// How softly a level of detail changes into the next, and ground cover
    /// ends (#2168): the share of its distance the change is spread over, 0
    /// for all at once. Clamped as the one above.
    pub detail_softness: f32,
    /// How much GPU grass is drawn (#1675): how far around the camera it
    /// reaches and how thick. `None` until it is picked, which draws the
    /// build's default - High on the desktop, Medium in a WebGPU browser,
    /// Low in a WebGL2 one ([`crate::grass::GrassQuality::of`]) - so a
    /// default saved by one browser build is not another's; old prefs files
    /// take `None` through the struct-level `serde(default)`.
    pub grass_quality: Option<crate::grass::GrassQuality>,
    /// Whether the sun throws shadows, and how far (#2073). Drawing the world
    /// once more for them is about half of a planted world's frame in a
    /// browser.
    pub sun_shadows: crate::detail::SunShadows,
    /// Draw less by itself while the frames stay slow (#2073): a cap on the
    /// three settings above, never a change of them. Off holds them as they
    /// are, whatever the frames do.
    pub ease_off: bool,
    /// The world behind an opening is seen in it before one goes through
    /// (#2102), as far as this machine keeps up.
    pub see_through: bool,
    /// The world is seen in the water (#2161), as far as this machine keeps
    /// up. `None` until somebody chooses: then the build's own,
    /// [`Self::WATER_MIRRORS`].
    pub water_mirror: Option<bool>,
    /// The card in this account's first own land (#2079, `ui::own_land`):
    /// whether it is still to come, stands, or was put away for good, and
    /// what is ticked off on it.
    pub own_land_card: crate::ui::own_land::OwnLandCard,
    /// The recipes of the avatars this account put on last from the window for
    /// new avatars (#2121), the newest at the end. A saved avatar does not say
    /// what it was rolled from; held against these, it can be named the next
    /// day and its lines are there to go on from.
    pub avatar_recipes: Vec<String>,
    /// How many worlds the window for new worlds shows at a time, and how many
    /// figures the one for new avatars (#2136). Each window goes by the nearest
    /// number it offers.
    pub new_worlds_shown: u8,
    pub new_avatars_shown: u8,
}

impl LocalSettings {
    /// Whether water mirrors the world until somebody chooses: it is most of
    /// the world drawn twice, which a browser does not do by the way.
    pub const WATER_MIRRORS: bool = !cfg!(target_arch = "wasm32");

    pub fn water_mirrors(&self) -> bool {
        self.water_mirror.unwrap_or(Self::WATER_MIRRORS)
    }

    /// What the two windows show until somebody chooses another number.
    pub const NEW_WORLDS_SHOWN: u8 = 6;
    pub const NEW_AVATARS_SHOWN: u8 = 9;
}

/// How much of a room's authored contact effects a visitor accepts
/// (#1221 f308).
///
/// Portals and gateways invite visitors into rooms authored by strangers,
/// and the recipe driving those effects arrives over the live-preview
/// broadcast. The engine bounded resource use carefully and never bounded
/// GRIEFING: it caps the decal pile at 64 quads while permitting each to be
/// 64 m across at full opacity with a zero cooldown, so a visitor's screen
/// filled with solid colour the moment their feet touched the ground - and
/// the only escape was to leave the room, which is exactly what a griefer
/// wants. There was an app-wide audio mute and no visual equivalent at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EffectsIntensity {
    /// Play what the room authored.
    #[default]
    Full,
    /// Bound the worst of it: decals shrink and fade, a zero cooldown
    /// gets a floor so a Dwell recipe cannot stamp once per frame, a
    /// storm's lightning flashes at a third of its light and of the stops
    /// it opens the exposure by (#1687), and a sliding or swelling part
    /// moves half as far - a belt at half speed over its whole length
    /// (#1935, `world_builder::spin`).
    Reduced,
    /// None at all - the same early-return the empty-registry path already
    /// takes - every turning, sliding or swelling part stands at its
    /// authored pose (#1604, #1935, `world_builder::spin`), and lightning
    /// does not flash, though its thunder sounds (#1687).
    Off,
}

impl EffectsIntensity {
    /// Whether contact effects run at all.
    pub fn plays(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// Multiplier on a decal's authored size and opacity.
    pub fn decal_scale(self) -> f32 {
        match self {
            Self::Full => 1.0,
            // A quarter of 64 m is 16 m: present, and no longer the whole
            // view. Applied to alpha as well, so a "Reduced" screen can
            // always be seen through.
            Self::Reduced => 0.25,
            Self::Off => 0.0,
        }
    }

    /// Least seconds between two stamps of the same recipe on the same
    /// avatar, whatever the room authored.
    pub fn cooldown_floor(self) -> f32 {
        match self {
            Self::Full => 0.0,
            Self::Reduced => crate::config::interaction::REDUCED_EFFECT_COOLDOWN_SECS,
            Self::Off => f32::INFINITY,
        }
    }

    /// The share of a lightning flash drawn (#1687) - of the light it adds
    /// and of the stops it opens the exposure by: the setting the Settings
    /// window offers to anyone for whom flashing is a problem.
    pub fn flash_scale(self) -> f32 {
        match self {
            Self::Full => 1.0,
            Self::Reduced => crate::config::lighting::weather::storm::REDUCED_FLASH,
            Self::Off => 0.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::Reduced => "Reduced",
            Self::Off => "Off",
        }
    }
}

impl Default for LocalSettings {
    fn default() -> Self {
        Self {
            smooth_kinematics: true,
            theme: crate::ui::theme::UserTheme::Dark,
            camera_ground_avoidance: crate::camera::CameraGroundAvoidance::default(),
            camera_ground_clearance_m: crate::basis::view::TERRAIN_CLEARANCE,
            camera_comes_inside: true,
            orthographic_camera: false,
            zoom_into_first_person: true,
            first_person_mouse_look: false,
            effects_intensity: EffectsIntensity::default(),
            show_peer_nametags: true,
            ui_scale: 1.0,
            load_external_assets: true,
            ground_cover_draw_distance_m: crate::config::draw_distance::DEFAULT_M,
            full_detail: 1.0,
            detail_softness: crate::config::draw_distance::SOFTNESS,
            grass_quality: None,
            sun_shadows: crate::detail::SunShadows::default(),
            ease_off: true,
            see_through: true,
            water_mirror: None,
            own_land_card: crate::ui::own_land::OwnLandCard::default(),
            avatar_recipes: Vec::new(),
            new_worlds_shown: Self::NEW_WORLDS_SHOWN,
            new_avatars_shown: Self::NEW_AVATARS_SHOWN,
        }
    }
}

/// The login screen's own settings, shared by every account on this
/// machine (#1407).
///
/// Everything a signed-in session shows is kept per account (see
/// [`crate::prefs`]), but the login screen is the one screen every account
/// on the machine sees, before any of them is known - so how it looks is
/// the machine's to remember. `theme` and `ui_scale` are the login
/// screen's pair: the login card's picker and Ctrl+plus / Ctrl+minus edit
/// them, an account's own pair in [`LocalSettings`] replaces them at
/// sign-in, and they come back at logout. A new account's first pair is
/// copied from here (owner decision 2026-09-22), so a high-contrast or
/// large-text choice made to get through the sign-in carries into that
/// account's first session.
#[derive(Resource, Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct LoginScreenSettings {
    /// The login screen's palette.
    pub theme: crate::ui::theme::UserTheme,
    /// The login screen's interface size. Clamped where
    /// [`LocalSettings::ui_scale`] is, on its way through the live
    /// settings.
    pub ui_scale: f32,
    /// Build and slowly orbit a live seeded demo world behind the login
    /// screen (#897). Off ⇒ the login screen keeps its sky-gradient
    /// backdrop and skips the pre-login world build entirely. Set from the
    /// in-game Settings window, and still the machine's: it is a statement
    /// about the one screen no account owns.
    pub world_backdrop: bool,
}

impl Default for LoginScreenSettings {
    fn default() -> Self {
        let local = LocalSettings::default();
        Self {
            theme: local.theme,
            ui_scale: local.ui_scale,
            world_backdrop: true,
        }
    }
}

/// The owner's **live** inventory record - the in-memory copy the Inventory
/// window mutates in place. Divergence from [`StoredInventoryRecord`] drives
/// the "Save" button's dirty indicator.
#[derive(Resource, Clone)]
pub struct LiveInventoryRecord(pub InventoryRecord);

/// Last known PDS-persisted inventory record. Populated by the loading
/// fetch and replaced on a successful publish; nothing else should mutate
/// it so the dirty check against `LiveInventoryRecord` stays meaningful.
#[derive(Resource, Clone)]
pub struct StoredInventoryRecord(pub InventoryRecord);

/// One editable, PDS-backed record. Lets the Room / Avatar / Inventory
/// editors share a single Save / Load / Reset implementation
/// ([`crate::ui::editable`]) instead of three subtly-divergent
/// hand-rolled variants.
pub trait EditableRecord: Clone + serde::Serialize + Send + Sync + 'static {
    /// The canonical default record for a DID. Room and Avatar seed
    /// deterministic content from the DID; Inventory ignores it (its
    /// default is an empty stash).
    fn default_for_did(did: &str) -> Self;
    /// Lower-case noun used by the shared status line ("room" → "✓
    /// Saved …"). The editor window title carries the fuller context.
    const NOUN: &'static str;
}

impl EditableRecord for RoomRecord {
    fn default_for_did(did: &str) -> Self {
        crate::worlds::build_room_for_did(did)
    }
    const NOUN: &'static str = "room";
}

impl EditableRecord for AvatarRecord {
    fn default_for_did(did: &str) -> Self {
        crate::vehicles::avatar_for_did(did)
    }
    const NOUN: &'static str = "avatar";
}

impl EditableRecord for InventoryRecord {
    fn default_for_did(_did: &str) -> Self {
        InventoryRecord::default()
    }
    const NOUN: &'static str = "inventory";
}

/// A currently-displayed incoming item-offer modal. Exactly one can be
/// active at a time - this is an explicit anti-spam measure: concurrent
/// offers from other peers are auto-declined with a "busy" reply so a
/// malicious client cannot flood a victim with request dialogs or tie
/// their client up answering queued prompts.
///
/// Muted senders never reach this resource - see
/// [`crate::network`]'s `inbound::handle_incoming_messages`, which
/// short-circuits muted-peer offers into a silent auto-decline before the
/// dialog is constructed.
#[derive(Resource, Clone, Debug)]
pub struct IncomingOfferDialog {
    pub offer_id: u64,
    pub sender_peer_id: bevy_symbios_multiuser::prelude::PeerId,
    pub sender_did: String,
    /// The best name we have for the sender, off the ONE ladder
    /// ([`crate::network::PeerLabel`], #1218 f299).
    ///
    /// A `String` here used to fall back to the raw DID, which the modal
    /// then rendered inside an `@`-prefixed sentence - presenting
    /// `@did:plc:z72i7hdynmk6r22z27h6tvur` as the identity the user must
    /// judge, twice, in the app's one blocking dialog, on a countdown. The
    /// typed label is what lets the modal say "we don't know who this is"
    /// instead of guessing.
    pub sender_label: crate::network::PeerLabel,
    pub item_name: String,
    /// What is offered (#1844), already sanitised at the wire seam: a thing
    /// with its wear metadata (#1108) when it is a wearable, a whole avatar,
    /// or a whole world's head - whose contents are fetched from the
    /// sender's data server only after Accept.
    pub item: crate::protocol::GiftItem,
    /// Session-relative seconds the offer arrived. Kept for the session
    /// log, whose other stamps are all on this clock.
    pub arrived_at_secs: f64,
    /// Wall-clock seconds the offer arrived (#1216). The TTL and the
    /// on-screen countdown both run on THIS one - see [`real_secs_since`]
    /// for why a deadline the sender is also counting cannot use the
    /// suspend-clamped virtual clock.
    pub arrived_at_epoch: i64,
}

/// An incoming offer the recipient set aside to make room for (#1220 f288).
///
/// The dialog is a true `egui::Modal`: it paints topmost and blocks
/// background pointer input. So its own "Open Inventory" button - offered on
/// the one failure path it exists for, a full stash - raised the Inventory
/// window UNDER a modal that swallowed every click on it, while the
/// countdown declined the gift out from under the user. The only way to
/// reach the Inventory was to Decline first, which is the outcome the button
/// exists to avoid.
///
/// Holding the offer instead lets the dialog close, the Inventory work, and
/// the offer come back the moment a slot frees. The clock keeps running on
/// [`IncomingOfferDialog::arrived_at_epoch`], so a hold cannot be used to
/// extend an offer past the TTL the sender is also counting.
#[derive(Resource, Clone, Debug)]
pub struct HeldOffer(pub IncomingOfferDialog);

/// DIDs the SIGNED-IN user has muted, persisted across sessions via the
/// prefs layer (#820/#844). The live cache stays `RemotePeer::muted` -
/// this set is the durable source: applied when a peer's DID resolves,
/// updated by every mute toggle. Without it a mute lived on the
/// session-scoped peer entity, so a harasser reset the block by simply
/// reconnecting.
///
/// Scoped to the account, not the machine (#1223 f292) - a block list is a
/// statement about who *you* will not hear, and a shared computer used to
/// hand one user's list to the next, invisibly, since a muted peer renders
/// as a hidden body and a faint dot. Since #1407 it is saved with the rest
/// of the account's settings, in that account's own prefs slot; while
/// nobody is signed in it is empty.
#[derive(Resource, Default, Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct MutedDids(pub std::collections::HashSet<String>);

impl MutedDids {
    /// Record a mute-flag change for `did`. Returns true when the set
    /// actually changed (drives prefs change detection honestly).
    pub fn set(&mut self, did: &str, muted: bool) -> bool {
        if muted {
            self.0.insert(did.to_owned())
        } else {
            self.0.remove(did)
        }
    }

    /// The list in a stable order for display (#1223 f292). A `HashSet`
    /// iterates arbitrarily, and a settings list whose rows reshuffle under
    /// the cursor is one you cannot click an Unmute button in.
    pub fn sorted(&self) -> Vec<&str> {
        let mut dids: Vec<&str> = self.0.iter().map(String::as_str).collect();
        dids.sort_unstable();
        dids
    }
}

/// Offers auto-declined by the busy-gate while the current
/// [`IncomingOfferDialog`] sat on screen (#843). The network layer's
/// single-dialog anti-spam invariant silently declines them; this counter
/// lets the UI say "N more offers arrived while you decided" when the
/// dialog closes, instead of peers' gifts vanishing without a trace.
/// Reset whenever a dialog is answered or evicted.
#[derive(Resource, Default, Debug)]
pub struct BusyAutoDeclines(pub u32);

/// A gift that the local user has sent to a peer but hasn't yet received
/// a response for. Keyed by `offer_id` (the sender-chosen token echoed by
/// the recipient). The resource is a thin map because a single user may
/// fire off several offers to different peers before any response comes
/// back; the per-entry target DID lets us authenticate responses and drop
/// spoofed replies from unrelated peers.
#[derive(Resource, Default, Debug)]
pub struct PendingOutgoingOffers {
    pub by_id: std::collections::HashMap<u64, PendingOutgoingOffer>,
    /// Monotonic counter for generating fresh offer_ids. Scoped per-client
    /// so the ids only have to be unique within this session - the peer
    /// echoes the value back unchanged, and we correlate by id alone.
    pub next_id: u64,
}

#[derive(Clone, Debug)]
pub struct PendingOutgoingOffer {
    pub target_did: String,
    /// How to name the recipient in the sender's own toasts, off the ONE
    /// ladder ([`crate::network::PeerLabel`], #1218 f299) and already
    /// carrying its `@` when - and only when - it is a real handle.
    ///
    /// This used to be a bare handle string with `@` glued on at four call
    /// sites, so a recipient whose profile had not resolved was toasted at
    /// as `@identifying…`, and the DID-head fallback would have read
    /// `@did:plc:z72i7hdy…`. The sigil belongs to the name tier alone.
    pub target_label: String,
    pub item_name: String,
    pub sent_at_secs: f64,
    /// Wall-clock seconds the offer was sent (#1216). The 180 s sweep runs
    /// on this, so a sender who slept and a recipient who did not cannot
    /// settle on opposite outcomes for one `offer_id`.
    pub sent_at_epoch: i64,
}

impl PendingOutgoingOffers {
    /// The id the next [`Self::register`] will use, without consuming it.
    ///
    /// The gift path needs an `offer_id` to build the
    /// [`crate::protocol::OverlandsMessage::ItemOffer`] with, but must not
    /// arm the offer's expiry timer until that message has actually been
    /// handed to the transport (#1123). Registering first meant a send the
    /// chunker refused still logged `ItemOfferSent` and still expired
    /// minutes later as "no answer" - blaming a recipient who was never
    /// asked. Peeking costs nothing if the send is refused: the id is not
    /// consumed and the next gift reuses it.
    pub fn peek_next_id(&self) -> u64 {
        self.next_id
    }

    /// Insert the pending record under an id from [`Self::peek_next_id`],
    /// consuming it.
    pub fn register(
        &mut self,
        id: u64,
        target_did: String,
        target_label: String,
        item_name: String,
        sent_at_secs: f64,
    ) {
        self.next_id = id.wrapping_add(1);
        self.by_id.insert(
            id,
            PendingOutgoingOffer {
                target_did,
                target_label,
                item_name,
                sent_at_secs,
                // Stamped here rather than passed in: every caller would
                // otherwise have to remember to read the same clock, and
                // the deadline is this type's own business.
                sent_at_epoch: now_epoch_secs(),
            },
        );
    }
}

/// How a gift this client offered ended (#1423): accepted or declined by its
/// recipient, and why, or never answered before the offer lapsed here.
/// Written where the answer lands (`network::inbound`) and
/// where the pending sweep gives up (`network::lifecycle`), beside the
/// sender's toasts, which say the same in words. The agent client reads it
/// to tell its operator how a gift went.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct OfferAnswered {
    pub offer_id: u64,
    /// The recipient: the DID the offer was made to, which the answer was
    /// checked to come from.
    pub target_did: String,
    pub outcome: OfferOutcome,
}

/// See [`OfferAnswered`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfferOutcome {
    Accepted,
    Declined(crate::protocol::DeclineReason),
    /// No answer before `config::network::PENDING_OFFER_TIMEOUT_SECS`.
    NoAnswer,
}

#[cfg(test)]
mod same_owner_update_tests {
    use super::*;

    /// #1203. Sequence: edit the world on the laptop for half an hour
    /// without saving; open the same world in a browser on another
    /// machine; the browser's broadcast arrives. The laptop must not
    /// replace its live record - it holds the copy and asks. Two more
    /// sequences ride on the same decision: the echo of our own record
    /// coming back must be ignored (or the two sessions ping-pong
    /// replacements and reset each other's undo rings), and a clean
    /// session simply takes the update.
    #[test]
    fn a_dirty_session_holds_a_clean_one_applies_and_an_echo_is_ignored() {
        assert_eq!(
            classify_same_owner_update(true, false),
            SameOwnerUpdate::Hold
        );
        assert_eq!(
            classify_same_owner_update(false, false),
            SameOwnerUpdate::Apply
        );
        assert_eq!(
            classify_same_owner_update(true, true),
            SameOwnerUpdate::Ignore,
            "an identical record is the echo of our own broadcast"
        );
        assert_eq!(
            classify_same_owner_update(false, true),
            SameOwnerUpdate::Ignore
        );
    }
}

#[cfg(test)]
mod effects_intensity_tests {
    use super::*;

    /// #1221 f308. The sequence: you portal into a stranger's room and your
    /// screen fills with solid colour the moment your feet touch the ground -
    /// a Dwell decal recipe at 64 m, alpha 1.0, cooldown 0, stamping once
    /// per frame per avatar. The engine bounded resource use (64 live
    /// quads) and never bounded griefing, and the only exit was to leave.
    #[test]
    fn each_level_bounds_a_different_half_of_the_attack() {
        // Full is what the room authored - the setting must not change the
        // product for people who never touch it.
        assert!(EffectsIntensity::Full.plays());
        assert_eq!(EffectsIntensity::Full.decal_scale(), 1.0);
        assert_eq!(
            EffectsIntensity::Full.cooldown_floor(),
            0.0,
            "an authored cooldown of zero is legitimate at Full"
        );

        // Reduced bounds BOTH factors: a 64 m quad becomes 16 m, its alpha
        // drops with it, and the per-frame case is gone.
        assert!(EffectsIntensity::Reduced.plays());
        let scaled = 64.0 * EffectsIntensity::Reduced.decal_scale();
        assert!(scaled <= 16.0, "a reduced decal is still {scaled} m across");
        assert!(
            EffectsIntensity::Reduced.decal_scale() < 1.0,
            "opacity scales with size so a Reduced screen can be seen through"
        );
        assert!(EffectsIntensity::Reduced.cooldown_floor() > 0.0);

        // Off is the early return.
        assert!(!EffectsIntensity::Off.plays());
    }

    /// The default is Full: a setting that quietly degraded everybody's
    /// rooms to fix a griefing case would be the wrong trade.
    #[test]
    fn the_default_changes_nothing_for_anyone() {
        assert_eq!(EffectsIntensity::default(), EffectsIntensity::Full);
        assert_eq!(
            LocalSettings::default().effects_intensity,
            EffectsIntensity::Full
        );
    }

    /// Every level has a label, because the control is three buttons and an
    /// unlabelled one is unusable.
    #[test]
    fn every_level_names_itself() {
        for level in [
            EffectsIntensity::Full,
            EffectsIntensity::Reduced,
            EffectsIntensity::Off,
        ] {
            assert!(!level.label().is_empty());
        }
    }
}

#[cfg(test)]
mod mute_list_tests {
    use super::*;

    /// #1223 f292. A `HashSet` iterates arbitrarily, and a settings list
    /// whose rows reshuffle between frames is one you cannot reliably click
    /// an Unmute button in - the click lands on whoever moved into that row.
    #[test]
    fn the_mute_list_renders_in_a_stable_order() {
        let mut muted = MutedDids::default();
        for did in ["did:plc:charlie", "did:plc:alice", "did:plc:bob"] {
            muted.set(did, true);
        }
        assert_eq!(
            muted.sorted(),
            vec!["did:plc:alice", "did:plc:bob", "did:plc:charlie"],
        );
    }
}

#[cfg(test)]
mod peer_compatibility_tests {
    use super::*;
    use crate::config::network::PROTOCOL_ANNOUNCE_GRACE_SECS;

    /// Mint a `PeerId` without naming the `uuid` crate - it wraps a `Uuid`,
    /// which deserializes from its hyphenated string form.
    fn any_peer_id() -> bevy_symbios_multiuser::prelude::PeerId {
        serde_json::from_value(serde_json::Value::String(String::from(
            "00000000-0000-0000-0000-000000000001",
        )))
        .expect("valid uuid")
    }

    fn peer(build: Option<PeerBuild>) -> RemotePeer {
        RemotePeer {
            peer_id: any_peer_id(),
            did: None,
            handle: None,
            muted: false,
            avatar: None,
            build,
            connected_at: 100.0,
        }
    }

    /// #1121. The sequence this reproduces is the one that shipped: a peer
    /// running a build from before `ItemOffer` gained `wear_json` (59ff989)
    /// connects, and every message it exchanges with us that touches a moved
    /// variant fails to decode inside the transport and is dropped. Before
    /// this reading existed there was nothing anywhere - not on the wire, not
    /// on the peer, not in the log - that distinguished that peer from a
    /// healthy one, so a failed gift was indistinguishable from a slow one.
    ///
    /// The grace period is the whole subtlety: such a peer sends no `Hello`,
    /// and neither does a compatible peer during its first frames. Only the
    /// elapsed time separates them, which is why the reading takes `now`.
    #[test]
    fn a_peer_that_never_announces_reads_as_incompatible_only_after_the_grace() {
        let old_build = peer(None);
        assert_eq!(
            old_build.compatibility(100.0),
            PeerCompatibility::Pending,
            "a peer that just connected has not had a chance to announce"
        );
        assert_eq!(
            old_build.compatibility(100.0 + PROTOCOL_ANNOUNCE_GRACE_SECS - 0.5),
            PeerCompatibility::Pending
        );
        assert_eq!(
            old_build.compatibility(100.0 + PROTOCOL_ANNOUNCE_GRACE_SECS),
            PeerCompatibility::Unannounced,
            "silence past the grace is the pre-handshake build reporting itself"
        );
    }

    /// A peer that announces is read on its number alone, with no grace: the
    /// answer is already known, so waiting would only delay the chip.
    #[test]
    fn an_announced_protocol_is_read_immediately_and_either_way() {
        let ours = peer(Some(PeerBuild {
            protocol: crate::protocol::PROTOCOL_VERSION,
            build: String::from("0.7.0+abc"),
        }));
        assert_eq!(ours.compatibility(100.0), PeerCompatibility::Compatible);
        assert_eq!(
            ours.compatibility(100.0 + PROTOCOL_ANNOUNCE_GRACE_SECS * 10.0),
            PeerCompatibility::Compatible,
            "a compatible peer never ages into a warning"
        );

        let theirs = peer(Some(PeerBuild {
            protocol: crate::protocol::PROTOCOL_VERSION + 7,
            build: String::from("9.9.9+def"),
        }));
        assert_eq!(
            theirs.compatibility(100.0),
            PeerCompatibility::Mismatched(crate::protocol::PROTOCOL_VERSION + 7),
            "a declared disagreement needs no grace - it is already the answer"
        );
    }
}

#[cfg(test)]
mod wall_clock_tests {
    use super::*;

    /// THE SEQUENCE (#1216): a peer offers a gift and shuts the laptop lid.
    /// Both ends are counting the same TTL, and the virtual clock stops on
    /// whichever machine slept - so the two disagreed about whether the
    /// offer was still alive, and the sender was told the recipient never
    /// answered while the recipient was accepting.
    #[test]
    fn a_stamp_ages_in_real_seconds() {
        let now = now_epoch_secs();
        assert!(real_secs_since(now) < 2.0, "a fresh stamp is ~0s old");
        assert!(
            (real_secs_since(now - 200) - 200.0).abs() < 2.0,
            "a stamp from 200 real seconds ago is 200s old, however many \
             frames were rendered in between"
        );
        // Past both offer TTLs, which is the decision the sweep makes.
        assert!(real_secs_since(now - 200) > crate::config::network::PENDING_OFFER_TIMEOUT_SECS);
        assert!(real_secs_since(now - 100) > crate::config::network::OFFER_DIALOG_TIMEOUT_SECS);
        assert!(real_secs_since(now - 60) < crate::config::network::OFFER_DIALOG_TIMEOUT_SECS);
    }

    /// A wall clock can step backwards (NTP, a user setting the date). A
    /// negative age would read as a deadline that has receded; clamping to
    /// zero delays an expiry rather than firing one early, which is the
    /// safe direction for a countdown a person is watching and a decision
    /// a peer is mirroring.
    #[test]
    fn a_clock_that_steps_backwards_never_ages_a_stamp_negatively() {
        let future = now_epoch_secs() + 10_000;
        assert_eq!(real_secs_since(future), 0.0);
    }

    /// The offer's wall-clock stamp is taken by `register` itself, not
    /// passed in - every caller reading its own clock is how the two
    /// stamps would drift apart.
    #[test]
    fn registering_an_offer_stamps_the_wall_clock_itself() {
        let mut pending = PendingOutgoingOffers::default();
        let id = pending.peek_next_id();
        pending.register(
            id,
            String::from("did:plc:bob"),
            String::from("bob"),
            String::from("Lamp"),
            12.0,
        );
        let entry = &pending.by_id[&id];
        assert_eq!(entry.sent_at_secs, 12.0, "the virtual stamp is untouched");
        assert!(
            real_secs_since(entry.sent_at_epoch) < 2.0,
            "and the deadline's own clock was read at registration"
        );
    }
}
