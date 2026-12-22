//! What every piece of the painted city keeps, checked over the whole kit at
//! once.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
use crate::catalogue::items::util::{assert_no_tilted_parents, assert_sanitize_stable, placed};
use crate::pds::record_size::{SOFT_RECORD_BUDGET_BYTES, serialized_record_bytes};
use crate::pds::{Generator, GeneratorKind};

/// The built pieces: the kit but for its street buildings, which
/// `catalogue::items::street` checks.
const CITY: [&dyn CatalogueEntry; 12] = [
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
];
const VILLAGE: [&dyn CatalogueEntry; 3] = [
    &adobe_hut::AdobeHut,
    &maize_granary::MaizeGranary,
    &clay_pots::ClayPots,
];

fn built() -> impl Iterator<Item = (&'static str, Generator)> {
    CITY.into_iter()
        .chain(VILLAGE)
        .map(|entry| (entry.slug(), entry.build("did:plc:test")))
}

/// `check` on every piece: all that fail it are named, not only the first.
fn on_every_piece(check: fn(&Generator, &str)) {
    let failed: Vec<&str> = built()
        .filter(|(slug, tree)| std::panic::catch_unwind(|| check(tree, slug)).is_err())
        .map(|(slug, _)| slug)
        .collect();
    assert!(failed.is_empty(), "see above: {}", failed.join(", "));
}

fn walk<'a>(node: &'a Generator, visit: &mut impl FnMut(&'a Generator)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

/// Every piece is as authored after the sanitiser has read it: no spine past
/// its 16 stations, none thinner than its thinnest, no mesh too fine.
#[test]
fn every_piece_survives_the_sanitiser() {
    on_every_piece(assert_sanitize_stable);
}

#[test]
fn every_piece_stands_whole() {
    on_every_piece(assert_no_tilted_parents);
    on_every_piece(assert_no_z_fighting);
    on_every_piece(assert_nothing_floats);
}

/// The fire bowl is the kit's lit hero, and the pyramid's fire is seen from
/// across a settlement: each keeps its glow, so a ruin's pass has something
/// to put out. Nothing glows in the village.
#[test]
fn the_fires_burn() {
    for (slug, tree) in built() {
        let mut glows = false;
        walk(&tree, &mut |part| {
            glows |= part
                .kind
                .material()
                .is_some_and(|m| m.emission_strength.0 > 0.0);
        });
        let village = VILLAGE.iter().any(|entry| entry.slug() == slug);
        if ["step_pyramid", "fire_bowl"].contains(&slug) || village {
            assert_eq!(glows, !village, "{slug}");
        }
    }
}

/// A piece's record holds inside the budget a publish keeps it to, in a calm
/// world and at both ends of what a room's fortunes do to its materials.
#[test]
fn every_piece_fits_its_record() {
    for (slug, tree) in built() {
        for [prosperity, escalation] in [[0.5, 0.0], [0.0, 1.0], [1.0, 1.0], [0.0, 0.5]] {
            let mut worn = tree.clone();
            crate::pds::material_finish::apply_socio_finish(&mut worn, prosperity, escalation);
            crate::pds::ruin::apply_ruin_level(&mut worn, escalation, 7, None);
            let bytes = serialized_record_bytes(&worn).expect("serialises");
            eprintln!("{slug} at {prosperity}/{escalation}: {bytes} B");
            assert!(
                bytes <= SOFT_RECORD_BUDGET_BYTES,
                "{slug} at {prosperity}/{escalation}: {bytes} B over the record budget"
            );
        }
    }
}

/// A piece stays on its own plot: nothing solid reaches past the circle the
/// settlement keeps round it, but the head of the temple's causeway, which
/// runs out to whoever comes.
#[test]
fn nothing_solid_leaves_its_plot() {
    for entry in CITY.into_iter().chain(VILLAGE) {
        let tree = entry.build("did:plc:test");
        let causeway = if entry.slug() == "causeway_temple" {
            2.0
        } else {
            0.0
        };
        let clearance = entry.footprint().clearance + causeway;
        for part in placed(&tree) {
            if matches!(part.node.kind, GeneratorKind::Gateway { .. }) {
                continue;
            }
            let solid = part.node.kind.common().is_some_and(|c| c.solid);
            let Some(drawn) = part.drawn.as_ref().filter(|_| solid) else {
                continue;
            };
            let reach = [drawn.min, drawn.max]
                .map(|corner| corner.x.abs().max(corner.z.abs()))
                .into_iter()
                .fold(0.0, f32::max);
            assert!(
                reach <= clearance + 0.3,
                "{}: a solid part reaches {reach} m, past its {clearance} m",
                entry.slug()
            );
        }
    }
}

/// What spins or sways has no collider, and neither has anything that hangs
/// from it: a visitor would meet a shape that is not where it is drawn.
#[test]
fn nothing_that_moves_is_solid() {
    for (slug, tree) in built() {
        walk(&tree, &mut |node| {
            if node.swell.is_none() && node.spin.is_none() {
                return;
            }
            walk(node, &mut |part| {
                assert!(
                    part.kind.common().is_none_or(|c| !c.solid),
                    "{slug}: a solid part moves"
                );
            });
        });
    }
}
