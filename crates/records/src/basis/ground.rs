//! The ground's textures and the blades of its grass, where a record leaves them open.

/// How many times the tiling textures repeat across the terrain.
pub const TILE_SCALE: f32 = 90.0;

/// Ground-splat layer resolution (pixels per side). Terrain layers are
/// viewed up close and tile across the whole world, so they stay at the
/// historical high resolution. This is the default for a fresh terrain
/// record's `texture_size`; an authored record may override it.
pub const SPLAT: u32 = 512;

/// A blade's height (m) and its width at the root (m).
pub const BLADE_HEIGHT: f32 = 0.42;

pub const BLADE_WIDTH: f32 = 0.06;
