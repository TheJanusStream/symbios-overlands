//! A made-up world for the tests of how a record is written, read and cut:
//! ground, water, a house of three parts, a lamp and a grove, each placed.
//! Small, written out here and known to nobody else, so these tests need no
//! seeded world and nothing that builds one. What a test wants to know of
//! seeded worlds themselves it asks where they are built.

use super::RoomRecord;
use crate::pds::COLLECTION;
use crate::pds::generator::{Generator, GeneratorKind, Placement, WaterSurface};
use crate::pds::{Fp3, SovereignTerrainConfig};

pub(crate) fn small_room() -> RoomRecord {
    let part = |at: [f32; 3]| {
        let mut part = Generator::default_cuboid();
        part.transform.translation = Fp3(at);
        part
    };
    let mut house = part([0.0, 0.5, 0.0]);
    house.children = vec![part([0.0, 1.0, 0.0]), part([1.0, 0.0, 0.5])];
    let water = GeneratorKind::Water {
        surface: WaterSurface::default(),
    };
    let ground = GeneratorKind::Terrain(SovereignTerrainConfig::default());
    let at = |name: &str, translation: [f32; 3]| Placement::Absolute {
        generator_ref: name.to_owned(),
        transform: crate::pds::TransformData {
            translation: Fp3(translation),
            ..Default::default()
        },
        snap_to_terrain: true,
        avoid_water: false,
        avoid_water_clearance: crate::pds::Fp(0.0),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    };
    let grove = serde_json::json!({
        "$type": "network.symbios.place.scatter",
        "generator_ref": "tree",
        "bounds": { "type": "circle", "center": [200_000, 100_000], "radius": 300_000 },
        "count": 12,
        "local_seed": "7",
    });
    RoomRecord {
        lex_type: COLLECTION.into(),
        environment: Default::default(),
        generators: [
            ("base_terrain".to_owned(), Generator::from_kind(ground)),
            ("water".to_owned(), Generator::from_kind(water)),
            ("house".to_owned(), house),
            ("lamp".to_owned(), part([0.0, 2.0, 0.0])),
            ("tree".to_owned(), part([0.0, 3.0, 0.0])),
        ]
        .into(),
        placements: vec![
            at("base_terrain", [0.0, 0.0, 0.0]),
            at("water", [0.0, -2.0, 0.0]),
            at("house", [12.0, 0.0, -30.0]),
            at("lamp", [8.0, 0.0, -28.0]),
            serde_json::from_value(grove).expect("a scatter"),
        ],
        traits: [("house".to_owned(), vec!["shelter".to_owned()])].into(),
        contact_effects: Default::default(),
        default_landing: None,
        geo_source: None,
        identity: None,
        grown: None,
        opaque_refs: Default::default(),
        saved: Default::default(),
    }
}

/// A whole seeded world as it was written down on 2026-12-26 (seed 1), for what needs a real one and not a certain one:
/// this layer does not know how they are made.
pub fn recorded_world() -> RoomRecord {
    let mut world: RoomRecord = serde_json::from_str(include_str!("../testdata/world.json"))
        .expect("a recorded world reads");
    world.sanitize();
    world
}
