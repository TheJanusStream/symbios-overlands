//! The panels of those who live in a world (#2160): who, how many and how far they go
//! about; and how many a seat has room for.

use bevy_egui::egui;

use crate::pds::avatar::dwellers::style_named;
use crate::pds::life::{InhabitantsParams, PEOPLE, SeatParams, SeatPose, Temper};
use crate::pds::limits::{MAX_INHABITANTS, MAX_ROAM_M, MAX_SEAT_PLACES, MIN_ROAM_M};
use crate::seeded::ThemeArchetype;
use crate::seeded::avatar::breed::capital;
use crate::ui::undo::LabelSlot;
use symbios_avatar::animal::species;

use super::super::widgets::{drag_u32, fp_slider_log, unrecognised_value_line};
use super::play::{choice_row, hint};

const TEMPERS: [(Temper, &str, &str); 4] = [
    (
        Temper::Own,
        "As their kind",
        "A deer runs, a cow looks up, a dog comes to meet you.",
    ),
    (Temper::Tame, "Tame", "Nobody disturbs them."),
    (
        Temper::Wary,
        "Wary",
        "They step aside for whoever comes close.",
    ),
    (Temper::Shy, "Shy", "They run while you are still far off."),
];

const POSES: [(SeatPose, &str, &str); 2] = [
    (SeatPose::Sit, "Sit", "A bench, a chair, a wall."),
    (SeatPose::Lie, "Lie", "A bed, a deck chair."),
];

/// What the list calls those called `who` in a record.
fn called(who: &str) -> String {
    if who == PEOPLE {
        "People".to_owned()
    } else {
        capital(who)
    }
}

/// Who lives here, how many, and how they are.
pub(super) fn draw_inhabitants_editor(
    ui: &mut egui::Ui,
    salt: &str,
    params: &mut InhabitantsParams,
    dirty: &mut bool,
    undo_label: &mut LabelSlot,
) {
    let mut chosen: Option<&str> = None;
    ui.horizontal(|ui| {
        ui.label("Who:");
        egui::ComboBox::from_id_salt((salt, "who"))
            .selected_text(called(&params.who))
            .height(360.0)
            .show_ui(ui, |ui| {
                let mut row = |ui: &mut egui::Ui, who: &'static str| {
                    if ui
                        .selectable_label(params.who == who, called(who))
                        .clicked()
                    {
                        chosen = Some(who);
                    }
                };
                row(ui, PEOPLE);
                for family in species::Family::all() {
                    ui.separator();
                    ui.weak(capital(family.name()));
                    for species in family.species() {
                        row(ui, species.name);
                    }
                }
            });
    });
    if let Some(who) = chosen.filter(|who| params.who != *who) {
        params.who = who.to_owned();
        undo_label.set(format!("inhabitants {}", called(who)));
        *dirty = true;
    }
    if !params.is_people() && species::named(&params.who).is_none() {
        unrecognised_value_line(ui, "kind", Some("nobody lives here"));
    }
    drag_u32(ui, "How many", &mut params.count, 1, MAX_INHABITANTS, dirty);
    fp_slider_log(
        ui,
        "Roam (m)",
        &mut params.roam,
        MIN_ROAM_M,
        MAX_ROAM_M,
        dirty,
    )
    .on_hover_text("How far from this place they go about their day.");
    choice_row(
        ui,
        "Temper:",
        &mut params.temper,
        &TEMPERS,
        "inhabitants' temper",
        dirty,
        undo_label,
    );
    if params.temper == Temper::Unknown {
        unrecognised_value_line(ui, "temper", Some("they are as their kind is"));
    }
    if params.is_people() {
        draw_dress(ui, salt, params, dirty, undo_label);
    }
    if ui
        .button("Others")
        .on_hover_text("The same kind and number, with other looks and other habits.")
        .clicked()
    {
        params.seed = params
            .seed
            .wrapping_add(1)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        undo_label.set("other inhabitants");
        *dirty = true;
    }
    hint(
        ui,
        "They live round this place: every visitor sees them do the same at the same time, \
         and at night they sleep.",
    );
}

/// What people wear: as people of one of the world styles do, or as they please.
fn draw_dress(
    ui: &mut egui::Ui,
    salt: &str,
    params: &mut InhabitantsParams,
    dirty: &mut bool,
    undo_label: &mut LabelSlot,
) {
    const ANY: &str = "As they please";
    let mut chosen: Option<&str> = None;
    ui.horizontal(|ui| {
        ui.label("Dressed:");
        let now = if params.dress.is_empty() {
            ANY
        } else {
            &params.dress
        };
        egui::ComboBox::from_id_salt((salt, "dress"))
            .selected_text(now)
            .height(360.0)
            .show_ui(ui, |ui| {
                if ui.selectable_label(params.dress.is_empty(), ANY).clicked() {
                    chosen = Some("");
                }
                for style in ThemeArchetype::ALL {
                    let name = style.label();
                    if ui.selectable_label(params.dress == name, name).clicked() {
                        chosen = Some(name);
                    }
                }
            });
    });
    if let Some(dress) = chosen.filter(|dress| params.dress != *dress) {
        params.dress = dress.to_owned();
        undo_label.set("inhabitants' dress");
        *dirty = true;
    }
    if !params.dress.is_empty() && style_named(&params.dress).is_none() {
        unrecognised_value_line(ui, "style", Some("they dress as they please"));
    }
}

/// How many a seat has room for, and how one uses it.
pub(super) fn draw_seat_editor(
    ui: &mut egui::Ui,
    params: &mut SeatParams,
    dirty: &mut bool,
    undo_label: &mut LabelSlot,
) {
    choice_row(
        ui,
        "To:",
        &mut params.pose,
        &POSES,
        "seat to",
        dirty,
        undo_label,
    );
    if params.pose == SeatPose::Unknown {
        unrecognised_value_line(ui, "pose", Some("nobody uses it"));
    }
    drag_u32(ui, "Places", &mut params.places, 1, MAX_SEAT_PLACES, dirty)
        .on_hover_text("Side by side, 0.6 m apart.");
    hint(
        ui,
        "Put it where one sits, on top of the board, its front the way one looks. It \
         draws nothing.",
    );
}

#[cfg(test)]
mod tests {
    use super::super::RoomTreeSource;
    use super::super::play::tests::{click, context, opened, pass, select};
    use super::*;
    use crate::for_tests::record;
    use crate::pds::{Generator, GeneratorKind};
    use egui::accesskit::Role;

    fn params(source: &RoomTreeSource, name: &str) -> InhabitantsParams {
        match &source.record.generators[name].kind {
            GeneratorKind::Inhabitants(params) => params.clone(),
            other => panic!("{other:?}"),
        }
    }

    /// Who lives there is said and can be made shyer, or others; people are asked what
    /// they wear, and a kind nobody knows is said to be that.
    #[test]
    fn the_panel_says_who_lives_there() {
        for (who, says, not) in [
            ("sheep", "Sheep", "Dressed:"),
            (PEOPLE, "Dressed:", "nobody lives here"),
            ("snark", "nobody lives here", "Dressed:"),
        ] {
            let herd = InhabitantsParams::of(who, 4, 7);
            let piece = Generator::from_kind(GeneratorKind::Inhabitants(herd));
            let mut record = record(vec![("herd", piece)], vec![]);
            let mut source = RoomTreeSource::new(&mut record);
            let (ctx, mut selection) = (context(), select("herd"));
            let panel = opened(&ctx, &mut source, &mut selection, "Inhabitants settings");
            assert!(panel.has_text(says) && !panel.has_text(not), "{who}");
            let shy = panel.find(Role::Button, "Shy");
            let set = pass(&ctx, &mut source, &mut selection, click(shy));
            assert!(set.dirty && params(&source, "herd").temper == Temper::Shy);
            let others = set.find(Role::Button, "Others");
            let set = pass(&ctx, &mut source, &mut selection, click(others));
            assert_eq!(set.label.as_deref(), Some("other inhabitants"));
            assert_ne!(params(&source, "herd").seed, 7);
        }
    }

    /// A seat becomes a bed at a click.
    #[test]
    fn a_seat_is_for_sitting_or_lying() {
        let piece = Generator::from_kind(GeneratorKind::Seat(SeatParams::sit(2)));
        let mut record = record(vec![("seat", piece)], vec![]);
        let mut source = RoomTreeSource::new(&mut record);
        let (ctx, mut selection) = (context(), select("seat"));
        let panel = opened(&ctx, &mut source, &mut selection, "Seat settings");
        let lie = panel.find(Role::Button, "Lie");
        assert!(pass(&ctx, &mut source, &mut selection, click(lie)).dirty);
        assert!(matches!(
            &source.record.generators["seat"].kind,
            GeneratorKind::Seat(seat) if seat.pose == SeatPose::Lie && seat.places == 2
        ));
    }
}
