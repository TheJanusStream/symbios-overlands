//! Where the camera rests and how far it may turn: a landing's own view is held to it, and a world is composed
//! for it.

/// How wide the world camera sees from top to bottom (radians): 45 degrees,
/// Bevy's own default. The seeder composes a first view with it.
pub const LENS_FOV: f32 = std::f32::consts::FRAC_PI_4;

/// Default camera pitch angle (radians).
pub const ORBIT_PITCH: f32 = 0.4;

/// Default orbit radius (metres from focus point).
pub const ORBIT_RADIUS: f32 = 12.0;

/// Lowest allowed orbit pitch (rad): slightly below horizontal so a
/// player on a ridge can still look up at their avatar; the terrain
/// clamp handles actual ground penetration.
pub const PITCH_LOWER_LIMIT: f32 = -0.3;

/// Highest allowed orbit pitch (rad): just shy of straight-down so
/// the orbit basis never reaches the pole.
pub const PITCH_UPPER_LIMIT: f32 = 1.54;

/// Clearance (m) the terrain clamp keeps between the camera and the
/// ground surface.
pub const TERRAIN_CLEARANCE: f32 = 1.0;
