//! Fires drawn from flame books: an emitter whose record carries a
//! [`FireLook`].
//!
//! A book (`symbios_texture::fire_book`) is a sheet of moments of a small
//! simulated fire. Three things are drawn from one, by one material kind and
//! one shader (`assets/shaders/fire.wesl`):
//!
//! * **Standing flames** ([`Flame`]): a few quads, children of the emitter,
//!   spawned once. The shader plays the book by the clock, each flame from its
//!   own moment, at its own pace, mirrored or not, out of its own seed's
//!   channel - all packed into one `MeshTag` ([`flame_tag`]) - and turns it to
//!   the eye. So a burning fire costs the CPU nothing a frame, and a held
//!   emitter ([`super::EmitterHeld`]) hides its flames as it hides everything
//!   under it.
//! * **Smoke** and **embers** ([`Puff`]): particles, let go, moved and retired
//!   by the emitter's own systems like any other; only what they are drawn
//!   with differs, and their age reaches the shader in the tag.
//!
//! # What it costs
//!
//! One draw call for a fire's flames, whatever their number: one mesh, one
//! material a look, and the looks come from a kit, so a street of torches
//! shares one ([`FireMaterials`]). A book is an image of one or two megabytes,
//! baked once a session on the offload workers the first time a fire of its
//! kind is in view of the compiler, and shared by every fire of the kind.
//! Until it lands the fire is not drawn; if it never does
//! (`GenResult::Unanswered`, a stale worker), the emitter is drawn the old way.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    camera::{
        primitives::Aabb,
        visibility::{NoAutoAabb, NoFrustumCulling},
    },
    color::ColorToComponents,
    ecs::hierarchy::ChildOf,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::{NotShadowCaster, NotShadowReceiver},
    math::{Vec3A, Vec4},
    mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{Material, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
    tasks::Task,
};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};
use symbios_texture::fire_book::{FireBook, FireBookKind};

use super::ParticleEmitter;
use crate::drawn_environment::{DrawEnvironmentSet, DrawnEnvironment};
use crate::offload::{GenJob, GenResult};
use crate::pds::{Environment, FireBookName, FireLook};

const FIRE_SHADER_PATH: &str = "shaders/fire.wesl";

/// A flame's box in its own scaled frame, as it stands upright: what a
/// selection is drawn round and a name tag stands over. The shader leans it
/// back and the wind bends it out of that box, so no flame is culled by it
/// ([`NoFrustumCulling`]): a box with room for both was three times as wide as
/// the brazier the flame stood on, and four corners cost nothing to draw.
const FLAME_BOX: Aabb = Aabb {
    center: Vec3A::new(0.0, 0.5, 0.0),
    half_extents: Vec3A::new(0.5, 0.5, 0.5),
};

/// How far a puff's roll starts from upright, and how fast it goes on turning
/// (radians, radians a second). Small: a puff is lit from above and below in
/// its book, and one turned on its side would be lit from the side.
const PUFF_ROLL: f32 = 0.5;
const PUFF_SPIN: f32 = 0.12;

/// The share of the wind a puff of smoke takes on, reached over its first
/// seconds: smoke close over a fire is held up by it and leans later.
const SMOKE_DRIFT: f32 = 0.3;

/// How hard a fire's eddies push an ember about (m/s2).
const EMBER_EDDY: f32 = 2.5;

// ---------------------------------------------------------------------------
// The books
// ---------------------------------------------------------------------------

/// Where a kind of book stands.
#[derive(Default)]
enum Shelf {
    /// No fire of its kind has been seen.
    #[default]
    Empty,
    Baking(Task<GenResult>),
    Ready(Handle<Image>),
    /// It never came: fires of its kind are drawn the old way.
    Failed,
}

/// The flame books, a shelf a kind. Kept for the session: the five together
/// are about six megabytes.
#[derive(Resource, Default)]
pub struct FireBooks {
    shelves: [Shelf; FireBookKind::ALL.len()],
}

impl FireBooks {
    fn shelf(&mut self, kind: FireBookKind) -> &mut Shelf {
        let at = FireBookKind::ALL
            .iter()
            .position(|known| *known == kind)
            .expect("a kind is one of all kinds");
        &mut self.shelves[at]
    }

    /// Books asked for and not yet here: a picture waits for them.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn baking(&self) -> usize {
        self.shelves
            .iter()
            .filter(|shelf| matches!(shelf, Shelf::Baking(_)))
            .count()
    }
}

/// The book every fire of `kind` is drawn from. The seeds were picked by eye
/// from the first sixteen of each: the ones whose loop has no dull stretch.
/// One image holds three, a channel each, so three flames side by side are
/// three different fires.
pub fn book_of(kind: FireBookKind) -> FireBook {
    let seeds: &[u32] = match kind {
        FireBookKind::Calm => &[1, 2, 3],
        FireBookKind::Tongues => &[1, 2, 5],
        FireBookKind::Sheet => &[1, 5, 14],
        FireBookKind::Jet => &[1, 2, 4],
        // Smoke spends the channels on its light.
        FireBookKind::Smoke => &[1],
    };
    FireBook {
        kind,
        seeds: seeds.to_vec(),
        // The wide fire is the dear one, and its licks are large in their
        // cell: three quarters of the texels bake in under half the time.
        detail: if kind == FireBookKind::Sheet {
            0.75
        } else {
            1.0
        },
    }
}

/// Moments a second at a pace of 1.
fn natural_speed(kind: Option<FireBookKind>) -> f32 {
    match kind {
        Some(FireBookKind::Calm) => 26.0,
        Some(FireBookKind::Sheet) => 28.0,
        Some(FireBookKind::Jet) => 36.0,
        _ => 30.0,
    }
}

/// The book a name is drawn from; `None` for embers, which need no picture,
/// and for a word this client does not know.
fn kind_of(name: &FireBookName) -> Option<FireBookKind> {
    Some(match name {
        FireBookName::Calm => FireBookKind::Calm,
        FireBookName::Tongues => FireBookKind::Tongues,
        FireBookName::Sheet => FireBookKind::Sheet,
        FireBookName::Jet => FireBookKind::Jet,
        FireBookName::Smoke => FireBookKind::Smoke,
        FireBookName::Embers | FireBookName::Other(_) => return None,
    })
}

/// A finished bake as an image, or `None` for an answer that is not one.
fn image_of(result: GenResult) -> Option<Image> {
    let GenResult::FireBook(data) = result else {
        return None;
    };
    // A worker's answer is trusted for its meaning, not for its length: the
    // upload reads as many bytes as the size says there are.
    let expected: usize = (0..data.mip_level_count)
        .map(|level| {
            (data.width >> level).max(1) as usize * (data.height >> level).max(1) as usize * 4
        })
        .sum();
    if data.width == 0 || data.height == 0 || data.pixels.len() != expected {
        return None;
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: data.width,
            height: data.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = data.mip_level_count;
    image.data = Some(data.pixels);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    Some(image)
}

// ---------------------------------------------------------------------------
// The material
// ---------------------------------------------------------------------------

/// What `fire.wesl` is given: eight `Vec4`s, field for field its
/// `FireUniforms`.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
pub struct FireUniforms {
    pub rim: Vec4,
    pub body: Vec4,
    pub heart: Vec4,
    pub book: Vec4,
    pub cell: Vec4,
    pub sky: Vec4,
    pub start: Vec4,
    pub end: Vec4,
}

/// A fire's material: one book, one look.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct FireMaterial {
    #[uniform(0)]
    pub uniforms: FireUniforms,
    /// The book; `None` for embers, whose shape the shader draws itself.
    #[texture(1)]
    #[sampler(2)]
    pub pages: Option<Handle<Image>>,
}

impl Material for FireMaterial {
    fn vertex_shader() -> ShaderRef {
        FIRE_SHADER_PATH.into()
    }

    fn fragment_shader() -> ShaderRef {
        FIRE_SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    /// The quads turn to the camera themselves, mirrored or not.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

/// The air round every fire, as the room is drawn now: the light of its sky,
/// which smoke is seen by, and its wind, which bends flames and carries smoke.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct FireAir {
    sky: Vec3,
    /// m/s along world x and z.
    wind: Vec2,
}

impl FireAir {
    fn of(env: &Environment) -> Self {
        let [x, z] = env.cloud_wind_dir.0;
        // The sky's light as what falls takes it (`weather::precipitation`).
        let sky = (crate::sky::drawn_sky(env).zenith.truncate()
            + crate::sky::drawn_fog(env).truncate())
            * 0.5;
        Self {
            sky,
            wind: Vec2::new(x, z).normalize_or_zero() * env.cloud_speed.0.max(0.0),
        }
    }

    /// How far smoke of age `age` (s) is carried in `dt`.
    pub(super) fn drift(&self, age: f32, dt: f32) -> Vec3 {
        let taken = SMOKE_DRIFT * (age * 0.5).min(1.0) * dt;
        Vec3::new(self.wind.x, 0.0, self.wind.y) * taken
    }

    /// The uniforms with this air in them.
    fn over(&self, mut uniforms: FireUniforms) -> FireUniforms {
        uniforms.cell.z = self.wind.x;
        uniforms.cell.w = self.wind.y;
        uniforms.sky = self.sky.extend(0.0);
        uniforms
    }
}

/// The shader's four kinds (`fire.wesl`'s constants).
fn drawn_as(name: &FireBookName) -> f32 {
    match name {
        FireBookName::Jet => 1.0,
        FireBookName::Smoke => 2.0,
        FireBookName::Embers => 3.0,
        _ => 0.0,
    }
}

/// An emitter's look as the shader is told it, in still, dark air.
fn uniforms_of(emitter: &ParticleEmitter, look: &FireLook) -> FireUniforms {
    let colour = |c: [f32; 3], w: f32| Vec3::from_array(c).extend(w);
    let kind = kind_of(&look.book);
    let (cols, rows, frames, cell) = match kind {
        Some(kind) => {
            let (cols, rows) = kind.layout();
            (cols, rows, kind.frames(), book_of(kind).cell())
        }
        None => (1, 1, 1, (1, 1)),
    };
    // Only a puff is drawn by the emitter's own colours. Left out of the
    // others, so two fires that differ in what an old client draws still
    // share a material.
    let (start, end) = if look.book == FireBookName::Smoke {
        (
            emitter.start_color.to_vec4(),
            // An old client fades a puff out by its last alpha; here the book
            // and the shader do, so the last alpha is read as thickness only
            // where it says more than "gone".
            emitter
                .end_color
                .to_vec3()
                .extend(emitter.end_color.alpha.max(emitter.start_color.alpha)),
        )
    } else {
        (Vec4::ZERO, Vec4::ZERO)
    };
    FireUniforms {
        rim: colour(look.rim.0, look.strength.0),
        body: colour(look.body.0, look.cover.0),
        heart: colour(look.heart.0, drawn_as(&look.book)),
        book: Vec4::new(
            cols as f32,
            rows as f32,
            frames as f32,
            natural_speed(kind) * look.pace.0,
        ),
        cell: Vec4::new(0.5 / cell.0 as f32, 0.5 / cell.1 as f32, 0.0, 0.0),
        sky: Vec4::ZERO,
        start,
        end,
    }
}

/// Every look in use, by what the shader is told of it: a street of torches is
/// one material and, side by side, one draw. Ids and not handles, so a look
/// nobody burns with any more is freed.
#[derive(Resource, Default)]
pub struct FireMaterials {
    by_look: HashMap<[u32; 32], AssetId<FireMaterial>>,
}

impl FireMaterials {
    /// Looks remembered before the ones no longer in use are dropped.
    const TIDY_AT: usize = 64;

    fn get(
        &mut self,
        materials: &mut Assets<FireMaterial>,
        still: FireUniforms,
        air: &FireAir,
        pages: Option<Handle<Image>>,
    ) -> Handle<FireMaterial> {
        let key = key_of(&still);
        if let Some(handle) = self
            .by_look
            .get(&key)
            .and_then(|id| materials.get_strong_handle(*id))
        {
            return handle;
        }
        if self.by_look.len() >= Self::TIDY_AT {
            self.by_look.retain(|_, id| materials.contains(*id));
        }
        let handle = materials.add(FireMaterial {
            uniforms: air.over(still),
            pages,
        });
        self.by_look.insert(key, handle.id());
        handle
    }
}

/// A look's numbers, bit for bit.
fn key_of(uniforms: &FireUniforms) -> [u32; 32] {
    let rows = [
        uniforms.rim,
        uniforms.body,
        uniforms.heart,
        uniforms.book,
        uniforms.cell,
        uniforms.sky,
        uniforms.start,
        uniforms.end,
    ];
    core::array::from_fn(|i| rows[i / 4][i % 4].to_bits())
}

/// The one quad everything here is drawn on: a unit square whose corners the
/// shader places by their `UV_0`. In the render world alone, so the editor's
/// ray casts, which know nothing of where the shader puts it, pass it by.
#[derive(Resource)]
pub struct FireQuad(Handle<Mesh>);

impl FromWorld for FireQuad {
    fn from_world(world: &mut World) -> Self {
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![
                [-0.5, -0.5, 0.0],
                [0.5, -0.5, 0.0],
                [0.5, 0.5, 0.0],
                [-0.5, 0.5, 0.0],
            ],
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_UV_0,
            vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0_f32]],
        )
        .with_inserted_indices(Indices::U16(vec![0, 1, 2, 0, 2, 3]));
        Self(world.resource_mut::<Assets<Mesh>>().add(mesh))
    }
}

// ---------------------------------------------------------------------------
// The tags
// ---------------------------------------------------------------------------

/// A standing flame's own numbers, as `fire.wesl` unpacks them: where in the
/// loop it starts (8 bits), its seed's channel (2), mirrored (1), its pace (5)
/// and its brightness (4).
fn flame_tag(phase: u32, channel: u32, mirrored: bool, pace: u32, bright: u32) -> u32 {
    (phase & 255)
        | (channel & 3) << 8
        | u32::from(mirrored) << 10
        | (pace & 31) << 11
        | (bright & 15) << 16
}

/// What a puff of smoke or an ember is drawn with beside its place: its roll,
/// mirrored or not, and a number of its own. Drawn once, when it is let go.
#[derive(Component, Clone, Copy, Debug)]
pub struct Puff {
    roll: f32,
    spin: f32,
    mirrored: bool,
    own: u32,
    /// The emitter's own scale, which its smoke grows with: a brazier drawn
    /// twice as large has flames twice as high, and smoke to match.
    pub(super) scale: f32,
    /// Whether the wind carries it. An ember is thrown, not carried.
    pub(super) drifts: bool,
}

impl Puff {
    fn new(rng: &mut ChaCha8Rng, scale: f32, drifts: bool) -> Self {
        let bits = rng.next_u32();
        let share = |bits: u32| (bits & 1023) as f32 / 1023.0 * 2.0 - 1.0;
        Self {
            roll: share(bits) * PUFF_ROLL,
            spin: share(bits >> 10) * PUFF_SPIN,
            mirrored: bits >> 20 & 1 == 1,
            own: bits >> 21 & 255,
            scale,
            drifts,
        }
    }

    /// How far along its growth it is at `share` of its life: smoke swells
    /// fast at first, as it mixes, and slower after.
    pub(super) fn grown(&self, share: f32) -> f32 {
        if self.drifts { share.powf(0.7) } else { share }
    }

    /// The push (m/s2) of the fire's own eddies on an ember of age `age`,
    /// round and back, each by a clock of its own: embers thrown straight up
    /// read as a fountain.
    pub(super) fn eddy(&self, age: f32) -> Vec3 {
        let own = self.own as f32;
        let quick = 4.0 + own * 0.012;
        Vec3::new(
            (age * quick + own).sin(),
            0.0,
            (age * quick * 0.83 + own * 1.7).cos(),
        ) * EMBER_EDDY
    }

    /// Its tag at `share` of its life, `age` seconds in: age (12 bits), roll
    /// (10), mirrored (1), its own number (8).
    pub(super) fn tag(&self, share: f32, age: f32) -> u32 {
        let turn =
            (self.roll + self.spin * age).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
        (share.clamp(0.0, 1.0) * 4095.0).round() as u32
            | ((turn * 1024.0) as u32 & 1023) << 12
            | u32::from(self.mirrored) << 22
            | self.own << 23
    }
}

// ---------------------------------------------------------------------------
// The systems
// ---------------------------------------------------------------------------

/// A standing flame's quad, a child of its emitter.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Flame;

/// How a fire's emitter is drawn, once it is known. An emitter with a
/// [`FireLook`] and none of these is waiting for its book, and lets nothing go.
#[derive(Component, Clone, Debug)]
pub enum FireDrawn {
    /// Its flames stand; it lets nothing go.
    Flames,
    /// What it lets go is drawn with this.
    Puffs(Handle<FireMaterial>),
    /// The old way, by its other settings: its book never came, or is one
    /// this client does not know.
    Classic,
}

/// Bundle of what a puff is spawned with beside its [`super::Particle`].
pub(super) fn puff_parts(
    quad: &FireQuad,
    material: &Handle<FireMaterial>,
    drifts: bool,
    scale: f32,
    rng: &mut ChaCha8Rng,
) -> impl Bundle + use<> {
    let puff = Puff::new(rng, scale, drifts);
    (
        Mesh3d(quad.0.clone()),
        MeshMaterial3d(material.clone()),
        MeshTag::new(puff.tag(0.0, 0.0)),
        puff,
        NotShadowCaster,
        NotShadowReceiver,
    )
}

/// Ask for the book of every fire that has none yet, and draw the fire when
/// the book is here: stand its flames, or tell its emitter what to let go.
#[allow(clippy::too_many_arguments)]
pub fn light_fires(
    mut commands: Commands,
    mut books: ResMut<FireBooks>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<FireMaterial>>,
    mut looks: ResMut<FireMaterials>,
    quad: Res<FireQuad>,
    air: Res<FireAir>,
    fires: Query<(Entity, &ParticleEmitter), Without<FireDrawn>>,
    // Two items off one shelf stand side by side: without a number of its own
    // each time, their flames would leap together.
    mut lit: Local<u64>,
) {
    for shelf in &mut books.shelves {
        if let Shelf::Baking(task) = shelf
            && let Some(result) =
                futures_lite::future::block_on(futures_lite::future::poll_once(task))
        {
            *shelf = match image_of(result) {
                Some(image) => Shelf::Ready(images.add(image)),
                None => {
                    warn!("a flame book did not come - its fires are drawn the old way");
                    Shelf::Failed
                }
            };
        }
    }

    for (entity, emitter) in &fires {
        let Some(look) = &emitter.fire else {
            continue;
        };
        let pages = match kind_of(&look.book) {
            Some(kind) => {
                let shelf = books.shelf(kind);
                match shelf {
                    Shelf::Empty => {
                        *shelf =
                            Shelf::Baking(crate::offload::offload(GenJob::FireBook(book_of(kind))));
                        continue;
                    }
                    Shelf::Baking(_) => continue,
                    Shelf::Ready(image) => Some(image.clone()),
                    Shelf::Failed => {
                        commands.entity(entity).try_insert(FireDrawn::Classic);
                        continue;
                    }
                }
            }
            None if look.book == FireBookName::Embers => None,
            None => {
                commands.entity(entity).try_insert(FireDrawn::Classic);
                continue;
            }
        };
        let material = looks.get(&mut materials, uniforms_of(emitter, look), &air, pages);
        if !look.book.stands() {
            commands
                .entity(entity)
                .try_insert(FireDrawn::Puffs(material));
            continue;
        }
        *lit = lit.wrapping_add(1);
        for (transform, tag) in flames_of(look, *lit) {
            commands.spawn((
                Flame,
                Mesh3d(quad.0.clone()),
                MeshMaterial3d(material.clone()),
                MeshTag::new(tag),
                transform,
                FLAME_BOX,
                NoAutoAabb,
                NoFrustumCulling,
                NotShadowCaster,
                NotShadowReceiver,
                ChildOf(entity),
            ));
        }
        commands.entity(entity).try_insert(FireDrawn::Flames);
    }
}

/// A fire's flames in its emitter's frame: the tallest in the middle, the
/// others round it at even steps, lower and never quite alike.
fn flames_of(look: &FireLook, lit: u64) -> Vec<(Transform, u32)> {
    let mut rng = ChaCha8Rng::seed_from_u64(lit);
    let mut unit = move || rng.next_u32() as f32 / u32::MAX as f32;
    let [width, height] = look.size.0;
    let count = look.count.max(1);
    let turn = unit() * std::f32::consts::TAU;
    let first_channel = (unit() * 3.0) as u32;
    let first_phase = unit() * 256.0;
    let mirrored = unit() < 0.5;
    (0..count)
        .map(|i| {
            let (at, share) = if i == 0 {
                (Vec3::ZERO, 1.0)
            } else {
                let step = std::f32::consts::TAU / (count - 1).max(1) as f32;
                let angle = turn + step * (i - 1) as f32 + (unit() - 0.5) * 0.5;
                let out = look.spread.0 * (0.8 + 0.4 * unit());
                (
                    Vec3::new(angle.cos() * out, 0.0, angle.sin() * out),
                    0.66 + 0.22 * unit(),
                )
            };
            let (w, h) = (width * share, height * share);
            let tag = flame_tag(
                // Far apart in the loop, or two of one seed would be seen to
                // leap in turn.
                (first_phase + 256.0 * i as f32 / count as f32 + unit() * 20.0) as u32,
                (first_channel + i) % 3,
                mirrored ^ (i % 2 == 1),
                (unit() * 31.0) as u32,
                (unit() * 15.0) as u32,
            );
            (
                Transform::from_translation(at).with_scale(Vec3::new(w, h, w)),
                tag,
            )
        })
        .collect()
}

/// Give every fire the air of the room as it is drawn now. Written when the
/// drawn room changes and only where it differs: a material write rebuilds its
/// bind group (#1675).
fn air_the_fires(
    drawn: Res<DrawnEnvironment>,
    mut air: ResMut<FireAir>,
    mut materials: ResMut<Assets<FireMaterial>>,
) {
    if !drawn.is_changed() {
        return;
    }
    let now = FireAir::of(&drawn.env);
    if *air == now {
        return;
    }
    *air = now;
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, material)| now.over(material.uniforms) != material.uniforms)
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut material) = materials.get_mut(id) {
            material.uniforms = now.over(material.uniforms);
        }
    }
}

/// Register the drawing of fires - in the game and in the render tool's world.
/// Not tied to a state: the picture behind the sign-in screen burns too.
pub(crate) fn register(app: &mut App) {
    app.add_plugins(MaterialPlugin::<FireMaterial>::default())
        .init_resource::<FireBooks>()
        .init_resource::<FireMaterials>()
        .init_resource::<FireAir>()
        .init_resource::<FireQuad>()
        .add_systems(
            Update,
            (
                // A thing drawn by itself has no room, and still air.
                air_the_fires
                    .after(DrawEnvironmentSet)
                    .run_if(resource_exists::<DrawnEnvironment>),
                light_fires.after(air_the_fires),
            ),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Fp, Fp2, ParticleParams};

    fn emitter(look: FireLook) -> ParticleEmitter {
        super::super::spawn::snapshot_from_record(&ParticleParams {
            fire: Some(Box::new(look)),
            ..Default::default()
        })
    }

    /// The shader's uniforms are 128 bytes, a multiple of 16 as WebGL2 wants,
    /// and every one of them is in a look's key.
    #[test]
    fn a_looks_key_is_all_the_shader_is_told() {
        assert_eq!(
            std::mem::size_of::<FireUniforms>(),
            std::mem::size_of::<[u32; 32]>()
        );
        let plain = uniforms_of(&emitter(FireLook::default()), &FireLook::default());
        let brighter = FireLook {
            strength: Fp(3.0),
            ..Default::default()
        };
        assert_ne!(
            key_of(&plain),
            key_of(&uniforms_of(&emitter(brighter.clone()), &brighter))
        );
    }

    /// **Fires of one look share a material**, whatever their size and number
    /// of flames, so a street of torches is one draw; and a look nobody wears
    /// any more is not kept.
    #[test]
    fn fires_of_one_look_share_a_material() {
        let mut materials = Assets::<FireMaterial>::default();
        let mut looks = FireMaterials::default();
        let air = FireAir::default();
        let look = |width: f32, strength: f32| FireLook {
            size: Fp2([width, 2.0]),
            count: width as u32,
            strength: Fp(strength),
            ..Default::default()
        };
        let mut wear = |look: FireLook| {
            looks.get(
                &mut materials,
                uniforms_of(&emitter(look.clone()), &look),
                &air,
                None,
            )
        };
        let (small, large, hot) = (
            wear(look(1.0, 2.5)),
            wear(look(4.0, 2.5)),
            wear(look(1.0, 4.0)),
        );
        assert_eq!(small, large);
        assert_ne!(small, hot);
    }

    /// The numbers packed into a tag are the shader's to unpack: each in its
    /// own bits, none spilling into the next.
    #[test]
    fn tags_hold_their_numbers_apart() {
        let all = flame_tag(255, 3, true, 31, 15);
        assert_eq!(all, (1 << 20) - 1);
        assert_eq!(flame_tag(0, 2, false, 0, 0), 2 << 8);
        assert_eq!(flame_tag(0, 0, true, 0, 0), 1 << 10);
        assert_eq!(flame_tag(0, 0, false, 9, 0), 9 << 11);
        assert_eq!(flame_tag(300, 0, false, 0, 7), 44 | 7 << 16);

        let puff = Puff {
            roll: -0.25,
            spin: 0.0,
            mirrored: true,
            own: 200,
            scale: 1.0,
            drifts: true,
        };
        let tag = puff.tag(0.5, 1.0);
        assert_eq!(tag & 4095, 2048);
        let turn = (tag >> 12 & 1023) as f32 / 1024.0 * std::f32::consts::TAU;
        assert!((turn - (std::f32::consts::TAU - 0.25)).abs() < 0.01);
        assert_eq!(tag >> 22 & 1, 1);
        assert_eq!(tag >> 23, 200);
        assert_eq!(puff.tag(9.0, 1.0) & 4095, 4095, "past its end is its end");
    }

    /// A fire has the flames its record asks for, the tallest on the middle of
    /// its bed and none off it, and two fires of one record do not leap
    /// together.
    #[test]
    fn flames_stand_on_their_bed_and_no_two_fires_alike() {
        let look = FireLook {
            count: 5,
            spread: Fp(0.4),
            ..Default::default()
        };
        let fire = flames_of(&look, 1);
        assert_eq!(fire.len(), 5);
        assert_eq!(fire[0].0.translation, Vec3::ZERO);
        assert_eq!(fire[0].0.scale, Vec3::new(0.8, 1.5, 0.8));
        for (flame, _) in &fire {
            assert_eq!(flame.translation.y, 0.0, "it stands on the fuel");
            assert!(flame.translation.length() <= 0.4 * 1.2 + 1e-4);
            assert!(flame.scale.y <= 1.5);
        }
        let tags = |lit| -> Vec<u32> { flames_of(&look, lit).iter().map(|f| f.1).collect() };
        assert_ne!(tags(1), tags(2));
    }

    /// A worker's answer that is not a whole book is no book: the upload would
    /// read past its end.
    #[test]
    fn a_book_that_is_not_whole_is_not_drawn() {
        let mut small = book_of(FireBookKind::Calm);
        small.detail = 0.25;
        let GenResult::FireBook(data) = GenJob::FireBook(small).run() else {
            panic!("a book");
        };
        let image = image_of(GenResult::FireBook(data.clone())).expect("a whole one");
        assert_eq!(
            image.texture_descriptor.mip_level_count,
            data.mip_level_count
        );
        let mut torn = data;
        torn.pixels.pop();
        assert!(image_of(GenResult::FireBook(torn)).is_none());
        assert!(image_of(GenResult::Unanswered).is_none());
    }
}
