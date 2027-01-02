// Fragment shader for splat-based terrain materials.
//
// Replaces the CPU bake step: the weight map and two texture arrays
// (albedo + normal, each with 4 layers) are bound directly and blended
// per-pixel on the GPU.
//
// Layer indices within each array:
//   0 = Grass, 1 = Dirt, 2 = Rock, 3 = Snow
//
// Texture arrays reduce the active texture unit count from 9 (the old
// per-layer discrete binding scheme) down to 3, safely fitting within the
// WebGL 2 minimum guarantee of 16 texture image units.
//
// UVs on the terrain mesh span [0, 1] across the full terrain, so:
//   - The weight map is sampled at those UVs (one texel per heightmap vertex).
//   - The layer textures are sampled at `uv * tile_scale`; the Repeat address
//     mode handles wrapping and preserves hardware derivatives for correct
//     mipmap selection (fract() would destroy derivatives at tile boundaries).
//   - Past `albedo_fade_near` the albedo cross-fades to each layer's mean
//     colour, fully by `albedo_fade_far`, so the tile repeat does not read as
//     a regular cross-hatch on far ground (#1320; see the fade block below).
//   - The blend then varies with the ground's drift and mottle from
//     `ground_common.wesl` (#1676): tone drifting over tens of metres and
//     patches a few metres across, near and far, so no two stretches of one
//     layer are the same colour - and the grass growing there varies with
//     them.
//   - Under a weather (#1683) the ground wets, gathers puddles on the flat
//     and takes snow from its highest ground down, from the fields in
//     `ground_common.wesl` that the grass reads too (the weather block
//     below).
//   - Where grass grows the ground shows it (#1695), as much as the blades
//     standing there hide it from the view - their colour, lit by the
//     wind's gusts, over the ground's own - so grassland reads as grass out
//     to the fog, and the grass's far blades fade into ground that shows
//     them (the grass block below).
//
// When `splat_uniforms.enabled == 0` the splat logic is bypassed and the base
// StandardMaterial colour is passed through unchanged (useful for the disabled
// state and while textures are still loading).
//
// NOTE: Bevy 0.20 places the material bind group at group 3 (MATERIAL_BIND_GROUP = 3).
// All bindings use @group(constants::MATERIAL_BIND_GROUP) so this is correct
// regardless of the Bevy version.

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{
        apply_pbr_lighting,
        main_pass_post_lighting_processing,
        calculate_tbn_mikktspace,
        apply_normal_mapping,
    },
    pbr_types::{STANDARD_MATERIAL_FLAGS_FLIP_NORMAL_MAP_Y, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT},
    mesh_view_bindings::{lights, view},
};

import super::ground_common::{ground_drift, ground_mottle, ground_vary, snow_settled, puddle_at, scree_at, fineness, value_noise, grass_density_seen, carpet_cover, carpet_colour, carpet_normal, carpet_shade, gust_fineness, grass_gust, sun_web, SNOW_ALBEDO, WET_DARKEN, WET_ROUGHNESS, PUDDLE_DARKEN, PUDDLE_ROUGHNESS, SNOW_ROUGHNESS, WATER_REFLECTANCE, WET_REFLECTANCE_SHARE};
import super::storm_common::storm_gust;
@if(!PREPASS_PIPELINE)
import super::sky_common::far_air;

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@if(PREPASS_PIPELINE)
import bevy_render::globals::Globals;
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::globals,
};

// The prepass view layout holds `Globals` at binding 1, not the main pass's
// 11, and declares none of its own: see `wind.wesl`, where importing
// `mesh_view_bindings::globals` here panicked at pipeline creation.
@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> globals: Globals;

// ---------------------------------------------------------------------------
// Extension bindings (slots 100+ are reserved for material extensions).
// ---------------------------------------------------------------------------

/// RGBA weight map - one texel per heightmap vertex, full-terrain coverage,
/// two layers. Layer 0: R = Grass, G = Dirt, B = Rock, A = Snow. Layer 1:
/// R = how sheltered from what falls (#1685), 1 under a roof; A = how dark it is
/// there, 1 where no daylight gets to (#2174).
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var splat_weight_map: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var splat_weight_sampler: sampler;

/// Albedo texture array - 4 layers (Grass=0, Dirt=1, Rock=2, Snow=3), sRGB.
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var albedo_array: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var albedo_array_sampler: sampler;

/// Normal map texture array - 4 layers (Grass=0, Dirt=1, Rock=2, Snow=3), linear.
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var normal_array: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var normal_array_sampler: sampler;

struct SplatUniforms {
    /// How many times the tiling textures repeat across the terrain.
    tile_scale: f32,
    /// Non-zero enables splat blending; zero passes through the base material.
    enabled: u32,
    /// World-space UV scale for the Rock triplanar projection.
    /// Equals tile_scale / world_extent so density matches the top-down layers.
    triplanar_scale: f32,
    /// Blend sharpness for the triplanar axis transition (k >= 1; 4 is good).
    triplanar_sharpness: f32,
    /// World Y of the room's water surface - the datum the damp-ground
    /// darkening measures from (#913).
    water_y: f32,
    /// Height above `water_y` (m) over which the darkening eases out.
    moisture_depth: f32,
    /// Fraction removed from the albedo at the water line; 0 disables.
    moisture_strength: f32,
    /// View distance (m) where the albedo starts cross-fading to each
    /// layer's mean colour (#1320). The fade is off unless far > near.
    albedo_fade_near: f32,
    /// View distance (m) where the albedo is fully each layer's mean colour.
    albedo_fade_far: f32,
    /// The weather on the ground (#1683): how wet, 0 to 1.
    wetness: f32,
    /// How much snow lies where it has settled, 0 to 1.
    snow: f32,
    /// The snow line (world Y) and its edge (m) either side.
    snow_line: f32,
    snow_feather: f32,
    /// The grass on the ground (#1695): how strongly the ground shows it (1
    /// while the grass grows, 0 off), the share of its blades that are dry,
    /// and how stormy the wind is (#1684).
    grass_carpet: f32,
    grass_dry_share: f32,
    storm: f32,
    /// Its blades' colours at the root, the tip and dry (linear RGB in xyz),
    /// how thickly it grows on each layer, and the wind: its direction (xy),
    /// speed (z, m/s) and how far it leans the grass (w, a share of
    /// `config::grass::WIND_LEAN`, #1700).
    grass_base: vec4<f32>,
    grass_tip: vec4<f32>,
    grass_dry: vec4<f32>,
    grass_layer_density: vec4<f32>,
    wind: vec4<f32>,
    /// Its flowers (#1700): their mean colour (linear RGB in xyz) and the
    /// share of its blades that are flowers (w).
    grass_flower: vec4<f32>,
    /// Its shape (#1702): how much it grows in tussocks and clumps (x) and
    /// how much of the ground it hides (y, the `carpet_depth`).
    grass_shape: vec4<f32>,
    /// The room's lakes (#1727): 1 where the weight map's second layer
    /// carries them (x), and the span its green is read over (y, m); all 0
    /// in a room without lakes, whose ground draws as before.
    lakes: vec4<f32>,
    /// The world's fields (#1791): how many (x, to four) and the ground
    /// layer they are painted in (y, the paths'); each one's frame - its
    /// middle (world XZ, xy) and the unit direction its strips run along
    /// (zw) - its half length and half depth (xy, m), its strips' width (z)
    /// and how many crops it turns through (w), and its crops in turn
    /// (linear RGB, field i's j-th at 4 i + j). None in a world without
    /// fields, whose ground draws as before.
    fields: vec4<f32>,
    field_frame: array<vec4<f32>, 4>,
    field_size: array<vec4<f32>, 4>,
    field_crops: array<vec4<f32>, 16>,
    /// The far air (#2091): the sky it goes into (its colour overhead in xyz,
    /// the haze's depth straight up in w); the horizon's distance (x, m), from
    /// where on the ground lies in it (y, m from the eye, 0 nowhere) and the
    /// metres from the eye at which the ground begins to go into the sky for
    /// good and has gone (zw); then over how far past the world's edge the
    /// weight map's last weights fade into the far land's own (x, m) and how
    /// much of its green is woods (y).
    far_sky: vec4<f32>,
    far_air: vec4<f32>,
    far_look: vec4<f32>,
    /// How many times as often as `tile_scale` says each layer repeats.
    layer_repeats: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(106) var<uniform> splat_uniforms: SplatUniforms;

// Wet ground, puddles and snow (#1683) take `ground_common`'s roughness,
// darkening and reflectance, which the world's parts share (#1686).
// The grass's roughness, dry and soaked (`grass::material::grass_base`,
// `config::grass::WET_ROUGHNESS`): the ground showing grass takes it.
const GRASS_ROUGHNESS: f32 = 0.8;
const GRASS_WET_ROUGHNESS: f32 = 0.4;
// Ground lower than this (m) over the water line grows no grass
// (`config::terrain::ground_cover::WATER_MARGIN`): nor does it show any.
const GRASS_WATER_MARGIN: f32 = 0.1;
// A field's colours fade out over this past its edge (m), as the weight map
// paints it (`terrain::paths::FEATHER`, #1791).
const FIELD_FEATHER: f32 = 1.5;
// One strip of a field steps to the next over this (m): a furrow's edge.
const FIELD_STEP: f32 = 0.15;

// Avatar-interaction stains overlay (Phase 3, #245). RGBA:
//   R = wetness, G = kicked-up dust, B = footprint indent, A = reserved.
// Sampled toroidally at `fract(world.xz / world_period)` with a Repeat
// sampler - no camera recenter, so no origin pop.
//
// Every build binds it since #1681. On an older Bevy the WebGL2 build cut
// it as a 17th texture against the GLES backend's 16 slots; on Bevy 0.19
// the WebGL2 terrain takes 15 with it (`SplatExtension`'s doc,
// `tests/shader_guards.rs`).
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var stains_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var stains_sampler: sampler;

struct StainsUniforms {
    // World-space side length (m) the stains texture tiles over.
    world_period: f32,
    // Non-zero enables stains modulation; zero = terrain unchanged.
    enabled: u32,
    // Pad to 16 bytes - WebGL2 (DownlevelFlags::BUFFER_BINDINGS_NOT_16_BYTE_ALIGNED
    // unsupported) requires every uniform block be a multiple of 16 bytes.
    // Mirrors `_pad0`/`_pad1` on the Rust `StainsUniforms`.
    _pad0: u32,
    _pad1: u32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(109) var<uniform> stains_uniforms: StainsUniforms;

// ---------------------------------------------------------------------------
// Triplanar helpers (used for the Rock layer only)
// ---------------------------------------------------------------------------

/// Compute per-axis blend weights from the world-space surface normal.
/// |normal| is assumed to be unit length; k sharpens the transition seam.
fn triplanar_weights(world_normal: vec3<f32>, k: f32) -> vec3<f32> {
    var w = pow(abs(world_normal), vec3<f32>(k));
    return w / (w.x + w.y + w.z + 0.0001);
}

/// Sample a texture array layer using triplanar world-space projection and
/// return vec4.  Three lookups - YZ, XZ, XY planes - are blended by `weights`.
fn triplanar_albedo(
    tex: texture_2d_array<f32>,
    samp: sampler,
    layer: i32,
    world_pos: vec3<f32>,
    scale: f32,
    weights: vec3<f32>,
) -> vec4<f32> {
    let col_x = textureSample(tex, samp, world_pos.zy * scale, layer);
    let col_y = textureSample(tex, samp, world_pos.xz * scale, layer);
    let col_z = textureSample(tex, samp, world_pos.xy * scale, layer);
    return col_x * weights.x + col_y * weights.y + col_z * weights.z;
}

/// Decode a packed normal-map sample from [0, 1] to [-1, 1] tangent space.
fn decode_normal(encoded: vec3<f32>) -> vec3<f32> {
    return encoded * 2.0 - 1.0;
}

/// Sample a normal map array layer using triplanar projection and return a
/// world-space normal.
///
/// Each projection plane gets its own synthesized TBN so that cliff-face
/// normals (dominant X/Z contribution) are decoded relative to the correct
/// tangent frame before blending, instead of being misinterpreted through the
/// top-down mesh TBN.
///
/// Axis TBN frames - aligned with UV derivatives for correct perturbation:
///   X-projection (uv = world.zy): T = sign_x·Z, B = +Y, N via cross
///   Y-projection (uv = world.xz): T = +X,       B = sign_y·Z, N via cross
///   Z-projection (uv = world.xy): T = sign_z·X,  B = +Y,      N = sign_z·Z
///
/// The X and Y frames are left-handed (T×B = -N) so that the tangent and
/// bitangent point in the same direction as the UV's U and V axes.  The
/// outward (tz) component is negated implicitly in the reprojection formula
/// to compensate, ensuring a flat tangent-space normal (0,0,1) still maps
/// to the correct face normal.
fn triplanar_normal_world(
    tex: texture_2d_array<f32>,
    samp: sampler,
    layer: i32,
    world_pos: vec3<f32>,
    world_normal: vec3<f32>,
    scale: f32,
    weights: vec3<f32>,
) -> vec3<f32> {
    let sign_x = select(-1.0, 1.0, world_normal.x >= 0.0);
    let sign_y = select(-1.0, 1.0, world_normal.y >= 0.0);
    let sign_z = select(-1.0, 1.0, world_normal.z >= 0.0);

    let tn_x = decode_normal(textureSample(tex, samp, world_pos.zy * scale, layer).rgb);
    let tn_y = decode_normal(textureSample(tex, samp, world_pos.xz * scale, layer).rgb);
    let tn_z = decode_normal(textureSample(tex, samp, world_pos.xy * scale, layer).rgb);

    // Reproject each tangent-space normal into world space via the per-face TBN.
    // T/B are aligned with the UV sampling directions so that tangent-space
    // perturbations (tx, ty) map to the correct world-space directions.
    //   X: T=sx·Z, B=+Y  (left-handed, tz negated) → world = (tz·sx,  ty,  tx·sx)
    //   Y: T=+X,   B=sy·Z (left-handed, tz negated) → world = (tx,    tz·sy, ty·sy)
    //   Z: T=sz·X, B=+Y   (right-handed)            → world = (tx·sz, ty,    tz·sz)
    //
    // The Y-projection's tx and ty are negated below to invert the
    // horizontal perturbation direction. Without this, rock-texture bumps
    // render as if lit from the opposite direction (i.e. as dents instead of
    // ridges) on top-down terrain, while the standard layers (grass/dirt/snow)
    // - which use Bevy's mesh TBN with FLIP_NORMAL_MAP_Y - render correctly.
    // The negation makes the rock layer's lit direction match the others.
    let wn_x = vec3<f32>(tn_x.z * sign_x, tn_x.y, tn_x.x * sign_x);
    let wn_y = vec3<f32>(-tn_y.x, tn_y.z * sign_y, -tn_y.y * sign_y);
    let wn_z = vec3<f32>(tn_z.x * sign_z, tn_z.y, tn_z.z * sign_z);

    return normalize(wn_x * weights.x + wn_y * weights.y + wn_z * weights.z);
}

/// Explicit mip level that reads a layer's MEAN colour (#1320). It is past the
/// last level of any `texture_size` up to 64k, and an explicit level beyond
/// the chain clamps to its 1x1 level, which the mip chain builds as the whole
/// tile's average. #1320 checked the clamp at 512: level 16 and level 9
/// render byte-identical, one flat colour.
const LAYER_MEAN_LOD: f32 = 16.0;

// The beds of a rock face (#2091): how thick (m), how much darker and lighter
// than the rock itself, how far their ledges tilt the light, and from which
// slope (`1 - normal.y`) they show.
const BED_M: f32 = 2.6;
const BED_DARK: f32 = 0.72;
const BED_LIGHT: f32 = 1.16;
const BED_RELIEF: f32 = 2.0;
const BEDS_FROM: f32 = 0.16;
const BEDS_FULL: f32 = 0.32;

// The bed at height `y`: 0 in a dark one, 1 in a light one.
fn rock_bed(y: f32) -> f32 {
    let n = value_noise(vec2<f32>(y / BED_M, 3.5)) * 0.62 + value_noise(vec2<f32>(y / (0.31 * BED_M), 17.5)) * 0.38;
    return smoothstep(0.3, 0.7, n);
}

// The far land (#2091): the mesh round the world's edge is drawn with this
// very material, and its vertex colours tell it from the ground's own mesh.
// They are its layer weights - the weight map ends at the edge.

// Its woods: stands this far apart (m), and how dark they are against the
// green they stand in.
const WOODS_M: f32 = 210.0;
const WOODS_SHADE: vec3<f32> = vec3<f32>(0.30, 0.36, 0.34);

// How far past the world's edge the mesh UV `uv` lies (m), the world a
// square: 0 on the ground's own.
fn past_the_edge(uv: vec2<f32>) -> f32 {
    let over = max(abs(uv - 0.5) - 0.5, vec2<f32>(0.0));
    return max(over.x, over.y) * splat_uniforms.tile_scale / max(splat_uniforms.triplanar_scale, 1.0e-6);
}

// The inside of a tunnel (#2122): its own mesh hangs under the ground and is
// drawn with this very material, and its second UV tells it from the ground's
// mesh - how much of the day gets there (x) and how much of it is hewn rock
// and not floor (y).

// What is left of the sky's light where no day gets: enough to see that there
// is a wall (`terrain::tunnels::INSIDE`).
const INSIDE: f32 = 0.26;
// How much of the sky's light the ground under a roof lacks that no daylight
// gets to (`config::terrain::daylight::DIMS`, which a test pins).
const UNDER_A_ROOF: f32 = 0.86;
// The rock on a cliff (`terrain::crags`) has its beds and its stones itself:
// none are painted on it. And the shades of its stone, the darkest bed's and
// the lightest's.
@if(VERTEX_COLORS && VERTEX_UVS_B)
const PAINTED_STONE: f32 = 0.0;
@else
const PAINTED_STONE: f32 = 1.0;
// And how much of the grass that would cover its ledges is seen on them.
const LEDGE_GREEN: f32 = 0.35;
// How much of the rock's own bumps is taken off it.
const STONE_FLAT: f32 = 0.55;
const STONE_DARK: f32 = 0.58;
const STONE_LIGHT: f32 = 1.24;
// How far from the eye the web of sunlight on the bottom is drawn (m).
const SUN_WEB_ENDS: f32 = 60.0;
// From this far (m) the sun's shadow ends and would shine on walls deep in
// the hill: there the dark is said by the day alone.
const SUN_SHADOW_ENDS: vec2<f32> = vec2<f32>(90.0, 170.0);

// ---------------------------------------------------------------------------
// Fragment entry point
// ---------------------------------------------------------------------------

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    // Start from standard PBR state (reads base_color, roughness, etc. from
    // the StandardMaterial uniform; no textures are set on the base so N is
    // the interpolated vertex normal and base_color is the uniform value).
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    // The far land's vertex colours are its layers' shares, no tint, and so
    // are those of the rock on a cliff (`terrain::crags`), which has a second
    // UV as well: how much of the sky it sees, and how light its stone is.
    @if(VERTEX_COLORS)
    pbr_input.material.base_color = vec4<f32>(vec3<f32>(0.35), 1.0);

    // The weather here (#1683): how much of a puddle stands and how much
    // snow has settled, which the grass on the ground gives way to (the
    // grass block) and the ground takes (the weather block). None settles
    // under the water, where the grass, which reads the same snow, does not
    // grow: the shore above it is snowed on both. A room has water exactly
    // when its damp-ground margin is on (#913).
    // Ground under a roof stays dry and bare (#1685): what falls reaches
    // only the open share of it, from the weight map's second layer.
    let over = textureSample(splat_weight_map, splat_weight_sampler, in.uv, 1);
    var open = 1.0 - over.r;
    // The far land takes what the edge's last texels say for its first
    // metres only: they would streak outward for kilometres.
    @if(VERTEX_COLORS && !VERTEX_UVS_B)
    let past = past_the_edge(in.uv);
    @if(VERTEX_COLORS && !VERTEX_UVS_B)
    let seam = 1.0 - smoothstep(0.0, max(splat_uniforms.far_look.x, 1.0), past);
    @if(VERTEX_COLORS && !VERTEX_UVS_B)
    open = mix(1.0, open, seam);
    // Nothing falls into a tunnel past its mouth: no rain, no snow, and no
    // sea or lake wets the walls of one that runs under it.
    @if(VERTEX_UVS_B && !VERTEX_COLORS)
    let day = clamp(in.uv_b.x, 0.0, 1.0);
    @if(VERTEX_UVS_B && !VERTEX_COLORS)
    let outside = smoothstep(0.5, 1.0, day);
    @if(VERTEX_UVS_B && !VERTEX_COLORS)
    open = open * outside;
    // A lake stands at its own level (#1727), which the ground round it reads
    // from the same layer: in its green how far the level stands over the
    // vertex, about the middle, in its blue how far a lake's shore takes the
    // place in (`ground_cover::lake_layer`). Sampled where the vertices
    // stand, not at the mesh UV, whose half-texel drift toward the edges
    // would tilt the level by half a cell's rise. A room without lakes reads
    // none of it: its shore is 0, and every use below leaves the ground as
    // the sea alone draws it.
    var lake_shore = 0.0;
    var lake_y = 0.0;
    if splat_uniforms.lakes.x > 0.0 {
        let texels = vec2<f32>(textureDimensions(splat_weight_map));
        let at_vertex = (in.uv * (texels - 1.0) + 0.5) / texels;
        let lake = textureSample(splat_weight_map, splat_weight_sampler, at_vertex, 1);
        lake_shore = lake.b;
        @if(VERTEX_COLORS && !VERTEX_UVS_B)
        lake_shore = lake_shore * seam;
        @if(VERTEX_UVS_B && !VERTEX_COLORS)
        lake_shore = lake_shore * outside;
        lake_y = in.world_position.y + (lake.g - 0.5) * splat_uniforms.lakes.y;
    }
    let wetness = splat_uniforms.wetness * open;
    let snow = splat_uniforms.snow * open;
    var ground_up = normalize(in.world_normal).y;
    // A broken side is flat, but never smooth: snow holds on here and there.
    @if(VERTEX_COLORS && VERTEX_UVS_B)
    ground_up = clamp(
        ground_up + 0.22 * (value_noise(in.world_position.xz * 2.7 + in.world_position.y) - 0.5),
        0.0,
        1.0,
    );
    var puddle = 0.0;
    var settled = 0.0;
    if splat_uniforms.wetness > 0.0 || splat_uniforms.snow > 0.0 {
        puddle = puddle_at(in.world_position.xz, ground_up, wetness);
        let sea_land = select(
            1.0,
            smoothstep(splat_uniforms.water_y - 0.3, splat_uniforms.water_y, in.world_position.y),
            splat_uniforms.moisture_strength > 0.0,
        );
        // Nor under a lake, at its level.
        let lake_land = mix(1.0, smoothstep(lake_y - 0.3, lake_y, in.world_position.y), lake_shore);
        let land = min(sea_land, lake_land);
        settled = land * snow_settled(
            in.world_position.xz,
            in.world_position.y,
            ground_up,
            snow,
            splat_uniforms.snow_line,
            splat_uniforms.snow_feather,
        );
    }
    // How much of the ground the grass on it hides (#1695; the grass block).
    var carpet = 0.0;
    // How much of it a field covers (#1791; the fields block): none of it
    // shows grass.
    var field_cover = 0.0;

    if splat_uniforms.enabled != 0u {
        // Sample splat weights from the terrain-space UV ([0, 1] → full mesh).
        var raw_weights = textureSample(splat_weight_map, splat_weight_sampler, in.uv, 0);
        @if(VERTEX_COLORS && !VERTEX_UVS_B)
        raw_weights = mix(in.color, raw_weights, seam);
        // What the rock does not say is as the ground it comes out of.
        // What lies on a ledge lies there in tufts and crumbs.
        @if(VERTEX_COLORS && VERTEX_UVS_B) {
            // A sliver of stone is shaded a little outside itself (MSAA),
            // where its shares go below none.
            let shares = clamp(in.color, vec4<f32>(0.0), vec4<f32>(1.0));
            let own = dot(shares, vec4<f32>(1.0));
            let lies = (own - shares.b) / max(own, 0.001);
            let crumbs = 0.6 * value_noise(in.world_position.xz * 2.3)
                + 0.4 * value_noise(in.world_position.xz * 8.1 + in.world_position.y);
            // Thin stuff on stone: the stone is never far under it.
            let thin = mix(0.25, 0.8, value_noise(in.world_position.xz * 21.0 + in.world_position.y * 9.0));
            let frayed = thin * smoothstep(0.38, 0.72, lies + 1.5 * (crumbs - 0.5));
            let level = vec4<f32>(shares.rg, 0.0, shares.a) / max(own * lies, 0.001);
            let stone = vec4<f32>(0.0, 0.0, 1.0, 0.0);
            raw_weights = raw_weights * clamp(1.0 - own, 0.0, 1.0)
                + mix(stone, level, frayed) * own;
        }

        // Normalise weights so they always sum to exactly 1.  SplatMapper rules
        // can overlap or leave gaps, causing the raw sum to differ from 1.  A
        // non-unit sum corrupts the normal decode step: encoded normals are in
        // [0, 1] and decoded via `* 2 - 1`.  If the blended vector drifts
        // toward (0.5, 0.5, 0.5) the decoded result is (0, 0, 0), and
        // normalising a zero vector produces NaN that infects the whole pixel.
        //
        // When no rule matches at all (raw_sum == 0 - common on very steep
        // cliffs that exceed every layer's slope_max), dividing vec4(0) by a
        // small epsilon still yields vec4(0), which would normalise to NaN.
        // Fall back to 100% rock (channel B) in that case: rock is the most
        // appropriate material for unclassified steep terrain.
        let raw_sum = raw_weights.r + raw_weights.g + raw_weights.b + raw_weights.a;
        let no_coverage = raw_sum < 0.0001;
        let safe_sum = select(raw_sum, 1.0, no_coverage);
        var covered = select(raw_weights / safe_sum, vec4<f32>(0.0, 0.0, 1.0, 0.0), no_coverage);
        // A tunnel's floor is the ground's, its paths running on into it; but
        // no grass and no snow lies in the dark. Its walls are rock.
        @if(VERTEX_UVS_B && !VERTEX_COLORS) {
            let bare = vec4<f32>(0.0, covered.r + covered.g + covered.a, covered.b, 0.0);
            covered = mix(mix(bare, covered, outside), vec4<f32>(0.0, 0.0, 1.0, 0.0), clamp(in.uv_b.y, 0.0, 1.0));
        }
        // Loose stone on steep ground (#2091), in the rock's own look.
        let weights = mix(
            covered,
            vec4<f32>(0.0, 0.0, 1.0, 0.0),
            scree_at(in.world_position.xz, ground_up) * (1.0 - settled) * PAINTED_STONE,
        );

        // Tiled UV - sampler Repeat mode handles wrapping, preserving GPU derivatives.
        let tiled_uv = in.uv * splat_uniforms.tile_scale;
        let repeats = splat_uniforms.layer_repeats;
        let rock_scale = splat_uniforms.triplanar_scale * repeats.z;

        // Triplanar data for the Rock layer - computed once, shared by albedo
        // and normal sampling below.
        let world_pos = in.world_position.xyz;
        let tp_weights = triplanar_weights(
            in.world_normal,
            splat_uniforms.triplanar_sharpness,
        );

        // --- Albedo blend ---------------------------------------------------
        // Grass (0), Dirt (1), Snow (3) use standard top-down tiled UVs.
        // Rock (2) uses triplanar world-space projection to eliminate stretching
        // on steep cliff faces.
        let a0 = textureSample(albedo_array, albedo_array_sampler, tiled_uv * repeats.x, 0);
        let a1 = textureSample(albedo_array, albedo_array_sampler, tiled_uv * repeats.y, 1);
        let a2 = triplanar_albedo(
            albedo_array, albedo_array_sampler, 2,
            world_pos, rock_scale, tp_weights,
        );
        let a3 = textureSample(albedo_array, albedo_array_sampler, tiled_uv * repeats.w, 3);

        pbr_input.material.base_color =
            a0 * weights.r + a1 * weights.g + a2 * weights.b + a3 * weights.a;

        // --- Far-ground fade to the layer means (#1320) ---------------------
        // A few hundred metres out a tile spans only a few tens of pixels.
        // The mips have correctly filtered away the crumb that masked the
        // repeat, and the tile's own low-frequency residue recurs exactly once
        // per tile as a regular cross-hatch. Cross-fading to each layer's mean
        // colour takes the repeat away along with the detail. A ramped
        // textureSampleBias was measured and rejected: it strips the crumb
        // before the motif, so inside its own ramp the hatch got STRONGER; a
        // cross-fade lowers both together. Explicit-level sampling needs no
        // derivatives, so skipping near ground per fragment is legal.
        if splat_uniforms.albedo_fade_far > splat_uniforms.albedo_fade_near {
            let albedo_fade = smoothstep(
                splat_uniforms.albedo_fade_near,
                splat_uniforms.albedo_fade_far,
                distance(view.world_position, world_pos),
            );
            if albedo_fade > 0.0 {
                let layer_means =
                    textureSampleLevel(albedo_array, albedo_array_sampler, tiled_uv, 0, LAYER_MEAN_LOD) * weights.r
                    + textureSampleLevel(albedo_array, albedo_array_sampler, tiled_uv, 1, LAYER_MEAN_LOD) * weights.g
                    + textureSampleLevel(albedo_array, albedo_array_sampler, tiled_uv, 2, LAYER_MEAN_LOD) * weights.b
                    + textureSampleLevel(albedo_array, albedo_array_sampler, tiled_uv, 3, LAYER_MEAN_LOD) * weights.a;
                pbr_input.material.base_color =
                    mix(pbr_input.material.base_color, layer_means, albedo_fade);
            }
        }

        // --- Fields (#1791) -------------------------------------------------
        // A field draws in strips of its crops' colours in turn across its
        // depth, fading out over the paths' feather past its edge as the
        // weight map paints it - the ground's grain kept under them: each
        // colour scaled by how much lighter or darker the ground is here
        // than the mean of the layer the fields are painted in. Before the
        // ground's variation, so the crops vary as the ground does; the
        // grass block keeps off them. None under the water: a field the
        // ground floods at its edge shows its bed there, as the snow does.
        let field_count = min(u32(splat_uniforms.fields.x), 4u);
        if field_count > 0u {
            let paint = min(u32(splat_uniforms.fields.y), 3u);
            let paint_mean = textureSampleLevel(albedo_array, albedo_array_sampler, tiled_uv, paint, LAYER_MEAN_LOD).rgb;
            let luma = vec3<f32>(0.2126, 0.7152, 0.0722);
            let grain = clamp(
                dot(pbr_input.material.base_color.rgb, luma) / max(dot(paint_mean, luma), 0.02),
                0.5,
                1.6,
            );
            let sea_land = select(
                1.0,
                smoothstep(splat_uniforms.water_y - 0.3, splat_uniforms.water_y, world_pos.y),
                splat_uniforms.moisture_strength > 0.0,
            );
            let lake_land = mix(1.0, smoothstep(lake_y - 0.3, lake_y, world_pos.y), lake_shore);
            let field_land = min(sea_land, lake_land);
            for (var i = 0u; i < field_count; i = i + 1u) {
                let frame = splat_uniforms.field_frame[i];
                let size = splat_uniforms.field_size[i];
                let rel = world_pos.xz - frame.xy;
                let along = frame.zw;
                let local = vec2<f32>(dot(rel, along), dot(rel, vec2<f32>(-along.y, along.x)));
                let outside = length(max(abs(local) - size.xy, vec2<f32>(0.0)));
                let cover = (1.0 - smoothstep(0.0, FIELD_FEATHER, outside)) * field_land;
                // The strip, counted across from the field's near edge, and
                // the step to the next over its last few centimetres.
                let width = max(size.z, 0.01);
                let s = max(local.y + size.y, 0.0) / width;
                let k = floor(s);
                let crops = max(u32(size.w), 1u);
                let here = u32(k) % crops;
                let next = (here + 1u) % crops;
                let seam = smoothstep(1.0 - FIELD_STEP / width, 1.0, s - k);
                let crop = mix(
                    splat_uniforms.field_crops[i * 4u + here].rgb,
                    splat_uniforms.field_crops[i * 4u + next].rgb,
                    seam,
                );
                pbr_input.material.base_color = vec4<f32>(
                    mix(pbr_input.material.base_color.rgb, crop * grain, cover),
                    pbr_input.material.base_color.a,
                );
                field_cover = max(field_cover, cover);
            }
        }

        // --- Beds in the rock (#2091) ---------------------------------------
        // A steep face shows the beds it is made of: lighter and darker
        // bands lying nearly level through the whole land, each a ledge that
        // catches the light on its top. Without them a cliff is a pillow.
        // Gone where they would be finer than a few pixels.
        let bedded = weights.b * (1.0 - settled) * smoothstep(BEDS_FROM, BEDS_FULL, 1.0 - ground_up)
            * (1.0 - fineness(BED_M, distance(view.world_position, world_pos), 0.7))
            * PAINTED_STONE
            // Some stretches bare, some worn smooth.
            * mix(0.35, 1.0, smoothstep(0.25, 0.6, value_noise(world_pos.xz / 34.0 + vec2<f32>(9.1, -3.3))));
        var ledge = 0.0;
        if bedded > 0.0 {
            let y = world_pos.y + 5.0 * value_noise(world_pos.xz / 60.0) + 0.9 * value_noise(world_pos.xz / 6.0);
            let bed = rock_bed(y);
            ledge = (rock_bed(y + 0.12) - bed) * bedded;
            pbr_input.material.base_color = vec4<f32>(
                pbr_input.material.base_color.rgb * mix(1.0, mix(BED_DARK, BED_LIGHT, bed), bedded),
                pbr_input.material.base_color.a,
            );
        }

        // The rock on a cliff has its beds: each its own shade of stone.
        @if(VERTEX_COLORS && VERTEX_UVS_B) {
            // Darker where it is seldom dry and never rained clean.
            let bed_tone = mix(STONE_DARK, STONE_LIGHT, clamp(in.uv_b.y, 0.0, 1.0));
            let clean = mix(0.5, 1.0, smoothstep(0.3, 0.9, in.uv_b.x));
            let shade = mix(1.0, bed_tone, weights.b) * clean;
            pbr_input.material.base_color = vec4<f32>(
                pbr_input.material.base_color.rgb * mix(shade, 1.0, settled),
                pbr_input.material.base_color.a,
            );
        }

        // --- Large-scale variation (#1676) ----------------------------------
        // After the far fade, so the far ground's flat layer means vary too:
        // there, sameness is all the fade leaves. 1 on average, so a room's
        // ground keeps its tone overall.
        let drift = ground_drift(world_pos.xz);
        let mottle = ground_mottle(world_pos.xz);
        pbr_input.material.base_color = vec4<f32>(
            ground_vary(pbr_input.material.base_color.rgb, drift, mottle),
            pbr_input.material.base_color.a,
        );

        // --- Normal-map blend -----------------------------------------------
        // All normals are converted to world space per-layer before blending.
        // Grass, Dirt, and Snow use the mesh Mikktspace TBN (top-down UV frame);
        // Rock uses a per-axis synthesized TBN so cliff-face projections are
        // correctly oriented before contributing to the blend.
        //
        // FLIP_NORMAL_MAP_Y is required: bevy_mesh flips mikktspace's tangent.w
        // sign after generation (bevy_mesh-0.18 mikktspace.rs:127), so for our
        // terrain UVs (+V → +Z world) Bevy's bitangent ends up as -Z, opposite
        // the +V direction that bevy_symbios_texture::normal encodes against.
        // The flag negates Nt.y to compensate, restoring correct V/Z perturbation.
        // (The Rock triplanar path builds its own TBN and does not need this.)
        @if(VERTEX_TANGENTS) {
            let tbn = calculate_tbn_mikktspace(in.world_normal, in.world_tangent);

            // Convert packed tangent-space normals → world space via the mesh TBN.
            let n0 = textureSample(normal_array, normal_array_sampler, tiled_uv * repeats.x, 0).rgb;
            let n1 = textureSample(normal_array, normal_array_sampler, tiled_uv * repeats.y, 1).rgb;
            let n3 = textureSample(normal_array, normal_array_sampler, tiled_uv * repeats.w, 3).rgb;
            let flip_y = STANDARD_MATERIAL_FLAGS_FLIP_NORMAL_MAP_Y;
            let wn0 = apply_normal_mapping(flip_y, tbn, false, is_front, n0);
            let wn1 = apply_normal_mapping(flip_y, tbn, false, is_front, n1);
            let wn3 = apply_normal_mapping(flip_y, tbn, false, is_front, n3);

            // Rock: triplanar world-space conversion per projection plane.
            let wn2 = triplanar_normal_world(
                normal_array, normal_array_sampler, 2,
                world_pos, in.world_normal, rock_scale, tp_weights,
            );

            pbr_input.N = normalize(
                wn0 * weights.r + wn1 * weights.g + wn2 * weights.b + wn3 * weights.a
                    - vec3<f32>(0.0, BED_RELIEF * ledge, 0.0)
            );
        }

        // What is rough about a cliff is its blocks: their sides are broken
        // flat, and the stone's own grain on them is fine.
        @if(VERTEX_COLORS && VERTEX_UVS_B)
        pbr_input.N = normalize(mix(pbr_input.N, normalize(in.world_normal), STONE_FLAT));

        // --- The grass on the ground (#1695) --------------------------------
        // Where grass grows - as thickly as the grass's shader grows it, by
        // the layers' densities and its clumps on thin ground - the ground
        // shows it, as much as the blades standing there hide it from this
        // view (`ground_common::carpet_cover`): the colour they show, lit by
        // the wind's gusts, varied as the ground is; their light, as the far
        // blades are lit, in place of the ground's own bumps; and their
        // roughness. The grass's far blades fade into ground shown so. None
        // while the grass is off, nor under the water, where the grass does
        // not grow (#913: a room has water exactly when its damp margin is
        // on), nor in a puddle, which drowns it.
        if splat_uniforms.grass_carpet > 0.0 {
            let sea_land = select(
                1.0,
                smoothstep(splat_uniforms.water_y, splat_uniforms.water_y + GRASS_WATER_MARGIN, world_pos.y),
                splat_uniforms.moisture_strength > 0.0,
            );
            let lake_land = mix(
                1.0,
                smoothstep(lake_y, lake_y + GRASS_WATER_MARGIN, world_pos.y),
                lake_shore,
            );
            let land = min(sea_land, lake_land);
            let up = normalize(in.world_normal);
            let to_eye = view.world_position - world_pos;
            let distance = length(to_eye);
            let facing = abs(dot(to_eye / max(distance, 1.0e-3), up));
            let density = grass_density_seen(
                dot(weights, splat_uniforms.grass_layer_density) * land * (1.0 - field_cover),
                world_pos.xz,
                distance,
                facing,
                splat_uniforms.grass_shape.x,
            );
            carpet = splat_uniforms.grass_carpet
                * carpet_cover(density, facing, splat_uniforms.grass_shape.y)
                * (1.0 - puddle);
            // No blades stand on a ledge: what grows there is moss and a
            // tuft in a crack.
            @if(VERTEX_COLORS && VERTEX_UVS_B)
            carpet = carpet * LEDGE_GREEN;
            let wind_dir = normalize(splat_uniforms.wind.xy + vec2<f32>(1.0e-5, 0.0));
            let speed = splat_uniforms.wind.z;
            let t = globals.time;
            let front = splat_uniforms.storm * storm_gust(world_pos.xz, wind_dir, t);
            let shown = carpet_colour(
                splat_uniforms.grass_base.rgb,
                splat_uniforms.grass_tip.rgb,
                splat_uniforms.grass_dry.rgb,
                splat_uniforms.grass_dry_share,
                splat_uniforms.grass_flower.rgb,
                splat_uniforms.grass_flower.w,
                drift,
                density,
                facing,
            ) * carpet_shade(
                grass_gust(world_pos.xz, wind_dir, speed, t),
                front,
                speed,
                splat_uniforms.wind.w,
                gust_fineness(distance, facing),
            );
            pbr_input.material.base_color = vec4<f32>(
                mix(pbr_input.material.base_color.rgb, ground_vary(shown, drift, mottle), carpet),
                pbr_input.material.base_color.a,
            );
            let level = vec3<f32>(to_eye.x, 0.0, to_eye.z);
            let toward = level / max(length(level), 1.0e-3);
            // Settled snow takes the light back, as it does from the
            // ground's own bumps (the weather block).
            pbr_input.N = normalize(
                mix(pbr_input.N, carpet_normal(toward, up, wetness), carpet * (1.0 - settled)),
            );
            // The grass's roughness, wet as its blades are (`grass::roughness`)
            // once the weather block has wetted it as it wets the ground.
            let wet = wetness;
            pbr_input.material.perceptual_roughness = mix(
                pbr_input.material.perceptual_roughness,
                mix(GRASS_ROUGHNESS, GRASS_WET_ROUGHNESS, wet) / mix(1.0, WET_ROUGHNESS, wet),
                carpet,
            );
        }
    }

    // --- Woods on the far land (#2091) -----------------------------------
    // Nothing is planted out there, and a hill bare of trees reads as a lawn
    // however far it is: where the world's own ground is a wood's or a
    // meadow's, the far green stands in patches of darker, rougher green.
    @if(VERTEX_COLORS && !VERTEX_UVS_B)
    {
        let green = clamp(in.color.r + 0.6 * in.color.g, 0.0, 1.0);
        let at = in.world_position.xz / WOODS_M;
        let stand = value_noise(at + vec2<f32>(4.1, 9.7)) * 0.62
            + value_noise(at * 2.7) * 0.26 + value_noise(at * 9.0) * 0.12;
        let woods = splat_uniforms.far_look.y;
        let cover = smoothstep(0.62 - 0.3 * woods, 0.70 - 0.3 * woods, stand)
            * green * step(0.001, woods) * smoothstep(60.0, 420.0, past);
        pbr_input.material.base_color = vec4<f32>(
            mix(
                pbr_input.material.base_color.rgb,
                pbr_input.material.base_color.rgb * WOODS_SHADE,
                cover,
            ),
            1.0,
        );
    }

    // --- Avatar-interaction stains overlay (#245) ----------------------
    // Toroidal world→uv (matches the CPU stamper's wrapped texel math);
    // Repeat sampler handles the seam. When `enabled == 0` the binding
    // is the default 1×1 image and this whole block is skipped, so the
    // terrain renders exactly as before (backward-compat). The far land takes
    // none: nobody walks there, and the texture repeats.
    @if(!VERTEX_COLORS)
    if stains_uniforms.enabled != 0u {
        let stains_uv = fract(in.world_position.xz / stains_uniforms.world_period);
        let st = textureSample(stains_tex, stains_sampler, stains_uv);
        let wet = st.r;
        let dust = st.g;
        let foot = st.b;

        var albedo = pbr_input.material.base_color.rgb;

        // Wetness: darken and drop roughness toward a wet sheen.
        albedo *= mix(1.0, 0.78, wet);
        pbr_input.material.perceptual_roughness *= mix(1.0, 0.35, wet);

        // Footprint: a trodden patch reads darker than its surroundings.
        albedo *= mix(1.0, 0.70, foot);

        // Dust: lighten + desaturate toward a pale haze sitting on top.
        let lum = dot(albedo, vec3<f32>(0.299, 0.587, 0.114));
        let dusty = mix(albedo, vec3<f32>(lum) * 1.15 + vec3<f32>(0.06, 0.05, 0.04), 0.65);
        albedo = mix(albedo, dusty, dust);

        pbr_input.material.base_color = vec4<f32>(albedo, pbr_input.material.base_color.a);

        // Footprint indents the surface: flatten the up-component of the
        // shading normal so the depression catches light differently.
        let n = pbr_input.N;
        pbr_input.N = normalize(vec3<f32>(n.x, n.y * (1.0 - 0.2 * foot), n.z));
    }

    // --- Damp ground near the water line (#913, WS5 step 3) -------------
    // The visible half of the microbiome work: ground at and below the
    // water line is wet, and wet ground is darker. Easing out over
    // `moisture_depth` gives the shoreline a soft margin instead of a hard
    // rim, and matching that depth to the riparian scatter band means the
    // darkened ground and the reeds standing in it are the same margin.
    //
    // Deliberately a MULTIPLY on the finished albedo rather than an edit to
    // the splat rules or the palette bands: the colour chain either side of
    // this line is #900-tuned, so a post-tint can be read, judged and
    // removed on its own. `moisture_strength = 0` restores the previous
    // terrain exactly, which is also what a record with no water generator
    // gets, since there is then no waterline to be damp around.
    //
    // Applied outside the splat branch so it holds whether or not splat
    // blending is enabled, and outside STAINS_BINDING so the WebGL2 build
    // gets it too.
    if splat_uniforms.moisture_strength > 0.0 {
        let above_water = in.world_position.y - splat_uniforms.water_y;
        // 1 at (and below) the waterline, easing to 0 by `moisture_depth`.
        let sea_damp = 1.0 - smoothstep(
            0.0,
            max(splat_uniforms.moisture_depth, 0.001),
            above_water,
        );
        // A lake's shore is damp to its own level (#1727).
        let lake_damp = lake_shore * (1.0 - smoothstep(
            0.0,
            max(splat_uniforms.moisture_depth, 0.001),
            in.world_position.y - lake_y,
        ));
        var damp = max(sea_damp, lake_damp);
        @if(VERTEX_UVS_B && !VERTEX_COLORS)
        damp = damp * outside;
        let f = 1.0 - splat_uniforms.moisture_strength * damp;
        pbr_input.material.base_color = vec4<f32>(
            pbr_input.material.base_color.rgb * f,
            pbr_input.material.base_color.a,
        );
    }

    // --- The weather on the ground (#1683) -----------------------------
    // Wet ground is darker and glossier, as the stains' wet patches are;
    // puddles gather on the flat (`ground_common::puddle_at`), a near-mirror
    // of the sky; and snow settles from the top of the ground down
    // (`ground_common::snow_settled`), but not under the water. The grass
    // reads the same fields, so its far blades fade into ground weathered
    // as it is. Both amounts 0 - no weather - leave the ground exactly as
    // it was.
    if splat_uniforms.wetness > 0.0 || splat_uniforms.snow > 0.0 {
        let wet = wetness;
        var albedo = pbr_input.material.base_color.rgb * mix(1.0, WET_DARKEN, wet);
        var rough = pbr_input.material.perceptual_roughness * mix(1.0, WET_ROUGHNESS, wet);
        albedo = albedo * mix(1.0, PUDDLE_DARKEN, puddle);
        rough = mix(rough, PUDDLE_ROUGHNESS, puddle);
        // Wet ground takes a share of water's reflectance; the grass on it
        // keeps its blades' (`grass::material::grass_base`).
        pbr_input.material.reflectance = mix(
            pbr_input.material.reflectance,
            vec3<f32>(WATER_REFLECTANCE),
            max(puddle, WET_REFLECTANCE_SHARE * wet * (1.0 - carpet)),
        );
        albedo = mix(albedo, SNOW_ALBEDO, settled);
        rough = mix(rough, SNOW_ROUGHNESS, settled);
        // A puddle and a snowfield lie flat: the ground's own detail goes.
        pbr_input.N = normalize(mix(pbr_input.N, normalize(in.world_normal), max(puddle, 0.7 * settled)));
        pbr_input.material.base_color = vec4<f32>(albedo, pbr_input.material.base_color.a);
        pbr_input.material.perceptual_roughness = rough;
    }

    // Little of the sky's light gets in under a roof (#2174).
    @if(!VERTEX_COLORS && !VERTEX_UVS_B) {
        pbr_input.diffuse_occlusion *= 1.0 - UNDER_A_ROOF * over.a;
        pbr_input.specular_occlusion *= 1.0 - UNDER_A_ROOF * over.a;
    }

    // The sky lights a tunnel through its mouths alone. The sun is kept out by
    // the hill's own shadow, and what somebody hangs there lights it.
    @if(VERTEX_UVS_B && !VERTEX_COLORS) {
        pbr_input.diffuse_occlusion = pbr_input.diffuse_occlusion * mix(INSIDE, 1.0, day);
        pbr_input.specular_occlusion = pbr_input.specular_occlusion * mix(0.5 * INSIDE, 1.0, day * day);
    }

    // Under a ledge and in a joint little of the sky is seen.
    @if(VERTEX_COLORS && VERTEX_UVS_B) {
        let sky = clamp(in.uv_b.x, 0.0, 1.0);
        pbr_input.diffuse_occlusion = pbr_input.diffuse_occlusion * sky;
        pbr_input.specular_occlusion = pbr_input.specular_occlusion * sky * sky;
    }

    @if(PREPASS_PIPELINE)
    let out = deferred_output(in, pbr_input);
    @if(!PREPASS_PIPELINE)
    var out: FragmentOutput;
    @if(!PREPASS_PIPELINE)
    out.color = apply_pbr_lighting(pbr_input);
    // --- Sunlight on the bottom (#2161) ----------------------------------
    // Under water the sun's light lies in a web (`ground_common::sun_web`).
    // Laid on what is lit already, and never more than twice as bright: in
    // the shade of a boat there is little to gather.
    @if(!PREPASS_PIPELINE) {
        var under = -1.0;
        if splat_uniforms.moisture_strength > 0.0 {
            under = splat_uniforms.water_y - in.world_position.y;
        }
        if lake_shore > 0.5 {
            under = max(under, lake_y - in.world_position.y);
        }
        let off = distance(view.world_position, in.world_position.xyz);
        if under > 0.0 && off < SUN_WEB_ENDS && lights.n_directional_lights > 0u {
            let sun = lights.directional_lights[0];
            let falls = sun.color.rgb * view.exposure
                * (max(dot(pbr_input.N, sun.direction_to_light), 0.0) * 0.3183);
            let web = sun_web(in.world_position.xz, under, globals.time, off * 0.012);
            let strength = smoothstep(0.03, 0.5, under) * exp(-under * 0.07)
                * (1.0 - smoothstep(0.5 * SUN_WEB_ENDS, SUN_WEB_ENDS, off));
            let more = pbr_input.material.base_color.rgb * falls * ((web - 1.0) * strength);
            out.color = vec4<f32>(
                clamp(out.color.rgb + more, out.color.rgb * 0.4, out.color.rgb * 2.2),
                out.color.a,
            );
        }
    }
    @if(VERTEX_UVS_B && !VERTEX_COLORS) {
        @if(!PREPASS_PIPELINE) {
            let far = smoothstep(SUN_SHADOW_ENDS.x, SUN_SHADOW_ENDS.y, distance(view.world_position, in.world_position.xyz));
            out.color = vec4<f32>(out.color.rgb * mix(1.0, mix(INSIDE, 1.0, day), far), out.color.a);
        }
    }
    // Past a few hundred metres the ground, the far land's and the world's
    // own alike, lies in the far air (#2091) in place of the room's fog.
    @if(!PREPASS_PIPELINE) {
        let away = in.world_position.xyz - view.world_position;
        if splat_uniforms.far_air.y > 0.0 && length(away) > splat_uniforms.far_air.y {
            let aired = far_air(
                out.color.rgb,
                away,
                splat_uniforms.far_air.y,
                splat_uniforms.far_air.zw,
                splat_uniforms.far_sky.rgb,
                vec4<f32>(splat_uniforms.far_sky.w, 0.0, 0.0, splat_uniforms.far_air.x),
            );
            out.color = vec4<f32>(aired.rgb, out.color.a);
            pbr_input.material.flags = pbr_input.material.flags & ~STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
        }
    }
    @if(!PREPASS_PIPELINE)
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);

    return out;
}
