//! Integration tests for `pds::sanitize` - the clamp pass that every
//! inbound record traverses before the world compiler touches it.
//!
//! The overarching contract is that sanitise never panics on pathological
//! input - NaN, infinities, negative dimensions, recursive generator trees,
//! giant counts - and that every numeric field lands inside the
//! `pds::limits` envelope afterwards.

use symbios_overlands::pds::PrimCommon;
use symbios_overlands::pds::{
    DefaultLanding, Fp, Fp2, Fp3, Generator, GeneratorKind, InventoryRecord, Placement, RoomRecord,
    TortureParams, limits, sanitize_generator,
};

const TEST_DID: &str = "did:plc:sanitise";

// ---------------------------------------------------------------------------
// Terrain-generator clamps
// ---------------------------------------------------------------------------

#[test]
fn terrain_grid_size_clamped_to_max() {
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    if let Some(g) = r.generators.get_mut("base_terrain")
        && let GeneratorKind::Terrain(cfg) = &mut g.kind
    {
        cfg.grid_size = u32::MAX;
        cfg.octaves = u32::MAX;
        cfg.erosion_drops = u32::MAX;
        cfg.thermal_iterations = u32::MAX;
        cfg.voronoi_num_seeds = u32::MAX;
        cfg.voronoi_num_terraces = u32::MAX;
        cfg.material.texture_size = u32::MAX;
    }
    r.sanitize();

    match r.generators.get("base_terrain").map(|g| &g.kind) {
        Some(GeneratorKind::Terrain(cfg)) => {
            assert!(cfg.grid_size <= limits::MAX_GRID_SIZE);
            assert!(cfg.octaves <= limits::MAX_OCTAVES);
            assert!(cfg.erosion_drops <= limits::MAX_EROSION_DROPS);
            assert!(cfg.thermal_iterations <= limits::MAX_THERMAL_ITERATIONS);
            assert!(cfg.voronoi_num_seeds <= limits::MAX_VORONOI_SEEDS);
            assert!(cfg.voronoi_num_terraces <= limits::MAX_VORONOI_TERRACES);
            assert!(cfg.material.texture_size <= limits::MAX_TEXTURE_SIZE);
        }
        other => panic!("expected Terrain, got {other:?}"),
    }
}

#[test]
fn terrain_coefficients_clamped_to_finite() {
    // A hostile record can carry NaN / ±∞ in any terrain coefficient. They feed
    // the heightmap noise + erosion math, survive `HeightMap::normalize` (its
    // min/max fold ignores NaN), and reach the terrain collider builder's
    // `assert!(is_finite)` - a remote crash on every peer that loads or receives
    // the record. `f32::clamp` alone would not catch it (`NaN.clamp(..)` is
    // NaN), so sanitise routes each field through `clamp_finite`. Assert every
    // one is finite and inside its documented range afterwards.
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    if let Some(g) = r.generators.get_mut("base_terrain")
        && let GeneratorKind::Terrain(cfg) = &mut g.kind
    {
        cfg.cell_scale = Fp(f32::NAN);
        cfg.height_scale = Fp(f32::NAN);
        cfg.persistence = Fp(f32::NAN);
        cfg.lacunarity = Fp(f32::INFINITY);
        cfg.base_frequency = Fp(f32::NEG_INFINITY);
        cfg.ds_roughness = Fp(f32::NAN);
        cfg.inertia = Fp(f32::INFINITY);
        cfg.erosion_rate = Fp(f32::NAN);
        cfg.deposition_rate = Fp(f32::NEG_INFINITY);
        cfg.evaporation_rate = Fp(f32::NAN);
        cfg.capacity_factor = Fp(f32::INFINITY);
        cfg.thermal_talus_angle = Fp(f32::NAN);
    }
    r.sanitize();

    match r.generators.get("base_terrain").map(|g| &g.kind) {
        Some(GeneratorKind::Terrain(cfg)) => {
            for (name, v) in [
                ("cell_scale", cfg.cell_scale.0),
                ("height_scale", cfg.height_scale.0),
                ("persistence", cfg.persistence.0),
                ("lacunarity", cfg.lacunarity.0),
                ("base_frequency", cfg.base_frequency.0),
                ("ds_roughness", cfg.ds_roughness.0),
                ("inertia", cfg.inertia.0),
                ("erosion_rate", cfg.erosion_rate.0),
                ("deposition_rate", cfg.deposition_rate.0),
                ("evaporation_rate", cfg.evaporation_rate.0),
                ("capacity_factor", cfg.capacity_factor.0),
                ("thermal_talus_angle", cfg.thermal_talus_angle.0),
            ] {
                assert!(
                    v.is_finite(),
                    "{name} must be finite after sanitise, got {v}"
                );
            }
            // Overflow-safety bounds: the products these feed must stay finite.
            assert!((limits::MIN_CELL_SCALE..=limits::MAX_CELL_SCALE).contains(&cfg.cell_scale.0));
            assert!(
                (limits::MIN_HEIGHT_SCALE..=limits::MAX_HEIGHT_SCALE).contains(&cfg.height_scale.0)
            );
            assert!((1.0..=limits::MAX_LACUNARITY).contains(&cfg.lacunarity.0));
            assert!((0.0..=limits::MAX_BASE_FREQUENCY).contains(&cfg.base_frequency.0));
            assert!((0.0..=limits::MAX_CAPACITY_FACTOR).contains(&cfg.capacity_factor.0));
            // Fraction fields land back in [0, 1].
            for (name, v) in [
                ("persistence", cfg.persistence.0),
                ("inertia", cfg.inertia.0),
                ("erosion_rate", cfg.erosion_rate.0),
                ("deposition_rate", cfg.deposition_rate.0),
                ("evaporation_rate", cfg.evaporation_rate.0),
            ] {
                assert!(
                    (0.0..=1.0).contains(&v),
                    "{name} must land in [0, 1], got {v}"
                );
            }
        }
        other => panic!("expected Terrain, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Placement clamps
// ---------------------------------------------------------------------------

#[test]
fn scatter_count_clamped_to_max() {
    use symbios_overlands::pds::{BiomeFilter, Fp2, Placement, ScatterBounds};
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    // Scatter at a Terrain root is dropped by sanitise (see
    // `scatter_pointing_at_terrain_root_is_dropped`), so target a
    // non-Terrain/non-Water generator to exercise the count clamp.
    r.generators
        .insert("scatterable".into(), Generator::default_cuboid());
    r.placements.push(Placement::Scatter {
        generator_ref: "scatterable".into(),
        bounds: ScatterBounds::Circle {
            center: Fp2([0.0, 0.0]),
            radius: Fp(16.0),
        },
        count: u32::MAX,
        local_seed: 1,
        biome_filter: BiomeFilter::default(),
        snap_to_terrain: true,
        random_yaw: true,
        avoid_urban: false,
        float_on_water: false,
        naturalness: Default::default(),
    });
    r.sanitize();
    // Filter for the specific scatter this test injected - the default
    // record carries its own seeded `tree_scatter_*` placements (see
    // `seeded_defaults::room::scatters`) which are irrelevant here.
    let injected: Vec<&Placement> = r
        .placements
        .iter()
        .filter(|p| matches!(p, Placement::Scatter { generator_ref, .. } if generator_ref == "scatterable"))
        .collect();
    assert_eq!(
        injected.len(),
        1,
        "injected non-Terrain Scatter must survive"
    );
    if let Placement::Scatter { count, .. } = injected[0] {
        assert!(*count <= limits::MAX_SCATTER_COUNT);
    }
}

#[test]
fn placements_over_cap_are_trimmed() {
    use symbios_overlands::pds::{Placement, TransformData};
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    for _ in 0..(limits::MAX_PLACEMENTS * 2) {
        r.placements.push(Placement::Absolute {
            generator_ref: "base_terrain".into(),
            transform: TransformData::default(),
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
    }
    r.sanitize();
    assert!(r.placements.len() <= limits::MAX_PLACEMENTS);
}

#[test]
fn scatter_pointing_at_terrain_root_is_dropped() {
    use symbios_overlands::pds::{BiomeFilter, Fp2, Placement, ScatterBounds};
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    // base_terrain is a Terrain root in the default record. Scattering
    // it would request duplicate heightfield colliders, which Avian
    // rejects - drop the placement instead of letting it through.
    r.placements.push(Placement::Scatter {
        generator_ref: "base_terrain".into(),
        bounds: ScatterBounds::Circle {
            center: Fp2([0.0, 0.0]),
            radius: Fp(8.0),
        },
        count: 4,
        local_seed: 1,
        biome_filter: BiomeFilter::default(),
        snap_to_terrain: true,
        random_yaw: true,
        avoid_urban: false,
        float_on_water: false,
        naturalness: Default::default(),
    });
    r.sanitize();
    // Filter for the specific scatter this test injected - the default
    // record carries its own seeded `tree_scatter_*` Scatter placements
    // (legitimate, targeting non-Terrain generators) that must NOT be
    // dropped by sanitise.
    assert!(
        !r.placements.iter().any(|p| matches!(
            p,
            Placement::Scatter { generator_ref, .. } if generator_ref == "base_terrain"
        )),
        "Scatter targeting Terrain root must be dropped"
    );
}

#[test]
fn grid_pointing_at_terrain_root_is_dropped() {
    use symbios_overlands::pds::{Placement, TransformData};
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    r.placements.push(Placement::Grid {
        generator_ref: "base_terrain".into(),
        transform: TransformData::default(),
        counts: [2, 1, 2],
        gaps: Fp3([1.0, 1.0, 1.0]),
        snap_to_terrain: true,
        random_yaw: false,
    });
    r.sanitize();
    // Filter for the specific Grid this test injected - same robustness
    // fix as the sibling scatter-on-terrain test (no Grid placements
    // currently ship in the default record, but the filter keeps the
    // assertion durable if that changes).
    assert!(
        !r.placements.iter().any(|p| matches!(
            p,
            Placement::Grid { generator_ref, .. } if generator_ref == "base_terrain"
        )),
        "Grid targeting Terrain root must be dropped"
    );
}

#[test]
fn scatter_pointing_at_water_root_is_dropped() {
    use symbios_overlands::pds::{BiomeFilter, Fp2, Placement, ScatterBounds, WaterSurface};
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    // Inject a Water-rooted generator (the strict positional rules
    // forbid this, but a hostile peer record could carry one). The
    // generator pass will overwrite it to a cuboid; the placement
    // filter must drop the Scatter targeting it *before* that
    // overwrite turns it into N copies of an unrelated shape.
    r.generators.insert(
        "rogue_water".into(),
        Generator::from_kind(GeneratorKind::Water {
            surface: WaterSurface::default(),
        }),
    );
    r.placements.push(Placement::Scatter {
        generator_ref: "rogue_water".into(),
        bounds: ScatterBounds::Circle {
            center: Fp2([0.0, 0.0]),
            radius: Fp(8.0),
        },
        count: 4,
        local_seed: 1,
        biome_filter: BiomeFilter::default(),
        snap_to_terrain: true,
        random_yaw: true,
        avoid_urban: false,
        float_on_water: false,
        naturalness: Default::default(),
    });
    r.sanitize();
    assert!(
        !r.placements.iter().any(|p| matches!(
            p,
            Placement::Scatter { generator_ref, .. } if generator_ref == "rogue_water"
        )),
        "Scatter targeting Water root must be dropped"
    );
}

#[test]
fn absolute_pointing_at_terrain_root_is_preserved() {
    use symbios_overlands::pds::Placement;
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let before = r.placements.len();
    r.sanitize();
    // The default home-world record has exactly one Absolute pointing
    // at base_terrain. Sanitise must leave it intact - that's the
    // canonical placement of the (singleton) terrain root.
    assert_eq!(r.placements.len(), before);
    assert!(matches!(r.placements[0], Placement::Absolute { .. }));
}

// ---------------------------------------------------------------------------
// Generator-tree clamps
// ---------------------------------------------------------------------------

#[test]
fn generator_depth_and_node_budget_enforced() {
    // Build a pathological chain twice as deep as the limit.
    let mut deep = Generator::default();
    let chain_depth = (limits::MAX_GENERATOR_DEPTH * 4) as usize;
    let mut cursor = &mut deep;
    for _ in 0..chain_depth {
        cursor.children.push(Generator::default());
        cursor = cursor.children.last_mut().unwrap();
    }

    sanitize_generator(&mut deep);

    let mut d = 0u32;
    let mut c = 0u32;
    count_nodes(&deep, 0, &mut d, &mut c);
    assert!(d <= limits::MAX_GENERATOR_DEPTH, "depth {d} exceeds limit");
    assert!(
        c <= limits::MAX_GENERATOR_NODES,
        "node count {c} exceeds limit"
    );
}

fn count_nodes(node: &Generator, depth: u32, max_depth: &mut u32, count: &mut u32) {
    *count += 1;
    if depth > *max_depth {
        *max_depth = depth;
    }
    for c in &node.children {
        count_nodes(c, depth + 1, max_depth, count);
    }
}

#[test]
fn generator_wide_fan_is_truncated_to_budget() {
    // A fan one level deep with more children than the node budget must
    // have its tail actually dropped, not silently left in the tree. The
    // previous off-by-one resolved to a no-op on the nominal break path,
    // letting the unvisited subtrees bypass every downstream NaN/size
    // clamp.
    let mut root = Generator::default();
    let fan_width = (limits::MAX_GENERATOR_NODES * 4) as usize;
    for _ in 0..fan_width {
        root.children.push(Generator::default());
    }

    sanitize_generator(&mut root);

    let mut d = 0u32;
    let mut c = 0u32;
    count_nodes(&root, 0, &mut d, &mut c);
    assert!(
        c <= limits::MAX_GENERATOR_NODES,
        "wide-fan sanitize left {c} nodes (> budget {})",
        limits::MAX_GENERATOR_NODES
    );
}

#[test]
fn generator_rejects_terrain_in_child_position() {
    // Strict scheme: Terrain is root-only. The terrain plugin owns the
    // world's heightmap, so a Terrain in a child slot would either spawn
    // a second heightfield collider (Avian forbids that) or be silently
    // ignored. The sanitizer overwrites it with a default cuboid.
    let mut root = Generator::default();
    root.children
        .push(Generator::from_kind(GeneratorKind::Terrain(
            Default::default(),
        )));

    sanitize_generator(&mut root);

    for child in &root.children {
        assert!(
            !matches!(&child.kind, GeneratorKind::Terrain(_)),
            "Terrain survived as a child"
        );
    }
}

#[test]
fn generator_rejects_water_at_root() {
    // Strict scheme: Water is child-only. A root Water is overwritten so
    // every Water volume in a record has an ancestor whose transform
    // anchors it (typically a Terrain root in a region blueprint).
    let mut root = Generator::from_kind(GeneratorKind::Water {
        surface: Default::default(),
    });
    sanitize_generator(&mut root);
    assert!(
        !matches!(&root.kind, GeneratorKind::Water { .. }),
        "Water survived at root after sanitize"
    );
}

#[test]
fn water_is_allowed_as_child() {
    // Inverse of the rule above: Water *is* welcome as a descendant of
    // any other generator. Saving a region blueprint to inventory relies
    // on this - the homeworld's water lives inside the terrain root and
    // must round-trip unchanged.
    let mut root = Generator::from_kind(GeneratorKind::Terrain(Default::default()));
    root.children
        .push(Generator::from_kind(GeneratorKind::Water {
            surface: Default::default(),
        }));

    sanitize_generator(&mut root);

    assert!(matches!(&root.kind, GeneratorKind::Terrain(_)));
    assert_eq!(root.children.len(), 1, "Water child must survive sanitize");
    assert!(matches!(
        &root.children[0].kind,
        GeneratorKind::Water { .. }
    ));
}

#[test]
fn terrain_root_keeps_authored_children() {
    // A Terrain root anchors a region blueprint - its children (water,
    // L-systems, props, …) must travel with the inventory item, so the
    // sanitizer leaves the children list alone (subject to the depth /
    // total-node budget enforced elsewhere).
    let mut terrain_root = Generator::from_kind(GeneratorKind::Terrain(Default::default()));
    terrain_root.children.push(Generator::default_cuboid());
    terrain_root
        .children
        .push(Generator::from_kind(GeneratorKind::Water {
            surface: Default::default(),
        }));

    sanitize_generator(&mut terrain_root);
    assert_eq!(
        terrain_root.children.len(),
        2,
        "Terrain root must preserve its children list"
    );
}

#[test]
fn water_child_strips_authored_grandchildren() {
    // Water itself is still a leaf - `spawn_water_volume` doesn't consume
    // children, so the sanitizer strips them to keep the editor and the
    // spawner in sync.
    let mut root = Generator::default();
    let mut water_child = Generator::from_kind(GeneratorKind::Water {
        surface: Default::default(),
    });
    water_child.children.push(Generator::default_cuboid());
    water_child.children.push(Generator::default_cuboid());
    root.children.push(water_child);

    sanitize_generator(&mut root);

    assert_eq!(root.children.len(), 1);
    assert!(matches!(
        &root.children[0].kind,
        GeneratorKind::Water { .. }
    ));
    assert!(
        root.children[0].children.is_empty(),
        "Water children must be stripped (Water is a leaf)"
    );
}

#[test]
fn lsystem_material_octaves_are_clamped() {
    use std::collections::HashMap;
    use symbios_overlands::pds::{
        PropMeshType, SovereignBarkConfig, SovereignMaterialSettings, SovereignTextureConfig,
    };

    let mut materials: HashMap<u16, SovereignMaterialSettings> = HashMap::new();
    let bark_slot = SovereignMaterialSettings {
        emission_strength: Fp(f32::NAN),
        uv_scale: Fp(f32::INFINITY),
        texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
            octaves: 4_000_000_000,
            ..SovereignBarkConfig::default()
        }),
        ..SovereignMaterialSettings::default()
    };
    materials.insert(0, bark_slot);

    let mut lsys = Generator::from_kind(GeneratorKind::LSystem {
        source_code: "omega: F".into(),
        finalization_code: String::new(),
        iterations: 2,
        seed: 0,
        angle: Fp(25.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: None,
        materials,
        prop_mappings: HashMap::<u16, PropMeshType>::new(),
        prop_scale: Fp(1.0),
        mesh_resolution: 8,
    });
    sanitize_generator(&mut lsys);

    let GeneratorKind::LSystem { materials, .. } = &lsys.kind else {
        panic!("sanitize changed LSystem variant");
    };
    let settings = materials.get(&0).expect("bark slot missing after sanitize");
    assert!(
        settings.emission_strength.0.is_finite(),
        "emission_strength left non-finite"
    );
    assert!(settings.uv_scale.0.is_finite(), "uv_scale left non-finite");
    match &settings.texture {
        SovereignTextureConfig::Bark(b) => {
            // The cap is the upstream envelope now, not a constant here.
            assert!(b.octaves <= 12, "bark octaves {} > cap", b.octaves);
            assert!(b.octaves >= 1, "bark octaves clamped below floor");
        }
        other => panic!("bark variant mutated: {other:?}"),
    }
}

#[test]
fn shape_generator_caps_clamp_oversized_inputs() {
    use std::collections::HashMap;
    use symbios_overlands::pds::SovereignMaterialSettings;

    // Authored payload: a megabyte of grammar text, an over-long root
    // rule, an exploding footprint with a NaN axis, and 1024 unrelated
    // material slots. Every one of these would otherwise sail through
    // into the spawn pass and either DoS the parser or pin GPU memory
    // for thousands of unused PBR materials.
    let mut materials: HashMap<String, SovereignMaterialSettings> = HashMap::new();
    for i in 0..1024 {
        materials.insert(format!("Slot{i}"), SovereignMaterialSettings::default());
    }
    // Slot whose key is well over the identifier cap - the upstream parser
    // would never match it, so the sanitiser should drop it on ingest.
    let oversized_key = "X".repeat(limits::MAX_SHAPE_ROOT_RULE_BYTES * 4);
    materials.insert(oversized_key, SovereignMaterialSettings::default());

    let mut shape = Generator::from_kind(GeneratorKind::Shape {
        grammar_source: "X".repeat(limits::MAX_SHAPE_SOURCE_BYTES * 2),
        root_rule: "Lot".repeat(64),
        footprint: Fp3([f32::NAN, f32::INFINITY, 1e9]),
        seed: 0,
        materials,
        // Hostile turned-terminal list: empty, oversized, and duplicated
        // entries all have to come out clean.
        round_meshes: vec![
            String::new(),
            "Column".into(),
            "Column".into(),
            "Y".repeat(limits::MAX_SHAPE_ROOT_RULE_BYTES * 4),
        ],
        // The solid list (#1506) by the same rules, and capped: a thousand
        // distinct ids come out as the cap's worth, sorted.
        solid_meshes: [String::new(), "Wall".into(), "Wall".into()]
            .into_iter()
            .chain(std::iter::once(
                "Y".repeat(limits::MAX_SHAPE_ROOT_RULE_BYTES * 4),
            ))
            .chain((0..1000).map(|i| format!("Z{i:04}")))
            .collect(),
    });
    sanitize_generator(&mut shape);

    let GeneratorKind::Shape {
        grammar_source,
        root_rule,
        footprint,
        materials,
        round_meshes,
        solid_meshes,
        ..
    } = &shape.kind
    else {
        panic!("sanitize changed Shape variant");
    };
    assert!(
        grammar_source.len() <= limits::MAX_SHAPE_SOURCE_BYTES,
        "grammar source not truncated: {} bytes",
        grammar_source.len()
    );
    assert!(
        root_rule.len() <= limits::MAX_SHAPE_ROOT_RULE_BYTES,
        "root rule not truncated: {} bytes",
        root_rule.len()
    );
    assert_eq!(
        round_meshes,
        &vec!["Column".to_string()],
        "round_meshes should drop empty/oversized ids and dedupe"
    );
    assert_eq!(solid_meshes.len(), limits::MAX_SHAPE_MATERIAL_SLOTS);
    assert!(
        solid_meshes
            .iter()
            .all(|id| !id.is_empty() && id.len() <= limits::MAX_SHAPE_ROOT_RULE_BYTES),
        "solid_meshes should drop empty/oversized ids: {solid_meshes:?}"
    );
    assert!(
        solid_meshes.windows(2).all(|w| w[0] < w[1]),
        "solid_meshes should be sorted and deduped"
    );
    assert_eq!(solid_meshes[0], "Wall", "{solid_meshes:?}");
    for axis in footprint.0 {
        assert!(axis.is_finite(), "footprint axis left non-finite: {axis}");
    }
    assert!(
        footprint.0[0] <= limits::MAX_SHAPE_FOOTPRINT,
        "footprint X not clamped: {}",
        footprint.0[0]
    );
    assert!(
        materials.len() <= limits::MAX_SHAPE_MATERIAL_SLOTS,
        "materials over cap: {}",
        materials.len()
    );
    for key in materials.keys() {
        assert!(
            key.len() <= limits::MAX_SHAPE_ROOT_RULE_BYTES,
            "oversized slot key survived sanitise: {key:?}"
        );
    }
}

#[test]
fn generator_node_transform_rejects_non_finite_fields() {
    use symbios_overlands::pds::{Fp4, TransformData};
    let mut generator = Generator {
        kind: GeneratorKind::Cuboid {
            common: PrimCommon {
                solid: true,
                material: Default::default(),
                ..Default::default()
            },
            size: Fp3([1.0, 1.0, 1.0]),
        },
        transform: TransformData {
            translation: Fp3([f32::NAN, f32::INFINITY, 0.0]),
            rotation: Fp4([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            scale: Fp3([-1.0, 0.0, f32::INFINITY]),
        },
        children: Vec::new(),
        audio: symbios_overlands::pds::SovereignAudioConfig::None,
        spin: None,
        slide: None,
        swell: None,
        light: None,
        sound: None,
    };
    // Must not panic.
    sanitize_generator(&mut generator);

    for &v in generator.transform.translation.0.iter() {
        assert!(v.is_finite(), "translation contains non-finite after clamp");
    }
    for &v in generator.transform.rotation.0.iter() {
        assert!(v.is_finite(), "rotation contains non-finite after clamp");
    }
    for &v in generator.transform.scale.0.iter() {
        assert!(v.is_finite() && v > 0.0, "scale must be strictly positive");
    }
    let q = generator.transform.rotation.0;
    let m = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    assert!(
        (m - 1.0).abs() < 1e-3,
        "rotation must normalise to unit quaternion"
    );
}

#[test]
fn spine_and_lathe_point_lists_clamped() {
    use symbios_overlands::pds::generator::SpinePoint;
    // A hostile spine: far too many points, NaN coordinates, zero radius.
    let mut spine = Generator::from_kind(GeneratorKind::Spine {
        points: (0..200)
            .map(|_| SpinePoint {
                position: Fp3([f32::NAN, 1_000.0, f32::NEG_INFINITY]),
                radius: Fp(-5.0),
            })
            .collect(),
        common: PrimCommon {
            solid: true,
            material: Default::default(),
            ..Default::default()
        },
        resolution: 10_000,
        samples_per_segment: 10_000,
    });
    sanitize_generator(&mut spine);
    let GeneratorKind::Spine {
        points,
        resolution,
        samples_per_segment,
        ..
    } = &spine.kind
    else {
        panic!("sanitize mutated Spine into another variant");
    };
    assert!(points.len() <= limits::MAX_SWEEP_POINTS);
    for p in points {
        assert!(
            p.position
                .0
                .iter()
                .all(|c| c.is_finite() && c.abs() <= 100.0)
        );
        assert!(p.radius.0 >= 0.01 && p.radius.0 <= 100.0);
    }
    assert!(*resolution <= 64 && *samples_per_segment <= 32);

    // A starved lathe: empty point list must be padded, never panic or
    // produce a vertex-less mesh downstream.
    let mut lathe = Generator::from_kind(GeneratorKind::Lathe {
        points: vec![],
        resolution: 0,
        smooth: true,
        common: PrimCommon {
            solid: true,
            material: Default::default(),
            ..Default::default()
        },
    });
    sanitize_generator(&mut lathe);
    let GeneratorKind::Lathe {
        points, resolution, ..
    } = &lathe.kind
    else {
        panic!("sanitize mutated Lathe into another variant");
    };
    assert!(points.len() >= 2, "starved lathe not padded");
    assert!(*resolution >= 3);
}

#[test]
fn face_overrides_deduped_and_clamped() {
    use symbios_overlands::pds::generator::{FaceKey, FaceOverride, UvMapping};
    let mut prim = Generator::from_kind(
        symbios_overlands::pds::GeneratorKind::default_primitive_for_tag("Cuboid").unwrap(),
    );
    let faces = prim.kind.faces_mut().unwrap();
    // First Top entry (hostile NaN roughness) must win the dedupe; the
    // second (metallic 9.0, PlanarY) must vanish entirely.
    faces.push(FaceOverride {
        face: FaceKey::Top,
        material: symbios_overlands::pds::SovereignMaterialSettings {
            roughness: Fp(f32::NAN),
            ..Default::default()
        },
        uv_mapping: None,
    });
    faces.push(FaceOverride {
        face: FaceKey::Top,
        material: symbios_overlands::pds::SovereignMaterialSettings {
            metallic: Fp(9.0),
            ..Default::default()
        },
        uv_mapping: Some(UvMapping::PlanarY),
    });
    faces.push(FaceOverride {
        face: FaceKey::Bottom,
        material: Default::default(),
        uv_mapping: None,
    });
    sanitize_generator(&mut prim);
    let faces = prim.kind.faces().unwrap();
    assert_eq!(faces.len(), 2, "duplicate Top not collapsed: {faces:?}");
    let top = &faces[0];
    assert_eq!(top.face, FaceKey::Top);
    assert_eq!(top.uv_mapping, None, "second Top entry survived the dedupe");
    assert_eq!(
        top.material.metallic.0, 0.0,
        "second Top entry's material survived the dedupe"
    );
    assert!(
        top.material.roughness.0.is_finite(),
        "override material escaped the clamp"
    );
    assert_eq!(faces[1].face, FaceKey::Bottom);
}

#[test]
fn primitive_torture_clamped() {
    // NaN/infinity/out-of-range torture parameters on a top-level
    // primitive must be driven back into the finite envelope so the
    // CPU-side vertex mutation pass never sees non-finite math.
    let mut prim = Generator::from_kind(GeneratorKind::Cuboid {
        common: PrimCommon {
            solid: true,
            material: Default::default(),
            torture: TortureParams {
                twist: Fp(f32::INFINITY),
                taper: Fp2([f32::NAN, 1_000.0]),
                taper_bottom: Fp2([f32::INFINITY, -1_000.0]),
                bulge: Fp2([f32::NAN, f32::NEG_INFINITY]),
                bend: Fp3([f32::INFINITY, f32::NAN, 1_000.0]),
                s_bend: Fp2([f32::NAN, f32::INFINITY]),
                shear: Fp2([f32::NAN, 1_000.0]),
                path_cut: Fp2([0.8, 0.2]),
                profile_cut: Fp2([f32::NAN, f32::INFINITY]),
                hollow: Fp(2.0),
            },
            ..Default::default()
        },
        size: Fp3([1.0, 1.0, 1.0]),
    });
    sanitize_generator(&mut prim);
    if let GeneratorKind::Cuboid {
        common: PrimCommon { torture, .. },
        ..
    } = &prim.kind
    {
        assert!(torture.twist.0.is_finite());
        assert!(torture.twist.0.abs() <= limits::MAX_TORTURE_TWIST + 1e-3);
        for &v in torture.taper.0.iter().chain(torture.taper_bottom.0.iter()) {
            assert!(v.is_finite());
            assert!(v.abs() <= limits::MAX_TORTURE_TAPER + 1e-3);
        }
        for &v in torture.bulge.0.iter() {
            assert!(v.is_finite());
            assert!(v.abs() <= limits::MAX_TORTURE_BULGE + 1e-3);
        }
        for &v in torture.bend.0.iter() {
            assert!(v.is_finite());
            assert!(v.abs() <= limits::MAX_TORTURE_BEND + 1e-3);
        }
        for &v in torture.s_bend.0.iter() {
            assert!(v.is_finite());
            assert!(v.abs() <= limits::MAX_TORTURE_BEND + 1e-3);
        }
        for &v in torture.shear.0.iter() {
            assert!(v.is_finite());
            assert!(v.abs() <= limits::MAX_TORTURE_SHEAR + 1e-3);
        }
        for cut in [torture.path_cut.0, torture.profile_cut.0] {
            assert!(cut[0].is_finite() && cut[1].is_finite());
            assert!(cut[0] >= 0.0 && cut[1] <= 1.0 && cut[0] <= cut[1]);
        }
        assert!(torture.hollow.0.is_finite());
        assert!(torture.hollow.0 >= 0.0 && torture.hollow.0 <= limits::MAX_HOLLOW + 1e-3);
    } else {
        panic!("sanitize mutated Cuboid into another variant");
    }
}

// ---------------------------------------------------------------------------
// Generator-count cap
// ---------------------------------------------------------------------------

#[test]
fn generator_map_over_cap_is_trimmed() {
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let template = r.generators.get("base_terrain").cloned().unwrap();
    for i in 0..(limits::MAX_GENERATORS * 2) {
        r.generators.insert(format!("extra_{i}"), template.clone());
    }
    r.sanitize();
    assert!(r.generators.len() <= limits::MAX_GENERATORS);
}

// ---------------------------------------------------------------------------
// Default-landing pose (#745)
// ---------------------------------------------------------------------------

#[test]
fn default_landing_clamped_and_definanned() {
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    r.default_landing = Some(DefaultLanding {
        pos: Fp2([f32::NAN, 1.0e9]),
        y: Some(Fp(f32::NEG_INFINITY)),
        yaw_deg: Fp(-90.0),
        ..Default::default()
    });
    r.sanitize();
    let landing = r.default_landing.expect("landing survives sanitise");
    assert_eq!(landing.pos.0[0], 0.0, "NaN position zeroed");
    assert_eq!(landing.pos.0[1], 10_000.0, "oversized position clamped");
    assert_eq!(
        landing.y,
        Some(Fp(0.0)),
        "non-finite height zeroed (every non-finite input maps to 0)"
    );
    assert_eq!(
        landing.yaw_deg,
        Fp(270.0),
        "yaw normalised into [0, 360) via rem_euclid"
    );

    // Non-finite yaw zeroes rather than propagating.
    r.default_landing = Some(DefaultLanding {
        pos: Fp2([0.0, 0.0]),
        y: None,
        yaw_deg: Fp(f32::INFINITY),
        ..Default::default()
    });
    r.sanitize();
    assert_eq!(r.default_landing.unwrap().yaw_deg, Fp(0.0));

    // The arrival camera's pitch (#1777) is kept within the orbit camera's
    // own range (`config::camera`'s pitch limits, -0.3 to 1.54 radians) to
    // the whole degree inside it, and one that is no number keeps the
    // camera's rest.
    for (given, kept) in [
        (12.5, Some(12.5)),
        (95.0, Some(88.0)),
        (-40.0, Some(-17.0)),
        (f32::NAN, None),
        (f32::INFINITY, None),
    ] {
        r.default_landing = Some(DefaultLanding {
            pitch_deg: Some(Fp(given)),
            ..Default::default()
        });
        r.sanitize();
        let pitch = r.default_landing.unwrap().pitch_deg.map(|pitch| pitch.0);
        assert_eq!(pitch, kept, "{given}");
    }
}

// ---------------------------------------------------------------------------
// Inventory record
// ---------------------------------------------------------------------------

#[test]
fn inventory_stash_over_bound_is_trimmed_deterministically() {
    // #841: sanitize's trim point moved from the 50-item gameplay cap
    // (which silently deleted the user's items in alphabet order) to the
    // hostile-PDS DoS backstop - over-cap stashes survive the load and
    // the Inventory UI owns the cap. The trim itself must stay
    // deterministic and lexicographic past the backstop.
    let bound = symbios_overlands::basis::bounds::MAX_INVENTORY_SANITIZE_ITEMS;
    let mut inv = InventoryRecord::default();
    let template = match symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID)
        .generators
        .get("base_terrain")
        .cloned()
    {
        Some(g) => g,
        None => panic!("expected base_terrain in default record"),
    };
    for i in 0..bound + 100 {
        inv.generators
            .insert(format!("slot_{i:04}"), template.clone());
    }
    inv.sanitize();
    assert_eq!(inv.generators.len(), bound);

    // Deterministic lexicographic trim: survivors all come from the front
    // of the sorted key order.
    let mut keys: Vec<String> = inv.generators.keys().cloned().collect();
    keys.sort();
    let last = keys.last().unwrap();
    let first_trimmed = format!("slot_{:04}", bound);
    assert!(
        last.as_str() < first_trimmed.as_str(),
        "lexicographic trim surfaced a key past {first_trimmed}: {last}"
    );
}

// ---------------------------------------------------------------------------
// Sanitise is idempotent.
// ---------------------------------------------------------------------------

#[test]
fn sanitize_is_idempotent_on_a_pathological_record() {
    use symbios_overlands::pds::{BiomeFilter, Fp2, Placement, ScatterBounds};
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    // Same rationale as `scatter_count_clamped_to_max`: target a
    // non-Terrain root so the Scatter survives the eligibility filter
    // and the pathological numeric fields actually get clamped.
    r.generators
        .insert("scatterable".into(), Generator::default_cuboid());
    r.placements.push(Placement::Scatter {
        generator_ref: "scatterable".into(),
        bounds: ScatterBounds::Circle {
            center: Fp2([f32::NAN, f32::NAN]),
            radius: Fp(-1.0),
        },
        count: u32::MAX,
        local_seed: 0,
        biome_filter: BiomeFilter::default(),
        snap_to_terrain: true,
        random_yaw: true,
        avoid_urban: false,
        float_on_water: false,
        naturalness: Default::default(),
    });
    r.sanitize();
    let first: serde_json::Value = serde_json::to_value(&r).unwrap();
    r.sanitize();
    let second: serde_json::Value = serde_json::to_value(&r).unwrap();
    assert_eq!(first, second, "sanitize drift across passes");
}

/// Texture variants whose configs carry explicit integer loop counts
/// (Voronoi cells, grid axes, leaf pairs) used to be passed through
/// the sanitizer untouched. A peer could ship `cell_count: u32::MAX`
/// or `bars_x: u32::MAX` and the procedural texture pipeline would run
/// billions of iterations per pixel, deadlocking
/// `AsyncComputeTaskPool` the moment a scatter landed. This test
/// pins the clamps so a regression at the sanitizer reintroduces
/// the DoS vector immediately.
#[test]
fn texture_loop_counts_are_clamped() {
    use std::collections::HashMap;
    use symbios_overlands::pds::{
        PropMeshType, SovereignAshlarConfig, SovereignIronGrilleConfig, SovereignMaterialSettings,
        SovereignStainedGlassConfig, SovereignTextureConfig, SovereignTwigConfig,
        SovereignWainscotingConfig, SovereignWindowConfig,
    };

    let exploit = u32::MAX;

    let with_texture = |t: SovereignTextureConfig| SovereignMaterialSettings {
        texture: t,
        ..SovereignMaterialSettings::default()
    };

    let mut materials: HashMap<u16, SovereignMaterialSettings> = HashMap::new();
    materials.insert(
        0,
        with_texture(SovereignTextureConfig::StainedGlass(
            SovereignStainedGlassConfig {
                cell_count: exploit,
                ..SovereignStainedGlassConfig::default()
            },
        )),
    );
    materials.insert(
        1,
        with_texture(SovereignTextureConfig::IronGrille(
            SovereignIronGrilleConfig {
                bars_x: exploit,
                bars_y: exploit,
                ..SovereignIronGrilleConfig::default()
            },
        )),
    );
    materials.insert(
        2,
        with_texture(SovereignTextureConfig::Window(SovereignWindowConfig {
            panes_x: exploit,
            panes_y: exploit,
            ..SovereignWindowConfig::default()
        })),
    );
    materials.insert(
        3,
        with_texture(SovereignTextureConfig::Ashlar(SovereignAshlarConfig {
            rows: exploit,
            cols: exploit,
            ..SovereignAshlarConfig::default()
        })),
    );
    materials.insert(
        4,
        with_texture(SovereignTextureConfig::Wainscoting(
            SovereignWainscotingConfig {
                panels_x: exploit,
                panels_y: exploit,
                ..SovereignWainscotingConfig::default()
            },
        )),
    );
    materials.insert(
        5,
        with_texture(SovereignTextureConfig::Twig(SovereignTwigConfig {
            leaf_pairs: exploit,
            ..SovereignTwigConfig::default()
        })),
    );

    let mut lsys = Generator::from_kind(GeneratorKind::LSystem {
        source_code: "omega: F".into(),
        finalization_code: String::new(),
        iterations: 1,
        seed: 0,
        angle: Fp(25.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: None,
        materials,
        prop_mappings: HashMap::<u16, PropMeshType>::new(),
        prop_scale: Fp(1.0),
        mesh_resolution: 8,
    });
    sanitize_generator(&mut lsys);

    let GeneratorKind::LSystem { materials, .. } = &lsys.kind else {
        panic!("sanitize changed LSystem variant");
    };

    // Each bound is now the field's own envelope, tuned upstream beside the
    // genetic operators and the inspector slider, rather than a round number
    // picked here to bound a loop. Every one of these is tighter than the
    // constant it replaces (#1304).
    match &materials[&0].texture {
        SovereignTextureConfig::StainedGlass(s) => assert!(s.cell_count <= 30),
        other => panic!("StainedGlass mutated: {other:?}"),
    }
    match &materials[&1].texture {
        SovereignTextureConfig::IronGrille(g) => {
            assert!(g.bars_x <= 12 && g.bars_y <= 12);
        }
        other => panic!("IronGrille mutated: {other:?}"),
    }
    match &materials[&2].texture {
        SovereignTextureConfig::Window(w) => {
            assert!(w.panes_x <= 16 && w.panes_y <= 16);
        }
        other => panic!("Window mutated: {other:?}"),
    }
    match &materials[&3].texture {
        SovereignTextureConfig::Ashlar(a) => assert!(a.rows <= 8 && a.cols <= 6),
        other => panic!("Ashlar mutated: {other:?}"),
    }
    match &materials[&4].texture {
        SovereignTextureConfig::Wainscoting(w) => {
            assert!(w.panels_x <= 4 && w.panels_y <= 4);
        }
        other => panic!("Wainscoting mutated: {other:?}"),
    }
    match &materials[&5].texture {
        SovereignTextureConfig::Twig(t) => assert!(t.leaf_pairs <= 8),
        other => panic!("Twig mutated: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// String handling on the wire (#1205)
// ---------------------------------------------------------------------------

/// A CJK string whose `cap`-th byte falls mid-character: every char is
/// 3 bytes, so a cap that is not a multiple of 3 splits one.
fn straddling_cjk(cap: usize) -> String {
    let s = "あ".repeat(cap / 3 + 2);
    assert!(!s.is_char_boundary(cap), "fixture must straddle the cap");
    s
}

/// Regression for finding 356 (#1205): a road `theme_override` whose 64th
/// byte lands inside a kanji used to hit `String::truncate`'s boundary
/// panic on every peer that received the room. Sequence: owner names a
/// lot theme in CJK → peer receives `RoomStateUpdate` → `sanitize`.
#[test]
fn road_theme_override_straddling_the_cap_does_not_panic() {
    use symbios_overlands::pds::generator::RoadConfig;
    let cap = limits::MAX_LOT_THEME_OVERRIDE_BYTES;
    let mut road = RoadConfig::default();
    road.lots.theme_override = straddling_cjk(cap);
    let mut generator = Generator {
        kind: GeneratorKind::RoadNetwork(road),
        ..Default::default()
    };
    sanitize_generator(&mut generator);
    let GeneratorKind::RoadNetwork(road) = &generator.kind else {
        panic!("variant changed");
    };
    assert!(road.lots.theme_override.len() <= cap);
    assert!(
        road.lots
            .theme_override
            .is_char_boundary(road.lots.theme_override.len())
    );
    assert!(
        road.lots.theme_override.starts_with('あ'),
        "the prefix must survive the cut"
    );
}

/// Regression for finding 356 (#1205), audio half: an instrument id and
/// an event's `instrument_id` sitting mid-character on the byte cap. Both
/// run on every inbound node via `node.audio.sanitize()`.
#[test]
fn audio_ids_straddling_the_cap_do_not_panic() {
    use symbios_overlands::pds::audio::{
        SovereignAudioConfig, SovereignEvent, SovereignInstrument, SovereignSequenceRecipe,
        SovereignTrack,
    };
    let cap = symbios_overlands::pds::sanitize::MAX_INSTRUMENT_ID_BYTES;
    let id = straddling_cjk(cap);
    let recipe = SovereignSequenceRecipe {
        instruments: vec![SovereignInstrument {
            id: id.clone(),
            ..Default::default()
        }],
        tracks: vec![SovereignTrack {
            events: vec![SovereignEvent {
                instrument_id: id,
                ..Default::default()
            }],
        }],
        ..Default::default()
    };
    let mut generator = Generator {
        audio: SovereignAudioConfig::Sequence { recipe },
        ..Default::default()
    };
    sanitize_generator(&mut generator);
    let SovereignAudioConfig::Sequence { recipe } = &generator.audio else {
        panic!("variant changed");
    };
    for s in [
        &recipe.instruments[0].id,
        &recipe.tracks[0].events[0].instrument_id,
    ] {
        assert!(s.len() <= cap);
        assert!(s.is_char_boundary(s.len()));
        assert!(s.starts_with('あ'));
    }
}

/// Regression for finding 367 (#1205): a generator key past the shared
/// name cap is cut on a char boundary - never dropped - and every
/// placement and trait entry that named it follows the rename.
#[test]
fn room_generator_keys_are_cut_and_placements_follow() {
    let cap = limits::MAX_GENERATOR_NAME_CHARS;
    let long = "あ".repeat(cap + 5);
    let cut = "あ".repeat(cap);
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    r.generators.insert(long.clone(), Generator::default());
    r.placements.push(Placement::Absolute {
        generator_ref: long.clone(),
        transform: Default::default(),
        snap_to_terrain: true,
        avoid_water: false,
        avoid_water_clearance: Fp(0.0),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    });
    r.traits.insert(long.clone(), vec!["sensor".to_owned()]);
    r.sanitize();
    assert!(
        r.generators.contains_key(&cut),
        "key must be cut, not dropped"
    );
    assert!(!r.generators.contains_key(&long));
    assert!(
        r.placements.iter().any(|p| matches!(
            p,
            Placement::Absolute { generator_ref, .. } if generator_ref == &cut
        )),
        "the placement must follow its generator's new name"
    );
    assert_eq!(r.traits.get(&cut).map(Vec::len), Some(1));
    assert!(!r.traits.contains_key(&long));
}

/// Regression for finding 366 (#1205): invisible characters are stripped
/// from a record's generator keys on load, so two rows can no longer paint
/// as twins; the lexicographically first claimant of a collided name
/// survives on every peer.
#[test]
fn room_generator_keys_lose_invisible_characters_deterministically() {
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    r.generators.insert("Tree".to_owned(), Generator::default());
    r.generators
        .insert("Tree\u{200B}".to_owned(), Generator::default());
    r.generators
        .insert("Rock\u{202E}".to_owned(), Generator::default());
    r.generators
        .insert("\u{200B}".to_owned(), Generator::default());
    r.placements.push(Placement::Scatter {
        generator_ref: "Rock\u{202E}".to_owned(),
        bounds: Default::default(),
        count: 1,
        local_seed: 0,
        biome_filter: Default::default(),
        snap_to_terrain: true,
        random_yaw: true,
        avoid_urban: false,
        float_on_water: false,
        naturalness: Default::default(),
    });
    r.sanitize();
    assert!(r.generators.contains_key("Tree"));
    assert!(r.generators.contains_key("Rock"));
    assert!(
        !r.generators
            .keys()
            .any(|k| k.chars().any(|c| c == '\u{200B}' || c == '\u{202E}'))
    );
    assert!(!r.generators.contains_key(""));
    assert!(r.placements.iter().any(|p| matches!(
        p,
        Placement::Scatter { generator_ref, .. } if generator_ref == "Rock"
    )));
}

// ---------------------------------------------------------------------------
// Node spin (#1604)
// ---------------------------------------------------------------------------

fn turning() -> Option<symbios_overlands::pds::Spin> {
    Some(symbios_overlands::pds::Spin::about(
        [0.0, 0.0, 1.0],
        symbios_overlands::pds::SpinTerm::Constant { rate: Fp(30.0) },
    ))
}

/// A turning Terrain root would carry a whole region round its origin, and
/// Water and roads are laid in the world's own terms: their spins go. Every
/// other kind keeps its own, clamped.
#[test]
fn spin_comes_off_the_kinds_that_anchor_a_world_and_stays_on_the_rest() {
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let root = r
        .generators
        .get_mut("base_terrain")
        .expect("a seeded region has a terrain root");
    root.spin = turning();
    let water = root
        .children
        .iter_mut()
        .find(|c| matches!(c.kind, GeneratorKind::Water { .. }))
        .expect("a seeded region has water");
    water.spin = turning();
    let mut prop = Generator::default_cuboid();
    prop.spin = turning();
    r.generators.insert("prop".into(), prop);
    r.sanitize();

    let root = &r.generators["base_terrain"];
    assert!(root.spin.is_none(), "the region stays where it is");
    assert!(
        root.children
            .iter()
            .filter(|c| matches!(c.kind, GeneratorKind::Water { .. }))
            .all(|c| c.spin.is_none()),
        "water lies flat"
    );
    assert_eq!(r.generators["prop"].spin, turning(), "a part turns");
}

/// A spin whose every term was dropped is no spin: written as none, so the
/// record carries no empty `spin` key.
#[test]
fn a_spin_with_no_terms_is_written_as_none() {
    let mut g = Generator::default_cuboid();
    g.spin = Some(symbios_overlands::pds::Spin::default());
    sanitize_generator(&mut g);
    assert!(g.spin.is_none());
    let wire = serde_json::to_string(&g).expect("serialise");
    assert!(!wire.contains("spin"), "{wire}");
}

// ---------------------------------------------------------------------------
// Node slide and swell (#1935)
// ---------------------------------------------------------------------------

fn sliding() -> Option<symbios_overlands::pds::Slide> {
    Some(symbios_overlands::pds::Slide::along(
        [0.0, 1.0, 0.0],
        symbios_overlands::pds::SlideTerm::fresh("Swing").expect("offered"),
    ))
}

fn swelling() -> Option<symbios_overlands::pds::Swell> {
    Some(symbios_overlands::pds::Swell::even(
        symbios_overlands::pds::SwellTerm::fresh("Swing").expect("offered"),
    ))
}

/// A slide or a swell would carry a Terrain root's region, its water or its
/// roads as far as a spin would: both go from those kinds, as a spin does,
/// and stay on every other.
#[test]
fn slide_and_swell_come_off_the_kinds_that_anchor_a_world_and_stay_on_the_rest() {
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let root = r
        .generators
        .get_mut("base_terrain")
        .expect("a seeded region has a terrain root");
    root.slide = sliding();
    root.swell = swelling();
    let water = root
        .children
        .iter_mut()
        .find(|c| matches!(c.kind, GeneratorKind::Water { .. }))
        .expect("a seeded region has water");
    water.slide = sliding();
    water.swell = swelling();
    let mut prop = Generator::default_cuboid();
    prop.slide = sliding();
    prop.swell = swelling();
    r.generators.insert("prop".into(), prop);
    r.sanitize();

    let root = &r.generators["base_terrain"];
    assert!(root.slide.is_none() && root.swell.is_none());
    assert!(
        root.children
            .iter()
            .filter(|c| matches!(c.kind, GeneratorKind::Water { .. }))
            .all(|c| c.slide.is_none() && c.swell.is_none()),
        "water lies still"
    );
    assert_eq!(r.generators["prop"].slide, sliding(), "a part slides");
    assert_eq!(r.generators["prop"].swell, swelling(), "a part swells");
}

/// A slide or a swell whose every term was dropped is none, and the record
/// carries no empty key; a hostile one is clamped in a room as its own
/// sanitiser clamps it.
#[test]
fn a_slide_or_swell_with_no_terms_is_written_as_none() {
    let mut g = Generator::default_cuboid();
    g.slide = Some(symbios_overlands::pds::Slide::default());
    g.swell = Some(symbios_overlands::pds::Swell::default());
    sanitize_generator(&mut g);
    assert!(g.slide.is_none() && g.swell.is_none());
    let wire = serde_json::to_string(&g).expect("serialise");
    assert!(!wire.contains("slide") && !wire.contains("swell"), "{wire}");

    let mut far = Generator::default_cuboid();
    far.slide = Some(symbios_overlands::pds::Slide::along(
        [0.0, 1.0, 0.0],
        symbios_overlands::pds::SlideTerm::Bounce {
            height: Fp(1e6),
            period: Fp(0.0),
            phase: Fp(0.0),
        },
    ));
    sanitize_generator(&mut far);
    assert_eq!(
        far.slide.expect("still a slide").terms,
        vec![symbios_overlands::pds::SlideTerm::Bounce {
            height: Fp(limits::MAX_PRIM_DIM_M),
            period: Fp(limits::MIN_SWING_PERIOD_S),
            phase: Fp(0.0),
        }],
        "a room's ceiling on a part's size"
    );
}

// ---------------------------------------------------------------------------
// The play kit's pieces (#1987)
// ---------------------------------------------------------------------------

/// A hostile zone and collectible, as a room carries them: every field held
/// to its bound, a cylinder given one spelling, names cleaned and cut, and a
/// second pass the fixed point.
#[test]
fn play_pieces_are_clamped_and_settle() {
    use symbios_overlands::pds::{
        CollectibleParams, CollectibleToken, ZoneLook, ZoneParams, ZoneRole, ZoneShape,
        ZoneVehicles,
    };
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    r.generators.insert(
        "gate".into(),
        Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            shape: ZoneShape::Cylinder,
            size: Fp3([f32::INFINITY, -4.0, 1.0]),
            role: ZoneRole::Gate,
            order: 0,
            course: format!("\u{202D}{}\u{0007}", "Rennbahn ".repeat(10)),
            vehicles: ZoneVehicles::Foot,
            look: ZoneLook::Frame,
            ..ZoneParams::default()
        })),
    );
    r.generators.insert(
        "coin".into(),
        Generator::from_kind(GeneratorKind::Collectible(CollectibleParams {
            hunt: "\u{200B}\u{200E}".into(),
            token: CollectibleToken::Coin,
            tint: Fp3([-1.0, f32::NAN, 0.5]),
            ..CollectibleParams::default()
        })),
    );
    r.sanitize();

    let GeneratorKind::Zone(zone) = &r.generators["gate"].kind else {
        panic!("a zone stays a zone");
    };
    assert_eq!(
        zone.size,
        Fp3([6.0, limits::MIN_ZONE_SIDE_M, 6.0]),
        "a non-finite side takes its default, a negative one the floor, a \
         cylinder's depth its diameter"
    );
    assert_eq!(zone.order, 1);
    assert_eq!(zone.course.chars().count(), limits::MAX_PLAY_NAME_CHARS);
    assert!(zone.course.starts_with("Rennbahn"), "{:?}", zone.course);
    assert!(!zone.course.ends_with(' '), "{:?}", zone.course);

    let GeneratorKind::Collectible(piece) = &r.generators["coin"].kind else {
        panic!("a collectible stays a collectible");
    };
    assert_eq!(piece.hunt, "", "nothing visible is no hunt");
    assert!(piece.is_inert());
    assert_eq!(piece.tint, Fp3([0.0, 1.0, 0.5]));

    let once = r.generators.clone();
    r.sanitize();
    assert_eq!(r.generators, once, "a second pass changes nothing");
}

/// The avatar rule: a body never carries a course's gate or a hunt's token
/// into another world. Both become plain boxes, their decoration kept;
/// room content keeps them.
#[test]
fn play_pieces_become_plain_boxes_in_an_avatar() {
    use symbios_overlands::pds::{CollectibleParams, ZoneParams, sanitize_avatar_visuals};
    let mut zone = Generator::from_kind(GeneratorKind::Zone(ZoneParams {
        course: "Loop".into(),
        ..ZoneParams::default()
    }));
    zone.children
        .push(Generator::from_kind(GeneratorKind::Collectible(
            CollectibleParams {
                hunt: "Coins".into(),
                ..CollectibleParams::default()
            },
        )));
    zone.children[0]
        .children
        .push(Generator::from_kind(GeneratorKind::Sphere {
            radius: Fp(0.5),
            resolution: 3,
            common: PrimCommon::default(),
        }));

    let mut room = zone.clone();
    sanitize_generator(&mut room);
    assert!(matches!(room.kind, GeneratorKind::Zone(_)));
    assert!(matches!(
        room.children[0].kind,
        GeneratorKind::Collectible(_)
    ));

    let mut avatar = zone;
    sanitize_avatar_visuals(&mut avatar);
    assert!(matches!(avatar.kind, GeneratorKind::Cuboid { .. }));
    assert!(matches!(
        avatar.children[0].kind,
        GeneratorKind::Cuboid { .. }
    ));
    assert!(
        matches!(
            avatar.children[0].children[0].kind,
            GeneratorKind::Sphere { .. }
        ),
        "the decoration under them is kept"
    );
}

// ---------------------------------------------------------------------------
// A game's rules (#2019)
// ---------------------------------------------------------------------------

/// A hostile game, as a room carries it: every count cut to its cap
/// keeping the first, every name and message cleaned and cut, the counts
/// clamped, a meaningless `wrong` kept, and a second pass the fixed point.
#[test]
fn a_game_is_held_to_its_bounds_and_settles() {
    use symbios_overlands::pds::{
        EnteredParts, GameParts, GateParts, HuntParts, MessageParts, PieceParts, Rule, RuleAction,
        RuleTrigger, RulesParams, StartTimerParts, TimerParts,
    };
    let piece = |name: String| {
        RuleAction::Show(PieceParts {
            piece: name,
            ..Default::default()
        })
    };
    let long_key = "k".repeat(limits::MAX_GENERATOR_NAME_CHARS + 10);
    let mut first = Rule::new(
        RuleTrigger::Entered(EnteredParts {
            areas: (0..limits::MAX_RULE_AREAS + 4)
                .map(|i| format!(" \u{200B}plate {i}"))
                .collect(),
            ..Default::default()
        }),
        (0..limits::MAX_RULE_ACTIONS + 3)
            .map(|i| piece(format!("lamp {i}\u{202E}")))
            .collect(),
    );
    first.wrong = (0..limits::MAX_RULE_ACTIONS + 1)
        .map(|_| {
            RuleAction::Message(MessageParts {
                text: format!("\u{2066} {} \u{0007}", "Wrong plate! ".repeat(20)),
                ..Default::default()
            })
        })
        .collect();
    first.then[0] = piece(long_key.clone());
    let mut rules = vec![first];
    rules.push(Rule::new(
        RuleTrigger::GatePassed(GateParts {
            course: format!("\u{202D}{}", "Lava Run ".repeat(8)),
            gate: Some(99),
            ..Default::default()
        }),
        vec![
            RuleAction::StartTimer(StartTimerParts {
                timer: " Escape\u{200B} ".into(),
                seconds: 0,
                ..Default::default()
            }),
            RuleAction::StartOver(GameParts {
                game: "\u{200E}".into(),
                ..Default::default()
            }),
        ],
    ));
    rules.push(Rule::new(
        RuleTrigger::HuntCompleted(HuntParts {
            hunt: " Seeds\t".into(),
            ..Default::default()
        }),
        vec![RuleAction::StopTimer(TimerParts {
            timer: "Escape".into(),
            ..Default::default()
        })],
    ));
    while rules.len() < limits::MAX_RULES_PER_GAME + 5 {
        rules.push(rules[2].clone());
    }
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    r.generators.insert(
        "Tower".into(),
        Generator::from_kind(GeneratorKind::Rules(RulesParams {
            rules,
            ..Default::default()
        })),
    );
    r.sanitize();

    let GeneratorKind::Rules(game) = &r.generators["Tower"].kind else {
        panic!("a game stays a game");
    };
    assert_eq!(
        game.rules.len(),
        limits::MAX_RULES_PER_GAME,
        "the first kept"
    );
    let first = &game.rules[0];
    let areas = first.when.areas();
    assert_eq!(areas.len(), limits::MAX_RULE_AREAS);
    assert_eq!(areas[0], "plate 0", "cleaned as a key is");
    assert_eq!(first.then.len(), limits::MAX_RULE_ACTIONS);
    assert_eq!(
        first.then[0].piece().map(|name| name.chars().count()),
        Some(limits::MAX_GENERATOR_NAME_CHARS),
        "capped as a key is"
    );
    assert_eq!(first.then[1].piece(), Some("lamp 1"));
    assert_eq!(first.wrong.len(), limits::MAX_RULE_ACTIONS);
    assert!(
        !first.when.is_order(),
        "a `wrong` on an entry of any area is kept all the same"
    );
    let RuleAction::Message(message) = &first.wrong[0] else {
        panic!("a message stays a message");
    };
    assert_eq!(message.text.chars().count(), limits::MAX_RULE_TEXT_CHARS);
    assert!(
        message.text.starts_with("Wrong plate!"),
        "{:?}",
        message.text
    );
    assert!(!message.text.ends_with(' '), "{:?}", message.text);

    let RuleTrigger::GatePassed(gate) = &game.rules[1].when else {
        panic!("a gate stays a gate");
    };
    assert_eq!(gate.gate, Some(limits::MAX_GATE_ORDER));
    assert_eq!(
        gate.course, "Lava Run Lava Run Lava Run Lava",
        "cut to the cap, and the space the cut left last trimmed"
    );
    let RuleAction::StartTimer(timer) = &game.rules[1].then[0] else {
        panic!("a timer stays a timer");
    };
    assert_eq!(timer.timer, "Escape");
    assert_eq!(timer.seconds, limits::MIN_RULE_TIMER_S);
    assert_eq!(
        game.rules[1].then[1].game(),
        Some(""),
        "nothing visible is no name"
    );
    assert_eq!(game.rules[2].when.hunt(), Some("Seeds"));

    let once = r.generators.clone();
    r.sanitize();
    assert_eq!(r.generators, once, "a second pass changes nothing");
    let wire = serde_json::to_string(&r).expect("writes");
    let mut back: RoomRecord = serde_json::from_str(&wire).expect("reads");
    back.sanitize();
    assert_eq!(back.generators, once, "and peers hold what the owner holds");
}

/// The avatar rule: a body never carries a game's rules into another world.
/// It becomes a plain box there, its children kept; room content keeps it.
#[test]
fn a_game_becomes_a_plain_box_in_an_avatar() {
    use symbios_overlands::pds::{RulesParams, sanitize_avatar_visuals};
    let mut game = Generator::from_kind(GeneratorKind::Rules(RulesParams::default()));
    game.children
        .push(Generator::from_kind(GeneratorKind::default_cuboid()));
    let mut room = game.clone();
    sanitize_generator(&mut room);
    assert!(matches!(room.kind, GeneratorKind::Rules(_)));
    let mut avatar = game;
    sanitize_avatar_visuals(&mut avatar);
    assert!(matches!(avatar.kind, GeneratorKind::Cuboid { .. }));
    assert_eq!(avatar.children.len(), 1, "its children are kept");
}

/// A key the sanitiser renames (#1205) carries the rules that name it: each
/// `piece`, `areas` entry, `area` and `game` - the game's own name among
/// them - follows, in a game at the root and one nested in another item,
/// while a name that was clean already is left alone.
#[test]
fn a_sanitiser_rename_is_carried_into_rule_references() {
    use symbios_overlands::pds::{
        AreaParts, EnteredParts, GameParts, PieceParts, Rule, RuleAction, RuleTrigger, RulesParams,
    };
    let game = |lamp: &str, plate: &str, door: &str, tower: &str| RulesParams {
        rules: vec![Rule::new(
            RuleTrigger::Entered(EnteredParts {
                areas: vec![plate.into(), "other".into()],
                ..Default::default()
            }),
            vec![
                RuleAction::Show(PieceParts {
                    piece: lamp.into(),
                    ..Default::default()
                }),
                RuleAction::MoveTo(AreaParts {
                    area: door.into(),
                    ..Default::default()
                }),
                RuleAction::StartOver(GameParts {
                    game: tower.into(),
                    ..Default::default()
                }),
            ],
        )],
        ..Default::default()
    };
    let dirty = ("lamp\u{200B}", "plate\u{202E}", " door", "Tower\u{2066}");
    let mut r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    for key in [dirty.0, dirty.1, dirty.2] {
        r.generators.insert(
            key.into(),
            Generator::from_kind(GeneratorKind::default_cuboid()),
        );
    }
    r.generators.insert(
        dirty.3.into(),
        Generator::from_kind(GeneratorKind::Rules(game(
            dirty.0, dirty.1, dirty.2, dirty.3,
        ))),
    );
    let mut holder = Generator::from_kind(GeneratorKind::default_cuboid());
    holder
        .children
        .push(Generator::from_kind(GeneratorKind::Rules(game(
            dirty.0, dirty.1, dirty.2, dirty.3,
        ))));
    r.generators.insert("holder".into(), holder);
    r.sanitize();

    for key in ["lamp", "plate", "door", "Tower"] {
        assert!(r.generators.contains_key(key), "{key} renamed");
    }
    let clean = game("lamp", "plate", "door", "Tower");
    assert_eq!(
        r.generators["Tower"].kind,
        GeneratorKind::Rules(clean.clone())
    );
    assert_eq!(
        r.generators["holder"].children[0].kind,
        GeneratorKind::Rules(clean)
    );
}
