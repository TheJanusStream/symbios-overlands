//! "Places" on a guest's bar (#2078): the worlds of the sign-in screen's list
//! again, from inside one of them, each one press from being there. Before,
//! the only ways on from a world were its gateway and leaving.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_egui::egui;

use super::login::door::{GridPress, Pictures, worlds_grid};
use super::login::worlds::{DoorList, DoorWorlds, ShownWorld};
use crate::state::AppState;

/// The menu's width (points): four worlds side by side. Less on a screen
/// that has not that much.
const MENU_WIDTH: f32 = 700.0;

/// What of the screen the menu leaves free, sideways and below (points).
const MENU_MARGIN: egui::Vec2 = egui::vec2(48.0, 110.0);

/// What the menu needs beside the bar's own.
#[derive(SystemParam)]
pub struct Places<'w> {
    worlds: Option<ResMut<'w, DoorWorlds>>,
    pictures: Pictures<'w>,
}

impl Places<'_> {
    /// The menu's body: the list but for `here`, the world one is in. Every
    /// world greyed with `greyed` as the reason while that is `Some`. The
    /// world pressed: its account, and its name.
    pub fn menu(
        &mut self,
        ui: &mut egui::Ui,
        here: Option<&str>,
        greyed: Option<&'static str>,
    ) -> Option<(&'static str, &'static str)> {
        let screen = ui.ctx().content_rect().size() - MENU_MARGIN;
        ui.set_width(MENU_WIDTH.min(screen.x));
        let theme = crate::ui::theme::current(ui.ctx());
        let worlds = self.worlds.as_deref_mut()?;
        if !worlds.wanted() {
            worlds.want();
        }
        // Painted: a menu shows no hover (#1336).
        if let Some(reason) = greyed {
            ui.label(egui::RichText::new(reason).small().color(theme.text_weak));
        }
        let elsewhere: Vec<ShownWorld>;
        let list = match worlds.list() {
            DoorList::Shown(shown) => {
                elsewhere = shown
                    .iter()
                    .filter(|world| Some(world.did) != here)
                    .cloned()
                    .collect();
                DoorList::Shown(&elsewhere)
            }
            other => other,
        };
        let pictures = &mut self.pictures;
        let press = egui::ScrollArea::vertical()
            .id_salt("places")
            .max_height(screen.y)
            // The height a menu offers is last pass's own (#898).
            .min_scrolled_height(screen.y)
            .show(ui, |ui| worlds_grid(ui, list, pictures, greyed, &theme))
            .inner;
        match press {
            GridPress::None => None,
            GridPress::Again => {
                worlds.ask_again();
                None
            }
            GridPress::World(did) => {
                Some((did, crate::ui::login::door_name(did).unwrap_or_default()))
            }
        }
    }
}

/// The states whose screens show the list: the sign-in screen, and a world.
pub fn list_is_shown(state: Res<State<AppState>>) -> bool {
    matches!(state.get(), AppState::Login | AppState::InGame)
}
