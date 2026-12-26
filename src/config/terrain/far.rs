//! The land behind a world's edge (`terrain::far`, #2091). Distances are
//! metres past the edge unless they say otherwise.

/// Points round the real edge the far land starts from, and round
/// each loop behind it: 12 to 13 thousand triangles in all, the first
/// two loops the finer for lying against the real ground.
pub const EDGE_POINTS: usize = 1024;
pub const SEGMENTS: usize = 384;
/// How far under the real land's edge the mesh is tucked, and how
/// far below its surface: what shows, if anything, where its coarser
/// line leaves the real edge's by a few centimetres.
pub const TUCK_IN: f32 = 3.0;
pub const TUCK_UNDER: f32 = 0.6;
/// The edge's rise outward is read over this, taken no steeper than
/// this (m/m), and has died away after a few times this.
pub const SLOPE_OVER: f32 = 12.0;
pub const SLOPE_MOST: f32 = 0.5;
pub const SLOPE_FADES: f32 = 45.0;
/// How far a loop wanders in and out, as a share of its distance.
pub const WANDER: f32 = 0.3;
/// The sea bed's depth out there, and how far over the water land
/// that is no bay keeps.
pub const SEA_BED: f32 = 16.0;
pub const SHORE: f32 = 3.0;
/// A sea at this share of the terrain's height or more leaves a world
/// of islands (the archipelagos'), which lies in open water.
pub const ISLANDS_FROM: f32 = 0.27;
/// Sand whose green stops under this share is a desert's; more green
/// is a coast's or a savanna's.
pub const DUNES_UNDER_GRASS: f32 = 0.33;
/// The terrain heights (m) from which a world lies among ridges, and
/// from which it lies under a range, where its talus angle leaves its
/// slopes this steep.
pub const RIDGES_FROM: f32 = 44.0;
pub const RANGE_FROM: f32 = 55.0;
pub const RANGE_TALUS: f32 = 0.28;
/// A snow band starting under this share of the height is a cold
/// world's: its far heights are white. Over it they stay this far
/// under the snow.
pub const SNOW_WORLD: f32 = 0.9;
pub const UNDER_SNOW: f32 = 0.12;
/// How much steeper the splat rules read a far slope than the mesh
/// draws it.
pub const STEEPER: f32 = 2.2;
/// How high the woods round a square of Berlin rise over the fields,
/// and how much of its green they are.
pub const PLAIN_RISE: f32 = 62.0;
pub const PLAIN_WOODS: f32 = 0.8;
/// Over how far the edge's own weights fade into the far land's.
pub const SEAM_M: f32 = 45.0;
/// From how far off (m from the eye) the ground and the sea lie in
/// the far air (`sky_common.wesl`'s `far_air`) and take no more of
/// the room's fog: about as far as a person in the middle of a world
/// stands from its edge, so all within it looks as it did.
pub const AIR_FROM: f32 = 600.0;
/// Metres from the eye at which the far land and the far sea begin
/// to go into the sky for good, and have gone: before either ends.
/// `water.wesl` holds the same two.
pub const GONE_FROM: f32 = 2600.0;
pub const GONE_BY: f32 = 5400.0;
/// How far the sea runs on.
pub const SEA_OUT: f32 = 6000.0;
