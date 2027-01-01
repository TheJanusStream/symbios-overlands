//! "Sit down" (#2160): the chip at the bottom of the screen while the player stands by
//! a seat that is free, and the key for it.
//!
//! Drawn like the portal's prompt and over the place of that, of the gateway's chip and
//! of the lines a new visitor is told, so that both can be read; not while the gateway's
//! list is open, which is as high up. Gone once they sit: whoever wants to get up walks
//! off.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::life::seats::{FreeSeats, Seated};
use crate::player::HumanoidPreset;
use crate::player::rigged::RiggedRoot;
use crate::player::sitting::SitDown;
use crate::state::{LocalPlayer, TravelingTo};

/// The key that sits one down.
pub const SIT_KEY: KeyCode = KeyCode::KeyE;

/// How far over the bottom of the screen the chip is: over whatever else is told there
/// (points).
pub(super) const LIFT: f32 = 74.0;

/// What the chip and the key do in one frame.
#[allow(clippy::type_complexity)]
pub fn seat_prompt_ui(
    mut contexts: EguiContexts,
    players: Query<(Entity, &GlobalTransform), (With<LocalPlayer>, With<HumanoidPreset>)>,
    bodies: Query<
        (
            &ChildOf,
            &Transform,
            &bevy_symbios_avatar::AvatarBody,
            &bevy_symbios_avatar::Drive,
            Option<&Seated>,
        ),
        With<RiggedRoot>,
    >,
    seats: FreeSeats,
    mut sit: ResMut<SitDown>,
    keyboard: Res<ButtonInput<KeyCode>>,
    (traveling, gateway): (
        Option<Res<TravelingTo>>,
        Option<Res<crate::ui::gateway::GatewayPicker>>,
    ),
) {
    if traveling.is_some() || gateway.is_some() || sit.is_going() {
        return;
    }
    let Ok((player, at)) = players.single() else {
        return;
    };
    let Some((_, hung, body, drive, seated)) = bodies
        .iter()
        .find(|(child_of, ..)| child_of.parent() == player)
    else {
        return;
    };
    let person = body.avatar.rig.build.is_some();
    if !person || drive.swimming || seated.is_some_and(Seated::is_down) {
        return;
    }
    let Some(place) = seats.near(player, at.transform_point(hung.translation)) else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let text = if place.lies.is_some() {
        "Lie down  [E]"
    } else {
        "Sit down  [E]"
    };
    let clicked = egui::Window::new("seat-prompt")
        .title_bar(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -LIFT])
        .show(ctx, |ui| {
            ui.button(text)
                .on_hover_text("Walk off to get up again")
                .clicked()
        })
        .and_then(|shown| shown.inner)
        .unwrap_or(false);
    let listens = !ctx.egui_wants_keyboard_input() && !crate::ui::confirm::modal_is_open(ctx);
    if clicked || (listens && keyboard.just_pressed(SIT_KEY)) {
        sit.ask(place);
    }
}
