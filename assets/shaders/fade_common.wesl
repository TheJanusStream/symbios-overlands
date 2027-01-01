// How much of a part is drawn where one level of detail hands over to the
// next (#2168), and where a small thing ends: `crate::fade` says between
// which distances, on the part itself (its `MeshTag`), and every pass that
// draws it asks here.
//
// What goes and what comes share the pixels: of one pixel's samples the one
// that comes takes as many as the distance gives it, and the one that goes
// keeps exactly the rest. So nothing behind the two shows through them and no
// pixel is drawn twice, however far the hand-over has got. With four samples
// a pixel the two are mixed in it; with one (a browser without them) a pixel
// is the one's or the other's, in an even speckle.
//
// Bevy's own fade of a `VisibilityRange` is not used: it reads its distances
// from a table whose layout is wrong on WebGL2, and the first pipeline that
// does quits the client (#1358).

import bevy_pbr::render::{
    mesh_functions::{get_tag, get_world_from_local},
    mesh_view_bindings::view,
};

@if(FADES_BY_SAMPLE)
const SAMPLES: f32 = 4.0;
@else
const SAMPLES: f32 = 1.0;

// The tag's parts, which `crate::fade`'s tests hold these to: where it is
// over, in quarters of a metre; where it starts, as a share of that; and
// whether the part is the one that comes.
const OVER_SHIFT: u32 = 1u;
const OVER_MASK: u32 = 0xfffu;
const OVER_M: f32 = 0.25;
const START_SHIFT: u32 = 13u;
const START_MASK: u32 = 0x7fu;
const COMES: u32 = 0x100000u;

// An even speckle fixed to the screen (Jimenez's gradient noise), moved by
// `k` so that two questions of one pixel are not answered alike.
fn speckle(at: vec2<f32>, k: f32) -> f32 {
    return fract(52.9829189 * fract(dot(at + k * 5.588238, vec2<f32>(0.06711056, 0.00583715))));
}

// Which samples of the pixel at `at` on the screen are the `share` of them,
// 0 to 1, that what comes takes: a bit each.
fn samples_of(at: vec2<f32>, share: f32) -> u32 {
    let taken = u32(clamp(ceil(share * SAMPLES - speckle(at, 0.0)), 0.0, SAMPLES));
    return (1u << taken) - 1u;
}

// Which samples of the pixel at `at` on the screen the part drawn as
// `instance` takes; none of them where it is not to be seen.
fn samples_drawn(at: vec2<f32>, instance: u32) -> u32 {
    let all = (1u << u32(SAMPLES)) - 1u;
    let tag = get_tag(instance);
    let over = f32((tag >> OVER_SHIFT) & OVER_MASK) * OVER_M;
    if over <= 0.0 {
        return all;
    }
    let start = over * f32((tag >> START_SHIFT) & START_MASK) / f32(START_MASK);
    // By the thing's foot and not by the point drawn, so that the two agree
    // wherever their shapes do not. A shadow map asks for the camera's
    // distance, as the cull does.
    let off = distance(view.lod_view_world_position, get_world_from_local(instance)[3].xyz);
    let comes = samples_of(at, smoothstep(start, over, off));
    return select(all & ~comes, comes, (tag & COMES) != 0u);
}
