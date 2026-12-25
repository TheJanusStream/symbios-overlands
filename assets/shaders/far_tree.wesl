// A grown thing seen from far off (#2090): a few upright cards and a lying
// one, each with a picture of the thing from its side
// (`src/world_builder/far_tree`).
//
// Bevy's own `pbr.wesl` forward fragment, with three things of its own:
//
//   * One picture at a time. Three planes cross on the trunk, so six cards
//     face six ways round. All of them drawn at once would show their edges
//     and close the crown's gaps; so the card that faces the viewer best is
//     drawn, and between two ways the two share the pixels, each taking
//     those the other leaves. The lying card, the crown from above, comes
//     in as the viewer rises over it. For a shadow the viewer is the sun.
//   * The way in. The near tree is cut at one distance, all at once: a
//     range that fades compiles Bevy's own dither, which quits a WebGL2
//     client (#1358). This one comes in over a stretch before that,
//     speckle by speckle, and is whole when the near one goes.
//   * Depth. The normal map's alpha is how far off its card a leaf stood,
//     and the sun's shadow is asked for there and not on the card: the card
//     runs through the middle of the crown, which is always in its shade.
//
// The prepass and the shadow maps draw through here too, or a pixel left out
// by one pass would be filled by the other.

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io as prepass_io,
    render::{
        mesh_view_bindings::view,
        pbr_prepass_functions::prepass_sample_color_and_alpha_discard,
    },
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_bindings,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

// `crate::world_builder::far_tree::material::FarTreeUniforms`; a test holds
// the two in step.
struct FarTree {
    // Where it begins to show and where it is whole (m from the camera).
    fade_from: f32,
    fade_to: f32,
    // How far off its card the farthest leaf stood (m).
    reach: f32,
    _pad: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> far: FarTree;

// Half the angle between two of the six ways, and half the stretch over
// which one hands to the next.
const HALF_WAY: f32 = 0.5235988;
const HAND_OVER: f32 = 0.05;

// An even speckle fixed to the screen (Jimenez's gradient noise), moved by
// `k` so that two questions of one pixel are not answered alike.
fn speckle(at: vec2<f32>, k: f32) -> f32 {
    return fract(52.9829189 * fract(dot(at + k * 5.588238, vec2<f32>(0.06711056, 0.00583715))));
}

// Whether this card draws its pixel at `at` on the screen and `p` in the
// world.
fn shown(at: vec2<f32>, p: vec3<f32>) -> bool {
    // The card's own facing, from its plane: the prepass has no normal. The
    // derivatives come before any way out: WGSL wants them in uniform control
    // flow, and Chrome's WebGPU refuses the module otherwise.
    var n = normalize(cross(dpdx(p), dpdy(p)));
    let orthographic = view.clip_from_view[3].w == 1.0;
    var to_viewer = view.world_position.xyz - p;
    let off = length(to_viewer);
    if orthographic {
        to_viewer = view.world_from_view[2].xyz;
    } else if speckle(at, 0.0) * (far.fade_to - far.fade_from) > off - far.fade_from {
        return false;
    }
    let v = normalize(to_viewer);
    n = select(-n, n, dot(n, v) > 0.0);
    if abs(n.y) > 0.9 {
        return speckle(at, 1.0) < smoothstep(0.25, 0.55, v.y);
    }
    if speckle(at, 1.0) < smoothstep(0.65, 0.95, v.y) {
        return false;
    }
    let d = normalize(v.xz + vec2<f32>(1.0e-5, 0.0));
    let h = normalize(n.xz);
    let apart = acos(clamp(dot(d, h), -1.0, 1.0));
    let share = saturate((HALF_WAY + HAND_OVER - apart) / (2.0 * HAND_OVER));
    let s = speckle(at, 2.0);
    if share <= 0.0 {
        return false;
    }
    // The two that share a pixel take it from opposite ends.
    if d.x * h.y > d.y * h.x {
        return s < share;
    }
    return s >= 1.0 - share;
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: prepass_io::VertexOutput) -> prepass_io::FragmentOutput {
    if !shown(in.position.xy, in.world_position.xyz) {
        discard;
    }
    prepass_sample_color_and_alpha_discard(in);
    var out: prepass_io::FragmentOutput;
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}
@elif(PREPASS_PIPELINE)
@fragment
fn fragment(in: prepass_io::VertexOutput) {
    if !shown(in.position.xy, in.world_position.xyz) {
        discard;
    }
    prepass_sample_color_and_alpha_discard(in);
}
@else
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if !shown(in.position.xy, in.world_position.xyz) {
        discard;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );
    @if(VERTEX_UVS_A) {
        let off = textureSampleBias(
            pbr_bindings::normal_map_texture,
            pbr_bindings::normal_map_sampler,
            in.uv,
            view.mip_bias
        ).a * 2.0 - 1.0;
        pbr_input.world_position = vec4<f32>(
            in.world_position.xyz + pbr_input.world_normal * (off * far.reach),
            1.0
        );
    }
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
