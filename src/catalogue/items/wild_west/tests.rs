//! What every piece of the boomtown keeps, checked over the whole kit at
//! once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::{glows, has_emissive};
use crate::pds::{Generator, GeneratorKind};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &saloon::Saloon,
        &water_tower::WaterTower,
        &river_landing::RiverLanding,
        &church::Church,
        &jail::Jail,
        &general_store::GeneralStore,
        &hitching_post::HitchingPost,
        &wagon::Wagon,
        &frontier_fence::FrontierFence,
        &wind_pump::WindPump,
        &prospector_shack::ProspectorShack,
        &boot_hill::BootHill,
        &tumbleweed::Tumbleweed,
        &gateway::WildWestGateway,
        &monument::WildWestMonument,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The saloon is the kit's lit hero: escalation's broken-emissive ruin pass
/// has lamps to snuff in it.
#[test]
fn the_saloon_keeps_its_lamps() {
    assert!(
        has_emissive(&saloon::Saloon.build("")),
        "the saloon lost its lamps"
    );
}

/// The town is seen by its lanterns at night, the bust one too.
#[test]
fn the_town_glows() {
    for piece in [
        &river_landing::RiverLanding as &dyn CatalogueEntry,
        &church::Church,
        &jail::Jail,
        &general_store::GeneralStore,
        &prospector_shack::ProspectorShack,
        &boot_hill::BootHill,
    ] {
        assert!(glows(&piece.build("")), "{}", piece.slug());
    }
}

/// A gate without its one [`GeneratorKind::Gateway`] child is set-dressing,
/// not a gate.
#[test]
fn the_gate_carries_exactly_one_zone() {
    fn zones(node: &Generator) -> usize {
        let own = usize::from(matches!(node.kind, GeneratorKind::Gateway { .. }));
        own + node.children.iter().map(zones).sum::<usize>()
    }
    assert_eq!(zones(&gateway::WildWestGateway.build("")), 1);
}
