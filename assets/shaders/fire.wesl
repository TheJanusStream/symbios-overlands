// Fire (`world_builder::particles::fire`): standing flames, the smoke over
// them and the embers they let go, each a quad cut from a flame book
// (`symbios_texture::fire_book`) or, for an ember, from nothing.
//
// A book is a sheet of moments of one real, if small, simulated fire, stored
// as heat in one channel a seed. The colour is given here, so one book burns
// any hue, and the light a flame gives is not held to what a picture holds.
//
// A flame stands on its foot and turns about the upright only, so it never
// tips over as a camera climbs. Seen from high up such a card would thin to a
// line; it leans back instead, by three quarters of how far the eye has
// climbed, and from an aircraft it is still a flame. All of that is worked out
// here from the time, the eye and one packed number an instance (`MeshTag`),
// so a burning flame costs the CPU nothing.
//
// Light and cover together (premultiplied): a flame that only added light is
// lost before a bright wall, one that only covered would not shine.
//
// WebGL2-safe: one uniform block, one texture, no depth read.

import bevy_pbr::render::{
    mesh_functions::{get_tag, get_world_from_local},
    mesh_view_bindings::{view, globals, lights},
    mesh_view_types,
    view_transformations::position_world_to_clip,
};
@if(DISTANCE_FOG)
import bevy_pbr::render::{
    mesh_view_bindings::fog,
    fog::{linear_fog, exponential_fog, exponential_squared_fog, atmospheric_fog},
};

struct FireUniforms {
    // The flame's three colours, linear, rim to heart. Their `w`: how bright
    // (over 1 is over white), how much it covers, and what is drawn - one of
    // the kinds below.
    rim: vec4<f32>,
    body: vec4<f32>,
    heart: vec4<f32>,
    // The book: its columns, rows and moments, and moments a second.
    book: vec4<f32>,
    // xy: half a texel, as a share of a cell. zw: the wind (m/s) along world
    // x and z.
    cell: vec4<f32>,
    // The sky's light, linear, as it is drawn.
    sky: vec4<f32>,
    // Smoke: what it is lit as and how thick it is, new and old.
    start: vec4<f32>,
    end: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> fire: FireUniforms;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var pages: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var pages_sampler: sampler;

// The kinds, as `fire.rs` writes them.
const UPRIGHT: f32 = 0.0;
const JET: f32 = 1.0;
const SMOKE: f32 = 2.0;
const EMBER: f32 = 3.0;

// How much of the eye's climb over level a flame leans back by, what it takes
// before it begins (radians), and the most it leans: at the most, a flame seen
// from straight above still shows four fifths of its height.
const LEAN: f32 = 0.75;
const LEAN_FROM: f32 = 0.2;
const LEAN_MOST: f32 = 0.95;
// How far a flame's tip is carried by a wind of 1 m/s, as a share of its
// height, and the furthest any wind carries it.
const BEND: f32 = 0.045;
const BEND_MOST: f32 = 0.35;
// A flame thins out as the eye comes this near, in its own widths, so that
// walking through a fire is not walking through a picture of one.
const NEAR_FADE: vec2<f32> = vec2<f32>(0.2, 0.7);
// A puff fills about two thirds of its cell.
const PUFF_FILL: f32 = 1.5;
// How much of its quad's width a mote of an ember is.
const MOTE_FILL: f32 = 0.5;
// An ember is drawn at least this many pixels across, fainter by as much as it
// was widened.
const EMBER_PIXELS: f32 = 1.4;

struct Vertex {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) world: vec3<f32>,
    // The two moments' cells: xy the one, zw the next.
    @location(2) cells: vec4<f32>,
    // x: how far from the first moment to the next. y: how bright this one
    // is. z: a puff's or an ember's age, 0 to 1. w: an ember's length in its
    // own widths.
    @location(3) look: vec4<f32>,
    // Which channel holds this flame's seed.
    @location(4) seed: vec4<f32>,
};

fn cell_of(moment: f32) -> vec2<f32> {
    let row = floor((moment + 0.5) / fire.book.x);
    return vec2<f32>(moment - row * fire.book.x, row);
}

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let kind = fire.heart.w;
    let tag = get_tag(v.instance);
    let m = get_world_from_local(v.instance);
    let origin = m[3].xyz;
    // An orthographic projection's last column is (.., 1): its lines of sight
    // are parallel, and its eye stands nowhere near.
    let orthographic = view.clip_from_view[3].w == 1.0;
    let back = view.world_from_view[2].xyz;
    let offset = view.world_position - origin;
    let dist = select(max(length(offset), 1.0e-4), 1.0e6, orthographic);
    let to_eye = select(offset / max(length(offset), 1.0e-4), back, orthographic);

    var uv = v.uv;
    var at = origin;
    if kind < 1.5 {
        // A standing flame. The tag, as `fire.rs` packs it: where in the loop
        // it starts, its seed's channel, mirrored or not, its own pace and
        // brightness.
        let phase = f32(tag & 255u) / 256.0;
        let channel = (tag >> 8u) & 3u;
        let pace = 0.86 + 0.28 * f32((tag >> 11u) & 31u) / 31.0;
        let bright = 0.88 + 0.24 * f32((tag >> 16u) & 15u) / 15.0;
        if ((tag >> 10u) & 1u) == 1u {
            uv.x = 1.0 - uv.x;
        }
        let width = length(m[0].xyz);
        let height = length(m[1].xyz);

        // Up is the world's, or a jet's own.
        let up = select(vec3<f32>(0.0, 1.0, 0.0), m[1].xyz / max(height, 1.0e-6), kind > 0.5);
        var right = cross(up, to_eye);
        if length(right) < 0.02 {
            right = view.world_from_view[0].xyz;
            right = right - up * dot(right, up);
        }
        right = normalize(right + vec3<f32>(1.0e-6, 0.0, 0.0));
        let toward = cross(right, up);
        let climb = asin(clamp(dot(to_eye, up), -1.0, 1.0));
        let lean = sign(climb) * clamp((abs(climb) - LEAN_FROM) * LEAN, 0.0, LEAN_MOST);
        let along = up * cos(lean) - toward * sin(lean);

        let x = v.uv.x - 0.5;
        let y = 1.0 - v.uv.y;
        let speed = length(fire.cell.zw);
        let blown = fire.cell.zw / max(speed, 1.0e-4) * min(speed * BEND, BEND_MOST);
        // A pressed flame gives less to the wind than a loose one.
        let give = select(1.0, 0.3, kind > 0.5) * y * y * height;
        at = origin + right * (x * width) + along * (y * height)
            + vec3<f32>(blown.x, 0.0, blown.y) * give;

        let moment = fract(globals.time * fire.book.w * pace / fire.book.z + phase)
            * fire.book.z;
        let first = min(floor(moment), fire.book.z - 1.0);
        let next = select(first + 1.0, 0.0, first + 1.5 > fire.book.z);
        out.cells = vec4<f32>(cell_of(first), cell_of(next));
        let near = smoothstep(NEAR_FADE.x, NEAR_FADE.y, dist / max(width, 1.0e-4));
        out.look = vec4<f32>(moment - first, bright * near, 0.0, 1.0);
        out.seed = vec4<f32>(
            select(0.0, 1.0, channel == 0u),
            select(0.0, 1.0, channel == 1u),
            select(0.0, 1.0, channel == 2u),
            select(0.0, 1.0, channel == 3u),
        );
    } else {
        // A puff or an ember, moved and turned to the eye by the CPU
        // (`tick.rs`). The tag: its age, its roll, mirrored or not, and a
        // number of its own.
        let age = f32(tag & 4095u) / 4095.0;
        let own = f32((tag >> 23u) & 255u) / 255.0;
        var corner = vec2<f32>(v.uv.x - 0.5, 0.5 - v.uv.y);
        out.seed = vec4<f32>(0.0);
        if kind < 2.5 {
            let roll = f32((tag >> 12u) & 1023u) / 1024.0 * 6.2831853;
            if ((tag >> 22u) & 1u) == 1u {
                uv.x = 1.0 - uv.x;
            }
            let c = cos(roll);
            let s = sin(roll);
            corner = vec2<f32>(corner.x * c - corner.y * s, corner.x * s + corner.y * c)
                * PUFF_FILL;
            at = origin + m[0].xyz * corner.x + m[1].xyz * corner.y;
            let moment = age * (fire.book.z - 1.0);
            let first = min(floor(moment), fire.book.z - 1.0);
            let next = min(first + 1.0, fire.book.z - 1.0);
            out.cells = vec4<f32>(cell_of(first), cell_of(next));
            let near = smoothstep(0.1, 0.6, dist / max(length(m[0].xyz), 1.0e-4));
            out.look = vec4<f32>(moment - first, near, age, 1.0);
        } else {
            let pixel = 2.0 / (view.clip_from_view[1][1] * view.viewport.w)
                * select(dist, 1.0, orthographic);
            // The mote is the middle of its quad, which a client without the
            // books fills with a star; its trail is all it is longer than wide.
            let quad = max(length(m[0].xyz), 1.0e-6);
            let across = quad * MOTE_FILL;
            let drawn = max(across, pixel * EMBER_PIXELS);
            let long = drawn + max(length(m[1].xyz) - quad, 0.0);
            at = origin + m[0].xyz / quad * (drawn * corner.x)
                + m[1].xyz / max(length(m[1].xyz), 1.0e-6) * (long * corner.y);
            // It glows and dulls as it tumbles, each at its own beat.
            let beat = 0.75 + 0.25 * sin(globals.time * (9.0 + 11.0 * own) + own * 40.0);
            out.cells = vec4<f32>(0.0);
            out.look = vec4<f32>(0.0, beat * across / drawn, age, long / drawn);
        }
    }
    out.uv = uv;
    out.world = at;
    out.position = position_world_to_clip(at);
    return out;
}

fn page(cell: vec2<f32>, uv: vec2<f32>) -> vec4<f32> {
    let inside = clamp(uv, fire.cell.xy, vec2<f32>(1.0) - fire.cell.xy);
    return textureSample(pages, pages_sampler, (cell + inside) / fire.book.xy);
}

// A heat's colour: `FlameColours::paint` of the texture crate, which is where
// the numbers come from. Premultiplied, its cover in `a`.
fn paint(heat: f32) -> vec4<f32> {
    let cool = mix(fire.rim.rgb, fire.body.rgb, smoothstep(0.08, 0.45, heat));
    let hue = mix(cool, fire.heart.rgb, smoothstep(0.45, 0.85, heat));
    let shine = smoothstep(0.02, 0.26, heat);
    return vec4<f32>(hue * shine * fire.rim.w, shine * fire.body.w);
}

// What the room's distance fog leaves of a light and adds in its place, for a
// colour already multiplied by its cover: the fog between the eye and a hole in
// a flame is the background's own. Without the sun's glow in the haze, which
// Bevy's fog reads the shadow map for.
fn fogged(lit: vec4<f32>, world: vec3<f32>) -> vec4<f32> {
    @if(DISTANCE_FOG) {
        let distance = length(world - view.world_position);
        let none = vec3<f32>(0.0);
        let black = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        let white = vec4<f32>(1.0);
        var over = none;
        var through = vec3<f32>(1.0);
        if fog.mode == mesh_view_types::FOG_MODE_LINEAR {
            over = linear_fog(fog, black, distance, none).rgb;
            through = linear_fog(fog, white, distance, none).rgb - over;
        } else if fog.mode == mesh_view_types::FOG_MODE_EXPONENTIAL {
            over = exponential_fog(fog, black, distance, none).rgb;
            through = exponential_fog(fog, white, distance, none).rgb - over;
        } else if fog.mode == mesh_view_types::FOG_MODE_EXPONENTIAL_SQUARED {
            over = exponential_squared_fog(fog, black, distance, none).rgb;
            through = exponential_squared_fog(fog, white, distance, none).rgb - over;
        } else if fog.mode == mesh_view_types::FOG_MODE_ATMOSPHERIC {
            over = atmospheric_fog(fog, black, distance, none).rgb;
            through = atmospheric_fog(fog, white, distance, none).rgb - over;
        }
        return vec4<f32>(lit.rgb * through + over * lit.a, lit.a);
    }
    return lit;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let kind = fire.heart.w;
    // Read before any branch: a sample's level of detail needs its
    // neighbours' samples.
    let first = page(in.cells.xy, in.uv);
    let next = page(in.cells.zw, in.uv);
    let shown = mix(first, next, clamp(in.look.x, 0.0, 1.0));
    let age = in.look.z;

    var lit = vec4<f32>(0.0);
    if kind < 1.5 {
        lit = paint(dot(shown, in.seed)) * in.look.y;
    } else if kind < 2.5 {
        // Smoke: red is its light from above, green its light from below, alpha
        // how thick it is. The fire under it lights it while it is low; the sky
        // and the sun or the moon light it all the way up.
        var key = vec3<f32>(0.0);
        if lights.n_directional_lights > 0u {
            key = lights.directional_lights[0].color.rgb * view.exposure;
        }
        let above = fire.sky.rgb * (0.35 + 1.1 * shown.r + 0.35 * shown.g)
            + key * (0.05 + 0.30 * shown.r);
        let below = fire.body.rgb * fire.rim.w * exp(-3.4 * age) * (0.3 + 0.7 * shown.g);
        let albedo = mix(fire.start.rgb, fire.end.rgb, age);
        let thick = shown.a * mix(fire.start.a, fire.end.a, age)
            * min(1.0, age * 7.0) * pow(max(1.0 - age, 0.0), 0.8) * in.look.y;
        lit = vec4<f32>((albedo * above + below * 0.14) * thick, thick);
    } else {
        // An ember: a rounded streak, brightest at its leading end.
        let half_width = abs(in.uv.x * 2.0 - 1.0);
        let along = in.uv.y * 2.0 - 1.0;
        let past = max(abs(along) * in.look.w - (in.look.w - 1.0), 0.0);
        let shape = (1.0 - smoothstep(0.3, 1.0, length(vec2<f32>(half_width, past))))
            * (0.65 - 0.35 * along);
        let cool = mix(fire.heart.rgb, fire.body.rgb, smoothstep(0.0, 0.4, age));
        let hue = mix(cool, fire.rim.rgb, smoothstep(0.4, 1.0, age));
        let glow = shape * in.look.y * (1.0 - smoothstep(0.6, 1.0, age));
        lit = vec4<f32>(hue * fire.rim.w, fire.body.w) * glow;
    }
    return fogged(lit, in.world);
}
