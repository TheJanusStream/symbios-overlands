//! What every piece of the painted city keeps, checked over the whole kit at
//! once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::family_gates::corbel_arch::CorbelArchGateway;
use crate::catalogue::items::family_monuments::serpent_altar::SerpentAltarMonument;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::glows;

const VILLAGE: [&dyn CatalogueEntry; 3] = [
    &adobe_hut::AdobeHut,
    &maize_granary::MaizeGranary,
    &clay_pots::ClayPots,
];

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &step_pyramid::StepPyramid,
        &causeway_temple::CausewayTemple,
        &palace_range::PalaceRange,
        &ball_court::BallCourt,
        &shrine::Shrine,
        &stela::Stela,
        &skull_rack::SkullRack,
        &idol::Idol,
        &fire_bowl::FireBowl,
        &calendar_stone::CalendarStone,
        &gateway::MesoamericanGateway,
        &monument::MesoamericanMonument,
        VILLAGE[0],
        VILLAGE[1],
        VILLAGE[2],
        &CorbelArchGateway,
        &SerpentAltarMonument,
    ],
    // The head of its causeway runs out to whoever comes.
    reaching: &[("causeway_temple", 2.0)],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The fire bowl is the kit's lit hero, and the pyramid's fire is seen from
/// across a settlement: each keeps its glow, so a ruin's pass has something
/// to put out. Nothing glows in the village.
#[test]
fn the_fires_burn() {
    assert!(glows(&step_pyramid::StepPyramid.build("")));
    assert!(glows(&fire_bowl::FireBowl.build("")));
    for piece in VILLAGE {
        assert!(!glows(&piece.build("")), "{}", piece.slug());
    }
}
