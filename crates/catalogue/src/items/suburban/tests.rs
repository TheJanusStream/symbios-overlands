//! What every piece of the Suburban set keeps, checked over the whole set at
//! once, and what its gate and its monument are for.

use super::*;
use crate::CatalogueEntry;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::{assert_owner_panel, has_emissive};
use crate::pds::{Generator, GeneratorKind};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &community_center::CommunityCenter,
        &trailer_home::TrailerHome,
        &suburban_house::SuburbanHouse,
        &craftsman_bungalow::CraftsmanBungalow,
        &sunday_home::SundayHome,
        &detached_garage::DetachedGarage,
        &mini_mart::MiniMart,
        &suburban_water_tower::SuburbanWaterTower,
        &carport::Carport,
        &mailbox::Mailbox,
        &minivan::Minivan,
        &picket_fence::PicketFence,
        &swing_set::SwingSet,
        &yard_junk::YardJunk,
        &gateway::SuburbanGateway,
        &monument::SuburbanMonument,
    ],
    // The wagon is as long as the van before it was, the fence takes the run
    // its line along a path is laid out for, and the pump house stands where
    // it always stood.
    reaching: &[
        ("minivan", 0.55),
        ("picket_fence", 0.3),
        ("suburban_water_tower", 0.7),
    ],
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
    assert_eq!(zones(&gateway::SuburbanGateway.build("")), 1);
}

#[test]
fn the_television_shows_its_owner_once() {
    assert_owner_panel(&monument::SuburbanMonument, "did:plc:test");
}

/// Somebody is at home in every house, the poor ones too: a ruin has
/// something to put out.
#[test]
fn every_house_has_a_lamp() {
    for entry in SET.pieces {
        let home = !matches!(
            entry.slug(),
            "mailbox" | "minivan" | "picket_fence" | "swing_set" | "yard_junk"
        );
        assert!(
            !home || has_emissive(&entry.build("")),
            "{} is dark",
            entry.slug()
        );
    }
}
