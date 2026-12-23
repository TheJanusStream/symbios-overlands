//! What every piece of the set keeps, checked over the whole set at once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::has_emissive;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &cog_tower::CogTower,
        &airship_dock::AirshipDock,
        &brass_observatory::BrassObservatory,
        &foundry::Foundry,
        &pump_house::PumpHouse,
        &gas_lamp::GasLamp,
        &gear_pile::GearPile,
        &pipework::Pipework,
        &pressure_tank::PressureTank,
        &coal_hopper::CoalHopper,
        &tinkerers_shack::TinkerersShack,
        &scrap_boiler::ScrapBoiler,
        &cog_scrap::CogScrap,
        &gateway::SteampunkGateway,
        &monument::SteampunkMonument,
        &crate::catalogue::items::family_gates::works::WorksGateway,
        &crate::catalogue::items::family_monuments::works_plaque::WorksPlaqueMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The clock tower is the kit's lit hero: it keeps its glow, so a ruin's
/// pass has something to put out.
#[test]
fn the_clock_tower_glows() {
    assert!(has_emissive(&cog_tower::CogTower.build("")));
}
