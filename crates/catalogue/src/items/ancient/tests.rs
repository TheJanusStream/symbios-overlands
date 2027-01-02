//! What every piece of the painted town keeps, checked over the whole kit at
//! once.

use super::*;
use crate::CatalogueEntry;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::glows;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &villa::Villa,
        &ruined_temple::RuinedTemple,
        &lighthouse::Lighthouse,
        &stone_circle::StoneCircle,
        &ziggurat::Ziggurat,
        &observatory::Observatory,
        &colonnade::Colonnade,
        &amphitheatre::Amphitheatre,
        &aqueduct::Aqueduct,
        &bathhouse::Bathhouse,
        &thermopolium::Thermopolium,
        &column_drum::ColumnDrum,
        &urn::Urn,
        &statue_plinth::StatuePlinth,
        &brazier::Brazier,
        &mudbrick_hut::MudbrickHut,
        &ruined_wall::RuinedWall,
        &gateway::AncientGateway,
        &monument::AncientMonument,
    ],
    // The amphitheatre reached a hand past its plot before the solid boxes of
    // a drawing were measured.
    reaching: &[("amphitheatre", 0.1)],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The brazier is the kit's firelit hero and the lighthouse is seen from the
/// sea: each keeps its glow, so a ruin's pass has something to put out. A
/// ruin has none.
#[test]
fn the_fires_burn() {
    assert!(glows(&brazier::Brazier.build("")));
    assert!(glows(&lighthouse::Lighthouse.build("")));
    assert!(!glows(&ruined_temple::RuinedTemple.build("")));
    assert!(!glows(&ruined_wall::RuinedWall.build("")));
}
