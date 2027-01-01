//! Client-shipped catalogue of ready-to-place [`Generator`](crate::pds::Generator) blueprints.
//!
//! The catalogue is functionally analogous to a read-only
//! [`crate::pds::InventoryRecord`]: a flat list of named generator
//! blueprints the user can drag into a room or pick from an "Add from
//! Catalogue…" menu. The difference is purely sourcing - inventory
//! entries are user-authored and PDS-published; catalogue entries are
//! code-shipped, deterministic, and always present.
//!
//! Each entry lives in its own file under [`items`] and implements
//! the [`CatalogueEntry`] trait, which lies in the records (`entry`). The [`items::ENTRIES`] registry
//! aggregates them into a single `&'static [&'static dyn CatalogueEntry]`
//! that the UI and drag-drop handlers iterate over.
//!
//! Lookup by stable slug ([`by_slug`]) is the contract between the UI
//! and the drop handler: the catalogue window stamps the picked
//! entry's slug into the `PendingGeneratorDrop`, and the drop handler
//! resolves it back to the entry when the release lands on the
//! viewport. Slugs are stable across builds; renaming an entry must
//! preserve the slug or older drag-in-flight state would silently
//! resolve to the wrong blueprint.
//!
//! The Catalogue window lists ready-made avatars and worlds beside these
//! items; they are drawn by the seeded builders, and live with the window's
//! search and shelves in `listing`, above this module.

#![allow(rustdoc::private_intra_doc_links)]
#![deny(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
use overlands_records::faults;
#[cfg(test)]
use overlands_records::{growing, mesher, sound_bake};
use overlands_records::{making, measure, pds, seeded};
// A few tests hold the pieces against what the game makes of them.
#[cfg(test)]
use overlands_records::{foundation, worlds};
#[cfg(test)]
use symbios_overlands::{banner, wind, world_builder};

pub mod items;
#[cfg(test)]
mod making_tests;

pub use items::{ENTRIES, by_slug};

pub use overlands_records::entry::{
    CatalogueCategory, CatalogueEntry, Craft, Footprint, Lining, SitePreference, StructureRole,
};

/// What everything else asks of the catalogue, handed in by the programs (`overlands_records::catalogue::install`).
pub static CATALOGUE: overlands_records::catalogue::Catalogue =
    overlands_records::catalogue::Catalogue {
        entries: ENTRIES,
        keeps_its_own_item: items::play::keeps_its_own_item,
        house_in: |item| {
            items::street::dials::House::in_item(item)
                .map(|house| Box::new(house) as Box<dyn overlands_records::entry::HouseDials>)
        },
        shape_to_start_from: items::ancient::villa::build_kind,
        old_fires: items::fx::renew::old_fires,
        old_fires_of_world: items::fx::renew::old_fires_of_world,
        renew_fires: items::fx::renew::renew,
        renew_world: items::fx::renew::renew_world,
        open_fire: items::fx::fire::open,
        chimney_smoke: items::fx::chimney_smoke,
        gull_flock: items::life::gull_flock,
        moored_jetty: items::crafts::jetty::moored,
        waterside: items::crafts::waterside::piece,
        tyre_stack: items::crafts::tyre_stack::tyre_stack,
        windsock: items::crafts::windsock::windsock,
    };

#[cfg(test)]
inventory::submit! { overlands_records::catalogue::ForTests(&CATALOGUE) }
#[cfg(test)]
inventory::submit! { overlands_records::worlds::ForTests(&overlands_worlds::WORLDS) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeded::{EscalationTier, ProsperityTier, ThemeArchetype};
    use overlands_records::catalogue::{entries_for, entries_for_room};

    /// #1559's three hooks are overridden by the five downtown buildings
    /// and by nothing else: every other entry keeps the defaults - a lot
    /// fits it by its clearance, its placement is floored on its clearance,
    /// and the ruin pass leans it by the tier's own envelope. The lot
    /// builder's pre-fit oracle and the room build read the hooks, so this
    /// pins what they are fed: a changed default, or an override on any
    /// other entry, would move saved lot buildings and seeded rooms with
    /// every byte-identity test still green.
    #[test]
    fn only_the_downtown_buildings_override_the_1559_hooks() {
        const DOWNTOWN: [&str; 5] = [
            "neon_megatower",
            "data_spire",
            "arcade_block",
            "parking_stack",
            "holo_billboard",
        ];
        let mut others = 0;
        for entry in ENTRIES {
            let slug = entry.slug();
            let clearance = entry.footprint().clearance;
            if DOWNTOWN.contains(&slug) {
                assert!(
                    entry.lot_half_width() != clearance
                        && entry.ground_radius().is_some()
                        && entry.ruin_max_lean().is_some(),
                    "{slug}: a downtown building declares all three"
                );
                continue;
            }
            assert_eq!(
                entry.lot_half_width().to_bits(),
                clearance.to_bits(),
                "{slug}: its lot half side is its clearance"
            );
            assert_eq!(
                entry.ground_radius(),
                None,
                "{slug}: its ground is its clearance"
            );
            // A street building stands flush in a row (#1598): no lean at
            // all, or it leans into its neighbours.
            let lean = entry.street().map(|_| 0.0);
            assert_eq!(entry.ruin_max_lean(), lean, "{slug}: the tier leans it");
            others += 1;
        }
        assert_eq!(
            others + DOWNTOWN.len(),
            ENTRIES.len(),
            "every downtown slug is in the catalogue"
        );
    }

    /// **Every sound the catalogue ships already fits the bake envelope.**
    ///
    /// `gen-jobs` clamps to [`Envelope::default()`] just before `bake`
    /// (#1305). That bounds what a hostile record can cost the worker, and
    /// it is only safe if it is a no-op on content we author - but the
    /// catalogue is a *third* producer, seen by neither the envelope's
    /// author upstream nor the record sanitiser's. That is precisely how
    /// #1304 shipped a texture envelope narrower than the shipped catalogue
    /// (a `panes_x: 12` greenhouse, a `ridges: 24` silo) and failed sixteen
    /// round-trip tests. An envelope is a validity bound: it must be at
    /// least as wide as anything any producer makes, and the way to know is
    /// to run the producer's content through it.
    ///
    /// If this ever fails, widen the envelope upstream. Never narrow the
    /// content to fit.
    #[test]
    fn no_catalogue_sound_is_touched_by_the_bake_envelope() {
        use crate::pds::Generator;
        use crate::pds::audio::SovereignAudioConfig;
        use bevy_symbios_audio::{ClampToEnvelope, Envelope};

        fn check(generator: &Generator, slug: &str, checked: &mut usize) {
            match &generator.audio {
                SovereignAudioConfig::Patch { patch } => {
                    let native = patch.to_native();
                    let mut clamped = native.clone();
                    clamped.clamp_to_envelope(&Envelope::default());
                    assert_eq!(
                        clamped, native,
                        "the bake envelope rewrites the patch on \"{slug}\" - \
                         widen the envelope upstream, never clamp shipped content"
                    );
                    *checked += 1;
                }
                SovereignAudioConfig::Sequence { recipe } => {
                    let native = recipe.to_native();
                    let mut clamped = native.clone();
                    clamped.clamp_to_envelope(&Envelope::default());
                    assert_eq!(
                        clamped, native,
                        "the bake envelope rewrites the recipe on \"{slug}\" - \
                         widen the envelope upstream, never clamp shipped content"
                    );
                    *checked += 1;
                }
                SovereignAudioConfig::None
                | SovereignAudioConfig::Referenced { .. }
                | SovereignAudioConfig::Unknown => {}
            }
            for child in &generator.children {
                check(child, slug, checked);
            }
        }

        let mut checked = 0;
        for entry in ENTRIES {
            check(&entry.build("did:plc:envelope"), entry.slug(), &mut checked);
        }
        // The catalogue does carry sound; a walk that found none would pass
        // vacuously and tell us nothing.
        assert!(
            checked > 0,
            "no catalogue entry carries audio - the walk proved nothing"
        );
    }

    /// The props whose look promises a sound carry one (#1347): a fire, a
    /// jet of water, a lit machine. A patch set on one node of a list that a
    /// later refactor rebuilds is easy to lose, and nothing else listens.
    #[test]
    fn props_that_look_audible_carry_audio() {
        use crate::pds::Generator;
        use crate::pds::audio::SovereignAudioConfig;

        fn voices(generator: &Generator) -> usize {
            usize::from(!matches!(generator.audio, SovereignAudioConfig::None))
                + generator.children.iter().map(voices).sum::<usize>()
        }

        const AUDIBLE: &[&str] = &[
            "barrel_fire",
            "fountain",
            "water_channel",
            "wind_turbine",
            "tinkerers_shack",
            "gas_lamp",
            "spore_vent",
            "mana_font",
            "fae_ring",
            "glow_mushroom",
            "spell_circle",
            "crystal_cluster",
            "swing_set",
            "suburban_house",
            "koi_pond",
            "pagoda",
            "well_house",
            "bathhouse",
            "aqueduct",
            "brazier",
            "lighthouse",
            "vending_machine",
            "fuel_pump",
            "floodlight",
            "floodlight_mast",
            "beacon",
            "airlock",
            "hydroponics",
            "tractor",
            "energy_node",
            "floating_cube",
            "levitating_platform",
            "light_disc",
            "egg_sac",
            "biolume_stalk",
            "pod_cluster",
        ];
        let silent: Vec<&str> = AUDIBLE
            .iter()
            .copied()
            .filter(|slug| {
                let entry =
                    by_slug(slug).unwrap_or_else(|| panic!("no catalogue entry \"{slug}\""));
                voices(&entry.build("did:plc:audible")) == 0
            })
            .collect();
        assert!(
            silent.is_empty(),
            "these props lost their sound: {silent:?}"
        );
    }

    /// No catalogue sound drives a `Gain` below zero (#1348). `Gain` has no
    /// floor, so a modulation trough below zero flips the signal's phase and
    /// keeps sounding where the patch means to fall quiet. By ear that is a
    /// pulse at twice its rate, never a gap, and nothing in a diff shows it.
    #[test]
    fn no_catalogue_sound_inverts_through_a_gain_trough() {
        use crate::pds::Generator;
        use crate::pds::audio::SovereignAudioConfig;
        use crate::sound_bake::checks::gain_troughs;

        fn walk(generator: &Generator, slug: &str, checked: &mut usize, found: &mut Vec<String>) {
            let patches = match &generator.audio {
                SovereignAudioConfig::Patch { patch } => vec![patch.to_native()],
                SovereignAudioConfig::Sequence { recipe } => recipe
                    .to_native()
                    .instruments
                    .into_iter()
                    .map(|instrument| instrument.patch)
                    .collect(),
                _ => Vec::new(),
            };
            for patch in patches {
                *checked += 1;
                for (node, low) in gain_troughs(&patch) {
                    found.push(format!("{slug}: Gain node {} reaches {low:.3}", node.0));
                }
            }
            for child in &generator.children {
                walk(child, slug, checked, found);
            }
        }

        let mut checked = 0;
        let mut found = Vec::new();
        for entry in ENTRIES {
            walk(
                &entry.build("did:plc:trough"),
                entry.slug(),
                &mut checked,
                &mut found,
            );
        }
        assert!(
            checked > 0,
            "no catalogue entry carries audio - the walk proved nothing"
        );
        assert!(
            found.is_empty(),
            "these sounds flip phase where they mean to fall quiet: {found:#?}"
        );
    }

    #[test]
    fn role_derives_expected_category() {
        use CatalogueCategory::*;
        use StructureRole::*;
        assert_eq!(Landmark.category(), Buildings);
        assert_eq!(Secondary.category(), Buildings);
        assert_eq!(Prop.category(), Buildings);
        assert_eq!(Plant.category(), Plants);
        assert_eq!(Pattern.category(), Patterns);
        assert_eq!(Tool.category(), Tools);
        assert_eq!(Gateway.category(), Buildings);
        assert_eq!(Monument.category(), Buildings);
        assert_eq!(Attachment.category(), Attachments);
        assert_eq!(Dweller.category(), Dwellers);
    }

    /// Every `ThemeArchetype` a seeded room can be must resolve to exactly
    /// one bespoke gateway via `entries_for(theme, Gateway)` (#749-772), so
    /// the seeded wiring never has to fall through to the cross-theme
    /// `civic_gateway`. Two gates matching one theme would make the picked
    /// gate registry-order-dependent; zero would strand that theme on the
    /// fallback. Adding a theme without a gateway trips this.
    #[test]
    fn every_theme_resolves_to_exactly_one_gateway() {
        for theme in ThemeArchetype::ALL {
            let gates: Vec<&str> = entries_for(theme, StructureRole::Gateway)
                .map(|e| e.slug())
                .collect();
            assert_eq!(
                gates.len(),
                1,
                "{theme:?} must have exactly one bespoke gateway, got {gates:?}"
            );
        }
        // The cross-theme fallback exists, is themeless (so it never enters
        // the per-theme query above), and is Gateway-role.
        let fallback = by_slug("civic_gateway").expect("civic_gateway fallback registered");
        assert_eq!(fallback.role(), StructureRole::Gateway);
        assert!(
            fallback.themes().is_empty(),
            "the fallback must be themeless so it stays out of entries_for"
        );
    }

    /// The same contract for the owner monument (#975): every
    /// `ThemeArchetype` resolves to exactly one bespoke monument, so no
    /// seeded room ever falls through to `civic_monument`.
    ///
    /// This is the test that makes "every room has the owner's face on it"
    /// true rather than aspirational. Zero for a theme strands it on the
    /// cross-theme fallback; two makes the pick registry-order-dependent, so
    /// the same room could show a different monument after an unrelated
    /// registry edit.
    #[test]
    fn every_theme_resolves_to_exactly_one_monument() {
        for theme in ThemeArchetype::ALL {
            let found: Vec<&str> = entries_for(theme, StructureRole::Monument)
                .map(|e| e.slug())
                .collect();
            assert_eq!(
                found.len(),
                1,
                "{theme:?} must have exactly one bespoke monument, got {found:?}"
            );
        }
        let fallback = by_slug("civic_monument").expect("civic_monument fallback registered");
        assert_eq!(fallback.role(), StructureRole::Monument);
        assert!(
            fallback.themes().is_empty(),
            "the fallback must be themeless so it stays out of entries_for"
        );
    }

    /// A monument is never settlement dressing. The deriver fills its
    /// Landmark / Secondary / Prop slots by role, so a monument that also
    /// claimed one of those roles could be scattered through the settlement
    /// as ordinary content - several owner portraits in one room, which is
    /// the one thing this system must not do.
    #[test]
    fn monuments_stay_out_of_the_settlement_pools() {
        for theme in ThemeArchetype::ALL {
            for role in [
                StructureRole::Landmark,
                StructureRole::Secondary,
                StructureRole::Prop,
            ] {
                for e in entries_for(theme, role) {
                    assert!(
                        !e.slug().ends_with("_monument"),
                        "{} is in the {role:?} pool for {theme:?}",
                        e.slug()
                    );
                }
            }
        }
    }

    /// The entries listed in the Catalogue alone (#1940) are exactly the
    /// three showpieces of a part's slide and swell and the two fires that
    /// came with the flame books, and no seeded world can
    /// draw one: no theme's pool of any role holds it, at any prosperity or
    /// escalation, though the Catalogue still files it under its theme.
    #[test]
    fn catalogue_only_entries_stay_out_of_every_seeded_pool() {
        let only: Vec<&str> = ENTRIES
            .iter()
            .filter(|e| !e.seeds_worlds())
            .map(|e| e.slug())
            .collect();
        assert_eq!(
            only,
            [
                "crate_conveyor",
                "gantry_crane",
                "carousel",
                "magic_flame",
                "burning_wreck",
            ]
        );
        let roles = [
            StructureRole::Landmark,
            StructureRole::Secondary,
            StructureRole::Prop,
            StructureRole::Plant,
            StructureRole::Pattern,
            StructureRole::Tool,
            StructureRole::Gateway,
            StructureRole::Attachment,
            StructureRole::Monument,
            StructureRole::Port,
            StructureRole::Dweller,
            StructureRole::Yard,
        ];
        let mut pooled = 0;
        for theme in ThemeArchetype::ALL {
            for role in roles {
                for e in entries_for(theme, role) {
                    pooled += 1;
                    assert!(
                        e.seeds_worlds(),
                        "{} is in {theme:?}'s {role:?} pool",
                        e.slug()
                    );
                }
                for p in ProsperityTier::ALL {
                    for x in EscalationTier::ALL {
                        assert!(entries_for_room(theme, role, p, x).all(|e| e.seeds_worlds()));
                    }
                }
            }
        }
        assert!(pooled > 300, "the pools were read: {pooled}");
        for slug in only {
            let entry = by_slug(slug).expect("listed");
            assert!(
                !entry.themes().is_empty(),
                "{slug} is filed under its theme"
            );
            assert!(entry.serves().is_none(), "{slug} is no place for a craft");
            assert!(entry.lines_paths().is_none(), "{slug} lines no path");
        }
    }

    #[test]
    fn socio_bands_default_to_any() {
        use crate::pds::Generator;
        use crate::seeded::{EscalationBand, ProsperityBand};

        // An entry that doesn't override the band methods must accept every
        // tier - this is what keeps theme structures (which never tag a
        // band) eligible regardless of a room's prosperity / escalation.
        struct Bare;
        impl CatalogueEntry for Bare {
            fn slug(&self) -> &'static str {
                "bare"
            }
            fn name(&self) -> &'static str {
                "Bare"
            }
            fn description(&self) -> &'static str {
                ""
            }
            fn build(&self, _local_did: &str) -> Generator {
                Generator::default_cuboid()
            }
        }
        assert_eq!(Bare.prosperity_band(), ProsperityBand::ANY);
        assert_eq!(Bare.escalation_band(), EscalationBand::ANY);
    }

    #[test]
    fn room_query_is_the_band_filtered_theme_query() {
        // entries_for_room is exactly entries_for with the band predicate:
        // an entry survives iff both its bands accept the room's tiers, and
        // it never introduces an entry outside the theme query.
        for theme in ThemeArchetype::ALL {
            for role in [
                StructureRole::Landmark,
                StructureRole::Secondary,
                StructureRole::Prop,
            ] {
                let base: Vec<&str> = entries_for(theme, role).map(|e| e.slug()).collect();
                for p in ProsperityTier::ALL {
                    for x in EscalationTier::ALL {
                        let gated: Vec<&str> = entries_for_room(theme, role, p, x)
                            .map(|e| e.slug())
                            .collect();
                        for s in &gated {
                            assert!(base.contains(s), "room query introduced {s}");
                        }
                        for e in entries_for(theme, role) {
                            let accepted =
                                e.prosperity_band().accepts(p) && e.escalation_band().accepts(x);
                            assert_eq!(
                                accepted,
                                gated.contains(&e.slug()),
                                "{} band/membership mismatch at {p:?}/{x:?}",
                                e.slug()
                            );
                        }
                    }
                }
            }
        }
    }
}
