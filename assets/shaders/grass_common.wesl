// What the blades of grass (`grass.wesl`) and the flowers among them
// (`flower.wesl`, #2163) share: the uniform block and the textures both are
// drawn with, the drawn ground they stand on, how thickly it grows grass and
// what has fallen on it, the bodies that press them aside - and where the
// flowers grow in drifts and hand over to the blades' coloured tips, so that
// what gives way in one shader comes up in the other.
//
// The fields of the ground itself, which its own shader reads too, are in
// `ground_common.wesl`. WebGL2-safe as `grass.wesl` says. `src/grass` holds
// the Rust side: `GrassUniforms` (`material.rs`, pinned by
// `grass::tests::wgsl_block_mirrors_the_rust_one`), and the drifts once more
// (`flowers::drift`, pinned by its own tests), by which the tiles know how
// many plants can stand in them.

import super::ground_common::{hash21, value_noise, scree_at, snow_settled, puddle_at};

struct GrassUniforms {
    base: vec4<f32>,
    tip: vec4<f32>,
    dry: vec4<f32>,
    flowers: array<vec4<f32>, 4>,
    layer_density: vec4<f32>,
    ground: array<vec4<f32>, 4>,
    frame: vec4<f32>,
    wind: vec4<f32>,
    reach: vec4<f32>,
    shares: vec4<f32>,
    // The weather on the ground (#1683): how wet, how much snow lies where
    // it has settled, the snow line (world Y) and its edge (m).
    weather: vec4<f32>,
    // The world's grass's shape (#1702): how much it grows in tussocks and
    // clumps (x, 1 unset) and how much of the ground it hides (y, the
    // ground's `carpet_depth`) - and how far the real flowers reach (z, m; 0
    // none, #2163) and where in the drifts' noise this world lies (w).
    shape: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> grass: GrassUniforms;
// Each heightmap vertex's height (its bits in r) and the terrain mesh's
// normal there (x and z as snorms in g): `ground_cover::height`.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var height_map: texture_2d<u32>;
// The ground's weight map, two layers: the weights, then how sheltered the
// ground is from what falls in the second's red (#1685).
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var weight_map: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var weight_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var cover_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var cover_sampler: sampler;
// The bodies that part the grass, a texel each, nearest the camera first:
// middle on XZ, underside on Y, reach in W; 0 past the last.
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var bender_map: texture_2d<f32>;

// A heightmap vertex's height and normal from its texel.
fn ground_vertex(texel: vec4<u32>) -> vec4<f32> {
    let xz = unpack2x16snorm(texel.g);
    return vec4<f32>(bitcast<f32>(texel.r), xz.x, sqrt(max(1.0 - dot(xz, xz), 0.0)), xz.y);
}

// The drawn ground at world `xz`: its height (x) and normal (yzw). The
// cell's corners, over the mesher's two triangles, split from the (x + 1,
// z) corner to the (x, z + 1) one - the corners' normals too, as the
// rasterizer interpolates the terrain mesh's across its triangles, so a
// blade reads the light the ground beside it has. Past the edge, the
// edge's.
fn ground_point(xz: vec2<f32>) -> vec4<f32> {
    let last = grass.frame.z - 1.0;
    let g = clamp((xz + vec2<f32>(grass.frame.x)) / grass.frame.y, vec2<f32>(0.0), vec2<f32>(last));
    let c = min(floor(g), vec2<f32>(last - 1.0));
    let f = g - c;
    let i = vec2<i32>(c);
    let tl = ground_vertex(textureLoad(height_map, i, 0));
    let tr = ground_vertex(textureLoad(height_map, i + vec2<i32>(1, 0), 0));
    let bl = ground_vertex(textureLoad(height_map, i + vec2<i32>(0, 1), 0));
    let br = ground_vertex(textureLoad(height_map, i + vec2<i32>(1, 1), 0));
    var point: vec4<f32>;
    if f.x + f.y <= 1.0 {
        point = tl + (tr - tl) * f.x + (bl - tl) * f.y;
    } else {
        point = br + (bl - br) * (1.0 - f.x) + (tr - br) * (1.0 - f.y);
    }
    return vec4<f32>(point.x, normalize(point.yzw));
}

// Two numbers in [0, 1) for `p`: David Hoskins' sine-free hash.
fn hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

// The layout of a tile `side` metres across turned and mirrored one of eight
// ways.
fn tile_layout(at: vec2<f32>, side: f32, which: u32) -> vec2<f32> {
    var p = at;
    if (which & 1u) != 0u {
        p.x = side - p.x;
    }
    if (which & 2u) != 0u {
        p.y = side - p.y;
    }
    if (which & 4u) != 0u {
        p = p.yx;
    }
    return p;
}

// What the ground at a point gives whatever grows on it: how thickly grass
// grows there before its clumps, the splat weights and their sum, how open the
// cover is, and how open the sky (#1685).
struct Growing {
    density: f32,
    weights: vec4<f32>,
    weight_sum: f32,
    cover: f32,
    open: f32,
};

// How soon growth ends by a wall under its roof.
const BY_A_WALL: f32 = 20.0;

// How thinly buildings, roads and water let anything grow at `uv` of the
// ground, under a sky `open`. A wall stands between two texels of the cover,
// and what those give behind it would grow through a house's floor (#2174):
// where the cover thins under a roof, nothing grows.
fn cover_at(uv: vec2<f32>, open: f32) -> f32 {
    let cover = textureSampleLevel(cover_map, cover_sampler, uv, 0.0).r;
    return cover * saturate(1.0 - BY_A_WALL * (1.0 - open) * (1.0 - cover));
}

// How open the sky is over `uv` of the ground: under a roof what falls does
// not reach it (#1685), as on the ground.
fn open_at(uv: vec2<f32>) -> f32 {
    return 1.0 - textureSampleLevel(weight_map, weight_sampler, uv, 1, 0.0).r;
}

// What the ground at world `at` grows, its upward normal `up`: the layers'
// densities by their weights, sampled where the ground's shader samples them;
// none under a building, a road or water, past the ground's edge, or among the
// loose stone of a slope, which the ground paints there.
fn growing_at(at: vec2<f32>, up: f32) -> Growing {
    let uv = (at + vec2<f32>(grass.frame.x)) / (2.0 * grass.frame.x);
    let inside = select(0.0, 1.0, all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0)));
    let weights = textureSampleLevel(weight_map, weight_sampler, uv, 0, 0.0);
    let open = open_at(uv);
    let cover = cover_at(uv, open);
    let weight_sum = max(dot(weights, vec4<f32>(1.0)), 1.0e-3);
    let density = dot(weights, grass.layer_density) / weight_sum * cover * inside
        * (1.0 - scree_at(at, up));
    return Growing(density, weights, weight_sum, cover, open);
}

// The weather on the ground at world `at`, height `ground`, normal `up`, under
// a sky `open` (#1683), as the ground's shader reads it: how wet (x), how much
// snow has settled (y) and how much of a puddle stands there (z).
fn weather_at(at: vec2<f32>, ground: f32, up: f32, open: f32) -> vec3<f32> {
    let wet = grass.weather.x * open;
    let snow = grass.weather.y * open;
    if snow <= 0.0 && wet <= 0.0 {
        return vec3<f32>(0.0);
    }
    return vec3<f32>(
        wet,
        snow_settled(at, ground, up, snow, grass.weather.z, grass.weather.w),
        puddle_at(at, up, wet),
    );
}

// How the bodies standing about press what grows at world `at`, on ground
// `ground` high: aside (xy, a share of its height) and down (z). Flat under
// most of a body, leaning less toward its reach; and not at all under a body
// whose underside is clear of the grass (a plane, a jump).
fn pressed(at: vec2<f32>, ground: f32) -> vec3<f32> {
    var aside = vec2<f32>(0.0);
    var down = 0.0;
    for (var i = 0; i < i32(textureDimensions(bender_map).x); i = i + 1) {
        let body = textureLoad(bender_map, vec2<i32>(i, 0), 0);
        if body.w <= 0.0 {
            break;
        }
        let away = at - body.xz;
        let gap = length(away);
        let low = 1.0 - smoothstep(0.3, 1.0, body.y - ground);
        let push = (1.0 - smoothstep(0.7 * body.w, body.w, gap)) * low;
        aside = aside + away / max(gap, 1.0e-3) * push;
        down = max(down, push);
    }
    return vec3<f32>(aside, down);
}

// --- Flowers (#2163) --------------------------------------------------------
// Within the reach of `grass.shape.z` the flowers are plants of their own
// (`flower.wesl`) and the blades that flower are plain grass; past it those
// blades carry the flowers' colours in their tips. Each plant, and each such
// blade, hands over at a distance of its own.

// Where the first hand over and the last, as shares of the reach (the first
// `flowers::HAND_FROM`), and from which share of its own distance a plant
// fades.
const HAND_FROM: f32 = 0.66;
const HAND_TO: f32 = 1.0;
const HAND_SOFT: f32 = 0.7;
// This share of a world's blades gives way to plants all the way out: more
// flowers than that, and the plants are as many as a meadow holds. The blades
// past it take their colours that much nearer (`MORE_NEARER`), so a field set
// to flower all over does.
const GIVES_WAY: f32 = 0.06;
const MORE_NEARER: f32 = 2.2;

// How far a flower whose own number is `own` (0 to 1) has handed over at
// `distance` metres: 0 a plant, 1 a blade's tip.
fn handed_over(own: f32, distance: f32) -> f32 {
    let until = grass.shape.z * mix(HAND_FROM, HAND_TO, own);
    return smoothstep(HAND_SOFT * until, until, distance);
}

// The drifts: each of a world's flower colours has a field of its own, two
// noises laid over each other, this far from one thick place to the next (m);
// where one field stands over the others its flower grows, thickly where it
// stands high. Plants near an edge take a side by a number of their own
// (`DRIFT_RAGGED`), and `STRAYS` of them any side at all. `flowers::drift`
// holds the same.
const DRIFT_M: f32 = 6.5;
const DRIFT_FINE_M: f32 = 2.3;
const DRIFT_RAGGED: f32 = 0.16;
const DRIFT_FROM: f32 = 0.46;
const DRIFT_FULL: f32 = 0.74;
const DRIFT_THIN: f32 = 0.16;
const STRAYS: f32 = 0.10;

// Which of the world's `count` flower colours a flower at world `xz` takes (x)
// and how thickly flowers grow there, a share of the thickest (y); `own` are
// two numbers of the flower's own.
fn flower_drift(xz: vec2<f32>, count: i32, own: vec2<f32>) -> vec2<f32> {
    let turned = vec2<f32>(0.8 * xz.x - 0.6 * xz.y, 0.6 * xz.x + 0.8 * xz.y);
    var colour = 0.0;
    var most = -1.0;
    var thick = 0.0;
    for (var i = 0; i < count; i = i + 1) {
        let k = f32(i);
        let at = turned + vec2<f32>(37.7 * k + grass.shape.w, 91.3 * k - 0.7 * grass.shape.w);
        let n = value_noise(at / DRIFT_M) * 0.68 + value_noise(at / DRIFT_FINE_M) * 0.32;
        let drawn = n + DRIFT_RAGGED * (fract(own.x * 13.0 + 0.37 * k) - 0.5);
        if drawn > most {
            most = drawn;
            colour = k;
        }
        thick = max(thick, n);
    }
    if own.y < STRAYS {
        colour = min(floor(own.y / STRAYS * f32(count)), f32(count - 1));
    }
    return vec2<f32>(colour, mix(DRIFT_THIN, 1.0, smoothstep(DRIFT_FROM, DRIFT_FULL, thick)));
}
