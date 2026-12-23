//! What every piece of the Feudal Japan set keeps, checked over the whole set
//! at once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::family_gates::yakuimon::YakuimonGateway;
use crate::catalogue::items::family_monuments::stone_lantern::StoneLanternMonument;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::glows;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &pagoda::Pagoda,
        &minka::Minka,
        &dojo::Dojo,
        &lakeside_shrine::LakesideShrine,
        &machiya_row::MachiyaRow,
        &tea_house::TeaHouse,
        &torii_gate::ToriiGate,
        &rice_shed::RiceShed,
        &bamboo_fence::BambooFence,
        &bonsai::Bonsai,
        &koi_pond::KoiPond,
        &stone_lantern::StoneLantern,
        &straw_bales::StrawBales,
        &gateway::FeudalJapanGateway,
        &monument::FeudalJapanMonument,
        &YakuimonGateway,
        &StoneLanternMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// Paper and fire are the town's light; a torii, a shed and a tree in a bowl
/// have none to put out.
#[test]
fn only_paper_and_fire_glow() {
    assert!(glows(&dojo::Dojo.build("")));
    assert!(glows(&stone_lantern::StoneLantern.build("")));
    assert!(!glows(&torii_gate::ToriiGate.build("")));
    assert!(!glows(&rice_shed::RiceShed.build("")));
    assert!(!glows(&bonsai::Bonsai.build("")));
}
