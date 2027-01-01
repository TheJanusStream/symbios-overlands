// The water: its vertices where the sea is a sheet that moves, and its colour
// everywhere.
//
//   1. **The waves** (#2161) are six Gerstner waves, worked out in
//      `src/water/waves.rs` and handed over as uniforms, so that what floats
//      rides the water that is drawn. `waves_at` answers for a place at rest:
//      how far its water is from there, and how it slopes.
//   2. **The chart** (`src/water/chart.rs`) says of every place how deep the
//      water is, how far off the shore lies, how much room the wind has there
//      and how much of a beach the shore is. The waves lie down in the
//      shallows and in harbours by it, the colour goes by the depth, and the
//      surf and the foam by the shore. The water of a built piece has none:
//      it is open water to all of this, and its colour goes by the angle.
//   3. **The sheet**: the sea's mesh is a grid that lies round the eye, close
//      by its middle and wide at its rim, wherever the eye is and whichever
//      camera draws it. Its vertices are moved by the waves, each wave as far
//      out as the grid is fine enough to show it; past that the normals alone
//      show it, which every pixel works out for itself. Lakes and rivers lie
//      flat and have the normals.
//   4. **On a slope** the waves are read across the world's plane, so the
//      pattern stands still under a tilt, and turned with the surface's basis.
//      `flow_amount` turns the look from a sea's (0) to a river's (1): the
//      detail runs downhill, by how steep it is.
//   5. A two-scale scrolling detail noise (near and far tiles, blended by the
//      distance) lays fine ripples over the waves.
//   6. **Fresnel** (Schlick) drives both the reflection's strength and the
//      final alpha. What it reflects is the sky (#1672): the same colour the
//      sky shader draws toward the reflected ray, `sky_common::sky_toward`.
//   7. Light through the crests, foam, and a sharp glitter of the sun lie over
//      the PBR lighting.
//   8. Rain rings the water near the eye (#1683): a ring for each drop, as
//      many as the rain is heavy (`rain_rings`), out to 15 m and gone by 40 m.
//
// All tunable values flow through the `WaterUniforms` block bound at slot
// 100 - authored on `pds::WaterSurface` (per water body) and
// `pds::Environment` (room-wide, as drawn at the room's hour and under its
// weather: `drawn_environment`).

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing, calculate_F0},
    pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT,
    pbr_ambient::ambient_light,
    mesh_view_bindings::{globals, view, lights},
    mesh_functions,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    view_transformations,
};
// Shoreline foam reads the opaque DEPTH prepass (camera-side
// `DepthPrepass`) to find how far the bottom sits behind the water.
// `prepass::utils::prepass_depth` only exists under `@if(DEPTH_PREPASS)`,
// so every call is guarded by that flag.
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils as prepass_utils;
// The water round an eye that is under it is its fog (`src/water/below.rs`).
@if(DISTANCE_FOG)
import bevy_pbr::render::mesh_view_bindings::fog;
import super::sky_common::{sky_toward, far_air};

// The key light at which the glitter and the foam, drawn over the lit
// colour, are at their full strength: the luminance of a white light of
// 4,000 lux - the sky's moon threshold - at the camera's exposure (Bevy's
// default, 9.7 EV100: 4,000 lx times about 0.001). A light under it - a
// low sun, the moon (#1677), a night room's light, and a daylight sun
// that is dim and deeply tinted at once - gives them that share of their
// strength.
const DAYLIGHT_KEY: f32 = 4.0;
// The least of that share: a white crest is never wholly black.
const NIGHT_KEY_SHARE: f32 = 0.06;

// Metres from the eye at which the sea begins to go into the sky for good,
// and has gone (`config::terrain::far::GONE_FROM`, `GONE_BY`: a test holds
// the two together).
const FAR_GONE_FROM: f32 = 2600.0;
const FAR_GONE_BY: f32 = 5400.0;

// The wakes (`src/interaction/wake.rs`; a test holds each to its own): how many
// parts of them one water draws, what a part is, the wavelength and the decay
// radius of a water's record at which they are as they are (m), how their arms
// go out to the sides, and how fast a ring runs.
const WAKE_PARTS_MAX: u32 = 64u;
const WAKE_LAST_LINE: f32 = 1.0;
const WAKE_RING: f32 = 2.0;
const WAKE_WAVES_AS_THEY_ARE: f32 = 3.0;
const WAKE_LASTS_AS_IT_DOES: f32 = 4.0;
const ARMS_SPREAD: f32 = 0.35;
const ARMS_SPREAD_MOST: f32 = 2.0;
const ARMS_TIRE_S: f32 = 4.0;
const RING_RUNS: f32 = 0.8;

// As in `src/water/waves.rs` (a test holds each to its own): how many waves
// there are, how long their clock runs (s), how many of its lengths of open
// water a wave needs, how the depth holds it down, and the most of the depth
// all of them may rise by.
const WAVES: u32 = 6u;
const WAVE_ROUND_S: f32 = 3600.0;
const WAVE_ROOM: f32 = 12.0;
const WAVE_FEELS: f32 = 0.8;
const WAVE_DEPTH_SHARE: f32 = 0.4;

// The surf (#2161): how far off the shore it begins (m), how far apart its
// breakers run and how long after one another (s; a whole number of times into
// the waves' clock), the open water it takes to raise any and the open water
// that raises the most (m), and how high the highest stand (m).
const SURF_FROM: f32 = 34.0;
const SURF_APART: f32 = 11.0;
const SURF_PERIOD: f32 = 7.2;
const SURF_ROOM: vec2<f32> = vec2<f32>(20.0, 100.0);
const SURF_HEIGHT: f32 = 0.34;
// What foam is white by (linear).
const FOAM_COLOR: vec3<f32> = vec3<f32>(0.78, 0.82, 0.87);
// How far up and down the water's edge goes with them (m), and on the
// stillest pond.
const SWASH: f32 = 0.17;
const SWASH_LEAST: f32 = 0.015;

// One line of a trail, from a point the bow was at to the one before it, or
// one ring (`water::WakePart`).
struct WakePart {
    // The newer point and the older; a ring's middle, and how wide it began.
    line: vec4<f32>,
    // How old the two are, how old a trail gets, and what this is.
    when: vec4<f32>,
    // How high the bow's wave was at the two, and how fast the bow.
    push: vec4<f32>,
    // How white the water was at the two, half as wide as the body, and how
    // sharply the line bends (1/m), from x toward z.
    foam: vec4<f32>,
};

// The wakes on one water: their parts, the box round them all (least x and z,
// most x and z), how many parts there are, and what the record says of them.
struct WakeBlock {
    parts: array<WakePart, WAKE_PARTS_MAX>,
    around: vec4<f32>,
    count: u32,
    strength: f32,
    wavelength: f32,
    decay_radius: f32,
};

struct WaterUniforms {
    shallow_color: vec4<f32>,
    deep_color: vec4<f32>,
    scatter_color: vec4<f32>,  // rgb; a: from where on the far air lies on it (m), 0 nowhere
    sun_dir: vec4<f32>,        // unit toward-sun, CPU-patched; xyz used
    // The sky the water reflects (#1672), as the sky shader is given it:
    // the colour overhead (linear rgb) and its `look` (x the haze's depth
    // straight up, w the horizon's distance), CPU-patched with `sun_dir`.
    sky_zenith: vec4<f32>,
    sky_look: vec4<f32>,
    wave_direction: vec2<f32>,
    wave_scale: f32,
    wave_speed: f32,
    wave_choppiness: f32,
    roughness: f32,
    metallic: f32,
    reflectance: f32,
    foam_amount: f32,
    normal_scale_near: f32,
    normal_scale_far: f32,
    sun_glitter: f32,
    shore_foam_width: f32,
    flow_amount: f32,
    wakes: WakeBlock,
    // How hard it rains on the water (#1683), 0 to 1.
    rain: f32,
    // How far the waves' clock runs ahead of the shader's (s).
    tide: f32,
    // How strong the surf is, 0 to 1.
    surf: f32,
    // Each wave: where it runs times its wavenumber, how fast its phase goes
    // round and where that stands at the clock's zero; and how high it is, how
    // far it carries the water to and fro, and its wavenumber.
    waves_run: array<vec4<f32>, WAVES>,
    waves_shape: array<vec4<f32>, WAVES>,
    // The chart: one over its span along x and z (1/m), and in z whether this
    // water is on it.
    chart: vec4<f32>,
    // The sheet round the eye: half the water's sides (m), how far the sheet
    // reaches (m), and how many cells it has from its middle to its rim; 0 for
    // water that lies as its mesh does.
    sheet: vec4<f32>,
    // In x 1 where the world is seen in it (`mirror_texture`).
    mirror: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> water_uniforms: WaterUniforms;
// The chart (`src/water/chart.rs`): the depth, the way to the shore, the open
// water (all m) and how much of a beach the shore is.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var chart_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var chart_sampler: sampler;

// The world as it is seen in this water, where it is the mirror
// (`water::mirror`): drawn from as far under it as the eye is over it, and
// standing on its head.
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var mirror_texture: texture_2d<f32>;

// ---------------------------------------------------------------------------
// The chart, the clock and the waves
// ---------------------------------------------------------------------------

// Water that is on no chart is the open sea, and so is what lies past the
// chart's edge, from this far out on (m).
const OPEN_SEA: vec4<f32> = vec4<f32>(60.0, 120.0, 300.0, 0.0);
const OPEN_PAST: f32 = 160.0;

// What the chart says of world `xz`.
fn sounding(xz: vec2<f32>) -> vec4<f32> {
    if water_uniforms.chart.z <= 0.0 {
        return OPEN_SEA;
    }
    let at = xz * water_uniforms.chart.xy;
    let past = max(abs(at) - vec2<f32>(0.5), vec2<f32>(0.0)) / water_uniforms.chart.xy;
    return mix(
        textureSampleLevel(chart_texture, chart_sampler, at + vec2<f32>(0.5), 0.0),
        OPEN_SEA,
        smoothstep(0.0, OPEN_PAST, max(past.x, past.y)),
    );
}

// The waves' clock (s): everybody's, not the time since this game began.
fn wave_clock() -> f32 {
    let now = globals.time + water_uniforms.tide;
    return now - WAVE_ROUND_S * floor(now / WAVE_ROUND_S);
}

struct Sea {
    // How far the water is from where it rests.
    moved: vec3<f32>,
    // How that changes along x and along z.
    d_dx: vec3<f32>,
    d_dz: vec3<f32>,
    // How far it is folded together: 1 where a crest stands on its point.
    fold: f32,
    // How high the waves here may rise.
    most: f32,
};

// The waves over world `rest` at `clock`, where the chart says `sea`: Rust's
// `Waves::moved`, wave for wave. Those shorter than some four times `apart`
// (m) - what lies between two vertices, or two pixels - are left out.
fn waves_at(rest: vec2<f32>, clock: f32, sea: vec4<f32>, apart: f32) -> Sea {
    var out = Sea(vec3<f32>(0.0), vec3<f32>(0.0), vec3<f32>(0.0), 0.0, 0.0);
    for (var i = 0u; i < WAVES; i = i + 1u) {
        let run = water_uniforms.waves_run[i];
        let shape = water_uniforms.waves_shape[i];
        let k = max(shape.z, 1.0e-4);
        let room = clamp(sea.z * k / (WAVE_ROOM * 6.2831853), 0.0, 1.0);
        let deep = clamp(sea.x * k * WAVE_FEELS, 0.0, 1.0);
        let share = room * deep;
        out.most = out.most + shape.x * share;
        let shown = share * (1.0 - smoothstep(0.7, 1.5, apart * k));
        if shown <= 0.0 {
            continue;
        }
        let height = shape.x * shown;
        let reach = shape.y * shown;
        let phase = dot(run.xy, rest) - run.z * clock + run.w;
        let c = cos(phase);
        let s = sin(phase);
        let d = run.xy / k;
        out.moved = out.moved + vec3<f32>(d.x * reach * c, height * s, d.y * reach * c);
        let turning = vec3<f32>(-d.x * reach * s, height * c, -d.y * reach * s);
        out.d_dx = out.d_dx + run.x * turning;
        out.d_dz = out.d_dz + run.y * turning;
        out.fold = out.fold + k * reach * s;
    }
    let held = min(1.0, max(sea.x, 0.0) * WAVE_DEPTH_SHARE / max(out.most, 1.0e-4));
    out.moved = out.moved * held;
    out.d_dx = out.d_dx * held;
    out.d_dz = out.d_dz * held;
    out.fold = out.fold * held;
    out.most = out.most * held;
    return out;
}

// ---------------------------------------------------------------------------
// Surface basis
// ---------------------------------------------------------------------------

// Build a (tangent, normal, bitangent) right-handed frame for the surface
// at this fragment. Tangent is derived from the projection of world X onto
// the surface plane, falling back to projected world Z when the surface is
// near-vertical (so the projection of X collapses). For flat water (normal
// ≈ Y) this picks tangent = X and bitangent = Z, exactly matching the
// previous world-XZ parameterisation - flat-water visuals stay
// pixel-identical to the pre-rework shader.
//
// Returned matrix has tangent in column 0, normal in column 1, bitangent
// in column 2: `world_v = basis * local_v`, where local_v is in the
// `(t, n, b)` frame.
fn build_surface_basis(normal: vec3<f32>) -> mat3x3<f32> {
    // Tangent ≈ projection of world X onto the surface, normalised.
    let proj_x = vec3<f32>(1.0, 0.0, 0.0) - normal * normal.x;
    let proj_x_len = length(proj_x);
    var tangent: vec3<f32>;
    if proj_x_len > 1e-3 {
        tangent = proj_x / proj_x_len;
    } else {
        // Surface normal is too close to world X - fall back to projecting
        // world Z. This branch only fires for surfaces tilted past ~88°.
        let proj_z = vec3<f32>(0.0, 0.0, 1.0) - normal * normal.z;
        tangent = normalize(proj_z);
    }
    // `cross(tangent, normal)` (not `cross(normal, tangent)`) so flat water
    // produces bitangent = +Z to match the legacy `pos.z` convention.
    let bitangent = normalize(cross(tangent, normal));
    return mat3x3<f32>(tangent, normal, bitangent);
}

// ---------------------------------------------------------------------------
// Gradient noise for detail normals + foam breakup
// ---------------------------------------------------------------------------

// PCG2D bitwise integer hash (Jarzynski & Olano, "Hash Functions for GPU
// Rendering", JCGT 2020 §4.4) collapsed to a u32 → unit-f32 output. Used
// strictly via `gradient_noise`'s `floor(p)`, so every input here is an
// integer-valued float in a small range; converting to u32 and running
// the lattice through real bit-mixing decorrelates adjacent cells fully.
//
// Earlier float-domain iterations all eventually banded:
//   1. `fract(p * 123.34, 456.21) + dot(...)` - 123.34 = 6167/50, so
//      `fract(i.x * 123.34)` had period 50, planting a rigid 50×100 grid
//      across the water. Denser near-tile scaling tiled that grid thicker
//      into view, producing the diagonal bands.
//   2. `fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453)` - with
//      integer `p` above ~100, the argument to sin() exceeds ~10⁴ and
//      f32 argument-reduction quantises runs of adjacent cells onto
//      identical hash values, reading as hard-edged square splotches.
//   3. David Hoskins' "hash without sine" - `fract(vec3(p.xyx) *
//      0.1031); p3 += dot(p3, p3.yzx + 33.33); fract((p3.x + p3.y) *
//      p3.z)`. For integer-lattice inputs the drift sequence
//      `fract(k * 0.1031)` has a soft quasi-period of ~10 cells per
//      axis; the dot mixing decorrelates most adjacent cells but
//      enough residual coherence remained to read as a faint grid
//      when world cells shrank (i.e. at any non-trivial
//      `normal_scale_near`), and the grid grew denser as the tile
//      scale climbed.
//
// PCG operates entirely on u32, so there is no float-domain
// periodicity to leak through - every integer cell gets an
// independent uniform output.
//
// The `+ 32768.0` bias before `u32(...)` brings the float-domain
// lattice (which can be slightly negative at the world's edge) into
// the non-negative range u32 conversion expects, without altering
// inter-cell decorrelation - every cell still receives a distinct
// integer.
fn hash21(p: vec2<f32>) -> f32 {
    var v = vec2<u32>(u32(p.x + 32768.0), u32(p.y + 32768.0));
    v = v * 1664525u + 1013904223u;
    v.x = v.x + v.y * 1664525u;
    v.y = v.y + v.x * 1664525u;
    v = v ^ (v >> vec2<u32>(16u));
    v.x = v.x + v.y * 1664525u;
    return f32(v.x) * (1.0 / 4294967296.0);
}

// Rain on the water (#1683): drops land in cells RING_CELL apart, each cell
// struck once every RING_PERIOD at a moment of its own - and each strike
// where it falls and whether it falls drawn anew, as many strikes as the
// rain is heavy - and each drop sends out a ring that widens to RING_REACH
// and fades as it goes. Drawn larger than a real drop's, which is finer
// than a pixel at the distances the world is seen from; out to the first
// distance (m) from the eye, gone by the second.
const RING_CELL: f32 = 1.1;
const RING_PERIOD: f32 = 1.1;
const RING_REACH: f32 = 0.45;
const RING_WAVELENGTH: f32 = 0.12;
const RING_WIDTH: f32 = 0.07;
const RING_SLOPE: f32 = 1.2;
const RING_NEAR: vec2<f32> = vec2<f32>(15.0, 40.0);

// The rings' slope at world `xz` (local surface frame), time `t`, rain
// `rain`: the rise of the water along x and along z.
fn rain_rings(xz: vec2<f32>, t: f32, rain: f32) -> vec2<f32> {
    let cell = floor(xz / RING_CELL);
    let inside = xz / RING_CELL - cell;
    // A ring's centre lies in its cell's middle and it reaches RING_REACH
    // and its width past that: the cell and the three nearest the point
    // are all that can reach it.
    let toward = vec2<f32>(select(-1.0, 1.0, inside.x > 0.5), select(-1.0, 1.0, inside.y > 0.5));
    var slope = vec2<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let c = cell + vec2<f32>(f32(k & 1u), f32(k >> 1u)) * toward;
        let beat = t / RING_PERIOD + hash21(c + vec2<f32>(23.0, 7.0));
        let age = fract(beat);
        // This strike's own draws: whether it falls, and where.
        let strike = c + floor(beat) * vec2<f32>(7.0, 13.0) + vec2<f32>(101.0, 37.0);
        if hash21(strike) >= rain {
            continue;
        }
        let centre = (c + vec2<f32>(0.2)
            + 0.6 * vec2<f32>(hash21(strike + vec2<f32>(5.0, 11.0)), hash21(strike + vec2<f32>(19.0, 3.0))))
            * RING_CELL;
        let away = xz - centre;
        let r = max(length(away), 1.0e-4);
        let off = r - age * RING_REACH;
        let u = off / RING_WIDTH;
        let rise = cos(6.2831853 * off / RING_WAVELENGTH) * exp(-u * u) * (1.0 - age);
        slope = slope + away / r * rise;
    }
    return slope * RING_SLOPE;
}

// Hash a 2D integer lattice point to a unit-length 2D gradient. Polar
// form (random angle → unit vector) gives uniform distribution on the
// circle, which is what we want - the naive `(h*2-1, h2*2-1)` form is
// uniform on a square and biases gradients toward the four corner
// directions, which would reintroduce axis-aligned cell artifacts.
fn hash_grad(p: vec2<f32>) -> vec2<f32> {
    let h = hash21(p);
    let angle = h * 6.2831853;
    return vec2<f32>(cos(angle), sin(angle));
}

// Perlin-style gradient noise with quintic interpolation. Two reasons
// we chose this over the previous bilinear value noise for the detail-
// normal path:
//
//   1. Value noise's smoothstep interpolant (`f²(3−2f)`) has zero
//      derivative at f=0 and f=1, so the noise gradient *vanishes on
//      every cell edge* and peaks in cell centres. Visualised through
//      a finite-difference normal map this reads as bright/dark
//      diamond shapes inside axis-aligned cells - the "grid look"
//      that became obvious whenever `normal_scale_near` was small
//      enough that one cell covered many pixels.
//   2. Gradient noise has value zero at every corner (gradient · 0
//      offset = 0), so cell edges don't form coherent
//      bright/dark axis-aligned ridges. Combined with quintic fade
//      (C², zero 1st and 2nd derivative at boundaries) the cell
//      structure is no longer visible at any practical scale.
//
// Output is remapped to roughly [0, 1] to match the call-site
// semantics of the previous `noise2d`. The exact range of raw 2D
// gradient noise is ±√2/2 ≈ ±0.707, so we scale by 1/√2 then bias.
fn gradient_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let ga = hash_grad(i);
    let gb = hash_grad(i + vec2<f32>(1.0, 0.0));
    let gc = hash_grad(i + vec2<f32>(0.0, 1.0));
    let gd = hash_grad(i + vec2<f32>(1.0, 1.0));
    let va = dot(ga, f);
    let vb = dot(gb, f - vec2<f32>(1.0, 0.0));
    let vc = dot(gc, f - vec2<f32>(0.0, 1.0));
    let vd = dot(gd, f - vec2<f32>(1.0, 1.0));
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let raw = mix(mix(va, vb, u.x), mix(vc, vd, u.x), u.y);
    return raw * 0.7071 + 0.5;
}

// Normal perturbation from the gradient of a two-octave gradient-noise
// field. The vertical Y coefficient biases the result toward +Y so the
// combined water normal never flips horizontal (which would invert
// lighting on a flat pond). Returned in surface-local frame `(t, n, b)`
// - caller rotates to world.
//
// Each octave is sampled in a UV frame rotated by a different non-axis
// angle. Without these rotations the noise lattice aligns with world
// XZ, and even with gradient noise (no per-cell edge brightness) the
// finite-difference gradient inherits a faint axis bias visible as
// world-aligned bands at grazing angles. The two angles are chosen to
// be ~40° apart from each other and roughly 40° / 97° from world X so
// the two octaves' cell directions don't reinforce.
//
// The octave scale ratio (`OCT2_SCALE`) is a deliberately non-harmonic
// 1.937 rather than the previous 2.17. 2.17 sat very close to 13/6 ≈
// 2.1667 - a low-order rational that synchronised the two octaves
// every six base cells along the world axes, planting a soft
// equidistant-band beat pattern across the surface. 1.937 has no
// nearby simple ratio under 30, so the octaves drift across each other
// indefinitely.
//
// `footprint` is the screen-space size of one UV unit at this pixel.
// When the footprint approaches or exceeds one noise cell the
// finite-difference gradient aliases hard. We fade the gradient
// amplitude inversely to the footprint so under-sampled regions
// collapse to a flat normal rather than producing garbage derivatives.
// The coefficient is chosen so a pixel covering ~40% of a noise cell
// is already half-faded - erring on the side of too much smoothing,
// which is cheaper visually than leaving spiky residue on the
// specular lobe.
fn detail_normal(uv: vec2<f32>, footprint: f32) -> vec3<f32> {
    let fade = clamp(1.0 - footprint * 2.5, 0.0, 1.0);
    if fade < 0.01 {
        return vec3<f32>(0.0, 1.0, 0.0);
    }
    let eps = 0.05;

    // mat2x2 is column-major: columns (c, s) and (-s, c) form the
    // CCW rotation by the angle whose (cos, sin) is (c, s).
    let r1 = mat2x2<f32>(0.7648, 0.6442, -0.6442, 0.7648); // ≈ 40° CCW
    let r2 = mat2x2<f32>(-0.1288, 0.9917, -0.9917, -0.1288); // ≈ 97° CCW
    let oct2_scale = 1.937;

    let p1 = r1 * uv;
    let p2 = r2 * uv * oct2_scale;
    let dp1_x = r1 * vec2<f32>(eps, 0.0);
    let dp1_z = r1 * vec2<f32>(0.0, eps);
    let dp2_x = r2 * vec2<f32>(eps * oct2_scale, 0.0);
    let dp2_z = r2 * vec2<f32>(0.0, eps * oct2_scale);

    let v   = gradient_noise(p1)         + 0.5 * gradient_noise(p2);
    let vx  = gradient_noise(p1 + dp1_x) + 0.5 * gradient_noise(p2 + dp2_x);
    let vz  = gradient_noise(p1 + dp1_z) + 0.5 * gradient_noise(p2 + dp2_z);
    let dx = vx - v;
    let dz = vz - v;
    return normalize(vec3<f32>(-dx / eps * fade, 3.0, -dz / eps * fade));
}

// ---------------------------------------------------------------------------
// The shore: surf and swash (#2161)
// ---------------------------------------------------------------------------

// How strong the surf is over `sea`: on a beach with open water before it. A
// weak one is none: it would be a thread of foam across a harbour.
fn surf_strength(sea: vec4<f32>) -> f32 {
    let full = 1.8 * min(water_uniforms.surf, 0.55) * sea.w
        * smoothstep(SURF_ROOM.x, SURF_ROOM.y, sea.z);
    return full * smoothstep(0.2, 0.5, full);
}

// How far on the breakers are at `rest`, in breakers: a whole number at each
// one's front. Constant along the shore but for a slow bend, and running in.
fn surf_phase(rest: vec2<f32>, clock: f32, sea: vec4<f32>) -> f32 {
    return sea.y / SURF_APART + clock / SURF_PERIOD + 1.7 * gradient_noise(rest * 0.021);
}

// The breakers at `rest`: how high the water stands in them (m), and in y how
// much foam is on it. A steep front, a long back; the foam tumbles down the
// front with a ragged edge and thins out behind it. Each stands along some of
// the shore and not all of it. `pixel` is how much of it one pixel covers: of
// the water (m), and in y of the way from one breaker to the next. What is
// finer than that is drawn as it is on the whole, or it would jump from pixel
// to pixel as the eye moves (#2165).
fn surf_at(rest: vec2<f32>, clock: f32, sea: vec4<f32>, pixel: vec2<f32>) -> vec2<f32> {
    let strength = surf_strength(sea);
    if strength <= 0.01 || sea.y > SURF_FROM || sea.x < -0.4 {
        return vec2<f32>(0.0);
    }
    let phase = surf_phase(rest, clock, sea);
    let on = fract(phase);
    // Whose it is: its front as well as its back, so the next one's begins in
    // the trough between them.
    let which = floor(phase + 0.5);
    let along = gradient_noise(rest * 0.045 + vec2<f32>(which * 7.31, which * 3.17));
    let full = strength
        * smoothstep(SURF_FROM, SURF_FROM * 0.45, sea.y)
        * smoothstep(-0.1, 0.35, sea.x);
    let stands = smoothstep(0.36, 0.62, along) * full;
    let back = exp(-on * on * 45.0);
    let front = exp(-(1.0 - on) * (1.0 - on) * 170.0);
    let height = min(SURF_HEIGHT, max(sea.x, 0.0) * 0.6) * stands * max(back, front)
        * (1.0 - smoothstep(0.06, 0.25, pixel.y));
    // How far before the crest (or, under 0, behind it), and that with teeth.
    let before = select(-on, 1.0 - on, on > 0.5)
        + 0.07 * (gradient_noise(rest * 0.75 + vec2<f32>(which * 3.1, 0.0)) - 0.5)
            * (1.0 - smoothstep(0.6, 2.0, pixel.x))
        + 0.03 * (gradient_noise(rest * 2.3 + vec2<f32>(0.0, which * 5.3)) - 0.5)
            * (1.0 - smoothstep(0.2, 0.7, pixel.x));
    let tumbles = smoothstep(0.12, 0.05, before) * smoothstep(-0.14, -0.02, before);
    let behind = 0.62 * smoothstep(0.02, -0.03, before) * exp(-on * 4.2);
    let foam = clamp(stands * max(tumbles, behind), 0.0, 1.0);
    // So much everywhere is as white as all the breakers are together.
    return vec2<f32>(height, mix(foam, 0.31 * full, smoothstep(0.12, 0.4, pixel.y)));
}

// How far the water's edge stands over its level or under it at `rest` (m):
// it runs up the shore with each breaker, quickly, and slowly back.
fn swash_at(rest: vec2<f32>, clock: f32, sea: vec4<f32>) -> f32 {
    let near = smoothstep(9.0, 1.0, abs(sea.y));
    if near <= 0.0 {
        return 0.0;
    }
    let on = fract(surf_phase(rest, clock, vec4<f32>(sea.x, 0.0, sea.zw)));
    let up = select(1.0 - smoothstep(0.3, 1.0, on), smoothstep(0.0, 0.3, on), on < 0.3);
    return (SWASH_LEAST + SWASH * surf_strength(sea)) * (up - 0.5) * near;
}

// Foam as it lies on water: a web that thins out as there is less of it.
// `amount` 0 to 1; the answer how white the water is. Where a pixel covers
// more of it (`pixel`, m) than its threads are wide, as white as the web is on
// the whole.
fn foam_web(xz: vec2<f32>, clock: f32, amount: f32, pixel: f32) -> f32 {
    if amount <= 0.003 {
        return 0.0;
    }
    let on_the_whole = smoothstep(0.12, 1.25, amount);
    let lost = smoothstep(0.3, 1.0, pixel);
    if lost >= 1.0 {
        return on_the_whole;
    }
    let sway = 0.25 * vec2<f32>(
        gradient_noise(xz * 0.7 + vec2<f32>(clock * 0.21, 3.7)),
        gradient_noise(xz * 0.7 + vec2<f32>(11.3, clock * 0.19)),
    );
    let p = xz + sway;
    let wide = 1.0 - abs(2.0 * gradient_noise(p * 1.5) - 1.0) * 1.5;
    let fine = 1.0 - abs(2.0 * gradient_noise(p * 4.3 + vec2<f32>(5.1, 9.7)) - 1.0) * 1.5;
    let web = clamp(0.62 * wide + 0.38 * mix(fine, 0.465, smoothstep(0.1, 0.35, pixel)), 0.0, 1.0);
    let least = 1.0 - amount;
    let drawn = smoothstep(least, least + 0.35, web) * smoothstep(0.0, 0.25, amount);
    return mix(drawn, on_the_whole, lost);
}

// ---------------------------------------------------------------------------
// Wakes
// ---------------------------------------------------------------------------

struct Wake {
    // How high the water stands in it (m), and how that rises along x and z.
    height: f32,
    slope: vec2<f32>,
    // How much foam there is, 0 to 1, and how much air in the water under it.
    foam: f32,
    air: f32,
    // How much of the water's own ripples is left: less where a body has
    // smoothed it, more where it has just churned it.
    ripples: f32,
    // Half as wide as the widest body it is of (m): the larger, the coarser
    // its foam.
    half_width: f32,
};

const NO_WAKE: Wake = Wake(0.0, vec2<f32>(0.0), 0.0, 0.0, 1.0, 0.28);

// What a body leaves that went by here: `off` from the nearest spot of its way
// (m), which it was at `share` of the way from the newer point of `part` to
// the older. Waves finer than a pixel, `apart` across, are left out.
//
// Its waves are reckoned as the body sees them, which goes on at `speed`: one
// after another at the same beat, so that they stand still beside it and run
// out from its way for whoever stands on the shore.
fn trail_at(part: WakePart, share: f32, off: vec2<f32>, apart: f32) -> Wake {
    var out = NO_WAKE;
    let age = mix(part.when.x, part.when.y, share);
    let speed = max(mix(part.push.z, part.push.w, share), 0.05);
    let white = mix(part.foam.x, part.foam.y, share);
    let half_width = part.foam.z;
    let lasts = part.when.z;
    // Rounded off over the way itself, where one side meets the other.
    let far = sqrt(dot(off, off) + 0.36 * half_width * half_width);
    let outward = off / far;
    let line = part.line.zw - part.line.xy;
    // How old the way is grows along it, but before its first point.
    var back = vec2<f32>(0.0);
    if share > 0.0 && share < 1.0 {
        back = line / max(length(line), 1.0e-3) / speed;
    }
    // On the inside of a bend, where the line's one part is as near as its
    // other, its waves run into one another and are lost.
    let inside = part.foam.w * (line.x * off.y - line.y * off.x) / max(length(line), 1.0e-3);
    let left = 1.0 - smoothstep(0.5 * lasts, lasts, age);
    let high = mix(part.push.x, part.push.y, share) * (1.0 - smoothstep(0.35, 0.9, inside));
    let stays = pow(max(water_uniforms.wakes.decay_radius, 0.1) / WAKE_LASTS_AS_IT_DOES, 0.4);
    let apart_as = pow(max(water_uniforms.wakes.wavelength, 0.1) / WAKE_WAVES_AS_THEY_ARE, 0.4);

    // The arms: they go out from the bow to both sides, tiring, and each is a
    // row of short waves one behind the other.
    let spread = min(ARMS_SPREAD * speed, ARMS_SPREAD_MOST);
    let tired = exp(-age / ARMS_TIRE_S);
    let arm = half_width + spread * ARMS_TIRE_S * (1.0 - tired);
    let long = clamp(0.55 * speed, 0.7, 2.8) * apart_as;
    let k = 6.2831853 / long;
    let seen = 1.0 - smoothstep(0.2, 0.5, apart / long);
    let beat = k * speed;
    let from_arm = far - arm;
    let wide = long * select(0.75 + 0.12 * age, 0.4, from_arm > 0.0);
    let in_arm = exp(-from_arm * from_arm / (wide * wide));
    let turn = 0.85 * k * from_arm - beat * age;
    let arm_high = high * left * seen * exp(-age / (0.42 * lasts * stays)) * in_arm;
    out.height = arm_high * cos(turn);
    let arm_out = arm_high * (-2.0 * from_arm / (wide * wide) * cos(turn) - 0.85 * k * sin(turn));
    let arm_back = arm_high * beat * sin(turn) - arm_out * spread * tired;

    // The waves that follow it between the arms, bent back at their ends;
    // only behind a slow body.
    let behind = age * speed;
    let between = 1.0 - smoothstep(0.35, 1.0, far / max(arm, 0.01));
    let follow = k * 0.8;
    let turn_after = follow * (behind - 0.5 * far * far / (behind + 1.0));
    let after_high = 0.5 * high * left * seen * between * exp(-age / (0.22 * lasts * stays))
        * smoothstep(1.0, 3.0, behind / max(half_width, 0.1)) * (1.0 - smoothstep(4.0, 9.0, speed));
    out.height = out.height + after_high * cos(turn_after);
    let after_out = after_high * sin(turn_after) * follow * far / (behind + 1.0);
    let after_back = -after_high * sin(turn_after) * follow * speed;
    out.slope = outward * (arm_out + after_out) + back * (arm_back + after_back);

    // The foam: churned up behind the body, where its legs or its screw are,
    // and round the bow of a quick one.
    let lane = half_width * (1.15 + 0.7 * sqrt(age));
    let in_lane = exp(-far * far / (lane * lane));
    let churned = smoothstep(2.4, 5.0, behind / max(half_width, 0.1));
    // Since they were here.
    let since = max(age - 5.0 * half_width / speed, 0.0);
    // The arms of a quick one break, each wave along its crest.
    let spray = exp(-from_arm * from_arm / (0.05 + 0.12 * half_width * half_width + 0.1 * age))
        * smoothstep(-0.2, 0.9, cos(turn)) * exp(-age / (0.13 * lasts)) * smoothstep(1.5, 6.0, speed);
    out.foam = white * left
        * clamp(1.25 * in_lane * churned * exp(-since / (0.2 * lasts)) + 0.85 * spray, 0.0, 1.0);
    out.air = white * left * in_lane * churned * exp(-since / (0.35 * lasts));
    // And what it leaves is smooth: the ripples of the water are gone there
    // for a while.
    let smoothed = min(1.0, high * 20.0) * left * exp(-far * far / (3.0 * lane * lane));
    out.ripples = 1.0 + smoothed * (1.4 * exp(-age * 1.6) - 0.75);
    out.half_width = half_width;
    return out;
}

// One ring at `off` from its middle: two or three waves that run out from it,
// lower as they go, and the foam a fall leaves in it.
fn ring_at(part: WakePart, off: vec2<f32>, apart: f32) -> Wake {
    var out = NO_WAKE;
    let age = part.when.x;
    let lasts = part.when.z;
    let began = part.line.z;
    let far = length(off);
    let left = 1.0 - smoothstep(0.35 * lasts, lasts, age);
    let ring = began + RING_RUNS * age;
    // A big one is broad, and a small one fine.
    let long = 0.32 + 0.5 * began;
    let k = 6.2831853 / long;
    let wide = long * (0.6 + 0.35 * age);
    let from_ring = far - ring;
    let seen = 1.0 - smoothstep(0.2, 0.5, apart / long);
    let high = part.push.x * left * seen * sqrt((began + 0.25) / (ring + 0.25))
        * exp(-from_ring * from_ring / (wide * wide)) * smoothstep(0.0, 0.12, age);
    out.height = high * cos(k * from_ring);
    out.slope = off / max(far, 1.0e-3)
        * high * (-2.0 * from_ring / (wide * wide) * cos(k * from_ring) - k * sin(k * from_ring));
    let churned = began * 1.3 + 0.35 * age;
    out.foam = part.foam.x * left * exp(-far * far / (churned * churned)) * exp(-age * 0.9);
    out.air = out.foam;
    return out;
}

// All the wakes at world `at`.
fn wakes_at(at: vec2<f32>, apart: f32) -> Wake {
    var out = NO_WAKE;
    let around = water_uniforms.wakes.around;
    if water_uniforms.wakes.count == 0u || water_uniforms.wakes.strength <= 0.0
        || at.x < around.x || at.y < around.y || at.x > around.z || at.y > around.w {
        return out;
    }
    // Of each trail the nearest spot of its way.
    var nearest = 1.0e9;
    var nearest_part = 0u;
    var nearest_share = 0.0;
    var nearest_off = vec2<f32>(0.0);
    for (var i = 0u; i < min(water_uniforms.wakes.count, WAKE_PARTS_MAX); i = i + 1u) {
        let line = water_uniforms.wakes.parts[i].line;
        let kind = water_uniforms.wakes.parts[i].when.w;
        var found = false;
        var wake = NO_WAKE;
        if kind == WAKE_RING {
            let off = at - line.xy;
            let most = line.z + RING_RUNS * water_uniforms.wakes.parts[i].when.x + 1.6;
            if dot(off, off) < most * most {
                wake = ring_at(water_uniforms.wakes.parts[i], off, apart);
                found = true;
            }
        } else {
            let along = line.zw - line.xy;
            let to = at - line.xy;
            let share = clamp(dot(to, along) / max(dot(along, along), 1.0e-6), 0.0, 1.0);
            let off = to - along * share;
            let far = dot(off, off);
            if far < nearest {
                nearest = far;
                nearest_part = i;
                nearest_share = share;
                nearest_off = off;
            }
            if kind == WAKE_LAST_LINE {
                if nearest < 144.0 {
                    wake = trail_at(water_uniforms.wakes.parts[nearest_part], nearest_share, nearest_off, apart);
                    found = true;
                }
                nearest = 1.0e9;
            }
        }
        if found {
            out.height = out.height + wake.height;
            out.slope = out.slope + wake.slope;
            out.foam = max(out.foam, wake.foam);
            out.air = max(out.air, wake.air);
            out.ripples = out.ripples * wake.ripples;
            out.half_width = max(out.half_width, wake.half_width);
        }
    }
    // The record's strength runs from none to 5: a little is much already.
    let strength = 1.4 * pow(water_uniforms.wakes.strength, 0.35);
    out.height = out.height * strength;
    out.slope = out.slope * strength;
    out.foam = out.foam * min(strength * 1.15, 1.0);
    out.air = out.air * min(strength * 1.15, 1.0);
    return out;
}

// ---------------------------------------------------------------------------
// Vertex entry
// ---------------------------------------------------------------------------

// How finely the sheet is divided close by an eye that stands `over` the
// water (m): the larger, the more of its cells lie near. From high up the
// waves are too low to see, and the cells lie further out.
fn sheet_crowd(over: f32) -> f32 {
    return clamp(7.0 - 0.8 * log2(max(over, 2.0) * 0.5), 2.0, 7.0);
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

    @if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        vertex.normal,
        vertex_no_morph.instance_index
    );

    @if(VERTEX_POSITIONS) {
        var local = vertex.position;
        let sheet = water_uniforms.sheet;
        var apart = 0.0;
        // The sheet's own mesh, and not another that wears its material: its UVs
        // are shares of its reach, -1 to 1.
        var laid = false;
        @if(VERTEX_UVS_A) {
            laid = sheet.w > 0.0 && max(abs(vertex.uv.x), abs(vertex.uv.y)) <= 1.0;
        }
        @if(VERTEX_UVS_A)
        if laid {
            // They are laid
            // out from under the eye, and held within the water's sides. It
            // is neither turned nor scaled (`water::sheet`).
            let eye = view.world_position.xyz - world_from_local[3].xyz;
            let crowd = sheet_crowd(abs(eye.y));
            let widest = sinh(crowd);
            let out_from_eye = sinh(vertex.uv * crowd) / widest * sheet.z;
            let far = max(abs(out_from_eye.x), abs(out_from_eye.y));
            let flat_part = sheet.z / widest;
            apart = crowd * sqrt(far * far + flat_part * flat_part) / sheet.w;
            local = vec3<f32>(
                clamp(eye.x + out_from_eye.x, -sheet.x, sheet.x),
                0.0,
                clamp(eye.z + out_from_eye.y, -sheet.y, sheet.y),
            );
        }
        var world = mesh_functions::mesh_position_local_to_world(
            world_from_local,
            vec4<f32>(local, 1.0)
        );
        // Where the water rests, for the fragment: it has moved from there.
        @if(VERTEX_UVS_A)
        out.uv = world.xz;
        if laid {
            let rest = world.xz;
            let clock = wave_clock();
            let sea = sounding(rest);
            let moved = waves_at(rest, clock, sea, apart).moved;
            // The surf and the swash are finer than the waves: gone sooner.
            let near = 1.0 - smoothstep(0.8, 2.2, apart);
            var lift = 0.0;
            if near > 0.0 {
                lift = (surf_at(rest, clock, sea, vec2<f32>(0.0)).x + swash_at(rest, clock, sea))
                    * near;
            }
            let fine = 1.0 - smoothstep(0.3, 0.9, apart);
            if fine > 0.0 {
                lift = lift + wakes_at(rest + moved.xz, apart).height * fine;
            }
            world = vec4<f32>(world.xyz + moved + vec3<f32>(0.0, lift, 0.0), world.w);
        }
        out.world_position = world;
        out.position = view_transformations::position_world_to_clip(world.xyz);
    }

    @if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

    @if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(
        world_from_local,
        vertex.tangent,
        vertex_no_morph.instance_index
    );

    @if(VERTEX_COLORS)
    out.color = vertex.color;

    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex_no_morph.instance_index, world_from_local[3]);

    return out;
}

// ---------------------------------------------------------------------------
// From below
// ---------------------------------------------------------------------------

// How much slower light is in water than in air.
const WATER_SLOWS: f32 = 1.333;

// The surface seen from under it: `v` the way to the eye, `n` the surface's
// normal, up. All of the sky lies in a window straight over the eye, squeezed
// into 48.6 degrees either way; past its edge the surface is a mirror, and what
// it mirrors is the deep. What stands over the water is seen in the window,
// where the alpha lets it through.
fn from_below(v: vec3<f32>, n: vec3<f32>, level: vec3<f32>, white: f32) -> vec4<f32> {
    var deep = water_uniforms.deep_color.rgb * 0.3;
    @if(DISTANCE_FOG) {
        deep = fog.base_color.rgb;
    }
    let steep = clamp(dot(-n, v), 0.0, 1.0);
    let bent = WATER_SLOWS * WATER_SLOWS * (1.0 - steep * steep);
    var mirrored = 1.0;
    var window = vec3<f32>(0.0);
    if bent < 1.0 {
        let out_steep = sqrt(1.0 - bent);
        let across = (WATER_SLOWS * steep - out_steep) / (WATER_SLOWS * steep + out_steep);
        let along = (steep - WATER_SLOWS * out_steep) / (steep + WATER_SLOWS * out_steep);
        mirrored = clamp(0.5 * (across * across + along * along), 0.0, 1.0);
        let out_way = refract(-v, -n, WATER_SLOWS);
        window = sky_toward(out_way, water_uniforms.sky_zenith.rgb, water_uniforms.sky_look);
        // The sun through the waves: broad, as they scatter it.
        var key = vec3<f32>(0.0);
        if lights.n_directional_lights > 0u {
            key = lights.directional_lights[0].color.rgb * view.exposure;
        }
        let toward_sun = max(dot(out_way, water_uniforms.sun_dir.xyz), 0.0);
        window = window + key * (0.5 * pow(toward_sun, 900.0) + 0.03 * pow(toward_sun, 40.0));
    }
    // Looked at more flatly, the mirror shows what is further down.
    // Each wave tells by what it turns to one.
    let turned = steep - clamp(dot(-level, v), 0.0, 1.0);
    let mirror = deep * clamp(0.9 + 0.35 * steep + 1.6 * turned, 0.45, 2.2);
    let sky = water_uniforms.sky_zenith.rgb;
    let light = max(mix(sky, vec3<f32>(dot(sky, vec3<f32>(0.2126, 0.7152, 0.0722))) * 1.5, 0.6), deep);
    var out = vec4<f32>(mix(window, mirror, mirrored), mix(0.8, 1.0, mirrored));
    // Foam keeps the light out, and glows with it.
    out = mix(out, vec4<f32>(light * 0.85, 1.0), 0.7 * white);
    return out;
}

// ---------------------------------------------------------------------------
// The world in the water
// ---------------------------------------------------------------------------

// How much of a wave's tilt goes into what is seen in it: what stands near the
// water is thrown about less than what is far away, and the picture does not
// say how far away a thing is.
const MIRROR_SWAYS: f32 = 0.38;
// How much wider than the screen the picture is (`water::mirror::WIDER`).
const MIRROR_WIDER: f32 = 1.12;

// Noise of the screen's pixels that leaves no pattern (Jimenez 2014).
fn interleaved(at: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(at, vec2<f32>(0.06711056, 0.00583715))));
}

// What the water at a fragment, `at` on the screen, mirrors, seen from `v`, its
// surface `n` where it would lie level at `level`: the picture's, and past its
// edge the `sky`'s.
fn mirrored_world(
    sky: vec3<f32>,
    v: vec3<f32>,
    n: vec3<f32>,
    level: vec3<f32>,
    dist: f32,
    at: vec2<f32>,
) -> vec3<f32> {
    let calm = normalize(mix(level, n, MIRROR_SWAYS));
    var way = reflect(-v, calm);
    way.y = max(way.y, 0.004);
    // The eye under the water sees along it what one's own would along its
    // mirror image: where that is on the screen it is in the picture.
    let clip = view.clip_from_world * vec4<f32>(way.x, -way.y, way.z, 0.0);
    if clip.w <= 0.0 {
        return sky;
    }
    let on = clip.xy / (clip.w * MIRROR_WIDER);
    let uv = vec2<f32>(0.5 + 0.5 * on.x, 0.5 + 0.5 * on.y);
    let inside = (1.0 - smoothstep(1.0, 1.3, abs(on.x))) * (1.0 - smoothstep(0.96, 1.08, abs(on.y)));
    // Ripples too small to be drawn lie on every wave and smear what is seen
    // in it, along the eye's way most of all.
    let smear = vec2<f32>(0.006, 0.03) * (0.35 + 0.65 * (1.0 - smoothstep(8.0, 90.0, dist)));
    let turn = 6.2831853 * interleaved(at);
    var seen = vec3<f32>(0.0);
    for (var i = 0; i < 6; i = i + 1) {
        let a = turn + 2.3999632 * f32(i);
        let off = sqrt((f32(i) + 0.5) / 6.0) * vec2<f32>(cos(a), sin(a));
        let tap = clamp(uv + off * smear, vec2<f32>(0.002), vec2<f32>(0.998));
        seen += textureSampleLevel(mirror_texture, chart_sampler, tap, 0.0).rgb;
    }
    return mix(sky, seen / 6.0, inside * water_uniforms.mirror.x);
}

// ---------------------------------------------------------------------------
// Fragment entry
// ---------------------------------------------------------------------------

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let t = globals.time * water_uniforms.wave_speed;
    let pos = in.world_position.xyz;

    // Surface basis. Collapses to identity on flat water so a pre-rework
    // record renders pixel-identical. On a tilted surface this gives us
    // the (tangent, normal, bitangent) frame; we keep basis rotation
    // *only* for the wave normal - wave / noise sampling stays in
    // world XZ to keep the visible pattern invariant under tilt. A
    // previous iteration sampled in surface UV, which produced visible
    // band artifacts on any tilt: the in-plane noise grid stretched
    // anisotropically, and the resulting detail-normal pattern aliased
    // with the per-fragment UV step under perspective.
    let n_surface = normalize(in.world_normal);
    let basis = build_surface_basis(n_surface);

    // Where this water rests, in the world's plane: what its waves and its
    // ripples are read at. On a tilted plane the pattern stays world-aligned
    // (the tilt shows through the normal's rotation below, not through
    // stretched UVs).
    var xz = pos.xz;
    @if(VERTEX_UVS_A) {
        xz = in.uv;
    }
    let clock = wave_clock();
    let charted = water_uniforms.chart.z > 0.0;
    let sea = sounding(xz);

    // Normalise the prevailing direction; guard against a zero input vector
    // (which the editor can produce if a user drags both components to 0)
    // by nudging with a tiny epsilon so normalize() cannot return NaN.
    let prevailing_in = water_uniforms.wave_direction + vec2<f32>(0.0001, 0.0);
    let prevailing = normalize(prevailing_in);

    // Flow-map plumbing. Gravity projected onto the surface gives a
    // downhill direction in world space; we keep the *world-XZ* horizontal
    // component for UV scrolling so the noise frame is consistent with
    // the wave-sampling frame. `flow_speed` (length of the full
    // surface-tangent gravity vector - sin(tilt_angle)) is preserved so
    // scroll-speed kicks at high tilt still fire.
    let flow_amount = clamp(water_uniforms.flow_amount, 0.0, 1.0);
    let g_world = vec3<f32>(0.0, -1.0, 0.0);
    let tangent_g = g_world - n_surface * dot(g_world, n_surface);
    let flow_speed = length(tangent_g);
    var flow_dir_xz = vec2<f32>(0.0, 0.0);
    let flow_horiz_len = length(vec2<f32>(tangent_g.x, tangent_g.z));
    if flow_horiz_len > 1e-4 {
        flow_dir_xz = vec2<f32>(tangent_g.x, tangent_g.z) / flow_horiz_len;
    }

    // The waves (`src/water/waves.rs`), but those finer than a pixel, which
    // would only sparkle: the roughness below stands in for them.
    let cam_pos = view.world_position;
    let dist = length(cam_pos - pos);
    let world_footprint = length(fwidth(xz));
    let waves = waves_at(xz, clock, sea, world_footprint);
    // The breakers, and how they lean: read a hand further along x and z.
    let pixel = vec2<f32>(world_footprint, fwidth(sea.y) / SURF_APART);
    let breaker = surf_at(xz, clock, sea, pixel);
    var breaker_slope = vec2<f32>(0.0);
    if breaker.y > 0.0 || breaker.x > 0.0 {
        let hand = 0.3;
        let on_x = xz + vec2<f32>(hand, 0.0);
        let on_z = xz + vec2<f32>(0.0, hand);
        breaker_slope = vec2<f32>(
            surf_at(on_x, clock, sounding(on_x), pixel).x - breaker.x,
            surf_at(on_z, clock, sounding(on_z), pixel).x - breaker.x,
        ) / hand;
    }
    // How deep the water is here and now (m): none where it has run back.
    let column = sea.x + waves.moved.y + breaker.x + swash_at(xz, clock, sea);
    // And how much that is another from one pixel to the next.
    let column_step = fwidth(column);

    // The surface's normal in the *local* (t, n, b) frame, from how the waves
    // move the water along x and along z; then rotated to the world's.
    let local_tangent = vec3<f32>(1.0, breaker_slope.x, 0.0) + waves.d_dx;
    let local_bitangent = vec3<f32>(0.0, breaker_slope.y, 1.0) + waves.d_dz;
    var n_gerstner_local = normalize(cross(local_bitangent, local_tangent));
    if n_gerstner_local.y < 0.0 {
        n_gerstner_local = -n_gerstner_local;
    }

    // The wakes lie on the water where it is now, not where it rests.
    let wake = wakes_at(pos.xz, world_footprint);
    n_gerstner_local = normalize(n_gerstner_local - vec3<f32>(wake.slope.x, 0.0, wake.slope.y));

    let n_gerstner = normalize(basis * n_gerstner_local);

    // Scrolling detail normals. Two UV tiling scales are blended by camera
    // distance so the high-frequency sparkle that reads well up close fades
    // into the low-frequency ripple that reads well at distance - kills the
    // repetition artefact the old shader showed on long sightlines.
    let far_weight = clamp(smoothstep(30.0, 180.0, dist), 0.0, 1.0);
    let near_weight = 1.0 - far_weight;

    // Scroll direction blends from prevailing-wind drift (still water) to
    // surface-downhill flow (river mode), and the scroll *speed* gains a
    // tilt-proportional kick at high `flow_amount` so a steep slope reads
    // as visibly faster water than a gentle one. Direction is in world
    // XZ, matching the wave-sampling frame.
    let scroll_dir = mix(prevailing, flow_dir_xz, flow_amount);
    let scroll_speed_near = mix(0.35, 0.35 + 1.5 * flow_speed, flow_amount);
    let scroll_speed_far = mix(0.15, 0.15 + 0.7 * flow_speed, flow_amount);
    let near_uv = xz * water_uniforms.normal_scale_near + scroll_dir * t * scroll_speed_near;
    let far_uv = xz * water_uniforms.normal_scale_far + scroll_dir * t * scroll_speed_far;

    // Pixel footprint in each UV space - drives the anti-alias fade inside
    // detail_normal. `fwidth(xz)` is a per-pixel span in *local* (t/b)
    // units; multiply by the tile scale to get the UV-space equivalent.
    let near_footprint = world_footprint * water_uniforms.normal_scale_near;
    let far_footprint = world_footprint * water_uniforms.normal_scale_far;

    let near_n_local = detail_normal(near_uv, near_footprint);
    let far_n_local = detail_normal(far_uv, far_footprint);
    let detail_local = normalize(near_weight * near_n_local + far_weight * far_n_local);
    let detail = normalize(basis * detail_local);

    // Blend the Gerstner analytic normal with the detail ripple. Reduce the
    // detail contribution with distance so the fine-grain ripple can't
    // dominate the lit result past the scale where its cells are tiny on
    // screen - this is the secondary cushion against aliasing, on top of
    // the footprint fade inside detail_normal itself. Boost the ripple
    // contribution slightly at high `flow_amount` so a river shows visible
    // surface texture even when its standing waves are damped.
    let detail_mix_base = 0.35 * (1.0 - far_weight * 0.75);
    let detail_mix = mix(detail_mix_base, detail_mix_base * 1.6, flow_amount) * wake.ripples;
    // Project the detail normal onto the tangent plane (subtract its
    // component along `n_surface`) before adding so detail_mix only
    // perturbs *within the surface tangent plane* - without this the
    // accumulated normal can drift away from the surface basis on tilted
    // water, producing a subtle but visible "sheen drift" at grazing.
    let detail_planar = detail - n_surface * dot(detail, n_surface);
    // Rain rings the water (#1683): near the eye only, and gone before
    // its rings are finer than a pixel. No weather, no rain: no rings.
    var rings = vec3<f32>(0.0);
    if water_uniforms.rain > 0.0 {
        let shown = (1.0 - smoothstep(RING_NEAR.x, RING_NEAR.y, dist))
            * (1.0 - smoothstep(0.25 * RING_WAVELENGTH, 0.6 * RING_WAVELENGTH, world_footprint));
        if shown > 0.0 {
            // The plain clock: the room's wave speed scales `t`, and a
            // drop's rhythm is the rain's, not the waves'.
            let slope = rain_rings(xz, globals.time, water_uniforms.rain) * shown;
            rings = basis * vec3<f32>(-slope.x, 0.0, -slope.y);
        }
    }
    let n = normalize(n_gerstner + detail_mix * detail_planar + rings);
    pbr_input.N = n;
    pbr_input.world_normal = n;

    if !is_front {
        // No sun on it, no sky over it: its own colours, in the water between.
        let white = clamp(
            max(
                foam_web(pos.xz, clock, breaker.y, world_footprint),
                foam_web(pos.xz * 2.0, clock, wake.foam, world_footprint * 2.0),
            ),
            0.0,
            1.0,
        );
        var under: FragmentOutput;
        under.color = from_below(pbr_input.V, n, n_surface, white);
        under.color = main_pass_post_lighting_processing(pbr_input, under.color);
        return under;
    }

    // ------------------------------------------------------------------
    // Fresnel - the fix for "sometimes very translucent"
    // ------------------------------------------------------------------
    // Bevy's own view vector: toward the eye, or - under an orthographic
    // camera, whose lines of sight are parallel (#1603) - back along the
    // view, where `cam_pos - pos` would bend toward wherever the camera
    // happens to stand.
    let v = pbr_input.V;
    let n_dot_v = clamp(dot(n, v), 0.0, 1.0);
    let f0 = clamp(water_uniforms.reflectance, 0.0, 1.0);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - n_dot_v, 5.0);

    // The water's own colour. On the chart it goes by how much water one looks
    // through: a hand's breadth of it is clear, and the sand shows; the more
    // there is the more it is `deep_color`, and the less of the bottom is
    // left. `shallow_color`'s alpha is how murky it is. Off the chart the
    // depth is not known, and it goes by the angle: shallow straight down,
    // deep at a glance.
    let grazing = 1.0 - n_dot_v;
    var deepness = grazing;
    var base_alpha = mix(water_uniforms.shallow_color.a, water_uniforms.deep_color.a, grazing);
    var edge = 1.0;
    if charted {
        // The way through it, bent as light bends going in.
        let level_v = clamp(dot(n_surface, v), 0.0, 1.0);
        let through = max(column, 0.0) / sqrt(1.0 - (1.0 - level_v * level_v) / 1.777);
        deepness = 1.0 - exp(-through * mix(0.12, 1.3, water_uniforms.shallow_color.a));
        base_alpha = deepness * max(water_uniforms.deep_color.a, 0.9);
        // Its edge is thin.
        edge = smoothstep(0.0, 0.05 + column_step, column);
    }
    // Water with air beaten into it is pale, and one does not see through it.
    // So, a little, are a wake's crests, and its troughs are dark: seen from
    // above, where little of the sky lies on them, that is all there is of it.
    let crest = clamp(wake.height * 11.0, -0.6, 0.8);
    let pale = max(0.75 * wake.air, 0.5 * max(crest, 0.0));
    let tint = mix(
        mix(water_uniforms.shallow_color.rgb, water_uniforms.deep_color.rgb, deepness)
            * (1.0 + 0.8 * min(crest, 0.0)),
        0.45 * FOAM_COLOR + 0.5 * water_uniforms.scatter_color.rgb,
        pale,
    );
    base_alpha = mix(base_alpha, 0.92, max(pale, -0.7 * min(crest, 0.0)));
    let final_alpha = clamp(base_alpha + fresnel * (1.0 - base_alpha), 0.0, 1.0) * edge;

    // Light through the crests: they stand up into it, and the more so the
    // more one looks toward the sun.
    let crest_strength = clamp(waves.moved.y * 0.9 + breaker.x * 1.6, 0.0, 1.0);
    let toward_sun = max(dot(-v, water_uniforms.sun_dir.xyz), 0.0);
    let scatter = crest_strength * (0.6 + 1.6 * toward_sun * toward_sun * toward_sun)
        * water_uniforms.scatter_color.rgb;

    // Foam: on crests that are folded nearly to a point, in the breakers and
    // behind them, and along the water's edge. How much of it there is; the
    // web it lies in is drawn at the end.
    let foam_noise = gradient_noise(xz * 0.6 + scroll_dir * t * 0.5);
    var foam = clamp(
        smoothstep(0.22, 0.55, waves.fold + (foam_noise - 0.5) * 0.3)
            * water_uniforms.foam_amount * 1.6,
        0.0,
        1.0,
    );
    if charted {
        let strength = surf_strength(sea);
        foam = max(foam, breaker.y);
        // The edge: a hand wide on a pond, wide in the surf. Where it is
        // narrower than a pixel it is as wide as one, and has less in it.
        let wide = 0.05 + 0.22 * strength;
        let rim = (1.0 - smoothstep(0.0, wide + column_step, column))
            * sqrt(wide / (wide + column_step));
        foam = max(foam, rim * clamp(0.35 * water_uniforms.foam_amount + strength, 0.0, 0.95));
    }

    // Streamline foam: at high `flow_amount` on a tilted surface, add a
    // moving stripe pattern aligned across the flow direction so a river
    // reads as flowing rather than just drifting. Built from a 1D noise
    // sampled along the flow tangent in world XZ (matching the wave
    // sampling frame); gated by `flow_amount * flow_speed` so flat water
    // and still ponds get nothing.
    if flow_amount > 0.001 && flow_horiz_len > 1e-3 {
        let perp = vec2<f32>(-flow_dir_xz.y, flow_dir_xz.x);
        let stripe_uv = vec2<f32>(
            dot(xz, flow_dir_xz) - t * (1.5 + 2.5 * flow_speed),
            dot(xz, perp) * 0.6,
        );
        let stripe = gradient_noise(stripe_uv * 0.7);
        let streamline = smoothstep(0.55, 0.85, stripe) * flow_amount * flow_speed;
        foam = clamp(foam + streamline * water_uniforms.foam_amount, 0.0, 1.0);
    }

    // Shoreline foam - a wash band where the water surface meets the
    // opaque geometry behind it (beach, bank, submerged rock, cliff
    // base). It needs the camera's opaque DEPTH prepass to know how far
    // the bottom sits behind this fragment. `shore_foam_width = 0`
    // (the default) skips the whole block, so un-authored scenes - and
    // any build without the prepass - stay pixel-identical. Folded into
    // the same `foam` accumulator the crest/streamline foam uses, so it
    // shares one foam colour and one noise breakup (no second look),
    // and is scaled by `foam_amount` like the streamline term. Water on the
    // chart has its shore's foam from there, on every build; here it takes
    // only what the chart does not know: a hull, a post, a rock in it.
    @if(DEPTH_PREPASS)
    if water_uniforms.shore_foam_width > 0.0 || charted {
        let scene_ndc = prepass_utils::prepass_depth(in.position, 0u);
        // Reverse-Z: the depth buffer clears to 0 (far / no geometry);
        // only foam where real opaque geometry was written behind the
        // water, and guard the `-near / ndc` perspective division.
        if scene_ndc > 0.0 {
            // View-space Z of the water surface vs the opaque bottom;
            // their separation is the water column along the view ray
            // (≈ true depth at the near-top-down angles water is
            // usually viewed at - exact enough for a cosmetic band).
            let z_water = view_transformations::depth_ndc_to_view_z(in.position.z);
            let z_scene = view_transformations::depth_ndc_to_view_z(scene_ndc);
            let behind = abs(z_water - z_scene);
            // 1 at the waterline, fading out across `shore_foam_width`
            // metres of water-column depth.
            var width = water_uniforms.shore_foam_width;
            var share = 1.0;
            if charted {
                width = 0.35;
                share = smoothstep(0.3, 0.8, sea.x - behind);
            }
            let shore = share * (1.0 - smoothstep(0.0, width, behind));
            // Break the band into drifting wash with the same gradient
            // noise + scroll the crest foam uses.
            let wash = smoothstep(
                0.30,
                0.75,
                gradient_noise(xz * 0.5 + scroll_dir * t * 0.4),
            );
            foam = clamp(foam + shore * wash * water_uniforms.foam_amount, 0.0, 1.0);
        }
    }

    // Push the per-volume overrides into the PBR input before lighting runs.
    // Distance-based roughness boost (Toksvig-lite): widen the specular lobe
    // as the water recedes, so under-sampled Gerstner / detail-normal
    // variations don't produce the spiky BRDF response that would otherwise
    // alias into visible grid patterns.
    let base_roughness = clamp(water_uniforms.roughness, 0.02, 1.0);
    let distance_rough = mix(base_roughness, 0.45, clamp(smoothstep(40.0, 250.0, dist), 0.0, 1.0));
    // The foam lies in a web on the water, but on water that is on no chart,
    // whose foam is a wash. It is white stuff in the light like any other: lit
    // as the sand beside it is, in the shade under a tree, dark at night.
    var white = foam;
    if charted {
        white = 0.92 * foam_web(xz + waves.moved.xz, clock, 0.9 * foam, world_footprint) * edge;
    }
    // A wake's is a froth: a finer web with a haze of bubbles between it.
    let fine = 1.65 / sqrt(wake.half_width);
    // Never a white sheet: holes stay in it where it is thickest.
    let froth = 0.62 * foam_web(pos.xz * fine, clock, 0.74 * wake.foam, world_footprint * fine)
        + 0.24 * wake.foam;
    white = max(white, froth * edge);
    // Only the share Fresnel does not reflect comes up out of the water:
    // the body's own colour is the transmitted (1 - F), the sky below takes
    // the rest (#1672).
    pbr_input.material.base_color = vec4<f32>(
        mix((tint + scatter) * (1.0 - fresnel), FOAM_COLOR, white),
        max(final_alpha, white * 0.94),
    );
    pbr_input.material.perceptual_roughness = mix(distance_rough, 1.0, white);
    pbr_input.material.metallic = clamp(water_uniforms.metallic, 0.0, 1.0);
    // The sky light's reflection off (#1680): the water reflects the sky
    // itself, sharper, after lighting - the environment map would add the
    // same sky a second time. Bevy multiplies the map's specular, and only
    // that, by this.
    pbr_input.specular_occlusion = 0.0;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // Bevy's ambient sheen off (#1672). Its ambient light reflects too, a
    // flat specular in the ambient light's one colour: a second, cruder sky
    // under the real one added next, which made far water brighter than the
    // sky over it. Taken out by Bevy's own function, run with this F0 and
    // with none - the diffuse halves are the same and cancel, so the
    // difference is the sheen it added, whatever it does inside. Its sun
    // highlight is direct light, the path of light on the water, and stays.
    // Under a sky-lit camera (#1680) its own ambient is off and this takes
    // nothing away; it keeps the water right under any other camera.
    let n_dot_v_lit = max(dot(pbr_input.N, pbr_input.V), 0.0001);
    let lit_f0 = calculate_F0(
        pbr_input.material.base_color.rgb,
        pbr_input.material.metallic,
        pbr_input.material.reflectance,
    );
    let sheen = ambient_light(
        pbr_input.world_position, pbr_input.N, pbr_input.V, n_dot_v_lit, vec3<f32>(0.0), lit_f0,
        pbr_input.material.perceptual_roughness, pbr_input.diffuse_occlusion,
    ) - ambient_light(
        pbr_input.world_position, pbr_input.N, pbr_input.V, n_dot_v_lit, vec3<f32>(0.0),
        vec3<f32>(0.0), pbr_input.material.perceptual_roughness, pbr_input.diffuse_occlusion,
    );
    out.color = vec4<f32>(max(out.color.rgb - sheen * view.exposure, vec3<f32>(0.0)), out.color.a);

    // The sky in the water (#1672): what the sky shows toward the
    // reflected ray, by the same Fresnel that makes grazing water opaque -
    // a mirror of the sky at the far shore, the water's own colour at the
    // near one. The sky's own colour there is its body; the sun and the
    // moon are left to Bevy's highlight and the glitter below, which draw
    // their path, and the stars to a calm the waves never have.
    //
    // Added, over the body the line above already dimmed, and divided by
    // the alpha: Bevy's blend multiplies the whole colour by it, and the
    // reflected light is not the water's to let through - it lands whole
    // (the alpha is never below the Fresnel, so the share stays <= 1).
    // Before Bevy's fog, so far water fades as far land does.
    let reflected = normalize(reflect(-v, n));
    var sky = sky_toward(reflected, water_uniforms.sky_zenith.rgb, water_uniforms.sky_look);
    if water_uniforms.mirror.x > 0.0 {
        sky = mirrored_world(sky, v, n, n_surface, dist, in.position.xy);
    }
    out.color = vec4<f32>(
        out.color.rgb + sky * (fresnel * (1.0 - white) / max(out.color.a, 1.0e-3)),
        out.color.a,
    );

    // Sun-glitter specular - a sharp highlight layered on top of the PBR
    // result. The sun direction comes from the `sun_dir` uniform, which the
    // CPU patches from the real directional light on every environment
    // change (same pattern as the cloud deck's `sun_dir`), so the glitter
    // tracks the day/night cycle and matches cloud lighting. A degenerate
    // (zero) uniform falls back to the legacy up-biased approximation.
    //
    // The exponent is kept moderate (~160) and the contribution fades with
    // distance - a sharper lobe alongside aliased normals was the single
    // biggest contributor to the diagonal-grid artifact on the previous
    // iteration, since tiny normal errors became order-of-magnitude BRDF
    // spikes.
    var sun_vec = vec3<f32>(0.4, 1.0, 0.3);
    if (dot(water_uniforms.sun_dir.xyz, water_uniforms.sun_dir.xyz) > 1e-6) {
        sun_vec = water_uniforms.sun_dir.xyz;
    }
    let sun_dir = normalize(sun_vec);
    let half_vec = normalize(sun_dir + v);
    let n_dot_h = max(dot(n, half_vec), 0.0);
    let glitter_fade = clamp(1.0 - smoothstep(60.0, 260.0, dist), 0.0, 1.0);
    // The glitter is drawn over the lit colour, so it takes the key light's
    // level itself: under a dim one it would glow.
    var key = vec3<f32>(0.0);
    if lights.n_directional_lights > 0u {
        key = lights.directional_lights[0].color.rgb * view.exposure;
    }
    let key_share = clamp(
        dot(key, vec3<f32>(0.2126, 0.7152, 0.0722)) / DAYLIGHT_KEY,
        NIGHT_KEY_SHARE,
        1.0,
    );
    let glitter = pow(n_dot_h, 160.0) * water_uniforms.sun_glitter * fresnel * glitter_fade * key_share
        * (1.0 - white);
    out.color = vec4<f32>(out.color.rgb + vec3<f32>(glitter), out.color.a);

    // A sea that runs on past the world's edge (#2091) lies in the far air as
    // the far land does, and goes into the sky before it ends.
    if water_uniforms.scatter_color.w > 0.0 && dist > water_uniforms.scatter_color.w {
        let aired = far_air(
            out.color.rgb,
            in.world_position.xyz - view.world_position,
            water_uniforms.scatter_color.w,
            vec2<f32>(FAR_GONE_FROM, FAR_GONE_BY),
            water_uniforms.sky_zenith.rgb,
            water_uniforms.sky_look,
        );
        out.color = vec4<f32>(aired.rgb, mix(out.color.a, 1.0, aired.w));
        pbr_input.material.flags = pbr_input.material.flags & ~STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
