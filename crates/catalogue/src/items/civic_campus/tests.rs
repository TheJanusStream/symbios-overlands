//! What every piece of the university town keeps, checked over the whole kit
//! at once.

use super::*;
use crate::CatalogueEntry;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::{assert_owner_panel, has_emissive};
use crate::pds::{Generator, GeneratorKind};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &town_hall::TownHall,
        &clock_tower::ClockTower,
        &dormitory::Dormitory,
        &library::Library,
        &lecture_hall::LectureHall,
        &owl_bookshop::OwlBookshop,
        &hilltop_observatory::HilltopObservatory,
        &portable_classroom::PortableClassroom,
        &bus_shelter::BusShelter,
        &campus_lamp::CampusLamp,
        &bike_rack::BikeRack,
        &recycling_bins::RecyclingBins,
        &notice_board::NoticeBoard,
        &flagpole::Flagpole,
        &gateway::CivicCampusGateway,
        &monument::CivicCampusMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The town hall is the kit's lit hero - it must keep its lamps, so that
/// escalation's broken-emissive ruin pass has lights to snuff.
#[test]
fn town_hall_keeps_its_lights() {
    assert!(
        has_emissive(&town_hall::TownHall.build("")),
        "town hall lost its lamps"
    );
}

/// A gateway without its zone is masonry, not a gate.
#[test]
fn the_gateway_carries_exactly_one_zone() {
    fn zones(node: &Generator) -> usize {
        let own = usize::from(matches!(node.kind, GeneratorKind::Gateway { .. }));
        own + node.children.iter().map(zones).sum::<usize>()
    }
    assert_eq!(zones(&gateway::CivicCampusGateway.build("")), 1);
}

#[test]
fn the_monument_carries_one_square_owner_panel() {
    assert_owner_panel(&monument::CivicCampusMonument, "did:plc:test");
}
