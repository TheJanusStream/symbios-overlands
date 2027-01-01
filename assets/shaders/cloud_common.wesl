// What a cloud is (#1673, #2164), shared by the clouds themselves
// (`cloud.wesl`) and the shade they cast (`cloud_shadow.wesl`): the shade on
// the ground is the cloud overhead because both read this one field.
//
// The field is a map that is made once (`src/clouds/maps.rs`) and repeats,
// scrolled along the wind over world XZ. Where it is over the room's
// threshold there is a cloud, and the further over, the taller it stands.
//
// WebGL2-safe: pictures are read at a level that is named, which is allowed
// anywhere.

// The uniform block both shaders bind at `@binding(100)`; mirrors
// `crate::clouds::CloudUniforms` (`the_wgsl_block_mirrors_the_rust_one`).
struct CloudUniforms {
    // The sunlit cloud colour, linear RGB; w unused.
    color: vec4<f32>,
    // The colour of a cloud's thick, shaded base, linear RGB; w unused.
    shadow_color: vec4<f32>,
    // The sky the clouds haze into: `sky_common::sky_toward`'s zenith and
    // look, as the sky shader is given them.
    sky_zenith: vec4<f32>,
    sky_look: vec4<f32>,
    // Where the chart of the world's tops lies: its low corner in world XZ,
    // how much of it a metre is, and the highest top (m).
    peaks: vec4<f32>,
    // How far off the clouds are parted for who flies in them (m): the first
    // two, 0 for none.
    splits: vec4<f32>,
    // 2D drift direction in world XZ (need not be unit length).
    wind_dir: vec2<f32>,
    // The field value a cloud's edge is centred on: the room's cover,
    // turned on the CPU into the share of the sky the clouds cover.
    threshold: f32,
    // How thick the clouds are to look through.
    density: f32,
    // Edge-softness band around the threshold.
    softness: f32,
    // Drift speed (m/s) along `wind_dir`.
    speed: f32,
    // World metres per noise unit: the clouds' feature size.
    scale: f32,
    // The share of the direct sun the thickest cloud takes off the ground;
    // 0 casts no shadow.
    shadow_strength: f32,
    // How far from the camera the sun's shadow cascades reach, metres.
    shadow_reach: f32,
    // The height of the clouds' floor, world metres.
    height: f32,
    // How tall a grown cloud stands on it, metres.
    depth: f32,
    // The most steps a march through the clouds takes.
    steps: f32,
};

// How many of the room's `cloud_scale` the map spans (`maps::MAP_UNITS`).
const MAP_UNITS: f32 = 16.0;

// Where on the map the cloud over world `xz` is, at `time`.
fn map_at(world_xz: vec2<f32>, u: CloudUniforms, time: f32) -> vec2<f32> {
    // An epsilon-padded copy, so a zeroed wind can never normalise to NaN.
    let wind = normalize(u.wind_dir + vec2<f32>(1.0e-4, 0.0));
    return (world_xz + wind * (u.speed * time)) / (max(u.scale, 1.0e-3) * MAP_UNITS);
}

// How much cloud there is where the field is `n`: 0 clear sky, 1 the full
// cloud, before the room's density.
fn cloud_mass(n: f32, u: CloudUniforms) -> f32 {
    let soft = max(u.softness, 1.0e-3);
    return smoothstep(u.threshold - soft, u.threshold + soft, n);
}
