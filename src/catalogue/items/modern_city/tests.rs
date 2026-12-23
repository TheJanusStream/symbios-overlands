//! What every piece of the great city keeps, checked over the whole kit at
//! once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::{assert_sanitize_stable, glows, has_emissive};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &glass_skyscraper::GlassSkyscraper,
        &office_block::OfficeBlock,
        &parking_garage::ParkingGarage,
        &rowhouse_terrace::RowhouseTerrace,
        &waterfront_concert_hall::WaterfrontConcertHall,
        &tenement::Tenement,
        &transit_stop::TransitStop,
        &street_lamp::StreetLamp,
        &traffic_light::TrafficLight,
        &dumpster::Dumpster,
        &trash_bags::TrashBags,
        &gateway::ModernCityGateway,
        &monument::ModernCityMonument,
    ],
    // The terrace is a row, four houses long; the lamp and the signal hold
    // theirs out over the road.
    reaching: &[
        ("rowhouse_terrace", 1.2),
        ("street_lamp", 1.1),
        ("traffic_light", 1.5),
    ],
    // The pigeons of the walk-up's loft are on the wing.
    floating: &[("tenement", &[&[41]])],
};
redrawn_set_tests!(SET);

/// The shop and the car are not of the redrawn set, and still build trees the
/// sanitiser leaves untouched.
#[test]
fn the_older_pieces_round_trip() {
    for piece in [
        &corner_store::CornerStore as &dyn CatalogueEntry,
        &parked_car::ParkedCar,
    ] {
        assert_sanitize_stable(&piece.build(""), piece.slug());
    }
}

/// The traffic light is the kit's lit hero - it must keep its emissive
/// signal so escalation's broken-emissive ruin pass has something to kill.
#[test]
fn the_traffic_light_keeps_its_signal() {
    assert!(
        has_emissive(&traffic_light::TrafficLight.build("")),
        "traffic light lost its emissive signal"
    );
}

/// The town is seen by its windows and globes at night.
#[test]
fn the_town_glows() {
    for piece in [
        &waterfront_concert_hall::WaterfrontConcertHall as &dyn CatalogueEntry,
        &parking_garage::ParkingGarage,
        &transit_stop::TransitStop,
    ] {
        assert!(glows(&piece.build("")), "{}", piece.slug());
    }
}
