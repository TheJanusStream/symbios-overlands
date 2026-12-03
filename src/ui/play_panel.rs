//! The run panel (#1989, Group 30 slice C): the course being run, its
//! clock, the gate ahead and the visitor's best; a finish's result for a
//! few seconds after; and the hunts under way.
//!
//! A thin shell: what the panel says is decided by
//! [`crate::play::hud::panel_lines`], a pure function tested without a
//! window, and this file only draws its lines. There is no egui image
//! harness in this repo, so the look is checked live.
//!
//! **Where it sits.** The top-left corner of the panel-free rect, just
//! under the toolbar: the centre band below the toolbar belongs to the
//! movement-mode banner, the toast stack and the world's title, the centre
//! of the screen to the crosshair, the bottom centre to the portal and
//! gateway prompts, and the right edge to the social windows. Placed from
//! the panel-free rect with `fixed_pos` + `pivot`, as the toasts are,
//! because an anchored area aligns within the whole content rect and would
//! sit under the toolbar. On egui's background order and not interactable:
//! a window opened over it (Diagnostics opens on the left) covers it, and
//! it never takes a click or a drag from the world.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::play::PlayProgress;
use crate::play::best::BestTimes;
use crate::play::hud::{LineStyle, PanelHold, panel_lines};
use crate::state::CurrentRoomDid;
use crate::ui::layout::PanelFreeRect;

/// How far the panel stands in from the panel-free rect's top-left corner,
/// in points.
const INSET: f32 = 12.0;

/// The panel's widest, in points: a 32-character course name in the title
/// size wraps rather than reaching the toast stack in the centre.
const MAX_WIDTH: f32 = 240.0;

/// The panel's narrowest, in points, however narrow the window.
const MIN_WIDTH: f32 = 140.0;

/// Room kept between the panel and the toast stack, in points: both frames'
/// margins and a gap.
const TOAST_CLEARANCE: f32 = 32.0;

/// How wide the panel may be in `rect`: [`MAX_WIDTH`], or less on a narrow
/// window so that it stops short of the toast stack centred in the same
/// rect (#1989 critic L4), but never under [`MIN_WIDTH`].
fn width_in(rect: egui::Rect) -> f32 {
    let room =
        rect.width() * 0.5 - crate::config::ui::toast::MAX_WIDTH * 0.5 - INSET - TOAST_CLEARANCE;
    room.clamp(MIN_WIDTH, MAX_WIDTH)
}

/// The size of a course's name and of a clock, in points.
const TITLE_SIZE: f32 = 16.0;
const CLOCK_SIZE: f32 = 22.0;

/// Draw the run panel while a run goes, a result is held or a hunt is under
/// way; nothing otherwise. See the module docs.
#[allow(clippy::too_many_arguments)]
pub fn play_panel_ui(
    mut contexts: EguiContexts,
    progress: Option<Res<PlayProgress>>,
    hold: Option<Res<PanelHold>>,
    bests: Option<Res<BestTimes>>,
    room: Option<Res<CurrentRoomDid>>,
    guest: Option<Res<crate::guest::GuestVisit>>,
    time: Res<Time>,
    free: Res<PanelFreeRect>,
) {
    let (Some(progress), Some(hold)) = (progress, hold) else {
        return;
    };
    let none = BestTimes::default();
    let lines = panel_lines(
        &progress,
        &hold,
        bests.as_deref().unwrap_or(&none),
        room.as_deref().map(|room| room.0.as_str()),
        guest.is_some(),
        time.elapsed_secs_f64(),
    );
    if lines.is_empty() {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let rect = free.0.unwrap_or_else(|| ctx.content_rect());
    let theme = crate::ui::theme::current(ctx);
    egui::Area::new(egui::Id::new("play-run-panel"))
        .order(egui::Order::Background)
        .interactable(false)
        .fixed_pos(rect.left_top() + egui::vec2(INSET, INSET))
        .pivot(egui::Align2::LEFT_TOP)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_max_width(width_in(rect));
                for line in &lines {
                    let text = egui::RichText::new(&line.text);
                    match line.style {
                        LineStyle::Title => ui.label(text.size(TITLE_SIZE).strong()),
                        LineStyle::Clock => ui.label(text.size(CLOCK_SIZE).monospace().strong()),
                        LineStyle::Plain => ui.label(text),
                        LineStyle::Good => ui.label(text.color(theme.status.ok).strong()),
                        LineStyle::Note => ui.label(text.color(theme.text_weak)),
                        LineStyle::Rule => ui.separator(),
                    };
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_narrows_short_of_the_toasts_on_a_narrow_window() {
        let rect =
            |width: f32| egui::Rect::from_min_size(egui::pos2(0.0, 40.0), egui::vec2(width, 700.0));
        assert_eq!(width_in(rect(1280.0)), MAX_WIDTH);
        let mid = width_in(rect(820.0));
        assert!(MIN_WIDTH < mid && mid < MAX_WIDTH, "{mid}");
        let toasts_left = 410.0 - crate::config::ui::toast::MAX_WIDTH * 0.5;
        assert!(INSET + mid < toasts_left, "{mid} reaches the toasts");
        assert_eq!(width_in(rect(420.0)), MIN_WIDTH);
    }
}
