// Weather on the world's parts (#1686): roads, buildings, placed items and
// plants' trunks wet, gather puddles and take settled snow as the ground
// under them does (`splat.wesl`), from the same fields (`ground_common.wesl`)
// and the same values, so a road through a snowfield is white where the
// field is and a roof whitens with the hills.
//
// The forward fragment of Bevy's own `pbr.wesl`, the weather laid on
// between the alpha discard and the lighting; everything a
// `StandardMaterial` draws (textures, alpha masks, unlit) draws as it did. A material whose `weathers` is off -
// an avatar's, a preview's - compiles without `WEATHERED` and is that
// shader exactly. The prepass and the shadows keep `StandardMaterial`'s.
//
// What the weather reads is one block every weathered material shares
// (`crate::weathered`): written once a step, never per material, so a
// passing weather rebuilds no material.
//
//   * where it falls: the shelter map (#1685), the highest static shape's
//     top over each texel of the ground cover's grid - but for an instance
//     set's voxel shell, which stands up to a voxel over its own roof, so
//     a copy shelters no part. A surface standing more than
//     `SHELTER_CLEARANCE` under it - a table under a pavilion, a floor
//     under a roof - stays dry and bare. A sloped surface is allowed its
//     own rise across a texel, so a roof is not sheltered by its own
//     slope, and a wall is never sheltered at all. A texel takes its
//     highest shape's top whole: a chimney or a dormer keeps the roof in
//     its texel (a texel is half a ground cell) dry beside it.
//   * wet: darker (less for metal) and glossier, toward water's reflectance;
//     a surface facing the ground stays dry, under a roof or not;
//   * puddles on the flat, as on the ground;
//   * snow from the snow line up on surfaces facing up, which hides their
//     glow too.
//
// An unlit surface - a neon edge line, a sign's glow - takes no weather.
//
// Beside the weather it lays slow stains (#2095): patches of metres and runs
// of rain that no texture's tile could hold, read from where a point is in
// the world - in a part that moves, from where it is in the part.
//
// A material whose glow shows from dusk to dawn (#1782, `DUSK_TO_DAWN`, a
// lit room behind a window) takes its glow by how dark the drawn world is,
// the block's `lights`: none by day, all of it at night.
//
// A mesh that brings a second pair of UVs holds the panes of rooms behind windows
// (#2172, `ROOMS`): each pixel shows what its line of sight meets in there
// (`rooms.wesl`), which neither stains nor rain reach. They are laid on first and
// painted over.
//
// A part whose level of detail hands over to another, or ends, over a stretch
// of distance (#2168, `FADES`) leaves out the samples the other takes
// (`fade_common.wesl`).

import bevy_pbr::{
    render::{
        pbr_types,
        pbr_bindings,
        mesh_bindings::mesh,
        pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
        pbr_fragment::pbr_input_from_standard_material,
        forward_io::VertexOutput,
        mesh_functions::{get_tag, get_world_from_local},
    },
    decal::clustered::apply_decals,
};

@if(FADES)
import super::fade_common::samples_drawn;

@if(ROOMS)
import super::rooms::{room_seen, ROOM_STEP};
@if(ROOMS)
import bevy_pbr::render::mesh_view_bindings::lights;

@if(BINDLESS)
import bevy_pbr::render::pbr_bindings::material_indices;

@if(MATERIAL_OIT_ENABLED)
import bevy_core_pipeline::oit::draw::oit_draw;

@if(WEATHERED)
import super::ground_common::{snow_settled, puddle_at, SNOW_ALBEDO, WET_DARKEN, WET_ROUGHNESS, PUDDLE_DARKEN, PUDDLE_ROUGHNESS, SNOW_ROUGHNESS, WATER_REFLECTANCE, WET_REFLECTANCE_SHARE};

// `crate::weathered::WorldWeatherUniforms`; a test holds the two in step.
@if(WEATHERED)
struct WorldWeather {
    wetness: f32,
    snow: f32,
    snow_line: f32,
    snow_feather: f32,
    shelter_origin: vec2<f32>,
    shelter_texel: f32,
    shelter_size: f32,
    // How far the lights that show from dusk to dawn are on, 0 to 1.
    lights: f32,
    // How much of the sky's light a place under a roof lacks that no daylight
    // gets to.
    dims: f32,
    // To a whole 16 bytes, as WebGL2's std140 block is.
    _pad1: f32,
    _pad2: f32,
}

@if(WEATHERED)
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> weather: WorldWeather;
@if(WEATHERED)
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var shelter: texture_2d<f32>;

// `config::terrain::ground_cover::SHELTER_CLEARANCE`, which a test pins:
// how far under a shelter's top a surface stands dry, as the ground does.
@if(WEATHERED)
const SHELTER_CLEARANCE: f32 = 0.5;
// A surface facing up less than this is a wall, which no shelter keeps
// dry: its texel holds its own building's roof, which the map cannot tell
// from one over it, and rain drives onto walls besides.
@if(WEATHERED)
const SHELTER_WALL: f32 = 0.3;

// How open to the sky a surface at `p` facing up by `up` is: 1 in the open,
// off the map and on a wall, 0 well under a shelter.
@if(WEATHERED)
fn open_sky(p: vec3<f32>, up: f32) -> f32 {
    if weather.shelter_size < 1.0 || abs(up) < SHELTER_WALL {
        return 1.0;
    }
    let g = floor((p.xz - weather.shelter_origin) / weather.shelter_texel);
    if any(g < vec2<f32>(0.0)) || any(g >= vec2<f32>(weather.shelter_size)) {
        return 1.0;
    }
    // Green: the highest top but an instance set's voxel shell, which
    // stands over the roof it encloses (`ground_cover::shelter`).
    let top = textureLoad(shelter, vec2<i32>(g), 0).g;
    // A surface at a slope rises across its texel by its gradient times
    // half the texel's diagonal: the map holds a roof's top at the
    // texel's centre, and the roof's own corner of the texel lies under
    // that by as much.
    let gradient = sqrt(max(1.0 - up * up, 0.0)) / abs(up);
    let allowed = SHELTER_CLEARANCE + gradient * weather.shelter_texel * 0.7072;
    return select(1.0, 0.0, top - p.y > allowed);
}

// The share of the sky's light that reaches a surface at `p` facing `n` under a
// roof (#2174, `ground_cover::daylight`): 1 in the open. The map says it for each
// of its texels, a metre across, and a wall is thinner than that. So a wall asks
// before itself, `BEFORE_A_WALL` off: its inside asks the room and its outside
// the street. What lies flat asks where it is, and takes the word of the roofed
// texels about it alone: the open one behind the wall is none of its business.
// But where hardly one of them is roofed it is the pavement before the wall, and
// the room behind it is none of its own. Texels nobody can stand in say nothing
// (below 0).
@if(WEATHERED)
const BEFORE_A_WALL: f32 = 0.85;
@if(WEATHERED)
fn daylight(p: vec3<f32>, n: vec3<f32>) -> f32 {
    if weather.shelter_size < 1.0 || weather.dims <= 0.0 {
        return 1.0;
    }
    let level = length(n.xz);
    let wall = smoothstep(0.55, 0.8, level);
    let at = p.xz + n.xz / max(level, 1e-4) * (BEFORE_A_WALL * wall);
    let g = (at - weather.shelter_origin) / weather.shelter_texel - 0.5;
    if any(g < vec2<f32>(0.0)) || any(g >= vec2<f32>(weather.shelter_size - 1.0)) {
        return 1.0;
    }
    let low = floor(g);
    let f = g - low;
    // A roof does not stand under itself: its top is the map's at the middle of a
    // texel, and its own slope takes a surface some way under that.
    let slope = min(level / max(abs(n.y), 0.05), 3.0) * (1.0 - wall);
    let clear = SHELTER_CLEARANCE + slope * weather.shelter_texel * 0.7072;
    let open = mix(0.02, 1.0, wall);
    var light = 0.0;
    var met = 0.0;
    var roofed = 0.0;
    for (var k = 0; k < 4; k++) {
        let step = vec2<f32>(f32(k & 1), f32(k >> 1u));
        let told = textureLoad(shelter, vec2<i32>(low + step), 0);
        let near = mix(1.0 - f, f, step);
        let share = near.x * near.y + 1e-4;
        if told.g - p.y <= clear {
            light += share * open;
            met += share * open;
        } else if told.b >= 0.0 {
            light += share * told.b;
            met += share;
            roofed += share;
        }
    }
    if met <= 0.0 {
        return 1.0;
    }
    let before = (1.0 - wall) * (1.0 - smoothstep(0.0, 0.3, roofed));
    return 1.0 - weather.dims * (1.0 - light / met) * (1.0 - before);
}

// Slow stains (#2095): what a texture's tile cannot hold, since it would
// come round with it. A wall of one brick tile reads as wallpaper, and a
// part of one plain colour as plastic; a surface that is a little darker
// here and warmer there, in patches of metres no tile knows of, reads as
// built and lived in. The ground has the same (`ground_drift`).
//
// David Hoskins' sine-free hash, two numbers for a point in space.
@if(WEATHERED)
fn hash23(p: vec3<f32>) -> vec2<f32> {
    var q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    q = q + dot(q, q.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}

// Two smooth value noises in [0, 1] at once, one feature a unit across.
@if(WEATHERED)
fn noise23(p: vec3<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2<f32>(0.0, 1.0);
    let low = mix(
        mix(hash23(i), hash23(i + e.yxx), u.x),
        mix(hash23(i + e.xyx), hash23(i + e.yyx), u.x),
        u.y,
    );
    let high = mix(
        mix(hash23(i + e.xxy), hash23(i + e.yxy), u.x),
        mix(hash23(i + e.xyy), hash23(i + e.yyy), u.x),
        u.y,
    );
    return mix(low, high, u.z);
}

// How much the stains move a colour, from the lightest patch to the darkest,
// and how much a run of rain darkens a wall at its heart.
@if(WEATHERED)
const STAIN_PATCH: f32 = 0.34;
@if(WEATHERED)
const STAIN_RUN: f32 = 0.30;
// `crate::weathered::MOVES`, which a test pins.
@if(WEATHERED || ROOMS)
const MOVES: u32 = 1u;

// The stain at `p` (m) on a surface that is a wall by `wall`, 0 to 1, where a
// pixel covers `pixel` metres: how far to move the brightness, about 0 in the
// mean, below it where rain has run down.
@if(WEATHERED)
fn stain(p: vec3<f32>, wall: f32, pixel: f32) -> f32 {
    let wide = noise23(p / vec3<f32>(3.7, 5.1, 3.7) + 3.1);
    var tone = (wide.x - 0.5) * 0.66;
    // What a pixel cannot hold is not worked out: it would only shimmer.
    let near = 1.0 - smoothstep(0.15, 0.45, pixel);
    if near > 0.0 {
        tone += (noise23(p / vec3<f32>(0.9, 1.7, 0.9) + 17.7).x - 0.5) * 0.34 * near;
    }
    var moved = STAIN_PATCH * clamp(tone * 2.2, -0.6, 0.6);
    let thin = wall * (1.0 - smoothstep(0.06, 0.2, pixel));
    if thin > 0.0 {
        // Long and narrow, and only where the wide noise lets them.
        let run = noise23(p / vec3<f32>(0.31, 4.3, 0.31) + 41.3).x;
        moved -= STAIN_RUN * thin * smoothstep(0.45, 0.95, run) * smoothstep(0.42, 0.75, wide.y);
    }
    return moved;
}

// Where the stain is read for the point `p` (m) of the part drawn as
// `instance`: the point itself, so that a stain runs on from one part of a
// wall to the next, but in a part that moves of itself (its `MeshTag`,
// `crate::weathered::MOVES`) the point in the part's own frame, in metres, or
// a windmill's sails would turn through a stain standing in the air.
@if(WEATHERED)
fn stain_place(p: vec3<f32>, instance: u32) -> vec3<f32> {
    if (get_tag(instance) & MOVES) == 0u {
        return p;
    }
    let frame = get_world_from_local(instance);
    let off = p - frame[3].xyz;
    let size = max(
        vec3<f32>(length(frame[0].xyz), length(frame[1].xyz), length(frame[2].xyz)),
        vec3<f32>(1e-6),
    );
    return vec3<f32>(dot(off, frame[0].xyz), dot(off, frame[1].xyz), dot(off, frame[2].xyz)) / size;
}

// The axis along which the relief's red runs, where the material turns its
// picture (`uv_transform`, a roof's boards laid down the slope). Bevy turns
// the picture and lights its relief along the mesh's own axes, unturned: the
// two halves of a gable, turned to either side, were lit from opposite ends,
// and one of them was always wrong (#2095).
@if(VERTEX_TANGENTS)
fn turned_tangent(in: VertexOutput) -> vec4<f32> {
    @if(BINDLESS)
    let slot = mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
    @if(BINDLESS)
    let turned = pbr_bindings::material_array[material_indices[slot].material].uv_transform[0].xy;
    @else
    let turned = pbr_bindings::material.uv_transform[0].xy;
    let turn = turned / max(length(turned), 1e-6);
    let along = in.world_tangent;
    let up = along.w * cross(in.world_normal, along.xyz);
    return vec4<f32>(along.xyz * turn.x + up * turn.y, along.w);
}

struct Drawn {
    @location(0) color: vec4<f32>,
    @if(FADES_BY_SAMPLE)
    @builtin(sample_mask) samples: u32,
}

@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> Drawn {
    var in = vertex_output;

    @if(FADES)
    let samples = samples_drawn(in.position.xy, in.instance_index);
    @if(FADES) {
        if samples == 0u {
            discard;
        }
    }

    @if(VERTEX_TANGENTS) {
        in.world_tangent = turned_tangent(in);
    }

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );
    apply_decals(&pbr_input);

    // Its own derivative, taken before any branch, as derivatives must be.
    @if(WEATHERED || ROOMS)
    let pixel = length(fwidth(in.world_position.xyz));
    @if(WEATHERED)
    {
        let material = pbr_input.material;
        if (material.flags & pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
            // What is polished or metal is wiped clean, or rusts in its own
            // way: enamel, glass and hulls keep most of their even colour.
            let keep = (1.0 - 0.75 * material.metallic)
                * mix(0.25, 1.0, smoothstep(0.2, 0.65, material.perceptual_roughness));
            let up = pbr_input.world_normal.y;
            let wall = 1.0 - smoothstep(0.35, 0.75, abs(up));
            let moved = keep * stain(stain_place(in.world_position.xyz, in.instance_index), wall, pixel);
            // Darker is a little cooler, lighter a little warmer.
            let tint = 1.0 + moved * vec3<f32>(1.10, 1.0, 0.88);
            pbr_input.material.base_color = vec4<f32>(material.base_color.rgb * tint, material.base_color.a);
        }
    }

    @if(WEATHERED) {
        // A glow that shows from dusk to dawn: out by day, coming on as the
        // world darkens. Its colour only: Bevy keeps the emission's exposure
        // weight in its alpha.
        @if(DUSK_TO_DAWN)
        pbr_input.material.emissive = vec4<f32>(
            pbr_input.material.emissive.rgb * weather.lights,
            pbr_input.material.emissive.a,
        );
        // Lit surfaces only: an unlit one (a neon tube, a glowing sign) draws
        // its colour as it is, and a wet or snowed colour there would shine.
        let lit = (pbr_input.material.flags & pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u;
        if lit && (weather.wetness > 0.0 || weather.snow > 0.0) {
            let p = in.world_position.xyz;
            // The surface's own facing, not its normal map's: the side seen of
            // a two-sided part, so an awning seen from below faces down.
            let facing = pbr_input.world_normal;
            let up = facing.y;
            let open = open_sky(p, up);
            // Rain falls: what faces the ground - a ceiling, a soffit, an
            // awning's underside - is not wetted, walls are.
            let wet = weather.wetness * open * smoothstep(-0.5, -0.2, up);
            let puddle = puddle_at(p.xz, up, wet);
            let settled = snow_settled(p.xz, p.y, up, weather.snow * open, weather.snow_line, weather.snow_feather);
            let metal = pbr_input.material.metallic;

            var albedo = pbr_input.material.base_color.rgb * mix(1.0, WET_DARKEN, wet * (1.0 - metal));
            var rough = pbr_input.material.perceptual_roughness * mix(1.0, WET_ROUGHNESS, wet);
            albedo = albedo * mix(1.0, PUDDLE_DARKEN, puddle);
            rough = mix(rough, PUDDLE_ROUGHNESS, puddle);
            pbr_input.material.reflectance = mix(
                pbr_input.material.reflectance,
                vec3<f32>(WATER_REFLECTANCE),
                max(puddle, WET_REFLECTANCE_SHARE * wet),
            );
            albedo = mix(albedo, SNOW_ALBEDO, settled);
            rough = mix(rough, SNOW_ROUGHNESS, settled);
            pbr_input.material.metallic = mix(metal, 0.0, settled);
            pbr_input.material.emissive = pbr_input.material.emissive * (1.0 - settled);
            // A puddle and a snow cover lie flat: the surface's own detail goes.
            pbr_input.N = normalize(mix(pbr_input.N, facing, max(puddle, 0.7 * settled)));
            pbr_input.material.base_color = vec4<f32>(albedo, pbr_input.material.base_color.a);
            pbr_input.material.perceptual_roughness = rough;
        }
    }

    @if(ROOMS)
    // A face of such a mesh that is no pane has nothing in its second pair.
    if in.uv_b.x > 0.0 {
        // The room's frame: to the viewer's right along the pane, up it, and out.
        let out_of = normalize(in.world_normal);
        let right = normalize(in.world_tangent.xyz);
        let upward = cross(out_of, right);
        let steps = floor(in.uv_b / ROOM_STEP);
        let size = in.uv_b - steps * ROOM_STEP;
        let place = vec2<f32>(in.uv.x - 0.5 * size.x, size.y - in.uv.y);
        let into = -vec3<f32>(dot(pbr_input.V, right), dot(pbr_input.V, upward), dot(pbr_input.V, out_of));
        var to_sun = vec3<f32>(0.0, 1.0, 0.0);
        if lights.n_directional_lights > 0u {
            to_sun = lights.directional_lights[0].direction_to_light;
        }
        let sun = vec3<f32>(dot(to_sun, right), dot(to_sun, upward), dot(to_sun, out_of));
        // Each copy of a building furnishes its rooms for itself, but what moves keeps
        // its furniture as it goes.
        var lot = steps.x;
        if (get_tag(in.instance_index) & MOVES) == 0u {
            let stands = get_world_from_local(in.instance_index)[3].xyz;
            lot += 256.0 * fract(dot(floor(stands.xz), vec2<f32>(0.1273, 0.3571)));
        }
        let seen = room_seen(place, size, lot, u32(steps.y), into, sun, pixel);

        pbr_input.material.base_color = vec4<f32>(seen.albedo, 1.0);
        // The lamp's light is paler than the glow of a whole window was, or nothing in
        // the room would have a colour of its own.
        let lamp = pbr_input.material.emissive.rgb;
        let pale = mix(vec3<f32>(dot(lamp, vec3<f32>(0.3, 0.55, 0.15))), lamp, 0.62);
        pbr_input.material.emissive = vec4<f32>(
            pale * seen.albedo * 1.7 * seen.glow,
            pbr_input.material.emissive.a,
        );
        pbr_input.material.perceptual_roughness = 1.0;
        pbr_input.material.metallic = 0.0;
        pbr_input.material.reflectance = vec3<f32>(0.0);
        pbr_input.diffuse_occlusion = vec3<f32>(seen.sky);
        pbr_input.specular_occlusion = 0.0;
        // Where the sun does not come in the surface is turned from it, as far as it
        // takes for it to get none.
        let faces = right * seen.normal.x + upward * seen.normal.y + out_of * seen.normal.z;
        let to = dot(faces, to_sun) * (1.0 - seen.sun);
        pbr_input.N = normalize(faces - to_sun * (max(to, 0.0) + 0.001 * (1.0 - seen.sun)));
    }

    // Under a roof the sky sends less light, and a gloss has less of it to mirror.
    @if(WEATHERED) {
        let day = daylight(in.world_position.xyz, pbr_input.world_normal);
        pbr_input.diffuse_occlusion *= day;
        pbr_input.specular_occlusion *= day;
    }

    var out: Drawn;
    @if(FADES_BY_SAMPLE) {
        out.samples = samples;
    }
    if (pbr_input.material.flags & pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
    } else {
        out.color = pbr_input.material.base_color;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);

    @if(MATERIAL_OIT_ENABLED) {
        let alpha_mode = pbr_input.material.flags & pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_RESERVED_BITS;
        if alpha_mode == pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND {
            // The fragments will only be drawn during the oit resolve pass.
            oit_draw(in.position, vec4(out.color.rgb * out.color.a, out.color.a));
            discard;
        }
        // Both `Premultiplied` and `Add` colors are premultiplied in `premultiply_alpha()`
        if alpha_mode == pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_PREMULTIPLIED
            || alpha_mode == pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_ADD {
            oit_draw(in.position, out.color);
            discard;
        }
    }

    return out;
}
