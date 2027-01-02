//! What every piece of the set keeps, checked over the whole set at once.

use super::*;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &fortified_ruin::FortifiedRuin,
        &salvage_shack::SalvageShack,
        &wreck_bar::WreckBar,
        &fuel_depot::FuelDepot,
        &radio_mast::RadioMast,
        &beached_hulk::BeachedHulk,
        &wrecked_car::WreckedCar,
        &burning_wreck::BurningWreck,
        &scrap_wall::ScrapWall,
        &tire_wall::TireWall,
        &signal_fire::SignalFire,
        &fuel_barrels::FuelBarrels,
        &survivor_lean_to::SurvivorLeanTo,
        &rubble_barricade::RubbleBarricade,
        &ash_pit::AshPit,
        &gateway::PostApocGateway,
        &monument::PostApocMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);
