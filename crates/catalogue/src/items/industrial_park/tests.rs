//! What every piece of the works keeps, checked over the whole kit at once.

use super::*;
use crate::CatalogueEntry;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::has_emissive;

/// What has closed: no lamp burns there.
const CLOSED: [&dyn CatalogueEntry; 3] = [
    &derelict_shed::DerelictShed,
    &rusted_tank::RustedTank,
    &scrap_heap::ScrapHeap,
];

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &factory::Factory,
        &sawtooth_mill::SawtoothMill,
        &cooling_tower::CoolingTower,
        &container_crane_quay::ContainerCraneQuay,
        &gantry_crane::GantryCrane,
        &loading_dock::LoadingDock,
        &tank_farm::TankFarm,
        &crate_conveyor::CrateConveyor,
        &floodlight::Floodlight,
        &pallet_stack::PalletStack,
        &pipe_run::PipeRun,
        &shipping_containers::ShippingContainers,
        &works_canteen::WorksCanteen,
        &gateway::IndustrialParkGateway,
        &monument::IndustrialParkMonument,
        CLOSED[0],
        CLOSED[1],
        CLOSED[2],
    ],
    // The crane's boom runs out over the water.
    reaching: &[("container_crane_quay", 3.0)],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The street lamp is the kit's lit hero, and the metal in the works' bay is
/// seen from across a settlement: each keeps its glow, so a ruin's pass has
/// something to put out. Nothing glows in what has closed.
#[test]
fn the_works_glow_and_the_closed_ones_do_not() {
    assert!(has_emissive(&floodlight::Floodlight.build("")));
    assert!(has_emissive(&factory::Factory.build("")));
    for piece in CLOSED {
        assert!(!has_emissive(&piece.build("")), "{}", piece.slug());
    }
}
