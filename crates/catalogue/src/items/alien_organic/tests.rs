//! What every piece of the colony keeps, checked over the whole kit at once.

use super::*;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::glows;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &chitinous_hive::ChitinousHive,
        &spawning_pools::SpawningPools,
        &pod_cluster::PodCluster,
        &fleshy_spire::FleshySpire,
        &membrane_wall::MembraneWall,
        &egg_sac::EggSac,
        &creep_patch::CreepPatch,
        &biolume_stalk::BiolumeStalk,
        &spore_vent::SporeVent,
        &tendril::Tendril,
        &gateway::AlienOrganicGateway,
        &monument::AlienOrganicMonument,
        &withered_hive::WitheredHive,
        &nectar_parlour::NectarParlour,
        &husk_pods::HuskPods,
        &rot_patch::RotPatch,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The living glow, so a ruin's pass has light to put out; the dead do not.
#[test]
fn only_the_living_glow() {
    for piece in SET.pieces {
        let dead = ["withered_hive", "husk_pods", "rot_patch"].contains(&piece.slug());
        assert_eq!(
            glows(&piece.build("did:plc:test")),
            !dead,
            "{}",
            piece.slug()
        );
    }
}
