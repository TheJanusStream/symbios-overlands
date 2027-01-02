//! What every piece of the storybook quarter keeps, checked over the whole
//! kit at once.

use super::*;
use crate::CatalogueEntry;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::glows;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &wizard_tower::WizardTower,
        &enchanted_library::EnchantedLibrary,
        &fae_lake_palace::FaeLakePalace,
        &crystal_shrine::CrystalShrine,
        &fae_ring::FaeRing,
        &crystal_cluster::CrystalCluster,
        &glow_mushroom::GlowMushroom,
        &mana_font::ManaFont,
        &magic_flame::MagicFlame,
        &runestone::Runestone,
        &spell_circle::SpellCircle,
        &toadstool_inn::ToadstoolInn,
        &hedge_hut::HedgeHut,
        &standing_stone::StandingStone,
        &toadstool_ring::ToadstoolRing,
        &gateway::FantasyGateway,
        &monument::FantasyMonument,
    ],
    reaching: &[],
    // Its books are on the wing.
    floating: &[("enchanted_library", &[&[260], &[261], &[262]])],
};
redrawn_set_tests!(SET);

/// The landmark's orb and windows are seen from across a settlement, and the
/// magic of the quarter is what a ruin's pass has to put out.
#[test]
fn the_magic_glows() {
    for piece in [
        &wizard_tower::WizardTower as &dyn CatalogueEntry,
        &crystal_shrine::CrystalShrine,
        &mana_font::ManaFont,
        &spell_circle::SpellCircle,
    ] {
        assert!(glows(&piece.build("")), "{}", piece.slug());
    }
}
