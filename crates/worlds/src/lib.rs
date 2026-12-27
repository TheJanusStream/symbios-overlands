//! DID-seeded worlds: what somebody's world is before they change it.
//!
//! Peers visiting the same DID derive bit-exact identical worlds, because
//! every client runs this one pipeline from the DID's hash.
//!
//! The data flow per room:
//!
//! ```text
//!   DID string
//!     → fnv1a_64         (one u64 seed per DID)
//!     → Recipe           (land, place, climate, theme and sliders, each on
//!                         dice of its own; or a square of real Berlin)
//!     → SceneCharacter   (what the derivers below read of it: archetypes, hue)
//!     → what is composed, in this order
//!         · town::style      (the landmark first: the land is made for it)
//!         · room::land       (shapes over a quiet noise, with level ground
//!                             for the place and a height for the landmark)
//!         · room::siting     (a probe: the ground with its shapes, read at a
//!                             low resolution by all that follows)
//!         · room::town       (streets, squares, lots, and where one arrives;
//!                             dressed in the theme's houses and paving)
//!         · room::feature, fields, crafts, woods
//!                            (what stands round the place, on ground left)
//!     → per-domain derivers
//!         · room::accent     (theme identity accent: tint / haze /
//!                             particle-mood overrides)
//!         · room::palette    (OkLCH-coordinated colours)
//!         · room::terrain    (the ground's bands of paint; Berlin's shape)
//!         · room::hour, climate
//!                            (the hour it stands at, its weather)
//!         · room::textures   (per-biome procedural generator knobs)
//!         · room::atmosphere (water, clouds, sun, fog)
//!         · room::scatters   (biome-biased tree-scatter specs)
//!         · room::rocks      (landform-biased boulder scatters)
//!         · room::groundcover (grass / flowers / ferns / moss - the tier
//!                             below the trees)
//!         · room::particles  (biome-mood ambient emitter)
//!         · seeded::source   (procedural or a square of real Berlin, and
//!                             which square - its own salted stream)
//!         · room::gateway    (the room's one social gateway spot and its
//!                             forecourt landing pose)
//!         · room::monument   (the owner-identity monument beside it)
//!         · room::audio      (its air, and what its nature says)
//! ```
//!
//! The words and dice themselves - the hash, the scene, the colour arithmetic -
//! are [`crate::seeded`], and a seeded body is built by the crate `overlands-vehicles`.
//!
//! Resolution rule: record-authored values always win. The derivers fill
//! in fields that aren't explicitly set on the PDS record, so a brand-new
//! user (no record yet) sees a fully-seeded room while authored
//! rooms keep their stored overrides.

#![allow(rustdoc::private_intra_doc_links)]
#![deny(unsafe_code)]

#[cfg(test)]
use overlands_records::sound_bake;
use overlands_records::{
    basis, catalogue, foundation, grounds, growing, grown, making, measure, pace, pds, seeded,
    time_of_day,
};
// A few tests hold a world against what the game makes of it, and walk it on
// the land the game digs.
#[cfg(test)]
use symbios_overlands::{grass, play, sound_clock, terrain, weather};

/// What the game asks of the seeded worlds, handed in by the programs (`overlands_records::worlds::install`).
pub static WORLDS: overlands_records::worlds::SeededWorlds =
    overlands_records::worlds::SeededWorlds {
        build_room,
        build_room_for_did,
        build_room_with_source: room::build::build_room_with_source,
        build_room_of: |recipe, did| room::build::build_room_of(recipe, did).0,
        build_room_for_did_in_steps: |did, pace| {
            Box::pin(room::build::build_room_for_did_in_steps(did, pace))
        },
        build_in_steps: |blueprint, did, pace| {
            Box::pin(room::build::build_in_steps(blueprint, did, pace))
        },
        sketch_in_steps: |blueprint, shots, pace| {
            Box::pin(room::sketch::sketch_in_steps(blueprint, shots, pace))
        },
        light: room::sketch::light,
        heights: room::sketch::heights,
        renew_sounds: room::heard::renew,
        identity: room::identity::derive,
    };

#[cfg(test)]
inventory::submit! { overlands_records::worlds::ForTests(&WORLDS) }
#[cfg(test)]
inventory::submit! { overlands_records::catalogue::ForTests(&overlands_catalogue::CATALOGUE) }

#[cfg(any(test, feature = "test-kit"))]
pub mod for_tests;
pub mod room;

pub use room::build::{build_room, build_room_for_did};
pub use room::{
    AmbientParticles, AmbientRecipe, Atmosphere, BiomeTextures, GatewaySpot, GroundTextureParams,
    MonumentSpot, ParticleMood, RockScatters, RockTextureParams, RoomPalette, SettlementCluster,
    SettlementMember, SettlementPlan, SignatureHour, SplatRule, TerrainProbe, TerrainShape,
    ThemeAccent, ThemeGrade, TreeScatter, TreeScatters, TreeSpecies, WaterDynamics, theme_grading,
    theme_luminosity,
};
