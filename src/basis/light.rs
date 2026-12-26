//! The light of a world whose record says nothing of it: sun, shade, sky.

/// Illuminance of the sun-like directional light (lux).
pub const ILLUMINANCE: f32 = 15_000.0;

/// Brightness of the scene-wide ambient light.
pub const AMBIENT_BRIGHTNESS: f32 = 400.0;

/// World-space position of the directional light source.
pub const LIGHT_POS: [f32; 3] = [50.0, 40.0, 50.0];

/// Sun colour (warm daylight, sRGB).
pub const SUN_COLOR: [f32; 3] = [0.98, 0.95, 0.82];

/// The sky overhead before a room record says otherwise. sRGB hex ≈
/// #888888.
pub const SKY_COLOR: [f32; 3] = [0.533, 0.533, 0.533];

/// What Bevy's ambient light gave a matte surface of its level:
/// `EnvBRDFApprox(colour, F_AB(1, NdotV))`, whose scale at
/// roughness 1 is 0.4524 at any view angle (bevy_pbr 0.20's
/// `pbr_lighting.wesl`, its polynomial `F_AB` as in 0.19 - Bevy's
/// `dfg_lut` feature, off here, would read a table instead).
pub const BEVY_AMBIENT_DIFFUSE: f32 = 0.4524;
