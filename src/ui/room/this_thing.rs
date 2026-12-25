//! What a person most wants to change about the thing they have just put
//! down (#2084), ahead of its numbers: what a sign says, and how a house
//! looks.

use bevy_egui::egui;

use crate::catalogue::items::street::StreetKind;
use crate::catalogue::items::street::dials::House;
use crate::pds::sign_words::{words_of, words_of_mut};
use crate::pds::{GrammarParams, Placement, RoomRecord};

/// The word on the button that brings a person here from the bar beside the
/// thing (#2084), and what it says about itself. `None` where nothing is
/// drawn here: a bench has neither words nor floors.
pub(crate) fn way_in(record: &RoomRecord, at: usize) -> Option<(&'static str, &'static str)> {
    let placement = record.placements.get(at)?;
    let item = record.generators.get(placement.generator_ref()?)?;
    if !words_of(item).is_empty() {
        return Some(("Write on it", "Change what it says"));
    }
    let Placement::Absolute { seed, params, .. } = placement else {
        return None;
    };
    House::in_item(item)
        .filter(|house| has_dials(*house, *seed, params))
        .map(|_| {
            (
                "Change this house",
                "How many floors it has, and how it looks",
            )
        })
}

/// Draw what there is to change about the thing the placement at `at`
/// stands. Whether anything was.
pub(super) fn draw_this_thing(ui: &mut egui::Ui, record: &mut RoomRecord, at: usize) -> bool {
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

    /// A world with one of each `slugs` put down in it, and where the first
    /// of them is.
    fn with(slugs: &[&str]) -> (RoomRecord, usize) {
        let mut record = RoomRecord::default_for_did("did:plc:words");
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

    /// The bar beside a thing offers this section where there is one, and
    /// says nothing of it beside a bench.
    #[test]
    fn the_bar_offers_what_there_is_to_change() {
        let (record, first) = with(&["signpost", "medieval_street_house", "bench"]);
        let word = |at| way_in(&record, at).map(|(word, _)| word);
        assert_eq!(word(first), Some("Write on it"));
        assert_eq!(word(first + 1), Some("Change this house"));
        assert_eq!(word(first + 2), None);
        assert_eq!(word(first + 3), None, "nothing stands there");
    }

    /// Every row of the section, by drawing it for a street house and for a
    /// signpost, and touching nothing: a panel that is only looked at must
    /// not change the world.
    #[test]
    fn looking_at_a_thing_changes_nothing() {
        let (mut record, first) = with(&["signpost", "medieval_street_house"]);
        let before = serde_json::to_value(&record).expect("json");
        let ctx = egui::Context::default();
        for at in [first, first + 1] {
            let mut changed = false;
            let output = ctx.run_headless(egui::RawInput::default(), |ui| {
                changed = draw_this_thing(ui, &mut record, at);
            });
            assert!(!changed);
            assert!(!output.shapes.is_empty());
        }
        assert_eq!(serde_json::to_value(&record).expect("json"), before);
    }
}
