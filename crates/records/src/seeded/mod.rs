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
pub mod game;
pub mod hash;
pub mod names;
pub mod oklch;
pub mod recipe;
pub mod scene;
pub mod sink;
pub mod source;
mod suited;

pub use avatar::{
    AirplaneBlueprint, AirplaneType, AirshipBlueprint, AirshipType, ArmouredVariant, AvatarBody,
    AvatarCharacter, AvatarFx, AvatarGait, AvatarHolds, AvatarKind, AvatarLine, AvatarPalette,
    AvatarPart, AvatarPins, AvatarRecipe, AvatarSeed, AvatarVoice, BoatBlueprint, BoatType,
    BodyArchetype, BuggyVariant, ChassisFamily, CraftType, FinishRegister, HelicopterBlueprint,
    HelicopterType, LongshipVariant, MaterialKit, NOMINAL_AIRFRAME_LEN, NOMINAL_AIRSHIP_LEN,
    NOMINAL_BODY_LEN, NOMINAL_FUSELAGE_LEN, NOMINAL_HULL_LEN, OrnatenessTier, ParticleAura,
    RoadsterBody, RoadsterTop, RoadsterWheels, RoverVariant, RunaboutVariant, ScowLoad,
    SkiffBlueprint, SkiffType, SloopHull, SloopRig, StylizationTier, TugVariant, VehicleBlueprint,
    VehicleStance, WagonBody, WearTier, craft_axis,
};
// Re-exported as a module, not item by item: the mood groups are read as a
// named set (`mood::NEON`), and the boat builders reach them from outside
// this module.
pub use avatar::mood;
pub use blueprint::{Blueprint, Quarter};
pub use game::Game;
pub use hash::{fnv1a_64, fnv1a_64_continue};
pub use recipe::{Aspect, Hold, Holds, LandKind, PlaceKind, Recipe, Sliders};
pub use scene::{
    BiomeArchetype, EscalationBand, EscalationTier, LandformArchetype, ProsperityBand,
    ProsperityTier, SceneCharacter, ThemeArchetype, pick, pick_weighted, range_f32,
    signed_unit_f32, unit_f32,
};
pub use source::{BERLIN_SHARE, RegionSource, SourceKind};
