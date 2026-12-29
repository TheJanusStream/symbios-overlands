//! How many candidates a window shows at a time (#2136): a few large ones or
//! many small ones, as each person likes it, and for each window apart.

use bevy_egui::egui;

/// What there is to choose. Each of them fills the rows it stands in.
pub(crate) const COUNTS: [usize; 6] = [4, 6, 9, 12, 16, 24];

/// The most there can be.
pub(crate) const MOST: usize = COUNTS[COUNTS.len() - 1];

/// The one of [`COUNTS`] nearest to `asked`: a file of settings may say
/// anything.
pub(crate) fn nearest(asked: u8) -> usize {
    let far = |count: &usize| count.abs_diff(usize::from(asked));
    COUNTS.into_iter().min_by_key(far).unwrap_or(MOST)
}

/// The drop-down in the footer of a window that shows `count` of `what`
/// ("worlds"). What was chosen.
pub(crate) fn chooser(ui: &mut egui::Ui, count: usize, what: &str, brief: bool) -> Option<usize> {
    let mut chosen = None;
    let (text, wide) = match brief {
        true => (count.to_string(), 44.0),
        false => (format!("{count} at a time"), 100.0),
    };
    // In a box of its own: the footer's buttons are laid from the right.
    let high = ui.spacing().interact_size.y;
    let row = egui::Layout::left_to_right(egui::Align::Center);
    let combo = |ui: &mut egui::Ui| {
        egui::ComboBox::from_id_salt("how many at a time")
            .width(wide)
            .selected_text(&text)
            .show_ui(ui, |ui| {
                for one in COUNTS {
                    if ui.selectable_label(one == count, one.to_string()).clicked() {
                        chosen = Some(one).filter(|one| *one != count);
                    }
                }
            })
    };
    let combo = ui.allocate_ui_with_layout(egui::vec2(wide, high), row, combo);
    let response = combo.inner.response;
    response.widget_info(|| {
        let label = format!("How many {what} at a time");
        let mut info = egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, label);
        info.current_text_value = Some(count.to_string());
        info
    });
    response.on_hover_text(format!(
        "How many {what} you see at a time: a few large ones or many small ones"
    ));
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_number_is_one_there_is() {
        for count in COUNTS {
            assert_eq!(nearest(count as u8), count);
        }
        assert_eq!((nearest(0), nearest(7), nearest(255)), (4, 6, MOST));
    }
}
