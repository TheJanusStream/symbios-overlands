//! A line of what a candidate is made of: its name, a drop-down of what it
//! can be, a die that rolls this line alone, and a lock.

use bevy_egui::egui;

use crate::ui::theme;

/// What a roll does to a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Lock {
    /// Draws it anew.
    #[default]
    Open,
    /// Keeps its kind and lays it out anew.
    Kind,
    /// Keeps it as it is.
    Exact,
}

/// What a drop-down offers.
#[derive(Clone, Debug)]
pub(crate) struct Choice {
    pub label: String,
    /// What else would change, or why it cannot be had.
    pub note: Option<String>,
    pub blocked: bool,
    /// A word over it, where a new group of choices begins.
    pub heading: Option<String>,
    /// The name of the group it is folded away in, with those beside it that
    /// say the same: a list of a hundred animals is read by their families.
    pub fold: Option<String>,
    /// It is what the line has, though the line says it in other words.
    pub is_it: bool,
}

impl Choice {
    /// One that can be had as it is.
    pub fn plain(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            note: None,
            blocked: false,
            heading: None,
            fold: None,
            is_it: false,
        }
    }
}

/// What the lock of a line says in each of its states, as the hover reads it.
pub(crate) struct LockWords {
    pub open: String,
    /// `None` for a line that has no kinds to keep: its lock has two states.
    pub kind: Option<String>,
    pub exact: String,
}

impl LockWords {
    fn of(&self, lock: Lock) -> &str {
        match lock {
            Lock::Open => &self.open,
            Lock::Kind => self.kind.as_deref().unwrap_or(&self.exact),
            Lock::Exact => &self.exact,
        }
    }

    fn after(&self, lock: Lock) -> Lock {
        match lock {
            Lock::Open if self.kind.is_some() => Lock::Kind,
            Lock::Open | Lock::Kind => Lock::Exact,
            Lock::Exact => Lock::Open,
        }
    }
}

pub(crate) struct Line<'a> {
    pub name: &'a str,
    /// What it is, in one sentence.
    pub about: &'a str,
    pub value: &'a str,
    pub die: Die<'a>,
    pub lock: Lock,
    pub words: LockWords,
}

/// The die of a line.
pub(crate) enum Die<'a> {
    /// It rolls, and says so.
    Rolls(&'a str),
    /// It is there and cannot, and says why.
    Stuck(&'a str),
    None,
}

/// What a person did to a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineAct {
    Choose(usize),
    Roll,
    Lock(Lock),
}

/// How wide the names of the lines are, and a button at their end (points).
const NAME_WIDTH: f32 = 58.0;
pub(crate) const BUTTON: f32 = 22.0;

/// Draw a line. `choices` are asked for when its drop-down is open; a line
/// without any shows what it is in words.
pub(crate) fn line(
    ui: &mut egui::Ui,
    line: &Line<'_>,
    choices: Option<&dyn Fn() -> Vec<Choice>>,
) -> Option<LineAct> {
    let mut act = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        name(ui, line.name).on_hover_text(line.about);
        let wide = ui.available_width() - 2.0 * (BUTTON + 4.0);
        // A long list is read faster than it is scrolled.
        let list_height = (ui.ctx().content_rect().height() * 0.55).clamp(240.0, 620.0);
        match choices {
            Some(choices) => {
                let combo = |ui: &mut egui::Ui| {
                    egui::ComboBox::from_id_salt((line.name, "choice"))
                        .width(wide)
                        .truncate()
                        .height(list_height)
                        // A fold is opened by a click inside.
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .selected_text(line.value)
                        .show_ui(ui, |ui| {
                            ui.set_min_width(wide.max(230.0));
                            if let Some(at) = list(ui, &choices(), line.value) {
                                act = Some(LineAct::Choose(at));
                                ui.close();
                            }
                        })
                };
                // In a box of its own, or a long name would push the buttons out.
                let high = ui.spacing().interact_size.y;
                let row = egui::Layout::left_to_right(egui::Align::Center);
                let combo = ui
                    .allocate_ui_with_layout(egui::vec2(wide, high), row, combo)
                    .inner;
                combo.response.widget_info(|| {
                    let mut info =
                        egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, line.name);
                    info.current_text_value = Some(line.value.to_owned());
                    info
                });
            }
            None => {
                // A box as the others have, with nothing to choose in it.
                let high = ui.spacing().interact_size.y;
                let theme = theme::current(ui.ctx());
                let text = egui::RichText::new(line.value).color(theme.text_weak);
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(wide, high), egui::Sense::hover());
                let border = egui::Stroke::new(1.0, theme.border);
                ui.painter()
                    .rect_stroke(rect, 3.0, border, egui::StrokeKind::Inside);
                let inside = egui::UiBuilder::new()
                    .max_rect(rect.shrink2(egui::vec2(5.0, 0.0)))
                    .layout(egui::Layout::left_to_right(egui::Align::Center));
                ui.new_child(inside).add(egui::Label::new(text).truncate());
                response.on_hover_text(line.about);
            }
        }
        // The die fills its place, or each line would be wider than the last.
        ui.spacing_mut().button_padding = egui::Vec2::ZERO;
        match line.die {
            Die::Rolls(says) => {
                if die(ui, line.name, None).on_hover_text(says).clicked() {
                    act = Some(LineAct::Roll);
                }
            }
            Die::Stuck(why) => {
                die(ui, line.name, Some(why));
            }
            Die::None => {
                ui.allocate_space(egui::vec2(BUTTON, BUTTON));
            }
        }
        if let Some(lock) = lock(ui, line.name, line.lock, &line.words) {
            act = Some(LineAct::Lock(lock));
        }
    });
    act
}

fn name(ui: &mut egui::Ui, name: &str) -> egui::Response {
    let high = ui.spacing().interact_size.y;
    ui.allocate_ui_with_layout(
        egui::vec2(NAME_WIDTH, high),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(NAME_WIDTH);
            ui.label(name)
        },
    )
    .inner
}

/// What a drop-down shows when it is open, folds and all. The place of the
/// one that was chosen.
fn list(ui: &mut egui::Ui, choices: &[Choice], value: &str) -> Option<usize> {
    let is_it = |choice: &Choice| choice.is_it || choice.label == value;
    let mut chosen = None;
    let mut from = 0;
    for run in choices.chunk_by(|one, next| one.fold == next.fold) {
        let mut rows = |ui: &mut egui::Ui| {
            for (at, choice) in (from..).zip(run) {
                if let Some(heading) = &choice.heading {
                    let weak = theme::current(ui.ctx()).text_weak;
                    if at > 0 {
                        ui.add_space(4.0);
                    }
                    ui.label(egui::RichText::new(heading).small().color(weak));
                }
                if choice_row(ui, choice, is_it(choice)) {
                    chosen = Some(at);
                }
            }
        };
        match &run[0].fold {
            Some(name) => {
                // Its own is open, and so is another one's once that is chosen.
                egui::CollapsingHeader::new(name)
                    .id_salt((name, value))
                    .default_open(run.iter().any(is_it))
                    .show(ui, rows);
            }
            None => rows(ui),
        }
        from += run.len();
    }
    chosen
}

/// One thing to choose, what else it does under it. Whether it was chosen.
fn choice_row(ui: &mut egui::Ui, choice: &Choice, chosen: bool) -> bool {
    let weak = theme::current(ui.ctx()).text_weak;
    let mut text = egui::text::LayoutJob::default();
    let body = egui::TextStyle::Button.resolve(ui.style());
    let color = if choice.blocked {
        weak
    } else {
        egui::Color32::PLACEHOLDER
    };
    text.append(&choice.label, 0.0, egui::TextFormat::simple(body, color));
    if let Some(note) = &choice.note {
        let small = egui::TextStyle::Small.resolve(ui.style());
        text.append("\n", 0.0, egui::TextFormat::simple(small.clone(), weak));
        text.append(note, 0.0, egui::TextFormat::simple(small, weak));
    }
    let why = choice.note.as_deref().unwrap_or_default();
    ui.add_enabled(!choice.blocked, egui::Button::selectable(chosen, text))
        .on_disabled_hover_text(why)
        .clicked()
}

/// The die of `of`, or why there is nothing to roll.
fn die(ui: &mut egui::Ui, of: &str, stuck: Option<&str>) -> egui::Response {
    let rolls = stuck.is_none();
    let button = egui::Button::new("")
        .frame_when_inactive(false)
        .min_size(egui::vec2(BUTTON, BUTTON));
    let response = ui
        .add_enabled(rolls, button)
        .on_disabled_hover_text(stuck.unwrap_or_default());
    let theme = theme::current(ui.ctx());
    let color = if !rolls {
        theme.text_faint.gamma_multiply(0.6)
    } else if response.hovered() || response.has_focus() {
        theme.text_strong
    } else {
        theme.text_weak
    };
    cube(ui.painter(), response.rect.center(), color);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, rolls, format!("Roll {of}"))
    });
    response
}

/// A die as it fell, a little askew, its five up. Painted, as the one the
/// fonts have is a ball at this size.
fn cube(painter: &egui::Painter, middle: egui::Pos2, color: egui::Color32) {
    let turned = egui::emath::Rot2::from_angle(-0.2);
    let at = |x: f32, y: f32| middle + turned * egui::vec2(x, y);
    const HALF: f32 = 7.0;
    const ROUND: f32 = 2.5;
    let mut edge = Vec::with_capacity(16);
    for (corner, [x, y]) in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
        .into_iter()
        .enumerate()
    {
        for step in 0..4 {
            let angle = (corner as f32 + step as f32 / 3.0) * std::f32::consts::FRAC_PI_2;
            edge.push(at(
                x * (HALF - ROUND) + ROUND * angle.cos(),
                y * (HALF - ROUND) + ROUND * angle.sin(),
            ));
        }
    }
    let stroke = egui::Stroke::new(1.4, color);
    painter.add(egui::Shape::closed_line(edge, stroke));
    const DOT: f32 = 3.2;
    for [x, y] in [
        [0.0, 0.0],
        [DOT, DOT],
        [-DOT, DOT],
        [-DOT, -DOT],
        [DOT, -DOT],
    ] {
        painter.circle_filled(at(x, y), 1.25, color);
    }
}

/// The lock of `of`. What it is set to, when it is.
pub(crate) fn lock(ui: &mut egui::Ui, of: &str, is: Lock, words: &LockWords) -> Option<Lock> {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(BUTTON, BUTTON), egui::Sense::click());
    let next = words.after(is);
    let state = match is {
        Lock::Open => "open",
        Lock::Kind => "kind kept",
        Lock::Exact => "kept",
    };
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Checkbox,
            true,
            is != Lock::Open,
            format!("Lock {of} ({state})"),
        )
    });
    if ui.is_rect_visible(rect) {
        let theme = theme::current(ui.ctx());
        if response.hovered() || response.has_focus() {
            let visuals = ui.style().interact(&response);
            ui.painter().rect(
                rect,
                4.0,
                visuals.weak_bg_fill,
                visuals.bg_stroke,
                egui::StrokeKind::Inside,
            );
        }
        padlock(ui.painter(), rect.center(), is, &theme);
    }
    let response = response.on_hover_ui(|ui| {
        ui.set_max_width(260.0);
        ui.label(words.of(is));
        let weak = theme::current(ui.ctx()).text_weak;
        let then = match next {
            Lock::Open => "Click to unlock it.",
            Lock::Kind => "Click to keep the kind.",
            Lock::Exact => "Click to keep exactly this.",
        };
        ui.label(egui::RichText::new(then).small().color(weak));
    });
    response.clicked().then_some(next)
}

/// A padlock: open and faint, shut and hollow for a kind, shut and full for
/// all of it.
fn padlock(painter: &egui::Painter, middle: egui::Pos2, lock: Lock, theme: &theme::Theme) {
    let color = match lock {
        Lock::Open => theme.text_weak,
        Lock::Kind | Lock::Exact => theme.accent,
    };
    let stroke = egui::Stroke::new(1.5, color);
    let body = egui::Rect::from_center_size(middle + egui::vec2(0.0, 3.0), egui::vec2(11.0, 8.0));
    // The bow stands over the body; an open one is swung to the side.
    let aside = if lock == Lock::Open { 5.0 } else { 0.0 };
    let foot = body.top();
    let (left, right) = (middle.x - 3.5 + aside, middle.x + 3.5 + aside);
    let mut bow = vec![egui::pos2(left, foot)];
    for step in 0..=8 {
        let turn = std::f32::consts::PI * (1.0 - step as f32 / 8.0);
        bow.push(egui::pos2(
            (left + right) * 0.5 + 3.5 * turn.cos(),
            foot - 3.0 - 3.5 * turn.sin(),
        ));
    }
    if lock != Lock::Open {
        bow.push(egui::pos2(right, foot));
    }
    painter.line(bow, stroke);
    if lock == Lock::Exact {
        painter.rect(body, 1.5, color, stroke, egui::StrokeKind::Inside);
    } else {
        painter.rect_stroke(body, 1.5, stroke, egui::StrokeKind::Inside);
    }
}

/// What a person did to a slider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SliderAct {
    /// It stands there now, and the hand is still on it.
    Moves(f32),
    /// It was let go of there.
    Stands(f32),
    Lock(Lock),
}

/// A slider from one word to another, `0..1`, and its lock.
pub(crate) fn slider(
    ui: &mut egui::Ui,
    ends: [&str; 2],
    about: &str,
    value: f32,
    locked: bool,
) -> Option<SliderAct> {
    let mut act = None;
    let called = format!("{} to {}", ends[0], ends[1].to_lowercase());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let wide = ui.available_width() - BUTTON - 4.0;
        ui.vertical(|ui| {
            ui.set_width(wide);
            ui.spacing_mut().item_spacing.y = 0.0;
            let color = theme::current(ui.ctx()).text_weak;
            let row = ui.available_rect_before_wrap();
            let font = egui::TextStyle::Small.resolve(ui.style());
            let painter = ui.painter();
            let left = egui::Align2::LEFT_TOP;
            let drawn = painter.text(row.left_top(), left, ends[0], font.clone(), color);
            painter.text(
                row.right_top(),
                egui::Align2::RIGHT_TOP,
                ends[1],
                font,
                color,
            );
            ui.add_space(drawn.height());
            ui.spacing_mut().slider_width = wide;
            let mut now = value;
            let slider = crate::ui::num::slider(&mut now, 0.0..=1.0)
                .show_value(false)
                .step_by(0.01);
            let response = ui.add(slider);
            response
                .widget_info(|| egui::WidgetInfo::slider(true, f64::from(now), called.as_str()));
            if response.dragged() || response.is_pointer_button_down_on() {
                if response.changed() {
                    act = Some(SliderAct::Moves(now));
                }
            } else if response.drag_stopped() || response.changed() {
                act = Some(SliderAct::Stands(now));
            }
            response.on_hover_text(about);
        });
        let words = LockWords {
            open: "A roll moves it.".into(),
            kind: None,
            exact: "It stays where it is when you roll.".into(),
        };
        let is = if locked { Lock::Exact } else { Lock::Open };
        if let Some(lock) = lock(ui, &called, is, &words) {
            act = Some(SliderAct::Lock(lock));
        }
    });
    act
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_goes_round_its_states() {
        let mut words = LockWords {
            open: "open".into(),
            kind: Some("kind".into()),
            exact: "exact".into(),
        };
        let round = |words: &LockWords| {
            let mut lock = Lock::Open;
            let mut met = vec![];
            while !met.contains(&lock) {
                met.push(lock);
                lock = words.after(lock);
            }
            (met, lock)
        };
        let all = vec![Lock::Open, Lock::Kind, Lock::Exact];
        assert_eq!(round(&words), (all, Lock::Open));
        words.kind = None;
        assert_eq!(round(&words), (vec![Lock::Open, Lock::Exact], Lock::Open));
    }
}
