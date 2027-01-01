//! The clouds (#1673, #2164): bodies of cloud standing on the room's
//! `cloud_height`, lit by the scene's own sun and sky, casting their shade on
//! everything below them, and open to whoever flies round, through or above
//! them.
//!
//! Where they stand and how tall is a field over world XZ, drifting on the
//! room's wind and cut at the room's cover: [`maps`] makes a picture of it
//! once, and `assets/shaders/cloud_common.wesl` reads it for both shaders
//! below, so the shade on the ground is the cloud overhead.
//!
//! * **The clouds** (`cloud.wesl`) are walked through pixel by pixel. They
//!   take the scene's directional light: a cloud lit through takes the room's
//!   cloud colour, one in the shade of the cloud between it and the sun takes
//!   its shadow colour, and thin cloud toward the sun glows. From below they
//!   haze into the horizon as the sky behind them does
//!   (`sky_common::sky_toward`), and from above as the land does.
//! * **The shade** (`cloud_shadow.wesl`) is drawn into the sun's shadow
//!   cascades, so the ground, the water, the buildings and the player all
//!   pass in and out of it as the clouds drift.
//!
//! Both are drawn on one mesh ([`dome_and_sheet`]) which goes with the eye and
//! is put in order among what else one sees through ([`set_back`]). What
//! stands or flies in the clouds ends the walk where the depth of the picture
//! can be read; a browser is told of it otherwise ([`among`]).
//!
//! A lightning flash (#1684) lights the clouds from within, carried in the
//! sky's own uniforms (`sky_zenith.w`).
//!
//! The room's drawn environment (`crate::drawn_environment`: its record's
//! at its hour and under its weather) becomes [`CloudUniforms`] in
//! [`cloud_uniforms`]. `cloud_cover` is the share of the sky the clouds cover
//! ([`threshold`]), and `cloud_scale` how wide they are, which says how tall
//! they stand as well ([`depth`]).
//!
//! Designed to run on WebGL2: fragment work and the shadow pass Bevy runs
//! anyway, no compute.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{CascadeShadowConfig, NotShadowCaster},
    math::{Vec2, Vec4},
    mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use crate::basis::clouds as cfg;
use crate::pds::Environment;
use crate::sky::SkyUniforms;
use crate::water::WATER_BIAS;

mod among;
pub mod maps;

const CLOUD_SHADER_PATH: &str = "shaders/cloud.wesl";
const CLOUD_SHADOW_SHADER_PATH: &str = "shaders/cloud_shadow.wesl";

/// What `cloud.wesl` and `cloud_shadow.wesl` are given, through
/// `cloud_common.wesl`'s copy of the block
/// (`the_wgsl_block_mirrors_the_rust_one`). The `Vec4`s lead, for WGSL's
/// 16-byte alignment, and the block is a multiple of 16 bytes, which WebGL2
/// requires (`the_uniform_block_is_16_byte_aligned`).
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
pub struct CloudUniforms {
    /// The sunlit cloud colour, linear RGB; `w` unused.
    pub color: Vec4,
    /// The colour of a cloud's thick, shaded base, linear RGB; `w` unused.
    pub shadow_color: Vec4,
    /// The sky the deck hazes into: [`SkyUniforms::zenith`].
    pub sky_zenith: Vec4,
    /// And its [`SkyUniforms::look`].
    pub sky_look: Vec4,
    /// Where the chart of the world's tops lies ([`among`]): its low corner
    /// in world XZ, how much of it a metre is, and the highest top (m).
    pub peaks: Vec4,
    /// How far off the clouds are parted for who flies in them ([`among`]):
    /// `x` and `y` metres, 0 for none; the others unused.
    pub splits: Vec4,
    /// 2D drift direction in world XZ (need not be unit length; the shader
    /// normalises an epsilon-padded copy).
    pub wind_dir: Vec2,
    /// The noise value a cloud's edge is centred on: [`threshold`] of the
    /// room's cover.
    pub threshold: f32,
    /// Opacity of the clouds that survive the threshold.
    pub density: f32,
    /// Edge-softness band around the threshold.
    pub softness: f32,
    /// Drift speed (m/s) along `wind_dir`.
    pub speed: f32,
    /// World metres per noise unit: the clouds' feature size.
    pub scale: f32,
    /// The share of the direct sun the thickest cloud takes off the ground;
    /// `0` casts no shadow.
    pub shadow_strength: f32,
    /// How far from the camera the sun's shadow cascades reach, metres; the
    /// shade fades out inside it. Kept by [`follow_shadow_reach`].
    pub shadow_reach: f32,
    /// The height of the clouds' floor (m).
    pub height: f32,
    /// How tall a grown cloud stands on it (m): [`depth`].
    pub depth: f32,
    /// The most steps a look through the clouds takes.
    pub steps: f32,
}

/// [`MaterialExtension`] that drives `cloud.wesl`, and `cloud_shadow.wesl`
/// in the sun's shadow pass.
///
/// Bind-group slots (group `MATERIAL_BIND_GROUP`, 100 +):
/// - 100 [`CloudUniforms`] uniform
/// - 101, 102 the map of the clouds ([`maps`]) and its sampler
/// - 103, 104 the block of curls and its sampler
/// - 105, 106 the chart of the world's tops and its sampler ([`among`]), which
///   only a browser is given
///
/// The deck stays out of the camera's depth prepass: it is transparent, and
/// a depth written there would hide everything under it from the water's
/// shore foam and anything else that reads that depth.
#[derive(Asset, TypePath, AsBindGroup, Clone, Default, Debug)]
pub struct CloudExtension {
    #[uniform(100)]
    pub uniforms: CloudUniforms,
    #[texture(101)]
    #[sampler(102)]
    pub map: Handle<Image>,
    #[texture(103, dimension = "3d")]
    #[sampler(104)]
    pub curls: Handle<Image>,
    #[texture(105)]
    #[sampler(106)]
    pub peaks: Option<Handle<Image>>,
}

impl MaterialExtension for CloudExtension {
    /// The dome's corners, put where the clouds begin.
    fn vertex_shader() -> ShaderRef {
        CLOUD_SHADER_PATH.into()
    }

    fn fragment_shader() -> ShaderRef {
        CLOUD_SHADER_PATH.into()
    }

    /// The shadow pass runs the prepass pipeline, and the deck's vertices
    /// go through `cloud_shadow.wesl` there: Bevy's own pancaking, made to
    /// hold a kilometres-wide triangle whole where depth must be clipped by
    /// hand (WebGL2).
    fn prepass_vertex_shader() -> ShaderRef {
        CLOUD_SHADOW_SHADER_PATH.into()
    }

    /// And its fragments: the deck's shade, dithered into the shadow map.
    fn prepass_fragment_shader() -> ShaderRef {
        CLOUD_SHADOW_SHADER_PATH.into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        true
    }

    /// The bias ([`CLOUD_BIAS`]) only says when the clouds are drawn, not
    /// where they are.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.bias.constant = 0;
        }
        Ok(())
    }
}

/// What the clouds are drawn with.
pub type CloudMaterial = ExtendedMaterial<StandardMaterial, CloudExtension>;

/// What draws the clouds: in the game, in the drawing tool, and in the world
/// behind an opening, which is given the game's pictures of them beforehand
/// ([`maps::CloudMaps::lent`]).
pub(crate) fn register(app: &mut App) {
    app.add_plugins(MaterialPlugin::<CloudMaterial>::default())
        .init_resource::<maps::CloudMaps>()
        .add_systems(
            Update,
            (
                maps::hang_the_maps,
                track_cloud_layer_to_camera,
                hide_cloud_deck,
                follow_shadow_reach,
                cast_cloud_shadows,
                take_fewer_steps,
            ),
        );
    if PARTED {
        app.add_systems(Update, (among::chart_the_peaks, among::mind_the_flyers));
    }
}

/// Whether the clouds have to be told what stands and flies in them, as they
/// cannot see it for themselves ([`among`]).
const PARTED: bool = cfg!(webgl2);

/// Marks the one entity the clouds are drawn on ([`deck`]). The world
/// compiler's `apply_environment_state` finds its material by it.
#[derive(Component)]
pub struct CloudLayer;

/// The deck's uniforms for a room's environment, under the sky `sky` the
/// same environment gives ([`crate::sky::sky_uniforms`]). Pure, so what each
/// room gets is testable without a GPU. The shadow's reach is the
/// cascades' at rest until [`follow_shadow_reach`] says otherwise.
pub(crate) fn cloud_uniforms(env: &Environment, sky: &SkyUniforms) -> CloudUniforms {
    let linear = |[r, g, b]: [f32; 3]| {
        let c = Color::srgb(r, g, b).to_linear();
        Vec4::new(c.red, c.green, c.blue, 1.0)
    };
    CloudUniforms {
        color: linear(env.cloud_color.0),
        shadow_color: linear(env.cloud_shadow_color.0),
        sky_zenith: sky.zenith,
        sky_look: sky.look,
        wind_dir: Vec2::from_array(env.cloud_wind_dir.0),
        threshold: threshold(env.cloud_cover.0, env.cloud_softness.0),
        density: env.cloud_density.0,
        softness: env.cloud_softness.0,
        speed: env.cloud_speed.0,
        scale: env.cloud_scale.0,
        shadow_strength: shadow_strength(env.cloud_cover.0),
        shadow_reach: crate::shadow_reach::REST.max,
        height: env.cloud_height.0,
        depth: depth(env.cloud_scale.0, env.cloud_cover.0, env.cloud_height.0),
        steps: STEPS,
        peaks: among::NO_PEAKS,
        splits: Vec4::ZERO,
    }
}

impl CloudUniforms {
    /// These, but for what no record says and others keep in the ones drawn
    /// `now`: [`follow_shadow_reach`], [`take_fewer_steps`] and [`among`].
    pub(crate) fn keeping(self, now: &Self) -> Self {
        Self {
            shadow_reach: now.shadow_reach,
            steps: now.steps,
            peaks: now.peaks,
            splits: now.splits,
            ..self
        }
    }
}

/// The most steps a look through the clouds takes on a machine that keeps up.
const STEPS: f32 = if cfg!(webgl2) {
    cfg::WEB_STEPS
} else {
    cfg::STEPS
};

/// Has the clouds walked through in fewer steps on a machine that cannot keep
/// up ([`crate::detail`]).
fn take_fewer_steps(
    drawn: crate::detail::Drawn,
    decks: Query<&MeshMaterial3d<CloudMaterial>, With<CloudLayer>>,
    mut materials: ResMut<Assets<CloudMaterial>>,
) {
    let wanted = (STEPS * drawn.cloud_steps()).round();
    for deck in &decks {
        if materials
            .get(&deck.0)
            .is_some_and(|m| m.extension.uniforms.steps != wanted)
            && let Some(mut material) = materials.get_mut(&deck.0)
        {
            material.extension.uniforms.steps = wanted;
        }
    }
}

/// How tall a grown cloud is in a room whose clouds are `scale` wide (m) and
/// cover so much of the sky: a share of their width, and flatter from
/// [`cfg::OVERCAST_FROM`] on, where they close up to one grey layer. Clouds
/// hung low, `height` metres up, are thin ones, as the haze over a meadow is:
/// they would swallow the land else.
pub(crate) fn depth(scale: f32, cover: f32, height: f32) -> f32 {
    let closed = ((cover - cfg::OVERCAST_FROM) / (1.0 - cfg::OVERCAST_FROM)).clamp(0.0, 1.0);
    let tall = scale * cfg::DEPTH_SHARE * (1.0 + (cfg::OVERCAST_DEPTH - 1.0) * closed);
    // `max` takes the other side for one that is not a number.
    tall.min(height * cfg::LOW_DEPTH)
        .max(cfg::DEPTHS.0)
        .min(cfg::DEPTHS.1)
}

/// How much of the sun a full-density cloud takes off the ground under a
/// room's `cover`: [`cfg::SHADOW_STRENGTH`] under broken cloud, easing to
/// nothing from [`cfg::OVERCAST_FROM`] to a whole overcast. A cover that is
/// not a number reads as clear.
pub(crate) fn shadow_strength(cover: f32) -> f32 {
    let cover = if cover.is_nan() {
        0.0
    } else {
        cover.clamp(0.0, 1.0)
    };
    let t = ((cover - cfg::OVERCAST_FROM) / (1.0 - cfg::OVERCAST_FROM)).clamp(0.0, 1.0);
    cfg::SHADOW_STRENGTH * (1.0 - t * t * (3.0 - 2.0 * t))
}

/// The noise value at which a cloud's edge sits for a room's `cover`, so
/// that the clouds cover that share of the sky: the field's
/// `(1 - cover)` quantile, read off [`cfg::FIELD_THRESHOLDS`] between 0.05
/// and 0.95. A cloud's edge is feathered `softness` either side of it, so
/// the two ends stand that much clear of the field's range
/// ([`cfg::FIELD_MAX`], [`cfg::FIELD_MIN`]): no cover leaves not a wisp, a
/// whole one not a thin spot. A cover that is not a number reads as clear,
/// and a softness that is not one as the shader's floor; the sanitiser
/// passes neither.
pub(crate) fn threshold(cover: f32, softness: f32) -> f32 {
    let table = &cfg::FIELD_THRESHOLDS;
    // The table's points, with the two ends at 0 and at `steps`.
    let steps = table.len() + 1;
    let cover = if cover.is_nan() {
        0.0
    } else {
        cover.clamp(0.0, 1.0)
    };
    let soft = if softness.is_finite() {
        softness.max(SOFTNESS_FLOOR)
    } else {
        SOFTNESS_FLOOR
    };
    let at = |i: usize| match i {
        0 => cfg::FIELD_MAX + soft,
        i if i == steps => cfg::FIELD_MIN - soft,
        i => table[i - 1],
    };
    let x = cover * steps as f32;
    let i = (x.floor() as usize).min(steps - 1);
    let t = x - i as f32;
    at(i) + (at(i + 1) - at(i)) * t
}

/// The softness `cloud_common.wesl` feathers an edge across at the least.
const SOFTNESS_FLOOR: f32 = 1.0e-3;

/// How far below its threshold a cloud's shade begins, in softness widths:
/// `cloud_shadow.wesl` casts from a mass of 0.25 (`SHADE_EDGE_FROM`), which
/// the edge's smoothstep reaches at `threshold - 0.347 * softness`.
const SHADE_EDGE_REACH: f32 = 0.347;

/// What the clouds are drawn on, both times.
///
/// The **dome** is every direction round an eye, as corners one metre from it.
/// `cloud.wesl` puts each where the clouds begin in its direction, whichever
/// eye it is drawn for, and each pixel walks on from there. Its rings lie
/// closer toward the horizon, where the clouds' floor runs off.
///
/// The **sheet** is four corners outside of the dome, at [`SHEET_Z`]: for the
/// sun `cloud_shadow.wesl` lays them out at the clouds' floor. Each shader
/// folds up what is the other's.
///
/// Where the clouds are parted for who flies in them ([`among`]) there is a
/// dome for each part, the farthest first, and its corners' `u` says which.
///
/// With the sheet where it is, the middle of the mesh's box is one metre behind
/// its origin. That is the point what one sees through is put in order by: see
/// [`set_back`].
pub(crate) fn dome_and_sheet() -> Mesh {
    /// The heights of the rings over the horizon, degrees.
    const RINGS: [f32; 11] = [0.0, 1.0, 2.0, 3.5, 6.0, 10.0, 16.0, 25.0, 40.0, 60.0, 80.0];
    /// The last ring, all but at the top. The cap on it has corners of its
    /// own in the same places, whose `v` says which cap they are of.
    const LAST: f32 = 89.0;
    const SIDES: u32 = 32;
    let above = || RINGS.into_iter().chain([LAST]);
    let heights: Vec<f32> = (above().skip(1).map(|h| -h).collect::<Vec<_>>())
        .into_iter()
        .rev()
        .chain(above())
        .collect();
    let corner = |height: f32, side: u32| {
        let round = side as f32 / SIDES as f32 * std::f32::consts::TAU;
        let (up, out) = height.to_radians().sin_cos();
        [round.cos() * out, up, round.sin() * out]
    };
    let mut corners = Vec::new();
    let mut parts = Vec::new();
    let mut faces = Vec::new();
    for part in (0..if PARTED { 3 } else { 1 }).rev() {
        let dome = corners.len() as u32;
        for (ring, &height) in heights.iter().enumerate() {
            let ring = dome + ring as u32 * SIDES;
            for side in 0..SIDES {
                corners.push(corner(height, side));
                if ring > dome {
                    let next = (side + 1) % SIDES;
                    let (a, b) = (ring, ring - SIDES);
                    faces.extend([a + side, b + side, b + next, a + side, b + next, a + next]);
                }
            }
        }
        parts.resize(corners.len(), [part as f32, 0.0]);
        for cap in [-1.0, 1.0] {
            let first = corners.len() as u32;
            corners.extend((0..SIDES).map(|side| corner(cap * LAST, side)));
            parts.resize(corners.len(), [part as f32, cap]);
            for side in 1..SIDES - 1 {
                faces.extend([first, first + side, first + side + 1]);
            }
        }
    }
    let first = corners.len() as u32;
    corners
        .extend([[-1, -1], [1, -1], [1, 1], [-1, 1]].map(|[x, z]| [x as f32, z as f32, SHEET_Z]));
    parts.resize(corners.len(), [0.0; 2]);
    faces.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; corners.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, parts)
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
    .with_inserted_indices(Indices::U32(faces))
}

/// Where the sheet's corners are kept, outside of the dome.
const SHEET_Z: f32 = 3.0;

/// What is nearer to an eye in the clouds than this stays clear of them (m),
/// and how tall the tallest cloud is, in depths: `cloud.wesl`'s `ROOM` and
/// `TALLEST`.
const ROOM: f32 = 24.0;
const TALLEST: f32 = 1.3;

/// What the clouds of `env` are drawn with.
pub(crate) fn material(env: &Environment, maps: &maps::CloudMaps) -> CloudMaterial {
    let [r, g, b] = env.cloud_color.0;
    CloudMaterial {
        base: StandardMaterial {
            // The fragment shaders replace all colour math, so the base
            // colour only shows to tools that read the material.
            base_color: Color::srgb(r, g, b),
            unlit: true,
            // The dome is seen from inside, the sheet of the shade from above.
            cull_mode: None,
            alpha_mode: AlphaMode::Blend,
            depth_bias: CLOUD_BIAS,
            ..default()
        },
        extension: CloudExtension {
            uniforms: cloud_uniforms(env, &crate::sky::sky_uniforms(env)),
            map: maps.map.clone(),
            curls: maps.curls.clone(),
            peaks: None,
        },
    }
}

/// The clouds, as they stand in the world: under every eye's sky.
pub(crate) fn deck(mesh: Handle<Mesh>, material: Handle<CloudMaterial>) -> impl Bundle {
    (
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::default(),
        // The ground's height under the camera, for the shadow pass.
        MeshTag::new(0),
        // The shaders say where it is.
        NoFrustumCulling,
        CloudLayer,
    )
}

/// So much farther than they are do the clouds count as being when what one
/// sees through is put in order (m), farthest first: they are drawn before
/// all of it, the water too ([`WATER_BIAS`]). From under the clouds that is
/// right for every eye, whichever way it looks: smoke, rain and glass are
/// before them.
const CLOUD_BIAS: f32 = 2.0 * WATER_BIAS;

/// How far behind the eye the clouds are put to take so much of their bias
/// back ([`CLOUD_BIAS`]), for an eye `over` their floor (m).
///
/// From over them they come after the water, and after whatever burns or
/// blows under them: that is no nearer than their floor. What flies about the
/// eye comes after them. And in them they begin where the room round the eye
/// ends.
pub(crate) fn set_back(over: f32) -> f32 {
    if over < 0.0 {
        1.0
    } else {
        -CLOUD_BIAS - over.max(ROOM)
    }
}

/// Keep the clouds with the camera every frame: at it, turned as it is, so
/// that they are put in order where [`set_back`] says, and tagged with the
/// ground's height under it.
///
/// Where a cloud is comes from world XZ and the room's `cloud_height` alone,
/// so moving the entity never moves a cloud. The shade is drawn round the
/// place the entity stands at.
///
/// The [`MeshTag`] is the height of the ground under the camera, which the
/// shadow pass (`cloud_shadow.wesl`) takes for the ground a cloud's shade
/// lands on when it fades the shade out before the cascades end. A tag is
/// per-instance data, so the material is never touched for it. Over no
/// heightmap the camera's own height stands in. Every write is guarded by
/// a comparison, so a still camera changes nothing.
pub fn track_cloud_layer_to_camera(
    camera: Query<&GlobalTransform, (crate::camera::IsWorldCamera, Without<CloudLayer>)>,
    heightmap: Option<Res<crate::terrain::FinishedHeightMap>>,
    materials: Res<Assets<CloudMaterial>>,
    mut cloud_layer: Query<
        (&MeshMaterial3d<CloudMaterial>, &mut Transform, &mut MeshTag),
        With<CloudLayer>,
    >,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let eye = camera.translation();
    let ground = heightmap.map_or(eye.y, |h| h.world_height_at(eye.x, eye.z));
    for (material, mut transform, mut tag) in cloud_layer.iter_mut() {
        let back = materials
            .get(&material.0)
            .map_or(1.0, |m| set_back(eye.y - m.extension.uniforms.height));
        transform.set_if_neq(Transform {
            translation: eye,
            rotation: camera.rotation(),
            scale: Vec3::splat(back),
        });
        tag.set_if_neq(MeshTag::new(ground.to_bits()));
    }
}

/// Keep the deck's shade inside the sun's shadow cascades: write the
/// cascades' reach into [`CloudUniforms::shadow_reach`] when the sun's
/// [`CascadeShadowConfig`] changes (#1475 re-cuts it as the camera zooms).
/// A reach within [`cfg::REACH_RETUNE_SHARE`] of the one written is left,
/// so a zoom does not rebuild the material every frame: the shade's fade is
/// broad enough that the lag never shows.
pub fn follow_shadow_reach(
    suns: Query<&CascadeShadowConfig, (With<DirectionalLight>, Changed<CascadeShadowConfig>)>,
    decks: Query<&MeshMaterial3d<CloudMaterial>, With<CloudLayer>>,
    mut materials: ResMut<Assets<CloudMaterial>>,
) {
    let Some(reach) = suns.iter().find_map(|config| config.bounds.last().copied()) else {
        return;
    };
    if !reach.is_finite() || reach <= 0.0 {
        return;
    }
    for handle in decks.iter() {
        let Some(current) = materials
            .get(&handle.0)
            .map(|m| m.extension.uniforms.shadow_reach)
        else {
            continue;
        };
        if (reach - current).abs() <= cfg::REACH_RETUNE_SHARE * current.abs() {
            continue;
        }
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.extension.uniforms.shadow_reach = reach;
        }
    }
}

/// A cloud deck, its material, and whether it is out of the shadow pass.
type DeckCasting<'a> = (
    Entity,
    &'a MeshMaterial3d<CloudMaterial>,
    Has<NotShadowCaster>,
);

/// Take the deck out of the shadow pass when it would cast nothing - no
/// shadow strength, or no clouds - and put it back when it would: the
/// shadow pass runs the deck's shader over every texel of every cascade,
/// which a clear sky need not pay. Writes only a change.
pub fn cast_cloud_shadows(
    mut commands: Commands,
    decks: Query<DeckCasting, With<CloudLayer>>,
    materials: Res<Assets<CloudMaterial>>,
) {
    for (deck, handle, excluded) in decks.iter() {
        let Some(material) = materials.get(&handle.0) else {
            continue;
        };
        let casts = casts_shadow(&material.extension.uniforms);
        if casts && excluded {
            commands.entity(deck).remove::<NotShadowCaster>();
        } else if !casts && !excluded {
            commands.entity(deck).insert(NotShadowCaster);
        }
    }
}

/// Whether a deck with these uniforms shades anything: some strength,
/// some density, and cloud thick enough to cast where the field can reach.
pub(crate) fn casts_shadow(u: &CloudUniforms) -> bool {
    u.shadow_strength > 0.0
        && u.density > 0.0
        && u.threshold - SHADE_EDGE_REACH * u.softness.max(SOFTNESS_FLOOR) < cfg::FIELD_MAX
}

/// Hide the cloud deck under an orthographic world camera (#1603), and show
/// it again under a perspective one. Looking down, as an orthographic camera
/// always does, the view never shows the sky the deck hangs in; and that
/// view is a box reaching back behind the camera, tall enough at a wide zoom
/// to hold the deck between the camera and the ground - a sheet of cloud
/// over the frame. A hidden deck casts no shadow either, so the clouds'
/// shade leaves the ground with it. Hidden too in a region that no daylight
/// comes into (#2103). Writes only a change.
pub fn hide_cloud_deck(
    camera: Query<&Projection, crate::camera::IsWorldCamera>,
    drawn: Option<Res<crate::drawn_environment::DrawnEnvironment>>,
    mut decks: Query<&mut Visibility, With<CloudLayer>>,
) {
    let Ok(projection) = camera.single() else {
        return;
    };
    let wanted = match projection {
        Projection::Orthographic(_) => Visibility::Hidden,
        _ if drawn.is_some_and(|drawn| !drawn.outside_shows()) => Visibility::Hidden,
        _ => Visibility::Inherited,
    };
    for mut visibility in decks.iter_mut() {
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The deck is hidden while the world camera is orthographic and shown
    /// again when it is not (#1603).
    #[test]
    fn the_deck_hides_under_an_orthographic_camera() {
        let mut app = App::new();
        app.add_systems(Update, hide_cloud_deck);
        let camera = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                crate::camera::WorldCamera,
                Projection::Orthographic(OrthographicProjection::default_3d()),
            ))
            .id();
        let deck = app
            .world_mut()
            .spawn((CloudLayer, Visibility::Inherited))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(deck),
            Some(&Visibility::Hidden)
        );
        *app.world_mut()
            .get_mut::<Projection>(camera)
            .expect("a lens") = Projection::Perspective(default());
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(deck),
            Some(&Visibility::Inherited)
        );
    }

    /// The block's size is what the WebGL2 uniform binding is validated
    /// against, and only a browser would otherwise say it broke.
    #[test]
    fn the_uniform_block_is_16_byte_aligned() {
        let size = CloudUniforms::min_size().get();
        assert_eq!(
            size % 16,
            0,
            "CloudUniforms is {size} bytes - WebGL2 needs a multiple of 16"
        );
    }

    /// The Rust and WGSL declarations of the block are two hand-written
    /// copies of one layout, and nothing in the build compiles the shader:
    /// a field added to one and not the other reads every later field at
    /// the wrong offset, and the deck draws wrongly or not at all with no
    /// error anywhere. The list is [`CloudUniforms`]'s fields in order.
    #[test]
    fn the_wgsl_block_mirrors_the_rust_one() {
        let src = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/shaders/cloud_common.wesl"
        ))
        .expect("cloud_common.wesl is a tracked asset");
        let head = "struct CloudUniforms {";
        let start = src.find(head).expect("struct not found") + head.len();
        let body = &src[start..start + src[start..].find("};").expect("unterminated struct")];
        let fields: Vec<(String, String)> = body
            .lines()
            .map(|l| l.split("//").next().unwrap_or("").trim())
            .filter(|l| l.contains(':'))
            .map(|l| {
                let (name, ty) = l.split_once(':').expect("filtered on ':'");
                (
                    name.trim().to_string(),
                    ty.trim().trim_end_matches(',').to_string(),
                )
            })
            .collect();
        // Naming every field, with no `..`, makes a field added to the Rust
        // struct alone a compile error here: the list below must grow too.
        let CloudUniforms {
            color: _,
            shadow_color: _,
            sky_zenith: _,
            sky_look: _,
            wind_dir: _,
            threshold: _,
            density: _,
            softness: _,
            speed: _,
            scale: _,
            shadow_strength: _,
            shadow_reach: _,
            height: _,
            depth: _,
            steps: _,
            peaks: _,
            splits: _,
        } = CloudUniforms::default();
        let expected = [
            ("color", "vec4<f32>"),
            ("shadow_color", "vec4<f32>"),
            ("sky_zenith", "vec4<f32>"),
            ("sky_look", "vec4<f32>"),
            ("peaks", "vec4<f32>"),
            ("splits", "vec4<f32>"),
            ("wind_dir", "vec2<f32>"),
            ("threshold", "f32"),
            ("density", "f32"),
            ("softness", "f32"),
            ("speed", "f32"),
            ("scale", "f32"),
            ("shadow_strength", "f32"),
            ("shadow_reach", "f32"),
            ("height", "f32"),
            ("depth", "f32"),
            ("steps", "f32"),
        ];
        let expected: Vec<(String, String)> = expected
            .iter()
            .map(|(n, t)| (n.to_string(), t.to_string()))
            .collect();
        assert_eq!(fields, expected);
    }

    /// The colours reach the shader linear: the record stores sRGB, and
    /// the shader lights them in linear light (they were read as linear
    /// before #1673, which washed every shadow colour out).
    #[test]
    fn the_colours_reach_the_shader_linear() {
        let env = Environment {
            cloud_color: crate::pds::Fp3([1.0, 0.5, 0.0]),
            cloud_shadow_color: crate::pds::Fp3([0.55, 0.62, 0.72]),
            ..default()
        };
        let u = cloud_uniforms(&env, &crate::sky::sky_uniforms(&env));
        assert!((u.color.x - 1.0).abs() < 1e-5, "{:?}", u.color);
        assert!((u.color.y - 0.214).abs() < 1e-3, "{:?}", u.color);
        assert!(u.color.z.abs() < 1e-5, "{:?}", u.color);
        assert!(
            (u.shadow_color.x - 0.263).abs() < 1e-3,
            "{:?}",
            u.shadow_color
        );
        assert!(
            (u.shadow_color.z - 0.477).abs() < 1e-3,
            "{:?}",
            u.shadow_color
        );
    }

    /// The deck hazes into the sky the same environment draws.
    #[test]
    fn the_deck_hazes_into_its_rooms_sky() {
        let env = Environment::default();
        let sky = crate::sky::sky_uniforms(&env);
        let u = cloud_uniforms(&env, &sky);
        assert_eq!(u.sky_zenith, sky.zenith);
        assert_eq!(u.sky_look, sky.look);
    }

    /// The threshold falls as the cover rises, from a softness clear of
    /// anything the field reaches at no cover to a softness under it at full
    /// cover, and halves the sky at the field's median.
    #[test]
    fn the_threshold_runs_from_clear_to_overcast() {
        let soft = 0.18;
        assert_eq!(threshold(0.0, soft), cfg::FIELD_MAX + soft);
        assert_eq!(threshold(1.0, soft), cfg::FIELD_MIN - soft);
        assert!((threshold(0.5, soft) - 0.499).abs() < 1e-3);
        let mut last = f32::INFINITY;
        for i in 0..=100 {
            let t = threshold(i as f32 / 100.0, soft);
            assert!(t < last, "{i}: {t} after {last}");
            last = t;
        }
        assert_eq!(threshold(f32::NAN, soft), threshold(0.0, soft));
        assert_eq!(threshold(-1.0, soft), threshold(0.0, soft));
        assert_eq!(threshold(2.0, soft), threshold(1.0, soft));
        assert_eq!(threshold(0.0, f32::NAN), cfg::FIELD_MAX + SOFTNESS_FLOOR);
        // Between the ends, the measured table, a twentieth of cover apart.
        assert_eq!(threshold(0.05, soft), cfg::FIELD_THRESHOLDS[0]);
        assert_eq!(threshold(0.95, soft), cfg::FIELD_THRESHOLDS[18]);
    }

    /// A cover covers that share of the sky: the share of the map above each
    /// cover's threshold is the cover within two points, and no part of it
    /// lies outside of the range the thresholds are made for.
    #[test]
    fn a_cover_covers_its_share_of_the_sky() {
        let samples = maps::tests::map();
        for cover in [0.1, 0.25, 0.45, 0.6, 0.75, 0.9] {
            let t = threshold(cover, cfg::SOFTNESS);
            let share = samples.iter().filter(|&&n| n > t).count() as f32 / samples.len() as f32;
            assert!(
                (share - cover).abs() < 0.02,
                "cover {cover}: threshold {t} covers {share}"
            );
        }
        let max = samples.iter().copied().fold(f32::MIN, f32::max);
        assert!(max < cfg::FIELD_MAX, "the field reached {max}");
        let min = samples.iter().copied().fold(f32::MAX, f32::min);
        assert!(min > cfg::FIELD_MIN, "the field reached {min}");
    }

    /// No cover draws not a wisp and a whole cover not a gap, however soft
    /// the edges - the editor runs the softness up to 1 (#1673's critic: at
    /// the default softness a cover of 0 still drew wisps, and the slant law
    /// thickened them into a band along the horizon).
    #[test]
    fn the_ends_of_the_cover_are_clear_and_whole() {
        let smoothstep = |e0: f32, e1: f32, x: f32| {
            let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let samples = maps::tests::map();
        for soft in [0.001, 0.1, 0.18, 0.28, 0.6, 1.0] {
            let clear = threshold(0.0, soft);
            let whole = threshold(1.0, soft);
            for &n in &samples {
                assert_eq!(
                    smoothstep(clear - soft, clear + soft, n),
                    0.0,
                    "{soft}: {n}"
                );
                assert_eq!(
                    smoothstep(whole - soft, whole + soft, n),
                    1.0,
                    "{soft}: {n}"
                );
            }
        }
        let env = Environment {
            cloud_cover: crate::pds::Fp(0.0),
            ..default()
        };
        assert!(!casts_shadow(&cloud_uniforms(
            &env,
            &crate::sky::sky_uniforms(&env)
        )));
    }

    /// Broken cloud casts its full shade; an overcast's eases away, to none
    /// under a whole one.
    #[test]
    fn the_shade_eases_away_under_an_overcast() {
        assert_eq!(shadow_strength(0.3), cfg::SHADOW_STRENGTH);
        assert_eq!(shadow_strength(cfg::OVERCAST_FROM), cfg::SHADOW_STRENGTH);
        let mut last = cfg::SHADOW_STRENGTH;
        for i in 1..=20 {
            let cover = cfg::OVERCAST_FROM + (1.0 - cfg::OVERCAST_FROM) * i as f32 / 20.0;
            let s = shadow_strength(cover);
            assert!(s < last, "{cover}: {s} after {last}");
            last = s;
        }
        assert_eq!(shadow_strength(1.0), 0.0);
        assert_eq!(shadow_strength(f32::NAN), cfg::SHADOW_STRENGTH);
    }

    /// Clouds are as tall as their width says, flatter where they close up,
    /// thin where they hang low, and never out of bounds.
    #[test]
    fn clouds_are_as_tall_as_they_are_wide() {
        assert_eq!(depth(300.0, 0.4, 250.0), 300.0 * cfg::DEPTH_SHARE);
        let closed = 300.0 * cfg::DEPTH_SHARE * cfg::OVERCAST_DEPTH;
        assert!((depth(300.0, 1.0, 250.0) - closed).abs() < 0.01);
        assert_eq!(depth(300.0, 0.4, 20.0), 20.0 * cfg::LOW_DEPTH);
        assert_eq!(depth(1.0, 0.4, 250.0), cfg::DEPTHS.0);
        assert_eq!(depth(1.0e6, 0.4, 1.0e5), cfg::DEPTHS.1);
        for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for tall in [
                depth(odd, 0.4, 250.0),
                depth(300.0, 0.4, odd),
                depth(300.0, odd, 250.0),
            ] {
                assert!(
                    (cfg::DEPTHS.0..=cfg::DEPTHS.1).contains(&tall),
                    "{odd}: {tall}"
                );
            }
        }
    }

    /// The numbers the shaders and this module both hold are the same.
    #[test]
    fn the_shaders_hold_the_same_numbers() {
        let shader = |name: &str| {
            std::fs::read_to_string(format!(
                "{}/assets/shaders/{name}",
                env!("CARGO_MANIFEST_DIR")
            ))
            .expect("a tracked asset")
        };
        let clouds = shader("cloud.wesl");
        for (name, value) in [("ROOM", ROOM), ("TALLEST", TALLEST)] {
            let line = format!("const {name}: f32 = {value:?};");
            assert!(clouds.contains(&line), "{line}");
        }
        let line = format!("const MAP_UNITS: f32 = {:?};", maps::MAP_UNITS as f32);
        assert!(shader("cloud_common.wesl").contains(&line), "{line}");
    }

    /// The middle of the mesh's box lies one metre behind its origin: the
    /// clouds are put in order by it ([`set_back`]). Every corner is one of a
    /// dome, a metre from the eye, or one of the sheet's four.
    #[test]
    fn the_clouds_are_sorted_by_a_point_behind_the_eye() {
        let mesh = dome_and_sheet();
        let corners = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|corners| corners.as_float3())
            .expect("corners");
        let most = |fold: fn(Vec3, Vec3) -> Vec3| {
            let all = corners.iter().copied().map(Vec3::from_array);
            all.reduce(fold).expect("a corner")
        };
        let middle = (most(Vec3::min) + most(Vec3::max)) * 0.5;
        assert!((middle - Vec3::Z).length() < 1.0e-5, "{middle}");
        let (sheet, dome): (Vec<[f32; 3]>, Vec<_>) = corners.iter().partition(|c| c[2] == SHEET_Z);
        assert_eq!(sheet.len(), 4);
        for corner in dome {
            assert!((Vec3::from_array(corner).length() - 1.0).abs() < 1.0e-5);
        }

        // How far ahead they count as being, in all.
        let counts = |over: f32| -CLOUD_BIAS - set_back(over);
        assert!(counts(-1.0) > -WATER_BIAS + 50_000.0, "behind all water");
        assert!((counts(5.0) - ROOM).abs() < 0.05);
        assert!((counts(400.0) - 400.0).abs() < 0.05);
    }

    /// Whichever way one looks there is a face of the dome, once: a gap in it
    /// would be a hole in an overcast.
    #[test]
    fn the_dome_has_no_gap() {
        let mesh = dome_and_sheet();
        let corners = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|corners| corners.as_float3())
            .expect("corners");
        let Some(Indices::U32(faces)) = mesh.indices() else {
            panic!("faces");
        };
        let faces: Vec<[Vec3; 3]> = (faces.as_chunks::<3>().0.iter())
            .map(|face| face.map(|i| Vec3::from_array(corners[i as usize])))
            .filter(|face| face[0].z != SHEET_Z)
            .collect();
        for height in [
            -89.9, -89.4, -88.7, -47.0, -0.3, 0.4, 5.0, 33.0, 79.0, 88.9, 89.1, 89.6, 89.9_f32,
        ] {
            for turn in [3.0, 94.0, 181.7, 290.3_f32] {
                let (up, out) = height.to_radians().sin_cos();
                let (z, x) = turn.to_radians().sin_cos();
                let way = Vec3::new(x * out, up, z * out);
                let meets = |[a, b, c]: &[Vec3; 3]| {
                    let sides = [(a, b), (b, c), (c, a)].map(|(p, q)| p.cross(*q).dot(way));
                    a.dot(way) > 0.0
                        && (sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0))
                };
                let met = faces.iter().filter(|face| meets(face)).count();
                assert_eq!(met, 1, "{height} degrees up, turned {turn}");
            }
        }
    }

    /// An app with one deck of clouds in it, for `env`.
    fn a_deck(env: &Environment) -> (App, Entity, Handle<CloudMaterial>) {
        let mut app = App::new();
        app.init_resource::<Assets<CloudMaterial>>();
        let handle = app
            .world_mut()
            .resource_mut::<Assets<CloudMaterial>>()
            .add(CloudMaterial {
                base: StandardMaterial::default(),
                extension: CloudExtension {
                    uniforms: cloud_uniforms(env, &crate::sky::sky_uniforms(env)),
                    ..default()
                },
            });
        let deck = app
            .world_mut()
            .spawn((
                CloudLayer,
                MeshMaterial3d(handle.clone()),
                Transform::default(),
                MeshTag::new(0),
            ))
            .id();
        (app, deck, handle)
    }

    fn an_eye(app: &mut App, at: Vec3) -> Entity {
        app.world_mut()
            .spawn((
                Camera3d::default(),
                crate::camera::WorldCamera,
                GlobalTransform::from_translation(at),
            ))
            .id()
    }

    /// The deck goes with the camera and turns with it, as far ahead as it is
    /// to be sorted at, and tags itself with the ground under the camera -
    /// which, over no heightmap, is the camera's own height.
    #[test]
    fn the_deck_follows_the_camera_and_tags_the_ground() {
        let (mut app, deck, _) = a_deck(&Environment::default());
        app.add_systems(Update, track_cloud_layer_to_camera);
        let at = Vec3::new(30.0, 12.0, -40.0);
        let eye = an_eye(&mut app, at);
        let turned = Quat::from_rotation_y(0.7);
        app.world_mut()
            .entity_mut(eye)
            .insert(GlobalTransform::from(
                Transform::from_translation(at).with_rotation(turned),
            ));
        app.update();
        let transform = app.world().get::<Transform>(deck).expect("a transform");
        assert_eq!(transform.translation, at);
        assert!(transform.rotation.angle_between(turned) < 1.0e-3);
        assert_eq!(transform.scale, Vec3::splat(set_back(-1.0)));
        let tag = app.world().get::<MeshTag>(deck).expect("a tag");
        assert_eq!(f32::from_bits(tag.value), 12.0);
    }

    /// What no record says stays as it is when the environment changes.
    #[test]
    fn a_change_of_the_record_keeps_what_it_does_not_say() {
        let env = Environment::default();
        let fresh = cloud_uniforms(&env, &crate::sky::sky_uniforms(&env));
        let now = CloudUniforms {
            shadow_reach: 7.0,
            steps: 21.0,
            peaks: Vec4::ONE,
            splits: Vec4::splat(2.0),
            density: fresh.density + 1.0,
            ..fresh
        };
        let kept = fresh.keeping(&now);
        assert_eq!(kept.density, fresh.density);
        assert_eq!(
            CloudUniforms {
                density: now.density,
                ..kept
            },
            now
        );
    }

    /// A deck with no strength, no density or no cloud the field can reach
    /// casts nothing, and leaves the shadow pass.
    #[test]
    fn a_deck_that_shades_nothing_leaves_the_shadow_pass() {
        let env = Environment::default();
        let base = cloud_uniforms(&env, &crate::sky::sky_uniforms(&env));
        assert!(casts_shadow(&base));
        for u in [
            CloudUniforms {
                shadow_strength: 0.0,
                ..base
            },
            CloudUniforms {
                density: 0.0,
                ..base
            },
            CloudUniforms {
                threshold: 1.0,
                softness: 0.05,
                ..base
            },
        ] {
            assert!(!casts_shadow(&u), "{u:?}");
        }

        let (mut app, deck, handle) = a_deck(&env);
        app.add_systems(Update, cast_cloud_shadows);
        app.world_mut().entity_mut(deck).insert(NotShadowCaster);
        app.update();
        assert!(app.world().get::<NotShadowCaster>(deck).is_none());
        app.world_mut()
            .resource_mut::<Assets<CloudMaterial>>()
            .get_mut(&handle)
            .expect("the material")
            .extension
            .uniforms
            .shadow_strength = 0.0;
        app.update();
        assert!(app.world().get::<NotShadowCaster>(deck).is_some());
    }

    /// The shade's reach follows the sun's cascades, and a change too small
    /// to see leaves the material alone.
    #[test]
    fn the_shadow_reach_follows_the_cascades() {
        let (mut app, _, handle) = a_deck(&Environment::default());
        app.add_systems(Update, follow_shadow_reach);
        let sun = app
            .world_mut()
            .spawn((
                DirectionalLight::default(),
                crate::shadow_reach::cascades(crate::shadow_reach::Reach {
                    first_far: 40.0,
                    max: 350.0,
                }),
            ))
            .id();
        let reach = |app: &App| {
            app.world()
                .resource::<Assets<CloudMaterial>>()
                .get(&handle)
                .expect("the material")
                .extension
                .uniforms
                .shadow_reach
        };
        app.update();
        let first = reach(&app);
        assert!((first - 350.0).abs() < 0.01, "{first}");
        *app.world_mut()
            .get_mut::<CascadeShadowConfig>(sun)
            .expect("cascades") = crate::shadow_reach::cascades(crate::shadow_reach::Reach {
            first_far: 40.0,
            max: 351.0,
        });
        app.update();
        assert_eq!(reach(&app), first, "a 0.3% change is not one");
    }
}
