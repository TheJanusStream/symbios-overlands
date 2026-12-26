//! Integration tests for the `RoomRecord` wire format and default recipe.
//!
//! These tests guard the DAG-CBOR and JSON invariants that the ATProto PDS
//! relies on - every `f32` is encoded as fixed-point `i32`, every `u64` as
//! a string, and the default recipe deserialises back into itself.

use symbios_overlands::pds::{
    BiomeFilter, DefaultLanding, Fp, Fp2, Fp3, GeneratorKind, Placement, RoomRecord, ScatterBounds,
    WaterRelation,
};

const TEST_DID: &str = "did:plc:z5yhcebtrvzblrojezn6pjgi";

// ---------------------------------------------------------------------------
// Regression guards carried over from the original inline unit tests.
// ---------------------------------------------------------------------------

/// Regression guard for issue #58: 64-bit seeds must serialize as JSON
/// strings, not numbers. Numeric form would round-trip through `f64` in
/// most parsers (including the ones in front of ATProto PDSes), losing
/// precision above `2^53` and triggering `500 InternalServerError`
/// from the DAG-CBOR encoder. The default DID-derived terrain seed
/// is FNV-1a 64-bit, which routinely lands well above the safe range.
#[test]
fn u64_seeds_serialize_as_strings() {
    let r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let json = serde_json::to_string(&r).expect("serialise");
    assert!(
        json.contains("\"seed\":\""),
        "terrain seed must be a string in JSON, got: {json}"
    );
    let back: RoomRecord = serde_json::from_str(&json).expect("deserialise");
    let original_seed = match r.generators.get("base_terrain").map(|g| &g.kind) {
        Some(GeneratorKind::Terrain(cfg)) => cfg.seed,
        _ => panic!("expected base_terrain"),
    };
    let round_seed = match back.generators.get("base_terrain").map(|g| &g.kind) {
        Some(GeneratorKind::Terrain(cfg)) => cfg.seed,
        _ => panic!("expected base_terrain"),
    };
    assert_eq!(original_seed, round_seed);
}

/// Regression guard for issue #48: a `RoomRecord` serialised via serde
/// must contain zero JSON floating-point literals. DAG-CBOR forbids
/// floats and the PDS returns `400 InvalidRequest` when it sees one,
/// so any future field that forgets its `Fp*` wrapper will be caught
/// here. Scans for a digit-dot-digit pattern so the test doesn't
/// false-positive on the `$type` string sigil.
#[test]
fn default_record_serialises_without_floats() {
    let mut record = symbios_overlands::seeded_defaults::build_room_for_did("did:plc:test");
    record.environment.sun_color = Fp3([0.98, 0.95, 0.82]);
    if let Some(g) = record.generators.get_mut("base_water")
        && let GeneratorKind::Water { surface } = &mut g.kind
    {
        // Introduce a non-trivial Fp value on the surface to keep the
        // regression covering Water's serialised float-shape - the
        // standalone `level_offset` field was retired (the placement
        // transform's Y now anchors vertical position), so we pin a
        // distinctive value on a remaining Fp field instead.
        surface.wave_scale = Fp(2.5);
    }
    record.placements.push(Placement::Scatter {
        generator_ref: "base_terrain".to_string(),
        bounds: ScatterBounds::Circle {
            center: Fp2([10.5, -3.25]),
            radius: Fp(7.75),
        },
        count: 4,
        local_seed: 42,
        biome_filter: BiomeFilter {
            biomes: vec![0, 2],
            water: WaterRelation::Above,
        },
        snap_to_terrain: true,
        random_yaw: true,
        avoid_urban: false,
        float_on_water: false,
        naturalness: Default::default(),
    });

    assert_no_floats(&record);
}

// ---------------------------------------------------------------------------
// Extended record-level coverage.
// ---------------------------------------------------------------------------

/// A newly synthesised homeworld must round-trip through JSON with the
/// same structural shape - otherwise the "Load from PDS" button would
/// silently mutate the record on every fetch. Compared as `Value` because
/// the record carries `HashMap` fields whose iteration order is SipHash-
/// randomised per map.
#[test]
fn default_record_round_trips_through_json() {
    let original = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let json = serde_json::to_string(&original).expect("serialise");
    let back: RoomRecord = serde_json::from_str(&json).expect("deserialise");
    let original_v: serde_json::Value = serde_json::to_value(&original).unwrap();
    let back_v: serde_json::Value = serde_json::to_value(&back).unwrap();
    assert_eq!(
        original_v, back_v,
        "default record must round-trip without drift"
    );
}

/// The #745 default-landing pose: `None` is elided from the wire (so
/// pre-#745 records and readers are byte-identical), a configured pose
/// round-trips through the fixed-point encoding in both the drop-pin
/// (`y: None`) and explicit-height forms, and - because it rides the same
/// no-floats contract as every other field - the serialized form must not
/// introduce a JSON float.
#[test]
fn default_landing_elides_none_and_round_trips() {
    let mut record = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    // Owners can clear the pose; a cleared pose must vanish from the wire
    // so pre-#745 readers see a byte-identical record.
    record.default_landing = None;
    let json = serde_json::to_string(&record).expect("serialise");
    assert!(
        !json.contains("default_landing"),
        "None landing must be elided from the wire"
    );

    for landing in [
        DefaultLanding {
            pos: Fp2([12.5, -30.0]),
            y: None,
            yaw_deg: Fp(135.0),
            ..Default::default()
        },
        DefaultLanding {
            pos: Fp2([-4.25, 8.75]),
            y: Some(Fp(42.5)),
            yaw_deg: Fp(0.0),
            ..Default::default()
        },
        // A seeded viewpoint's (#1777): the arrival camera's pitch, and a
        // landing that walks off water and steep ground.
        DefaultLanding {
            pos: Fp2([88.0, -61.5]),
            y: None,
            yaw_deg: Fp(213.5),
            pitch_deg: Some(Fp(12.5)),
            avoid_water: true,
        },
    ] {
        record.default_landing = Some(landing);
        let json = serde_json::to_string(&record).expect("serialise");
        let back: RoomRecord = serde_json::from_str(&json).expect("deserialise");
        assert_eq!(
            back.default_landing,
            Some(landing),
            "landing must round-trip exactly (values chosen on the 1/10_000 grid)"
        );
        assert_no_floats(&record);
    }

    // Legacy record without the key decodes to None.
    let mut value: serde_json::Value = serde_json::to_value(&record).unwrap();
    value.as_object_mut().unwrap().remove("default_landing");
    let back: RoomRecord = serde_json::from_value(value).expect("legacy record must decode");
    assert!(back.default_landing.is_none());
}

/// Every seeded room carries a social gateway (#747) - a placed
/// `social_gateway` generator whose tree contains exactly one Gateway
/// zone - and a drop-pin default landing on the gate's forecourt (#774):
/// clear of the spawn scatter, in front of the gate (closer to origin),
/// on the same bearing.
#[test]
fn default_record_carries_social_gateway_and_landing() {
    let r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let gate = r
        .generators
        .get("social_gateway")
        .expect("seeded rooms place a social gateway");
    fn count_zones(node: &symbios_overlands::pds::Generator) -> usize {
        let own = matches!(node.kind, GeneratorKind::Gateway { .. }) as usize;
        own + node.children.iter().map(count_zones).sum::<usize>()
    }
    assert_eq!(count_zones(gate), 1, "exactly one walk-in zone");

    let gate_xz = r
        .placements
        .iter()
        .find_map(|p| match p {
            Placement::Absolute {
                generator_ref,
                transform,
                ..
            } if generator_ref == "social_gateway" => {
                Some([transform.translation.0[0], transform.translation.0[2]])
            }
            _ => None,
        })
        .expect("gateway generator must be placed");

    let landing = r.default_landing.expect("seeded landing configured");
    assert!(
        landing.y.is_none(),
        "seeded landing is drop-pin (height from heightmap)"
    );
    let landing_xz = landing.pos.0;
    let landing_dist = (landing_xz[0].powi(2) + landing_xz[1].powi(2)).sqrt();
    let gate_dist = (gate_xz[0].powi(2) + gate_xz[1].powi(2)).sqrt();

    // Clears the ±5 m spawn-scatter square.
    assert!(
        landing_dist > 5.0,
        "landing inside spawn scatter: {landing_dist}m"
    );
    // In front of the gate (closer to the origin) - visitors step out and
    // walk toward the gate and the settlement beyond it.
    assert!(
        gate_dist > landing_dist,
        "landing not in front of the gate ({landing_dist}m vs {gate_dist}m)"
    );
    // On the same bearing from the origin (the forecourt axis).
    let cross = (landing_xz[0] * gate_xz[1] - landing_xz[1] * gate_xz[0]).abs();
    let sin_angle = cross / (landing_dist * gate_dist).max(1e-6);
    assert!(
        sin_angle < 0.02,
        "landing off the gate bearing (sin {sin_angle})"
    );

    // Settlement themes anchor the gate to the landmark's approach: the
    // gate is a gatehouse on the origin→landmark ray, closer to origin
    // than the landmark (#774). (Road-growing themes have no `landmark`
    // placement and use the central fallback - this arm is then skipped.)
    if let Some(landmark_xz) = r.placements.iter().find_map(|p| match p {
        Placement::Absolute {
            generator_ref,
            transform,
            ..
        } if generator_ref == "landmark" => {
            Some([transform.translation.0[0], transform.translation.0[2]])
        }
        _ => None,
    }) {
        let landmark_dist = (landmark_xz[0].powi(2) + landmark_xz[1].powi(2)).sqrt();
        assert!(
            gate_dist < landmark_dist,
            "gate not in front of the landmark ({gate_dist}m vs {landmark_dist}m)"
        );
        let cross = (gate_xz[0] * landmark_xz[1] - gate_xz[1] * landmark_xz[0]).abs();
        let sin_angle = cross / (gate_dist * landmark_dist).max(1e-6);
        assert!(
            sin_angle < 0.02,
            "gate off the landmark bearing (sin {sin_angle})"
        );
    }
}

/// Two different DIDs produce different default recipes - the DID-keyed
/// FNV hash drives the terrain seed and avatar palette, so every player's
/// fresh homeworld is recognisably their own.
#[test]
fn default_records_diverge_across_dids() {
    let a = symbios_overlands::seeded_defaults::build_room_for_did("did:plc:alice");
    let b = symbios_overlands::seeded_defaults::build_room_for_did("did:plc:bob");
    let seed_of = |r: &RoomRecord| match r.generators.get("base_terrain").map(|g| &g.kind) {
        Some(GeneratorKind::Terrain(cfg)) => cfg.seed,
        _ => panic!("expected base_terrain"),
    };
    assert_ne!(seed_of(&a), seed_of(&b));
}

/// Same DID → same record every time. Remote peers rebuild the terrain
/// locally from the owner's DID, so any non-determinism in
/// `default_for_did` would desynchronise the shared reality. Compared as
/// `Value` because HashMap iteration order is per-map randomised.
#[test]
fn default_record_is_deterministic() {
    let a = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let b = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let a_v: serde_json::Value = serde_json::to_value(&a).unwrap();
    let b_v: serde_json::Value = serde_json::to_value(&b).unwrap();
    assert_eq!(a_v, b_v);
}

/// Every placement-type variant (Absolute / Scatter / Grid) must
/// round-trip without losing fields. Regression guard for the
/// `#[serde(default)]` fields added over time (`snap_to_terrain`,
/// `random_yaw`, `biome_filter`).
#[test]
fn every_placement_variant_round_trips() {
    use symbios_overlands::pds::TransformData;

    let mut record = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    record.placements.push(Placement::Absolute {
        generator_ref: "base_terrain".into(),
        transform: TransformData::default(),
        snap_to_terrain: false,
        avoid_water: false,
        avoid_water_clearance: Fp(0.0),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    });
    record.placements.push(Placement::Scatter {
        generator_ref: "base_terrain".into(),
        bounds: ScatterBounds::Rect {
            center: Fp2([1.0, 2.0]),
            extents: Fp2([10.0, 10.0]),
            rotation: Fp(0.25),
        },
        count: 7,
        local_seed: 999,
        biome_filter: BiomeFilter {
            biomes: vec![2, 3],
            water: WaterRelation::Below,
        },
        snap_to_terrain: true,
        random_yaw: false,
        avoid_urban: false,
        float_on_water: false,
        naturalness: Default::default(),
    });
    record.placements.push(Placement::Grid {
        generator_ref: "base_terrain".into(),
        transform: TransformData::default(),
        counts: [3, 1, 3],
        gaps: Fp3([2.0, 0.0, 2.0]),
        snap_to_terrain: true,
        random_yaw: true,
    });

    let json = serde_json::to_string(&record).expect("serialise");
    let back: RoomRecord = serde_json::from_str(&json).expect("deserialise");
    assert_eq!(back.placements.len(), record.placements.len());
    assert_no_floats(&back);
}

/// #1506: a client built before `solid_meshes` reads a node that carries
/// it - the Shape node's decoder ignores a key it does not know, as it
/// ignores a key from any later build - and draws it with no collider,
/// rather than refusing the record.
#[test]
fn a_shape_node_reads_past_a_key_it_does_not_know() {
    let node = |extra: Option<(&str, serde_json::Value)>| {
        let mut wire = serde_json::json!({
            "$type": "network.symbios.gen.shape",
            "grammar_source": "Lot --> Extrude(2) I(\"Wall\")",
            "root_rule": "Lot",
            "footprint": [40_000, 0, 40_000],
            "seed": "7",
        });
        if let Some((key, value)) = extra {
            wire[key] = value;
        }
        serde_json::from_value::<symbios_overlands::pds::Generator>(wire).expect("the node reads")
    };
    let plain = node(None);
    assert_eq!(
        node(Some((
            "a_key_from_a_later_build",
            serde_json::json!(["Wall"])
        ))),
        plain
    );
    let solid = node(Some(("solid_meshes", serde_json::json!(["Wall"]))));
    let GeneratorKind::Shape { solid_meshes, .. } = &solid.kind else {
        panic!("a Shape node: {solid:?}");
    };
    assert_eq!(solid_meshes, &["Wall".to_string()]);
}

/// A `GeneratorKind::Shape` round-trips losslessly through JSON. Guards
/// the string-keyed `materials` map (PDS deserialises JSON object keys
/// as strings, which is the natural shape here) and the `seed` field
/// using the shared `u64_as_string` helper used by every other 64-bit
/// numeric on the wire.
#[test]
fn shape_generator_round_trips() {
    use std::collections::HashMap;
    use symbios_overlands::pds::{Generator, SovereignMaterialSettings};

    let mut record = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let mut materials: HashMap<String, SovereignMaterialSettings> = HashMap::new();
    materials.insert(
        "Brick".to_string(),
        SovereignMaterialSettings {
            base_color: Fp3([0.7, 0.3, 0.2]),
            ..Default::default()
        },
    );
    record.generators.insert(
        "tower".into(),
        Generator::from_kind(GeneratorKind::Shape {
            grammar_source: "Lot --> Extrude(8) I(\"Tower\")".into(),
            root_rule: "Lot".into(),
            footprint: Fp3([10.0, 0.0, 10.0]),
            // Above 2^53 to exercise the string-encoded seed path.
            seed: 18_446_744_073_709_551_557,
            materials,
            round_meshes: vec!["Tower".into()],
            solid_meshes: vec!["Tower".into()],
        }),
    );

    let json = serde_json::to_string(&record).expect("serialise");
    // Wire form must encode the seed as a string - see `u64_as_string`.
    assert!(
        json.contains("\"seed\":\"18446744073709551557\""),
        "shape seed must round-trip as a JSON string, got: {json}"
    );
    let back: RoomRecord = serde_json::from_str(&json).expect("deserialise");
    let kind = back
        .generators
        .get("tower")
        .map(|g| &g.kind)
        .expect("tower generator");
    let GeneratorKind::Shape {
        grammar_source,
        root_rule,
        footprint,
        seed,
        materials,
        round_meshes,
        solid_meshes,
    } = kind
    else {
        panic!("expected Shape variant after round-trip, got {:?}", kind);
    };
    assert_eq!(grammar_source, "Lot --> Extrude(8) I(\"Tower\")");
    assert_eq!(root_rule, "Lot");
    assert_eq!(footprint.0, [10.0, 0.0, 10.0]);
    assert_eq!(*seed, 18_446_744_073_709_551_557);
    assert!(materials.contains_key("Brick"));
    assert_eq!(round_meshes, &vec!["Tower".to_string()]);
    assert_eq!(solid_meshes, &vec!["Tower".to_string()]);
    assert_no_floats(&back);

    // An empty turned- or solid-terminal list (#1506) must not appear on
    // the wire at all, so records written before the field round-trip
    // byte-identically.
    // The tower's own form: the seeded world round it has pieces that turn
    // terminals of theirs.
    let mut plain = record.generators["tower"].clone();
    if let GeneratorKind::Shape {
        round_meshes,
        solid_meshes,
        ..
    } = &mut plain.kind
    {
        round_meshes.clear();
        solid_meshes.clear();
    }
    let plain_json = serde_json::to_string(&plain).expect("serialise");
    assert!(
        !plain_json.contains("round_meshes"),
        "an empty round_meshes must be omitted from the wire form"
    );
    assert!(
        !plain_json.contains("solid_meshes"),
        "an empty solid_meshes must be omitted from the wire form"
    );
}

/// A default recipe carries at least a terrain generator. Regression
/// guard against an accidental empty default slipping through - without
/// terrain the loading gate in `main`/`lib.rs` would stall forever
/// because no heightmap task would ever be spawned.
#[test]
fn default_record_carries_terrain_generator() {
    let r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    assert!(matches!(
        r.generators.get("base_terrain").map(|g| &g.kind),
        Some(GeneratorKind::Terrain(_))
    ));
}

/// Serialised payload size guard: the default record must stay under the
/// `putRecord` body cap the PDS enforces (~1 MiB). If this fails, a
/// zero-config player could never even publish their first homeworld.
#[test]
fn default_record_stays_well_under_pds_body_cap() {
    let r = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let json = serde_json::to_string(&r).expect("serialise");
    const ONE_MIB: usize = 1024 * 1024;
    assert!(
        json.len() < ONE_MIB,
        "default record serialised to {} bytes - uncomfortably close to the PDS cap",
        json.len()
    );
}

/// `Environment` fields use `#[serde(default)]` so pre-atmosphere records
/// (only carrying `sun_color`) still decode without stranding the owner
/// on the recovery banner.
#[test]
fn legacy_environment_with_only_sun_color_decodes() {
    let mut record = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    record.environment.sun_color = Fp3([1.0, 0.5, 0.1]);

    let mut value: serde_json::Value = serde_json::to_value(&record).expect("serialise to value");
    // Simulate a pre-atmosphere record: strip every `environment` field
    // except `sun_color`.
    if let Some(env) = value
        .get_mut("environment")
        .and_then(serde_json::Value::as_object_mut)
    {
        let sun = env.get("sun_color").cloned();
        env.clear();
        if let Some(v) = sun {
            env.insert("sun_color".into(), v);
        }
    }
    let back: RoomRecord = serde_json::from_value(value).expect("missing-field defaults must fill");
    assert_eq!(back.environment.sun_color.0, [1.0, 0.5, 0.1]);
}

/// A record published before `WaterSurface::flow_strength` and
/// `WaterSurface::flow_amount` existed must still decode - `WaterSurface`
/// carries `#[serde(default)]` at the struct level, so missing fields fall
/// through to [`WaterSurface::default`] (both flow fields = 0.0). Without
/// this, the upgrade would brick every existing room with a Water generator.
#[test]
fn legacy_water_record_without_flow_fields_decodes() {
    let record = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let mut value: serde_json::Value = serde_json::to_value(&record).expect("serialise");
    let mut found_water = false;
    if let Some(generators) = value
        .get_mut("generators")
        .and_then(serde_json::Value::as_object_mut)
    {
        for (_, node) in generators.iter_mut() {
            // Water lives under terrain children - recurse into the tree.
            strip_flow_from_water_in_tree(node, &mut found_water);
        }
    }
    assert!(
        found_water,
        "default record must contain at least one water generator"
    );
    let back: RoomRecord = serde_json::from_value(value)
        .expect("legacy record without flow_strength / flow_amount must decode");
    // Sanity: at least one water generator round-tripped with both flow
    // defaults - physics push and visual blend both zero on legacy records.
    let mut saw_default = false;
    fn walk(node: &symbios_overlands::pds::Generator, saw: &mut bool) {
        if let GeneratorKind::Water { surface, .. } = &node.kind
            && surface.flow_strength.0 == 0.0
            && surface.flow_amount.0 == 0.0
        {
            *saw = true;
        }
        for child in &node.children {
            walk(child, saw);
        }
    }
    for generator in back.generators.values() {
        walk(generator, &mut saw_default);
    }
    assert!(
        saw_default,
        "decoded water must default both flow fields to 0"
    );
}

/// Recursively remove `flow_strength` and `flow_amount` from every
/// `surface` object on Water generator nodes in a serialized record tree.
/// Mutates `value` in place.
fn strip_flow_from_water_in_tree(value: &mut serde_json::Value, found: &mut bool) {
    let Some(obj) = value.as_object_mut() else {
        return;
    };
    let is_water = obj
        .get("$type")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|t| t == "network.symbios.gen.water");
    if is_water
        && let Some(surface) = obj
            .get_mut("surface")
            .and_then(serde_json::Value::as_object_mut)
    {
        surface.remove("flow_strength");
        surface.remove("flow_amount");
        *found = true;
    }
    if let Some(children) = obj
        .get_mut("children")
        .and_then(serde_json::Value::as_array_mut)
    {
        for child in children {
            strip_flow_from_water_in_tree(child, found);
        }
    }
}

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

/// Walk a record's JSON encoding and panic if any *number* value is
/// non-integral. Defuses DAG-CBOR rejections at the edit boundary
/// instead of at the PDS.
///
/// Earlier versions scanned the raw byte stream for `<digit>.<digit>`,
/// but that false-positives on numeric-looking content embedded in
/// strings (e.g. the literal `0.035` in an L-system grammar's
/// `#define th 0.035` line - see commit c60e870 'Improve did-seeding'
/// for the default record that introduced this). DAG-CBOR only rejects
/// real JSON numbers; bytes inside strings are out of scope. Walking
/// the deserialised `serde_json::Value` tree and inspecting only
/// `Value::Number` nodes is the correct semantic.
fn assert_no_floats(record: &RoomRecord) {
    let value: serde_json::Value =
        serde_json::to_value(record).expect("serialise record to serde Value");
    assert_no_float_numbers(&value, &mut Vec::new());
}

/// Recursive walker for [`assert_no_floats`]. Builds a slash-separated
/// path so a failure points at the exact field rather than dumping the
/// whole record.
fn assert_no_float_numbers(value: &serde_json::Value, path: &mut Vec<String>) {
    match value {
        serde_json::Value::Number(n) => {
            // `serde_json::Number::is_f64` is `true` for any number that
            // doesn't fit `i64` / `u64` - exactly the DAG-CBOR hazard.
            if !(n.is_i64() || n.is_u64()) {
                panic!(
                    "expected fixed-point integers, got float `{}` at `/{}`",
                    n,
                    path.join("/"),
                );
            }
        }
        serde_json::Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                path.push(i.to_string());
                assert_no_float_numbers(item, path);
                path.pop();
            }
        }
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                path.push(k.clone());
                assert_no_float_numbers(v, path);
                path.pop();
            }
        }
        serde_json::Value::String(_) | serde_json::Value::Bool(_) | serde_json::Value::Null => {}
    }
}

// ---------------------------------------------------------------------------
// The play kit's pieces (#1987)
// ---------------------------------------------------------------------------

/// A zone and a collectible with every field set write exactly these
/// bytes - every enum a lower-case string, every number fixed-point - and
/// read back as themselves.
#[test]
fn play_pieces_with_every_field_set_round_trip() {
    use symbios_overlands::pds::{
        CollectibleParams, CollectibleToken, Generator, ZoneLook, ZoneParams, ZoneRole, ZoneShape,
        ZoneVehicles,
    };
    let zone = GeneratorKind::Zone(ZoneParams {
        shape: ZoneShape::Cylinder,
        size: Fp3([8.0, 3.5, 8.0]),
        role: ZoneRole::Finish,
        order: 7,
        course: "Ridge run".into(),
        vehicles: ZoneVehicles::Car,
        look: ZoneLook::None,
        ..ZoneParams::default()
    });
    let wire = serde_json::to_string(&zone).expect("writes");
    assert_eq!(
        wire,
        r#"{"$type":"network.symbios.gen.zone","shape":"cylinder","size":[80000,35000,80000],"role":"finish","order":7,"course":"Ridge run","vehicles":"car","look":"none"}"#
    );
    assert_eq!(
        serde_json::from_str::<GeneratorKind>(&wire).expect("reads"),
        zone
    );

    let piece = GeneratorKind::Collectible(CollectibleParams {
        hunt: "Seeds of Purlieu".into(),
        token: CollectibleToken::Seed,
        tint: Fp3([0.2, 0.9, 0.4]),
        ..CollectibleParams::default()
    });
    let wire = serde_json::to_string(&piece).expect("writes");
    assert_eq!(
        wire,
        r#"{"$type":"network.symbios.gen.collectible","hunt":"Seeds of Purlieu","token":"seed","tint":[2000,9000,4000]}"#
    );
    assert_eq!(
        serde_json::from_str::<GeneratorKind>(&wire).expect("reads"),
        piece
    );

    // As a node with decoration, inside a whole room, with no float.
    let mut record = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    let mut gate = Generator::from_kind(zone);
    gate.children
        .push(Generator::from_kind(GeneratorKind::default_cuboid()));
    record.generators.insert("finish".into(), gate.clone());
    record
        .generators
        .insert("seed".into(), Generator::from_kind(piece));
    assert_no_floats(&record);
    let back: RoomRecord =
        serde_json::from_str(&serde_json::to_string(&record).expect("writes")).expect("reads");
    assert_eq!(back.generators.get("finish"), Some(&gate));
}

/// The ring look (#1991) is the string `"ring"` and reads back as itself,
/// beside `"none"`; the frame, the default, stays off the wire, so a world
/// that names no ring writes the bytes it wrote before the ring existed.
#[test]
fn a_zones_ring_look_round_trips_and_the_frame_stays_off_the_wire() {
    use symbios_overlands::pds::{ZoneLook, ZoneParams};
    for (look, wire) in [
        (
            ZoneLook::Ring,
            r#"{"$type":"network.symbios.gen.zone","size":[80000,80000,20000],"course":"Sky","look":"ring"}"#,
        ),
        (
            ZoneLook::None,
            r#"{"$type":"network.symbios.gen.zone","size":[80000,80000,20000],"course":"Sky","look":"none"}"#,
        ),
        (
            ZoneLook::Frame,
            r#"{"$type":"network.symbios.gen.zone","size":[80000,80000,20000],"course":"Sky"}"#,
        ),
    ] {
        let zone = GeneratorKind::Zone(ZoneParams {
            size: Fp3([8.0, 8.0, 2.0]),
            course: "Sky".into(),
            look,
            ..ZoneParams::default()
        });
        assert_eq!(
            serde_json::to_string(&zone).expect("writes"),
            wire,
            "{look:?}"
        );
        assert_eq!(
            serde_json::from_str::<GeneratorKind>(wire).expect("reads"),
            zone,
            "{look:?}"
        );
    }
}

/// Defaults stay off the wire, unambiguously: a default zone writes only
/// its size, a default collectible nothing but its tag, and both read back
/// as the defaults - as does a bare tag with no size at all.
#[test]
fn play_pieces_at_their_defaults_write_almost_nothing() {
    use symbios_overlands::pds::{CollectibleParams, ZoneParams};
    let zone = GeneratorKind::Zone(ZoneParams::default());
    let wire = serde_json::to_string(&zone).expect("writes");
    assert_eq!(
        wire,
        r#"{"$type":"network.symbios.gen.zone","size":[60000,40000,20000]}"#
    );
    assert_eq!(
        serde_json::from_str::<GeneratorKind>(&wire).expect("reads"),
        zone
    );
    assert_eq!(
        serde_json::from_str::<GeneratorKind>(r#"{"$type":"network.symbios.gen.zone"}"#)
            .expect("a bare zone reads"),
        zone
    );

    let piece = GeneratorKind::Collectible(CollectibleParams::default());
    let wire = serde_json::to_string(&piece).expect("writes");
    assert_eq!(wire, r#"{"$type":"network.symbios.gen.collectible"}"#);
    assert_eq!(
        serde_json::from_str::<GeneratorKind>(&wire).expect("reads"),
        piece
    );
}

/// #1987, critics L1 and L2. A gate order a `u32` cannot hold reads - wide,
/// then saturating, as every wire number has since #1119 - for the
/// sanitiser to clamp, so a negative or huge one never loses the record. A
/// tint a hair off white writes as white does: not at all.
#[test]
fn a_gate_order_reads_wide_and_a_near_white_tint_elides() {
    use symbios_overlands::pds::{CollectibleParams, Generator, limits, sanitize_generator};
    for (order, read, held) in [
        (-5_i64, 0_u32, 1_u32),
        (5_000_000_000, u32::MAX, limits::MAX_GATE_ORDER),
        (7, 7, 7),
    ] {
        let json = serde_json::json!({ "$type": "network.symbios.gen.zone", "order": order });
        let kind: GeneratorKind = serde_json::from_value(json).expect("the order reads");
        let GeneratorKind::Zone(zone) = &kind else {
            panic!("a zone");
        };
        assert_eq!(zone.order, read, "{order} as read");
        let mut generator = Generator::from_kind(kind);
        sanitize_generator(&mut generator);
        let GeneratorKind::Zone(zone) = &generator.kind else {
            panic!("still a zone");
        };
        assert_eq!(zone.order, held, "{order} as held");
    }

    let piece = GeneratorKind::Collectible(CollectibleParams {
        tint: Fp3([0.999_99, 1.0, 1.0]),
        ..CollectibleParams::default()
    });
    assert_eq!(
        serde_json::to_string(&piece).expect("writes"),
        r#"{"$type":"network.symbios.gen.collectible"}"#
    );
}

// ---------------------------------------------------------------------------
// A game's rules (#2019)
// ---------------------------------------------------------------------------

/// The game the round's brief gives an agent to write, as written.
fn brief_game() -> serde_json::Value {
    serde_json::json!({
      "$type": "network.symbios.gen.rules",
      "rules": [
        { "when": { "on": "visit_began" },
          "then": [ { "do": "hide", "piece": "golden_seed" } ] },
        { "when": { "on": "hunt_completed", "hunt": "Seeds" },
          "then": [ { "do": "hide", "piece": "garden_gate" },
                    { "do": "show", "piece": "golden_seed" },
                    { "do": "sound", "sound": "fanfare" } ] },
        { "when": { "on": "entered", "areas": ["plate_1", "plate_2", "plate_3"], "mode": "order" },
          "then": [ { "do": "hide", "piece": "bars" }, { "do": "stop_timer", "timer": "Escape" } ],
          "wrong": [ { "do": "sound", "sound": "buzz" } ] },
        { "when": { "on": "entered", "areas": ["lava"] }, "repeat": "every",
          "then": [ { "do": "back_to_gate", "course": "Lava Run" } ] },
        { "when": { "on": "timer_ran_out", "timer": "Escape" },
          "then": [ { "do": "message", "text": "Time is up" },
                    { "do": "move_to", "area": "door" },
                    { "do": "start_over", "game": "Tower" } ] }
      ]
    })
}

/// The JSON an agent writes decodes as written - each trigger and action
/// where it was put - is no different after the sanitiser, and writes back
/// exactly as it came.
#[test]
fn the_rules_json_an_agent_writes_decodes_as_written() {
    use symbios_overlands::pds::{
        EnterMode, Generator, RuleAction, RuleRepeat, RuleSound, RuleTrigger, sanitize_generator,
    };
    let game: Generator = serde_json::from_value(brief_game()).expect("decodes");
    let mut held = game.clone();
    sanitize_generator(&mut held);
    assert_eq!(held, game, "the sanitiser changes nothing");
    let GeneratorKind::Rules(params) = &game.kind else {
        panic!("a game, not {:?}", game.kind);
    };
    assert!(!params.is_inert(), "{:?}", params.unknowns());
    let rules = &params.rules;
    assert_eq!(rules.len(), 5);
    assert!(matches!(rules[0].when, RuleTrigger::VisitBegan(_)));
    assert_eq!(rules[0].then[0].piece(), Some("golden_seed"));
    assert_eq!(rules[1].when.hunt(), Some("Seeds"));
    assert!(matches!(&rules[1].then[2], RuleAction::Sound(p) if p.sound == RuleSound::Fanfare));
    let RuleTrigger::Entered(plates) = &rules[2].when else {
        panic!("an entry");
    };
    assert_eq!(plates.areas, ["plate_1", "plate_2", "plate_3"]);
    assert_eq!(plates.mode, EnterMode::Order);
    assert_eq!(rules[2].then[1].timer(), Some("Escape"));
    assert!(matches!(&rules[2].wrong[0], RuleAction::Sound(p) if p.sound == RuleSound::Buzz));
    assert_eq!(rules[3].repeat, RuleRepeat::Every);
    assert_eq!(rules[3].then[0].course(), Some("Lava Run"));
    assert_eq!(rules[4].when.timer(), Some("Escape"));
    assert!(matches!(&rules[4].then[0], RuleAction::Message(p) if p.text == "Time is up"));
    assert_eq!(rules[4].then[1].area(), Some("door"));
    assert_eq!(rules[4].then[2].game(), Some("Tower"));
    assert_eq!(serde_json::to_value(&game).expect("writes"), brief_game());
}

/// A game holding every trigger and every action, each part set off its
/// default, writes and reads back as itself, inside a whole room with no
/// float - each `on` and `do` spelt as the record spells it.
#[test]
fn a_game_holding_every_trigger_and_action_round_trips() {
    use symbios_overlands::pds::{
        AreaParts, CourseParts, EnterMode, EnteredParts, GameParts, GateParts, Generator,
        HuntParts, LeftParts, MessageParts, NoParts, PieceParts, Rule, RuleAction, RuleRepeat,
        RuleSound, RuleTrigger, RulesParams, SoundParts, StartTimerParts, TimerParts,
    };
    let course = |name: &str| CourseParts {
        course: name.into(),
        ..Default::default()
    };
    let hunt = |name: &str| HuntParts {
        hunt: name.into(),
        ..Default::default()
    };
    let timer = |name: &str| TimerParts {
        timer: name.into(),
        ..Default::default()
    };
    let piece = |name: &str| PieceParts {
        piece: name.into(),
        ..Default::default()
    };
    let triggers = vec![
        RuleTrigger::VisitBegan(NoParts::default()),
        RuleTrigger::Entered(EnteredParts {
            areas: vec!["shrine_1".into(), "shrine_2".into()],
            mode: EnterMode::All,
            ..Default::default()
        }),
        RuleTrigger::Left(LeftParts {
            areas: vec!["lava".into()],
            ..Default::default()
        }),
        RuleTrigger::PieceFound(hunt("Seeds")),
        RuleTrigger::HuntCompleted(hunt("Golden")),
        RuleTrigger::RunStarted(course("Lava Run")),
        RuleTrigger::RunFinished(course("Lava Run")),
        RuleTrigger::GatePassed(GateParts {
            course: "Lava Run".into(),
            gate: Some(3),
            ..Default::default()
        }),
        RuleTrigger::TimerRanOut(timer("Escape")),
    ];
    let actions = vec![
        RuleAction::Show(piece("bridge")),
        RuleAction::Hide(piece("bars")),
        RuleAction::Sound(SoundParts {
            sound: RuleSound::Bell,
            ..Default::default()
        }),
        RuleAction::Message(MessageParts {
            text: "The bridge is lit".into(),
            ..Default::default()
        }),
        RuleAction::MoveTo(AreaParts {
            area: "door".into(),
            ..Default::default()
        }),
        RuleAction::BackToGate(course("Lava Run")),
        RuleAction::StartTimer(StartTimerParts {
            timer: "Escape".into(),
            seconds: 300,
            ..Default::default()
        }),
        RuleAction::StopTimer(timer("Escape")),
        RuleAction::StopRun(NoParts::default()),
        RuleAction::StartOver(GameParts {
            game: "Tower".into(),
            ..Default::default()
        }),
    ];
    let rules: Vec<Rule> = triggers
        .into_iter()
        .enumerate()
        .map(|(i, when)| {
            let mut rule = Rule::new(when, vec![actions[i].clone()]);
            if i == 1 {
                rule.repeat = RuleRepeat::Every;
                rule.wrong = vec![actions[9].clone()];
            }
            rule
        })
        .collect();
    let game = GeneratorKind::Rules(RulesParams {
        rules,
        ..Default::default()
    });
    let wire = serde_json::to_string(&game).expect("writes");
    for word in [
        "\"on\":\"visit_began\"",
        "\"on\":\"entered\"",
        "\"on\":\"left\"",
        "\"on\":\"piece_found\"",
        "\"on\":\"hunt_completed\"",
        "\"on\":\"run_started\"",
        "\"on\":\"run_finished\"",
        "\"on\":\"gate_passed\",\"course\":\"Lava Run\",\"gate\":3",
        "\"on\":\"timer_ran_out\"",
        "\"do\":\"show\"",
        "\"do\":\"hide\"",
        "\"do\":\"sound\",\"sound\":\"bell\"",
        "\"do\":\"message\"",
        "\"do\":\"move_to\"",
        "\"do\":\"back_to_gate\"",
        "\"do\":\"start_timer\",\"timer\":\"Escape\",\"seconds\":300",
        "\"do\":\"stop_timer\"",
        "\"do\":\"stop_run\"",
        "\"do\":\"start_over\"",
        "\"mode\":\"all\"",
        "\"repeat\":\"every\"",
    ] {
        assert!(wire.contains(word), "{word} in {wire}");
    }
    assert_eq!(
        serde_json::from_str::<GeneratorKind>(&wire).expect("reads"),
        game
    );

    let mut record = symbios_overlands::seeded_defaults::build_room_for_did(TEST_DID);
    record
        .generators
        .insert("Tower".into(), Generator::from_kind(game.clone()));
    assert_no_floats(&record);
    let back: RoomRecord =
        serde_json::from_str(&serde_json::to_string(&record).expect("writes")).expect("reads");
    assert_eq!(back.generators["Tower"].kind, game);
}

/// Defaults stay off the wire: a rule's `repeat` once and `seen_by` the
/// visitor, an entry's `mode` any, a gate trigger's absent `gate`, an empty
/// game. Written out, they read back as the same game. A timer's seconds
/// and a sound's choice are always written.
#[test]
fn a_games_defaults_stay_off_the_wire() {
    use symbios_overlands::pds::{
        EnteredParts, GateParts, Rule, RuleAction, RuleTrigger, RulesParams, SoundParts,
        StartTimerParts,
    };
    let game = GeneratorKind::Rules(RulesParams {
        rules: vec![
            Rule::new(
                RuleTrigger::Entered(EnteredParts {
                    areas: vec!["plate".into()],
                    ..Default::default()
                }),
                vec![
                    RuleAction::Sound(SoundParts::default()),
                    RuleAction::StartTimer(StartTimerParts {
                        timer: "Escape".into(),
                        ..Default::default()
                    }),
                ],
            ),
            Rule::new(
                RuleTrigger::GatePassed(GateParts {
                    course: "Loop".into(),
                    ..Default::default()
                }),
                Vec::new(),
            ),
        ],
        ..Default::default()
    });
    let wire = serde_json::to_string(&game).expect("writes");
    assert_eq!(
        wire,
        r#"{"$type":"network.symbios.gen.rules","rules":[{"when":{"on":"entered","areas":["plate"]},"then":[{"do":"sound","sound":"chime"},{"do":"start_timer","timer":"Escape","seconds":60}]},{"when":{"on":"gate_passed","course":"Loop"}}]}"#
    );
    let spelt_out = serde_json::json!({
        "$type": "network.symbios.gen.rules",
        "rules": [
            { "when": { "on": "entered", "areas": ["plate"], "mode": "any" },
              "then": [ { "do": "sound", "sound": "chime" },
                        { "do": "start_timer", "timer": "Escape", "seconds": 60 } ],
              "repeat": "once", "seen_by": "visitor" },
            { "when": { "on": "gate_passed", "course": "Loop", "gate": null } }
        ]
    });
    assert_eq!(
        serde_json::from_value::<GeneratorKind>(spelt_out).expect("reads"),
        game
    );

    let empty = GeneratorKind::Rules(RulesParams::default());
    assert_eq!(
        serde_json::to_string(&empty).expect("writes"),
        r#"{"$type":"network.symbios.gen.rules"}"#
    );
    assert_eq!(
        serde_json::from_str::<GeneratorKind>(r#"{"$type":"network.symbios.gen.rules"}"#)
            .expect("a bare game reads"),
        empty
    );
}
