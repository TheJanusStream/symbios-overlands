//! What every piece of the farm keeps, checked over the whole kit at once.

use super::*;
use crate::CatalogueEntry;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::{has_emissive, placed};
use crate::pds::{Generator, GeneratorKind};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &barn::Barn,
        &cider_house::CiderHouse,
        &farmhouse::Farmhouse,
        &grain_silo::GrainSilo,
        &greenhouse::Greenhouse,
        &watermill::Watermill,
        &windmill::Windmill,
        &tractor::Tractor,
        &scarecrow::Scarecrow,
        &hay_bales::HayBales,
        &rail_fence::RailFence,
        &homestead_shack::HomesteadShack,
        &pole_barn::PoleBarn,
        &farm_junk::FarmJunk,
        &gateway::RuralFarmlandGateway,
        &monument::RuralFarmlandMonument,
    ],
    // A panel of fence and a row of round bales are long, as they were.
    reaching: &[("hay_bales", 1.7), ("rail_fence", 0.5)],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The barn is the kit's lit hero: escalation's broken-emissive ruin pass has
/// lamps to snuff in it.
#[test]
fn the_barn_keeps_its_lamps() {
    assert!(
        has_emissive(&barn::Barn.build("")),
        "the barn lost its lamps"
    );
}

/// Whether anything of `built` glows, its packed parts' coats counted.
fn lit(built: &Generator) -> bool {
    placed(built).iter().any(|part| match &part.node.kind {
        GeneratorKind::Shape { materials, .. } => materials
            .values()
            .any(|coat| coat.emission_strength.0 > 0.0),
        kind => kind
            .material()
            .is_some_and(|coat| coat.emission_strength.0 > 0.0),
    })
}

/// The farm is seen by its windows and lanterns at night, the poor one too.
#[test]
fn the_farm_glows() {
    for piece in [
        &farmhouse::Farmhouse as &dyn CatalogueEntry,
        &greenhouse::Greenhouse,
        &watermill::Watermill,
        &windmill::Windmill,
        &homestead_shack::HomesteadShack,
        &pole_barn::PoleBarn,
    ] {
        assert!(lit(&piece.build("")), "{} is dark", piece.slug());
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
    assert_eq!(zones(&gateway::RuralFarmlandGateway.build("")), 1);
}
