//! The word over a gateway (#2074): "Gateway - other worlds", painted over the
//! arch when somebody comes near, so that an arch in a field says what it is.
//!
//! Made as the peer names are ([`super::nametag`]): measured once transforms
//! have settled, painted straight onto the background layer, under every
//! window, taking no pointer input.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::world_builder::GatewayMarker;

/// What it says.
const WORD: &str = "Gateway - other worlds";

/// From this far off the word is there in full, and from this far not at all
/// (m from the camera, which follows a person some metres behind).
const FULL_M: f32 = 24.0;
const GONE_M: f32 = 32.0;

/// How far over the pane the word hangs (m).
const OVER_PANE_M: f32 = 0.35;

/// How strongly the word is drawn `distance` away, or `None` for not at all.
fn strength(distance: f32) -> Option<f32> {
    let left = (GONE_M - distance) / (GONE_M - FULL_M);
    (left > 0.1).then(|| left.min(1.0))
}

/// This frame's words, the farthest first.
#[derive(Resource, Default)]
pub struct GatewayWords(Vec<Word>);

struct Word {
    viewport: Vec2,
    alpha: f32,
    distance: f32,
}

/// Find the gateways near the camera and where over them the word goes.
/// Beside [`super::nametag::measure_peer_nametags`], for its reasons.
pub fn measure_gateway_words(
    mut words: ResMut<GatewayWords>,
    cameras: Query<(&Camera, &GlobalTransform), crate::camera::IsWorldCamera>,
    gateways: Query<(&GatewayMarker, &GlobalTransform)>,
    picker: Option<Res<super::gateway::GatewayPicker>>,
) {
    let words = words.bypass_change_detection();
    words.0.clear();
    // The window says it already.
    if picker.is_some() {
        return;
    }
    let Some((camera, eye)) = cameras.iter().find(|(camera, _)| camera.is_active) else {
        return;
    };
    for (gateway, at) in &gateways {
        let up = at.scale().y.abs() * gateway.size.y * 0.5 + OVER_PANE_M;
        let over = at.translation() + Vec3::Y * up;
        let distance = eye.translation().distance(over);
        if let Some(alpha) = strength(distance)
            && let Ok(viewport) = camera.world_to_viewport(eye, over)
        {
            words.0.push(Word {
                viewport,
                alpha,
                distance,
            });
        }
    }
    words.0.sort_by(|a, b| b.distance.total_cmp(&a.distance));
}

/// Paint them.
pub fn gateway_words_ui(
    mut contexts: EguiContexts,
    words: Res<GatewayWords>,
    free: Res<super::layout::PanelFreeRect>,
) {
    if words.0.is_empty() {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let theme = super::theme::current(ctx);
    let mut painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("gateway-words"),
    ));
    let room = free.0.unwrap_or_else(|| ctx.content_rect());
    painter.set_clip_rect(room);
    for word in &words.0 {
        let faded = |color: egui::Color32| color.gamma_multiply(word.alpha);
        let text = painter.layout_no_wrap(
            WORD.to_owned(),
            egui::FontId::proportional(15.0),
            faded(theme.text_strong),
        );
        let foot = super::theme::window_to_egui(ctx, word.viewport);
        let mut at = foot - egui::vec2(text.rect.width() * 0.5, text.rect.height());
        // Close up the arch reaches out of the picture: the word stays in it.
        at.y = at.y.max(room.top() + 8.0);
        let plate = egui::Rect::from_min_size(at, text.rect.size()).expand2(egui::vec2(8.0, 4.0));
        painter.rect_filled(plate, 4.0, faded(theme.window_fill.gamma_multiply(0.9)));
        painter.galley(at, text, egui::Color32::PLACEHOLDER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_word_is_there_near_a_gateway_and_fades_with_distance() {
        assert_eq!(strength(3.0), Some(1.0));
        assert_eq!(strength(FULL_M), Some(1.0));
        let half = strength((FULL_M + GONE_M) * 0.5).expect("still there");
        assert!((half - 0.5).abs() < 1e-3);
        assert_eq!(strength(GONE_M), None);
        assert_eq!(strength(200.0), None);
    }
}
