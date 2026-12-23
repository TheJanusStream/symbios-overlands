//! What every piece of the Roadside set keeps, checked over the whole set at
//! once, and what its gate and its monument are for.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::has_emissive;
use crate::pds::{Generator, GeneratorKind};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &gas_station::GasStation,
        &roadside_diner::RoadsideDiner,
        &motel::Motel,
        &overlook_tower::OverlookTower,
        &billboard::Billboard,
        &fuel_pump::FuelPump,
        &road_sign::RoadSign,
        &traffic_cone::TrafficCone,
        &vending_machine::VendingMachine,
        &guardrail::Guardrail,
        &produce_stand::ProduceStand,
        &boarded_shack::BoardedShack,
        &oil_drums::OilDrums,
        &gateway::RoadsideGateway,
        &monument::RoadsideMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// A gate without its zone is only a decoration, and one with two opens two
/// lists.
#[test]
fn the_gate_has_exactly_one_zone() {
    fn zones(node: &Generator) -> usize {
        let own = usize::from(matches!(node.kind, GeneratorKind::Gateway { .. }));
        own + node.children.iter().map(zones).sum::<usize>()
    }
    assert_eq!(zones(&gateway::RoadsideGateway.build("")), 1);
}

/// The strip lives by its light: whatever is open at night has some, and the
/// broken-emissive ruin pass has something to put out.
#[test]
fn the_strip_is_lit() {
    for entry in SET.pieces {
        // The shack's own lamp only shows between its planks.
        let dark = matches!(
            entry.slug(),
            "traffic_cone" | "guardrail" | "oil_drums" | "boarded_shack"
        );
        assert!(
            dark || has_emissive(&entry.build("did:plc:test")),
            "{} is dark",
            entry.slug()
        );
    }
}
