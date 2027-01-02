//! What every piece of the season's set keeps, checked over the whole set at
//! once.

use super::*;
use crate::CatalogueEntry;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &grand_hotel::GrandHotel,
        &resort_pier::ResortPier,
        &beach_house::BeachHouse,
        &boardwalk_shops::BoardwalkShops,
        &parasol_bar::ParasolBar,
        &lifeguard_tower::LifeguardTower,
        &clifftop_lighthouse::ClifftopLighthouse,
        &carousel::Carousel,
        &beach_umbrella::BeachUmbrella,
        &deck_chair::DeckChair,
        &dinghy::Dinghy,
        &buoy::Buoy,
        &fishing_shack::FishingShack,
        &bait_stand::BaitStand,
        &crab_traps::CrabTraps,
        &gateway::CoastalResortGateway,
        &monument::CoastalResortMonument,
    ],
    // Its head stands in the sea, where nobody settles: the plot is for the
    // land's end. The pier before it reached as far.
    reaching: &[("resort_pier", 14.8)],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The grand hotel is the kit's lit hero: it keeps lights for a ruin to snuff.
#[test]
fn hotel_keeps_its_lights() {
    assert!(
        crate::items::util::has_emissive(&grand_hotel::GrandHotel.build("")),
        "grand hotel lost its lights"
    );
}
