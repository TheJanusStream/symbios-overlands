//! Photo mode (#1972, #1973, #1974: the photo card's slices B1 to B3; plan
//! `exports/g28/plan.md` section 2 and the owner's decisions of 2026-12-02
//! in its section 8): the interface steps aside, a viewfinder frames the
//! world as a card, the shutter captures it, and the photo is shown to be
//! saved or shared.
//!
//! **Entering.** "Take a photo" sits under Copy Landmark Link in both chips'
//! menus, the account chip's and the guest chip's (decision 14). It is
//! refused, with the reason painted in the menu because a menu shows no hover
//! (#1336), while a dialog waits for an answer - a journey or a rebuild
//! included ([`dialog_waiting`]) - while a photo is already in hand, and
//! before the body has spawned ([`entry_refusal`]). Entering clears the
//! editors' gizmo selections and an armed drag ([`begin_framing`]).
//!
//! **The states** ([`PhotoMode`]): Framing, the viewfinder with Take and
//! Cancel; Shutter, the frame after Take, which draws the card alone and asks
//! for the window's picture (`Screenshot::primary_window`, no second camera:
//! #1300); Developing, the frame becoming a JPEG off the main thread where
//! the platform has one ([`crate::photo::develop`]); and Preview, the photo
//! in its window with Save, Copy link, Take another and Discard. Take another
//! goes back to Framing; Discard, Cancel and Esc end photo mode.
//!
//! **Hiding the interface.** Every in-game egui system is in [`InGameUi`],
//! a set configured once ([`configure_in_game_ui`]) to run in `InGame` and
//! not while photo mode hides the interface - Framing, Shutter and
//! Developing; the Preview draws it again. No window is hidden by clearing
//! its `UiPanels` flag: prefs would save that as the account's layout (#879,
//! #1407). What else draws over the world and could show a name is in the set
//! too - the overhead name tags, the toasts, the arrival title, the travel
//! card - and the wire box round a hovered body is stood down beside it.
//! Toasts raised while hidden keep their time for when they can be seen
//! ([`hold_toasts_while_hidden`]).
//!
//! **A dialog is never left waiting unseen.** While framing, a dialog that
//! comes up - the unsaved-edits guard behind the window's close button, an
//! expired session, the other session's world, a gift, the gateway's list,
//! a journey or a rebuild - ends photo mode so it can be answered
//! ([`end_photo_mode_when_called_away`]). During the sub-second Shutter and
//! Developing it waits for the Preview, where it is drawn; a journey ends
//! photo mode in any state, and a rebuild in any state but the Preview,
//! which keeps the photo in hand.
//!
//! **The viewfinder** ([`viewfinder_ui`]) is drawn instead of the interface:
//! a card in one fixed look whatever the colour theme (11f), the world shown
//! through it, and a band carrying the caption ([`caption`]) and a small
//! "Symbios Overlands" wordmark (11e). The caption names the world, its owner
//! by verified handle only (11a) - and not at all when the owner's profile
//! labels read as opted out, are not read yet, or could not be read (11b) -
//! and the site's address. No QR code (11d) and no spot link (11c): that is
//! shown beside the preview and copied from it. Take waits, with the reason
//! painted, while the owner's labels are being read.
//!
//! **While photo mode is on** the scene takes no clicks (`state::PhotoModeOn`,
//! mirrored for `editor_gizmo`'s two pickers), the body - a vehicle in
//! flight included - is frozen where it is and keeps its momentum for the
//! release (`player`'s freeze, fed the same mirror), mouse look gives the
//! pointer back (`player::AttentionHeld`), and the camera still turns and
//! zooms: framing a picture is moving the camera. Esc leaves photo mode
//! first (`shortcuts::EscStep::LeavePhoto`); while framing, Enter is the
//! shutter unless a control has the keyboard (13b).
//!
//! **Leaving.** Cancel, Discard, Esc, a dialog while framing, a journey, a
//! rebuild before the photo is in hand, and leaving `InGame`: [`PhotoMode`] and [`PhotoShot`] are
//! session-scoped, so the teardown in `ui::logout` drops them. The picture,
//! its texture and the captured frame go with the [`PhotoShot`] on every way
//! out ([`tidy_photo_shot`]).

use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::tasks::Task;
use bevy_egui::{EguiContexts, egui};

use crate::guest::{OwnerLabels, ProfileLabel};
use crate::state::{
    AppState, CurrentRoomDid, LiveRoomRecord, LocalPlayer, TravelPhase, TravelingTo,
};
use crate::ui::travel::WorldNames;

/// Photo mode, present only while it is on: absent is off.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotoMode {
    /// The viewfinder is up and the interface is hidden.
    Framing,
    /// The frame after Take: the card is drawn without its controls, and
    /// the window's picture of that frame is asked for.
    Shutter,
    /// The captured frame is being made into a photo.
    Developing,
    /// The photo is shown in its window, and the interface is back.
    Preview,
}

impl PhotoMode {
    /// Whether the in-game interface is hidden in this state: all but the
    /// preview, where toasts and dialogs show again.
    fn hides_ui(self) -> bool {
        !matches!(self, Self::Preview)
    }
}

/// Run condition: photo mode hides the in-game interface.
pub fn photo_hides_ui(mode: Option<Res<PhotoMode>>) -> bool {
    photo_mode_hides_ui(mode.as_deref())
}

/// Whether photo mode, if on, hides the in-game interface: Framing, the
/// Shutter and Developing; not the Preview. Pure.
pub(crate) fn photo_mode_hides_ui(mode: Option<&PhotoMode>) -> bool {
    mode.is_some_and(|mode| mode.hides_ui())
}

/// Run condition: the photo is shown in its window.
pub fn photo_previewing(mode: Option<Res<PhotoMode>>) -> bool {
    mode.is_some_and(|mode| *mode == PhotoMode::Preview)
}

/// Whether photo mode, if on, holds attention: what
/// `confirm::mirror_attention_held` ORs into the player's gate. In every
/// state: the body stays where the photo is taken until photo mode ends.
pub(crate) fn photo_holds_attention(mode: Option<&PhotoMode>) -> bool {
    mode.is_some()
}

/// Every in-game egui system: drawn in `InGame`, and not while photo mode
/// hides the interface. `ui::photo` tests hold every `InGame` registration
/// on the egui pass anywhere in `src/` to it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InGameUi;

/// Configure [`InGameUi`] on the egui pass - once, from `lib.rs`.
pub fn configure_in_game_ui(app: &mut App) {
    app.configure_sets(
        bevy_egui::EguiPrimaryContextPass,
        InGameUi
            .run_if(in_state(AppState::InGame))
            .run_if(not(photo_hides_ui)),
    );
}

/// Copy whether photo mode is on into [`crate::state::PhotoModeOn`], for
/// the scene pickers in `editor_gizmo` and the player's freeze. `PreUpdate`;
/// guarded (#879).
pub fn mirror_photo_mode(mode: Option<Res<PhotoMode>>, mut on: ResMut<crate::state::PhotoModeOn>) {
    let next = crate::state::PhotoModeOn(mode.is_some());
    if *on != next {
        *on = next;
    }
}

// ---------------------------------------------------------------------------
// The way in, and what calls the person away
// ---------------------------------------------------------------------------

/// The menu entry's label.
pub(crate) const TAKE_A_PHOTO: &str = "Take a photo";

/// The menu entry's hover, for the moments a hover can show.
pub(crate) const TAKE_A_PHOTO_HOVER: &str = "Hide the interface and frame a picture of this world";

/// Why "Take a photo" waits while a journey runs.
const WHILE_TRAVELLING: &str = "Not while travelling - take one once you have arrived.";

/// Why "Take a photo" waits under a dialog.
const UNDER_A_DIALOG: &str = "Answer the open dialog first.";

/// Why "Take a photo" waits while the gateway's list is open.
const GATEWAY_OPEN: &str = "Close the gateway's list of worlds first.";

/// Why "Take a photo" waits while one is in hand.
const PHOTO_IN_HAND: &str = "A photo is already in hand - finish with it first.";

/// Why "Take a photo" waits for the body.
pub(crate) const NO_BODY_YET: &str = "Available once your avatar has finished appearing.";

/// Every dialog that can want an answer while a photo is framed (#1973),
/// as data: whatever is drawn by a system in [`InGameUi`] and raised from
/// outside it, so it could come up behind a viewfinder that hides it. The
/// list is pinned by `ui::photo` tests against every modal in `src/` and
/// every `resource_exists` gate on an [`InGameUi`] registration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DialogFacts {
    /// A journey or a rebuild (`TravelingTo`).
    pub traveling: Option<TravelPhase>,
    /// The unsaved-edits guard (`UnsavedGuard`): the window's close button
    /// with unsaved edits raises it while framing (`GuardedAction::Quit`),
    /// and a portal or the gateway's lookup raises it for a journey.
    pub unsaved_guard: bool,
    /// An expired session's dialog, not dismissed (`SessionExpired`).
    pub session_expired: bool,
    /// The other session changed the world (`OtherSessionRoom`).
    pub other_session_room: bool,
    /// A save held back over another session's copy (`SaveQuestions`,
    /// unless `OffersAnsweredElsewhere`: the agent's is asked in words).
    pub save_question: bool,
    /// Unsaved changes of an earlier visit wait for their answer
    /// (`DraftQuestion`, #2082).
    pub draft_question: bool,
    /// A gift offer the person answers (`IncomingOfferDialog`, unless
    /// `OffersAnsweredElsewhere`).
    pub incoming_offer: bool,
    /// The gateway's list of worlds (`GatewayPicker`), opened from outside
    /// the set by walking into the zone or by `poll_gateway_destination`.
    pub gateway_picker: bool,
    /// A modal drew on the last egui pass - an editor's confirm or rename,
    /// raised only from a window that is drawn, so at entry only.
    pub egui_modal: bool,
}

/// What is waiting for an answer, as the sentence "Take a photo" paints, or
/// `None` (#1973). A journey first, in a rebuild's own words (#1976), then
/// the gateway's list, then any dialog. Pure: the one predicate the entry
/// and [`photo_mode_yields`] share.
pub(crate) fn dialog_waiting(facts: DialogFacts) -> Option<&'static str> {
    match facts.traveling {
        Some(TravelPhase::Rebuilding) => return Some(crate::state::WORLD_REBUILDING_REASON),
        Some(_) => return Some(WHILE_TRAVELLING),
        None => {}
    }
    if facts.gateway_picker {
        return Some(GATEWAY_OPEN);
    }
    if facts.unsaved_guard
        || facts.session_expired
        || facts.other_session_room
        || facts.save_question
        || facts.draft_question
        || facts.incoming_offer
        || facts.egui_modal
    {
        return Some(UNDER_A_DIALOG);
    }
    None
}

/// The dialogs [`DialogFacts`] reads besides a journey, the unsaved-edits
/// guard and an expired session - which the account chip already holds,
/// one of them mutably, so it reads these alone ([`Self::facts`]).
#[derive(SystemParam)]
pub struct OtherDialogs<'w> {
    other_session_room: Option<Res<'w, crate::state::OtherSessionRoom>>,
    save_questions: Option<Res<'w, crate::state::SaveQuestions>>,
    draft_question: Option<Res<'w, crate::ui::drafts::DraftQuestion>>,
    incoming_offer: Option<Res<'w, crate::state::IncomingOfferDialog>>,
    offers_elsewhere: Option<Res<'w, crate::ui::people::OffersAnsweredElsewhere>>,
    gateway_picker: Option<Res<'w, crate::ui::gateway::GatewayPicker>>,
}

impl OtherDialogs<'_> {
    /// The facts, with the three the caller holds.
    pub(crate) fn facts(
        &self,
        traveling: Option<&TravelingTo>,
        unsaved_guard: bool,
        session_expired: Option<&crate::ui::reauth::SessionExpired>,
        egui_modal: bool,
    ) -> DialogFacts {
        DialogFacts {
            traveling: traveling.map(|t| t.phase),
            unsaved_guard,
            session_expired: session_expired.is_some_and(|expired| !expired.dismissed),
            other_session_room: self.other_session_room.is_some(),
            save_question: self.save_questions.is_some() && self.offers_elsewhere.is_none(),
            draft_question: self.draft_question.is_some(),
            incoming_offer: self.incoming_offer.is_some() && self.offers_elsewhere.is_none(),
            gateway_picker: self.gateway_picker.is_some(),
            egui_modal,
        }
    }
}

/// Every dialog [`DialogFacts`] reads.
#[derive(SystemParam)]
pub struct WaitingDialogs<'w> {
    traveling: Option<Res<'w, TravelingTo>>,
    unsaved_guard: Option<Res<'w, crate::ui::unsaved_guard::UnsavedGuard>>,
    session_expired: Option<Res<'w, crate::ui::reauth::SessionExpired>>,
    others: OtherDialogs<'w>,
}

impl WaitingDialogs<'_> {
    /// The facts as they stand; `egui_modal` from the caller's context.
    pub(crate) fn facts(&self, egui_modal: bool) -> DialogFacts {
        self.others.facts(
            self.traveling.as_deref(),
            self.unsaved_guard.is_some(),
            self.session_expired.as_deref(),
            egui_modal,
        )
    }
}

/// Why "Take a photo" is unavailable, or `None` (#1972): something waiting
/// for an answer (`dialog`, [`dialog_waiting`]), a photo already in hand
/// (`photo_on`), or no body yet (`body_spawned`). Pure.
pub(crate) fn entry_refusal(
    dialog: Option<&'static str>,
    photo_on: bool,
    body_spawned: bool,
) -> Option<&'static str> {
    if let Some(dialog) = dialog {
        return Some(dialog);
    }
    if photo_on {
        return Some(PHOTO_IN_HAND);
    }
    if !body_spawned {
        return Some(NO_BODY_YET);
    }
    None
}

/// Whether photo mode in `mode` gives way to what is waiting (#1973): a
/// journey in any state - the world being photographed is going away - and,
/// before the photo is in hand, a rebuild too, which changes what the card
/// would show; and any dialog while framing, which hides it. Under the brief
/// Shutter and Developing a dialog waits for the Preview, which draws it. A
/// photo in the Preview is kept through a rebuild of the world it shows: it
/// is taken already, and the Preview draws the interface, the rebuild's own
/// card included. Pure.
pub(crate) fn photo_mode_yields(mode: PhotoMode, facts: DialogFacts) -> bool {
    match mode {
        PhotoMode::Preview => facts
            .traveling
            .is_some_and(|phase| phase != TravelPhase::Rebuilding),
        PhotoMode::Framing => facts.traveling.is_some() || dialog_waiting(facts).is_some(),
        PhotoMode::Shutter | PhotoMode::Developing => facts.traveling.is_some(),
    }
}

/// End photo mode when something calls the person away
/// ([`photo_mode_yields`]). `Update`.
pub fn end_photo_mode_when_called_away(
    mut commands: Commands,
    mode: Option<Res<PhotoMode>>,
    dialogs: WaitingDialogs,
) {
    // No egui modal can come up while the set is not drawn, so the egui half
    // is not asked here.
    if let Some(mode) = mode
        && photo_mode_yields(*mode, dialogs.facts(false))
    {
        commands.remove_resource::<PhotoMode>();
    }
}

/// Whether `mode` has just gone to Framing: photo mode opened, or Take
/// another went back to the viewfinder. Every write of [`PhotoMode`] is an
/// insert, so a change is a new state.
fn entered_framing(mode: &Res<PhotoMode>) -> bool {
    mode.is_changed() && **mode == PhotoMode::Framing
}

/// What going to the viewfinder puts away (#1972), the frame after it -
/// on entry and on every Take another, since the Preview draws the
/// interface and the editors may be worked between shots: the World
/// Editor's selection and the Avatar editor's gizmo aims, so no gizmo or
/// highlight stands in the picture, and an armed drag, whose release would
/// place an item through the viewfinder. Each write only when there is
/// something to put away (#879).
pub fn begin_framing(
    mode: Option<Res<PhotoMode>>,
    mut room_editor: ResMut<crate::ui::room::RoomEditorState>,
    mut avatar_editor: ResMut<crate::ui::avatar::AvatarEditorState>,
    mut pending_drop: ResMut<crate::ui::inventory::PendingGeneratorDrop>,
) {
    if !mode.is_some_and(|mode| entered_framing(&mode)) {
        return;
    }
    if room_editor.has_selection() {
        room_editor.clear_selection();
    }
    if avatar_editor.has_gizmo_selection() {
        avatar_editor.clear_gizmo_selections();
    }
    if pending_drop.generator_name.is_some() || pending_drop.peer_target.is_some() {
        pending_drop.generator_name = None;
        pending_drop.peer_target = None;
    }
}

/// Toasts keep their time while photo mode hides them (#1973): each frame
/// the stack is hidden, every toast's expiry moves on by the frame's time,
/// so one raised - or still showing - while hidden has what it had left when
/// the interface returns. Toasts stay hidden while hidden (11g: nothing
/// that can carry a name is drawn over a photo). `Update`; written only with
/// something queued.
pub fn hold_toasts_while_hidden(
    mode: Option<Res<PhotoMode>>,
    time: Res<Time>,
    mut toasts: ResMut<crate::notify::Toasts>,
) {
    if mode.is_some_and(|mode| mode.hides_ui()) && !toasts.is_empty() {
        toasts.hold(time.delta_secs_f64());
    }
}

// ---------------------------------------------------------------------------
// Whose world: the owner's profile labels
// ---------------------------------------------------------------------------

/// A label read in flight. `pub(crate)` for the logout sweep
/// (`ui::logout::SessionTasks`).
#[derive(Component)]
pub struct OwnerLabelsTask {
    did: String,
    task: Task<Option<Vec<ProfileLabel>>>,
}

#[cfg(test)]
impl OwnerLabelsTask {
    /// A read for `did` that never settles.
    pub(crate) fn pending(did: &str) -> Self {
        let pool = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        Self {
            did: did.to_owned(),
            task: pool.spawn(std::future::pending()),
        }
    }
}

/// Read the labels of the owner of the world being photographed
/// ([`crate::guest::profile_labels`]: the AppView, then on "Profile not
/// found" the owner's PDS record), and settle the reads that finished. Once
/// per world per session, the first time photo mode opens there; a read that
/// failed is tried once more, at the next entry into the viewfinder - photo
/// mode opening, or Take another ([`OwnerLabels::begin`]). A guest's world was read by the guest's own
/// admission and asks nothing (`guest::seed_admitted_owner`).
pub fn read_owner_labels(
    mut commands: Commands,
    mode: Option<Res<PhotoMode>>,
    room: Option<Res<CurrentRoomDid>>,
    mut labels: ResMut<OwnerLabels>,
    mut tasks: Query<(Entity, &mut OwnerLabelsTask)>,
) {
    for (entity, mut task) in tasks.iter_mut() {
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.task))
        else {
            continue;
        };
        commands.entity(entity).despawn();
        labels.settle(&task.did, result);
    }
    let (Some(mode), Some(room)) = (mode, room) else {
        return;
    };
    // Looked up without a write first: this runs every frame of photo mode.
    let entering = entered_framing(&mode);
    if labels.read(&room.0).is_some() && !entering {
        return;
    }
    if labels.begin(&room.0, entering).is_none() {
        return;
    }
    let did = room.0.clone();
    let task = bevy::tasks::IoTaskPool::get().spawn(crate::guest::profile_labels(did.clone()));
    commands.spawn(OwnerLabelsTask { did, task });
}

// ---------------------------------------------------------------------------
// The caption
// ---------------------------------------------------------------------------

/// The site's address, printed on every card (11a).
pub(crate) const SITE_ADDRESS: &str = "thejanusstream.github.io/symbios-overlands";

/// The wordmark in the card's band (11e).
const WORDMARK: &str = "Symbios Overlands";

/// What a card says, top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Caption {
    /// The world's own name, its owner's claim.
    pub world: Option<String>,
    /// "@owner's world", by verified handle only.
    pub owner: Option<String>,
}

impl Caption {
    /// The lines in order: the world's name, whose world, the site address.
    pub(crate) fn lines(&self) -> Vec<&str> {
        self.world
            .as_deref()
            .into_iter()
            .chain(self.owner.as_deref())
            .chain(std::iter::once(SITE_ADDRESS))
            .collect()
    }
}

/// The card's caption (#1972, decisions 11a and 11b). Pure.
///
/// - `world_name`: the world's own name, shown when it has any text.
/// - `verified_handle`: the owner's handle, verified both ways
///   (`WorldNames`). `None` - unverified or not yet looked up - leaves the
///   owner's line out; anything shaped like an identifier rather than a
///   handle does too, so a raw DID is never printed.
/// - `owner_labels`: the owner's profile labels, `None` when unread. An owner
///   [`crate::guest::hidden_from_guests`] says has opted out - unread labels
///   included, failing closed - is not named: a shared photo is public.
pub(crate) fn caption(
    world_name: Option<&str>,
    verified_handle: Option<&str>,
    owner_labels: Option<&[ProfileLabel]>,
) -> Caption {
    let world = world_name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    let owner = verified_handle
        .map(|handle| handle.trim().trim_start_matches('@'))
        .filter(|handle| is_handle_shaped(handle))
        .filter(|_| !crate::guest::hidden_from_guests(owner_labels))
        .map(|handle| format!("@{handle}'s world"));
    Caption { world, owner }
}

/// Whether `text` reads as a handle - a dotted name - and not as a DID or
/// anything else: no colon, no space, at least one dot.
fn is_handle_shaped(text: &str) -> bool {
    !text.is_empty()
        && text.contains('.')
        && !text.contains(':')
        && !text.chars().any(char::is_whitespace)
}

// ---------------------------------------------------------------------------
// The viewfinder
// ---------------------------------------------------------------------------

/// The card's fixed look (11f): paper, ink and the wordmark's green, the same
/// whatever the colour theme.
const PAPER: egui::Color32 = egui::Color32::from_rgb(244, 239, 228);
const INK: egui::Color32 = egui::Color32::from_rgb(34, 38, 44);
const INK_SOFT: egui::Color32 = egui::Color32::from_rgb(84, 88, 94);
const BRAND: egui::Color32 = egui::Color32::from_rgb(30, 100, 92);

/// The shade over everything outside the card.
const OUTSIDE: egui::Color32 = egui::Color32::from_rgba_premultiplied(0, 0, 0, 150);

/// The card's shape, wide to high, outer edge.
const CARD_ASPECT: f32 = 4.0 / 3.0;

/// Room kept between the card's block and the screen's edge (points).
const SCREEN_MARGIN: f32 = 24.0;

/// One control under the card, and the gap around it (points).
const CONTROL_W: f32 = 120.0;
const CONTROL_H: f32 = 30.0;
const CONTROL_GAP: f32 = 12.0;

/// The caption band's share of the card's height, and its floor and ceiling
/// (points). Below the share's floor the band is squeezed; the hint goes
/// first ([`viewfinder`]).
const BAND_SHARE: f32 = 0.17;
const BAND_MIN: f32 = 30.0;
const BAND_MAX: f32 = 120.0;

/// The hint's type size (points).
const HINT_SIZE: f32 = 13.0;

/// What the viewfinder says under its controls.
const HINT: &str = "Take or Enter takes the photo. Right-drag turns the camera and scroll zooms; your \
     avatar, and anything it rides, holds still. Esc or Cancel leaves photo mode.";

/// What Take says while the owner's labels are read.
const OWNER_PENDING: &str = "Checking whether the world's owner may be named - a moment.";

/// What the viewfinder says while the photo is developed.
const DEVELOPING: &str = "Developing...";

/// The shutter.
const TAKE: &str = "Take";

/// The control that leaves photo mode.
const CANCEL: &str = "Cancel";

/// Where the viewfinder draws, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Viewfinder {
    /// The card's outer edge: what a photo will hold.
    pub card: egui::Rect,
    /// The world, seen through the card.
    pub picture: egui::Rect,
    /// The paper under the picture, carrying the caption and the wordmark.
    pub band: egui::Rect,
    /// The shutter, outside the card, left of Cancel.
    pub take: egui::Rect,
    /// Cancel, outside the card.
    pub cancel: egui::Rect,
    /// The hint line under the controls, when there is room for it.
    pub hint: Option<egui::Rect>,
}

/// The layout with a hint `hint_h` high under the controls, or none.
fn layout(screen: egui::Rect, hint_h: Option<f32>) -> Viewfinder {
    let strip = CONTROL_GAP + CONTROL_H + hint_h.map_or(0.0, |h| CONTROL_GAP / 2.0 + h);
    let room_w = (screen.width() - 2.0 * SCREEN_MARGIN).max(1.0);
    let room_h = (screen.height() - 2.0 * SCREEN_MARGIN - strip).max(1.0);
    let card_w = room_w.min(room_h * CARD_ASPECT);
    let card_h = card_w / CARD_ASPECT;
    let top = screen.center().y - (card_h + strip) / 2.0;
    let card = egui::Rect::from_min_size(
        egui::pos2(screen.center().x - card_w / 2.0, top),
        egui::vec2(card_w, card_h),
    );
    let border = (card_w * 0.025).clamp(3.0, 24.0);
    let band_h = (card_h * BAND_SHARE)
        .clamp(BAND_MIN, BAND_MAX)
        .min(card_h * 0.4);
    let picture = egui::Rect::from_min_max(
        card.min + egui::vec2(border, border),
        egui::pos2(card.max.x - border, card.max.y - band_h),
    );
    let band = egui::Rect::from_min_max(
        egui::pos2(card.min.x + border, picture.max.y),
        egui::pos2(card.max.x - border, card.max.y),
    );
    // Two slots centred under the card: Take, then Cancel.
    let row_top = card.max.y + CONTROL_GAP;
    let row_left = card.center().x - (2.0 * CONTROL_W + CONTROL_GAP) / 2.0;
    let take = egui::Rect::from_min_size(
        egui::pos2(row_left, row_top),
        egui::vec2(CONTROL_W, CONTROL_H),
    );
    let cancel = take.translate(egui::vec2(CONTROL_W + CONTROL_GAP, 0.0));
    let hint = hint_h.map(|h| {
        egui::Rect::from_min_size(
            egui::pos2(
                screen.min.x + SCREEN_MARGIN,
                cancel.max.y + CONTROL_GAP / 2.0,
            ),
            egui::vec2(hint_wrap_width(screen), h),
        )
    });
    Viewfinder {
        card,
        picture,
        band,
        take,
        cancel,
        hint,
    }
}

/// The viewfinder's layout on a `screen` of that size, with a hint that
/// wraps to `hint_h` points high. Pure, and a function of its inputs alone,
/// so a position never moves between egui's passes. The hint is dropped
/// before the caption band would be squeezed below its share of the card:
/// on a small screen the card, and what it says, come first.
pub(crate) fn viewfinder(screen: egui::Rect, hint_h: f32) -> Viewfinder {
    let with_hint = layout(screen, Some(hint_h));
    if with_hint.card.height() * BAND_SHARE >= BAND_MIN {
        with_hint
    } else {
        layout(screen, None)
    }
}

/// Where a status - why Take waits, "Developing..." - is painted: the
/// hint's place, or, on a screen too small for the hint, a strip along the
/// foot of the picture. Never in a captured frame: the Shutter paints no
/// status, and the strip is only ever drawn in Framing and Developing.
/// Pure.
pub(crate) fn status_slot(layout: &Viewfinder) -> egui::Rect {
    layout.hint.unwrap_or_else(|| {
        let h = (HINT_SIZE * 2.2).min(layout.picture.height() / 2.0);
        egui::Rect::from_min_max(
            egui::pos2(layout.picture.min.x, layout.picture.max.y - h),
            layout.picture.max,
        )
    })
}

/// The width the hint wraps to on a `screen` of that size.
fn hint_wrap_width(screen: egui::Rect) -> f32 {
    (screen.width() - 2.0 * SCREEN_MARGIN).max(1.0)
}

/// One line of the card's text, cut to `max_w` with an ellipsis.
fn card_line(
    painter: &egui::Painter,
    text: &str,
    size: f32,
    colour: egui::Color32,
    max_w: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::TextFormat::simple(egui::FontId::proportional(size), colour),
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_w.max(1.0));
    painter.layout_job(job)
}

/// The viewfinder's own painter, under every window and control.
fn card_painter(ctx: &egui::Context) -> egui::Painter {
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("photo-viewfinder"),
    ))
}

/// `text` wrapped to the hint's width, as the hint line paints it.
fn hint_galley(painter: &egui::Painter, text: &str, width: f32) -> Arc<egui::Galley> {
    painter.layout(
        text.to_owned(),
        egui::FontId::proportional(HINT_SIZE),
        egui::Color32::from_white_alpha(220),
        width,
    )
}

/// What the viewfinder says besides the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Under<'a> {
    /// Nothing: the Shutter's frame.
    Nothing,
    /// The instructions, where there is room for them.
    Hint,
    /// A status - why Take waits, "Developing..." - kept on any screen
    /// ([`status_slot`]).
    Status(&'a str),
}

/// Paint the card: the shade outside it, the paper frame, the band's
/// caption and wordmark, and what is said `under` it. Nothing here takes
/// the pointer, so the camera still turns through the picture
/// (`camera::gate_camera_on_gui`).
fn paint_card(ctx: &egui::Context, layout: &Viewfinder, caption: &Caption, under: Under) {
    let painter = card_painter(ctx);
    let screen = ctx.content_rect();
    let card = layout.card;
    // The shade, in four pieces round the card.
    for shade in [
        egui::Rect::from_min_max(screen.min, egui::pos2(screen.max.x, card.min.y)),
        egui::Rect::from_min_max(egui::pos2(screen.min.x, card.max.y), screen.max),
        egui::Rect::from_min_max(
            egui::pos2(screen.min.x, card.min.y),
            egui::pos2(card.min.x, card.max.y),
        ),
        egui::Rect::from_min_max(
            egui::pos2(card.max.x, card.min.y),
            egui::pos2(screen.max.x, card.max.y),
        ),
    ] {
        painter.rect_filled(shade, 0.0, OUTSIDE);
    }
    // The paper, in four pieces round the picture.
    let picture = layout.picture;
    for paper in [
        egui::Rect::from_min_max(card.min, egui::pos2(card.max.x, picture.min.y)),
        egui::Rect::from_min_max(egui::pos2(card.min.x, picture.max.y), card.max),
        egui::Rect::from_min_max(
            egui::pos2(card.min.x, picture.min.y),
            egui::pos2(picture.min.x, picture.max.y),
        ),
        egui::Rect::from_min_max(
            egui::pos2(picture.max.x, picture.min.y),
            egui::pos2(card.max.x, picture.max.y),
        ),
    ] {
        painter.rect_filled(paper, 0.0, PAPER);
    }
    painter.rect_stroke(
        picture,
        0.0,
        egui::Stroke::new(1.0, INK.gamma_multiply(0.35)),
        egui::StrokeKind::Outside,
    );

    // The band: the caption on the left, the wordmark on the right.
    let band = layout.band;
    let title = (band.height() * 0.30).clamp(10.0, 28.0);
    let pad = (band.height() * 0.22).clamp(6.0, 24.0);
    let wordmark = card_line(&painter, WORDMARK, title * 0.62, BRAND, band.width() / 3.0);
    let text_w = band.width() - wordmark.size().x - 3.0 * pad;
    let world = caption.world.as_deref();
    let galleys: Vec<Arc<egui::Galley>> = caption
        .lines()
        .into_iter()
        .map(|line| {
            let (size, colour) = if Some(line) == world {
                (title, INK)
            } else if line == SITE_ADDRESS {
                (title * 0.62, INK_SOFT)
            } else {
                (title * 0.75, INK)
            };
            card_line(&painter, line, size, colour, text_w)
        })
        .collect();
    let gap = title * 0.12;
    let total: f32 = galleys.iter().map(|g| g.size().y).sum::<f32>()
        + gap * galleys.len().saturating_sub(1) as f32;
    let mut y = band.center().y - total / 2.0;
    for galley in galleys {
        let height = galley.size().y;
        painter.galley(egui::pos2(band.min.x + pad, y), galley, INK);
        y += height + gap;
    }
    let mark_at = egui::pos2(
        band.max.x - pad - wordmark.size().x,
        band.center().y - wordmark.size().y / 2.0,
    );
    painter.galley(mark_at, wordmark, BRAND);

    // Under the controls, on the shade, wrapped to its width; a status with
    // no hint slot on a strip at the picture's foot.
    let (text, slot) = match under {
        Under::Nothing => return,
        Under::Hint => match layout.hint {
            Some(slot) => (HINT, slot),
            None => return,
        },
        Under::Status(text) => (text, status_slot(layout)),
    };
    if layout.hint.is_none() {
        painter.rect_filled(slot, 0.0, OUTSIDE);
    }
    let galley = hint_galley(&painter, text, slot.width());
    let top = if layout.hint.is_some() {
        slot.min.y
    } else {
        slot.center().y - galley.size().y / 2.0
    };
    let at = egui::pos2(slot.center().x - galley.size().x / 2.0, top);
    painter.galley(at, galley, egui::Color32::from_white_alpha(220));
}

/// The frame pixels, at `pixels_per_point`, of four points of the card's
/// paper: one near each corner, inside the border and clear of the
/// picture's edge line and the band's text. A capture that shows the card
/// shows paper there (#1973 L1).
fn paper_points(layout: &Viewfinder, pixels_per_point: f32) -> [UVec2; 4] {
    let card = layout.card;
    let inset = (layout.picture.min.x - card.min.x) * 0.4;
    let px = |x: f32, y: f32| {
        UVec2::new(
            (x * pixels_per_point).floor().max(0.0) as u32,
            (y * pixels_per_point).floor().max(0.0) as u32,
        )
    };
    [
        px(card.min.x + inset, card.min.y + inset),
        px(card.max.x - inset, card.min.y + inset),
        px(card.min.x + inset, card.max.y - inset),
        px(card.max.x - inset, card.max.y - inset),
    ]
}

/// Whether `rgb` is the card's paper, give or take what blending and
/// rounding do to it.
fn is_paper(rgb: [u8; 3]) -> bool {
    let paper = [PAPER.r(), PAPER.g(), PAPER.b()];
    rgb.iter().zip(paper).all(|(&a, b)| a.abs_diff(b) <= 16)
}

/// Whether a captured `frame` shows the card (#1973 L1): paper at every one
/// of `points`. A blank frame - all zeroes, as a capture comes back with no
/// window to read during a resize or a minimise - or a wrong crop does not.
/// `None` for a frame in a format this cannot read: the darkroom names that.
/// Pure.
pub(crate) fn frame_shows_card(frame: &Image, points: &[UVec2]) -> Option<bool> {
    crate::photo::pixel_rgb(frame, 0, 0)?;
    Some(
        points
            .iter()
            .all(|point| crate::photo::pixel_rgb(frame, point.x, point.y).is_some_and(is_paper)),
    )
}

/// Why Take waits, or `None` (#1973): while the owner's labels are being
/// read, the caption cannot yet say whether to name them. Pure.
pub(crate) fn take_refusal(owner_labels_pending: bool) -> Option<&'static str> {
    owner_labels_pending.then_some(OWNER_PENDING)
}

/// Whether Enter is the shutter this pass (13b): pressed while framing, Take
/// not waiting, and no control holding the keyboard - a person who tabbed to
/// Cancel and pressed Enter cancels, as egui's own Enter on a focused button
/// does. Pure.
pub(crate) fn enter_is_the_shutter(enter: bool, take_waits: bool, control_focused: bool) -> bool {
    enter && !take_waits && !control_focused
}

/// The viewfinder (#1972, #1973): drawn instead of the in-game interface
/// while photo mode hides it. The caption reads the world's name from the
/// live record, the owner's verified handle from [`WorldNames`] and the
/// owner's labels from [`OwnerLabels`].
///
/// - Framing: the card, Take and Cancel, and the hint (or why Take waits).
///   Take or Enter goes to the Shutter; Cancel leaves photo mode.
/// - Shutter: the card alone. On its first pass the window's picture of this
///   very frame is asked for, and the card's rectangle and the pass's
///   `pixels_per_point` are kept with it ([`PhotoShot`]), so the crop is the
///   card that frame drew.
/// - Developing: the card, and "Developing..." under it.
#[allow(clippy::too_many_arguments)]
pub fn viewfinder_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    mode: Option<Res<PhotoMode>>,
    shot: Option<ResMut<PhotoShot>>,
    record: Option<Res<LiveRoomRecord>>,
    room: Option<Res<CurrentRoomDid>>,
    world_names: Res<WorldNames>,
    owner_labels: Res<OwnerLabels>,
    time: Res<Time>,
) {
    let Some(mode) = mode.map(|mode| *mode) else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let world_name = record
        .as_deref()
        .and_then(|record| record.0.identity.as_ref())
        .map(|identity| identity.name.as_str());
    let did = room.as_deref().map(|room| room.0.as_str());
    let caption = caption(
        world_name,
        did.and_then(|did| world_names.get(did)),
        did.and_then(|did| owner_labels.labels(did)),
    );
    // A world named in a script the base fonts cannot draw asks for the
    // fallback face, as every other drawn name does.
    if let Some(world) = caption.world.as_deref() {
        crate::ui::fonts::note_drawn_text(ctx, world);
    }
    let screen = ctx.content_rect();
    // The layout always makes room for the hint as it wraps, whatever is
    // painted there, so the card stands still from Framing to the Shutter.
    let hint_h = hint_galley(&card_painter(ctx), HINT, hint_wrap_width(screen))
        .size()
        .y;
    let layout = viewfinder(screen, hint_h);
    match mode {
        PhotoMode::Framing => {
            let waits = take_refusal(did.is_some_and(|did| owner_labels.pending(did)));
            paint_card(
                ctx,
                &layout,
                &caption,
                waits.map_or(Under::Hint, Under::Status),
            );
            let take = egui::Area::new(egui::Id::new("photo-viewfinder-take"))
                .order(egui::Order::Foreground)
                .fixed_pos(layout.take.min)
                .show(ctx, |ui| {
                    ui.add_enabled(
                        waits.is_none(),
                        egui::Button::new(TAKE).min_size(layout.take.size()),
                    )
                    .on_hover_text("Take the photo (Enter)")
                    .on_disabled_hover_text(waits.unwrap_or_default())
                    .clicked()
                })
                .inner;
            let cancelled = egui::Area::new(egui::Id::new("photo-viewfinder-controls"))
                .order(egui::Order::Foreground)
                .fixed_pos(layout.cancel.min)
                .show(ctx, |ui| {
                    ui.add_sized(layout.cancel.size(), egui::Button::new(CANCEL))
                        .on_hover_text("Leave photo mode (Esc)")
                        .clicked()
                })
                .inner;
            let enter = enter_is_the_shutter(
                ctx.input(|input| input.key_pressed(egui::Key::Enter)),
                waits.is_some(),
                ctx.memory(|memory| memory.focused().is_some()),
            );
            if cancelled {
                commands.remove_resource::<PhotoMode>();
            } else if take || enter {
                commands.insert_resource(PhotoShot::new());
                commands.insert_resource(PhotoMode::Shutter);
            }
        }
        PhotoMode::Shutter => {
            paint_card(ctx, &layout, &caption, Under::Nothing);
            if let Some(mut shot) = shot
                && shot.asked_at.is_none()
            {
                let ppp = ctx.pixels_per_point();
                shot.card = Some((layout.card, ppp));
                shot.paper = paper_points(&layout, ppp);
                shot.asked_at = Some(time.elapsed_secs_f64());
                let screenshot = commands
                    .spawn(Screenshot::primary_window())
                    .observe(store_captured_frame(shot.id))
                    .id();
                shot.screenshot = Some(screenshot);
            }
        }
        PhotoMode::Developing => {
            paint_card(ctx, &layout, &caption, Under::Status(DEVELOPING));
            // The develop starts once this has been drawn (#1973 M2): on the
            // web it runs on the page's thread, and the page should say
            // "Developing..." while it does.
            if let Some(mut shot) = shot
                && !shot.developing_shown
            {
                shot.developing_shown = true;
            }
        }
        PhotoMode::Preview => {}
    }
}

// ---------------------------------------------------------------------------
// The shutter and the darkroom
// ---------------------------------------------------------------------------

/// How long the shutter waits for the window's picture before saying it
/// did not come (seconds).
const CAPTURE_TIMEOUT_SECS: f64 = 3.0;

/// What the preview says when the picture never came.
const NOT_CAPTURED: &str = "The picture was not captured - try again.";

/// One photo, from the shutter to the preview (#1973): dropped on every way
/// out of it - Take another, Discard, the end of photo mode, logout - with
/// the frame, the pixels and the preview's texture in it.
#[derive(Resource)]
pub struct PhotoShot {
    /// This shot's own number (#1973 L2): a capture or a save that lands
    /// after a newer shot has begun carries an older one, and is not put
    /// into it.
    id: u64,
    /// The card in points and the `pixels_per_point` of the pass that drew
    /// the captured frame.
    card: Option<(egui::Rect, f32)>,
    /// Where that frame must show the card's paper ([`paper_points`]).
    paper: [UVec2; 4],
    /// When the window's picture was asked for (`Time::elapsed_secs_f64`).
    asked_at: Option<f64>,
    /// The screenshot asked for, until it is delivered or given up on.
    screenshot: Option<Entity>,
    /// The captured frame, until developing takes it.
    frame: Option<Image>,
    /// The frame and its crop, from the capture until "Developing..." has
    /// been drawn once and the develop starts (#1973 M2).
    to_develop: Option<(Image, URect)>,
    /// Whether "Developing..." has been drawn.
    developing_shown: bool,
    /// The exact spot link, from where the body stood and the camera looked.
    link: Option<String>,
    /// The photo, or why there is none.
    developed: Option<Result<crate::photo::Developed, String>>,
    /// The preview's texture, made once from the photo's pixels.
    texture: Option<egui::TextureHandle>,
    /// What Save did.
    saved: Option<SaveState>,
}

impl PhotoShot {
    /// A new shot, numbered after every one before it.
    pub(crate) fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self {
            id: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            card: None,
            paper: [UVec2::ZERO; 4],
            asked_at: None,
            screenshot: None,
            frame: None,
            to_develop: None,
            developing_shown: false,
            link: None,
            developed: None,
            texture: None,
            saved: None,
        }
    }

    /// What Save hands to the travel journal (#2175): the photo's small copy, at the first
    /// Save alone.
    fn for_the_journal(&self) -> Option<crate::journal::KeptPhoto> {
        match &self.developed {
            Some(Ok(photo)) if self.saved.is_none() && !photo.small.is_empty() => {
                Some(crate::journal::KeptPhoto(photo.small.clone()))
            }
            _ => None,
        }
    }
}

/// What Save did, as the preview says it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum SaveState {
    /// The file is being written (the desktop).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Saving,
    /// Saved: `shown` is what the preview names - the path on the desktop,
    /// the file name on the web - and `path` what Copy path copies, on the
    /// desktop only.
    Saved { shown: String, path: Option<String> },
    /// Why not.
    Failed(String),
}

/// A photo being developed, for the shot numbered `shot`. `pub(crate)` for
/// the logout sweep.
#[derive(Component)]
pub struct DevelopTask {
    shot: u64,
    task: Task<Result<crate::photo::Developed, crate::photo::DevelopError>>,
}

#[cfg(test)]
impl DevelopTask {
    /// A develop that never settles.
    pub(crate) fn pending() -> Self {
        let pool = bevy::tasks::AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        Self {
            shot: 0,
            task: pool.spawn(std::future::pending()),
        }
    }
}

/// What a desktop write says when it lands.
#[cfg(not(target_arch = "wasm32"))]
type SaveReport = std::sync::Arc<std::sync::Mutex<Option<Result<std::path::PathBuf, String>>>>;

/// The report of a photo being written to disk (the desktop), for the shot
/// numbered `shot`. The write itself is detached (#1973 L3): a Save that was
/// clicked finishes whatever happens next - Discard, logout - and only this
/// report of it can be dropped. Not tied to the [`PhotoShot`]: a Save
/// finishes and says so even after Discard, and says so in the preview only
/// for its own shot.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Component)]
pub struct PhotoSaveTask {
    shot: u64,
    report: SaveReport,
}

#[cfg(all(test, not(target_arch = "wasm32")))]
impl PhotoSaveTask {
    /// A report for the shot numbered `shot` that has `result` in it.
    pub(crate) fn landed(shot: u64, result: Result<std::path::PathBuf, String>) -> Self {
        Self {
            shot,
            report: std::sync::Arc::new(std::sync::Mutex::new(Some(result))),
        }
    }
}

/// Keep the window's picture the shutter of shot `id` asked for, while that
/// shot's shutter is still waiting for it (#1973 L2); a picture arriving
/// after photo mode moved on, or for an older shot, is dropped with its
/// screenshot entity.
fn store_captured_frame(
    id: u64,
) -> impl FnMut(On<ScreenshotCaptured>, Option<Res<PhotoMode>>, Option<ResMut<PhotoShot>>)
+ Send
+ Sync
+ 'static {
    move |mut captured, mode, shot| {
        if mode.as_deref() != Some(&PhotoMode::Shutter) {
            return;
        }
        if let Some(mut shot) = shot
            && shot.id == id
            && shot.frame.is_none()
        {
            shot.frame = Some(std::mem::take(&mut captured.image));
            shot.screenshot = None;
        }
    }
}

/// Start developing the captured frame (#1973), in two steps.
///
/// In the Shutter, once the picture has come: the spot link is taken, from
/// the frozen body and the camera; the card's pixels are found in the frame
/// ([`crate::photo::crop_px`]); a frame that does not show the card's paper
/// where it was drawn - a blank capture, a wrong crop - is "not captured"
/// ([`frame_shows_card`]); and the state goes to Developing. A picture that
/// never comes is a painted failure too, not a wait without end, and its
/// screenshot is given up.
///
/// In Developing, once "Developing..." has been drawn: the JPEG is made on
/// the compute pool ([`crate::photo::develop_yielding`]). On the web that
/// pool is the page's own thread, so the darkroom pauses between its tries
/// for the browser to paint and take input; on the desktop it runs straight
/// through. `Update`.
#[allow(clippy::too_many_arguments)]
pub fn start_developing(
    mut commands: Commands,
    mode: Option<Res<PhotoMode>>,
    shot: Option<ResMut<PhotoShot>>,
    room: Option<Res<CurrentRoomDid>>,
    body: Query<&Transform, With<LocalPlayer>>,
    camera: Query<&GlobalTransform, With<crate::camera::WorldCamera>>,
    time: Res<Time>,
) {
    let (Some(mode), Some(mut shot)) = (mode, shot) else {
        return;
    };
    if *mode == PhotoMode::Developing {
        if shot.developing_shown
            && let Some((frame, crop)) = shot.to_develop.take()
        {
            let task = bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                crate::photo::develop_yielding(
                    &frame,
                    crop,
                    crate::photo::MAX_LONG_SIDE,
                    crate::photo::BYTE_CAP,
                    darkroom_pause,
                )
                .await
            });
            commands.spawn(DevelopTask {
                shot: shot.id,
                task,
            });
        }
        return;
    }
    if *mode != PhotoMode::Shutter {
        return;
    }
    let Some(frame) = shot.frame.take() else {
        if shot
            .asked_at
            .is_some_and(|at| time.elapsed_secs_f64() - at > CAPTURE_TIMEOUT_SECS)
        {
            if let Some(screenshot) = shot.screenshot.take() {
                commands.entity(screenshot).try_despawn();
            }
            shot.developed = Some(Err(NOT_CAPTURED.to_owned()));
            commands.insert_resource(PhotoMode::Preview);
        }
        return;
    };
    shot.link = room.as_deref().zip(body.single().ok()).map(|(room, body)| {
        let camera = camera
            .single()
            .ok()
            .map(|camera| camera.compute_transform().rotation);
        crate::photo::photo_landmark(&room.0, body, camera)
    });
    if frame_shows_card(&frame, &shot.paper) == Some(false) {
        shot.developed = Some(Err(NOT_CAPTURED.to_owned()));
        commands.insert_resource(PhotoMode::Preview);
        return;
    }
    let size = UVec2::new(frame.width(), frame.height());
    let crop = shot.card.and_then(|(card, ppp)| {
        crate::photo::crop_px(
            Rect::new(card.min.x, card.min.y, card.max.x, card.max.y),
            ppp,
            size,
        )
    });
    let Some(crop) = crop else {
        shot.developed = Some(Err(crate::photo::DevelopError::EmptyCrop.sentence()));
        commands.insert_resource(PhotoMode::Preview);
        return;
    };
    shot.to_develop = Some((frame, crop));
    commands.insert_resource(PhotoMode::Developing);
}

/// The darkroom's pause between tries: a turn of the browser's event loop
/// on the web (a zero-delay timer, so it paints and takes input), nothing on
/// the desktop, whose compute pool has threads of its own.
#[cfg(target_arch = "wasm32")]
fn darkroom_pause() -> gloo_timers::future::TimeoutFuture {
    gloo_timers::future::TimeoutFuture::new(0)
}

/// The darkroom's pause between tries: nothing on the desktop.
#[cfg(not(target_arch = "wasm32"))]
fn darkroom_pause() -> std::future::Ready<()> {
    std::future::ready(())
}

/// Settle a developed photo into the preview (#1973): the photo, or the
/// failure's sentence - never a silent end - for the shot it was developed
/// from only. `Update`.
pub fn poll_developing(
    mut commands: Commands,
    mode: Option<Res<PhotoMode>>,
    mut shot: Option<ResMut<PhotoShot>>,
    mut tasks: Query<(Entity, &mut DevelopTask)>,
) {
    for (entity, mut task) in &mut tasks {
        let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut task.task))
        else {
            continue;
        };
        commands.entity(entity).despawn();
        if mode.as_deref() == Some(&PhotoMode::Developing)
            && let Some(shot) = shot.as_deref_mut()
            && shot.id == task.shot
        {
            shot.developed = Some(result.map_err(|error| error.sentence()));
            commands.insert_resource(PhotoMode::Preview);
        }
    }
}

/// Let go of the photo on every way out of it (#1973): back to Framing
/// (Take another) or out of photo mode (Discard, Cancel, Esc, a journey, a
/// dialog), the [`PhotoShot`] - frame, pixels, texture - is dropped, with a
/// screenshot still not delivered, and a develop still running is dropped
/// with it (a pure computation, cancelled at its next pause). `Update`;
/// written only when there is something to let go.
pub fn tidy_photo_shot(
    mut commands: Commands,
    mode: Option<Res<PhotoMode>>,
    shot: Option<Res<PhotoShot>>,
    developing: Query<Entity, With<DevelopTask>>,
) {
    if mode.is_some_and(|mode| *mode != PhotoMode::Framing) {
        return;
    }
    if let Some(shot) = shot {
        if let Some(screenshot) = shot.screenshot {
            commands.entity(screenshot).try_despawn();
        }
        commands.remove_resource::<PhotoShot>();
    }
    for entity in &developing {
        commands.entity(entity).despawn();
    }
}

// ---------------------------------------------------------------------------
// The preview, and keeping the photo
// ---------------------------------------------------------------------------

/// The preview window's title.
pub const PREVIEW_TITLE: &str = "Photo";

/// The preview's buttons.
const SAVE: &str = "Save";
const COPY_LINK: &str = "Copy link";
const TAKE_ANOTHER: &str = "Take another";
const DISCARD: &str = "Discard";
const COPY_PATH: &str = "Copy path";

/// What the web's Save says: the browser has the file, and where it goes
/// from there - a folder, a prompt - is the browser's.
const DOWNLOAD_STARTED: &str = "Download started:";

/// Discard's hover, before and after the photo was saved.
const DISCARD_HOVER: &str = "Leave photo mode without keeping this photo (Esc)";
const DISCARD_HOVER_KEPT: &str = "Leave photo mode; the saved file stays (Esc)";

/// What the preview says over the spot link (11c).
const LINK_NOTE: &str =
    "Where it was taken - a link to this spot, facing this way. It is not printed on the photo.";

/// Why the desktop has nowhere to keep a photo.
#[cfg(not(target_arch = "wasm32"))]
const NO_PHOTOS_FOLDER: &str = "no Pictures folder or settings folder was found";

/// The preview's picture size for a photo `w` by `h` on a `screen`.
fn preview_size(w: u32, h: u32, screen: egui::Rect) -> egui::Vec2 {
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let max_w = (screen.width() * 0.6).clamp(160.0, 640.0);
    let max_h = (screen.height() * 0.55).max(120.0);
    let scale = (max_w / w).min(max_h / h).min(1.0);
    egui::vec2(w * scale, h * scale)
}

/// Keep the photo (#1974): on the desktop a file written on the I/O pool
/// into the photos folder ([`crate::photo::photos_dir`]); on the web a
/// download, started here, inside the Save click's user gesture
/// (`boot_params::download_bytes`, wasm only). What it did, for the preview.
fn save_photo(commands: &mut Commands, shot: u64, jpeg: &[u8], name: String) -> SaveState {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let bytes = jpeg.to_vec();
        let report = SaveReport::default();
        let landed = report.clone();
        bevy::tasks::IoTaskPool::get()
            .spawn(async move {
                let result = crate::photo::photos_dir()
                    .ok_or_else(|| NO_PHOTOS_FOLDER.to_owned())
                    .and_then(|dir| crate::photo::write_photo(&dir, &name, &bytes));
                if let Ok(mut slot) = landed.lock() {
                    *slot = Some(result);
                }
            })
            .detach();
        commands.spawn(PhotoSaveTask { shot, report });
        SaveState::Saving
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (commands, shot);
        match crate::boot_params::download_bytes(&name, crate::photo::JPEG_MIME, jpeg) {
            Ok(()) => SaveState::Saved {
                shown: name,
                path: None,
            },
            Err(why) => SaveState::Failed(why),
        }
    }
}

/// Report a finished write (#1974): "Saved to ..." as a toast, and in the
/// preview with Copy path if that photo is still the one shown; a failure
/// likewise. `Update`, desktop only.
#[cfg(not(target_arch = "wasm32"))]
pub fn poll_photo_saves(
    mut commands: Commands,
    tasks: Query<(Entity, &PhotoSaveTask)>,
    mut shot: Option<ResMut<PhotoShot>>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
) {
    for (entity, task) in &tasks {
        let Some(result) = task.report.lock().ok().and_then(|mut slot| slot.take()) else {
            continue;
        };
        commands.entity(entity).despawn();
        let now = time.elapsed_secs_f64();
        let state = match result {
            Ok(path) => {
                let shown = path.display().to_string();
                toasts.success(format!("Saved to {shown}"), now);
                SaveState::Saved {
                    path: Some(shown.clone()),
                    shown,
                }
            }
            Err(why) => {
                toasts.error(format!("The photo was not saved: {why}"), now);
                SaveState::Failed(why)
            }
        };
        if let Some(shot) = shot.as_deref_mut()
            && shot.id == task.shot
        {
            shot.saved = Some(state);
        }
    }
}

/// The preview (#1973): the photo in its window, the spot link beside it
/// (11c: shown, never printed on the picture), and Save, Copy link, Take
/// another and Discard - or, when the photo failed, the reason and Take
/// another. The in-game interface is drawn again around it, so toasts and
/// any dialog that waited show; the body stays held until photo mode ends.
/// In [`InGameUi`], only while previewing.
#[allow(clippy::too_many_arguments)]
pub fn photo_preview_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    shot: Option<ResMut<PhotoShot>>,
    clipboard: Res<crate::boot_params::ClipboardQueue>,
    mut toasts: ResMut<crate::notify::Toasts>,
    time: Res<Time>,
    record: Option<Res<LiveRoomRecord>>,
    dialogs: WaitingDialogs,
) {
    let Some(mut shot) = shot else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    // The texture, made once; the pixels go once the texture holds them.
    if shot.texture.is_none()
        && let Some(Ok(developed)) = shot.developed.as_mut()
        && !developed.rgb.is_empty()
    {
        let image = egui::ColorImage::from_rgb(
            [developed.width as usize, developed.height as usize],
            &developed.rgb,
        );
        developed.rgb = Vec::new();
        shot.texture = Some(ctx.load_texture("photo-preview", image, egui::TextureOptions::LINEAR));
    }
    let another_waits = dialog_waiting(dialogs.facts(crate::ui::confirm::modal_is_open(ctx)));
    let screen = ctx.content_rect();
    let th = crate::ui::theme::current(ctx);
    let mut save = false;
    let mut another = false;
    let mut discard = false;
    let mut copy_link = false;
    let mut copy_path = None;
    egui::Window::new(PREVIEW_TITLE)
        .id(egui::Id::new("photo-preview"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            let size = match &shot.developed {
                Some(Ok(developed)) => preview_size(developed.width, developed.height, screen),
                _ => preview_size(4, 3, screen),
            };
            ui.set_max_width(size.x.max(260.0));
            match &shot.developed {
                Some(Ok(developed)) => {
                    if let Some(texture) = &shot.texture {
                        ui.add(egui::Image::new(texture).fit_to_exact_size(size));
                    }
                    ui.label(
                        egui::RichText::new(format!(
                            "{} x {} pixels, {} KB",
                            developed.width,
                            developed.height,
                            developed.jpeg.len().div_ceil(1000)
                        ))
                        .small()
                        .color(th.text_weak),
                    );
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(egui::RichText::new(LINK_NOTE).small()).wrap());
                    if let Some(link) = &shot.link {
                        ui.add(
                            egui::Label::new(egui::RichText::new(link).monospace().small()).wrap(),
                        );
                    }
                }
                Some(Err(sentence)) => {
                    ui.add(
                        egui::Label::new(egui::RichText::new(sentence).color(th.status.error))
                            .wrap(),
                    );
                }
                None => {}
            }
            ui.add_space(6.0);
            let saving = shot.saved == Some(SaveState::Saving);
            let developed = matches!(shot.developed, Some(Ok(_)));
            ui.horizontal_wrapped(|ui| {
                if developed {
                    save = ui
                        .add_enabled(!saving, egui::Button::new(SAVE))
                        .on_hover_text(if cfg!(target_arch = "wasm32") {
                            "Download the photo as a JPEG"
                        } else {
                            "Save the photo as a JPEG in your Pictures folder, or the settings \
                             folder when there is none"
                        })
                        .on_disabled_hover_text("Saving...")
                        .clicked();
                    copy_link = ui
                        .add_enabled(shot.link.is_some(), egui::Button::new(COPY_LINK))
                        .on_hover_text("Copy the link to this spot")
                        .on_disabled_hover_text(NO_BODY_YET)
                        .clicked();
                }
                another = ui
                    .add_enabled(another_waits.is_none(), egui::Button::new(TAKE_ANOTHER))
                    .on_hover_text("Back to the viewfinder")
                    .on_disabled_hover_text(another_waits.unwrap_or_default())
                    .clicked();
                let kept = matches!(
                    shot.saved,
                    Some(SaveState::Saving | SaveState::Saved { .. })
                );
                discard = ui
                    .button(DISCARD)
                    .on_hover_text(if kept {
                        DISCARD_HOVER_KEPT
                    } else {
                        DISCARD_HOVER
                    })
                    .clicked();
            });
            if let Some(reason) = another_waits {
                ui.add(
                    egui::Label::new(egui::RichText::new(reason).small().color(th.text_weak))
                        .wrap(),
                );
            }
            match &shot.saved {
                Some(SaveState::Saving) => {
                    ui.label(egui::RichText::new("Saving...").small());
                }
                Some(SaveState::Saved { shown, path }) => {
                    let said = if path.is_some() {
                        format!("Saved to {shown}")
                    } else {
                        format!("{DOWNLOAD_STARTED} {shown}")
                    };
                    ui.add(
                        egui::Label::new(egui::RichText::new(said).small().color(th.status.ok))
                            .wrap(),
                    );
                    if let Some(path) = path
                        && ui
                            .small_button(COPY_PATH)
                            .on_hover_text("Copy where the photo was saved")
                            .clicked()
                    {
                        copy_path = Some(path.clone());
                    }
                }
                Some(SaveState::Failed(why)) => {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!("The photo was not saved: {why}"))
                                .small()
                                .color(th.status.error),
                        )
                        .wrap(),
                    );
                }
                None => {}
            }
        });

    let now = time.elapsed_secs_f64();
    if save && let Some(Ok(developed)) = &shot.developed {
        let world = record
            .as_deref()
            .and_then(|record| record.0.identity.as_ref())
            .map(|identity| identity.name.as_str());
        let name = crate::photo::photo_file_name(world, chrono::Utc::now());
        let state = save_photo(&mut commands, shot.id, &developed.jpeg, name);
        if let Some(copy) = shot.for_the_journal() {
            commands.write_message(copy);
        }
        // The desktop's write reports when it lands (`poll_photo_saves`);
        // the web's download has started already.
        match &state {
            SaveState::Saved { shown, .. } => {
                toasts.success(format!("{DOWNLOAD_STARTED} {shown}"), now)
            }
            SaveState::Failed(why) => toasts.error(format!("The photo was not saved: {why}"), now),
            SaveState::Saving => {}
        }
        shot.saved = Some(state);
    }
    if copy_link && let Some(link) = &shot.link {
        clipboard.copy(link, &format!("Copied: {link}"));
    }
    if let Some(path) = copy_path {
        clipboard.copy(&path, &format!("Copied: {path}"));
    }
    if discard {
        commands.remove_resource::<PhotoMode>();
    } else if another {
        commands.insert_resource(PhotoMode::Framing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guest::NO_UNAUTHENTICATED;
    use crate::ui::fonts::glyph_coverage_tests::{code_only, non_test_source, rust_sources_under};
    use crate::ui::headless::Headless as _;
    use bevy::ecs::system::RunSystemOnce;

    fn opted_out() -> Vec<ProfileLabel> {
        vec![ProfileLabel {
            val: NO_UNAUTHENTICATED.into(),
            neg: None,
        }]
    }

    /// **The caption names the world, its owner by verified handle only, and
    /// the site** (#1972, decisions 11a and 11b). Each row is a case the
    /// owner decided: an unverified handle leaves the owner's line out; an
    /// owner who opted out - or whose labels could not be read - is not
    /// named, and the world's name and the address stay; no world name leaves
    /// that line out; and a raw DID is never printed in any slot that could
    /// hold a name.
    #[test]
    fn the_caption_names_only_what_the_owner_allows() {
        let none: &[ProfileLabel] = &[];
        let opted = opted_out();
        let withdrawn = vec![ProfileLabel {
            val: NO_UNAUTHENTICATED.into(),
            neg: Some(true),
        }];
        type Row<'a> = (
            &'static str,
            Option<&'static str>,
            Option<&'static str>,
            Option<&'a [ProfileLabel]>,
            &'a [&'static str],
        );
        let rows: Vec<Row> = vec![
            (
                "verified, open",
                Some("Harbour Light"),
                Some("alice.bsky.social"),
                Some(none),
                &["Harbour Light", "@alice.bsky.social's world", SITE_ADDRESS],
            ),
            (
                "a withdrawn opt-out names them",
                Some("Harbour Light"),
                Some("alice.bsky.social"),
                Some(&withdrawn),
                &["Harbour Light", "@alice.bsky.social's world", SITE_ADDRESS],
            ),
            (
                "unverified",
                Some("Harbour Light"),
                None,
                Some(none),
                &["Harbour Light", SITE_ADDRESS],
            ),
            (
                "opted out",
                Some("Harbour Light"),
                Some("alice.bsky.social"),
                Some(&opted),
                &["Harbour Light", SITE_ADDRESS],
            ),
            (
                "labels unread",
                Some("Harbour Light"),
                Some("alice.bsky.social"),
                None,
                &["Harbour Light", SITE_ADDRESS],
            ),
            (
                "no world name",
                None,
                Some("alice.bsky.social"),
                Some(none),
                &["@alice.bsky.social's world", SITE_ADDRESS],
            ),
            (
                "a blank world name",
                Some("   "),
                Some("alice.bsky.social"),
                Some(none),
                &["@alice.bsky.social's world", SITE_ADDRESS],
            ),
            ("nothing known", None, None, None, &[SITE_ADDRESS]),
            (
                "an @ already on the handle",
                None,
                Some("@alice.bsky.social"),
                Some(none),
                &["@alice.bsky.social's world", SITE_ADDRESS],
            ),
            (
                "a raw DID where the handle goes",
                Some("Harbour Light"),
                Some("did:plc:abcdefghijklmnopqrstuvwx"),
                Some(none),
                &["Harbour Light", SITE_ADDRESS],
            ),
            (
                "a web DID where the handle goes",
                None,
                Some("did:web:example.com"),
                Some(none),
                &[SITE_ADDRESS],
            ),
        ];
        for (case, world, handle, labels, want) in rows {
            let got = caption(world, handle, labels);
            assert_eq!(got.lines(), want.to_vec(), "{case}");
            assert!(
                got.lines().iter().all(|line| !line.contains("did:")),
                "{case}: a DID was printed"
            );
        }
    }

    // -----------------------------------------------------------------
    // What waits, what refuses, what yields (#1973 A1)
    // -----------------------------------------------------------------

    /// Each dialog [`DialogFacts`] knows, set alone.
    fn each_dialog() -> Vec<(&'static str, DialogFacts)> {
        let base = DialogFacts::default();
        vec![
            (
                "the unsaved-edits guard",
                DialogFacts {
                    unsaved_guard: true,
                    ..base
                },
            ),
            (
                "an expired session",
                DialogFacts {
                    session_expired: true,
                    ..base
                },
            ),
            (
                "the other session's world",
                DialogFacts {
                    other_session_room: true,
                    ..base
                },
            ),
            (
                "the unsaved changes of last time",
                DialogFacts {
                    draft_question: true,
                    ..base
                },
            ),
            (
                "a gift offer",
                DialogFacts {
                    incoming_offer: true,
                    ..base
                },
            ),
            (
                "the gateway's list",
                DialogFacts {
                    gateway_picker: true,
                    ..base
                },
            ),
            (
                "an editor's modal",
                DialogFacts {
                    egui_modal: true,
                    ..base
                },
            ),
        ]
    }

    /// **One predicate says what waits, in the order it is named** (#1973):
    /// a journey first, in a rebuild's own words, then the gateway's list,
    /// then any dialog; nothing at all is `None`.
    #[test]
    fn what_waits_is_named_journey_first() {
        assert_eq!(dialog_waiting(DialogFacts::default()), None);
        for (what, facts) in each_dialog() {
            let want = if facts.gateway_picker {
                GATEWAY_OPEN
            } else {
                UNDER_A_DIALOG
            };
            assert_eq!(dialog_waiting(facts), Some(want), "{what}");
        }
        for phase in [TravelPhase::Fetching, TravelPhase::Building] {
            let facts = DialogFacts {
                traveling: Some(phase),
                gateway_picker: true,
                unsaved_guard: true,
                ..DialogFacts::default()
            };
            assert_eq!(dialog_waiting(facts), Some(WHILE_TRAVELLING), "{phase:?}");
        }
        assert_eq!(
            dialog_waiting(DialogFacts {
                traveling: Some(TravelPhase::Rebuilding),
                ..DialogFacts::default()
            }),
            Some(crate::state::WORLD_REBUILDING_REASON)
        );
        assert_eq!(
            dialog_waiting(DialogFacts {
                gateway_picker: true,
                unsaved_guard: true,
                ..DialogFacts::default()
            }),
            Some(GATEWAY_OPEN)
        );
    }

    /// **"Take a photo" says why it waits** (#1972, #1973): whatever waits
    /// for an answer, a photo already in hand, or no body yet - in that
    /// order - and nothing else.
    #[test]
    fn the_entry_refuses_a_dialog_a_photo_in_hand_and_a_missing_body() {
        assert_eq!(entry_refusal(None, false, true), None);
        assert_eq!(
            entry_refusal(Some(UNDER_A_DIALOG), false, true),
            Some(UNDER_A_DIALOG)
        );
        assert_eq!(entry_refusal(None, true, true), Some(PHOTO_IN_HAND));
        assert_eq!(entry_refusal(None, false, false), Some(NO_BODY_YET));
        // What waits is named first: it is what ends the wait for the rest.
        assert_eq!(
            entry_refusal(Some(WHILE_TRAVELLING), true, false),
            Some(WHILE_TRAVELLING)
        );
        assert_eq!(entry_refusal(None, true, false), Some(PHOTO_IN_HAND));
    }

    /// **The yield table** (#1973 A1): a journey or a rebuild ends photo mode
    /// in every state; any dialog ends it while framing, which hides it; in
    /// the sub-second Shutter and Developing a dialog waits for the Preview,
    /// and the Preview draws it, so neither yields.
    #[test]
    fn photo_mode_yields_to_a_dialog_while_framing_and_to_a_journey_always() {
        // The Preview yields to a journey, and keeps its photo through a
        // rebuild; the other states yield to both.
        let modes = [
            PhotoMode::Framing,
            PhotoMode::Shutter,
            PhotoMode::Developing,
            PhotoMode::Preview,
        ];
        for mode in modes {
            assert!(
                !photo_mode_yields(mode, DialogFacts::default()),
                "{mode:?} yielded to nothing"
            );
            for phase in [
                TravelPhase::Fetching,
                TravelPhase::Building,
                TravelPhase::Rebuilding,
            ] {
                let facts = DialogFacts {
                    traveling: Some(phase),
                    ..DialogFacts::default()
                };
                // A photo in hand is kept through a rebuild (#1973 L4).
                let kept = mode == PhotoMode::Preview && phase == TravelPhase::Rebuilding;
                assert_eq!(
                    photo_mode_yields(mode, facts),
                    !kept,
                    "{mode:?} over {phase:?}"
                );
            }
            for (what, facts) in each_dialog() {
                assert_eq!(
                    photo_mode_yields(mode, facts),
                    mode == PhotoMode::Framing,
                    "{mode:?} under {what}"
                );
            }
        }
    }

    /// The system ends photo mode as the table says: framing under the guard
    /// the window's close button raises, and under a journey in any state;
    /// not in the Shutter under a dialog.
    #[test]
    fn the_end_system_follows_the_yield_table() {
        let run = |world: &mut World| {
            world
                .run_system_once(end_photo_mode_when_called_away)
                .expect("the system runs");
        };
        let mut world = World::new();
        world.insert_resource(PhotoMode::Framing);
        run(&mut world);
        assert!(world.contains_resource::<PhotoMode>(), "control");

        world.insert_resource(crate::ui::unsaved_guard::UnsavedGuard::new(
            crate::ui::unsaved_guard::GuardedAction::Quit,
        ));
        run(&mut world);
        assert!(
            !world.contains_resource::<PhotoMode>(),
            "the guard stayed hidden behind the viewfinder"
        );

        world.insert_resource(PhotoMode::Shutter);
        run(&mut world);
        assert_eq!(
            world.get_resource::<PhotoMode>(),
            Some(&PhotoMode::Shutter),
            "the shutter gave way to a dialog the preview will show"
        );
        world.remove_resource::<crate::ui::unsaved_guard::UnsavedGuard>();

        let marker = |phase| TravelingTo {
            target_did: "did:plc:host".into(),
            target_pos: None,
            target_label: None,
            phase,
        };
        world.insert_resource(PhotoMode::Developing);
        world.insert_resource(marker(TravelPhase::Rebuilding));
        run(&mut world);
        assert!(
            !world.contains_resource::<PhotoMode>(),
            "the darkroom outlasted a rebuild"
        );

        world.insert_resource(PhotoMode::Preview);
        run(&mut world);
        assert_eq!(
            world.get_resource::<PhotoMode>(),
            Some(&PhotoMode::Preview),
            "a rebuild threw away the photo in hand"
        );
        world.insert_resource(marker(TravelPhase::Fetching));
        run(&mut world);
        assert!(
            !world.contains_resource::<PhotoMode>(),
            "the Preview outlasted a journey"
        );
    }

    /// Every `egui::Modal::new` in `src/` (the render tool aside): its file,
    /// how many it draws, and the dialog resource they stand for, which the
    /// file must name. `confirm.rs` draws the editors' own confirm and
    /// rename, raised only from a window that is drawn - which none is while
    /// framing - and counted by the egui stamp, so it stands for none.
    const MODALS: &[(&str, usize, Option<&str>)] = &[
        ("src/ui/other_session.rs", 1, Some("OtherSessionRoom")),
        ("src/ui/save_question.rs", 1, Some("SaveQuestions")),
        ("src/ui/drafts/question.rs", 1, Some("DraftQuestion")),
        ("src/ui/reauth.rs", 1, Some("SessionExpired")),
        ("src/ui/unsaved_guard.rs", 1, Some("UnsavedGuard")),
        ("src/ui/people.rs", 1, Some("IncomingOfferDialog")),
        ("src/ui/confirm.rs", 2, None),
    ];

    /// Resources an [`InGameUi`] registration is gated on that are not a
    /// dialog: the gateway's re-open chip, and the agent's marker that offers
    /// are answered where no one sees them drawn.
    const NOT_DIALOGS: &[&str] = &["GatewayDismissed", "OffersAnsweredElsewhere"];

    /// The resource names [`DialogFacts`] is gathered from, as written in
    /// this file's [`OtherDialogs`] and [`WaitingDialogs`].
    fn gathered() -> String {
        let source = code_only(&non_test_source(include_str!("photo.rs")));
        let from = source
            .find("pub struct OtherDialogs")
            .expect("OtherDialogs is here");
        let to = source
            .find("impl WaitingDialogs")
            .expect("WaitingDialogs is here");
        source[from..to].to_owned()
    }

    /// Each `.rs` file under `src/`, the render tool aside, relative to the
    /// crate, with its test modules and comments blanked.
    fn shipped_sources() -> Vec<(String, String)> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let files: Vec<(String, String)> = rust_sources_under("src")
            .into_iter()
            .map(|path| {
                let rel = path
                    .strip_prefix(root)
                    .expect("under the crate")
                    .to_string_lossy()
                    .replace('\\', "/");
                let text = std::fs::read_to_string(&path).expect("a source file reads");
                (rel, text)
            })
            .filter(|(rel, _)| !rel.starts_with("crates/render/src/"))
            .collect();
        let test_only = test_only_files(&files);
        files
            .into_iter()
            .filter(|(rel, _)| !test_only.iter().any(|t| rel == t || rel.starts_with(t)))
            .map(|(rel, text)| (rel, code_only(&non_test_source(&text))))
            .collect()
    }

    /// The files (and folders) that a `#[cfg(test)] mod name;` declares:
    /// test-only code kept out of line, which `non_test_source` cannot
    /// blank because the gate sits in the parent file. A folder is given
    /// with its trailing slash, so everything under it is test-only too.
    fn test_only_files(files: &[(String, String)]) -> Vec<String> {
        let mut out = Vec::new();
        for (rel, text) in files {
            let dir = match rel.rsplit_once('/') {
                Some((parent, file))
                    if file == "mod.rs" || file == "lib.rs" || file == "main.rs" =>
                {
                    format!("{parent}/")
                }
                Some((parent, file)) => {
                    format!("{parent}/{}/", file.trim_end_matches(".rs"))
                }
                None => String::new(),
            };
            let lines: Vec<&str> = text.lines().map(str::trim).collect();
            for pair in lines.windows(2) {
                if pair[0] != "#[cfg(test)]" {
                    continue;
                }
                let decl = pair[1]
                    .trim_start_matches("pub(crate) ")
                    .trim_start_matches("pub(super) ")
                    .trim_start_matches("pub ");
                if let Some(name) = decl.strip_prefix("mod ").and_then(|r| r.strip_suffix(';')) {
                    out.push(format!("{dir}{name}.rs"));
                    out.push(format!("{dir}{name}/"));
                }
            }
        }
        out
    }

    /// **The dialog list is the app's dialog list** (#1973 A1, L11): every
    /// `Modal::new` in `src/` is one of [`MODALS`], counted per file, and
    /// its file names the resource it stands for; every one of those
    /// resources is gathered into [`DialogFacts`]; and every resource an
    /// [`InGameUi`] registration anywhere in `src/` is gated on
    /// (`resource_exists::<..>`) is a gathered dialog or named as not one. A
    /// new dialog drawn in the set fails here until photo mode knows to give
    /// way to it.
    ///
    /// Not scanned, so still a reviewer's to see: a dialog drawn as a plain
    /// `egui::Window` rather than a modal; a gate that is a custom run
    /// condition or a closure rather than `resource_exists`; a system that
    /// draws a dialog from an `Option<Res<..>>` it checks in its own body;
    /// and a registration made other than by `add_systems` on the egui pass
    /// (a helper, a macro, a plugin from another crate).
    #[test]
    fn every_dialog_the_set_draws_is_one_photo_mode_gives_way_to() {
        let sources = shipped_sources();
        let mut drawing: Vec<(&str, usize)> = sources
            .iter()
            .map(|(rel, code)| (rel.as_str(), code.matches("Modal::new(").count()))
            .filter(|(_, count)| *count > 0)
            .collect();
        drawing.sort_unstable();
        let mut known: Vec<(&str, usize)> = MODALS
            .iter()
            .map(|(file, count, _)| (*file, *count))
            .collect();
        known.sort_unstable();
        assert_eq!(
            drawing, known,
            "a modal photo mode does not know is drawn - add its resource to DialogFacts \
             and MODALS"
        );
        for (file, _, resource) in MODALS {
            if let Some(resource) = resource {
                let code = &sources
                    .iter()
                    .find(|(rel, _)| rel == file)
                    .expect("a listed file")
                    .1;
                assert!(
                    code.contains(resource),
                    "{file}'s modal no longer stands for {resource}"
                );
            }
        }

        let gathered = gathered();
        let dialogs: Vec<&str> = MODALS
            .iter()
            .filter_map(|(_, _, resource)| *resource)
            .chain(["GatewayPicker", "TravelingTo"])
            .collect();
        for resource in &dialogs {
            assert!(
                gathered.contains(&format!("{resource}>")),
                "DialogFacts does not gather {resource}"
            );
        }

        let mut gates = 0;
        for (rel, code) in &sources {
            for registration in pass_registrations(code) {
                let (elements, suffix) = elements(&registration);
                for element in elements {
                    if classify(&element, &suffix) != Registered::InSet {
                        continue;
                    }
                    for (at, _) in element.match_indices("resource_exists::<") {
                        let path = &element[at + "resource_exists::<".len()..];
                        let path = &path[..path.find('>').expect("a closed turbofish")];
                        let name = path.rsplit("::").next().unwrap_or(path).trim();
                        gates += 1;
                        assert!(
                            dialogs.contains(&name) || NOT_DIALOGS.contains(&name),
                            "{rel}: an in-game egui system is gated on {name}, which photo mode \
                             does not know: is it a dialog? {element}"
                        );
                    }
                }
            }
        }
        assert!(
            gates >= 5,
            "only {gates} gates seen: the scan is not reading the source"
        );
    }

    // -----------------------------------------------------------------
    // Entering, the mirror, the labels, the toasts
    // -----------------------------------------------------------------

    /// **Entering photo mode puts the editors' selections and an armed drag
    /// away** (#1972), so no gizmo, highlight or drop lands in the picture.
    #[test]
    fn entering_photo_mode_clears_the_gizmo_selections_and_the_drag() {
        let mut world = World::new();
        let mut room_editor = crate::ui::room::RoomEditorState::default();
        room_editor.selected_placement = Some(3);
        assert!(room_editor.has_selection(), "the premise");
        world.insert_resource(room_editor);
        let mut avatar_editor = crate::ui::avatar::AvatarEditorState::default();
        avatar_editor.select_attachment_from_scene_pick("3lkabcxyz".into());
        assert!(avatar_editor.has_gizmo_selection(), "the premise");
        world.insert_resource(avatar_editor);
        world.insert_resource(crate::ui::inventory::PendingGeneratorDrop {
            generator_name: Some("lantern".into()),
            ..Default::default()
        });
        world.insert_resource(PhotoMode::Framing);
        world
            .run_system_once(begin_framing)
            .expect("the system runs");
        assert!(
            !world
                .resource::<crate::ui::room::RoomEditorState>()
                .has_selection()
        );
        assert!(
            !world
                .resource::<crate::ui::avatar::AvatarEditorState>()
                .has_gizmo_selection()
        );
        assert!(
            world
                .resource::<crate::ui::inventory::PendingGeneratorDrop>()
                .generator_name
                .is_none()
        );
    }

    /// **Every way into the viewfinder puts them away, and nothing else
    /// does** (#1973 M1): photo mode opening, and Take another, which
    /// inserts Framing over the Preview - an existing resource, so not an
    /// "added" one. Not a frame with no change, not the Shutter or the
    /// Preview: a selection made in the Preview is the person's until the
    /// next shot. Through the registration `lib.rs` makes.
    #[test]
    fn take_another_puts_the_selections_away_as_entering_does() {
        let lib = include_str!("../lib.rs")
            .split_whitespace()
            .collect::<String>();
        assert!(
            lib.contains(
                "ui::photo::begin_framing.run_if(resource_exists_and_changed::<ui::photo::PhotoMode>)"
            ),
            "lib.rs no longer runs begin_framing on every change of photo mode"
        );
        let mut world = World::new();
        world.init_resource::<crate::ui::room::RoomEditorState>();
        world.init_resource::<crate::ui::avatar::AvatarEditorState>();
        world.init_resource::<crate::ui::inventory::PendingGeneratorDrop>();
        let mut schedule = bevy::ecs::schedule::Schedule::default();
        schedule.add_systems(begin_framing.run_if(resource_exists_and_changed::<PhotoMode>));
        let select = |world: &mut World| {
            world
                .resource_mut::<crate::ui::room::RoomEditorState>()
                .selected_placement = Some(3);
        };
        let selected = |world: &World| {
            world
                .resource::<crate::ui::room::RoomEditorState>()
                .has_selection()
        };
        let mut tick = |world: &mut World| {
            schedule.run(world);
            world.clear_trackers();
        };

        select(&mut world);
        world.insert_resource(PhotoMode::Framing);
        tick(&mut world);
        assert!(!selected(&world), "entering kept the selection");
        for mode in [None, Some(PhotoMode::Shutter), Some(PhotoMode::Preview)] {
            if let Some(mode) = mode {
                world.insert_resource(mode);
            }
            select(&mut world);
            tick(&mut world);
            assert!(selected(&world), "{mode:?} put the selection away");
        }
        world.insert_resource(PhotoMode::Framing);
        tick(&mut world);
        assert!(!selected(&world), "Take another kept the selection");
    }

    /// The mirror says whether photo mode is on, in every state, and writes
    /// only on a change (#879).
    #[test]
    fn the_photo_mode_mirror_follows_photo_mode_and_writes_only_on_change() {
        let mut world = World::new();
        world.init_resource::<crate::state::PhotoModeOn>();
        let mirrored = |world: &mut World| {
            world
                .run_system_once(mirror_photo_mode)
                .expect("the mirror runs");
            world.resource::<crate::state::PhotoModeOn>().0
        };
        assert!(!mirrored(&mut world));
        for mode in [
            PhotoMode::Framing,
            PhotoMode::Shutter,
            PhotoMode::Developing,
            PhotoMode::Preview,
        ] {
            world.insert_resource(mode);
            assert!(mirrored(&mut world), "{mode:?}");
        }
        world.clear_trackers();
        assert!(mirrored(&mut world));
        assert!(
            !world
                .resource_ref::<crate::state::PhotoModeOn>()
                .is_changed(),
            "an unchanged answer stamped the resource"
        );
        world.remove_resource::<PhotoMode>();
        assert!(!mirrored(&mut world));
    }

    /// **The owner's labels are read once, retried once, and never for a
    /// guest's world** (#1973 A5, L3): the first entry starts a read; frames
    /// in photo mode start none; a failed read is tried again at the next
    /// entry and not after; a world a guest was admitted into asks nothing.
    #[test]
    fn the_owner_labels_are_read_once_retried_once_and_seeded_for_a_guest() {
        // A DID of a method the network cannot resolve: its read answers at
        // once without a request, so nothing here reaches the network.
        let did = "did:example:host";
        let mut world = World::new();
        world.init_resource::<OwnerLabels>();
        world.insert_resource(CurrentRoomDid(did.into()));
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        // Run the system; how many reads it started, which are then dropped
        // so that the test settles them itself. One registered system per
        // world, so "photo mode was just entered" is measured from its own
        // last run, as in the app (a fresh `run_system_once` sees every
        // resource as just added).
        #[derive(Resource)]
        struct ReadSystem(bevy::ecs::system::SystemId);
        let started = |world: &mut World| {
            let id = match world.get_resource::<ReadSystem>() {
                Some(system) => system.0,
                None => {
                    let id = world.register_system(read_owner_labels);
                    world.insert_resource(ReadSystem(id));
                    id
                }
            };
            world.run_system(id).expect("the system runs");
            let tasks: Vec<Entity> = world
                .query_filtered::<Entity, With<OwnerLabelsTask>>()
                .iter(world)
                .collect();
            for &task in &tasks {
                world.despawn(task);
            }
            tasks.len()
        };

        world.insert_resource(PhotoMode::Framing);
        assert_eq!(started(&mut world), 1, "the first entry reads");
        assert!(world.resource::<OwnerLabels>().pending(did));
        world.clear_trackers();
        assert_eq!(started(&mut world), 0, "a frame in photo mode read again");

        // The read fails; photo mode ends and opens again: one retry.
        world.resource_mut::<OwnerLabels>().settle(did, None);
        assert_eq!(started(&mut world), 0, "a failure is retried at an entry");
        world.remove_resource::<PhotoMode>();
        world.clear_trackers();
        world.insert_resource(PhotoMode::Framing);
        assert_eq!(started(&mut world), 1, "the failure was not retried");
        world.resource_mut::<OwnerLabels>().settle(did, None);
        world.remove_resource::<PhotoMode>();
        world.clear_trackers();
        world.insert_resource(PhotoMode::Framing);
        assert_eq!(started(&mut world), 0, "a second failure was retried");

        // A guest's world: the admission's answer is the read.
        let admitted = "did:example:admitted";
        let mut world = World::new();
        world.init_resource::<OwnerLabels>();
        world.insert_resource(CurrentRoomDid(admitted.into()));
        world
            .run_system_once(move |mut commands: Commands| {
                crate::guest::seed_admitted_owner(&mut commands, admitted);
            })
            .expect("the seed runs");
        world.insert_resource(PhotoMode::Framing);
        assert_eq!(
            started(&mut world),
            0,
            "a guest's photo asked a second time"
        );
        assert_eq!(
            world.resource::<OwnerLabels>().labels(admitted),
            Some(&[][..])
        );
    }

    /// **Take waits while the owner's labels are read** (#1973 A5), and
    /// Enter is the shutter only with Take ready and no control holding the
    /// keyboard (13b).
    #[test]
    fn take_waits_for_the_labels_and_enter_yields_to_a_focused_control() {
        assert_eq!(take_refusal(true), Some(OWNER_PENDING));
        assert_eq!(take_refusal(false), None);
        assert!(enter_is_the_shutter(true, false, false));
        assert!(!enter_is_the_shutter(false, false, false));
        assert!(!enter_is_the_shutter(true, true, false), "Take waits");
        assert!(
            !enter_is_the_shutter(true, false, true),
            "Enter on a focused Cancel is Cancel's"
        );
    }

    /// The toasts are held only while photo mode hides them (#1973 A2): in
    /// Framing, Shutter and Developing, not in the Preview, where they show.
    #[test]
    fn the_toasts_are_held_only_while_hidden() {
        let expiry_after = |mode: Option<PhotoMode>| {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs(5));
            world.insert_resource(time);
            let mut toasts = crate::notify::Toasts::default();
            toasts.info("saved", 0.0);
            world.insert_resource(toasts);
            if let Some(mode) = mode {
                world.insert_resource(mode);
            }
            world
                .run_system_once(hold_toasts_while_hidden)
                .expect("the system runs");
            let mut toasts = world
                .remove_resource::<crate::notify::Toasts>()
                .expect("toasts");
            toasts.prune(crate::config::ui::toast::DURATION_SECS + 1.0);
            toasts.is_empty()
        };
        assert!(expiry_after(None), "control: no photo, no hold");
        assert!(
            expiry_after(Some(PhotoMode::Preview)),
            "the preview shows them"
        );
        for mode in [
            PhotoMode::Framing,
            PhotoMode::Shutter,
            PhotoMode::Developing,
        ] {
            assert!(
                !expiry_after(Some(mode)),
                "{mode:?} let a hidden toast expire"
            );
        }
    }

    // -----------------------------------------------------------------
    // The viewfinder's layout and look
    // -----------------------------------------------------------------

    /// **The card fits the screen, the picture and band sit inside it, Take
    /// and Cancel sit side by side outside it, and the hint wraps under them
    /// or goes before the band is squeezed** (#1972, #1973 L5): at a desktop,
    /// a small window, a phone-shaped one, 320x240 and 400 wide, with the
    /// hint as the real fonts wrap it there.
    #[test]
    fn the_viewfinder_fits_and_drops_the_hint_before_the_band_shrinks() {
        let ctx = egui::Context::default();
        let measure = |w: f32| {
            let mut height = 0.0;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, 600.0));
            let _ = ctx.run_headless(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| {
                    height = hint_galley(&card_painter(ui.ctx()), HINT, hint_wrap_width(screen))
                        .size()
                        .y;
                },
            );
            height
        };
        let one_line = measure(4000.0);
        assert!(
            measure(400.0) > 2.0 * one_line,
            "the hint does not wrap at 400 wide"
        );
        for (w, h) in [
            (1600.0, 900.0),
            (640.0, 480.0),
            (400.0, 860.0),
            (400.0, 300.0),
            (320.0, 240.0),
        ] {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
            let hint_h = measure(w);
            let v = viewfinder(screen, hint_h);
            assert!(screen.contains_rect(v.card), "{w}x{h}: {v:?}");
            assert!((v.card.width() / v.card.height() - CARD_ASPECT).abs() < 1e-3);
            assert!(v.card.contains_rect(v.picture) && v.card.contains_rect(v.band));
            assert!(v.picture.max.y <= v.band.min.y + 1e-3, "{w}x{h}");
            assert!(v.picture.area() > v.band.area(), "{w}x{h}");
            for (what, control) in [("Take", v.take), ("Cancel", v.cancel)] {
                assert!(screen.contains_rect(control), "{w}x{h}: {what} off screen");
                assert!(
                    control.min.y >= v.card.max.y,
                    "{w}x{h}: {what} overlaps the card"
                );
            }
            assert!(
                v.take.max.x <= v.cancel.min.x,
                "{w}x{h}: Take is not left of Cancel"
            );
            assert!(!v.take.intersects(v.cancel));
            match v.hint {
                Some(hint) => {
                    assert!(hint.min.y >= v.cancel.max.y, "{w}x{h}");
                    assert!(
                        hint.max.y <= h + 1e-3,
                        "{w}x{h}: the hint runs off the screen"
                    );
                    assert!(hint.width() <= w, "{w}x{h}");
                    assert!((hint.height() - hint_h).abs() < 1e-3);
                    assert!(
                        v.card.height() * BAND_SHARE >= BAND_MIN,
                        "{w}x{h}: the hint stayed while the band was squeezed"
                    );
                }
                None => {
                    let squeezed = layout(screen, Some(hint_h));
                    assert!(
                        squeezed.card.height() * BAND_SHARE < BAND_MIN,
                        "{w}x{h}: the hint went though there was room"
                    );
                    assert!(v.card.height() > squeezed.card.height());
                }
            }
            // A function of its inputs alone: the same answer twice.
            assert_eq!(viewfinder(screen, hint_h), v);
            // A status is kept on any screen (#1973 L13): in the hint's
            // place, or on the picture's foot when the hint is dropped.
            let status = status_slot(&v);
            match v.hint {
                Some(hint) => assert_eq!(status, hint),
                None => {
                    assert!(v.picture.contains_rect(status), "{w}x{h}: {status:?}");
                    assert!(status.height() >= HINT_SIZE, "{w}x{h}: {status:?}");
                }
            }
        }
        let small = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 240.0));
        assert!(
            viewfinder(small, measure(320.0)).hint.is_none(),
            "320x240 keeps the hint over the card"
        );
        let desk = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0));
        assert!(viewfinder(desk, measure(1600.0)).hint.is_some());
    }

    /// The card's text reads on its paper whatever the theme (11f): the ink,
    /// the address's softer ink and the wordmark's green each clear 4.5:1.
    #[test]
    fn the_cards_text_reads_on_its_paper() {
        for (what, colour) in [("ink", INK), ("soft ink", INK_SOFT), ("brand", BRAND)] {
            let ratio = crate::ui::theme::contrast_ratio(colour, PAPER);
            assert!(ratio >= 4.5, "{what} on paper is {ratio}:1");
        }
    }

    // -----------------------------------------------------------------
    // Every in-game egui registration is in `InGameUi` (#1972, #1973 L1)
    // -----------------------------------------------------------------

    /// Each `add_systems(<path>EguiPrimaryContextPass, ...)` call in `code`
    /// (already blanked of tests, comments and literals), as the text after
    /// the schedule, whitespace collapsed. The schedule is matched by its
    /// last path segment, so `bevy_egui::EguiPrimaryContextPass` counts.
    fn pass_registrations(code: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (at, _) in code.match_indices("add_systems(") {
            let open = at + "add_systems(".len();
            let Some(close) = matching_close(&code[open..]) else {
                continue;
            };
            let args = &code[open..open + close];
            let parts = top_level_split(args);
            let Some((schedule, rest)) = parts.split_first() else {
                continue;
            };
            if schedule.trim().ends_with("EguiPrimaryContextPass") {
                let rest = rest.join(",");
                out.push(rest.split_whitespace().collect::<Vec<_>>().join(" "));
            }
        }
        out
    }

    /// The offset of the `)` closing an already-open paren in `text`.
    fn matching_close(text: &str) -> Option<usize> {
        let mut depth = 1usize;
        for (i, c) in text.char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// `text` split at its top-level commas.
    fn top_level_split(text: &str) -> Vec<&str> {
        let mut parts = Vec::new();
        let (mut depth, mut start) = (0usize, 0usize);
        for (i, c) in text.char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    parts.push(&text[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        parts.push(&text[start..]);
        parts
    }

    /// A registration's systems, element by element, and what follows a
    /// tuple and so applies to every element of it (`.chain().in_set(..)`).
    fn elements(registration: &str) -> (Vec<String>, String) {
        let rest = registration.trim();
        if let Some(inner) = rest.strip_prefix('(')
            && let Some(close) = matching_close(inner)
        {
            let suffix = inner[close + 1..].to_owned();
            let elements = top_level_split(&inner[..close])
                .into_iter()
                .map(str::trim)
                .filter(|element| !element.is_empty())
                .map(str::to_owned)
                .collect();
            (elements, suffix)
        } else {
            (
                vec![rest.trim_end_matches(',').trim().to_owned()],
                String::new(),
            )
        }
    }

    /// What one system on the egui pass is: in the set, another state's,
    /// the viewfinder (the one thing drawn while the set is not), or none of
    /// those - a defect, whether it names `InGame` or no state at all.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Registered {
        InSet,
        OtherState,
        Viewfinder,
        Loose,
    }

    fn classify(element: &str, suffix: &str) -> Registered {
        if element.contains("InGameUi") || suffix.contains("InGameUi") {
            Registered::InSet
        } else if element.contains("photo::viewfinder_ui") {
            Registered::Viewfinder
        } else if [element, suffix]
            .iter()
            .any(|text| runs_in_another_state(text))
        {
            Registered::OtherState
        } else {
            Registered::Loose
        }
    }

    /// Whether `text` runs its system in the sign-in or loading screen:
    /// `in_state(AppState::Login)` or `..Loading)`, not negated - a system
    /// that runs everywhere but the sign-in screen runs in `InGame` too.
    fn runs_in_another_state(text: &str) -> bool {
        ["in_state(AppState::Login)", "in_state(AppState::Loading)"]
            .iter()
            .any(|needle| {
                text.match_indices(needle)
                    .any(|(at, _)| !text[..at].trim_end().ends_with("not("))
            })
    }

    /// Every element of every egui-pass registration in `code`, classified.
    fn classified(code: &str) -> Vec<(Registered, String)> {
        pass_registrations(code)
            .iter()
            .flat_map(|registration| {
                let (elements, suffix) = elements(registration);
                elements
                    .into_iter()
                    .map(move |element| (classify(&element, &suffix), element))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// **Every in-game egui system is in `InGameUi`** (#1972, #1973 L1):
    /// anywhere in `src/` but the render tool, each system registered on the
    /// egui pass - tuples element by element - is in the set, belongs to the
    /// sign-in or loading screen, or is the viewfinder itself. One left loose
    /// would draw over a photo. The set is configured once, through
    /// [`configure_in_game_ui`]. Synthetic cases hold the scan to the shapes
    /// it must catch, and a floor to the registrations it knows are there.
    #[test]
    fn every_in_game_egui_registration_is_in_the_set() {
        let kinds = |code: &str| {
            classified(code)
                .into_iter()
                .map(|(kind, _)| kind)
                .collect::<Vec<_>>()
        };
        // The shape that used to ship, by any path to the schedule.
        for schedule in [
            "EguiPrimaryContextPass",
            "bevy_egui::EguiPrimaryContextPass",
        ] {
            let loose = format!(
                "app.add_systems({schedule}, \
                 ui::modes::movement_mode_ui.run_if(in_state(AppState::InGame)),);"
            );
            assert_eq!(kinds(&loose), vec![Registered::Loose], "{schedule}");
        }
        assert_eq!(
            kinds("app.add_systems(EguiPrimaryContextPass, ui::modes::movement_mode_ui);"),
            vec![Registered::Loose],
            "no state at all is drawn over a photo too"
        );
        assert_eq!(
            kinds(
                "app.add_systems(EguiPrimaryContextPass, \
                 ui::modes::movement_mode_ui.in_set(ui::photo::InGameUi),);"
            ),
            vec![Registered::InSet]
        );
        assert_eq!(
            kinds(
                "app.add_systems(EguiPrimaryContextPass, (a, b.run_if(c), d).chain()\
                 .in_set(ui::photo::InGameUi));"
            ),
            vec![Registered::InSet; 3],
            "a tuple in the set is in it element by element"
        );
        assert_eq!(
            kinds(
                "app.add_systems(EguiPrimaryContextPass, (a.in_set(InGameUi), \
                 b.run_if(in_state(AppState::InGame))));"
            ),
            vec![Registered::InSet, Registered::Loose],
            "a loose element in a tuple"
        );
        assert_eq!(
            kinds(
                "app.add_systems(EguiPrimaryContextPass, (login_ui, toast_ui).chain()\
                 .run_if(in_state(AppState::Login)));"
            ),
            vec![Registered::OtherState; 2]
        );
        assert_eq!(
            kinds(
                "app.add_systems(EguiPrimaryContextPass, \
                 toast_ui.run_if(not(in_state(AppState::Login))));"
            ),
            vec![Registered::Loose],
            "everywhere but the sign-in screen is the game too"
        );

        let mut in_set = 0;
        let mut viewfinders = Vec::new();
        for (rel, code) in shipped_sources() {
            for (kind, element) in classified(&code) {
                match kind {
                    Registered::InSet => {
                        in_set += 1;
                        assert!(
                            !element.contains("AppState::Login")
                                && !element.contains("AppState::Loading"),
                            "{rel}: an InGameUi system names another state: {element}"
                        );
                    }
                    Registered::Viewfinder => viewfinders.push(element),
                    Registered::OtherState => {}
                    Registered::Loose => panic!(
                        "{rel}: an egui-pass system outside InGameUi would draw over a photo - \
                         put it in the set: {element}"
                    ),
                }
            }
        }
        assert!(
            in_set >= 25,
            "only {in_set} InGameUi systems seen: the scan is not reading the source"
        );
        assert_eq!(viewfinders.len(), 1, "the viewfinder is registered once");
        assert!(
            viewfinders[0].contains("photo_hides_ui"),
            "the viewfinder draws only while the set does not: {}",
            viewfinders[0]
        );
        // Configured once, through the one function the headless tests drive.
        let lib = code_only(&non_test_source(include_str!("../lib.rs")));
        assert_eq!(lib.matches("photo::configure_in_game_ui(").count(), 1);
        assert!(!lib.contains("configure_sets(EguiPrimaryContextPass"));
    }

    // -----------------------------------------------------------------
    // Headless: the interface hides, the shutter, the preview
    // -----------------------------------------------------------------

    type AkNodes = Vec<(egui::accesskit::NodeId, egui::accesskit::Node)>;

    /// The in-game set, the viewfinder and the preview as `lib.rs` registers
    /// them, with the Controls sheet open in the set, driven headless.
    struct Harness {
        app: App,
        ctx: egui::Context,
        frame: u32,
    }

    impl Harness {
        fn new() -> Self {
            use bevy::state::app::StatesPlugin;
            let mut app = App::new();
            app.add_plugins(StatesPlugin);
            app.insert_state(AppState::InGame);
            app.init_schedule(bevy_egui::EguiPrimaryContextPass);
            configure_in_game_ui(&mut app);
            app.add_systems(
                bevy_egui::EguiPrimaryContextPass,
                (
                    crate::ui::toolbar::controls_hint_ui,
                    photo_preview_ui.run_if(photo_previewing),
                )
                    .chain()
                    .in_set(InGameUi),
            );
            app.add_systems(
                bevy_egui::EguiPrimaryContextPass,
                viewfinder_ui
                    .run_if(in_state(AppState::InGame))
                    .run_if(photo_hides_ui),
            );
            // As `lib.rs` registers it (#1973 M1).
            app.add_systems(
                Update,
                begin_framing.run_if(resource_exists_and_changed::<PhotoMode>),
            );
            let world = app.world_mut();
            world.init_resource::<crate::ui::room::RoomEditorState>();
            world.init_resource::<crate::ui::avatar::AvatarEditorState>();
            world.init_resource::<crate::ui::inventory::PendingGeneratorDrop>();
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
            world.insert_resource(crate::ui::toolbar::UiPanels {
                controls: true,
                ..default()
            });
            world.init_resource::<crate::ui::layout::WindowLayout>();
            world.init_resource::<crate::ui::layout::LiveWindowRects>();
            world.init_resource::<crate::ui::layout::PanelFreeRect>();
            world.init_resource::<bevy::diagnostic::FrameCount>();
            world.init_resource::<WorldNames>();
            world.init_resource::<OwnerLabels>();
            world.init_resource::<Time>();
            world.init_resource::<crate::notify::Toasts>();
            world.init_resource::<crate::boot_params::ClipboardQueue>();
            world.insert_resource(CurrentRoomDid(String::from("did:plc:host")));
            world.insert_resource(crate::ui::room::placement_focus_tests::session(
                "did:plc:visitor",
            ));
            world.spawn((Transform::from_xyz(4.0, 2.0, -6.0), LocalPlayer));
            bevy::tasks::AsyncComputeTaskPool::get_or_init(bevy::tasks::TaskPool::default);
            Self { app, ctx, frame: 0 }
        }

        fn world(&mut self) -> &mut World {
            self.app.world_mut()
        }

        /// One egui pass with `events`; the AccessKit nodes it drew.
        fn run(&mut self, events: Vec<egui::Event>) -> AkNodes {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                time: Some(f64::from(self.frame) / 60.0),
                events,
                ..Default::default()
            };
            self.frame += 1;
            let app = &mut self.app;
            let output = self.ctx.run_headless(input, |_| {
                app.world_mut()
                    .run_schedule(bevy_egui::EguiPrimaryContextPass);
            });
            output
                .platform_output
                .accesskit_update
                .map(|update| update.nodes)
                .unwrap_or_default()
                .into_iter()
                .filter(|(_, node)| node.role() != egui::accesskit::Role::TextRun)
                .collect()
        }

        /// A few quiet passes, the last one's nodes.
        fn settle(&mut self) -> AkNodes {
            let mut nodes = Vec::new();
            for _ in 0..3 {
                nodes = self.run(Vec::new());
            }
            nodes
        }

        fn mode(&mut self) -> Option<PhotoMode> {
            self.world().get_resource::<PhotoMode>().copied()
        }

        /// The harness's own `Update` schedule: `begin_framing`, as `lib.rs`
        /// registers it.
        fn tick(&mut self) {
            self.world().run_schedule(Update);
        }

        /// Run an `Update`-schedule system once.
        fn update<M>(&mut self, system: impl IntoSystem<(), (), M>) {
            self.world()
                .run_system_once(system)
                .expect("the system runs");
        }
    }

    fn find<'a>(nodes: &'a AkNodes, label: &str) -> Option<&'a egui::accesskit::Node> {
        nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label) || node.value() == Some(label))
            .map(|(_, node)| node)
    }

    fn id_of(nodes: &AkNodes, label: &str) -> Option<egui::accesskit::NodeId> {
        nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label) || node.value() == Some(label))
            .map(|(id, _)| *id)
    }

    fn act(target: egui::accesskit::NodeId, action: egui::accesskit::Action) -> egui::Event {
        egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node: target,
            data: None,
        })
    }

    fn enter() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// A row only the Controls sheet draws.
    const SHEET: &str = "Right-drag";

    /// **A window the person had open is not drawn while framing, and is
    /// drawn again after Cancel with its `UiPanels` flag untouched** (#1972,
    /// #879, #1407). The real Controls sheet, in the real set configured by
    /// [`configure_in_game_ui`], beside the viewfinder registered as `lib.rs`
    /// registers it; Cancel is clicked through AccessKit as a person would.
    #[test]
    fn an_open_window_hides_while_framing_and_returns_after_cancel() {
        let mut h = Harness::new();
        let panels = h.world().resource::<crate::ui::toolbar::UiPanels>().clone();
        assert!(panels.controls, "the premise: the Controls sheet is open");

        let nodes = h.settle();
        assert!(find(&nodes, SHEET).is_some(), "control: the sheet draws");
        assert!(find(&nodes, CANCEL).is_none(), "no viewfinder yet");

        h.world().insert_resource(PhotoMode::Framing);
        let nodes = h.settle();
        assert!(
            find(&nodes, SHEET).is_none(),
            "the Controls sheet drew over the viewfinder"
        );
        assert_eq!(
            h.world().resource::<crate::ui::toolbar::UiPanels>(),
            &panels,
            "hiding the interface wrote the panel flags prefs would save"
        );
        let cancel = id_of(&nodes, CANCEL).expect("the viewfinder's Cancel");
        let _ = h.run(vec![act(cancel, egui::accesskit::Action::Click)]);
        assert_eq!(h.mode(), None, "Cancel left photo mode on");
        let nodes = h.settle();
        assert!(
            find(&nodes, SHEET).is_some(),
            "the sheet did not come back after Cancel"
        );
        assert!(find(&nodes, CANCEL).is_none(), "the viewfinder stayed");
        assert_eq!(
            h.world().resource::<crate::ui::toolbar::UiPanels>(),
            &panels,
            "the round trip changed the panel flags"
        );
    }

    /// The window's picture of a `w` by `h` frame in `format`, filled with
    /// `rgb` in the format's own channel order.
    fn filled_frame(
        w: u32,
        h: u32,
        format: bevy::render::render_resource::TextureFormat,
        [r, g, b]: [u8; 3],
    ) -> Image {
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        let pixel = match format {
            TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => [b, g, r, 255],
            _ => [r, g, b, 255],
        };
        Image::new_fill(
            Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &pixel,
            format,
            bevy::asset::RenderAssetUsages::default(),
        )
    }

    /// The window's picture of a `w` by `h` frame in `format`: the card's
    /// paper all over, so the capture shows the card where it was drawn.
    fn frame_image(w: u32, h: u32, format: bevy::render::render_resource::TextureFormat) -> Image {
        filled_frame(w, h, format, [PAPER.r(), PAPER.g(), PAPER.b()])
    }

    /// Deliver the window's picture to the screenshot the shutter asked for,
    /// as the renderer does.
    fn capture(h: &mut Harness, image: Image) {
        let world = h.world();
        let screenshots: Vec<Entity> = world
            .query_filtered::<Entity, With<Screenshot>>()
            .iter(world)
            .collect();
        assert_eq!(screenshots.len(), 1, "the shutter asks for one picture");
        world.trigger(ScreenshotCaptured {
            entity: screenshots[0],
            image,
        });
        // The renderer despawns a screenshot once it has delivered it.
        world.despawn(screenshots[0]);
    }

    /// Develop until the preview, as the frames run it: the capture taken
    /// in the Shutter, "Developing..." drawn, then the develop started and
    /// polled.
    fn develop_to_preview(h: &mut Harness) {
        h.update(start_developing);
        assert_eq!(h.mode(), Some(PhotoMode::Developing));
        h.update(start_developing);
        assert!(
            h.world()
                .query::<&DevelopTask>()
                .iter(h.world())
                .next()
                .is_none(),
            "the develop started before \"Developing...\" was drawn (#1973 M2)"
        );
        let _ = h.run(Vec::new());
        assert!(h.world().resource::<PhotoShot>().developing_shown);
        h.update(start_developing);
        for _ in 0..1000 {
            if h.mode() == Some(PhotoMode::Preview) {
                return;
            }
            h.update(poll_developing);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("the photo never developed: {:?}", h.mode());
    }

    /// **Take, the shutter, the darkroom and the preview** (#1973), headless:
    /// Take goes to the Shutter, whose pass draws the card alone and asks for
    /// one picture, keeping the card and `pixels_per_point` of that pass; the
    /// captured frame develops to a photo the size of the card; the preview
    /// shows it with the spot link and Save, Copy link, Take another and
    /// Discard, the interface drawn again around it; Take another goes back
    /// to Framing and lets the photo go; Discard ends photo mode.
    #[test]
    fn take_shoots_develops_and_previews_and_take_another_lets_the_photo_go() {
        let mut h = Harness::new();
        h.world().insert_resource(PhotoMode::Framing);
        let nodes = h.settle();
        let take = id_of(&nodes, TAKE).expect("the viewfinder's Take");
        assert!(!find(&nodes, TAKE).expect("Take").is_disabled());
        let _ = h.run(vec![act(take, egui::accesskit::Action::Click)]);
        assert_eq!(h.mode(), Some(PhotoMode::Shutter));

        let nodes = h.run(Vec::new());
        assert!(
            find(&nodes, TAKE).is_none() && find(&nodes, CANCEL).is_none(),
            "the controls were drawn into the shuttered frame"
        );
        let (card, ppp) = h
            .world()
            .resource::<PhotoShot>()
            .card
            .expect("the shutter kept the card it drew");
        assert_eq!(ppp, h.ctx.pixels_per_point());
        let _ = h.run(Vec::new());
        capture(
            &mut h,
            frame_image(
                1280,
                720,
                bevy::render::render_resource::TextureFormat::Bgra8UnormSrgb,
            ),
        );
        assert!(h.world().resource::<PhotoShot>().frame.is_some());
        develop_to_preview(&mut h);
        {
            let shot = h.world().resource::<PhotoShot>();
            let Some(Ok(developed)) = &shot.developed else {
                panic!(
                    "no photo: {:?}",
                    shot.developed.as_ref().map(|d| d.as_ref().err())
                );
            };
            let crop = crate::photo::crop_px(
                Rect::new(card.min.x, card.min.y, card.max.x, card.max.y),
                ppp,
                UVec2::new(1280, 720),
            )
            .expect("the card is in the frame");
            assert_eq!(
                (developed.width, developed.height),
                (crop.width(), crop.height())
            );
            assert!(developed.jpeg.len() <= crate::photo::BYTE_CAP);
            let link = shot.link.as_deref().expect("the spot link");
            assert!(link.contains("did%3Aplc%3Ahost") && link.contains("pos=4.00,2.00,-6.00"));
        }

        let nodes = h.settle();
        for label in [SAVE, COPY_LINK, TAKE_ANOTHER, DISCARD] {
            assert!(find(&nodes, label).is_some(), "the preview has no {label}");
        }
        assert!(
            find(&nodes, SHEET).is_some(),
            "the interface is not drawn again around the preview"
        );
        assert!(h.world().resource::<PhotoShot>().texture.is_some());

        // The preview has let the pixels go, and what Save hands to the travel journal is
        // a picture all the same (#2175); once only.
        {
            let mut shot = h.world().resource_mut::<PhotoShot>();
            assert!(matches!(&shot.developed, Some(Ok(photo)) if photo.rgb.is_empty()));
            let crate::journal::KeptPhoto(packed) = shot.for_the_journal().expect("a small copy");
            let small = image::load_from_memory(&packed).expect("a JPEG");
            assert_eq!(small.width().max(small.height()), 360);
            shot.saved = Some(SaveState::Saving);
            assert!(shot.for_the_journal().is_none());
            shot.saved = None;
        }

        // A placement selected in the World Editor between shots (#1973 M1).
        h.tick();
        h.world()
            .resource_mut::<crate::ui::room::RoomEditorState>()
            .selected_placement = Some(3);
        h.tick();
        assert!(
            h.world()
                .resource::<crate::ui::room::RoomEditorState>()
                .has_selection(),
            "the Preview put away a selection made in it"
        );
        let another = id_of(&nodes, TAKE_ANOTHER).expect("Take another");
        let _ = h.run(vec![act(another, egui::accesskit::Action::Click)]);
        assert_eq!(h.mode(), Some(PhotoMode::Framing));
        h.tick();
        assert!(
            !h.world()
                .resource::<crate::ui::room::RoomEditorState>()
                .has_selection(),
            "Take another left the selection's gizmo in the next photo"
        );
        h.update(tidy_photo_shot);
        assert!(
            !h.world().contains_resource::<PhotoShot>(),
            "the photo outlived Take another"
        );
        let nodes = h.settle();
        assert!(find(&nodes, TAKE).is_some(), "back at the viewfinder");

        // Once more, and Discard.
        let take = id_of(&nodes, TAKE).expect("Take");
        let _ = h.run(vec![act(take, egui::accesskit::Action::Click)]);
        let _ = h.run(Vec::new());
        capture(
            &mut h,
            frame_image(
                1280,
                720,
                bevy::render::render_resource::TextureFormat::Rgba8Unorm,
            ),
        );
        develop_to_preview(&mut h);
        let nodes = h.settle();
        let discard = id_of(&nodes, DISCARD).expect("Discard");
        let _ = h.run(vec![act(discard, egui::accesskit::Action::Click)]);
        assert_eq!(h.mode(), None);
        h.update(tidy_photo_shot);
        assert!(!h.world().contains_resource::<PhotoShot>());
    }

    /// **Enter is the shutter while framing, unless a control has the
    /// keyboard** (13b): Enter alone takes the photo; with Cancel focused
    /// (as a person who tabbed to it), Enter is Cancel's, as egui's own Enter
    /// on a focused button is - photo mode ends and nothing is taken.
    #[test]
    fn enter_takes_the_photo_unless_a_control_is_focused() {
        let mut h = Harness::new();
        h.world().insert_resource(PhotoMode::Framing);
        let _ = h.settle();
        let _ = h.run(vec![enter()]);
        assert_eq!(h.mode(), Some(PhotoMode::Shutter), "Enter is the shutter");

        let mut h = Harness::new();
        h.world().insert_resource(PhotoMode::Framing);
        let nodes = h.settle();
        let cancel = id_of(&nodes, CANCEL).expect("Cancel");
        let _ = h.run(vec![act(cancel, egui::accesskit::Action::Focus)]);
        let _ = h.run(Vec::new());
        let _ = h.run(vec![enter()]);
        assert_eq!(h.mode(), None, "Enter on the focused Cancel did not cancel");
        assert!(
            !h.world().contains_resource::<PhotoShot>(),
            "a photo was taken"
        );
    }

    /// **Take waits while the owner's labels are read** (#1973 A5): disabled,
    /// and Enter takes nothing; once the read lands Take is live.
    #[test]
    fn take_waits_while_the_owner_labels_are_read() {
        let mut h = Harness::new();
        let _ = h
            .world()
            .resource_mut::<OwnerLabels>()
            .begin("did:plc:host", true);
        h.world().insert_resource(PhotoMode::Framing);
        let nodes = h.settle();
        assert!(
            find(&nodes, TAKE).expect("Take").is_disabled(),
            "Take was live with the owner's labels unread"
        );
        let _ = h.run(vec![enter()]);
        assert_eq!(
            h.mode(),
            Some(PhotoMode::Framing),
            "Enter took a photo anyway"
        );

        h.world()
            .resource_mut::<OwnerLabels>()
            .settle("did:plc:host", Some(Vec::new()));
        let nodes = h.settle();
        assert!(!find(&nodes, TAKE).expect("Take").is_disabled());
    }

    /// **A photo that fails says so in the preview, with Take another**
    /// (#1973): a frame in a format the darkroom cannot read ends in the
    /// preview with the reason painted and no Save; a picture that never
    /// comes ends there too, after the shutter's wait.
    #[test]
    fn a_failed_photo_is_painted_in_the_preview_never_silent() {
        let mut h = Harness::new();
        h.world().insert_resource(PhotoMode::Framing);
        let nodes = h.settle();
        let take = id_of(&nodes, TAKE).expect("Take");
        let _ = h.run(vec![act(take, egui::accesskit::Action::Click)]);
        let _ = h.run(Vec::new());
        capture(
            &mut h,
            // The window's size, so the card is inside it and the format is
            // what fails.
            frame_image(
                1280,
                720,
                bevy::render::render_resource::TextureFormat::R8Unorm,
            ),
        );
        develop_to_preview(&mut h);
        let nodes = h.settle();
        let said = nodes
            .iter()
            .filter_map(|(_, node)| node.label().or(node.value()))
            .find(|text| text.starts_with("The picture came back in a form"));
        assert!(said.is_some(), "the failure was not painted");
        assert!(find(&nodes, TAKE_ANOTHER).is_some());
        assert!(find(&nodes, SAVE).is_none(), "Save offered with no photo");

        // No picture at all.
        let mut h = Harness::new();
        h.world().insert_resource(PhotoMode::Framing);
        let nodes = h.settle();
        let take = id_of(&nodes, TAKE).expect("Take");
        let _ = h.run(vec![act(take, egui::accesskit::Action::Click)]);
        let _ = h.run(Vec::new());
        h.update(start_developing);
        assert_eq!(
            h.mode(),
            Some(PhotoMode::Shutter),
            "the shutter still waits"
        );
        h.world()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f64(
                CAPTURE_TIMEOUT_SECS + 1.0,
            ));
        h.update(start_developing);
        assert_eq!(h.mode(), Some(PhotoMode::Preview));
        let nodes = h.settle();
        assert!(
            find(&nodes, NOT_CAPTURED).is_some(),
            "the lost picture was not painted"
        );
        assert_eq!(
            h.world()
                .query_filtered::<Entity, With<Screenshot>>()
                .iter(h.world())
                .count(),
            0,
            "the screenshot given up on was left waiting (#1973 L12)"
        );

        // A blank picture - no window to read during a resize - is not a
        // photo of nothing (#1973 L1).
        let mut h = Harness::new();
        h.world().insert_resource(PhotoMode::Framing);
        let nodes = h.settle();
        let take = id_of(&nodes, TAKE).expect("Take");
        let _ = h.run(vec![act(take, egui::accesskit::Action::Click)]);
        let _ = h.run(Vec::new());
        capture(
            &mut h,
            filled_frame(
                1280,
                720,
                bevy::render::render_resource::TextureFormat::Bgra8UnormSrgb,
                [0, 0, 0],
            ),
        );
        h.update(start_developing);
        assert_eq!(h.mode(), Some(PhotoMode::Preview));
        let nodes = h.settle();
        assert!(
            find(&nodes, NOT_CAPTURED).is_some(),
            "a blank capture was developed"
        );
        assert!(find(&nodes, SAVE).is_none());
    }

    /// **A capture or a save for an older shot never lands in a newer one**
    /// (#1973 L2): the screenshot's observer and the save's report carry the
    /// shot's number. A save's report still says, as a toast, where the
    /// file went.
    #[test]
    fn a_late_capture_or_save_stays_out_of_a_newer_shot() {
        let mut h = Harness::new();
        h.world().insert_resource(PhotoMode::Framing);
        let nodes = h.settle();
        let take = id_of(&nodes, TAKE).expect("Take");
        let _ = h.run(vec![act(take, egui::accesskit::Action::Click)]);
        let _ = h.run(Vec::new());
        // A newer shot takes the old one's place before its picture comes.
        let old = h.world().resource::<PhotoShot>().id;
        h.world().insert_resource(PhotoShot::new());
        capture(
            &mut h,
            frame_image(
                1280,
                720,
                bevy::render::render_resource::TextureFormat::Bgra8UnormSrgb,
            ),
        );
        let shot = h.world().resource::<PhotoShot>();
        assert_ne!(shot.id, old);
        assert!(shot.frame.is_none(), "the old shot's picture landed");

        #[cfg(not(target_arch = "wasm32"))]
        {
            let id = h.world().resource::<PhotoShot>().id;
            let path = std::path::PathBuf::from("Pictures/Symbios Overlands/a.jpg");
            h.world()
                .spawn(PhotoSaveTask::landed(id + 1000, Ok(path.clone())));
            h.update(poll_photo_saves);
            assert!(
                h.world().resource::<PhotoShot>().saved.is_none(),
                "another shot's save was reported in this one"
            );
            assert!(
                !h.world().resource::<crate::notify::Toasts>().is_empty(),
                "the save was not told at all"
            );
            h.world().spawn(PhotoSaveTask::landed(id, Ok(path)));
            h.update(poll_photo_saves);
            assert!(matches!(
                h.world().resource::<PhotoShot>().saved,
                Some(SaveState::Saved { .. })
            ));
            assert_eq!(
                h.world().query::<&PhotoSaveTask>().iter(h.world()).count(),
                0,
                "a landed report stayed"
            );
        }
    }

    /// **The capture is checked against the card's paper** (#1973 L1): four
    /// points inside the border, near the corners, clear of the picture's
    /// edge line; a frame showing paper there is the card, a blank frame or
    /// one in another place is not, and a format this cannot read is left
    /// to the darkroom to name.
    #[test]
    fn the_capture_must_show_the_cards_paper() {
        use bevy::render::render_resource::TextureFormat;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0));
        let layout = viewfinder(screen, 40.0);
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            for point in paper_points(&layout, ppp) {
                let at = egui::pos2(point.x as f32 + 0.5, point.y as f32 + 0.5) / ppp;
                assert!(layout.card.contains(at), "{ppp}: {point} is off the card");
                assert!(
                    !layout.picture.expand(1.0).contains(at),
                    "{ppp}: {point} is on the picture or its edge line"
                );
            }
        }
        let points = paper_points(&layout, 1.0);
        let paper = [PAPER.r(), PAPER.g(), PAPER.b()];
        for format in [TextureFormat::Rgba8UnormSrgb, TextureFormat::Bgra8UnormSrgb] {
            assert_eq!(
                frame_shows_card(&filled_frame(1280, 720, format, paper), &points),
                Some(true),
                "{format:?}"
            );
            assert_eq!(
                frame_shows_card(&filled_frame(1280, 720, format, [0, 0, 0]), &points),
                Some(false),
                "{format:?}: a blank frame"
            );
        }
        assert_eq!(
            frame_shows_card(
                &filled_frame(640, 360, TextureFormat::Rgba8UnormSrgb, paper),
                &points
            ),
            Some(false),
            "a frame smaller than the card"
        );
        assert_eq!(
            frame_shows_card(
                &filled_frame(1280, 720, TextureFormat::R8Unorm, paper),
                &points
            ),
            None
        );
    }
}
