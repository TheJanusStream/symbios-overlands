//! How water looks where a record leaves it open.

/// Tiling frequency of the close-distance detail normal (per world-m).
pub const DEFAULT_NORMAL_SCALE_NEAR: f32 = 0.85;

/// Tiling frequency of the far-distance detail normal (per world-m).
/// Much coarser than the near tile so the two scales blend without
/// showing the per-pixel grain that produced the "repetitive at a
/// distance" artifact on the old sum-of-sines implementation.
pub const DEFAULT_NORMAL_SCALE_FAR: f32 = 0.08;

/// sRGB tint applied to wave crests via cheap subsurface scattering.
pub const DEFAULT_SCATTER_COLOR: [f32; 3] = [0.18, 0.45, 0.42];

/// Default shore-foam band width (m). Defaults to 0.0 (no
/// shoreline foam) so un-authored rooms render unchanged;
/// raise it per water body to fade foam in where the water
/// meets terrain (consumed via the camera's opaque depth
/// prepass).
pub const DEFAULT_SHORE_FOAM_WIDTH: f32 = 0.0;

/// Specular sun-glitter highlight strength.
pub const DEFAULT_SUN_GLITTER: f32 = 1.8;

// The far detail-normal tile is "much coarser than the near tile so the two
// scales blend": equal or inverted scales are the distance-repetition
// artifact the pair exists to break up.
const _: () = assert!(DEFAULT_NORMAL_SCALE_FAR < DEFAULT_NORMAL_SCALE_NEAR);
