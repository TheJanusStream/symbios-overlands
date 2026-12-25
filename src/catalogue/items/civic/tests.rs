//! What every shared street piece keeps, checked over the whole set at once,
//! and the bands that bring each of them into a room.
//!
//! The market stall, approved before the others were redrawn, keeps its own
//! tests beside it.

use super::*;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::{CatalogueEntry, ENTRIES, StructureRole, entries_for_room};
use crate::seeded_defaults::{EscalationBand, EscalationTier, ProsperityBand, ProsperityTier};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &shanty::Shanty,
        &scrap_pile::ScrapPile,
        &laundry_line::LaundryLine,
        &barrel_fire::BarrelFire,
        &fountain::Fountain,
        &statue::Statue,
        &banner::Banner,
        &planter::Planter,
        &barricade::Barricade,
        &sandbag_wall::SandbagWall,
        &wreckage::Wreckage,
        &watch_post::WatchPost,
        &bench::Bench,
        &lantern::Lantern,
        &garden_bed::GardenBed,
        &gateway::CivicGateway,
        &monument::CivicMonument,
        &world_banner::WorldBanner,
        &signpost::Signpost,
        &message_board::MessageBoard,
        &note::PaperNote,
    ],
    reaching: &[],
    floating: &[],
};
redrawn_set_tests!(SET);

/// The most triangles a piece may mesh to: they stand by the dozen in one
/// world, and the smallest stand every few metres along a street.
const TRIANGLES: [(&str, usize); 15] = [
    ("bench", 5_000),
    ("lantern", 4_500),
    ("planter", 11_000),
    ("barricade", 6_000),
    ("sandbag_wall", 8_000),
    ("garden_bed", 8_000),
    ("laundry_line", 6_500),
    ("banner", 9_000),
    ("barrel_fire", 9_500),
    ("scrap_pile", 7_500),
    ("shanty", 11_000),
    ("statue", 11_500),
    ("watch_post", 12_000),
    ("wreckage", 8_000),
    ("fountain", 14_500),
];

#[test]
fn the_props_stay_light() {
    use crate::catalogue::items::util::triangle_count;
    let heavy: Vec<String> = TRIANGLES
        .into_iter()
        .filter_map(|(slug, most)| {
            let entry = ENTRIES.iter().find(|e| e.slug() == slug)?;
            let has = triangle_count(&entry.build(""));
            (has > most).then(|| format!("{slug}: {has} of {most}"))
        })
        .collect();
    assert!(heavy.is_empty(), "too many triangles: {}", heavy.join(", "));
}

/// The civic props are the cross-theme entries - the only ones tagged
/// with *every* theme (the per-theme kits list one to a few). Collected
/// from [`ENTRIES`] so this stays in sync without a hand-maintained
/// list, and without catching theme kits that also tag a socio band.
fn civic_entries() -> Vec<&'static dyn CatalogueEntry> {
    ENTRIES
        .iter()
        .copied()
        .filter(|e| e.themes().len() == ThemeArchetype::ALL.len())
        .collect()
}

#[test]
fn there_are_sixteen_civic_props() {
    assert_eq!(
        civic_entries().len(),
        16,
        "expected the 4×4 cross-theme prop set"
    );
}

#[test]
fn every_civic_prop_is_a_cross_theme_prop() {
    for e in civic_entries() {
        assert_eq!(
            e.role(),
            StructureRole::Prop,
            "{} should be a Prop",
            e.slug()
        );
        assert_eq!(
            e.themes().len(),
            ThemeArchetype::ALL.len(),
            "{} should be tagged with every theme (cross-theme)",
            e.slug()
        );
    }
}

#[test]
fn each_band_set_has_four_props() {
    let count = |pred: &dyn Fn(&&'static dyn CatalogueEntry) -> bool| {
        civic_entries().iter().filter(|e| pred(e)).count()
    };
    assert_eq!(
        count(&|e| e.prosperity_band() == ProsperityBand::only(ProsperityTier::Poor)),
        4
    );
    assert_eq!(
        count(&|e| e.prosperity_band() == ProsperityBand::only(ProsperityTier::Rich)),
        4
    );
    assert_eq!(
        count(&|e| e.escalation_band() == EscalationBand::only(EscalationTier::Conflict)),
        4
    );
    assert_eq!(
        count(&|e| e.escalation_band() == EscalationBand::only(EscalationTier::Calm)),
        4
    );
}

#[test]
fn poor_room_surfaces_poor_props_and_hides_rich() {
    // Cross-theme props are tagged with every theme, so any theme's
    // Prop query in a Poor/Calm room must include the poor set and
    // exclude the rich set.
    let slugs: Vec<&str> = entries_for_room(
        ThemeArchetype::AncientClassical,
        StructureRole::Prop,
        ProsperityTier::Poor,
        EscalationTier::Calm,
    )
    .map(|e| e.slug())
    .collect();
    for poor in ["shanty", "scrap_pile", "laundry_line", "barrel_fire"] {
        assert!(slugs.contains(&poor), "poor room missing {poor}");
    }
    for rich in ["fountain", "statue", "banner", "planter"] {
        assert!(!slugs.contains(&rich), "poor room wrongly offers {rich}");
    }
}

#[test]
fn conflict_room_surfaces_conflict_props() {
    let slugs: Vec<&str> = entries_for_room(
        ThemeArchetype::Medieval,
        StructureRole::Prop,
        ProsperityTier::Modest,
        EscalationTier::Conflict,
    )
    .map(|e| e.slug())
    .collect();
    for c in ["barricade", "sandbag_wall", "wreckage", "watch_post"] {
        assert!(slugs.contains(&c), "conflict room missing {c}");
    }
    // Calm-only props must not appear in a conflict room.
    for calm in ["market_stall", "bench", "lantern", "garden_bed"] {
        assert!(
            !slugs.contains(&calm),
            "conflict room wrongly offers {calm}"
        );
    }
}
