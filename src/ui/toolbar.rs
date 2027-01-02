//! In-game UI shell: the top toolbar and the Controls sheet.
//!
//! Before this existed every panel was a floating egui window that
//! spawned collapsed somewhere over the viewport - discoverable only by
//! noticing its title bar. The toolbar enumerates every panel as a
//! toggle button (so features like the Catalogue or drag-to-gift in
//! People are visible at a glance), and [`UiPanels`] is the single
//! source of truth for which windows are open: each window system reads
//! its flag via `egui::Window::open`, which also gives every window a
//! native close button that writes the flag back.
//!
//! The Controls sheet lists every key. It opens when it is asked for - the
//! bar's "Controls" button or `?` - and never by itself: until #2075 it
//! stood over a visitor's first sight of a world. What a visitor needs in
//! the first minute comes one small line at a time (`ui::arrival`).
//!
//! A guest (#1968) has a bar of their own (#2078), made from the same list
//! ([`BAR`]): the world's name and whose it is, other places, the sound, the
//! keys and the way to a land of one's own. The panels that take an account
//! are not on it; [`panel_refusal`] is still the one policy every other way
//! a panel opens asks.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::avatar::BskyProfileCache;
use crate::diagnostics::anomaly::InvariantRegistry;
use crate::player::{AirplanePreset, CarPreset, HelicopterPreset, HoverBoatPreset};
use crate::state::{ChatHistory, CurrentRoomDid, LocalPlayer, RemotePeer};
use crate::ui::unsaved_guard::{GuardedAction, UnsavedGuard};

/// Open/closed state for every toolbar-managed window. Initialised at
/// app startup, overwritten by the persisted prefs ([`crate::prefs`],
/// #820) when the machine has saved a layout, and carried across logout
/// so the next session reopens the same panels. Serde: `#[serde(default)]`
/// fills bools missing from an older prefs file with these defaults, so
/// the struct can grow without breaking saved state.
#[derive(Resource, Clone, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct UiPanels {
    pub chat: bool,
    pub people: bool,
    pub avatar: bool,
    pub world_editor: bool,
    pub inventory: bool,
    pub catalogue: bool,
    pub diagnostics: bool,
    /// The Settings window (#857): theme picker + client toggles.
    pub settings: bool,
    /// The Controls sheet. Closed until it is asked for (#2075). Under a
    /// name of its own in the saved prefs: until then the sheet opened
    /// itself, so an older slot's `controls: true` is as likely the app's
    /// doing as the person's, and would put it over their arrival again.
    #[serde(rename = "controls_sheet")]
    pub controls: bool,
    /// The window for new worlds (#2119). It opens from the World Editor
    /// and never by itself, so it is not kept with the others.
    #[serde(skip)]
    pub new_world: bool,
    /// The window for new avatars (#2121), from the Avatar editor likewise.
    #[serde(skip)]
    pub new_avatar: bool,
    /// The travel journal (#2175).
    pub journal: bool,
}

/// Why `panel` will not open, or `None` when it may (#1968): the one policy
/// every way a panel opens asks - the toolbar's toggles, Enter and Ctrl+S,
/// the automatic opens (a gift drag, a held gift) and the window systems'
/// own run conditions ([`panel_allowed`]).
///
/// Only a guest is refused anything here. A guest holds no account, so the
/// panels that speak, meet, dress or own as one are closed with the reason;
/// the World Editor gets a guest's reason in place of the ownership rule a
/// visitor reads; the Catalogue opens browse-only, its actions refusing on
/// their own rows. An account's ownership gate on the World Editor is not
/// this function's: it depends on where the account stands, not on who it
/// is.
pub(crate) fn panel_refusal(
    panel: crate::ui::layout::UiWindow,
    guest: bool,
) -> Option<&'static str> {
    use crate::ui::layout::UiWindow;
    if !guest {
        return None;
    }
    match panel {
        UiWindow::Chat => {
            Some("A guest walks alone and has no name to speak with - sign in to chat here.")
        }
        UiWindow::People => {
            Some("A guest walks alone and sees nobody else - sign in to meet the people here.")
        }
        UiWindow::Avatar => Some(
            "A guest walks in the body this visit gave them - sign in to make an avatar of \
             your own.",
        ),
        UiWindow::Inventory => Some("A guest owns no items - sign in to keep an inventory."),
        UiWindow::WorldEditor => {
            Some("Only this world's owner can edit it - sign in to build a world of your own.")
        }
        UiWindow::NewWorld => {
            Some("A guest has no world to fill with a new one - sign in to look for yours.")
        }
        UiWindow::NewAvatar => {
            Some("A guest keeps the body of this visit - sign in to look for one of your own.")
        }
        UiWindow::Catalogue
        | UiWindow::Diagnostics
        | UiWindow::AudioEditor
        | UiWindow::Controls
        | UiWindow::Settings
        | UiWindow::Journal => None,
    }
}

/// [`panel_refusal`] as a run condition for a window's own system (#1968):
/// a refused window does not run at all, so no route that sets its flag -
/// one this file has not met yet included - can put it on screen, and the
/// Avatar editor's live-body edits are closed to a guest with its window.
pub fn panel_allowed(
    panel: crate::ui::layout::UiWindow,
) -> impl FnMut(Option<Res<crate::guest::GuestVisit>>) -> bool + Clone {
    move |guest: Option<Res<crate::guest::GuestVisit>>| {
        panel_refusal(panel, guest.is_some()).is_none()
    }
}

/// Mirrors the Avatar editor's being open into the camera's
/// [`crate::camera::OrbitHold`] (#1745), so the camera does not import the
/// egui layer (#1158, #1297). Runs unconditionally, like the other mirrors:
/// with no panels at all - before login, in the render tool - nothing holds
/// the camera.
pub fn mirror_orbit_hold(
    panels: Option<Res<UiPanels>>,
    mut hold: ResMut<crate::camera::OrbitHold>,
) {
    let next = crate::camera::OrbitHold(panels.is_some_and(|panels| panels.avatar));
    // Guarded write (#879): an unconditional one stamps a change every frame.
    if *hold != next {
        *hold = next;
    }
}

/// Does the signed-in player own the overland they're standing in?
/// Ownership is DID equality - the room record lives in the owner's PDS.
pub fn owns_current_room(
    session: Option<&AtprotoSession>,
    current_room: Option<&CurrentRoomDid>,
) -> bool {
    match (session, current_room) {
        (Some(session), Some(room)) => session.did == room.0,
        _ => false,
    }
}

/// "May the room gizmo, its highlight and its overlays exist right now?"
/// as one system param (#1237 f142).
///
/// Three surfaces used to answer it with three different subsets of the
/// same three facts, and the visitor case fell through all of them: a
/// `RoomEditorState` selection survives portal travel (`TravelingTo` never
/// leaves `InGame`, and the record swap does not touch the editor state),
/// `panels.world_editor` stays `true` for a visitor because the toolbar
/// renders a DISABLED button without clearing the flag and `room_admin_ui`
/// returns at its ownership gate before the reconcile that would, and the
/// placement visualiser gated on neither. The result was a glowing green
/// circle over a stranger's terrain, and a gizmo that could still drag and
/// commit into their room's live record.
///
/// Bundling `panels` in keeps `sync_gizmo_selection` at its existing
/// sixteen parameters rather than seventeen.
#[derive(bevy::ecs::system::SystemParam)]
pub struct RoomEditAccess<'w> {
    pub panels: Res<'w, UiPanels>,
    session: Option<Res<'w, AtprotoSession>>,
    current_room: Option<Res<'w, CurrentRoomDid>>,
}

impl RoomEditAccess<'_> {
    /// The World Editor window is open AND this is the owner's own room.
    /// The exact gate the editor window itself renders under, and the one
    /// `pick_on_scene_click` uses to decide whether a click may select.
    pub fn can_edit_room(&self) -> bool {
        self.panels.world_editor && self.owns_room()
    }

    /// This is the owner's own room, whatever window is open (#2080).
    pub fn owns_room(&self) -> bool {
        owns_current_room(self.session.as_deref(), self.current_room.as_deref())
    }
}

/// Reserved width of the toolbar wordmark (#860) - fixed so the brand
/// text can never shift the toggles after it (same contract as the
/// badge widths below).
const WORDMARK_WIDTH: f32 = 148.0;

/// Reserved width of the Chat toggle - wide enough for "Chat (99+)" so
/// the unread badge appearing/growing never shifts the buttons after it.
const CHAT_TOGGLE_WIDTH: f32 = 84.0;
/// Reserved width of the People toggle, sized for "People (99+)".
const PEOPLE_TOGGLE_WIDTH: f32 = 100.0;
/// Reserved slot width of the anomaly dot AND its count, occupied even
/// while healthy so the dot appearing/vanishing stops shifting the
/// Controls button. Sized for the widest count `badge_count` prints.
const ANOMALY_DOT_WIDTH: f32 = 40.0;
/// Reserved width of the connection chip (#1213), sized for its widest
/// label ("Connecting…") plus the state dot - same contract as the badges
/// above, so a link that flaps never shifts the account chip beside it.
const LINK_CHIP_WIDTH: f32 = 96.0;

/// Counts above this render as "99+" - the badge is a "look here"
/// signal, not a metric, and capping it keeps the reserved width honest.
const BADGE_COUNT_CAP: usize = 99;

/// A panel toggle with a fixed minimum width and a one-line tooltip:
/// the width reservation is what keeps count-badged labels ("Chat (3)")
/// from shifting the rest of the row as the count changes. Returns
/// whether the flag flipped, for the caller's guarded-dirty bookkeeping.
fn toggle_with_badge(
    ui: &mut egui::Ui,
    flag: &mut bool,
    label: String,
    min_width: f32,
    tip: &str,
) -> bool {
    let button = egui::Button::selectable(*flag, label);
    // In the menu a phone's bar folds into nothing stands after it, and the
    // label begins where the others do (#2147).
    let drawn = match ui.layout().is_horizontal() {
        true => ui.add_sized([min_width, ui.spacing().interact_size.y], button),
        false => ui.add(button),
    };
    if drawn.on_hover_text(tip).clicked() {
        *flag = !*flag;
        return true;
    }
    false
}

/// A toggle that is drawn but closed, with `why` as its hover: the World
/// Editor for somebody away from home (#851).
fn refused_toggle(ui: &mut egui::Ui, label: impl Into<egui::WidgetText>, why: &str) {
    ui.add_enabled(false, egui::Button::selectable(false, label))
        .on_disabled_hover_text(why);
}

/// The People toggle's label: everyone in the world, self included -
/// matching the People window's own "In room (N)" header. A guest, who meets
/// nobody, has no such toggle.
fn people_label(peers: usize, signed_in: bool) -> String {
    format!("People ({})", badge_count(peers + usize::from(signed_in)))
}

/// Format a badge count, capped so the label can't outgrow its
/// reserved width.
fn badge_count(n: usize) -> String {
    if n > BADGE_COUNT_CAP {
        format!("{BADGE_COUNT_CAP}+")
    } else {
        n.to_string()
    }
}

/// Longest `@handle` the account chip prints before it elides (#1261
/// f235). ATProto handles are domains and a custom one is unbounded -
/// `@someone.a-very-long-custom-domain.example` is a legal handle, and
/// the chip drew it in full at whatever width it came to.
const HANDLE_CHIP_MAX_CHARS: usize = 22;

/// The account chip's label: `@handle`, elided at its first label when
/// the whole thing is too long for a toolbar to promise (#1261 f235).
///
/// Pure so the width measurement and the render read the same string -
/// [`standing_width`] measures exactly what gets drawn. The full handle
/// stays in the chip's hover text and in the menu it opens, so nothing
/// is lost, only deferred.
fn account_chip_label(handle: &str) -> String {
    let full = format!("@{handle}");
    if full.chars().count() <= HANDLE_CHIP_MAX_CHARS {
        return full;
    }
    // The first label is the part that identifies a person; the rest is
    // the domain they happen to be hosted under.
    let head = handle.split('.').next().unwrap_or(handle);
    let head: String = head.chars().take(HANDLE_CHIP_MAX_CHARS - 2).collect();
    format!("@{head}…")
}

/// Longest world's name the guest's bar prints before it elides.
const PLACE_NAME_MAX_CHARS: usize = 24;

/// What a guest's bar opens with (#2078): the world's name, and whose it is.
/// `name` is [`given_name`](crate::ui::world_title::given_name)'s answer and
/// `owner` is [`travel_label`](crate::network::presence::travel_label)'s: an
/// `@handle` when verified, else an elided identifier, which the bar leaves
/// to the menu's world line. A handle keeps the part that names a person, as
/// the account chip keeps it. Both are cut to a length, because the bar is
/// measured by them (#1261 f235).
fn place_label(name: Option<&str>, owner: Option<&str>) -> (String, Option<String>) {
    let person = owner
        .and_then(|owner| owner.strip_prefix('@'))
        .and_then(|handle| handle.split('.').next())
        .filter(|head| !head.is_empty())
        .map(|head| cut_to(head, HANDLE_CHIP_MAX_CHARS));
    match (name, person) {
        (Some(name), person) => (
            cut_to(name, PLACE_NAME_MAX_CHARS),
            person.map(|person| format!("by @{person}")),
        ),
        (None, Some(person)) => (format!("@{person}'s world"), None),
        (None, None) => (NAMELESS_PLACE.to_owned(), None),
    }
}

/// A world with neither a name nor a verified owner, on a guest's bar.
const NAMELESS_PLACE: &str = "This world";

/// `text` at no more than `max` characters, the last one saying it was cut.
fn cut_to(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let head: String = text.chars().take(max - 1).collect();
    format!("{}…", head.trim_end())
}

/// Width a text button will occupy, MEASURED - the galley plus the
/// spacing egui adds around it (#1261 f235).
///
/// Measured and not tabulated, because the answer moves with the font,
/// the `Small`/`Body` sizes and the #1259 f239 zoom factor, and a
/// tabulated constant would be a prediction that goes stale exactly the
/// way #1280's footer reserve did.
fn button_width(ui: &egui::Ui, text: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .ctx()
        .fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER));
    galley.size().x + 2.0 * ui.spacing().button_padding.x + ui.spacing().item_spacing.x
}

/// One thing on the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarItem {
    Wordmark,
    /// The world's name and whose it is, with the guest's menu.
    Place,
    Chat,
    People,
    Avatar,
    Inventory,
    Catalogue,
    WorldEditor,
    /// The worlds of the sign-in screen's list ([`crate::ui::places`]).
    Places,
    Sound,
    Controls,
    /// Settings by its name.
    Settings,
    /// Settings behind a small wheel: a visitor has other things to do.
    SettingsWheel,
    Diagnostics,
    /// The dot that says a session has gone wrong.
    Anomalies,
    /// Shown while the world is drawn in wire.
    Wireframe,
    /// The way from a visit to a land of one's own.
    OwnLand,
    /// What is changed and not saved, and the way to save it (#2082).
    Save,
    Account,
    Link,
}

/// Where a thing on the bar stands: from the left edge, or from the right
/// one, first item outermost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

/// Whose bar a thing is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    Guest,
    Account,
}

/// What a thing on the bar does when there is no room for all of them, from
/// the first to give way to the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Folds {
    /// Into the `…` menu, before anything else (#1261 f235).
    First,
    /// Goes, and is in no menu: it is a name and does nothing (#2082).
    Goes,
    /// Into the `…` menu, once nothing of the above is left to give way.
    Last,
    /// Into the `…` menu on a phone (#2141): who is here and what they say.
    Phone,
    /// Into the `…` menu on the narrowest one: who one is signed in as.
    Narrowest,
    Never,
}

/// The bar (#2078): what is on it, for whom, and where - a guest's and an
/// account's from one list, so that neither is a pile of exceptions to the
/// other. A guest's used to be the account's with six of its toggles greyed;
/// now it has the few things a visitor can use.
struct BarRow {
    item: BarItem,
    whose: For,
    side: Side,
    folds: Folds,
}

const fn row(item: BarItem, whose: For, side: Side, folds: Folds) -> BarRow {
    BarRow {
        item,
        whose,
        side,
        folds,
    }
}

const BAR: &[BarRow] = &[
    row(BarItem::Place, For::Guest, Side::Left, Folds::Never),
    row(BarItem::Places, For::Guest, Side::Left, Folds::First),
    row(BarItem::Sound, For::Guest, Side::Left, Folds::First),
    row(BarItem::Controls, For::Guest, Side::Left, Folds::First),
    row(
        BarItem::SettingsWheel,
        For::Guest,
        Side::Right,
        Folds::First,
    ),
    row(BarItem::OwnLand, For::Guest, Side::Right, Folds::Never),
    row(BarItem::Wireframe, For::Guest, Side::Right, Folds::Never),
    row(BarItem::Wordmark, For::Account, Side::Left, Folds::Goes),
    row(BarItem::Chat, For::Account, Side::Left, Folds::Phone),
    row(BarItem::People, For::Account, Side::Left, Folds::Phone),
    row(BarItem::Avatar, For::Account, Side::Left, Folds::Last),
    row(BarItem::Inventory, For::Account, Side::Left, Folds::Last),
    row(BarItem::Catalogue, For::Account, Side::Left, Folds::Last),
    row(BarItem::WorldEditor, For::Account, Side::Left, Folds::Last),
    // Whether the client is connected outranks who it is connected as.
    row(BarItem::Link, For::Account, Side::Right, Folds::Never),
    row(
        BarItem::Account,
        For::Account,
        Side::Right,
        Folds::Narrowest,
    ),
    // That there is unsaved work must not hide inside a menu.
    row(BarItem::Save, For::Account, Side::Right, Folds::Never),
    row(BarItem::Sound, For::Account, Side::Right, Folds::First),
    row(
        BarItem::Diagnostics,
        For::Account,
        Side::Right,
        Folds::First,
    ),
    // Beside the Diagnostics toggle it belongs to; it never folds, because
    // a session that has gone wrong must not be able to hide in a menu. The
    // wireframe's way out is the same: a mode one cannot see the cause of.
    row(BarItem::Anomalies, For::Account, Side::Right, Folds::Never),
    row(BarItem::Wireframe, For::Account, Side::Right, Folds::Never),
    row(BarItem::Settings, For::Account, Side::Right, Folds::First),
    row(BarItem::Controls, For::Account, Side::Right, Folds::First),
];

/// The rows of a guest's bar or an account's, on one side, in order.
fn bar_rows(guest: bool, side: Side) -> impl Iterator<Item = &'static BarRow> {
    let whose = if guest { For::Guest } else { For::Account };
    BAR.iter()
        .filter(move |row| row.whose == whose && row.side == side)
}

/// What the Sound toggle says (#2078): the state, as one reads a switch.
/// "Mute" stood on it in both states, and a visitor whose world starts silent
/// (#378) had to work out whether the word was a fact or an offer.
const SOUND_ON: &str = "Sound on";
const SOUND_OFF: &str = "Sound off";

/// The label of a foldable item, as [`toolbar_ui`] draws it: what the room is
/// measured by. The wider of its two for one that has two.
fn folding_label(item: BarItem) -> &'static str {
    match item {
        BarItem::Places => "Places",
        BarItem::Sound => "🔇 Sound off",
        BarItem::Controls => "Controls",
        BarItem::Settings => "Settings",
        BarItem::SettingsWheel => SETTINGS_WHEEL,
        BarItem::Diagnostics => "Diagnostics",
        BarItem::Avatar => "Avatar",
        BarItem::Inventory => "Inventory",
        BarItem::Catalogue => "Catalogue",
        BarItem::WorldEditor => "World Editor",
        _ => "",
    }
}

/// The wheel Settings stands behind on a guest's bar.
const SETTINGS_WHEEL: &str = "⚙";

/// The button that leads from a visit to an account's own land (#2078).
const GET_OWN_LAND: &str = "Get your own land";

/// The `…` menu's button.
const MORE: &str = "…";

/// Width of the things that `fold` that way, all drawn.
fn folding_width(ui: &egui::Ui, guest: bool, fold: Folds) -> f32 {
    [Side::Left, Side::Right]
        .into_iter()
        .flat_map(|side| bar_rows(guest, side))
        .filter(|row| row.folds == fold)
        .map(|row| button_width(ui, folding_label(row.item)))
        .sum()
}

/// Width of who is here and what they say.
fn talk_width(ui: &egui::Ui) -> f32 {
    CHAT_TOGGLE_WIDTH + PEOPLE_TOGGLE_WIDTH + 2.0 * ui.spacing().item_spacing.x
}

/// Width of what an account's bar shows on every screen but a phone's: who is
/// here and what they say, the link's state, who one is signed in as, a
/// session that has gone wrong, and unsaved work.
fn standing_width(ui: &egui::Ui, account_chip: &str) -> f32 {
    talk_width(ui)
        + LINK_CHIP_WIDTH
        + ANOMALY_DOT_WIDTH
        + 2.0 * ui.spacing().item_spacing.x
        + button_width(ui, account_chip)
        + crate::ui::drafts::save_button_widths(ui).0
}

/// The things of an account's bar that give way in `room` points, up to and
/// with the one returned; `None` when there is room for all.
fn giving_way(ui: &egui::Ui, account_chip: &str, room: f32) -> Option<Folds> {
    // The wordmark brings a separator along.
    let wordmark = WORDMARK_WIDTH + 3.0 * ui.spacing().item_spacing.x;
    let building = folding_width(ui, false, Folds::Last);
    let standing = standing_width(ui, account_chip);
    let folded = standing + button_width(ui, MORE);
    let (save, save_short) = crate::ui::drafts::save_button_widths(ui);
    if standing + building + wordmark + folding_width(ui, false, Folds::First) <= room {
        None
    } else if folded + building + wordmark <= room {
        Some(Folds::First)
    } else if folded + building <= room {
        Some(Folds::Goes)
    } else if folded <= room {
        Some(Folds::Last)
    } else if folded - talk_width(ui) - (save - save_short) <= room {
        Some(Folds::Phone)
    } else {
        Some(Folds::Narrowest)
    }
}

/// How the reserved anomaly slot senses input (#1260 f248).
///
/// `Sense::click()` is `interactive()`, and `interactive()` is what makes
/// an allocated rect Tab-reachable. The slot used to take one
/// unconditionally, so on a healthy session - the common case, when
/// nothing is painted there - keyboard focus landed on a blank gap
/// between Diagnostics and Settings that showed nothing, said nothing
/// and did nothing on Enter. `Sense::hover()` keeps the reservation (the
/// dot appearing must not shift the Controls button) and drops the tab
/// stop.
/// What the anomaly dot says on hover: the worst active rule's own
/// sentence, then how many others there are (#1271 f409).
///
/// It used to say only "{n} active anomalies - click to open Diagnostics",
/// which names neither the subsystem nor the problem - so the one
/// always-visible signal the app has about a broken session could not tell
/// you whether it was about your connection until you had opened a panel
/// and guessed a tab. The rules carry a plain sentence each; this is where
/// the nearest one belongs.
fn anomaly_dot_hover(worst: Option<&str>, n: usize) -> String {
    let tail = "click to open Diagnostics";
    match (worst, n) {
        (Some(what), 1) => format!("{what} - {tail}"),
        (Some(what), n) => {
            let rest = n.saturating_sub(1);
            format!(
                "{what} (and {rest} more {}) - {tail}",
                crate::text::plural(rest, "anomaly", "anomalies")
            )
        }
        // Unreachable while the dot is painted (it is drawn from the same
        // ledger), but a hover that says nothing is worse than a generic one.
        (None, n) => format!(
            "{n} active {} - {tail}",
            crate::text::plural(n, "anomaly", "anomalies")
        ),
    }
}

fn anomaly_slot_sense(has_anomaly: bool) -> egui::Sense {
    if has_anomaly {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    }
}

/// Slim top bar enumerating every panel as a toggle button. The World
/// Editor button is enabled only for the room's owner - the panel
/// itself is owner-gated too. Visitors see it disabled with an
/// ownership explanation instead of not at all (#851).
///
/// #835 additions: one-line tooltips on every toggle, an unread-count
/// badge on Chat, a live headcount on People, a clickable anomaly dot
/// that opens Diagnostics on the worst tab, and an account chip at the
/// far right (identity, current room, Copy Landmark Link, Log out - the
/// two-click home for actions that used to hide in Diagnostics→Identity).
/// Everything the account chip reads, bundled.
///
/// `toolbar_ui` was at Bevy's 16-parameter `IntoSystem` ceiling exactly -
/// an over-ceiling system fails at app build with a trait error naming
/// none of this - and #1232 f251's "Travel to my world" needs two more
/// (`TravelingTo` and `UnsavedGuard`) to disable itself with a reason. So
/// the chip's own six move into a struct first, the way `people_ui` got
/// `RosterDeps` (#1223 f291).
#[derive(SystemParam)]
pub struct AccountChip<'w, 's> {
    session: Option<Res<'w, AtprotoSession>>,
    current_room: Option<Res<'w, CurrentRoomDid>>,
    profile_cache: Res<'w, BskyProfileCache>,
    local_player: Query<'w, 's, &'static Transform, With<LocalPlayer>>,
    /// Copy Landmark Link reports through the clipboard queue (#1141),
    /// which is also where its toast is raised.
    clipboard: Res<'w, crate::boot_params::ClipboardQueue>,
    /// #1214: the second door onto the re-authenticate flow, for an owner
    /// who dismissed the modal. The account menu is where every other
    /// session control already lives.
    expired: Option<ResMut<'w, crate::ui::reauth::SessionExpired>>,
    /// #1232 f251: a travel already in flight, and a guard dialog already
    /// open, are the two states the home row must refuse to stack behind.
    traveling: Option<Res<'w, crate::state::TravelingTo>>,
    guard: Option<Res<'w, crate::ui::unsaved_guard::UnsavedGuard>>,
    /// #1240 f159 and #2013: Return to spawn, a course's start and a hunt
    /// started over, bundled so the chip keeps under Bevy's ceiling.
    moves: BodyMoves<'w, 's>,
    /// #1276 f46: the verified handle of the world's owner, so the chip can
    /// say whose world this is instead of printing a raw DID.
    world_names: Res<'w, crate::ui::travel::WorldNames>,
    /// #1783: the world's own name, which the chip shows over whose it is.
    record: Option<Res<'w, crate::state::LiveRoomRecord>>,
    /// #1968: a guest's visit, for which the guest chip stands in the
    /// account chip's place and the connection chip's, and the panel
    /// toggles ask [`panel_refusal`].
    guest: Option<Res<'w, crate::guest::GuestVisit>>,
    /// #1972, #1973: "Take a photo" waits while one is in hand, and under
    /// any dialog photo mode would hide - the rest of the dialogs beside the
    /// journey, the guard and the expired session above.
    photo: Option<Res<'w, crate::ui::photo::PhotoMode>>,
    dialogs: crate::ui::photo::OtherDialogs<'w>,
    /// #1994: what the visit made that a guest's sign-in carries into the
    /// account. Bevy's ceiling for one struct is sixteen fields, past
    /// which a field goes into a nested bundle, as [`BodyMoves`] did.
    made: MadeOnAVisit<'w>,
    /// #2078: the worlds a guest's Places lists. The sixteenth.
    places: crate::ui::places::Places<'w>,
}

/// What a guest has to take along into an account: best times (#1994), and
/// the travel journal (#2175).
#[derive(SystemParam)]
pub struct MadeOnAVisit<'w> {
    best_times: Option<Res<'w, crate::play::best::BestTimes>>,
    journal: Option<Res<'w, crate::journal::Journal>>,
}

/// The moves either chip's menu makes of the visitor's body, bundled
/// (#2013): Return to spawn (#1240 f159), and the "Courses and hunts" items,
/// a course's start, a hunt started over and a game started over (#2020).
/// Every `ResMut` here is written only on a click, so an open menu stamps
/// nothing (#1338).
#[derive(SystemParam)]
pub struct BodyMoves<'w, 's> {
    /// #1240 f159: the unstuck command. The menu is where it belongs -
    /// somebody wedged between a settlement wall and a rock can still
    /// reach the toolbar, and there is no free key that does not collide
    /// with movement. #2013 sends a course's start through it too.
    request: ResMut<'w, crate::player::PlayerMoveRequest>,
    /// Whether there is any ground to be returned TO.
    terrain: Option<Res<'w, crate::terrain::FinishedHeightMap>>,
    /// The world's running course zones, for the starts (#2013), each with
    /// the item placing it, for the starts a game hides (#2021).
    zones: Query<
        'w,
        's,
        (
            &'static crate::play::PlayZone,
            &'static GlobalTransform,
            Option<&'static crate::world_builder::PrimMarker>,
        ),
    >,
    /// The pieces the world's games hide (#2021): a start hidden is not
    /// gone to.
    hidden: Option<Res<'w, crate::play::rules::HiddenPieces>>,
    /// The hunts standing in the world and what is found of each.
    progress: Option<Res<'w, crate::play::PlayProgress>>,
    /// Where a hunt or a game started over is asked for, and a course gone
    /// to the start of, whose games start over with it (#2020).
    resets: Option<ResMut<'w, crate::play::runtime::PlayResets>>,
    /// The world's games (#2020), each of which can be started over.
    games: Option<Res<'w, crate::play::rules::RulesState>>,
    /// What a course's start spot stands on, cast at the click (#2013): a
    /// deck the course starts on. `None` in a world without physics.
    spatial: Option<avian3d::prelude::SpatialQuery<'w, 's>>,
    /// The sensors and the body, which a floor ray never stands on.
    sensors: Query<'w, 's, Entity, With<avian3d::prelude::Sensor>>,
    bodies: Query<'w, 's, Entity, With<LocalPlayer>>,
}

/// What a course's start spot `at` stands on above the ground (#2013),
/// cast when "Go to the start" is clicked, as the move's own system cannot
/// (see [`crate::player::PlayerMove::GoToFacing`]): a deck the course
/// starts on, or `None` for the ground.
fn deck_at_click(
    spatial: Option<&avian3d::prelude::SpatialQuery>,
    sensors: &Query<Entity, With<avian3d::prelude::Sensor>>,
    bodies: &Query<Entity, With<LocalPlayer>>,
    terrain: Option<&crate::terrain::FinishedHeightMap>,
    at: Vec3,
) -> Option<f32> {
    let filter = crate::player::ground_ray_filter(bodies.single().ok()?, sensors.iter());
    crate::player::deck_under(spatial?, &filter, terrain?, at)
}

/// Why a course's "Go to the start" is greyed when no start of it stands.
pub(crate) const NO_START_STANDS: &str = "No start of this course stands in the world.";

/// Why a course's "Go to the start" is greyed when no finish of it stands:
/// it cannot be run, so entering its start would begin nothing.
pub(crate) const NO_FINISH_STANDS: &str =
    "No finish of this course stands, so no run of it can begin.";

/// Why a hunt's "Start ... over" is greyed when nothing of it is found.
pub(crate) const NOTHING_FOUND_YET: &str = "Nothing of this hunt is found yet.";

impl AccountChip<'_, '_> {
    /// The world line both chips' menus open with: whose world this is,
    /// through the app's one naming ladder, and the world's own name under
    /// it - then Copy Landmark Link. Nothing when there is no world yet.
    /// Returns whether the link was copied, so the caller closes its menu.
    fn world_block(&self, ui: &mut egui::Ui, owns_room: bool) -> bool {
        let Some(room) = self.current_room.as_deref() else {
            return false;
        };
        ui.separator();
        if owns_room {
            ui.label("Current world: yours");
        } else {
            // #1276 f46. This said "Current world:" over a bare
            // `did:plc:x7q3k…` in monospace - protocol jargon at a visitor,
            // on the app's identity home.
            //
            // Through the app's ONE naming ladder, with the carried name
            // coming from `WorldNames` (#1276 f46 extended
            // `resolve_world_names` to ask about the room you are standing
            // in). The finding proposed `display_name_for_did` over
            // `BskyProfileCache`; that function was retired by #1231 f27, and
            // its cache is filled by peer-driven fetches only - so a world
            // whose owner is not standing in it would have produced a
            // truncated DID, which is the finding's own refuter's objection.
            // `travel_label` still falls back to exactly that when the lookup
            // has not landed or failed, which is honest: an elided DID that
            // says it is elided beats a raw one.
            let name = self.owner_label().unwrap_or_default();
            // The full DID stays one hover away - it is the string a bug
            // report needs and the only unambiguous identifier for the world.
            ui.label(format!("Current world: {name}"))
                .on_hover_text(&room.0);
        }
        // The world's own name (#1783) under whose it is: its owner's claim,
        // on a line of its own, so the line above keeps saying only what was
        // verified.
        if let Some(identity) = self
            .record
            .as_deref()
            .and_then(|record| record.0.identity.as_ref())
            .filter(|identity| !identity.name.is_empty())
        {
            ui.horizontal(|ui| {
                crate::ui::world_title::banner_picture(ui, Some(&identity.banner), 12.0);
                ui.label(format!("Called {}", identity.name));
            });
        }
        let player_tf = self.local_player.single().ok().copied();
        let copied =
            crate::ui::diagnostics::landmark_link_button(ui, &room.0, player_tf, &self.clipboard);
        // Painted, not hovered: no tooltip shows inside an open menu
        // (#1336), so the button's own disabled hover is read by nobody here.
        if player_tf.is_none() {
            menu_reason(ui, crate::ui::diagnostics::LANDMARK_LINK_WAITING);
        }
        copied
    }

    /// What a guest's sign-in remembers (#1971): the world in hand and the
    /// body's pose, read exactly as [`Self::world_block`]'s Copy Landmark
    /// Link reads it, so the spot the guest comes back to is the spot a link
    /// copied from the same place would name. `None` with no world yet: the
    /// sign-in then starts from the plain card.
    ///
    /// It carries the visit's best times too (#1994), read here at the press
    /// because the visit ends on the way to the card and takes them with it.
    fn guest_sign_in(&self) -> Option<crate::guest::GuestSignIn> {
        let room = self.current_room.as_deref()?;
        let player_tf = self.local_player.single().ok().copied();
        let mut sign_in = crate::guest::GuestSignIn::at(&room.0, player_tf.as_ref());
        if let Some(bests) = self.made.best_times.as_deref() {
            sign_in.best_times = bests.clone();
        }
        if let Some(journal) = self.made.journal.as_deref() {
            sign_in.journal = journal.clone();
        }
        Some(sign_in)
    }

    /// Whose world this is, through [`travel_label`](crate::network::presence::travel_label),
    /// or `None` with no world yet.
    fn owner_label(&self) -> Option<String> {
        let room = self.current_room.as_deref()?;
        // The names' answer is the bare handle; the bar and its menu write it
        // as everything else in the app does.
        let carried = self
            .world_names
            .get(&room.0)
            .map(|handle| format!("@{handle}"));
        Some(crate::network::presence::travel_label(
            &self.profile_cache,
            &room.0,
            carried.as_deref(),
        ))
    }

    /// The two halves of what a guest's bar opens with ([`place_label`]).
    fn place_label(&self) -> (String, Option<String>) {
        let carried = self
            .record
            .as_deref()
            .and_then(|record| record.0.identity.as_ref())
            .map(|identity| identity.name.as_str());
        let name = self
            .current_room
            .as_deref()
            .and_then(|room| crate::ui::world_title::given_name(carried, &room.0));
        place_label(name, self.owner_label().as_deref())
    }

    /// "Take a photo" (#1972), under Copy Landmark Link in both chips' menus
    /// (owner decision 14: a guest takes photos too). Refused while anything
    /// waits for an answer - a journey or a rebuild, a dialog, the gateway's
    /// list ([`crate::ui::photo::dialog_waiting`], the predicate that also
    /// ends framing when one comes up) - while a photo is in hand, and before
    /// the body has spawned ([`crate::ui::photo::entry_refusal`]); the reason
    /// painted, since no hover shows inside an open menu (#1336). Nothing
    /// without a world. Returns whether photo mode was started, so the caller
    /// closes its menu.
    fn photo_item(&self, ui: &mut egui::Ui, commands: &mut Commands) -> bool {
        if self.current_room.is_none() {
            return false;
        }
        let waiting = crate::ui::photo::dialog_waiting(self.dialogs.facts(
            self.traveling.as_deref(),
            self.guard.is_some(),
            self.expired.as_deref(),
            crate::ui::confirm::modal_is_open(ui.ctx()),
        ));
        let refusal = crate::ui::photo::entry_refusal(
            waiting,
            self.photo.is_some(),
            self.local_player.single().is_ok(),
        );
        let take = ui
            .add_enabled(
                refusal.is_none(),
                egui::Button::new(crate::ui::photo::TAKE_A_PHOTO),
            )
            .on_hover_text(crate::ui::photo::TAKE_A_PHOTO_HOVER)
            .on_disabled_hover_text(refusal.unwrap_or_default());
        if let Some(reason) = refusal {
            menu_reason(ui, reason);
        }
        if take.clicked() {
            commands.insert_resource(crate::ui::photo::PhotoMode::Framing);
            return true;
        }
        false
    }

    /// [`return_to_spawn_item`] for this chip's menu.
    fn unstuck_item(&mut self, ui: &mut egui::Ui) -> bool {
        return_to_spawn_item(
            ui,
            self.moves.terrain.is_some(),
            self.traveling.as_deref().map(|t| t.phase),
            &mut self.moves.request,
        )
    }

    /// "Courses and hunts" (#2013), under Return to spawn in both chips'
    /// menus, only in a world with a course, a hunt or a game (#2020): "Go
    /// to the start of `<course>`" for each course a zone of runs, which sets
    /// the body down just before its start facing through it (a run under
    /// way ends, as any move of the body ends it, and the games listening to
    /// the course start over); "Start `<hunt>` over" for each hunt standing,
    /// which forgets this visitor's finds in it - its best time stays; and
    /// "Start `<game>` over" for each of the world's games (#2020), which
    /// starts it over with the hunts and courses it listens to - and the hunt
    /// of its name, which then has no item of its own. Greyed with the reason
    /// painted, as no hover shows in a menu (#1336): while Return to spawn is
    /// refused (the ground still building, a journey), a course with no start
    /// or no finish standing (it cannot be run), a hunt with nothing found.
    /// Returns whether one was clicked, so the caller closes its menu; the
    /// requests are written only then.
    fn play_item(&mut self, ui: &mut egui::Ui) -> bool {
        let near = self.local_player.single().ok().map(|body| body.translation);
        // Only the zones no game hides are gone to (#2021), and a course
        // whose every start a game hides is not offered.
        let no_hidden = crate::play::rules::HiddenPieces::default();
        let hidden = self.moves.hidden.as_deref().unwrap_or(&no_hidden);
        let all: Vec<(&crate::play::PlayZone, Option<&str>)> = self
            .moves
            .zones
            .iter()
            .map(|(zone, _, marker)| (zone, marker.map(|m| m.generator_ref.as_str())))
            .collect();
        let zones: Vec<(&crate::play::PlayZone, bevy::math::Affine3A)> = self
            .moves
            .zones
            .iter()
            .filter(|(_, _, marker)| !marker.is_some_and(|m| hidden.contains(&m.generator_ref)))
            .map(|(zone, at, _)| (zone, at.affine()))
            .collect();
        let courses: std::collections::BTreeSet<&str> =
            all.iter().map(|(zone, _)| zone.course.as_str()).collect();
        let edge = self
            .moves
            .terrain
            .as_deref()
            .map(crate::terrain::FinishedHeightMap::walkable_half_extent);
        let starts: Vec<(String, Option<crate::play::start::StartSpot>, bool)> = courses
            .iter()
            .filter(|course| {
                crate::play::start::starts_hidden_by(course, all.iter().copied(), hidden).is_none()
            })
            .map(|course| {
                let spot =
                    crate::play::start::course_start(course, zones.iter().copied(), near, edge);
                let finish = crate::play::start::has_finish(course, zones.iter().copied());
                ((*course).to_owned(), spot, finish)
            })
            .collect();
        let hunts: Vec<(String, u32)> = self
            .moves
            .progress
            .as_deref()
            .map(|progress| {
                progress
                    .hunts
                    .iter()
                    .map(|hunt| (hunt.hunt.clone(), hunt.found))
                    .collect()
            })
            .unwrap_or_default();
        let games: Vec<String> = self
            .moves
            .games
            .as_deref()
            .map(|games| games.games().map(str::to_owned).collect())
            .unwrap_or_default();
        // A game's start-over starts the hunt of its name over too.
        let hunts: Vec<(String, u32)> = hunts
            .into_iter()
            .filter(|(hunt, _)| !games.contains(hunt))
            .collect();
        if starts.is_empty() && hunts.is_empty() && games.is_empty() {
            return false;
        }
        let blocked = crate::player::return_to_spawn_blocked(
            self.moves.terrain.is_some(),
            self.traveling.as_deref().map(|t| t.phase),
        );
        let request = &mut self.moves.request;
        let resets = &mut self.moves.resets;
        let (spatial, sensors, bodies) = (
            self.moves.spatial.as_ref(),
            &self.moves.sensors,
            &self.moves.bodies,
        );
        let terrain = self.moves.terrain.as_deref();
        let mut clicked = false;
        ui.menu_button("Courses and hunts", |ui| {
            ui.set_max_width(CHIP_MENU_MAX_WIDTH);
            for (course, spot, finish) in &starts {
                let refusal = blocked
                    .or(spot.is_none().then_some(NO_START_STANDS))
                    .or((!finish).then_some(NO_FINISH_STANDS));
                let go = ui
                    .add_enabled(
                        refusal.is_none(),
                        egui::Button::new(format!("Go to the start of {course}")),
                    )
                    .on_hover_text(
                        "Puts you just before this course's start, facing through it: go \
                         straight ahead to begin a run",
                    )
                    .on_disabled_hover_text(refusal.unwrap_or_default());
                if let Some(reason) = refusal {
                    menu_reason(ui, reason);
                }
                if go.clicked()
                    && let Some(spot) = spot
                {
                    request.request(crate::player::PlayerMove::GoToFacing {
                        at: spot.at,
                        facing: spot.facing,
                        deck: deck_at_click(spatial, sensors, bodies, terrain, spot.at),
                    });
                    if let Some(resets) = resets.as_deref_mut() {
                        resets.request_course_start(course.clone());
                    }
                    clicked = true;
                }
            }
            if !starts.is_empty() && !hunts.is_empty() {
                ui.separator();
            }
            for (hunt, found) in &hunts {
                let refusal = blocked.or((*found == 0).then_some(NOTHING_FOUND_YET));
                let again = ui
                    .add_enabled(
                        refusal.is_none(),
                        egui::Button::new(format!("Start {hunt} over")),
                    )
                    .on_hover_text(
                        "Forgets what you have found of this hunt: its pieces show again \
                         and its clock starts over. Your best time stays.",
                    )
                    .on_disabled_hover_text(refusal.unwrap_or_default());
                if let Some(reason) = refusal {
                    menu_reason(ui, reason);
                }
                if again.clicked()
                    && let Some(resets) = resets.as_deref_mut()
                {
                    resets.request(hunt.clone());
                    clicked = true;
                }
            }
            if (!starts.is_empty() || !hunts.is_empty()) && !games.is_empty() {
                ui.separator();
            }
            for game in &games {
                let again = ui
                    .add_enabled(
                        blocked.is_none(),
                        egui::Button::new(format!("Start {game} over")),
                    )
                    .on_hover_text(
                        "Starts this game of the world over, with the hunts and courses it \
                         listens to. Your best times stay.",
                    )
                    .on_disabled_hover_text(blocked.unwrap_or_default());
                if let Some(reason) = blocked {
                    menu_reason(ui, reason);
                }
                if again.clicked()
                    && let Some(resets) = resets.as_deref_mut()
                {
                    resets.request(game.clone());
                    clicked = true;
                }
            }
        });
        clicked
    }
}

/// The unstuck command (#1240 f159), in either chip's menu. Before this the
/// only recovery in the whole app was `respawn_if_fallen`, which fires 20 m
/// BELOW local ground - so geometry that traps you ABOVE the terrain (a
/// construct collider, a crevasse, a settlement wall, a pit a skiff cannot
/// climb out of) never satisfied it and the only exit was logging out.
/// Returns whether it was clicked. `request` is taken as the `ResMut` and
/// written through only on the click, so an open menu stamps nothing.
fn return_to_spawn_item(
    ui: &mut egui::Ui,
    has_terrain: bool,
    traveling: Option<crate::state::TravelPhase>,
    request: &mut ResMut<crate::player::PlayerMoveRequest>,
) -> bool {
    let stuck_blocked = crate::player::return_to_spawn_blocked(has_terrain, traveling);
    let unstuck = ui
        .add_enabled(
            stuck_blocked.is_none(),
            egui::Button::new("Return to spawn"),
        )
        .on_hover_text(
            "Puts you back on solid ground in this world - \
             for when you are wedged and cannot move",
        );
    let unstuck = match stuck_blocked {
        Some(reason) => unstuck.on_disabled_hover_text(reason),
        None => unstuck,
    };
    // Painted as well (#1968): inside the open menu the hover above is
    // shown to nobody (#1336).
    if let Some(reason) = stuck_blocked {
        menu_reason(ui, reason);
    }
    if unstuck.clicked() {
        request.request(crate::player::PlayerMove::ReturnToSpawn);
        return true;
    }
    false
}

/// A reason painted under a menu item, small and weak (#1968): the one way
/// to say anything inside an open menu, where egui shows no tooltip at all
/// (#1336).
fn menu_reason(ui: &mut egui::Ui, text: &str) {
    let weak = crate::ui::theme::current(ui.ctx()).text_weak;
    ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
}

/// What a guest's visit keeps and shows (#1968), under the guest chip
/// menu's heading. Narrowed to what is true: the theme, the interface size
/// and the Login screen section ARE kept on this device, as Settings tells a
/// guest, so "nothing you do here is saved" overclaimed. What is never saved
/// is what a guest builds or changes in the world they stand in.
const GUEST_CHIP_NOTE: &str =
    "Nothing you build or change in this world is saved, and nobody else sees you.";

/// The guest chip's hover (#1968): [`GUEST_CHIP_NOTE`]'s claim, then what
/// the menu holds.
const GUEST_CHIP_HOVER: &str = "You are a guest - nothing you build or change in this world is \
     saved, and nobody else sees you. This world's link, a photo, Return to spawn, Feedback, sign \
     in or leave.";

/// The widest either chip's menu grows (#1968), in points. A popup menu is
/// an auto-sized `egui::Area`, which offers its content the width it
/// measured on its last pass (the #1290 latch): on its
/// first pass a long painted reason - `LANDMARK_LINK_WAITING` is about 95
/// characters - lays out unwrapped, and the menu latches that width. A
/// constant, never a measurement: wide enough for the widest ordinary item
/// (the sign-in item, an `@handle` at the chip's bound, a DID) on one line,
/// so the reasons wrap under them instead.
const CHIP_MENU_MAX_WIDTH: f32 = 260.0;

/// What the guest chip's sign-in item does (#1971): it ends the visit the
/// way Leave does, and the sign-in screen it opens brings the guest back to
/// where they stand. Painted under the item, since a menu shows no hover
/// (#1336).
const GUEST_SIGN_IN_NOTE: &str =
    "Opens the sign-in screen - signing in brings you back to this spot.";

/// The guest's menu (#1968), under the world's name at the bar's left end
/// ([`place_label`], #2078): the world line and its link, Take a photo
/// (#1972), Return to spawn, the Catalogue to look through, Feedback, the way
/// to sign in and come back here, and Leave. Both of
/// the last two end
/// the visit through the unsaved-edits guard, as Log out does; a guest has
/// nothing to save, so the guard passes straight through.
fn guest_chip(
    ui: &mut egui::Ui,
    chip: &mut AccountChip,
    panels: &mut UiPanels,
    panels_dirty: &mut bool,
    commands: &mut Commands,
) {
    let (name, whose) = chip.place_label();
    let mut label = egui::text::LayoutJob::default();
    let style = ui.style().clone();
    let weak = crate::ui::theme::current(ui.ctx()).text_weak;
    egui::RichText::new(name).strong().append_to(
        &mut label,
        &style,
        egui::TextStyle::Button.into(),
        egui::Align::Center,
    );
    if let Some(whose) = whose {
        egui::RichText::new(format!("  {whose}"))
            .color(weak)
            .append_to(
                &mut label,
                &style,
                egui::TextStyle::Button.into(),
                egui::Align::Center,
            );
    }
    ui.menu_button(label, |ui| {
        ui.set_max_width(CHIP_MENU_MAX_WIDTH);
        ui.label(egui::RichText::new("Visiting as a guest").strong());
        menu_reason(ui, GUEST_CHIP_NOTE);
        if chip.world_block(ui, false) {
            ui.close();
        }
        if chip.photo_item(ui, commands) {
            ui.close();
        }
        if journal_item(ui, panels) {
            *panels_dirty = true;
            ui.close();
        }
        ui.separator();
        if chip.unstuck_item(ui) {
            ui.close();
        }
        if chip.play_item(ui) {
            ui.close();
        }
        // On an account's bar it is a toggle; a guest can look, not keep.
        if ui.button("Look through the Catalogue").clicked() {
            *panels_dirty |= !panels.catalogue;
            panels.catalogue = true;
            ui.close();
        }
        ui.separator();
        if crate::ui::affordances::external_link_button(
            ui,
            "Feedback",
            crate::config::ui::FEEDBACK_URL,
            "Report a bug, ask for a feature, or vote on \
             what other people have asked for",
        )
        .clicked()
        {
            ui.close();
        }
        ui.separator();
        if ui.button("Sign in to build, chat and be seen").clicked() {
            // #1971: remember the world and the spot - the pose Copy
            // Landmark Link writes - then end the visit along Leave's path,
            // so the teardown at the end of the visit runs as for Leave. The
            // sign-in screen reads the remembered spot and the sign-in
            // carries it to the arrival. On the web the tab keeps it too, so
            // a Cancel on the consent page or a reload comes back to it
            // (#1979).
            leave_to_sign_in(chip.guest_sign_in(), commands);
            ui.close();
        }
        menu_reason(ui, GUEST_SIGN_IN_NOTE);
        if ui.button("Leave").clicked() {
            commands.insert_resource(UnsavedGuard::new(GuardedAction::Logout));
            ui.close();
        }
    })
    .response
    .on_hover_text(GUEST_CHIP_HOVER);
}

/// Both chips' way to the travel journal (#2175). Returns whether it was
/// opened.
fn journal_item(ui: &mut egui::Ui, panels: &mut UiPanels) -> bool {
    let open = ui
        .button("Journal  [J]")
        .on_hover_text("What you found, met and won, world by world")
        .clicked();
    panels.journal |= open;
    open
}

/// End the visit as Leave does and open the sign-in screen on `sign_in`: the
/// spot to come back to, or the land of one's own to go to (#1971, #2078).
fn leave_to_sign_in(sign_in: Option<crate::guest::GuestSignIn>, commands: &mut Commands) {
    if let Some(sign_in) = sign_in {
        crate::guest::store_sign_in_spot(&sign_in);
        commands.insert_resource::<crate::guest::GuestSignIn>(sign_in);
    }
    commands.insert_resource(UnsavedGuard::new(GuardedAction::Logout));
}

/// The Sound toggle (#2078): a switch that says what is, on every bar.
fn sound_toggle(ui: &mut egui::Ui, audio_muted: &mut ResMut<crate::audio_mute::AudioMuted>) {
    // A word and not a bare emoji (#1260 f240): a tooltip opens for a pointer
    // and never for keyboard focus.
    //
    // Guarded-dirty (#879): `&mut audio_muted.0` through the `ResMut` would
    // mark the resource changed every frame.
    let mut on = !audio_muted.0;
    let label = if on {
        format!("🔊 {SOUND_ON}")
    } else {
        format!("🔇 {SOUND_OFF}")
    };
    let toggle = ui.toggle_value(&mut on, label);
    let hint = if on {
        "You hear the world, other people and effects. Press to turn it off."
    } else {
        "It is silent. Press to hear the world."
    };
    if crate::ui::affordances::hint(toggle, hint).changed() {
        audio_muted.0 = !on;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn toolbar_ui(
    mut contexts: EguiContexts,
    mut panels: ResMut<UiPanels>,
    mut audio_muted: ResMut<crate::audio_mute::AudioMuted>,
    invariants: Res<InvariantRegistry>,
    mut chat: ResMut<ChatHistory>,
    peers: Query<&RemotePeer>,
    mut diag_tab: ResMut<crate::ui::diagnostics::DiagTab>,
    mut commands: Commands,
    mut panel_free: ResMut<crate::ui::layout::PanelFreeRect>,
    // #1213: the client's own answer to "am I connected?". Before this the
    // toolbar's "People (1)" was the closest thing to a connection surface,
    // and it said the same thing during an outage as in an empty room.
    link: Res<crate::network::LinkState>,
    mut chip: AccountChip,
    // Native-only: the wireframe plugin (and the resource it inserts) is
    // skipped on WASM, where neither WebGL2 nor a browser's WebGPU has
    // `POLYGON_MODE_LINE`.
    #[cfg(not(target_arch = "wasm32"))] mut wireframe: ResMut<
        bevy::pbr::wireframe::WireframeConfig,
    >,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let owns_room = owns_current_room(chip.session.as_deref(), chip.current_room.as_deref());

    // Guarded-dirty (#879): `&mut panels.x` through the `ResMut` marks
    // UiPanels changed EVERY frame the toolbar draws - which re-armed
    // the prefs save debounce forever, so preferences only ever hit disk
    // at logout (the first frame the toolbar stops drawing). Borrow
    // bypassed and tick `set_changed` only on a real toggle, the same
    // idiom as the Settings window.
    let p = panels.bypass_change_detection();
    let mut panels_dirty = false;

    // An open Chat window means every message is on screen, so the badge
    // resets here every frame it is open. This is the WHOLE of the "was
    // it seen" rule since #1297: `network::inbound` counts every arrival
    // and knows nothing about windows, because deciding what the viewer
    // has looked at is this layer's job and it was already doing it here.
    // Guarded write so the resource isn't marked changed every frame the
    // window sits open.
    if p.chat && chat.unread != 0 {
        chat.unread = 0;
    }
    let chat_label = if chat.unread > 0 {
        format!("Chat ({})", badge_count(chat.unread))
    } else {
        "Chat".to_owned()
    };
    let guest = chip.guest.is_some();
    let people = people_label(peers.iter().count(), chip.session.is_some());

    // egui 0.35 shows panels into a `Ui`, not a `Context`: a top-level
    // panel draws into a screen-sized background layer (bevy_egui 0.41's
    // side_panel example). What the panel leaves of that layer is the rect
    // every window constrains to, published below as `PanelFreeRect`.
    let mut viewport_ui = egui::Ui::new(
        ctx.clone(),
        "overlands-viewport".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    egui::Panel::top("overlands-toolbar").show(&mut viewport_ui, |ui| {
        ui.horizontal(|ui| {
            // #1261 f235: the bar is one non-wrapping row. At 1280x720 it
            // fits; at a 1024-CSS-px browser window, at 125% OS scaling, or
            // after two presses of the #1259 f239 zoom, the tail of the
            // right-to-left group ran leftward past its own rect and
            // overpainted the toggles there. So what folds goes into a `…`
            // menu when there is no room for it.
            //
            // The room is MEASURED, not thresholded: the real labels at the
            // live font and zoom, so the bar folds when it actually runs out
            // of room rather than at a pixel count somebody guessed once.
            let own_land = |ui: &egui::Ui| button_width(ui, GET_OWN_LAND);
            let room = ui.available_width();
            let account_chip = chip
                .session
                .as_deref()
                .map(|sess| account_chip_label(&sess.handle))
                .unwrap_or_default();
            let gives_way = if guest {
                let (name, whose) = chip.place_label();
                let place = button_width(ui, &format!("{name}  {}", whose.unwrap_or_default()));
                let all = place + own_land(ui) + folding_width(ui, true, Folds::First);
                (all > room).then_some(Folds::First)
            } else {
                giving_way(ui, &account_chip, room)
            };
            let stays = |row: &&BarRow| gives_way.is_none_or(|last| row.folds > last);
            // One way to draw each thing, wherever it stands: on the bar or
            // in the `…` menu, a guest's or an account's.
            let mut draw = |ui: &mut egui::Ui, item: BarItem| match item {
                BarItem::Wordmark => {
                    // Wordmark (#860): the product's name at the bar's left edge.
                    // Non-interactive, accent-coloured, fixed width - the brand
                    // anchor for every session, and the same product identity the
                    // wasm splash and OAuth return pages carry.
                    let accent = crate::ui::theme::current(ui.ctx()).accent;
                    ui.add_sized(
                        egui::vec2(WORDMARK_WIDTH, ui.spacing().interact_size.y),
                        egui::Label::new(
                            egui::RichText::new("SYMBIOS OVERLANDS")
                                .strong()
                                .color(accent),
                        )
                        .selectable(false),
                    );
                    ui.separator();
                }
                BarItem::Place => {
                    guest_chip(ui, &mut chip, p, &mut panels_dirty, &mut commands);
                }
                BarItem::Places => {
                    let here = chip.current_room.as_deref().map(|room| room.0.clone());
                    let greyed = crate::ui::travel::home_travel_blocked(
                        false,
                        chip.traveling.as_deref().map(|t| t.phase),
                        chip.guard.is_some(),
                    );
                    ui.menu_button("Places", |ui| {
                        if let Some((did, name)) = chip.places.menu(ui, here.as_deref(), greyed) {
                            commands.insert_resource(UnsavedGuard::new(
                                GuardedAction::PortalTravel {
                                    via: crate::ui::unsaved_guard::TravelVia::Menu,
                                    target_did: did.to_owned(),
                                    target_label: Some(name.to_owned()),
                                    target_pos: None,
                                },
                            ));
                            ui.close();
                        }
                    })
                    .response
                    .on_hover_text("Places - other worlds to visit");
                }
                BarItem::OwnLand => {
                    let th = crate::ui::theme::current(ui.ctx());
                    let get = ui.add(
                        egui::Button::new(
                            egui::RichText::new(GET_OWN_LAND)
                                .strong()
                                .color(th.accent_fill_text),
                        )
                        .fill(th.accent_fill),
                    );
                    if crate::ui::affordances::hint(
                        get,
                        "Sign in with a free Bluesky account and build a land of your own. \
                         You can come back here any time.",
                    )
                    .clicked()
                    {
                        let sign_in =
                            chip.guest_sign_in()
                                .map(|sign_in| crate::guest::GuestSignIn {
                                    own_land: true,
                                    ..sign_in
                                });
                        leave_to_sign_in(sign_in, &mut commands);
                    }
                }
                BarItem::Chat => {
                    panels_dirty |= toggle_with_badge(
                        ui,
                        &mut p.chat,
                        chat_label.clone(),
                        CHAT_TOGGLE_WIDTH,
                        "Chat - talk with everyone in this world (Enter)",
                    );
                }
                BarItem::People => {
                    panels_dirty |= toggle_with_badge(
                        ui,
                        &mut p.people,
                        people.clone(),
                        PEOPLE_TOGGLE_WIDTH,
                        "People - who's here; drag an item onto a row to gift it",
                    );
                }
                BarItem::Avatar => {
                    panels_dirty |= ui
                        .toggle_value(&mut p.avatar, "Avatar")
                        .on_hover_text("Avatar - edit your look and vehicle")
                        .changed();
                }
                BarItem::Inventory => {
                    panels_dirty |= ui
                        .toggle_value(&mut p.inventory, "Inventory")
                        .on_hover_text("Inventory - the items you own")
                        .changed();
                }
                BarItem::Catalogue => {
                    panels_dirty |= ui
                        .toggle_value(&mut p.catalogue, "Catalogue")
                        .on_hover_text("Catalogue - browse placeable items")
                        .changed();
                }
                BarItem::WorldEditor if owns_room => {
                    panels_dirty |= ui
                        .toggle_value(&mut p.world_editor, "World Editor")
                        .on_hover_text("World Editor - reshape this world (you own it)")
                        .changed();
                }
                BarItem::WorldEditor => {
                    // Rendered disabled instead of hidden (#851): the silent
                    // pop-in taught nobody why the button exists - now
                    // somebody away from home learns the ownership rule.
                    refused_toggle(
                        ui,
                        "World Editor",
                        "Only this world's owner can edit it. Your own world is \
                         editable when you're home.",
                    );
                }
                BarItem::Sound => sound_toggle(ui, &mut audio_muted),
                BarItem::Controls => {
                    panels_dirty |= ui
                        .toggle_value(&mut p.controls, "Controls")
                        .on_hover_text("Controls - every key, for walking and looking (?)")
                        .changed();
                }
                BarItem::Settings => {
                    panels_dirty |= ui
                        .toggle_value(&mut p.settings, "Settings")
                        .on_hover_text("Settings - theme & client preferences")
                        .changed();
                }
                BarItem::SettingsWheel => {
                    let wheel = ui.toggle_value(&mut p.settings, SETTINGS_WHEEL);
                    // The wheel is a picture: a screen reader is told its name.
                    let (enabled, selected) = (ui.is_enabled(), p.settings);
                    wheel.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            enabled,
                            selected,
                            "Settings",
                        )
                    });
                    panels_dirty |= crate::ui::affordances::hint(wheel, "Settings").changed();
                }
                BarItem::Diagnostics => {
                    panels_dirty |= ui
                        .toggle_value(&mut p.diagnostics, "Diagnostics")
                        .on_hover_text("Diagnostics - session health, metrics, and logs")
                        .changed();
                }
                BarItem::Anomalies => {
                    // Worst-active anomaly dot (D-6): a severity-coloured ●
                    // beside the Diagnostics toggle whenever an invariant is
                    // violated, so a broken session is visible even with the
                    // panel closed. The slot is reserved even while healthy so
                    // the dot's appearance doesn't shift the Controls button;
                    // clicking it opens Diagnostics on the worst tab (#835).
                    //
                    // The slot senses a CLICK only while there is something to
                    // click (#1260 f248). It used to sense one unconditionally,
                    // and `Sense::click()` is `interactive()`, which is what
                    // makes a rect Tab-reachable - so on a healthy session,
                    // the common case, keyboard focus landed on a 14-point gap
                    // that painted nothing, said nothing and did nothing on
                    // Enter. `Sense::hover()` is not interactive, so the
                    // reservation stays and the tab stop goes.
                    // ALARM_FLOOR, not "anything active" (#1271 f184): the
                    // dot is the app's only always-visible health signal, and
                    // it used to fire for the two Info-severity rules too.
                    let worst = invariants.worst_active(crate::diagnostics::anomaly::ALARM_FLOOR);
                    let slot = egui::vec2(ANOMALY_DOT_WIDTH, ui.spacing().interact_size.y);
                    let (dot_rect, dot_resp) =
                        ui.allocate_exact_size(slot, anomaly_slot_sense(worst.is_some()));
                    if let Some(worst) = worst {
                        // Painted circle, not a "●" glyph - U+25CF is
                        // tofu in the proportional family (#861).
                        let colour = crate::ui::diagnostics::severity_color(ui, worst);
                        let n = invariants
                            .active_count_at_least(crate::diagnostics::anomaly::ALARM_FLOOR);
                        ui.painter().circle_filled(
                            dot_rect.left_center() + egui::vec2(6.0, 0.0),
                            4.5,
                            colour,
                        );
                        // The COUNT beside the dot, not only in the hover
                        // (#1260 f240): a painted circle carries no text in
                        // any input mode, and the tooltip that explained it
                        // opens for a pointer and never for keyboard focus.
                        // Drawn inside the reserved slot, so nothing shifts.
                        ui.painter().text(
                            dot_rect.left_center() + egui::vec2(14.0, 0.0),
                            egui::Align2::LEFT_CENTER,
                            badge_count(n),
                            egui::TextStyle::Body.resolve(ui.style()),
                            colour,
                        );
                        let dot_resp = crate::ui::affordances::hint(
                            dot_resp.on_hover_cursor(egui::CursorIcon::PointingHand),
                            &anomaly_dot_hover(
                                invariants.worst_active_description(
                                    crate::diagnostics::anomaly::ALARM_FLOOR,
                                ),
                                n,
                            ),
                        );
                        if dot_resp.clicked() {
                            panels_dirty |= !p.diagnostics;
                            p.diagnostics = true;
                            *diag_tab = crate::ui::diagnostics::tab_for_subsystem(
                                invariants.worst_active_subsystem(
                                    crate::diagnostics::anomaly::ALARM_FLOOR,
                                ),
                            );
                        }
                    }
                }
                BarItem::Wireframe => {
                    // Wireframe mode is a GLOBAL render mode entered from one
                    // row of one window - Settings since #1956, one tab of the
                    // Diagnostics panel before - and nothing outside that
                    // checkbox reflected it (#1274 f191): a user who ticked it
                    // to see what it did was left with a world drawn in wire
                    // and no way back except remembering where the checkbox
                    // was. Shown only while it is on, and
                    // never folded into the `…` menu, for the same reason the
                    // anomaly dot is not: a mode you cannot see the cause of
                    // must not be able to hide.
                    #[cfg(not(target_arch = "wasm32"))]
                    if wireframe.global {
                        let th = crate::ui::theme::current(ui.ctx());
                        let clear = crate::ui::affordances::hint(
                            ui.button(egui::RichText::new("Wireframe").color(th.status.warn)),
                            "Wireframe mode is on - every surface is drawn as wire. \
                             Click to turn it off.",
                        );
                        if clear.clicked() {
                            wireframe.global = false;
                        }
                    }
                }
                // The far-right corner: dot AND word - the state has to
                // survive a greyscale viewer - in a reserved-width slot so
                // "Connecting…" cannot shove the row about (#1213). Not on a
                // guest's bar (#1968): a guest opens no connection by design.
                BarItem::Link => link_chip(ui, link.phase()),
                BarItem::Save => {
                    // The anomaly's slot and the `…` menu come after it.
                    let beside = ANOMALY_DOT_WIDTH
                        + 2.0 * ui.spacing().item_spacing.x
                        + button_width(ui, MORE);
                    crate::ui::drafts::save_button(ui, &mut commands, beside);
                }
                BarItem::Account => {
                    // Account chip - next in the right-to-left layout. The only
                    // 2-click route to logout and location sharing (#835);
                    // Diagnostics keeps its duplicates.
                    // Owned copies of who is signed in: the menu below borrows the
                    // chip whole for its world block (#1968), so it cannot also
                    // hold a borrow of the session inside it.
                    if let Some((handle, did)) = chip
                        .session
                        .as_deref()
                        .map(|sess| (sess.handle.clone(), sess.did.clone()))
                    {
                        ui.menu_button(account_chip_label(&handle), |ui| {
                            // Bounded like the guest chip's (#1968): a painted
                            // reason must wrap, not latch the menu wide.
                            ui.set_max_width(CHIP_MENU_MAX_WIDTH);
                            ui.horizontal(|ui| {
                                crate::ui::avatar::draw_avatar_icon(
                                    ui,
                                    Some(did.as_str()),
                                    Some(handle.as_str()),
                                    &chip.profile_cache,
                                    crate::ui::chat::AVATAR_ICON_PX,
                                );
                                ui.monospace(format!("@{handle}"));
                            });
                            ui.monospace(
                                egui::RichText::new(&did)
                                    .small()
                                    .color(crate::ui::theme::current(ui.ctx()).text_weak),
                            );
                            if chip.world_block(ui, owns_room) {
                                ui.close();
                            }
                            if chip.photo_item(ui, &mut commands) {
                                ui.close();
                            }
                            if journal_item(ui, p) {
                                panels_dirty = true;
                                ui.close();
                            }
                            ui.separator();
                            if chip.unstuck_item(ui) {
                                ui.close();
                            }
                            if chip.play_item(ui) {
                                ui.close();
                            }
                            // The route home (#1232 f251). Until this existed
                            // the only one was the gateway picker's home row,
                            // inside a window that opens solely while standing
                            // in the host's gate - and a landmark link can put
                            // the arrival anywhere, with nothing pointing at
                            // the gate. The remaining exit was Log out, which
                            // is the action the app guards as destructive.
                            //
                            // Same guard flow, same `target_pos: None`, as the
                            // gateway home row and the People *Visit* button.
                            let home_blocked = crate::ui::travel::home_travel_blocked(
                                owns_room,
                                chip.traveling.as_deref().map(|t| t.phase),
                                chip.guard.is_some(),
                            );
                            let go_home = ui
                                .add_enabled(
                                    home_blocked.is_none(),
                                    egui::Button::new("Travel to my world"),
                                )
                                .on_hover_text("Go back to your own world");
                            let go_home = match home_blocked {
                                Some(reason) => go_home.on_disabled_hover_text(reason),
                                None => go_home,
                            };
                            if go_home.clicked() {
                                commands.insert_resource(UnsavedGuard::new(
                                    GuardedAction::PortalTravel {
                                        via: crate::ui::unsaved_guard::TravelVia::Menu,
                                        target_did: did.clone(),
                                        target_label: Some(format!("@{handle}")),
                                        target_pos: None,
                                    },
                                ));
                                ui.close();
                            }
                            // Above Log out deliberately: with the session
                            // expired, logging out is the door that discards
                            // the work and this is the one that keeps it.
                            if let Some(expired) = chip.expired.as_deref_mut()
                                && ui
                                    .button("Sign in again")
                                    .on_hover_text(
                                        "Your session has expired - sign in again to \
                                         save. Your unsaved edits stay as they are.",
                                    )
                                    .clicked()
                            {
                                expired.dismissed = false;
                                ui.close();
                            }
                            // Feedback (#1291), the owner's chosen in-game
                            // home. The account menu is where the app's
                            // user-level actions already live - it is two
                            // clicks from anywhere, and the alternative
                            // (Diagnostics' Session tab, beside "Copy session
                            // details") is a panel most people never open.
                            //
                            // Separated from Log out below, and NOT beside it:
                            // both leave what you are doing, and only one of
                            // them is recoverable.
                            ui.separator();
                            if crate::ui::affordances::external_link_button(
                                ui,
                                "Feedback",
                                crate::config::ui::FEEDBACK_URL,
                                "Report a bug, ask for a feature, or vote on \
                                 what other people have asked for",
                            )
                            .clicked()
                            {
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Log out").clicked() {
                                // Route through the unsaved-edits guard instead
                                // of flipping the state directly: it transitions
                                // immediately when nothing is dirty, and offers
                                // Publish / Discard / Cancel otherwise.
                                commands.insert_resource(UnsavedGuard::new(GuardedAction::Logout));
                                ui.close();
                            }
                        })
                        .response
                        .on_hover_text(format!(
                            "@{} - identity, share your spot, take a photo, send feedback, log out",
                            handle
                        ));
                    }
                }
            };
            for row in bar_rows(guest, Side::Left).filter(stays) {
                draw(ui, row.item);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for row in bar_rows(guest, Side::Right).filter(stays) {
                    draw(ui, row.item);
                }
                if gives_way.is_some() {
                    // Folded rather than clipped: the theme picker a
                    // low-vision user needs has exactly one route (Settings),
                    // so losing it off the edge would lose it for good.
                    ui.menu_button(MORE, |ui| {
                        let right: Vec<&BarRow> = bar_rows(guest, Side::Right).collect();
                        // As they would have read on the bar, left to right.
                        for row in bar_rows(guest, Side::Left).chain(right.into_iter().rev()) {
                            // A list has room for the word.
                            let item = match row.item {
                                BarItem::SettingsWheel => BarItem::Settings,
                                item => item,
                            };
                            if !stays(&row) && row.folds != Folds::Goes {
                                draw(ui, item);
                            }
                        }
                    })
                    .response
                    .on_hover_text("More");
                }
            });
        });
    });
    panel_free.0 = Some(viewport_ui.available_rect_before_wrap());

    if panels_dirty {
        panels.set_changed();
    }
}

/// The connection chip: a state dot and the phase's own word, in a
/// reserved-width slot (#1213).
///
/// The app had no connection surface at all before this - a dead socket
/// looked exactly like an empty world, which is the same thing a product
/// with no users looks like. The dot is a painted circle rather than a "●"
/// glyph for the reason the anomaly dot gives (U+25CF is tofu in the
/// proportional family, #861), and the word is always drawn beside it so
/// the state is never carried by hue alone.
fn link_chip(ui: &mut egui::Ui, phase: crate::network::LinkPhase) {
    let th = crate::ui::theme::current(ui.ctx());
    let (colour, text_colour) = match phase {
        crate::network::LinkPhase::Connected => (th.status.ok, th.text_weak),
        crate::network::LinkPhase::Connecting => (th.status.warn, th.status.warn),
        crate::network::LinkPhase::Down => (th.status.error, th.status.error),
    };
    let slot = egui::vec2(LINK_CHIP_WIDTH, ui.spacing().interact_size.y);
    let (rect, response) = ui.allocate_exact_size(slot, egui::Sense::hover());
    let painter = ui.painter();
    // Right-to-left layout: the slot's own contents read left-to-right, so
    // the dot sits at the slot's left edge and the label follows it.
    let dot_x = rect.left() + 7.0;
    painter.circle_filled(egui::pos2(dot_x, rect.center().y), 4.5, colour);
    painter.text(
        egui::pos2(dot_x + 8.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        phase.chip_label(),
        egui::TextStyle::Body.resolve(ui.style()),
        text_colour,
    );
    response.on_hover_text(phase.sentence());
}

/// The chassis the local player is currently piloting, resolved from the
/// preset marker on the [`LocalPlayer`] entity. Drives which movement key rows
/// the Controls cheat-sheet shows (#803).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PilotedChassis {
    OnFoot,
    Boat,
    Skiff,
    Airship,
    Airplane,
    /// A spawned body carrying NO preset marker (#1241 f161): the record
    /// names a locomotion preset this build does not model, so
    /// `build_preset_components` inserted a bare collider and nothing
    /// else, and not one drive system runs. The sheet used to fall back to
    /// `OnFoot` here and cheerfully list the walk keys for an avatar that
    /// could not move at all.
    Unrecognised,
}

impl PilotedChassis {
    /// Player-facing name for the sheet's "Piloting:" heading (#834) -
    /// the rows already swap live with the chassis (#803), but without
    /// this the window never said WHICH chassis they describe.
    ///
    /// **Read from the preset's own `DISPLAY_LABEL`, not spelled again
    /// here** (#1266 f167). This sheet's footer sends the reader one click
    /// away to the Locomotion picker; the two lists used to agree on
    /// Airplane and nothing else, so choosing "Car" and opening Controls
    /// said you were piloting a "Skiff" - a vehicle the picker does not
    /// offer. There is no way for a user to resolve a rename they can see
    /// both halves of, so the string exists once.
    ///
    /// `Unrecognised` has no preset by definition, so its words are its
    /// own.
    fn label(self) -> &'static str {
        use crate::pds::avatar::locomotion::{
            AirplaneParams, CarParams, HelicopterParams, HoverBoatParams, HumanoidParams,
            LocomotionPreset,
        };
        match self {
            Self::OnFoot => HumanoidParams::DISPLAY_LABEL,
            Self::Boat => HoverBoatParams::DISPLAY_LABEL,
            Self::Skiff => CarParams::DISPLAY_LABEL,
            Self::Airship => HelicopterParams::DISPLAY_LABEL,
            Self::Airplane => AirplaneParams::DISPLAY_LABEL,
            Self::Unrecognised => "Unknown vehicle",
        }
    }
}

/// One key-binding row in the Controls cheat-sheet: the key glyphs and what
/// they do on the current chassis.
struct ControlRow {
    keys: &'static str,
    action: &'static str,
}

// Per-chassis movement rows. These mirror the live key handlers in
// `player/{humanoid,hover_boat,car,helicopter,airplane}.rs`, so the sheet can
// never drift from the actual controls again (#803) - change both together.
//
// It drifted anyway, because nothing tested it: the #803 guards pinned
// GLOBAL_ROWS and EDITOR_ROWS only. `on_foot_rows_mirror_the_humanoid_
// handler` closes that (#1235 f40/f41) - Shift became the run key with
// #1193 and the sheet went on calling it "swim down", while Space
// advertised a "climb" the humanoid controller has never implemented - and
// `skiff_rows_mirror_the_car_handler` does it for the car, whose air model
// (#1524) gave W/S/A/D a second meaning and Q/E a first.
const ON_FOOT_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "W A S D  or  Arrows",
        // #1746: in first person the body faces where the eyes look.
        action: "walk (first person: A / D sidestep, S backs up)",
    },
    ControlRow {
        // #1193: the record's `walk_speed` IS the run, and unshifted
        // movement walks at the body's own derived pace.
        keys: "Shift",
        action: "run (on land)",
    },
    ControlRow {
        keys: "Space",
        action: "jump · swim up",
    },
    ControlRow {
        // Mirrors `ui::seat_prompt::SIT_KEY` (#2160).
        keys: "E",
        action: "by a bench, a chair or a bed: sit or lie down (walk off to get up)",
    },
    ControlRow {
        // Mirrors `ui::deed_prompt` (#2173).
        keys: "E",
        action: "by people or animals: wave, stroke, throw grain (the chip says which)",
    },
    ControlRow {
        // Ctrl is not bound on wasm (#839): W+Ctrl is the browser's
        // close-tab chord. Mirrors `player::humanoid`'s swim keys.
        keys: if cfg!(target_arch = "wasm32") {
            "Shift / C"
        } else {
            "Shift / Ctrl / C"
        },
        action: "swim down (in water - Shift stops meaning run)",
    },
];
/// A winged body's rows (#1861), under the on-foot ones when its record
/// flies. Mirrors `player::flight`'s keys - change both together.
const WING_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "Space",
        action: "take off · in the air: flap (hold to keep beating)",
    },
    ControlRow {
        keys: "W / S",
        action: "in the air: nose down / up",
    },
    ControlRow {
        keys: "A / D",
        action: "in the air: bank left / right to turn",
    },
    ControlRow {
        keys: "Shift",
        action: "in the air: fold the wings and dive",
    },
];
/// The rows of an insect that flies (#2151), in place of [`WING_ROWS`]. Mirrors
/// `player::flight::hover`'s keys - change both together.
const HOVER_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "Space",
        action: "take off · in the air: climb",
    },
    ControlRow {
        keys: "W / S",
        action: "in the air: fly forward / backward (no key: it stays where it is)",
    },
    ControlRow {
        keys: "A / D",
        action: "in the air: turn left / right",
    },
    ControlRow {
        keys: "Shift",
        action: "in the air: sink, and land",
    },
];
const BOAT_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "W / S  or  ⬆ / ⬇",
        action: "drive forward / reverse",
    },
    ControlRow {
        keys: "A / D  or  ⬅ / ➡",
        action: "steer",
    },
    ControlRow {
        keys: "Space",
        action: "hop up",
    },
];
// The air rows mirror `player::car`'s air model (#1524): W/S/A/D count in
// the air only when pressed there - held from the ground they drive and
// steer - and Q/E whenever held, and with no key on pitch or roll the car
// levels that axis itself. Each row says what its keys do in their order
// ("W / S" - "throttle / reverse"), and `skiff_rows_mirror_the_car_handler`
// reads them back against the car's own key table, `player::car::CAR_KEYS`
// (#1533).
const SKIFF_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "W / S  or  ⬆ / ⬇",
        action: "throttle / reverse · pressed in the air: pitch nose down / up",
    },
    ControlRow {
        keys: "A / D  or  ⬅ / ➡",
        action: "steer left / right · pressed in the air: yaw left / right",
    },
    ControlRow {
        keys: "Q / E",
        action: "roll left / right in the air",
    },
    ControlRow {
        keys: "Space",
        action: "handbrake",
    },
    ControlRow {
        keys: "no key",
        action: "in the air the car levels its pitch and roll",
    },
];
// Landed, a rotorcraft rests on its weight and only Space and the turn keys
// act (#1612).
const AIRSHIP_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "W / S  or  ⬆ / ⬇",
        action: "fly forward / back",
    },
    ControlRow {
        keys: "A / D  or  ⬅ / ➡",
        action: "yaw (turn), on the ground too",
    },
    ControlRow {
        keys: "Q / E",
        action: "strafe left / right",
    },
    ControlRow {
        keys: "Space",
        action: "climb; on the ground, take off",
    },
    ControlRow {
        keys: "Shift",
        action: "descend; touch down to land",
    },
];
// The one "row" for a preset this build cannot drive (#1241 f161). Not a
// key binding: it is the sentence that replaces the key bindings, and it
// points at the ONE surface that can fix it - which used to be reachable
// only by a warn-coloured paragraph two clicks into Avatar › Locomotion,
// which nobody has a reason to open.
const UNRECOGNISED_ROWS: &[ControlRow] = &[ControlRow {
    keys: "-",
    action: "this build can't drive your preset · pick one in Avatar › Locomotion",
}];
// The flight model of #1615: the throttle holds, a held bank is a turn,
// and let go she levels her wings and her path.
const AIRPLANE_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "W / S  or  ⬆ / ⬇",
        action: "nose down / up; let go, she flies level",
    },
    ControlRow {
        // `player::airplane` (#1529): A takes the left wing down.
        keys: "A / D  or  ⬅ / ➡",
        action: "bank left / right, held to turn; on the ground, steer",
    },
    ControlRow {
        keys: "Q / E",
        action: "rudder; on the ground, steer",
    },
    ControlRow {
        keys: "Space / Shift",
        action: "throttle up / down - it holds; closed, Shift brakes",
    },
];

// World-editing gesture rows (#851), shown to the room's owner. These
// mirror the live handlers - same #803 contract as the movement rows,
// change both together:
// * right-click menu → `editor_gizmo::context_menu::detect_scene_right_click`
//   (click-vs-drag discrimination: a right-DRAG still orbits the camera)
// * left-click pick  → the editor's scene picker (active while an editor
//   window is open)
// * Shift-copy-drag  → `editor_gizmo::drag` (Shift at drag-start clones)
// * Esc              → drag abort + selection clear (`ui::shortcuts`)
// Right-click rows every visitor can perform (#1235 f149). The scene
// menu's avatar entries are explicitly NOT owner-gated - "those work for
// visitors too" (`editor_gizmo::context_menu`) - yet the only place in the
// app documenting right-click at all was the owner-gated block below, so a
// visitor never learned that Take off / Re-seat / Save to inventory /
// Wear from inventory exist. Right-click doubling as camera orbit actively
// teaches people not to try it.
const AVATAR_ROWS: &[ControlRow] = &[ControlRow {
    keys: "Right-click yourself",
    action: "your body or a worn item: edit · re-seat · take off · wear",
}];

const EDITOR_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "Right-click",
        action: "create / select menu (a right-DRAG still orbits)",
    },
    ControlRow {
        keys: "Left-click",
        action: "pick the object under the cursor (editor open)",
    },
    ControlRow {
        keys: "Shift-drag",
        action: "drag a copy instead of moving",
    },
    ControlRow {
        keys: "Esc",
        action: "abort a drag · clear the selection",
    },
    // #1244 f148: a tree-row click attaches the gizmo to whichever live
    // instance is nearest the camera, which can be far away or behind
    // you - half the time selecting from the tree showed nothing at all.
    ControlRow {
        keys: "F",
        action: "go to the selected object",
    },
];

// Global shortcut rows (#836, #864) - the same on every chassis, and the
// only place any of them is written down. A `const` rather than inline
// grid rows so the sheet's coverage is testable: Ctrl+Z / Ctrl+Shift+Z
// shipped with #864 and stayed discoverable only through the hover text
// of an editor's Undo button (#1141).
//
// Same contract as the movement and editor rows - these mirror live
// handlers, change both together:
// * Enter          → `ui::shortcuts` chat focus
// * Esc            → drag abort · pointer freed · selection clear · window close
// * Ctrl+S         → `ui::shortcuts` publish
// * Ctrl+Z / Shift → `ui::undo::trigger`
// Camera rows - the same on every chassis. A const rather than inline
// grid rows since #1235 f166: the pan row advertised a middle button a
// laptop does not have, with no alternative anywhere, and a cheat-sheet
// row that cannot be performed is worse than no row.
const CAMERA_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "Right-drag",
        action: "orbit camera · look around in first person",
    },
    ControlRow {
        keys: "Middle-drag  or  Alt + right-drag",
        action: "pan camera",
    },
    ControlRow {
        keys: "Scroll  or  pinch",
        action: "zoom",
    },
    // #1745: the zoom carries on past its closest into the eyes, and V does
    // the same from the keyboard (`ui::shortcuts`).
    ControlRow {
        keys: "V  or  zoom all the way in",
        action: "first-person view (zoom out or V to come back)",
    },
    // #1754: mouse look, a Settings choice (`camera::first_person`). While
    // it holds the pointer, Esc frees it: a rung of the back-out ladder,
    // below a live drag's (`ui::shortcuts`).
    ControlRow {
        keys: "Mouse  (mouse look on, in Settings)",
        action: "look around in first person, no button held",
    },
    ControlRow {
        keys: "Esc  (under mouse look)",
        action: "free the pointer · click the world to look again",
    },
];

const GLOBAL_ROWS: &[ControlRow] = &[
    ControlRow {
        keys: "Enter",
        action: "open chat",
    },
    // `ui::arrival::help_key` (#2075).
    ControlRow {
        keys: "?",
        action: "open or close this sheet",
    },
    ControlRow {
        keys: "Esc",
        action: "back out one step: drag · pointer · selection · pop-out · gateway · windows",
    },
    ControlRow {
        keys: "Ctrl+S",
        action: "save the front-most editor (opens it if none is open)",
    },
    ControlRow {
        keys: "Ctrl+Z / Ctrl+Shift+Z",
        action: "undo / redo in the open editor",
    },
    // egui has always bound these (#1259 f239) - `zoom_with_keyboard`
    // defaults on - and until now the app said so nowhere and forgot the
    // result at every launch. `theme::sync_ui_scale` reads the zoom back
    // into the persisted setting, so a user who finds the shortcut keeps
    // what they chose, and Settings shows them the same number.
    ControlRow {
        keys: "Ctrl+plus / Ctrl+minus",
        action: "make the interface bigger / smaller (also in Settings)",
    },
    // `ui::journal` (#2175).
    ControlRow {
        keys: "J",
        action: "open or close the journal: what you found, met and won",
    },
    // Not a key: the unstuck command (#1240 f159) has no binding that does
    // not collide with movement, and the sheet is the only place that can
    // tell anybody it exists. Listed here because being unable to move is
    // the failure a cheat-sheet most needs to answer.
    ControlRow {
        keys: ACCOUNT_MENU_KEYS,
        action: "Return to spawn - if you are wedged and cannot move",
    },
];

/// The key cell of the unstuck row: the chip an account opens its menu from.
const ACCOUNT_MENU_KEYS: &str = "Your @name menu";

/// The same cell for a guest (#1968), whose menu is under the world's name.
const GUEST_MENU_KEYS: &str = "The world's name, top left";

/// The key cell the Controls sheet prints for `row` of [`GLOBAL_ROWS`]
/// (#1968): a guest has no `@name` chip, so the unstuck row points at the
/// chip they do have.
fn global_row_keys(row: &ControlRow, guest: bool) -> &'static str {
    if guest && row.keys == ACCOUNT_MENU_KEYS {
        GUEST_MENU_KEYS
    } else {
        row.keys
    }
}

/// Whether the Controls sheet lists `row` of [`GLOBAL_ROWS`] (#1968):
/// every row for an account, and for a guest only the keys whose panel the
/// one panel policy lets open - Enter where Chat may open, Ctrl+S and
/// Ctrl+Z where some editor may. A filter at draw time, so the coverage
/// tests that read the array still see every binding the app has.
fn global_row_shown(row: &ControlRow, guest: bool) -> bool {
    match row.keys {
        "Enter" => panel_refusal(crate::ui::layout::UiWindow::Chat, guest).is_none(),
        "Ctrl+S" | "Ctrl+Z / Ctrl+Shift+Z" => crate::ui::shortcuts::an_editor_may_open(guest),
        _ => true,
    }
}

/// The sheet's pointer to the vehicle picker. Not for a guest (#1968),
/// whose Avatar panel the panel policy refuses.
const VEHICLE_HINT: &str = "Change your vehicle in Avatar › Locomotion.";

/// Movement key rows for the piloted chassis - the pure preset→rows mapping
/// (#803, unit-tested below). The camera rows and portal hint are shared and
/// rendered separately by [`controls_hint_ui`].
fn movement_rows(chassis: PilotedChassis) -> &'static [ControlRow] {
    match chassis {
        PilotedChassis::OnFoot => ON_FOOT_ROWS,
        PilotedChassis::Boat => BOAT_ROWS,
        PilotedChassis::Skiff => SKIFF_ROWS,
        PilotedChassis::Airship => AIRSHIP_ROWS,
        PilotedChassis::Airplane => AIRPLANE_ROWS,
        PilotedChassis::Unrecognised => UNRECOGNISED_ROWS,
    }
}

/// The least width of a screen that has room for the sheet's two columns.
const SHEET_TWO_COLUMNS: f32 = 760.0;

/// What a sheet as wide as the screen leaves for its frame and its bar.
const SHEET_SIDES: f32 = 36.0;

/// Rows of the sheet: keys, and beside them what they do. On a screen too
/// narrow for that, a phone's, what they do stands under them (#2147).
fn key_rows(
    ui: &mut egui::Ui,
    id: &str,
    is_narrow: bool,
    rows: impl IntoIterator<Item = (&'static str, &'static str)>,
) {
    if is_narrow {
        for (keys, action) in rows {
            ui.label(egui::RichText::new(keys).monospace().strong());
            ui.label(action);
            ui.add_space(4.0);
        }
        return;
    }
    egui::Grid::new(id)
        .num_columns(2)
        .spacing([24.0, 4.0])
        .show(ui, |ui| {
            for (keys, action) in rows {
                ui.monospace(keys);
                ui.label(action);
                ui.end_row();
            }
        });
}

/// Resolve the piloted chassis from the `LocalPlayer`'s preset markers (only
/// one is ever present - the hot-swap strips the old before inserting the new).
///
/// A body with NO marker at all is [`PilotedChassis::Unrecognised`]
/// (#1241 f161), not `OnFoot`: `build_preset_components` gives an unknown
/// preset a bare collider and no marker, and every drive system is
/// marker-queried, so that body is an inert falling cube. It used to
/// resolve to `OnFoot` and the sheet listed the walk keys under
/// "Piloting: On foot" - total immobility presented as normal movement.
///
/// The caller distinguishes "no marker" from "no body yet": the query
/// returns nothing at all before the local player spawns, and that case
/// still shows the on-foot default.
fn piloted_chassis(
    boat: bool,
    skiff: bool,
    airship: bool,
    airplane: bool,
    humanoid: bool,
) -> PilotedChassis {
    if boat {
        PilotedChassis::Boat
    } else if skiff {
        PilotedChassis::Skiff
    } else if airship {
        PilotedChassis::Airship
    } else if airplane {
        PilotedChassis::Airplane
    } else if humanoid {
        PilotedChassis::OnFoot
    } else {
        PilotedChassis::Unrecognised
    }
}

/// Points of the panel-free rect the Controls sheet gives up to its own
/// title bar, frame and margins before its body starts scrolling (#1235
/// f245).
const SHEET_CHROME_SLACK: f32 = 64.0;

/// Floor under that subtraction, so a viewport shorter than the chrome
/// still yields a scrollable body rather than a zero-height one.
const SHEET_MIN_BODY_HEIGHT: f32 = 160.0;

/// Movement / camera cheat-sheet, opened from the toolbar or with `?`
/// (`ui::arrival::help_key`). The movement rows are
/// context-sensitive to the chassis the player is currently piloting (#803);
/// the camera rows and portal hint are shared, and the room's owner
/// additionally gets the world-editing gesture rows (#851). A guest's sheet
/// (#1968) leaves out what a guest cannot do: the keys of refused panels
/// ([`global_row_shown`]), the vehicle line, the emote hint and the
/// right-click-yourself row.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn controls_hint_ui(
    mut contexts: EguiContexts,
    mut panels: ResMut<UiPanels>,
    mut chrome: crate::ui::layout::WindowChrome,
    local: Query<
        (
            Has<HoverBoatPreset>,
            Has<CarPreset>,
            Has<HelicopterPreset>,
            Has<AirplanePreset>,
            Has<crate::player::HumanoidPreset>,
        ),
        With<LocalPlayer>,
    >,
    session: Option<Res<AtprotoSession>>,
    current_room: Option<Res<CurrentRoomDid>>,
    live: Option<Res<crate::state::LiveAvatarRecord>>,
    // A guest's sheet lists only what a guest can do (#1968).
    guest: Option<Res<crate::guest::GuestVisit>>,
) {
    if !panels.controls {
        return;
    }
    let guest = guest.is_some();
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    let chassis = local.iter().next().map_or(
        // No local player entity yet - not the same as a body with no
        // preset marker, which is `Unrecognised` (#1241 f161).
        PilotedChassis::OnFoot,
        |(boat, skiff, airship, airplane, humanoid)| {
            piloted_chassis(boat, skiff, airship, airplane, humanoid)
        },
    );

    let mut open = true;
    // A normal draggable window near the right edge, never over the middle
    // of the world (#2075), and held inside the viewport (#1235 f245).
    let free = chrome.available_rect(ctx);
    let (pos, _size) = chrome.place(crate::ui::layout::UiWindow::Controls, ctx);
    let window = egui::Window::new("Controls")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_pos(pos)
        .constrain_to(free);
    let is_narrow = free.width() < SHEET_TWO_COLUMNS;
    let window = match is_narrow {
        true => window.default_width(free.width() - SHEET_SIDES),
        false => window,
    };
    let response = window.show(ctx, |ui| {
        // …and the body scrolls, which is what actually bounds it:
        // `constrain_to` moves and caps the window, but a non-resizable
        // window with unscrolled content still lays out taller than the
        // cap. `SHEET_CHROME_SLACK` leaves the title bar and the window
        // frame their room.
        egui::ScrollArea::vertical()
            .max_height((free.height() - SHEET_CHROME_SLACK).max(SHEET_MIN_BODY_HEIGHT))
            .show(ui, |ui| {
                ui.strong(format!("Piloting: {}", chassis.label()));
                ui.add_space(4.0);
                let flies = chassis == PilotedChassis::OnFoot
                    && live.as_deref().is_some_and(|live| {
                        matches!(
                            &live.0.locomotion,
                            crate::pds::LocomotionConfig::Humanoid(p) if p.flies()
                        )
                    });
                let hovers = live.as_deref().is_some_and(|live| {
                    use crate::pds::avatar::locomotion::worn_flier;
                    worn_flier(&live.0) == Some(symbios_avatar::anim::Flier::Insect)
                });
                let wings = match (flies, hovers) {
                    (false, _) => &[],
                    (true, true) => HOVER_ROWS,
                    (true, false) => WING_ROWS,
                };
                // Camera controls are the same on every chassis.
                let own = movement_rows(chassis).iter().chain(wings);
                let own = own.chain(CAMERA_ROWS).map(|row| (row.keys, row.action));
                let global = GLOBAL_ROWS
                    .iter()
                    .filter(|row| global_row_shown(row, guest))
                    .map(|row| (global_row_keys(row, guest), row.action));
                key_rows(ui, "controls-grid", is_narrow, own.chain(global));
                ui.add_space(6.0);
                // A guest has no vehicle to change and no chat to emote in
                // (#1968): their Avatar and Chat panels are refused.
                if !guest {
                    ui.small(VEHICLE_HINT);
                    ui.add_space(6.0);
                    // The chat-keyword emotes (#1068) had no UI surface at
                    // all - a shipped feature nobody could find without
                    // typing one of its words by chance (#1141). Sourced
                    // from the keyword table so the example words cannot
                    // drift from the ones that gesture.
                    ui.label(crate::player::emote::hint_for(
                        live.as_deref().map(|live| &live.0),
                    ));
                    ui.add_space(6.0);
                }
                ui.label(
                    "Walk through a portal doorway - or a gateway - to travel into \
                     another world.",
                );
                // Visitor-usable right-click, shown to everyone signed in
                // (#1235 f149). Not to a guest (#1968): the scene menu's
                // avatar entries edit, re-seat, take off and wear as an
                // account, and `scene_reach` gives a guest no avatar reach.
                if !guest {
                    ui.add_space(6.0);
                    let rows = AVATAR_ROWS.iter().map(|row| (row.keys, row.action));
                    key_rows(ui, "controls-avatar-grid", is_narrow, rows);
                }
                // Owner-only: the world-editing gestures (#851). Every one of
                // these was previously undiscoverable - and right-click doubling
                // as camera orbit actively taught people to avoid the menu.
                if owns_current_room(session.as_deref(), current_room.as_deref()) {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.strong("You own this world - World Editor");
                    ui.add_space(4.0);
                    let rows = EDITOR_ROWS.iter().map(|row| (row.keys, row.action));
                    key_rows(ui, "controls-editor-grid", is_narrow, rows);
                    ui.add_space(4.0);
                    ui.small(
                        "The World/Local toggle beside the editor's transform fields \
                 switches the drag gizmo's orientation.",
                    );
                    // #1240 f170: aiming a gizmo freezes the avatar, and the key
                    // that releases it is the one the sheet already lists.
                    ui.small(
                        "While a gizmo is aimed your avatar is held still - Esc \
                 releases it.",
                    );
                }
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    if ui.button("Got it").clicked() {
                        panels.controls = false;
                    }
                });
            });
    });
    if let Some(response) = response.as_ref() {
        chrome.remember(
            crate::ui::layout::UiWindow::Controls,
            response.response.rect,
        );
    }
    if !open {
        panels.controls = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::sim::{CAR_KEYS, InTheAir, OnTheGround};
    use crate::ui::headless::Headless as _;

    /// #1271 f409. The dot's hover names the problem, not just a count.
    #[test]
    fn the_anomaly_dot_hover_says_what_is_wrong() {
        let what = "cannot reach the other people here";
        let one = anomaly_dot_hover(Some(what), 1);
        assert!(one.starts_with(what), "{one}");
        assert!(one.ends_with("click to open Diagnostics"), "{one}");
        // The control: the sentence that shipped named nothing at all.
        assert_ne!(one, "1 active anomaly - click to open Diagnostics");

        let three = anomaly_dot_hover(Some(what), 3);
        assert!(three.contains("and 2 more anomalies"), "{three}");
        assert!(anomaly_dot_hover(Some(what), 2).contains("1 more anomaly"));

        // No description to hand out (the ledger and the dot disagreeing)
        // still says something rather than nothing.
        assert_eq!(
            anomaly_dot_hover(None, 2),
            "2 active anomalies - click to open Diagnostics"
        );
    }

    #[test]
    fn markers_resolve_to_the_matching_chassis() {
        assert_eq!(
            piloted_chassis(true, false, false, false, false),
            PilotedChassis::Boat
        );
        assert_eq!(
            piloted_chassis(false, true, false, false, false),
            PilotedChassis::Skiff
        );
        assert_eq!(
            piloted_chassis(false, false, true, false, false),
            PilotedChassis::Airship
        );
        assert_eq!(
            piloted_chassis(false, false, false, true, false),
            PilotedChassis::Airplane
        );
    }

    /// #1266 f167. THE SEQUENCE: pick "Car" in Avatar › Locomotion, open
    /// Controls to learn the keys, and the sheet says you are piloting a
    /// "Skiff" - so you go looking for the skiff you did not choose. Only
    /// Airplane agreed, and this window's own footer sends the reader
    /// straight into the mismatch.
    ///
    /// This asserts the SHARED SOURCE rather than the five strings: a
    /// second list of names is the defect, so a test that spells them
    /// again would be the defect in test form.
    #[test]
    fn the_controls_sheet_names_a_chassis_the_picker_offers() {
        use crate::pds::avatar::locomotion::LocomotionConfig;

        let offered: Vec<&str> = LocomotionConfig::pickers()
            .iter()
            .map(|(_, label, _)| *label)
            .collect();

        for chassis in [
            PilotedChassis::OnFoot,
            PilotedChassis::Boat,
            PilotedChassis::Skiff,
            PilotedChassis::Airship,
            PilotedChassis::Airplane,
        ] {
            assert!(
                offered.contains(&chassis.label()),
                "the sheet says {:?} but the picker offers {offered:?}",
                chassis.label()
            );
        }

        // The control: the five are distinct, so a mapping that collapsed
        // two chassis onto one preset would not pass by accident.
        let mut named: Vec<&str> = [
            PilotedChassis::OnFoot,
            PilotedChassis::Boat,
            PilotedChassis::Skiff,
            PilotedChassis::Airship,
            PilotedChassis::Airplane,
        ]
        .iter()
        .map(|c| c.label())
        .collect();
        named.sort_unstable();
        named.dedup();
        assert_eq!(named.len(), 5, "two chassis share a name");

        // And the one arm with no preset behind it keeps its own words -
        // it must not borrow a name from a vehicle the record does not
        // describe (#1241 f161).
        assert!(!offered.contains(&PilotedChassis::Unrecognised.label()));
    }

    #[test]
    fn the_humanoid_marker_is_on_foot() {
        assert_eq!(
            piloted_chassis(false, false, false, false, true),
            PilotedChassis::OnFoot
        );
    }

    /// #1241 f161. Sequence: an avatar record written by a newer build
    /// names a locomotion preset this one does not model; land in the
    /// world and press W. `build_preset_components` inserts a bare
    /// collider and NO marker, every drive system is marker-queried, and
    /// the body is an inert falling cube - while the sheet reported
    /// "Piloting: On foot" and listed walk keys. Total immobility
    /// presented as normal movement is the worst combination of a dead
    /// end and a lie.
    #[test]
    fn a_body_with_no_preset_marker_is_not_on_foot() {
        let chassis = piloted_chassis(false, false, false, false, false);
        assert_eq!(chassis, PilotedChassis::Unrecognised);
        assert_eq!(chassis.label(), "Unknown vehicle");
        let rows = movement_rows(chassis);
        assert!(
            rows.iter()
                .any(|r| r.action.contains("Avatar › Locomotion")),
            "the only row must point at the surface that can fix it"
        );
        assert!(
            !rows.iter().any(|r| r.action.contains("walk")),
            "listing walk keys for a body that cannot move is the defect"
        );
    }

    #[test]
    fn every_chassis_has_a_non_empty_movement_sheet() {
        for chassis in [
            PilotedChassis::OnFoot,
            PilotedChassis::Boat,
            PilotedChassis::Skiff,
            PilotedChassis::Airship,
            PilotedChassis::Airplane,
            PilotedChassis::Unrecognised,
        ] {
            let rows = movement_rows(chassis);
            assert!(!rows.is_empty(), "{chassis:?} has no movement rows");
            for row in rows {
                assert!(!row.keys.is_empty(), "{chassis:?} row has empty keys");
                assert!(!row.action.is_empty(), "{chassis:?} row has empty action");
            }
        }
    }

    #[test]
    fn editor_rows_cover_the_core_gestures() {
        // #851's acceptance: a new owner learns the three core editing
        // gestures (plus the escape) from the sheet alone. Guard the rows
        // so a future trim can't silently drop one.
        let keys: Vec<&str> = EDITOR_ROWS.iter().map(|r| r.keys).collect();
        for expected in ["Right-click", "Left-click", "Shift-drag", "Esc"] {
            assert!(keys.contains(&expected), "editor rows lost {expected}");
        }
        for row in EDITOR_ROWS {
            assert!(!row.action.is_empty(), "{} row has empty action", row.keys);
        }
    }

    /// **The sheet says on a phone what each key does** (#2147): no row of it
    /// is wider than the screen, whatever is piloted.
    #[test]
    fn the_sheet_fits_a_phone() {
        use crate::ui::headless::Headless as _;
        const PHONE: f32 = 360.0 - SHEET_SIDES;
        let all = [
            ON_FOOT_ROWS,
            WING_ROWS,
            HOVER_ROWS,
            BOAT_ROWS,
            SKIFF_ROWS,
            AIRSHIP_ROWS,
            UNRECOGNISED_ROWS,
            AIRPLANE_ROWS,
            AVATAR_ROWS,
            EDITOR_ROWS,
            CAMERA_ROWS,
            GLOBAL_ROWS,
        ];
        let drawn = |is_narrow: bool| {
            let ctx = egui::Context::default();
            let mut wide = 0.0;
            for _ in 0..3 {
                let _ = ctx.run_headless(egui::RawInput::default(), |root| {
                    let from = root.max_rect().min;
                    let rect = egui::Rect::from_min_size(from, egui::vec2(PHONE, 600.0));
                    let mut ui = root.new_child(egui::UiBuilder::new().max_rect(rect));
                    let rows = all.iter().copied().flatten();
                    let rows = rows.map(|row| (row.keys, row.action));
                    key_rows(&mut ui, "rows", is_narrow, rows);
                    wide = ui.min_rect().width();
                });
            }
            wide
        };
        assert!(drawn(true) <= PHONE + 1.0, "{} in {PHONE}", drawn(true));
        // The control: beside each other they are what lay outside, and they
        // fit the screens that get them.
        let beside = drawn(false);
        assert!(beside > PHONE, "{beside}");
        assert!(beside + SHEET_SIDES <= SHEET_TWO_COLUMNS, "{beside}");
    }

    /// Every `KeyCode` `player::humanoid` reads, and the fragment
    /// [`ON_FOOT_ROWS`] must print for it. A key that appears in the
    /// handler and not here fails the test below by name: adding a
    /// binding without telling the sheet is exactly the drift #803's
    /// comment promised could not happen.
    const ON_FOOT_KEY_ROWS: &[(&str, &str)] = &[
        ("KeyW", "W A S D"),
        ("KeyA", "W A S D"),
        ("KeyS", "W A S D"),
        ("KeyD", "W A S D"),
        ("ArrowUp", "Arrows"),
        ("ArrowDown", "Arrows"),
        ("ArrowLeft", "Arrows"),
        ("ArrowRight", "Arrows"),
        ("Space", "Space"),
        ("ShiftLeft", "Shift"),
        ("ShiftRight", "Shift"),
        ("KeyC", "C"),
        // Ctrl is not bound on wasm (#839) and the row says so.
        (
            "ControlLeft",
            if cfg!(target_arch = "wasm32") {
                ""
            } else {
                "Ctrl"
            },
        ),
        (
            "ControlRight",
            if cfg!(target_arch = "wasm32") {
                ""
            } else {
                "Ctrl"
            },
        ),
    ];

    /// How the sheet names each key the car can read.
    const KEY_GLYPHS: &[(KeyCode, &str)] = &[
        (KeyCode::KeyW, "W"),
        (KeyCode::KeyS, "S"),
        (KeyCode::KeyA, "A"),
        (KeyCode::KeyD, "D"),
        (KeyCode::KeyQ, "Q"),
        (KeyCode::KeyE, "E"),
        (KeyCode::Space, "Space"),
        (KeyCode::ArrowUp, "⬆"),
        (KeyCode::ArrowDown, "⬇"),
        (KeyCode::ArrowLeft, "⬅"),
        (KeyCode::ArrowRight, "➡"),
    ];

    /// What the sheet says for a meaning of a car key: a word the whole
    /// clause holds, and one the key's own slot of it holds - "throttle",
    /// "steer ... left", "pitch nose ... down".
    fn sheet_words_on_the_ground(what: OnTheGround) -> (&'static str, &'static str) {
        match what {
            OnTheGround::Throttle => ("throttle", "throttle"),
            OnTheGround::Reverse => ("reverse", "reverse"),
            OnTheGround::SteerLeft => ("steer", "left"),
            OnTheGround::SteerRight => ("steer", "right"),
            OnTheGround::Handbrake => ("handbrake", "handbrake"),
        }
    }

    fn sheet_words_in_the_air(what: InTheAir) -> (&'static str, &'static str) {
        match what {
            InTheAir::NoseDown => ("pitch", "down"),
            InTheAir::NoseUp => ("pitch", "up"),
            InTheAir::YawLeft => ("yaw", "left"),
            InTheAir::YawRight => ("yaw", "right"),
            InTheAir::RollLeft => ("roll", "left"),
            InTheAir::RollRight => ("roll", "right"),
        }
    }

    /// One clause of a skiff row's action - what its keys do on the ground,
    /// or in the air - split into the keys' slots: "throttle / reverse" says
    /// "throttle" for the row's first key and "reverse" for its second, and
    /// a clause with no slash says the same for each.
    struct Clause<'a> {
        whole: &'a str,
        slots: Vec<&'a str>,
        /// An air clause that counts only a press made in the air
        /// ("pressed in the air: yaw"), not a key held from the ground.
        pressed: bool,
    }

    impl<'a> Clause<'a> {
        fn read(whole: &'a str, pressed: bool) -> Self {
            Self {
                whole,
                slots: whole.split(" / ").collect(),
                pressed,
            }
        }

        fn slot(&self, slot: usize) -> &'a str {
            if self.slots.len() == 1 {
                self.slots[0]
            } else {
                self.slots[slot]
            }
        }
    }

    /// A skiff row's action read back: its clause for the ground, if it has
    /// one, and its clause for the air.
    fn read_action(action: &str) -> (Option<Clause<'_>>, Option<Clause<'_>>) {
        let (mut ground, mut air) = (None, None);
        for clause in action.split(" · ") {
            if let Some(rest) = clause.strip_prefix("pressed in the air: ") {
                air = Some(Clause::read(rest, true));
            } else if let Some(rest) = clause.strip_suffix(" in the air") {
                air = Some(Clause::read(rest, false));
            } else {
                ground = Some(Clause::read(clause, false));
            }
        }
        (ground, air)
    }

    /// **The skiff rows mirror the car handler** (#1524, #1533): each row,
    /// read back, says of each key it names what `player::car::CAR_KEYS` -
    /// the table the car reads its keys through - says that key does, on the
    /// ground and in the air, in the key's own slot ("W / S" -
    /// "throttle / reverse"); and every key the car reads is on one row. So
    /// a swapped pair of meanings fails on either side, as does a key the
    /// sheet names and the car does not read, or the other way about.
    /// W/S/A/D, which also act on the ground, count in the air only when
    /// pressed there, and their rows say so; Q/E count whenever held.
    #[test]
    fn skiff_rows_mirror_the_car_handler() {
        let mut named: Vec<KeyCode> = Vec::new();
        let mut keyless = Vec::new();
        for row in SKIFF_ROWS {
            if row.keys == "no key" {
                keyless.push(row);
                continue;
            }
            let (ground, air) = read_action(row.action);
            for names in row.keys.split("  or  ") {
                for (slot, name) in names.split(" / ").enumerate() {
                    let (key, _) = KEY_GLYPHS
                        .iter()
                        .find(|(_, glyph)| *glyph == name)
                        .unwrap_or_else(|| panic!("the sheet names {name:?}, an unknown key"));
                    let car_key = CAR_KEYS
                        .iter()
                        .find(|car_key| car_key.key == *key)
                        .unwrap_or_else(|| {
                            panic!("the sheet names {name}, which the car does not read")
                        });
                    named.push(*key);
                    match (car_key.on_the_ground, &ground) {
                        (Some(what), Some(clause)) => {
                            let (verb, way) = sheet_words_on_the_ground(what);
                            assert!(
                                clause.whole.contains(verb) && clause.slot(slot).contains(way),
                                "{name} is {what:?} on the ground and its row says {:?}",
                                clause.whole
                            );
                        }
                        (None, None) => {}
                        (what, clause) => panic!(
                            "{name} is {what:?} on the ground and its row says {:?}",
                            clause.as_ref().map(|c| c.whole)
                        ),
                    }
                    match (car_key.in_the_air, &air) {
                        (Some(what), Some(clause)) => {
                            let (verb, way) = sheet_words_in_the_air(what);
                            assert!(
                                clause.whole.contains(verb) && clause.slot(slot).contains(way),
                                "{name} is {what:?} in the air and its row says {:?}",
                                clause.whole
                            );
                            assert_eq!(
                                clause.pressed,
                                car_key.on_the_ground.is_some(),
                                "{name}: a key that also acts on the ground counts in the air \
                                 only when pressed there, and only such a key - its row must \
                                 say which"
                            );
                        }
                        (None, None) => {}
                        (what, clause) => panic!(
                            "{name} is {what:?} in the air and its row says {:?}",
                            clause.as_ref().map(|c| c.whole)
                        ),
                    }
                }
            }
        }
        for car_key in CAR_KEYS {
            let rows = named.iter().filter(|key| **key == car_key.key).count();
            assert_eq!(
                rows, 1,
                "the car reads {:?} and the sheet names it on {rows} rows",
                car_key.key
            );
        }
        // The row for no key: with nothing held on pitch or roll the car
        // levels that axis itself - as the default car does.
        let [levels] = keyless.as_slice() else {
            panic!("one row for no key, got {}", keyless.len());
        };
        assert!(
            crate::pds::CarParams::default().air_level_accel.0 > 0.0,
            "the default car no longer levels itself; re-check the sheet's row for no key"
        );
        assert!(
            ["levels", "pitch", "roll"]
                .iter()
                .all(|word| levels.action.contains(word)),
            "the car levels its pitch and roll with no key held, and the sheet says {:?}",
            levels.action
        );
    }

    /// **The on-foot rows mirror the humanoid handler** (#1235 f40/f41).
    ///
    /// The #803 contract - "the sheet can never drift from the actual
    /// controls again, change both together" - was a comment, and the
    /// guards next to it pinned `GLOBAL_ROWS` and `EDITOR_ROWS` only.
    /// Nothing tested the MOVEMENT rows, and both halves drifted: #1193
    /// made Shift the run key on land while the sheet went on listing
    /// Shift as "swim down" and nothing else, and the Space row advertised
    /// a "climb" the humanoid controller has never implemented - a verb
    /// the user hunts for a surface to use, concluding the app is broken
    /// rather than the sheet wrong.
    ///
    /// Reads the handler's source rather than its behaviour, because
    /// "which keys does this system look at" is a property of the text and
    /// there is no harness that could answer it otherwise. It is the same
    /// idiom the glyph guard and the room-writer walk use.
    #[test]
    fn on_foot_rows_mirror_the_humanoid_handler() {
        let handler = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/player/humanoid.rs"),
        )
        .expect("the humanoid handler is readable");
        let printed: String = ON_FOOT_ROWS
            .iter()
            .map(|r| format!("{}\n{}\n", r.keys, r.action))
            .collect();

        let mut bound: Vec<&str> = Vec::new();
        let mut rest = handler.as_str();
        while let Some(at) = rest.find("KeyCode::") {
            rest = &rest[at + "KeyCode::".len()..];
            let end = rest
                .find(|c: char| !c.is_ascii_alphanumeric())
                .unwrap_or(rest.len());
            let key = &rest[..end];
            if !bound.contains(&key) {
                bound.push(key);
            }
        }
        assert!(
            bound.len() >= 8,
            "the handler scan found only {bound:?} - it has stopped working"
        );

        for key in bound {
            let (_, fragment) = ON_FOOT_KEY_ROWS
                .iter()
                .find(|(name, _)| *name == key)
                .unwrap_or_else(|| {
                    panic!(
                        "player::humanoid binds KeyCode::{key} and ON_FOOT_KEY_ROWS \
                         does not know it - say what it does on the sheet (or list \
                         it here with an empty fragment if it is deliberately \
                         undocumented)"
                    )
                });
            if fragment.is_empty() {
                continue;
            }
            assert!(
                printed.contains(fragment),
                "the sheet never prints {fragment:?} for KeyCode::{key}:\n{printed}"
            );
        }

        // Shift is the run key on land (#1193) and the sheet must say so -
        // it listed Shift ONLY as "swim down", so a careful reader came
        // away actively believing Shift does something else on land.
        assert!(
            handler.contains("let running ="),
            "the run branch moved; re-check what the sheet should say about Shift"
        );
        assert!(
            printed.contains("run"),
            "Shift-to-run is bound and the sheet does not mention running"
        );
        // …and it must not name a verb the handler does not have.
        assert!(
            !handler.to_lowercase().contains("climb"),
            "the humanoid handler grew a climb - the sheet may advertise one again"
        );
        assert!(
            !printed.to_lowercase().contains("climb"),
            "the sheet advertises a climb the humanoid controller does not implement"
        );
    }

    /// #2075. The first sight of a world is the world: no arrival opens the
    /// Controls sheet, an older slot's open sheet - which was the app's doing
    /// - does not come back, and one that a person opens is kept.
    #[test]
    fn the_controls_sheet_never_opens_by_itself() {
        assert!(!UiPanels::default().controls);
        let old: UiPanels =
            serde_json::from_str(r#"{"chat": true, "controls": true, "controls_seen": false}"#)
                .expect("an older slot loads");
        assert!(old.chat && !old.controls);
        let opened = UiPanels {
            controls: true,
            ..Default::default()
        };
        let kept: UiPanels =
            serde_json::from_str(&serde_json::to_string(&opened).unwrap()).unwrap();
        assert!(kept.controls);
    }

    /// #1237 f142. Sequence: leave your own world through a gateway with
    /// the World Editor open and a placement selected; arrive in a
    /// stranger's overland, and find a glowing green circle over their
    /// terrain that the gizmo can still drag and commit into their room's
    /// live record.
    ///
    /// `panels.world_editor` stays TRUE for a visitor - the toolbar
    /// renders a DISABLED button without clearing the flag, and
    /// `room_admin_ui` returns at its ownership gate before the reconcile
    /// that would - so a window-flag-only gate is not a gate at all here.
    /// Three surfaces answered the question three different ways and the
    /// overlay answered it not at all; this pins that they now share one.
    #[test]
    fn every_room_gizmo_surface_asks_the_same_ownership_question() {
        // Structural, not behavioural: an `AtprotoSession` fixture needs a
        // live DPoP-signing session, and what actually broke here was
        // WHICH question each surface asked, not the answer. Nothing may
        // go back to reading
        // `panels.world_editor` on its own, which is the shape of the bug.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for rel in [
            "src/editor_gizmo/sync.rs",
            "src/editor_gizmo/highlight.rs",
            "src/world_builder/mod.rs",
        ] {
            let src = std::fs::read_to_string(root.join(rel)).expect("source is readable");
            assert!(
                !src.contains("panels.world_editor"),
                "{rel} reads the window flag directly again - that flag is true \
                 for a visitor standing in a stranger's world"
            );
        }
        for rel in ["src/editor_gizmo/sync.rs", "src/editor_gizmo/highlight.rs"] {
            let src = std::fs::read_to_string(root.join(rel)).expect("source is readable");
            assert!(
                src.contains("can_edit_room()"),
                "{rel} must gate the room gizmo on RoomEditAccess"
            );
        }
        // The overlay asks through its mirror since #1297: the gate is
        // folded into `world_builder::PlacementFocus` by
        // `ui::room::mirror_placement_focus`, and the visualiser reads
        // only that. Either half going back to the editor's own state is
        // the visitor bug again.
        let overlay = std::fs::read_to_string(root.join("src/world_builder/mod.rs"))
            .expect("source is readable");
        assert!(
            overlay.contains("Res<PlacementFocus>") && !overlay.contains("RoomEditorState>"),
            "the placement overlay must read PlacementFocus and nothing of the editor"
        );
        let mirror =
            std::fs::read_to_string(root.join("src/ui/room/mod.rs")).expect("source is readable");
        let body = mirror
            .split("pub fn mirror_placement_focus(")
            .nth(1)
            .expect("the placement mirror exists");
        let body = body.split("\n}\n").next().unwrap_or("");
        assert!(
            body.contains("can_edit_room()"),
            "mirror_placement_focus must gate the focus on RoomEditAccess"
        );
    }

    /// **The camera rows name gestures a laptop can perform** (#1242
    /// f166). Pan was middle-button-only with no modifier and no
    /// alternative, while the sheet advertised it unconditionally - a
    /// cheat-sheet row that cannot be performed is worse than no row.
    #[test]
    fn camera_rows_offer_a_reachable_pan_and_zoom() {
        let printed: String = CAMERA_ROWS
            .iter()
            .map(|r| format!("{}\n{}\n", r.keys, r.action))
            .collect();
        assert!(
            printed.contains("Alt"),
            "no trackpad-reachable pan: {printed}"
        );
        assert!(
            printed.contains("pinch"),
            "no trackpad-reachable zoom: {printed}"
        );
        assert!(printed.contains("orbit"));
    }

    /// **The sheet's V row is a key the shortcuts read** (#1745): the
    /// first-person row names V, and `ui::shortcuts` binds `KeyCode::KeyV` to
    /// the camera's view, so neither half can go without the other.
    #[test]
    fn the_first_person_row_mirrors_its_key() {
        let row = CAMERA_ROWS
            .iter()
            .find(|row| row.action.contains("first-person"))
            .expect("the camera rows name the first-person view");
        assert!(
            row.keys.starts_with("V "),
            "the row names V: {:?}",
            row.keys
        );
        assert!(
            row.keys.contains("zoom"),
            "and the zoom that also gets there"
        );
        let shortcuts = include_str!("shortcuts.rs");
        assert!(
            shortcuts.contains("just_pressed(KeyCode::KeyV)")
                && shortcuts.contains("first_person.request_toggle()"),
            "ui::shortcuts no longer binds V to the view"
        );
        // And the mouse-look rows: the look, and its Esc (#1754).
        assert!(
            CAMERA_ROWS
                .iter()
                .any(|row| row.keys.starts_with("Mouse") && row.action.contains("look around")),
            "the camera rows say mouse look turns the head"
        );
        assert!(
            include_str!("../camera.rs").contains("first_person::follow_mouse_look"),
            "the camera no longer runs mouse look"
        );
        assert!(
            CAMERA_ROWS
                .iter()
                .any(|row| row.keys.starts_with("Esc") && row.action.contains("free the pointer")),
            "the camera rows say what Esc does under mouse look"
        );
        assert!(
            shortcuts.contains("EscStep::FreePointer => first_person.release_mouse_look()"),
            "ui::shortcuts no longer frees the pointer on Esc"
        );
    }

    /// **The Avatar editor holds the camera at the orbit, through a mirror**
    /// (#1745): the camera reads [`crate::camera::OrbitHold`], which the
    /// mirror writes from the panel - and only when it changes, so the hold
    /// is not stamped changed every frame.
    #[test]
    fn the_avatar_editor_holds_the_orbit_through_its_mirror() {
        use crate::camera::OrbitHold;

        let mut app = App::new();
        app.init_resource::<UiPanels>()
            .init_resource::<OrbitHold>()
            .add_systems(Update, mirror_orbit_hold);
        app.update();
        assert_eq!(*app.world().resource::<OrbitHold>(), OrbitHold(false));
        app.world_mut().resource_mut::<UiPanels>().avatar = true;
        app.update();
        assert_eq!(*app.world().resource::<OrbitHold>(), OrbitHold(true));
        let stamped = app.world().resource_ref::<OrbitHold>().last_changed();
        app.update();
        assert_eq!(
            app.world().resource_ref::<OrbitHold>().last_changed(),
            stamped,
            "an unchanged hold is not written again"
        );
    }

    /// **The visitor-usable right-click is documented to visitors**
    /// (#1235 f149). `AVATAR_ROWS` is rendered outside the ownership
    /// branch; `EDITOR_ROWS` inside it. The rows must not swap sides.
    #[test]
    fn the_avatar_right_click_row_is_not_owner_gated() {
        let src = include_str!("toolbar.rs");
        let owner_heading = src
            .find("You own this world - World Editor")
            .expect("the owner heading");
        let rendered = src
            .find("AVATAR_ROWS.iter().map(")
            .expect("the avatar rows are rendered");
        assert!(
            rendered < owner_heading,
            "the avatar rows moved inside the owner-only block"
        );
        let printed: String = AVATAR_ROWS
            .iter()
            .map(|r| format!("{}\n{}\n", r.keys, r.action))
            .collect();
        for verb in ["take off", "re-seat", "wear"] {
            assert!(printed.to_lowercase().contains(verb), "{verb}: {printed}");
        }
    }

    /// #1261 f235: the account chip's label is unbounded, and it is the
    /// item the right-to-left layout protects hardest - so a long
    /// custom-domain handle spends width that Controls and Settings, at
    /// the tail of the same group, are the first to lose.
    #[test]
    fn a_long_handle_elides_to_the_part_that_names_a_person() {
        // Short enough to print whole: the overwhelmingly common case.
        assert_eq!(
            account_chip_label("alice.bsky.social"),
            "@alice.bsky.social"
        );
        // A legal ATProto handle is a domain, and a domain has no bound.
        let long = account_chip_label("someone.a-very-long-custom-domain.example");
        assert_eq!(long, "@someone…");
        assert!(long.chars().count() <= HANDLE_CHIP_MAX_CHARS);
        // Even when the first label alone is the whole problem.
        let head_only = account_chip_label(&"z".repeat(200));
        assert!(
            head_only.chars().count() <= HANDLE_CHIP_MAX_CHARS,
            "{head_only}"
        );
        assert!(head_only.starts_with('@') && head_only.ends_with('…'));
    }

    /// The width measurement must name buttons this file actually draws: it
    /// decides whether the bar folds by laying out [`folding_label`]'s words,
    /// and a label renamed in the render and not there would reserve room for
    /// a button that no longer exists - or none for one that does.
    #[test]
    fn every_measured_label_is_a_label_the_bar_draws() {
        for guest in [true, false] {
            let mut bar = Bar::new(guest);
            // The wider of the sound's two labels is the one measured.
            bar.world
                .insert_resource(crate::audio_mute::AudioMuted(true));
            let _ = bar.frame(Vec::new());
            let (_, painted) = bar.frame(Vec::new());
            for row in [Side::Left, Side::Right]
                .into_iter()
                .flat_map(|side| bar_rows(guest, side))
                .filter(|row| matches!(row.folds, Folds::First | Folds::Last))
            {
                let label = folding_label(row.item);
                assert!(
                    painted.iter().any(|t| t == label),
                    "guest {guest}: {label:?} is measured and not drawn: {painted:?}"
                );
            }
        }
    }

    /// #1261 f235, #2082: on no screen from a tablet's up do two things on an
    /// account's bar lie on each other or outside it, with unsaved work to
    /// show and without. What gives way is in the `…` menu, and what must be
    /// seen never gives way. Drawn with the app's own fonts.
    ///
    /// THE SEQUENCE: a browser window narrowed to 1024 CSS px - or 1280x720 at
    /// 125% OS scaling, or two presses of the #1259 f239 zoom. The bar is one
    /// row that does not wrap, so what had no room was painted over the
    /// toggles on the left.
    #[test]
    fn an_accounts_bar_makes_room_in_order_and_nothing_overlaps() {
        const FIRST: [&str; 4] = ["Controls", "Settings", "Diagnostics", "🔊 Sound on"];
        const LAST: [&str; 4] = ["Avatar", "Inventory", "Catalogue", "World Editor"];
        let mut folded = Vec::new();
        for unsaved in [0, 128] {
            for width in [1600.0, 1366.0, 1280.0, 1100.0, 1024.0, 960.0, 800.0, 768.0] {
                let mut bar = Bar::new(false);
                bar.ctx
                    .set_fonts(crate::ui::fonts::build_font_definitions(None));
                bar.width = width;
                let _ = bar.frame(Vec::new());
                crate::ui::drafts::pretend_unsaved(&bar.ctx, unsaved);
                let (nodes, painted) = bar.frame(Vec::new());
                let place = |label: &str| {
                    nodes
                        .iter()
                        .find(|(_, node)| is_named(node, label))
                        .and_then(|(_, node)| node.bounds())
                };
                let mut there: Vec<(String, egui::accesskit::Rect)> = Vec::new();
                for (_, node) in &nodes {
                    let named = matches!(
                        node.role(),
                        egui::accesskit::Role::Button | egui::accesskit::Role::Label
                    );
                    if let (true, Some(label), Some(at)) = (named, node.label(), node.bounds()) {
                        there.push((label.to_owned(), at));
                    }
                }
                there.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
                for pair in there.windows(2) {
                    assert!(
                        pair[0].1.x1 <= pair[1].1.x0 + 0.5,
                        "at {width}, {unsaved} unsaved: {pair:?}"
                    );
                }
                for (label, at) in &there {
                    assert!(
                        at.x0 >= 0.0 && at.x1 <= f64::from(width),
                        "{label} at {width}: {at:?}"
                    );
                }
                for label in ["Chat", "People (1)"] {
                    assert!(place(label).is_some(), "{label} at {width}");
                }
                assert_eq!(
                    painted.iter().any(|text| text.starts_with("Save")),
                    unsaved > 0,
                    "at {width}: {painted:?}"
                );
                let on_bar = |labels: [&str; 4]| {
                    let n = labels.iter().filter(|l| place(l).is_some()).count();
                    assert!(n == 0 || n == 4, "{labels:?} at {width}: {n}");
                    n == 4
                };
                let (first, last) = (on_bar(FIRST), on_bar(LAST));
                assert!(last || !first, "the building toggles go last");
                assert_eq!(place(MORE).is_some(), !first || !last, "at {width}");
                folded.push((unsaved, width, first, last));
            }
        }
        // The wide desktop shows everything, and each step is really taken.
        assert_eq!(folded[0], (0, 1600.0, true, true));
        assert!(folded.iter().any(|(.., first, last)| !first && *last));
        assert!(folded.iter().any(|(.., last)| !last), "{folded:?}");
    }

    /// **On a phone every window is still to be had** (#2141): from a small
    /// tablet's width down to the smallest phone's, signed in with a short
    /// name and with the longest the chip prints, with and without unsaved
    /// work, nothing lies over anything else or outside the screen, and what
    /// is not on the bar is in the `…` menu. The bar's right half once took
    /// the whole width, and the menu lay left of the screen's edge.
    #[test]
    fn an_accounts_bar_folds_on_a_phone_and_drops_nothing() {
        let mut folded = Vec::new();
        for handle in ["ada.example", "twenty-letter.example"] {
            for unsaved in [0, 4, 128] {
                for width in [520.0, 430.0, 390.0, 360.0, 320.0] {
                    let mut bar = Bar::new(false);
                    bar.ctx
                        .set_fonts(crate::ui::fonts::build_font_definitions(None));
                    bar.width = width;
                    bar.world
                        .resource_mut::<bevy_symbios_multiuser::auth::AtprotoSession>()
                        .handle = String::from(handle);
                    let _ = bar.frame(Vec::new());
                    crate::ui::drafts::pretend_unsaved(&bar.ctx, unsaved);
                    let _ = bar.frame(Vec::new());
                    let (nodes, painted) = bar.frame(Vec::new());
                    let at = format!("{handle} at {width}, {unsaved} unsaved");
                    let mut there: Vec<(String, egui::accesskit::Rect)> = nodes
                        .iter()
                        .filter(|(_, node)| {
                            matches!(
                                node.role(),
                                egui::accesskit::Role::Button | egui::accesskit::Role::Label
                            )
                        })
                        .filter_map(|(_, node)| Some((node.label()?.to_owned(), node.bounds()?)))
                        .collect();
                    there.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
                    for pair in there.windows(2) {
                        assert!(pair[0].1.x1 <= pair[1].1.x0 + 0.5, "{at}: {pair:?}");
                    }
                    for (label, rect) in &there {
                        assert!(
                            rect.x0 >= 0.0 && rect.x1 <= f64::from(width),
                            "{at}: {label} {rect:?}"
                        );
                    }
                    assert_eq!(
                        painted.iter().any(|text| text.starts_with("Save")),
                        unsaved > 0,
                        "{at}: {painted:?}"
                    );
                    let on_bar = |label: &str| there.iter().any(|(l, _)| l == label);
                    let mut wanted = vec![
                        "Chat",
                        "People (1)",
                        "Avatar",
                        "Inventory",
                        "Catalogue",
                        "World Editor",
                        "Controls",
                        "Settings",
                        "Diagnostics",
                        "🔊 Sound on",
                    ];
                    let chip = account_chip_label(handle);
                    wanted.push(&chip);
                    folded.push((handle, unsaved, width, on_bar("Chat"), on_bar(&chip)));
                    wanted.retain(|label| !on_bar(label));
                    let (more, _) = bar.find(MORE).unwrap_or_else(|| panic!("{at}: no menu"));
                    let _ = bar.frame(vec![click(more)]);
                    for _ in 0..3 {
                        let _ = bar.frame(Vec::new());
                    }
                    let (nodes, _) = bar.frame(Vec::new());
                    for label in wanted {
                        let listed = nodes.iter().any(|(_, node)| {
                            node.role() != egui::accesskit::Role::TextRun
                                && node.label().is_some_and(|name| name.starts_with(label))
                        });
                        assert!(listed, "{at}: {label} is nowhere");
                    }
                }
            }
        }
        // Each step is really taken, and a common phone still says who one is.
        let took = |chat: bool, name: bool| folded.iter().any(|&(.., c, n)| c == chat && n == name);
        assert!(took(true, true), "{folded:?}");
        assert!(took(false, true), "{folded:?}");
        assert!(took(false, false), "{folded:?}");
        assert!(
            folded.contains(&("ada.example", 4, 390.0, false, true)),
            "{folded:?}"
        );
    }

    /// #1260 f248: no dead tab stop where nothing is drawn.
    ///
    /// The claim under test is egui's, not ours - `Sense::interactive()`
    /// is `CLICK | DRAG`, and only an interactive rect can take focus -
    /// so asserting the sense is asserting the tab stop.
    #[test]
    fn the_healthy_anomaly_slot_is_not_a_tab_stop() {
        assert!(
            !anomaly_slot_sense(false).interactive(),
            "a healthy session reserves the slot but must not be focusable in it"
        );
        assert!(
            anomaly_slot_sense(true).senses_click(),
            "with an anomaly showing, the dot is the click-through to Diagnostics"
        );
    }

    /// **The sheet names the unstuck command** (#1240 f159). It has no key
    /// binding - there is no free key that does not collide with movement -
    /// so the sheet is the only surface that can tell anyone it exists,
    /// and being unable to move is the failure a cheat-sheet most needs to
    /// answer.
    #[test]
    fn the_global_rows_name_the_way_out_of_being_stuck() {
        let printed: String = GLOBAL_ROWS
            .iter()
            .map(|r| format!("{}\n{}\n", r.keys, r.action))
            .collect();
        assert!(printed.contains("Return to spawn"), "{printed}");
    }

    /// **The sheet names every global shortcut the app binds** (#1141).
    ///
    /// The Controls sheet is the app's one onboarding surface - it opens
    /// itself on a first run. Undo/redo shipped with #864 and was never
    /// added here, so the only place it was written down was the hover
    /// text of a button inside an editor a first-session visitor has no
    /// reason to open. Pinning the key names here means the next binding
    /// added without a row fails the suite.
    #[test]
    fn global_rows_cover_every_bound_shortcut() {
        let keys: Vec<&str> = GLOBAL_ROWS.iter().map(|r| r.keys).collect();
        for expected in [
            "Enter",
            "Esc",
            "Ctrl+S",
            "Ctrl+Z / Ctrl+Shift+Z",
            "Ctrl+plus / Ctrl+minus",
        ] {
            assert!(keys.contains(&expected), "global rows lost {expected}");
        }
        for row in GLOBAL_ROWS {
            assert!(!row.action.is_empty(), "{} row has empty action", row.keys);
        }
    }

    /// **The emote hint names words that actually gesture** (#1141).
    ///
    /// The hint exists because the feature is otherwise invisible, so a
    /// hint that named a word the keyword table no longer carries would
    /// be worse than saying nothing. Round-trips each example word back
    /// through the matcher the chat send path uses.
    #[test]
    fn the_emote_hint_names_words_that_still_gesture() {
        use crate::player::emote::Emote;
        let hint = Emote::hint_line();
        for emote in Emote::ALL {
            let word = emote.keywords()[0];
            assert!(hint.contains(word), "hint dropped {word:?}: {hint}");
            assert_eq!(
                Emote::from_text(word),
                Some(emote),
                "{word:?} is advertised but no longer gestures"
            );
        }
    }

    #[test]
    fn ground_and_air_chassis_read_distinctly() {
        // The whole point of #803: the sheet is no longer a stale union. A
        // skiff shows a handbrake; an airship shows climb/descend + strafe;
        // they must not share a row set.
        assert_ne!(
            movement_rows(PilotedChassis::Skiff).len(),
            0,
            "skiff sheet is empty"
        );
        let skiff_actions: Vec<&str> = movement_rows(PilotedChassis::Skiff)
            .iter()
            .map(|r| r.action)
            .collect();
        assert!(
            skiff_actions.iter().any(|a| a.contains("handbrake")),
            "skiff sheet lost its handbrake row"
        );
        let airship_actions: Vec<&str> = movement_rows(PilotedChassis::Airship)
            .iter()
            .map(|r| r.action)
            .collect();
        assert!(
            airship_actions.iter().any(|a| a.contains("climb")),
            "airship sheet lost its climb/descend row"
        );
    }

    // ---- Guest viewing, slice A3 (#1968) ----

    /// **The one panel policy** (#1968): a guest is refused exactly the four
    /// panels that speak, meet, dress or own as an account, plus the World
    /// Editor with a guest's reason; the Catalogue, Settings, Controls,
    /// Diagnostics and the audio pop-out stay open; and an account is
    /// refused nothing here - its World Editor ownership gate is not this
    /// function's. Each refusal says it is a guest's and how to stop being
    /// one, in words the vocabulary scans allow.
    #[test]
    fn the_panel_policy_refuses_a_guest_the_account_panels_and_nobody_else_anything() {
        use crate::ui::layout::UiWindow;
        let all = EVERY_WINDOW;
        let refused_for_a_guest = [
            UiWindow::Chat,
            UiWindow::People,
            UiWindow::Avatar,
            UiWindow::Inventory,
            UiWindow::WorldEditor,
            UiWindow::NewWorld,
            UiWindow::NewAvatar,
        ];
        let mut reasons = Vec::new();
        for panel in all {
            assert_eq!(
                panel_refusal(panel, false),
                None,
                "{panel:?} for an account"
            );
            match panel_refusal(panel, true) {
                Some(why) => {
                    assert!(refused_for_a_guest.contains(&panel), "{panel:?} refused");
                    assert!(
                        why.starts_with("A guest") || why.contains("sign in"),
                        "{why}"
                    );
                    assert!(why.contains("sign in"), "{panel:?} names no way out: {why}");
                    for word in ["room", "PDS", "record", "DID"] {
                        assert!(!why.contains(word), "{panel:?} says {word}: {why}");
                    }
                    reasons.push(why);
                }
                None => assert!(!refused_for_a_guest.contains(&panel), "{panel:?} open"),
            }
        }
        reasons.sort_unstable();
        reasons.dedup();
        assert_eq!(
            reasons.len(),
            refused_for_a_guest.len(),
            "two panels share a reason"
        );
        // The World Editor's guest reason is not the visitor's ownership
        // sentence, whose "when you're home" a guest has no home for.
        assert!(
            !panel_refusal(UiWindow::WorldEditor, true)
                .unwrap()
                .contains("home")
        );
    }

    /// The run condition the four refused windows are registered under
    /// answers exactly as the policy does, with and without a visit.
    #[test]
    fn the_window_run_condition_is_the_panel_policy() {
        use crate::ui::layout::UiWindow;
        use bevy::ecs::system::RunSystemOnce;
        for guest in [false, true] {
            let mut world = World::new();
            if guest {
                world.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(5)));
            }
            for panel in [
                UiWindow::Chat,
                UiWindow::People,
                UiWindow::Avatar,
                UiWindow::Inventory,
                UiWindow::Catalogue,
            ] {
                let runs = world
                    .run_system_once(panel_allowed(panel))
                    .expect("the condition runs");
                assert_eq!(
                    runs,
                    panel_refusal(panel, guest).is_none(),
                    "{panel:?} guest {guest}"
                );
            }
        }
    }

    /// Every [`UiWindow`](crate::ui::layout::UiWindow). The match in
    /// [`window_system`] is exhaustive, so a window added to the enum does
    /// not compile until it is placed there - and this list sits beside it.
    const EVERY_WINDOW: [crate::ui::layout::UiWindow; 13] = {
        use crate::ui::layout::UiWindow::*;
        [
            Chat,
            People,
            Avatar,
            Inventory,
            Catalogue,
            WorldEditor,
            Diagnostics,
            AudioEditor,
            Controls,
            Settings,
            NewWorld,
            NewAvatar,
            Journal,
        ]
    };

    /// The system that draws `window`, as `lib.rs` registers it, or `None`
    /// for the audio pop-out, which has none of its own: the World Editor
    /// and the Avatar editor draw it (`ui::room::audio`), so it closes with
    /// them.
    fn window_system(window: crate::ui::layout::UiWindow) -> Option<&'static str> {
        use crate::ui::layout::UiWindow;
        match window {
            UiWindow::Chat => Some("ui::chat::chat_ui"),
            UiWindow::People => Some("ui::people::people_ui"),
            UiWindow::Avatar => Some("ui::avatar::avatar_ui"),
            UiWindow::Inventory => Some("ui::inventory::inventory_ui"),
            UiWindow::Catalogue => Some("ui::catalogue::catalogue_ui"),
            UiWindow::WorldEditor => Some("ui::room::room_admin_ui"),
            UiWindow::Diagnostics => Some("ui::diagnostics::diagnostics_ui"),
            UiWindow::AudioEditor => None,
            UiWindow::Controls => Some("ui::toolbar::controls_hint_ui"),
            UiWindow::Settings => Some("ui::settings::settings_ui"),
            UiWindow::NewWorld => Some("ui::new_world::new_world_ui"),
            UiWindow::NewAvatar => Some("ui::new_avatar::new_avatar_ui"),
            UiWindow::Journal => Some("ui::journal::journal_ui"),
        }
    }

    /// **Every refused window is registered under its own run condition**
    /// (#1968), read off `lib.rs`'s code with its comments and strings
    /// blanked: the toolbar refusing a toggle is one route, and a window
    /// that ran for a guest whenever any other route set its flag would put
    /// the panel on screen anyway - the Avatar editor's live-body edits
    /// included. Driven by [`panel_refusal`] over every window, so a window
    /// the policy one day refuses is held to the same rule without this test
    /// naming it. Whitespace is dropped so rustfmt's line breaks do not
    /// matter.
    #[test]
    fn every_refused_window_runs_only_where_the_policy_allows_it() {
        use crate::ui::layout::UiWindow;
        let lib: String =
            crate::ui::fonts::glyph_coverage_tests::code_only(include_str!("../lib.rs"))
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
        let mut gated = 0;
        for window in EVERY_WINDOW {
            let system = window_system(window);
            if let Some(system) = system {
                assert!(lib.contains(system), "{system} is not registered in lib.rs");
            }
            if panel_refusal(window, true).is_none() {
                continue;
            }
            // Exempt: the World Editor's window is owner-gated inside its
            // system. `room_admin_ui` returns before drawing anything without
            // a session, or for an account that does not own the world it
            // stands in, and a guest has neither. Its toolbar toggle carries
            // the guest's reason; the window needs no run condition.
            if window == UiWindow::WorldEditor {
                continue;
            }
            let system = system
                .unwrap_or_else(|| panic!("{window:?} is refused but has no system to gate here"));
            let condition = format!(
                "{system}.run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::{window:?}))"
            );
            assert!(
                lib.contains(&condition),
                "{system} is not gated on {window:?}"
            );
            gated += 1;
        }
        assert!(
            gated > 0,
            "the policy refuses a guest nothing a window draws"
        );
        // The held-gift dialog opens the Inventory, so it asks the same.
        let offers = lib
            .split("ui::people::incoming_offer_ui")
            .nth(1)
            .expect("the offer dialog is registered");
        let offers = &offers[..offers
            .find("ui::avatar::avatar_ui")
            .expect("then the avatar")];
        assert!(
            offers.contains(".run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::Inventory))"),
            "the offer dialog is not gated on the Inventory: {offers}"
        );
    }

    /// **A guest's bar opens with where they are** (#2078): the world's name
    /// and who made it, each cut to a length the bar can hold, and never an
    /// elided identifier.
    #[test]
    fn the_place_names_the_world_and_who_made_it() {
        for (name, owner, want) in [
            (
                Some("Ashmere"),
                Some("@reeve-ai.bsky.social"),
                ("Ashmere", Some("by @reeve-ai")),
            ),
            (Some("Ashmere"), Some("did:plc:x7q3k…"), ("Ashmere", None)),
            (Some("Ashmere"), None, ("Ashmere", None)),
            (None, Some("@alice.bsky.social"), ("@alice's world", None)),
            (None, Some("did:plc:x7q3k…"), (NAMELESS_PLACE, None)),
            (None, Some("@"), (NAMELESS_PLACE, None)),
            (None, None, (NAMELESS_PLACE, None)),
        ] {
            let (place, whose) = place_label(name, owner);
            assert_eq!(
                (place.as_str(), whose.as_deref()),
                want,
                "{name:?} {owner:?}"
            );
        }
        let (place, whose) =
            place_label(Some(&"n".repeat(90)), Some(&format!("@{}", "z".repeat(90))));
        assert_eq!(place.chars().count(), PLACE_NAME_MAX_CHARS);
        assert!(
            place.ends_with('…') && whose.unwrap().chars().count() <= HANDLE_CHIP_MAX_CHARS + 4
        );
    }

    /// The People toggle counts everyone in the world, self included, capped
    /// like every badge, and the widest count fits the width the bar
    /// reserves for it.
    #[test]
    fn the_people_toggle_counts_everyone_here() {
        for (peers, signed_in, want) in [
            (0, false, "People (0)"),
            (0, true, "People (1)"),
            (3, true, "People (4)"),
            (3, false, "People (3)"),
            (200, true, "People (99+)"),
        ] {
            assert_eq!(people_label(peers, signed_in), want, "{peers} {signed_in}");
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::ui::fonts::build_font_definitions(None));
        let mut width = 0.0;
        for _ in 0..2 {
            let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
                // The button itself, without the gap after it.
                width = button_width(ui, &people_label(200, true)) - ui.spacing().item_spacing.x;
            });
        }
        assert!(
            width > 0.0 && width <= PEOPLE_TOGGLE_WIDTH,
            "{width} wide against the reserved {PEOPLE_TOGGLE_WIDTH}"
        );
    }

    /// **Both bars come from one list** (#2078): each thing stands on a bar
    /// once, a guest's has the few a visitor can use, and an account's lost
    /// none of its own.
    #[test]
    fn a_guests_bar_and_an_accounts_come_from_one_list() {
        let items = |guest| -> Vec<BarItem> {
            [Side::Left, Side::Right]
                .into_iter()
                .flat_map(|side| bar_rows(guest, side))
                .map(|row| row.item)
                .collect()
        };
        for guest in [true, false] {
            let all = items(guest);
            for (n, item) in all.iter().enumerate() {
                assert!(!all[n + 1..].contains(item), "{item:?} stands twice");
            }
        }
        for item in [
            BarItem::Place,
            BarItem::Places,
            BarItem::Sound,
            BarItem::Controls,
            BarItem::OwnLand,
        ] {
            assert!(items(true).contains(&item), "{item:?}");
        }
        for item in [
            BarItem::Chat,
            BarItem::Diagnostics,
            BarItem::Link,
            BarItem::Account,
            BarItem::Save,
        ] {
            assert!(!items(true).contains(&item), "{item:?} on a guest's bar");
            assert!(items(false).contains(&item), "{item:?}");
        }
        for row in BAR
            .iter()
            .filter(|row| matches!(row.folds, Folds::First | Folds::Last))
        {
            assert!(
                !folding_label(row.item).is_empty(),
                "{:?} is not measured",
                row.item
            );
        }
    }

    /// **A small screen folds a guest's bar and drops nothing** (#2078): on
    /// a phone's width the world's name and the way to a land of one's own
    /// still stand, inside the screen, and the rest is one press away.
    #[test]
    fn a_guests_bar_folds_on_a_phone_and_drops_nothing() {
        let mut bar = Bar::new(true);
        bar.ctx
            .set_fonts(crate::ui::fonts::build_font_definitions(None));
        bar.width = 390.0;
        let _ = bar.frame(Vec::new());
        let (nodes, _) = bar.frame(Vec::new());
        for label in [NAMELESS_PLACE, GET_OWN_LAND, "…"] {
            let at = nodes
                .iter()
                .find(|(_, node)| is_named(node, label))
                .and_then(|(_, node)| node.bounds())
                .unwrap_or_else(|| panic!("no {label}"));
            assert!(at.x0 >= 0.0 && at.x1 <= 390.0, "{label} at {at:?}");
        }
        let (more, _) = bar.find("…").expect("the fold");
        let _ = bar.frame(vec![click(more)]);
        for _ in 0..3 {
            let _ = bar.frame(Vec::new());
        }
        let (nodes, _) = bar.frame(Vec::new());
        for label in ["Places", "🔊 Sound on", "Controls", "Settings"] {
            // A list inside the menu carries its arrow behind its name.
            let there = nodes.iter().any(|(_, node)| {
                node.role() != egui::accesskit::Role::TextRun
                    && node.label().is_some_and(|name| name.starts_with(label))
            });
            assert!(there, "{label} is nowhere");
        }
    }

    /// One frame of the REAL `toolbar_ui` and what it left: the AccessKit
    /// tree, the painted text, and the frame's world.
    struct Bar {
        world: World,
        ctx: egui::Context,
        frame: u32,
        /// The screen's width, in points.
        width: f32,
    }

    impl Bar {
        /// A bar in `did:plc:host`'s world, for a guest or for an account.
        fn new(guest: bool) -> Self {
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
            ctx.all_styles_mut(|style| {
                style.interaction.tooltip_delay = 0.0;
                style.interaction.tooltip_grace_time = 0.0;
            });
            world.init_resource::<UiPanels>();
            world.insert_resource(crate::audio_mute::AudioMuted(false));
            world.init_resource::<InvariantRegistry>();
            world.init_resource::<ChatHistory>();
            world.init_resource::<crate::ui::diagnostics::DiagTab>();
            world.init_resource::<crate::ui::layout::PanelFreeRect>();
            // Never connected: the phase a guest's link sits in for good.
            world.init_resource::<crate::network::LinkState>();
            world.init_resource::<BskyProfileCache>();
            world.init_resource::<crate::boot_params::ClipboardQueue>();
            world.init_resource::<crate::player::PlayerMoveRequest>();
            world.init_resource::<crate::ui::travel::WorldNames>();
            world.init_resource::<bevy::pbr::wireframe::WireframeConfig>();
            world.insert_resource(CurrentRoomDid(String::from("did:plc:host")));
            if guest {
                world.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(9)));
            } else {
                world.insert_resource(crate::ui::room::placement_focus_tests::session(
                    "did:plc:visitor",
                ));
            }
            Self {
                world,
                ctx,
                frame: 0,
                width: 1600.0,
            }
        }

        /// Run one frame with `events`; the AccessKit nodes and the painted
        /// text it produced.
        fn frame(&mut self, events: Vec<egui::Event>) -> (Vec<AkNode>, Vec<String>) {
            let (nodes, galleys) = self.frame_galleys(events);
            (nodes, galleys.into_iter().map(|g| g.text).collect())
        }

        /// [`Self::frame`], with each painted text's laid-out shape.
        fn frame_galleys(&mut self, events: Vec<egui::Event>) -> (Vec<AkNode>, Vec<Painted>) {
            use bevy::ecs::system::RunSystemOnce;
            fn texts(shape: &egui::Shape, out: &mut Vec<Painted>) {
                match shape {
                    egui::Shape::Text(text) => out.push(Painted {
                        text: text.galley.text().to_string(),
                        rows: text.galley.rows.len(),
                        width: text.galley.size().x,
                    }),
                    egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| texts(s, out)),
                    _ => {}
                }
            }
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(self.width, 600.0),
                )),
                time: Some(f64::from(self.frame) / 60.0),
                events,
                ..Default::default()
            };
            self.frame += 1;
            let world = &mut self.world;
            let output = self.ctx.run_headless(input, |_| {
                world
                    .run_system_once(toolbar_ui)
                    .expect("the toolbar draws");
            });
            let mut painted = Vec::new();
            output
                .shapes
                .iter()
                .for_each(|clipped| texts(&clipped.shape, &mut painted));
            let nodes = output
                .platform_output
                .accesskit_update
                .map(|update| update.nodes)
                .unwrap_or_default();
            (nodes, painted)
        }

        /// The node labelled `label` on a fresh frame, skipping text runs.
        fn find(&mut self, label: &str) -> Option<AkNode> {
            self.frame(Vec::new())
                .0
                .into_iter()
                .find(|(_, node)| is_named(node, label))
        }
    }

    /// One AccessKit node with its id.
    type AkNode = (egui::accesskit::NodeId, egui::accesskit::Node);

    /// One painted text, with the rows it was laid out in and its width.
    struct Painted {
        text: String,
        rows: usize,
        width: f32,
    }

    /// Whether `node` is the widget named `label`, not a text run inside it.
    fn is_named(node: &egui::accesskit::Node, label: &str) -> bool {
        node.label() == Some(label) && node.role() != egui::accesskit::Role::TextRun
    }

    /// Whether the widget named `label` among `nodes` is enabled.
    fn enabled(nodes: &[AkNode], label: &str) -> bool {
        nodes
            .iter()
            .find(|(_, node)| is_named(node, label))
            .map(|(_, node)| !node.is_disabled())
            .unwrap_or_else(|| panic!("no {label}"))
    }

    fn click(target: egui::accesskit::NodeId) -> egui::Event {
        egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node: target,
            data: None,
        })
    }

    /// **What a guest's bar shows** (#1968, #2078), drawn by the real
    /// `toolbar_ui` and read as a person reads it: where they are, other
    /// places, the sound's state, the keys, Settings behind its wheel and the
    /// way to a land of their own - and none of the panels that take an
    /// account, nor a red "Offline". The world's menu offers its link, Return
    /// to spawn, the Catalogue, Feedback, the way to sign in and Leave,
    /// painting what the sign-in item does because a menu shows no hover
    /// (#1336); and Leave ends the visit through the unsaved-edits guard. The
    /// account's bar is the control: its toggles live, and its connection
    /// chip says Offline.
    #[test]
    fn a_guests_bar_has_what_a_visitor_can_use_and_nothing_else() {
        let mut account = Bar::new(false);
        let _ = account.frame(Vec::new());
        let (nodes, painted) = account.frame(Vec::new());
        for label in [
            "Chat",
            "People (1)",
            "Avatar",
            "Inventory",
            "Catalogue",
            "Diagnostics",
            "Settings",
            "Controls",
            "🔊 Sound on",
        ] {
            assert!(enabled(&nodes, label), "the account's {label} is live");
        }
        assert!(painted.iter().any(|t| t == "Offline"), "{painted:?}");
        assert!(!painted.iter().any(|t| t == GET_OWN_LAND), "{painted:?}");

        let mut bar = Bar::new(true);
        let _ = bar.frame(Vec::new());
        let (nodes, painted) = bar.frame(Vec::new());
        for label in [
            NAMELESS_PLACE,
            "Places",
            "🔊 Sound on",
            "Controls",
            "Settings",
            GET_OWN_LAND,
        ] {
            assert!(enabled(&nodes, label), "a guest's {label}");
        }
        for gone in [
            "Chat",
            "People",
            "Avatar",
            "Inventory",
            "World Editor",
            "Diagnostics",
            "Offline",
        ] {
            assert!(
                !painted.iter().any(|t| t.starts_with(gone)),
                "{gone} on a guest's bar: {painted:?}"
            );
        }

        // The sound says what is, and a press turns it.
        let (sound, _) = bar.find("🔊 Sound on").expect("the sound");
        let _ = bar.frame(vec![click(sound)]);
        assert!(bar.world.resource::<crate::audio_mute::AudioMuted>().0);
        assert!(bar.find("🔇 Sound off").is_some());

        // The chip's menu.
        let (chip, _) = bar.find(NAMELESS_PLACE).expect("the guest's menu");
        let _ = bar.frame(vec![click(chip)]);
        let mut painted = Vec::new();
        for _ in 0..3 {
            painted = bar.frame(Vec::new()).1;
        }
        for item in [
            "Visiting as a guest",
            GUEST_CHIP_NOTE,
            "Current world: did:plc:host",
            "Copy Landmark Link",
            "Return to spawn",
            "Look through the Catalogue",
            "Sign in to build, chat and be seen",
            GUEST_SIGN_IN_NOTE,
            "Leave",
        ] {
            assert!(
                painted.iter().any(|t| t.contains(item)),
                "the guest menu lacks {item}: {painted:?}"
            );
        }
        assert!(
            painted.iter().any(|t| t.starts_with("Feedback")),
            "{painted:?}"
        );
        // The chip claims only what a guest never keeps (#1968).
        assert!(
            !painted.iter().any(|t| t.contains("Nothing you do here")),
            "{painted:?}"
        );
        // Neither of the account's own doors.
        for item in ["Log out", "Travel to my world"] {
            assert!(!painted.iter().any(|t| t == item), "{item}: {painted:?}");
        }
        // No body yet, so the link waits - and says so on the menu itself.
        assert!(
            painted
                .iter()
                .any(|t| t.contains(crate::ui::diagnostics::LANDMARK_LINK_WAITING)),
            "{painted:?}"
        );

        assert!(!bar.world.contains_resource::<UnsavedGuard>());
        let (leave, _) = bar.find("Leave").expect("Leave is in the open menu");
        let _ = bar.frame(vec![click(leave)]);
        let guard = bar
            .world
            .get_resource::<UnsavedGuard>()
            .expect("Leave raised the guard");
        assert!(
            matches!(guard.action, GuardedAction::Logout),
            "{:?}",
            guard.action
        );
    }

    /// **A guest's sign-in remembers the spot and ends the visit as Leave
    /// does** (#1971). Clicking "Sign in to build, chat and be seen" puts
    /// [`GuestSignIn`](crate::guest::GuestSignIn) in the world with the
    /// world in hand and the pose Copy Landmark Link writes, and raises the same
    /// unsaved-edits guard with `Logout` that Leave raises, whose proceed
    /// opens the sign-in screen
    /// (`unsaved_guard::tests::a_guests_sign_in_passes_the_guard_with_its_spot`).
    /// The menu paints what the item now does.
    #[test]
    fn a_guests_sign_in_remembers_the_spot_and_leaves_as_leave_does() {
        let mut bar = Bar::new(true);
        let tf = Transform::from_xyz(-7.0, 41.5, 230.25)
            .with_rotation(Quat::from_rotation_y((-60f32).to_radians()));
        bar.world.spawn((tf, LocalPlayer));
        // The visit's bests ride along (#1994).
        let mut bests = crate::play::best::BestTimes::default();
        bests.record(
            crate::play::best::Board::Course,
            "did:plc:host",
            "Dune Loop",
            83_412,
        );
        bar.world.insert_resource(bests.clone());
        let _ = bar.frame(Vec::new());
        let (chip, _) = bar.find(NAMELESS_PLACE).expect("the guest's menu");
        let _ = bar.frame(vec![click(chip)]);
        let mut painted = Vec::new();
        for _ in 0..3 {
            painted = bar.frame(Vec::new()).1;
        }
        assert!(
            painted.iter().any(|t| t.contains(GUEST_SIGN_IN_NOTE)),
            "{painted:?}"
        );
        assert!(!bar.world.contains_resource::<crate::guest::GuestSignIn>());
        let (sign_in, _) = bar
            .find("Sign in to build, chat and be seen")
            .expect("the sign-in item is in the open menu");
        let _ = bar.frame(vec![click(sign_in)]);
        let remembered = bar
            .world
            .get_resource::<crate::guest::GuestSignIn>()
            .expect("the sign-in remembered the spot")
            .clone();
        let (pos, yaw) = crate::boot_params::landmark_pose(&tf);
        assert_eq!(
            remembered,
            crate::guest::GuestSignIn {
                room_did: "did:plc:host".into(),
                pos: Some(crate::boot_params::TargetPos {
                    x: pos.x,
                    y: Some(pos.y),
                    z: pos.z,
                }),
                yaw_deg: Some(yaw),
                own_land: false,
                best_times: bests,
                journal: crate::journal::Journal::default(),
            }
        );
        assert!((yaw + 60.0).abs() < 1e-3, "yaw {yaw}");
        let guard = bar
            .world
            .get_resource::<UnsavedGuard>()
            .expect("the sign-in raised the guard");
        assert!(
            matches!(guard.action, GuardedAction::Logout),
            "{:?}",
            guard.action
        );
    }

    /// **"Get your own land" goes there** (#2078): one press on the bar ends
    /// the visit as Leave does, and the sign-in screen it opens leads to the
    /// account's own land - its field blank - and not back to this spot.
    #[test]
    fn get_your_own_land_signs_in_to_ones_own() {
        let mut bar = Bar::new(true);
        let _ = bar.frame(Vec::new());
        let (own, _) = bar.find(GET_OWN_LAND).expect("the way to one's own land");
        let _ = bar.frame(vec![click(own)]);
        let sign_in = bar
            .world
            .get_resource::<crate::guest::GuestSignIn>()
            .expect("the sign-in is remembered");
        assert!(sign_in.own_land);
        assert_eq!(sign_in.destination(), "");
        assert!(matches!(
            bar.world.resource::<UnsavedGuard>().action,
            GuardedAction::Logout
        ));
    }

    /// **"Take a photo" is in both chips' menus, and says why it waits**
    /// (#1972, owner decision 14 for the guest's). Drawn by the real bar and
    /// read off the open menu: before the body has spawned, while travelling,
    /// while the world is rebuilt and under the unsaved-edits dialog the entry
    /// is disabled with its reason painted - a menu shows no hover (#1336) -
    /// and with nothing in the way a click starts photo mode.
    #[test]
    fn both_chip_menus_offer_a_photo_and_paint_why_it_waits() {
        use crate::state::{TravelPhase, TravelingTo};
        fn open_menu(bar: &mut Bar, chip_label: &str) -> (Vec<AkNode>, Vec<String>) {
            let _ = bar.frame(Vec::new());
            let (chip, _) = bar.find(chip_label).expect("the chip");
            let _ = bar.frame(vec![click(chip)]);
            let mut last = (Vec::new(), Vec::new());
            for _ in 0..3 {
                last = bar.frame(Vec::new());
            }
            last
        }
        let photo = crate::ui::photo::TAKE_A_PHOTO;
        let travelling = |phase| TravelingTo {
            target_did: "did:plc:elsewhere".into(),
            target_pos: None,
            target_label: None,
            phase,
        };
        for guest in [true, false] {
            let chip_label = if guest { NAMELESS_PLACE } else { "@alice" };

            // No body yet.
            let mut bar = Bar::new(guest);
            let (nodes, painted) = open_menu(&mut bar, chip_label);
            assert!(!enabled(&nodes, photo), "guest {guest}: live with no body");
            assert!(
                painted.iter().any(|t| t == crate::ui::photo::NO_BODY_YET),
                "guest {guest}: {painted:?}"
            );

            // A body, and each thing in the way.
            for (what, why, setup) in [
                (
                    "travelling",
                    "Not while travelling",
                    Box::new(move |world: &mut World| {
                        world.insert_resource(travelling(TravelPhase::Fetching));
                    }) as Box<dyn Fn(&mut World)>,
                ),
                (
                    "rebuilding",
                    crate::state::WORLD_REBUILDING_REASON,
                    Box::new(move |world: &mut World| {
                        world.insert_resource(travelling(TravelPhase::Rebuilding));
                    }),
                ),
                (
                    "under the dialog",
                    "Answer the open dialog first",
                    Box::new(move |world: &mut World| {
                        world.insert_resource(UnsavedGuard::new(GuardedAction::Logout));
                    }),
                ),
                (
                    "with the gateway's list open",
                    "Close the gateway's list",
                    Box::new(move |world: &mut World| {
                        world.insert_resource(crate::ui::gateway::GatewayPicker::default());
                    }),
                ),
                (
                    "with a photo in hand",
                    "A photo is already in hand",
                    Box::new(move |world: &mut World| {
                        world.insert_resource(crate::ui::photo::PhotoMode::Preview);
                    }),
                ),
            ] {
                let mut bar = Bar::new(guest);
                bar.world
                    .spawn((Transform::from_xyz(1.0, 2.0, 3.0), LocalPlayer));
                setup(&mut bar.world);
                let (nodes, painted) = open_menu(&mut bar, chip_label);
                assert!(!enabled(&nodes, photo), "guest {guest}: live while {what}");
                assert!(
                    painted.iter().any(|t| t.starts_with(why)),
                    "guest {guest}, {what}: {painted:?}"
                );
            }

            // Nothing in the way: a click starts photo mode.
            let mut bar = Bar::new(guest);
            bar.world
                .spawn((Transform::from_xyz(1.0, 2.0, 3.0), LocalPlayer));
            let (nodes, _) = open_menu(&mut bar, chip_label);
            assert!(enabled(&nodes, photo), "guest {guest}");
            assert!(!bar.world.contains_resource::<crate::ui::photo::PhotoMode>());
            let (take, _) = bar.find(photo).expect("the entry is in the open menu");
            let _ = bar.frame(vec![click(take)]);
            assert_eq!(
                bar.world.get_resource::<crate::ui::photo::PhotoMode>(),
                Some(&crate::ui::photo::PhotoMode::Framing),
                "guest {guest}: the click did not start photo mode"
            );
        }
    }

    /// **"Courses and hunts" is in both chips' menus, only where there is a
    /// course or a hunt** (#2013): "Go to the start of" each course a zone
    /// of runs, greyed with its reason painted while no start of it stands
    /// or the ground is still building; "Start ... over" each hunt, greyed
    /// while nothing of it is found. A click sends the body to the spot
    /// before the start, or asks for the hunt to start over - and an open
    /// menu with nothing clicked stamps neither request (#1338).
    #[test]
    fn both_chip_menus_go_to_a_start_and_start_a_hunt_over() {
        use crate::play::geometry::ZoneVolume;
        use crate::play::runtime::PlayResets;
        use crate::play::{HuntProgress, PlayProgress, PlayZone};
        use crate::player::{PlayerMove, PlayerMoveRequest};

        fn open_submenu(bar: &mut Bar, chip_label: &str) -> (Vec<AkNode>, Vec<String>) {
            let _ = bar.frame(Vec::new());
            let (chip, _) = bar.find(chip_label).expect("the chip");
            let _ = bar.frame(vec![click(chip)]);
            for _ in 0..3 {
                let _ = bar.frame(Vec::new());
            }
            let (sub, _) = bar.find(SUBMENU).expect("the submenu's button");
            let _ = bar.frame(vec![click(sub)]);
            let mut last = (Vec::new(), Vec::new());
            for _ in 0..3 {
                last = bar.frame(Vec::new());
            }
            last
        }
        fn zone(world: &mut World, course: &str, role: crate::pds::ZoneRole, z: f32) {
            world.spawn((
                PlayZone {
                    course: course.into(),
                    role,
                    order: 1,
                    vehicles: crate::pds::ZoneVehicles::Any,
                    volume: ZoneVolume {
                        shape: crate::pds::ZoneShape::Box,
                        size: Vec3::new(6.0, 4.0, 2.0),
                    },
                },
                GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
            ));
        }
        fn playable(bar: &mut Bar, terrain: bool) {
            let world = &mut bar.world;
            world.spawn((Transform::from_xyz(0.0, 1.0, -30.0), LocalPlayer));
            world.init_resource::<PlayResets>();
            if terrain {
                world.insert_resource(crate::terrain::FinishedHeightMap(
                    bevy_symbios_ground::HeightMap::new(33, 33, 2.0),
                    None,
                ));
            }
            zone(world, "Ridge", crate::pds::ZoneRole::Start, 0.0);
            zone(world, "Ridge", crate::pds::ZoneRole::Gate, 20.0);
            zone(world, "Ridge", crate::pds::ZoneRole::Finish, 40.0);
            // A course whose start does not stand.
            zone(world, "Dune", crate::pds::ZoneRole::Finish, 50.0);
            // A course with no finish: it cannot be run (critic, #2013).
            zone(world, "Mesa", crate::pds::ZoneRole::Start, 70.0);
            world.insert_resource(PlayProgress {
                run: None,
                hunts: vec![
                    HuntProgress {
                        hunt: "Seeds".into(),
                        found: 2,
                        pieces: 5,
                        seconds: 10.0,
                        complete: false,
                    },
                    HuntProgress {
                        hunt: "Gems".into(),
                        found: 0,
                        pieces: 3,
                        seconds: 0.0,
                        complete: false,
                    },
                ],
                timers: Vec::new(),
            });
        }
        // egui names a submenu's button with its arrow.
        const SUBMENU: &str = "Courses and hunts \u{23f5}";
        let ridge = "Go to the start of Ridge";
        let dune = "Go to the start of Dune";
        let mesa = "Go to the start of Mesa";
        let seeds = "Start Seeds over";
        let gems = "Start Gems over";
        for guest in [true, false] {
            let chip_label = if guest { NAMELESS_PLACE } else { "@alice" };

            // A world with no course and no hunt: no submenu.
            let mut bar = Bar::new(guest);
            bar.world
                .spawn((Transform::from_xyz(1.0, 2.0, 3.0), LocalPlayer));
            let _ = bar.frame(Vec::new());
            let (chip, _) = bar.find(chip_label).expect("the chip");
            let _ = bar.frame(vec![click(chip)]);
            for _ in 0..3 {
                let _ = bar.frame(Vec::new());
            }
            assert!(
                bar.find("Return to spawn").is_some() && bar.find(SUBMENU).is_none(),
                "guest {guest}: a submenu with nothing in it"
            );

            // The ground still building: every item greyed, and why.
            let mut bar = Bar::new(guest);
            playable(&mut bar, false);
            let (nodes, painted) = open_submenu(&mut bar, chip_label);
            for item in [ridge, seeds] {
                assert!(!enabled(&nodes, item), "guest {guest}: {item}");
            }
            assert!(
                painted
                    .iter()
                    .any(|t| t == "The ground is still being built."),
                "guest {guest}: {painted:?}"
            );

            // Ready: a course with a start and a hunt with finds are live.
            let mut bar = Bar::new(guest);
            playable(&mut bar, true);
            let ticks = |bar: &Bar| {
                (
                    bar.world
                        .get_resource_change_ticks::<PlayerMoveRequest>()
                        .expect("the request")
                        .changed,
                    bar.world
                        .get_resource_change_ticks::<PlayResets>()
                        .expect("the resets")
                        .changed,
                )
            };
            let before = ticks(&bar);
            let (nodes, painted) = open_submenu(&mut bar, chip_label);
            assert_eq!(ticks(&bar), before, "guest {guest}: an open menu stamped");
            assert!(enabled(&nodes, ridge), "guest {guest}");
            assert!(!enabled(&nodes, dune), "guest {guest}");
            assert!(!enabled(&nodes, mesa), "guest {guest}");
            assert!(enabled(&nodes, seeds), "guest {guest}");
            assert!(!enabled(&nodes, gems), "guest {guest}");
            for reason in [NO_START_STANDS, NO_FINISH_STANDS, NOTHING_FOUND_YET] {
                assert!(
                    painted.iter().any(|t| t == reason),
                    "guest {guest}: {reason} in {painted:?}"
                );
            }
            let (go, _) = bar.find(ridge).expect("the course's item");
            let _ = bar.frame(vec![click(go)]);
            let Some(PlayerMove::GoToFacing { at, facing, .. }) =
                bar.world.resource::<PlayerMoveRequest>().pending()
            else {
                panic!("guest {guest}: the click sent the body nowhere");
            };
            assert!(
                facing.abs_diff_eq(Vec3::Z, 1e-4) && at.z < -1.0,
                "guest {guest}: before the start, facing the gate: {at} {facing}"
            );
            assert_eq!(
                bar.world.resource::<PlayResets>().pending_courses(),
                ["Ridge".to_owned()],
                "guest {guest}: the games listening to it start over (#2020)"
            );

            let mut bar = Bar::new(guest);
            playable(&mut bar, true);
            let _ = open_submenu(&mut bar, chip_label);
            let (again, _) = bar.find(seeds).expect("the hunt's item");
            let _ = bar.frame(vec![click(again)]);
            assert_eq!(
                bar.world.resource::<PlayResets>().pending(),
                ["Seeds".to_owned()],
                "guest {guest}"
            );

            // #2020: a world with a game and nothing else has the submenu,
            // and "Start <game> over" asks for the game to start over;
            // greyed while the ground is still building.
            let games = |names: &[&str]| {
                crate::play::rules::RulesState::of(
                    &names
                        .iter()
                        .map(|name| ((*name).to_owned(), crate::pds::RulesParams::default()))
                        .collect(),
                )
            };
            for terrain in [false, true] {
                let mut bar = Bar::new(guest);
                bar.world
                    .spawn((Transform::from_xyz(1.0, 2.0, 3.0), LocalPlayer));
                bar.world.init_resource::<PlayResets>();
                bar.world.insert_resource(games(&["Garden"]));
                if terrain {
                    bar.world.insert_resource(crate::terrain::FinishedHeightMap(
                        bevy_symbios_ground::HeightMap::new(33, 33, 2.0),
                        None,
                    ));
                }
                let (nodes, _) = open_submenu(&mut bar, chip_label);
                let garden = "Start Garden over";
                assert_eq!(enabled(&nodes, garden), terrain, "guest {guest}");
                if terrain {
                    let (again, _) = bar.find(garden).expect("the game's item");
                    let _ = bar.frame(vec![click(again)]);
                    assert_eq!(
                        bar.world.resource::<PlayResets>().pending(),
                        ["Garden".to_owned()],
                        "guest {guest}"
                    );
                }
            }
            // A game of a hunt's name stands for both: one item, live though
            // nothing of the hunt is found.
            let mut bar = Bar::new(guest);
            playable(&mut bar, true);
            bar.world.insert_resource(games(&["Gems"]));
            let (nodes, _) = open_submenu(&mut bar, chip_label);
            assert_eq!(
                nodes
                    .iter()
                    .filter(|(_, node)| is_named(node, gems))
                    .count(),
                1,
                "guest {guest}"
            );
            assert!(enabled(&nodes, gems), "guest {guest}");

            // #2021: a course whose every start a game hides is not
            // offered; a start no game hides brings it back.
            let hidden_start = |second_start: Option<f32>| {
                let mut bar = Bar::new(guest);
                playable(&mut bar, true);
                let start = bar
                    .world
                    .query::<(Entity, &PlayZone)>()
                    .iter(&bar.world)
                    .find(|(_, zone)| {
                        zone.course == "Ridge" && zone.role == crate::pds::ZoneRole::Start
                    })
                    .map(|(entity, _)| entity)
                    .expect("the start of Ridge");
                bar.world
                    .entity_mut(start)
                    .insert(crate::world_builder::PrimMarker {
                        generator_ref: "ridge_start".into(),
                        path: Vec::new(),
                    });
                bar.world
                    .insert_resource(crate::play::rules::HiddenPieces::of(&[(
                        "ridge_start",
                        "Escape",
                    )]));
                if let Some(z) = second_start {
                    zone(&mut bar.world, "Ridge", crate::pds::ZoneRole::Start, z);
                }
                bar
            };
            let mut bar = hidden_start(None);
            let (nodes, _) = open_submenu(&mut bar, chip_label);
            assert!(
                !nodes.iter().any(|(_, node)| is_named(node, ridge)),
                "guest {guest}: a course with every start hidden is offered"
            );
            assert!(enabled(&nodes, seeds), "guest {guest}");
            let mut bar = hidden_start(Some(-10.0));
            let (nodes, _) = open_submenu(&mut bar, chip_label);
            assert!(enabled(&nodes, ridge), "guest {guest}: a standing start");
            let (go, _) = bar.find(ridge).expect("the course's item");
            let _ = bar.frame(vec![click(go)]);
            let Some(PlayerMove::GoToFacing { at, .. }) =
                bar.world.resource::<PlayerMoveRequest>().pending()
            else {
                panic!("guest {guest}: the click sent the body nowhere");
            };
            assert!(
                at.z < -11.0,
                "guest {guest}: before the start no game hides: {at}"
            );
            // #2018: its back face on the world's edge, 32 m out, a start
            // is gone to from the side with room, facing back through it.
            let mut bar = hidden_start(Some(-31.0));
            let _ = open_submenu(&mut bar, chip_label);
            let (go, _) = bar.find(ridge).expect("the course's item");
            let _ = bar.frame(vec![click(go)]);
            let Some(PlayerMove::GoToFacing { at, facing, .. }) =
                bar.world.resource::<PlayerMoveRequest>().pending()
            else {
                panic!("guest {guest}: the click sent the body nowhere");
            };
            assert!(
                at.z > -30.0 && facing.abs_diff_eq(Vec3::NEG_Z, 1e-4),
                "guest {guest}: before a start at the edge: {at} {facing}"
            );
        }
    }

    /// The sign-in note says the guest comes back, and Leave says nothing of
    /// the kind: only the sign-in remembers the spot (#1971).
    #[test]
    fn leave_remembers_no_spot() {
        let mut bar = Bar::new(true);
        bar.world
            .spawn((Transform::from_xyz(1.0, 2.0, 3.0), LocalPlayer));
        let _ = bar.frame(Vec::new());
        let (chip, _) = bar.find(NAMELESS_PLACE).expect("the guest's menu");
        let _ = bar.frame(vec![click(chip)]);
        for _ in 0..3 {
            let _ = bar.frame(Vec::new());
        }
        let (leave, _) = bar.find("Leave").expect("Leave is in the open menu");
        let _ = bar.frame(vec![click(leave)]);
        assert!(bar.world.contains_resource::<UnsavedGuard>());
        assert!(!bar.world.contains_resource::<crate::guest::GuestSignIn>());
        assert!(GUEST_SIGN_IN_NOTE.contains("back to this spot"));
    }

    /// **The guest chip claims only what a guest never keeps** (#1968).
    /// Settings truly tells a guest the theme, the interface size and the
    /// Login screen section are kept on this device, so "nothing you do
    /// here is saved" overclaimed: what is never saved is what a guest
    /// builds or changes in the world. The hover says what the menu says.
    #[test]
    fn the_guest_chip_claims_only_what_a_guest_never_keeps() {
        for text in [GUEST_CHIP_NOTE, GUEST_CHIP_HOVER] {
            assert!(
                !text.to_lowercase().contains("nothing you do here"),
                "{text}"
            );
            assert!(text.contains("build or change in this world"), "{text}");
            assert!(text.contains("nobody else sees you"), "{text}");
        }
        let claim = GUEST_CHIP_NOTE
            .strip_prefix("Nothing ")
            .and_then(|claim| claim.strip_suffix('.'))
            .expect("the note's shape");
        assert!(GUEST_CHIP_HOVER.contains(claim), "{GUEST_CHIP_HOVER}");
    }

    /// The text the REAL `controls_hint_ui` shows, for a guest's visit or
    /// an account visiting `did:plc:host`'s world, after the window's
    /// sizing frame. Read off the AccessKit tree, as a screen reader reads
    /// the sheet, because its body scrolls and egui paints only the part in
    /// view: each widget's text once, text runs skipped.
    fn controls_sheet_text(guest: bool) -> Vec<String> {
        use bevy::ecs::system::RunSystemOnce;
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
        world.insert_resource(UiPanels {
            controls: true,
            ..Default::default()
        });
        world.init_resource::<crate::ui::layout::WindowLayout>();
        world.init_resource::<crate::ui::layout::LiveWindowRects>();
        world.init_resource::<crate::ui::layout::PanelFreeRect>();
        world.init_resource::<bevy::diagnostic::FrameCount>();
        world.insert_resource(CurrentRoomDid(String::from("did:plc:host")));
        if guest {
            world.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(7)));
        } else {
            world.insert_resource(crate::ui::room::placement_focus_tests::session(
                "did:plc:visitor",
            ));
        }
        let mut shown = Vec::new();
        for frame in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                time: Some(f64::from(frame) / 60.0),
                ..Default::default()
            };
            let output = ctx.run_headless(input, |_| {
                world
                    .run_system_once(controls_hint_ui)
                    .expect("the Controls sheet draws");
            });
            shown = output
                .platform_output
                .accesskit_update
                .map(|update| update.nodes)
                .unwrap_or_default()
                .into_iter()
                .filter(|(_, node)| node.role() != egui::accesskit::Role::TextRun)
                .filter_map(|(_, node)| node.label().or(node.value()).map(str::to_owned))
                .collect();
        }
        shown
    }

    /// **A guest's Controls sheet lists only what a guest can do** (#1968).
    /// A visit starts from the login screen's panels, so the sheet opens
    /// centred on every visit, and it listed six things a guest cannot do:
    /// Enter to chat, Ctrl+S, Ctrl+Z, the vehicle picker, the emote hint and
    /// right-clicking yourself. Drawn by the real window and read as a
    /// screen reader reads it: an account's sheet, the control, lists all
    /// six; a guest's
    /// none of them, and still the moves, the camera, Esc, the interface
    /// size, the way out of being stuck and the portals.
    #[test]
    fn a_guests_controls_sheet_lists_only_what_a_guest_can_do() {
        let row = |keys: &str| {
            GLOBAL_ROWS
                .iter()
                .find(|row| row.keys == keys)
                .unwrap_or_else(|| panic!("no {keys} row"))
        };
        let emotes = crate::player::emote::hint_for(None);
        let refused: Vec<&str> = vec![
            row("Enter").keys,
            row("Enter").action,
            row("Ctrl+S").keys,
            row("Ctrl+S").action,
            row("Ctrl+Z / Ctrl+Shift+Z").keys,
            row("Ctrl+Z / Ctrl+Shift+Z").action,
            VEHICLE_HINT,
            &emotes,
            AVATAR_ROWS[0].keys,
            AVATAR_ROWS[0].action,
        ];
        let kept = [
            row("Esc").action,
            row("Ctrl+plus / Ctrl+minus").action,
            row("Your @name menu").action,
            CAMERA_ROWS[0].action,
            ON_FOOT_ROWS[0].action,
        ];

        let account = controls_sheet_text(false);
        for text in refused.iter().chain(kept.iter()) {
            assert!(
                account.iter().any(|t| t == text),
                "the account's sheet lacks {text:?}: {account:?}"
            );
        }
        assert!(
            account
                .iter()
                .any(|t| t.starts_with("Walk through a portal"))
        );

        let guest = controls_sheet_text(true);
        for text in &refused {
            assert!(
                !guest.iter().any(|t| t == text),
                "a guest's sheet lists {text:?}"
            );
        }
        for text in kept {
            assert!(
                guest.iter().any(|t| t == text),
                "a guest's sheet lacks {text:?}: {guest:?}"
            );
        }
        assert!(guest.iter().any(|t| t.starts_with("Walk through a portal")));
        // The unstuck row names the chip each of them has.
        assert!(
            account.iter().any(|t| t == ACCOUNT_MENU_KEYS),
            "{account:?}"
        );
        assert!(guest.iter().any(|t| t == GUEST_MENU_KEYS), "{guest:?}");
        assert!(
            !guest.iter().any(|t| t == ACCOUNT_MENU_KEYS),
            "a guest's sheet names a @name menu they do not have"
        );
    }

    /// **The guest's sheet asks the panel policy** (#1968): a global row is
    /// listed for a guest exactly where the panel it opens or works in may
    /// open - Enter with Chat, Ctrl+S and Ctrl+Z with some editor - and
    /// every row is listed for an account.
    #[test]
    fn the_sheets_global_rows_follow_the_panel_policy() {
        use crate::ui::layout::UiWindow;
        for row in GLOBAL_ROWS {
            assert!(global_row_shown(row, false), "{} for an account", row.keys);
            let want = match row.keys {
                "Enter" => panel_refusal(UiWindow::Chat, true).is_none(),
                "Ctrl+S" | "Ctrl+Z / Ctrl+Shift+Z" => {
                    [UiWindow::WorldEditor, UiWindow::Avatar, UiWindow::Inventory]
                        .into_iter()
                        .any(|window| panel_refusal(window, true).is_none())
                }
                _ => true,
            };
            assert_eq!(
                global_row_shown(row, true),
                want,
                "{} for a guest",
                row.keys
            );
        }
        let shown = GLOBAL_ROWS
            .iter()
            .filter(|row| global_row_shown(row, true))
            .count();
        assert_eq!(
            shown,
            GLOBAL_ROWS.len() - 3,
            "a guest's sheet keeps the rest"
        );
    }

    /// **Both chip menus hold their width** (#1968). A menu is an
    /// auto-sized `egui::Area` that offers its content the width it measured
    /// last pass (the #1290 latch), so a long painted
    /// reason laid out on the menu's first pass used to latch it that wide.
    /// With the app's own fonts, on the real bar: the landmark link's ~95
    /// character reason wraps inside [`CHIP_MENU_MAX_WIDTH`], every ordinary
    /// item stays on one row within it, and the bar still measures and draws
    /// as before - for a guest's menu and an account's.
    #[test]
    fn both_chip_menus_wrap_their_reasons_inside_a_fixed_width() {
        let waiting = crate::ui::diagnostics::LANDMARK_LINK_WAITING;
        for guest in [true, false] {
            let mut bar = Bar::new(guest);
            bar.ctx
                .set_fonts(crate::ui::fonts::build_font_definitions(None));
            let _ = bar.frame(Vec::new());
            let chip_label = if guest { NAMELESS_PLACE } else { "@alice" };
            let (chip, _) = bar.find(chip_label).expect("the chip");
            let _ = bar.frame(vec![click(chip)]);
            let mut painted = Vec::new();
            for _ in 0..4 {
                painted = bar.frame_galleys(Vec::new()).1;
            }
            let reason = painted
                .iter()
                .find(|p| p.text == waiting)
                .unwrap_or_else(|| panic!("guest {guest}: the menu paints no link reason"));
            assert!(
                reason.rows > 1 && reason.width <= CHIP_MENU_MAX_WIDTH,
                "guest {guest}: the reason latched the menu {} wide in {} rows",
                reason.width,
                reason.rows
            );
            let ordinary: &[&str] = if guest {
                &[
                    "Visiting as a guest",
                    "Copy Landmark Link",
                    "Return to spawn",
                    "Sign in to build, chat and be seen",
                    "Leave",
                ]
            } else {
                &[
                    "@alice",
                    "Copy Landmark Link",
                    "Return to spawn",
                    "Travel to my world",
                    "Log out",
                ]
            };
            for item in ordinary {
                let drawn: Vec<&Painted> = painted.iter().filter(|p| p.text == *item).collect();
                assert!(!drawn.is_empty(), "guest {guest}: no {item}");
                for p in drawn {
                    assert!(
                        p.rows == 1 && p.width <= CHIP_MENU_MAX_WIDTH,
                        "guest {guest}: {item} wrapped or overran: {} rows, {} wide",
                        p.rows,
                        p.width
                    );
                }
            }
        }
    }

    /// The bound fits the widest ordinary item either menu draws, measured
    /// with the app's fonts at its text styles: the sign-in item, a DID of
    /// the usual length, an `@handle` at the account chip's bound - and not
    /// the landmark link's reason, which is what it exists to wrap.
    #[test]
    fn the_chip_menu_bound_fits_the_widest_ordinary_item() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::ui::fonts::build_font_definitions(None));
        let mut measured = Vec::new();
        for _ in 0..2 {
            let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
                let width = |text: &str, style: egui::TextStyle| {
                    let font = style.resolve(ui.style());
                    ui.ctx()
                        .fonts_mut(|f| {
                            f.layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER)
                        })
                        .size()
                        .x
                };
                let handle = format!("@{}", "m".repeat(HANDLE_CHIP_MAX_CHARS - 1));
                measured = vec![
                    (
                        "sign in",
                        width(
                            "Sign in to build, chat and be seen",
                            egui::TextStyle::Button,
                        ) + 2.0 * ui.spacing().button_padding.x,
                    ),
                    (
                        "did",
                        width(
                            "did:plc:abcdefghijklmnopqrstuvwx",
                            egui::TextStyle::Monospace,
                        ),
                    ),
                    ("handle", width(&handle, egui::TextStyle::Monospace)),
                    (
                        "reason",
                        width(
                            crate::ui::diagnostics::LANDMARK_LINK_WAITING,
                            egui::TextStyle::Small,
                        ),
                    ),
                ];
            });
        }
        for (what, width) in &measured {
            if *what == "reason" {
                assert!(
                    *width > CHIP_MENU_MAX_WIDTH,
                    "the reason fits unwrapped: {width}"
                );
            } else {
                assert!(
                    *width > 0.0 && *width <= CHIP_MENU_MAX_WIDTH,
                    "{what} is {width} wide against {CHIP_MENU_MAX_WIDTH}"
                );
            }
        }
    }
}
