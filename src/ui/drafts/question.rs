//! What a person sees of their unsaved work (#2082): the Save button on the
//! toolbar, and the question on coming back.

use std::collections::BTreeSet;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use bevy_symbios_multiuser::auth::AtprotoSession;

use super::{Drafts, Question, Stage, answer, record_word, unix_now};
use crate::diagnostics::event::RecordKind;
use crate::pds::save_guard::name_some;
use crate::pds::{AvatarRecord, InventoryRecord, RoomRecord};
use crate::state::{
    AvatarRecordRecovery, InventoryRecordRecovery, InventorySaveUnsettled, LiveAvatarRecord,
    LiveInventoryRecord, LiveRoomRecord, PublishFeedback, PublishStatus, RoomRecordRecovery,
    StoredInventoryRecord,
};
use crate::text::plural;
use crate::ui::editable::save_refusal;

/// How many things the question names before it counts the rest.
const NAMED: usize = 6;

/// Where a draft is kept, as its owner would say it.
const HERE: &str = if cfg!(target_arch = "wasm32") {
    "in this browser"
} else {
    "on this computer"
};

// ---------------------------------------------------------------------------
// The Save button
// ---------------------------------------------------------------------------

/// "Save - 12 changes", for as long as there are any; nothing otherwise.
/// Saves every changed record, as each editor's own Save does.
///
/// Drawn by the toolbar, wherever that has room for it; where it has little,
/// as "Save 12". `beside` is the room that what comes after it on the bar
/// needs.
pub fn save_button(ui: &mut egui::Ui, commands: &mut Commands, beside: f32) {
    let Some(state) = ButtonState::shown(ui) else {
        return;
    };
    let Some(mut label) = state.label() else {
        return;
    };
    if width_of(ui, &label) + beside > ui.available_width() {
        label = state.short_label();
    }
    let theme = crate::ui::theme::current(ui.ctx());
    let button = egui::Button::new(egui::RichText::new(label).strong().color(theme.status.ok));
    let clicked = ui
        .add_enabled(!state.saving, button)
        .on_hover_text(state.hover())
        .on_disabled_hover_text("Saving to your account")
        .clicked();
    if clicked {
        commands.queue(save_all);
    }
}

/// Show the bar `n` unsaved changes to the world, for its own tests.
#[cfg(test)]
pub(crate) fn pretend_unsaved(ctx: &egui::Context, n: usize) {
    let state = ButtonState {
        changes: vec![("world", n)],
        kept: true,
        ..ButtonState::default()
    };
    ctx.data_mut(|data| data.insert_temp(ButtonState::id(), state));
}

/// How wide [`save_button`] is, in full and in short, for the toolbar to
/// reckon with.
pub fn save_button_widths(ui: &egui::Ui) -> (f32, f32) {
    ButtonState::shown(ui)
        .and_then(|state| Some((state.label()?, state.short_label())))
        .map_or((0.0, 0.0), |(full, short)| {
            (width_of(ui, &full), width_of(ui, &short))
        })
}

fn width_of(ui: &egui::Ui, label: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .ctx()
        .fonts_mut(|f| f.layout_no_wrap(label.to_owned(), font, egui::Color32::PLACEHOLDER));
    galley.size().x + 2.0 * ui.spacing().button_padding.x + ui.spacing().item_spacing.x
}

/// What the Save button says, copied into egui's memory once a frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ButtonState {
    changes: Vec<(&'static str, usize)>,
    /// There is more than the numbers say.
    uncounted: bool,
    saving: bool,
    kept: bool,
}

impl ButtonState {
    fn id() -> egui::Id {
        egui::Id::new("overlands-unsaved-changes")
    }

    /// What it is to show. Asked of the world a frame ago, through egui's own
    /// memory: the toolbar has no room for one more parameter.
    fn shown(ui: &egui::Ui) -> Option<Self> {
        ui.ctx().data(|data| data.get_temp(Self::id()))
    }

    fn short_label(&self) -> String {
        if self.saving {
            "Saving...".into()
        } else if self.uncounted {
            "Save".into()
        } else {
            format!("Save {}", self.total())
        }
    }

    fn total(&self) -> usize {
        self.changes.iter().map(|(_, n)| n).sum()
    }

    fn label(&self) -> Option<String> {
        let total = self.total();
        if total == 0 && !self.uncounted {
            None
        } else if self.saving {
            Some("Saving...".into())
        } else if self.uncounted {
            Some("Save".into())
        } else {
            Some(format!(
                "Save - {total} {}",
                plural(total, "change", "changes")
            ))
        }
    }

    fn hover(&self) -> String {
        let mut what: Vec<String> = self
            .changes
            .iter()
            .map(|(word, n)| format!("your {word} ({n})"))
            .collect();
        if what.is_empty() {
            what.push("your changes".into());
        }
        let kept = if self.kept {
            format!("Until then they are kept {HERE}.")
        } else {
            String::from("Until then they are lost when you leave.")
        };
        format!(
            "Save {} to your account, so that it stays and visitors see it. {kept}",
            what.join(", ")
        )
    }
}

/// Hand the button what it shows. In game, before the toolbar draws.
pub(super) fn show_state(
    mut contexts: EguiContexts,
    drafts: Res<Drafts>,
    room: Res<PublishFeedback<RoomRecord>>,
    avatar: Res<PublishFeedback<AvatarRecord>>,
    inventory: Res<PublishFeedback<InventoryRecord>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let state = ButtonState {
        changes: drafts
            .changes()
            .map(|(kind, n)| (record_word(kind), n))
            .collect(),
        uncounted: drafts.uncounted(),
        saving: room.status.is_publishing()
            || avatar.status.is_publishing()
            || inventory.status.is_publishing(),
        kept: drafts.keeps(),
    };
    ctx.data_mut(|data| {
        let shown = data.get_temp_mut_or_default::<ButtonState>(ButtonState::id());
        if *shown != state {
            *shown = state;
        }
    });
}

/// Save every changed record of one's own.
fn save_all(world: &mut World) {
    let mut kinds: BTreeSet<u8> = world
        .resource::<Drafts>()
        .keepers()
        .iter()
        .filter(|keeper| keeper.changes > 0 || keeper.uncounted)
        .map(|keeper| order(keeper.kind))
        .collect();
    if world.contains_resource::<InventorySaveUnsettled>() {
        kinds.insert(order(RecordKind::Inventory));
    }
    let now = world.resource::<Time>().elapsed_secs_f64();
    for kind in [RecordKind::Room, RecordKind::Avatar, RecordKind::Inventory] {
        if !kinds.contains(&order(kind)) {
            continue;
        }
        match refusal(world, kind) {
            None => crate::ui::save_question::save_again(world, kind),
            Some(why) => {
                // The window holds what the refusal is about: a size to
                // bring down, a saved copy that could not be read.
                if let Some(mut panels) = world.get_resource_mut::<crate::ui::toolbar::UiPanels>() {
                    match kind {
                        RecordKind::Room => panels.world_editor = true,
                        RecordKind::Avatar => panels.avatar = true,
                        RecordKind::Inventory => panels.inventory = true,
                    }
                }
                if let Some(mut toasts) = world.get_resource_mut::<crate::notify::Toasts>() {
                    toasts.warn(
                        format!("Your {} is not saved: {why}", record_word(kind)),
                        now,
                    );
                }
            }
        }
    }
}

fn order(kind: RecordKind) -> u8 {
    match kind {
        RecordKind::Room => 0,
        RecordKind::Avatar => 1,
        RecordKind::Inventory => 2,
    }
}

/// Why `kind` cannot be saved from the toolbar right now: the editors' own
/// reasons ([`save_refusal`]), and the one they stop to ask a person about.
fn refusal(world: &World, kind: RecordKind) -> Option<String> {
    let signed_in = world.contains_resource::<AtprotoSession>()
        && world.contains_resource::<crate::oauth::OauthRefreshCtx>();
    let unread = |reason: &str| {
        Some(format!(
            "the saved one could not be read when you arrived ({reason}). Its window lets you \
             save over it."
        ))
    };
    let judge = |size, status: &PublishStatus| {
        save_refusal(true, signed_in, &size, status.is_publishing(), status)
    };
    match kind {
        RecordKind::Room => {
            if let Some(recovery) = world.get_resource::<RoomRecordRecovery>() {
                return unread(&recovery.reason);
            }
            let live = world.get_resource::<LiveRoomRecord>()?;
            judge(
                crate::pds::room::measure_publish(&live.0),
                &world.resource::<PublishFeedback<RoomRecord>>().status,
            )
        }
        RecordKind::Avatar => {
            if let Some(recovery) = world.get_resource::<AvatarRecordRecovery>() {
                return unread(&recovery.reason);
            }
            let live = world.get_resource::<LiveAvatarRecord>()?;
            judge(
                crate::pds::avatar::wardrobe::measure_publish(&live.0),
                &world.resource::<PublishFeedback<AvatarRecord>>().status,
            )
        }
        RecordKind::Inventory => {
            if let Some(recovery) = world.get_resource::<InventoryRecordRecovery>() {
                return unread(&recovery.reason);
            }
            let live = world.get_resource::<LiveInventoryRecord>()?;
            let most = crate::basis::bounds::MAX_INVENTORY_ITEMS;
            let count = live.0.item_count();
            if count > most {
                return Some(format!(
                    "it holds {count} things and {most} fit. Delete some first."
                ));
            }
            let scope = world
                .get_resource::<AtprotoSession>()
                .map(|session| session.session.token_set().scope.clone())
                .unwrap_or_default();
            if let Some(stored) = world.get_resource::<StoredInventoryRecord>()
                && let Some(why) = crate::pds::inventory::world::world_grant_refusal(
                    &live.0.worlds,
                    &stored.0.worlds,
                    &scope,
                )
            {
                return Some(why.to_owned());
            }
            judge(
                crate::pds::inventory::measure_publish_and_total(&live.0).0,
                &world.resource::<PublishFeedback<InventoryRecord>>().status,
            )
        }
    }
}

// ---------------------------------------------------------------------------
// The question on coming back
// ---------------------------------------------------------------------------

/// "from yesterday": how long ago, as one would say it.
fn when(written: u64, now: u64) -> String {
    let minutes = now.saturating_sub(written) / 60;
    let hours = minutes / 60;
    match (hours, minutes) {
        (0, 0..=1) => "from a moment ago".into(),
        (0, minutes) => format!("from {minutes} minutes ago"),
        (1, _) => "from an hour ago".into(),
        (2..=23, _) => format!("from {hours} hours ago"),
        (24..=47, _) => "from yesterday".into(),
        _ => format!("from {} days ago", hours / 24),
    }
}

/// What the dialog says, and for which records it asks.
#[derive(Debug, PartialEq, Eq)]
struct Wording {
    kinds: Vec<RecordKind>,
    body: Vec<String>,
    /// Going on would cost something somebody saved since.
    costs: bool,
}

/// The first thing to ask: everything whose saved copy is still the one it
/// was made on together, then each of the others by itself.
fn wording(asking: &[(RecordKind, &Question)], now: u64) -> Option<Wording> {
    let plain: Vec<_> = asking.iter().filter(|(_, q)| !q.newer).collect();
    if let Some((_, newest)) = plain.iter().max_by_key(|(_, q)| q.written) {
        let what: Vec<String> = plain
            .iter()
            .map(|(kind, q)| {
                format!(
                    "your {} ({} {})",
                    record_word(*kind),
                    q.changes,
                    plural(q.changes, "change", "changes")
                )
            })
            .collect();
        return Some(Wording {
            kinds: plain.iter().map(|(kind, _)| *kind).collect(),
            body: vec![
                format!(
                    "{}, kept {HERE}: {}.",
                    capital(&when(newest.written, now)),
                    and(&what)
                ),
                "Continue puts them back, and you go on where you stopped. Nothing is saved to \
                 your account until you press Save."
                    .into(),
            ],
            costs: false,
        });
    }
    let (kind, question) = asking.first()?;
    let word = record_word(*kind);
    let cost = if !question.lost.is_empty() {
        format!(
            "If you continue and then save, this is lost from the newer one: {}.",
            name_some(&question.lost, NAMED)
        )
    } else if *kind == RecordKind::Inventory {
        "Continue keeps both: what was changed there, and what you changed here.".into()
    } else {
        "If you continue and then save, yours takes its place, and what was taken away in the \
         newer one is back."
            .into()
    };
    Some(Wording {
        kinds: vec![*kind],
        body: vec![
            format!(
                "{}, kept {HERE}: your {word} ({} {}).",
                capital(&when(question.written, now)),
                question.changes,
                plural(question.changes, "change", "changes")
            ),
            format!("But your {word} was saved again since then. {cost}"),
            format!("Discard keeps the newer {word} and throws your unsaved changes away."),
        ],
        costs: !question.lost.is_empty() || *kind != RecordKind::Inventory,
    })
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// "a, b and c".
fn and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// A question about kept drafts stands: what photo mode, which hides every
/// dialog, gives way to. Follows [`Drafts`] by [`mark_question`].
#[derive(Resource)]
pub struct DraftQuestion;

/// Set [`DraftQuestion`] for as long as a draft waits for its answer.
pub(super) fn mark_question(
    drafts: Res<Drafts>,
    standing: Option<Res<DraftQuestion>>,
    mut commands: Commands,
) {
    let asks = drafts
        .keepers()
        .iter()
        .any(|keeper| matches!(keeper.stage, Stage::Asking(_)));
    if asks && standing.is_none() {
        commands.insert_resource(DraftQuestion);
    } else if !asks && standing.is_some() {
        commands.remove_resource::<DraftQuestion>();
    }
}

/// Ask about the drafts found on arrival. In game, while there are any
/// ([`DraftQuestion`]).
pub fn draft_question_ui(mut contexts: EguiContexts, mut commands: Commands, drafts: Res<Drafts>) {
    let asking: Vec<(RecordKind, &Question)> = drafts
        .keepers()
        .into_iter()
        .filter_map(|keeper| match &keeper.stage {
            Stage::Asking(question) => Some((keeper.kind, &**question)),
            _ => None,
        })
        .collect();
    let Some(wording) = wording(&asking, unix_now()) else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    if let Some(go_on) = draw(ctx, &wording) {
        let kinds = wording.kinds;
        commands.queue(move |world: &mut World| answer(world, &kinds, go_on));
    }
}

/// The dialog; `Some(true)` for Continue. It takes no Esc: either answer
/// means something, and a third one would leave a draft waiting that the
/// next change would have to overwrite.
fn draw(ctx: &egui::Context, wording: &Wording) -> Option<bool> {
    crate::ui::confirm::note_modal_open(ctx);
    let mut said = None;
    egui::Modal::new(egui::Id::new("kept-drafts")).show(ctx, |ui| {
        let theme = crate::ui::theme::current(ui.ctx());
        // On a phone the window is narrower than the dialog would like.
        ui.set_max_width(420.0_f32.min(ui.ctx().viewport_rect().width() - 48.0));
        ui.heading("You have unsaved changes");
        for line in &wording.body {
            ui.add_space(4.0);
            ui.label(line);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let go_on = if wording.costs {
                crate::ui::confirm::danger_button("Continue", &theme)
            } else {
                egui::Button::new(egui::RichText::new("Continue").strong())
            };
            if ui.add(go_on).clicked() {
                said = Some(true);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(crate::ui::confirm::danger_button("Discard", &theme))
                    .on_hover_text("Throws the unsaved changes away. This cannot be undone.")
                    .clicked()
                {
                    said = Some(false);
                }
            });
        });
        ui.add_space(4.0);
        // It refuses Esc, so it says so.
        ui.small("Choose one to go on - this dialog has no dismiss.");
    });
    said
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::drafts::Record;

    fn question(changes: usize, hours: u64, lost: &[&str]) -> Question {
        Question {
            session: String::new(),
            mine: Record::Inventory(Box::default()),
            written: 1_000_000 - hours * 3600,
            changes,
            lost: lost.iter().map(|name| (*name).to_owned()).collect(),
            adopt: Vec::new(),
            newer: !lost.is_empty(),
            texts: Default::default(),
        }
    }

    #[test]
    fn an_age_is_said_as_one_would_say_it() {
        let ago = |secs: u64| when(1_000_000 - secs, 1_000_000);
        assert_eq!(ago(20), "from a moment ago");
        assert_eq!(ago(12 * 60), "from 12 minutes ago");
        assert_eq!(ago(3700), "from an hour ago");
        assert_eq!(ago(5 * 3600), "from 5 hours ago");
        assert_eq!(ago(30 * 3600), "from yesterday");
        assert_eq!(ago(80 * 3600), "from 3 days ago");
        assert_eq!(
            when(2_000_000, 1_000_000),
            "from a moment ago",
            "a clock set back"
        );
    }

    /// The everyday question is one question, whatever was changed; a record
    /// somebody saved since is asked about by itself, and says what goes.
    #[test]
    fn a_newer_saved_copy_is_asked_about_by_itself() {
        let (room, avatar) = (question(12, 30, &[]), question(1, 31, &[]));
        let stash = question(2, 30, &["\"lantern\""]);
        let all = [
            (RecordKind::Room, &room),
            (RecordKind::Avatar, &avatar),
            (RecordKind::Inventory, &stash),
        ];
        let first = wording(&all, 1_000_000).expect("something to ask");
        assert_eq!(first.kinds, [RecordKind::Room, RecordKind::Avatar]);
        assert!(!first.costs);
        assert!(
            first.body[0].starts_with("From yesterday, kept "),
            "{first:?}"
        );
        assert!(
            first.body[0].contains("your world (12 changes) and your avatar (1 change)"),
            "{first:?}"
        );

        let then = wording(&all[2..], 1_000_000).expect("the other one");
        assert_eq!(then.kinds, [RecordKind::Inventory]);
        assert!(then.costs);
        assert!(
            then.body.iter().any(|line| line.contains("\"lantern\"")),
            "{then:?}"
        );
        assert_eq!(wording(&[], 1_000_000), None);
    }

    #[test]
    fn the_button_counts_and_goes_away() {
        let mut state = ButtonState::default();
        assert_eq!(state.label(), None, "nothing changed, no button");
        state.changes = vec![("world", 1)];
        assert_eq!(state.label().as_deref(), Some("Save - 1 change"));
        state.changes = vec![("world", 11), ("avatar", 1)];
        assert_eq!(state.label().as_deref(), Some("Save - 12 changes"));
        assert_eq!(state.short_label(), "Save 12");
        assert!(state.hover().contains("your world (11), your avatar (1)"));
        state.saving = true;
        assert_eq!(state.label().as_deref(), Some("Saving..."));
        let unreadable = ButtonState {
            uncounted: true,
            ..Default::default()
        };
        assert_eq!(unreadable.label().as_deref(), Some("Save"));
    }
}
