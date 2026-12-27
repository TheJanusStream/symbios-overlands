//! What tests in more than one place ask of the game, those of the crates above it (`crates/agent`, `crates/render`)
//! among them. In no program: it is there under `cfg(test)` and the feature `test-kit` alone.

pub mod source;

use std::collections::HashMap;

use bevy_symbios_ground::{FbmNoise, HeightMap, TerrainGenerator};

use crate::pds::avatar::AvatarRecord;
use crate::pds::{
    CollectibleParams, Fp, Fp3, Fp4, Generator, GeneratorKind, Placement, RoomRecord,
    TransformData, ZoneParams,
};

pub fn zone(course: &str) -> Generator {
    Generator::from_kind(GeneratorKind::Zone(ZoneParams {
        course: course.to_string(),
        ..Default::default()
    }))
}

pub fn token(hunt: &str) -> Generator {
    Generator::from_kind(GeneratorKind::Collectible(CollectibleParams {
        hunt: hunt.to_string(),
        ..Default::default()
    }))
}

pub fn absolute(generator_ref: &str) -> Placement {
    Placement::Absolute {
        generator_ref: generator_ref.to_string(),
        transform: TransformData {
            translation: Fp3([0.0, 0.0, 0.0]),
            rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
            scale: Fp3([1.0, 1.0, 1.0]),
        },
        snap_to_terrain: false,
        avoid_water: false,
        avoid_water_clearance: Fp(0.0),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    }
}

pub fn record(generators: Vec<(&str, Generator)>, placements: Vec<Placement>) -> RoomRecord {
    RoomRecord {
        lex_type: "network.symbios.room".to_string(),
        environment: Default::default(),
        generators: generators
            .into_iter()
            .map(|(name, g)| (name.to_string(), g))
            .collect::<HashMap<_, _>>(),
        placements,
        traits: HashMap::new(),
        contact_effects: Default::default(),
        default_landing: None,
        geo_source: None,
        identity: None,
        grown: None,
        opaque_refs: Default::default(),
        saved: Default::default(),
    }
}

/// A scatter of `generator_ref`, which multiplies whatever it places.
pub fn scatter(generator_ref: &str) -> Placement {
    serde_json::from_value(serde_json::json!({
        "$type": "network.symbios.place.scatter",
        "generator_ref": generator_ref,
        "bounds": {"type": "circle", "center": [0, 0], "radius": 100000},
        "count": 5,
        "local_seed": "1",
    }))
    .expect("a scatter placement")
}

/// An area of the role `area`, with no course of its own.
pub fn area() -> Generator {
    Generator::from_kind(GeneratorKind::Zone(ZoneParams {
        role: crate::pds::ZoneRole::Area,
        ..Default::default()
    }))
}

/// A seeded world, as an owner's fresh one is.
pub fn seeded_world(seed: u64) -> RoomRecord {
    let mut world = crate::worlds::build_room(seed, "did:plc:worlds");
    world.sanitize();
    world
}

/// The stand-in bird's whole avatar: its generator body on the on-foot
/// preset with a flight section (`tests/fixtures/winged`).
pub const BIRD_AVATAR: &str = include_str!("../../tests/fixtures/winged/standin_bird_avatar.json");

/// The stand-in bird, as its owner's client installs it.
pub fn bird() -> AvatarRecord {
    let mut record: AvatarRecord = serde_json::from_str(BIRD_AVATAR).expect("the bird decodes");
    record.sanitize();
    record
}

/// The pilot room's heightmap at real ~1 km scale (256², cyberpunk terrain
/// seed) - big enough that the road network encloses real city blocks.
pub fn pilot_heightmap() -> HeightMap {
    let mut hm = HeightMap::new(256, 256, 2.0);
    FbmNoise {
        seed: 4167901772298833237,
        octaves: 6,
        persistence: 0.5,
        lacunarity: 2.0,
        base_frequency: 0.012,
    }
    .generate(&mut hm);
    hm.normalize();
    for v in hm.data_mut() {
        *v *= 60.0;
    }
    hm
}

/// The pilot room's road seed - frozen from the era when seeded urban rooms
/// derived one (terrain seed ^ the then road-seed salt), so the fixture
/// geometry these tests assert against stays byte-identical.
pub const PILOT_ROAD_SEED: u64 = 4167901772298833237_u64 ^ 0xA0D5_EED5_A170_0001;
