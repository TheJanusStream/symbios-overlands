// The cloud deck's shadow (#1673): what the deck draws into the sun's
// shadow cascades, so a cloud overhead shades everything under it - ground,
// water, buildings, the player - and the shade drifts with the clouds.
//
// A shadow map holds one depth per texel, never a fraction of the light, so
// a cloud that takes `s` of the sun is drawn into `s` of the texels and left
// out of the rest, in an ordered pattern the shadow filter averages back
// into an even shade (`keeps`). The pattern is fixed to the light's own texel grid,
// which Bevy snaps to whole texels as the camera moves, so it never crawls
// across the ground.
//
// The deck stands far above every cascade's near plane; Bevy pancakes such a
// caster onto that plane, so it shades everything below it. The cascades end
// at `shadow_reach` from the camera and nothing past their end is shaded at
// all, so the cloud's shade fades out before then - where the shade lands,
// along the sun's ray down to the ground under the camera - or the ground
// would cross a line from shade to full sun there.
//
// Runs in the shadow pass only: the deck stays out of the camera's depth
// prepass (`CloudExtension::enable_prepass`). The prepass binds a smaller
// view layout than the main pass, with `Globals` at binding 1 - see
// `wind.wesl`, which hit it first. WebGL2-safe: arithmetic only, and the
// pancaking WebGL2 needs done by hand (`vertex`).

import bevy_pbr::{
    prepass::io::{Vertex, VertexOutput, decompress_vertex},
    render::{
        mesh_view_bindings::view,
        mesh_functions::{get_world_from_local, get_tag},
        view_transformations::position_world_to_clip,
    },
};
@if(PREPASS_FRAGMENT)
import bevy_pbr::prepass::io::FragmentOutput;
import bevy_render::globals::Globals;
import super::cloud_common::{CloudUniforms, cloud_mass, map_at};
import super::ground_common::value_noise;

@group(0) @binding(1) var<uniform> globals: Globals;
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> cloud: CloudUniforms;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var map_sampler: sampler;

// The level of the map that is read: what is finer the shadow filter would
// blur away.
const LEVEL: f32 = 2.0;
// The sheet the shade is drawn from reaches so far from the camera at least
// (m), and so many times as far as the clouds are over it or under it.
const SHEET_M: f32 = 4000.0;
const SHEET_RISES: f32 = 12.7;
// A cloud's shade gathers across the middle of its soft edge: from where
// it holds this little of its mass to where it holds this much. The deck's
// edges are feathered across a quarter of a noise unit and more - a band
// 50-100 m wide - which, cast as it stands, dims the ground so gradually
// that nobody reads a cloud's shadow in it (measured on the #1673 sheets).
// `clouds::casts_shadow` knows where this edge begins.
const SHADE_EDGE_FROM: f32 = 0.25;
const SHADE_EDGE_TO: f32 = 0.75;
// The shade fades out between these shares of `shadow_reach`. The ground
// under the camera stands in for the ground the shade lands on, which a
// hill can lift tens of metres; the margin keeps a hill's shade inside the
// cascades all the same.
const FADE_FROM: f32 = 0.35;
const FADE_TO: f32 = 0.8;
// A sun this low (the sine of its elevation) casts no cloud shadow, and
// full shadow from this high: a low sun's shade lands kilometres from its
// cloud, past the deck's far side.
const LOW_SUN_FROM: f32 = 0.08;
const LOW_SUN_TO: f32 = 0.2;

// Bevy's own prepass vertex shader for the deck, but for one line. Where a
// device cannot leave depth unclipped (WebGL2, and wherever
// `DEPTH_CLIP_CONTROL` is missing), Bevy pancakes by pulling each vertex in
// front of the near plane back onto it and writing the true depth per
// fragment. That pulls in the near side only, and each of the deck's two
// triangles is kilometres across, spanning the cascade's whole depth: with
// one corner pulled onto the near plane and another left past the far one,
// the rasteriser clipped all but a sliver of the triangle away, and the deck
// cast nothing (measured natively under `WGPU_SETTINGS_PRIO=webgpu`, which
// takes the same path). Holding every corner inside the depth range keeps
// the triangle whole; the fragment still writes its true depth, which the
// depth range then clamps as unclipped depth would.
@vertex
fn vertex(vertex_in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_in, vertex_in.instance_index);
    // The entity stands at the camera. Of its mesh the shade takes the four
    // corners of a sheet, which it lays out at the clouds' floor, and folds
    // up the dome they are seen on (`cloud.wesl`).
    let camera = get_world_from_local(vertex_in.instance_index)[3].xyz;
    let wide = max(SHEET_M, abs(cloud.height - camera.y) * SHEET_RISES);
    let sheet = vec3<f32>(camera.x + vertex.position.x * wide, cloud.height, camera.z + vertex.position.y * wide);
    out.world_position = vec4<f32>(sheet, 1.0);
    out.position = position_world_to_clip(sheet);
    if vertex.position.z < 1.5 {
        out.position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
        out.unclipped_depth = out.position.z;
        // The cascade is orthographic: w is 1.
        out.position.z = clamp(out.position.z, 0.0, 1.0);
    }
    @if(VERTEX_UVS_A)
    out.uv = vertex.uv;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_in.instance_index;
    return out;
}

// A shade is one of eighteen steps from none to whole, and each step is a
// pattern of texels the shadow filter averages back into an even one.
//
// What it averages away is decided by its weights: Bevy's 13-tap filter weighs
// the texels along each axis 1 3 4 3 1, and what a repeat of n texels leaves
// of itself is their sum against a wave of n - for 3 it is 4 - 3 - 1 = 0, for
// 2 it is 4 - 6 + 2 = 0, for 4 it is 4 - 2 = 2 of 12 (the 4x4 matrix that stood
// here until #2070: a woven mesh on the ground under every cloud). So a row
// may keep every third texel, every other one, two in three, or all, and
// three rows take turns: any such set comes out exactly even. Another filter
// needs the sum done again.
//
// `STEPS` holds, for a shade of `i` eighteenths, how many sixths each of the
// three rows keeps. One eighteenth no such set makes, nor seventeen: so the
// thickest cloud leaves the ground sixteen's two of its sun, for in deep
// shade the last step to none would show more than all the others.
const STEPS: array<vec3<u32>, 17> = array<vec3<u32>, 17>(
    vec3<u32>(0u, 0u, 0u), vec3<u32>(0u, 0u, 0u), vec3<u32>(2u, 0u, 0u),
    vec3<u32>(3u, 0u, 0u), vec3<u32>(2u, 2u, 0u), vec3<u32>(3u, 2u, 0u),
    vec3<u32>(2u, 2u, 2u), vec3<u32>(3u, 2u, 2u), vec3<u32>(3u, 3u, 2u),
    vec3<u32>(3u, 3u, 3u), vec3<u32>(4u, 3u, 3u), vec3<u32>(4u, 4u, 3u),
    vec3<u32>(4u, 4u, 4u), vec3<u32>(6u, 4u, 3u), vec3<u32>(6u, 4u, 4u),
    vec3<u32>(6u, 6u, 3u), vec3<u32>(6u, 6u, 4u),
);
// Steps this few still draw a cloud's soft edge as rings on the ground, like
// the lines of a map (#2091: there were nine). So where one step turns to the
// next wanders, in patches this wide (m): the edge breaks up as light under a
// ragged cloud does. Not under a low sun (the sine of its elevation): there
// the ground lies nearly along the light, a patch is drawn out to a streak,
// and the soft edge is so long that its steps do not show.
const PATCH_M: f32 = 2.6;
const RAGGED_FROM: f32 = 0.3;
const RAGGED_TO: f32 = 0.6;

// Whether a shade of `share` keeps the texel of whole index `texel`, `at`
// its place in the light's plane (m), the sun `sun_y` high.
fn keeps(share: f32, texel: vec2<f32>, at: vec2<f32>, sun_y: f32) -> bool {
    let patches = 0.65 * value_noise(at / PATCH_M) + 0.35 * value_noise(at / (0.37 * PATCH_M));
    let ragged = mix(0.5, patches, smoothstep(RAGGED_FROM, RAGGED_TO, sun_y));
    let step = u32(clamp(floor(share * 18.0 + ragged), 0.0, 16.0));
    var steps = STEPS;
    let row = u32(texel.y - 3.0 * floor(texel.y / 3.0));
    let kept = steps[step][row];
    let third = u32(texel.x + texel.y - 3.0 * floor((texel.x + texel.y) / 3.0));
    let other = u32(texel.x + texel.y - 2.0 * floor((texel.x + texel.y) / 2.0));
    switch kept {
        case 0u: { return false; }
        case 2u: { return third == 0u; }
        case 3u: { return other == 0u; }
        case 4u: { return third != 0u; }
        default: { return true; }
    }
}

// Whether this texel of the deck stands in the sun's way. Everything that
// can rule a texel out without the cloud field is weighed first: the field
// is most of the cost, and it runs for every texel of every cascade.
fn casts(in: VertexOutput) -> bool {
    let strength = cloud.shadow_strength * clamp(cloud.density, 0.0, 1.0);
    if strength <= 0.0 {
        return false;
    }
    let p = in.world_position.xyz;
    // The cascade's own axes: the light's, its z toward the sun.
    let light_x = view.world_from_view[0].xyz;
    let light_y = view.world_from_view[1].xyz;
    let to_sun = normalize(view.world_from_view[2].xyz);
    let high = smoothstep(LOW_SUN_FROM, LOW_SUN_TO, to_sun.y);
    if high <= 0.0 {
        return false;
    }
    // The entity stands at the camera (`track_cloud_layer_to_camera`) and is
    // tagged with the ground's height under it.
    let camera_xz = get_world_from_local(in.instance_index)[3].xz;
    let ground = bitcast<f32>(get_tag(in.instance_index));
    let lands = p.xz - to_sun.xz * ((p.y - ground) / to_sun.y);
    let reach = max(cloud.shadow_reach, 1.0);
    let near = 1.0 - smoothstep(FADE_FROM * reach, FADE_TO * reach, distance(lands, camera_xz));
    // The texel's index in the light's grid: the cascade is an orthographic
    // box `2 / clip_from_view[0][0]` metres across, `viewport.z` texels.
    let texel = 2.0 / (view.clip_from_view[0][0] * view.viewport.z);
    let index = floor(vec2<f32>(dot(p, light_x), dot(p, light_y)) / texel);
    // Not even the thickest cloud would shade it by a step.
    let most = strength * near * high;
    if most <= 1.0 / 18.0 {
        return false;
    }
    let n = textureSampleLevel(map, map_sampler, map_at(p.xz, cloud, globals.time), LEVEL).r;
    let mass = cloud_mass(n, cloud);
    return keeps(smoothstep(SHADE_EDGE_FROM, SHADE_EDGE_TO, mass) * most, index, index * texel, to_sun.y);
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    if !casts(in) {
        discard;
    }
    var out: FragmentOutput;
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}
@else
@fragment
fn fragment(in: VertexOutput) {
    if !casts(in) {
        discard;
    }
}
