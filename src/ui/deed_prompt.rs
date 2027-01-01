//! "Stroke the retriever", "Throw some grain", "Wave" (#2173): the chip at the bottom of
//! the screen while the player is by somebody who lives there, and the key for it.
//!
//! The place and the key of [`super::seat_prompt`]: one key does what there is to do
//! where one stands, and a seat goes first.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use super::seat_prompt::{LIFT, SIT_KEY};
use crate::life::deeds::{Company, Deed, Did, Offer, does, has_hands};
use crate::life::seats::{FreeSeats, Seated};
use crate::player::emote::EmoteRequest;
use crate::player::rigged::RiggedRoot;
use crate::player::sitting::SitDown;
use crate::state::{LocalPlayer, TravelingTo};

/// How long after a deed the chip for the same one stays away at the least (s): one has
/// waved.
fn rests(deed: Deed) -> f64 {
    match deed {
        Deed::Wave => 25.0,
        Deed::Stroke => 3.6,
        Deed::Feed => 9.0,
    }
}

/// What the chip and the key do in one frame.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn deed_prompt_ui(
    mut contexts: EguiContexts,
    time: Res<Time>,
    players: Query<(Entity, &GlobalTransform), With<LocalPlayer>>,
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
    (company, seats, sit): (Company, FreeSeats, Res<SitDown>),
    (mut did, mut emotes): (MessageWriter<Did>, MessageWriter<EmoteRequest>),
    keyboard: Res<ButtonInput<KeyCode>>,
    (traveling, gateway): (
        Option<Res<TravelingTo>>,
        Option<Res<crate::ui::gateway::GatewayPicker>>,
    ),
    mut last: Local<[f64; 3]>,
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
    if drive.swimming {
        return;
    }
    let hands = has_hands(body, drive, seated);
    let feet = at.transform_point(hung.translation);
    // One chip there, and the seat's is under it.
    if hands && seats.near(player, feet).is_some() {
        return;
    }
    let ahead = Vec2::new(drive.facing.sin(), drive.facing.cos());
    let now = time.elapsed_secs_f64();
    let is_due = |offer: &Offer| {
        let last = last[offer.deed as usize];
        last <= 0.0 || now - last > rests(offer.deed)
    };
    let offers = company.offers(player, feet, ahead, hands);
    let Some(offer) = offers.into_iter().find(is_due) else {
        return;
    };
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let text = match offer.deed {
        Deed::Wave => "Wave  [E]".to_string(),
        Deed::Stroke => format!("Stroke the {}  [E]", offer.who),
        Deed::Feed => "Throw some grain  [E]".to_string(),
    };
    let clicked = egui::Window::new("deed-prompt")
        .title_bar(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -LIFT])
        .show(ctx, |ui| ui.button(text).clicked())
        .and_then(|shown| shown.inner)
        .unwrap_or(false);
    let listens = !ctx.egui_wants_keyboard_input() && !crate::ui::confirm::modal_is_open(ctx);
    if clicked || (listens && keyboard.just_pressed(SIT_KEY)) {
        last[offer.deed as usize] = now;
        does(&offer, player, &mut did, &mut emotes);
    }
}
