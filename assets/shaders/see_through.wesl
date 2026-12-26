// The region behind an opening, in the opening (`crossing::see_through`).
//
// A second camera has drawn it as it is seen through this very pane, so its
// picture lies on the pane like a print: what a point of the pane shows is
// where the line from the eye through it meets the pane, whatever the thing
// it is painted on stands at. That thing is the pane itself, and a hand's
// breadth behind it for an eye that is about to go through, which would
// otherwise have the pane in front of its near plane.
//
// It was drawn without tone mapping, in the light the camera takes it up in:
// this camera's own makes both pictures into one.

import bevy_pbr::render::{
    mesh_functions::get_world_from_local,
    mesh_view_bindings::view,
    mesh_view_types,
    view_transformations::position_world_to_clip,
};
@if(DISTANCE_FOG)
import bevy_pbr::render::{
    mesh_view_bindings::fog,
    fog::{linear_fog, exponential_fog, exponential_squared_fog, atmospheric_fog},
};

// `pane::PaneUniforms`; a test holds the two in step.
struct Pane {
    // Into the pane's own frame: its floor's middle, X across, Y up.
    from_world: mat4x4<f32>,
    // The piece of it the picture shows (m): low x, low y, high x, high y.
    piece: vec4<f32>,
    // xy: the share of the texture the picture fills. z: how far it has come
    // up, 0 to 1. w: how wide the edge it comes up from is, 0 to 1; 200 for a
    // picture that is all there is to see (`pane::EVENLY`).
    picture: vec4<f32>,
    // The opening's width and height (m), and half a texel of the texture.
    size: vec4<f32>,
    // A picture drawn once: xy where its eye stood across and up the pane, z
    // how far before it, w how far behind the pane what it shows is taken to
    // be (m), where that is not the ground. For one drawn for this very eye, w is 0 and z is 1.
    still: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> pane: Pane;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;

struct Vertex {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
}

@vertex
fn vertex(in: Vertex) -> Out {
    var out: Out;
    out.world = (get_world_from_local(in.instance) * vec4<f32>(in.position, 1.0)).xyz;
    out.clip = position_world_to_clip(out.world);
    // Nothing gets before a picture that is all there is to see, however near
    // it stands: the ground one is about to land on is there some frames before
    // the body is, and may go right past the eye that still waits elsewhere.
    if pane.picture.w > 100.0 {
        out.clip.z = out.clip.w * 0.9999;
    }
    return out;
}

// What this region's fog lays over a light that far off.
fn fogged(lit: vec3<f32>, distance: f32) -> vec3<f32> {
    @if(DISTANCE_FOG) {
        let none = vec3<f32>(0.0);
        let light = vec4<f32>(lit, 1.0);
        if fog.mode == mesh_view_types::FOG_MODE_LINEAR {
            return linear_fog(fog, light, distance, none).rgb;
        } else if fog.mode == mesh_view_types::FOG_MODE_EXPONENTIAL {
            return exponential_fog(fog, light, distance, none).rgb;
        } else if fog.mode == mesh_view_types::FOG_MODE_EXPONENTIAL_SQUARED {
            return exponential_squared_fog(fog, light, distance, none).rgb;
        } else if fog.mode == mesh_view_types::FOG_MODE_ATMOSPHERIC {
            return atmospheric_fog(fog, light, distance, none).rgb;
        }
    }
    return lit;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let eye = (pane.from_world * vec4<f32>(view.world_position, 1.0)).xyz;
    let there = (pane.from_world * vec4<f32>(in.world, 1.0)).xyz;
    let way = there - eye;
    // The eye is before the pane (z < 0) and what is painted at it or behind.
    let on = eye + way * (-eye.z / max(way.z, 1.0e-5));
    // Where the picture has what the line meets that far behind the pane, or on
    // the ground, which goes on at the height of the pane's own floor.
    var depth = pane.still.w;
    if way.y < -1.0e-4 {
        depth = min(depth, max(on.y, 0.0) * way.z / -way.y);
    }
    let behind = on.xy + way.xy / max(way.z, 1.0e-5) * depth;
    let seen = pane.still.xy
        + (behind - pane.still.xy) * (pane.still.z / (pane.still.z + depth));
    let across = (pane.piece.z - seen.x) / (pane.piece.z - pane.piece.x);
    let down = (pane.piece.w - seen.y) / (pane.piece.w - pane.piece.y);
    let uv = clamp(
        vec2<f32>(across, down) * pane.picture.xy,
        pane.size.zw,
        pane.picture.xy - pane.size.zw,
    );
    let lit = textureSampleLevel(picture, picture_sampler, uv, 0.0).rgb;
    let half_wide = pane.size.x * 0.5;
    if abs(on.x) > half_wide || on.y < 0.0 || on.y > pane.size.y {
        discard;
    }
    // It comes up from the middle outwards.
    let off = vec2<f32>(on.x / half_wide, on.y / pane.size.y * 2.0 - 1.0);
    let far_out = min(length(off) / 1.4143, 1.0);
    let come = pane.picture.z * (1.0 + pane.picture.w);
    let shown = clamp((come - far_out) / max(pane.picture.w, 1.0e-3), 0.0, 1.0);
    // It writes its depth: where there is nothing of it yet, nothing is hidden.
    if shown <= 0.0 {
        discard;
    }
    if pane.picture.w > 100.0 {
        return vec4<f32>(lit, shown);
    }
    return vec4<f32>(fogged(lit, length(on - eye)), shown);
}
