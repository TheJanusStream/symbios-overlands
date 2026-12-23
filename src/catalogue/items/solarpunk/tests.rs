//! What every piece of the set keeps, checked over the whole set at once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::family_gates::garden_arch::GardenArchGateway;
use crate::catalogue::items::family_monuments::living_frame::LivingFrameMonument;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::has_emissive;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &biodome::Biodome,
        &green_pavilion::GreenPavilion,
        &vertical_farm::VerticalFarm,
        &wind_turbine::WindTurbine,
        &tidal_station::TidalStation,
        &beehive::Beehive,
        &solar_lamp::SolarLamp,
        &solar_panel::SolarPanel,
        &veggie_planter::VeggiePlanter,
        &water_channel::WaterChannel,
        &cob_roundhouse::CobRoundhouse,
        &poly_tunnel::PolyTunnel,
        &compost_heap::CompostHeap,
        &gateway::SolarpunkGateway,
        &monument::SolarpunkMonument,
        &GardenArchGateway,
        &LivingFrameMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The biodome is the set's lit hero: it keeps its glow, so a ruin's pass
/// has something to put out.
#[test]
fn the_biodome_is_lit() {
    assert!(has_emissive(&biodome::Biodome.build("")));
}
