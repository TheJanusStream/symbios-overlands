//! `SplatExtension` material type and type alias used by the terrain renderer.
//!
//! The actual texture generation and weight-map setup live in [`crate::terrain`].
//! This module contains only the Bevy asset / shader plumbing so it can be
//! referenced from both the [`crate::terrain`] module and the crate root
//! without creating a cycle.

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::pds::limits::{MAX_FIELD_CROPS, MAX_FIELDS};

const SPLAT_SHADER_PATH: &str = "shaders/splat.wesl";

/// GPU uniform block shared with `splat.wesl`.
#[derive(Debug, Clone, Default, ShaderType)]
pub struct SplatUniforms {
    /// How many times the tiling textures repeat across the terrain.
    pub tile_scale: f32,
    /// Non-zero enables splat blending; zero passes through the base colour.
    pub enabled: u32,
    /// World-space UV scale for the Rock triplanar projection.
    /// Set to `tile_scale / world_extent` so rock density matches the top-down layers.
    pub triplanar_scale: f32,
    /// Blend sharpness for triplanar axis transitions (4 is a good default).
    pub triplanar_sharpness: f32,
    /// World Y of the room's sea - the datum the damp-ground darkening
    /// measures from (#913), its bodies' own levels aside ([`Self::lakes`]);
    /// where Berlin's own bodies are a region's water and no sea spans it, a
    /// datum far under all ground, which darkens nothing (#1724). Sourced
    /// from `world_builder::compile::drawn_water`, the water the scatter
    /// sampler's riparian band reads, so the darkened margin and the reeds
    /// standing in it agree.
    pub water_y: f32,
    /// Height above `water_y` (m) over which the darkening eases out.
    pub moisture_depth: f32,
    /// Fraction removed from the albedo at the water line. Zero disables
    /// the effect entirely and restores the pre-#913 terrain exactly.
    pub moisture_strength: f32,
    /// View distance (m) where the albedo starts cross-fading to each
    /// layer's mean colour (#1320). The shader fades only while
    /// `albedo_fade_far > albedo_fade_near`, so the zeroed `Default` renders
    /// the pre-#1320 terrain.
    pub albedo_fade_near: f32,
    /// View distance (m) where the albedo is fully each layer's mean colour.
    pub albedo_fade_far: f32,
    /// The weather on the ground (#1683): how wet it is, 0 dry to 1 soaked
    /// (darker, glossy, puddled on the flat).
    pub wetness: f32,
    /// How much snow lies where it has settled, 0 to 1.
    pub snow: f32,
    /// The snow line (world Y): the snow lies over it, its line falling
    /// from over the highest ground to under the lowest as the snow
    /// settles (`terrain::splat::ground_weather`).
    pub snow_line: f32,
    /// The snow line's edge (m), either side of it.
    pub snow_feather: f32,
    /// How strongly the ground shows the grass growing on it (#1695): 1
    /// while the grass grows, 0 while it is off - and in the zeroed
    /// `Default`, so a ground without grass renders as before.
    pub grass_carpet: f32,
    /// The share of the room's blades that are dry.
    pub grass_dry_share: f32,
    /// How stormy the wind is, 0 to 1 (#1684): a storm's gust fronts lean
    /// the grass harder, and the ground shows them.
    pub storm: f32,
    /// The room's blades' colour at the root, linear RGB in `xyz`
    /// (`grass::profile::GrassProfile`). The three scalars above bring the
    /// block to 64 bytes, where this one starts on its 16-byte boundary.
    pub grass_base: Vec4,
    /// Their colour at the tip, linear RGB in `xyz`.
    pub grass_tip: Vec4,
    /// A dry blade's colour, linear RGB in `xyz`.
    pub grass_dry: Vec4,
    /// How thickly the grass grows on each splat layer, 0 to 1.
    pub grass_layer_density: Vec4,
    /// The wind the grass leans in: its direction in `xy`, its speed (m/s)
    /// in `z`, and in `w` how far it leans the grass, as a share of
    /// `config::grass::WIND_LEAN` (#1700).
    pub wind: Vec4,
    /// The grass's flowers (#1700): their mean colour, linear RGB in `xyz`,
    /// and in `w` the share of the blades that are flowers.
    pub grass_flower: Vec4,
    /// The grass's shape (#1702): how much it grows in tussocks and clumps
    /// in `x`, how much of the ground it hides in `y` (its
    /// `carpet_depth`).
    pub grass_shape: Vec4,
    /// The room's lakes (#1727), each at its own level: `x` 1 where the
    /// weight map's second layer carries them in its green and blue
    /// (`ground_cover::lake_layer`) - their damp margins, and where the snow
    /// and the grass stop at their water - and 0 in a room with none, whose
    /// ground draws as before; `y` the span its green is read over
    /// ([`crate::config::terrain::splat::LAKE_SPAN`]).
    pub lakes: Vec4,
    /// The world's fields (#1791): how many in `x`, to [`MAX_FIELDS`] - the
    /// arrays below hold that many - and none in the zeroed `Default`, which
    /// draws the ground as before them; the ground layer they are painted in
    /// (the paths') in `y`, whose grain their crops keep.
    pub fields: Vec4,
    /// Each field's frame: its middle (world XZ) in `xy`, the unit direction
    /// its strips run along in `zw`.
    pub field_frame: [Vec4; MAX_FIELDS],
    /// Each field's half length and half depth (m) in `xy`, its strips'
    /// width in `z`, how many crops it turns through in `w`.
    pub field_size: [Vec4; MAX_FIELDS],
    /// Each field's crops in turn, linear RGB: field `i`'s `j`th at
    /// `4 i + j`.
    pub field_crops: [Vec4; MAX_FIELDS * MAX_FIELD_CROPS],
    /// The sky the far land fades into (#2091, `terrain::far`): its colour
    /// overhead (linear RGB) in `xyz` and the haze's depth straight up in
    /// `w`, as the sky's shader is given them.
    pub far_sky: Vec4,
    /// The far air: the horizon's distance (m) in `x`, from how far off the
    /// eye the ground lies in it in `y` (0: never, the room's own fog
    /// throughout), and the metres at which the ground begins to go into
    /// the sky for good and has gone in `zw`.
    pub far_air: Vec4,
    /// Over how far past the edge (m) the weight map's last weights fade
    /// into the far land's own in `x`; how much of its green is woods in
    /// `y`.
    pub far_look: Vec4,
    /// How many times as often as `tile_scale` says each layer repeats
    /// (`SovereignMaterialConfig::layer_repeats`).
    pub layer_repeats: Vec4,
}

/// GPU uniform block for the avatar-interaction stains overlay
/// (Phase 3, #245), shared with `splat.wesl`.
///
/// Padded to 16 bytes so the UBO meets WebGL2's `min_uniform_buffer_offset_alignment`
/// /  binding-size constraint (DownlevelFlags::BUFFER_BINDINGS_NOT_16_BYTE_ALIGNED
/// is unsupported on WebGL2; the device-side validator rejects a struct sized 8).
/// Mirror the trailing `_pad` fields in `StainsUniforms` in `splat.wesl`.
#[derive(Debug, Clone, Default, ShaderType)]
pub struct StainsUniforms {
    /// World-space side length (m) the toroidal stains texture tiles
    /// over. Shader samples it at `fract(world.xz / world_period)`.
    pub world_period: f32,
    /// Non-zero enables the stains modulation; zero passes terrain
    /// through unchanged (backward-compat when no stamper is active).
    pub enabled: u32,
    pub _pad0: u32,
    pub _pad1: u32,
}

/// Texture bind slots the splat material's extension consumes: the weight map,
/// the albedo + normal `2d_array`s and the stains overlay. Surfaced as the
/// `runtime.texture_bind_slots` gauge (C-5). It is the extension's own share:
/// on the WebGL2 build Bevy's view and `StandardMaterial` put eleven more in
/// the same pipeline (#1672, #1680), twelve off it with the depth prepass's.
pub const SPLAT_TEXTURE_BIND_SLOTS: u32 = 4;

/// [`MaterialExtension`] that drives `splat.wesl`.
///
/// Bind-group slots (group `MATERIAL_BIND_GROUP`, 100 +):
/// - 100/101  weight map, a two-layer `texture_2d_array` (the weights, then
///   the shelter from what falls in the second layer's red, #1685) + sampler
/// - 102/103  albedo `texture_2d_array` (4 layers) + sampler
/// - 104/105  normal `texture_2d_array` (4 layers) + sampler
/// - 106      [`SplatUniforms`] uniform
/// - 107/108  stains overlay (RGBA: wet/dust/footprint) + sampler
/// - 109      [`StainsUniforms`] uniform
///
/// Every build carries the stains overlay since #1681. When it came, the
/// WebGL2 build left it out: wgpu-hal's GLES backend caps each fragment
/// shader at `MAX_TEXTURE_SLOTS = 16` (WebGL2's `MAX_TEXTURE_IMAGE_UNITS`),
/// and the splat material sat right at that ceiling - the overlay was the
/// +1 that panicked pipeline creation at wgpu-hal-27.0.4/src/gles/device.rs:87
/// (`self.sampler_map[16]` overflow).
///
/// Measured again on Bevy 0.19 (#1672), the ceiling is no longer that close.
/// The GLES backend gives every texture in a pipeline's layout a slot, used
/// or not: the view's five (two shadow maps, the transmission texture - the
/// camera is HDR, for its bloom; without HDR Bevy tonemaps in the shader and
/// binds its LUT, a sixth - and the sky light's two maps, #1680),
/// `StandardMaterial`'s six (none of Bevy's optional PBR texture features is
/// on) and the extension's four: 15 of 16. A WebGL2 build with the overlay
/// and the sky light first ran on 2026-10-16.
///
/// Bevy 0.20 puts the transmission texture in the view's layout only for a
/// camera with `ScreenSpaceTransmission`, which none of ours has: measured
/// live on 2026-12-04 (#2000) the view's are four and the terrain's 14 of
/// 16. `tests/shader_guards.rs` still counts the view's as five, the fifth a
/// margin kept for that texture, so by its count the terrain stands at 15.
/// The WebGPU view's six below hold that texture too: by the same reading
/// they are five and the terrain one short of its 16, which no WebGPU build
/// was measured for.
///
/// WebGPU counts sampled textures and samplers apart, and a world with the
/// overlay and the depth prepass drew whole under WebGPU's minimum limits
/// (`WGPU_SETTINGS_PRIO=webgpu`, 16 of each a stage) - with the sky light's
/// two maps (#1680) at exactly 16 sampled textures: the view's six,
/// `StandardMaterial`'s six and these four. Another texture on the terrain
/// must come out of these, not be added beside them; `tests/shader_guards.rs`
/// holds both builds to their budgets.
#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub struct SplatExtension {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub weight_map: Handle<Image>,

    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    pub albedo_array: Handle<Image>,

    #[texture(104, dimension = "2d_array")]
    #[sampler(105)]
    pub normal_array: Handle<Image>,

    #[uniform(106)]
    pub uniforms: SplatUniforms,

    /// Avatar-interaction stains overlay (#245). Defaults to Bevy's
    /// 1×1 white image; `stains.enabled` stays 0 until the stamper
    /// binds the real texture, so terrain renders unchanged meanwhile.
    #[texture(107)]
    #[sampler(108)]
    pub stains_tex: Handle<Image>,

    #[uniform(109)]
    pub stains: StainsUniforms,
}

impl MaterialExtension for SplatExtension {
    fn fragment_shader() -> ShaderRef {
        SPLAT_SHADER_PATH.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        SPLAT_SHADER_PATH.into()
    }
}

/// Convenience alias used throughout the terrain module.
pub type SplatTerrainMaterial = ExtendedMaterial<StandardMaterial, SplatExtension>;

#[cfg(test)]
mod uniform_layout_tests {
    //! WebGL2 rejects a uniform block whose size is not a multiple of 16
    //! bytes (`DownlevelFlags::BUFFER_BINDINGS_NOT_16_BYTE_ALIGNED` is
    //! unsupported there), and the device-side validator is the only thing
    //! that catches it - so on native everything looks fine and the wasm
    //! deploy fails at pipeline creation with a message that names neither
    //! the struct nor the field that broke it.
    //!
    //! The stains block carries explicit `_pad` fields for that reason, and
    //! the splat block fills its sixteenth scalar before its vectors start.
    //! These tests are what keeps the padding honest when a field is added:
    //! they fail on the machine doing the adding rather than in a browser
    //! later.
    use super::*;
    use bevy::render::render_resource::ShaderType;

    /// `min_size` is what the UBO binding is validated against.
    fn block_size<T: ShaderType>() -> u64 {
        T::min_size().get()
    }

    #[test]
    fn splat_uniforms_block_is_16_byte_aligned() {
        let size = block_size::<SplatUniforms>();
        assert_eq!(
            size % 16,
            0,
            "SplatUniforms is {size} bytes - WebGL2 needs a multiple of 16. \
             Add or adjust a `_pad` field, and mirror it in splat.wesl."
        );
    }

    #[test]
    fn stains_uniforms_block_is_16_byte_aligned() {
        let size = block_size::<StainsUniforms>();
        assert_eq!(size % 16, 0, "StainsUniforms is {size} bytes");
    }

    /// Ordered `(name, type)` pairs of a `struct <name> { .. }` block in
    /// the shader source, ignoring comments and blank lines.
    fn wgsl_fields(src: &str, struct_name: &str) -> Vec<(String, String)> {
        let head = format!("struct {struct_name} {{");
        let start = src.find(&head).expect("struct not found in shader") + head.len();
        let body = &src[start..start + src[start..].find('}').expect("unterminated struct")];
        body.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with("//") && l.contains(':'))
            .map(|l| {
                let (name, ty) = l.split_once(':').expect("filtered on ':'");
                (
                    name.trim().to_string(),
                    ty.trim().trim_end_matches(',').to_string(),
                )
            })
            .collect()
    }

    /// The Rust and WGSL declarations of a uniform block are two hand-written
    /// copies of one layout, and nothing in the build compiles the shader -
    /// it is composed at runtime. So adding a field to one and forgetting the
    /// other produces no error anywhere: the GPU simply reads the block at the
    /// wrong offsets and the terrain renders subtly wrong. Each block's
    /// fields are pinned here in order, with their types, and its size to
    /// what those fields lay out to.
    #[test]
    fn wgsl_uniform_blocks_mirror_the_rust_ones() {
        let src = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/shaders/splat.wesl"
        ))
        .expect("splat.wesl is a tracked asset");
        let field = |name: &'static str, ty: &'static str| (name, ty);
        let splat = [
            field("tile_scale", "f32"),
            field("enabled", "u32"),
            field("triplanar_scale", "f32"),
            field("triplanar_sharpness", "f32"),
            field("water_y", "f32"),
            field("moisture_depth", "f32"),
            field("moisture_strength", "f32"),
            field("albedo_fade_near", "f32"),
            field("albedo_fade_far", "f32"),
            field("wetness", "f32"),
            field("snow", "f32"),
            field("snow_line", "f32"),
            field("snow_feather", "f32"),
            field("grass_carpet", "f32"),
            field("grass_dry_share", "f32"),
            field("storm", "f32"),
            field("grass_base", "vec4<f32>"),
            field("grass_tip", "vec4<f32>"),
            field("grass_dry", "vec4<f32>"),
            field("grass_layer_density", "vec4<f32>"),
            field("wind", "vec4<f32>"),
            field("grass_flower", "vec4<f32>"),
            field("grass_shape", "vec4<f32>"),
            field("lakes", "vec4<f32>"),
            field("fields", "vec4<f32>"),
            field("field_frame", "array<vec4<f32>, 4>"),
            field("field_size", "array<vec4<f32>, 4>"),
            field("field_crops", "array<vec4<f32>, 16>"),
            field("far_sky", "vec4<f32>"),
            field("far_air", "vec4<f32>"),
            field("far_look", "vec4<f32>"),
            field("layer_repeats", "vec4<f32>"),
        ];
        let stains = [
            field("world_period", "f32"),
            field("enabled", "u32"),
            field("_pad0", "u32"),
            field("_pad1", "u32"),
        ];
        for (name, expected, size) in [
            ("SplatUniforms", &splat[..], block_size::<SplatUniforms>()),
            (
                "StainsUniforms",
                &stains[..],
                block_size::<StainsUniforms>(),
            ),
        ] {
            let actual = wgsl_fields(&src, name);
            let actual: Vec<(&str, &str)> = actual
                .iter()
                .map(|(n, t)| (n.as_str(), t.as_str()))
                .collect();
            assert_eq!(
                actual, expected,
                "splat.wesl's {name} drifted from the Rust block"
            );
            // Four-byte scalars first, sixteen of them in the splat block,
            // then the vectors, then the arrays of them.
            let laid_out: u64 = expected
                .iter()
                .map(|(_, ty)| {
                    if let Some(rest) = ty.strip_prefix("array<vec4<f32>, ") {
                        16 * rest.trim_end_matches('>').parse::<u64>().expect("a length")
                    } else if ty.starts_with("vec4") {
                        16
                    } else {
                        4
                    }
                })
                .sum();
            assert_eq!(size, laid_out, "{name}");
        }
    }

    /// The Rust block's bytes lie as the WGSL block reads them: a block
    /// whose every field holds its place in the WGSL order (counting a
    /// vector's components one each) writes, as the GPU is given it, its
    /// four-byte words in that order. Swapping two fields of one type in the
    /// Rust struct - a size the WGSL mirror test cannot tell from right -
    /// puts their numbers in each other's places.
    #[test]
    fn the_rust_block_lays_out_as_the_wgsl_one() {
        use bevy::render::render_resource::encase::UniformBuffer;
        let v = |first: f32| Vec4::new(first, first + 1.0, first + 2.0, first + 3.0);
        let block = SplatUniforms {
            tile_scale: 1.0,
            enabled: 2,
            triplanar_scale: 3.0,
            triplanar_sharpness: 4.0,
            water_y: 5.0,
            moisture_depth: 6.0,
            moisture_strength: 7.0,
            albedo_fade_near: 8.0,
            albedo_fade_far: 9.0,
            wetness: 10.0,
            snow: 11.0,
            snow_line: 12.0,
            snow_feather: 13.0,
            grass_carpet: 14.0,
            grass_dry_share: 15.0,
            storm: 16.0,
            grass_base: v(17.0),
            grass_tip: v(21.0),
            grass_dry: v(25.0),
            grass_layer_density: v(29.0),
            wind: v(33.0),
            grass_flower: v(37.0),
            grass_shape: v(41.0),
            lakes: v(45.0),
            fields: v(49.0),
            field_frame: std::array::from_fn(|k| v(53.0 + 4.0 * k as f32)),
            field_size: std::array::from_fn(|k| v(69.0 + 4.0 * k as f32)),
            field_crops: std::array::from_fn(|k| v(85.0 + 4.0 * k as f32)),
            far_sky: v(149.0),
            far_air: v(153.0),
            far_look: v(157.0),
            layer_repeats: v(161.0),
        };
        let mut buffer = UniformBuffer::new(Vec::<u8>::new());
        buffer.write(&block).expect("the block writes");
        let bytes = buffer.into_inner();
        let src = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/shaders/splat.wesl"
        ))
        .expect("splat.wesl is a tracked asset");
        let mut place = 0u32;
        let mut expected: Vec<u32> = Vec::new();
        for (_, ty) in wgsl_fields(&src, "SplatUniforms") {
            let words = if let Some(rest) = ty.strip_prefix("array<vec4<f32>, ") {
                4 * rest.trim_end_matches('>').parse::<u32>().expect("a length")
            } else if ty.starts_with("vec4") {
                4
            } else {
                1
            };
            for _ in 0..words {
                place += 1;
                expected.push(if ty == "u32" {
                    place
                } else {
                    (place as f32).to_bits()
                });
            }
        }
        let (whole, rest) = bytes.as_chunks::<4>();
        assert!(rest.is_empty(), "the block is whole words");
        let words: Vec<u32> = whole.iter().map(|&w| u32::from_le_bytes(w)).collect();
        assert_eq!(words, expected);
    }

    /// The damp-ground effect (#913) must be inert by default, so a room
    /// with no water generator - and every frame before the splat pass
    /// resolves a water line - renders exactly the pre-#913 terrain.
    #[test]
    fn moisture_defaults_to_disabled() {
        let u = SplatUniforms::default();
        assert_eq!(
            u.moisture_strength, 0.0,
            "a zero strength is what makes the tint a no-op"
        );
    }
}
