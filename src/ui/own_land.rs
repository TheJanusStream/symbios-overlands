//! The first own land (#2079): one small card at the side, for somebody
//! standing in a land of their own that they have never saved.
//!
//! Four lines, each a button that opens the right window, and each ticked
//! off once it is done, however it was done: keep the land, give it a name,
//! put one thing in it, copy a link to it. It is no tour: nothing waits for
//! it, nothing points at anything, and one press puts it away for good. With
//! the last line done it goes by itself.
//!
//! What is done stays done over a reload: the card is part of the account's
//! settings on this device ([`OwnLandCard`] in
//! [`LocalSettings`]), so an account sees it
//! once, not once a visit.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::boot_params::{ClipboardQueue, build_landmark_link, landmark_pose};
use crate::diagnostics::event::FetchStatus;
use crate::loading::fetch::RecordFetchOutcomes;
use crate::pds::RoomRecord;
use crate::state::{
    CurrentRoomDid, LiveRoomRecord, LocalPlayer, LocalSettings, StoredRoomRecord, TravelingTo,
};
use crate::ui::layout::PanelFreeRect;
use crate::ui::room::{EditorTab, RoomEditorState};
use crate::ui::toolbar::{UiPanels, owns_current_room};
use crate::ui::undo::RoomUndoHistory;

/// How long the land stands with its name alone before the card comes (s):
/// the arrival title's time (`ui::world_title`) and a breath.
const QUIET_SECS: f32 = 7.0;

/// How long the card stands with every line ticked before it goes (s).
const DONE_SECS: f32 = 8.0;

/// The card's width at the most, and what it keeps from the window's edges
/// (points).
const WIDTH: f32 = 250.0;
const INSET: f32 = 12.0;

/// Where an account is with the card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardStage {
    /// Never shown: this account has not yet stood in an unsaved land of
    /// its own on this device.
    #[default]
    Waiting,
    Open,
    /// Put away, or done. It does not come again.
    Closed,
}

/// The card and what has been ticked off on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OwnLandCard {
    pub stage: CardStage,
    pub kept: bool,
    pub named: bool,
    pub furnished: bool,
    pub shared: bool,
}

impl OwnLandCard {
    fn all_done(&self) -> bool {
        self.kept && self.named && self.furnished && self.shared
    }
}

/// What of the land the card compares from one edit to the next.
#[derive(Clone, Debug, PartialEq)]
pub struct LandSeen {
    name: String,
    placements: usize,
    /// How deep the undo stack was, and what its last step was called: a
    /// write that is no step of its own - lots that fill themselves after a
    /// road moved - leaves both alone, and is nobody putting something in.
    step: (usize, Option<String>),
}

impl LandSeen {
    fn of(record: &RoomRecord, history: &RoomUndoHistory) -> Self {
        Self {
            name: record
                .identity
                .as_ref()
                .map(|identity| identity.name.clone())
                .unwrap_or_default(),
            placements: record.placements.len(),
            step: (history.len(), history.undo_label().map(str::to_owned)),
        }
    }

    /// Whether the way from `was` to here gave the land its name, and
    /// whether it put something in it. A new world changes both at once, and
    /// is neither: it is another land.
    fn since(&self, was: &LandSeen) -> (bool, bool) {
        let named = self.name != was.name && !self.name.is_empty();
        let grew = self.placements > was.placements && self.step != was.step;
        let whole = self.name != was.name && self.placements != was.placements;
        (named && !whole, grew && !whole)
    }
}

/// Offer the card to an account that stands in a land of its own nobody has
/// saved, and tick off what is done. `Update`, `InGame`. Guarded: the
/// settings are watched by the prefs, and are written only when a tick is
/// new.
#[allow(clippy::too_many_arguments)]
pub fn follow_own_land(
    session: Option<Res<AtprotoSession>>,
    room: Option<Res<CurrentRoomDid>>,
    traveling: Option<Res<TravelingTo>>,
    outcomes: Option<Res<RecordFetchOutcomes>>,
    record: Option<Res<LiveRoomRecord>>,
    stored: Option<Res<StoredRoomRecord>>,
    history: Res<RoomUndoHistory>,
    mut settings: ResMut<LocalSettings>,
    mut seen: Local<Option<LandSeen>>,
) {
    let home = owns_current_room(session.as_deref(), room.as_deref()) && traveling.is_none();
    let (true, Some(record), Some(stored)) = (home, record, stored) else {
        *seen = None;
        return;
    };
    let mut card = settings.own_land_card;
    if card.stage == CardStage::Closed {
        return;
    }
    let first_look = seen.is_none();
    if card.stage == CardStage::Waiting {
        // Only on coming in: what the fetch found is true of the land as it
        // was then, and of no save made since.
        let unsaved = first_look
            && outcomes.is_some_and(|outcomes| outcomes.room == Some(FetchStatus::NotFound));
        if unsaved {
            card.stage = CardStage::Open;
        }
    }
    // On the undo stack's word rather than the record's: it notes an edit at
    // the end of the frame that made it, and until then a thing put in the
    // land looks like a write nobody made.
    if first_look || history.is_changed() {
        let now = LandSeen::of(&record.0, &history);
        if card.stage == CardStage::Open
            && let Some(was) = seen.as_ref()
        {
            let (named, furnished) = now.since(was);
            card.named |= named;
            card.furnished |= furnished;
        }
        *seen = Some(now);
    }
    // On the stored copy's own mark, which only a save that went through
    // gives it: so the line is ticked after a reload as well.
    if card.stage == CardStage::Open && !stored.0.saved.is_blank() {
        card.kept = true;
    }
    if card != settings.own_land_card {
        settings.own_land_card = card;
    }
}

/// One of the card's lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Keep,
    Name,
    Furnish,
    Share,
}

impl Line {
    const ALL: [Line; 4] = [Line::Keep, Line::Name, Line::Furnish, Line::Share];

    fn done(self, card: &OwnLandCard) -> bool {
        match self {
            Line::Keep => card.kept,
            Line::Name => card.named,
            Line::Furnish => card.furnished,
            Line::Share => card.shared,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Line::Keep => "Keep it, or roll another",
            Line::Name => "Give it a name",
            Line::Furnish => "Put one thing in it",
            Line::Share => "Copy the link to it",
        }
    }

    /// What the press does, said under the pointer.
    fn hover(self) -> &'static str {
        match self {
            Line::Keep => {
                "Shows you other worlds beside this one. Save in the World Editor keeps the \
                 one you want."
            }
            Line::Name => "Opens the World Editor where the name and the banner are",
            Line::Furnish => "Opens the Catalogue: houses, trees, lamps, whole buildings",
            Line::Share => "Copies a link that brings anybody to where you stand",
        }
    }
}

/// Said by a line that opens a part of the World Editor that is folded away,
/// and taken once by that part as it is drawn ([`opened_by_the_card`]).
fn unfold(ctx: &egui::Context, part: &'static str) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::new(("own-land-opens", part)), true));
}

/// `Some(true)` in the one frame after the card asked for the folded `part`
/// of the World Editor, for `CollapsingHeader::open`.
pub(crate) fn opened_by_the_card(ctx: &egui::Context, part: &str) -> Option<bool> {
    let id = egui::Id::new(("own-land-opens", part));
    ctx.data_mut(|data| data.remove_temp::<bool>(id))
}

/// The World Editor's folded part the card opens, by its id salt.
pub(crate) const NAME_PART: &str = "name_and_banner";

/// Draw the card's inside and say which line was pressed; `None` in the
/// first place for nothing, `true` in the second for the close button.
fn card_ui(
    ui: &mut egui::Ui,
    card: &OwnLandCard,
    can_share: bool,
    theme: &crate::ui::theme::Theme,
) -> (Option<Line>, bool) {
    let mut pressed = None;
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("This is your land")
                .size(17.0)
                .strong()
                .color(theme.text_strong),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            close = ui
                .small_button("Close")
                .on_hover_text("Puts this card away for good")
                .clicked();
        });
    });
    ui.add_space(2.0);
    for line in Line::ALL {
        ui.horizontal(|ui| {
            // The mark's place is kept, so a tick moves no line.
            let (mark, _) = ui.allocate_exact_size(egui::vec2(14.0, 18.0), egui::Sense::hover());
            if line.done(card) {
                ui.painter().text(
                    mark.center(),
                    egui::Align2::CENTER_CENTER,
                    "✔",
                    egui::FontId::proportional(14.0),
                    theme.status.ok,
                );
            } else {
                ui.painter().circle_stroke(
                    mark.center(),
                    4.5,
                    egui::Stroke::new(1.2, theme.text_weak),
                );
            }
            let words = egui::RichText::new(line.words());
            let words = if line.done(card) {
                words.color(theme.text_weak)
            } else {
                words
            };
            let enabled = line != Line::Share || can_share;
            if ui
                .add_enabled(enabled, egui::Button::new(words))
                .on_hover_text(line.hover())
                .on_disabled_hover_text(crate::ui::diagnostics::LANDMARK_LINK_WAITING)
                .clicked()
            {
                pressed = Some(line);
            }
        });
    }
    if card.all_done() {
        ui.add_space(2.0);
        ui.label(egui::RichText::new("That is all there is to it.").color(theme.text_weak));
    }
    (pressed, close)
}

/// The order the card is drawn on: the windows', so one that opens lies over
/// it. Not the lowest, which egui does not count as its own: a press on a
/// button there also lands on whatever of the world is behind it.
const ORDER: egui::Order = egui::Order::Middle;

/// Draw the card (see the module docs): at the right edge under the bar.
#[allow(clippy::too_many_arguments)]
pub fn own_land_ui(
    mut contexts: EguiContexts,
    session: Option<Res<AtprotoSession>>,
    room: Option<Res<CurrentRoomDid>>,
    traveling: Option<Res<TravelingTo>>,
    bodies: Query<&Transform, With<LocalPlayer>>,
    free: Res<PanelFreeRect>,
    time: Res<Time>,
    clipboard: Res<ClipboardQueue>,
    mut settings: ResMut<LocalSettings>,
    mut panels: ResMut<UiPanels>,
    mut editor: ResMut<RoomEditorState>,
    mut new_world: ResMut<crate::ui::new_world::NewWorld>,
    mut stood: Local<f32>,
    mut done_for: Local<f32>,
) {
    let card = settings.own_land_card;
    let home = owns_current_room(session.as_deref(), room.as_deref());
    if card.stage != CardStage::Open || !home || traveling.is_some() {
        *stood = 0.0;
        *done_for = 0.0;
        return;
    }
    *stood += time.delta_secs();
    if *stood < QUIET_SECS {
        return;
    }
    let (Some(room), Ok(ctx)) = (room, contexts.ctx_mut()) else {
        return;
    };
    if card.all_done() {
        *done_for += time.delta_secs();
        if *done_for >= DONE_SECS {
            settings.own_land_card.stage = CardStage::Closed;
            return;
        }
        // Its own clock takes it away: a page that draws on input alone
        // would leave it standing.
        ctx.request_repaint();
    }
    let rect = free.0.unwrap_or_else(|| ctx.content_rect());
    let theme = crate::ui::theme::current(ctx);
    let body = bodies.single().ok().copied();
    let (pressed, close) = egui::Area::new(egui::Id::new("own-land-card"))
        .order(ORDER)
        .fixed_pos(rect.right_top() + egui::vec2(-INSET, INSET))
        .pivot(egui::Align2::RIGHT_TOP)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(WIDTH.min(rect.width() - 4.0 * INSET));
                    card_ui(ui, &card, body.is_some(), &theme)
                })
                .inner
        })
        .inner;
    if close {
        settings.own_land_card.stage = CardStage::Closed;
        return;
    }
    match pressed {
        // The World Editor comes after it, with the Save that keeps the world.
        Some(Line::Keep) => {
            panels.world_editor = true;
            editor.selected_tab = EditorTab::Environment;
            new_world.open(&mut panels);
        }
        Some(Line::Name) => {
            panels.world_editor = true;
            editor.selected_tab = EditorTab::Environment;
            unfold(ctx, NAME_PART);
        }
        Some(Line::Furnish) => panels.catalogue = true,
        Some(Line::Share) => {
            if let Some(body) = body {
                let (pos, yaw_deg) = landmark_pose(&body);
                clipboard.copy(
                    &build_landmark_link(&room.0, pos, yaw_deg),
                    "The link to your land is copied",
                );
                settings.own_land_card.shared = true;
            }
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Placement, WorldIdentity};
    use crate::ui::headless::Headless;
    use crate::ui::theme::UserTheme;
    use crate::ui::undo::{Observation, RoomSelection};

    const ME: &str = "did:plc:newcomer222222222222222a";

    /// Somebody signed in, as they come into their own land, which the
    /// fetch found `found`.
    fn app(found: FetchStatus) -> App {
        let mut app = App::new();
        let record = crate::worlds::build_room_for_did(ME);
        app.insert_resource(crate::ui::room::placement_focus_tests::session(ME))
            .insert_resource(CurrentRoomDid(ME.to_owned()))
            .insert_resource(RecordFetchOutcomes {
                room: Some(found),
                ..Default::default()
            })
            .insert_resource(LiveRoomRecord(record.clone()))
            .insert_resource(StoredRoomRecord(record.clone()))
            .init_resource::<RoomUndoHistory>()
            .init_resource::<LocalSettings>()
            .add_systems(Update, follow_own_land);
        app.world_mut().resource_mut::<RoomUndoHistory>().reset(
            Some(ME),
            record,
            RoomSelection::default(),
        );
        app.update();
        app
    }

    fn card(app: &App) -> OwnLandCard {
        app.world().resource::<LocalSettings>().own_land_card
    }

    /// One edit of the land, noted as the undo stack notes it.
    fn edit(app: &mut App, seen_as: Observation, change: impl FnOnce(&mut RoomRecord)) {
        let mut live = app.world_mut().resource_mut::<LiveRoomRecord>();
        change(&mut live.0);
        let record = live.0.clone();
        app.world_mut().resource_mut::<RoomUndoHistory>().observe(
            Some(ME),
            seen_as,
            || record,
            RoomSelection::default,
        );
        app.update();
    }

    fn one_more(record: &mut RoomRecord) {
        let first: Placement = record.placements[0].clone();
        record.placements.push(first);
    }

    #[test]
    fn the_card_comes_to_a_land_nobody_saved_and_to_no_other() {
        assert_eq!(card(&app(FetchStatus::NotFound)).stage, CardStage::Open);
        for found in [
            FetchStatus::Ok,
            FetchStatus::DecodeError,
            FetchStatus::Exhausted,
        ] {
            assert_eq!(card(&app(found)).stage, CardStage::Waiting, "{found:?}");
        }
        // Somebody else's unsaved land is none of theirs.
        let mut away = app(FetchStatus::Ok);
        away.insert_resource(CurrentRoomDid("did:plc:someoneelse22222222222".to_owned()));
        away.world_mut().resource_mut::<RecordFetchOutcomes>().room =
            Some(FetchStatus::NotBuiltYet);
        away.update();
        away.update();
        assert_eq!(card(&away).stage, CardStage::Waiting);
    }

    #[test]
    fn a_card_put_away_does_not_come_again() {
        let mut app = app(FetchStatus::NotFound);
        app.world_mut()
            .resource_mut::<LocalSettings>()
            .own_land_card
            .stage = CardStage::Closed;
        // Away and home again.
        app.insert_resource(CurrentRoomDid("did:plc:someoneelse22222222222".to_owned()));
        app.update();
        app.insert_resource(CurrentRoomDid(ME.to_owned()));
        app.update();
        app.update();
        assert_eq!(card(&app).stage, CardStage::Closed);
        // And over a restart, through the account's saved settings.
        let kept = serde_json::to_string(app.world().resource::<LocalSettings>()).unwrap();
        let back: LocalSettings = serde_json::from_str(&kept).unwrap();
        assert_eq!(back.own_land_card.stage, CardStage::Closed);
        // Settings from before the card had one wait for it.
        let old: LocalSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.own_land_card, OwnLandCard::default());
    }

    #[test]
    fn each_line_ticks_when_its_thing_is_done_and_not_before() {
        let mut app = app(FetchStatus::NotFound);
        app.update();
        assert_eq!(
            card(&app),
            OwnLandCard {
                stage: CardStage::Open,
                ..Default::default()
            }
        );

        edit(&mut app, Observation::Edit("name".into()), |record| {
            record
                .identity
                .get_or_insert_with(WorldIdentity::default)
                .name = "Heron Reach".to_owned();
        });
        assert!(card(&app).named && !card(&app).furnished && !card(&app).kept);

        edit(&mut app, Observation::Edit("drop of oak".into()), one_more);
        assert!(card(&app).furnished && !card(&app).kept);

        // A save that failed leaves the land unkept, one that landed keeps
        // it.
        let mut live = app.world().resource::<LiveRoomRecord>().0.clone();
        live.saved.note_attempt([7]);
        app.world_mut().resource_mut::<StoredRoomRecord>().0 = live.clone();
        app.update();
        assert!(!card(&app).kept);
        live.saved = crate::pds::SavedMark::of_a_save();
        app.world_mut().resource_mut::<StoredRoomRecord>().0 = live;
        app.update();
        assert!(card(&app).kept);
        assert!(!card(&app).all_done(), "the link is still to copy");
    }

    /// Another land is neither a name given nor a thing put down, and lots
    /// that filled themselves are nobody's doing.
    #[test]
    fn a_new_world_and_what_the_land_does_by_itself_tick_nothing() {
        let mut app = app(FetchStatus::NotFound);
        edit(
            &mut app,
            Observation::Edit("load Another Land".into()),
            |record| {
                one_more(record);
                record
                    .identity
                    .get_or_insert_with(WorldIdentity::default)
                    .name = "Another Land".to_owned();
            },
        );
        edit(&mut app, Observation::Derived, one_more);
        assert_eq!(
            card(&app),
            OwnLandCard {
                stage: CardStage::Open,
                ..Default::default()
            }
        );
    }

    /// The card says all four, whole, at its own width in every theme, and
    /// the button that puts it away is on it.
    #[test]
    fn the_card_holds_its_lines() {
        for theme in [UserTheme::Dark, UserTheme::Light, UserTheme::HighContrast] {
            let ctx = egui::Context::default();
            let theme = theme.theme();
            crate::ui::theme::apply_theme(&ctx, &theme);
            let mut size = egui::Vec2::ZERO;
            ctx.run_headless(egui::RawInput::default(), |ui| {
                size = ui
                    .scope(|ui| {
                        ui.set_width(WIDTH);
                        card_ui(ui, &OwnLandCard::default(), true, &theme)
                    })
                    .response
                    .rect
                    .size();
            });
            assert!(size.x <= WIDTH + 0.5, "{size:?}");
            assert!(size.y < 170.0, "{size:?}");
        }
    }

    /// A press on the card is the card's: egui counts it as its own, which is
    /// what keeps it off the world behind.
    #[test]
    fn a_press_on_the_card_stays_on_the_card() {
        let ctx = egui::Context::default();
        let over = |order: egui::Order| {
            let mut over = false;
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800.0, 600.0),
                    )),
                    events: vec![egui::Event::PointerMoved(egui::pos2(110.0, 110.0))],
                    ..Default::default()
                };
                ctx.run_headless(input, |ui| {
                    egui::Area::new(egui::Id::new(("card", order)))
                        .order(order)
                        .fixed_pos(egui::pos2(100.0, 100.0))
                        .show(ui.ctx(), |ui| ui.button("a button wide enough"));
                    over = ui.ctx().is_pointer_over_egui();
                });
            }
            over
        };
        assert!(!over(egui::Order::Background), "why the card is not there");
        assert!(over(ORDER));
    }
}
