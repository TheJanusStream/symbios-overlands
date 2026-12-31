//! Room-scope DID-seeded derivers.
//!
//! Each submodule owns one parameter group of the room - palette, the theme
//! identity accent, biome textures, atmosphere, the signature hour and the climate
//! a world on its own terrain stands in ([`hour`], [`climate`]), tree / rock
//! / ground-cover / particle scatters, and the ambient-audio bed. What a world
//! is made of is composed: the [`land`], read by all that follows through the
//! [`siting`] probe; the [`town`] on it, with its social gateway and owner
//! monument at the viewpoint a visitor arrives at ([`viewpoint`], in one of the
//! [`layout`]s); and round it a [`feature`], [`fields`], a jetty ([`crafts`])
//! and [`woods`]. [`sketch`] shows a world that is laid out and not built, by a
//! [`model`] of its land or a map of its [`district`], and in [`words`]. They share the
//! [`crate::seeded::SceneCharacter`] anchor so the derived values stay
//! internally coherent - see the module-level docstring on
//! [`super`] for the full data flow.
//!
//! [`build`] is the odd one out: it derives nothing itself, it *assembles* -
//! it is where every other submodule's derived shape is wired into a
//! `RoomRecord`, and it is the entry point (`build_room`) that
//! `crate::build_room` forwards to.

pub mod accent;
pub mod afoot;
pub mod atmosphere;
pub mod audio;
pub mod build;
pub mod climate;
#[cfg(test)]
mod craft_room_tests;
pub mod crafts;
mod district;
mod dwellers;
mod exotic;
pub mod feature;
pub mod fields;
pub mod finds;
pub mod games;
pub mod gateway;
pub mod grass;
pub mod groundcover;
pub mod heard;
pub mod hour;
pub mod identity;
pub mod lake;
pub mod land;
pub mod layout;
pub mod life;
pub mod model;
pub mod monument;
pub mod palette;
pub mod particles;
pub mod paths;
pub mod rocks;
pub mod scatters;
pub mod settlement;
pub mod siting;
pub mod sketch;
pub mod strange;
pub mod terrain;
pub mod textures;
pub mod town;
pub mod viewpoint;
pub mod woods;
pub mod words;

pub use accent::{ThemeAccent, ThemeGrade, theme_grading, theme_luminosity};
pub use atmosphere::{Atmosphere, WaterDynamics};
pub use audio::AmbientRecipe;
pub use gateway::GatewaySpot;
pub use grass::SeededGrass;
pub use groundcover::{GroundCoverScatter, GroundCoverScatters, GroundCoverSpecies};
pub use hour::{Mood, SignatureHour};
pub use monument::MonumentSpot;
pub use palette::RoomPalette;
pub use particles::{AmbientParticles, ParticleMood};
pub use rocks::{RockScatter, RockScatters};
pub use scatters::{TreeScatter, TreeScatters, TreeSpecies};
pub use settlement::{SettlementCluster, SettlementMember, SettlementPlan};
pub use siting::TerrainProbe;
pub use terrain::{SplatRule, TerrainShape};
pub use textures::{BiomeTextures, GroundTextureParams, RockTextureParams};
pub use viewpoint::Viewpoint;
