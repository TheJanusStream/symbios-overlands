//! DID-seeded defaults for rooms and avatars.
//!
//! Centralised home for the deterministic per-user variation pipeline.
//! Every consumer (terrain config defaults, room environment palette,
//! avatar body / palette / gait) reads from this module so the FNV-1a
//! hash and ChaCha8 RNG seeding live in exactly one place - peers
//! visiting the same DID derive bit-exact identical defaults.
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
//!         · room::source     (procedural or a square of real Berlin, and
//!                             which square - its own salted stream)
//!         · room::gateway    (the room's one social gateway spot and its
//!                             forecourt landing pose)
//!         · room::monument   (the owner-identity monument beside it)
//!         · room::audio      (its air, and what its nature says)
//!         · avatar::character (anchor: chassis + style + ornateness/wear)
//!         · avatar::palette  (skin/hair + style/temperature/wear accents)
//!         · avatar::materials (MaterialKit: per-surface style/wear finish)
//!         · avatar::fx       (style-gated particle aura + audio voice)
//!         · avatar::craft    (the craft type a vehicle is drawn as)
//!         · avatar::body     (proportions)
//!         · avatar::vehicle_blueprint (the vehicle counterpart: hull /
//!                             cabin / fuselage proportions)
//!         · avatar::gait     (cadence/bounce/sway)
//! ```
//!
//! A vehicle's silhouette is drawn by its craft type's own builder over one
//! profile (`crate::pds::avatar::default_visuals`); the tagged part catalogue
//! that composed the airship until #1657 is gone.
//!
//! Resolution rule: record-authored values always win. The derivers fill
//! in fields that aren't explicitly set on the PDS record, so a brand-new
//! user (no record yet) sees a fully-seeded room/avatar while authored
//! rooms keep their stored overrides.

pub mod avatar;
pub mod band;
pub mod hash;
pub mod oklch;
pub mod room;
pub mod scene;

/// A set of per-axis re-roll locks that can hunt for a seed satisfying them
/// (#1005).
///
/// Both pin sets - [`AvatarPins`] and [`scene::ScenePins`] - are editor UI
/// state that never reaches a record, and both answer exactly this one
/// question. Naming it lets the editor-side cache and seed row be written
/// once against the trait instead of twice against the two types; the
/// direction matters, so the trait lives here with its implementors rather
/// than in `ui`.
pub trait SeedPins: Copy + PartialEq {
    /// The first seed at or after `start` whose seeded derivation satisfies
    /// every pinned axis, or `None` if there is none. With nothing pinned
    /// this is `start` itself, so the un-pinned path stays bit-identical to
    /// the pre-#1005 re-roll.
    ///
    /// Derivation rather than *character*: [`AvatarPins`]'s craft axis is a
    /// second draw off the anchor rather than a field on it, so its
    /// predicate takes the seed (#1380).
    ///
    /// `None` has two causes, and an implementation may have either. The
    /// hunt walked its whole cap without a match - vanishingly unlikely for
    /// a pin set that is reachable at all - or the set cannot be satisfied
    /// by construction and was answered without a single trial, which is
    /// what [`AvatarPins::is_reachable`] does for the one dependent axis.
    fn find_seed(&self, start: u64) -> Option<u64>;
}

impl SeedPins for AvatarPins {
    fn find_seed(&self, start: u64) -> Option<u64> {
        AvatarPins::find_seed(self, start)
    }
}

impl SeedPins for scene::ScenePins {
    fn find_seed(&self, start: u64) -> Option<u64> {
        scene::ScenePins::find_seed(self, start)
    }
}

pub use avatar::{
    AirplaneBlueprint, AirplaneType, AirshipBlueprint, AirshipType, ArmouredVariant, AvatarBody,
    AvatarCharacter, AvatarFx, AvatarGait, AvatarPalette, AvatarPins, AvatarVoice, BoatBlueprint,
    BoatType, BodyArchetype, BuggyVariant, ChassisFamily, CraftType, FinishRegister,
    HelicopterBlueprint, HelicopterType, LongshipVariant, MaterialKit, NOMINAL_AIRFRAME_LEN,
    NOMINAL_AIRSHIP_LEN, NOMINAL_BODY_LEN, NOMINAL_FUSELAGE_LEN, NOMINAL_HULL_LEN, OrnatenessTier,
    ParticleAura, RoadsterBody, RoadsterTop, RoadsterWheels, RoverVariant, RunaboutVariant,
    ScowLoad, SkiffBlueprint, SkiffType, SloopHull, SloopRig, StylizationTier, TugVariant,
    VehicleBlueprint, VehicleStance, WagonBody, WearTier, craft_axis,
};
// Re-exported as a module, not item by item: the mood groups are read as a
// named set (`mood::NEON`), and the boat builders reach them from outside
// this module.
pub use avatar::mood;
pub use hash::{fnv1a_64, fnv1a_64_continue};
pub use room::{
    AmbientParticles, AmbientRecipe, Atmosphere, BERLIN_SHARE, BUILD_SLOPE_LIMIT, BiomeTextures,
    BuildableRegion, GatewaySpot, GroundTextureParams, MonumentSpot, ParticleMood, RegionSource,
    RockScatters, RockTextureParams, RoomPalette, Settlement, SettlementCluster, SettlementMember,
    SettlementPlan, SignatureHour, SourceKind, SplatRule, TerrainProbe, TerrainShape, ThemeAccent,
    ThemeGrade, TreeScatter, TreeScatters, TreeSpecies, WaterDynamics, theme_grading,
    theme_luminosity,
};
pub use scene::{
    BiomeArchetype, EscalationBand, EscalationTier, LandformArchetype, ProsperityBand,
    ProsperityTier, SceneCharacter, ScenePins, ThemeArchetype, pick, pick_weighted, range_f32,
    signed_unit_f32, unit_f32,
};
