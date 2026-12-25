//! Writing on a sign (#2084): the words, their typeface, colour, size and
//! edge. Drawn in two places - the Sign's own section, and the front of a
//! placed thing's panel ([`super::this_thing`]), where somebody who has just
//! put a signpost down looks first.

use bevy_egui::egui;

use crate::pds::sign_words::{MAX_CHARS, MIN_SIZE, SignWords, Typeface, WordsAlign, bounded};
use crate::ui::theme;

/// How the source pickers name words.
pub(crate) const WORDS: &str = "Words";

/// The rows that edit `words`; `salt` tells one sign's from the next one's.
/// Whether anything changed.
pub(super) fn draw_words(
    ui: &mut egui::Ui,
    words: &mut SignWords,
    salt: impl std::hash::Hash + std::fmt::Debug + Copy,
) -> bool {
    let mut changed = false;
    let response = crate::ui::affordances::text_edit(
        ui,
        egui::TextEdit::multiline(&mut words.text)
            .id_salt((salt, "words"))
            .hint_text("What does it say?")
            .char_limit(MAX_CHARS)
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
    if response.changed() {
        // A paste may bring more lines than a sign takes. Bounded here, so
        // that nothing disappears a moment later.
        words.text = bounded(&words.text);
        changed = true;
    }
    let weak = theme::current(ui.ctx()).text_weak;
    ui.label(
        egui::RichText::new(room_left(&words.text))
            .small()
            .color(weak),
    );
    let missing = crate::world_builder::words::letters_missing(words.face, &words.text);
    if !missing.is_empty() {
        let missing: String = missing
            .into_iter()
            .take(8)
            .map(|c| format!(" {c}"))
            .collect();
        ui.label(
            egui::RichText::new(format!(
                "A sign cannot draw these, and shows a box instead:{missing}"
            ))
            .small()
            .color(theme::current(ui.ctx()).status.warn),
        );
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Letters");
        for face in Typeface::ALL {
            changed |= ui
                .selectable_value(&mut words.face, face, face.label())
                .changed();
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Lines up");
        for align in WordsAlign::ALL {
            changed |= ui
                .selectable_value(&mut words.align, align, align.label())
                .changed();
        }
    });
    ui.horizontal(|ui| {
        ui.label("Colour");
        changed |= ui.color_edit_button_srgb(&mut words.ink).changed();
        ui.label("Size");
        changed |= ui
            .add(crate::ui::num::slider(&mut words.size, MIN_SIZE..=100).suffix(" %"))
            .on_hover_text("100 % is as large as fits the board.")
            .changed();
    });
    changed
}

/// How many letters are left, said only when it begins to matter.
fn room_left(text: &str) -> String {
    let left = MAX_CHARS.saturating_sub(text.chars().count());
    match left {
        0 => "The sign is full.".to_owned(),
        1 => "1 letter left.".to_owned(),
        2..=40 => format!("{left} letters left."),
        _ => format!("Up to {MAX_CHARS} letters."),
    }
}
