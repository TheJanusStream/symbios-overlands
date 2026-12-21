//! A game's panel (#2021, Group 34 round 3): its rules, in list order, each
//! a row headed by its number and a line saying what it does, to open, edit,
//! move up or down and remove.
//!
//! A rule is a trigger ("when the visit begins", "when an area is entered")
//! and the actions it runs, each picked from a fixed list and worded for a
//! person, never by its record word. Every name a rule holds is picked from
//! the world ([`GameChoices`], read once a frame for the selected item
//! through the tree's source, as a zone's courses are) or, for a hunt, a
//! course and a timer, typed as a course's name is. Text is written when
//! the field lets go of the keyboard (Enter, or a click away), never at
//! each keystroke, cut at the record's bounds as the sanitiser would cut
//! it. Every edit names itself for the undo list and writes only a real
//! change (#879).
//!
//! A game this build cannot read whole (`RulesParams::is_inert`) is not
//! drawn here: its summary stays read-only ([`super::play::draw_rules_summary`]),
//! so the panel never writes back a game it only half knows.

use bevy_egui::egui;

use crate::pds::limits::{
    MAX_GATE_ORDER, MAX_PLAY_NAME_CHARS, MAX_RULE_ACTIONS, MAX_RULE_AREAS, MAX_RULE_TEXT_CHARS,
    MAX_RULES_PER_GAME, MIN_RULE_TIMER_S,
};
use crate::pds::rules::{
    AreaParts, CourseParts, EnterMode, EnteredParts, GameParts, GateParts, HuntParts, LeftParts,
    MessageParts, NoParts, PieceParts, Rule, RuleAction, RuleRepeat, RuleSound, RuleTrigger,
    RulesParams, SoundParts, StartTimerParts, TimerParts,
};
use crate::play::check::GameChoices;

use super::super::widgets::{drag_u32, text_draft_row};
use super::play::{hint, name_row};

/// The triggers, as the panel offers them: the record's word and what a
/// person reads after "When".
const TRIGGERS: [(&str, &str); 9] = [
    ("visit_began", "the visit begins"),
    ("entered", "an area is entered"),
    ("left", "an area is left"),
    ("piece_found", "a piece of a hunt is found"),
    ("hunt_completed", "a hunt is completed"),
    ("run_started", "a run of a course starts"),
    ("gate_passed", "a gate is passed"),
    ("run_finished", "a run is finished"),
    ("timer_ran_out", "a timer runs out"),
];

/// The actions, as the panel offers them.
const ACTIONS: [(&str, &str); 10] = [
    ("show", "Show a piece"),
    ("hide", "Hide a piece"),
    ("sound", "Play a sound"),
    ("message", "Show a message"),
    ("move_to", "Move the visitor to an area"),
    ("back_to_gate", "Move the visitor back to the last gate"),
    ("start_timer", "Start a timer"),
    ("stop_timer", "Stop a timer"),
    ("stop_run", "Stop the run"),
    ("start_over", "Start a game over"),
];

/// The sounds, as the panel offers them.
const SOUNDS: [(RuleSound, &str); 7] = [
    (RuleSound::Chime, "Chime"),
    (RuleSound::Bell, "Bell"),
    (RuleSound::Gong, "Gong"),
    (RuleSound::Door, "Door"),
    (RuleSound::Click, "Click"),
    (RuleSound::Buzz, "Buzz"),
    (RuleSound::Fanfare, "Fanfare"),
];

/// How an `entered` trigger reads its areas, as the panel offers it.
const MODES: [(EnterMode, &str, &str); 3] = [
    (
        EnterMode::Any,
        "Any one",
        "Entering any one of the areas sets it off.",
    ),
    (
        EnterMode::All,
        "All, in any order",
        "Having entered every one of the areas, in any order, sets it off.",
    ),
    (
        EnterMode::Order,
        "In this order",
        "Entering the areas in the listed order sets it off; entering one out of order \
         starts the order again and runs the actions for a wrong step.",
    ),
];

/// How often a rule fires, as the panel offers it.
const REPEATS: [(RuleRepeat, &str, &str); 2] = [
    (
        RuleRepeat::Once,
        "Once a visit",
        "It fires the first time, and again only once the game starts over.",
    ),
    (
        RuleRepeat::Every,
        "Every time",
        "It fires every time its trigger happens.",
    ),
];

/// Why "+ Rule" is refused at the cap.
fn rules_full() -> String {
    format!("A game holds at most {MAX_RULES_PER_GAME} rules.")
}

/// Why "+ Action" is refused at the cap.
fn actions_full() -> String {
    format!("A rule runs at most {MAX_RULE_ACTIONS} actions here.")
}

/// Why "+ Area" is refused at the cap.
fn areas_full() -> String {
    format!("A trigger names at most {MAX_RULE_AREAS} areas.")
}

/// `items` joined for a sentence: "a", "a or b", "a, b or c".
fn joined(items: &[String], last: &str) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., tail] => format!("{} {last} {tail}", init.join(", ")),
    }
}

/// A name for a line, or `fallback` when none is set.
fn or<'a>(name: &'a str, fallback: &'a str) -> &'a str {
    if name.is_empty() { fallback } else { name }
}

/// A count of seconds as a person reads it: "45 s", "2 min", "1 min 30 s".
pub(super) fn duration(seconds: u32) -> String {
    match (seconds / 60, seconds % 60) {
        (0, s) => format!("{s} s"),
        (m, 0) => format!("{m} min"),
        (m, s) => format!("{m} min {s} s"),
    }
}

/// What sets a rule off, for its row's heading.
pub(super) fn trigger_line(trigger: &RuleTrigger) -> String {
    match trigger {
        RuleTrigger::VisitBegan(_) => "the visit begins".into(),
        RuleTrigger::Entered(parts) if parts.areas.is_empty() => "an area is entered".into(),
        // One area reads the same in every mode: "plate is entered" (the
        // check warns of an order of one).
        RuleTrigger::Entered(parts) => match (parts.mode, parts.areas.as_slice()) {
            (EnterMode::Unknown, _) => "an area is entered".into(),
            (_, [one]) => format!("{one} is entered"),
            (EnterMode::Any, _) => format!("{} is entered", joined(&parts.areas, "or")),
            (EnterMode::All, _) => format!("all of {} are entered", joined(&parts.areas, "and")),
            (EnterMode::Order, _) => {
                format!("{} are entered in this order", parts.areas.join(", "))
            }
        },
        RuleTrigger::Left(parts) if parts.areas.is_empty() => "an area is left".into(),
        RuleTrigger::Left(parts) => format!("{} is left", joined(&parts.areas, "or")),
        RuleTrigger::PieceFound(parts) => {
            format!("a piece of {} is found", or(&parts.hunt, "a hunt"))
        }
        RuleTrigger::HuntCompleted(parts) => {
            format!("{} is completed", or(&parts.hunt, "a hunt"))
        }
        RuleTrigger::RunStarted(parts) => {
            format!("a run of {} starts", or(&parts.course, "a course"))
        }
        RuleTrigger::GatePassed(parts) => match parts.gate {
            Some(order) => format!(
                "gate {order} of {} is passed",
                or(&parts.course, "a course")
            ),
            None => format!("a gate of {} is passed", or(&parts.course, "a course")),
        },
        RuleTrigger::RunFinished(parts) => {
            format!("a run of {} is finished", or(&parts.course, "a course"))
        }
        RuleTrigger::TimerRanOut(parts) => {
            format!("timer {} runs out", or(&parts.timer, "(no name)"))
        }
        RuleTrigger::Unknown => "something this build does not know".into(),
    }
}

/// What an action does, for its rule's heading.
pub(super) fn action_line(action: &RuleAction) -> String {
    match action {
        RuleAction::Show(parts) => format!("show {}", or(&parts.piece, "a piece")),
        RuleAction::Hide(parts) => format!("hide {}", or(&parts.piece, "a piece")),
        RuleAction::Sound(parts) => format!(
            "play {}",
            SOUNDS
                .iter()
                .find(|(sound, _)| *sound == parts.sound)
                .map_or("a sound", |(_, name)| name)
        ),
        RuleAction::Message(_) => "show a message".into(),
        RuleAction::MoveTo(parts) => format!("move the visitor to {}", or(&parts.area, "an area")),
        RuleAction::BackToGate(parts) => format!(
            "move the visitor back to the last gate of {}",
            or(&parts.course, "a course")
        ),
        RuleAction::StartTimer(parts) => format!(
            "start timer {} ({})",
            or(&parts.timer, "(no name)"),
            duration(parts.seconds)
        ),
        RuleAction::StopTimer(parts) => format!("stop timer {}", or(&parts.timer, "(no name)")),
        RuleAction::StopRun(_) => "stop the run".into(),
        RuleAction::StartOver(parts) => format!("start {} over", or(&parts.game, "a game")),
        RuleAction::Unknown => "something this build does not know".into(),
    }
}

/// A rule's heading: its number, what sets it off and what it does.
pub(super) fn rule_line(number: usize, rule: &Rule) -> String {
    let then = if rule.then.is_empty() {
        "nothing yet".to_owned()
    } else {
        rule.then
            .iter()
            .map(action_line)
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!("{number}. When {}: {then}", trigger_line(&rule.when))
}

/// A fresh trigger of `word`, keeping what `from` names that it can name
/// too: the areas of an entered or a left, the hunt of a find or a
/// completion, the course of a run's start, a gate or a finish.
fn trigger_of(word: &str, from: &RuleTrigger) -> RuleTrigger {
    let areas = from.areas().to_vec();
    let hunt = from.hunt().unwrap_or_default().to_owned();
    let course = from.course().unwrap_or_default().to_owned();
    match word {
        "entered" => RuleTrigger::Entered(EnteredParts {
            areas,
            ..Default::default()
        }),
        "left" => RuleTrigger::Left(LeftParts {
            areas,
            ..Default::default()
        }),
        "piece_found" => RuleTrigger::PieceFound(HuntParts {
            hunt,
            ..Default::default()
        }),
        "hunt_completed" => RuleTrigger::HuntCompleted(HuntParts {
            hunt,
            ..Default::default()
        }),
        "run_started" => RuleTrigger::RunStarted(CourseParts {
            course,
            ..Default::default()
        }),
        "gate_passed" => RuleTrigger::GatePassed(GateParts {
            course,
            ..Default::default()
        }),
        "run_finished" => RuleTrigger::RunFinished(CourseParts {
            course,
            ..Default::default()
        }),
        "timer_ran_out" => RuleTrigger::TimerRanOut(TimerParts::default()),
        _ => RuleTrigger::VisitBegan(NoParts::default()),
    }
}

/// A fresh action of `word`, keeping what `from` names that it can name
/// too: the piece between a show and a hide, the timer between a start and
/// a stop.
fn action_of(word: &str, from: Option<&RuleAction>) -> RuleAction {
    let piece = from
        .and_then(RuleAction::piece)
        .unwrap_or_default()
        .to_owned();
    let timer = from
        .and_then(RuleAction::timer)
        .unwrap_or_default()
        .to_owned();
    match word {
        "show" => RuleAction::Show(PieceParts {
            piece,
            ..Default::default()
        }),
        "hide" => RuleAction::Hide(PieceParts {
            piece,
            ..Default::default()
        }),
        "sound" => RuleAction::Sound(SoundParts::default()),
        "move_to" => RuleAction::MoveTo(AreaParts::default()),
        "back_to_gate" => RuleAction::BackToGate(CourseParts::default()),
        "start_timer" => RuleAction::StartTimer(StartTimerParts {
            timer,
            ..Default::default()
        }),
        "stop_timer" => RuleAction::StopTimer(TimerParts {
            timer,
            ..Default::default()
        }),
        "stop_run" => RuleAction::StopRun(NoParts::default()),
        "start_over" => RuleAction::StartOver(GameParts::default()),
        _ => RuleAction::Message(MessageParts::default()),
    }
}

/// A move asked of a list's row, done once the list is let go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    Up(usize),
    Down(usize),
    Remove(usize),
}

impl Move {
    /// Do it to `list`. Whether it changed it.
    fn apply<T>(self, list: &mut Vec<T>) -> bool {
        match self {
            Move::Up(i) if i > 0 && i < list.len() => list.swap(i - 1, i),
            Move::Down(i) if i + 1 < list.len() => list.swap(i, i + 1),
            Move::Remove(i) if i < list.len() => {
                list.remove(i);
            }
            _ => return false,
        }
        true
    }

    /// What the undo list calls it, of a `noun`.
    fn label(self, noun: &str) -> String {
        match self {
            Move::Up(_) => format!("move {noun} up"),
            Move::Down(_) => format!("move {noun} down"),
            Move::Remove(_) => format!("remove {noun}"),
        }
    }
}

/// Carry the rule rows' open states along with move `m` of the rules
/// themselves (`len` of them before it). egui keeps a row's state by its
/// position, so without this a rule moved up would take the state of the
/// row above, shutting under the cursor while the rule it passed opened;
/// and a removal would open whichever row slid into its place (#2021
/// critic L4). `id_of` gives row `i`'s state id.
fn carry_open_rows(ctx: &egui::Context, id_of: impl Fn(usize) -> egui::Id, m: Move, len: usize) {
    use egui::collapsing_header::CollapsingState;
    let open = |i: usize| CollapsingState::load(ctx, id_of(i)).is_some_and(|state| state.is_open());
    let set = |i: usize, is_open: bool| {
        let mut state = CollapsingState::load_with_default_open(ctx, id_of(i), false);
        if state.is_open() != is_open {
            state.set_open(is_open);
            state.store(ctx);
        }
    };
    match m {
        Move::Up(i) if i > 0 && i < len => {
            let (above, moved) = (open(i - 1), open(i));
            set(i - 1, moved);
            set(i, above);
        }
        Move::Down(i) if i + 1 < len => {
            let (moved, below) = (open(i), open(i + 1));
            set(i, below);
            set(i + 1, moved);
        }
        Move::Remove(i) if i < len => {
            for j in i..len - 1 {
                set(j, open(j + 1));
            }
            set(len - 1, false);
        }
        _ => {}
    }
}

/// The Up, Down and Remove buttons of row `i` of `len`.
fn move_buttons(ui: &mut egui::Ui, i: usize, len: usize, noun: &str) -> Option<Move> {
    let mut asked = None;
    if ui
        .add_enabled(i > 0, egui::Button::new("Up").small())
        .on_hover_text(format!("Move this {noun} up the list."))
        .on_disabled_hover_text(format!("This {noun} is first."))
        .clicked()
    {
        asked = Some(Move::Up(i));
    }
    if ui
        .add_enabled(i + 1 < len, egui::Button::new("Down").small())
        .on_hover_text(format!("Move this {noun} down the list."))
        .on_disabled_hover_text(format!("This {noun} is last."))
        .clicked()
    {
        asked = Some(Move::Down(i));
    }
    if ui
        .add(egui::Button::new("Remove").small())
        .on_hover_text(format!("Take this {noun} out."))
        .clicked()
    {
        asked = Some(Move::Remove(i));
    }
    asked
}

/// A row of selectable choices, writing only a change.
fn choices<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    offered: &[(T, &str, &str)],
    undo_noun: &str,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        for (choice, name, tip) in offered {
            if ui
                .selectable_label(*value == *choice, *name)
                .on_hover_text(*tip)
                .clicked()
                && *value != *choice
            {
                *value = *choice;
                undo_label.set(format!("{undo_noun} {name}"));
                *dirty = true;
            }
        }
    });
}

/// A name picked from `offered` (the first `first` of them set apart from
/// the rest by a line), shown as `current` or "Pick one". Writes only a
/// change.
#[allow(clippy::too_many_arguments)]
fn pick_row(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    current: &mut String,
    offered: &[String],
    first: usize,
    hover: &str,
    undo_noun: &str,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        let shown = if current.is_empty() {
            "Pick one"
        } else {
            current.as_str()
        };
        egui::ComboBox::from_id_salt(id)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                if offered.is_empty() {
                    ui.label("(none in this world)");
                }
                for (i, name) in offered.iter().enumerate() {
                    if i == first && i > 0 {
                        ui.separator();
                    }
                    if ui
                        .selectable_label(name == current, name.as_str())
                        .clicked()
                        && name != current
                    {
                        *current = name.clone();
                        undo_label.set(undo_noun.to_owned());
                        *dirty = true;
                    }
                }
            })
            .response
            .on_hover_text(hover);
    });
}

/// The world's lists, or none.
fn lists(choices: Option<&GameChoices>) -> GameChoices {
    choices.cloned().unwrap_or_default()
}

/// A game's rules, to edit: every rule's row, then "+ Rule".
pub(super) fn draw_game_editor(
    ui: &mut egui::Ui,
    salt: &str,
    game: &mut RulesParams,
    choices: Option<&GameChoices>,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    let world = lists(choices);
    hint(
        ui,
        "A game works without being placed: it runs from the visit's beginning. Each rule \
         answers what a visitor does with what it lists, in order.",
    );
    let len = game.rules.len();
    let mut asked = None;
    for (i, rule) in game.rules.iter_mut().enumerate() {
        let id = ui.make_persistent_id((salt, "rule", i));
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false)
            .show_header(ui, |ui| {
                ui.label(rule_line(i + 1, rule));
            })
            .body(|ui| {
                ui.horizontal(|ui| {
                    if let Some(m) = move_buttons(ui, i, len, "rule") {
                        asked = Some(m);
                    }
                });
                draw_rule(
                    ui,
                    &format!("{salt}/rule{i}"),
                    rule,
                    &world,
                    dirty,
                    undo_label,
                );
            });
    }
    if let Some(m) = asked
        && m.apply(&mut game.rules)
    {
        carry_open_rows(
            ui.ctx(),
            |i| ui.make_persistent_id((salt, "rule", i)),
            m,
            len,
        );
        undo_label.set(m.label("game rule"));
        *dirty = true;
    }
    if len == 0 {
        hint(ui, "No rules yet.");
    }
    let full = game.rules.len() >= MAX_RULES_PER_GAME;
    if ui
        .add_enabled(!full, egui::Button::new("+ Rule"))
        .on_hover_text("Add a rule that fires as the visit begins, with no actions yet.")
        .on_disabled_hover_text(rules_full())
        .clicked()
    {
        game.rules.push(Rule::new(
            RuleTrigger::VisitBegan(NoParts::default()),
            Vec::new(),
        ));
        // The new rule opens, ready to fill.
        let id = ui.make_persistent_id((salt, "rule", game.rules.len() - 1));
        let mut state =
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
        state.set_open(true);
        state.store(ui.ctx());
        undo_label.set("add game rule".to_owned());
        *dirty = true;
    }
}

/// One rule's trigger, how often it fires, its actions and, for an order of
/// areas, its actions on a wrong step.
fn draw_rule(
    ui: &mut egui::Ui,
    salt: &str,
    rule: &mut Rule,
    world: &GameChoices,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    ui.horizontal(|ui| {
        ui.label("When");
        let word = rule.when.word();
        let shown = TRIGGERS
            .iter()
            .find(|(w, _)| *w == word)
            .map_or("something this build does not know", |(_, name)| name);
        egui::ComboBox::from_id_salt((salt, "when"))
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for (w, name) in TRIGGERS {
                    if ui.selectable_label(w == word, name).clicked() && w != word {
                        rule.when = trigger_of(w, &rule.when);
                        undo_label.set(format!("rule trigger {name}"));
                        *dirty = true;
                    }
                }
            })
            .response
            .on_hover_text("What sets this rule off.");
    });
    draw_trigger_parts(ui, salt, &mut rule.when, world, dirty, undo_label);
    choices(
        ui,
        "Fires:",
        &mut rule.repeat,
        &REPEATS,
        "rule fires",
        dirty,
        undo_label,
    );
    ui.label(egui::RichText::new("Then:").strong());
    draw_actions(
        ui,
        &format!("{salt}/then"),
        &mut rule.then,
        world,
        "action",
        true,
        dirty,
        undo_label,
    );
    // Only an order of areas has a wrong step. A rule whose trigger stopped
    // being one keeps its wrong-step actions in the record (nothing is
    // dropped unasked), so they stay listed, said never to run, to be taken
    // out or run again by setting the order back - not hidden while the
    // check warns of them (#2021 critic M1).
    let order = rule.when.is_order();
    if order || !rule.wrong.is_empty() {
        ui.label(egui::RichText::new("On a wrong step:").strong())
            .on_hover_text(
                "Run when a listed area is entered out of order: the order starts again.",
            );
        if !order {
            hint(
                ui,
                "These never run: only areas entered in this order have a wrong step. Remove \
                 them, or set the trigger back to an order of areas.",
            );
        }
        draw_actions(
            ui,
            &format!("{salt}/wrong"),
            &mut rule.wrong,
            world,
            "action on a wrong step",
            order,
            dirty,
            undo_label,
        );
    }
}

/// The parts of a trigger: its areas, its hunt, its course and gate, its
/// timer.
fn draw_trigger_parts(
    ui: &mut egui::Ui,
    salt: &str,
    trigger: &mut RuleTrigger,
    world: &GameChoices,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    match trigger {
        RuleTrigger::Entered(parts) => {
            choices(
                ui,
                "Which:",
                &mut parts.mode,
                &MODES,
                "entered",
                dirty,
                undo_label,
            );
            let ordered = parts.mode == EnterMode::Order;
            draw_areas(ui, &mut parts.areas, ordered, world, dirty, undo_label);
        }
        RuleTrigger::Left(parts) => {
            draw_areas(ui, &mut parts.areas, false, world, dirty, undo_label);
        }
        RuleTrigger::PieceFound(parts) | RuleTrigger::HuntCompleted(parts) => name_row(
            ui,
            salt,
            "Hunt:",
            &mut parts.hunt,
            &world.hunts,
            &format!(
                "The hunt, by the name its pieces share: at most {MAX_PLAY_NAME_CHARS} \
                 characters. Press Enter, or click away, to apply it."
            ),
            "The hunts this world's pieces name.",
            "trigger hunt",
            dirty,
            undo_label,
        ),
        RuleTrigger::RunStarted(parts) | RuleTrigger::RunFinished(parts) => name_row(
            ui,
            salt,
            "Course:",
            &mut parts.course,
            &world.courses,
            &course_hover(),
            "The courses this world's zones name.",
            "trigger course",
            dirty,
            undo_label,
        ),
        RuleTrigger::GatePassed(parts) => {
            name_row(
                ui,
                salt,
                "Course:",
                &mut parts.course,
                &world.courses,
                &course_hover(),
                "The courses this world's zones name.",
                "trigger course",
                dirty,
                undo_label,
            );
            ui.horizontal(|ui| {
                ui.label("Gate:");
                if ui
                    .selectable_label(parts.gate.is_none(), "Any gate")
                    .on_hover_text("Passing any gate of the course sets it off.")
                    .clicked()
                    && parts.gate.is_some()
                {
                    parts.gate = None;
                    undo_label.set("trigger gate any".to_owned());
                    *dirty = true;
                }
                if ui
                    .selectable_label(parts.gate.is_some(), "Gate number")
                    .on_hover_text("Passing the gate of this order sets it off.")
                    .clicked()
                    && parts.gate.is_none()
                {
                    parts.gate = Some(1);
                    undo_label.set("trigger gate number".to_owned());
                    *dirty = true;
                }
                if let Some(order) = &mut parts.gate {
                    let mut moved = false;
                    drag_u32(ui, "", order, 1, MAX_GATE_ORDER, &mut moved).on_hover_text(format!(
                        "The gate's order in the course, 1 to {MAX_GATE_ORDER}."
                    ));
                    if moved {
                        undo_label.set("trigger gate number".to_owned());
                        *dirty = true;
                    }
                }
            });
        }
        RuleTrigger::TimerRanOut(parts) => {
            timer_row(ui, salt, &mut parts.timer, world, dirty, undo_label)
        }
        RuleTrigger::VisitBegan(_) => hint(
            ui,
            "On arrival, after every edit, and when the game starts over: where a game says \
             what starts hidden.",
        ),
        RuleTrigger::Unknown => {}
    }
}

fn course_hover() -> String {
    format!(
        "The course, by the name its zones share: at most {MAX_PLAY_NAME_CHARS} characters. \
         Press Enter, or click away, to apply it."
    )
}

/// A timer's name, typed or picked from the timers the world's games start.
fn timer_row(
    ui: &mut egui::Ui,
    salt: &str,
    timer: &mut String,
    world: &GameChoices,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    name_row(
        ui,
        salt,
        "Timer:",
        timer,
        &world.timers,
        &format!(
            "The timer, by its name: at most {MAX_PLAY_NAME_CHARS} characters. Press Enter, \
             or click away, to apply it."
        ),
        "The timers this world's games start.",
        "timer name",
        dirty,
        undo_label,
    );
}

/// The areas a trigger names: each with its buttons (Up and Down too when
/// the order counts), and "+ Area" to pick another of the world's.
#[allow(clippy::too_many_arguments)]
fn draw_areas(
    ui: &mut egui::Ui,
    areas: &mut Vec<String>,
    ordered: bool,
    world: &GameChoices,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    let len = areas.len();
    let mut asked = None;
    for (i, area) in areas.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label(if ordered {
                format!("{}. {area}", i + 1)
            } else {
                area.clone()
            });
            if ordered {
                if let Some(m) = move_buttons(ui, i, len, "area") {
                    asked = Some(m);
                }
            } else if ui
                .add(egui::Button::new("Remove").small())
                .on_hover_text("Take this area out.")
                .clicked()
            {
                asked = Some(Move::Remove(i));
            }
        });
    }
    if let Some(m) = asked
        && m.apply(areas)
    {
        undo_label.set(m.label("trigger area"));
        *dirty = true;
    }
    let others: Vec<&String> = world.areas.iter().filter(|a| !areas.contains(a)).collect();
    let full = areas.len() >= MAX_RULE_AREAS;
    ui.horizontal(|ui| {
        let mut add = ui.add_enabled_ui(!full && !others.is_empty(), |ui| {
            ui.menu_button("+ Area", |ui| {
                for area in &others {
                    if ui.button(area.as_str()).clicked() {
                        areas.push((*area).clone());
                        undo_label.set("add trigger area".to_owned());
                        *dirty = true;
                        ui.close();
                    }
                }
            })
        });
        add.response = if full {
            add.response.on_disabled_hover_text(areas_full())
        } else if others.is_empty() {
            add.response.on_disabled_hover_text(
                "No other area in this world: give a zone the role Area, or place a Pressure \
                 Plate or a Shrine from the Catalogue.",
            )
        } else {
            add.response
                .on_hover_text("Name another of this world's areas.")
        };
    });
}

/// A list of actions: each a row with its choice, its parts and its
/// buttons, then "+ Action" where `may_add` (not under a wrong step that
/// can never come).
#[allow(clippy::too_many_arguments)]
fn draw_actions(
    ui: &mut egui::Ui,
    salt: &str,
    actions: &mut Vec<RuleAction>,
    world: &GameChoices,
    noun: &str,
    may_add: bool,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    let len = actions.len();
    let mut asked = None;
    for (i, action) in actions.iter_mut().enumerate() {
        let salt = format!("{salt}{i}");
        ui.horizontal(|ui| {
            ui.label(format!("{}.", i + 1));
            let word = action.word();
            let shown = ACTIONS
                .iter()
                .find(|(w, _)| *w == word)
                .map_or("something this build does not know", |(_, name)| name);
            egui::ComboBox::from_id_salt((&salt, "do"))
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (w, name) in ACTIONS {
                        if ui.selectable_label(w == word, name).clicked() && w != word {
                            *action = action_of(w, Some(action));
                            undo_label.set(format!("rule action {name}"));
                            *dirty = true;
                        }
                    }
                })
                .response
                .on_hover_text("What this action does.");
            if let Some(m) = move_buttons(ui, i, len, noun) {
                asked = Some(m);
            }
        });
        ui.indent((&salt, "parts"), |ui| {
            draw_action_parts(ui, &salt, action, world, dirty, undo_label);
        });
    }
    if let Some(m) = asked
        && m.apply(actions)
    {
        undo_label.set(m.label(noun));
        *dirty = true;
    }
    if !may_add {
        return;
    }
    let full = actions.len() >= MAX_RULE_ACTIONS;
    let mut add = ui.add_enabled_ui(!full, |ui| {
        ui.menu_button("+ Action", |ui| {
            for (w, name) in ACTIONS {
                if ui.button(name).clicked() {
                    actions.push(action_of(w, None));
                    undo_label.set(format!("add {noun}"));
                    *dirty = true;
                    ui.close();
                }
            }
        })
    });
    add.response = if full {
        add.response.on_disabled_hover_text(actions_full())
    } else {
        add.response.on_hover_text(format!("Add an {noun}."))
    };
}

/// One action's parts.
fn draw_action_parts(
    ui: &mut egui::Ui,
    salt: &str,
    action: &mut RuleAction,
    world: &GameChoices,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    match action {
        RuleAction::Show(parts) | RuleAction::Hide(parts) => pick_row(
            ui,
            (salt, "piece"),
            "Piece:",
            &mut parts.piece,
            &world.pieces,
            world.placed,
            "One of this world's items: those placed one by one first.",
            "action piece",
            dirty,
            undo_label,
        ),
        RuleAction::Sound(parts) => {
            ui.horizontal_wrapped(|ui| {
                ui.label("Sound:");
                for (sound, name) in SOUNDS {
                    if ui
                        .selectable_label(parts.sound == sound, name)
                        .on_hover_text("Played at the visitor.")
                        .clicked()
                        && parts.sound != sound
                    {
                        parts.sound = sound;
                        undo_label.set(format!("action sound {name}"));
                        *dirty = true;
                    }
                }
            });
        }
        RuleAction::Message(parts) => {
            ui.horizontal(|ui| {
                ui.label("Text:");
                let out = text_draft_row(
                    ui,
                    (salt, "text"),
                    &parts.text,
                    260.0,
                    &format!(
                        "A line on the visitor's screen, at most {MAX_RULE_TEXT_CHARS} \
                         characters. Press Enter, or click away, to apply it."
                    ),
                    |_| None,
                );
                if let Some(committed) = out.committed {
                    // Cleaned as the sanitiser cleans it - invisible and
                    // control characters out, trimmed, then cut - so the
                    // record holds what was written here and no later
                    // pass writes it again (#2021 critic L5).
                    let text =
                        crate::pds::sanitize::names::clean_name(&committed, MAX_RULE_TEXT_CHARS)
                            .unwrap_or_default();
                    if text != parts.text {
                        parts.text = text;
                        undo_label.set("action message".to_owned());
                        *dirty = true;
                    }
                }
            });
        }
        RuleAction::MoveTo(parts) => pick_row(
            ui,
            (salt, "area"),
            "Area:",
            &mut parts.area,
            &world.areas,
            0,
            "One of this world's areas: the visitor is set down in it.",
            "action area",
            dirty,
            undo_label,
        ),
        RuleAction::BackToGate(parts) => name_row(
            ui,
            salt,
            "Course:",
            &mut parts.course,
            &world.courses,
            &course_hover(),
            "The courses this world's zones name.",
            "action course",
            dirty,
            undo_label,
        ),
        RuleAction::StartTimer(parts) => {
            timer_row(ui, salt, &mut parts.timer, world, dirty, undo_label);
            ui.horizontal(|ui| {
                ui.label("Time:");
                let (mut minutes, mut seconds) = (parts.seconds / 60, parts.seconds % 60);
                let mut moved = false;
                drag_u32(ui, "min", &mut minutes, 0, 60, &mut moved)
                    .on_hover_text("Minutes, up to an hour in all.");
                drag_u32(ui, "s", &mut seconds, 0, 59, &mut moved).on_hover_text("Seconds.");
                let total = (minutes * 60 + seconds)
                    .clamp(MIN_RULE_TIMER_S, crate::pds::limits::MAX_RULE_TIMER_S);
                if moved && total != parts.seconds {
                    parts.seconds = total;
                    undo_label.set("action timer time".to_owned());
                    *dirty = true;
                }
            });
        }
        RuleAction::StopTimer(parts) => {
            timer_row(ui, salt, &mut parts.timer, world, dirty, undo_label)
        }
        RuleAction::StartOver(parts) => pick_row(
            ui,
            (salt, "game"),
            "Game:",
            &mut parts.game,
            &world.games,
            0,
            "One of this world's games: it starts over, with every game whose triggers name a \
             hunt or a course its triggers name.",
            "action game",
            dirty,
            undo_label,
        ),
        RuleAction::StopRun(_) => hint(ui, "The run under way ends, without a time."),
        RuleAction::Unknown => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duration_reads_in_minutes_and_seconds() {
        assert_eq!(duration(45), "45 s");
        assert_eq!(duration(120), "2 min");
        assert_eq!(duration(90), "1 min 30 s");
    }

    #[test]
    fn a_rule_line_says_what_sets_it_off_and_what_it_does() {
        let mut rule = Rule::new(
            RuleTrigger::Entered(EnteredParts {
                areas: vec!["a".into(), "b".into(), "c".into()],
                mode: EnterMode::Order,
                ..Default::default()
            }),
            vec![
                RuleAction::Show(PieceParts {
                    piece: "door".into(),
                    ..Default::default()
                }),
                RuleAction::StartTimer(StartTimerParts {
                    timer: "escape".into(),
                    seconds: 90,
                    ..Default::default()
                }),
            ],
        );
        assert_eq!(
            rule_line(2, &rule),
            "2. When a, b, c are entered in this order: show door, start timer escape \
             (1 min 30 s)"
        );
        rule.when = RuleTrigger::VisitBegan(NoParts::default());
        rule.then.clear();
        assert_eq!(rule_line(1, &rule), "1. When the visit begins: nothing yet");
        // One area reads the same in every mode (#2021 critic L9).
        for mode in [EnterMode::Any, EnterMode::All, EnterMode::Order] {
            rule.when = RuleTrigger::Entered(EnteredParts {
                areas: vec!["plate".into()],
                mode,
                ..Default::default()
            });
            assert_eq!(rule_line(1, &rule), "1. When plate is entered: nothing yet");
        }
    }

    /// A rule's row keeps its open state when the rules move: Up and Down
    /// swap the two rows' states, a removal shifts the states below it up
    /// (#2021 critic L4).
    #[test]
    fn a_rules_row_stays_open_as_the_rules_move() {
        use egui::collapsing_header::CollapsingState;
        let ctx = egui::Context::default();
        let id_of = |i: usize| egui::Id::new(("rule row", i));
        let set = |i: usize, open: bool| {
            let mut state = CollapsingState::load_with_default_open(&ctx, id_of(i), false);
            state.set_open(open);
            state.store(&ctx);
        };
        let rows = || -> Vec<bool> {
            (0..3)
                .map(|i| CollapsingState::load(&ctx, id_of(i)).is_some_and(|s| s.is_open()))
                .collect()
        };
        set(1, true);
        carry_open_rows(&ctx, id_of, Move::Up(1), 3);
        assert_eq!(rows(), [true, false, false], "the moved rule stays open");
        carry_open_rows(&ctx, id_of, Move::Down(0), 3);
        assert_eq!(rows(), [false, true, false]);
        carry_open_rows(&ctx, id_of, Move::Remove(0), 3);
        assert_eq!(rows(), [true, false, false], "the rows below move up");
        carry_open_rows(&ctx, id_of, Move::Up(0), 3);
        assert_eq!(
            rows(),
            [true, false, false],
            "a move that cannot be is none"
        );
    }

    /// A switch of trigger keeps what the new one names too; a switch of
    /// action keeps the piece or the timer.
    #[test]
    fn a_switch_keeps_what_both_name() {
        let entered = RuleTrigger::Entered(EnteredParts {
            areas: vec!["plate".into()],
            ..Default::default()
        });
        assert_eq!(trigger_of("left", &entered).areas(), ["plate".to_owned()]);
        assert!(trigger_of("visit_began", &entered).areas().is_empty());
        let found = trigger_of(
            "piece_found",
            &RuleTrigger::HuntCompleted(HuntParts {
                hunt: "gold".into(),
                ..Default::default()
            }),
        );
        assert_eq!(found.hunt(), Some("gold"));
        let hide = action_of(
            "hide",
            Some(&RuleAction::Show(PieceParts {
                piece: "door".into(),
                ..Default::default()
            })),
        );
        assert_eq!(hide.piece(), Some("door"));
        let stop = action_of(
            "stop_timer",
            Some(&RuleAction::StartTimer(StartTimerParts {
                timer: "t".into(),
                ..Default::default()
            })),
        );
        assert_eq!(stop.timer(), Some("t"));
        // Every word offered builds its own.
        for (word, _) in TRIGGERS {
            assert_eq!(trigger_of(word, &entered).word(), word);
        }
        for (word, _) in ACTIONS {
            assert_eq!(action_of(word, None).word(), word);
        }
    }

    #[test]
    fn a_move_changes_only_what_it_can() {
        let mut list = vec![1, 2, 3];
        assert!(!Move::Up(0).apply(&mut list));
        assert!(!Move::Down(2).apply(&mut list));
        assert!(Move::Down(0).apply(&mut list));
        assert_eq!(list, [2, 1, 3]);
        assert!(Move::Remove(1).apply(&mut list));
        assert_eq!(list, [2, 3]);
        assert!(!Move::Remove(5).apply(&mut list));
    }
}
