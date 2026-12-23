//! What every piece of the book of hours keeps, checked over the whole kit
//! at once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::family_monuments::market_cross::MarketCrossMonument;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::{assert_owner_panel, has_emissive};
use crate::pds::{Generator, GeneratorKind};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &medieval_castle::MedievalCastle,
        &lake_castle::LakeCastle,
        &medieval_hill_fort::HillFort,
        &watchtower::Watchtower,
        &chapel::Chapel,
        &blacksmith::Blacksmith,
        &market_hall::MarketHall,
        &well_house::WellHouse,
        &trade_stall::TradeStall,
        &handcart::Handcart,
        &barrel_stack::BarrelStack,
        &banner_pole::BannerPole,
        &wattle_hovel::WattleHovel,
        &lean_to::LeanTo,
        &kindling_pile::KindlingPile,
        &gateway::MedievalGateway,
        &monument::MedievalMonument,
        &MarketCrossMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The blacksmith is the kit's firelit hero - it must keep its emissive
/// forge fire so escalation's broken-emissive ruin pass has something to
/// snuff.
#[test]
fn blacksmith_keeps_its_forge_fire() {
    assert!(
        has_emissive(&blacksmith::Blacksmith.build("")),
        "blacksmith lost its emissive forge fire"
    );
}

/// A gateway without its zone is masonry, not a gate.
#[test]
fn the_gateway_carries_exactly_one_zone() {
    fn zones(node: &Generator) -> usize {
        let own = usize::from(matches!(node.kind, GeneratorKind::Gateway { .. }));
        own + node.children.iter().map(zones).sum::<usize>()
    }
    assert_eq!(zones(&gateway::MedievalGateway.build("")), 1);
}

#[test]
fn both_monuments_carry_one_square_owner_panel() {
    assert_owner_panel(&monument::MedievalMonument, "did:plc:test");
    assert_owner_panel(&MarketCrossMonument, "did:plc:test");
}
