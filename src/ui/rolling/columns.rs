//! Where the three parts of the window stand: beside each other, or on a
//! narrow screen one below the other (#2142).

use bevy_egui::egui;

use crate::ui::layout;

/// The parts of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// The lines of what the picked one is made of.
    Lines,
    /// The candidates.
    Tiles,
    /// The picked one, large.
    Picked,
}

/// The least room the parts stand beside each other in (points). The window
/// is not made smaller than that but by a screen that is.
const BESIDE: f32 = 640.0;

/// The room between two parts.
pub(crate) const GAP: f32 = 12.0;

/// What a bar that scrolls takes beside its part.
const BAR: f32 = 8.0;

/// Whether the parts have no room beside each other in `ui`.
pub(crate) fn is_narrow(ui: &egui::Ui) -> bool {
    ui.available_width() < BESIDE
}

/// Draw the parts beside each other in all the room there is: the lines
/// `left` wide, the picked one `right` wide, and the tiles between them.
pub(crate) fn beside(
    ui: &mut egui::Ui,
    [left, right]: [f32; 2],
    draw: &mut dyn FnMut(&mut egui::Ui, Part),
) {
    let all = ui.available_rect_before_wrap();
    let split = [all.left() + left, all.right() - right];
    let column =
        |from: f32, to: f32| egui::Rect::from_x_y_ranges(from..=to, all.top() + 3.0..=all.bottom());
    let mut within = |rect: egui::Rect, draw: &mut dyn FnMut(&mut egui::Ui)| {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_clip_rect(rect.expand(3.0).intersect(child.clip_rect()));
        draw(&mut child);
    };
    // The last names clear of the line under them.
    let mut middle = column(split[0] + GAP, split[1] - GAP);
    middle.max.y -= 5.0;
    within(middle, &mut |ui| draw(ui, Part::Tiles));
    let sides = [
        (column(all.left(), split[0]), left, "lines", Part::Lines),
        (column(split[1], all.right()), right, "picked", Part::Picked),
    ];
    for (rect, wide, id, part) in sides {
        within(rect, &mut |ui| {
            egui::ScrollArea::vertical()
                .id_salt(id)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Beside the bar that scrolls, not under it.
                    ui.set_width(wide - BAR);
                    draw(ui, part);
                });
        });
    }
    ui.advance_cursor_after_rect(all);
}

/// Draw the parts one below the other, in a column that scrolls: the picked
/// one, the tiles in as much height as `tiles` says for a width, and the
/// lines.
pub(crate) fn below(
    ui: &mut egui::Ui,
    tiles: impl Fn(f32) -> f32,
    draw: &mut dyn FnMut(&mut egui::Ui, Part),
) {
    egui::ScrollArea::vertical()
        .id_salt("parts")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let wide = ui.available_width() - BAR;
            ui.set_width(wide);
            draw(ui, Part::Picked);
            ui.add_space(GAP);
            layout::held(ui, egui::vec2(wide, tiles(wide)), |ui| {
                draw(ui, Part::Tiles);
            });
            ui.add_space(GAP);
            draw(ui, Part::Lines);
        });
}

/// The buttons at the foot of the window: from the right edge, and on a
/// narrow screen in a row of their own that goes on in another one.
pub(crate) fn ways(ui: &mut egui::Ui, draw: impl FnOnce(&mut egui::Ui)) {
    let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let from_the_right = egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true);
    ui.allocate_ui_with_layout(row, from_the_right, draw);
}

/// Draw the inside of a window on a screen this large and find each thing in
/// its own place: nothing over anything else or out at a side, the buttons of
/// the foot all on the screen, and each of `tiles` broad enough to be told
/// from the next.
#[cfg(test)]
pub(crate) fn each_in_its_place(size: [f32; 2], tiles: usize, draw: &mut dyn FnMut(&mut egui::Ui)) {
    use crate::ui::headless::Headless;
    use egui::accesskit::Role;
    use std::collections::HashMap;

    let size = egui::Vec2::from(size);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    ctx.set_fonts(crate::ui::fonts::build_font_definitions(None));
    let mut seen: HashMap<_, (Role, String, egui::Rect)> = HashMap::new();
    // The foot has its height after a few frames.
    for _ in 0..6 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..Default::default()
        };
        let output = ctx.run_headless(input, |ui| draw(ui));
        let Some(update) = output.platform_output.accesskit_update else {
            continue;
        };
        seen = update
            .nodes
            .iter()
            .filter_map(|(id, node)| {
                let role = node.role();
                let is_thing = matches!(
                    role,
                    Role::Button | Role::ComboBox | Role::Slider | Role::Image | Role::CheckBox
                );
                let name = node.label().or(node.value()).unwrap_or_default();
                let at = node.bounds().filter(|_| is_thing)?;
                let min = egui::pos2(at.x0 as f32, at.y0 as f32);
                let max = egui::pos2(at.x1 as f32, at.y1 as f32);
                Some((
                    *id,
                    (role, name.to_owned(), egui::Rect::from_min_max(min, max)),
                ))
            })
            .collect();
    }
    let foot = |name: &str| {
        ["Back", "Forward", "Roll again", "More like this"].contains(&name)
            || name.starts_with("Use this")
            || name.starts_with("Try it on")
            || name.starts_with("Walk through")
            || name.starts_with("How many")
    };
    let (foot, body): (Vec<_>, Vec<_>) = seen.values().partition(|(_, name, _)| foot(name));
    assert_eq!(foot.len(), 7, "the foot on {size}: {foot:?}");
    for (_, name, rect) in &foot {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        assert!(screen.contains_rect(*rect), "{name} on {size}: {rect}");
    }
    for (_, name, rect) in &body {
        assert!(
            rect.left() >= 0.0 && rect.right() <= size.x,
            "{name} on {size}: {rect}"
        );
    }
    for things in [&foot, &body] {
        for (at, one) in things.iter().enumerate() {
            for other in &things[..at] {
                let both = one.2.intersect(other.2);
                assert!(
                    !(both.width() > 0.5 && both.height() > 0.5),
                    "on {size}: {one:?} and {other:?}"
                );
            }
        }
    }
    let broad = body.iter().filter(|(role, _, rect)| {
        *role == Role::Button && rect.width() >= 84.0 && rect.height() > 60.0
    });
    assert!(broad.count() >= tiles, "{tiles} tiles on {size}: {body:?}");
}
