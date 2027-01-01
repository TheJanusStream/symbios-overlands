//! What every piece of a square keeps, checked over the whole set at once.

use super::*;
use crate::StructureRole;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::{motion_reach, triangle_count};
use crate::pds::Generator;
use crate::pds::record_size::serialized_record_bytes;

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &paving::Paving,
        &tree_bench::TreeBench,
        &pump::Pump,
        &advertising_column::AdvertisingColumn,
        &cafe_table::CafeTable,
        &kiosk::Kiosk,
        &chess_table::ChessTable,
        &bicycle::Bicycle,
        &bicycles::Bicycles,
        &flower_tub::FlowerTub,
        &playing_stones::PlayingStones,
    ],
    reaching: &[],
    // The bumblebee over its flowers.
    floating: &[("square_flower_tub", &[&[4, 0]])],
};
redrawn_set_tests!(SET);

/// The most triangles a piece may draw, its drawings' included: they stand by
/// the dozen in one world.
const TRIANGLES: [(&str, usize); 11] = [
    ("square_paving", 4_000),
    ("square_tree_bench", 6_000),
    ("square_pump", 6_000),
    ("square_advertising_column", 6_000),
    ("square_cafe_table", 6_500),
    ("square_kiosk", 9_000),
    ("square_chess_table", 4_000),
    ("square_bicycle", 3_500),
    ("square_bicycles", 8_000),
    ("square_flower_tub", 3_000),
    ("square_playing_stones", 2_500),
];

/// The most materials a piece wears, and the most bytes its record takes.
const MATERIALS: usize = 8;
const BYTES: usize = 20 * 1024;

fn walk<'a>(node: &'a Generator, visit: &mut impl FnMut(&'a Generator)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

/// What a client draws of `root`: its primitives, and what its grammars
/// derive to.
fn triangles(root: &Generator) -> usize {
    let count = |mesh: &bevy::prelude::Mesh| mesh.indices().map_or(0, |all| all.len() / 3);
    // Primitives and plants, and then the drawings.
    let mut all = triangle_count(root);
    walk(root, &mut |node| {
        if let Some(def) = node.kind.shape_def() {
            let model = def.derive().ok().expect("a drawing derives");
            all += (model.terminals.iter())
                .map(|terminal| count(&def.bake(terminal).mesh()))
                .sum::<usize>();
        }
    });
    all
}

#[test]
fn every_piece_is_light() {
    let mut heavy = Vec::new();
    for entry in SET.pieces {
        let (slug, tree) = (entry.slug(), entry.build(""));
        let most = TRIANGLES.iter().find(|(known, _)| *known == slug);
        let most = most.expect("a ceiling for every piece").1;
        let mut coats = Vec::new();
        walk(&tree, &mut |node| {
            let mut wears = |coat: &crate::pds::SovereignMaterialSettings| {
                if !coats.contains(coat) {
                    coats.push(coat.clone());
                }
            };
            if let Some(common) = node.kind.common() {
                wears(&common.material);
                node.kind
                    .faces()
                    .into_iter()
                    .flatten()
                    .for_each(|face| wears(&face.material));
            }
            if let crate::pds::GeneratorKind::Shape { materials, .. } = &node.kind {
                materials.values().for_each(&mut wears);
            }
        });
        let bytes = serialized_record_bytes(&tree).expect("serialises");
        let has = (triangles(&tree), coats.len(), bytes);
        println!(
            "{slug}: {} triangles, {} materials, {} B",
            has.0, has.1, has.2
        );
        if has.0 > most || has.1 > MATERIALS || has.2 > BYTES {
            heavy.push(format!("{slug}: {has:?}, {most} triangles allowed"));
        }
    }
    assert!(heavy.is_empty(), "too heavy: {}", heavy.join("; "));
}

/// The planner keeps others off a piece by its clearance alone, so it has to
/// cover all of it, moving parts at their furthest.
#[test]
fn every_piece_keeps_within_its_clearance() {
    for entry in SET.pieces {
        let reach = motion_reach(&entry.build(""), &[0.0, 0.7, 1.9, 3.1]);
        let clearance = entry.footprint().clearance;
        assert!(
            reach <= clearance,
            "{}: reaches {reach} m of its {clearance} m",
            entry.slug()
        );
    }
}

/// A square furnishes itself with these by name: nobody's pools draw them.
#[test]
fn every_piece_is_a_squares_own() {
    for entry in SET.pieces {
        assert!(entry.slug().starts_with("square_"), "{}", entry.slug());
        assert!(entry.themes().is_empty(), "{}", entry.slug());
        assert_eq!(entry.role(), StructureRole::Yard, "{}", entry.slug());
        let listed = crate::ENTRIES.iter().any(|e| e.slug() == entry.slug());
        assert!(listed, "{} is in no catalogue", entry.slug());
    }
}
