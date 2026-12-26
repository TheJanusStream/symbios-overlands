//! How deep a building is set into its ground.

/// Sink (m) below the terrain snap so foundations bite into slopes rather than
/// leaving daylight under the downhill edge (matches the settlement deriver).
pub(crate) const FOUNDATION_SINK_M: f32 = 0.35;
