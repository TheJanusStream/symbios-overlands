/// Base colour of the terrain material before textures are uploaded.
pub const PLACEHOLDER_COLOR: [f32; 3] = [0.35, 0.55, 0.25];
pub const PLACEHOLDER_ROUGHNESS: f32 = 0.9;
/// Perceptual roughness once real splat textures are applied.
pub const MATERIAL_ROUGHNESS: f32 = 0.85;
/// Specular reflectance of the ground, textured and placeholder
/// alike (#1467). `StandardMaterial`'s 0.5 (F0 0.04) put a sheen on the
/// ground seen toward a low sun that swamped its albedo: every hill
/// read as tan sand whatever its texture. Measured in the
/// Understory with the sun 20 degrees up, mean sRGB, sunlit ground
/// read (102, 84, 58) at 0.5, (74, 59, 38) at 0.25 and (40, 31, 16)
/// at 0.10, and shaded ground (30, 28, 24), (18, 16, 10) and (14,
/// 12, 6): the environment's specular goes with the reflectance,
/// so shade darkens too, too far at 0.10. 0.25, the middle step, is
/// the owner's choice (2026-09-27); the placeholder wears it too.
pub const MATERIAL_REFLECTANCE: f32 = 0.25;
/// PBR metallic factor once real splat textures are applied.
pub const MATERIAL_METALLIC: f32 = 0.0;
/// Blend sharpness for triplanar axis transitions.
pub const TRIPLANAR_SHARPNESS: f32 = 4.0;

/// Height above the water line (m) over which the damp-ground
/// darkening fades out (#913, WS5 step 3).
///
/// Deliberately close to the riparian scatter band that puts reeds
/// at `[0, 3.5] m`: the darkened ground and the plants growing on
/// it should be the same margin, or the shoreline reads as two
/// unrelated effects that happen to be near each other.
pub const MOISTURE_DEPTH: f32 = 4.0;
/// How much darker fully-damp ground goes, as a fraction removed
/// from the blended albedo at (and below) the water line, easing to
/// zero by [`MOISTURE_DEPTH`] above it.
///
/// Damp soil really is markedly darker than dry, but this is a
/// multiply on top of the #900-tuned palette rather than a change
/// to it - so it must stay modest enough that it reads as wet
/// ground and never as a different biome.
pub const MOISTURE_STRENGTH: f32 = 0.28;
/// The span (m) a lake's level is written over, about the ground at
/// each vertex, in the weight map's second layer (#1727,
/// `ground_cover::lake_layer`): in a byte's 255 steps of 6 cm, half
/// of it - twice [`MOISTURE_DEPTH`] - either way, so the whole damp
/// margin reads true. Ground further under its lake reads as that far
/// under, and further over it as that far over, where no band reaches.
pub const LAKE_SPAN: f32 = 4.0 * MOISTURE_DEPTH;

/// View distance (m) where the splat albedo starts cross-fading to
/// each layer's mean colour (#1320).
///
/// A texture tile covers 11.36 m ([`crate::basis::ground::TILE_SCALE`] across the
/// 1022 m world), so a few hundred metres out it spans only a few
/// tens of pixels (20-30 px in `render --terrain`'s 640-px tiles at
/// 300-600 m). By then the mips have correctly filtered away the
/// per-texel crumb that masks the repeat, and what is left, the
/// tile's own low-frequency residue, recurs exactly once per tile as
/// a regular cross-hatch. #1320 bisected it to the albedo; the normal
/// maps and the mesh do not carry it. Fading to the mean removes the
/// repeat, together with detail nobody can resolve at that range.
/// Ground nearer than 100 m is untouched (4 % faded at 125 m, 16 % at
/// 150 m).
pub const ALBEDO_FADE_NEAR: f32 = 100.0;
/// View distance (m) where the albedo is fully each layer's mean
/// colour. It must sit inside the fog's
/// [`crate::basis::fog::VISIBILITY`] (asserted in
/// `config/mod.rs`): the fade has to finish while the fog still shows
/// the ground, or the far ground left in view keeps the repeat.
pub const ALBEDO_FADE_FAR: f32 = 300.0;
