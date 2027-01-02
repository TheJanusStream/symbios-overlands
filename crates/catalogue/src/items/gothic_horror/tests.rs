//! What every piece of the set keeps, checked over the whole set at once.

use super::*;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &cathedral::Cathedral,
        &mausoleum::Mausoleum,
        &cemetery::Cemetery,
        &bell_tower::BellTower,
        &drowned_abbey::DrownedAbbey,
        &raven_inn::RavenInn,
        &gravestone::Gravestone,
        &gargoyle::Gargoyle,
        &dead_tree::DeadTree,
        &iron_fence::IronFence,
        &stone_cross::StoneCross,
        &ruined_chapel::RuinedChapel,
        &pauper_graves::PauperGraves,
        &bone_pile::BonePile,
        &gateway::GothicHorrorGateway,
        &monument::GothicHorrorMonument,
        &crate::items::family_gates::bone_arch::BoneArchGateway,
    ],
    reaching: &[("dead_tree", 0.0)],
    floating: &[],
};
redrawn_set_tests!(SET);
