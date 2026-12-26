//! What a person most wants to change about the thing they have just put
//! down (#2084), ahead of its numbers: what a sign says, how a house looks,
//! and whether its fire burns as fires do today.

use bevy_egui::egui;

use crate::catalogue::items::fx::renew;
use crate::catalogue::items::street::StreetKind;
use crate::catalogue::items::street::dials::House;
use crate::pds::sign_words::{words_of, words_of_mut};
use crate::pds::{GrammarParams, Placement, RoomRecord};
use crate::ui::undo::LabelSlot;

/// The word on the button that brings a person here from the bar beside the
/// thing (#2084), and what it says about itself. `None` where nothing is
/// drawn here: a bench has neither words nor floors.
pub(crate) fn way_in(record: &RoomRecord, at: usize) -> Option<(&'static str, &'static str)> {
    let placement = record.placements.get(at)?;
    let item = record.generators.get(placement.generator_ref()?)?;
    if !words_of(item).is_empty() {
        return Some(("Write on it", "Change what it says"));
    }
    if let Placement::Absolute { seed, params, .. } = placement
        && House::in_item(item).is_some_and(|house| has_dials(house, *seed, params))
    {
        return Some((
            "Change this house",
            "How many floors it has, and how it looks",
        ));
    }
    None
}

/// Whether the thing the placement at `at` stands burns as fires did before
/// they moved (#2096): the bar beside it exchanges them at one press.
pub(crate) fn has_old_fire(record: &RoomRecord, at: usize) -> bool {
    record
        .placements
        .get(at)
        .and_then(|placement| record.generators.get(placement.generator_ref()?))
        .is_some_and(|item| renew::old_fires(item) > 0)
}

/// Exchange the old fires of that thing. How many there were.
pub(crate) fn renew_fire(record: &mut RoomRecord, at: usize) -> usize {
    record
        .placements
        .get(at)
        .and_then(|placement| record.generators.get_mut(placement.generator_ref()?))
        .map_or(0, renew::renew)
}

/// Draw what there is to change about the thing the placement at `at`
/// stands. Whether anything was; what it was goes to `label`, for Undo.
pub(super) fn draw_this_thing(
    ui: &mut egui::Ui,
    record: &mut RoomRecord,
    at: usize,
    label: &mut LabelSlot,
) -> bool {
    let Some(item) = record
        .placements
        .get(at)
        .and_then(|placement| placement.generator_ref())
        .map(str::to_owned)
    else {
        return false;
    };
    let mut changed = draw_what_it_says(ui, record, &item);
    let house = record.generators.get(&item).and_then(House::in_item);
    if let (Some(house), Some(Placement::Absolute { seed, params, .. })) =
        (house, record.placements.get_mut(at))
    {
        changed |= draw_this_house(ui, house, seed, params);
    }
    changed |= draw_this_fire(ui, record, &item, label);
    changed
}

/// The offer to exchange a fire placed before fires moved as they do now, for
/// this thing or for all of the world. Nothing for a thing without one.
fn draw_this_fire(
    ui: &mut egui::Ui,
    record: &mut RoomRecord,
    item: &str,
    label: &mut LabelSlot,
) -> bool {
    let here = record.generators.get(item).map_or(0, renew::old_fires);
    if here == 0 {
        return false;
    }
    let everywhere = renew::old_fires_of_world(record);
    let mut changed = false;
    ui.group(|ui| {
        ui.strong("This fire");
        ui.label("It is an old one. A new one has moving flames, sparks and smoke.");
        ui.horizontal_wrapped(|ui| {
            let this = if here == 1 {
                "Renew this fire".to_owned()
            } else {
                format!("Renew its {here} fires")
            };
            if ui
                .button(this)
                .on_hover_text(
                    "Its size, its place and its light stay. Everything else like it in this \
                     world changes with it. Undo brings the old fire back.",
                )
                .clicked()
                && let Some(generator) = record.generators.get_mut(item)
            {
                renew::renew(generator);
                label.set("new fire");
                changed = true;
            }
            if everywhere > here
                && ui
                    .button(format!("Renew all {everywhere} in this world"))
                    .on_hover_text("One Undo brings all the old fires back.")
                    .clicked()
            {
                let renewed = renew::renew_world(record);
                label.set(format!("{renewed} new fires"));
                changed = true;
            }
        });
    });
    changed
}

/// The words on the signs of `item`, one box to a sign.
fn draw_what_it_says(ui: &mut egui::Ui, record: &mut RoomRecord, item: &str) -> bool {
    let signs = record
        .generators
        .get(item)
        .map_or(0, |generator| words_of(generator).len());
    if signs == 0 {
        return false;
    }
    let standing = record
        .placements
        .iter()
        .filter(|placement| placement.generator_ref() == Some(item))
        .count();
    let mut changed = false;
    ui.group(|ui| {
        ui.strong("What it says");
        if let Some(generator) = record.generators.get_mut(item) {
            for (index, words) in words_of_mut(generator).into_iter().enumerate() {
                if index > 0 {
                    ui.separator();
                }
                changed |= super::words::draw_words(ui, words, (item, index));
            }
        }
        if standing > 1 {
            ui.weak(format!(
                "{standing} of these stand in this world, and all of them say this."
            ));
        }
    });
    changed
}

/// Whether a house has anything to turn.
fn has_dials(house: House, seed: Option<u64>, values: &GrammarParams) -> bool {
    house.floors(values, seed).len() > 1
        || house.may_turn_trade(values, seed)
        || house.next_look(values, seed).is_some()
}

/// A street building's dials.
fn draw_this_house(
    ui: &mut egui::Ui,
    house: House,
    seed: &mut Option<u64>,
    values: &mut GrammarParams,
) -> bool {
    if !has_dials(house, *seed, values) {
        return false;
    }
    let floors = house.floors(values, *seed);
    let mut changed = false;
    ui.group(|ui| {
        ui.strong("This house");
        ui.horizontal_wrapped(|ui| {
            ui.label("Floors");
            let now = house.storeys(values);
            for storeys in floors {
                if ui
                    .selectable_label(storeys == now, format!(" {storeys} "))
                    .clicked()
                    && storeys != now
                {
                    house.set_storeys(values, storeys);
                    changed = true;
                }
            }
        });
        if house.may_turn_trade(values, *seed) {
            let mut trades = house.trades(values);
            let label = if house.kind() == StreetKind::Hall {
                "A shop, not a workshop"
            } else {
                "Shops on the ground floor"
            };
            if ui.checkbox(&mut trades, label).changed() {
                house.set_trades(values, trades);
                changed = true;
            }
        }
        if let Some(look) = house.next_look(values, *seed)
            && ui
                .button("Another one like it")
                .on_hover_text("The same kind of house, with other windows, doors and colours.")
                .clicked()
        {
            *seed = Some(look);
            changed = true;
        }
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::headless::Headless as _;
    use crate::ui::shortcuts::EditorKind;
    use crate::ui::undo::PendingUndoLabels;

    /// A world with one of each `slugs` put down in it, and where the first
    /// of them is.
    fn with(slugs: &[&str]) -> (RoomRecord, usize) {
        let mut record = crate::seeded_defaults::build_room_for_did("did:plc:words");
        let first = record.placements.len();
        for slug in slugs {
            let item = crate::catalogue::by_slug(slug).expect(slug).build("");
            record.generators.insert((*slug).to_owned(), item);
            record
                .placements
                .push(super::super::placements::new_absolute_placement(
                    (*slug).to_owned(),
                    [0.0, 0.0],
                ));
        }
        (record, first)
    }

    /// The same with the play pieces' old, solid Flame put down last.
    fn with_an_old_fire(slugs: &[&str]) -> (RoomRecord, usize) {
        let (mut record, first) = with(slugs);
        let old = crate::catalogue::items::play::flame::solid_tree();
        record.generators.insert("old_fire".to_owned(), old);
        record
            .placements
            .push(super::super::placements::new_absolute_placement(
                "old_fire".to_owned(),
                [0.0, 0.0],
            ));
        (record, first)
    }

    /// The bar beside a thing offers this section where there is one, and
    /// says nothing of it beside a bench.
    #[test]
    fn the_bar_offers_what_there_is_to_change() {
        let (record, first) = with_an_old_fire(&["signpost", "medieval_street_house", "bench"]);
        let word = |at| way_in(&record, at).map(|(word, _)| word);
        assert_eq!(word(first), Some("Write on it"));
        assert_eq!(word(first + 1), Some("Change this house"));
        assert_eq!(word(first + 2), None);
        assert_eq!(word(first + 3), None);
        let burns = [0, 1, 2, 3, 4].map(|n| has_old_fire(&record, first + n));
        assert_eq!(burns, [false, false, false, true, false]);
        assert_eq!(word(first + 4), None, "nothing stands there");
    }

    /// One press on the bar exchanges the fire, and then it is no old one.
    #[test]
    fn a_renewed_fire_is_not_offered_again() {
        let (mut record, first) = with_an_old_fire(&["bench"]);
        assert_eq!(renew_fire(&mut record, first), 0, "a bench does not burn");
        assert_eq!(renew_fire(&mut record, first + 1), 1);
        assert!(!has_old_fire(&record, first + 1));
        assert_eq!(renew_fire(&mut record, first + 1), 0);
        assert_eq!(
            renew_fire(&mut record, first + 2),
            0,
            "nothing stands there"
        );
    }

    /// Every row of the section, by drawing it for a street house, a
    /// signpost and an old fire, and touching nothing: a panel that is only looked at must
    /// not change the world.
    #[test]
    fn looking_at_a_thing_changes_nothing() {
        let (mut record, first) = with_an_old_fire(&["signpost", "medieval_street_house"]);
        let before = serde_json::to_value(&record).expect("json");
        let ctx = egui::Context::default();
        let mut labels = PendingUndoLabels::default();
        for at in [first, first + 1, first + 2] {
            let mut changed = false;
            let output = ctx.run_headless(egui::RawInput::default(), |ui| {
                changed = draw_this_thing(ui, &mut record, at, &mut labels.slot(EditorKind::World));
            });
            assert!(!changed);
            assert!(!output.shapes.is_empty());
        }
        assert_eq!(serde_json::to_value(&record).expect("json"), before);
    }
}
