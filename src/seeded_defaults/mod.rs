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
//!     → SceneCharacter   (archetype + hue + temperature anchor)
//!     → per-domain derivers
//!         · room::accent     (theme identity accent: tint / haze /
//!                             particle-mood overrides)
//!         · room::palette    (OkLCH-coordinated colours)
//!         · room::terrain    (heightmap shape + erosion)
//!         · room::siting     (flat-region probe over a proxy heightmap, so
//!                             structures are sited on ground that fits)
//!         · room::textures   (per-biome procedural generator knobs)
//!         · room::atmosphere (water, clouds, sun, fog)
//!         · room::scatters   (biome-biased tree-scatter specs)
//!         · room::rocks      (landform-biased boulder scatters)
//!         · room::groundcover (grass / flowers / ferns / moss - the tier
//!                             below the trees)
//!         · room::particles  (biome-mood ambient emitter)
//!         · room::settlement (themed catalogue cluster near spawn)
//!         · seeded::source   (procedural or a square of real Berlin, and
//!                             which square - its own salted stream)
//!         · room::gateway    (the room's one social gateway spot and its
//!                             forecourt landing pose)
//!         · room::monument   (the owner-identity monument beside it)
//!         · room::audio      (its air, and what its nature says)
//! ```
//!
//! The words and dice themselves - the hash, the scene, the colour arithmetic -
//! are [`crate::seeded`], and a seeded body is built by [`crate::vehicles`].
//!
//! Resolution rule: record-authored values always win. The derivers fill
//! in fields that aren't explicitly set on the PDS record, so a brand-new
//! user (no record yet) sees a fully-seeded room while authored
//! rooms keep their stored overrides.

pub mod room;

pub use room::build::{build_room, build_room_for_did};
pub use room::{
    AmbientParticles, AmbientRecipe, Atmosphere, BUILD_SLOPE_LIMIT, BiomeTextures, BuildableRegion,
    GatewaySpot, GroundTextureParams, MonumentSpot, ParticleMood, RockScatters, RockTextureParams,
    RoomPalette, Settlement, SettlementCluster, SettlementMember, SettlementPlan, SignatureHour,
    SplatRule, TerrainProbe, TerrainShape, ThemeAccent, ThemeGrade, TreeScatter, TreeScatters,
    TreeSpecies, WaterDynamics, theme_grading, theme_luminosity,
};
