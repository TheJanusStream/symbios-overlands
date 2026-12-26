//! Room-record → ECS compile engine: incremental (per-placement diff)
//! and time-sliced (per-frame budget).
//!
//! The engine itself is [`executor::compile_room_record`] - see the
//! [`executor`] module docs for the plan/execute split and why both
//! halves exist for the wasm build. This module is wiring + re-exports
//! only.
//!
//! ## Sub-module map
//!
//! * [`executor`] - the `compile_room_record` system: the planning
//!   diff ([`job::unit_fingerprint`] vs [`job::CompiledWorld`]) and the
//!   sliced unit builder (`start_unit` / `step_unit`).
//! * [`job`] - [`CompiledWorld`] / [`CompileJob`] state, the unit
//!   fingerprint, the slice budget, and the resume cursors.
//! * [`spawn_ctx`] - [`SpawnCtx`] (the write-context shared with every
//!   sibling spawner module), [`GeneratorCaches`] system param,
//!   [`MAX_ROOM_ENTITIES`] cap +
//!   [`budget_exceeded`] gate, and [`spawn_ctx::transform_from_data`].
//! * [`water`] - [`water::room_water_level`] sea-level lookup, the water
//!   as drawn ([`water::drawn_water`]: its sea and its lakes, #1760, or
//!   Berlin's own bodies in a geodata region whose core has water, #1724)
//!   and the dry-land relocation walk for water-avoiding placements.
//! * [`environment`] - [`apply_environment_state`] (its own system).
//! * [`scatter`] - sampling helpers and the biome-rule evaluator.
//! * [`census`] - offline replay of the sampling loop, for measuring what
//!   a seeded room actually places (`render --scatter-census`, and the
//!   placed counts `render --triangle-report` multiplies by).
//! * [`dispatch`] - recursive [`spawn_generator`] +
//!   [`dispatch::dispatch_top_level`] walker into the per-generator spawners.
//! * [`contact_recipes`] - [`apply_contact_recipes`] system.

// Native-only: the census replays sampling against a heightmap rebuilt via
// `terrain::rebuild_heightmap_for_record`, which (like the render tool that
// is its only caller) does not exist on wasm.
#[cfg(not(target_arch = "wasm32"))]
mod census;
mod contact_recipes;
mod dispatch;
mod environment;
mod executor;
pub(super) mod job;
mod moved;
pub(crate) mod pad;
pub(crate) mod scatter;
mod slope;
mod spawn_ctx;
pub(crate) mod water;

// External callers (`super::compile::SpawnCtx` etc.) reach these names
// through this re-export. Behavioural surface is identical to the
// pre-refactor flat `compile.rs`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use census::{scatter_census, scatter_points, scatter_yields};
pub(super) use contact_recipes::apply_contact_recipes;
pub use dispatch::spawn_generator;
/// The key a node's caches and grammar diagnostics are filed under (#1250
/// f84) - re-exported so the editor can ask about the SELECTED node rather
/// than its root - and the same key read the other way, for what is filed
/// under a whole generator (#1505).
pub(crate) use dispatch::{is_node_of, synthetic_cache_key};
/// The cheap-lane repaint signal (#1249 f59) - stamped by the World Editor
/// every frame a widget changes, so the atmosphere follows a drag while the
/// broadcast and the recompile keep waiting for the pause.
pub(crate) use environment::EnvironmentPreview;
pub(crate) use environment::apply_environment_state;
pub(super) use executor::compile_room_record;
pub use job::{BuildSlice, CompileJob, CompiledWorld, ReplanRequest};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use scatter::ScatterPreview;
pub(crate) use spawn_ctx::MAX_ROOM_ENTITIES;
pub use spawn_ctx::{GeneratorCaches, SpawnCtx, budget_exceeded};
/// Re-exported so the terrain splat pass reads the room's water from the
/// same single source the scatter sampler does - if the two ever disagreed,
/// the damp margin drawn on the ground and the riparian band the reeds are
/// placed in would sit at different heights (#913). Every reader with a
/// heightmap asks [`drawn_water`], so in a geodata region they all read
/// Berlin's own bodies (#1724), and round a lake its own level (#1760).
pub(crate) use water::{drawn_water, landing_ashore, landing_on, room_water_level};
