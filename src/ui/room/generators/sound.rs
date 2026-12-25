//! The two rows under a node's audio slot that say how its sound carries
//! ([`SoundCarry`]): how far it is heard, and whether it pauses between
//! plays. Shown only where there is a sound.
//!
//! Every change is held through the sanitiser before it is written, so what
//! the rows write is on the wire's grid and inside its bounds already, and a
//! sound at the default of both is written as none, which keeps the node's
//! bytes as they were.

use bevy_egui::egui;

use crate::pds::sanitize::{Sanitize as _, limits};
use crate::pds::{Fp, SoundCarry, SoundRest, SovereignAudioConfig};

/// What a sound first pauses for when somebody ticks the box: long enough
/// that a tune does not tire, short enough to hear the next one.
const FRESH_REST: SoundRest = SoundRest {
    least: Fp(30.0),
    most: Fp(90.0),
};

/// Draw the rows for one node.
pub(super) fn draw_carry_rows(
    ui: &mut egui::Ui,
    sound: &mut Option<SoundCarry>,
    audio: &SovereignAudioConfig,
    salt: &str,
    dirty: &mut bool,
) {
    let linked = matches!(audio, SovereignAudioConfig::Referenced { .. });
    if audio.is_none() || matches!(audio, SovereignAudioConfig::Unknown) {
        return;
    }
    ui.push_id((salt, "sound_carry"), |ui| {
        let current = sound.clone().unwrap_or_default();
        let mut edit = current.clone();
        draw_reach(ui, &mut edit.reach);
        // How long a linked clip is, nobody knows before it is loaded, so it
        // plays over and over.
        if !linked {
            draw_rest(ui, &mut edit.rest);
        }
        edit.sanitize();
        if edit != current {
            *sound = (edit != SoundCarry::default()).then_some(edit);
            *dirty = true;
        }
    });
}

fn draw_reach(ui: &mut egui::Ui, reach: &mut Fp) {
    const HELP: &str = "This close it is heard at full strength. Further away it grows \
         fainter, and at about ten times this distance it is gone. A cricket is heard 5 m \
         away, a piano 11 m, a church bell 30 m, the sea 60 m. Something worn or driven \
         reaches 10 m at most.";
    ui.horizontal(|ui| {
        ui.label("Clearly heard up to").on_hover_text(HELP);
        ui.add(
            crate::ui::num::slider(
                &mut reach.0,
                limits::MIN_SOUND_REACH_M..=limits::MAX_SOUND_REACH_M,
            )
            .logarithmic(true)
            .max_decimals(1)
            .suffix(" m"),
        )
        .on_hover_text(HELP);
    });
}

fn draw_rest(ui: &mut egui::Ui, rest: &mut Option<SoundRest>) {
    let mut pauses = rest.is_some();
    if ui
        .checkbox(&mut pauses, "Pause between plays")
        .on_hover_text(
            "Play the sound once, then be quiet for a while, instead of over and over: \
             a bell, a dog, a tune now and then. Everybody who stands here hears it at \
             the same moment.",
        )
        .changed()
    {
        *rest = pauses.then_some(FRESH_REST);
    }
    let Some(rest) = rest else {
        return;
    };
    ui.horizontal(|ui| {
        ui.label("Quiet for");
        let mut row = |value: &mut Fp, help: &str| {
            let drag = crate::ui::num::drag(&mut value.0)
                .speed(1.0)
                .range(0.0..=limits::MAX_SOUND_REST_SECS)
                .max_decimals(1)
                .suffix(" s");
            ui.add(drag).on_hover_text(help).changed()
        };
        let least = row(&mut rest.least, "The shortest pause.");
        // The one moved last wins, so neither box refuses to be dragged past
        // the other.
        if least && rest.least.0 > rest.most.0 {
            rest.most = rest.least;
        }
        ui.label("to");
        let mut row = |value: &mut Fp, help: &str| {
            let drag = crate::ui::num::drag(&mut value.0)
                .speed(1.0)
                .range(0.0..=limits::MAX_SOUND_REST_SECS)
                .max_decimals(1)
                .suffix(" s");
            ui.add(drag).on_hover_text(help).changed()
        };
        if row(&mut rest.most, "The longest pause.") && rest.most.0 < rest.least.0 {
            rest.least = rest.most;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::headless::Headless as _;

    fn painted(
        sound: &mut Option<SoundCarry>,
        audio: &SovereignAudioConfig,
    ) -> (Vec<String>, bool) {
        fn words(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| words(shape, out)),
                _ => {}
            }
        }
        let ctx = egui::Context::default();
        let mut dirty = false;
        let mut out = Vec::new();
        for _ in 0..2 {
            let frame = ctx.run_headless(Default::default(), |ui| {
                draw_carry_rows(ui, sound, audio, "node", &mut dirty);
            });
            out.clear();
            for shape in &frame.shapes {
                words(&shape.shape, &mut out);
            }
        }
        (out, dirty)
    }

    #[test]
    fn the_rows_show_only_where_there_is_a_sound_and_write_nothing_unasked() {
        let patch = SovereignAudioConfig::Patch {
            patch: Default::default(),
        };
        let linked = SovereignAudioConfig::Referenced {
            source: Default::default(),
        };
        let told = Some(SoundCarry::reaching(30.0).resting(120.0, 240.0));
        for (audio, given, rows) in [
            (&SovereignAudioConfig::None, None, [false, false, false]),
            (&patch, None, [true, true, false]),
            (&patch, told.clone(), [true, true, true]),
            (&linked, None, [true, false, false]),
        ] {
            let mut sound = given.clone();
            let (words, dirty) = painted(&mut sound, audio);
            let shows = |label: &str| words.iter().any(|word| word == label);
            assert_eq!(
                ["Clearly heard up to", "Pause between plays", "Quiet for"].map(shows),
                rows,
                "{words:?}"
            );
            assert!(!dirty && sound == given, "drawing it is no edit");
        }
    }
}
