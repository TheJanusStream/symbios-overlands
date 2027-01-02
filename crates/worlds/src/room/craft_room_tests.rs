//! [`overlands_records::grounds::craft_room`] over the catalogue and the worlds this crate builds: it reads both, and stands
//! below both.

use overlands_records::grounds::craft_room::*;
use overlands_records::seeded::names::{MAST, PAD};

/// **No catalogue entry stands on the prim of one that serves another
/// craft, or none** (#1910): a seeded settlement's dock or landing pad
/// is told by the prim it stands on (`craft_entry_stood_on`), so an
/// entry sharing that prim would be given the craft's room wherever a
/// settlement stood it. An entry that fails this stands on another
/// prim - a slab a hair another size will do - or the rule learns to
/// tell the two apart.
#[test]
fn no_other_entry_stands_on_a_crafts_prim() {
    let crafts = craft_entries();
    assert_eq!(
        crafts.len(),
        4,
        "the helipad, the mooring mast, the airship dock and the landing pad"
    );
    let mut read = 0;
    for entry in crate::catalogue::entries() {
        let tree = entry.build("");
        let serves = entry.serves().filter(|craft| craft.room() > 0.0);
        let stands_on = standing_prim(&tree).expect("a prim writes");
        for craft in crafts.iter().filter(|craft| craft.stands_on == stands_on) {
            assert_eq!(
                serves,
                Some(craft.craft),
                "{} stands on the prim of a place for {:?}",
                entry.slug(),
                craft.craft
            );
        }
        assert_eq!(
            craft_entry_stood_on(&tree),
            serves,
            "{}: by the prim it stands on",
            entry.slug()
        );
        read += 1;
    }
    assert!(read > 200, "the premise: the catalogue, {read} entries");
}

/// **The prims a settlement's own dock and landing pad are told by, as
/// [`standing_prim`] writes them** (#1910). A saved world's dock or
/// landing pad is told by the prim it stood on the day it was seeded,
/// against what its entry stands on today: reshape one of these roots
/// and every world saved before loses that place's room, its scatters
/// growing back into it. A change that fails here is a change to saved
/// worlds - keep the root and reshape what stands on it, or teach
/// `craft_entry_stood_on` the root that was. Only their shape is among
/// them: the rule puts a root's paint back to the default, which the
/// wire does not write, and reads both as not solid, which they are.
///
/// The helipad and the mooring mast are not pinned. No settlement
/// stands a port's entry, a world's own pad and mast are told by their
/// names, and one placed by hand by its entry's name or its whole tree:
/// their roots are free to change, as long as no other entry stands on
/// them (`no_other_entry_stands_on_a_crafts_prim`).
#[test]
fn the_prims_a_settlements_crafts_place_stands_on_are_pinned() {
    use serde_json::json;
    let pinned = [
        (
            "airship_dock",
            json!({"$type": "network.symbios.gen.cuboid",
                   "size": [32000, 6000, 32000], "solid": false}),
        ),
        (
            "landing_pad",
            json!({"$type": "network.symbios.gen.cylinder", "radius": 60000,
                   "height": 3000, "resolution": 28, "solid": false}),
        ),
    ];
    for (slug, prim) in &pinned {
        let entry = crate::catalogue::by_slug(slug).expect("the slug resolves");
        assert_eq!(
            standing_prim(&entry.build("")).as_ref(),
            Some(prim),
            "{slug}"
        );
        assert!(
            entry.build("").kind.common().is_some_and(|root| root.solid),
            "{slug}: its root is solid, read as not"
        );
    }
    // Every other place for a craft is a port's, which no settlement
    // stands: one a settlement can stand is pinned above.
    let mut ports = Vec::new();
    for entry in crate::catalogue::entries() {
        let serves = entry.serves().filter(|craft| craft.room() > 0.0);
        if serves.is_none() || pinned.iter().any(|(slug, _)| *slug == entry.slug()) {
            continue;
        }
        assert_eq!(
            entry.role(),
            crate::catalogue::StructureRole::Port,
            "{}: a settlement can stand it, so its root is pinned here",
            entry.slug()
        );
        ports.push(entry.slug());
    }
    ports.sort_unstable();
    assert_eq!(ports, ["helipad", "mooring_mast"], "the premise: the ports");
}

use crate::for_tests::settlement_names;

/// **A seeded world's places for a craft are its place's own dock or landing
/// pad, and nothing else** (#1905, #1910), on 128 seeds - and on as many more worlds of
/// their two themes as it takes to see a dock and a pad - and against what the seeder
/// stood there: each world is built with the plan its build wired
/// (`build_room_planned`), and a building of it is a craft's place exactly
/// where the entry it was built from serves a craft that takes room - with
/// that craft's room, whatever its world's wealth and age made of its tree.
/// Nothing else a seeded world stands is one; the pads and masts it stood for
/// what flies are gone (#2117).
#[test]
fn a_seeded_worlds_crafts_places_are_its_settlements_own() {
    let mut buildings = 0;
    let mut own = std::collections::BTreeMap::<String, Vec<u64>>::new();
    for seed in 0u64..1024 {
        if seed >= 128 {
            let theme = crate::seeded::Recipe::for_seed(seed).theme;
            let missed = match theme {
                crate::seeded::ThemeArchetype::Steampunk => !own.contains_key("airship_dock"),
                crate::seeded::ThemeArchetype::SpaceOutpost => !own.contains_key("landing_pad"),
                _ => false,
            };
            if !missed {
                continue;
            }
        }
        let berlin = crate::seeded::RegionSource::for_seed(seed).berlin_square();
        let (record, plan) =
            crate::room::build::build_room_planned(seed, &format!("did:render:{seed}"), berlin);
        // A square of Berlin is its own settlement: nothing of a plan
        // is wired there.
        let names = match berlin {
            Some(_) => Vec::new(),
            None => settlement_names(&plan),
        };
        for (name, slug) in &names {
            assert!(
                record.generators.contains_key(name),
                "seed {seed}: the plan's {name} ({slug}) is not in the record"
            );
            let entry = crate::catalogue::by_slug(slug).expect("a settlement slug resolves");
            let serves = entry.serves().filter(|craft| craft.room() > 0.0);
            let told = craft_room(&record, name);
            assert_eq!(
                told.map(|craft| craft.room),
                serves.map(crate::catalogue::Craft::room),
                "seed {seed}: {name}, built from {slug}"
            );
            assert!(
                told.is_none_or(|craft| craft.ground.is_none()),
                "seed {seed}: {name} keeps the ground its placement records"
            );
            buildings += 1;
            if told.is_some() {
                own.entry(slug.to_string()).or_default().push(seed);
            }
        }
        for placement in &record.placements {
            let crate::pds::Placement::Absolute { generator_ref, .. } = placement else {
                continue;
            };
            let craft = craft_room(&record, generator_ref);
            match generator_ref.as_str() {
                PAD | MAST => panic!("seed {seed}: {generator_ref} stands"),
                other if names.iter().any(|(name, _)| name == other) => {}
                other => assert!(craft.is_none(), "seed {seed}: {other} is a craft's place"),
            }
        }
    }
    assert!(buildings > 500, "the premise: settlements, {buildings}");
    assert_eq!(
        own.keys().map(String::as_str).collect::<Vec<_>>(),
        ["airship_dock", "landing_pad"],
        "the premise: a settlement's own dock and landing pad, {own:?}"
    );
}

/// **A settlement's own dock or pad is told at every wealth and strife**
/// (#1910): each entry that serves a craft that takes room, built as
/// the seeder builds a settlement's member of it - weathered, ruined,
/// its hearths lit, scaled - and read back off the wire as a seeded
/// world is, keeps its craft's room under a member's name; and a
/// building that serves none, built the same way, keeps none. The
/// seeder's own function builds them, so a step it gains that reshaped
/// a member's root would fail here.
#[test]
fn a_settlements_own_crafts_place_is_told_however_its_world_finished_it() {
    let member = |slug: &'static str, scale: f32, grammar_seed: u64| crate::SettlementMember {
        slug,
        offset: [0.0, 0.0],
        yaw_rad: 0.0,
        scale,
        grammar_seed,
        clearance: 8.0 * scale,
    };
    let mut record = crate::build_room_for_did("");
    record.generators.clear();
    record.placements.clear();
    let mut told = |slug: &'static str, prosperity: f32, escalation: f32, scale: f32, seed: u64| {
        let built = crate::room::build::build_member_generator(
            &member(slug, scale, seed),
            "did:plc:owner",
            (prosperity, escalation),
            0.5,
        )
        .expect("the slug resolves");
        // On the wire's grid, as a seeded world hands it on (#1704).
        let built = crate::pds::read_back(&built).expect("the generator writes");
        let names = ["landmark_1", "settlement_c2_secondary_0"];
        for name in names {
            record.generators.insert(name.into(), built.clone());
        }
        let rooms = names.map(|name| craft_room(&record, name).map(|craft| craft.room));
        assert_eq!(
            rooms[0], rooms[1],
            "{slug}: a landmark and a secondary alike"
        );
        rooms[0]
    };
    let mut finishes = 0;
    for prosperity in [0.0, 0.5, 0.8, 1.0] {
        // Calm, tense and at conflict.
        for escalation in [0.0, 0.5, 1.0] {
            for scale in [0.57, 1.0, 1.45] {
                for seed in 0u64..6 {
                    for (slug, room) in [
                        ("airship_dock", 14.0),
                        ("landing_pad", 6.0),
                        ("helipad", 6.0),
                        ("mooring_mast", 14.0),
                    ] {
                        assert_eq!(
                            told(slug, prosperity, escalation, scale, seed),
                            Some(room),
                            "{slug} at wealth {prosperity}, strife {escalation}, \
                             scale {scale}, seed {seed}"
                        );
                    }
                    // Two steampunk buildings and a space outpost's
                    // that serve no craft.
                    for slug in ["cog_tower", "foundry", "habitat_dome"] {
                        assert_eq!(
                            told(slug, prosperity, escalation, scale, seed),
                            None,
                            "{slug} is no craft's place"
                        );
                    }
                    finishes += 1;
                }
            }
        }
    }
    assert_eq!(finishes, 216);
}

/// **A dock's or a pad's root is told by its shape and not by its
/// paint** (#1910): a settlement's own keeps its craft's room with one
/// face of its root repainted, a texture laid on it another way, its
/// collider taken away or its material changed - a face's override
/// stays on the wire once its material is the default, and read as
/// part of the prim it took the room from a dock whose owner painted
/// its base. Reshaped - another size, or twisted - it is a building
/// like any other.
#[test]
fn a_crafts_prim_is_told_by_its_shape_and_not_by_its_paint() {
    use crate::pds::generator::{FaceKey, FaceOverride, UvMapping};
    use crate::pds::{Fp, GeneratorKind, PrimCommon};
    type Edit = fn(&mut GeneratorKind);
    fn common(kind: &mut GeneratorKind) -> &mut PrimCommon {
        kind.common_mut().expect("a primitive root")
    }
    let name = "settlement_secondary_0";
    let kept: [(&str, Edit); 5] = [
        ("as its entry builds it", |_| {}),
        ("one face repainted", |kind| {
            common(kind).faces.push(FaceOverride {
                face: FaceKey::Top,
                material: crate::pds::SovereignMaterialSettings {
                    roughness: Fp(0.9),
                    ..Default::default()
                },
                uv_mapping: None,
            });
        }),
        ("its texture laid another way", |kind| {
            let other = [UvMapping::Fit, UvMapping::Box]
                .into_iter()
                .find(|mapping| Some(*mapping) != kind.uv_mapping())
                .expect("two projections");
            common(kind).uv_mapping = Some(other);
        }),
        ("not solid", |kind| common(kind).solid = false),
        ("repainted whole", |kind| {
            common(kind).material.roughness = Fp(0.9);
        }),
    ];
    let reshaped: [(&str, Edit); 2] = [
        ("another size", |kind| match kind {
            GeneratorKind::Cuboid { size, .. } => size.0[1] += 0.5,
            GeneratorKind::Cylinder { height, .. } => height.0 += 0.5,
            other => panic!("neither a slab nor a drum: {other:?}"),
        }),
        ("twisted", |kind| common(kind).torture.twist = Fp(0.5)),
    ];
    for slug in ["airship_dock", "landing_pad"] {
        let entry = crate::catalogue::by_slug(slug).expect("the slug resolves");
        let room = entry.serves().map(crate::catalogue::Craft::room);
        let told = |edit: Edit| {
            let mut generator = entry.build("");
            edit(&mut generator.kind);
            let mut record = crate::build_room_for_did("");
            record.generators.insert(name.into(), generator);
            craft_room(&record, name).map(|craft| craft.room)
        };
        for (what, edit) in kept {
            assert_eq!(told(edit), room, "{slug}, {what}");
        }
        for (what, edit) in reshaped {
            assert_eq!(told(edit), None, "{slug}, {what}");
        }
    }
}
