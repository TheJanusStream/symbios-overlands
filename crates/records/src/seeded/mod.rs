//! The words a seed speaks: who somebody's world and avatar are, before
//! anything of them is built.
//!
//! A DID hashes to a seed ([`hash`]); the seed draws a world's character - its
//! theme, land, climate, how rich and how safe it is ([`scene`]) - and an
//! avatar's ([`avatar`]): its craft type, style, wear, palette, proportions.
//! These are plain values and the tables they are drawn from. They name no
//! catalogue entry and build nothing, so everything that does build stands
//! above them: the vehicles (`overlands_vehicles`), the catalogue's items,
//! which are tagged with themes and bands, the seeded worlds
//! (`overlands_worlds`) and the editors, which offer the same words to
//! a person.
//!
//! Every consumer reads the FNV-1a hash and the ChaCha8 seeding from here, so
//! peers visiting the same DID derive bit-exact identical defaults.

pub mod avatar;
pub mod band;
pub mod blueprint;
pub mod hash;
pub mod names;
pub mod oklch;
pub mod recipe;
pub mod scene;
pub mod sink;
pub mod source;
mod suited;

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
pub use blueprint::{Blueprint, Quarter};
pub use hash::{fnv1a_64, fnv1a_64_continue};
pub use recipe::{Aspect, LandKind, PlaceKind, Recipe, Sliders};
pub use scene::{
    BiomeArchetype, EscalationBand, EscalationTier, LandformArchetype, ProsperityBand,
    ProsperityTier, SceneCharacter, ScenePins, ThemeArchetype, pick, pick_weighted, range_f32,
    signed_unit_f32, unit_f32,
};
pub use source::{BERLIN_SHARE, RegionSource, SourceKind};
