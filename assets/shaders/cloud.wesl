// The clouds (#1673, #2164), as bodies one can fly round, through and above.
//
// They stand on one floor, the room's `cloud_height`, and rise from it by how
// far the field (`cloud_common.wesl`) is over the room's threshold: a land of
// hills made of cloud, with its edges frayed by a block of curls. Nothing of
// it is a surface. Each pixel's ray is walked from where it comes into the
// layer to where it leaves it, and what lies on the way is added up.
//
// The steps are as long as nothing can be missed by them: out in the clear
// the height over the hills is known everywhere, and how steeply they rise
// round there, which the map holds as well. Near a cloud and in it they are
// short, and longer the further off it is. Their number is limited
// (`cloud.steps`), so the more of them are gone, the longer they become: a
// walk always gets to its end, or there would be no clouds in the distance
// for who skims over them.
//
// What is drawn on is a dome of directions round the eye (`clouds::dome`):
// each corner is put where the layer begins in its direction, so that what
// stands before the clouds hides them as it hides anything. In the clouds
// that is at the eye itself: there the dome stands at `ROOM`, and what is
// nearer than that - one's own craft - stays clear of them.
//
// What stands IN the clouds ends the walk: where the depth of the picture can
// be read (`DEPTH_PREPASS`) that says where. WebGL2 cannot read it, and is
// told two things instead (`src/clouds/among.rs`): the chart of the world's
// tops, and how far off the nearest who fly there are. At those distances the
// clouds are parted, each part on a dome of its own, the farthest drawn first.
//
// The light is the scene's own sun and sky (`lit`), and the haze the one the
// sky and the land have. WebGL2-safe.

import bevy_pbr::render::{
    mesh_view_bindings::{globals, view, lights},
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    view_transformations::{position_world_to_clip, position_ndc_to_world, frag_coord_to_ndc},
};
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils as prepass_utils;
import super::sky_common::{sky_toward, sun_scattering, fogged};
import super::cloud_common::{CloudUniforms, map_at, MAP_UNITS};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> cloud: CloudUniforms;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var map_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var curls: texture_3d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var curls_sampler: sampler;
@if(!DEPTH_PREPASS)
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var tops: texture_2d<f32>;
@if(!DEPTH_PREPASS)
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var tops_sampler: sampler;

// What is nearer to an eye in the clouds than this stays clear of them (m).
const ROOM: f32 = 24.0;
// How far the clouds reach: so far at least (m), and so many times as far as
// their floor is over or under the eye. They thin out over the last part.
const REACH_M: f32 = 4000.0;
const REACH_RISES: f32 = 12.7;
const THIN_FROM: f32 = 0.55;
const THIN_TO: f32 = 0.95;

// How far over the threshold the field is where a cloud is as tall as the
// room's `depth`, and how much taller it gets beyond that: `SWELLS` depths for
// every `GROWN` more, or less where that would take it over `TALLEST`.
const GROWN: f32 = 0.2;
const SWELLS: f32 = 0.18;
// The most the field is (`basis::clouds::FIELD_MAX`).
const FIELD_MAX: f32 = 0.94;
// The highest any of it may get, in depths. `src/clouds.rs` holds this and
// `ROOM` as well.
const TALLEST: f32 = 1.3;
// How much of its height the floor bends up by at a cloud's edge, in depths.
const ROUNDED: f32 = 0.16;
// How deep the curls fray it, in depths, and how wide the block of them is,
// in the room's `cloud_scale`.
const FRAYED: f32 = 0.30;
const CURLS_WIDE: f32 = 0.55;
// The finer ones on those, so many times as small, for an eye nearer than
// this (in depths).
const FINER: f32 = 4.3;
const FINER_TO: f32 = 6.0;
// How far the wind leans a cloud over, in depths for each of its height.
const LEANS: f32 = 0.25;
// How far its sides are pushed in and out on the way up, in depths: the map
// knows no height, and without it they would hang like curtains.
const BULGES: f32 = 0.03;
// The air is clearer up there than the room's fog on the ground.
const CLEARER: f32 = 0.35;
// How much light a metre of full cloud takes.
const THICK: f32 = 0.13;
// How bright a lightning flash lights the clouds from within, at its peak
// (#1684): this many times the cloud's own colour.
const CLOUD_FLASH: f32 = 1.5;
// Moonlight is white whatever the key light's tint, as the sky's moon disc
// is (`sky.wesl`'s MOON_TINT): under the moon (`sky_look.y`) the clouds take
// the light's brightness in this colour.
const MOON_TINT: vec3<f32> = vec3<f32>(0.86, 0.90, 1.0);
// The share of the sun's light a cloud gives back where it stands in it, and
// of the sky's.
const SUN_SHARE: f32 = 0.30;
const SKY_SHARE: f32 = 1.0;
// How white that sky light has become: a droplet scatters every colour alike
// and a cloud is lit from the whole bright sky, not from the blue overhead
// alone, so by day it stands white against the blue (#2089).
const SKY_WHITENED: f32 = 0.7;
// The silver lining: the forward scatter's strength and how tightly it
// hugs the sun.
const SILVER_GAIN: f32 = 0.5;
const SILVER_POWER: f32 = 9.0;

// The glory: who looks down on a cloud with the sun behind them sees a ring of
// colours on it round the place their own shadow falls on. How far from that
// place each colour is (radians), how wide, and how bright.
const GLORY_AT: vec3<f32> = vec3<f32>(0.105, 0.092, 0.080);
const GLORY_WIDE: f32 = 0.013;
const GLORY: f32 = 0.35;

const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

fn reach(eye_y: f32) -> f32 {
    return max(REACH_M, abs(cloud.height - eye_y) * REACH_RISES);
}

// How many depths a cloud swells by for every `GROWN` past a grown one.
fn swells() -> f32 {
    return min(SWELLS, (TALLEST - 1.0) / max((FIELD_MAX - cloud.threshold) / GROWN - 1.0, 1.0e-3));
}

// How tall a cloud stands where the field is `n`, in depths; below 0 where
// there is none, by how far off one is.
fn rise(n: f32) -> f32 {
    let over = (n - cloud.threshold) / GROWN;
    let grown = 1.0 - min(over, 1.0);
    return select(2.0 * over, 1.0 - grown * grown + swells() * max(over - 1.0, 0.0), over > 0.0);
}

// The other way round: how far over the threshold the field is where a cloud
// stands `h` tall, and by how much less for every depth further down, at the
// most.
fn grown_to(h: f32) -> vec2<f32> {
    let short = sqrt(max(1.0 - h, 1.0e-6));
    return GROWN * select(
        vec2<f32>(1.0 + (h - 1.0) / swells(), max(1.0 / swells(), 4.0)),
        vec2<f32>(1.0 - short, min(0.5 / short, 4.0)),
        h < 1.0,
    );
}

// How tall the tallest cloud of the room is, in depths.
fn tallest() -> f32 {
    return max(rise(FIELD_MAX), 0.05);
}

// Where the ray from height `eye_y`, rising `up` a metre, is in the layer.
fn inside(eye_y: f32, up: f32) -> vec2<f32> {
    let steep = select(min(up, -1.0e-5), max(up, 1.0e-5), up >= 0.0);
    let low = (cloud.height - eye_y) / steep;
    let high = (cloud.height + cloud.depth * tallest() - eye_y) / steep;
    return vec2<f32>(max(min(low, high), 0.0), max(low, high));
}

// Between which distances the part of the clouds lies that is drawn on dome
// `n`, the nearest being 0: none at all for one there is no use for.
fn part(n: f32) -> vec2<f32> {
    let from_here = select(select(cloud.splits.y, cloud.splits.x, n < 1.5), 0.0, n < 0.5);
    let to_there = select(select(0.0, cloud.splits.y, n < 1.5), cloud.splits.x, n < 0.5);
    let used = n < 0.5 || from_here > 0.0;
    return vec2<f32>(from_here, select(0.0, select(1.0e9, to_there, to_there > 0.0), used));
}

@vertex
fn vertex(vertex_in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let corner = decompress_vertex(vertex_in, vertex_in.instance_index).position;
    let eye = view.world_position;
    let under = eye.y < cloud.height;
    let over = eye.y > cloud.height + cloud.depth * tallest();
    // The half of the dome there is no cloud in is folded up. So are the
    // corners of the shade's sheet, which stand outside the dome.
    var dir = corner;
    if under {
        dir.y = max(dir.y, -0.01);
    } else if over {
        dir.y = min(dir.y, 0.01);
    }
    let away = (under && vertex_in.uv.y < 0.0) || (over && vertex_in.uv.y > 0.0);
    dir = normalize(dir);
    let mine = part(vertex_in.uv.x);
    let at = eye + dir * max(clamp(inside(eye.y, dir.y).x, ROOM, reach(eye.y)), mine.x);
    out.world_position = vec4<f32>(at, 1.0);
    out.position = position_world_to_clip(at);
    if away || corner.z > 1.5 || mine.y == 0.0 {
        out.position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    out.uv = vertex_in.uv;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_in.instance_index;
    return out;
}

// The field there, and how steeply it rises round there, for each of the
// room's `cloud_scale`.
fn field(at: vec2<f32>, level: f32) -> vec2<f32> {
    return textureSampleLevel(map, map_sampler, map_at(at, cloud, globals.time), level).rg;
}

// What the clouds are at a place in the layer.
struct Place {
    // How deep in the cloud it is, in depths; below 0 out of it.
    deep: f32,
    // How high over the floor, and how high the cloud stands here.
    h: f32,
    top: f32,
    // The field, and how far aside of the place it was read (m).
    n: f32,
    aside: vec2<f32>,
    // How much the field round there rises with every metre, at the most.
    steep: f32,
};

fn place(p: vec3<f32>, wind: vec2<f32>, level: f32) -> Place {
    var here: Place;
    here.h = (p.y - cloud.height) / cloud.depth;
    let bulge = sin(vec2<f32>(p.z, p.x) * (5.0 / cloud.depth) + vec2<f32>(7.0, 6.1) * here.h);
    here.aside = (wind * (LEANS * here.h) + bulge * BULGES) * cloud.depth;
    let read = field(p.xz + here.aside, level);
    here.n = read.x;
    here.steep = read.y / cloud.scale;
    here.top = rise(here.n);
    // Its floor is bent up at the edge.
    let edge = 1.0 - clamp(here.top * 1.6, 0.0, 1.0);
    here.deep = min(here.top - here.h, here.h - ROUNDED * edge * edge);
    return here;
}

// Whether a place lies under what stands there.
@if(!DEPTH_PREPASS)
fn in_a_top(p: vec3<f32>) -> bool {
    let solid = textureSampleLevel(tops, tops_sampler, (p.xz - cloud.peaks.xy) * cloud.peaks.z, 0.0);
    return p.y < solid.r && p.y > solid.g;
}

// Where the ray from `eye` along `v` first meets what stands up into the
// clouds, or `ends`: looked for over the chart, and no higher than its
// highest.
@if(!DEPTH_PREPASS)
fn to_the_tops(eye: vec3<f32>, v: vec3<f32>, begins: f32, ends: f32) -> f32 {
    const LOOKS: i32 = 24;
    if cloud.peaks.w < cloud.height {
        return ends;
    }
    let low = vec3<f32>(cloud.peaks.x, cloud.height, cloud.peaks.y);
    let high = vec3<f32>(low.x + 1.0 / cloud.peaks.z, cloud.peaks.w, low.z + 1.0 / cloud.peaks.z);
    let way = select(v, vec3<f32>(1.0e-5), abs(v) < vec3<f32>(1.0e-5));
    let one = (low - eye) / way;
    let other = (high - eye) / way;
    let in_at = min(one, other);
    let out_at = max(one, other);
    var clear = max(begins, max(in_at.x, max(in_at.y, in_at.z)));
    let last = min(ends, min(out_at.x, min(out_at.y, out_at.z)));
    let stride = (last - clear) / f32(LOOKS);
    if stride <= 0.0 {
        return ends;
    }
    for (var i = 0; i < LOOKS; i = i + 1) {
        var hit = clear + stride;
        if in_a_top(eye + v * hit) {
            for (var k = 0; k < 5; k = k + 1) {
                let middle = 0.5 * (clear + hit);
                if in_a_top(eye + v * middle) {
                    hit = middle;
                } else {
                    clear = middle;
                }
            }
            return hit;
        }
        clear = hit;
    }
    return ends;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    out.color = vec4<f32>(0.0);

    let eye = view.world_position;
    let v = normalize(in.world_position.xyz - eye);
    let far = reach(eye.y);
    let depth = cloud.depth;
    let span = inside(eye.y, v.y);
    let mine = part(round(in.uv.x));
    var t = max(span.x, mine.x);
    var ends = min(min(span.y, far), mine.y);
    @if(DEPTH_PREPASS) {
        let behind = prepass_utils::prepass_depth(in.position, 0u);
        if behind > 0.0 {
            let ndc = vec3<f32>(frag_coord_to_ndc(in.position).xy, behind);
            ends = min(ends, distance(position_ndc_to_world(ndc), eye));
        }
    }
    @if(!DEPTH_PREPASS) {
        ends = to_the_tops(eye, v, t, ends);
    }
    if t >= ends {
        return out;
    }

    // The sun, and what it does to a cloud.
    var sun = vec3<f32>(0.0);
    var to_sun = vec3<f32>(0.0, 1.0, 0.0);
    if lights.n_directional_lights > 0u {
        let light = lights.directional_lights[0];
        to_sun = light.direction_to_light;
        // The light's colour already carries its illuminance; times the
        // exposure it is in step with everything else the sun lights.
        let key = light.color.rgb * view.exposure;
        sun = mix(key, MOON_TINT * dot(key, LUMA), cloud.sky_look.y);
        // No light from a sun below the horizon.
        sun = sun * smoothstep(-0.05, 0.05, to_sun.y);
    }
    // A cloud's side takes a low sun as well as its top takes a high one.
    let toward = max(dot(v, to_sun), 0.0);
    let silver = SILVER_GAIN * pow(toward, SILVER_POWER);
    let overhead = sky_toward(vec3<f32>(0.0, 1.0, 0.0), cloud.sky_zenith.rgb, cloud.sky_look);
    let sky = mix(overhead, vec3<f32>(dot(overhead, LUMA)), SKY_WHITENED) * SKY_SHARE;
    let flash = cloud.sky_zenith.w * CLOUD_FLASH;

    // The angle a pixel spans, and the widths of the maps' texels.
    let pixel = 2.0 / (view.clip_from_view[1][1] * view.viewport.w);
    let texel = cloud.scale * MAP_UNITS / 512.0;
    let curls_wide = cloud.scale * CURLS_WIDE;
    let frays = depth * (0.02 + 0.25 * cloud.softness);
    // So much of the map one goes over with every metre, at the most: along
    // it, and by the lean and the bulges on the way up as well.
    let over_map = length(v.xz) * (1.0 + 5.0 * BULGES) + abs(v.y) * (LEANS + 7.0 * BULGES);
    let wind = normalize(cloud.wind_dir + vec2<f32>(1.0e-4, 0.0));
    let thick = THICK * cloud.density;

    // A speck of noise, so that what the steps leave of themselves is a grain
    // and not a line.
    let grain = fract(52.9829189 * fract(dot(in.position.xy, vec2<f32>(0.06711056, 0.00583715))));

    var left = 1.0;
    var body = vec3<f32>(0.0);
    var way = 0.0;
    var came = 0.0;
    var before = 0.0;
    var clear = true;
    var least = max(depth * 0.03, t * 0.006);
    t = t + least * grain;
    let steps = i32(cloud.steps);
    for (var i = 0; i < steps; i = i + 1) {
        if t >= ends || left < 0.02 {
            break;
        }
        let gone = f32(i) / cloud.steps;
        least = max(max(depth * 0.03, t * 0.006), gone * (ends - t) / (cloud.steps - f32(i)));
        let level = log2(max(max(t * pixel, least * 0.25) / texel, 1.0));
        var here = place(eye + v * t, wind, level);
        if here.deep < -0.02 {
            // A cloud comes nearer by going up or down, and by going over the
            // map: so much in height at the most, and over the tops, where they
            // are all but level, much less, as the field says.
            let rises = here.steep * over_map;
            came = -here.deep * depth / (abs(v.y) + rises * (2.0 / GROWN) * depth);
            if here.top < here.h {
                let grown = grown_to(here.h);
                came = max(came, (cloud.threshold + grown.x - here.n) / (rises + grown.y * max(-v.y, 0.0) / depth));
            }
            came = max(came, least);
            t = t + came;
            before = 0.0;
            clear = true;
            continue;
        }
        if clear {
            // In from the clear: the edge lies somewhere on the last step, and
            // is looked for, or how long that was would show on the cloud.
            clear = false;
            var out_there = t - came;
            for (var k = 0; k < 5; k = k + 1) {
                let middle = 0.5 * (out_there + t);
                let halfway = place(eye + v * middle, wind, level);
                if halfway.deep < -0.02 {
                    out_there = middle;
                } else {
                    t = middle;
                    here = halfway;
                }
            }
            came = least;
        }
        let p = eye + v * t;
        let n = here.n;
        let h = here.h;
        let top = here.top;
        let lean = here.aside;
        let at = vec3<f32>(p.x, p.y, p.z) / curls_wide
            + vec3<f32>(wind.x, 0.25, wind.y) * (globals.time * cloud.speed / curls_wide);
        let coarse = log2(max(t * pixel * 64.0 / curls_wide, 1.0));
        var curl = textureSampleLevel(curls, curls_sampler, at, coarse).r;
        let close = 1.0 - smoothstep(0.5 * FINER_TO, FINER_TO, t / depth);
        if close > 0.0 {
            let finer = textureSampleLevel(curls, curls_sampler, at * FINER, coarse + 2.1).r;
            curl = curl + (finer - 0.6) * 0.5 * close;
        }
        let frayed = here.deep - FRAYED * (1.0 - curl);
        let full = clamp(frayed * depth / max(frays, least * 1.5), 0.0, 1.0);
        // What lies between this place and the last one is as thick as the two
        // are on the mean: where the first is out of the cloud, by chance or
        // by a hair, must not show.
        let between = 0.5 * (full + before) * min(came, least);
        before = full;
        came = least;
        t = t + least;
        if between > 0.0 {
            let taken = 1.0 - exp(-thick * between);
            // How much cloud the sun's light has come through: over this
            // place, and on the way to it.
            let near = p + to_sun * (depth * 0.16);
            let on = p + to_sun * (depth * 0.5);
            let over = clamp((top - h) * 3.0, 0.0, 1.0) * 0.5
                + clamp((rise(field(near.xz + lean, level + 1.0).x) - (near.y - cloud.height) / depth) * 3.0, 0.0, 1.0) * 0.8
                + clamp((rise(field(on.xz + lean, level + 2.0).x) - (on.y - cloud.height) / depth) * 2.0, 0.0, 1.0) * 0.9;
            let lit = 0.7 * exp(-1.5 * over) + 0.3 * exp(-0.4 * over);
            // The sky's, from above: less the deeper down.
            let open = mix(0.55, 1.0, clamp(h / max(top, 0.25), 0.0, 1.0)) * mix(0.75, 1.0, curl)
                * mix(clamp(1.05 - 1.1 * (n - 0.5), 0.5, 1.4), 1.0, clamp(h / max(top, 0.25), 0.0, 1.0));
            let tint = mix(cloud.shadow_color.rgb, cloud.color.rgb, clamp(lit * 0.7 + open * 0.3, 0.0, 1.0));
            let glow = tint * (sun * (SUN_SHARE * lit) + sky * open)
                + cloud.color.rgb * (sun * (silver * lit * (1.0 - full * 0.6)) + flash);
            body = body + glow * (left * taken);
            way = way + t * left * taken;
            left = left * (1.0 - taken);
        }
    }

    let seen = 1.0 - left;
    if seen < 1.0e-3 {
        return out;
    }
    body = body / seen;
    way = way / seen;

    let climbed = smoothstep(cloud.height - depth, cloud.height, eye.y);
    // The second ring is the first once more, wider and fainter.
    let behind_one = acos(clamp(-dot(v, to_sun), -1.0, 1.0));
    let first = (vec3<f32>(behind_one) - GLORY_AT) / GLORY_WIDE;
    let second = (vec3<f32>(behind_one) - 1.75 * GLORY_AT) / (1.7 * GLORY_WIDE);
    let ring = exp(-first * first) + 0.4 * exp(-second * second);
    body = body * (1.0 + ring * (GLORY * climbed * (1.0 - cloud.sky_look.y)));

    // Hazed as the sky behind it is, seen from under the clouds, and as the
    // land is by how far off it is from up there.
    let up = vec3<f32>(v.x, abs(v.y), v.z);
    let from_below = sky_toward(up, body, cloud.sky_look);
    let from_above = fogged(body, way * CLEARER, sun_scattering(v));
    let hazed = mix(from_below, from_above, climbed);

    let thinned = 1.0 - smoothstep(THIN_FROM * far, THIN_TO * far, way);
    // Straight (non-premultiplied) alpha: `AlphaMode::Blend`.
    out.color = vec4<f32>(hazed, seen * thinned);
    return out;
}
