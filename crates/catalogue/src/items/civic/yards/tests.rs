//! What every piece of a yard keeps, checked over the whole set at once.

use super::*;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::items::util::{placed, triangle_count};
use crate::pds::{Generator, GeneratorKind, SovereignMaterialSettings};
use crate::{ENTRIES, StructureRole};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &sandpit::YardSandpit,
        &climber::YardClimber,
        &swing::YardSwing,
        &spring_bear::YardSpringBear,
        &table_tennis::YardTableTennis,
        &washing_green::YardWashingGreen,
        &carpet_bar::YardCarpetBar,
        &bin_house::YardBinHouse,
        &garden_hut::YardGardenHut,
        &vegetables::YardVegetables,
        &hedge::YardHedge,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The most triangles a piece may draw: ten to sixty of each stand in one
/// world, and a browser draws them.
const TRIANGLES: [(&str, usize); 11] = [
    ("yard_sandpit", 5_000),
    ("yard_climber", 8_000),
    ("yard_swing", 4_000),
    ("yard_spring_bear", 3_500),
    ("yard_table_tennis", 2_500),
    ("yard_washing_green", 8_000),
    ("yard_carpet_bar", 3_500),
    ("yard_bin_house", 6_000),
    ("yard_garden_hut", 10_000),
    ("yard_vegetables", 6_000),
    ("yard_hedge", 1_500),
];
/// The most coats, each of which is a part to draw, and the most bytes of
/// its record as the drawing tool writes it.
const COATS: usize = 8;
const BYTES: usize = 20 * 1024;

fn walk<'a>(node: &'a Generator, visit: &mut impl FnMut(&'a Generator)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

/// What the world draws, each grammar's terminals meshed as it meshes them.
fn drawn_triangles(tree: &Generator) -> usize {
    let mut all = triangle_count(tree);
    walk(tree, &mut |node| {
        if let Some(def) = node.kind.shape_def() {
            let model = def.derive().ok().expect("derives");
            for terminal in &model.terminals {
                let mesh = def.bake(terminal).mesh();
                all += mesh.indices().map_or(0, |of| of.len() / 3);
            }
        }
    });
    all
}

fn coats_of(tree: &Generator) -> Vec<SovereignMaterialSettings> {
    let mut all: Vec<SovereignMaterialSettings> = Vec::new();
    walk(tree, &mut |node| {
        let mut kind = node.kind.clone();
        for coat in crate::pds::material_finish::node_materials_mut(&mut kind) {
            if !all.contains(coat) {
                all.push(coat.clone());
            }
        }
    });
    all
}

/// How far from its origin a piece draws anything, across the ground, in the
/// room's wind as well.
fn reach(tree: &Generator) -> f32 {
    let still = placed(tree)
        .iter()
        .filter_map(|part| part.drawn.as_ref())
        .flat_map(|drawn| [drawn.min, drawn.max])
        .map(|corner| corner.x.abs().max(corner.z.abs()))
        .fold(0.0, f32::max);
    let mut grammars = 0.0_f32;
    for part in placed(tree) {
        let Some(def) = part.node.kind.shape_def() else {
            continue;
        };
        let model = def.derive().ok().expect("derives");
        for terminal in &model.terminals {
            let of = part.world * def.bake(terminal).transform;
            for corner in 0..8 {
                let side = |bit: usize| if corner >> bit & 1 == 0 { -0.5 } else { 0.5 };
                let at = of.transform_point([side(0), side(1), side(2)].into());
                grammars = grammars.max(at.x.hypot(at.z));
            }
        }
    }
    still.max(grammars)
}

#[test]
fn the_pieces_are_light() {
    let mut heavy = Vec::new();
    for entry in SET.pieces {
        let slug = entry.slug();
        let (_, most) = TRIANGLES.into_iter().find(|(s, _)| *s == slug).expect(slug);
        let tree = entry.build("");
        let triangles = drawn_triangles(&tree);
        let coats = coats_of(&tree).len();
        let bytes = serde_json::to_string_pretty(&tree).expect("writes").len();
        println!("{slug}: {triangles} triangles, {coats} coats, {bytes} bytes");
        if triangles > most || coats > COATS || bytes > BYTES {
            heavy.push(format!(
                "{slug}: {triangles} of {most} triangles, {coats} of {COATS} coats, {bytes} of \
                 {BYTES} bytes"
            ));
        }
    }
    assert!(heavy.is_empty(), "too heavy: {}", heavy.join("; "));
}

#[test]
fn the_clearance_covers_the_reach() {
    for entry in SET.pieces {
        let (has, keeps) = (reach(&entry.build("")), entry.footprint().clearance);
        println!("{}: reaches {has} of {keeps}", entry.slug());
        assert!(
            has <= keeps && keeps < has + 0.6,
            "{}: reaches {has}, keeps {keeps}",
            entry.slug()
        );
    }
}

/// They are placed by name and no theme's pools hold them, and every one of
/// them is in the Catalogue.
#[test]
fn they_are_themeless_and_listed() {
    for entry in SET.pieces {
        assert!(entry.slug().starts_with("yard_"));
        assert!(entry.themes().is_empty(), "{}", entry.slug());
        assert_eq!(entry.role(), StructureRole::Yard, "{}", entry.slug());
        assert!(
            ENTRIES.iter().any(|e| e.slug() == entry.slug()),
            "{} is not listed",
            entry.slug()
        );
    }
}

/// Every part that stands in the ground reaches well into it: no yard is
/// flat.
#[test]
fn they_stand_in_the_ground() {
    for entry in SET.pieces {
        let tree = entry.build("");
        let mut deepest = 0.0_f32;
        for part in placed(&tree) {
            if let GeneratorKind::Shape { .. } = part.node.kind {
                let def = part.node.kind.shape_def().expect("a grammar");
                for terminal in &def.derive().ok().expect("derives").terminals {
                    let of = part.world * def.bake(terminal).transform;
                    let low = of.transform_point([0.0, -0.5, 0.0].into()).y;
                    deepest = deepest.min(low);
                }
            } else if let Some(drawn) = &part.drawn {
                deepest = deepest.min(drawn.min.y);
            }
        }
        assert!(
            (-0.9..=-0.1).contains(&deepest),
            "{}: its deepest is at {deepest}",
            entry.slug()
        );
    }
}
