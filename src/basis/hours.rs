//! Time of day (#1677): how a room's noon light becomes the light of
//! its other hours (`crate::time_of_day`). Angles are the sun's
//! altitude above the horizon, in degrees.

/// The air's extinction per unit of air mass, red, green and blue:
/// blue scatters most, so the sun reddens as it sinks and its light
/// crosses more air.
pub const EXTINCTION: [f32; 3] = [0.08, 0.14, 0.30];
/// How much of that dimming is drawn, as a power of the share that
/// comes through: 1 is the air's own, 0 none. An eye opens as the
/// light goes, and this is that, at the camera's one exposure (as
/// [`MOON_SHARE`] is by night): at 5 degrees the sun keeps about
/// half of noon's light in place of a quarter (#2089).
pub const DIMMING: f32 = 0.45;
/// How much of the reddening, the same way: more than the air's own,
/// for the shade's fill pales a low sun's gold.
pub const REDDENING: f32 = 1.4;
/// The sun's light fades in over these altitudes, from none to all.
pub const SUN_FADE_DEG: (f32, f32) = (-4.0, 6.0);
/// The lights that show from dusk to dawn (#1782, a lit room behind
/// a window): all on with the sun under the first altitude, out over
/// the second. A golden hour's low sun (7 to 12 degrees) has some on,
/// a blue hour's nearly all.
pub const LIGHTS_DEG: (f32, f32) = (-2.0, 14.0);
/// The moon's fades out over these sun altitudes, from all to none:
/// clear of the sun's, so the key light passes from one to the other
/// where neither gives any, and the moon's disc brightens in rather
/// than appearing.
pub const MOON_FADE_DEG: (f32, f32) = (-12.0, -5.0);
/// The moon's light: this share of the room's noon sun, kept within
/// these bounds (lux) and never above the noon sun's own. An eye
/// adapts to the night; the compressed range is that adaptation, at
/// the camera's one exposure.
pub const MOON_SHARE: f32 = 0.09;
pub const MOON_LUX: (f32, f32) = (800.0, 2_000.0);
/// The moon's colour (sRGB): a cool silver.
pub const MOON_COLOR: [f32; 3] = [0.78, 0.86, 1.0];
/// The sky's light goes from night's to day's over these altitudes.
pub const SKY_FADE_DEG: (f32, f32) = (-10.0, 8.0);
/// A low sun's sky, overhead and at the horizon: this share of the
/// noon sky's light with the sun on the horizon, all of it from this
/// altitude up. The horizon dims with the rest: it is what the water
/// reflects at a glance and what far land hazes into, and a horizon
/// kept at noon's brightness over a dimmed land paints both pale.
pub const LOW_SKY_SHARE: f32 = 0.65;
pub const LOW_SKY_FULL_DEG: f32 = 25.0;
/// Night's sky and horizon: this share of noon's (linear), with this
/// dark blue (linear) beneath - dark enough that the stars come out.
pub const NIGHT_SHARE: f32 = 0.05;
pub const NIGHT_SKY: [f32; 3] = [0.0072, 0.0144, 0.0528];
/// The blue hour (#2089): round sunset the sky overhead goes toward
/// this blue (linear), which is there whatever the room's noon - the
/// high air still in the sun - and the horizon, a little brighter
/// (`TWILIGHT_HORIZON`), less far, so it keeps its glow. It comes in
/// over the first pair of altitudes and goes over the second. A noon
/// sky darkened alone is brown-black.
pub const TWILIGHT: [f32; 3] = [0.05, 0.10, 0.26];
pub const TWILIGHT_SHARE: f32 = 0.6;
pub const TWILIGHT_HORIZON: f32 = 1.4;
pub const TWILIGHT_HORIZON_SHARE: f32 = 0.3;
pub const TWILIGHT_RISE_DEG: (f32, f32) = (-12.0, -5.0);
pub const TWILIGHT_FADE_DEG: (f32, f32) = (-1.0, 6.0);
/// The horizon's glow round sunrise and sunset: it rises over the
/// first pair of altitudes and fades over the second.
pub const GLOW_RISE_DEG: (f32, f32) = (-8.0, -1.0);
pub const GLOW_FADE_DEG: (f32, f32) = (6.0, 22.0);
/// How far the glow warms the horizon toward the low sun's colour.
pub const GLOW_SHARE: f32 = 0.65;
/// The ambient light: this share of noon's at night, all of noon's
/// from the second altitude, rising over the pair. It goes later than
/// the sun does, so a dusk with neither sun nor moon has light.
pub const NIGHT_AMBIENT_SHARE: f32 = 0.36;
pub const AMBIENT_FADE_DEG: (f32, f32) = (-14.0, 32.0);
/// How far a turning day's hour moves before the room's light is
/// drawn anew: a minute of its day, a quarter degree of the sun's
/// arc. Each new drawing rebuilds the sky light's maps. The shortest
/// day, a minute, draws about 24 times a second: in Chromium's
/// WebGL2 that cost no frame rate against a standing hour, with the
/// processor slowed four times too, and the memory its rebuilds
/// leave was collected over ten minutes of it (#1677).
pub const HOUR_STEP: f32 = 1.0 / 60.0;
