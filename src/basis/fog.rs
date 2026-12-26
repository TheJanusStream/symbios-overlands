//! The haze of a world whose record leaves it open.

/// sRGBA colour of the atmospheric haze (matches a mid-sky tone).
pub const COLOR: [f32; 4] = [0.35, 0.48, 0.66, 1.0];

/// Visibility distance (m) at which objects retain ≥ 5 % contrast.
pub const VISIBILITY: f32 = 350.0;

/// Atmospheric extinction colour (light lost to absorption), sRGB.
pub const EXTINCTION_COLOR: [f32; 3] = [0.35, 0.5, 0.66];

/// Atmospheric inscattering colour (light gained from the sun), sRGB.
pub const INSCATTERING_COLOR: [f32; 3] = [0.8, 0.844, 1.0];

/// sRGBA colour of sun-tinted fog (alpha controls influence strength).
pub const DIRECTIONAL_LIGHT_COLOR: [f32; 4] = [1.0, 0.95, 0.85, 0.5];

/// Exponent controlling how tightly the sun glow concentrates.
pub const DIRECTIONAL_LIGHT_EXPONENT: f32 = 30.0;
