//! Bake resolutions for the procedural-texture pipeline, split by render
//! class so each can be tuned independently. These are the single source of
//! truth for the dimensions handed to `bevy_symbios_texture`; a future
//! revision may promote them to per-record or per-quality-tier settings, but
//! for now they are behaviour constants.

/// General surface- and card-material resolution (pixels per side) for
/// every procedural material baked through
/// `crate::world_builder::material::build_procedural_material` - catalogue
/// constructs, primitives, foliage cards, avatars. Halved from the old
/// 512 to cut bake time and memory; close-up architecture is the main
/// place the drop is visible, and the per-class split lets that be
/// raised again in isolation if needed.
pub const SURFACE: u32 = 256;
/// Per-atlas-cell resolution (pixels per side) for particle sprite
/// sheets. A sprite emitter bakes one `variant_rows × variant_cols`
/// atlas; multiplying this by the cell count gives the image size, so a
/// lone glow is 128² while a 4×4 variant atlas is 512². Particles are
/// small and short-lived on screen, so the per-cell budget is the
/// smallest of the three classes.
pub const PARTICLE_CELL: u32 = 128;
