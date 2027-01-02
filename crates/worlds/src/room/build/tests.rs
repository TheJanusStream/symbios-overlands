//! Tests of the assembler over whole worlds.

use super::air::apply_nightfall;
use super::ground::apply_biome_signature_surface;
use super::*;
use crate::grown::{TREE_ENTITY_BUDGET, scale_about_ground};
use crate::pds::generator::GeneratorKind;
use crate::pds::room::generator_entity_count;
use crate::pds::{Environment, Fp};

/// #1923: a seeded world lights its own lamps with the lights their
/// catalogue items carry - the lamp posts along its streets, and the lamps
/// of its gate, its monument and its buildings - so a seeded world at night is lit by what stands in it.
#[test]
fn a_seeded_world_lights_its_lamps() {
    fn lights(node: &Generator) -> usize {
        usize::from(node.light.is_some()) + node.children.iter().map(lights).sum::<usize>()
    }
    const POSTS: [&str; 6] = [
        "lantern",
        "street_lamp",
        "stone_lantern",
        "solar_lamp",
        "campus_lamp",
        "gas_lamp",
    ];
    let (mut lit, mut posts, mut dark, mut total) = (0, 0, 0, 0);
    let worlds = 40;
    for n in 0..worlds {
        let record = crate::build_room_for_did(&format!("did:plc:lamps{n}"));
        let mut in_world = 0;
        for (name, generator) in &record.generators {
            let count = lights(generator);
            in_world += count;
            if let Some(slug) = name.strip_prefix("settlement_prop_")
                && POSTS.contains(&slug)
            {
                // One light, unless a fought-over world's ruin snuffed
                // its glass (`pds::ruin`), which takes its light too.
                posts += 1;
                dark += usize::from(count == 0);
                assert!(count <= 1, "world {n}: {count} lights on a {slug}");
            }
        }
        total += in_world;
        lit += usize::from(in_world > 0);
    }
    assert!(posts > 0, "no lamp posts");
    assert!(dark * 4 <= posts, "{dark} of {posts} lamp posts dark");
    // A world whose gate, monument and settlement are all of a kit that
    // glows without a lamp (an alien one, say) stands unlit.
    assert!(
        lit * 4 >= worlds * 3 && total > lit,
        "only {lit} of {worlds} worlds lit, by {total} lights"
    );
}

/// #1779: a world seeded on its own ground carries the streets of its place
/// (#2117) - one of them past its visitor's feet, or a few steps off - and a
/// square of Berlin, which has its own, none.
#[test]
fn a_seeded_world_carries_its_streets_and_berlin_none() {
    let (mut own, mut berlin) = (0, 0);
    for n in 0..40 {
        let record = crate::build_room_for_did(&format!("did:plc:paths{n}"));
        let terrain = crate::pds::find_terrain_config(&record).expect("a terrain");
        if record.geo_source.is_some() {
            assert!(terrain.paths.is_empty(), "a Berlin square carries paths");
            berlin += 1;
            continue;
        }
        let landing = record.default_landing.expect("a landing").pos.0;
        let wide = terrain.paths.tracks.iter().map(|track| &track.line);
        let nearest = (terrain.paths.lines.iter().chain(wide))
            .flat_map(|line| line.windows(2))
            .map(|pair| crate::room::paths::off_segment(landing, pair[0].0, pair[1].0))
            .fold(f32::INFINITY, f32::min);
        assert!(nearest < 14.0, "{n}: the nearest street is {nearest} m off");
        own += 1;
    }
    assert!(own > 20 && berlin > 0, "{own} own, {berlin} Berlin");
}

/// #1779: no path runs over a seeded structure's ground - a building's,
/// a prop's, the gate's or the monument's - in 200 worlds, but for the way
/// that begins at the door of a house one walks into (#2174).
#[test]
fn no_path_runs_over_a_seeded_structure() {
    let mut checked = 0;
    for n in 0..200 {
        let did = format!("did:plc:pathfleet{n}");
        let record = crate::build_room_for_did(&did);
        let recipe = Recipe::for_seed(crate::seeded::fnv1a_64(&did));
        let terrain = crate::pds::find_terrain_config(&record).expect("a terrain");
        for placement in &record.placements {
            let Placement::Absolute {
                generator_ref,
                transform,
                snap_to_terrain: true,
                avoid_water: true,
                avoid_water_clearance,
                ..
            } = placement
            else {
                continue;
            };
            let at = [transform.translation.0[0], transform.translation.0[2]];
            let radius = avoid_water_clearance.0 * transform.scale.0[0];
            let opens = || {
                let made = serde_json::to_string(&record.generators[generator_ref]);
                made.expect("a generator").contains(".opens")
            };
            let others = terrain.paths.lines.iter().filter(|line| {
                crate::room::paths::distance2(line[0].0, at) > radius * radius || !opens()
            });
            for pair in others.flat_map(|line| line.windows(2)) {
                let off = crate::room::paths::off_segment(at, pair[0].0, pair[1].0);
                assert!(
                    off >= radius - 1e-3,
                    "{:?} of {:?}: a path runs {off} m from {generator_ref}, {radius} m round",
                    recipe.place,
                    recipe.theme
                );
            }
            checked += 1;
        }
    }
    assert!(checked > 1000, "only {checked} structures");
}

/// #1782: a world seeded on its own ground has a jetty where water lies
/// near its arrival; nothing for what drives or flies (#2117), and a Berlin
/// square none.
#[test]
fn a_seeded_world_has_a_place_for_its_crafts() {
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    let (mut own, mut berlin) = (0, 0);
    for n in 0..60 {
        let record = crate::build_room_for_did(&format!("did:plc:craftfleet{n}"));
        let mut crafts = std::collections::BTreeSet::new();
        for placement in &record.placements {
            if let Placement::Absolute {
                generator_ref,
                avoid_water,
                snap_to_terrain,
                ..
            } = placement
                && generator_ref.starts_with("craft_")
            {
                let jetty = generator_ref == "craft_jetty";
                assert!(
                    !avoid_water && *snap_to_terrain != jetty,
                    "{n}: {generator_ref}"
                );
                if crafts.insert(generator_ref.clone()) {
                    *kinds.entry(generator_ref.clone()).or_default() += 1;
                }
            }
        }
        if record.geo_source.is_some() {
            assert!(crafts.is_empty(), "{n}: Berlin has no crafts' places");
            berlin += 1;
            continue;
        }
        own += 1;
    }
    assert!(berlin > 0 && own > 30, "{own} own, {berlin} Berlin");
    assert_eq!(
        kinds.keys().map(String::as_str).collect::<Vec<_>>(),
        ["craft_jetty"],
        "{kinds:?}"
    );
}

/// #1781: a world on its own ground has its signature feature - a giant
/// tree, a sea stack, a ruin or a stone ring, trees, stacks and built
/// ones across a fleet - standing clear of its settlement: the ground of
/// no building, prop, gate or monument within its reach, which its
/// placement carries; or a lake (#1793), the terrain's second water
/// layer, whose whole rectangle stands clear of them. A Berlin square
/// has none.
#[test]
fn a_seeded_world_has_a_signature_feature_clear_of_its_settlement() {
    use super::super::feature::{CLEARING, STACK_RADIUS};
    let (mut own, mut featured, mut berlin) = (0, 0, 0);
    let mut kinds = std::collections::BTreeSet::new();
    for n in 0..60 {
        let record = crate::build_room_for_did(&format!("did:plc:featurefleet{n}"));
        // Every seeded structure, `(spot, radius)`, the feature apart.
        let mut feature = None;
        let mut structures = Vec::new();
        for placement in &record.placements {
            let Placement::Absolute {
                generator_ref,
                transform,
                avoid_water_clearance,
                avoid_water,
                ..
            } = placement
            else {
                continue;
            };
            let at = [transform.translation.0[0], transform.translation.0[2]];
            if generator_ref == "signature_feature" {
                let (kind, reach) = match &record.generators[generator_ref].kind {
                    GeneratorKind::LSystem { .. } => ("tree", CLEARING),
                    GeneratorKind::Sphere { .. } => ("stack", STACK_RADIUS),
                    _ => ("built", avoid_water_clearance.0),
                };
                // A built one stands as a building does; a tree and a
                // stack avoid no water, and keep their reach all the same.
                assert_eq!(*avoid_water, kind == "built", "{n}: the {kind}'s water");
                assert_eq!(avoid_water_clearance.0, reach, "{n}: the {kind}'s ground");
                kinds.insert(kind);
                feature = Some((at, reach, kind));
            } else if *avoid_water {
                structures.push((at, avoid_water_clearance.0));
            }
        }
        // A lake: the terrain's second water layer, its rectangle the
        // terrain's reach scaled round its point.
        let lake = record.generators.get("base_terrain").and_then(|base| {
            let GeneratorKind::Terrain(terrain) = &base.kind else {
                return None;
            };
            let layer = base
                .children
                .iter()
                .filter(|child| matches!(child.kind, GeneratorKind::Water { .. }))
                .nth(1)?;
            let [x, _, z] = layer.transform.translation.0;
            let [sx, _, sz] = layer.transform.scale.0;
            Some(([x, z], [sx * terrain.reach(), sz * terrain.reach()]))
        });
        if record.geo_source.is_some() {
            assert_eq!(feature, None, "{n}: a Berlin square has no feature");
            assert_eq!(lake, None, "{n}: nor a lake");
            berlin += 1;
            continue;
        }
        own += 1;
        if let Some((at, half)) = lake {
            assert_eq!(feature, None, "{n}: a lake is its feature");
            featured += 1;
            kinds.insert("lake");
            for (spot, other) in structures {
                let (dx, dz) = (
                    ((spot[0] - at[0]).abs() - half[0]).max(0.0),
                    ((spot[1] - at[1]).abs() - half[1]).max(0.0),
                );
                let apart = dx.hypot(dz);
                assert!(
                    apart >= other - 1e-3,
                    "{n}: the lake round {at:?} stands {apart} m from a structure at {spot:?}"
                );
            }
            continue;
        }
        let Some((at, reach, kind)) = feature else {
            continue;
        };
        featured += 1;
        for (spot, other) in structures {
            let apart = (at[0] - spot[0]).hypot(at[1] - spot[1]);
            assert!(
                apart >= reach + other - 1e-3,
                "{n}: the {kind} at {at:?} stands {apart} m from a structure at {spot:?}"
            );
        }
    }
    assert!(
        berlin > 0 && featured * 10 >= own * 9,
        "{featured} of {own} worlds have a feature, {berlin} Berlin"
    );
    for kind in ["tree", "stack", "built"] {
        assert!(kinds.contains(kind), "no {kind} in {kinds:?}");
    }
}

/// The first place where two records differ, with what stands there in each.
fn first_apart(a: &serde_json::Value, b: &serde_json::Value) -> Option<String> {
    use serde_json::Value;
    let within = |key: &str, a: Option<&Value>, b: Option<&Value>| match (a, b) {
        (Some(a), Some(b)) => first_apart(a, b).map(|rest| format!("{key}.{rest}")),
        _ => Some(format!("{key}: {a:?} and {b:?}")),
    };
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            let keys = a.keys().chain(b.keys().filter(|key| !a.contains_key(*key)));
            keys.into_iter().find_map(|key| {
                (a.get(key) != b.get(key)).then(|| within(key, a.get(key), b.get(key)))?
            })
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => (a.iter().zip(b))
            .enumerate()
            .find_map(|(i, (a, b))| (a != b).then(|| within(&i.to_string(), Some(a), Some(b)))?),
        _ => (a != b).then(|| format!(": {a} and {b}")),
    }
}

/// #1789: a seeded world - on its own ground or on a square of Berlin -
/// is derived in the sanitiser's canonical form: saved and read back, as
/// every peer and the agent's `write_room` hold it, it is the same world
/// on the wire, so writing it back unchanged reports no change.
#[test]
fn every_seeded_world_is_its_own_saved_self() {
    let (mut berlin, mut own) = (0, 0);
    for n in 0..200 {
        let did = format!("did:plc:settlefleet{n}");
        let record = crate::build_room_for_did(&did);
        let wire = serde_json::to_value(&record).expect("serialises");
        let mut settled: RoomRecord = serde_json::from_value(wire.clone()).expect("reads back");
        settled.sanitize();
        let settled = serde_json::to_value(&settled).expect("serialises");
        assert_eq!(
            first_apart(&settled, &wire),
            None,
            "{did}, saved and as drawn"
        );
        if record.geo_source.is_some() {
            berlin += 1;
        } else {
            own += 1;
        }
    }
    assert!(berlin > 20 && own > 100, "{berlin} Berlin, {own} own");
}

/// #1454: an item is scaled by its root prim, about the ground point the
/// placement stands it on - the root's own lift scales with it, so a root
/// above its foot keeps the foot on the ground. At 1.0 nothing moves, and
/// an identity transform stays elided on the wire.
#[test]
fn a_member_is_scaled_by_its_root_about_the_ground() {
    let root = || -> Generator {
        serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.cuboid", "size": [20000, 20000, 20000], "solid": true,
            "transform": {"translation": [5000, 10000, -2000], "scale": [10000, 20000, 10000]}
        }))
        .expect("a cuboid")
    };
    let mut g = root();
    scale_about_ground(&mut g, 1.3);
    assert_eq!(g.transform.scale.0, [1.3, 2.6, 1.3]);
    let t = g.transform.translation.0;
    for (got, want) in t.iter().zip([0.65, 1.3, -0.26]) {
        assert!(
            (got - want).abs() < 1e-5,
            "the lift scales with the root: {t:?}"
        );
    }
    let mut plain: Generator = serde_json::from_value(serde_json::json!({
        "$type": "network.symbios.gen.cuboid", "size": [20000, 20000, 20000], "solid": true
    }))
    .expect("a cuboid");
    scale_about_ground(&mut plain, 1.0);
    assert!(
        plain.transform.is_identity(),
        "1.0 leaves the tree as it was"
    );
}

/// #1454: a settlement member is drawn at its scale by its generator and
/// placed at unit scale (the world compile leaves a placement's scale
/// unapplied, so the seeder's scale used to be dead data), its footprint
/// the one it is drawn at.
#[test]
fn a_scaled_member_is_drawn_by_its_generator_and_placed_at_unit_scale() {
    use crate::SettlementMember;
    use crate::catalogue::StructureRole;
    use crate::seeded::ThemeArchetype;
    let entry =
        crate::catalogue::entries_for(ThemeArchetype::AncientClassical, StructureRole::Landmark)
            .next()
            .expect("a landmark entry");
    let clearance = entry.footprint().clearance;
    let member = |scale: f32| SettlementMember {
        slug: entry.slug(),
        offset: [40.0, -25.0],
        yaw_rad: 0.4,
        scale,
        grammar_seed: 7,
        clearance: clearance * scale,
    };
    let wire = |m: &SettlementMember| {
        let tree =
            build_member_generator(m, "did:test:1454", (0.5, 0.0), 0.5).expect("its generator");
        let placement = place::member_placement("landmark".into(), m, tree.draws_a_grammar());
        (tree, placement)
    };
    let (plain, _) = wire(&member(1.0));
    let (drawn, placement) = wire(&member(1.3));
    for i in 0..3 {
        assert!((drawn.transform.scale.0[i] - plain.transform.scale.0[i] * 1.3).abs() < 1e-5);
        assert!(
            (drawn.transform.translation.0[i] - plain.transform.translation.0[i] * 1.3).abs()
                < 1e-5
        );
    }
    assert_eq!(
        drawn.children, plain.children,
        "only the root carries the scale"
    );
    let Placement::Absolute {
        transform,
        avoid_water_clearance,
        ..
    } = placement
    else {
        panic!("a member is placed absolutely");
    };
    assert_eq!(
        transform.scale.0, [1.0; 3],
        "the placement is not what scales it"
    );
    assert!(
        (avoid_water_clearance.0 - clearance * 1.3).abs() < 1e-4,
        "the footprint it is drawn at"
    );
}

/// #1784: a square of Berlin keeps the splat bands it was seeded with
/// before the plateau retune - its ground is painted from its land use,
/// and its record's bytes are pinned.
#[test]
fn a_berlin_square_keeps_its_bands() {
    use crate::TerrainShape;
    use crate::seeded::{RegionSource, SceneCharacter, SourceKind};
    let rules_of = |record: &RoomRecord| {
        crate::pds::find_terrain_config(record)
            .expect("a seeded terrain")
            .material
            .rules
    };
    let on_wire = |rules: &[crate::room::terrain::SplatRule; 4]| {
        rules.map(|r| {
            [
                r.height_min,
                r.height_max,
                r.slope_min,
                r.slope_max,
                r.sharpness,
            ]
            .map(|v| Fp(v).on_wire().0)
        })
    };
    let read = |rules: [crate::pds::terrain::SovereignSplatRule; 4]| {
        rules.map(|r| {
            [
                r.height_min,
                r.height_max,
                r.slope_min,
                r.slope_max,
                r.sharpness,
            ]
            .map(|v| v.0)
        })
    };
    let berlin = (1u64..40)
        .find(|&seed| RegionSource::for_seed(seed).kind == SourceKind::Berlin)
        .expect("a Berlin seed");
    let square = build_room(berlin, "did:plc:bands");
    let shape = TerrainShape::from_scene(&SceneCharacter::even(berlin), berlin);
    assert_eq!(read(rules_of(&square)), on_wire(&shape.square_splat_rules));
}

/// #1463 across seeded worlds: every settlement member, the gate, the
/// monument and the banner are placed at unit scale, and no two of their
/// footprints - each at the size it is drawn - overlap. Drawing members
/// at their scale with the old, unscaled spacing overlapped 161 pairs in 300
/// worlds, a landmark up to 17 m over its own gate.
#[test]
fn seeded_settlements_stand_clear_at_the_size_they_are_drawn() {
    let mut pairs = 0;
    for seed in 0..60u64 {
        let record = build_room(seed, &format!("did:seed:{seed}"));
        let members: Vec<(&str, f32, f32, f32)> = record
            .placements
            .iter()
            .filter_map(|p| match p {
                Placement::Absolute {
                    generator_ref,
                    transform,
                    avoid_water_clearance,
                    ..
                } if generator_ref.starts_with("landmark")
                    || generator_ref.starts_with("settlement_")
                    || generator_ref == "social_gateway"
                    || generator_ref == "owner_monument"
                    || generator_ref == "world_banner" =>
                {
                    assert_eq!(transform.scale.0, [1.0; 3], "seed {seed}: {generator_ref}");
                    let prop = generator_ref.starts_with("settlement_prop_");
                    (!prop).then_some((
                        generator_ref.as_str(),
                        transform.translation.0[0],
                        transform.translation.0[2],
                        avoid_water_clearance.0,
                    ))
                }
                _ => None,
            })
            .collect();
        for (i, a) in members.iter().enumerate() {
            for b in &members[i + 1..] {
                pairs += 1;
                let d = (a.1 - b.1).hypot(a.2 - b.2);
                assert!(
                    d >= a.3 + b.3 - 1e-3,
                    "seed {seed}: {} and {} stand {d} m apart, inside {} + {}",
                    a.0,
                    b.0,
                    a.3,
                    b.3
                );
            }
        }
    }
    assert!(pairs > 100, "too few pairs to say anything: {pairs}");
}

/// A swapped signature layer must carry the room's own colours.
///
/// Replacing a layer discards whatever `apply_palette_to_material` wrote,
/// and its Ground/Rock-shaped guards cannot reach a Sand or Ice layer
/// afterwards - so before this was wired through, every arid room shared
/// one sand and every glacier one ice, however different their palettes.
#[test]
fn signature_surfaces_take_the_room_palette() {
    use crate::RoomPalette;
    use crate::pds::texture::SovereignTextureConfig as T;
    use crate::seeded::{BiomeArchetype, SceneCharacter};

    let fresh = crate::pds::terrain::SovereignMaterialConfig::default;
    let palette_for = |seed: u64| RoomPalette::from_scene(&SceneCharacter::for_seed(seed), seed);

    // Sand takes the room's dirt pair.
    let palette = palette_for(9);
    let mut m = fresh();
    apply_biome_signature_surface(BiomeArchetype::Arid, 9, &palette, &mut m);
    match &m.layers[0] {
        T::Sand(sand) => {
            assert_eq!(sand.color_crest.0, palette.dirt_dry, "sand crest");
            assert_eq!(sand.color_trough.0, palette.dirt_moist, "sand trough");
        }
        other => panic!("arid → sand, got {other:?}"),
    }

    // Glacier ice takes the room's water colours.
    let mut m = fresh();
    apply_biome_signature_surface(BiomeArchetype::Glacial, 9, &palette, &mut m);
    match &m.layers[0] {
        T::Ice(ice) => {
            assert_eq!(ice.color_ice.0[0], palette.water_shallow[0], "ice tint");
            assert_eq!(ice.color_crack.0[0], palette.water_deep[0], "crack tint");
        }
        other => panic!("glacial → ice, got {other:?}"),
    }

    // Two rooms with genuinely different palettes must not bake the same
    // sand - the whole point of routing the palette through.
    let (a, b) = (palette_for(9), palette_for(4242));
    if a.dirt_dry != b.dirt_dry {
        let mut ma = fresh();
        let mut mb = fresh();
        apply_biome_signature_surface(BiomeArchetype::Arid, 9, &a, &mut ma);
        apply_biome_signature_surface(BiomeArchetype::Arid, 9, &b, &mut mb);
        assert_ne!(
            ma.layers[0], mb.layers[0],
            "different palettes produced identical sand"
        );
    }

    // Lava keeps its glow: fire is not terrain, and tinting it with a
    // room palette would drain the heat out of it.
    let mut m = fresh();
    apply_biome_signature_surface(BiomeArchetype::Volcanic, 9, &palette, &mut m);
    match &m.layers[0] {
        T::Lava(lava) => {
            assert_eq!(lava.color_crust.0, palette.rock_gap, "crust from rock");
            let default_glow = crate::pds::texture::SovereignLavaConfig::default().color_glow;
            assert_eq!(lava.color_glow.0, default_glow.0, "glow must stay molten");
        }
        other => panic!("volcanic → lava, got {other:?}"),
    }
}

/// The full splat stack every biome ends up with, layer by layer.
///
/// Stated as a table rather than a handful of spot checks: the biome map
/// is the one place where a change silently repaints entire regions, so
/// every future edit should have to say out loud which layer it moved.
/// Layers are R=low/flat, G=dirt band, B=rock, A=high.
#[test]
fn biome_signature_surface_swaps_expected_layer() {
    use crate::RoomPalette;
    use crate::seeded::{BiomeArchetype as B, SceneCharacter};

    let palette = RoomPalette::from_scene(&SceneCharacter::for_seed(9), 9);

    // (biome, [layer0, layer1, layer2, layer3])
    let expected: [(B, [&str; 4]); 14] = [
        // Drylands: drifted sand, except the eroded badlands.
        (B::Arid, ["Sand", "Ground", "Rock", "Ground"]),
        (B::Coastal, ["Sand", "Ground", "Rock", "Ground"]),
        (B::Savanna, ["Sand", "Ground", "Rock", "Ground"]),
        (B::Badlands, ["Cracked Earth", "Gravel", "Rock", "Ground"]),
        (B::Volcanic, ["Lava", "Ground", "Rock", "Ground"]),
        // Cold: lichen-crusted rock above the treeline, scree on the
        // alpine flats, needle litter in the boreal forest.
        (B::Tundra, ["Ground", "Gravel", "Lichen", "Snow"]),
        (B::Alpine, ["Gravel", "Ground", "Lichen", "Snow"]),
        (B::Boreal, ["Forest Floor", "Ground", "Rock", "Snow"]),
        (B::Glacial, ["Ice", "Ground", "Rock", "Snow"]),
        // Verdant: litter under a canopy, moss on sodden ground, and
        // plain grass where grass is the right answer.
        (
            B::TemperateForest,
            ["Forest Floor", "Ground", "Rock", "Ground"],
        ),
        (B::Jungle, ["Forest Floor", "Ground", "Rock", "Ground"]),
        (B::Wetland, ["Moss", "Ground", "Rock", "Ground"]),
        (B::Lush, ["Ground", "Ground", "Rock", "Ground"]),
        (B::Meadow, ["Ground", "Ground", "Rock", "Ground"]),
    ];

    for (biome, layers) in expected {
        let mut m = crate::pds::terrain::SovereignMaterialConfig::default();
        apply_biome_signature_surface(biome, 9, &palette, &mut m);
        for (i, want) in layers.iter().enumerate() {
            assert_eq!(
                &m.layers[i].label(),
                want,
                "{biome:?} layer{i}: expected {want}, got {}",
                m.layers[i].label()
            );
        }
    }
}

/// A fallen leaf is no longer than a foot (#2143): with the generator's own
/// count of them to a tile of eleven metres they were as long as a person.
#[test]
fn fallen_leaves_are_smaller_than_a_shoe() {
    use crate::RoomPalette;
    use crate::pds::texture::SovereignTextureConfig as T;
    use crate::seeded::{BiomeArchetype as B, SceneCharacter};

    let palette = RoomPalette::from_scene(&SceneCharacter::for_seed(9), 9);
    for biome in [B::Boreal, B::TemperateForest, B::Jungle] {
        let mut ground = crate::pds::terrain::SovereignTerrainConfig::default();
        apply_biome_signature_surface(biome, 9, &palette, &mut ground.material);
        let across = ground.grid_size as f32 * ground.cell_scale.0;
        let m = &ground.material;
        let T::ForestFloor(litter) = &m.layers[0] else {
            panic!("{biome:?} has no litter")
        };
        let tile = f64::from(across / m.tile_scale.0 / m.layer_repeats[0].0);
        // The generator's largest leaf is a quarter longer than most.
        let longest = tile / litter.litter_scale.0 * litter.leaf_length.0 * 1.25;
        assert!(
            (0.1..0.36).contains(&longest),
            "{biome:?}: a leaf {longest:.2} m long"
        );
    }
}

/// Every biome that is not grassland should have *something* of its own
/// on the splat stack - the gap this map exists to close.
#[test]
fn only_grassland_biomes_keep_the_plain_ground_stack() {
    use crate::RoomPalette;
    use crate::seeded::{BiomeArchetype as B, SceneCharacter};

    let palette = RoomPalette::from_scene(&SceneCharacter::for_seed(9), 9);
    let plain = crate::pds::terrain::SovereignMaterialConfig::default();

    for biome in [
        B::Arid,
        B::Coastal,
        B::Savanna,
        B::Badlands,
        B::Volcanic,
        B::Tundra,
        B::Alpine,
        B::Boreal,
        B::Glacial,
        B::TemperateForest,
        B::Jungle,
        B::Wetland,
    ] {
        let mut m = crate::pds::terrain::SovereignMaterialConfig::default();
        apply_biome_signature_surface(biome, 9, &palette, &mut m);
        assert_ne!(
            m.layers, plain.layers,
            "{biome:?} still renders as the untouched ground stack"
        );
    }

    // Grassland keeps grass on purpose.
    for biome in [B::Lush, B::Meadow] {
        let mut m = crate::pds::terrain::SovereignMaterialConfig::default();
        apply_biome_signature_surface(biome, 9, &palette, &mut m);
        assert_eq!(
            m.layers, plain.layers,
            "{biome:?} should keep the grassy stack"
        );
    }
}

#[test]
fn default_room_carries_a_themed_settlement() {
    let mut procedural = 0;
    for s in 0u64..16 {
        let did = format!("did:test:{s}");
        let record = crate::build_room_for_did(&did);
        // A Berlin square is its own settlement (#1589): see
        // `a_berlin_room_is_its_own_settlement`.
        if record.geo_source.is_some() {
            continue;
        }
        procedural += 1;

        // Every room carries exactly one landmark, and it's a
        // building - never Terrain/Water (those are positionally
        // invalid outside the base_terrain tree).
        let landmark = record
            .generators
            .get("landmark")
            .expect("every seeded room must carry a landmark generator");
        assert!(!matches!(
            landmark.kind,
            GeneratorKind::Terrain(_) | GeneratorKind::Water { .. }
        ));

        // Every building and every thing of its place stands on the ground
        // by a placement of its own.
        for (name, generator) in &record.generators {
            let is_member = name == "landmark"
                || name.starts_with("settlement_secondary_")
                || name.starts_with("settlement_prop_");
            if !is_member {
                continue;
            }
            assert!(
                !matches!(
                    generator.kind,
                    GeneratorKind::Terrain(_) | GeneratorKind::Water { .. }
                ),
                "settlement member {name} must be a building"
            );
            // By a placement of its own, or as one of a set of its kind.
            let snap = record
                .placements
                .iter()
                .find(|p| p.generator_ref() == Some(name))
                .map(|p| match p {
                    Placement::Absolute {
                        snap_to_terrain, ..
                    }
                    | Placement::Instances {
                        snap_to_terrain, ..
                    } => *snap_to_terrain,
                    _ => false,
                })
                .unwrap_or_else(|| panic!("{name} stands nowhere"));
            assert!(snap, "{name} must snap to terrain");
        }
    }
    assert!(procedural >= 8, "{procedural} procedural rooms of 16");
}

/// #1589: a seed drawing Berlin builds a room on its square with no
/// seeded settlement - Berlin's buildings are its settlement - but its
/// gateway, its owner's monument and its banner near the square's middle,
/// to either side of a landing that looks out between them at the city
/// (#2123), and its stands of trees, rocks and ground cover to keep to
/// Berlin's parks and woods.
#[test]
fn a_berlin_room_is_its_own_settlement() {
    use crate::seeded::RegionSource;
    let did = (0u64..64)
        .map(|s| format!("did:test:{s}"))
        .find(|did| {
            RegionSource::for_seed(crate::seeded::fnv1a_64(did)).kind
                == crate::seeded::SourceKind::Berlin
        })
        .expect("a quarter of DIDs draw Berlin");
    let seed = crate::seeded::fnv1a_64(&did);
    let record = crate::build_room_for_did(&did);
    let square = RegionSource::for_seed(seed).square();
    assert_eq!(
        record.geo_source,
        Some(crate::pds::GeoSource::berlin(square))
    );
    assert!(
        record
            .generators
            .keys()
            .all(|name| !name.starts_with("landmark") && !name.starts_with("settlement_")),
        "{:?}",
        record.generators.keys().collect::<Vec<_>>()
    );
    let absolute = |name: &str| {
        record.placements.iter().find_map(|p| match p {
            Placement::Absolute {
                generator_ref,
                transform,
                avoid_water,
                ..
            } if generator_ref == name => Some((transform.translation.0, *avoid_water)),
            _ => None,
        })
    };
    let landing = record.default_landing.expect("a landing");
    let [lx, lz] = landing.pos.0;
    let back = lx.hypot(lz);
    assert!((6.0..12.0).contains(&back), "{back} m before the middle");
    let pitch = landing.pitch_deg.expect("it says how far down it looks").0;
    assert!(
        (3.0..12.0).contains(&pitch),
        "{pitch} degrees down: no city"
    );
    // Each beside the view and in the first frame, the gate across from the
    // two others, none in another.
    let facing =
        bevy::math::Quat::from_rotation_y(landing.yaw_deg.0.to_radians()) * bevy::math::Vec3::NEG_Z;
    let across = -(lx * facing.x + lz * facing.z) / back;
    assert!(across > 0.99, "looking across the middle, {across}");
    let stands = ["social_gateway", "owner_monument", "world_banner"].map(|name| {
        let (at, dry) = absolute(name).expect(name);
        assert!(dry, "{name} walks off Berlin's water");
        let (x, z) = (at[0] - lx, at[2] - lz);
        let ahead = x * facing.x + z * facing.z;
        let aside = z * facing.x - x * facing.z;
        assert!(ahead > 2.0 && aside.abs() > 3.5, "{name}: {ahead}, {aside}");
        assert!(ahead.hypot(aside) < 25.0, "{name}: {ahead}, {aside}");
        (ahead, aside)
    });
    let [gate, monument, banner] = stands;
    assert!(gate.1 * monument.1 < 0.0 && gate.1 * banner.1 < 0.0);
    let apart = (monument.0 - banner.0).hypot(monument.1 - banner.1);
    assert!(apart > 3.0, "the banner {apart} m from the monument");
    // The natural dressing stays, to keep to Berlin's natural ground.
    assert!(
        record
            .generators
            .keys()
            .any(|name| name.starts_with("tree_scatter_"))
    );
    assert!(record.generators.contains_key("base_terrain"));

    // The same seed on its own terrain, or on another square.
    let procedural = build_room_with_source(seed, &did, None);
    assert_eq!(procedural.geo_source, None);
    assert!(procedural.generators.contains_key("landmark"));
    let elsewhere = geodata::GeoSquare {
        min_e: 391_000,
        min_n: 5_819_500,
        size_m: 1_000,
    };
    let moved = build_room_with_source(seed, &did, Some(elsewhere));
    assert_eq!(
        moved.geo_source,
        Some(crate::pds::GeoSource::berlin(elsewhere))
    );
    assert_eq!(moved.default_landing, record.default_landing);
}

/// #2148: a square of Berlin stands at an hour of its own and under its
/// climate's weather, as a world on its own ground does, and by day its sun
/// is as high as the houses round it ask for: over a dense quarter never a
/// low one, which leaves the streets in the roofs' shade, and past the
/// city's edge the golden hour as well.
#[test]
fn a_berlin_square_is_lit_over_its_roofs() {
    use crate::room::hour::Mood;
    use crate::seeded::{RegionSource, SourceKind};
    let (mut dense, mut low, mut dark, mut squares) = (0, 0, 0, 0);
    for seed in 0u64..400 {
        let source = RegionSource::for_seed(seed);
        if source.kind != SourceKind::Berlin {
            continue;
        }
        squares += 1;
        let record = build_room(seed, "did:plc:roofs");
        let mood = Mood::of(&record.environment).expect("an hour that stands");
        assert!(record.environment.weather.is_some(), "{seed}: no weather");
        let (e, n) = source.square().centre();
        let built = geodata::berlin::Built::berlin().share(e as i32, n as i32, 250);
        if mood.is_dark() {
            dark += 1;
        } else if built >= 40 {
            dense += 1;
            assert_eq!(mood, Mood::Day, "{seed}: {built} hundredths built on");
        } else if mood != Mood::Day {
            low += 1;
        }
    }
    assert!(
        squares > 60 && dense > 3 && low > 5 && (1..squares / 2).contains(&dark),
        "{squares} squares: {dense} dense by day, {low} low suns, {dark} dark"
    );
}

/// #1514: a seeded settlement's grammar buildings draw with their own
/// members' seeds. Every grammar entry of the catalogue roots on a
/// footing box with its Shape node beneath it, and the member's seed was
/// stamped on the root, where no grammar read it: every building of an
/// entry drew the same derivation. Now a member whose tree draws a
/// grammar carries its seed on its placement, a member that draws none
/// carries no seed (its placement keeps the bytes it had), and the
/// buildings of one grammar derive differently.
#[test]
fn seeded_settlement_grammar_buildings_vary() {
    use std::collections::{BTreeMap, BTreeSet};
    fn shape_nodes<'g>(node: &'g Generator, out: &mut Vec<&'g Generator>) {
        if node.kind.shape_def().is_some() {
            out.push(node);
        }
        for child in &node.children {
            shape_nodes(child, out);
        }
    }
    // Per grammar (its text, root rule and footprint), the distinct
    // derivations the corpus's buildings draw of it.
    let mut drawn: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let (mut seeded, mut unseeded) = (0, 0);
    for s in 0u64..192 {
        let record = crate::build_room_for_did(&format!("did:test:{s}"));
        for placement in &record.placements {
            let Placement::Absolute { generator_ref, .. } = placement else {
                continue;
            };
            if !(generator_ref.starts_with("landmark") || generator_ref.starts_with("settlement_"))
            {
                continue;
            }
            let tree = &record.generators[generator_ref];
            let Some(seed) = placement.shape_seed() else {
                assert!(
                    !tree.draws_a_grammar(),
                    "did:test:{s}: {generator_ref} draws a grammar with no seed of its own"
                );
                unseeded += 1;
                continue;
            };
            assert!(
                tree.draws_a_grammar(),
                "did:test:{s}: {generator_ref} carries a seed it draws nothing with"
            );
            seeded += 1;
            let as_placed = tree.with_shape_seed(seed);
            let mut nodes = Vec::new();
            shape_nodes(&as_placed, &mut nodes);
            for node in nodes {
                let def = node.kind.shape_def().expect("a Shape node");
                let GeneratorKind::Shape {
                    grammar_source,
                    root_rule,
                    footprint,
                    ..
                } = &node.kind
                else {
                    unreachable!("shape_def answers only for a Shape node");
                };
                let model = def
                    .derive()
                    .unwrap_or_else(|_| panic!("{generator_ref}'s grammar derives"));
                let layout: Vec<_> = model
                    .terminals
                    .iter()
                    .map(|t| (&t.mesh_id, t.scope.position, t.scope.size))
                    .collect();
                drawn
                    .entry(format!("{root_rule} {:?}\n{grammar_source}", footprint.0))
                    .or_default()
                    .insert(format!("{layout:?}"));
            }
        }
    }
    assert!(
        seeded >= 12 && unseeded >= 100,
        "the corpus holds grammar buildings and others: {seeded} seeded, {unseeded} not"
    );
    let varied = drawn.values().filter(|layouts| layouts.len() > 1).count();
    // 192 rooms hold 21 grammar buildings of 7 grammars, 4 of which
    // draw more than one derivation; each drew one before.
    assert!(
        varied >= 3,
        "the buildings of one grammar derive differently: {varied} of {} grammars vary",
        drawn.len()
    );
}

#[test]
fn settlement_props_dedupe_to_one_generator_per_slug() {
    // Props are sampled with replacement (within and across clusters,
    // #905), so some room's record must carry more prop placements
    // than prop generators - the dedup actually collapsing copies.
    // Structural invariants are asserted for every room checked along
    // the way; the search stops at the first room that repeats.
    let mut collapsed = None;
    for s in 0u64..64 {
        let did = format!("did:test:{s}");
        let record = crate::build_room_for_did(&did);
        let prop_placements = record
            .placements
            .iter()
            .filter(|p| {
                matches!(p, Placement::Absolute { generator_ref, .. }
                    if generator_ref.starts_with("settlement_prop_"))
            })
            .count();
        let prop_gens = record
            .generators
            .keys()
            .filter(|k| k.starts_with("settlement_prop_"))
            .count();
        assert!(
            prop_gens <= prop_placements,
            "{did}: more prop generators than placements"
        );
        // Every prop placement resolves to its shared generator.
        for p in &record.placements {
            if let Placement::Absolute { generator_ref, .. } = p
                && generator_ref.starts_with("settlement_prop_")
            {
                assert!(
                    record.generators.contains_key(generator_ref),
                    "prop placement references missing generator {generator_ref}"
                );
            }
        }
        if prop_gens < prop_placements {
            collapsed = Some((did, prop_gens, prop_placements));
            break;
        }
    }
    let (did, gens, placements) = collapsed.expect("no seed in 0..64 repeated a settlement prop");
    assert!(
        gens < placements,
        "{did}: dedup must collapse repeated props ({gens} gens for {placements} placements)"
    );
}

#[test]
fn seeded_natural_scatters_opt_into_urban_avoidance() {
    // Pick a seed that actually grows tree/boulder scatters, then assert
    // every natural scatter opts into avoid_urban so wild scatter stays out
    // of the built-up road district (a no-op in rooms without roads).
    let record = (0u64..64)
        .map(|s| crate::build_room_for_did(&format!("did:test:{s}")))
        .find(|r| {
            r.placements.iter().any(|p| {
                matches!(p, Placement::Scatter { generator_ref, .. }
                    if generator_ref.starts_with("tree_scatter_") || generator_ref == "boulder")
            })
        })
        .expect("a seed with natural scatters");

    let mut natural = 0;
    for p in &record.placements {
        if let Placement::Scatter {
            generator_ref,
            avoid_urban,
            ..
        } = p
            && (generator_ref.starts_with("tree_scatter_") || generator_ref == "boulder")
        {
            natural += 1;
            assert!(
                *avoid_urban,
                "natural scatter {generator_ref} must avoid_urban"
            );
        }
    }
    assert!(natural > 0);

    // The new field survives a serde round-trip (serde default keeps older
    // records valid; a true value must persist).
    let json = serde_json::to_string(&record).expect("serialize");
    let back: RoomRecord = serde_json::from_str(&json).expect("deserialize");
    assert!(
        !crate::pds::records_differ(&record, &back),
        "avoid_urban must round-trip"
    );
}

/// The DID path must equal the seed path fed the hashed DID - the
/// contract that keeps `build_room_for_did` untouched while the manual
/// re-roll uses `build_room`. Compared through the same serde
/// equality the editor's dirty check uses.
#[test]
fn a_did_builds_the_world_of_its_hash() {
    for s in 0u64..16 {
        let did = format!("did:test:{s}");
        let from_did = crate::build_room_for_did(&did);
        let from_seed = crate::build_room(crate::seeded::fnv1a_64(&did), &did);
        assert!(
            !crate::pds::records_differ(&from_did, &from_seed),
            "build_room_for_did diverged from build_room(fnv1a_64(did)) for {did}"
        );
    }
}

#[test]
fn a_seeded_world_is_deterministic() {
    let a = crate::build_room(0xABCD_1234, "did:test:reroll");
    let b = crate::build_room(0xABCD_1234, "did:test:reroll");
    assert!(!crate::pds::records_differ(&a, &b));
}

/// #1704: a seeded world is the record every peer reads back once it is
/// saved - every float on the wire's 1/10 000 grid - so saving it moves
/// nothing anyone draws. Its ground had moved: world 34's terrain read
/// back differed by up to 9 cm in height, and its shoreline and the
/// trees, flowers and tufts standing on it moved with that. Compared to
/// the last bit, over procedural worlds and Berlin squares alike, since
/// `records_differ` compares the written form, which cannot see a value
/// between two steps of the grid.
#[test]
fn a_seeded_world_is_the_record_its_peers_read_back() {
    let number = |line: &str| line.trim().trim_end_matches(',').parse::<f32>().ok();
    // Two Debug forms of one part of a world, which holds no map, so
    // each is in order and prints every float to its last bit: equal,
    // but for a value of 512 or more, which may still move one step of
    // the grid on a second write (#1705) - a tenth of a millimetre of a
    // far position, a ten-thousandth of a hertz of the ambient track.
    let alike = |seed: u64, part: &str, ours: String, theirs: String| {
        assert_eq!(
            ours.lines().count(),
            theirs.lines().count(),
            "seed {seed}: {part}"
        );
        for (a, b) in ours.lines().zip(theirs.lines()).filter(|(a, b)| a != b) {
            let one_step_out = number(a)
                .zip(number(b))
                .is_some_and(|(x, y)| x.abs() >= 512.0 && (x - y).abs() < 1.5e-4);
            assert!(
                one_step_out,
                "seed {seed}: its {part} moved on the wire: {a} / {b}"
            );
        }
    };
    let mut berlin = 0;
    for seed in 1..=40u64 {
        let record = crate::build_room(seed, "did:test:wire");
        berlin += usize::from(record.geo_source.is_some());
        let saved: RoomRecord =
            serde_json::from_str(&serde_json::to_string(&record).expect("a seeded world writes"))
                .expect("and reads back");
        assert_eq!(record.generators, saved.generators, "seed {seed}");
        assert_eq!(record.traits, saved.traits, "seed {seed}");
        assert_eq!(record.default_landing, saved.default_landing, "seed {seed}");
        assert_eq!(record.geo_source, saved.geo_source, "seed {seed}");
        alike(
            seed,
            "placements",
            format!("{:#?}", record.placements),
            format!("{:#?}", saved.placements),
        );
        alike(
            seed,
            "environment",
            format!("{:#?}", record.environment),
            format!("{:#?}", saved.environment),
        );
    }
    assert!(berlin > 0, "the seeds cover a Berlin square");
}

/// #810 acceptance: the seeded tree scatters respect both entity
/// budgets. Seeds 4 / 11 / 46 are the field-census worst offenders -
/// pre-clamp they projected ~607k / ~978k / ~346k tree entities (the
/// 500k `MAX_ROOM_ENTITIES` fail-stop territory, a 1.4 fps slideshow on
/// wasm and the feeder for the #811 staging-pileup OOM). The estimate
/// here re-derives each placed tree exactly as the compile will, so this
/// guards the whole clamp chain, not just the arithmetic.
#[test]
fn seeded_vegetation_scatters_respect_entity_budgets() {
    use crate::pds::generator::Placement;
    // Seed 34 a farm's, with an orchard (#1791).
    for room_seed in [4u64, 11, 46, 34] {
        let record = crate::build_room(room_seed, "did:test:budget");
        let mut projected = 0u64;
        for placement in &record.placements {
            // A seeded orchard's trees are charged as a stand's (#1791):
            // one copy a cell.
            let (generator_ref, count) = match placement {
                Placement::Scatter {
                    generator_ref,
                    count,
                    ..
                } => (generator_ref, *count),
                Placement::Grid {
                    generator_ref,
                    counts,
                    ..
                } if generator_ref == crate::seeded::names::ORCHARD => {
                    (generator_ref, counts.iter().product())
                }
                _ => continue,
            };
            // Ground cover shares the ceiling with the trees (#911), so it
            // has to be counted here or the guard measures half the load.
            // Its props are primitive trees, so the node count is exact.
            if generator_ref.starts_with("ground_cover_") {
                let generator = record
                    .generators
                    .get(generator_ref)
                    .expect("scatter references a derived generator");
                projected += generator_entity_count(generator) * u64::from(count);
                continue;
            }
            if !generator_ref.starts_with("tree_scatter_")
                && generator_ref != crate::seeded::names::ORCHARD
            {
                continue;
            }
            let generator = record
                .generators
                .get(generator_ref)
                .expect("scatter references a derived generator");
            let GeneratorKind::LSystem {
                source_code,
                finalization_code,
                iterations,
                seed,
                angle,
                step,
                width,
                elasticity,
                tropism,
                ..
            } = &generator.kind
            else {
                // A stand of a species that is not a grammar (the
                // fern, #1711) costs its node count, as the build
                // charges it.
                projected += generator_entity_count(generator) * u64::from(count);
                continue;
            };
            let per_tree = crate::growing::lsystem_entity_estimate(
                source_code,
                finalization_code,
                *iterations,
                *seed,
                *angle,
                *step,
                *width,
                *elasticity,
                *tropism,
                generator_ref,
            )
            .expect("seeded species grammars are valid");
            assert!(
                per_tree <= TREE_ENTITY_BUDGET,
                "seed {room_seed}: {generator_ref} expands to {per_tree} entities/tree"
            );
            projected += per_tree * u64::from(count);
        }
        assert!(
            projected <= ROOM_VEGETATION_ENTITY_BUDGET,
            "seed {room_seed}: {projected} projected vegetation entities"
        );
    }
}

/// Every entry a world can place is built within what the sanitiser allows:
/// one past it is another thing once its world is saved, or read by a peer. A
/// house's seams were drawn twice as wide as anybody would see them.
#[test]
fn every_entry_is_its_own_saved_self() {
    let mut record = build_room(1, "did:plc:entries");
    let plain = record.generators["landmark"].clone();
    let mut wrong = Vec::new();
    for entry in crate::catalogue::entries() {
        let tree = crate::pds::read_back(&entry.build("did:plc:entries")).expect("serialises");
        record.generators.insert("landmark".into(), tree.clone());
        record.sanitize();
        let settled = record.generators.insert("landmark".into(), plain.clone());
        let [settled, tree] = [settled.expect("it stays"), tree]
            .map(|tree| serde_json::to_string(&tree).expect("serialises"));
        let apart = settled.bytes().zip(tree.bytes()).position(|(a, b)| a != b);
        if settled != tree {
            let at = apart.unwrap_or(0);
            let near = |s: &str| s[at.saturating_sub(160)..(at + 40).min(s.len())].to_string();
            wrong.push(format!(
                "{}: saved {}\n  built {}",
                entry.slug(),
                near(&settled),
                near(&tree)
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// #1792: every catalogue entry a world can place, built as the build
/// draws a settlement member - its socio finish at either end of
/// prosperity, its ruin at every escalation tier, a calm world's hearths
/// lit - publishes as a record inside the soft budget, with room for the
/// name and the type it is published under. Seven worlds in 443 published
/// a vertical farm's at 107 to 112 KB, which a test of one world a theme
/// could not see.
#[test]
fn every_entry_a_world_places_publishes_within_the_budget() {
    use crate::pds::record_size::{SOFT_RECORD_BUDGET_BYTES, serialized_record_bytes};
    use crate::seeded::EscalationTier;
    // The generator record's `$type`, its `name` - a settlement member's
    // longest is `settlement_c3_secondary_0` - and their punctuation.
    const WRAPPER: usize = 160;
    let mut worst = (0, "");
    for entry in crate::catalogue::entries() {
        let new = entry.build("did:plc:budget");
        for prosperity in [0.0, 1.0] {
            for escalation in [0.0, 0.4, 0.7, 1.0] {
                for seed in [7u64, 4242] {
                    let mut built = new.clone();
                    crate::pds::material_finish::apply_socio_finish(
                        &mut built, prosperity, escalation,
                    );
                    crate::pds::ruin::apply_ruin_level(
                        &mut built,
                        escalation,
                        seed,
                        entry.ruin_bounds(),
                    );
                    if EscalationTier::from_unit(escalation) == EscalationTier::Calm {
                        crate::room::life::light_the_hearths(&mut built, seed, 0.5);
                    }
                    let bytes =
                        serialized_record_bytes(&built).expect("an entry serialises") + WRAPPER;
                    if bytes > worst.0 {
                        worst = (bytes, entry.slug());
                    }
                    assert!(
                        bytes <= SOFT_RECORD_BUDGET_BYTES,
                        "{} at prosperity {prosperity}, escalation {escalation}, seed {seed}: \
                         {bytes} B over the {SOFT_RECORD_BUDGET_BYTES} B budget",
                        entry.slug()
                    );
                }
            }
        }
    }
    eprintln!("heaviest entry: {} at {} B", worst.1, worst.0);
}

/// The ground-cover tier must actually reach the record, and - unlike the
/// trees and boulders - must deliberately *not* avoid the urban district:
/// grass between the buildings is what makes a settlement look planted
/// rather than dropped onto bare ground. Asserted so the opt-out reads as
/// intentional rather than as a missed flag.
#[test]
fn seeded_ground_cover_is_emitted_and_grows_inside_settlements() {
    use crate::pds::generator::Placement;
    let record = (0u64..64)
        .map(|s| crate::build_room_for_did(&format!("did:test:gc{s}")))
        .find(|r| {
            r.placements.iter().any(|p| {
                matches!(p, Placement::Scatter { generator_ref, .. }
                    if generator_ref.starts_with("ground_cover_"))
            })
        })
        .expect("a seed with ground cover");

    let mut covered = 0;
    for p in &record.placements {
        if let Placement::Scatter {
            generator_ref,
            avoid_urban,
            count,
            ..
        } = p
            && generator_ref.starts_with("ground_cover_")
        {
            covered += 1;
            assert!(
                !*avoid_urban,
                "{generator_ref} should grow inside the settlement"
            );
            assert!(*count > 0, "{generator_ref} placed zero instances");
            assert!(
                record.generators.contains_key(generator_ref),
                "{generator_ref} placement has no matching generator"
            );
        }
    }
    assert!(covered > 0);
}

/// Glacial rooms stay lifeless - the epic's binding decision.
#[test]
fn glacial_rooms_grow_no_ground_cover() {
    use crate::pds::generator::Placement;
    use crate::seeded::scene::{BiomeArchetype, SceneCharacter};
    let Some(seed) =
        (0u64..4096).find(|s| SceneCharacter::for_seed(*s).biome == BiomeArchetype::Glacial)
    else {
        panic!("no glacial seed found in the search range");
    };
    let record = crate::build_room(seed, "did:test:glacial");
    assert!(
        !record.placements.iter().any(|p| matches!(
            p,
            Placement::Scatter { generator_ref, .. }
                if generator_ref.starts_with("ground_cover_")
        )),
        "glacial seed {seed} grew ground cover"
    );
}

#[test]
fn distinct_seeds_yield_distinct_rooms() {
    // A re-roll must actually change the room (same DID, new seed).
    let a = crate::build_room(1, "did:test:reroll");
    let b = crate::build_room(2, "did:test:reroll");
    assert!(
        crate::pds::records_differ(&a, &b),
        "re-roll produced an identical room for two seeds"
    );
}

#[test]
fn default_room_carries_micro_detail_layers() {
    for s in 0u64..4 {
        let record = crate::build_room_for_did(&format!("did:test:{s}"));
        assert!(
            record.generators.contains_key("boulder"),
            "seeded room lost its boulder generator"
        );
        assert!(
            record.generators.contains_key("ambient_particles"),
            "seeded room lost its ambient particle emitter"
        );
        assert!(
            record.placements.iter().any(|p| {
                matches!(p, Placement::Scatter { generator_ref, .. } if generator_ref == "boulder")
            }),
            "seeded room strews no boulders"
        );
    }
}

#[test]
fn seeded_rooms_grow_no_road_network() {
    // Roads (and the lot buildings they spawn) are too heavy for a good
    // default-room experience on wasm, so the RoadNetwork generator is
    // editor-opt-in only - no seeded room may carry one.
    for s in 0u64..64 {
        let record = crate::build_room_for_did(&format!("did:test:{s}"));
        assert!(
            crate::pds::room::find_road_config(&record).is_none(),
            "seeded room did:test:{s} must not carry a road network"
        );
    }
}

#[test]
fn nightfall_dims_nocturnal_themes_and_is_identity_at_full_day() {
    let day = Environment::default();

    // A nocturnal luminosity dims the sun + ambient and darkens the sky.
    let mut night = Environment::default();
    apply_nightfall(0.12, &mut night);
    assert!(
        night.sun_illuminance.0 < day.sun_illuminance.0,
        "nightfall must dim the sun"
    );
    assert!(
        night.ambient_brightness.0 < day.ambient_brightness.0,
        "nightfall must dim ambient"
    );
    assert!(
        night.sky_color.0.iter().sum::<f32>() < day.sky_color.0.iter().sum::<f32>(),
        "nightfall must darken the sky"
    );
    // Survives the record sanitiser (no NaN / out-of-range fields).
    night.sanitize();
    assert!(night.sun_illuminance.0 > 0.0 && night.sun_illuminance.0.is_finite());

    // Full daylight is a perfect no-op - daylight themes are untouched.
    let mut unchanged = Environment::default();
    apply_nightfall(1.0, &mut unchanged);
    assert_eq!(unchanged.sun_illuminance.0, day.sun_illuminance.0);
    assert_eq!(unchanged.ambient_brightness.0, day.ambient_brightness.0);
    assert_eq!(unchanged.sky_color.0, day.sky_color.0);
}

#[test]
fn default_room_survives_sanitize() {
    for s in 0u64..4 {
        let mut record = crate::build_room_for_did(&format!("did:test:{s}"));
        let generators_before = record.generators.len();
        let placements_before = record.placements.len();
        record.sanitize();
        assert_eq!(record.generators.len(), generators_before);
        assert_eq!(record.placements.len(), placements_before);
    }
}

/// No seeded tree stand derives past the record sanitiser's iteration
/// cap (#1497). A loaded or fetched copy of a room is clamped to the cap
/// on install, so a stand past it draws one tree on the login backdrop
/// (`attract`, which installs the build unsanitised) and another in
/// every loaded copy of the same seed: the build has to be a fixpoint of
/// the sanitiser. `lsys_birch` ships at the cap, so every stand of it
/// that rolls a year older is the case; seed 12 is the first to roll one.
#[test]
fn seeded_stands_stay_within_the_iteration_cap() {
    fn walk(seed: u64, name: &str, generator: &Generator) {
        if let GeneratorKind::LSystem { iterations, .. } = &generator.kind {
            assert!(
                *iterations <= crate::pds::sanitize::limits::MAX_LSYSTEM_ITERATIONS,
                "seed {seed}: {name} derives at {iterations} iterations, past the cap"
            );
        }
        for child in &generator.children {
            walk(seed, name, child);
        }
    }
    for seed in 1..=64u64 {
        let room = crate::build_room(seed, "did:plc:corpus");
        for (name, generator) in &room.generators {
            walk(seed, name, generator);
        }
    }
}

/// The light reaches most of a place, whatever mountains stand round it
/// (#2116): the hour is turned to where the land lets it in.
#[test]
fn the_land_leaves_a_place_in_the_light() {
    let (mut shares, mut moods) = (Vec::new(), std::collections::BTreeMap::new());
    for seed in 0..240 {
        let outline = outline(Recipe::for_seed(seed));
        let (town, probe) = (&outline.town, &outline.probe);
        *moods.entry(outline.hour.mood.label()).or_insert(0) += 1;
        if outline.hour.mood == crate::room::Mood::Blue {
            continue;
        }
        let (from, to) = (town.arrival.at, town.arrival.toward);
        let mut env = Environment::default();
        outline.hour.compose(
            bevy::math::Vec2::new(to[0] - from[0], to[1] - from[1]),
            &mut env,
        );
        let hour = env.time_of_day.as_ref().expect("a time of day").hour.0;
        let key = crate::time_of_day::environment_at(&env, hour)
            .env
            .sun_position
            .0;
        let flat = key[0].hypot(key[2]);
        let spots: Vec<_> = town
            .plots
            .iter()
            .map(|plot| (plot.lot.frame.at, 1.0))
            .chain([(from, 8.0)])
            .collect();
        let toward = [key[0] / flat, key[2] / flat];
        shares.push((probe.lit(&spots, toward, key[1] / flat), seed));
    }
    shares.sort_by(|a, b| a.0.total_cmp(&b.0));
    let dark = shares.iter().filter(|(share, _)| *share < 0.5).count();
    println!(
        "{dark} of {} in the shade, moods {moods:?}, the darkest {:?}",
        shares.len(),
        &shares[..12]
    );
    assert!(dark * 25 <= shares.len(), "{dark} of {}", shares.len());
}

/// Whatever a person asks for is made (#2119): any land with any place, those
/// that hardly suit each other too, in any style and climate, the sliders at
/// their ends. `ODD_RECIPES` asks for more of them than the everyday 240.
#[test]
fn any_recipe_makes_a_world() {
    use crate::seeded::{LandKind, PlaceKind};
    const HANDS: usize = 6;
    let asked = std::env::var("ODD_RECIPES").ok();
    let count: usize = asked.map_or(240, |count| count.parse().expect("a number"));
    // Any stride that shares no factor with the lands times the places.
    let odd = |k: usize| {
        let mut recipe = Recipe::for_seed(77_000 + k as u64);
        let pair = k * 37 % 100;
        recipe.land = LandKind::ALL[pair / 10];
        recipe.place = PlaceKind::ALL[pair % 10];
        recipe.theme = crate::seeded::ThemeArchetype::ALL[k % 24];
        recipe.biome =
            crate::seeded::BiomeArchetype::ALL[k / 24 % crate::seeded::BiomeArchetype::ALL.len()];
        let end = |bit: usize| if k >> bit & 1 == 1 { 1.0 } else { 0.0 };
        recipe.sliders.settled = end(0);
        recipe.sliders.dramatic = end(1);
        recipe.sliders.ancient = end(2);
        recipe.sliders.strange = end(3);
        recipe.sliders.lively = end(4);
        recipe
    };
    let faults: Vec<String> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..HANDS)
            .map(|hand| {
                scope.spawn(move || {
                    let mut faults = Vec::new();
                    for k in (hand..count).step_by(HANDS) {
                        let recipe = odd(k);
                        let made =
                            std::panic::catch_unwind(|| build_room_of(recipe, "did:plc:odd").0);
                        match made {
                            Err(_) => faults.push(format!("{recipe:?} is not made")),
                            Ok(made) if made.default_landing.is_none() => {
                                faults.push(format!("{recipe:?} has no arrival"));
                            }
                            Ok(_) => {}
                        }
                    }
                    faults
                })
            })
            .collect();
        hands
            .into_iter()
            .flat_map(|hand| hand.join().expect("its faults"))
            .collect()
    });
    assert!(
        faults.is_empty(),
        "{} of {count}\n{}",
        faults.len(),
        faults.join("\n")
    );
}

/// A world remembers what it was made from and knows none of its things for
/// its owner's: as it is made, as peers hold it and with new sounds; and a
/// thing set down since is.
#[test]
fn a_world_remembers_its_recipe() {
    let did = "did:plc:rememberingworld22222222";
    for seed in [3, 151, 164] {
        let made_from = Blueprint::for_seed(seed);
        let mut world = build_room(seed, did);
        for step in ["made", "as peers hold it", "with new sounds"] {
            let grown = world.grown.clone().expect("it is a rolled world");
            assert_eq!(grown.blueprint(), Some(made_from), "seed {seed} {step}");
            assert!(
                grown.added(&world.placements).is_empty(),
                "seed {seed} {step}"
            );
            assert!(grown.more_copies(&world.placements).is_empty());
            match step {
                "made" => world = world.as_peers_hold().expect("it writes"),
                _ => crate::room::heard::renew(&mut world, seed, did),
            }
        }
        let mut copy = world.placements[2].clone();
        if let Placement::Absolute { transform, .. } | Placement::Instances { transform, .. } =
            &mut copy
        {
            transform.translation.0[0] += 9.0;
        }
        world.placements.push(copy);
        let grown = world.grown.as_ref().expect("still");
        assert_eq!(grown.added(&world.placements).len(), 1, "seed {seed}");
    }
}

/// A recipe the seed does not draw is what the world remembers.
#[test]
fn a_world_of_a_recipe_remembers_that_recipe() {
    let recipe = Recipe::read("151:land=tables,place=camp,settled=0.25").expect("a recipe");
    let world = build_room_of(recipe, "did:plc:rememberingworld22222222").0;
    let grown = world.grown.expect("it is a rolled world");
    assert_eq!(grown.blueprint(), Some(Blueprint::Own(recipe)));
}

/// A strange world (#2118) has what its slider promises: a quarter built by
/// another people where its place has houses for one, one small thing as tall
/// as a house, and all of it in a record that can still be saved.
#[test]
fn a_strange_world_is_strange() {
    let (mut quarters, mut giants, mut worlds) = (0, 0, 0);
    for seed in 0u64..48 {
        let mut recipe = Recipe::for_seed(91_000 + seed);
        recipe.sliders.strange = 1.0;
        let strange = crate::room::strange::Strangeness::of(&recipe);
        let (record, plan) = build_room_of(recipe, "did:plc:strange");
        worlds += 1;
        let named = |end: &str| record.generators.keys().any(|name| name.ends_with(end));
        quarters += usize::from(named("_guests"));
        let landmark = plan.primary_landmark().expect("a landmark");
        let entry = crate::catalogue::by_slug(landmark.slug).expect("in the Catalogue");
        assert!(strange.led_by_guests, "{recipe:?}");
        let mut own = recipe;
        own.sliders.strange = 0.0;
        let at_home = crate::room::town::style::Style::drawn(&own);
        assert!(
            entry.slug() != at_home.landmark.entry.slug() || strange.guests.is_none(),
            "{recipe:?} is led by its own {}",
            entry.slug()
        );
        let times = record
            .generators
            .get("signature_feature")
            .map_or(0.0, |it| it.transform.scale.0[1]);
        giants += usize::from(times > 2.0);
        let bytes = serde_json::to_vec(&record).expect("a record").len();
        assert!(bytes < 900_000, "{recipe:?} weighs {bytes}");
    }
    println!("{worlds} worlds, {quarters} quarters, {giants} giants");
    assert!(quarters * 2 > worlds, "{quarters} quarters of {worlds}");
    assert!(giants * 10 > worlds * 7, "{giants} giants of {worlds}");
}

/// A lively world (#2118) has more standing about than the same one quiet, and
/// more in it that sounds.
#[test]
fn a_lively_world_has_more_about_and_sounds_more() {
    use crate::pds::SovereignAudioConfig;
    let of = |seed: u64, lively: f32| {
        let mut recipe = Recipe::for_seed(seed);
        recipe.sliders.lively = lively;
        let record = build_room_of(recipe, "did:plc:lively").0;
        fn heard(tree: &crate::pds::Generator) -> usize {
            let own = usize::from(!matches!(tree.audio, SovereignAudioConfig::None));
            own + tree.children.iter().map(heard).sum::<usize>()
        }
        let sounds: usize = record.generators.values().map(heard).sum();
        let copies: usize = record
            .placements
            .iter()
            .filter(|placement| {
                placement
                    .generator_ref()
                    .is_some_and(|name| name.starts_with("settlement_prop"))
            })
            .map(|placement| match placement {
                Placement::Instances { copies, .. } => copies.len(),
                _ => 1,
            })
            .sum();
        (copies as i32, sounds as i32)
    };
    let mut more = [0; 2];
    let worlds = 24;
    for seed in 0..worlds {
        let (quiet, lively) = (of(52_000 + seed, 0.0), of(52_000 + seed, 1.0));
        more[0] += lively.0 - quiet.0;
        more[1] += lively.1 - quiet.1;
    }
    println!("in {worlds} worlds: things, sounds {more:?}");
    assert!(more[0] > 5 * worlds as i32, "{more:?}");
    assert!(more[1] > 5, "{more:?}");
}
