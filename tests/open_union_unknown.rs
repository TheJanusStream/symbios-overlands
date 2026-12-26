//! Forward-compatibility tests: every tagged-union record field carries a
//! `#[serde(other)] Unknown` arm so a client visiting a record authored by
//! a newer engine silently skips the unrecognised variants instead of
//! failing the whole decode.
//!
//! These tests synthesise payloads carrying `$type` values that don't exist
//! in the current lexicon and assert the decoder preserves them as
//! `Unknown`.
//!
//! Decoding is only half the contract. Every `Unknown` arm is also
//! `skip_serializing` (#1111), so a record holding one cannot be written
//! back - the save and the peer broadcast are refused with a sentence
//! instead of replacing the newer client's content with `{"$type":
//! "Unknown"}`. The tests at the end of this file pin that half.

use symbios_overlands::pds::{GeneratorKind, Placement, RoomRecord};

#[test]
fn unknown_generator_type_decodes_to_unknown() {
    let json = r#"{
        "$type": "network.symbios.overlands.room",
        "environment": {
            "sun_color": [9800, 9500, 8200]
        },
        "generators": {
            "future_forest": { "$type": "network.symbios.gen.trees2026", "density": 42 }
        },
        "placements": [],
        "traits": {}
    }"#;
    let room: RoomRecord =
        serde_json::from_str(json).expect("unknown generator must not crash decode");
    let g = room
        .generators
        .get("future_forest")
        .expect("entry preserved");
    assert!(matches!(g.kind, GeneratorKind::Unknown));
}

#[test]
fn unknown_placement_type_decodes_to_unknown() {
    let json = r#"{
        "$type": "network.symbios.overlands.room",
        "environment": {},
        "generators": {},
        "placements": [
            { "$type": "network.symbios.place.hexgrid",
              "generator_ref": "base_terrain" }
        ],
        "traits": {}
    }"#;
    let room: RoomRecord =
        serde_json::from_str(json).expect("unknown placement must not crash decode");
    assert_eq!(room.placements.len(), 1);
    assert!(matches!(room.placements[0], Placement::Unknown));
}

#[test]
fn mixed_known_and_unknown_variants_coexist() {
    // A realistic "forward-compat" record: some known generators, some
    // unknown, and both kinds of placements. Loading such a record must
    // keep the known entries intact so a client can still render what it
    // understands.
    let json = r#"{
        "$type": "network.symbios.overlands.room",
        "environment": {},
        "generators": {
            "base_water": { "$type": "network.symbios.gen.water", "level_offset": 0 },
            "future_arch": { "$type": "network.symbios.gen.archways2027" }
        },
        "placements": [
            { "$type": "network.symbios.place.absolute",
              "generator_ref": "base_water",
              "transform": {
                  "translation": [0, 0, 0],
                  "rotation": [0, 0, 0, 10000],
                  "scale": [10000, 10000, 10000]
              },
              "snap_to_terrain": false
            },
            { "$type": "network.symbios.place.spiral2027" }
        ],
        "traits": {}
    }"#;
    let room: RoomRecord = serde_json::from_str(json).expect("mixed payload must decode");
    assert!(matches!(
        room.generators.get("base_water").map(|g| &g.kind),
        Some(GeneratorKind::Water { .. })
    ));
    assert!(matches!(
        room.generators.get("future_arch").map(|g| &g.kind),
        Some(GeneratorKind::Unknown)
    ));
    assert_eq!(room.placements.len(), 2);
    assert!(matches!(room.placements[0], Placement::Absolute { .. }));
    assert!(matches!(room.placements[1], Placement::Unknown));
}

#[test]
fn unknown_variants_survive_sanitize_without_panic() {
    // Sanitize walks every placement + generator. Unknown variants must
    // be a no-op for it, not a panic - a malicious peer could otherwise
    // gate the whole client behind a forward-compat decode branch.
    let json = r#"{
        "$type": "network.symbios.overlands.room",
        "environment": {},
        "generators": {
            "future_arch": { "$type": "network.symbios.gen.archways2027" }
        },
        "placements": [
            { "$type": "network.symbios.place.spiral2027" }
        ],
        "traits": {}
    }"#;
    let mut room: RoomRecord = serde_json::from_str(json).expect("must decode");
    room.sanitize();
    // Still present after the clamp pass.
    assert!(room.generators.contains_key("future_arch"));
    assert!(!room.placements.is_empty());
}

#[test]
fn unknown_scatter_bounds_type_rejects_decode() {
    // `ScatterBounds` intentionally does NOT carry an `Unknown` fallback -
    // it's a closed union. A mistyped entry must surface as an error so
    // the caller can flag the record as corrupt, rather than silently
    // behaving as "no bounds" and scattering forever.
    let json = r#"{
        "$type": "network.symbios.place.scatter",
        "generator_ref": "x",
        "bounds": { "type": "galaxy", "size": 1 },
        "count": 1,
        "local_seed": "0",
        "biome_filter": { "biomes": [], "water": "Both" },
        "snap_to_terrain": true,
        "random_yaw": true
    }"#;
    let result: Result<Placement, _> = serde_json::from_str(json);
    assert!(
        result.is_err(),
        "closed ScatterBounds union must reject unknown variants instead of silently accepting them"
    );
}

// ---------------------------------------------------------------------------
// The other half of the contract: what is decoded as Unknown is never written
// back (#1111).
// ---------------------------------------------------------------------------

/// A room whose only generator is a kind from a newer client.
fn room_with_unknown_generator() -> RoomRecord {
    let json = r#"{
        "$type": "network.symbios.overlands.room",
        "environment": { "sun_color": [9800, 9500, 8200] },
        "generators": {
            "future_forest": { "$type": "network.symbios.gen.trees2026", "density": 42 }
        },
        "placements": [],
        "traits": {}
    }"#;
    serde_json::from_str(json).expect("decodes")
}

#[test]
fn an_unknown_generator_cannot_be_serialized_back() {
    // The defect this closes: `#[serde(other)]` governs DEcoding only, so
    // `Unknown` used to serialize as `{"$type":"Unknown"}`. An older client
    // that merely opened a room and pressed Save replaced the newer
    // client's generator with that husk - and, because a child record is
    // content-addressed, the split-wire publish then GC'd the original as
    // an orphan. Irrecoverable, and silent.
    let room = room_with_unknown_generator();
    assert!(
        serde_json::to_string(&room).is_err(),
        "a record holding an Unknown arm must refuse to serialize"
    );
}

#[test]
fn the_refusal_reaches_the_owner_as_a_sentence() {
    // A serde error string in the status line is not an explanation. The
    // publish paths route it through `unserializable_reason`, which names
    // the cause and the way out.
    let room = room_with_unknown_generator();
    let err = symbios_overlands::pds::record_size::wire_ready(&room, "world").expect_err("refused");
    assert!(err.contains("newer version"), "explains the cause: {err}");
    assert!(err.contains("Update"), "offers a way out: {err}");
    assert!(
        !err.contains("cannot be serialized"),
        "and does not leak the serde string: {err}"
    );
}

#[test]
fn an_unknown_room_is_not_broadcast_to_peers() {
    // Same rule on the P2P path, which does no size preflight. The old
    // constructor logged and broadcast an EMPTY payload, so every guest
    // decoded nothing at all.
    use symbios_overlands::protocol::OverlandsMessage;
    assert!(
        OverlandsMessage::room_state_update(&room_with_unknown_generator()).is_none(),
        "a room that cannot be written back is not broadcast either"
    );
}

#[test]
fn a_room_this_build_fully_understands_still_publishes_and_broadcasts() {
    // The control: the refusal must be about Unknown arms, not about rooms.
    use symbios_overlands::protocol::OverlandsMessage;
    let room = symbios_overlands::seeded_defaults::build_room_for_did("did:plc:wire-ready-control");
    assert!(symbios_overlands::pds::record_size::wire_ready(&room, "world").is_ok());
    assert!(OverlandsMessage::room_state_update(&room).is_some());
}

// ---------------------------------------------------------------------------
// #1119: the holes *below* the open unions. `#[serde(other)]` on `Placement` /
// `GeneratorKind` catches an unknown `$type`; it does nothing for a known tag
// whose payload carries an unknown variant of a nested closed enum. Three such
// enums sat in the two places a record is most likely to grow - the manifest's
// scatter filters and the Terrain / LSystem children - and each one turned a
// newer client's addition into a whole-record decode failure.
// ---------------------------------------------------------------------------

/// A manifest whose scatter filter names a water relation this build has
/// never heard of. Before #1119 this failed the *room* decode, which routes
/// to `on_unrecoverable` and a banner whose button wipes the room.
#[test]
fn unknown_water_relation_does_not_fail_the_manifest() {
    let json = r#"{
        "$type": "network.symbios.overlands.room",
        "environment": {},
        "generators": {},
        "placements": [
            { "$type": "network.symbios.place.scatter",
              "generator_ref": "reeds",
              "bounds": { "type": "circle", "center": [0, 0], "radius": 640000 },
              "count": 4,
              "local_seed": "7",
              "biome_filter": { "biomes": [0], "water": "Shoreline" },
              "snap_to_terrain": true,
              "random_yaw": true
            }
        ],
        "traits": {}
    }"#;
    let room: RoomRecord =
        serde_json::from_str(json).expect("an unknown water relation must not fail the room");
    assert_eq!(room.placements.len(), 1, "the placement survives whole");
}

/// A `WaterRelation` this build cannot name filters nothing - it has no way
/// to know which side the newer client meant to hide, and hiding the wrong
/// half is worse than hiding neither.
#[test]
fn unknown_water_relation_degrades_to_both() {
    use symbios_overlands::pds::{BiomeFilter, WaterRelation};
    let unknown: WaterRelation = serde_json::from_str("\"Shoreline\"").expect("decodes");
    assert!(matches!(unknown, WaterRelation::Unknown));
    let filter = BiomeFilter {
        biomes: Vec::new(),
        water: unknown,
    };
    assert!(filter.is_noop(), "no constraint, so the fast path applies");
    assert!(filter.accepts(0, 12.0, Some(4.0)), "accepts above water");
    assert!(filter.accepts(0, -12.0, Some(4.0)), "and below it");
    // ...and the same filter with a relation this build DOES know still
    // constrains, so the degradation is about the unknown arm, not about
    // the field having gone inert.
    let strict = BiomeFilter {
        biomes: Vec::new(),
        water: WaterRelation::Below,
    };
    assert!(!strict.accepts(0, 12.0, Some(4.0)));
}

/// The Terrain child is one record. A fourth `symbios-ground` algorithm used
/// to fail its decode, `list_room_children` drops what it cannot decode, and
/// the room then loaded with no ground at all.
#[test]
fn unknown_terrain_algorithm_still_yields_terrain() {
    use symbios_overlands::pds::{SovereignGeneratorKind, SovereignTerrainConfig};
    let cfg: SovereignTerrainConfig =
        serde_json::from_str(r#"{ "generator_kind": "RidgedMultifractal", "seed": "3" }"#)
            .expect("an unknown algorithm must not fail the terrain child");
    assert!(matches!(
        cfg.generator_kind,
        SovereignGeneratorKind::Unknown
    ));
    // Every other field still came through, which is the point of not
    // failing the decode.
    assert_eq!(cfg.seed, 3);
}

/// The LSystem child's `prop_mappings` values. A prop shape from a newer
/// engine used to take every tree in the room down with it.
#[test]
fn unknown_prop_mesh_type_does_not_fail_the_lsystem_child() {
    use std::collections::HashMap;
    use symbios_overlands::pds::PropMeshType;
    let mapped: HashMap<String, PropMeshType> =
        serde_json::from_str(r#"{ "0": "Leaf", "1": "Frond2027" }"#)
            .expect("an unknown prop shape must not fail the map");
    assert!(matches!(mapped["0"], PropMeshType::Leaf));
    assert!(matches!(mapped["1"], PropMeshType::Unknown));
}

/// All three follow #1111's other half: decoded as `Unknown`, never written
/// back. Without this a client that merely *opened* such a room and saved it
/// would replace the newer client's relation, algorithm or prop with this
/// build's stand-in - permanently, and without saying so.
#[test]
fn the_three_new_unknown_arms_all_refuse_to_serialize() {
    use symbios_overlands::pds::{PropMeshType, SovereignGeneratorKind, WaterRelation};
    assert!(serde_json::to_string(&WaterRelation::Unknown).is_err());
    assert!(serde_json::to_string(&SovereignGeneratorKind::Unknown).is_err());
    assert!(serde_json::to_string(&PropMeshType::Unknown).is_err());
    // The control: the arms this build understands write normally.
    assert_eq!(
        serde_json::to_string(&WaterRelation::Below).unwrap(),
        "\"Below\""
    );
    assert_eq!(
        serde_json::to_string(&SovereignGeneratorKind::FbmNoise).unwrap(),
        "\"FbmNoise\""
    );
    assert_eq!(
        serde_json::to_string(&PropMeshType::Twig).unwrap(),
        "\"Twig\""
    );
}

/// `ScatterBounds` stays closed on purpose - see
/// `unknown_scatter_bounds_type_rejects_decode` above. Bounds are the one
/// field where degrading is worse than failing: a filter that accepts
/// everything is visible, a region that scatters everywhere is a wrecked
/// world. Listed here so the next reader auditing "which unions are open"
/// finds the exception beside the rule rather than concluding it was missed.
#[test]
fn scatter_bounds_remains_deliberately_closed() {
    use symbios_overlands::pds::ScatterBounds;
    let result: Result<ScatterBounds, _> = serde_json::from_str(r#"{ "type": "galaxy" }"#);
    assert!(result.is_err());
}

// ---------------------------------------------------------------------------
// The play kit (#1987): two tags the open union knows, and string enums
// below them that stay open too.
// ---------------------------------------------------------------------------

/// The two play-kit tags decode as their kinds, not as `Unknown` - a client
/// built before them decodes them as `Unknown` instead, the stand-in below
/// showing how, and so refuses to save or broadcast the room (#1111).
#[test]
fn the_play_kit_tags_are_known() {
    let json = r#"{
        "$type": "network.symbios.overlands.room",
        "environment": {},
        "generators": {
            "start": { "$type": "network.symbios.gen.zone", "role": "start", "course": "Loop" },
            "coin": { "$type": "network.symbios.gen.collectible", "hunt": "Coins" }
        },
        "placements": [],
        "traits": {}
    }"#;
    let room: RoomRecord = serde_json::from_str(json).expect("decodes");
    assert!(matches!(
        room.generators["start"].kind,
        GeneratorKind::Zone(_)
    ));
    assert!(matches!(
        room.generators["coin"].kind,
        GeneratorKind::Collectible(_)
    ));
    assert!(serde_json::to_string(&room).is_ok(), "and writes back");

    /// The kind union as a build before #1987 declares it, in short.
    #[derive(serde::Deserialize, Debug)]
    #[serde(tag = "$type")]
    enum OldKind {
        #[serde(rename = "network.symbios.gen.gateway")]
        Gateway {},
        #[serde(other)]
        Unknown,
    }
    for tag in [
        "network.symbios.gen.zone",
        "network.symbios.gen.collectible",
    ] {
        let old: OldKind = serde_json::from_value(serde_json::json!({ "$type": tag }))
            .expect("an old build decodes the tag");
        assert!(matches!(old, OldKind::Unknown), "{tag}: {old:?}");
    }
}

/// A value a newer client adds to one of the play kit's string enums - a
/// shape, a role, a body class, a look, a token - does not fail the record:
/// it decodes as that enum's `Unknown`, the piece is inert (an unknown look
/// only draws no frame or ring), the sanitiser keeps it, and like every
/// `Unknown` it refuses to be written back (#1111).
#[test]
fn an_unknown_value_inside_a_play_piece_is_inert() {
    use symbios_overlands::pds::{
        CollectibleToken, ZoneLook, ZoneRole, ZoneShape, ZoneVehicles, sanitize_generator,
    };
    let json = r#"{
        "$type": "network.symbios.overlands.room",
        "environment": {},
        "generators": {
            "shape": { "$type": "network.symbios.gen.zone", "course": "A", "shape": "torus" },
            "role": { "$type": "network.symbios.gen.zone", "course": "A", "role": "lap" },
            "body": { "$type": "network.symbios.gen.zone", "course": "A", "vehicles": "submarine" },
            "look": { "$type": "network.symbios.gen.zone", "course": "A", "look": "neon" },
            "token": { "$type": "network.symbios.gen.collectible", "hunt": "B", "token": "star" }
        },
        "placements": [],
        "traits": {}
    }"#;
    let mut room: RoomRecord = serde_json::from_str(json).expect("an unknown value decodes");
    for generator in room.generators.values_mut() {
        sanitize_generator(generator);
    }
    let zone = |key: &str| match &room.generators[key].kind {
        GeneratorKind::Zone(zone) => zone.clone(),
        other => panic!("{key} stays a zone: {other:?}"),
    };
    assert_eq!(zone("shape").shape, ZoneShape::Unknown);
    assert_eq!(zone("role").role, ZoneRole::Unknown);
    assert_eq!(zone("body").vehicles, ZoneVehicles::Unknown);
    assert_eq!(zone("look").look, ZoneLook::Unknown);
    for key in ["shape", "role", "body"] {
        assert!(zone(key).is_inert(), "{key}");
    }
    assert!(
        !zone("look").is_inert(),
        "a look does not change what it does"
    );
    assert!(!zone("look").look.draws_look());
    let GeneratorKind::Collectible(piece) = &room.generators["token"].kind else {
        panic!("the token stays a collectible");
    };
    assert_eq!(piece.token, CollectibleToken::Unknown);
    assert!(piece.is_inert());

    for (key, generator) in &room.generators {
        assert!(
            serde_json::to_string(generator).is_err(),
            "{key}: an unknown value is not written back"
        );
    }
    assert!(serde_json::to_string(&room).is_err());
}

/// #1987, critic M2. A field a play piece's build does not know - a newer
/// client's `laps` on a zone, a misspelt `corse` - is not dropped when the
/// record is written back, as an unknown optional field elsewhere is: the
/// piece keeps its name, is inert, the sanitiser keeps it, and the record
/// refuses to be written, with a sentence that names the field. The members
/// the generator itself knows (a transform, children) stay the generator's,
/// never taken for unknown fields.
#[test]
fn an_unknown_field_on_a_play_piece_refuses_the_write_back() {
    use symbios_overlands::pds::record_size::wire_ready;
    use symbios_overlands::pds::{Generator, ZoneParams, sanitize_generator};

    let mut zone = Generator::from_kind(GeneratorKind::Zone(ZoneParams {
        course: "Loop".into(),
        ..ZoneParams::default()
    }));
    zone.transform.translation.0 = [3.0, 1.0, -2.0];
    zone.children
        .push(Generator::from_kind(GeneratorKind::default_cuboid()));
    let mut wire = serde_json::to_value(&zone).expect("a known zone writes");
    let known: Generator = serde_json::from_value(wire.clone()).expect("reads");
    assert_eq!(
        known, zone,
        "a generator's own members are not unknown fields"
    );

    wire["laps"] = 3.into();
    wire["corse"] = "Loop".into();
    let mut newer: Generator = serde_json::from_value(wire).expect("an unknown field decodes");
    sanitize_generator(&mut newer);
    let GeneratorKind::Zone(params) = &newer.kind else {
        panic!("it stays a zone");
    };
    assert_eq!(params.unknown.names(), ["corse", "laps"]);
    assert!(params.is_inert(), "never a guess at what `laps` means");
    assert_eq!(newer.transform, zone.transform);
    assert_eq!(newer.children, zone.children);
    let error = serde_json::to_string(&newer)
        .expect_err("not written back")
        .to_string();
    assert!(error.contains("cannot be serialized"), "{error}");
    assert!(error.contains("`corse`, `laps`"), "{error}");

    let piece: Generator = serde_json::from_value(serde_json::json!({
        "$type": "network.symbios.gen.collectible", "hunt": "Coins", "glint": 2
    }))
    .expect("decodes");
    let GeneratorKind::Collectible(params) = &piece.kind else {
        panic!("it stays a collectible");
    };
    assert_eq!(params.unknown.names(), ["glint"]);
    assert!(params.is_inert());

    let mut room = symbios_overlands::seeded_defaults::build_room_for_did("did:plc:unknown-field");
    room.generators.insert("start".into(), newer);
    room.generators.insert("coin".into(), piece);
    let refusal = wire_ready(&room, "room").expect_err("the room refuses to save");
    assert!(refusal.contains("newer version"), "{refusal}");
}

// ---------------------------------------------------------------------------
// A game's rules (#2019): a tag the open union knows, unions tagged by `on`
// and `do` below it, string values, and a field at every level, all open -
// and the zone role `area`.
// ---------------------------------------------------------------------------

/// A game this build knows in full: every level and value it can hold
/// something unknown at, once each.
fn known_game() -> serde_json::Value {
    serde_json::json!({
        "$type": "network.symbios.gen.rules",
        "rules": [
            {
                "when": { "on": "entered", "areas": ["plate_1", "plate_2"], "mode": "order" },
                "then": [ { "do": "sound", "sound": "gong" } ],
                "wrong": [ { "do": "hide", "piece": "bars" } ],
                "repeat": "every"
            }
        ]
    })
}

/// The rules tag decodes as its kind and writes back; a build before it
/// decodes the tag as `Unknown` (the stand-in below), and so refuses to save
/// or broadcast the room (#1111).
#[test]
fn the_rules_tag_is_known() {
    use symbios_overlands::pds::Generator;
    let game: Generator = serde_json::from_value(known_game()).expect("decodes");
    let GeneratorKind::Rules(params) = &game.kind else {
        panic!("a Rules piece, not {:?}", game.kind);
    };
    assert!(!params.is_inert(), "{:?}", params.unknowns());
    assert_eq!(
        serde_json::to_value(&game).expect("writes back"),
        known_game()
    );

    #[derive(serde::Deserialize, Debug)]
    #[serde(tag = "$type")]
    enum OldKind {
        #[serde(rename = "network.symbios.gen.zone")]
        Zone {},
        #[serde(other)]
        Unknown,
    }
    let old: OldKind = serde_json::from_value(known_game()).expect("an old build decodes it");
    assert!(matches!(old, OldKind::Unknown), "{old:?}");
}

/// Each unknown a game can hold - a field at each of its levels, an `on`, a
/// `do`, a `sound`, a `mode`, a `repeat`, and phase F's `seen_by` of
/// `"everyone"` - decodes, survives the sanitiser, makes the game inert
/// (named, where it stands), and refuses to serialise and to broadcast,
/// with a sentence: never written back without it.
#[test]
fn each_unknown_in_a_game_makes_it_inert_and_refuses_the_write_back() {
    use serde_json::{Value, json};
    use symbios_overlands::pds::record_size::wire_ready;
    use symbios_overlands::pds::{Generator, sanitize_generator};
    use symbios_overlands::protocol::OverlandsMessage;

    type Change = fn(&mut Value);
    let cases: [(Change, &str, &str); 11] = [
        (
            |g| g["laps"] = json!(3),
            "the field `laps` (the game)",
            "`laps`",
        ),
        (
            |g| g["rules"][0]["after"] = json!(1),
            "the field `after` (rule 1)",
            "`after`",
        ),
        (
            |g| g["rules"][0]["when"]["delay"] = json!(2),
            "the field `delay` (rule 1's trigger)",
            "`delay`",
        ),
        (
            |g| g["rules"][0]["then"][0]["volume"] = json!(5),
            "the field `volume` (rule 1's then, action 1)",
            "`volume`",
        ),
        (
            |g| g["rules"][0]["wrong"][0]["fade"] = json!(1),
            "the field `fade` (rule 1's wrong, action 1)",
            "`fade`",
        ),
        (
            |g| g["rules"][0]["when"] = json!({ "on": "said", "words": "open" }),
            "an `on` value (rule 1's trigger)",
            "Unknown cannot be serialized",
        ),
        (
            |g| g["rules"][0]["then"][0] = json!({ "do": "spawn", "piece": "imp" }),
            "a `do` value (rule 1's then, action 1)",
            "Unknown cannot be serialized",
        ),
        (
            |g| g["rules"][0]["then"][0]["sound"] = json!("harp"),
            "a `sound` value (rule 1's then, action 1)",
            "Unknown cannot be serialized",
        ),
        (
            |g| g["rules"][0]["when"]["mode"] = json!("twice"),
            "a `mode` value (rule 1's trigger)",
            "Unknown cannot be serialized",
        ),
        (
            |g| g["rules"][0]["repeat"] = json!("twice"),
            "a `repeat` value (rule 1)",
            "Unknown cannot be serialized",
        ),
        (
            |g| g["rules"][0]["seen_by"] = json!("everyone"),
            "a `seen_by` value (rule 1)",
            "Unknown cannot be serialized",
        ),
    ];
    for (change, named, said) in cases {
        let mut wire = known_game();
        change(&mut wire);
        let mut game: Generator = serde_json::from_value(wire).expect("an unknown decodes");
        sanitize_generator(&mut game);
        let GeneratorKind::Rules(params) = &game.kind else {
            panic!("{named}: it stays a game");
        };
        assert!(params.is_inert(), "{named}: never a guess at its meaning");
        assert_eq!(params.unknowns(), [named]);
        let error = serde_json::to_string(&game)
            .expect_err("not written back")
            .to_string();
        assert!(error.contains("cannot be serialized"), "{named}: {error}");
        assert!(error.contains(said), "{named}: {error}");

        let mut room =
            symbios_overlands::seeded_defaults::build_room_for_did("did:plc:unknown-rule");
        room.generators.insert("Tower".into(), game);
        let refusal = wire_ready(&room, "room").expect_err("the room refuses to save");
        assert!(refusal.contains("newer version"), "{named}: {refusal}");
        assert!(
            OverlandsMessage::room_state_update(&room).is_none(),
            "{named}: nor is it broadcast"
        );
    }
}

/// An unknown field names the game in its sentence, as a play piece's names
/// the course zone or collectible.
#[test]
fn a_games_unknown_field_is_named_as_the_rules_pieces() {
    use symbios_overlands::pds::Generator;
    let mut wire = known_game();
    wire["rules"][0]["when"]["delay"] = serde_json::json!(2);
    let game: Generator = serde_json::from_value(wire).expect("decodes");
    let error = serde_json::to_string(&game)
        .expect_err("refused")
        .to_string();
    assert!(
        error.contains("the rules piece field `delay` cannot be serialized"),
        "{error}"
    );
}

/// The zone role `area` (#2019) decodes and writes back on this build, with
/// no course: an area belongs to none, and is not inert for it. A build
/// before it reads `"area"` as an unknown role (the stand-in below), and so
/// refuses to save the world.
#[test]
fn a_zone_with_the_role_area_decodes_and_writes_back() {
    use symbios_overlands::pds::{Generator, ZoneRole};
    let wire = serde_json::json!({
        "$type": "network.symbios.gen.zone",
        "size": [40000, 5000, 40000],
        "role": "area"
    });
    let zone: Generator = serde_json::from_value(wire.clone()).expect("decodes");
    let GeneratorKind::Zone(params) = &zone.kind else {
        panic!("a zone");
    };
    assert_eq!(params.role, ZoneRole::Area);
    assert!(!params.is_inert(), "an area needs no course");
    assert!(!params.joins_a_course());
    assert_eq!(serde_json::to_value(&zone).expect("writes back"), wire);

    #[derive(serde::Deserialize, Debug, PartialEq)]
    #[serde(rename_all = "snake_case")]
    enum OldRole {
        Start,
        Gate,
        Finish,
        #[serde(other)]
        Unknown,
    }
    let old: OldRole = serde_json::from_value(serde_json::json!("area")).expect("decodes");
    assert_eq!(old, OldRole::Unknown);
}
