//! A cheap far tree (#2090): past some distance a grown thing is drawn as a
//! picture of itself on a few cards, one picture for every copy of it.
//!
//! # Why
//!
//! A tree is some thousand triangles in three or four parts, all of them
//! drawn out to the fog, and far off it does not even look like a tree: a
//! leaf's texture loses its cover in its smaller sizes, so the crown thins
//! to crumbs and then to a bare trunk. A picture drawn once, whose own
//! smaller sizes keep the crown as full as the first ([`picture`]), is both
//! the cheaper and the better far tree, and lets a world hold woods.
//!
//! # How
//!
//! * The spawners mark a grown thing with [`Grown`] and each of its parts
//!   with what it is painted with ([`Painted`]); an instance set's merged
//!   copies carry the [`Look`] their template was baked with.
//! * [`raise_far_trees`] finds the marked ones, has each look drawn once -
//!   off the main thread, or in the browser a few milliseconds a frame -
//!   and hangs the far form under each copy when it is. Until then, and
//!   where a thing cannot be pictured, it is drawn as it always was.
//! * The near parts are cut at the thing's own distance ([`switch_at`]),
//!   and the far one comes in speckle by speckle over the stretch before it
//!   (`far_tree.wesl`), whole when they go. Both ranges are abrupt: a range
//!   that fades quits every WebGL2 client (#1358).
//!
//! It is drawn only: no record field, no collider, and what is clicked,
//! moved and measured is the thing itself. The wind leaves it alone, whose
//! sway is under a pixel out there.
//!
//! # What keeps a picture alive
//!
//! Whoever draws it: [`FarTrees`] holds looks weakly, every copy strongly.
//! So an edited plant is a new look drawn afresh, and the old one's sheets
//! go with its last copy.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, Weak};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::VisibilityRange;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use bevy_symbios_texture::TextureConfig;

use super::draw_distance::SizeClass;
use crate::weathered::WeatheredMaterial;

mod material;
mod picture;

pub(crate) use material::FarTreeMaterial;
use material::{FarTreeExtension, FarTreeUniforms};
use picture::{Drawing, LEVELS, Paint, Picture, SHEET, Shape, Skin, Step};

/// The side a leaf's or a bark's texture is made at for the picture
/// (texels): a leaf is some twenty texels of it.
const PAINT_SIDE: u32 = 64;

/// The fewest triangles worth a picture: a thing of less is cheaper drawn.
const MIN_TRIANGLES: usize = 120;

/// The smallest thing worth one (m): less is ground cover, which is cut
/// ([`super::draw_distance`]).
const MIN_SIZE_M: f32 = 2.0;

/// The least height over width of what stands up: a mat of creepers has no
/// side to picture.
const MIN_UPRIGHT: f32 = 0.4;

/// How many times its own size away a thing changes to its picture.
const SIZES_AWAY: f32 = 5.5;

/// The distances a thing may change at (m): few, for each is two ranges of
/// the 64 a WebGL2 client can hold ([`crate::config::draw_distance`]).
const SWITCHES_M: [f32; 7] = [50.0, 75.0, 100.0, 150.0, 200.0, 300.0, 400.0];

/// Where the far form's range starts, where it begins to show and where it
/// is whole, as shares of the distance the near one is cut at. The range
/// goes by the thing's foot and the fading by the point drawn, so the
/// first is a little early and the last a little too.
const STARTS: f32 = 0.70;
const FADES_FROM: f32 = 0.78;
const FADES_TO: f32 = 0.92;

/// The far end of the far form's range (m): past every camera's.
const NO_END_M: f32 = 1.0e6;

/// How long the browser's one thread draws pictures in a frame (ms).
#[cfg(target_arch = "wasm32")]
const FRAME_MS: f64 = 3.0;

/// The distance a thing of `size` metres changes to its picture at, or
/// `None` for one so big that it is drawn whole as far as it is seen.
fn switch_at(size: f32) -> Option<f32> {
    let wanted = size * SIZES_AWAY;
    SWITCHES_M.into_iter().find(|at| *at >= wanted * 0.85)
}

/// What a grown thing's part is painted with, kept where the part's own
/// material may be swapped (the wind's) and its texture has no pixels left
/// on this side.
#[derive(Component, Clone)]
pub(crate) struct Painted {
    pub material: Handle<WeatheredMaterial>,
    /// Its texture's recipe; `None` where it has none to draw from.
    pub texture: Option<Arc<TextureConfig>>,
}

/// A grown thing not yet given its far form: on the entity it hangs under,
/// with the parts that draw it near.
#[derive(Component)]
pub(crate) struct Grown {
    /// Its look, where whoever spawned it knows it.
    pub look: Option<Arc<Look>>,
    pub parts: Vec<Entity>,
}

/// What a far form is drawn by: it keeps the look alive.
#[derive(Component)]
pub(crate) struct FarForm(#[allow(dead_code)] Arc<Look>);

/// One part to be pictured.
struct Piece {
    shape: Shape,
    skin: Skin,
    texture: Arc<TextureConfig>,
}

/// One look of a grown thing - the same meshes in the same materials - and
/// how far its picture has got.
pub(crate) struct Look {
    /// Its largest side (m).
    size: f32,
    state: Mutex<State>,
}

enum State {
    Due(Box<Work>),
    Drawing,
    Drawn(Box<Picture>),
    Ready(Box<Form>),
    /// Nothing to picture: it is drawn near however far off.
    Plain,
}

/// A picture as the graphics card has it.
struct Form {
    mesh: Handle<Mesh>,
    material: StandardMaterial,
    reach: f32,
    /// One material a distance, which its fading is written in.
    at: HashMap<u32, Handle<FarTreeMaterial>>,
}

impl Look {
    fn plain() -> Self {
        Look {
            size: 0.0,
            state: Mutex::new(State::Plain),
        }
    }

    /// The look of `parts`, each a mesh with what it is painted with. Plain
    /// where one of them cannot be pictured, or the whole is too small, too
    /// flat or too simple to be worth it.
    pub(crate) fn of<'a>(
        parts: impl Iterator<Item = (Option<&'a Mesh>, &'a Painted)>,
        materials: &Assets<WeatheredMaterial>,
    ) -> Self {
        let pieces: Option<Vec<Piece>> = parts
            .map(|(mesh, painted)| {
                let texture = painted.texture.clone()?;
                let material = materials.get(&painted.material)?;
                // A glow that waits for the dark has no picture for both.
                if material.extension.dusk_to_dawn && material.base.emissive.to_vec3() != Vec3::ZERO
                {
                    return None;
                }
                let card = texture.render_properties();
                Some(Piece {
                    shape: Shape::of(mesh?)?,
                    skin: skin(&material.base, card.is_card),
                    texture,
                })
            })
            .collect();
        let Some(pieces) = pieces else {
            return Self::plain();
        };
        let Some((lo, hi)) = pieces
            .iter()
            .filter_map(|piece| piece.shape.bounds())
            .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
        else {
            return Self::plain();
        };
        let extent = hi - lo;
        let triangles: usize = pieces.iter().map(|p| p.shape.indices.len() / 3).sum();
        let worth = triangles >= MIN_TRIANGLES
            && extent.max_element() > MIN_SIZE_M
            && extent.y >= MIN_UPRIGHT * extent.x.max(extent.z);
        if !worth {
            return Self::plain();
        }
        Look {
            size: extent.max_element(),
            state: Mutex::new(State::Due(Box::new(Work::new(pieces)))),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// `material` as a picture needs it, its paint still to be made.
fn skin(material: &StandardMaterial, card: bool) -> Skin {
    let colour = material.base_color.to_linear().to_vec3();
    Skin {
        colour,
        glow: material.emissive.to_vec3(),
        roughness: material.perceptual_roughness,
        metallic: material.metallic,
        reflectance: material.reflectance,
        cut_out: card,
        two_sided: material.double_sided,
        uv: material.uv_transform,
        paint: None,
    }
}

/// The small texture `config` makes, or `None` for no texture at all.
fn paint(config: &TextureConfig) -> Option<Paint> {
    let map = config.generate_sync(PAINT_SIDE, PAINT_SIDE)?.ok()?;
    Some(Paint {
        width: map.width as usize,
        height: map.height as usize,
        albedo: map.albedo,
        rough: map.roughness,
        glow: map.emissive,
        repeats: !config.render_properties().is_card,
    })
}

/// A look's picture being made, a texture or a part of the drawing a step.
struct Work {
    pieces: Vec<Piece>,
    done: Vec<(Shape, Skin)>,
    drawing: Option<Drawing>,
}

impl Work {
    fn new(pieces: Vec<Piece>) -> Self {
        Work {
            pieces,
            done: Vec::new(),
            drawing: None,
        }
    }

    /// Go one step on; the outcome once there is one.
    fn step(&mut self) -> Option<Option<Picture>> {
        if let Some(Piece {
            shape,
            mut skin,
            texture,
        }) = self.pieces.pop()
        {
            skin.paint = paint(&texture).map(Arc::new);
            // An unset glow under a glowing texture is white, as the
            // texture crate sets it on the real thing.
            if skin.paint.as_ref().is_some_and(|p| p.glow.is_some()) && skin.glow == Vec3::ZERO {
                skin.glow = Vec3::ONE;
            }
            self.done.push((shape, skin));
            return None;
        }
        if self.drawing.is_none() {
            match Drawing::new(std::mem::take(&mut self.done)) {
                Some(drawing) => self.drawing = Some(drawing),
                None => return Some(None),
            }
        }
        match self.drawing.as_mut()?.step() {
            Step::More => None,
            Step::Done(picture) => Some(Some(*picture)),
            Step::TooMuch => Some(None),
        }
    }
}

/// Every look drawn or being drawn, by what it is made of.
#[derive(Resource, Default)]
pub(crate) struct FarTrees {
    looks: HashMap<u64, Weak<Look>>,
    /// What the browser's one thread still has to draw.
    #[cfg(target_arch = "wasm32")]
    queue: std::collections::VecDeque<(Weak<Look>, Work)>,
    /// How many grown things still wait for their far form.
    waiting: usize,
}

impl FarTrees {
    /// Whether every grown thing has what far form it will get: what the
    /// render tool, which has no web build, waits for.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn is_idle(&self) -> bool {
        self.waiting == 0
    }
}

/// Give every grown thing in the world its far form (see the module docs).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn raise_far_trees(
    mut commands: Commands,
    mut trees: ResMut<FarTrees>,
    mut grown: Query<
        (Entity, &mut Grown, &GlobalTransform),
        Or<(
            With<super::RoomEntity>,
            With<super::instances::InstanceCopyOf>,
        )>,
    >,
    parts: Query<(&Mesh3d, Option<&Painted>, Has<SizeClass>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<Assets<WeatheredMaterial>>,
    mut far_materials: ResMut<Assets<FarTreeMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if grown.is_empty() {
        if trees.waiting != 0 {
            trees.waiting = 0;
        }
        return;
    }
    let trees = &mut *trees;
    trees.looks.retain(|_, look| look.strong_count() > 0);
    #[cfg(target_arch = "wasm32")]
    draw_queued(&mut trees.queue);
    let mut waiting = 0;
    // Held for this pass, so that copies met one after another share a look
    // before any of them carries it.
    let mut met: HashMap<u64, Arc<Look>> = HashMap::new();
    for (host, mut thing, at) in &mut grown {
        // Its place in the world is worked out at the end of its first
        // frame.
        if thing.is_added() {
            waiting += 1;
            continue;
        }
        // A copy small enough to be cut is not drawn far at all.
        let cut = thing
            .parts
            .iter()
            .any(|part| parts.get(*part).is_ok_and(|(_, _, cut)| cut));
        if cut {
            commands.entity(host).try_remove::<Grown>();
            continue;
        }
        let look = match &thing.look {
            Some(look) => look.clone(),
            None => {
                let drawn: Vec<_> = thing
                    .parts
                    .iter()
                    .filter_map(|part| parts.get(*part).ok())
                    .collect();
                let mut key = DefaultHasher::new();
                for (mesh, painted, _) in &drawn {
                    mesh.id().hash(&mut key);
                    painted.map(|p| p.material.id()).hash(&mut key);
                }
                let key = key.finish();
                let look = trees
                    .looks
                    .get(&key)
                    .and_then(Weak::upgrade)
                    .unwrap_or_else(|| {
                        let look = Arc::new(
                            if drawn.is_empty() || drawn.iter().any(|(_, p, _)| p.is_none()) {
                                Look::plain()
                            } else {
                                Look::of(
                                    drawn.iter().filter_map(|(mesh, p, _)| {
                                        Some((meshes.get(&mesh.0), (*p)?))
                                    }),
                                    &materials,
                                )
                            },
                        );
                        trees.looks.insert(key, Arc::downgrade(&look));
                        look
                    });
                met.entry(key).or_insert_with(|| look.clone());
                thing.look = Some(look.clone());
                look
            }
        };
        let mut state = look.state();
        if matches!(*state, State::Due(_))
            && let State::Due(work) = std::mem::replace(&mut *state, State::Drawing)
        {
            #[cfg(target_arch = "wasm32")]
            trees.queue.push_back((Arc::downgrade(&look), *work));
            #[cfg(not(target_arch = "wasm32"))]
            draw_aside(Arc::downgrade(&look), *work);
        }
        if matches!(*state, State::Drawn(_))
            && let State::Drawn(picture) = std::mem::replace(&mut *state, State::Plain)
        {
            *state = State::Ready(Box::new(developed(*picture, &mut meshes, &mut images)));
        }
        let form = match &mut *state {
            State::Ready(form) => form,
            State::Plain => {
                commands.entity(host).try_remove::<Grown>();
                continue;
            }
            State::Due(_) | State::Drawing | State::Drawn(_) => {
                waiting += 1;
                continue;
            }
        };
        let scale = at.compute_transform().scale.abs().max_element();
        if let Some(cut) = switch_at(look.size * scale) {
            let material = form
                .at
                .entry(cut as u32)
                .or_insert_with(|| {
                    far_materials.add(FarTreeMaterial {
                        base: form.material.clone(),
                        extension: FarTreeExtension {
                            uniforms: FarTreeUniforms {
                                fade_from: cut * FADES_FROM,
                                fade_to: cut * FADES_TO,
                                reach: form.reach,
                                _pad: 0.0,
                            },
                        },
                    })
                })
                .clone();
            for part in &thing.parts {
                commands
                    .entity(*part)
                    .try_insert(VisibilityRange::abrupt(0.0, cut));
            }
            commands.entity(host).queue_silenced({
                let far = (
                    Mesh3d(form.mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    VisibilityRange::abrupt(cut * STARTS, NO_END_M),
                    FarForm(look.clone()),
                );
                move |mut host: EntityWorldMut| {
                    host.remove::<Grown>();
                    host.with_child(far);
                }
            });
        } else {
            commands.entity(host).try_remove::<Grown>();
        }
    }
    trees.waiting = waiting;
}

/// Draw `work` off the main thread, for whoever still wants it.
#[cfg(not(target_arch = "wasm32"))]
fn draw_aside(look: Weak<Look>, mut work: Work) {
    bevy::tasks::AsyncComputeTaskPool::get()
        .spawn(async move {
            loop {
                let Some(look) = look.upgrade() else {
                    return;
                };
                if let Some(outcome) = work.step() {
                    *look.state() = finished(outcome);
                    return;
                }
            }
        })
        .detach();
}

/// Draw what waits for as long as a frame allows, one step at least.
#[cfg(target_arch = "wasm32")]
fn draw_queued(queue: &mut std::collections::VecDeque<(Weak<Look>, Work)>) {
    let started = bevy::platform::time::Instant::now();
    while let Some((look, work)) = queue.front_mut() {
        let outcome = match look.upgrade() {
            Some(look) => work.step().map(|outcome| *look.state() = finished(outcome)),
            None => Some(()),
        };
        if outcome.is_some() {
            queue.pop_front();
        }
        if started.elapsed().as_secs_f64() * 1_000.0 >= FRAME_MS {
            return;
        }
    }
}

fn finished(outcome: Option<Picture>) -> State {
    outcome.map_or(State::Plain, |picture| State::Drawn(Box::new(picture)))
}

/// The picture on the graphics card, and what it is drawn with.
fn developed(picture: Picture, meshes: &mut Assets<Mesh>, images: &mut Assets<Image>) -> Form {
    let glow = picture.glow.map(|(bytes, light)| {
        (
            images.add(sheet(bytes, TextureFormat::Rgba8UnormSrgb)),
            light,
        )
    });
    let material = StandardMaterial {
        base_color_texture: Some(images.add(sheet(picture.albedo, TextureFormat::Rgba8UnormSrgb))),
        normal_map_texture: Some(images.add(sheet(picture.facing, TextureFormat::Rgba8Unorm))),
        perceptual_roughness: picture.roughness,
        metallic: picture.metallic,
        reflectance: picture.reflectance,
        emissive: glow.as_ref().map_or(LinearRgba::BLACK, |(_, light)| {
            LinearRgba::rgb(*light, *light, *light)
        }),
        emissive_texture: glow.map(|(image, _)| image),
        alpha_mode: AlphaMode::Mask(0.5),
        cull_mode: Some(Face::Back),
        ..default()
    };
    Form {
        mesh: meshes.add(picture.cards),
        material,
        reach: picture.reach,
        at: HashMap::new(),
    }
}

/// A sheet of pictures as a texture, `bytes` every size of it.
fn sheet(bytes: Vec<u8>, format: TextureFormat) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: SHEET as u32,
            height: SHEET as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = LEVELS as u32;
    image.data = Some(bytes);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Register the far trees' material and [`raise_far_trees`]: for the game
/// and for the render tool, so that a picture shows what a visitor sees.
pub(crate) fn register(app: &mut App) {
    app.add_plugins(MaterialPlugin::<FarTreeMaterial>::default())
        .init_resource::<FarTrees>()
        .add_systems(Update, raise_far_trees);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::draw_distance as cfg;
    use crate::weathered::weathered;
    use crate::world_builder::RoomEntity;
    use bevy::asset::AssetPlugin;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<WeatheredMaterial>()
            .init_asset::<FarTreeMaterial>()
            .init_resource::<FarTrees>()
            .add_systems(Update, raise_far_trees);
        app
    }

    /// A tree of one part, `size` m, at `scale` under a parent: the parent
    /// and the part.
    fn tree(
        app: &mut App,
        mesh: &Handle<Mesh>,
        material: &Handle<WeatheredMaterial>,
        scale: f32,
    ) -> (Entity, Entity) {
        let part = app
            .world_mut()
            .spawn((
                Mesh3d(mesh.clone()),
                Transform::IDENTITY,
                Painted {
                    material: material.clone(),
                    texture: Some(Arc::new(TextureConfig::None)),
                },
            ))
            .id();
        let host = app
            .world_mut()
            .spawn((
                Transform::from_scale(Vec3::splat(scale)),
                Grown {
                    look: None,
                    parts: vec![part],
                },
            ))
            .add_child(part)
            .id();
        (host, part)
    }

    fn assets(app: &mut App, size: f32) -> (Handle<Mesh>, Handle<WeatheredMaterial>) {
        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Sphere::new(size * 0.5).mesh().ico(3).unwrap());
        let material = app
            .world_mut()
            .resource_mut::<Assets<WeatheredMaterial>>()
            .add(weathered(StandardMaterial::default(), true));
        (mesh, material)
    }

    fn settle(app: &mut App) {
        for _ in 0..2_000 {
            app.update();
            let waits = app.world_mut().query::<&Grown>().iter(app.world()).count();
            if waits == 0 {
                app.update();
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("the pictures are never done");
    }

    /// The far form under `host`, and the distance it starts at.
    fn far(app: &mut App, host: Entity) -> Option<(Handle<Mesh>, f32)> {
        let world = app.world();
        world.get::<Children>(host)?.iter().find_map(|child| {
            world.get::<FarForm>(child)?;
            let range = world.get::<VisibilityRange>(child)?;
            assert!(range.is_abrupt());
            Some((
                world.get::<Mesh3d>(child)?.0.clone(),
                range.start_margin.start,
            ))
        })
    }

    #[test]
    fn every_copy_of_a_tree_shares_one_picture_and_the_last_takes_it_along() {
        let mut app = app();
        let (mesh, material) = assets(&mut app, 8.0);
        let hosts: Vec<_> = [1.0, 1.0, 2.0]
            .map(|scale| {
                let (host, part) = tree(&mut app, &mesh, &material, scale);
                app.world_mut().entity_mut(host).insert(RoomEntity);
                (host, part)
            })
            .into();
        settle(&mut app);
        let forms: Vec<_> = hosts
            .iter()
            .map(|(host, _)| far(&mut app, *host).expect("a far form"))
            .collect();
        assert_eq!(forms[0], forms[1]);
        assert_eq!(forms[0].0, forms[2].0, "one picture at every scale");
        assert!(
            forms[2].1 > forms[0].1,
            "the bigger one changes further out"
        );
        for (_, part) in &hosts {
            let near = app.world().get::<VisibilityRange>(*part).expect("cut");
            assert!(near.is_abrupt());
            assert_eq!(near.start_margin.start, 0.0);
        }
        assert!(app.world().resource::<FarTrees>().is_idle());
        assert!(app.world().resource::<Assets<Image>>().len() >= 2);

        drop(forms);
        for (host, _) in hosts {
            app.world_mut().entity_mut(host).despawn();
        }
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<Assets<Image>>().len(), 0);
        assert_eq!(app.world().resource::<Assets<FarTreeMaterial>>().len(), 0);
    }

    /// Ground cover is cut, an avatar's plant is near its wearer, and a
    /// part with no recipe has nothing to be pictured from: each is drawn
    /// as it always was.
    #[test]
    fn what_has_no_far_form_is_left_alone() {
        let mut app = app();
        let (mesh, material) = assets(&mut app, 8.0);
        let (small, part) = tree(&mut app, &mesh, &material, 1.0);
        app.world_mut().entity_mut(small).insert(RoomEntity);
        app.world_mut().entity_mut(part).insert(SizeClass::Small);
        let (from_web, web_part) = tree(&mut app, &mesh, &material, 1.0);
        app.world_mut().entity_mut(from_web).insert(RoomEntity);
        app.world_mut()
            .get_mut::<Painted>(web_part)
            .expect("painted")
            .texture = None;
        let (worn, worn_part) = tree(&mut app, &mesh, &material, 1.0);
        for _ in 0..200 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        for (host, part) in [(small, part), (from_web, web_part), (worn, worn_part)] {
            assert!(far(&mut app, host).is_none());
            assert!(app.world().get::<VisibilityRange>(part).is_none());
        }
    }

    /// Every range is abrupt and few enough: with ground cover's they fit
    /// the table a WebGL2 client has (#1358, #1480).
    #[test]
    fn the_distances_leave_the_webgl2_table_room() {
        let ground_cover =
            (cfg::MAX_M * (cfg::MEDIUM_MAX_M / cfg::SMALL_MAX_M) / cfg::STEP_M) as usize;
        assert!(ground_cover + 2 * SWITCHES_M.len() + 4 <= cfg::WEBGL2_RANGE_SLOTS);
        const { assert!(STARTS < FADES_FROM && FADES_FROM < FADES_TO && FADES_TO < 1.0) };
        let mut last = 0.0;
        for size in 1..60 {
            let at = switch_at(size as f32).unwrap_or(f32::INFINITY);
            assert!(at >= last, "a bigger tree never changes nearer");
            last = at;
        }
        assert_eq!(switch_at(500.0), None, "a giant is drawn whole");
    }
}
