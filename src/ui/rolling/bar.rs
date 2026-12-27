//! The bar while somebody tries a candidate out: slim, at the top of the
//! view under the toolbar, with what they are in and the three ways on.

use bevy_egui::egui;

use crate::ui::theme;

/// What the bar says.
pub(crate) struct Bar<'a> {
    /// What is being tried out.
    pub name: &'a str,
    /// What is going on, while something is: the ways on come after it.
    pub busy: Option<&'a str>,
    /// Its three buttons and what each does.
    pub take: [&'a str; 2],
    pub choose: [&'a str; 2],
    pub undo: [&'a str; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BarAct {
    /// Keep it.
    Take,
    /// Back to the candidates.
    Choose,
    /// Have back what was there before.
    Undo,
}

/// Draw it at the top of `free`, what the toolbar leaves.
pub(crate) fn bar(
    ctx: &egui::Context,
    id: egui::Id,
    free: egui::Rect,
    bar: &Bar<'_>,
) -> Option<BarAct> {
    let mut act = None;
    let theme = theme::current(ctx);
    let narrow = free.width() < 620.0;
    egui::Area::new(id)
        .order(egui::Order::Middle)
        .pivot(egui::Align2::CENTER_TOP)
        .fixed_pos(egui::pos2(free.center().x, free.top() + 6.0))
        .constrain_to(free)
        .show(ctx, |ui| {
            egui::Frame::window(ui.style())
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    let said = |ui: &mut egui::Ui| {
                        let name = egui::RichText::new(bar.name)
                            .strong()
                            .color(theme.text_strong);
                        ui.add(egui::Label::new(name).truncate());
                        if let Some(busy) = bar.busy {
                            ui.spinner();
                            ui.label(egui::RichText::new(busy).color(theme.text_weak));
                        }
                    };
                    let mut buttons = |ui: &mut egui::Ui| {
                        let take = egui::RichText::new(bar.take[0]).color(theme.accent_fill_text);
                        let take = egui::Button::new(take).fill(theme.accent_fill);
                        let ways = [
                            (take, bar.take[1], BarAct::Take),
                            (
                                egui::Button::new(bar.choose[0]),
                                bar.choose[1],
                                BarAct::Choose,
                            ),
                            (egui::Button::new(bar.undo[0]), bar.undo[1], BarAct::Undo),
                        ];
                        for (button, hover, does) in ways {
                            if ui.add(button).on_hover_text(hover).clicked() {
                                act = Some(does);
                            }
                        }
                    };
                    if bar.busy.is_some() {
                        ui.horizontal(|ui| said(ui));
                    } else if narrow {
                        ui.horizontal(|ui| said(ui));
                        ui.horizontal(|ui| buttons(ui));
                    } else {
                        ui.horizontal(|ui| {
                            said(ui);
                            ui.separator();
                            buttons(ui);
                        });
                    }
                });
        });
    act
}
