// Vertex shader for the flowers in the grass (#2163).
//
// Every 3 m tile near the camera draws one of a few shared meshes (see
// `src/grass/flowers.rs`): a vertex carries where its plant stands in the tile
// (POSITION) and which corner of the plant it is, the plant's rank, its seed
// and its mesh's detail (COLOR). What a plant looks like is not in the mesh:
// each of the world's flower colours has a kind of its own, whose corners lie
// in the uniform block (`src/grass/flowers/shapes.rs`), and a plant reads
// there the corner it is of the kind its place in the drifts makes it - so the
// same few meshes serve every world, and no vertex is spent on a kind that
// does not grow where it stands.
// This shader does the rest, per vertex:
//
//   1. Turns and mirrors the tile's layout, as `grass.wesl` does.
//   2. Decides what grows there: as many plants as the world's flower share
//      asks for, thick and thin by the drifts (`flower_drift`), where the
//      ground grows grass and as thickly (`growing_at`, `grass_density`). A
//      plant is kept while its rank is below that.
//   3. Hands it over to the blades' coloured tips at a distance of its own
//      (`handed_over`), fading it out as tall as it stands (#2169): first
//      its head turns the green of what it stands in, and then it thins out.
//   4. Stands its stalk on the drawn ground and bends it: its kind's arch, the
//      wind and the storm's fronts, the bodies that press the grass aside.
//   5. Sets its leaves and its head on the stalk, turned its own way and
//      nodding, more or less open; and colours them. A head seen from further
//      off is drawn with fewer corners, and takes their shape before its tile
//      turns to them, as a blade does.
//   6. Weathers it: wet flowers darken and hang, a puddle drowns them, snow
//      whitens them and then buries them.
//
// The fragment is the blades' (`faded.wesl`), and every surface is
// lit by the normal written here, seen from either side: a petal is thin, and
// shines through. WebGL2-safe as `grass.wesl` is: 16-byte members in a uniform
// block under 16 KiB, no storage buffers, bytes unpacked by hand.
// Mirrors of the Rust side: `FloraUniforms` (pinned by
// `grass::flowers::tests::the_shaders_block_mirrors_the_rust_one`) and the
// constants below that name their Rust source (pinned by the same test).

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_functions,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};
import super::ground_common::{hash21, ground_drift, ground_mottle, grass_density, grass_gust, grass_lean, SNOW_ALBEDO, WET_DARKEN};
import super::grass_common::{grass, ground_point, hash22, tile_layout, growing_at, weather_at, pressed, handed_over, flower_drift};
import super::storm_common::storm_gust;

struct FloraUniforms {
    // How far the plants reach, where the middle and the far detail begin
    // (m), and how many flower colours the world has.
    reach: vec4<f32>,
    // The share of a tile's plants that stand where the drifts are thickest
    // on ground that is all grass (x).
    field: vec4<f32>,
    // For each colour: the petals', and the plant's height (m).
    petal: array<vec4<f32>, 4>,
    // The petals' at their foot, and how far the head shuts, 0 to 1.
    throat: array<vec4<f32>, 4>,
    // The eye's, and how far the head tips to one side (radians).
    eye: array<vec4<f32>, 4>,
    // How far the stalk arches over (a share of its height), how far what it
    // carries turns with it, and where a guest may sit: how far from the
    // head's middle and how far over it (m; the first under 0 for nowhere).
    make: array<vec4<f32>, 4>,
    // The corners of each colour's kind, `CORNERS` each, then the guest's.
    corners: array<vec4<u32>, 760>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(107) var<uniform> flora: FloraUniforms;

// A flower tile's side (m): `config::grass::FLOWER_TILE_M`.
const FLOWER_TILE_M: f32 = 3.0;
// Corners a kind has (`shapes::CORNERS`), how far from the stalk one can lie
// (m, `shapes::REACH`), and how much smaller than that the guest is drawn
// (`shapes::GUEST_SCALE`).
const CORNERS: u32 = 176u;
const CORNER_REACH: f32 = 0.32;
const GUEST_SCALE: f32 = 0.14;
// What a corner belongs to (`shapes::Part`).
const STEM: u32 = 0u;
const LEAF: u32 = 1u;
const PETAL: u32 = 2u;
const EYE: u32 = 3u;
const GUEST: u32 = 4u;
// A plant takes the shape of the fewer corners it is about to be drawn with
// from this share of the way to where its tile turns to them.
const MORPH_FROM: f32 = 0.7;
// How much larger than modelled a plant's leaves and head are drawn: the
// blades they stand among are wide ones (`flowers::LARGER`).
const LARGER: f32 = 1.3;
// And how much larger again where the blades' tips, which are broad, take over.
const FAR_LARGER: f32 = 0.7;
// The share of the tiles whose first plant has a guest, if its kind and its
// colour seat one.
const GUESTS: f32 = 0.06;
// How much of the distance at which a plant hands over goes by its rank, the
// rest by a number of its own (`flowers::STAYS_BY_RANK`).
const STAYS_BY_RANK: f32 = 0.75;
// The least half-width of a stalk (m) a metre away: a little under a pixel,
// past which it would shimmer.
const MIN_STEM_PER_M: f32 = 0.0005;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    // The mesh's COLOR attribute: corner, rank, seed, detail.
    @location(5) plant: vec4<f32>,
};

// A corner of a kind, unpacked: where it lies off the stalk at `up` of the way
// up it, at each detail; its normal; what it is part of and its tone.
struct Corner {
    near: vec3<f32>,
    middle: vec3<f32>,
    far: vec3<f32>,
    normal: vec3<f32>,
    up: f32,
    tone: f32,
    part_of: u32,
};

fn place(word: u32) -> vec3<f32> {
    let steps = vec3<f32>(f32(word & 1023u), f32((word >> 10u) & 1023u), f32((word >> 20u) & 1023u));
    return (steps / 1023.0 * 2.0 - 1.0) * CORNER_REACH;
}

fn corner_of(words: vec4<u32>) -> Corner {
    // The normal as an octahedron's net, a byte each way.
    let net = vec2<f32>(f32((words.w >> 16u) & 255u), f32(words.w >> 24u)) / 255.0 * 2.0 - 1.0;
    var normal = vec3<f32>(net.x, 1.0 - abs(net.x) - abs(net.y), net.y);
    let under = max(-normal.y, 0.0);
    normal.x = normal.x + select(under, -under, normal.x >= 0.0);
    normal.z = normal.z + select(under, -under, normal.z >= 0.0);
    return Corner(
        place(words.x),
        place(words.y),
        place(words.z),
        normalize(normal),
        f32(words.w & 255u) / 255.0,
        f32((words.w >> 8u) & 255u) / 255.0,
        (words.x >> 30u) | ((words.y >> 30u) << 2u),
    );
}

// A vertex that draws nothing (`grass.wesl`'s `nothing`).
fn nothing(instance_index: u32, world_from_local: mat4x4<f32>, root: vec3<f32>) -> VertexOutput {
    var out: VertexOutput;
    out.world_position = vec4<f32>(root, 1.0);
    out.position = vec4<f32>(2.0, 2.0, 0.5, 1.0);
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
    @if(VERTEX_COLORS)
    out.color = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        instance_index, world_from_local[3]);
    return out;
}

// A flower's petal at `tone`: from its throat at the foot over its own colour
// to a paler rim.
fn petal_colour(petal: vec3<f32>, throat: vec3<f32>, tone: f32) -> vec3<f32> {
    let pale = mix(petal, vec3<f32>(dot(petal, vec3<f32>(0.33)) + 0.3), 0.22);
    let inner = mix(throat, petal, smoothstep(0.0, 0.5, tone));
    return mix(inner, pale, smoothstep(0.55, 1.0, tone));
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;

    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    let tile = floor(world_from_local[3].xz / FLOWER_TILE_M + 0.5);
    let which = u32(hash21(tile + 0.73) * 8.0) & 7u;
    let at = world_from_local[3].xz + tile_layout(vertex.position.xz, FLOWER_TILE_M, which);
    let number = u32(vertex.plant.x + 0.5);
    let rank = vertex.plant.y;
    let seed = vertex.plant.z;
    let eye = view.world_position;
    let count = i32(flora.reach.w);

    if length(eye.xz - at) >= flora.reach.x {
        return nothing(vertex.instance_index, world_from_local, vec3<f32>(at.x, eye.y, at.y));
    }
    let drawn = ground_point(at);
    let root = vec3<f32>(at.x, drawn.x, at.y);
    let up = drawn.z;
    let distance = length(eye - root);

    // The plant's own numbers, from where it stands and its seed.
    let own = hash22(at * 1.37 + vec2<f32>(seed * 17.0, 3.0));
    let more = hash22(at.yx * 2.11 + vec2<f32>(5.0, seed * 31.0));
    let most = hash22(at * 0.73 + vec2<f32>(seed * 53.0, 7.0));
    // Those ranked last go first, so that a tile need not hold them where they
    // are gone (`flowers::staying`).
    let stays = STAYS_BY_RANK * saturate(1.0 - rank / flora.field.x) + (1.0 - STAYS_BY_RANK) * own.x;
    var there = 1.0 - handed_over(stays, distance);

    // What grows here. Where not even the thickest drift would keep this one,
    // nothing more is asked.
    let here = growing_at(at, up);
    let density = grass_density(here.density, at, grass.shape.x);
    if there <= 0.0 || rank >= density * flora.field.x {
        return nothing(vertex.instance_index, world_from_local, root);
    }
    let drift = flower_drift(at, count, own);
    let keep = density * flora.field.x * drift.y;
    let weather = weather_at(at, root.y, up, here.open);
    let wet = weather.x;
    let buried = smoothstep(0.35, 0.85, weather.y);
    // One kept by a hair is a small one.
    let size = (1.0 - buried) * (1.0 - weather.z)
        * mix(0.7, 1.0, saturate((keep - rank) / max(0.3 * keep, 1.0e-4)));
    if rank >= keep || size <= 0.02 {
        return nothing(vertex.instance_index, world_from_local, root);
    }
    let kind = u32(drift.x);
    let petal = flora.petal[kind];
    let throat = flora.throat[kind];
    let middle = flora.eye[kind];
    let make = flora.make[kind];

    // The corner this vertex is - of the plant, or of the guest on it.
    let guest = number >= CORNERS;
    var corner = corner_of(flora.corners[select(kind * CORNERS + number, 4u * CORNERS + number - CORNERS, guest)]);
    let to_middle = smoothstep(MORPH_FROM * flora.reach.y, flora.reach.y, distance);
    let to_far = smoothstep(MORPH_FROM * flora.reach.z, flora.reach.z, distance);
    var offset = mix(mix(corner.near, corner.middle, to_middle), corner.far, to_far);

    // The stalk: as tall as its kind stands over this world's grass, taller
    // where the grass is, bent by its arch, the wind and whoever walks by.
    let stand = (1.0 - ground_drift(at)) * 0.4 + (1.0 - ground_mottle(at)) * 0.6;
    let height = petal.w * (0.8 + 0.42 * own.y) * mix(0.86, 1.14, stand) * size;
    let turn = more.x * 6.2831853;
    let heading = vec3<f32>(cos(turn), 0.0, sin(turn));
    let t = globals.time;
    let wind_dir = normalize(grass.wind.xy + vec2<f32>(1.0e-5, 0.0));
    let gust = grass_gust(at, wind_dir, grass.wind.z, t);
    let flutter = 0.3 * sin(t * (1.7 + 1.5 * more.y) + most.x * 6.2831853);
    let front = grass.shares.w * storm_gust(at, wind_dir, t);
    let lean = 0.8 * grass.wind.w * grass_lean(gust + flutter, front, grass.wind.z);
    let press = pressed(at, root.y);
    var bend = heading * make.x * height
        + vec3<f32>(most.x - 0.5, 0.0, most.y - 0.5) * 0.22 * height
        + vec3<f32>(wind_dir.x, 0.0, wind_dir.y) * lean * (height / grass.base.w)
        + vec3<f32>(press.x, 0.0, press.y) * height;
    bend = bend * min(1.0, 0.85 * height / max(length(bend), 1.0e-5));
    let tip_y = sqrt(max(height * height - dot(bend, bend), 0.0)) * (1.0 - 0.5 * press.z);
    let along = corner.up;
    let stalk = root + bend * (along * along) + vec3<f32>(0.0, tip_y * along, 0.0);

    // What it carries turns with it, the head besides tipped its own way,
    // nodding, and hanging when wet.
    let sky = vec3<f32>(0.0, 1.0, 0.0);
    let way = normalize(2.0 * along * bend + sky * max(tip_y, 1.0e-3));
    let tip_turn = most.y * 6.2831853;
    let tip = (middle.w * (0.5 + more.y) + 0.1 * flutter + 0.25 * wet) * smoothstep(0.8, 1.0, along);
    let axis = normalize(mix(sky, way, make.y) + vec3<f32>(cos(tip_turn), 0.0, sin(tip_turn)) * tip);
    let side = normalize(heading - axis * dot(heading, axis));
    let over = cross(side, axis);

    // A head more or less open; one in eight still a bud.
    let open = 1.0 - throat.w * select(0.28 * more.y, 0.55 + 0.45 * more.y, own.y > 0.875);
    let scale = size * LARGER * (0.82 + 0.4 * most.x) * (1.0 + FAR_LARGER * smoothstep(0.25, 1.0, distance / flora.reach.x));
    var normal = corner.normal;
    if guest {
        // It goes about the head's middle, a little to and fro. It is only
        // ever drawn close by, so it has one shape.
        let lucky = hash21(tile * 0.77 + 3.1) < GUESTS && make.z >= 0.0 && wet < 0.3 && own.y <= 0.875;
        let near_by = 1.0 - smoothstep(0.55 * flora.reach.y, 0.9 * flora.reach.y, distance);
        if !lucky || near_by <= 0.0 {
            return nothing(vertex.instance_index, world_from_local, root);
        }
        let about = 6.2831853 * own.x + 0.9 * sin(0.21 * t + 9.0 * own.x);
        let out_to = vec3<f32>(cos(about), 0.0, sin(about));
        let ahead = vec3<f32>(-out_to.z, 0.0, out_to.x) * select(-1.0, 1.0, cos(0.21 * t + 9.0 * own.x) > 0.0);
        there = there * near_by;
        let small = corner.near * GUEST_SCALE;
        offset = out_to * (make.z + small.x) + sky * (make.w + small.y) + ahead * small.z;
        normal = out_to * normal.x + sky * normal.y + ahead * normal.z;
    } else if corner.part_of >= PETAL {
        let out_to = length(offset.xz);
        offset = vec3<f32>(offset.x * mix(0.42, 1.0, open), offset.y + 0.8 * out_to * (1.0 - open), offset.z * mix(0.42, 1.0, open));
    }
    var position = stalk + (side * offset.x + axis * offset.y + over * offset.z) * scale;
    normal = side * normal.x + axis * normal.y + over * normal.z;
    let to_eye = normalize(eye - position);

    // Its colours: green ones from the world's grass, the petals' the world's
    // flower colour, a little warmer or cooler plant by plant.
    let green = mix(grass.base.rgb, grass.tip.rgb, 0.25 + 0.6 * corner.tone) * vec3<f32>(0.78, 0.95, 0.75);
    let warm = 0.16 * (more.x - 0.5);
    let own_tone = (0.76 + 0.24 * most.y) * vec3<f32>(1.0 + warm, 1.0, 1.0 - warm);
    var colour = green;
    if corner.part_of == STEM {
        // Drawn toward the eye and lit as though it were round.
        let across = normalize(cross(way, to_eye) + vec3<f32>(1.0e-4, 0.0, 0.0));
        let edge = corner.tone * 2.0 - 1.0;
        let half_width = max(0.0052 * mix(1.25, 0.8, along) * scale, distance * MIN_STEM_PER_M);
        position = position + across * edge * half_width;
        normal = normalize(across * edge * 0.9 + vec3<f32>(to_eye.x, 0.4, to_eye.z));
        colour = mix(grass.base.rgb, grass.tip.rgb, 0.35 + 0.35 * along) * vec3<f32>(0.78, 0.95, 0.75);
    } else if corner.part_of == PETAL {
        colour = petal_colour(petal.rgb, throat.rgb, corner.tone) * own_tone;
        normal = normalize(mix(normal, sky, 0.45));
    } else if corner.part_of == EYE {
        colour = middle.rgb * mix(0.55, 1.25, corner.tone);
    } else if corner.part_of == GUEST {
        colour = mix(vec3<f32>(0.012, 0.01, 0.012), vec3<f32>(0.78, 0.035, 0.02), corner.tone);
    } else {
        normal = normalize(mix(normal, sky, 0.5));
    }
    // A bright head that is only half there would be a speckle of white on
    // green: it is green first, and takes its own colour as it comes to stand.
    colour = mix(green, colour, smoothstep(0.3, 1.0, there));
    // Shade deep in the grass, as the blades have it.
    let high = saturate((position.y - root.y) / max(grass.base.w, 0.05));
    colour = colour * mix(1.0 - 0.6 * density, 1.0, smoothstep(0.0, 0.9, high));
    colour = mix(colour * mix(1.0, WET_DARKEN, wet), SNOW_ALBEDO, weather.y * (0.35 + 0.5 * saturate(normal.y)));

    out.world_position = vec4<f32>(position, 1.0);
    out.position = position_world_to_clip(position);
    out.world_normal = normalize(normal);
    @if(VERTEX_COLORS)
    out.color = vec4<f32>(colour, saturate(2.0 * there));
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex.instance_index, world_from_local[3]);
    return out;
}
